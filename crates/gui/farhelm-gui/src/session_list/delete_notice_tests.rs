//! Tests of the Delete notice band (`delete_notice`): what a Delete's reply puts there, how notices add up, scroll and
//! are reached by keyboard, Dismiss and where focus goes after it, which changes of the window keep the band, and an
//! open row menu following the rows the band moves.
//!
//! Everything runs in the real main view over the helm client's fake, as the menu's tests do (whose fixtures these
//! share), and reads what the window drew from GPUI's driver record of the frame. A Delete is started from a row's menu
//! (`session-menu-<key>`, then `session-menu-delete`) on an ended session with no tabs, which deletes without asking,
//! so each test reaches the reply in one step; the tests of a full band hand it notices directly. The band is
//! `session-delete-notice`, its notices are read by [`band_notices`], the region they scroll in is
//! `session-delete-notice-list` and its button `session-delete-notice-dismiss`. Replace's notice, which goes to the
//! same band, is tested beside Replace's other completions (`lifecycle_tests.rs`), a bulk Delete's in `bulk_tests.rs`,
//! and an environment Delete's "stays" count in `environment_delete_tests.rs`.

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::FakeHelm;
use gpui::{DriverNode, Modifiers, MouseButton, TestAppContext, VisualTestContext, point, px};
use serde_json::{Value, json};

use super::delete;
use super::delete_notice::{self, BAND_ID, DISMISS_ID, LIST_ID, MAX_HEIGHT, TEXT_ID_PREFIX};
use super::host_rail::tests::hover_help;
use super::menu_tests::{any_layer, drawn, ended, snapshot};
use super::tests::{open_main, selected, session};
use crate::components::{CUE_INSET, CUE_WIDTH};
use crate::test_support::{self, focused_id, frame, terminal_focused};
use crate::{focus, session_list::selection};

// ---- Fixtures ------------------------------------------------------------------------------------------------------

/// What the supervisor writes when a deleted session's checkout could not be archived (`service/teardown.rs`), with a
/// path and a reason of the fixtures' own: the words the band must show as they are.
const NOT_ARCHIVED: &str = "The managed checkout at /work/bar-1 was not archived and stays where it is; Farhelm no \
                            longer manages it. Reason: its folder no longer matches the recorded root";

/// A second such notice, about another checkout, for the tests of a band with more than one.
const ALSO_NOT_ARCHIVED: &str = "The managed checkout at /work/baz-2 was not archived and may be there or in its \
                                 root's archive folder; Farhelm no longer manages it. Reason: the move's outcome is \
                                 unknown";

/// The window over the open session a and the ended sessions b, c and d, none with tabs, so each of the three
/// deletes at once from its menu.
fn window(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let (fake, cx) = open_main(
        cx,
        snapshot(
            &[
                (session("a"), 0),
                (ended("b"), 0),
                (ended("c"), 0),
                (ended("d"), 0),
            ],
            false,
        ),
    );
    assert_eq!(selected(cx).as_deref(), Some("a"), "the premise: a is open");
    (fake, cx)
}

/// Delete the session whose menu button is `button` from its menu and answer the one Delete it sends with success and
/// `reply`, as the helm's Delete route answers; every other command is answered with success at once, as the helm
/// answers a seen mark. Asserts that the Delete's completion ran (it records the session as this window's own
/// Delete), the premise of every assertion about what that completion left in the band, a missing band included.
fn delete_answered(
    fake: &mut FakeHelm,
    cx: &mut VisualTestContext,
    button: &'static str,
    reply: Option<Value>,
) {
    for command in fake.commands() {
        fake.reply(command.id, 200, None);
    }
    test_support::click(cx, button);
    test_support::click(cx, "session-menu-delete");
    let mut deletes = Vec::new();
    for command in fake.commands() {
        if command.method == Method::Delete {
            deletes.push(command.id);
        } else {
            fake.reply(command.id, 200, None);
        }
    }
    let [id] = deletes[..] else {
        panic!("one Delete was sent from {button}: {deletes:?}");
    };
    fake.reply(id, 200, reply);
    test_support::settle(cx);
    let key = button.strip_prefix("session-menu-").unwrap_or(button);
    assert!(
        cx.update(|_, cx| delete::confirmed_gone(key, cx)),
        "the premise: {key}'s Delete completed"
    );
}

/// The band's notices in `nodes`, one frame's driver record, top to bottom. A notice's id ends in a number the band
/// gives it, which is not its place in the list, so the tests go by order instead of spelling ids.
fn notice_nodes(nodes: &[DriverNode]) -> impl Iterator<Item = &DriverNode> {
    nodes.iter().filter(|node| {
        node.element_id
            .as_deref()
            .and_then(|id| id.strip_prefix(TEXT_ID_PREFIX))
            .is_some_and(|number| number.parse::<u64>().is_ok())
    })
}

/// What a screen reader gets for each notice in the band, top to bottom, from a fresh frame: every notice it holds,
/// those scrolled out of view included. Empty when the band holds none or is not drawn.
pub(super) fn band_notices(cx: &mut VisualTestContext) -> Vec<String> {
    notice_nodes(&frame(cx))
        .map(|node| test_support::spoken(node).unwrap_or_default().to_owned())
        .collect()
}

/// The notices of [`band_notices`] that the band draws at full height, so the ones the user can read without
/// scrolling.
fn notices_in_view(cx: &mut VisualTestContext) -> Vec<String> {
    notice_nodes(&frame(cx))
        .filter(|node| {
            let height = node.bounds.size.height;
            height > px(0.) && height - node.visible_bounds.size.height < px(1.)
        })
        .map(|node| test_support::spoken(node).unwrap_or_default().to_owned())
        .collect()
}

/// The top and bottom of the overflow thumb beside the notices, as shares of their region's height, or `None` when it is
/// not painted. A canvas paints it, so it is in no driver record: this looks for its box by its width and its place at
/// the region's right edge.
fn thumb(cx: &mut VisualTestContext) -> Option<(f32, f32)> {
    let region = test_support::bounds(cx, LIST_ID);
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let region = region.scale(scale);
        let near = |a: f32, b: f32| (a - b).abs() < 1.;
        let mut thumbs = test_support::painted_boxes(window)
            .into_iter()
            .map(|painted| (painted.fill, painted.bounds))
            .filter(|(fill, bounds)| {
                fill.is_some()
                    && near(bounds.size.width.0, CUE_WIDTH * scale)
                    && near(bounds.right().0, region.right().0 - CUE_INSET * scale)
                    && bounds.top().0 >= region.top().0 - 1.
                    && bounds.bottom().0 <= region.bottom().0 + 1.
            });
        let (_, thumb) = thumbs.next()?;
        assert!(thumbs.next().is_none(), "one box looks like the thumb");
        let share = |y: f32| (y - region.top().0) / region.size.height.0;
        Some((share(thumb.top().0), share(thumb.bottom().0)))
    })
}

/// How many notices [`fill`] hands over: at one line each they are well past [`MAX_HEIGHT`].
const FULL: usize = 20;

/// The words of the `number`th notice [`fill`] leaves: short, so that one always fits in the band whole, and its own.
fn left_at(number: usize) -> String {
    format!("Left at /work/checkout-{number:02}.")
}

/// Hand the band [`FULL`] notices, more than it can show at once, and check that premise: the newest is in view and the
/// oldest is not, within a band no higher than its cap.
fn fill(cx: &mut VisualTestContext) {
    cx.update(|_, cx| {
        for number in 1..=FULL {
            delete_notice::publish(Some(left_at(number)), None, cx);
        }
    });
    test_support::settle(cx);
    assert_eq!(
        band_notices(cx),
        (1..=FULL).map(left_at).collect::<Vec<_>>(),
        "the premise: the band holds every notice"
    );
    let shown = notices_in_view(cx);
    assert!(
        shown.contains(&left_at(FULL)) && !shown.contains(&left_at(1)),
        "the premise: the notices overflow, with the newest in view: {shown:?}"
    );
    assert!(test_support::bounds(cx, BAND_ID).size.height <= px(MAX_HEIGHT));
}

// ---- Tests ---------------------------------------------------------------------------------------------------------

/// R-74JV4: a checkout that could not be archived "must never be silent: Delete completes with a
/// visible notice that the checkout was not archived". Before the band the GPUI app played only the trash cue and
/// dropped the notice. The band is the old `.delete-notice`, in its place under the status segments and above the
/// rows, with the helm's words as they are and a Dismiss named as the old one was. Specified: before b's Delete is
/// answered no band is drawn; once the helm answers it with a not-archived notice, the band shows exactly the helm's
/// words, below the status segments and above a's row, and its Dismiss is a button whose name and hover help are both
/// "Dismiss".
#[gpui::test]
fn a_delete_whose_checkout_was_not_archived_shows_the_helms_words_in_the_band(
    cx: &mut TestAppContext,
) {
    let (mut fake, cx) = window(cx);
    assert!(!drawn(cx, BAND_ID), "the premise: no band before a Delete");

    delete_answered(
        &mut fake,
        cx,
        "session-menu-b",
        Some(json!({ "notice": NOT_ARCHIVED })),
    );
    assert_eq!(band_notices(cx), [NOT_ARCHIVED]);
    let band = test_support::bounds(cx, BAND_ID);
    assert!(
        band.top() >= test_support::bounds(cx, "session-status").bottom(),
        "the band sits under the status segments"
    );
    assert!(
        band.bottom() <= test_support::bounds(cx, "session-menu-a").top(),
        "the band sits above the rows"
    );
    let nodes = frame(cx);
    let dismiss = nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some(DISMISS_ID))
        .expect("the band draws its Dismiss");
    assert_eq!(dismiss.label.as_deref(), Some("Dismiss"));
    assert_eq!(dismiss.role, Some(gpui::Role::Button));
    assert_eq!(hover_help(cx, DISMISS_ID).as_deref(), Some("Dismiss"));
}

/// A Delete with nothing to report must not put up an empty band: the band exists for the one outcome R-74JV4 says
/// must be visible, and showing it for every Delete would bury that one. An archived checkout reports itself through
/// the trash cue, not here. Specified: b's Delete answered with no body and c's answered with `archived` and no notice
/// leave no band drawn.
#[gpui::test]
fn a_delete_with_nothing_to_report_shows_no_band(cx: &mut TestAppContext) {
    let (mut fake, cx) = window(cx);
    delete_answered(&mut fake, cx, "session-menu-b", None);
    assert!(!drawn(cx, BAND_ID), "a Delete with no reply body");
    delete_answered(
        &mut fake,
        cx,
        "session-menu-c",
        Some(json!({ "archived": true })),
    );
    assert!(!drawn(cx, BAND_ID), "a Delete that archived its checkout");
}

/// Two saved notices can have the same text, and an unsaved one has no ID.
/// Dismiss sends one read mark for just the saved copies. A refused mark must
/// neither undo the dismissal nor turn the successful Deletes into failures.
#[gpui::test]
fn dismiss_marks_only_the_bands_saved_notices_read(cx: &mut TestAppContext) {
    let (mut fake, cx) = window(cx);
    for (button, reply) in [
        (
            "session-menu-b",
            json!({"notice": NOT_ARCHIVED, "notice_id": 41}),
        ),
        ("session-menu-c", json!({"notice": ALSO_NOT_ARCHIVED})),
        (
            "session-menu-d",
            json!({"notice": NOT_ARCHIVED, "notice_id": 63}),
        ),
    ] {
        delete_answered(&mut fake, cx, button, Some(reply));
    }
    assert_eq!(
        band_notices(cx),
        [NOT_ARCHIVED, ALSO_NOT_ARCHIVED, NOT_ARCHIVED]
    );
    test_support::click(cx, DISMISS_ID);
    test_support::settle(cx);
    let mark = read_mark(&mut fake, &[41, 63]);
    fake.reply(mark, 500, None);
    test_support::settle(cx);
    assert!(!drawn(cx, BAND_ID));
    assert!(cx.update(|_, cx| delete::confirmed_gone("d", cx)));
}

/// A reply can arrive while the old Dismiss is still on screen. That click must
/// neither remove the unseen notice nor silence its bell entry (R-G9KB0).
#[gpui::test]
fn dismiss_leaves_a_notice_that_arrived_after_the_frame_unread(cx: &mut TestAppContext) {
    let (mut fake, cx) = window(cx);
    cx.update(|_, cx| delete_notice::publish(Some(left_at(1)), Some(41), cx));
    test_support::settle(cx);
    assert_eq!(band_notices(cx), [left_at(1)]);
    let at = test_support::center(cx, DISMISS_ID);
    cx.update(|window, cx| {
        delete_notice::publish(Some(left_at(2)), Some(63), cx);
        test_support::click_before_redraw(at, window, cx);
    });
    test_support::settle(cx);
    assert_eq!(band_notices(cx), [left_at(2)]);
    read_mark(&mut fake, &[41]);
}

/// Each route has its own reply decoder. Check the IDs that actually reach
/// the helm so a dropped ID cannot pass just because the band disappeared.
pub(super) fn dismiss_saved_notice(fake: &mut FakeHelm, cx: &mut VisualTestContext, id: i64) {
    test_support::click(cx, DISMISS_ID);
    test_support::settle(cx);
    assert!(!drawn(cx, BAND_ID));
    read_mark(fake, &[id]);
}

/// Expect exactly one notice command, a read for just these IDs. Return its
/// request ID so the refusal test can exercise the reply as well.
fn read_mark(fake: &mut FakeHelm, ids: &[i64]) -> u64 {
    let marks: Vec<_> = fake
        .commands()
        .into_iter()
        .filter(|command| command.path == "/api/notices/marks")
        .collect();
    assert_eq!(marks.len(), 1);
    assert_eq!(marks[0].method, Method::Post);
    assert_eq!(marks[0].body, Some(json!({"action": "read", "ids": ids})));
    marks[0].id
}

/// R-74JV4: a later Delete must never take away a notice the user has not read,
/// whether it brings one of its own or nothing to report. Specified: b's Delete
/// with a not-archived notice shows it; c's with no notice leaves it shown; d's with another notice shows both, b's
/// first. One Dismiss then takes the band away, and a notice after that shows alone.
#[gpui::test]
fn a_later_notice_joins_the_band_and_one_with_nothing_to_report_keeps_it(cx: &mut TestAppContext) {
    let (mut fake, cx) = window(cx);
    delete_answered(
        &mut fake,
        cx,
        "session-menu-b",
        Some(json!({ "notice": NOT_ARCHIVED })),
    );
    assert_eq!(band_notices(cx), [NOT_ARCHIVED], "the premise");

    delete_answered(&mut fake, cx, "session-menu-c", Some(json!({})));
    assert_eq!(band_notices(cx), [NOT_ARCHIVED]);

    delete_answered(
        &mut fake,
        cx,
        "session-menu-d",
        Some(json!({ "notice": ALSO_NOT_ARCHIVED })),
    );
    assert_eq!(band_notices(cx), [NOT_ARCHIVED, ALSO_NOT_ARCHIVED]);

    test_support::click(cx, DISMISS_ID);
    test_support::settle(cx);
    assert!(!drawn(cx, BAND_ID), "one Dismiss clears every notice");
    cx.update(|_, cx| delete_notice::publish(Some(NOT_ARCHIVED.to_owned()), None, cx));
    test_support::settle(cx);
    assert_eq!(
        band_notices(cx),
        [NOT_ARCHIVED],
        "nothing dismissed comes back"
    );
}

/// R-74JV4: a notice below the edge of a full band would be as good as silent, and one that took focus to show itself
/// would interrupt typing in the terminal. A band that grew without end would push the sessions off the column.
/// Specified, with focus in a's terminal and the band full: the band ends above a's row, and Dismiss is inside it and
/// whole; the wheel scrolls back to the oldest notice, with the newest out of view; the next notice is then in view,
/// and focus is still in the terminal.
#[gpui::test]
fn a_notice_added_to_a_full_band_scrolls_into_view_and_focus_stays(cx: &mut TestAppContext) {
    let (_fake, cx) = window(cx);
    fill(cx);
    assert!(
        terminal_focused(cx),
        "the premise: focus is in a's terminal"
    );
    let band = test_support::bounds(cx, BAND_ID);
    assert!(
        band.bottom() <= test_support::bounds(cx, "session-menu-a").top(),
        "the rows stay below the band"
    );
    let nodes = frame(cx);
    let dismiss = nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some(DISMISS_ID))
        .expect("the band draws its Dismiss");
    assert_eq!(dismiss.visible_bounds, dismiss.bounds, "Dismiss is whole");
    assert!(
        dismiss.bounds.top() >= band.top() && dismiss.bounds.bottom() <= band.bottom(),
        "Dismiss is inside the band"
    );

    let position = test_support::center(cx, LIST_ID);
    cx.simulate_mouse_move(position, None, Modifiers::none());
    cx.simulate_event(gpui::ScrollEvent {
        position,
        delta: gpui::ScrollDelta::Pixels(point(px(0.), px(10000.))),
        ..Default::default()
    });
    test_support::settle(cx);
    let shown = notices_in_view(cx);
    assert!(
        shown.contains(&left_at(1)) && !shown.contains(&left_at(FULL)),
        "the premise: the user is reading the oldest notices: {shown:?}"
    );

    cx.update(|_, cx| delete_notice::publish(Some(left_at(FULL + 1)), None, cx));
    test_support::settle(cx);
    let shown = notices_in_view(cx);
    assert!(
        shown.contains(&left_at(FULL + 1)),
        "the new notice is in view: {shown:?}"
    );
    assert!(terminal_focused(cx), "showing it moved no focus");
}

/// A band that scrolled to its newest notice looks just like one that holds only that notice, and Dismiss forgets every
/// one, so without a sign of the others the user would throw away folder paths they never saw (R-74JV4). Specified: one
/// short notice has no thumb beside it; in a full band the thumb is shorter than the region and at its bottom, and after
/// the user scrolls to the oldest notice it is at the top.
#[gpui::test]
fn a_full_band_shows_that_there_are_more_notices(cx: &mut TestAppContext) {
    let (_fake, cx) = window(cx);
    cx.update(|_, cx| delete_notice::publish(Some(left_at(0)), None, cx));
    test_support::settle(cx);
    assert_eq!(thumb(cx), None, "one short notice is all there is");
    test_support::click(cx, DISMISS_ID);
    test_support::settle(cx);

    fill(cx);
    let (top, bottom) = thumb(cx).expect("a full band draws its thumb");
    // Not quite at the bottom: scrolling to a notice stops at its text, short of the region's padding below it.
    assert!(
        top > 0.1 && bottom > 0.95,
        "the newest notices are in view: {top}..{bottom}"
    );
    let position = test_support::center(cx, LIST_ID);
    cx.simulate_mouse_move(position, None, Modifiers::none());
    cx.simulate_event(gpui::ScrollEvent {
        position,
        delta: gpui::ScrollDelta::Pixels(point(px(0.), px(10000.))),
        ..Default::default()
    });
    test_support::settle(cx);
    let (top, bottom) = thumb(cx).expect("the thumb stays");
    assert!(
        top < 0.02 && bottom < 0.9,
        "the oldest notices are in view: {top}..{bottom}"
    );
}

/// R-A06TZ and R-KNSJK: the notices hold nothing focusable, so without a stop of their own a keyboard user could read
/// only what the band happens to show. Specified, with the band full and focus on a's menu button: Shift+Tab reaches
/// the notices, a region named "Delete notices"; Home there shows the oldest notice and not the newest, and End the
/// newest and not the oldest.
#[gpui::test]
fn every_notice_in_a_full_band_can_be_reached_by_keyboard(cx: &mut TestAppContext) {
    let (_fake, cx) = window(cx);
    fill(cx);
    test_support::click(cx, "session-menu-a");
    test_support::keys(cx, "escape");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-a"),
        "the premise: focus is on a control below the band"
    );

    // Bounded, so that a region Tab cannot reach fails here instead of walking the window forever. Only the controls of
    // a's row and Dismiss lie between.
    let mut walked = Vec::new();
    while focused_id(cx).as_deref() != Some(LIST_ID) {
        assert!(
            walked.len() < 10,
            "Shift+Tab never reached the notices: {walked:?}"
        );
        test_support::keys(cx, "shift-tab");
        walked.push(focused_id(cx));
    }
    let nodes = frame(cx);
    let region = nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some(LIST_ID))
        .expect("the focused region is drawn");
    assert_eq!(region.role, Some(gpui::Role::Region));
    assert_eq!(region.label.as_deref(), Some("Delete notices"));

    test_support::keys(cx, "home");
    let shown = notices_in_view(cx);
    assert!(
        shown.contains(&left_at(1)) && !shown.contains(&left_at(FULL)),
        "Home shows the oldest: {shown:?}"
    );
    test_support::keys(cx, "end");
    let shown = notices_in_view(cx);
    assert!(
        shown.contains(&left_at(FULL)) && !shown.contains(&left_at(1)),
        "End shows the newest: {shown:?}"
    );
}

/// R-S0XCJ: "whenever nothing holds focus it goes to the selected session's terminal", and "the
/// last notice was dismissed" is named among the causes. Dismiss holds focus when it is pressed (on Linux a click
/// focuses the control it lands on, the rule this test sets explicitly) and goes away with the band, so without the
/// coordinator's recovery focus would be left on nothing, where keys reach no terminal. Specified: with the band
/// showing, a press on Dismiss gives it focus; its release takes the band away, and focus is in the open session's
/// terminal.
#[gpui::test]
fn dismiss_takes_the_band_away_and_focus_goes_home_to_the_open_sessions_terminal(
    cx: &mut TestAppContext,
) {
    let (mut fake, cx) = window(cx);
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    delete_answered(
        &mut fake,
        cx,
        "session-menu-b",
        Some(json!({ "notice": NOT_ARCHIVED })),
    );
    assert!(drawn(cx, BAND_ID), "the premise: the band shows");

    let at = test_support::center(cx, DISMISS_ID);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    test_support::check(cx);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(DISMISS_ID),
        "the premise: the press focused Dismiss"
    );
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    test_support::settle(cx);
    assert!(!drawn(cx, BAND_ID), "Dismiss took the band away");
    assert!(
        terminal_focused(cx),
        "focus went home to a's terminal, not to nothing"
    );
}

/// The band belongs to the UI session, as the rest of the list's per-session state does: what the user is looking at
/// does not change what a Delete reported, but a reset starts the window over (R-XC6EG), as the old app's reload did.
/// Specified: with the band showing, opening c keeps it with the same words; a lost channel and a new snapshot (a new
/// UI session) leave no band drawn.
#[gpui::test]
fn the_band_survives_switching_sessions_and_a_reset_drops_it(cx: &mut TestAppContext) {
    let (mut fake, cx) = window(cx);
    delete_answered(
        &mut fake,
        cx,
        "session-menu-b",
        Some(json!({ "notice": NOT_ARCHIVED })),
    );
    assert_eq!(band_notices(cx), [NOT_ARCHIVED], "the premise");

    cx.update(|_, cx| selection::choose("c", cx));
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("c"), "the premise: c is open");
    assert_eq!(band_notices(cx), [NOT_ARCHIVED]);

    fake.break_channel();
    cx.run_until_parked();
    fake.connect(snapshot(&[(session("a"), 0), (ended("c"), 0)], false));
    cx.run_until_parked();
    let nodes = test_support::frame(cx);
    let drawn_ids = |id: &str| {
        nodes
            .iter()
            .any(|node| node.element_id.as_deref() == Some(id))
    };
    assert!(
        drawn_ids("session-menu-a") && !drawn_ids("session-menu-d"),
        "the premise: the new snapshot's rows are drawn (d, never removed from the old one, is not in it)"
    );
    assert!(!drawn(cx, BAND_ID), "a reset drops the band");
}

/// R-ZQ9X6: "Focus follows the thing, not the position", and R-2805S: "Nothing closes a dialog,
/// menu, popup list or confirmation that it did not open". The old app closed an open row menu when the band moved it
/// (`popover-header-movement.spec.ts`), which the foundations' parity file records as superseded; here the menu is a
/// layer anchored to its button, and the band moving that button must leave it open beside it. Specified: with a's menu
/// open and focus on its first command, a notice put in the band moves a's menu button down; the menu is still open,
/// focus is still on that command, and the command moved down by the same distance as the button.
#[gpui::test]
fn an_open_row_menu_stays_open_and_follows_its_button_when_the_band_appears(
    cx: &mut TestAppContext,
) {
    let (_fake, cx) = window(cx);
    // Menu descriptions wrap differently on macOS. Leave room for the whole panel to move
    // so the window edge doesn't limit how far it can follow the button.
    let height = gpui::px(1800.);
    cx.simulate_resize(gpui::size(gpui::px(900.), height));
    test_support::settle(cx);
    test_support::click(cx, "session-menu-a");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-rename"),
        "the premise: a's menu is open on its first command"
    );
    let button = test_support::bounds(cx, "session-menu-a").top();
    let item = test_support::bounds(cx, "session-menu-rename").top();
    let bottom = test_support::bounds(cx, "session-menu").bottom();

    cx.update(|_, cx| delete_notice::publish(Some(NOT_ARCHIVED.to_owned()), None, cx));
    test_support::settle(cx);
    assert!(drawn(cx, BAND_ID), "the premise: the band shows");
    let moved = test_support::bounds(cx, "session-menu-a").top() - button;
    assert!(
        moved > gpui::px(0.),
        "the premise: the band moved a's button down"
    );
    assert!(any_layer(cx), "the menu is still open");
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-rename"));
    assert!(
        bottom + moved < height - gpui::px(4.),
        "the menu needs room to move {moved:?} from a bottom edge at {bottom:?} in {height:?}"
    );
    let followed = test_support::bounds(cx, "session-menu-rename").top() - item;
    assert!(
        (followed - moved).abs() < gpui::px(1.),
        "the menu moved with its button: {followed:?} against {moved:?}"
    );
}
