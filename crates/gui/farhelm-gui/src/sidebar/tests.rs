//! Tests of the sidebar: the app header, the width the helm stores, and the divider's drag, double-click and arrows.
//!
//! Everything is tested in the real main view over the helm client's fake, which hands the test every command the
//! window sent and lets it push preference changes and answer commands as the helm would. The fleet is empty, so the
//! only commands the window sends are the sidebar's own (with sessions listed, the selection rules write their own
//! preference too), except where the test needs a terminal or a scrolling list. Widths are read from GPUI's driver
//! record of a fresh frame, where the sidebar's column is the element drawn under `sidebar`. The layout tests use
//! the real text system.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_proto::ui_channel::{
    Collection, CollectionChanges, CollectionState, KeyedEntry, PREFERENCES_KEY, Preferences,
};
use gpui::{
    AppContext as _, Context, DriverNode, Entity, HeadlessAppContext, IntoElement, Modifiers,
    MouseButton, MouseDownEvent, MouseUpEvent, ParentElement as _, Pixels, Point, Render, Role,
    ScrollDelta, ScrollEvent, Styled as _, TestAppContext, VisualTestContext, Window, div, point,
    px, size,
};
use gpui_component::Root;
use serde_json::{Value, json};

use farhelm_proto::BUILD_VERSION;

use super::default_width;
use super::header::{version_help, wordmark};
use crate::components::{self, Button, HoverHelp};
use crate::desktop::{self, MovedApp, UpdateSource};
use crate::main_view::MainView;
use crate::session_list::tests::{listing, session};
use crate::test_support::{self, frame, meta, started};
use crate::{assets, bootstrap, focus, layers, theme};

// ---- Fixtures ------------------------------------------------------------------------------------------------------

/// The preferences entry with `width` as the stored sidebar width.
fn preferences_entry(width: Option<u32>) -> KeyedEntry {
    let preferences = Preferences {
        sidebar_width: width,
        // `welcome_seen` has been inert since the startup Welcome card was removed; fixtures keep it to avoid churn.
        welcome_seen: Some(true),
        ..Preferences::default()
    };
    KeyedEntry {
        key: PREFERENCES_KEY.into(),
        value: serde_json::to_value(preferences).unwrap(),
    }
}

/// An empty fleet with the helm storing `width` as the sidebar's width (`None`: unset).
fn snapshot(width: Option<u32>) -> Vec<CollectionState> {
    fleet(width, &[])
}

/// A fleet of `sessions`, the first of them open, with the helm storing `width` as the sidebar's width.
fn fleet(width: Option<u32>, sessions: &[&'static str]) -> Vec<CollectionState> {
    let rows: Vec<_> = sessions.iter().map(|key| session(key)).collect();
    vec![
        listing(sessions, &rows),
        CollectionState {
            collection: Collection::Preferences,
            meta: meta(&[PREFERENCES_KEY]),
            entries: vec![preferences_entry(width)],
        },
    ]
}

/// The helm pushing `width` as the stored sidebar width.
fn push_width(fake: &mut FakeHelm, width: Option<u32>) {
    fake.push(CollectionChanges {
        collection: Collection::Preferences,
        meta: meta(&[PREFERENCES_KEY]),
        upsert: vec![preferences_entry(width)],
        remove: vec![],
    });
}

/// The real main view over the fake helm, connected with an empty fleet storing `width`, in an active window.
fn open(cx: &mut TestAppContext, width: Option<u32>) -> (FakeHelm, &mut VisualTestContext) {
    open_over(cx, snapshot(width))
}

/// The real main view over the fake helm, connected with `snapshot`, in an active window.
fn open_over(
    cx: &mut TestAppContext,
    snapshot: Vec<CollectionState>,
) -> (FakeHelm, &mut VisualTestContext) {
    let (mut fake, _connection) = started(cx);
    fake.connect(snapshot);
    cx.run_until_parked();
    let (_, window) = test_support::open_view(cx, MainView::new);
    (fake, window)
}

/// The widths the window wrote since the last call, in order, failing on any other command. The commands stay
/// unanswered, as a helm that has not replied yet.
fn written(fake: &mut FakeHelm) -> Vec<u64> {
    widths(&fake.commands())
}

/// The widths `commands` write, in order, failing on a command that is not a write of the sidebar's width alone.
fn widths(commands: &[FakeCommand]) -> Vec<u64> {
    commands
        .iter()
        .map(|command| {
            assert_eq!(command.path, "/api/preferences", "only the sidebar writes");
            let body = command.body.clone().unwrap_or_default();
            match body.get("sidebar_width").and_then(Value::as_u64) {
                Some(width) if body.as_object().is_some_and(|fields| fields.len() == 1) => width,
                _ => panic!("not a sidebar width write: {body}"),
            }
        })
        .collect()
}

/// The node drawn under `id` in `nodes`.
fn node<'a>(nodes: &'a [DriverNode], id: &str) -> &'a DriverNode {
    match nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some(id))
    {
        Some(node) => node,
        None => panic!("{id} was not drawn"),
    }
}

/// The sidebar column's width in a fresh frame.
fn width(cx: &mut VisualTestContext) -> Pixels {
    node(&frame(cx), "sidebar").bounds.size.width
}

/// Where a press on the divider lands: its middle, partway down.
fn on_divider(cx: &mut VisualTestContext) -> Point<Pixels> {
    test_support::center(cx, "sidebar-divider")
}

/// Press the primary button at `at`, as the first press of a click (`click_count` 1) or the second of a double-click.
fn press(cx: &mut VisualTestContext, at: Point<Pixels>, click_count: usize) {
    cx.simulate_event(MouseDownEvent {
        position: at,
        modifiers: Modifiers::none(),
        button: MouseButton::Left,
        click_count,
        first_mouse: false,
    });
    test_support::check(cx);
}

/// Move the pointer to `at` with the primary button still held (`held`) or not.
fn move_to(cx: &mut VisualTestContext, at: Point<Pixels>, held: bool) {
    cx.simulate_mouse_move(at, held.then_some(MouseButton::Left), Modifiers::none());
    test_support::check(cx);
}

/// Release the primary button at `at`.
fn release(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_event(MouseUpEvent {
        position: at,
        modifiers: Modifiers::none(),
        button: MouseButton::Left,
        click_count: 1,
    });
    test_support::check(cx);
}

/// `at` moved `dx` pixels sideways.
fn shifted(at: Point<Pixels>, dx: f32) -> Point<Pixels> {
    point(at.x + px(dx), at.y)
}

// ---- The app header ------------------------------------------------------------------------------------------------

/// The header is the window's identity: the wordmark says which app this is, and the version says which build, which is
/// the first thing a bug report needs. Specified: the header draws an image named "farhelm" and a readout named and
/// painted as this build's version, whose hover help is what [`version_help`] says of it. The words themselves are
/// `a_window_without_an_updater_names_its_build_without_update_advice`'s.
#[gpui::test]
fn the_header_shows_the_wordmark_and_the_build_with_its_hover_help(cx: &mut TestAppContext) {
    let (_fake, cx) = open(cx, None);
    let nodes = frame(cx);
    assert!(
        nodes
            .iter()
            .all(|node| node.element_id.as_deref() != Some("app-location-warning"))
    );
    let mark = node(&nodes, "app-wordmark");
    assert_eq!(
        (mark.role, mark.label.as_deref()),
        (Some(Role::Image), Some("farhelm"))
    );
    assert_eq!(
        node(&nodes, "app-version").label.as_deref(),
        Some(BUILD_VERSION)
    );
    assert!(
        crate::session_list::tests::painted(&nodes)
            .iter()
            .any(|text| text == BUILD_VERSION),
        "the version is painted"
    );

    let readout = test_support::center(cx, "app-version");
    cx.simulate_mouse_move(readout, None, Modifiers::none());
    test_support::advance(cx, layers::HOVER_DELAY);
    let help = cx
        .update(|window, cx| layers::shown_tooltip(window, cx))
        .map(|shown| shown.text.to_string());
    assert_eq!(help, Some(version_help(BUILD_VERSION)));
}

/// Only a known installation warrants advice to use a second copy. An occupied or uncertain destination
/// needs an explicit check, and even an empty one might have changed since launch.
fn assert_location_advice(moved: MovedApp, words: &str) {
    assert!(words.contains("This copy can’t update here"));
    assert!(words.contains("Applications in your home folder"));
    assert!(words.contains("Quit"));
    match moved {
        MovedApp::Installed => {
            assert!(words.contains("another copy") && words.contains("if it’s still there"));
            assert!(!words.contains("move "));
        }
        MovedApp::Vacant | MovedApp::Uncertain => {
            assert!(
                words.contains("If there’s no Farhelm.app")
                    || words.contains("If Farhelm.app isn’t there")
            );
            assert!(
                words.contains("move this copy") && words.contains("as Farhelm.app and reopen it")
            );
            assert!(words.contains("Don’t replace anything"));
            assert_eq!(
                words.contains("check Applications"),
                moved == MovedApp::Uncertain
            );
        }
    }
}

/// A moved copy gets the recovery advice the desktop's launch check supports, both on screen and as a
/// plain accessible label. At minimum width the words wrap. Even with a full attention list above the
/// sessions they must leave room to scroll to the last row and reach the rail's controls (R-T6ZEB, R-H5R6G).
#[test]
fn a_moved_apps_warning_leaves_the_last_session_and_rail_foot_reachable() {
    use crate::hosts::tests::{host, hosts};
    use crate::session_list::host_rail::tests::old_build;

    for moved in [MovedApp::Vacant, MovedApp::Installed, MovedApp::Uncertain] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let (mut fake, _connection) = started(cx);
            cx.update(|cx| desktop::keep_updater(Some(UpdateSource::Moved(moved)), cx));
            let mut snapshot = fleet(
                Some(296),
                &[
                    "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p",
                ],
            );
            let remotes: Vec<_> = (2..12).map(|id| host(id, "ssh", old_build())).collect();
            snapshot.push(hosts(&remotes));
            fake.connect(snapshot);
            cx.run_until_parked();
            let (_, cx) = test_support::open_view(cx, MainView::new);
            cx.simulate_resize(size(px(720.), px(560.)));
            test_support::settle(cx);
            let nodes = frame(cx);
            let sidebar = node(&nodes, "sidebar").bounds;
            assert_eq!(sidebar.size.width, px(296.));
            let attention = node(&nodes, "host-attention-list").bounds;
            assert!(node(&nodes, "host-attention-row-11").bounds.top() >= attention.bottom());
            let version = node(&nodes, "app-version");
            assert_eq!(version.role, Some(Role::Label));
            assert_eq!(test_support::spoken(version), Some(BUILD_VERSION));
            assert!(nodes.iter().all(|node| !matches!(
                node.element_id.as_deref(),
                Some("app-version-check" | "app-version-toggle")
            )));

            let warning = node(&nodes, "app-location-warning");
            assert_eq!(warning.role, Some(Role::Label));
            assert!(warning.focus.is_none() && !warning.flags.click);
            let words = test_support::spoken(warning).unwrap();
            assert_location_advice(moved, words);
            let painted = nodes
                .iter()
                .flat_map(|node| &node.texts)
                .find(|line| line.text.as_ref() == words)
                .expect("accessible advice is painted");
            assert!(painted.bounds.size.height > px(32.), "the advice wraps");
            assert_eq!(painted.bounds, painted.visible_bounds);
            assert!(painted.bounds.top() >= version.bounds.bottom());
            assert!(painted.bounds.bottom() <= attention.top());

            // Virtualization draws a few rows outside the viewport. Finding a node alone wouldn't prove
            // the last session is in view. A second wheel gesture can be necessary after row measurement.
            let rows = node(&nodes, "session-rows").bounds;
            assert!(rows.top() >= attention.bottom() && rows.size.height > px(0.));
            assert!(node(&nodes, "session-row-a").bounds.top() < rows.bottom());
            assert!(
                nodes
                    .iter()
                    .all(|n| n.element_id.as_deref() != Some("session-row-p"))
            );
            let position = rows.center();
            cx.simulate_mouse_move(position, None, Modifiers::none());
            test_support::settle(cx);
            for _ in 0..3 {
                cx.simulate_event(ScrollEvent {
                    position,
                    delta: ScrollDelta::Pixels(point(px(0.), px(-100_000.))),
                    ..Default::default()
                });
                test_support::settle(cx);
            }
            let after = frame(cx);
            let last = node(&after, "session-row-p");
            assert!(
                last.bounds.top() >= rows.top() && last.bounds.bottom() <= rows.bottom(),
                "last session {:?} inside {rows:?}",
                last.bounds
            );
            assert_eq!(node(&after, "app-location-warning").bounds, warning.bounds);
            for id in [
                crate::rail_notices::BELL_ID,
                "hosts-panel-toggle",
                "app-settings-toggle",
                "app-help-toggle",
                "host-rail-toggle",
            ] {
                let control = node(&after, id);
                assert_eq!(control.bounds, control.visible_bounds, "{id}");
                assert!(
                    control.bounds.top() >= warning.bounds.bottom()
                        && control.bounds.bottom() <= sidebar.bottom(),
                    "{id}"
                );
            }
        });
    }
}

/// A window without an updater has no update to promise, so its hover says only which build it is. Specified: a release,
/// a release candidate and a dev release are each named by their version, and a development build is said to be one,
/// since its stamp names no release.
#[test]
fn a_window_without_an_updater_names_its_build_without_update_advice() {
    for release in ["1.2.3", "1.2.3-rc.1", "1.2.3-dev.1"] {
        assert_eq!(version_help(release), format!("This is Farhelm {release}."));
    }
    for development in ["0.0.0-unreleased", "0.0.0-dev.1+build"] {
        assert_eq!(
            version_help(development),
            "This is a development build of Farhelm, not a release."
        );
    }
}

/// The two wordmark files differ only in their colors, so drawing the wrong one for the ground leaves a mark that
/// vanishes into it. Specified: the dark palette draws the dark ground's file and the light palette the light one's.
#[test]
fn the_wordmark_is_the_file_for_the_appearances_ground() {
    assert_eq!(wordmark(&theme::DARK), assets::WORDMARK_DARK);
    assert_eq!(wordmark(&theme::LIGHT), assets::WORDMARK_LIGHT);
}

// ---- The stored width ----------------------------------------------------------------------------------------------

/// The width is a helm preference shared by every client (R-HMEQP), so the sidebar must draw what the
/// helm stores and follow it when the helm pushes a change, and fall back to the default where nothing is stored.
/// Specified: with nothing stored the sidebar is 396 pixels wide; a pushed 500 redraws it at 500; a pushed unset
/// returns it to 396; a pushed 9000, outside the range (which no helm sends, since it reads such a stored value back as
/// unset), draws 396 too; and drawing writes nothing. (A window opened over a stored width is the next test.)
#[gpui::test]
fn the_sidebar_draws_the_stored_width_and_follows_a_pushed_change(cx: &mut TestAppContext) {
    let (mut fake, window) = open(cx, None);
    assert_eq!(width(window), px(default_width() as f32));
    push_width(&mut fake, Some(500));
    window.run_until_parked();
    assert_eq!(width(window), px(500.));
    push_width(&mut fake, None);
    window.run_until_parked();
    assert_eq!(width(window), px(396.));
    push_width(&mut fake, Some(9000));
    window.run_until_parked();
    assert_eq!(
        width(window),
        px(396.),
        "a width outside the range is no width"
    );
    assert_eq!(
        written(&mut fake),
        Vec::<u64>::new(),
        "drawing writes nothing"
    );
}

/// A stored width is where the sidebar starts, not only where a pushed change takes it: the reset and every new window
/// draw from the snapshot alone. Specified: a window opened over a stored 600 draws the sidebar 600 pixels wide.
#[gpui::test]
fn a_window_opens_at_the_stored_width(cx: &mut TestAppContext) {
    let (_fake, window) = open(cx, Some(600));
    assert_eq!(width(window), px(600.));
}

// ---- The divider ---------------------------------------------------------------------------------------------------

/// Assistive technology and the test bridge find the divider by its role and name, and hear the width through its
/// value (the old handle's `role="separator"` with `aria-valuenow`). Specified: the divider is a splitter (AccessKit's
/// focusable separator) named "Sidebar width" whose value is the stored width, 520, and after a step 530.
#[gpui::test]
fn the_divider_is_a_named_separator_whose_value_is_the_width(cx: &mut TestAppContext) {
    let (_fake, cx) = open(cx, Some(520));
    let nodes = frame(cx);
    let divider = node(&nodes, "sidebar-divider");
    assert_eq!(divider.role, Some(Role::Splitter));
    assert_eq!(divider.label.as_deref(), Some("Sidebar width"));
    assert_eq!(divider.value.as_deref(), Some("520"));
    let at = on_divider(cx);
    press(cx, at, 1);
    release(cx, at);
    test_support::keys(cx, "right");
    assert_eq!(
        node(&frame(cx), "sidebar-divider").value.as_deref(),
        Some("530")
    );
}

/// A drag must follow the pointer on every move (the sidebar is what the user is looking at while dragging) and tell
/// the helm only the width it ended at: writing every pointer sample would flood the channel and the helm's store with
/// widths nobody chose. The width stays within the helm's range, which refuses anything outside it. Specified: from the
/// default, moves of +30 and +90 draw 426 and 486 with nothing written; the release writes 486 once and the sidebar
/// stays at 486; a second drag of +500 draws 656 and writes 656; a third of -500 draws 296 and writes 296.
#[gpui::test]
fn a_drag_follows_every_move_writes_once_and_clamps_at_both_ends(cx: &mut TestAppContext) {
    let (mut fake, cx) = open(cx, None);
    let start = on_divider(cx);
    press(cx, start, 1);
    move_to(cx, shifted(start, 30.), true);
    assert_eq!(width(cx), px(426.));
    move_to(cx, shifted(start, 90.), true);
    assert_eq!(width(cx), px(486.));
    assert_eq!(
        written(&mut fake),
        Vec::<u64>::new(),
        "nothing during the drag"
    );
    release(cx, shifted(start, 90.));
    assert_eq!(written(&mut fake), [486]);
    assert_eq!(width(cx), px(486.), "held until the helm answers");

    for (dx, clamped) in [(500., 656), (-500., 296)] {
        let start = on_divider(cx);
        press(cx, start, 1);
        move_to(cx, shifted(start, dx), true);
        assert_eq!(width(cx), px(clamped as f32));
        release(cx, shifted(start, dx));
        assert_eq!(written(&mut fake), [clamped]);
    }
}

/// A release the window never sees (made outside it, or taken by another app) must not leave the sidebar following
/// the pointer, and must still save what the user saw, as the old handle's cancelled capture kept its last width.
/// Specified: after a press and a move of +50 (446), a move with the button no longer held ends the drag: the sidebar
/// stays at 446, 446 is written once, and further moves change nothing.
#[gpui::test]
fn a_drag_whose_release_was_lost_keeps_its_last_width(cx: &mut TestAppContext) {
    let (mut fake, cx) = open(cx, None);
    let start = on_divider(cx);
    press(cx, start, 1);
    move_to(cx, shifted(start, 50.), true);
    assert_eq!(
        width(cx),
        px(446.),
        "premise: the drag is following the pointer"
    );
    move_to(cx, shifted(start, 120.), false);
    assert_eq!(width(cx), px(446.));
    assert_eq!(written(&mut fake), [446]);
    move_to(cx, shifted(start, 200.), true);
    assert_eq!(width(cx), px(446.), "the drag is over");
    assert_eq!(written(&mut fake), Vec::<u64>::new());
}

/// Double-click is the way back to the default (R-CG77E), and its first click must not count as a drag of its own.
/// Specified: over a stored 500, a press and release with no move writes nothing; the second press of a double-click
/// then draws 396 and writes 396, once.
#[gpui::test]
fn a_double_click_resets_to_the_default_and_writes_it(cx: &mut TestAppContext) {
    let (mut fake, cx) = open(cx, Some(500));
    let at = on_divider(cx);
    press(cx, at, 1);
    release(cx, at);
    assert_eq!(
        written(&mut fake),
        Vec::<u64>::new(),
        "a click that moved nothing"
    );
    press(cx, at, 2);
    release(cx, at);
    assert_eq!(width(cx), px(396.));
    assert_eq!(written(&mut fake), [396]);
}

/// The arrows are the divider's keyboard path (R-CG77E). In a roomy window each press writes,
/// so a second press before the helm answers must step from what the first one showed, not from the
/// store's older width; and the divider keeps focus, or the next press would go elsewhere. Specified: with the divider
/// focused over a stored 300, Right writes 310 and Right again 320 before any answer, the sidebar showing 320; the
/// first reply (with the helm's push of 310) leaves 320 shown; Left Left Left from there write 310, 300 and 296
/// (clamped); a stored 656 then Right writes 656; and focus is on the divider throughout.
#[gpui::test]
fn the_arrows_step_clamp_write_each_press_and_keep_focus(cx: &mut TestAppContext) {
    let (mut fake, window) = open(cx, Some(300));
    let at = on_divider(window);
    press(window, at, 1);
    release(window, at);
    assert!(
        divider_focused(window),
        "premise: the press focused the divider"
    );

    test_support::keys(window, "right");
    test_support::keys(window, "right");
    let commands = fake.commands();
    assert_eq!(widths(&commands), [310, 320]);
    assert_eq!(width(window), px(320.));
    push_width(&mut fake, Some(310));
    fake.reply(commands[0].id, 204, None);
    window.run_until_parked();
    assert_eq!(
        width(window),
        px(320.),
        "an earlier reply leaves the latest held"
    );
    push_width(&mut fake, Some(320));
    fake.reply(commands[1].id, 204, None);
    window.run_until_parked();

    test_support::keys(window, "left left left");
    let commands = fake.commands();
    assert_eq!(widths(&commands), [310, 300, 296]);
    assert!(divider_focused(window));

    push_width(&mut fake, Some(656));
    for command in &commands {
        fake.reply(command.id, 204, None);
    }
    window.run_until_parked();
    assert_eq!(
        width(window),
        px(656.),
        "premise: the helm stores 656 and nothing is held"
    );
    test_support::keys(window, "right");
    assert_eq!(written(&mut fake), [656]);
    assert!(divider_focused(window));
}

/// A refused write must not leave the sidebar at a width the helm does not hold. Specified: Right over a stored 400
/// draws 410; the helm refusing it puts the sidebar back at 400.
#[gpui::test]
fn a_refused_write_shows_what_the_helm_stores(cx: &mut TestAppContext) {
    let (mut fake, window) = open(cx, Some(400));
    let at = on_divider(window);
    press(window, at, 1);
    release(window, at);
    test_support::keys(window, "right");
    assert_eq!(width(window), px(410.));
    let commands = fake.commands();
    assert_eq!(commands.len(), 1, "premise: one write");
    fake.reply(commands[0].id, 400, Some(json!("refused")));
    window.run_until_parked();
    assert_eq!(width(window), px(400.));
}

/// The divider is split in two so that Tab meets it between the sidebar and the pane, as it met the old handle, and it
/// is a separator rather than a button, so Tab reaches it wherever Tab reaches anything: on a Mac with Keyboard
/// navigation off (the system default), plain Tab skips buttons but not the divider. Specified, with a session open
/// (its terminal in the pane), Tab reaching every control, and the divider focused: Shift+Tab goes to a control inside
/// the sidebar's column; then, with Tab reaching text fields and pop-ups only, Tab comes back to the divider (the
/// sidebar holds no text field, so a divider counted as a button would be skipped for the terminal); and Tab again goes
/// into the pane.
#[gpui::test]
fn tab_meets_the_divider_between_the_list_and_the_pane(cx: &mut TestAppContext) {
    let (_fake, cx) = open_over(cx, fleet(None, &["a"]));
    let reach = Rc::new(Cell::new(focus::TabReach::EveryControl));
    let source = reach.clone();
    cx.update(|_, cx| focus::follow_tab_reach(Rc::new(move || source.get()), cx));
    let at = on_divider(cx);
    press(cx, at, 1);
    release(cx, at);
    assert!(
        divider_focused(cx),
        "premise: the press focused the divider"
    );
    let column = node(&frame(cx), "sidebar").bounds;

    test_support::keys(cx, "shift-tab");
    let before = focused_node(cx);
    assert!(
        before.bounds.right() <= column.right()
            && before.element_id.as_deref() != Some("sidebar-divider"),
        "Shift+Tab went to the sidebar's last control: {:?}",
        before.element_id
    );
    reach.set(focus::TabReach::TextFieldsAndPopups);
    test_support::keys(cx, "tab");
    assert!(
        divider_focused(cx),
        "Tab, skipping buttons, still lands on the divider"
    );
    test_support::keys(cx, "tab");
    let after = focused_node(cx);
    assert!(
        after.bounds.left() >= column.right(),
        "Tab went on into the pane: {:?}",
        after.element_id
    );
}

/// The old handle focused itself on every press, on every platform, and a separator is no button that a Mac click
/// leaves unfocused; under the Mac rule a press on a button focuses nothing, so the divider must not depend on that
/// rule. Specified: under each click rule (a click focusing controls, as on Linux, and not, as on a Mac), with focus
/// moved off the divider by a press on the header's empty space, a press on the grip focuses the divider.
#[gpui::test]
fn a_press_on_the_grip_focuses_the_divider_under_either_click_rule(cx: &mut TestAppContext) {
    let (_fake, cx) = open(cx, None);
    for click_focuses_controls in [false, true] {
        cx.update(|_, cx| focus::set_click_focuses_controls(click_focuses_controls, cx));
        let mark = test_support::bounds(cx, "app-version");
        let empty = point(mark.left() - px(40.), mark.center().y);
        press(cx, empty, 1);
        release(cx, empty);
        assert!(!divider_focused(cx), "premise: focus is off the divider");
        let at = on_divider(cx);
        press(cx, at, 1);
        release(cx, at);
        assert!(
            divider_focused(cx),
            "click_focuses_controls: {click_focuses_controls}"
        );
    }
}

/// The old handle's own listener took the primary button only, so a right or middle press went to WebKit, which
/// focuses a focusable element on a press of any button: the handle took focus from every press, and only the primary
/// button dragged. A grip that took the primary button alone left focus where it was on a right press. Specified: under
/// each click rule, with focus moved off the divider by a press on the header's empty space, a right press and then a
/// middle press on the grip each focus the divider; neither starts a drag, so a move that reports the primary button
/// held, which a drag the press started would follow, leaves the sidebar at 396, and the release writes no width.
#[gpui::test]
fn a_right_or_middle_press_on_the_grip_focuses_the_divider_and_starts_no_drag(
    cx: &mut TestAppContext,
) {
    let (mut fake, cx) = open(cx, None);
    for click_focuses_controls in [false, true] {
        cx.update(|_, cx| focus::set_click_focuses_controls(click_focuses_controls, cx));
        for button in [MouseButton::Right, MouseButton::Middle] {
            let mark = test_support::bounds(cx, "app-version");
            let empty = point(mark.left() - px(40.), mark.center().y);
            press(cx, empty, 1);
            release(cx, empty);
            assert!(!divider_focused(cx), "premise: focus is off the divider");
            let at = on_divider(cx);
            cx.simulate_mouse_down(at, button, Modifiers::none());
            test_support::check(cx);
            assert!(
                divider_focused(cx),
                "{button:?} press, click_focuses_controls: {click_focuses_controls}"
            );
            move_to(cx, shifted(at, 40.), true);
            assert_eq!(width(cx), px(396.), "the {button:?} press started no drag");
            cx.simulate_mouse_up(shifted(at, 40.), button, Modifiers::none());
            test_support::check(cx);
            assert_eq!(written(&mut fake), Vec::<u64>::new());
        }
    }
}

/// The divider reaches 4 pixels into the pane, into the terminal's padding, and must take no more: the old acceptance
/// case checked that the terminal's first column still receives clicks, for selection, links and programs that read the
/// mouse, which a divider taking nothing past its 5 pixels implies. Specified, with a session open and the divider
/// focused: a press one pixel right of the grip (in the terminal's padding), then a move of
/// 50 pixels with the button held and the release, focuses the terminal's grid, leaves the sidebar at 396 and writes no
/// width.
#[gpui::test]
fn a_press_just_right_of_the_grip_reaches_the_terminal(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_over(cx, fleet(None, &["a"]));
    // The strip's box, which the grip is drawn over.
    let strip = test_support::bounds(cx, "sidebar-divider");
    press(cx, strip.center(), 1);
    release(cx, strip.center());
    assert!(divider_focused(cx), "premise: the divider holds focus");
    let beside = point(strip.right() + px(1.), strip.center().y);
    press(cx, beside, 1);
    move_to(cx, shifted(beside, 50.), true);
    release(cx, shifted(beside, 50.));
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("terminal-grid")
    );
    assert_eq!(width(cx), px(396.));
    let wrote_width = fake.commands().iter().any(|command| {
        command
            .body
            .as_ref()
            .is_some_and(|body| body.get("sidebar_width").is_some())
    });
    assert!(!wrote_width, "the press was the terminal's, not a drag");
}

/// Window size is local. Even shrinking past the point where the panes fit must leave the preference alone.
/// At 616 pixels the minima fit exactly, at 720 the sidebar has 398 pixels, and with room it gets all 656 back.
#[gpui::test]
fn widening_the_window_restores_the_saved_width_without_a_write(cx: &mut TestAppContext) {
    let (mut fake, cx) = open(cx, Some(656));
    assert_eq!(width(cx), px(656.));
    for (viewport, sidebar) in [(560., 296.), (616., 296.), (720., 398.), (1200., 656.)] {
        cx.simulate_resize(size(px(viewport), px(560.)));
        test_support::settle(cx);
        let nodes = frame(cx);
        assert_eq!(node(&nodes, "sidebar").bounds.size.width, px(sidebar));
        assert_eq!(
            node(&nodes, "main-pane").bounds.right(),
            px(viewport.max(616.))
        );
        assert!(written(&mut fake).is_empty());
    }
}

/// A step at the window limit must not shrink a wider preference. Left moves from the value reported
/// to assistive technology, and even a partial step back up stops at the last pixel the window can show.
#[gpui::test]
fn arrows_start_at_the_narrowed_width_and_preserve_a_wider_preference_at_the_limit(
    cx: &mut TestAppContext,
) {
    let (mut fake, cx) = open(cx, Some(656));
    cx.simulate_resize(size(px(720.), px(560.)));
    test_support::settle(cx);
    assert_eq!(
        node(&frame(cx), "sidebar-divider").value.as_deref(),
        Some("398")
    );
    let start = on_divider(cx);
    press(cx, start, 1);
    release(cx, start);
    assert!(divider_focused(cx));
    test_support::keys(cx, "right");
    assert!(written(&mut fake).is_empty());
    // Pressing the grip focuses the divider before release. The same key can arrive during the drag.
    press(cx, start, 1);
    assert!(divider_focused(cx));
    test_support::keys(cx, "right");
    release(cx, start);
    assert!(written(&mut fake).is_empty());
    test_support::keys(cx, "left");
    assert_eq!(width(cx), px(388.));
    assert_eq!(written(&mut fake), [388]);
    cx.simulate_resize(size(px(715.), px(560.)));
    test_support::settle(cx);
    assert!(divider_focused(cx));
    test_support::keys(cx, "right");
    assert_eq!(written(&mut fake), [393]);
}

/// Saving the narrowed width on release would silently lose the user's wider preference. Neither a drag
/// past the limit nor one back to it writes. A leftward drag takes effect from the first pixel.
#[gpui::test]
fn dragging_from_the_narrowed_width_only_saves_a_visible_change(cx: &mut TestAppContext) {
    let (mut fake, cx) = open(cx, Some(656));
    cx.simulate_resize(size(px(720.), px(560.)));
    test_support::settle(cx);
    assert_eq!(width(cx), px(398.));
    let start = on_divider(cx);
    press(cx, start, 1);
    move_to(cx, shifted(start, 40.), true);
    release(cx, shifted(start, 40.));
    assert!(written(&mut fake).is_empty());

    press(cx, start, 1);
    move_to(cx, shifted(start, -20.), true);
    assert_eq!(width(cx), px(378.));
    move_to(cx, start, true);
    release(cx, start);
    assert_eq!(width(cx), px(398.));
    assert!(written(&mut fake).is_empty());

    press(cx, start, 1);
    move_to(cx, shifted(start, -1.), true);
    assert_eq!(width(cx), px(397.));
    release(cx, shifted(start, -1.));
    assert_eq!(written(&mut fake), [397]);
}

/// A resize can arrive after the last mouse move. Only the part of the drag still visible at release
/// counts. A wider preference survives when the resized window would have shown the same width anyway.
#[gpui::test]
fn a_drag_ends_at_the_limit_of_the_resized_window(cx: &mut TestAppContext) {
    let (mut fake, cx) = open(cx, Some(656));
    assert_eq!(width(cx), px(656.));
    let start = on_divider(cx);
    let to = shifted(start, -100.);
    press(cx, start, 1);
    move_to(cx, to, true);
    assert_eq!(width(cx), px(556.));
    cx.simulate_resize(size(px(720.), px(560.)));
    test_support::settle(cx);
    assert_eq!(width(cx), px(398.));
    release(cx, to);
    assert!(written(&mut fake).is_empty());

    cx.simulate_resize(size(px(1200.), px(560.)));
    test_support::settle(cx);
    assert_eq!(width(cx), px(656.));
    push_width(&mut fake, Some(350));
    test_support::settle(cx);
    assert_eq!(width(cx), px(350.));
    let start = on_divider(cx);
    let to = shifted(start, 100.);
    press(cx, start, 1);
    move_to(cx, to, true);
    assert_eq!(width(cx), px(450.));
    cx.simulate_resize(size(px(720.), px(560.)));
    test_support::settle(cx);
    assert_eq!(width(cx), px(398.));
    release(cx, to);
    assert_eq!(written(&mut fake), [398]);
}

/// Below the combined minima the row must scroll to reveal the rest of the pane (R-3WZ1J). In a 560-pixel
/// window a vertical wheel leaves the row alone, and a sideways wheel reaches the remaining 56 pixels,
/// moving both pane and divider. A floating app header stays fixed.
///
/// The wheel goes over the pane, not over the app header, because the header is part of the scrolling row only where
/// it does not float. In the narrow macOS window it is drawn above the row, fixed (R-M3ANW:
/// "the app-level row stays fixed above both scrolling panes"), so a wheel over it scrolls nothing; a test wheeling
/// there held on Linux and failed on a Mac. Whether the header floats is read from the sidebar's own rule
/// ([`super::header_floats`], which starts from the macOS title band's flag) rather than repeated here, so the check
/// follows that rule wherever it holds.
#[gpui::test]
fn a_window_too_narrow_for_both_panes_scrolls_sideways(cx: &mut TestAppContext) {
    let (_fake, cx) = open(cx, Some(656));
    let viewport = size(px(560.), px(560.));
    cx.simulate_resize(viewport);
    test_support::settle(cx);
    let nodes = frame(cx);
    let (pane, divider, version) = (
        node(&nodes, "main-pane").bounds,
        node(&nodes, "sidebar-divider").bounds,
        node(&nodes, "app-version").bounds,
    );
    assert_eq!(
        (pane.left(), pane.size.width),
        (px(296.), px(320.)),
        "premise: both panes are at their floors"
    );
    // Center the wheel over the visible part of the pane, clear of the divider.
    let over = point((pane.left() + viewport.width) / 2., pane.center().y);
    assert!(
        over.x > divider.right() && over.x < viewport.width,
        "premise: the wheel lands on the pane inside the window, beside the divider"
    );
    // The sidebar is shown as wide as the pane's left edge, asserted above, so the cutoff is asked about that width.
    let shown = f32::from(pane.left()) as u32;
    let floats = cx.update(|window, _| super::header_floats(shown, window));
    cx.simulate_event(ScrollEvent {
        position: over,
        delta: ScrollDelta::Pixels(point(px(0.), px(-200.))),
        modifiers: Modifiers::none(),
        ..Default::default()
    });
    test_support::settle(cx);
    assert_eq!(
        node(&frame(cx), "main-pane").bounds.left(),
        pane.left(),
        "a vertical wheel scrolls the row nowhere"
    );
    cx.simulate_event(ScrollEvent {
        position: over,
        delta: ScrollDelta::Pixels(point(px(-200.), px(0.))),
        modifiers: Modifiers::none(),
        ..Default::default()
    });
    test_support::settle(cx);
    let nodes = frame(cx);
    let (moved, moved_divider) = (
        node(&nodes, "main-pane").bounds,
        node(&nodes, "sidebar-divider").bounds,
    );
    assert_eq!(moved.right(), viewport.width);
    assert_eq!(moved_divider.left(), divider.left() - px(56.));
    assert_eq!(moved.size.width, px(320.));
    if floats {
        assert_eq!(
            node(&nodes, "app-version").bounds,
            version,
            "the floating header's version text stays above the row as it scrolls"
        );
    }
}

/// The element holding focus in a fresh frame, among those with an id.
fn focused_node(cx: &mut VisualTestContext) -> DriverNode {
    match frame(cx)
        .into_iter()
        .find(|node| node.flags.focused && node.element_id.is_some())
    {
        Some(node) => node,
        None => panic!("nothing with an id holds focus"),
    }
}

/// Whether the divider holds focus now, by the id of the element holding it in a fresh frame.
fn divider_focused(window: &mut VisualTestContext) -> bool {
    test_support::focused_id(window).as_deref() == Some("sidebar-divider")
}

// ---- Help beside the sidebar ---------------------------------------------------------------------------------------

/// The real main view with a test control over the sidebar's list. Its placement exercises the list edge
/// without depending on the text or geometry of any particular session row.
struct BesideProbe {
    main: Entity<MainView>,
}

impl Render for BesideProbe {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let help = HoverHelp::tooltip("Probe help").beside();
        let probe = Button::new("beside-probe", "Probe", help, components::Role::Button);
        div()
            .relative()
            .size_full()
            .child(self.main.clone())
            .child(div().absolute().left(px(80.)).top(px(300.)).child(probe))
    }
}

/// R-2XVX8 and R-WN3S5 put the session rows' help and the host progress card "just right of the sidebar", and that
/// placement needs the sidebar to draw the edge the help sits against; without it, such help is placed as ordinary help
/// is, against its control. The old app measured the 6-pixel gap from outside the column's 1-pixel right border, which
/// a tracker on the bordered column itself would miss by that pixel. Specified, in a 1200 by 800 window over the
/// default width: help asking for beside placement, on a control over the sidebar's column, shows beside the sidebar,
/// its card's left edge 6 pixels past the column's outer right edge.
#[gpui::test]
fn help_beside_the_sidebar_sits_six_pixels_past_the_columns_outer_edge(cx: &mut TestAppContext) {
    let (mut fake, _connection) = started(cx);
    fake.connect(snapshot(None));
    cx.run_until_parked();
    let (_, cx) = test_support::open_view(cx, |window, cx| BesideProbe {
        main: cx.new(|cx| MainView::new(window, cx)),
    });
    cx.simulate_resize(size(px(1200.), px(800.)));
    test_support::settle(cx);
    let column = node(&frame(cx), "sidebar").bounds;
    let probe = test_support::center(cx, "beside-probe");
    assert!(
        column.contains(&probe),
        "premise: the control lies over the sidebar's column"
    );

    cx.simulate_mouse_move(probe, None, Modifiers::none());
    test_support::advance(cx, layers::HOVER_DELAY);
    test_support::redraw(cx);
    let shown = cx.update(|window, cx| layers::shown_tooltip(window, cx));
    let Some(shown) = shown else {
        panic!("no tooltip shows");
    };
    assert_eq!(shown.text.to_string(), "Probe help");
    assert_eq!(shown.side(), layers::TooltipSide::Beside);
    assert_eq!(
        test_support::bounds(cx, "tooltip-card").left(),
        column.right() + px(6.)
    );
}

// ---- The main pane's floor, with the real text system --------------------------------------------------------------

/// The widest preference used to put all but 64 pixels of the pane outside a minimum window.
/// With the bundled fonts and real layout, both panes must fit (R-3WZ1J). Only the widest of these
/// two preferences needs narrowing, leaving the default layout alone.
#[test]
fn the_main_pane_keeps_its_floor_at_the_minimum_window_with_the_widest_sidebar() {
    for (stored, sidebar, pane) in [(Some(656), 398., 322.), (None, 396., 324.)] {
        let text_system = Arc::new(gpui_wgpu::CosmicTextSystem::new_without_system_fonts(
            assets::UI_FONT,
        ));
        let mut cx = HeadlessAppContext::with_asset_source(text_system, Arc::new(assets::Assets));
        cx.update(bootstrap::install).unwrap();
        let (mut fake, handle, events) = FakeHelm::new();
        let _connection = cx.update(|cx| crate::session::start(handle, events, None, cx));
        fake.connect(snapshot(stored));
        cx.run_until_parked();
        let window = cx
            .open_window(size(px(720.), px(560.)), |window, cx| {
                let main = cx.new(|cx| MainView::new(window, cx));
                cx.new(|cx| Root::new(main, window, cx))
            })
            .unwrap();
        let nodes = cx
            .update_window(window.into(), |_, window, cx| {
                window.set_driver_enabled(true);
                window.draw(cx).clear(cx);
                window.draw(cx).clear(cx);
                window.driver_nodes().to_vec()
            })
            .unwrap();
        assert_eq!(node(&nodes, "sidebar").bounds.size.width, px(sidebar));
        let main = node(&nodes, "main-pane").bounds;
        assert_eq!(
            (main.left(), main.size.width),
            (px(sidebar), px(pane)),
            "stored {stored:?}"
        );
    }
}
