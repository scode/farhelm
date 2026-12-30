//! Tests of a session row's actions menu, its Rename and its Delete: the menu's placement, names, descriptions, keys,
//! focus and one highlight, another row's button and New pressed while it is open, how an open menu follows its button
//! through what the helm pushes and which of those changes close it, Rename opening the editor for its row, the question
//! and the precondition each request carries, what a pending or refused Delete shows, the selection while a Delete runs,
//! and the Delete shortcut.
//!
//! Everything runs in the real main view over the helm client's fake, as the list's own tests do, and reads what the
//! window sent from the fake and what it drew from GPUI's driver record of the frame. Controls are found by their ids:
//! a row's menu button is `session-menu-<key>`, the menu's Rename and Delete are `session-menu-rename` and
//! `session-menu-delete`, the Rename editor is `rename`, and the question's answers are `prompt-confirm` and
//! `prompt-cancel`.

use std::rc::Rc;

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_proto::ui_channel::{
    Availability, Collection, CollectionChanges, CollectionState, HostView, KeyedEntry,
    PREFERENCES_KEY, Preferences, SessionRow,
};
use gpui::{
    Background, Bounds, Modifiers, MouseButton, Pixels, Role, ScrollDelta, ScrollEvent,
    TestAppContext, VisualTestContext, point, px, size,
};
use serde_json::{Value, json};

use super::host_rail::tests::{hover_help, node, texts_within};
use super::lifecycle_tests::node_bounds;
use super::pins_tests::away;
use super::tests::{
    Fixture, change, choose_delete, launcher_drawn, listing_meta, open_main, painted, row_order,
    selected, sent, session,
};
use crate::actions::{
    DELETE_SESSION_CHORD as DELETE_CHORD, DELETE_SESSION_SHORTCUT_NAME,
    RENAME_SESSION_SHORTCUT_NAME,
};
use crate::hosts::tests::{connected, host, hosts};
use crate::launcher::view_tests::{search_focused, search_text};
use crate::operations::{HelmMarker, OpKey};
use crate::test_support::{focused_id, frame, meta};
use crate::{layers, session, test_support, theme};

// ---- Fixtures ------------------------------------------------------------------------------------------------------

/// `key` as an ended session: its agent exited.
pub(crate) fn ended(key: &'static str) -> Fixture {
    session(key).status(json!({"state": "exited", "exit_code": 0}))
}

/// `fixture`'s entry listing `tabs` terminal tabs. The helm's pinned fixture lists one, so every test says how many
/// it means.
pub(crate) fn entry(fixture: &Fixture, tabs: usize) -> KeyedEntry {
    let mut entry = fixture.entry();
    entry.value["tabs"] = Value::Array(
        (0..tabs)
            .map(|tab| json!({ "id": format!("tab-{tab}") }))
            .collect(),
    );
    entry
}

/// Tests that press plain Stop need the registry to establish that the session can stop without suspending.
pub(crate) fn plain_hosts() -> CollectionState {
    use super::environment_tests::{connected, registry};
    let mut host = crate::hosts::tests::host(2, "ssh", connected());
    host.name = "buildbox".into();
    host.alias = Some("buildbox".into());
    registry(&host)
}

/// Leave the underlying fixture usable for tests of unresolved and session-owned hosts.
pub(crate) fn plain_snapshot(rows: &[(Fixture, usize)], skip: bool) -> Vec<CollectionState> {
    let mut state = snapshot(rows, skip);
    state.push(plain_hosts());
    state
}

/// A snapshot of `rows` (each with its tab count) in that order, with the first one open, and Skip session
/// confirmations as `skip` says.
pub(crate) fn snapshot(rows: &[(Fixture, usize)], skip: bool) -> Vec<CollectionState> {
    let order: Vec<&str> = rows.iter().map(|(fixture, _)| fixture.key).collect();
    let preferences = Preferences {
        visit_history: order.iter().take(1).map(|key| key.to_string()).collect(),
        skip_session_confirmations: Some(skip),
        // `welcome_seen` has been inert since the startup Welcome card was removed; fixtures keep it to avoid churn.
        welcome_seen: Some(true),
        ..Preferences::default()
    };
    vec![
        CollectionState {
            collection: Collection::Sessions,
            meta: listing_meta(&order, rows.len() as u64, false),
            entries: rows
                .iter()
                .map(|(fixture, tabs)| entry(fixture, *tabs))
                .collect(),
        },
        CollectionState {
            collection: Collection::Preferences,
            meta: meta(&[PREFERENCES_KEY]),
            entries: vec![KeyedEntry {
                key: PREFERENCES_KEY.into(),
                value: serde_json::to_value(preferences).unwrap(),
            }],
        },
    ]
}

/// Push `rows` as changed, under the complete listing `order`.
pub(crate) fn push(
    fake: &mut FakeHelm,
    order: &[&str],
    rows: &[(Fixture, usize)],
    cx: &mut VisualTestContext,
) {
    let mut changes = change(listing_meta(order, order.len() as u64, false), &[], &[]);
    changes.upsert = rows
        .iter()
        .map(|(fixture, tabs)| entry(fixture, *tabs))
        .collect();
    fake.push(changes);
    test_support::settle(cx);
}

/// The Deletes the window sent since the last call, as (id, path). Every other command is answered with success at
/// once, as the helm answers a preference write or a seen mark, so a test can answer its Deletes in the order the
/// fake requires; a test that has a Delete waiting reads later commands with `sent` instead.
fn deletes(fake: &mut FakeHelm) -> Vec<(u64, String)> {
    let mut found = Vec::new();
    for FakeCommand {
        id, method, path, ..
    } in fake.commands()
    {
        if method == Method::Delete {
            found.push((id, path));
        } else {
            fake.reply(id, 200, None);
        }
    }
    found
}

/// The paths of `deletes`.
fn paths(deletes: &[(u64, String)]) -> Vec<&str> {
    deletes.iter().map(|(_, path)| path.as_str()).collect()
}

pub(crate) use crate::test_support::drawn;

/// Whether any dialog, menu or question is open.
pub(crate) fn any_layer(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| layers::any_open(window, cx))
}

/// What a screen reader gets for the node drawn under the element id `id` ([`crate::test_support::spoken`]).
pub(crate) fn label_of(cx: &mut VisualTestContext, id: &str) -> Option<String> {
    frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .and_then(|node| crate::test_support::spoken(&node).map(str::to_owned))
}

pub(super) use crate::test_support::click_at;

/// The menu items painted with a fill inside the element drawn under `menu`, by id, from a fresh frame's painted boxes:
/// the menu's one highlight, which [`crate::components::MenuItem`] paints from focus alone and only on an available
/// item. Paint, not focus, because the old `menu-highlight.spec.ts` bug was a second fill under the resting pointer, so
/// any opaque fill exactly on an item counts, whatever its color (a hover style's included), and an accent fill on no
/// item comes back as its bounds. The panel's own surface and the focus ring's inset border match no item, and fills
/// outside the menu (the open session's row) do not count.
pub(crate) fn lit(cx: &mut VisualTestContext, menu: &'static str) -> Vec<String> {
    let nodes = frame(cx);
    let menu = test_support::bounds(cx, menu);
    let accent = cx.update(|_, cx| Background::from(theme::color(theme::palette(cx).accent_fill)));
    let (scale, boxes) =
        cx.update(|window, _| (window.scale_factor(), test_support::painted_boxes(window)));
    let menu = menu.scale(scale);
    boxes
        .iter()
        .filter(|painted| menu.contains(&painted.bounds.origin) && painted.fill.is_some())
        .filter_map(|painted| {
            let item = nodes.iter().find(|node| {
                node.role == Some(Role::MenuItem) && node.bounds.scale(scale) == painted.bounds
            });
            match item {
                Some(item) => item.element_id.as_ref().map(ToString::to_string),
                None => (painted.fill == Some(accent)).then(|| format!("{:?}", painted.bounds)),
            }
        })
        .collect()
}

// ---- The menu ------------------------------------------------------------------------------------------------------

/// R-DK175 and R-KR9GC: a menu the user opened starts on its first command, keeps Tab inside, and Escape gives focus
/// back to where it was before the menu opened, on every platform. Opening a row's menu is not opening its session,
/// which would switch what the user is looking at. Run under macOS's click rule, where the click leaves the button
/// unfocused, so the menu must not hand focus to the button it names. Specified: clicking b's menu button
/// opens the menu beside the button, the layer manager's beside placement (its left edge the button's right edge plus
/// 10 and its top the button's top less 4, each rounded to a whole pixel; `layers_tests.rs` pins that placement and its
/// clamp for any anchor), with focus on its first command, Rename; its header names b and says "Codex · Running", a is
/// still the open session and nothing is sent; Tab moves through Mark unread (b reads seen), Pin to top, Clone, Replace
/// with…, Replace, Stop and Delete, in the old menu's order (the separators between their groups take no focus), and
/// then wraps to Rename, staying in the menu; Escape closes the menu and focus is back where it was before the click.
#[gpui::test]
fn the_menu_opens_beside_its_button_holds_focus_and_leaves_the_selection(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(
        cx,
        plain_snapshot(&[(session("a"), 0), (session("b"), 0)], false),
    );
    assert_eq!(selected(cx).as_deref(), Some("a"), "the premise: a is open");
    deletes(&mut fake);
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    let before = focused_id(cx);
    assert_ne!(
        before.as_deref(),
        Some("session-menu-b"),
        "the premise: b's button is unfocused before the click"
    );

    test_support::click(cx, "session-menu-b");
    let button = test_support::bounds(cx, "session-menu-b");
    let menu = test_support::bounds(cx, "session-menu");
    assert_eq!(
        menu.origin,
        gpui::point(
            (button.right() + px(10.)).round(),
            (button.top() - px(4.)).round()
        ),
        "the menu is beside its button: {menu:?} beside {button:?}"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-rename"));
    assert_eq!(
        label_of(cx, "session-menu-summary-b").as_deref(),
        Some("Codex · Running")
    );
    assert!(painted(&frame(cx)).iter().any(|text| text == "b"));
    assert_eq!(selected(cx).as_deref(), Some("a"));
    assert_eq!(sent(&mut fake), []);

    for next in [
        "session-menu-seen",
        "session-menu-pin",
        "session-menu-group",
        "session-menu-mute",
        "session-menu-clone",
        "session-menu-replace-with",
        "session-menu-replace",
        "session-menu-stop",
        "session-menu-delete",
        "session-menu-rename",
    ] {
        test_support::keys(cx, "tab");
        assert_eq!(focused_id(cx).as_deref(), Some(next));
    }
    test_support::keys(cx, "escape");
    assert!(!any_layer(cx));
    assert_eq!(focused_id(cx), before);
}

/// The row menu sends a one-hour deadline from the click, and a pushed
/// mute hides the seen control. Clicking the bell ends the mute without
/// opening the session underneath it.
#[gpui::test]
fn the_row_menu_mutes_and_the_bell_unmutes_its_session(cx: &mut TestAppContext) {
    use super::tests::TEST_NOW;

    let a = session("a");
    let b = session("b").status(json!({ "state": "idle" })).seen(None);
    let (mut fake, cx) = open_main(cx, snapshot(&[(a, 0), (b.clone(), 0)], false));
    let dot = test_support::bounds(cx, "session-seen-b");
    assert_eq!(selected(cx).as_deref(), Some("a"));
    assert!(
        deletes(&mut fake).is_empty(),
        "no Delete while opening the fixture"
    );
    test_support::settle(cx);

    test_support::click(cx, "session-menu-b");
    assert!(
        drawn(cx, "session-menu-mute"),
        "the premise: b can be muted"
    );
    test_support::click(cx, "session-menu-mute");
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-mute-hour"));
    let until = (TEST_NOW + 3_600) * 1_000;
    test_support::keys(cx, "enter");
    let commands = fake.commands();
    assert_eq!(commands.len(), 1);
    let command = &commands[0];
    assert_eq!(command.method, Method::Put);
    assert_eq!(command.path, "/api/sessions/b/mute");
    assert_eq!(
        command.body,
        Some(json!({"action": "mute", "until": until}))
    );

    push(&mut fake, &["a", "b"], &[(b.muted(Some(until)), 0)], cx);
    fake.reply(command.id, 200, None);
    test_support::settle(cx);
    assert!(!drawn(cx, "session-seen-b"));
    let bell = test_support::bounds(cx, "session-mute-bell-b");
    // The bell is drawn a little larger than the dot (an outline glyph needs it) but in the same slot, centred where
    // the dot was, so nothing else in the row moves.
    assert_eq!(
        bell.center(),
        dot.center(),
        "the bell occupies the old dot's slot"
    );
    let name = label_of(cx, "session-mute-bell-b").unwrap();
    assert!(name.starts_with("Idle — Muted until tomorrow 00:59 — Unmute"));
    test_support::click(cx, "session-menu-b");
    assert!(drawn(cx, "session-menu-unmute"));
    assert!(!drawn(cx, "session-menu-seen"));
    test_support::keys(cx, "escape");
    test_support::click(cx, "session-mute-bell-b");
    assert_eq!(selected(cx).as_deref(), Some("a"));
    assert_eq!(
        sent(&mut fake),
        [("/api/sessions/b/mute".into(), json!({"action": "unmute"}))]
    );
}

/// Hovering previews Mute and Move to group without activating either. The paint is checked independently of focus
/// because the expanded parent should keep its fill after the pointer or keyboard enters its child. An arrow key that
/// moves off a previewed parent closes the submenu nobody entered.
#[gpui::test]
fn hovering_switches_submenus_and_preserves_the_expanded_parent_highlight(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    assert!(deletes(&mut fake).is_empty());
    test_support::settle(cx);
    test_support::click(cx, "session-menu-b");
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-rename"));
    assert!(!drawn(cx, "submenu"));
    let hover = |cx: &mut VisualTestContext, id| {
        let point = test_support::center(cx, id);
        cx.simulate_mouse_move(point, None, Modifiers::none());
        test_support::settle(cx);
    };

    hover(cx, "session-menu-mute");
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-mute"));
    assert_eq!(lit(cx, "session-menu"), ["session-menu-mute"]);
    assert!(lit(cx, "submenu").is_empty());
    assert!(drawn(cx, "session-menu-mute-hour"));
    cx.update(|_, cx| {
        crate::focus::follow_tab_reach(Rc::new(|| crate::focus::TabReach::TextFieldsAndPopups), cx);
    });
    test_support::keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-mute"));
    assert!(drawn(cx, "session-menu-mute-hour"));
    test_support::keys(cx, "enter");
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-mute-hour"));
    assert_eq!(lit(cx, "session-menu"), ["session-menu-mute"]);
    assert_eq!(lit(cx, "submenu"), ["session-menu-mute-hour"]);

    test_support::keys(cx, "left");
    hover(cx, "session-menu-mute");
    hover(cx, "session-menu-mute-morning");
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-mute-morning"));
    assert_eq!(lit(cx, "submenu"), ["session-menu-mute-morning"]);
    assert_eq!(lit(cx, "session-menu"), ["session-menu-mute"]);
    // The test window has drawn the highlight but has not presented a frame. Enter during that gap
    // must not send the command the pointer just moved onto.
    cx.simulate_keystrokes("tab");
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-mute-morning"));
    cx.simulate_keystrokes("enter");
    test_support::check(cx);
    assert!(sent(&mut fake).is_empty());
    assert!(drawn(cx, "session-menu-mute-morning"));

    hover(cx, "session-menu-group");
    assert!(!drawn(cx, "session-menu-mute-hour"));
    assert!(drawn(cx, "session-menu-group-new"));
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-group"));
    assert_eq!(lit(cx, "session-menu"), ["session-menu-group"]);
    assert!(lit(cx, "submenu").is_empty());
    hover(cx, "session-menu-group-new");
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-group-new"));
    assert_eq!(lit(cx, "submenu"), ["session-menu-group-new"]);
    hover(cx, "session-menu-rename");
    assert!(!drawn(cx, "submenu"));
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-rename"));
    assert_eq!(lit(cx, "session-menu"), ["session-menu-rename"]);

    // An arrow key off a parent whose submenu hover opened, and nobody entered, closes that submenu: otherwise its
    // choices would stay beside the next item, and Right there would open a second submenu.
    hover(cx, "session-menu-mute");
    assert!(
        drawn(cx, "session-menu-mute-hour"),
        "the premise: hover opened Mute's submenu"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-mute"));
    test_support::keys(cx, "down");
    assert!(!drawn(cx, "submenu"));
    let next = focused_id(cx).expect("focus stays in the menu");
    assert_ne!(next, "session-menu-mute");
    assert_eq!(lit(cx, "session-menu"), [next.as_str()]);
    assert!(sent(&mut fake).is_empty());
}

/// A hover over Mute opens a submenu in the space ordinarily used by the parent's tooltip. The tooltip goes
/// to the other side while the submenu is readable and its choices can still be reached.
#[gpui::test]
fn mute_help_leaves_the_open_submenu_clear(cx: &mut TestAppContext) {
    let (_fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    cx.simulate_resize(size(px(1280.), px(820.)));
    test_support::settle(cx);
    test_support::click(cx, "session-menu-b");
    let at = test_support::center(cx, "session-menu-mute");
    cx.simulate_mouse_move(at, None, Modifiers::none());
    test_support::settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-mute"));
    let panel = test_support::bounds(cx, "session-menu");
    let submenu = test_support::bounds(cx, "submenu");
    assert!(
        submenu.left() >= panel.right(),
        "the preview opens on the right"
    );
    test_support::advance(cx, layers::HOVER_DELAY);
    let help = cx
        .update(|window, cx| layers::shown_tooltip(window, cx))
        .expect("Mute shows help while its choices are open");
    assert_eq!(help.side(), layers::TooltipSide::BesideLeft);
    let card = test_support::bounds(cx, "tooltip-card");
    assert!(
        card.right() < panel.left(),
        "the help clears the parent menu"
    );
    assert!(!card.intersects(&submenu), "the help clears the submenu");
}

/// Why this matters: a row's menu opens where the sidebar's own help goes. A pointer resting on a row drew the summary
/// over the menu the user was choosing from (`sidebar-help-covers-open-menu`).
///
/// Specification: with no menu, a's summary sits beside the sidebar. With a's menu open, resting on a's row shows the
/// summary clear of the menu, resting on b's row draws no help over it, and the menu stays open.
#[gpui::test]
fn sidebar_help_leaves_an_open_row_menu_clear(cx: &mut TestAppContext) {
    let (_fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    cx.simulate_resize(size(px(1280.), px(820.)));
    test_support::settle(cx);
    let rest_on = |cx: &mut VisualTestContext, row: &'static str| {
        // On the title, past the slots that can hold marks with help of their own, and left of where the menu can be.
        let row = test_support::bounds(cx, row);
        let at = point(row.left() + px(60.), row.center().y);
        cx.simulate_mouse_move(at, None, Modifiers::none());
        test_support::settle(cx);
        test_support::advance(cx, layers::HOVER_DELAY);
        cx.update(|window, cx| layers::shown_tooltip(window, cx))
    };
    let help = rest_on(cx, "session-row-a").expect("the premise: a row shows its summary");
    assert_eq!(help.side(), layers::TooltipSide::Beside);
    let beside = test_support::bounds(cx, "tooltip-card");

    test_support::click(cx, "session-menu-a");
    let menu = test_support::bounds(cx, "session-menu");
    assert!(
        beside.intersects(&menu),
        "the premise: the summary's own place is the menu's"
    );
    let on_a = rest_on(cx, "session-row-a").expect("the summary still shows");
    let card = test_support::bounds(cx, "tooltip-card");
    assert!(!card.intersects(&menu), "{card:?} covers {menu:?}");
    let on_b = rest_on(cx, "session-row-b").expect("the premise: the hover reached b");
    assert_ne!(on_b.owner, on_a.owner);
    if let Some(card) = cx.debug_bounds("tooltip-card") {
        assert!(!card.intersects(&menu), "{card:?} covers {menu:?}");
    }
    assert!(drawn(cx, "session-menu"), "the menu stays open");
}

/// R-2805S: a menu goes away "when the thing it is about is gone (a deleted session's open menu, say)", and focus
/// never stays inside something that is no longer drawn. This is the popover-movement acceptance case the layer
/// manager left to the first real menu. Run under Linux's click rule, where the click focuses b's button, so the button
/// the menu names as its return target is also what held focus when it opened, and both are gone with the row; the
/// frame on screen at the close no longer draws the button, so GPUI would never report focus on it as lost.
///
/// The row coming back is the old `sidebar.spec.ts` case "a host-filtered-out row's open menu stays closed when it
/// returns" (reference commit `24bc0580`): a menu that reappeared with its row would offer commands for a session that
/// may have changed while it was gone, with nobody having asked. Choosing a host on the rail is itself a press outside
/// the menu, which closes it before any filter applies, so a push is the one way the row leaves under an open menu.
/// Specified: with b's menu open, a pushed listing without b closes the menu, and focus is held by something still
/// alive; a later listing with b again draws b's row with no menu or other layer open.
#[gpui::test]
fn a_pushed_removal_of_the_row_closes_its_menu(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
    test_support::click(cx, "session-menu-b");
    assert!(any_layer(cx), "the premise: the menu is open");

    fake.push(change(listing_meta(&["a"], 1, false), &[], &["b"]));
    test_support::settle(cx);
    test_support::redraw(cx);
    assert!(!any_layer(cx));
    assert!(!drawn(cx, "session-menu"));
    assert!(
        cx.update(|window, cx| window.focused(cx).is_some()),
        "focus recovered rather than being left on b's button, which went with its row"
    );

    push(&mut fake, &["a", "b"], &[(session("b"), 0)], cx);
    assert!(drawn(cx, "session-menu-b"), "the premise: b's row is back");
    assert!(!any_layer(cx), "b's menu did not come back with its row");
    assert!(!drawn(cx, "session-menu"));
}

/// Every row has a menu button and the same commands, so a screen reader user can only tell which session a menu
/// acts on from its name, and each command needs its words to say what it does. The old `sidebar.spec.ts` pinned this
/// in "the actions menu exposes a real menu-button relationship" and "the session flyout sits beside its row with a
/// titled, described menu" (reference commit `24bc0580`), together with opening the menu not scrolling its row. What
/// GPUI's driver record cannot show is left out: the button's expanded state, `aria-haspopup`, and the description as
/// an accessible property apart from the painted line (`components/menu_item.rs` makes the painted line the item's
/// accessible description). Specified, with a open: b's button is named "Session actions for b"; opening its menu
/// leaves b's row where it was; the commands sit in a menu, apart from the header, named "Session actions for b"; each
/// of them is a menu item named by its label that paints its description inside itself (the table
/// below); choosing Delete closes the menu and asks in a dialog that quotes b's title.
#[gpui::test]
fn the_menu_and_its_commands_say_whose_they_are_and_what_each_does(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(
        cx,
        plain_snapshot(&[(session("a"), 0), (session("b"), 0)], false),
    );
    deletes(&mut fake);
    assert_eq!(
        label_of(cx, "session-menu-b").as_deref(),
        Some("Session actions for b")
    );
    let row = test_support::bounds(cx, "session-row-b");

    test_support::click(cx, "session-menu-b");
    assert_eq!(
        test_support::bounds(cx, "session-row-b"),
        row,
        "opening the menu moved no row"
    );
    let nodes = frame(cx);
    let items = node(&nodes, "session-menu-items").expect("the commands are drawn");
    assert_eq!(items.role, Some(Role::Menu));
    assert_eq!(items.label.as_deref(), Some("Session actions for b"));
    for (id, name, description) in [
        (
            "session-menu-rename",
            "Rename",
            "Give this session a new title",
        ),
        (
            "session-menu-seen",
            "Mark unread",
            "Mark as having unread output",
        ),
        (
            "session-menu-pin",
            "Pin to top",
            "Keep this session above unpinned ones",
        ),
        (
            "session-menu-group",
            "Move to group",
            "Keep related sessions together",
        ),
        (
            "session-menu-mute",
            "Mute",
            "Quiet routine updates. Keep waiting alerts and approval sounds",
        ),
        ("session-menu-clone", "Clone", "New session, keep this one"),
        (
            "session-menu-replace-with",
            "Replace with…",
            "Edit settings, then swap",
        ),
        (
            "session-menu-replace",
            "Replace",
            "Fresh conversation, same settings",
        ),
        (
            "session-menu-stop",
            "Stop",
            "Ends the agent and its processes, and closes terminal tabs",
        ),
        ("session-menu-delete", "Delete", "Remove this session"),
    ] {
        let item = node(&nodes, id).unwrap_or_else(|| panic!("{id} was not drawn"));
        assert_eq!(item.role, Some(Role::MenuItem), "{id}");
        assert_eq!(item.label.as_deref(), Some(name), "{id}");
        let painted: Vec<String> = texts_within(&nodes, id)
            .into_iter()
            .map(|text| text.text.to_string())
            .collect();
        assert!(
            painted.iter().any(|text| text == description),
            "{id} describes itself: {painted:?}"
        );
    }

    test_support::click(cx, "session-menu-delete");
    let nodes = frame(cx);
    assert!(node(&nodes, "session-menu").is_none(), "the menu closed");
    assert_eq!(
        node(&nodes, "prompt").and_then(|prompt| prompt.role),
        Some(Role::Dialog),
        "the question is a dialog, not a menu with no commands"
    );
    assert_eq!(
        label_of(cx, "session-delete-title-b").as_deref(),
        Some("\"b\"")
    );
}

/// The menu opens beside its button, past the sidebar's edge, so it covers none of the rows' buttons, and a press on
/// another row's ⋯ must reach that button rather than only closing the open menu. The old `sidebar.spec.ts` pinned
/// this with a click at the button's coordinates ("an open menu leaves the other rows' toggles clickable", reference
/// commit `24bc0580`), since a covering panel would have taken the press, and a covered Delete or Stop could have
/// started something. Specified, under the Linux click rule: with a's menu open, which does not cover b's button, a
/// click on b's button leaves exactly one menu open, b's, with its header naming b and focus on its Rename; no
/// question opens and nothing is sent.
#[gpui::test]
fn another_rows_menu_button_takes_a_click_while_a_menu_is_open(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    deletes(&mut fake);
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
    test_support::click(cx, "session-menu-a");
    assert!(
        label_of(cx, "session-menu-summary-a").is_some(),
        "the premise: a's menu is open"
    );
    let (menu, button) = (
        test_support::bounds(cx, "session-menu"),
        test_support::bounds(cx, "session-menu-b"),
    );
    assert!(
        !menu.intersects(&button),
        "the premise: a's menu {menu:?} leaves b's button {button:?} uncovered"
    );

    test_support::click(cx, "session-menu-b");
    let nodes = frame(cx);
    let menus = nodes
        .iter()
        .filter(|node| node.element_id.as_deref() == Some("session-menu"))
        .count();
    assert_eq!(menus, 1, "one menu");
    assert!(
        label_of(cx, "session-menu-summary-b").is_some(),
        "b's menu opened"
    );
    assert!(
        label_of(cx, "session-menu-summary-a").is_none(),
        "a's closed"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-rename"));
    assert!(!drawn(cx, "prompt"));
    assert_eq!(sent(&mut fake), []);
}

/// The old `sidebar.spec.ts` cases "opening the create-session form closes an open row menu" and the row-menu half of
/// "opening New focuses search and immediate typing lands there, with or without a prior menu" (reference commit
/// `24bc0580`). The hazard they guarded: the press on New closes the row menu, whose close returns focus to its button,
/// and a return landing after the launcher took focus leaves the user typing into the list. Both click rules run: under
/// Linux's the press focuses New first, the old case's path, so the closing menu finds focus already outside it; under
/// macOS's the press focuses nothing, so the menu's return always runs. Specified, for each rule: with b's menu open
/// and New not covered by it, a click on New closes the menu and opens the launcher with focus in its search box, and
/// "xyz" typed at once lands there; Escape then closes every layer.
#[gpui::test]
fn new_with_a_row_menu_open_closes_it_and_typing_reaches_the_search_box(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    deletes(&mut fake);
    for focuses in [true, false] {
        cx.update(|_, cx| crate::focus::set_click_focuses_controls(focuses, cx));
        test_support::click(cx, "session-menu-b");
        assert_eq!(
            focused_id(cx).as_deref(),
            Some("session-menu-rename"),
            "the premise ({focuses}): b's menu is open and holds focus"
        );
        let (menu, new) = (
            test_support::bounds(cx, "session-menu"),
            test_support::bounds(cx, super::NEW_ID),
        );
        assert!(
            !menu.intersects(&new),
            "the premise: {menu:?} leaves New {new:?} uncovered"
        );

        test_support::click(cx, super::NEW_ID);
        assert!(!drawn(cx, "session-menu"), "{focuses}: the menu closed");
        assert!(launcher_drawn(cx), "{focuses}: New opened the launcher");
        assert!(search_focused(cx), "{focuses}: the search box holds focus");
        test_support::keys(cx, "x y z");
        assert_eq!(search_text(cx), "xyz", "{focuses}");
        // The first Escape may only close the search's results; bounded, so a launcher that never closes fails.
        for _ in 0..3 {
            if any_layer(cx) {
                test_support::keys(cx, "escape");
            }
        }
        assert!(!any_layer(cx), "{focuses}: Escape closed the launcher");
    }
}

// ---- The menu through changes underneath ---------------------------------------------------------------------------

/// The user opens a menu to press Stop, and the agent ends by itself first. The seen toggle goes, everything under it
/// moves up, and Delete comes to rest under the pointer, where it would remove an ended session with no terminal tabs
/// without asking (R-5939G). So the menu closes instead (R-2805S). A press on the frame that draws the change meets an
/// empty panel, so it goes to the page behind, as a click beside the menu does.
///
/// The menu reopened at the end shows that the hazard is real and not a guess about sizes: Delete then covers the lower
/// part of where Stop was, the part this test presses (Stop is taller than the item that went). The window is tall
/// because a menu that does not fit below its button is shifted up to end at the window's bottom, and there the last
/// items stay put while the ones above them move. Specified: with b's menu open, b's exit closes the menu; a press low
/// on where Stop was, both on the frame that first draws the change and after the close, sends no Delete and opens no
/// question. Nor does a press on that first frame where Mark unread was pin the session.
/// Where the items stand depends on how their lines wrap, so this runs on the real text system (R-VE9DD).
#[test]
fn an_agent_ending_closes_its_menu_before_delete_takes_stops_place() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (mut fake, cx) = open_main(
            cx,
            plain_snapshot(&[(session("a"), 0), (session("b"), 0)], false),
        );
        cx.simulate_resize(size(px(1280.), px(1600.)));
        deletes(&mut fake);
        test_support::click(cx, "session-menu-b");
        assert!(
            drawn(cx, "session-menu-seen"),
            "the premise: b's menu offers Mark unread, above Stop"
        );
        test_support::show_next_frame(cx);
        let seen = test_support::center(cx, "session-menu-seen");
        let stop = test_support::bounds(cx, "session-menu-stop");
        let stop = gpui::point(stop.center().x, stop.bottom() - stop.size.height / 4.);

        let exit = change(listing_meta(&["a", "b"], 2, false), &[ended("b")], &[]);
        let exit = farhelm_helm_client::collections::decode_changes(exit).unwrap();
        cx.update(|window, cx| {
            let store = session::current_store(cx).unwrap();
            store.update(cx, |store, cx| store.apply(&exit, cx));
            // The new frame's listeners are in place from here, and the close waits for the end of this update.
            window.draw(cx).clear(cx);
            // Delete refuses a press before its frame is shown, so the press where Pin moves is the one that tells an
            // empty menu from a drawn one.
            test_support::click_before_redraw(seen, window, cx);
            test_support::click_before_redraw(stop, window, cx);
        });
        test_support::settle(cx);
        assert!(!any_layer(cx), "the menu closed, and nothing asks");
        assert_eq!(sent(&mut fake), [], "no item was there to choose");
        test_support::show_next_frame(cx);
        cx.simulate_click(stop, Modifiers::none());
        test_support::settle(cx);
        assert!(!any_layer(cx));
        assert_eq!(deletes(&mut fake), []);

        test_support::click(cx, "session-menu-b");
        assert!(
            test_support::bounds(cx, "session-menu-delete").contains(&stop),
            "the premise: Delete is drawn where the lower part of Stop was"
        );
        assert!(
            test_support::bounds(cx, "session-menu-pin").contains(&seen),
            "the premise: Pin to top is drawn where Mark unread was"
        );
    });
}

/// A menu closes for a change of what it offers and for nothing else (R-2805S): a listing is pushed for many reasons,
/// and a menu that closed on each of them could hardly be used while an agent works. What counts is an item that comes
/// or goes, one with another name, one with another line under its name, and a header that takes more or fewer lines,
/// since it moves them all. Each case opens b's menu with the pointer on it, pushes b as changed, and reads whether the
/// menu is still there. A menu that stays keeps its focus, which the test moves off the first item so that a menu
/// reopened by accident would show.
/// Whether a header takes more lines depends on where it wraps, so this runs on the real text system (R-VE9DD).
#[test]
fn a_menu_closes_only_when_what_it_offers_changes() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let idle = || session("b").status(json!({"state": "idle"}));
        let long = "a title long enough to wrap ".repeat(3);
        let cases: [(&str, Fixture, Fixture, bool); 9] = [
            ("another status, same items", session("b"), idle(), true),
            (
                "a muted session's agent ends, and it had no seen toggle to lose",
                session("b").muted(None),
                ended("b").muted(None),
                true,
            ),
            ("another title", session("b"), session("b").title("c"), true),
            (
                "new output makes Mark unread into Mark read",
                session("b"),
                session("b").activity(250),
                false,
            ),
            (
                "a pin makes Pin to top into Unpin",
                session("b"),
                session("b").pinned(0),
                false,
            ),
            (
                "a mute makes Mute into Unmute",
                session("b"),
                session("b").muted(None),
                false,
            ),
            (
                "the agent ends and the seen toggle goes",
                session("b"),
                ended("b"),
                false,
            ),
            (
                "an unreachable host gives Stop a reason in place of its description",
                session("b"),
                session("b").stale(),
                false,
            ),
            (
                "a title that takes more lines moves the items",
                session("b"),
                session("b").title(&long),
                false,
            ),
        ];
        for (case, before, after, stays) in cases {
            let (mut fake, cx) =
                open_main(cx, plain_snapshot(&[(session("a"), 0), (before, 0)], false));
            test_support::click(cx, "session-menu-b");
            test_support::keys(cx, "end");
            assert_eq!(
                focused_id(cx).as_deref(),
                Some("session-menu-delete"),
                "{case}: the premise: the menu is open"
            );

            push(&mut fake, &["a", "b"], &[(after, 0)], cx);
            assert_eq!(drawn(cx, "session-menu"), stays, "{case}");
            assert_eq!(any_layer(cx), stays, "{case}");
            assert_eq!(
                focused_id(cx).as_deref() == Some("session-menu-delete"),
                stays,
                "{case}"
            );
        }
    });
}

/// Another client can take away the only other pin while a pinned session's menu is open, and Move down goes with it,
/// which moves every item under it up by one. The session itself has not changed at all here, so a menu that watched
/// only its own row would miss it. The user closed nothing, so focus has to be put back on the button for them
/// (R-DK175). The click rule is Linux's, under which the click that opened the menu focused the button. Specified:
/// with a and b pinned and a's menu offering Move down, b's unpin closes the menu and focuses a's button.
#[gpui::test]
fn losing_the_only_other_pin_closes_a_pinned_sessions_menu(cx: &mut TestAppContext) {
    let rows = [(session("a").pinned(0), 0), (session("b").pinned(1), 0)];
    let (mut fake, cx) = open_main(cx, plain_snapshot(&rows, false));
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
    test_support::click(cx, "session-menu-a");
    assert!(
        drawn(cx, "session-menu-move-down"),
        "the premise: a can move below b"
    );
    push(&mut fake, &["a", "b"], &[(session("b"), 0)], cx);
    assert!(!any_layer(cx));
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-a"));
}

/// Exercise both sides of the metadata toggles. A middle pin has both moves, while a muted wait
/// keeps a dot beside its separate bell. Keep a first in the listing so its card can ask a question.
pub(super) fn hold_rows(muted: bool) -> [(Fixture, usize); 3] {
    let a = if muted {
        session("a").status(json!({"state": "waiting"})).muted(None)
    } else {
        session("a").pinned(2)
    };
    [
        (a, 0),
        (session("b").pinned(1), 0),
        (session("c").pinned(3), 0),
    ]
}

/// Check each item in place. A reason somewhere in the menu could be Clone's or Delete's, and
/// checking only the line would miss a disabled item still advertising the action on hover.
pub(super) fn assert_metadata_hold(
    cx: &mut VisualTestContext,
    muted: bool,
    line: &str,
    help: &str,
) {
    let dot = "session-seen-a";
    if muted {
        // The bell owns Unmute. There's no Mark read to explain on this dot.
        assert_eq!(hover_help(cx, dot).as_deref(), Some("Waiting — Muted"));
        assert_eq!(label_of(cx, dot).as_deref(), Some("Waiting — Muted"));
        assert_status_bell(
            cx,
            &format!("Waiting — Muted — {help}"),
            &format!("Waiting — Muted: a — {help}"),
        );
    } else {
        let words = format!("Running — {help}");
        assert_eq!(hover_help(cx, dot), Some(words.clone()));
        assert_eq!(label_of(cx, dot), Some(words));
    }
    test_support::click(cx, "session-menu-a");
    let nodes = frame(cx);
    let mut items = vec![
        "session-menu-rename",
        "session-menu-pin",
        "session-menu-group",
    ];
    if muted {
        assert!(node(&nodes, "session-menu-seen").is_none());
        items.push("session-menu-unmute");
    } else {
        items.extend([
            "session-menu-seen",
            "session-menu-move-up",
            "session-menu-move-down",
            "session-menu-mute",
        ]);
    }
    for id in items {
        assert!(node(&nodes, id).expect(id).disabled, "{id}");
        assert!(
            texts_within(&nodes, id)
                .iter()
                .any(|text| text.text.as_ref() == line),
            "{id} should show {line}"
        );
        assert_eq!(hover_help(cx, id).as_deref(), Some(help), "{id}");
    }
    test_support::keys(cx, "escape");
    assert!(!drawn(cx, "session-menu"));
}

/// A bell without an action keeps its status, mute and session name for a screen reader.
fn assert_status_bell(cx: &mut VisualTestContext, help: &str, name: &str) {
    let id = "session-mute-bell-a";
    let nodes = frame(cx);
    let bell = node(&nodes, id).expect("muted a has a bell");
    assert_eq!(bell.role, Some(Role::Status));
    assert!(!bell.flags.click);
    assert_eq!(label_of(cx, id).as_deref(), Some(name));
    assert_eq!(hover_help(cx, id).as_deref(), Some(help));
}

/// The inline YOLO question outlives the original request. The same wait must explain the disabled
/// actions on either side of that handoff, even when a muted row has no read toggle.
#[gpui::test]
fn metadata_explains_a_pending_replace_and_its_yolo_question(
    ordinary: &mut TestAppContext,
    quiet: &mut TestAppContext,
) {
    use super::environment_tests::{one, pending};
    let wait = super::availability::Blocker::Busy.reason();
    for (cx, muted) in [(ordinary, false), (quiet, true)] {
        let (mut fake, cx) = open_main(cx, plain_snapshot(&hold_rows(muted), false));
        pending(&mut fake);
        super::tests::choose_menu_item(cx, "session-menu-a", "session-menu-replace");
        test_support::click(cx, "prompt-confirm");
        let (id, _) = one(&mut fake, Method::Post, "/api/sessions/a/replace");
        assert!(cx.update(|_, cx| super::delete::busy("a", cx)));
        assert_metadata_hold(cx, muted, wait, wait);
        super::lifecycle_tests::refuse_for_yolo(&mut fake, cx, id);
        assert!(
            cx.update(|_, cx| super::replace_yolo::open("a", cx) && !super::delete::busy("a", cx))
        );
        assert_metadata_hold(cx, muted, wait, wait);
    }
}

/// A missing terminal can leave the last live status on the row. The recovery card's question
/// holds the row even though there is no pending Replace request yet.
#[gpui::test]
fn metadata_explains_an_open_card_question(
    ordinary: &mut TestAppContext,
    quiet: &mut TestAppContext,
) {
    let wait = super::availability::Blocker::Busy.reason();
    for (cx, muted) in [(ordinary, false), (quiet, true)] {
        let mut rows = hold_rows(muted);
        rows[0].0 = rows[0].0.clone().terminal_missing();
        let (_fake, cx) = open_main(cx, plain_snapshot(&rows, false));
        assert_eq!(selected(cx).as_deref(), Some("a"));
        test_support::click(cx, "session-card-replace");
        assert!(cx.update(|_, cx| crate::session_pane::card::asks("a", cx)));
        assert_metadata_hold(cx, muted, wait, wait);
    }
}

/// A stored mute can outlive the ability to change it. A retired session must never advertise Unmute.
#[gpui::test]
fn a_retired_bell_only_names_the_status_and_mute(cx: &mut TestAppContext) {
    let a = super::retired_tests::retired("a").muted(None);
    let (_fake, cx) = open_main(cx, snapshot(&[(a, 0)], false));
    assert_status_bell(cx, "Running — Muted", "Running — Muted: a");
}

/// While a request runs on a session its commands say so in place of their descriptions, and that sentence takes two
/// lines where most descriptions take one. When it ends, the lines above Stop get shorter and Stop moves up under a
/// still pointer. Specified: a menu opened during b's Rename closes when the reply arrives.
/// Whether a reason takes two lines depends on where it wraps, so this runs on the real text system (R-VE9DD).
#[test]
fn a_finished_request_closes_the_menu_whose_reasons_it_takes_away() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (mut fake, cx) = open_main(
            cx,
            plain_snapshot(&[(session("a"), 0), (session("b"), 0)], false),
        );
        deletes(&mut fake);
        cx.update(|_, cx| {
            let operations = session::current_operations(cx).unwrap();
            let rename = super::rename::command("b", "renamed").unwrap();
            operations.update(cx, |operations, cx| {
                operations
                    .start(&OpKey::session("b"), rename, cx, |_, _| {})
                    .unwrap()
            });
        });
        test_support::settle(cx);
        test_support::click(cx, "session-menu-b");
        let waiting = test_support::bounds(cx, "session-menu-stop").top();

        let rename = fake.commands().pop().expect("the Rename was sent");
        assert_eq!(rename.path, "/api/sessions/b/rename");
        fake.reply(rename.id, 200, None);
        test_support::settle(cx);
        assert!(!any_layer(cx));

        test_support::click(cx, "session-menu-b");
        assert!(
            test_support::bounds(cx, "session-menu-stop").top() < waiting,
            "the premise: the shorter lines move Stop up"
        );
    });
}

/// The Mute durations hang from an item of the menu, so they must not outlive it: left open, they would mute a session
/// from a menu that is no longer there. Specified: with the durations entered by keyboard, the agent's exit closes both
/// menus and returns focus to the button, not to the trigger that went.
#[gpui::test]
fn a_closing_menu_takes_its_open_submenu_with_it(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(
        cx,
        plain_snapshot(&[(session("a"), 0), (session("b"), 0)], false),
    );
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
    test_support::click(cx, "session-menu-b");
    test_support::click(cx, "session-menu-mute");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-mute-hour"),
        "the premise: the durations are open and hold focus"
    );
    push(&mut fake, &["a", "b"], &[(ended("b"), 0)], cx);
    assert!(!any_layer(cx));
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-b"));
    test_support::keys(cx, "enter");
    assert!(
        drawn(cx, "session-menu"),
        "Enter still opens the focused button"
    );
}

impl test_support::MainWindow<'_> {
    /// Check the session really has focus and accepts input, so a missing stream or a focus leak cannot pass for
    /// protecting the user from an accidental submit or interrupt.
    pub(crate) fn assert_menu_guard(&mut self) {
        assert!(!any_layer(self.cx));
        assert!(test_support::terminal_focused(self.cx));
        test_support::keys(self.cx, "enter escape");
        assert_eq!(self.program_input(), 0);
        test_support::keys(self.cx, "x");
        assert_eq!(self.program_input(), 1);
    }
}

/// Clicking into the durations leaves no opening key to guard. Even so, a key pressed just as both menus disappear
/// must stay caught for the whole hold, however long the program underneath has had focus.
#[gpui::test]
fn a_press_caught_after_auto_close_stays_caught_while_held(cx: &mut TestAppContext) {
    let mut main =
        test_support::open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    main.terminal_live();
    main.cx
        .update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    for key in ["enter", "escape"] {
        push(&mut main.helm, &["a", "b"], &[(session("b"), 0)], main.cx);
        test_support::click(main.cx, "session-menu-b");
        test_support::click(main.cx, "session-menu-mute");
        assert_eq!(
            focused_id(main.cx).as_deref(),
            Some("session-menu-mute-hour")
        );
        push(&mut main.helm, &["a", "b"], &[(ended("b"), 0)], main.cx);
        assert!(!any_layer(main.cx));
        assert!(test_support::terminal_focused(main.cx));
        test_support::keys(main.cx, key);
        test_support::advance(main.cx, std::time::Duration::from_millis(501));
        crate::focus_tests::held(main.cx, key);
        assert_eq!(main.program_input(), 0, "{key}");
        test_support::keys(main.cx, "enter");
        assert_eq!(main.program_input(), 1);
    }
}

/// Force a move past the accessibility guard to check recovery. Without it the next letter
/// could reach the agent while the menu or its Delete question was still open (R-XBPQ5).
/// An entered submenu is no reason to undo focus on the parent menu's items, where the pointer and Left put it
/// (R-714H9).
///
/// Specified, with the open session's terminal live: a request for the terminal from b's menu, and one from its Delete
/// question, leave focus on the item or answer that had it, and a letter typed then reaches no program. With Mute's
/// durations entered, a request for Mute's own item stays there.
#[gpui::test]
fn a_focus_request_leaves_neither_the_menu_nor_its_question(cx: &mut TestAppContext) {
    let rows = [(session("a"), 0), (session("b"), 0)];
    let mut main = test_support::open_main(cx, plain_snapshot(&rows, false));
    main.terminal_live();
    let terminal = test_support::focused_handle(main.cx);

    test_support::click(main.cx, "session-menu-b");
    for _ in 0..20 {
        if focused_id(main.cx).as_deref() == Some("session-menu-mute") {
            break;
        }
        test_support::keys(main.cx, "down");
    }
    let mute = test_support::focused_handle(main.cx);
    test_support::request_focus(main.cx, &terminal);
    test_support::keys(main.cx, "z");
    assert_eq!(focused_id(main.cx).as_deref(), Some("session-menu-mute"));
    test_support::keys(main.cx, "enter");
    assert_eq!(
        focused_id(main.cx).as_deref(),
        Some("session-menu-mute-hour"),
        "the premise: the durations were entered"
    );
    test_support::request_focus(main.cx, &mute);
    assert_eq!(focused_id(main.cx).as_deref(), Some("session-menu-mute"));

    test_support::click(main.cx, "session-menu-delete");
    test_support::settle(main.cx);
    let answer = focused_id(main.cx);
    assert!(
        answer
            .as_deref()
            .is_some_and(|id| id.starts_with("prompt-")),
        "the premise: the question has focus, not {answer:?}"
    );
    test_support::request_focus(main.cx, &terminal);
    test_support::keys(main.cx, "z");
    assert_eq!(focused_id(main.cx), answer);
    assert_eq!(main.program_input(), 0, "nothing reached the agent");
}

/// The menu's own button can close it on release. Until then, a press must leave focus in the
/// open layer even where a click normally focuses buttons (R-XBPQ5).
///
/// Specified, with the Linux click rule: with b's menu open, a press on its button leaves focus on the menu's item, and
/// the release closes the menu and returns focus to the button. With b's Delete question open instead, a click on that
/// button leaves the question open and focus on its answer.
#[gpui::test]
fn a_press_on_the_open_menus_own_button_leaves_focus_in_it(cx: &mut TestAppContext) {
    let rows = [(session("a"), 0), (session("b"), 0)];
    let (_fake, cx) = open_main(cx, plain_snapshot(&rows, false));
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
    test_support::click(cx, "session-menu-b");
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-rename"));

    let button = test_support::center(cx, "session-menu-b");
    cx.simulate_mouse_down(button, MouseButton::Left, Modifiers::none());
    test_support::settle(cx);
    assert!(any_layer(cx), "the press alone leaves the menu open");
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-rename"));
    cx.simulate_mouse_up(button, MouseButton::Left, Modifiers::none());
    test_support::settle(cx);
    assert!(!any_layer(cx));
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-b"));

    test_support::click(cx, "session-menu-b");
    test_support::click(cx, "session-menu-delete");
    let answer = focused_id(cx);
    assert!(
        answer
            .as_deref()
            .is_some_and(|id| id.starts_with("prompt-")),
        "the premise: the question has focus, not {answer:?}"
    );
    test_support::click(cx, "session-menu-b");
    assert!(any_layer(cx), "the question stays open");
    assert_eq!(focused_id(cx), answer);
}

/// What one step of [`an_open_menu_follows_its_button_through_what_the_helm_pushes`] pushes while b's menu is open.
enum Push {
    /// The listing in this order, metadata only.
    Order(&'static [&'static str]),
    /// A complete listing without d, the row below b.
    WithoutD,
    /// The host registry in the other order. Neither host needs attention, so nothing above the rows changes.
    HostsReversed,
    /// The listing as one the helm could not read: the rows stay, under a line that says so.
    Failed,
    /// The listing read again.
    Read,
}

/// The host registry's ids in the order the store holds them.
fn registry(cx: &mut VisualTestContext) -> Vec<i64> {
    cx.update(|_, cx| {
        let Some(store) = session::current_store(cx) else {
            return Vec::new();
        };
        let hosts = store.read(cx).collections().ordered::<HostView>();
        hosts.iter().map(|host| host.id).collect()
    })
}

/// R-ZQ9X6: "when the session list shifts or reorders, a focused row or a menu opened from its ⋯ button (or
/// Shift+F10) moves with its session." The old app
/// closed an open row menu whenever something moved its button (`popover-movement.spec.ts`,
/// `popover-header-movement.spec.ts` and `popover-host-movement.spec.ts` at reference commit `24bc0580`, superseded by
/// that rule). `delete_notice_tests.rs` pins content growing above the rows; this pins a reorder, which puts the row at
/// another index of the virtualized list, another row's removal, a host registry push, and a failed listing, whose rows
/// stay drawn where the old app replaced them. The menu is opened by its keys with the pointer off the rows: a
/// pointer-opened menu keeps the order hold, and a reorder then moves nothing (`pins_tests.rs`
/// `an_open_row_menu_keeps_the_hold`). Specified: with a, b, c and d listed (a open) and b's menu opened by Down on its
/// button, each push leaves the menu open with focus on Rename and moves it by as much as b's button: a reorder to a,
/// c, b, d moves it down; a and c swapping above b moves nothing; the order back to a, b, c, d moves it up; a complete
/// listing without d moves nothing; the host registry reordered moves nothing; a failed listing draws "Failed to load
/// sessions: …" above the rows and moves it down; the next listing read takes the line away and moves it back up.
#[gpui::test]
fn an_open_menu_follows_its_button_through_what_the_helm_pushes(cx: &mut TestAppContext) {
    use std::cmp::Ordering::{Equal, Greater, Less};

    let rows = ["a", "b", "c", "d"].map(|key| (session(key), 0));
    let mut state = snapshot(&rows, false);
    state.push(hosts(&[
        host(2, "ssh", connected()),
        host(3, "ssh", connected()),
    ]));
    let (mut fake, cx) = open_main(cx, state);
    // Tall enough that the menu never meets the window's bottom edge, which would hold it there rather than beside b.
    cx.simulate_resize(size(px(900.), px(1100.)));
    test_support::settle(cx);
    // The click and Escape leave focus on b's button; moving away then lets go of the hold the click took.
    test_support::click(cx, "session-menu-b");
    test_support::keys(cx, "escape");
    away(cx);
    test_support::keys(cx, "down");
    assert!(
        label_of(cx, "session-menu-summary-b").is_some(),
        "the premise: b's menu is open"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-rename"));

    let mut order: &[&str] = &["a", "b", "c", "d"];
    for (step, push, way) in [
        ("b moves down", Push::Order(&["a", "c", "b", "d"]), Greater),
        ("a and c swap", Push::Order(&["c", "a", "b", "d"]), Equal),
        ("b moves up", Push::Order(&["a", "b", "c", "d"]), Less),
        ("d, below b, goes", Push::WithoutD, Equal),
        ("the host registry reorders", Push::HostsReversed, Equal),
        ("the listing fails", Push::Failed, Greater),
        ("the listing is read again", Push::Read, Less),
    ] {
        let button = test_support::bounds(cx, "session-menu-b").top();
        let menu = test_support::bounds(cx, "session-menu").top();
        let three = listing_meta(&["a", "b", "c"], 3, false);
        match push {
            Push::Order(next) => {
                order = next;
                fake.push(change(listing_meta(next, 4, false), &[], &[]));
            }
            Push::WithoutD => {
                order = &["a", "b", "c"];
                fake.push(change(three, &[], &["d"]));
            }
            Push::HostsReversed => {
                let reversed = hosts(&[host(3, "ssh", connected()), host(2, "ssh", connected())]);
                fake.push(CollectionChanges {
                    collection: Collection::Hosts,
                    meta: reversed.meta,
                    upsert: reversed.entries,
                    remove: Vec::new(),
                });
            }
            Push::Failed => {
                let mut failed = three;
                failed.availability = Availability::Unavailable {
                    error: "down".into(),
                };
                fake.push(change(failed, &[], &[]));
            }
            Push::Read => fake.push(change(three, &[], &[])),
        }
        test_support::settle(cx);
        assert_eq!(row_order(&frame(cx)), order, "{step}: the premise: no hold");
        assert_eq!(
            label_of(cx, "session-list-error").is_some(),
            matches!(push, Push::Failed),
            "{step}: the failure line shows over the failed listing alone"
        );
        if matches!(push, Push::HostsReversed) {
            assert_eq!(registry(cx), [3, 2], "{step}: the premise");
        }

        assert!(
            label_of(cx, "session-menu-summary-b").is_some(),
            "{step}: b's menu is still open"
        );
        assert_eq!(
            focused_id(cx).as_deref(),
            Some("session-menu-rename"),
            "{step}"
        );
        let moved = test_support::bounds(cx, "session-menu-b").top() - button;
        let followed = test_support::bounds(cx, "session-menu").top() - menu;
        assert!(
            (followed - moved).abs() < px(1.),
            "{step}: the menu moved {followed:?} with its button's {moved:?}"
        );
        // Rounded to a whole pixel, so layout rounding does not read as a move.
        let went = moved.round().partial_cmp(&px(0.));
        assert_eq!(went, Some(way), "{step}: b's button moved {moved:?}");
    }
}

// ---- The menu's keys and its one highlight --------------------------------------------------------------------------

/// R-W4PPP has menus scroll "with their own arrow keys", and the old row menu's closed toggle opened on Down at its
/// first command and on Up at its last (`closed_toggle_key_intent` in `menu_panel.rs` at reference commit `24bc0580`),
/// so a keyboard user never opens the menu and then walks to its far end. Home and End are the old menu's too, and the
/// layer manager's menu context does not bind them. Run under Linux's click rule, where the click that sets up the
/// premise focuses b's button and its menu's Escape returns focus there (R-DK175). Specified: with a open and b's
/// button focused (its menu opened by a click and closed by Escape), Down opens b's menu with focus on Rename; End
/// moves to Delete and Home back to Rename; Escape closes it with focus on b's button; Up opens it with focus on
/// Delete; Escape again returns focus to the button; a is still the open session and nothing is sent. (A modified or
/// held arrow opening nothing is pinned once, for every toggle, by `components/tests/menu_keys.rs`.)
#[gpui::test]
fn down_and_up_on_the_closed_button_open_the_menu_on_its_first_and_last_command(
    cx: &mut TestAppContext,
) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    deletes(&mut fake);
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
    test_support::click(cx, "session-menu-b");
    test_support::keys(cx, "escape");
    assert!(!any_layer(cx), "the premise: the menu is closed");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-b"),
        "the premise: b's button holds focus"
    );

    test_support::keys(cx, "down");
    assert!(drawn(cx, "session-menu"), "Down opened the menu");
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-rename"));
    test_support::keys(cx, "end");
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-delete"));
    test_support::keys(cx, "home");
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-rename"));
    test_support::keys(cx, "escape");
    assert!(!any_layer(cx));
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-b"));

    test_support::keys(cx, "up");
    assert!(drawn(cx, "session-menu"), "Up opened the menu");
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-delete"));
    test_support::keys(cx, "escape");
    assert!(!any_layer(cx));
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-b"));

    assert_eq!(selected(cx).as_deref(), Some("a"));
    assert_eq!(sent(&mut fake), []);
}

/// R-9GM3R: "A dropdown or context menu has one highlight, set by whichever moved last (pointer or keys), and Enter
/// acts on it." The old app once painted two fills at once, the first command's for focus and the hovered one's for
/// hover, and Enter then ran the focused one; `menu-highlight.spec.ts` at reference commit `24bc0580` pinned the fix
/// ("session menu shares one highlight between hover and arrow keys"). Here a command's fill is drawn from focus alone
/// ([`crate::components::MenuItem`]), so one focused command is one highlight, and this pins that the pointer and the
/// keys move that one focus. Specified: with b's menu open on Rename, the pointer entering Clone moves focus to Clone;
/// with the pointer resting there, Down moves it to Replace with…, Up back to Clone and Up again to Pin to top, and a
/// redraw leaves it there; the pointer leaving the menu leaves the highlight where it is, and entering Clone again
/// takes it there; Enter then runs Clone, opening the launcher with its "Launch" action, never Rename's editor.
#[gpui::test]
fn the_pointer_and_the_arrows_move_one_highlight_and_enter_runs_it(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    deletes(&mut fake);
    test_support::click(cx, "session-menu-b");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-rename"),
        "the premise: the menu starts on Rename"
    );
    let clone = test_support::center(cx, "session-menu-clone");
    // Off the menu, over the list to its left, level with Clone.
    let menu = test_support::bounds(cx, "session-menu");
    let away = gpui::point(menu.left() - px(40.), clone.y);
    assert!(
        !menu.contains(&away),
        "the premise: the parking point is outside the menu"
    );

    cx.simulate_mouse_move(clone, None, Modifiers::none());
    test_support::settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-clone"));
    for (key, expected) in [
        ("down", "session-menu-replace-with"),
        ("up", "session-menu-clone"),
        ("up", "session-menu-mute"),
    ] {
        test_support::keys(cx, key);
        assert_eq!(focused_id(cx).as_deref(), Some(expected), "after {key}");
    }
    test_support::redraw(cx);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-mute"),
        "the resting pointer does not take the highlight back"
    );

    cx.simulate_mouse_move(away, None, Modifiers::none());
    test_support::settle(cx);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-mute"),
        "leaving the menu leaves the highlight where it is"
    );
    cx.simulate_mouse_move(clone, None, Modifiers::none());
    test_support::settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-clone"));

    test_support::show_next_frame(cx);
    test_support::keys(cx, "enter");
    assert!(!drawn(cx, "session-menu"), "the menu closed");
    assert!(!drawn(cx, "rename"), "Rename did not run");
    let action = launch_action(cx);
    assert!(action.starts_with("Launch"), "Clone ran: {action}");
}

// ---- Clone and Replace with -----------------------------------------------------------------------------------------

/// The accessible name of the launcher's main action ("Launch …", "Replace …"), which says what the open launcher
/// would do.
fn launch_action(cx: &mut VisualTestContext) -> String {
    label_of(cx, "launcher-launch").expect("the launcher is drawn")
}

/// The row menu is where R-6YE9T's Clone and Replace with are offered for any session, and each must open the launcher
/// on its own row, not on the open session, and give focus back to the row's button when the launcher closes. Their
/// words are the old menu items' (labels and descriptions), with hover help from the old header's Clone and the
/// interrupted card's Replace with, since the old items had none. Specified, with a open: b's menu offers Clone,
/// described "New session, keep this one", with the help "Clone: open the new-session form with these settings; this
/// session keeps running", and Replace with…, described "Edit settings, then swap", with the help "Edit
/// the settings, then swap this session for a new one" and the job warning. choosing Clone closes the menu and opens the launcher with b's
/// title in its Name field and a "Launch" action; Escape closes it with focus on b's button; choosing Replace with…
/// opens it with a "Replace" action. Opening either sends no Replace and nothing to b's routes.
#[gpui::test]
fn the_menus_clone_and_replace_with_open_the_launcher_on_their_row(cx: &mut TestAppContext) {
    use super::host_rail::tests::hover_help;
    // b is an ordinary folder session: Clone of one in a managed checkout names its new checkout `<title>-clone`
    // instead (`launcher::checkout_tests` covers that), and this test is about which row the launcher opens on.
    let b = session("b").unmanaged().not_launched_as_checkout();
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (b, 0)], false));
    assert_eq!(selected(cx).as_deref(), Some("a"), "the premise: a is open");
    deletes(&mut fake);
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));

    test_support::click(cx, "session-menu-b");
    assert_eq!(label_of(cx, "session-menu-clone").as_deref(), Some("Clone"));
    assert_eq!(
        label_of(cx, "session-menu-replace-with").as_deref(),
        Some("Replace with…")
    );
    let painted = painted(&frame(cx));
    for description in ["New session, keep this one", "Edit settings, then swap"] {
        assert!(
            painted.iter().any(|text| text == description),
            "{description}"
        );
    }
    assert_eq!(
        hover_help(cx, "session-menu-clone").as_deref(),
        Some("Open the session launcher with these settings (keeps this session running)")
    );
    assert_eq!(
        hover_help(cx, "session-menu-replace-with").as_deref(),
        Some(
            crate::session_list::menu_tests::with_cleanup_warning(
                "Edit the settings, then swap this session for a new one"
            )
            .as_str()
        )
    );

    test_support::click(cx, "session-menu-clone");
    assert!(!drawn(cx, "session-menu"), "the menu closed");
    assert!(drawn(cx, "launcher"), "Clone opened the launcher");
    let action = launch_action(cx);
    assert!(action.starts_with("Launch"), "{action}");
    let name: Vec<String> = texts_within(&frame(cx), "launcher-name")
        .into_iter()
        .map(|text| text.text.to_string())
        .collect();
    assert_eq!(name, ["b"], "b's title, not the open session's");
    test_support::keys(cx, "escape");
    assert!(!any_layer(cx));
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-b"));

    test_support::click(cx, "session-menu-b");
    test_support::click(cx, "session-menu-replace-with");
    let action = launch_action(cx);
    assert!(action.starts_with("Replace"), "{action}");
    test_support::keys(cx, "escape");
    assert!(
        sent(&mut fake)
            .iter()
            .all(|(path, _)| !path.ends_with("/replace") && !path.starts_with("/api/sessions/b"))
    );
}

/// Clone and Replace with open the launcher, which R-0762X keeps from opening while a host change runs (or a launch is
/// pending), so they are drawn unavailable then, as New's button is, and say why, as the menu's plain Replace does.
/// During Add host's probe, all three choices must explain the same wait in both the menu and hover help.
/// Pressing any of them must leave the menu open without opening the launcher or a confirmation.
#[gpui::test]
fn the_menus_launcher_commands_wait_while_a_host_change_runs(cx: &mut TestAppContext) {
    use super::host_rail::tests::hover_help;
    use crate::launcher::launch_tests::{HostChange, start_host_change};
    const WAIT: &str = "Wait for the host change to finish";
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    deletes(&mut fake);
    let path = start_host_change(cx, HostChange::Probe);
    assert!(
        fake.commands().iter().any(|command| command.path == path),
        "the premise: the probe is in flight"
    );
    test_support::click(cx, "session-menu-b");
    let nodes = frame(cx);
    for item in [
        "session-menu-clone",
        "session-menu-replace-with",
        "session-menu-replace",
    ] {
        assert!(
            texts_within(&nodes, item)
                .iter()
                .any(|text| text.text.as_ref() == WAIT),
            "{item} describes the wait"
        );
        assert_eq!(hover_help(cx, item).as_deref(), Some(WAIT), "{item}");
        test_support::click(cx, item);
        assert!(
            drawn(cx, "session-menu") && !drawn(cx, "launcher") && !drawn(cx, "prompt"),
            "{item} is unavailable: the menu is still open and the launcher closed"
        );
    }
}

// ---- Rename --------------------------------------------------------------------------------------------------------

/// The row menu is one of Rename's two openers (R-W077Z: "A list rename opens in a list-owned modal editor"). It must
/// rename the row it was opened from, not the open session, and give focus back to the menu's button when the editor
/// closes. Specified: with a open, Enter on b's Rename closes the menu and opens the editor; Escape closes it with
/// focus on b's button; opened again, Enter saves, sending b's own title to b's rename route.
#[gpui::test]
fn the_menus_rename_opens_the_editor_for_its_row(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    assert_eq!(selected(cx).as_deref(), Some("a"), "the premise: a is open");
    deletes(&mut fake);

    test_support::click(cx, "session-menu-b");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-rename"),
        "the premise: the menu starts on Rename"
    );
    test_support::keys(cx, "enter");
    assert!(drawn(cx, "rename"), "the editor opened");
    assert!(!drawn(cx, "session-menu"), "and the menu closed");
    test_support::keys(cx, "escape");
    assert!(!any_layer(cx));
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-b"));

    test_support::click(cx, "session-menu-b");
    test_support::keys(cx, "enter enter");
    assert_eq!(
        sent(&mut fake),
        [("/api/sessions/b/rename".to_owned(), json!({ "title": "b" }))]
    );
}

/// R-DEXZZ: a pending request refuses another lifecycle action on its session, and a Rename sent behind a Delete would
/// race it. Specified: with Skip session confirmations on, b's Delete is sent and left unanswered; b's menu then draws
/// Rename unavailable, and choosing it opens no editor and sends nothing.
#[gpui::test]
fn the_menus_rename_is_refused_while_a_delete_of_its_row_is_in_flight(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], true));
    deletes(&mut fake);
    choose_delete(cx, "session-menu-b");
    assert_eq!(
        paths(&deletes(&mut fake)),
        ["/api/sessions/b?refuse_if_tabs_open=true"],
        "the premise: b's Delete is in flight"
    );

    test_support::click(cx, "session-menu-b");
    test_support::click(cx, "session-menu-rename");
    // What tells an unavailable item from an enabled one whose open was refused: the enabled one closes the menu.
    assert!(
        drawn(cx, "session-menu"),
        "the unavailable Rename ignored the click; the menu is still open"
    );
    assert!(!drawn(cx, "rename"));
    assert_eq!(sent(&mut fake), []);
}

/// Check the whole spoken or hovered help, including the separate paragraph that must survive a skipped question.
pub(crate) fn with_cleanup_warning(words: &str) -> String {
    format!("{words}\n\nThis action can stop background jobs even after the agent or shell exits.")
}

/// An exited session without tabs goes straight to Delete. Its menu must explain what can still stop
/// before the click, even when confirmations are on.
#[gpui::test]
fn an_ended_sessions_delete_warns_about_background_jobs_before_the_click(cx: &mut TestAppContext) {
    use super::host_rail::tests::hover_help;
    let (mut fake, cx) = open_main(
        cx,
        plain_snapshot(&[(session("a"), 0), (ended("b"), 0)], false),
    );
    deletes(&mut fake);
    test_support::click(cx, "session-menu-b");
    assert_eq!(
        hover_help(cx, "session-menu-delete").as_deref(),
        Some(with_cleanup_warning("Remove this session").as_str())
    );
    test_support::click(cx, "session-menu-delete");
    assert_eq!(deletes(&mut fake).len(), 1);
    assert!(!drawn(cx, "prompt"));
}

/// Both shortcuts act on the open session. Its Rename needs only a chip, and its Delete can show one when the
/// menu and the shortcut both ask. An ordinarily exited session without tabs has no Delete chip unless the preference
/// makes both commands proceed without asking.
#[gpui::test]
fn the_open_rows_menu_names_only_shortcuts_that_do_the_same_thing(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(
        cx,
        snapshot(
            &[(session("a"), 0), (ended("b"), 0), (ended("c"), 2)],
            false,
        ),
    );
    assert_eq!(selected(cx).as_deref(), Some("a"), "the premise: a is open");
    deletes(&mut fake);

    test_support::click(cx, "session-menu-a");
    assert_menu_shortcuts(cx, true, true);
    let rename = test_support::center(cx, "session-menu-rename");
    cx.simulate_mouse_move(rename, None, Modifiers::none());
    test_support::advance(cx, layers::HOVER_DELAY);
    let help = cx.update(|window, cx| layers::shown_tooltip(window, cx).unwrap().text.to_string());
    assert_eq!(help, "Rename: give this session a new title");
    test_support::keys(cx, "escape escape");

    test_support::click(cx, "session-menu-c");
    assert_menu_shortcuts(cx, false, false);
    test_support::keys(cx, "escape");

    test_support::click(cx, "session-row-b");
    assert_eq!(
        selected(cx).as_deref(),
        Some("b"),
        "the ended session without tabs opened"
    );
    test_support::click(cx, "session-menu-b");
    assert_menu_shortcuts(cx, true, false);
    test_support::keys(cx, "escape");

    test_support::click(cx, "session-row-c");
    assert_eq!(
        selected(cx).as_deref(),
        Some("c"),
        "the ended session with tabs opened"
    );
    test_support::click(cx, "session-menu-c");
    assert_menu_shortcuts(cx, true, true);
}

/// Check each command's own paint record so a missing chip cannot pass because the command was absent.
fn assert_menu_shortcuts(cx: &mut VisualTestContext, rename: bool, delete: bool) {
    let nodes = frame(cx);
    for (id, label, shortcut, expected) in [
        (
            "session-menu-rename",
            "Rename",
            RENAME_SESSION_SHORTCUT_NAME,
            rename,
        ),
        (
            "session-menu-delete",
            "Delete",
            DELETE_SESSION_SHORTCUT_NAME,
            delete,
        ),
    ] {
        let texts = texts_within(&nodes, id);
        assert!(
            texts.iter().any(|text| text.text == label),
            "the premise: {label} was drawn"
        );
        assert_eq!(
            texts.iter().any(|text| text.text == shortcut),
            expected,
            "{label}'s shortcut"
        );
    }
}

// ---- The question and the request ----------------------------------------------------------------------------------

/// R-YNKQ8: "from a row's menu, Delete then Enter deletes", and a live session's question says
/// it kills the agent, quotes the title on a line of its own and, for a managed checkout, says what happens to it. A
/// click on the question's empty space keeps focus on Confirm (R-K8WN2 gives the row Delete question that rule), so the
/// Enter after it still answers what the user was looking at. Specified, by keys after the menu opens: Up to Delete
/// (wrapping from Rename to the last command) and Enter asks with focus on Confirm and sends nothing, the question
/// standing beside the row (right of its menu button, as the old app turned the menu into the question); its lines are
/// the consequence, the quoted title and the checkout line; a click on the question's empty space leaves focus on
/// Confirm. Enter sends the Delete guarded against new tabs and closes the question.
#[gpui::test]
fn delete_then_enter_asks_about_a_live_session_and_enter_deletes_it(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0)], false));
    deletes(&mut fake);
    test_support::click(cx, "session-menu-a");
    test_support::keys(cx, "up");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-delete"),
        "the premise: Up from the first command reaches Delete"
    );
    test_support::keys(cx, "enter");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    let (question, button) = (
        test_support::bounds(cx, "prompt"),
        test_support::bounds(cx, "session-menu-a"),
    );
    assert!(
        question.left() > button.right(),
        "asked beside the row, from the anchor its menu opened on: {question:?} right of {button:?}"
    );
    let texts = painted(&frame(cx));
    for line in [
        "Still running — deleting kills the agent:",
        "The managed checkout stays while another session uses it. When its last session is deleted, its folder \
         moves to the trash; no files are deleted.",
    ] {
        assert!(texts.iter().any(|text| text == line), "{line}: {texts:?}");
    }
    assert_eq!(
        label_of(cx, "session-delete-title-a").as_deref(),
        Some("\"a\"")
    );
    assert_eq!(deletes(&mut fake), []);

    // Inside the question's 8-pixel padding: empty space.
    let corner = test_support::bounds(cx, "prompt").origin;
    cx.simulate_click(
        gpui::point(corner.x + gpui::px(3.), corner.y + gpui::px(3.)),
        Modifiers::none(),
    );
    test_support::check(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    test_support::keys(cx, "enter");
    assert_eq!(
        paths(&deletes(&mut fake)),
        ["/api/sessions/a?refuse_if_tabs_open=true"]
    );
    assert!(!any_layer(cx));
}

/// A session title is host text with no length limit, and the row's Delete question quotes it whole, wrapping rather
/// than cutting it (a recorded deviation in `prompt.rs`). The question must still say what Delete does and still be
/// answerable by pointer, or a long enough title would hide Cancel and Confirm below the window. The old
/// `terminal.spec.ts` case "a legal multi-KB, unbroken title keeps the consequence text intact and clips only the
/// title, without disturbing the confirm/cancel buttons" (reference commit `24bc0580`) pinned it. The prompt's own
/// height cap and its scrolling are pinned with a question built by hand, by
/// `prompt_tests::an_anchored_question_quoting_a_huge_title_keeps_its_answers_in_the_window`; this pins the real row's
/// question on that cap. Specified, in a window of the app's minimum size, for a running session whose title is 20,000
/// characters with no spaces: Delete chosen from its menu by keys asks with a quoted title taller than the window and
/// drawn clipped inside the question; the question, Cancel and Confirm lie inside the window; the consequence line and
/// the checkout's line are painted whole; nothing is sent until a click on Confirm sends the one Delete. Delete is
/// chosen by keys because, without the row menu's height fix (#4025), a row menu at the minimum window size runs past
/// the window's bottom, where Delete takes no click; the keys reach it either way.
#[gpui::test]
fn a_huge_title_leaves_the_delete_questions_words_and_answers_whole(cx: &mut TestAppContext) {
    use crate::host_text::tests::painted_words;

    /// The text painted inside the question whose words (isolates aside) hold `words`, which must be there. Only
    /// the question's own texts count: the row, the header and the details bar draw the same title too.
    fn painted_text(nodes: &[gpui::DriverNode], words: &str) -> gpui::DriverText {
        let texts = texts_within(nodes, "prompt");
        match texts
            .into_iter()
            .find(|painted| painted_words(&painted.text).contains(words))
        {
            Some(painted) => painted,
            None => panic!(
                "{}… was not painted in the question",
                words.chars().take(40).collect::<String>()
            ),
        }
    }

    let title = "x".repeat(20_000);
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a").title(&title), 0)], false));
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    test_support::settle(cx);
    deletes(&mut fake);
    // Delete is chosen by keys, as `delete_then_enter_asks_about_a_live_session_and_enter_deletes_it` chooses it: this
    // test is about the question, and what the pointer can reach inside the menu is the menu's tests' concern.
    test_support::click(cx, "session-menu-a");
    test_support::keys(cx, "up");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-delete"),
        "the premise: Up from the first command reaches Delete"
    );
    test_support::keys(cx, "enter");
    assert!(drawn(cx, "prompt"), "the premise: a's question is open");

    let shown = gpui::Bounds::new(
        gpui::point(px(0.), px(0.)),
        cx.update(|window, _| window.viewport_size()),
    );
    let question = test_support::bounds(cx, "prompt");
    let nodes = frame(cx);
    let quoted = painted_text(&nodes, &title);
    assert!(
        quoted.bounds.size.height > shown.size.height,
        "the premise: the quoted title is taller than the window"
    );
    assert!(
        quoted.visible_bounds.size.height < quoted.bounds.size.height
            && quoted.visible_bounds.is_contained_within(&question),
        "the title is clipped inside the question: {:?} in {question:?}",
        quoted.visible_bounds
    );
    for control in ["prompt", "prompt-cancel", "prompt-confirm"] {
        let at = test_support::bounds(cx, control);
        assert!(
            at.is_contained_within(&shown),
            "{control} lies inside the window: {at:?}"
        );
    }
    for whole in [
        "Still running — deleting kills the agent:",
        super::delete::MANAGED_CHECKOUT,
    ] {
        let painted = painted_text(&nodes, whole);
        assert_eq!(
            painted.visible_bounds, painted.bounds,
            "{whole:?} is painted whole"
        );
    }
    assert_eq!(deletes(&mut fake), [], "nothing is sent before the answer");
    test_support::click(cx, "prompt-confirm");
    assert_eq!(
        paths(&deletes(&mut fake)),
        ["/api/sessions/a?refuse_if_tabs_open=true"]
    );
}

/// The precondition is what makes a stale row safe: R-9BG71 has the supervisor refuse a Delete when the session has
/// more alive than the click showed. The old app's `delete-precondition.spec.ts` pinned three cases, and its
/// `terminal.spec.ts` three more (reference commit `24bc0580`): an unknown status confirms first with words that admit
/// the uncertainty. A running or unknown agent without tabs asks about the agent alone
/// and sends `refuse_if_tabs_open`. An ended agent with tabs asks about them and sends `only_if_agent_ended`.
/// Exited, interrupted and failed-to-start agents without tabs send `only_if_nothing_alive`. Of those three only
/// interruption asks, since the user could lose the chance to resume.
#[gpui::test]
fn each_delete_carries_the_precondition_of_what_its_row_showed(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(
        cx,
        snapshot(
            &[
                (session("a"), 0),
                (ended("b"), 2),
                (ended("c"), 0),
                (session("d").status(json!({"state": "unknown"})), 0),
                (session("e").status(json!({"state": "interrupted"})), 0),
                (
                    session("f").status(json!({"state": "error", "detail": "cannot launch"})),
                    0,
                ),
            ],
            false,
        ),
    );
    deletes(&mut fake);

    choose_delete(cx, "session-menu-a");
    assert!(any_layer(cx), "a running session asks");
    test_support::click(cx, "prompt-confirm");
    choose_delete(cx, "session-menu-b");
    assert!(
        painted(&frame(cx)).iter().any(|text| text
            == "2 terminal tabs are still open — deleting closes them and anything running inside. Deleting can stop background jobs. Delete anyway:"),
        "an ended session's tabs are what it asks about"
    );
    test_support::click(cx, "prompt-confirm");
    choose_delete(cx, "session-menu-c");
    assert!(!any_layer(cx), "nothing alive asks nothing");
    assert_eq!(
        paths(&deletes(&mut fake)),
        [
            "/api/sessions/a?refuse_if_tabs_open=true",
            "/api/sessions/b?only_if_agent_ended=true",
            "/api/sessions/c?only_if_nothing_alive=true",
        ]
    );
    choose_delete(cx, "session-menu-d");
    assert!(
        painted(&frame(cx))
            .iter()
            .any(|text| text
                == "Status unknown — the agent may still be running and will be killed:"),
        "an unknown status admits the agent may be running"
    );
    assert_eq!(
        label_of(cx, "session-delete-title-d").as_deref(),
        Some("\"d\"")
    );
    assert_eq!(deletes(&mut fake), [], "d's Delete waits for Confirm");
    test_support::click(cx, "prompt-confirm");
    choose_delete(cx, "session-menu-e");
    assert!(drawn(cx, "prompt"), "an interruption asks");
    test_support::click(cx, "prompt-confirm");
    choose_delete(cx, "session-menu-f");
    assert!(
        !any_layer(cx),
        "a session whose agent never started asks nothing"
    );
    assert_eq!(
        paths(&deletes(&mut fake)),
        [
            "/api/sessions/d?refuse_if_tabs_open=true",
            "/api/sessions/e?only_if_nothing_alive=true",
            "/api/sessions/f?only_if_nothing_alive=true",
        ]
    );
}

/// A listing the helm could not read is no evidence that anything went, so the list keeps its rows
/// (`tests::a_failed_listing_keeps_its_rows_and_says_so_until_the_next_listing`), and a question about one of them
/// must stay too, or the user's answer would be lost to a transient read failure. The old `terminal.spec.ts` case "a
/// failed listing read while confirming does not clear the confirming state" (reference commit `24bc0580`) pinned it;
/// `an_open_menu_follows_its_button_through_what_the_helm_pushes` pins the same for an open menu. Specified: with b's
/// Delete question open, a pushed listing the helm could not read draws the failure line and leaves the question open;
/// the next listing read takes the line away and leaves it open too; Confirm then sends b's Delete and closes it.
#[gpui::test]
fn a_question_stays_open_and_answers_across_a_failed_listing(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    deletes(&mut fake);
    choose_delete(cx, "session-menu-b");
    assert!(drawn(cx, "prompt"), "the premise: b's question is open");

    let mut failed = listing_meta(&["a", "b"], 2, false);
    failed.availability = Availability::Unavailable {
        error: "down".into(),
    };
    for (step, meta, fails) in [
        ("the listing fails", failed, true),
        (
            "the listing is read again",
            listing_meta(&["a", "b"], 2, false),
            false,
        ),
    ] {
        fake.push(change(meta, &[], &[]));
        test_support::settle(cx);
        assert_eq!(
            label_of(cx, "session-list-error").is_some(),
            fails,
            "{step}: the premise: the failure line shows over the failed listing alone"
        );
        assert!(drawn(cx, "prompt"), "{step}: the question is still open");
    }
    assert_eq!(deletes(&mut fake), [], "nothing was sent before the answer");
    test_support::click(cx, "prompt-confirm");
    assert_eq!(
        paths(&deletes(&mut fake)),
        ["/api/sessions/b?refuse_if_tabs_open=true"]
    );
    assert!(!any_layer(cx));
}

/// R-CR7XB: with **Skip session confirmations** on, a row Delete "runs on the first click through the ordinary action
/// path, with consent from the state shown by that render". Specified: with the preference on, Delete on a running
/// session with no terminal tab opens no question and guards against any tab opened since.
#[gpui::test]
fn skipped_confirmations_delete_on_the_click_with_the_rows_guard(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0)], true));
    deletes(&mut fake);
    choose_delete(cx, "session-menu-a");
    assert!(!any_layer(cx));
    assert_eq!(
        paths(&deletes(&mut fake)),
        ["/api/sessions/a?refuse_if_tabs_open=true"]
    );
}

/// Why this matters: a session's open terminal tabs are work a single Delete ends with no undo, and the maintainer
/// wants that asked about even with **Skip session confirmations** on (R-PAD9D: "A session with an open terminal tab is
/// always asked about"). Specified: with the preference on, the row menu's Delete on a running session with one tab
/// opens the Delete question naming the tab and sends nothing; Confirm then sends the Delete with no flag, the guard of
/// the running row the question was drawn from.
#[gpui::test]
fn skipped_confirmations_still_ask_before_deleting_a_session_with_open_tabs(
    cx: &mut TestAppContext,
) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 1)], true));
    deletes(&mut fake);
    assert!(
        cx.update(|_, cx| {
            let store = crate::session::current_store(cx).unwrap();
            super::menu::skips_questions(store.read(cx).collections())
        }),
        "the premise: Skip session confirmations is on"
    );
    choose_delete(cx, "session-menu-a");
    assert!(drawn(cx, "prompt"), "open tabs ask despite the preference");
    let painted: Vec<String> = texts_within(&frame(cx), "prompt")
        .into_iter()
        .map(|text| text.text.to_string())
        .collect();
    assert!(
        painted
            .iter()
            .any(|text| text.starts_with("1 terminal tab is still open")),
        "the question names the open tab: {painted:?}"
    );
    assert_eq!(deletes(&mut fake), [], "nothing was sent before the answer");
    test_support::click(cx, "prompt-confirm");
    assert_eq!(paths(&deletes(&mut fake)), ["/api/sessions/a"]);
    assert!(!any_layer(cx));
}

/// Why this matters: a row whose last known status is unreliable shows no status, yet its agent may still be
/// working, so a skipped question would end it with nothing on the screen having said so (R-A2A3P, R-CR7XB).
/// Specified: with **Skip session confirmations** on, the row menu's Delete on such a session, and on one that is
/// also blocked and so reads as waiting, asks, says that the agent may still be running, and sends nothing; Confirm
/// then sends the Delete with the guard of the tabless row the question was drawn from.
#[gpui::test]
fn skipped_confirmations_still_ask_before_deleting_a_session_whose_status_is_lost(
    cx: &mut TestAppContext,
) {
    let rows = [
        (session("a").status_lost(), 0),
        (session("b").status_lost().blocked(), 0),
    ];
    let (mut fake, cx) = open_main(cx, snapshot(&rows, true));
    deletes(&mut fake);
    assert!(
        cx.update(|_, cx| {
            let store = crate::session::current_store(cx).unwrap();
            super::menu::skips_questions(store.read(cx).collections())
        }),
        "the premise: Skip session confirmations is on"
    );
    let waiting = cx.update(|_, cx| {
        let store = crate::session::current_store(cx).unwrap();
        let collections = store.read(cx).collections();
        ["a", "b"].map(|key| {
            let row = collections.get::<SessionRow>(key).unwrap();
            row.effectively_waiting()
        })
    });
    assert_eq!(
        waiting,
        [false, true],
        "the premise: only b reads as waiting"
    );
    for (menu, path) in [
        ("session-menu-a", "/api/sessions/a?refuse_if_tabs_open=true"),
        ("session-menu-b", "/api/sessions/b?refuse_if_tabs_open=true"),
    ] {
        choose_delete(cx, menu);
        assert!(drawn(cx, "prompt"), "{menu}: asks despite the preference");
        assert!(
            texts_within(&frame(cx), "prompt")
                .iter()
                .any(|text| text.text.as_ref()
                    == "Status unknown — the agent may still be running and will be killed:"),
            "{menu}: the question says what the row could not"
        );
        assert_eq!(deletes(&mut fake), [], "{menu}: nothing before the answer");
        test_support::click(cx, "prompt-confirm");
        assert_eq!(paths(&deletes(&mut fake)), [path]);
        assert!(!any_layer(cx), "{menu}");
    }
}

/// Why this matters: after a supervisor restart, a session whose last status the helm does not have shows none until new
/// evidence arrives (R-A2A3P). Asking then would bring the question back for sessions that are fine, for people who
/// turned it off. Specified: with **Skip session confirmations** on, the row menu's Delete of a session still waiting
/// for its first status, and of a directly integrated agent that shows Error, sends one Delete at once and opens
/// nothing.
#[gpui::test]
fn skipped_confirmations_do_not_ask_about_a_passing_unknown_or_an_error(cx: &mut TestAppContext) {
    let run = "ab".repeat(16);
    let rows = [
        (session("a").status(json!({"state": "unknown"})), 0),
        (session("b").failed_direct(&run), 0),
    ];
    let (mut fake, cx) = open_main(cx, snapshot(&rows, true));
    deletes(&mut fake);
    choose_delete(cx, "session-menu-a");
    assert!(!any_layer(cx), "a passing unknown asks nothing");
    assert_eq!(
        paths(&deletes(&mut fake)),
        ["/api/sessions/a?refuse_if_tabs_open=true"]
    );
    choose_delete(cx, "session-menu-b");
    assert!(!any_layer(cx), "an Error asks nothing");
    let sent = deletes(&mut fake);
    let [(_, path)] = &sent[..] else {
        panic!("one Delete was sent, not {}", sent.len());
    };
    assert!(
        path.starts_with("/api/sessions/b?") && path.contains(&run),
        "{path}"
    );
}

/// Activity and presentation hints can arrive between any two frames. Keep the menu's items
/// unchanged, including Pin versus Unpin and Mark read versus Mark unread (R-2805S).
pub(crate) fn background_update() -> Fixture {
    session("a")
        .activity(200)
        .seen(Some(200))
        .marked(200)
        .notifications(json!([{"seq": 1, "at": 200, "text": "Notice"}]), 1)
        .blocked()
        .screen_yolo()
}

/// Click after the push has installed fresh listeners but before presenting that frame.
/// The ordinary click helper presents first and would mask a discarded action snapshot.
pub(crate) fn click_after_background_update(
    fake: &mut FakeHelm,
    cx: &mut VisualTestContext,
    control: &'static str,
    update: Fixture,
) {
    test_support::show_next_frame(cx);
    let at = test_support::center(cx, control);
    push(fake, &["a"], &[(update, 0)], cx);
    test_support::redraw(cx);
    assert_eq!(test_support::center(cx, control), at, "{control} moved");
    cx.simulate_click(at, Modifiers::none());
    test_support::settle(cx);
}

/// A pin's position can change without changing any command. Delete still acts on the
/// original running, tabless row through that update and new output.
#[gpui::test]
fn background_updates_keep_the_shown_menu_delete(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a").pinned(1), 0)], true));
    deletes(&mut fake);
    test_support::click(cx, "session-menu-a");
    click_after_background_update(
        &mut fake,
        cx,
        "session-menu-delete",
        background_update().pinned(2),
    );
    assert_eq!(
        paths(&deletes(&mut fake)),
        ["/api/sessions/a?refuse_if_tabs_open=true"]
    );
}

/// Each change alone needs another presentation, even where the words are identical.
/// Use a constant offer so a change of availability cannot hide a missing comparison.
#[gpui::test]
fn changed_session_consent_needs_a_new_frame(cx: &mut TestAppContext) {
    use super::environment_delete::Lane;
    use super::environment_tests::{
        Provider, bash_session, environment_host, open, push_host, suspended_at,
    };
    use super::menu::Actionable;
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], false, &host);
    let run = "ab".repeat(16);
    let failed = session("a").failed_direct(&run);
    let draw = |cx: &mut VisualTestContext, fixture: Fixture| {
        cx.update(|_, cx| Actionable::drawn("a", fixture.row(), cx).unwrap())
    };
    let mut cases = Vec::new();
    for (field, first, next) in [
        ("title", session("a"), session("a").title("other")),
        ("launch", session("a"), bash_session("a")),
        ("stale", session("a"), session("a").stale()),
        ("status", session("a"), ended("a")),
        ("tabs", session("a"), session("a").tabs(1)),
        (
            "unknown",
            session("a").status(json!({"state":"unknown"})),
            session("a").status_lost(),
        ),
        (
            "failed run",
            failed.clone(),
            session("a").failed_direct(&"cd".repeat(16)),
        ),
        (
            "agent ended",
            failed,
            session("a").ended_failed_direct(&run),
        ),
    ] {
        cases.push((field, draw(cx, first), draw(cx, next)));
    }
    let current = |cx: &mut VisualTestContext| draw(cx, session("a"));
    let mut skip = current(cx);
    assert!(!skip.skips_questions);
    skip.skips_questions = true;
    cases.push(("skip", current(cx), skip));
    // The question may stay open as a child starts working. The
    // skipped Restart press may only consent for work already shown.
    let waiting = session("a").status(json!({"state": "waiting"}));
    let mut working = draw(cx, waiting.clone());
    working.row.info.has_background_work = true;
    cases.push(("background work", draw(cx, waiting), working));
    let mut unsaved = current(cx);
    unsaved.row.info.unsaved_conversation = Some("chat-123".to_owned());
    cases.push(("unsaved conversation", current(cx), unsaved));
    let mut delete = current(cx);
    let lane = &mut delete.environment_delete.as_mut().unwrap().lane;
    assert_eq!(*lane, Lane::Session);
    *lane = Lane::Whole;
    cases.push(("Delete lane", current(cx), delete));
    let first = current(cx);
    let mut next = current(cx);
    push_host(
        &mut fake,
        &environment_host(Provider::Sandbox, suspended_at(0)),
        cx,
    );
    next.environment = current(cx).environment;
    assert_ne!(first.environment, next.environment);
    cases.push(("Suspend to Resume", first, next));
    for (field, first, next) in cases {
        let mut frame = crate::prompt::ActionFrame::default();
        let before = cx
            .update(|window, _| frame.capture_with(first, (), Actionable::same_presented, window));
        test_support::show_next_frame(cx);
        assert!(before.shown().is_some());
        let after =
            cx.update(|window, _| frame.capture_with(next, (), Actionable::same_presented, window));
        assert!(after.shown().is_none(), "{field}");
        test_support::show_next_frame(cx);
        assert!(after.shown().is_some(), "{field}");
    }
}

/// The row menu can keep Stop under the pointer even as its guards change. Only a fresh
/// click after the first tab appears can authorize closing it without a question.
#[gpui::test]
fn a_held_menu_stop_cannot_close_the_first_tab(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, plain_snapshot(&[(session("a"), 0)], true));
    test_support::click(cx, "session-menu-a");
    hold_stop_across_first_tab(&mut fake, cx, "session-menu-stop");
}

/// Exercise the same race in the menu and header. Present the new frame before releasing,
/// since a release before presentation would already fail the ordinary shown-frame check.
pub(crate) fn hold_stop_across_first_tab(
    fake: &mut FakeHelm,
    cx: &mut VisualTestContext,
    button: &'static str,
) {
    let tabs = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let store = session::current_store(cx).unwrap();
            let collections = store.read(cx).collections();
            assert!(super::menu::skips_questions(collections));
            collections.get::<SessionRow>("a").unwrap().info.tabs.len()
        })
    };
    let stops = |fake: &mut FakeHelm| {
        sent(fake)
            .into_iter()
            .filter(|(path, _)| path.ends_with("/stop"))
            .collect::<Vec<_>>()
    };
    test_support::show_next_frame(cx);
    assert_eq!(tabs(cx), 0);
    let at = test_support::center(cx, button);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    push(fake, &["a"], &[(session("a"), 1)], cx);
    test_support::show_next_frame(cx);
    assert_eq!(tabs(cx), 1);
    assert!(test_support::bounds(cx, button).contains(&at));
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    test_support::settle(cx);
    assert!(stops(fake).is_empty());
    assert!(!drawn(cx, "prompt"));

    test_support::click(cx, button);
    assert_eq!(
        stops(fake),
        [(
            "/api/sessions/a/stop".into(),
            json!({
                "refuse_if_tabs_open": false,
                "refuse_if_agent_running": false,
                "refuse_if_working": false,
            })
        )]
    );
}

/// An unseen restart cannot widen a skipped Delete's consent. The request uses the guard of the ended,
/// tabless row that was on screen when the menu's Delete was pressed.
#[gpui::test]
fn skipped_delete_keeps_the_shown_guard_after_an_agent_restarts(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(ended("a"), 0)], true));
    deletes(&mut fake);
    test_support::click(cx, "session-menu-a");
    assert_menu_shortcuts(cx, true, true);
    test_support::show_next_frame(cx);
    let at = test_support::center(cx, "session-menu-delete");
    let live = change(listing_meta(&["a"], 1, false), &[session("a")], &[]);
    let live = farhelm_helm_client::collections::decode_changes(live).unwrap();
    cx.update(|window, cx| {
        let store = session::current_store(cx).unwrap();
        let old = store.read(cx).collections().get::<SessionRow>("a").unwrap();
        assert!(old.info.status.has_ended() && old.info.tabs.is_empty());
        store.update(cx, |store, cx| store.apply(&live, cx));
        let row = store.read(cx).collections().get::<SessionRow>("a").unwrap();
        assert!(!row.info.status.has_ended());
        test_support::click_before_redraw(at, window, cx);
    });
    let sent = deletes(&mut fake);
    assert_eq!(paths(&sent), ["/api/sessions/a?only_if_nothing_alive=true"]);
}

/// The process behind a displayed Error can be replaced by another failed process without changing a word in
/// the menu. Skipping confirmation must send the original run and no-tabs guard through that race.
#[gpui::test]
fn skipped_delete_keeps_the_failed_run_after_an_unseen_restart(cx: &mut TestAppContext) {
    let first = "ab".repeat(16);
    let second = "cd".repeat(16);
    let (mut fake, cx) = open_main(
        cx,
        snapshot(&[(session("a").failed_direct(&first), 0)], true),
    );
    deletes(&mut fake);
    test_support::click(cx, "session-menu-a");
    test_support::show_next_frame(cx);
    let at = test_support::center(cx, "session-menu-delete");
    let live = change(
        listing_meta(&["a"], 1, false),
        &[session("a").failed_direct(&second)],
        &[],
    );
    let live = farhelm_helm_client::collections::decode_changes(live).unwrap();
    cx.update(|window, cx| {
        let store = session::current_store(cx).unwrap();
        let row = store.read(cx).collections().get::<SessionRow>("a").unwrap();
        assert_eq!(
            row.info.failed_run_guard(),
            Some(farhelm_proto::FailedRun::Id([0xab; 16]))
        );
        store.update(cx, |store, cx| store.apply(&live, cx));
        let row = store.read(cx).collections().get::<SessionRow>("a").unwrap();
        assert_eq!(
            row.info.failed_run_guard(),
            Some(farhelm_proto::FailedRun::Id([0xcd; 16]))
        );
        test_support::click_before_redraw(at, window, cx);
    });
    assert_eq!(
        paths(&deletes(&mut fake)),
        [format!(
            "/api/sessions/a?refuse_if_tabs_open=true&failed_run={first}"
        )]
    );
}

/// The prompt's guarantee at the real question (R-CYFE7): the answer acts on what the question showed, and only the
/// first answer runs, even when the session changes under the open question and both answers land before a redraw.
/// While each question is open the agent exits and a tab appears. Cancel then Confirm on a sends nothing.
/// Confirm then Cancel on b authorizes stopping the agent and still refuses to close the new tab.
///
/// At this real question the second click finds the question closed and its view already released, which is what
/// stops it here; the prompt's own first-answer guard, which matters when both answers reach a prompt that is still
/// alive, is tested by `prompt_tests::a_confirmation_acts_only_on_what_it_showed` (a hand mutant that removed the
/// guard failed only that test).
#[gpui::test]
fn a_question_answers_once_for_what_it_showed_even_after_the_session_changed(
    cx: &mut TestAppContext,
) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    deletes(&mut fake);

    for (key, button, order, expected) in [
        (
            "a",
            "session-menu-a",
            ["prompt-cancel", "prompt-confirm"],
            vec![],
        ),
        (
            "b",
            "session-menu-b",
            ["prompt-confirm", "prompt-cancel"],
            vec!["/api/sessions/b?refuse_if_tabs_open=true"],
        ),
    ] {
        choose_delete(cx, button);
        assert!(any_layer(cx), "the premise: {key}'s question is open");
        assert!(
            painted(&frame(cx))
                .iter()
                .any(|text| text == "Still running — deleting kills the agent:")
        );
        // Confirm waits for the question to be on screen (R-45WFZ), and the raw clicks below show no frame.
        test_support::show_next_frame(cx);
        push(&mut fake, &["a", "b"], &[(ended(key), 1)], cx);
        cx.update(|_, cx| {
            let store = session::current_store(cx).unwrap();
            let row = store.read(cx).collections().get::<SessionRow>(key).unwrap();
            assert!(row.info.status.has_ended());
            assert_eq!(row.info.tabs.len(), 1, "the new tab is in the live listing");
        });
        assert!(any_layer(cx), "{key}: an ended session is not gone");
        let points = [
            test_support::center(cx, order[0]),
            test_support::center(cx, order[1]),
        ];
        cx.update(|window, cx| {
            for at in points {
                for event in click_at(at) {
                    window.dispatch_event(event, cx);
                }
            }
        });
        test_support::settle(cx);
        assert_eq!(paths(&deletes(&mut fake)), expected, "{key}: {order:?}");
        assert!(!any_layer(cx), "{key}: the question closed");
    }
}

/// R-DEXZZ: an open lifecycle confirmation refuses another lifecycle action on that session, and the row's button must
/// not reopen a menu over its own question. Specified: with a's question open, clicking a's menu button leaves the
/// question open, opens no menu and sends nothing.
#[gpui::test]
fn the_menu_button_is_inert_while_its_question_is_open(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0)], false));
    deletes(&mut fake);
    choose_delete(cx, "session-menu-a");
    assert!(drawn(cx, "prompt"), "the premise: the question is open");

    test_support::click(cx, "session-menu-a");
    test_support::redraw(cx);
    assert!(drawn(cx, "prompt"));
    assert!(!drawn(cx, "session-menu"));
    assert_eq!(sent(&mut fake), []);
}

// ---- A pending and a refused Delete --------------------------------------------------------------------------------

/// R-GDF5Z: while a Delete runs the row shows "a spinner and what is happening in place of its title", and R-DEXZZ: the
/// session's own competing actions are refused, other sessions act normally, and opening the session remains possible,
/// including while its Delete is pending. The old row hid its title meanwhile and kept it for assistive technology.
/// Specified: with a's Delete sent and unanswered, a's row paints "Stopping agent…" and not its title, which stays its
/// open control's accessible name; a's menu Delete does nothing, not even close the menu; b's menu still asks; clicking
/// a's row opens a, and the Delete shortcut over it asks nothing; no second Delete is sent.
#[gpui::test]
fn a_pending_delete_shows_on_its_row_refuses_another_and_leaves_the_rest_alone(
    cx: &mut TestAppContext,
) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("b"), 0), (session("a"), 0)], false));
    assert_eq!(selected(cx).as_deref(), Some("b"), "the premise: b is open");
    deletes(&mut fake);
    choose_delete(cx, "session-menu-a");
    test_support::click(cx, "prompt-confirm");
    assert_eq!(
        paths(&deletes(&mut fake)),
        ["/api/sessions/a?refuse_if_tabs_open=true"]
    );

    let texts = painted(&frame(cx));
    assert!(texts.iter().any(|text| text == "Stopping agent…"));
    assert!(!texts.iter().any(|text| text == "a"), "the title gives way");
    assert_eq!(label_of(cx, "session-row-a").as_deref(), Some("a"));
    choose_delete(cx, "session-menu-a");
    assert!(!drawn(cx, "prompt"), "a's own Delete is refused");
    assert!(
        drawn(cx, "session-menu"),
        "and is not even taken: its menu stays open"
    );
    test_support::keys(cx, "escape");

    choose_delete(cx, "session-menu-b");
    assert!(drawn(cx, "prompt"), "b's Delete still asks");
    test_support::click(cx, "prompt-cancel");

    test_support::click(cx, "session-row-a");
    assert_eq!(selected(cx).as_deref(), Some("a"));
    test_support::keys(cx, DELETE_CHORD);
    assert!(!drawn(cx, "prompt"), "nor does the shortcut ask about it");
    // The writes for opening a are behind a's unanswered Delete, so they are read, not answered.
    assert!(
        sent(&mut fake)
            .iter()
            .all(|(path, _)| !path.starts_with("/api/sessions/a?") && path != "/api/sessions/a"),
        "no second Delete"
    );
}

/// R-DEXZZ: a pending request refuses another lifecycle action, whatever the request: a session being renamed is not
/// deleted under it, which would also make the Delete's Confirm send nothing (the operation store refuses a second
/// request). Specified: with a Rename of a sent and unanswered, a's menu Delete opens nothing and leaves the menu open,
/// and the shortcut over the open session a asks nothing; no Delete is sent.
#[gpui::test]
fn any_pending_request_refuses_the_rows_delete(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0)], false));
    deletes(&mut fake);
    cx.update(|_, cx| {
        let operations = session::current_operations(cx).unwrap();
        let rename = super::rename::command("a", "renamed").unwrap();
        operations.update(cx, |operations, cx| {
            operations
                .start(&OpKey::session("a"), rename, cx, |_, _| {})
                .unwrap()
        });
    });
    assert!(
        sent(&mut fake)
            .iter()
            .any(|(path, _)| path == "/api/sessions/a/rename"),
        "the premise: a's Rename is in flight"
    );

    choose_delete(cx, "session-menu-a");
    assert!(!drawn(cx, "prompt"));
    assert!(
        drawn(cx, "session-menu"),
        "Delete is unavailable in the menu"
    );
    test_support::keys(cx, "escape");
    test_support::keys(cx, DELETE_CHORD);
    assert!(!drawn(cx, "prompt"));
    assert_eq!(sent(&mut fake), []);
}

/// R-FYHV7: "a failure or partial result shows on the source row", and the operation store keeps it until the next
/// operation on that session starts. Specified: a refused Delete paints the helm's words on the row and takes the
/// spinner away; they stay through an unrelated pushed change; a new Delete of the row asks again and, once confirmed,
/// the words are gone and the spinner is back.
#[gpui::test]
fn a_refusal_shows_on_the_row_until_the_next_delete_starts(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    deletes(&mut fake);
    choose_delete(cx, "session-menu-a");
    test_support::click(cx, "prompt-confirm");
    let [(id, _)] = deletes(&mut fake)[..] else {
        panic!("one Delete was sent");
    };
    fake.reply(id, 409, Some(json!("the agent is busy")));
    test_support::settle(cx);
    let texts = painted(&frame(cx));
    assert!(texts.iter().any(|text| text == "the agent is busy"));
    assert!(!texts.iter().any(|text| text == "Stopping agent…"));

    push(
        &mut fake,
        &["a", "b"],
        &[(session("b").title("renamed"), 0)],
        cx,
    );
    assert!(
        painted(&frame(cx))
            .iter()
            .any(|text| text == "the agent is busy")
    );

    choose_delete(cx, "session-menu-a");
    assert!(drawn(cx, "prompt"), "a refused Delete asks again");
    test_support::click(cx, "prompt-confirm");
    let texts = painted(&frame(cx));
    assert!(!texts.iter().any(|text| text == "the agent is busy"));
    assert!(texts.iter().any(|text| text == "Stopping agent…"));
}

// ---- A refused Delete of one session -------------------------------------------------------------------------------

/// Check the entire query. In particular, no failed-run or tab check may travel with the user's new consent.
fn one_delete(fake: &mut FakeHelm, expected: &str) -> u64 {
    let requests = deletes(fake);
    assert_eq!(paths(&requests), [expected]);
    requests[0].0
}

/// Give both markers the same words so no test can pass by recognizing a supervisor's prose.
fn refuse_delete(fake: &mut FakeHelm, id: u64, marker: HelmMarker, cx: &mut VisualTestContext) {
    assert!(!any_layer(cx), "the initial question has closed");
    fake.reply_marked(id, 409, vec![marker], Some(json!("check this record")));
    test_support::settle(cx);
}

/// The original question may have been skipped, but neither override is covered by that choice. A failed run
/// also gives us two guards to lose on confirmation. The typed refusal alone decides whether to skip records.
/// Even if the supervisor discovers a different problem on that attempt, there is no third question.
#[gpui::test]
fn a_refused_row_delete_warns_once_and_sends_only_the_confirmed_override(cx: &mut TestAppContext) {
    use HelmMarker::{DeleteConfirmForce, DeleteConfirmUnconditional};
    let run = "ab".repeat(16);
    for skip in [false, true] {
        for (marker, path) in [
            (
                DeleteConfirmForce,
                "/api/sessions/a?force_damaged_records=true",
            ),
            (DeleteConfirmUnconditional, "/api/sessions/a"),
        ] {
            let (mut fake, cx) =
                open_main(cx, snapshot(&[(session("a").failed_direct(&run), 0)], skip));
            deletes(&mut fake);
            choose_delete(cx, "session-menu-a");
            assert_eq!(drawn(cx, "prompt"), !skip);
            if !skip {
                test_support::click(cx, "prompt-confirm");
            }
            let id = one_delete(
                &mut fake,
                &format!("/api/sessions/a?refuse_if_tabs_open=true&failed_run={run}"),
            );
            refuse_delete(&mut fake, id, marker, cx);
            assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
            assert_eq!(
                label_of(cx, "prompt-confirm").as_deref(),
                Some("Delete anyway")
            );
            assert_eq!(
                label_of(cx, "session-outcome-a").as_deref(),
                Some("check this record")
            );
            assert!(
                test_support::bounds(cx, "prompt").left()
                    > test_support::bounds(cx, "session-menu-a").right()
            );
            let lines = texts_within(&frame(cx), "prompt");
            let warning = &lines[0].text;
            if marker == DeleteConfirmForce {
                assert!(
                    warning.contains("stops any tracked agent or shell"),
                    "{warning}"
                );
                assert!(
                    warning.contains("closes all tracked terminal tabs"),
                    "{warning}"
                );
                assert!(warning.contains("can't read a saved launch record"));
                assert!(warning.contains("untracked shell or host process may keep running"));
            } else {
                assert!(
                    warning.contains("stops any running agent or shell"),
                    "{warning}"
                );
                assert!(
                    warning.contains("closes all open terminal tabs"),
                    "{warning}"
                );
                assert!(warning.contains("can't verify what's still running"));
                assert!(!warning.contains("host"), "{warning}");
            }
            assert!(
                lines
                    .iter()
                    .any(|line| line.text.as_ref() == super::delete::MANAGED_CHECKOUT)
            );
            assert_eq!(deletes(&mut fake), []);
            test_support::click(cx, "prompt-confirm");
            let id = one_delete(&mut fake, path);
            fake.reply_marked(
                id,
                409,
                vec![DeleteConfirmForce],
                Some(json!("still refused")),
            );
            test_support::settle(cx);
            assert!(!any_layer(cx));
            assert_eq!(
                label_of(cx, "session-outcome-a").as_deref(),
                Some("still refused")
            );
            assert_eq!(deletes(&mut fake), []);
        }
    }
}

/// The override, Resume warning, checkout line and quoted title share a twelve-line budget. Only the title shrinks.
/// Exercise the actual line breaks in the smallest supported window so a longer warning can't hide the target.
#[test]
fn a_force_delete_warning_leaves_the_session_title_in_view() {
    use crate::host_text::tests::painted_words;
    crate::launcher::view_tests::with_real_text_system(|cx| {
        for interrupted in [false, true] {
            let row = if interrupted {
                session("a").status(json!({"state": "interrupted"}))
            } else {
                ended("a")
            };
            let (mut fake, cx) = open_main(cx, snapshot(&[(row.title("build"), 0)], false));
            cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
            test_support::settle(cx);
            deletes(&mut fake);
            test_support::click(cx, "session-menu-a");
            test_support::keys(cx, "end");
            assert_eq!(focused_id(cx).as_deref(), Some("session-menu-delete"));
            test_support::keys(cx, "enter");
            if interrupted {
                test_support::click(cx, "prompt-confirm");
            }
            let id = one_delete(&mut fake, "/api/sessions/a?only_if_nothing_alive=true");
            refuse_delete(&mut fake, id, HelmMarker::DeleteConfirmForce, cx);
            let lines = texts_within(&frame(cx), "prompt");
            assert!(
                lines[0].text.contains("untracked shell"),
                "the anchored warning"
            );
            let title = 1 + usize::from(interrupted);
            if interrupted {
                assert_eq!(lines[1].text.as_ref(), super::delete::SHORT_RESUME_LOSS);
            }
            assert_eq!(painted_words(&lines[title].text), "\"build\"");
            assert_eq!(
                lines[title + 1].text.as_ref(),
                super::delete::MANAGED_CHECKOUT
            );
            for line in &lines[..title + 2] {
                assert_eq!(line.bounds, line.visible_bounds, "{}", line.text);
            }
        }
    });
}

/// An ended row deletes without asking. The only place that names the damaged record must survive both opening
/// the follow-up and cancelling it. Empty space leaves Enter on Cancel, and dismissal returns to the menu button.
#[gpui::test]
fn a_delete_warning_keeps_the_refusal_after_cancel(cx: &mut TestAppContext) {
    use super::environment_tests::{Provider, connected, environment_host, open};
    let mut standalone = environment_host(Provider::Sandbox, connected());
    standalone.is_session_owned = false;
    let (mut fake, cx) = open(cx, &[(ended("a"), 0)], false, &standalone);
    deletes(&mut fake);
    for dismiss in ["enter", "escape"] {
        choose_delete(cx, "session-menu-a");
        let id = one_delete(&mut fake, "/api/sessions/a?only_if_nothing_alive=true");
        assert_eq!(focused_id(cx).as_deref(), Some("session-menu-a"));
        refuse_delete(&mut fake, id, HelmMarker::DeleteConfirmForce, cx);
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
        let corner = test_support::bounds(cx, "prompt").origin;
        cx.simulate_click(corner + point(px(3.), px(3.)), Modifiers::none());
        test_support::settle(cx);
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
        test_support::keys(cx, dismiss);
        assert!(!any_layer(cx));
        assert_eq!(focused_id(cx).as_deref(), Some("session-menu-a"));
        assert_eq!(
            label_of(cx, "session-outcome-a").as_deref(),
            Some("check this record")
        );
        assert_eq!(deletes(&mut fake), []);
    }
}

/// Scrolling doesn't count as moving on. With the row out of view the warning must still be reachable and
/// identify the same target. The centered dialog paints its title, unlike the anchored prompt.
#[gpui::test]
fn a_scrolled_away_row_gets_a_centered_delete_warning(cx: &mut TestAppContext) {
    let rows: Vec<_> = "a b c d e f g h i j k l m n o p q r s t u v w x y z"
        .split_whitespace()
        .map(|key| (ended(key), 0))
        .collect();
    let (mut fake, cx) = open_main(cx, snapshot(&rows, false));
    deletes(&mut fake);
    choose_delete(cx, "session-menu-a");
    let id = one_delete(&mut fake, "/api/sessions/a?only_if_nothing_alive=true");
    super::tests::scroll_list(cx, px(2000.));
    // The list keeps the focused row drawn even outside the viewport.
    // Its position determines whether the warning can be anchored.
    let list = test_support::bounds(cx, "session-rows");
    assert!(!test_support::bounds(cx, "session-menu-a").intersects(&list));
    refuse_delete(&mut fake, id, HelmMarker::DeleteConfirmUnconditional, cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert!(
        texts_within(&frame(cx), "prompt")
            .iter()
            .any(|line| line.text.as_ref() == "Delete session")
    );
    assert_eq!(
        label_of(cx, "session-delete-title-a").as_deref(),
        Some("\"a\"")
    );
}

/// A key press after sending Delete makes the result a row message only. A batch, even one with just one
/// marked session, never offers an override. An environment session has its own recovery through Hosts.
#[gpui::test]
fn moved_on_bulk_and_environment_deletes_keep_the_refusal_without_an_override(
    cx: &mut TestAppContext,
) {
    use super::environment_tests::{Provider, connected, environment_host, registry};
    use super::marking_tests::{click_with, count, ctrl};
    for case in ["moved on", "bulk", "environment"] {
        let mut state = snapshot(&[(ended("a"), 0)], true);
        if case == "environment" {
            state.push(registry(&environment_host(Provider::Sandbox, connected())));
        }
        let (mut fake, cx) = open_main(cx, state);
        deletes(&mut fake);
        if case == "bulk" {
            click_with(cx, "session-row-a", ctrl());
            assert_eq!(count(cx).as_deref(), Some("1 marked"));
            test_support::click(cx, super::bulk::DELETE_ID);
        } else {
            choose_delete(cx, "session-menu-a");
        }
        let path = if case == "environment" {
            test_support::click(cx, "prompt-confirm");
            "/api/sessions/a?delete_environment_session=true"
        } else {
            "/api/sessions/a?only_if_nothing_alive=true"
        };
        let id = one_delete(&mut fake, path);
        if case == "moved on" {
            test_support::keys(cx, "escape");
        }
        refuse_delete(&mut fake, id, HelmMarker::DeleteConfirmForce, cx);
        assert!(!any_layer(cx), "{case}");
        assert_eq!(
            label_of(cx, "session-outcome-a").as_deref(),
            Some("check this record")
        );
        assert_eq!(deletes(&mut fake), []);
    }
}

/// A row's menu shows the session's last refusal uncut, under its commands, and the helm's words can make it taller
/// than a small window; placed by the layer manager's clamp alone, such a menu sat at the window's top and ran past its
/// bottom, out of reach. The old panel was capped to the viewport and scrolled, with the refusal inside its scroll
/// (`tests/sidebar.spec.ts`, "a retained refusal stays inside a bottom-row menu's scrolling panel", at reference commit
/// `24bc0580`, whose 120-word refusal this reuses). Specified: in a window of the app's least size, with b's Delete
/// refused in 120 words, b's reopened menu lies inside the window with focus on Rename, drawn wholly inside the menu,
/// and the refusal runs past the menu's bottom; End reaches Delete, drawn wholly inside the menu;
/// a wheel turn over the menu brings the refusal's end inside it, and
/// the menu stays where it was; with Rename scrolled out above the menu, Home focuses it and scrolls it wholly inside.
#[gpui::test]
fn a_long_refusal_scrolls_inside_a_menu_that_stays_in_a_small_window(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    let height = crate::bootstrap::MIN_WINDOW_SIZE.height;
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    test_support::settle(cx);
    deletes(&mut fake);
    // At this size the menu can clip its final command before scrolling.
    test_support::click(cx, "session-menu-b");
    test_support::keys(cx, "end");
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-delete"));
    test_support::keys(cx, "enter");
    test_support::click(cx, "prompt-confirm");
    let [(id, _)] = deletes(&mut fake)[..] else {
        panic!("one Delete was sent");
    };
    let refusal: Vec<String> = (0..120).map(|n| format!("refusal-sentinel-{n}")).collect();
    fake.reply(id, 409, Some(json!(refusal.join(" "))));
    test_support::settle(cx);

    test_support::click(cx, "session-menu-b");
    let menu = test_support::bounds(cx, "session-menu");
    assert!(
        menu.top() >= px(0.) && menu.bottom() <= height,
        "inside the window: {menu:?}"
    );
    let inside = |item: Bounds<Pixels>| menu.top() <= item.top() && item.bottom() <= menu.bottom();
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-rename"));
    assert!(inside(node_bounds(cx, "session-menu-rename")));
    let line = node_bounds(cx, "session-menu-outcome-b");
    assert!(
        line.bottom() > menu.bottom(),
        "the premise: the refusal runs past the menu: {line:?} in {menu:?}"
    );
    test_support::keys(cx, "end");
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-delete"));
    assert!(inside(node_bounds(cx, "session-menu-delete")));

    cx.simulate_mouse_move(menu.center(), None, Modifiers::none());
    cx.simulate_event(ScrollEvent {
        position: menu.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-5000.))),
        ..Default::default()
    });
    test_support::settle(cx);
    assert_eq!(test_support::bounds(cx, "session-menu"), menu);
    // The refusal alone is taller than the menu, as in the old case, so only its end can come inside.
    let line = node_bounds(cx, "session-menu-outcome-b");
    assert!(
        menu.top() < line.bottom() && line.bottom() <= menu.bottom(),
        "the refusal's end scrolled into the menu: {line:?} in {menu:?}"
    );

    let rename = node_bounds(cx, "session-menu-rename");
    assert!(
        rename.top() < menu.top(),
        "the premise: Rename scrolled out of the menu: {rename:?} in {menu:?}"
    );
    test_support::keys(cx, "home");
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-rename"));
    assert!(inside(node_bounds(cx, "session-menu-rename")));
}

/// R-Y9ZAR: automatic selection after Delete waits until every admitted Delete has settled. The helm pushes the removal
/// before it answers, so a list that picked the next session on the removal would open it while the Delete was still on
/// its way. Specified: with a open and its Delete sent, a pushed listing without a leaves nothing open; once the Delete
/// is answered, b opens and is remembered.
#[gpui::test]
fn the_next_session_opens_only_once_the_delete_has_settled(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    assert_eq!(selected(cx).as_deref(), Some("a"), "the premise: a is open");
    deletes(&mut fake);
    choose_delete(cx, "session-menu-a");
    test_support::click(cx, "prompt-confirm");
    let [(id, _)] = deletes(&mut fake)[..] else {
        panic!("one Delete was sent");
    };

    fake.push(change(listing_meta(&["b"], 1, false), &[], &["a"]));
    test_support::settle(cx);
    assert_eq!(selected(cx), None, "nothing opens while the Delete runs");

    fake.reply(id, 200, None);
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("b"));
    assert!(
        sent(&mut fake)
            .iter()
            .any(|(path, body)| path == "/api/preferences" && body["last_selected"] == "b")
    );
}

/// The old `sidebar.spec.ts` case "visit history chooses and remembers the next session after ${mode} deletion":
/// R-6B2BH has the automatic choice take "the first currently listed session" in the visit history before the
/// newest-created session, so a Delete takes the user back to where they were rather than to whatever was made last,
/// and an ended session counts, since eligibility is about being listed, not alive. The rule is unit-tested
/// (`the_automatic_choice_prefers_history_then_the_last_selection_then_the_newest`); the test above has a history of
/// one entry. Specified: with b open, an ended a made first, c made last, and the visit history b then a, b's Delete
/// from its row, once the helm removes b and answers, opens a, not c, and remembers a.
#[gpui::test]
fn after_a_delete_the_visit_history_beats_a_newer_session_and_an_ended_one_counts(
    cx: &mut TestAppContext,
) {
    let rows = [
        (session("b").created(200), 0),
        (ended("a").created(0), 0),
        (session("c").created(300), 0),
    ];
    let mut state = snapshot(&rows, false);
    state[1].entries[0].value["visit_history"] = json!(["b", "a"]);
    let (mut fake, cx) = open_main(cx, state);
    assert_eq!(selected(cx).as_deref(), Some("b"), "the premise: b is open");
    deletes(&mut fake);
    choose_delete(cx, "session-menu-b");
    test_support::click(cx, "prompt-confirm");
    let [(id, _)] = deletes(&mut fake)[..] else {
        panic!("one Delete was sent");
    };

    fake.push(change(listing_meta(&["a", "c"], 2, false), &[], &["b"]));
    fake.reply(id, 200, None);
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("a"));
    assert!(
        sent(&mut fake)
            .iter()
            .any(|(path, body)| path == "/api/preferences" && body["last_selected"] == "a")
    );
}

// ---- The Delete shortcut -------------------------------------------------------------------------------------------

/// R-X3S14: the shortcut "invokes the open session's header Delete" with its ordinary confirmation and busy rules, and
/// with no session open it does nothing; R-QZBPF: "a visible modal keeps keyboard ownership". So it asks the header's
/// question, hung under the header's Delete button, not the row's. Specified: the chord asks about the open session a,
/// below the header's Delete, with focus on Confirm and nothing sent; the chord again while the question is open
/// changes nothing; Enter deletes a.
#[gpui::test]
fn the_shortcut_asks_about_the_open_session_and_waits_while_a_question_is_open(
    cx: &mut TestAppContext,
) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    deletes(&mut fake);
    test_support::keys(cx, DELETE_CHORD);
    let button = test_support::bounds(cx, "session-header-delete");
    let question = test_support::bounds(cx, "prompt");
    assert!(
        question.top() >= button.bottom(),
        "asked below the header's Delete"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    assert_eq!(deletes(&mut fake), []);

    test_support::keys(cx, DELETE_CHORD);
    assert!(drawn(cx, "prompt"));
    assert_eq!(deletes(&mut fake), []);

    test_support::keys(cx, "enter");
    assert_eq!(
        paths(&deletes(&mut fake)),
        ["/api/sessions/a?refuse_if_tabs_open=true"]
    );
}

/// The shortcut's two quiet cases: with no session open it does nothing (and the key must still be taken, as a
/// once-per-press shortcut's must), and a menu that is open keeps the keyboard. Specified: over an empty fleet the
/// chord opens nothing and sends nothing; with b's menu open, the chord leaves the menu as the only layer and sends
/// nothing.
#[gpui::test]
fn the_shortcut_does_nothing_with_no_session_open_or_a_menu_open(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[], false));
    test_support::keys(cx, DELETE_CHORD);
    assert!(!any_layer(cx));
    assert_eq!(sent(&mut fake), []);

    fake.connect(snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    test_support::settle(cx);
    deletes(&mut fake);
    test_support::click(cx, "session-menu-b");
    test_support::keys(cx, DELETE_CHORD);
    assert!(drawn(cx, "session-menu"));
    assert!(!drawn(cx, "prompt"));
    assert_eq!(deletes(&mut fake), []);
}

/// A reboot leaves no process to stop but can leave a conversation to resume. Neither offer
/// permits the row menu to discard the session before the user answers.
#[gpui::test]
fn interrupted_rows_ask_with_or_without_resume(cx: &mut TestAppContext) {
    let rows = [
        (
            session("a")
                .status(json!({"state":"interrupted"}))
                .restart_offer("resume"),
            0,
        ),
        (
            session("b")
                .status(json!({"state":"interrupted"}))
                .restart_offer("not_captured"),
            0,
        ),
    ];
    let (mut fake, cx) = open_main(cx, snapshot(&rows, false));
    deletes(&mut fake);
    for menu in ["session-menu-a", "session-menu-b"] {
        choose_delete(cx, menu);
        assert!(texts_within(&frame(cx), "prompt").iter().any(|line| {
            line.text
                .contains("resume this interrupted session in Farhelm")
        }));
        test_support::click(cx, "prompt-cancel");
        assert!(deletes(&mut fake).is_empty());
    }
}

/// Skip still covers interruptions alone. Even then a newly live session must defeat the stale Delete.
#[gpui::test]
fn skipped_interrupted_delete_keeps_the_ended_guard(cx: &mut TestAppContext) {
    let rows = [(session("a").status(json!({"state":"interrupted"})), 0)];
    let (mut fake, cx) = open_main(cx, snapshot(&rows, true));
    deletes(&mut fake);
    choose_delete(cx, "session-menu-a");
    assert_eq!(
        paths(&deletes(&mut fake)),
        ["/api/sessions/a?only_if_nothing_alive=true"]
    );
}
