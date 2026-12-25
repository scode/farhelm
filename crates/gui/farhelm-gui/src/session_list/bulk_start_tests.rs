//! Tests of the marked bar's Restart/Replace ([`super::bulk`], its "Restart/Replace" section): when the bar offers it,
//! what each marked session gets, how a batch paces itself per host and shows each row's wait, and which rows it
//! leaves out and why. In the real main view over the helm client's fake, as the bulk Stop and Delete tests run
//! ([`super::bulk_tests`], whose fixtures these share).
//!
//! Rows are marked by real Ctrl-clicks and the bar's Restart/Replace pressed by a real click. Restart/Replace never
//! asks, so a test sees its requests straight after the click. The fake answers commands in the order the window
//! sent them, so a test answers the list's own session queries ([`settle_queries`]) before the lifecycle requests it
//! means to answer, and never answers one past a request it is holding.

use farhelm_helm_client::Method;
use farhelm_helm_client::collections::decode_changes;
use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_proto::ProviderKind;
use farhelm_proto::ui_channel::{CollectionChanges, HostStateView};
use gpui::{TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use super::bulk::{
    CHANGED_WHILE_WAITING, DELETE_ID, ENVIRONMENT_FROZEN, NONE_CAN_START, REPLACE_WOULD_END,
    START_HELP, START_ID, START_LABEL, STOP_ID,
};
use super::environment_tests::{
    Provider, connected, deleting, environment_host, registry, suspended_at,
};
use super::host_rail::tests::hover_help;
use super::lifecycle_tests::{PERMANENT_REPLACE_ANSWER, drawn_inside, refuse_for_yolo};
use super::marking::COUNT_ID;
use super::marking_tests::{
    click_with, count, ctrl, ctrl_click_before_redraw, markers, open_list, requests, start_rename,
};
use super::menu_tests::{drawn, ended, label_of, snapshot};
use super::retired_tests::retired;
use super::tests::{carrying, change, listing_meta, selected, session};
use crate::environment_ui::ProviderUi;
use crate::launcher::launch_tests::{HostChange, start_host_change};
use crate::session_list::outcome::PROGRESS_SHOWS_AFTER;
use crate::test_support::{self, focused_id};

// ---- Helpers ---------------------------------------------------------------------------------------------------------

/// Ctrl-click each of `rows` (row selectors), marking them.
fn mark(cx: &mut VisualTestContext, rows: &[&'static str]) {
    for row in rows {
        click_with(cx, row, ctrl());
    }
}

/// Whether `command` is a Restart or a Replace, the two requests this action sends.
fn starts(command: &FakeCommand) -> bool {
    command.method == Method::Post
        && (command.path.ends_with("/restart") || command.path.ends_with("/replace"))
}

/// The commands the window sent since the last look: every one that is not a Restart or a Replace (the list's session
/// queries a selection or a listing change sends) answered with success, and the Restarts and Replaces left unanswered
/// and returned, in the order sent. The fake answers only in the order sent, so this is safe only while no earlier
/// request is held unanswered and no other command follows a returned Restart or Replace; a test where one does (a
/// Replace that opens its replacement) answers every command itself, in order.
fn settle_queries(fake: &mut FakeHelm) -> Vec<FakeCommand> {
    let mut held = Vec::new();
    for command in fake.commands() {
        if starts(&command) {
            held.push(command);
        } else {
            fake.reply(command.id, 200, None);
        }
    }
    held
}

/// `commands` as their paths, for comparing with literal routes.
fn paths(commands: &[FakeCommand]) -> Vec<&str> {
    commands
        .iter()
        .map(|command| command.path.as_str())
        .collect()
}

/// `command`'s body field `field`, or `null`.
fn field(command: &FakeCommand, field: &str) -> Value {
    command
        .body
        .as_ref()
        .and_then(|body| body.get(field))
        .cloned()
        .unwrap_or(Value::Null)
}

/// `session` as an ended session that Restart cannot resume, so its Restart/Replace is a Replace.
fn unresumable(key: &'static str) -> super::tests::Fixture {
    ended(key).restart_offer("not_captured")
}

/// Neither an agent selection nor a command declaration can be copied after retirement. An undeclared
/// command running the same program by name must still get its ordinary guarded Replace.
/// Exercise both the disabled button and what happens when the user marks that third session too.
fn cursor_batch(cx: &mut TestAppContext, skip: bool) {
    let plain = ended("c")
        .launch(json!({"kind": "command", "command": "cursor-agent", "yolo": false, "agent": null, "resume": null}))
        .agent_kind("generic")
        .restart_offer("no_conversation_reporting");
    let (mut fake, list, cx) = open_list(
        cx,
        snapshot(
            &[
                (ended("a").cursor_agent(), 0),
                (ended("b").cursor_command(), 0),
                (plain, 0),
            ],
            skip,
        ),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    assert_eq!(count(cx).as_deref(), Some("2 marked"));
    let help = hover_help(cx, START_ID).expect("the unavailable action explains why");
    assert!(
        help.contains("no longer supports") && help.contains("Replace with"),
        "{help}"
    );
    test_support::click(cx, START_ID);
    test_support::settle(cx);
    assert!(settle_queries(&mut fake).is_empty());
    assert_eq!(label_of(cx, "session-outcome-a"), None);

    mark(cx, &["session-row-c"]);
    assert_eq!(count(cx).as_deref(), Some("3 marked"));
    assert_eq!(hover_help(cx, START_ID).as_deref(), Some(START_HELP));
    test_support::click(cx, START_ID);
    test_support::settle(cx);
    let sent = settle_queries(&mut fake);
    assert_eq!(paths(&sent), ["/api/sessions/c/replace"]);
    assert_eq!(field(&sent[0], "only_if_nothing_alive"), json!(true));
    for id in ["session-outcome-a", "session-outcome-b"] {
        let line = label_of(cx, id).expect("the omitted session gets its own refusal");
        assert!(
            line.contains("no longer supports") && line.contains("Replace with"),
            "{line}"
        );
    }
    fake.reply(sent[0].id, 409, Some(json!("refused")));
    test_support::settle(cx);
    assert!(settle_queries(&mut fake).is_empty());
    for key in ["a", "b"] {
        assert!(
            super::marking_tests::stored(&list, key, cx),
            "{key} keeps its mark"
        );
    }
    assert!(!super::marking_tests::stored(&list, "c", cx));
}

/// Even an ended session with no tabs, normally safe for the batch to replace, needs an explicit new agent choice.
#[gpui::test]
fn cursor_bulk_replace_is_refused_with_confirmations(cx: &mut TestAppContext) {
    cursor_batch(cx, false);
}

/// Skipping the destructive question grants no permission to choose a replacement agent for the user.
#[gpui::test]
fn cursor_bulk_replace_is_refused_even_when_confirmations_are_skipped(cx: &mut TestAppContext) {
    cursor_batch(cx, true);
}

/// An old session's missing capture mustn't turn into a batch Replace, nor a stale offer into a Restart.
/// Only the resumable Grok Build session gets a request. The old rows keep their marks for individual repair.
#[gpui::test]
fn marked_old_grok_needs_an_edit_even_when_confirmations_are_skipped(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open_list(
        cx,
        snapshot(
            &[
                (
                    ended("a").grok_agent("grok").restart_offer("not_captured"),
                    0,
                ),
                (ended("b").old_grok_command().restart_offer("resume"), 0),
                (ended("c").legacy_grok().restart_offer("resume"), 0),
                (
                    ended("d").grok_agent("grok-build").restart_offer("resume"),
                    0,
                ),
            ],
            true,
        ),
    );
    requests(&mut fake);
    mark(
        cx,
        &[
            "session-row-a",
            "session-row-b",
            "session-row-c",
            "session-row-d",
        ],
    );
    assert_eq!(count(cx).as_deref(), Some("4 marked"));
    test_support::click(cx, START_ID);
    test_support::settle(cx);
    let sent = settle_queries(&mut fake);
    assert_eq!(paths(&sent), ["/api/sessions/d/restart"]);
    fake.reply(sent[0].id, 200, Some(json!({})));
    test_support::settle(cx);
    assert!(settle_queries(&mut fake).is_empty());
    assert!(!super::marking_tests::stored(&list, "d", cx));
    for key in ["a", "b", "c"] {
        let line =
            label_of(cx, &format!("session-outcome-{key}")).expect("individual repair guidance");
        assert!(line.contains("Replace with"), "{line}");
        assert!(super::marking_tests::stored(&list, key, cx));
    }
}

/// Skipping questions can't recover missing launch choices. Even then, a legacy session can resume if it kept
/// a resume command and captured its conversation. Only that session should start and lose its mark.
#[gpui::test]
fn a_batch_can_resume_a_legacy_session_but_never_copies_one(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open_list(
        cx,
        snapshot(
            &[
                (ended("a").legacy_claude(false), 0),
                (ended("b").legacy_claude(true), 0),
            ],
            true,
        ),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a"]);
    assert_eq!(count(cx).as_deref(), Some("1 marked"));
    let help = hover_help(cx, START_ID).expect("the disabled batch explains why");
    assert!(
        help.contains("older version of Farhelm") && help.contains("Replace with"),
        "{help}"
    );
    test_support::click(cx, START_ID);
    test_support::settle(cx);
    assert!(settle_queries(&mut fake).is_empty());
    assert_eq!(label_of(cx, "session-outcome-a"), None);

    mark(cx, &["session-row-b"]);
    assert_eq!(count(cx).as_deref(), Some("2 marked"));
    test_support::click(cx, START_ID);
    test_support::settle(cx);
    let sent = settle_queries(&mut fake);
    assert_eq!(paths(&sent), ["/api/sessions/b/restart"]);
    let line = label_of(cx, "session-outcome-a").expect("the omitted session gets its own refusal");
    assert!(
        line.contains("older version of Farhelm") && line.contains("Replace with"),
        "{line}"
    );
    fake.reply(sent[0].id, 200, Some(json!({})));
    test_support::settle(cx);
    assert!(settle_queries(&mut fake).is_empty());
    assert!(super::marking_tests::stored(&list, "a", cx));
    assert!(!super::marking_tests::stored(&list, "b", cx));
}

/// A disabled batch can't show its per-row refusals. Its help must explain both the retired agent and the
/// second session whose Replace would end a running tab.
#[gpui::test]
fn a_disabled_batch_explains_both_a_retired_agent_and_a_live_tab(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(
            &[(ended("a").cursor_agent(), 0), (unresumable("b"), 1)],
            false,
        ),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    assert_eq!(count(cx).as_deref(), Some("2 marked"));
    let help = hover_help(cx, START_ID).expect("the unavailable action explains why");
    for words in ["Replace with", "retired sessions", "something running"] {
        assert!(help.contains(words), "{help}");
    }
    test_support::click(cx, START_ID);
    test_support::settle(cx);
    assert!(settle_queries(&mut fake).is_empty());
    assert_eq!(label_of(cx, "session-outcome-a"), None);
    assert_eq!(label_of(cx, "session-outcome-b"), None);
}

/// Where the element drawn under `id` starts, as (top, left) in pixels: its place in reading order, since the bar wraps
/// its controls onto a second line in a narrow sidebar.
fn place(cx: &mut VisualTestContext, id: &'static str) -> (f32, f32) {
    let origin = test_support::bounds(cx, id).origin;
    (f32::from(origin.y), f32::from(origin.x))
}

// ---- When it is offered ----------------------------------------------------------------------------------------------

/// Why this matters: the action exists to start a fleet again after its host rebooted, and R-3V5KZ offers it only while
/// every marked displayed row, retired containerized sessions aside, has ended or lost its terminal, so a press never
/// mixes restarting what ended with replacing what still runs. Specified: with a exited, b interrupted, c running with
/// no terminal and e a retired session marked, the bar draws "Restart/Replace" between Stop and Delete with "Restart
/// when possible, Replace when not" as its help; marking d, which is running, takes it away; unmarking d brings it
/// back; and a bar whose marks are all retired draws none.
#[gpui::test]
fn restart_replace_is_offered_only_while_every_marked_session_has_ended(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(
            &[
                (ended("a"), 0),
                (session("b").status(json!({"state": "interrupted"})), 0),
                (session("c").terminal_missing(), 0),
                (session("d"), 0),
                (retired("e"), 0),
            ],
            false,
        ),
    );
    requests(&mut fake);
    mark(
        cx,
        &[
            "session-row-a",
            "session-row-b",
            "session-row-c",
            "session-row-e",
        ],
    );
    assert_eq!(count(cx).as_deref(), Some("4 marked"), "the premise");
    assert_eq!(label_of(cx, START_ID).as_deref(), Some(START_LABEL));
    let (stop, start, delete) = (
        place(cx, STOP_ID),
        place(cx, START_ID),
        place(cx, DELETE_ID),
    );
    assert!(
        stop < start && start < delete,
        "it comes after Stop and before Delete: {stop:?} {start:?} {delete:?}"
    );
    assert_eq!(hover_help(cx, START_ID).as_deref(), Some(START_HELP));

    mark(cx, &["session-row-d"]);
    assert!(!drawn(cx, START_ID), "a running session takes it away");
    mark(cx, &["session-row-d"]);
    assert!(drawn(cx, START_ID), "and unmarking it brings it back");

    mark(cx, &["session-row-a", "session-row-b", "session-row-c"]);
    assert_eq!(
        count(cx).as_deref(),
        Some("1 marked"),
        "the premise: only e"
    );
    assert!(!drawn(cx, START_ID), "retired marks alone offer nothing");
}

// ---- What each session gets ------------------------------------------------------------------------------------------

/// Why this matters: the hover help promises "Restart when possible, Replace when not", and a Replace discards a
/// conversation Restart would have kept (R-3XDE5: "A Restart that silently loses the conversation is a bug"). Nothing
/// asks, so a Replace must not end what the user was not told about: the helm makes the replacement before it removes
/// the source, so a guard refusing that removal would leave two sessions. Specified: with a exited and resumable, b
/// exited and not resumable, and c exited, not resumable and listing a tab, all on one host, a press asks nothing,
/// moves focus to the marked count, and sends a's Restart; c's row says [`REPLACE_WOULD_END`]'s line and nothing
/// goes to c; once a's Restart is answered, b's Replace goes with the nothing-alive guard and no YOLO consent; once
/// that is refused, b's row says so, and the batch has cleared a's and b's marks while c stays marked. Both the
/// first and the queued request must ask the host to check eligibility even when the listing hasn't changed.
#[gpui::test]
fn each_session_restarts_when_it_can_and_is_replaced_only_when_nothing_runs(
    cx: &mut TestAppContext,
) {
    let (mut fake, list, cx) = open_list(
        cx,
        snapshot(
            &[
                (ended("a"), 0),
                (unresumable("b"), 0),
                (unresumable("c"), 1),
            ],
            false,
        ),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b", "session-row-c"]);
    test_support::click(cx, START_ID);
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"), "Restart/Replace asks nothing");
    assert_eq!(focused_id(cx).as_deref(), Some(COUNT_ID));
    let first = settle_queries(&mut fake);
    assert_eq!(paths(&first), ["/api/sessions/a/restart"]);
    assert_eq!(field(&first[0], "bulk"), json!(true));
    assert_eq!(field(&first[0], "stop_if_running"), json!(false));
    assert_eq!(
        label_of(cx, "session-outcome-c").as_deref(),
        Some(format!("Replace: {REPLACE_WOULD_END}").as_str())
    );

    fake.reply(first[0].id, 200, Some(json!({})));
    test_support::settle(cx);
    let second = settle_queries(&mut fake);
    assert_eq!(paths(&second), ["/api/sessions/b/replace"]);
    assert_eq!(field(&second[0], "bulk"), json!(true));
    assert_eq!(field(&second[0], "only_if_nothing_alive"), json!(true));
    assert_eq!(field(&second[0], "only_if_agent_ended"), json!(false));
    assert_eq!(field(&second[0], "confirm_yolo"), json!(false));

    fake.reply(
        second[0].id,
        409,
        Some(json!("the host refused this operation")),
    );
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "session-outcome-b").as_deref(),
        Some("Replace: the host refused this operation")
    );
    assert!(
        settle_queries(&mut fake).is_empty(),
        "nothing more was sent"
    );
    assert!(
        !super::marking_tests::stored(&list, "a", cx),
        "a's mark is cleared"
    );
    assert!(
        !super::marking_tests::stored(&list, "b", cx),
        "b's mark is cleared"
    );
    assert!(
        super::marking_tests::stored(&list, "c", cx),
        "c was never the batch's, so it stays marked"
    );
}

/// Why this matters: Replace ends a session for good and asks nothing here, so an unmark handled in the same frame as
/// the press must hold. A line on that row would be wrong too, since the user no longer asked for anything there.
/// Specified: a (exited, not resumable, listing a tab, so that a press would leave it a line) and b (exited) are marked;
/// a is unmarked and Restart/Replace pressed within one frame, and b's Restart goes alone with no line on a's row.
#[gpui::test]
fn a_session_unmarked_just_before_restart_replace_is_left_out(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(&[(unresumable("a"), 1), (ended("b"), 0)], false),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    assert_eq!(count(cx).as_deref(), Some("2 marked"), "the premise");
    test_support::show_next_frame(cx);
    let button = test_support::center(cx, START_ID);
    let row = test_support::center(cx, "session-row-a");
    cx.update(|window, cx| {
        ctrl_click_before_redraw(row, window, cx);
        test_support::click_before_redraw(button, window, cx);
    });
    test_support::settle(cx);
    assert_eq!(
        paths(&settle_queries(&mut fake)),
        ["/api/sessions/b/restart"]
    );
    assert_eq!(label_of(cx, "session-outcome-a"), None);
}

/// Why this matters: as for a bulk Delete, a session the list no longer shows is not one the user can see they are
/// restarting (R-PTEYX), and Restart/Replace makes that check for itself. The helm goes on sending the open session while
/// the list leaves it out. Specified: with a (open) and b marked, both exited, a push that keeps a but no longer lists
/// it, and Restart/Replace pressed before the next frame, only b's Restart goes.
#[gpui::test]
fn a_session_the_list_just_lost_is_left_out_of_a_bulk_restart(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(ended("a"), 0), (ended("b"), 0)], false));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    assert_eq!(count(cx).as_deref(), Some("2 marked"), "the premise");
    test_support::show_next_frame(cx);
    let button = test_support::center(cx, START_ID);
    let meta = carrying(listing_meta(&["b"], 2, false), "a");
    let hidden = decode_changes(change(meta, &[], &[])).unwrap();
    cx.update(|window, cx| {
        let store = crate::session::current_store(cx).unwrap();
        store.update(cx, |store, cx| store.apply(&hidden, cx));
        test_support::click_before_redraw(button, window, cx);
    });
    test_support::settle(cx);
    assert_eq!(
        paths(&settle_queries(&mut fake)),
        ["/api/sessions/b/restart"]
    );
}

/// Why this matters: R-CR7XB: Skip session confirmations makes each action run "with consent from the state shown by
/// that render", and a row's own Replace then closes its tabs unasked, as its Restart stops a working agent unasked;
/// the batch must carry each row's own consent. With Skip on, a's Replace can close its tab but requires the agent
/// to stay down. Of the two running sessions missing their terminals, b can resume and its Restart can stop the
/// working agent. The Replace of c can also stop its agent but must refuse a new tab.
#[gpui::test]
fn with_confirmations_skipped_each_request_carries_the_drawn_rows_consent(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(
            &[
                (unresumable("a"), 1),
                (session("b").terminal_missing(), 0),
                (
                    session("c")
                        .terminal_missing()
                        .restart_offer("not_captured"),
                    0,
                ),
            ],
            true,
        ),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b", "session-row-c"]);
    test_support::click(cx, START_ID);
    test_support::settle(cx);
    let sent = settle_queries(&mut fake);
    assert_eq!(paths(&sent), ["/api/sessions/a/replace"]);
    assert_eq!(field(&sent[0], "bulk"), json!(true));
    assert_eq!(field(&sent[0], "only_if_agent_ended"), json!(true));
    assert_eq!(field(&sent[0], "only_if_nothing_alive"), json!(false));
    assert_eq!(field(&sent[0], "refuse_if_tabs_open"), Value::Null);
    fake.reply(sent[0].id, 409, Some(json!("refused")));
    test_support::settle(cx);
    let next = settle_queries(&mut fake);
    assert_eq!(paths(&next), ["/api/sessions/b/restart"]);
    assert_eq!(field(&next[0], "bulk"), json!(true));
    assert_eq!(field(&next[0], "stop_if_running"), json!(true));
    fake.reply(next[0].id, 409, Some(json!("refused")));
    test_support::settle(cx);
    let last = settle_queries(&mut fake);
    assert_eq!(paths(&last), ["/api/sessions/c/replace"]);
    assert_eq!(field(&last[0], "bulk"), json!(true));
    assert_eq!(field(&last[0], "only_if_agent_ended"), json!(false));
    assert_eq!(field(&last[0], "only_if_nothing_alive"), json!(false));
    assert_eq!(field(&last[0], "refuse_if_tabs_open"), json!(true));
}

/// A marked direct Error can be replaced without a question only with Skip on. The first request still has
/// to name the failed run, since even a matching live Error can describe a different agent by dispatch.
#[gpui::test]
fn a_skipped_marked_replace_requires_the_failed_run(cx: &mut TestAppContext) {
    let run = "ab".repeat(16);
    let source = session("a")
        .failed_direct(&run)
        .restart_offer("not_captured");
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(source, 0)], true));
    requests(&mut fake);
    mark(cx, &["session-row-a"]);
    assert_eq!(count(cx).as_deref(), Some("1 marked"));
    test_support::click(cx, START_ID);
    test_support::settle(cx);
    let sent = settle_queries(&mut fake);
    assert_eq!(paths(&sent), ["/api/sessions/a/replace"]);
    assert_eq!(field(&sent[0], "bulk"), json!(true));
    assert_eq!(field(&sent[0], "failed_run"), json!(run));
    assert_eq!(field(&sent[0], "refuse_if_tabs_open"), json!(true));
    assert_eq!(field(&sent[0], "only_if_agent_ended"), json!(false));
    assert_eq!(field(&sent[0], "only_if_nothing_alive"), json!(false));
}

/// Why this matters: before the listing could say a failed directly integrated agent had ended, a marked
/// Restart/Replace always left such a row out as something that might still run, even after the user stopped it.
/// Specified: with confirmations on and neither row resumable, a failed direct row whose agent may still run is left
/// out with [`REPLACE_WOULD_END`]'s line, while one whose listing shows its agent ended is replaced with the
/// nothing-alive guard and no failed run, as any ended session is (R-5939G).
#[gpui::test]
fn a_marked_replace_takes_a_failed_direct_agent_once_it_has_ended(cx: &mut TestAppContext) {
    let run = "ab".repeat(16);
    let live = session("a")
        .failed_direct(&run)
        .restart_offer("not_captured");
    let ended = session("b")
        .ended_failed_direct(&run)
        .restart_offer("not_captured");
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(live, 0), (ended, 0)], false));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, START_ID);
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"), "Restart/Replace asks nothing");
    let sent = settle_queries(&mut fake);
    assert_eq!(paths(&sent), ["/api/sessions/b/replace"]);
    assert_eq!(field(&sent[0], "bulk"), json!(true));
    assert_eq!(field(&sent[0], "only_if_nothing_alive"), json!(true));
    assert_eq!(field(&sent[0], "only_if_agent_ended"), json!(false));
    assert_eq!(field(&sent[0], "failed_run"), Value::Null);
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some(format!("Replace: {REPLACE_WOULD_END}").as_str())
    );
}

// ---- Pacing and progress ---------------------------------------------------------------------------------------------

/// Why this matters: R-YRP81: "Each bulk Stop, Delete or Restart/Replace batch sends one request at a time per host",
/// hosts independently; a fleet restarted at once would trip the supervisor's management limit. And a row whose Restart
/// waits says so, so the user can see which sessions are still starting. Specified: with a and b exited on one host and
/// c exited on another, a press sends a's and c's Restarts only; two seconds later a's row says "Restarting on
/// buildbox…"; once a's is answered, b's Restart goes, and nothing else.
#[gpui::test]
fn a_batch_restarts_one_session_per_host_at_a_time_and_each_row_shows_its_wait(
    cx: &mut TestAppContext,
) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(
            &[(ended("a"), 0), (ended("b"), 0), (ended("c").host(3), 0)],
            false,
        ),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b", "session-row-c"]);
    test_support::click(cx, START_ID);
    test_support::settle(cx);
    let first = settle_queries(&mut fake);
    assert_eq!(
        paths(&first),
        ["/api/sessions/a/restart", "/api/sessions/c/restart"]
    );

    test_support::advance(cx, PROGRESS_SHOWS_AFTER);
    assert_eq!(
        label_of(cx, "session-restart-progress-label-a").as_deref(),
        Some("Restarting on buildbox…")
    );

    fake.reply(first[0].id, 200, Some(json!({})));
    test_support::settle(cx);
    let next: Vec<FakeCommand> = fake.commands().into_iter().filter(starts).collect();
    assert_eq!(paths(&next), ["/api/sessions/b/restart"]);
}

// ---- What it leaves out ----------------------------------------------------------------------------------------------

/// Why this matters: R-87FAP: "Each refused row gets the ordinary action-specific not-started message", and a busy row
/// must not hold up the rest. Specified: with b's Rename in flight and a and b exited and marked, a press sends a's
/// Restart alone, and b's row says "Restart: not started, another operation was in progress. Try again."
#[gpui::test]
fn a_busy_row_says_it_was_not_started_and_the_rest_go_on(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(ended("a"), 0), (ended("b"), 0)], false));
    requests(&mut fake);
    start_rename("b", cx);
    let rename = fake.commands();
    assert_eq!(rename.len(), 1, "the premise: b's Rename is in flight");
    mark(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, START_ID);
    test_support::settle(cx);
    let sent: Vec<FakeCommand> = fake.commands().into_iter().filter(starts).collect();
    assert_eq!(paths(&sent), ["/api/sessions/a/restart"]);
    assert_eq!(
        label_of(cx, "session-outcome-b").as_deref(),
        Some("Restart: not started, another operation was in progress. Try again.")
    );
}

/// Why this matters: a suspended, stopped or changing environment withholds the supervisor's lifecycle verbs, so the
/// open session's header greys Restart and Replace there; a batch must say why it skipped such a session rather than
/// send a request bound to fail. Specified: with a exited in its own suspended sandbox and b exited on another host,
/// both marked, a press sends b's Restart alone and a's row says [`ENVIRONMENT_FROZEN`]'s line.
#[gpui::test]
fn a_session_in_a_frozen_environment_is_left_out_with_its_reason(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, suspended_at(0));
    let mut state = snapshot(&[(ended("a"), 0), (ended("b").host(3), 0)], false);
    state.push(registry(&host));
    let (mut fake, _list, cx) = open_list(cx, state);
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, START_ID);
    test_support::settle(cx);
    let sent = settle_queries(&mut fake);
    assert_eq!(paths(&sent), ["/api/sessions/b/restart"]);
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some(format!("Restart: {ENVIRONMENT_FROZEN}").as_str())
    );
}

/// Why this matters: a Cursor, old Grok or legacy session needs Replace with whatever its environment's state, so
/// telling the user to resume its environment and try again sends them round for nothing: the batch would still leave it
/// out. Specified: with a, an exited Cursor session in its own suspended sandbox, and b exited on another host, both
/// marked, a press sends b's Restart alone, and a's row keeps the frozen environment's state (R-QJK5S) followed by the
/// retired agent's Replace with advice, never [`ENVIRONMENT_FROZEN`]'s resume advice.
#[gpui::test]
fn a_cursor_session_in_a_frozen_environment_is_sent_to_replace_with(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, suspended_at(0));
    let mut state = snapshot(
        &[(ended("a").cursor_agent(), 0), (ended("b").host(3), 0)],
        false,
    );
    state.push(registry(&host));
    let (mut fake, _list, cx) = open_list(cx, state);
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    cx.update(|_, cx| {
        let environment = super::environment::of_key("a", cx).expect("a is in an environment");
        assert!(environment.frozen() && environment.deleting().is_none());
    });
    test_support::click(cx, START_ID);
    test_support::settle(cx);
    let sent = settle_queries(&mut fake);
    assert_eq!(paths(&sent), ["/api/sessions/b/restart"]);
    let line = label_of(cx, "session-outcome-a").expect("the omitted session gets its own line");
    assert_eq!(
        line,
        format!(
            "Replace: Not started — this session's host is suspended, stopped, or changing. {}.",
            super::replace::RETIRED_AGENT_REASON
        )
    );
}

/// Exercise R-QJK5S and R-2TZ5M by delivering a click to the old bar after the registry changes but before redraw.
/// Session b keeps the button enabled throughout. Only its Restart should go out. Session a should stay marked
/// with the reason its Replace was skipped.
fn start_during_environment_change(
    cx: &mut TestAppContext,
    shown: HostStateView,
    live: HostStateView,
    skip: bool,
    reason: &str,
) {
    // With confirmations on, an open tab would itself exclude session a. With Skip on, Replace would close it.
    let tabs = usize::from(skip);
    let mut state = snapshot(&[(unresumable("a"), tabs), (ended("b").host(1), 0)], skip);
    state.push(registry(&environment_host(
        Provider::Sandbox,
        shown.clone(),
    )));
    let (mut fake, _list, cx) = open_list(cx, state);
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    test_support::show_next_frame(cx);
    assert_eq!(markers(cx), ["a", "b"]);
    let position = test_support::center(cx, START_ID);

    // push_host would settle the window and replace the listener we want to exercise.
    let updated = registry(&environment_host(Provider::Sandbox, live.clone()));
    let changes = decode_changes(CollectionChanges {
        collection: updated.collection,
        meta: updated.meta,
        upsert: updated.entries,
        remove: Vec::new(),
    })
    .unwrap();
    cx.update(|window, cx| {
        assert_eq!(
            super::environment::of_key("a", cx).unwrap().host.state,
            shown
        );
        let store = crate::session::current_store(cx).unwrap();
        store.update(cx, |store, cx| store.apply(&changes, cx));
        assert_eq!(
            super::environment::of_key("a", cx).unwrap().host.state,
            live
        );
        test_support::click_before_redraw(position, window, cx);
    });
    test_support::settle(cx);
    let sent = settle_queries(&mut fake);
    assert_eq!(paths(&sent), ["/api/sessions/b/restart"]);
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        Some(format!("Replace: {reason}"))
    );
    fake.reply(sent[0].id, 200, Some(json!({})));
    test_support::settle(cx);
    assert_eq!(markers(cx), ["a"]);
}

/// A sandbox can reconnect without a user action in Farhelm. Its ended session must stay out of the
/// displayed batch even when nothing else would prevent Replace.
#[gpui::test]
fn a_reconnect_before_redraw_cannot_add_a_replace(cx: &mut TestAppContext) {
    start_during_environment_change(cx, suspended_at(0), connected(), false, ENVIRONMENT_FROZEN);
}

/// Skipping confirmations lets Replace close an open tab only on a session the bar offered to replace.
#[gpui::test]
fn a_reconnect_before_redraw_cannot_add_a_replace_with_confirmations_skipped(
    cx: &mut TestAppContext,
) {
    start_during_environment_change(cx, suspended_at(0), connected(), true, ENVIRONMENT_FROZEN);
}

/// Use a synthetic reversal of deletion to distinguish the saved deletion message from the generic advice
/// to resume a frozen sandbox. Even without a live refusal the marked session must keep the deletion message.
#[gpui::test]
fn a_reconnect_before_redraw_keeps_the_deletion_reason(cx: &mut TestAppContext) {
    start_during_environment_change(
        cx,
        deleting(None),
        connected(),
        false,
        ProviderUi(ProviderKind::Tensorlake).session_deleting_help(false),
    );
}

/// A user can't resume a sandbox once deletion starts. If both frames exclude the session, its row should
/// explain the deletion even though the button was drawn while the sandbox was suspended.
#[gpui::test]
fn deletion_before_redraw_supersedes_the_advice_to_resume(cx: &mut TestAppContext) {
    start_during_environment_change(
        cx,
        suspended_at(0),
        deleting(None),
        false,
        ProviderUi(ProviderKind::Tensorlake).session_deleting_help(false),
    );
}

/// A session the bar offered to replace still has to pass the live check if its sandbox suspends before
/// the click. The other session can restart independently.
#[gpui::test]
fn a_suspension_before_redraw_still_prevents_replace(cx: &mut TestAppContext) {
    start_during_environment_change(cx, connected(), suspended_at(0), false, ENVIRONMENT_FROZEN);
}

/// Why this matters: Restart and Replace start a session, and R-0762X says launches and changes to the host registry
/// exclude each other; the open session's header and card wait for a host change with its reason, and the bulk action
/// must too. Specified: with Add host's probe in flight and a exited and marked, Restart/Replace's help is "Wait for
/// the host change to finish", and a click on the busy button sends no Restart, leaves a's row no line and keeps its
/// mark. (A host change that begins while rows wait is
/// `a_host_change_that_begins_mid_batch_holds_back_the_rows_still_waiting`'s.)
#[gpui::test]
fn restart_replace_waits_for_a_host_change(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open_list(cx, snapshot(&[(ended("a"), 0)], false));
    requests(&mut fake);
    mark(cx, &["session-row-a"]);
    start_host_change(cx, HostChange::Probe);
    test_support::settle(cx);
    assert_eq!(
        hover_help(cx, START_ID).as_deref(),
        Some("Wait for the host change to finish")
    );
    test_support::click(cx, START_ID);
    test_support::settle(cx);
    assert!(
        !fake.commands().iter().any(starts),
        "nothing starts while the host change is in flight"
    );
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        None,
        "the busy button did nothing"
    );
    assert!(
        super::marking_tests::stored(&list, "a", cx),
        "a stays marked"
    );
}

/// Why this matters: a batch's rows wait for their host's turn, and a host change can begin meanwhile; a row reached
/// then must not start a session while the registry changes, and must say why. This is the turn-time check, which the
/// busy button alone cannot show. Specified: with a and b exited on one host and marked, a press sends a's Restart;
/// then Add host's probe goes out; once a's Restart is answered, b sends nothing and its row says "Restart: Wait for
/// the host change to finish".
#[gpui::test]
fn a_host_change_that_begins_mid_batch_holds_back_the_rows_still_waiting(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(ended("a"), 0), (ended("b"), 0)], false));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, START_ID);
    test_support::settle(cx);
    let first = settle_queries(&mut fake);
    assert_eq!(paths(&first), ["/api/sessions/a/restart"]);
    start_host_change(cx, HostChange::Probe);
    test_support::settle(cx);
    let probe = fake.commands();
    assert_eq!(probe.len(), 1, "the premise: the probe went out");

    fake.reply(first[0].id, 200, Some(json!({})));
    test_support::settle(cx);
    assert!(
        !fake.commands().iter().any(starts),
        "b waits for the host change rather than starting"
    );
    assert_eq!(
        label_of(cx, "session-outcome-b").as_deref(),
        Some("Restart: Wait for the host change to finish")
    );
}

/// Why this matters: a row waits for its host's turn after the press, and what it would get is frozen from the bar the
/// user saw; if the session changes meanwhile (a tab opened, so its Replace would now close something), sending the
/// frozen request would act on a state the user never saw, and a Replace's guard refusal would leave two sessions.
/// Specified: with a exited and resumable and b exited and not resumable, both on one host and marked, a press sends
/// a's Restart; b then lists a terminal tab; once a's Restart is answered, b sends nothing and its row says
/// [`CHANGED_WHILE_WAITING`]'s line.
#[gpui::test]
fn a_row_that_changes_while_it_waits_is_not_sent(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(&[(ended("a"), 0), (unresumable("b"), 0)], false),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, START_ID);
    test_support::settle(cx);
    let first = settle_queries(&mut fake);
    assert_eq!(paths(&first), ["/api/sessions/a/restart"]);
    fake.push(change(
        listing_meta(&["a", "b"], 2, false),
        &[unresumable("b").tabs(1)],
        &[],
    ));
    test_support::settle(cx);

    fake.reply(first[0].id, 200, Some(json!({})));
    test_support::settle(cx);
    assert!(!fake.commands().iter().any(starts), "b is not sent");
    assert_eq!(
        label_of(cx, "session-outcome-b").as_deref(),
        Some(format!("Replace: {CHANGED_WHILE_WAITING}").as_str())
    );
}

/// The list can lose track of a queued session just as its first conversation report reaches the supervisor.
/// Keep the hidden row's original target and guards, show the host's refusal when it returns, and let the rest of
/// the queue proceed. A visible row that gained Resume in the meantime must get neither Replace nor a new Restart.
#[gpui::test]
fn a_hidden_row_keeps_its_bulk_check_and_a_changed_offer_is_refused_locally(
    cx: &mut TestAppContext,
) {
    // Use the full reference here. With the row missing, the only route back to its host is the key in the queue.
    const B: &str = "11111111-1111-4111-8111-111111111111:fh-0123abcd";
    const ROW: &str = "session-row-11111111-1111-4111-8111-111111111111:fh-0123abcd";
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(
            &[
                (ended("a"), 0),
                (unresumable(B).title("b"), 0),
                (unresumable("c"), 0),
                (ended("d"), 0),
            ],
            false,
        ),
    );
    requests(&mut fake);
    mark(
        cx,
        &["session-row-a", ROW, "session-row-c", "session-row-d"],
    );
    assert_eq!(count(cx).as_deref(), Some("4 marked"));
    test_support::click(cx, START_ID);
    test_support::settle(cx);
    let first = settle_queries(&mut fake);
    assert_eq!(paths(&first), ["/api/sessions/a/restart"]);

    fake.push(change(
        listing_meta(&["a", "c", "d"], 4, true),
        &[ended("c")],
        &[B],
    ));
    test_support::settle(cx);
    assert!(!drawn(cx, ROW));
    assert!(drawn(cx, "session-row-c"));
    fake.reply(first[0].id, 200, Some(json!({})));
    test_support::settle(cx);
    let hidden = settle_queries(&mut fake);
    assert_eq!(
        paths(&hidden),
        ["/api/sessions/11111111-1111-4111-8111-111111111111%3Afh-0123abcd/replace"]
    );
    assert_eq!(field(&hidden[0], "bulk"), json!(true));
    assert_eq!(field(&hidden[0], "only_if_nothing_alive"), json!(true));
    let reason = "This session can now resume. Use Restart to keep its conversation.";
    fake.reply(hidden[0].id, 409, Some(json!(reason)));
    test_support::settle(cx);
    let last = settle_queries(&mut fake);
    assert_eq!(paths(&last), ["/api/sessions/d/restart"]);
    assert_eq!(
        label_of(cx, "session-outcome-c").as_deref(),
        Some(format!("Replace: {CHANGED_WHILE_WAITING}").as_str())
    );
    fake.reply(last[0].id, 200, Some(json!({})));
    test_support::settle(cx);
    fake.push(change(
        listing_meta(&["a", B, "c", "d"], 4, false),
        &[ended(B).title("b")],
        &[],
    ));
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, &format!("session-outcome-{B}")),
        Some(format!("Replace: {reason}"))
    );
    assert!(settle_queries(&mut fake).is_empty());
}

/// Why this matters: the plan offers the action only while "at least one marked session can be restarted or replaced";
/// a button that looks ready but starts nothing would leave the user guessing. Specified: with a and b exited, not
/// resumable and each listing a tab, both marked, the bar draws Restart/Replace with [`NONE_CAN_START`] as its help, and
/// a click sends nothing and leaves no line.
#[gpui::test]
fn the_button_is_unavailable_while_no_marked_session_could_start(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(&[(unresumable("a"), 1), (unresumable("b"), 1)], false),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    assert_eq!(hover_help(cx, START_ID).as_deref(), Some(NONE_CAN_START));
    test_support::click(cx, START_ID);
    test_support::settle(cx);
    assert!(!fake.commands().iter().any(starts), "nothing is sent");
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        None,
        "and nothing is said on the rows"
    );
}

/// Why this matters: the action never asks, so a double click is likely, and a second batch over rows the first holds
/// would leave each a false "another operation was in progress" line and clear the marks while the first still runs.
/// Specified: with a and b exited on one host and marked, two presses send a's Restart once; b's row has no line while
/// it waits; once a's is answered b's Restart goes, and nothing else.
#[gpui::test]
fn a_second_press_leaves_the_rows_already_starting_alone(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open_list(cx, snapshot(&[(ended("a"), 0), (ended("b"), 0)], false));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, START_ID);
    test_support::settle(cx);
    test_support::click(cx, START_ID);
    test_support::settle(cx);
    let first = settle_queries(&mut fake);
    assert_eq!(paths(&first), ["/api/sessions/a/restart"]);
    assert_eq!(
        label_of(cx, "session-outcome-b"),
        None,
        "b waits with no line"
    );
    assert!(
        super::marking_tests::stored(&list, "b", cx),
        "b stays marked"
    );
    fake.reply(first[0].id, 200, Some(json!({})));
    test_support::settle(cx);
    let next: Vec<FakeCommand> = fake.commands().into_iter().filter(starts).collect();
    assert_eq!(paths(&next), ["/api/sessions/b/restart"]);
}

// ---- Replace's own outcomes in a batch -------------------------------------------------------------------------------

/// Why this matters: a successful Replace removes its source, and the batch must still go on and finish; R-WPQ75: a
/// completed Replace "opens its replacement only if the source is still selected". Specified: with a open, exited and
/// not resumable, and b exited and not resumable, both on one host and marked, a press sends a's Replace; once the helm
/// lists n in a's place and answers with n's session, n is the open session and b's Replace goes; once that is refused,
/// no mark is left.
#[gpui::test]
fn a_replace_that_succeeds_opens_its_replacement_and_the_batch_goes_on(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(&[(unresumable("a"), 0), (unresumable("b"), 0)], false),
    );
    requests(&mut fake);
    assert_eq!(selected(cx).as_deref(), Some("a"), "the premise: a is open");
    mark(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, START_ID);
    test_support::settle(cx);
    let first = settle_queries(&mut fake);
    assert_eq!(paths(&first), ["/api/sessions/a/replace"]);

    fake.push(change(
        listing_meta(&["n", "b"], 2, false),
        &[session("n")],
        &["a"],
    ));
    test_support::settle(cx);
    fake.reply(first[0].id, 200, Some(session("n").entry().value));
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("n"), "the replacement opens");
    // The list's own writes for the new selection go out around b's Replace, and the fake answers in order, so every
    // command is answered here in the order sent, b's Replace with a refusal.
    let after = fake.commands();
    let sent: Vec<&FakeCommand> = after.iter().filter(|command| starts(command)).collect();
    assert_eq!(
        sent.iter()
            .map(|command| command.path.as_str())
            .collect::<Vec<_>>(),
        ["/api/sessions/b/replace"]
    );
    for command in &after {
        if starts(command) {
            fake.reply(command.id, 409, Some(json!("refused")));
        } else {
            fake.reply(command.id, 200, None);
        }
    }
    test_support::settle(cx);
    settle_queries(&mut fake);
    assert_eq!(count(cx), None, "the finished batch cleared its marks");
}

/// Why this matters: a host that asks before YOLO launches refuses a YOLO launch's Replace with its marker, and the
/// row's own Replace then asks the YOLO question on its row (R-QK6P5); in a batch the question must ask on that row
/// too, and the host's queue must still move on. Specified: with a and b exited and not resumable on one host and
/// marked, a press sends a's Replace; once the helm refuses it for YOLO, the YOLO question's Confirm is drawn in a's
/// row and b's Replace goes. The one-off answer must still request the batch's eligibility check after b settles.
#[gpui::test]
fn a_yolo_refusal_asks_on_its_row_and_the_queue_moves_on(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(&[(unresumable("a"), 0), (unresumable("b"), 0)], false),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, START_ID);
    test_support::settle(cx);
    let first = settle_queries(&mut fake);
    assert_eq!(paths(&first), ["/api/sessions/a/replace"]);
    assert_eq!(field(&first[0], "bulk"), json!(true));
    refuse_for_yolo(&mut fake, cx, first[0].id);
    assert!(
        drawn_inside(cx, "prompt-confirm", "session-item-a"),
        "the YOLO question asks on a's row"
    );
    let next = settle_queries(&mut fake);
    assert_eq!(paths(&next), ["/api/sessions/b/replace"]);
    fake.reply(next[0].id, 409, Some(json!("refused")));
    test_support::settle(cx);
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    let retry = settle_queries(&mut fake);
    assert_eq!(paths(&retry), ["/api/sessions/a/replace"]);
    assert_eq!(field(&retry[0], "bulk"), json!(true));
    assert_eq!(field(&retry[0], "confirm_yolo"), json!(true));
    assert_eq!(field(&retry[0], "only_if_nothing_alive"), json!(true));
}

/// Answer the YOLO question after a one-row batch has finished. Either alternative can outlive the batch, so the
/// question itself needs to retain the guard. The permanent answer also has to keep it across the setting write.
fn retry_bulk_replace(cx: &mut TestAppContext, answer: &'static str) -> FakeCommand {
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(unresumable("a"), 0)], false));
    requests(&mut fake);
    mark(cx, &["session-row-a"]);
    test_support::click(cx, START_ID);
    test_support::settle(cx);
    let first = settle_queries(&mut fake);
    assert_eq!(paths(&first), ["/api/sessions/a/replace"]);
    refuse_for_yolo(&mut fake, cx, first[0].id);
    assert_eq!(count(cx), None);
    assert!(drawn_inside(cx, answer, "session-item-a"));
    test_support::click(cx, answer);
    test_support::settle(cx);
    if answer == PERMANENT_REPLACE_ANSWER {
        let write = fake.commands();
        assert_eq!(paths(&write), ["/api/hosts/2/yolo-without-asking"]);
        fake.reply(write[0].id, 200, Some(json!({})));
        test_support::settle(cx);
    }
    let retry = settle_queries(&mut fake);
    assert_eq!(paths(&retry), ["/api/sessions/a/replace"]);
    assert_eq!(field(&retry[0], "bulk"), json!(true));
    assert_eq!(field(&retry[0], "only_if_nothing_alive"), json!(true));
    retry.into_iter().next().expect("the one Replace above")
}

/// A Guarded answer changes the replacement launch. Its source still belongs to the batch and must be checked.
#[gpui::test]
fn guarded_replace_keeps_the_batch_check(cx: &mut TestAppContext) {
    let retry = retry_bulk_replace(cx, "prompt-alternative-0");
    assert_eq!(field(&retry, "confirm_yolo"), json!(false));
    assert_eq!(
        field(&retry, "with")["launch"]["permissions"],
        json!("guarded")
    );
}

/// Saving permission for future YOLO launches mustn't turn this retry into an individual Replace.
#[gpui::test]
fn permanent_yolo_answer_keeps_the_batch_check(cx: &mut TestAppContext) {
    let retry = retry_bulk_replace(cx, PERMANENT_REPLACE_ANSWER);
    assert_eq!(field(&retry, "confirm_yolo"), json!(true));
    assert_eq!(field(&retry, "with"), Value::Null);
}
