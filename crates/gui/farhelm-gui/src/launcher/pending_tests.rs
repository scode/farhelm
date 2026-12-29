//! Tests of the window around a launch whose create is still out, in the real main view over the helm client's fake:
//! the rest of the window keeps working, and what the reply then does respects what the user did meanwhile. Ported
//! from the old app's `nonblocking-launch` spec at reference commit `24bc0580`, whose point was that a pending New is
//! not a modal: R-S5F31 and R-CQBAQ have the launcher close while its create is out so the page is not isolated, and
//! R-PZA4M has its reply leave "focus, panels, menus and dialogs ... as the user left them" once they have moved on,
//! except a session menu whose items the reply changes (R-2805S).
//!
//! Also here: a YOLO question for a launch the user moved on from, which waits behind its notice and, once answered,
//! sends the same draft wherever the user went meanwhile.
//!
//! The sidebar's menu fixture (`session_list::menu_tests::plain_snapshot`) has Skip session confirmations on here, so
//! a row menu's Stop and Delete go out without a question. Each launch uses the smallest complete draft
//! ([`command_draft`]) or its YOLO-asserted twin. The local launch target has no recorded installation identity by
//! default. The YOLO test replaces the registry so both its launch target and the host the user switches to have one.
//!
//! Each test decides when the fake answers the create. Until then the fake can answer a row menu's Stop
//! or Delete, but no later ordered command (R-17MA0, R-YYTPX).

use farhelm_helm_client::Method;
use farhelm_proto::ui_channel::{Collection, CollectionState};
use gpui::TestAppContext;
use serde_json::json;

use super::launch_tests::{command_draft, created_as, creates, launched_over, selected};
use super::view_tests::{draft, fixture_hosts, name_of, shown_refusal};
use super::yolo_tests::{refuse_for_yolo, yolo_command_draft};
use crate::session_list::host_rail::tests::within;
use crate::session_list::menu_tests::{drawn, ended, plain_snapshot};
use crate::session_list::tests::{Fixture, change, launcher_drawn, listing_meta, session};
use crate::test_support::{self, any_open, focused_id, settle, terminal_focused};

/// A waiting answer has to explain the hold to both a pointer user and a screen reader. Press it too, so
/// a button that only looks disabled can't spend the answer. The caller checks what reached the helm.
pub(super) fn check_waiting_answer(
    cx: &mut gpui::VisualTestContext,
    id: &'static str,
    label: &str,
) {
    let answer = test_support::frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .expect("the confirmation is still up");
    assert!(answer.disabled, "{label}");
    assert_eq!(
        test_support::spoken(&answer),
        Some(format!("{label}: wait for the pending launch to finish").as_str())
    );
    assert_eq!(
        crate::session_list::host_rail::tests::hover_help(cx, id).as_deref(),
        Some("Wait for the pending launch to finish")
    );
    test_support::click(cx, id);
    assert!(name_of(cx, id).is_some(), "{label} retired the question");
}

// ---- Fixtures --------------------------------------------------------------------------------------------------------

/// A fleet with the first row open, no tabs and Skip session confirmations on. `visited` gives the helm's visit
/// history, newest first. The registry includes both the local launch target (host 1) and the default rows' SSH host
/// (`buildbox`, host 2). Without an entry for the session's host, plain Stop stays disabled (R-M9ES0).
fn fleet(rows: &[Fixture], visited: &[&str]) -> Vec<CollectionState> {
    let rows: Vec<(Fixture, usize)> = rows.iter().map(|row| (row.clone(), 0)).collect();
    let mut state = plain_snapshot(&rows, true);
    for collection in &mut state {
        if collection.collection == Collection::Preferences {
            collection.entries[0].value["visit_history"] = json!(visited);
        }
    }
    state
}

// ---- Tests ---------------------------------------------------------------------------------------------------------

/// A pending New holds nothing but its own draft: with its create out, another session opens, that session's Stop goes
/// out beside the create, and a Rename editor opened meanwhile stays open when the create succeeds
/// (nonblocking-launch.spec's "a pending New keeps one immutable draft while sidebar, switcher and terminal work"; its
/// "a row menu opened during New survives its accepted completion" no longer holds, as the next test says; the terminal
/// holding the keyboard is in the one after). Why:
/// the old app's New was modal while its create was out, so a slow host froze the whole window. Specified: with a open
/// and the create out, a click on b's row opens b; b's menu Stop sends one `POST /api/sessions/b/stop`; c's Rename
/// opened; then the create succeeds as d: c's Rename is still open with the keyboard where it was, and b is still open.
#[gpui::test]
fn the_window_keeps_working_while_a_create_is_out(cx: &mut TestAppContext) {
    use crate::session_list::environment::{StopDisposition, stop_disposition};
    use crate::session_list::tests::collections;

    let state = fleet(&[session("a"), session("b"), ended("c")], &["a"]);
    assert!(
        matches!(
            stop_disposition(2, &collections(state.clone())),
            StopDisposition::Plain
        ),
        "the premise: b's host (buildbox) allows plain Stop before the launch"
    );
    let (mut helm, cx, create) = launched_over(cx, state, command_draft());
    test_support::click(cx, "session-row-b");
    assert_eq!(selected(cx).as_deref(), Some("b"), "another session opened");
    test_support::click(cx, "session-menu-b");
    test_support::click(cx, "session-menu-stop");
    cx.run_until_parked();
    let stops: Vec<_> = helm
        .commands()
        .into_iter()
        .filter(|command| command.method == Method::Post && command.path == "/api/sessions/b/stop")
        .collect();
    assert_eq!(stops.len(), 1, "b's Stop went out beside the create");
    test_support::click(cx, "session-menu-c");
    test_support::click(cx, "session-menu-rename");
    assert!(drawn(cx, "rename"), "the premise: c's Rename is open");
    let in_editor = focused_id(cx);
    assert!(in_editor.is_some(), "the premise: it holds the keyboard");
    created_as(
        &mut helm,
        cx,
        create.id,
        &["a", "b", "c", "d"],
        session("d"),
    );
    assert!(
        drawn(cx, "rename"),
        "the editor stayed open through the success"
    );
    assert_eq!(focused_id(cx), in_editor, "and kept the keyboard");
    assert_eq!(
        selected(cx).as_deref(),
        Some("b"),
        "the selection stayed where the user left it"
    );
}

/// While a launch is pending, a session menu's Clone and Replace with… say that they wait for it. Its end takes those
/// reasons away, which can move Stop and Delete below them, so the menu closes rather than put another item under the
/// pointer: the one exception to a launch leaving menus alone (R-PZA4M, R-2805S). Specified: with a open and the create
/// out, b's row clicked and c's menu opened, the create succeeds as d; the menu is closed and b is still open.
#[gpui::test]
fn a_session_menu_closes_when_the_launch_it_waits_for_ends(cx: &mut TestAppContext) {
    let state = fleet(&[session("a"), session("b"), ended("c")], &["a"]);
    let (mut helm, cx, create) = launched_over(cx, state, command_draft());
    test_support::click(cx, "session-row-b");
    test_support::click(cx, "session-menu-c");
    assert!(drawn(cx, "session-menu"), "the premise: c's menu is open");
    created_as(
        &mut helm,
        cx,
        create.id,
        &["a", "b", "c", "d"],
        session("d"),
    );
    assert!(!drawn(cx, "session-menu"));
    assert_eq!(selected(cx).as_deref(), Some("b"));
}

/// A YOLO question for a launch the user moved on from waits behind a notice asking for an answer, and its
/// answer then sends the same draft again, to the same host and folder although the user opened another session
/// meanwhile; the session it makes opens, since the answer was the user's last action (nonblocking-launch.spec's "a held
/// YOLO refusal restores the modal question and retries the same draft" and "New opens after its YOLO answer when no
/// later input intervenes"). Why: a question that opened by itself would take the keyboard from whatever the user went
/// on to, and R-80E9X has a launch keep the destination it was submitted with. Specified: with a open and
/// the YOLO-asserted create out, a click opens b, on host9; the helm's YOLO refusal then opens nothing and offers Open
/// launcher, which brings the question back; "Start YOLO session anyway" sends one create whose body is the first one's
/// with `confirm_yolo` set; its success as d opens d.
#[gpui::test]
fn a_yolo_question_the_user_moved_on_from_waits_and_its_answer_resends_the_draft(
    cx: &mut TestAppContext,
) {
    // b runs on host9 as host9's recorded install, so New beside b would launch there: the retry staying on host1
    // in `~` is the destination kept, not New's defaults happening to agree.
    let mut state = fleet(&[session("a"), session("b").host(9)], &["a"]);
    for collection in &mut state {
        match collection.collection {
            Collection::Sessions => {
                let b = collection.entries.iter_mut().find(|entry| entry.key == "b");
                b.expect("the fleet lists b").value["host_identity"] = json!("identity9");
            }
            Collection::Hosts => *collection = fixture_hosts(&[0, 8]),
            _ => {}
        }
    }
    let (mut helm, cx, first) = launched_over(cx, state, yolo_command_draft());
    test_support::click(cx, "session-row-b");
    assert_eq!(
        selected(cx).as_deref(),
        Some("b"),
        "the premise: the user moved on to b"
    );
    assert_eq!(
        cx.update(|_, cx| super::entry::new_prefill(cx))
            .and_then(|draft| draft.host),
        Some(9),
        "the premise: New beside b would launch on host9"
    );
    refuse_for_yolo(&mut helm, cx, first.id);
    assert!(
        !any_open(cx),
        "nothing opened over what the user went on to"
    );
    assert_eq!(
        cx.update(|_, cx| crate::notices::waiting_launch(cx).unwrap().reason),
        crate::notices::WaitingReason::Question
    );
    assert_eq!(
        name_of(cx, "notice-open-launcher-LaunchNotStarted").as_deref(),
        Some("Open launcher")
    );
    test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
    assert_eq!(
        name_of(cx, "prompt-confirm").as_deref(),
        Some("Start YOLO session anyway"),
        "the question came back with the launcher"
    );
    test_support::click(cx, "prompt-confirm");
    let sent = creates(&mut helm, cx);
    let [retry] = &sent[..] else {
        panic!("one answer sent one create, not {}", sent.len());
    };
    let mut expected = first.body.clone().expect("a create carries a body");
    expected["confirm_yolo"] = json!(true);
    assert_eq!(
        retry.body.as_ref(),
        Some(&expected),
        "the same draft and destination, with consent"
    );
    created_as(&mut helm, cx, retry.id, &["a", "b", "d"], session("d"));
    assert_eq!(
        selected(cx).as_deref(),
        Some("d"),
        "the answered launch opened its session"
    );
}

/// A Delete of the open session sent while a launch is out picks the next open session by the ordinary rules once it
/// settles. In this ordering the launch replies first, but the user has already moved on. With a open and b visited
/// before it, the create succeeds as d and leaves a open. The Delete then opens b, the most recently visited session
/// still listed.
#[gpui::test]
fn a_delete_while_a_launch_is_out_picks_by_the_ordinary_rules(cx: &mut TestAppContext) {
    let (mut helm, cx, create) = launched_over(
        cx,
        fleet(&[ended("a"), ended("b"), ended("c")], &["a", "b"]),
        command_draft(),
    );
    assert_eq!(selected(cx).as_deref(), Some("a"), "the premise: a is open");
    test_support::click(cx, "session-menu-a");
    test_support::click(cx, "session-menu-delete");
    cx.run_until_parked();
    let waiting = helm.commands();
    assert_eq!(
        waiting
            .iter()
            .filter(|command| command.method == Method::Delete)
            .count(),
        1,
        "the Delete went out while the create is out"
    );
    created_as(
        &mut helm,
        cx,
        create.id,
        &["a", "b", "c", "d"],
        session("d").created(200),
    );
    assert_eq!(
        selected(cx).as_deref(),
        Some("a"),
        "the launch the user moved on from opened nothing"
    );
    // The helm pushes the removed row before answering the Delete, which lets selection see the remaining sessions.
    helm.push(change(
        listing_meta(&["b", "c", "d"], 3, false),
        &[],
        &["a"],
    ));
    settle(cx);
    for command in waiting {
        helm.reply(command.id, 200, None);
    }
    settle(cx);
    assert_eq!(
        selected(cx).as_deref(),
        Some("b"),
        "the most recently visited session still listed is open, not the launch's newer one"
    );
}

/// A launch's success leaves the keyboard in the session the user switched to while it was out: the new session
/// appears without taking focus (nonblocking-launch.spec's "New leaves typing in the selected session after switching
/// during its request"). Why: the keys of a half-typed line meant for b would otherwise land in the new session's
/// terminal. Specified: with a open, the keyboard is a's terminal's as soon as the launcher hides; with the create out,
/// a click on b's row opens b with its terminal focused; the create succeeds as d: b is still open and its terminal
/// still has the keyboard; and New, opened then, starts with no name rather than the launched draft's (the old spec's "New
/// preserves Hosts and reports its success without retaining its launcher").
#[gpui::test]
fn a_launchs_success_leaves_the_keyboard_in_the_session_switched_to(cx: &mut TestAppContext) {
    let (mut helm, cx, create) = launched_over(cx, fleet(&[session("a"), session("b")], &["a"]), {
        let mut draft = command_draft();
        draft.edit_name("launched-one".into());
        draft
    });
    assert!(
        terminal_focused(cx),
        "the hidden launcher gave the keyboard back to a's terminal"
    );
    test_support::click(cx, "session-row-b");
    assert_eq!(selected(cx).as_deref(), Some("b"), "the premise: b opened");
    assert!(
        terminal_focused(cx),
        "the premise: b's terminal has the keyboard"
    );
    created_as(&mut helm, cx, create.id, &["a", "b", "d"], session("d"));
    assert_eq!(selected(cx).as_deref(), Some("b"));
    assert!(terminal_focused(cx), "the keyboard stayed in b's terminal");
    // The launcher went with its success: the next New starts from New's own defaults, not the launched draft.
    assert!(cx.update(super::entry::open_new));
    settle(cx);
    assert_eq!(
        super::view_tests::draft(cx).name.value(),
        "",
        "the next New starts fresh"
    );
}

/// Opening Rename while a create waits gives Rename the keyboard. A late refusal can be recovered from its notice
/// after Rename closes, so the reply must neither interrupt the title edit nor lose the launch draft.
#[gpui::test]
fn a_refused_launch_leaves_the_keyboard_in_rename(cx: &mut TestAppContext) {
    let mut launch = command_draft();
    launch.edit_name("held draft".into());
    let (mut helm, cx, create) =
        launched_over(cx, fleet(&[session("a"), session("b")], &["a"]), launch);
    test_support::click(cx, "session-menu-b");
    test_support::click(cx, "session-menu-rename");
    let rename_focused = |cx: &mut gpui::VisualTestContext| {
        within(&test_support::frame(cx), "rename-title")
            .iter()
            .any(|node| node.flags.focused)
    };
    assert!(rename_focused(cx), "Rename's title field has the keyboard");

    helm.reply(create.id, 409, Some(json!("Rename overlap refused")));
    settle(cx);
    assert!(rename_focused(cx), "the refusal leaves focus in Rename");
    assert!(!launcher_drawn(cx));
    test_support::click(cx, "rename-cancel");
    test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. Rename overlap refused")
    );
    assert_eq!(draft(cx).name.value(), "held draft");
    assert_eq!(draft(cx).command.command, "true");
}

/// Choosing a status while the launch waits is moving on. The report must explain the missing row without
/// undoing that choice or switching away from the open session (R-PZA4M, R-KYPFG).
#[gpui::test]
fn started_explains_a_filter_chosen_while_launching(cx: &mut TestAppContext) {
    use crate::session_list::host_rail::tests::{filtered, one_query, pressed, sent_queries};
    use crate::session_list::tests::carrying;

    let state = fleet(&[session("a")], &["a"]);
    let (mut helm, cx, create) = launched_over(cx, state, command_draft());
    test_support::click(cx, "session-status-Waiting");
    let (query, body) = one_query(&mut helm);
    assert_eq!(body, json!({"status": "waiting", "selected": "a"}));
    helm.push(change(carrying(filtered(&[], 1, 0), "a"), &[], &[]));
    helm.reply(query.id, 204, None);
    settle(cx);
    assert!(pressed(&test_support::frame(cx), "session-status-Waiting"));
    assert_eq!(selected(cx).as_deref(), Some("a"));

    helm.push(change(carrying(filtered(&[], 2, 0), "a"), &[], &[]));
    helm.reply(create.id, 200, Some(session("d").host(1).entry().value));
    settle(cx);
    assert_eq!(
        name_of(cx, "launch-started-report").as_deref(),
        Some("Started “d” (hidden by current filter)")
    );
    assert!(pressed(&test_support::frame(cx), "session-status-Waiting"));
    assert_eq!(selected(cx).as_deref(), Some("a"));
    assert!(sent_queries(&mut helm).is_empty());
}

/// After the user goes to Hosts, the accepted launch leaves the selected session and the helm's remembered
/// selection alone. Its Started report is a status with no action to take while the session list is hidden.
#[gpui::test]
fn started_in_hosts_leaves_the_source_remembered_and_offers_no_action(cx: &mut TestAppContext) {
    let mut state = fleet(&[session("a")], &["a"]);
    let preferences = state
        .iter_mut()
        .find(|collection| collection.collection == Collection::Preferences)
        .unwrap();
    preferences.entries[0].value["last_selected"] = json!("a");
    let (mut helm, cx, create) = launched_over(cx, state, command_draft());
    assert_eq!(selected(cx).as_deref(), Some("a"));
    test_support::click(cx, "hosts-panel-toggle");
    assert!(
        drawn(cx, "hosts-panel"),
        "Hosts is showing while the create waits"
    );
    created_as(&mut helm, cx, create.id, &["a", "d"], session("d"));
    assert!(drawn(cx, "hosts-panel"));
    assert_eq!(selected(cx).as_deref(), Some("a"));
    assert!(
        helm.commands().iter().all(|command| {
            command.path != "/api/preferences"
                || command
                    .body
                    .as_ref()
                    .is_none_or(|body| body.get("last_selected").is_none())
        }),
        "completion sends no remembered selection"
    );
    assert_eq!(
        name_of(cx, "launch-started-report").as_deref(),
        Some("Started “d”")
    );
    assert!(
        within(&test_support::frame(cx), "launch-started-report")
            .iter()
            .all(|node| {
                !node.flags.focusable
                    && !node.flags.click
                    && !matches!(node.role, Some(gpui::Role::Button | gpui::Role::Link))
            }),
        "neither the report nor its descendants offer an action"
    );
}
