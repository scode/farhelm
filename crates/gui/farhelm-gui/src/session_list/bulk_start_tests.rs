//! Tests of Restart/Replace on the marked bar and menu ([`super::bulk`], its "Restart/Replace" section): when they offer it,
//! what each marked session gets, when the press asks and what its answer covers, how a batch paces itself per host
//! and shows each row's wait, and which rows it leaves out and why. In the real main view over the helm client's fake,
//! as the bulk Stop and Delete tests run ([`super::bulk_tests`], whose fixtures these share).
//!
//! Mark rows by Ctrl-clicking (by range for the long list), then click Restart/Replace. Unless R-4B1FS
//! calls for a question, requests go out on that click. The fake answers commands in the order the window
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
    CHANGED_WHILE_ASKING, CHANGED_WHILE_WAITING, DELETE_ID, ENVIRONMENT_FROZEN, NONE_CAN_START,
    REPLACE_WOULD_END, START_ID, START_LABEL, STOP_ID,
};
use super::bulk_tests::{
    CLOSE_TABS, MAY_RUN, ORDER, assert_warnings, hold_marked_click, long_question,
    open_marked_menu, skip_notices,
};
use super::environment_tests::{
    Provider, connected, deleting, environment_host, push_host, registry, suspended_at,
};
use super::host_rail::tests::{filtered, hover_help, node};
use super::lifecycle_tests::{PERMANENT_REPLACE_ANSWER, drawn_inside, refuse_for_yolo};
use super::marking::{COUNT_ID, Gesture, MENU_ID, MENU_START_ID};
use super::marking_tests::{
    click_with, count, ctrl, ctrl_click_before_redraw, markers, open_list, requests, start_rename,
    stored,
};
use super::menu_tests::{drawn, ended, entry, label_of, push, snapshot};
use super::retired_tests::retired;
use super::tests::{Fixture, carrying, change, listing_meta, painted_frame, selected, session};
use crate::environment_ui::ProviderUi;
use crate::launcher::launch_tests::{HostChange, start_host_change};
use crate::session_list::outcome::{self, PROGRESS_SHOWS_AFTER};
use crate::test_support::{self, focused_id, show_next_frame};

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
fn unresumable(key: &'static str) -> Fixture {
    ended(key).restart_offer("not_captured")
}

/// `session` as one that lost its terminal while its agent still reads as running, and that Restart cannot resume: its
/// Replace would end an agent that may still run.
fn unresumable_running(key: &'static str) -> Fixture {
    session(key)
        .terminal_missing()
        .restart_offer("not_captured")
}

/// Press the bar's Restart/Replace and let the window settle, on its question if it asks.
fn press(cx: &mut VisualTestContext) {
    test_support::click(cx, START_ID);
    test_support::settle(cx);
}

/// Confirm the open question, once its current words have been on screen for a frame.
fn confirm(cx: &mut VisualTestContext) {
    show_next_frame(cx);
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
}

/// The keys of a to d whose row the open question lists, in that order.
fn listed(cx: &mut VisualTestContext) -> Vec<&'static str> {
    [
        ("a", "bulk-target-a"),
        ("b", "bulk-target-b"),
        ("c", "bulk-target-c"),
        ("d", "bulk-target-d"),
    ]
    .into_iter()
    .filter(|(_, row)| drawn(cx, row))
    .map(|(key, _)| key)
    .collect()
}

/// What the open question says the press does to `key`'s session.
fn consequence(cx: &mut VisualTestContext, key: &str) -> String {
    label_of(cx, &format!("bulk-target-consequence-{key}")).expect("the question lists the session")
}

/// Assert that the open question is titled `title`.
fn assert_asks(cx: &mut VisualTestContext, title: &str) {
    assert!(drawn(cx, "prompt"), "the press asks");
    let painted = painted_frame(cx);
    assert!(painted.iter().any(|text| text == title), "{painted:?}");
}

/// The bar and the marked menu must both explain the risk before a press that can run without a question.
pub(super) const START_HELP: &str = "Restart when possible, Replace when not\n\n\
                                     Restart can stop background jobs the agent started, even if the agent is idle or \
                                     has exited. It leaves separate terminal tabs running. \
                                     Replace can also stop background jobs and closes those tabs. It discards the old \
                                     session and its output.";

/// A resumable Claude session makes the warning depend on which rows this press can actually start.
fn claude_session(key: &'static str) -> Fixture {
    ended(key).agent_kind("claude-direct").launch(json!({
        "kind":"agent",
        "selection":{"harness":"claude-direct","permissions":"guarded","workspace_trust":true},
        "start":farhelm_proto::launch::claude_adapter_command(None).unwrap(),
        "resume":null
    }))
}

/// Restart alone can take effect on the first click, so the help has to
/// warn before the press. In a mixed batch only the resumed conversation
/// gets the warning in the question (R-ZHVGQ).
#[gpui::test]
fn marked_claude_restart_warns_in_help_and_the_mixed_question(cx: &mut TestAppContext) {
    let a = claude_session("a");
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(a, 0), (unresumable("b"), 0)], false));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    let warning = super::restart::CLAUDE_WARNING;
    assert!(hover_help(cx, START_ID).unwrap().contains(warning));
    press(cx);
    assert_asks(cx, "Restart 1 session and replace 1?");
    assert!(consequence(cx, "a").contains(warning));
    assert!(!consequence(cx, "b").contains(warning));
    assert!(settle_queries(&mut fake).is_empty());
}

/// A release over the same button can hit a different batch. Even if
/// the updated bar has been presented, the press began without consent
/// to restart the reappearing row. A fresh click can start the batch.
#[gpui::test]
fn a_held_bulk_restart_cannot_gain_a_hidden_target(cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton};
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(ended("a"), 0), (ended("b"), 0)], false));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    fake.push(change(filtered(&["a"], 2, 1), &[], &["b"]));
    test_support::settle(cx);
    show_next_frame(cx);
    assert_eq!(count(cx).as_deref(), Some("1 marked"));
    let at = test_support::center(cx, START_ID);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    push(&mut fake, &["a", "b"], &[(ended("b"), 0)], cx);
    show_next_frame(cx);
    assert_eq!(count(cx).as_deref(), Some("2 marked"));
    assert!(test_support::bounds(cx, START_ID).contains(&at));
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    test_support::settle(cx);
    assert!(settle_queries(&mut fake).is_empty());
    press(cx);
    assert_eq!(
        paths(&settle_queries(&mut fake)),
        ["/api/sessions/a/restart"]
    );
}

/// The words a Replace row starts with when it closes one tab.
const CLOSES_ONE_TAB: &str =
    "1 terminal tab is still open — replacing closes it and anything running inside.";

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
    if !skip {
        assert_eq!(listed(cx), ["c"]);
        confirm(cx);
    }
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
/// second session whose Replace would end a running agent.
#[gpui::test]
fn a_disabled_batch_explains_both_a_retired_and_a_running_agent(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(
            &[
                (ended("a").cursor_agent(), 0),
                (unresumable_running("b"), 0),
            ],
            false,
        ),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    assert_eq!(count(cx).as_deref(), Some("2 marked"));
    let help = hover_help(cx, START_ID).expect("the unavailable action explains why");
    for words in [
        "older versions of Farhelm",
        "an agent it no longer supports",
        "Replace with…",
        "may still be running",
        "needs resuming or is being deleted",
    ] {
        assert!(help.contains(words), "{help}");
    }
    assert!(!help.contains("retired sessions"), "{help}");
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
/// no terminal and e a retired session marked, the bar draws "Restart/Replace" between Stop and Delete. Its help
/// says "Restart when possible, Replace when not" and explains the risk to background jobs and which tabs survive.
/// Marking d, which is running, takes it away. Unmarking d brings it back. A bar whose marks are all retired draws none.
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
/// conversation Restart would have kept (R-3XDE5: "A Restart that silently loses the conversation is a bug"). With
/// confirmations on, a Replace that would end a running agent belongs to its session's own question, and a guard can't
/// stand in for it: the helm makes the replacement before it removes the source, so a refused removal would leave two
/// sessions (R-HEN3Y). Specified: with a exited and resumable, b exited and not resumable, and c not resumable with its
/// terminal gone while its agent reads as running, all on one host and listing no tabs, Cancel keeps all three
/// marks and sends nothing. Confirm on a second press covers a and b, moves focus to the marked count, and sends
/// a's Restart. Session c's row says [`REPLACE_WOULD_END`]'s line and nothing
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
                (unresumable_running("c"), 0),
            ],
            false,
        ),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b", "session-row-c"]);
    test_support::click(cx, START_ID);
    test_support::settle(cx);
    assert_asks(cx, "Restart 1 session and replace 1?");
    assert_eq!(listed(cx), ["a", "b"]);
    assert_eq!(consequence(cx, "a"), "Restarting resumes the conversation.");
    let warning = consequence(cx, "b");
    assert!(
        warning.contains("A fresh session with the same folder and settings replaces this one.")
    );
    assert!(warning.contains("You lose the old session and its output."));
    assert!(settle_queries(&mut fake).is_empty());
    test_support::click(cx, "prompt-cancel");
    test_support::settle(cx);
    assert!(settle_queries(&mut fake).is_empty());
    assert_eq!(markers(cx), ["a", "b", "c"]);
    press(cx);
    confirm(cx);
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

/// Why this matters: Replace ends a session for good, so an unmark handled in the same frame as the press must hold. A
/// line on that row would be wrong too, since the user no longer asked for anything there, and so would a question
/// about its tab.
/// Specified: a (exited, not resumable, listing a tab, so that a press would ask) and b (exited) are marked; a is
/// unmarked and Restart/Replace pressed within one frame, and b's Restart goes alone, unasked, with no line on a's row.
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
    assert!(!drawn(cx, "prompt"), "a's tab has no say any more");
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
/// that render", so the batch must carry each row's own consent, and must not carry more once the press has asked: an
/// answer covers what its row said (R-MSEN9). Specified, with Skip on and all three on one host: a lists a tab, so the
/// press asks about all three. The rows of b and c, which run with their terminals missing, say that their agents stop,
/// so ending either is in view before the answer. Once confirmed, a's Replace can close its tab but requires the agent
/// to stay down, b, which can resume, gets a Restart that can stop the working agent, and c's Replace can also stop its
/// agent but must refuse a new tab.
#[gpui::test]
fn with_confirmations_skipped_each_request_carries_the_drawn_rows_consent(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(
            &[
                (unresumable("a"), 1),
                (session("b").terminal_missing(), 0),
                (unresumable_running("c"), 0),
            ],
            true,
        ),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b", "session-row-c"]);
    press(cx);
    assert_asks(cx, "Restart 1 session and replace 2?");
    assert!(consequence(cx, "a").starts_with(CLOSES_ONE_TAB));
    assert_eq!(
        consequence(cx, "b"),
        "Restart stops the agent, then resumes the conversation."
    );
    assert!(
        consequence(cx, "c").starts_with("Still running — replacing kills the agent"),
        "{}",
        consequence(cx, "c")
    );
    confirm(cx);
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

/// A missing conversation can withdraw Resume. Restoring the file alone leaves
/// the offer at NotCaptured (codex_identity's missing transcript check). Only a
/// new press can replace the session, under that press's ordinary Skip rules.
fn retry_after_withdrawal(cx: &mut TestAppContext, skip: bool) {
    let (mut fake, list, cx) = open_list(cx, snapshot(&[(ended("a"), 0)], skip));
    requests(&mut fake);
    mark(cx, &["session-row-a"]);
    press(cx);
    let first = settle_queries(&mut fake);
    assert_eq!(paths(&first), ["/api/sessions/a/restart"]);
    assert_eq!(field(&first[0], "bulk"), json!(true));
    fake.reply(
        first[0].id,
        409,
        Some(json!("conversation missing or inconsistent")),
    );
    test_support::settle(cx);
    assert!(!stored(&list, "a", cx));
    assert!(
        label_of(cx, "session-outcome-a")
            .unwrap()
            .contains("conversation missing")
    );
    push(&mut fake, &["a"], &[(unresumable("a"), 0)], cx);
    assert!(
        settle_queries(&mut fake).is_empty(),
        "no automatic fallback"
    );

    mark(cx, &["session-row-a"]);
    press(cx);
    if !skip {
        assert_asks(cx, "Replace 1 session?");
        assert_eq!(listed(cx), ["a"]);
        assert!(consequence(cx, "a").contains("You lose the old session and its output."));
        assert!(settle_queries(&mut fake).is_empty());
        test_support::click(cx, "prompt-cancel");
        test_support::settle(cx);
        assert!(stored(&list, "a", cx));
        assert!(settle_queries(&mut fake).is_empty());
        press(cx);
        assert_asks(cx, "Replace 1 session?");
        confirm(cx);
    }
    let sent = settle_queries(&mut fake);
    assert_eq!(paths(&sent), ["/api/sessions/a/replace"]);
    assert_eq!(field(&sent[0], "bulk"), json!(true));
    assert_eq!(field(&sent[0], "only_if_nothing_alive"), json!(true));
}

/// Repeating the same gesture can now cost the session. Ask, let Cancel
/// keep the mark and require confirmation again on the next press.
#[gpui::test]
fn retry_after_a_refused_restart_asks_before_replacing(cx: &mut TestAppContext) {
    retry_after_withdrawal(cx, false);
}

/// A previous refusal adds no special exception to Skip. A tabless ended
/// session without a draft can still be replaced on the user's next click.
#[gpui::test]
fn retry_after_a_refused_restart_respects_skip(cx: &mut TestAppContext) {
    retry_after_withdrawal(cx, true);
}

/// With Skip on, one lost status on a Replace must hold the entire press for one answer.
/// Confirm still sends the batch marker and the guard against tabs opened since the warning.
#[gpui::test]
fn a_lost_status_on_a_replace_makes_the_whole_press_ask(cx: &mut TestAppContext) {
    let source = unresumable_running("a").status_lost();
    let (mut fake, _list, cx) =
        open_list(cx, snapshot(&[(source, 0), (ended("b").host(3), 0)], true));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    press(cx);
    assert_asks(cx, "Restart 1 session and replace 1?");
    assert_eq!(listed(cx), ["a", "b"]);
    assert!(consequence(cx, "a").contains("may still be running"));
    assert!(settle_queries(&mut fake).is_empty());
    confirm(cx);
    let sent = settle_queries(&mut fake);
    assert_eq!(
        paths(&sent),
        ["/api/sessions/a/replace", "/api/sessions/b/restart"]
    );
    assert_eq!(field(&sent[0], "bulk"), json!(true));
    assert_eq!(field(&sent[0], "only_if_agent_ended"), json!(false));
    assert_eq!(field(&sent[0], "only_if_nothing_alive"), json!(false));
    assert_eq!(field(&sent[0], "refuse_if_tabs_open"), json!(true));
}

/// An ordinary Replace beside a lost-status Restart must not borrow that Restart's status.
/// Neither row requires a question, and the Restart does not authorize stopping a working agent.
#[gpui::test]
fn a_lost_status_on_a_restart_does_not_make_the_press_ask(cx: &mut TestAppContext) {
    let source = session("a").terminal_missing().status_lost();
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(&[(source, 0), (unresumable("b").host(3), 0)], true),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    press(cx);
    assert!(!drawn(cx, "prompt"));
    let sent = settle_queries(&mut fake);
    assert_eq!(
        paths(&sent),
        ["/api/sessions/a/restart", "/api/sessions/b/replace"]
    );
    assert_eq!(field(&sent[0], "stop_if_running"), json!(false));
}

/// With normal confirmations the batch cannot take over for a possibly running agent's
/// own Replace. Leave that session marked with directions, even when another row can start.
#[gpui::test]
fn a_lost_status_keeps_replace_out_of_the_batch_with_confirmations_on(cx: &mut TestAppContext) {
    let source = unresumable_running("a").status_lost();
    let (mut fake, list, cx) = open_list(cx, snapshot(&[(source, 0), (ended("b"), 0)], false));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    press(cx);
    assert_eq!(
        paths(&settle_queries(&mut fake)),
        ["/api/sessions/b/restart"]
    );
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        Some(format!("Replace: {REPLACE_WOULD_END}"))
    );
    assert!(stored(&list, "a", cx));
}

/// A possibly running agent need not have lost its status. A tab alone still requires a
/// question before Replace closes it, even with Skip on.
#[gpui::test]
fn a_tab_beside_a_possibly_running_agent_makes_replace_ask(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(unresumable_running("a"), 1)], true));
    requests(&mut fake);
    mark(cx, &["session-row-a"]);
    press(cx);
    assert_asks(cx, "Replace 1 session?");
    assert!(consequence(cx, "a").starts_with(CLOSES_ONE_TAB));
    assert_warnings(cx, &[MAY_RUN, CLOSE_TABS]);
    assert!(settle_queries(&mut fake).is_empty());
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
    assert_eq!(listed(cx), ["b"]);
    confirm(cx);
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

// ---- When it asks ----------------------------------------------------------------------------------------------------

/// A draft can outlive the editor that wrote it. Seed that state directly so the tests can
/// also exercise changes with the question open or another request in flight.
fn keep_draft(key: &str, cx: &mut gpui::App) {
    let mut draft = crate::drafts::PromptDraft::default();
    draft.draft.text = "private prompt".to_owned();
    crate::drafts::keep_prompt(key, draft, cx);
    assert_eq!(crate::drafts::prompt_text(key, cx), Some("private prompt"));
}

/// Restart can stop an agent but keeps the session's tabs and draft. Count each risk
/// independently so d's tabs and draft don't inflate the losses on a and b.
#[gpui::test]
fn bulk_restart_replace_counts_only_the_sessions_at_risk(cx: &mut TestAppContext) {
    let run = "ab".repeat(16);
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(
            &[
                (unresumable("a"), 2),
                (
                    session("b")
                        .ended_failed_direct(&run)
                        .restart_offer("not_captured"),
                    0,
                ),
                (session("c").terminal_missing(), 0),
                (session("d").ended_failed_direct(&run), 1),
            ],
            false,
        ),
    );
    requests(&mut fake);
    cx.update(|_, cx| {
        keep_draft("b", cx);
        keep_draft("d", cx);
    });
    mark(
        cx,
        &[
            "session-row-a",
            "session-row-b",
            "session-row-c",
            "session-row-d",
        ],
    );
    press(cx);
    assert_asks(cx, "Restart 2 sessions and replace 2?");
    assert!(consequence(cx, "b").contains("unsent draft"));
    assert_warnings(
        cx,
        &[
            MAY_RUN,
            CLOSE_TABS,
            "Unsent drafts or message copies in 1 session will be lost.",
        ],
    );
}

/// A first tab on the last replacement changes what Confirm would close. The user must
/// see the new count even with that row offscreen. A click begun before the change must do nothing.
#[test]
fn bulk_replace_pins_a_late_tab_below_the_fold() {
    use crate::launcher::view_tests::{paints_words_whole, with_real_text_system};
    use crate::test_support::bounds;
    use gpui::{Modifiers, MouseButton};

    with_real_text_system(|cx| {
        // Give each replacement its own host so the fresh click sends both without
        // waiting for any of the 23 restarts on the first host to finish.
        let (mut fake, cx) = long_question(
            cx,
            START_ID,
            [(unresumable("x"), 1), (unresumable("y").host(3), 0)],
            None,
        );
        cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
        test_support::settle(cx);
        show_next_frame(cx);
        let check = |cx: &mut VisualTestContext, line: &str| {
            assert!(bounds(cx, "bulk-target-y").top() >= bounds(cx, "prompt-body").bottom());
            assert_warnings(cx, &[line]);
            assert!(paints_words_whole(cx, "prompt-top-band", line));
        };
        check(cx, CLOSE_TABS);
        let at = test_support::center(cx, "prompt-confirm");
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        push(&mut fake, &ORDER, &[(unresumable("y").host(3), 1)], cx);
        show_next_frame(cx);
        check(cx, "Open terminal tabs in 2 sessions will close.");
        assert!(bounds(cx, "prompt-confirm").contains(&at));
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        test_support::settle(cx);
        assert!(settle_queries(&mut fake).is_empty());
        assert!(drawn(cx, "prompt"));

        confirm(cx);
        let sent = settle_queries(&mut fake);
        assert_eq!(
            paths(&sent),
            [
                "/api/sessions/a/restart",
                "/api/sessions/x/replace",
                "/api/sessions/y/replace"
            ]
        );
        assert_eq!(field(&sent[2], "only_if_agent_ended"), json!(true));
    });
}

/// A listing that says the previous run ended can arrive while the conversation
/// has a live form. An immediate marked Restart must respect that answer too.
#[gpui::test]
fn card_warning_skips_marked_restart(cx: &mut TestAppContext) {
    // Keep a live terminal open. The failed session's own home is a recovery card.
    let row = session("b")
        .ended_failed_direct(&"ab".repeat(16))
        .restart_offer("resume");
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(session("a"), 0), (row, 0)], true));
    requests(&mut fake);
    super::bulk_tests::keep_answer(cx, "b");
    mark(cx, &["session-row-b"]);
    assert_eq!(selected(cx).as_deref(), Some("a"));
    test_support::focus_without_pressing(cx, START_ID);
    crate::layers_tests::cancel_card_warning(cx);
    assert!(test_support::terminal_focused(cx));
    test_support::keys(cx, "enter");
    assert!(!fake.commands().iter().any(starts));
}

/// With Skip on, only the replacement loses its draft. Ask before either request, identify
/// the loss without quoting the text, and let Cancel keep both drafts and both marks.
#[gpui::test]
fn a_draft_on_a_replace_makes_the_whole_press_ask(cx: &mut TestAppContext) {
    let run = "ab".repeat(16);
    let replace = session("a")
        .ended_failed_direct(&run)
        .restart_offer("not_captured");
    let restart = session("b").ended_failed_direct(&run).host(3);
    let (mut fake, list, cx) = open_list(cx, snapshot(&[(replace, 0), (restart, 0)], true));
    requests(&mut fake);
    cx.update(|_, cx| {
        keep_draft("a", cx);
        keep_draft("b", cx);
    });
    mark(cx, &["session-row-a", "session-row-b"]);
    press(cx);
    assert_asks(cx, "Restart 1 session and replace 1?");
    assert!(consequence(cx, "a").contains("unsent draft"));
    assert!(!consequence(cx, "a").contains("private prompt"));
    assert!(!consequence(cx, "b").contains("draft"));
    assert!(settle_queries(&mut fake).is_empty());
    test_support::click(cx, "prompt-cancel");
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"));
    assert!(settle_queries(&mut fake).is_empty());
    for key in ["a", "b"] {
        assert!(stored(&list, key, cx));
        cx.update(|_, cx| assert_eq!(crate::drafts::prompt_text(key, cx), Some("private prompt")));
    }
    press(cx);
    confirm(cx);
    let sent = settle_queries(&mut fake);
    assert_eq!(
        paths(&sent),
        ["/api/sessions/a/replace", "/api/sessions/b/restart"]
    );
    assert_eq!(field(&sent[0], "only_if_nothing_alive"), json!(true));
    cx.update(|_, cx| assert_eq!(crate::drafts::prompt_text("b", cx), Some("private prompt")));
}

/// One real draft makes a marked batch ask even with Skip on. A neighboring
/// replacement with only history must not inherit the same loss warning.
/// Clearing the real draft makes the next press send both guarded requests.
#[gpui::test]
fn only_the_marked_replacement_with_unfinished_text_warns(cx: &mut TestAppContext) {
    let replace = |key| {
        session(key)
            .ended_failed_direct(&"ab".repeat(16))
            .restart_offer("not_captured")
    };
    let rows = [(replace("a"), 0), (replace("b").host(3), 0)];
    let (mut fake, _list, cx) = open_list(cx, snapshot(&rows, true));
    requests(&mut fake);
    cx.update(|_, cx| {
        super::lifecycle_tests::keep_history_and_whitespace("a", cx);
        keep_draft("b", cx);
    });
    mark(cx, &["session-row-a", "session-row-b"]);
    press(cx);
    assert!(!consequence(cx, "a").contains("unsent draft"));
    assert!(consequence(cx, "b").contains("unsent draft"));
    assert!(settle_queries(&mut fake).is_empty());
    test_support::click(cx, "prompt-cancel");
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"));
    assert!(settle_queries(&mut fake).is_empty());
    cx.update(|_, cx| {
        crate::drafts::keep_prompt("b", Default::default(), cx);
        assert!(crate::drafts::prompt("b", cx).is_none());
    });
    press(cx);
    assert!(!drawn(cx, "prompt"));
    let sent = settle_queries(&mut fake);
    assert_eq!(
        paths(&sent),
        ["/api/sessions/a/replace", "/api/sessions/b/replace"]
    );
    for request in &sent {
        assert_eq!(field(request, "only_if_nothing_alive"), json!(true));
    }
}

/// The only copy of a message makes the whole batch ask even with Skip on. A Restart
/// keeps its copy. A separate Replace with an unreliable last status needs its own
/// warning, and neither warning belongs on the other row.
#[gpui::test]
fn recovery_and_lost_status_warn_on_their_own_replacements(cx: &mut TestAppContext) {
    let run = "ab".repeat(16);
    let replace = session("a")
        .ended_failed_direct(&run)
        .restart_offer("not_captured");
    let restart = session("b").ended_failed_direct(&run).host(3);
    let lost = unresumable_running("c").status_lost().host(1);
    let (mut fake, _list, cx) =
        open_list(cx, snapshot(&[(replace, 0), (restart, 0), (lost, 0)], true));
    requests(&mut fake);
    cx.update(|_, cx| {
        for key in ["a", "b"] {
            crate::drafts::keep_initial(key, "private message".into(), cx);
            assert!(crate::drafts::prompt_text(key, cx).is_none());
            assert!(crate::drafts::replacement_loss(key, cx));
        }
    });
    mark(cx, &["session-row-a", "session-row-b"]);
    press(cx);
    assert_asks(cx, "Restart 1 session and replace 1?");
    let words = consequence(cx, "a");
    assert!(words.contains("failed or unconfirmed messages") && !words.contains("private message"));
    assert!(!consequence(cx, "b").contains("unconfirmed"));
    assert!(settle_queries(&mut fake).is_empty());
    test_support::click(cx, "prompt-cancel");
    test_support::settle(cx);
    assert!(settle_queries(&mut fake).is_empty());
    mark(cx, &["session-row-c"]);
    press(cx);
    assert_asks(cx, "Restart 1 session and replace 2?");
    assert_eq!(consequence(cx, "a"), words);
    assert!(!words.contains("may still be running"));
    assert!(!consequence(cx, "b").contains("unconfirmed"));
    let lost = consequence(cx, "c");
    assert!(lost.contains("may still be running") && !lost.contains("unconfirmed"));
    assert!(settle_queries(&mut fake).is_empty());
    confirm(cx);
    let sent = settle_queries(&mut fake);
    assert_eq!(
        paths(&sent),
        [
            "/api/sessions/a/replace",
            "/api/sessions/b/restart",
            "/api/sessions/c/replace"
        ]
    );
}

/// A local draft can appear without a new listing. Reword the open question and keep
/// the independent warning about the agent whose last known status is unreliable.
#[gpui::test]
fn a_draft_rewords_a_lost_status_question(cx: &mut TestAppContext) {
    let source = unresumable_running("a").status_lost();
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(source, 0)], true));
    requests(&mut fake);
    mark(cx, &["session-row-a"]);
    press(cx);
    assert!(consequence(cx, "a").contains("may still be running"));
    assert!(!consequence(cx, "a").contains("draft"));
    cx.update(|_, cx| keep_draft("a", cx));
    test_support::settle(cx);
    let words = consequence(cx, "a");
    assert!(
        words.contains("may still be running") && words.contains("unsent draft"),
        "{words}"
    );
    assert!(settle_queries(&mut fake).is_empty());
    confirm(cx);
    let sent = settle_queries(&mut fake);
    assert_eq!(paths(&sent), ["/api/sessions/a/replace"]);
    assert_eq!(field(&sent[0], "refuse_if_tabs_open"), json!(true));
}

/// A draft may appear in the same update as Confirm, before the list gets to reword.
/// A click on the old question cannot authorize discarding that draft.
#[gpui::test]
fn a_confirm_that_beats_the_draft_warning_cannot_replace(cx: &mut TestAppContext) {
    let source = session("a")
        .ended_failed_direct(&"ab".repeat(16))
        .restart_offer("not_captured");
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(source, 0)], false));
    requests(&mut fake);
    mark(cx, &["session-row-a"]);
    press(cx);
    assert!(!consequence(cx, "a").contains("draft"));
    show_next_frame(cx);
    let button = test_support::center(cx, "prompt-confirm");
    cx.update(|window, cx| {
        keep_draft("a", cx);
        test_support::click_before_redraw(button, window, cx);
    });
    test_support::settle(cx);
    assert!(settle_queries(&mut fake).is_empty());
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        Some(format!("Replace: {CHANGED_WHILE_ASKING}"))
    );
    assert_eq!(markers(cx), ["a"]);
}

/// A batch waits for the first reply before sending the second request to the same host. Check the
/// lock on the session key even for an ended chat, since it could reopen before its turn. Only the
/// Replace takes this lock, and a refusal must release it even if the row stays marked.
#[gpui::test]
fn bulk_replace_locks_a_queued_session_before_dispatch(cx: &mut TestAppContext) {
    use super::replace::{ReplaceLock, lock_state};

    let run = "ab".repeat(16);
    let restart = session("a").ended_failed_direct(&run);
    let replace = session("b")
        .ended_failed_direct(&run)
        .restart_offer("not_captured");
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(restart, 0), (replace, 0)], false));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    press(cx);
    assert_eq!(listed(cx), ["a", "b"]);
    assert_eq!(cx.update(|_, cx| lock_state("b", cx)), None);
    confirm(cx);
    let first = settle_queries(&mut fake);
    assert_eq!(paths(&first), ["/api/sessions/a/restart"]);
    assert_eq!(cx.update(|_, cx| lock_state("a", cx)), None);
    assert_eq!(
        cx.update(|_, cx| lock_state("b", cx)),
        Some(ReplaceLock::InFlight)
    );

    fake.reply(first[0].id, 409, Some(json!("restart refused")));
    test_support::settle(cx);
    let next = settle_queries(&mut fake);
    assert_eq!(paths(&next), ["/api/sessions/b/replace"]);
    assert_eq!(field(&next[0], "bulk"), json!(true));
    assert_eq!(
        cx.update(|_, cx| lock_state("b", cx)),
        Some(ReplaceLock::InFlight)
    );
    fake.reply(next[0].id, 409, Some(json!("replace refused")));
    test_support::settle(cx);
    assert_eq!(cx.update(|_, cx| lock_state("b", cx)), None);
}

/// A draft on the Restart must not make Skip ask. A new one on the queued Replace
/// invalidates that press even though the host's listing and guards haven't changed.
#[gpui::test]
fn a_draft_appearing_while_a_replace_waits_keeps_it_marked(cx: &mut TestAppContext) {
    let run = "ab".repeat(16);
    let restart = session("a").ended_failed_direct(&run);
    let replace = session("b")
        .ended_failed_direct(&run)
        .restart_offer("not_captured");
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(restart, 0), (replace, 0)], true));
    requests(&mut fake);
    cx.update(|_, cx| keep_draft("a", cx));
    mark(cx, &["session-row-a", "session-row-b"]);
    press(cx);
    assert!(!drawn(cx, "prompt"));
    let sent = settle_queries(&mut fake);
    assert_eq!(paths(&sent), ["/api/sessions/a/restart"]);
    cx.update(|_, cx| keep_draft("b", cx));
    fake.reply(sent[0].id, 200, Some(json!({})));
    test_support::settle(cx);
    assert!(!fake.commands().iter().any(starts));
    assert_eq!(
        label_of(cx, "session-outcome-b"),
        Some(format!("Replace: {CHANGED_WHILE_WAITING}"))
    );
    assert_eq!(markers(cx), ["b"]);
}

/// Two sessions with tabs and one without, each on its own host so that a confirmed batch sends all three at once,
/// with Skip session confirmations as `skip`: the press asks once about all of them, Cancel sends nothing and keeps the
/// marks, and Confirm sends each Replace with the guard its row showed.
fn asks_once_about_every_session(cx: &mut TestAppContext, skip: bool) {
    let (mut fake, list, cx) = open_list(
        cx,
        snapshot(
            &[
                (unresumable("a"), 1),
                (unresumable("b").host(3), 2),
                (unresumable("c").host(1), 0),
            ],
            skip,
        ),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b", "session-row-c"]);
    press(cx);
    assert_asks(cx, "Replace 3 sessions?");
    assert_eq!(listed(cx), ["a", "b", "c"]);
    assert!(consequence(cx, "a").starts_with(CLOSES_ONE_TAB));
    assert!(consequence(cx, "b").starts_with("2 terminal tabs are still open"));
    assert!(
        consequence(cx, "c").starts_with("Replacing discards the conversation"),
        "{}",
        consequence(cx, "c")
    );

    test_support::click(cx, "prompt-cancel");
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"), "Cancel closes the question");
    assert!(
        settle_queries(&mut fake).is_empty(),
        "Cancel sends nothing, for the session without tabs either"
    );
    for key in ["a", "b", "c"] {
        assert!(stored(&list, key, cx), "{key} stays marked");
        assert_eq!(label_of(cx, &format!("session-outcome-{key}")), None);
    }

    press(cx);
    assert_asks(cx, "Replace 3 sessions?");
    confirm(cx);
    assert!(!drawn(cx, "prompt"));
    assert_eq!(focused_id(cx).as_deref(), Some(COUNT_ID));
    let sent = settle_queries(&mut fake);
    assert_eq!(
        paths(&sent),
        [
            "/api/sessions/a/replace",
            "/api/sessions/b/replace",
            "/api/sessions/c/replace"
        ]
    );
    for (command, tabs) in sent.iter().zip([true, true, false]) {
        assert_eq!(field(command, "bulk"), json!(true));
        assert_eq!(field(command, "only_if_agent_ended"), json!(tabs));
        assert_eq!(field(command, "only_if_nothing_alive"), json!(!tabs));
    }
}

/// Why this matters: before the press could ask, confirmations on left a session with open tabs out of the batch, so
/// people who want confirmations got less than people who turned them off. The maintainer decided on 2026-12-24 that
/// the press asks once instead (R-4B1FS, R-HEN3Y).
#[gpui::test]
fn one_question_covers_a_press_that_would_close_tabs(cx: &mut TestAppContext) {
    asks_once_about_every_session(cx, false);
}

/// Why this matters: with Skip session confirmations on, the batch used to close these tabs on the click, and nothing
/// in the list shows that a marked session has any (R-CR7XB).
#[gpui::test]
fn with_confirmations_skipped_a_press_that_would_close_tabs_still_asks(cx: &mut TestAppContext) {
    asks_once_about_every_session(cx, true);
}

/// A Restart keeps the tabs, so an all-resume batch still runs immediately (R-4B1FS, R-CH7N8).
#[gpui::test]
fn a_restarted_sessions_tabs_do_not_make_the_press_ask(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(&[(ended("a"), 2), (ended("b").host(3), 0)], false),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    press(cx);
    assert!(!drawn(cx, "prompt"));
    assert_eq!(
        paths(&settle_queries(&mut fake)),
        ["/api/sessions/a/restart", "/api/sessions/b/restart"]
    );
}

/// With Skip on, a Restart's tabs must not trigger the exception for tabs a Replace would close.
#[gpui::test]
fn with_confirmations_skipped_a_restarted_sessions_tabs_do_not_ask(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(&[(ended("a"), 2), (unresumable("b").host(3), 0)], true),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    press(cx);
    assert!(!drawn(cx, "prompt"), "no tab would close, so nothing asks");
    assert_eq!(
        paths(&settle_queries(&mut fake)),
        ["/api/sessions/a/restart", "/api/sessions/b/replace"]
    );
}

/// A question about replacing ended sessions cannot authorize ending an agent that might still run.
/// R-HEN3Y reserves that decision for the session's own Replace.
/// Specified: with a not resumable, its terminal gone while its agent reads as running, and listing a tab, and b ended
/// with a tab, the press asks about b alone and a's row says [`REPLACE_WOULD_END`]'s line; Confirm sends only b's
/// Replace, and a stays marked.
#[gpui::test]
fn a_possibly_running_agent_stays_out_of_the_question(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open_list(
        cx,
        snapshot(
            &[(unresumable_running("a"), 1), (unresumable("b"), 1)],
            false,
        ),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    press(cx);
    assert_asks(cx, "Replace 1 session?");
    assert_eq!(listed(cx), ["b"]);
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        Some(format!("Replace: {REPLACE_WOULD_END}"))
    );
    confirm(cx);
    let sent = settle_queries(&mut fake);
    assert_eq!(paths(&sent), ["/api/sessions/b/replace"]);
    assert_eq!(field(&sent[0], "only_if_agent_ended"), json!(true));
    assert!(stored(&list, "a", cx));
}

/// Why this matters: the question can stay open while its sessions change, and Confirm authorizes the words on screen
/// (R-G7ACS), so those words and the requests must move together. A question that closed once its last tab went would
/// let the next press, meant for it, act unasked. Specified, all on their own hosts: with a listing a tab, b none and c
/// none, the question asks to replace three. A tab opening in b and c gaining a conversation to resume reword both rows
/// and the title. Then every tab goes: the question stays open, and Confirm sends a's and b's Replaces guarded on
/// nothing being alive, and c's Restart.
#[gpui::test]
fn the_question_follows_tabs_and_a_session_that_can_resume(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(
            &[
                (unresumable("a"), 1),
                (unresumable("b").host(3), 0),
                (unresumable("c").host(1), 0),
            ],
            false,
        ),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b", "session-row-c"]);
    press(cx);
    assert_asks(cx, "Replace 3 sessions?");

    push(
        &mut fake,
        &["a", "b", "c"],
        &[(unresumable("b").host(3), 1), (ended("c").host(1), 0)],
        cx,
    );
    assert_asks(cx, "Restart 1 session and replace 2?");
    assert!(consequence(cx, "b").starts_with(CLOSES_ONE_TAB));
    assert_eq!(consequence(cx, "c"), "Restarting resumes the conversation.");

    push(
        &mut fake,
        &["a", "b", "c"],
        &[(unresumable("a"), 0), (unresumable("b").host(3), 0)],
        cx,
    );
    assert_asks(cx, "Restart 1 session and replace 2?");
    assert!(!consequence(cx, "a").contains("terminal tab"));
    settle_queries(&mut fake);
    confirm(cx);
    let sent = settle_queries(&mut fake);
    assert_eq!(
        paths(&sent),
        [
            "/api/sessions/a/replace",
            "/api/sessions/b/replace",
            "/api/sessions/c/restart"
        ]
    );
    for command in &sent[..2] {
        assert_eq!(field(command, "only_if_nothing_alive"), json!(true));
    }
}

/// Why this matters: an answer may lose a target, never keep one the user took back (R-G7ACS), and the marks are what
/// says which sessions the user chose. The open question covers the list, so the mark is toggled in the list's own
/// state here. Specified: a and b both list a tab; with b unmarked while the question lists both, Confirm sends a's
/// Replace alone and says nothing on b's row.
#[gpui::test]
fn a_session_unmarked_while_the_question_is_open_is_not_sent(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open_list(
        cx,
        snapshot(
            &[(unresumable("a"), 1), (unresumable("b").host(3), 1)],
            false,
        ),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    press(cx);
    assert_eq!(listed(cx), ["a", "b"], "the premise");
    cx.update(|_, cx| {
        list.update(cx, |list, cx| {
            list.mark_rows(None, "b", Gesture::Toggle, cx)
        })
    });
    assert!(!stored(&list, "b", cx), "the premise");
    confirm(cx);
    assert_eq!(
        paths(&settle_queries(&mut fake)),
        ["/api/sessions/a/replace"]
    );
    assert_eq!(label_of(cx, "session-outcome-b"), None);
}

/// Why this matters: Restart/Replace asks through the same question as Stop and Delete, so a session a filter hides while
/// it is open would drop out just as silently (R-G7ACS). One that left the question with a line on its own row is
/// explained already.
///
/// Specified: of a, b and c, all asked about, a starts running again and leaves with its line, and a filter then hides a
/// and b. Confirm sends c's Replace alone and says that one session was skipped.
#[gpui::test]
fn a_session_hidden_while_the_question_is_open_is_reported(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open_list(
        cx,
        snapshot(
            &[
                (unresumable("a"), 1),
                (unresumable("b"), 1),
                (unresumable("c").host(3), 1),
            ],
            false,
        ),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b", "session-row-c"]);
    press(cx);
    assert_eq!(listed(cx), ["a", "b", "c"], "the premise");
    push(
        &mut fake,
        &["a", "b", "c"],
        &[(unresumable_running("a"), 1)],
        cx,
    );
    assert_eq!(listed(cx), ["b", "c"], "the premise: a left with a line");
    fake.push(change(filtered(&["c"], 3, 1), &[], &["a", "b"]));
    test_support::settle(cx);
    settle_queries(&mut fake);
    confirm(cx);
    assert_eq!(
        paths(&settle_queries(&mut fake)),
        ["/api/sessions/c/replace"]
    );
    assert!(stored(&list, "b", cx), "b stays marked");
    assert_eq!(
        skip_notices(cx),
        ["Restart/Replace skipped 1 session because the list no longer shows it."]
    );
}

/// A listed session's failed run is replaced by another that failed with the same words, with a resumable or not as
/// `offer` says. Nothing on a's row changed, so only the run's identity can tell that the agent behind it is one the
/// question never spoke for. a leaves with a line, and Confirm sends b's Replace alone.
fn a_newer_failed_run_leaves_the_question(cx: &mut TestAppContext, offer: &'static str) {
    let failed = |run: &str| session("a").failed_direct(run).restart_offer(offer);
    let (first, second) = ("ab".repeat(16), "cd".repeat(16));
    let (mut fake, list, cx) = open_list(
        cx,
        snapshot(&[(failed(&first), 1), (unresumable("b").host(3), 1)], true),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    press(cx);
    assert_eq!(listed(cx), ["a", "b"], "the premise");

    push(&mut fake, &["a", "b"], &[(failed(&second), 1)], cx);
    assert_eq!(listed(cx), ["b"]);
    let line = label_of(cx, "session-outcome-a").expect("a says why it left");
    assert!(line.ends_with(CHANGED_WHILE_ASKING), "{line}");
    settle_queries(&mut fake);
    confirm(cx);
    assert_eq!(
        paths(&settle_queries(&mut fake)),
        ["/api/sessions/b/replace"]
    );
    assert!(stored(&list, "a", cx), "a was never answered for");
}

/// Why this matters: the gap R-G7ACS accepts, where an open bulk question follows a newer failed run whose words look
/// the same, does not cover this one (R-4B1FS). A followed Replace would end the newer run's agent.
#[gpui::test]
fn a_replaced_session_whose_failed_run_changed_leaves_the_question(cx: &mut TestAppContext) {
    a_newer_failed_run_leaves_the_question(cx, "not_captured");
}

/// Why this matters: a Restart's request names no run, so nothing after the question would catch the change.
#[gpui::test]
fn a_restarted_session_whose_failed_run_changed_leaves_the_question(cx: &mut TestAppContext) {
    a_newer_failed_run_leaves_the_question(cx, "resume");
}

/// Why this matters: a failed agent that exits, or that the user stops, is still the run the question listed, and now
/// less would end. Dropping it would make the user press again for nothing. Specified: with confirmations skipped, a's
/// failed run may still run. Once its listing counts that same run as ended, a stays listed. The question says
/// the agent failed without promising cleanup, and Confirm sends the ended-agent guard and no failed run.
#[gpui::test]
fn a_listed_failed_run_that_ends_stays_in_the_question(cx: &mut TestAppContext) {
    let run = "ab".repeat(16);
    let offer = "not_captured";
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(
            &[(session("a").failed_direct(&run).restart_offer(offer), 1)],
            true,
        ),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a"]);
    press(cx);
    assert!(
        consequence(cx, "a").contains("may still be running"),
        "{}",
        consequence(cx, "a")
    );
    push(
        &mut fake,
        &["a"],
        &[(
            session("a").ended_failed_direct(&run).restart_offer(offer),
            1,
        )],
        cx,
    );
    let row = consequence(cx, "a");
    assert!(
        row.contains("The agent failed, but replacing still discards"),
        "{row}"
    );
    assert!(!row.contains("has ended"), "{row}");
    settle_queries(&mut fake);
    confirm(cx);
    let sent = settle_queries(&mut fake);
    assert_eq!(paths(&sent), ["/api/sessions/a/replace"]);
    assert_eq!(field(&sent[0], "only_if_agent_ended"), json!(true));
    assert_eq!(field(&sent[0], "failed_run"), Value::Null);
}

/// Why this matters: a terminal agent's row names no run, so its agent running again is the one sign that what the
/// question listed is over. With confirmations skipped, [`super::bulk`]'s guard for the row would now allow ending that
/// agent. Specified: with a resumable and b not, both ended and b listing a tab, a running again leaves the question
/// with a line; then b runs again too, which closes the question; and neither gets a request.
#[gpui::test]
fn a_session_whose_agent_runs_again_leaves_the_question(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(&[(ended("a"), 0), (unresumable("b"), 1)], true),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    press(cx);
    assert_eq!(listed(cx), ["a", "b"], "the premise");

    push(&mut fake, &["a", "b"], &[(session("a"), 0)], cx);
    assert_eq!(listed(cx), ["b"]);
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        Some(format!("Restart: {CHANGED_WHILE_ASKING}"))
    );

    push(
        &mut fake,
        &["a", "b"],
        &[(session("b").restart_offer("not_captured"), 1)],
        cx,
    );
    assert!(!drawn(cx, "prompt"), "no session is left to ask about");
    assert_eq!(
        label_of(cx, "session-outcome-b"),
        Some(format!("Replace: {CHANGED_WHILE_ASKING}"))
    );
    assert!(settle_queries(&mut fake).is_empty());
}

/// Why this matters: an agent can come back while its session still lists no terminal, and such a row stays one
/// Restart/Replace is for, so the check for that alone would let the question follow it to a run it never listed.
/// Specified: with confirmations skipped, a ended with its terminal gone and a tab, and its agent running again before
/// the terminal returns, a leaves the question.
#[gpui::test]
fn an_agent_back_before_its_terminal_leaves_the_question(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(&[(unresumable("a").terminal_missing(), 1)], true),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a"]);
    press(cx);
    assert_eq!(listed(cx), ["a"], "the premise");
    push(&mut fake, &["a"], &[(unresumable_running("a"), 1)], cx);
    assert!(!drawn(cx, "prompt"));
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        Some(format!("Replace: {CHANGED_WHILE_ASKING}"))
    );
    assert!(settle_queries(&mut fake).is_empty());
}

/// Why this matters: a sandbox can suspend while the question is open, and a Replace sent there is bound to fail.
/// Specified: with a in a running sandbox and b elsewhere, both listing a tab, the sandbox suspending takes a out of
/// the question with [`ENVIRONMENT_FROZEN`]'s line and leaves b.
#[gpui::test]
fn a_suspended_environment_takes_its_session_out_of_the_question(cx: &mut TestAppContext) {
    let host = |state| environment_host(Provider::Sandbox, state);
    let mut state = snapshot(
        &[(unresumable("a"), 1), (unresumable("b").host(3), 1)],
        false,
    );
    state.push(registry(&host(connected())));
    let (mut fake, _list, cx) = open_list(cx, state);
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    press(cx);
    assert_eq!(listed(cx), ["a", "b"], "the premise");
    push_host(&mut fake, &host(suspended_at(0)), cx);
    assert_eq!(listed(cx), ["b"]);
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        Some(format!("Replace: {ENVIRONMENT_FROZEN}"))
    );
}

/// Why this matters: an answer can reach the list after a listing changed and before the question was reworded for it.
/// A Restart names no run, so the check at the row's turn sees the same request and would send it to an agent the
/// question never listed. Specified: with a (a failed run that can resume) and b (a tab) listed, a listing with a's
/// newer failed run arrives and Confirm is clicked in the same update; b's Replace goes alone, and a's row says why.
#[gpui::test]
fn an_answer_that_beats_the_reword_drops_a_changed_run(cx: &mut TestAppContext) {
    let failed = |run: &str| session("a").failed_direct(run);
    let (first, second) = ("ab".repeat(16), "cd".repeat(16));
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(&[(failed(&first), 0), (unresumable("b").host(3), 1)], true),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    press(cx);
    assert_eq!(listed(cx), ["a", "b"], "the premise");
    show_next_frame(cx);
    let button = test_support::center(cx, "prompt-confirm");
    let mut changes = change(listing_meta(&["a", "b"], 2, false), &[], &[]);
    changes.upsert = vec![entry(&failed(&second), 0)];
    let changes = decode_changes(changes).unwrap();
    cx.update(|window, cx| {
        let store = crate::session::current_store(cx).unwrap();
        store.update(cx, |store, cx| store.apply(&changes, cx));
        test_support::click_before_redraw(button, window, cx);
    });
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"), "the premise: the answer landed");
    assert_eq!(
        paths(&settle_queries(&mut fake)),
        ["/api/sessions/b/replace"]
    );
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        Some(format!("Restart: {CHANGED_WHILE_ASKING}"))
    );
}

// ---- Pacing and progress ---------------------------------------------------------------------------------------------

/// While a owns the host's turn, b must show that the press took effect (R-E517W). Its row and pane
/// both draw the queue message but only the pane gives it the status role. Time behind a must not
/// count toward b's progress threshold, even when a itself has started showing a spinner.
#[gpui::test]
fn an_open_queued_session_shows_one_status_until_dispatch(cx: &mut TestAppContext) {
    for (fixture, surface, action) in [
        (ended("b"), "session-header", "restart"),
        (
            unresumable("b").status(json!({"state": "interrupted"})),
            "session-card",
            "replace",
        ),
    ] {
        let mut app = cx.new_app();
        let (mut fake, _list, cx) =
            open_list(&mut app, snapshot(&[(ended("a"), 0), (fixture, 0)], false));
        test_support::click(cx, "session-row-b");
        test_support::settle(cx);
        assert_eq!(selected(cx).as_deref(), Some("b"));
        requests(&mut fake);
        mark(cx, &["session-row-a", "session-row-b"]);
        press(cx);
        if action == "replace" {
            assert_eq!(listed(cx), ["a", "b"]);
            confirm(cx);
        }
        let first = settle_queries(&mut fake);
        assert_eq!(paths(&first), ["/api/sessions/a/restart"]);
        assert_eq!(cx.update(|_, cx| outcome::kept(cx)), Some((false, 1)));

        let waiting = format!("Waiting to {action}");
        let row = format!("session-{action}-queued-b");
        let pane = format!("{surface}-{action}-queued-b");
        let progress = format!("{surface}-{action}-progress-label-b");
        for slow in [false, true] {
            if slow {
                test_support::advance(cx, PROGRESS_SHOWS_AFTER);
            }
            assert_eq!(cx.update(|_, cx| outcome::spins("a", cx)), slow);
            assert!(!cx.update(|_, cx| outcome::spins("b", cx)));
            let nodes = test_support::frame(cx);
            let line = |id: &str| {
                nodes
                    .iter()
                    .find(|node| node.element_id.as_deref() == Some(id))
            };
            assert_eq!(line(&row).expect("row").role, None);
            let status = line(&pane).expect("pane");
            assert_eq!(status.role, Some(gpui::Role::Status));
            assert_eq!(test_support::spoken(status), Some(waiting.as_str()));
            for id in [&row, &pane] {
                let text = super::tests::texts_within(&nodes, id);
                assert_eq!(text.len(), 1, "{id} has no elapsed count");
                assert_eq!(&*text[0].text, waiting.as_str());
            }
            assert!(line(&progress).is_none());
        }

        fake.reply(first[0].id, 409, Some(json!("restart refused")));
        test_support::settle(cx);
        let next = settle_queries(&mut fake);
        assert_eq!(paths(&next), [format!("/api/sessions/b/{action}")]);
        assert!(!painted_frame(cx).contains(&waiting));
        assert_eq!(label_of(cx, &progress), None);
        assert!(!cx.update(|_, cx| outcome::spins("b", cx)));
        test_support::advance(cx, PROGRESS_SHOWS_AFTER);
        assert!(label_of(cx, &progress).is_some());
        assert!(cx.update(|_, cx| outcome::spins("b", cx)));
    }
}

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
/// A busy refusal counts towards the batch, so both marks clear when a finishes.
#[gpui::test]
fn a_busy_row_says_it_was_not_started_and_the_rest_go_on(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(ended("a"), 0), (ended("b"), 0)], false));
    requests(&mut fake);
    start_rename("b", cx);
    let rename = fake.commands();
    assert_eq!(rename.len(), 1, "the premise: b's Rename is in flight");
    mark(cx, &["session-row-a", "session-row-b"]);
    assert_eq!(markers(cx), ["a", "b"]);
    test_support::click(cx, START_ID);
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "session-outcome-b").as_deref(),
        Some("Restart: not started, another operation was in progress. Try again.")
    );
    fake.reply(rename[0].id, 200, None);
    let sent = settle_queries(&mut fake);
    assert_eq!(paths(&sent), ["/api/sessions/a/restart"]);
    fake.reply(sent[0].id, 200, Some(json!({})));
    test_support::settle(cx);
    assert!(markers(cx).is_empty());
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
    // Session a's tab would make the press ask, so a press that asks nothing shows that a had no part in it.
    let mut state = snapshot(&[(unresumable("a"), 1), (ended("b").host(1), 0)], skip);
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
    assert!(!drawn(cx, "prompt"), "the session left out has no say");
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

/// Skipping confirmations doesn't widen the batch either: only a session the bar offered to replace can be in it.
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
/// the host change to finish". Both marks clear even though the batch never sent b's request.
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
    assert_eq!(markers(cx), ["a", "b"]);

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
    assert!(markers(cx).is_empty());
}

/// Why this matters: a row waits for its host's turn after the press, and what it would get is frozen from the bar the
/// user saw; if the session changes meanwhile (a tab opened, so its Replace would now close something), sending the
/// frozen request would act on a state the user never saw, and a Replace's guard refusal would leave two sessions.
/// Specified: with a exited and resumable and b exited and not resumable, both on one host and marked, confirmation sends
/// a's Restart; b then lists a terminal tab; once a's Restart is answered, b sends nothing and its row says
/// [`CHANGED_WHILE_WAITING`]'s line. Only b stays marked for another try.
#[gpui::test]
fn a_row_that_changes_while_it_waits_is_not_sent(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(&[(ended("a"), 0), (unresumable("b"), 0)], false),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    assert_eq!(markers(cx), ["a", "b"]);
    press(cx);
    confirm(cx);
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
    assert_eq!(markers(cx), ["b"]);
}

/// Confirm a Replace of b with an open tab, then let it become resumable while waiting behind a. The answer
/// authorized neither a Restart of b nor discarding its newly available conversation. The same skip must respect
/// both the original marks and a newer choice made before the batch finishes.
fn change_after_confirmation(cx: &mut TestAppContext, unmark_b: bool) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(&[(ended("a"), 0), (unresumable("b"), 1)], false),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    press(cx);
    assert_eq!(listed(cx), ["a", "b"]);
    assert!(settle_queries(&mut fake).is_empty());
    confirm(cx);
    let first = settle_queries(&mut fake);
    assert_eq!(paths(&first), ["/api/sessions/a/restart"]);
    assert_eq!(markers(cx), ["a", "b"]);
    if unmark_b {
        click_with(cx, "session-row-b", ctrl());
        assert_eq!(markers(cx), ["a"]);
    }
    push(&mut fake, &["a", "b"], &[(ended("b"), 1)], cx);
    fake.reply(first[0].id, 200, Some(json!({})));
    test_support::settle(cx);
    assert!(!fake.commands().iter().any(starts));
    assert_eq!(
        label_of(cx, "session-outcome-b"),
        Some(format!("Replace: {CHANGED_WHILE_WAITING}"))
    );
    assert_eq!(markers(cx), if unmark_b { ["a"] } else { ["b"] });
}

/// The user can retry just the session skipped after Confirm. Its sibling already restarted and loses its mark.
#[gpui::test]
fn a_session_skipped_after_confirmation_stays_marked(cx: &mut TestAppContext) {
    change_after_confirmation(cx, false);
}

/// Unmarking the waiting session takes precedence over the batch. The skip must neither restore that mark nor
/// clear the one the user left on the session that restarted.
#[gpui::test]
fn a_waiting_skip_preserves_a_newer_selection(cx: &mut TestAppContext) {
    change_after_confirmation(cx, true);
}

/// With a and b on one host and a's Restart in flight, b's row changes from `before` to `after`, another run or agent whose
/// Restart would still be offered. Once a is answered, b must send nothing, say why and stay marked for retry.
fn a_newer_run_is_not_restarted(before: Fixture, after: Fixture, cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(ended("a"), 0), (before, 0)], false));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    assert_eq!(markers(cx), ["a", "b"]);
    press(cx);
    let first = settle_queries(&mut fake);
    assert_eq!(paths(&first), ["/api/sessions/a/restart"], "the premise");
    push(&mut fake, &["a", "b"], &[(after, 0)], cx);
    fake.reply(first[0].id, 200, Some(json!({})));
    test_support::settle(cx);
    assert!(!fake.commands().iter().any(starts), "b is not sent");
    assert_eq!(
        label_of(cx, "session-outcome-b"),
        Some(format!("Restart: {CHANGED_WHILE_WAITING}"))
    );
    assert_eq!(markers(cx), ["b"]);
}

/// Why this matters: a Restart names no run, so neither its request nor the host's check would notice that the failed
/// run the user acted on is another one now, and it would stop that run's agent. Specified: b's failed run changes to
/// a newer one while it waits behind a; b is not restarted.
#[gpui::test]
fn a_waiting_restart_is_not_sent_to_a_newer_failed_run(cx: &mut TestAppContext) {
    let failed = |run: &str| session("b").failed_direct(&run.repeat(16));
    a_newer_run_is_not_restarted(failed("ab"), failed("cd"), cx);
}

/// Both runs ended normally. Neither supplies a failed-run guard, so only
/// the generation can stop the queued Restart from acting on the second.
#[gpui::test]
fn a_waiting_restart_skips_a_newer_exited_run(cx: &mut TestAppContext) {
    a_newer_run_is_not_restarted(ended("b").direct_run(1), ended("b").direct_run(2), cx);
}

/// A terminal can exit twice with no permission summary. Its launch number
/// alone must stop an old queued request from restarting the new run.
#[gpui::test]
fn a_waiting_restart_skips_a_newer_terminal_exit(cx: &mut TestAppContext) {
    a_newer_run_is_not_restarted(ended("b").terminal_run(1), ended("b").terminal_run(2), cx);
}

/// A Restart that still looks identical can now name another run. Only a
/// press begun after the new listing appeared may restart it.
#[gpui::test]
fn a_held_restart_cannot_follow_a_newer_exited_run(cx: &mut TestAppContext) {
    check_a_held_restart_cannot_follow_a_newer_exited_run(cx, false);
}

/// Terminal rows have no direct permission summary. A new launch alone
/// must invalidate an answer or press that still looks applicable.
#[gpui::test]
fn a_held_restart_cannot_follow_a_newer_exited_run_terminal(cx: &mut TestAppContext) {
    check_a_held_restart_cannot_follow_a_newer_exited_run(cx, true);
}

/// Hold the words and action constant while varying only the run evidence.
fn check_a_held_restart_cannot_follow_a_newer_exited_run(cx: &mut TestAppContext, terminal: bool) {
    let run = |n| {
        if terminal {
            ended("a").terminal_run(n)
        } else {
            ended("a").direct_run(n)
        }
    };
    let row = |generation| (run(generation), 0);
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[row(1)], false));
    requests(&mut fake);
    mark(cx, &["session-row-a"]);
    assert_eq!(markers(cx), ["a"]);
    hold_marked_click(cx, START_ID, |cx| push(&mut fake, &["a"], &[row(2)], cx));
    assert!(settle_queries(&mut fake).is_empty());
    press(cx);
    assert_eq!(
        paths(&settle_queries(&mut fake)),
        ["/api/sessions/a/restart"]
    );
}

/// Why this matters: an agent can come back idle before its session lists a terminal again. An idle agent is stopped
/// unasked (R-ZHVGQ), so a Restart meant for the ended one would end it. Specified: b, ended with its terminal gone,
/// reads as idle while it waits behind a; b is not restarted.
#[gpui::test]
fn a_waiting_restart_is_not_sent_to_an_agent_that_came_back(cx: &mut TestAppContext) {
    let idle = session("b")
        .terminal_missing()
        .status(json!({ "state": "idle" }));
    a_newer_run_is_not_restarted(ended("b").terminal_missing(), idle, cx);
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
                (unresumable(B).title("b").agent_instance("second"), 0),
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
    press(cx);
    confirm(cx);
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
    assert_eq!(
        field(&hidden[0], "expected_agent_instance"),
        json!("second")
    );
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
        &[ended(B).title("b").agent_instance("second")],
        &[],
    ));
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, &format!("session-outcome-{B}")),
        Some(format!("Replace: {reason}"))
    );
    assert!(settle_queries(&mut fake).is_empty());
}

/// The disabled button can't put advice on the rows. When Replace could end either agent, its help must
/// point to individual confirmation. A click sends nothing and leaves no line.
#[gpui::test]
fn the_button_is_unavailable_while_no_marked_session_could_start(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(
            &[(unresumable_running("a"), 0), (unresumable_running("b"), 0)],
            false,
        ),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    assert_eq!(count(cx).as_deref(), Some("2 marked"));
    assert_eq!(
        hover_help(cx, START_ID).as_deref(),
        Some(
            "Marked sessions may still be running, and Replace would end them. Use Replace from the session menu to confirm."
        )
    );
    test_support::click(cx, START_ID);
    test_support::settle(cx);
    assert!(!fake.commands().iter().any(starts), "nothing is sent");
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        None,
        "and nothing is said on the rows"
    );
}

/// A stopped container blocks both Restart and Replace. Even a last-known running agent needs the
/// host back first, so the button should point to Resume for the whole selection.
#[gpui::test]
fn a_stopped_host_points_the_marked_sessions_to_resume(cx: &mut TestAppContext) {
    let host = environment_host(
        Provider::Container,
        HostStateView::Stopped { start_failed: None },
    );
    let mut state = snapshot(&[(ended("a"), 0), (unresumable_running("b"), 0)], false);
    state.push(registry(&host));
    let (_fake, _list, cx) = open_list(cx, state);
    mark(cx, &["session-row-a", "session-row-b"]);
    assert_eq!(count(cx).as_deref(), Some("2 marked"));
    assert_eq!(
        hover_help(cx, START_ID).as_deref(),
        Some("The host is suspended, stopped, or changing. Resume it, then try again.")
    );
}

/// Resuming the container can't make a Cursor launch reusable. Deletion in turn blocks even an
/// edited launch, so the same button must switch to the deletion reason and point to Hosts on failure.
#[gpui::test]
fn a_stopped_host_keeps_replace_with_advice_until_deletion(cx: &mut TestAppContext) {
    let host = environment_host(
        Provider::Container,
        HostStateView::Stopped { start_failed: None },
    );
    let mut state = snapshot(
        &[
            (ended("a").cursor_agent(), 0),
            (ended("b").cursor_command(), 0),
        ],
        false,
    );
    state.push(registry(&host));
    let (mut fake, _list, cx) = open_list(cx, state);
    mark(cx, &["session-row-a", "session-row-b"]);
    assert_eq!(count(cx).as_deref(), Some("2 marked"));
    cx.update(|_, cx| {
        for key in ["a", "b"] {
            assert!(super::environment::of_key(key, cx).is_some_and(|env| env.stopped()));
        }
    });
    assert_eq!(
        hover_help(cx, START_ID).as_deref(),
        Some(super::replace::RETIRED_AGENT_REASON)
    );

    for failure in [None, Some("could not delete")] {
        // Each assertion asks for a fresh hover. Leaving the pointer over
        // Restart/Replace can keep the previous tooltip on screen.
        let away = test_support::center(cx, COUNT_ID);
        cx.simulate_mouse_move(away, None, gpui::Modifiers::none());
        test_support::settle(cx);
        let host = environment_host(Provider::Container, deleting(failure));
        push_host(&mut fake, &host, cx);
        assert_eq!(count(cx).as_deref(), Some("2 marked"));
        assert_eq!(
            hover_help(cx, START_ID).as_deref(),
            Some(ProviderUi(ProviderKind::Podman).session_deleting_help(failure.is_some()))
        );
    }
}

/// Individual confirmation on one host and Resume on another call for different advice, but neither
/// session needs a new launch. Only adding a third session that needs an edit warrants Replace with…
/// advice, even though the first two reasons already differ.
#[gpui::test]
fn a_suspended_host_and_a_running_agent_need_no_launch_edit(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, suspended_at(0));
    let mut state = snapshot(
        &[
            (ended("a"), 0),
            (unresumable_running("b").host(3), 0),
            (ended("c").cursor_agent().host(3), 0),
        ],
        false,
    );
    state.push(registry(&host));
    let (_fake, _list, cx) = open_list(cx, state);
    mark(cx, &["session-row-a", "session-row-b"]);
    assert_eq!(count(cx).as_deref(), Some("2 marked"));
    let help = hover_help(cx, START_ID).expect("the disabled batch explains why");
    assert_eq!(help, NONE_CAN_START);
    assert!(!help.contains("Replace with"), "{help}");

    mark(cx, &["session-row-c"]);
    assert_eq!(count(cx).as_deref(), Some("3 marked"));
    let help = hover_help(cx, START_ID).expect("the disabled batch explains why");
    assert!(help.contains("Replace with…"), "{help}");
}

/// Both surfaces must explain the wait, even when only some of the marks could ever start.
const STARTING_HELP: &str = "The marked sessions that can start are already restarting, being replaced, or waiting their turn.";

/// Check the actual control as well as the help. A no-op click could also mean dispatch skipped every row.
fn assert_waiting(cx: &mut VisualTestContext, id: &'static str) {
    let nodes = test_support::frame(cx);
    assert!(node(&nodes, id).expect(id).disabled);
    assert_eq!(hover_help(cx, id).as_deref(), Some(STARTING_HELP));
}

/// A refusal frees the first row even as the next takes its turn. The open menu has to update in place
/// so a user can retry without dismissing and reopening it.
#[gpui::test]
fn a_refusal_reenables_the_bar_and_the_open_marked_menu(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(ended("a"), 0), (ended("b"), 0)], false));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    press(cx);
    let first = settle_queries(&mut fake);
    assert_eq!(paths(&first), ["/api/sessions/a/restart"]);
    assert_waiting(cx, START_ID);
    open_marked_menu(cx, "session-row-b");
    assert_waiting(cx, MENU_START_ID);
    let description = |cx: &mut VisualTestContext, expected: &str| {
        let nodes = test_support::frame(cx);
        assert!(
            super::tests::texts_within(&nodes, MENU_START_ID)
                .iter()
                .any(|text| text.text.as_ref() == expected)
        );
    };
    description(cx, STARTING_HELP);
    fake.reply(first[0].id, 409, Some(json!("restart refused")));
    test_support::settle(cx);
    assert_eq!(
        paths(&settle_queries(&mut fake)),
        ["/api/sessions/b/restart"]
    );
    assert!(drawn(cx, MENU_ID));
    description(cx, super::bulk::START_HELP);
    let nodes = test_support::frame(cx);
    for id in [START_ID, MENU_START_ID] {
        assert!(!node(&nodes, id).expect(id).disabled);
    }
}

/// Replacement holds both the current and queued rows, just as Restart does, even after confirmation closes.
#[gpui::test]
fn queued_replacements_leave_no_free_mark(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(&[(unresumable("a"), 0), (unresumable("b"), 0)], false),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    press(cx);
    confirm(cx);
    assert_eq!(
        paths(&settle_queries(&mut fake)),
        ["/api/sessions/a/replace"]
    );
    assert_eq!(
        label_of(cx, "session-replace-queued-b").as_deref(),
        Some("Waiting to replace")
    );
    assert_waiting(cx, START_ID);
}

/// Resuming the frozen host won't release the other host's start. A retired mark can't participate at all.
#[gpui::test]
fn unavailable_marks_do_not_hide_a_pending_restart(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, suspended_at(0));
    let mut state = snapshot(
        &[(ended("a"), 0), (ended("b").host(3), 0), (retired("c"), 0)],
        false,
    );
    state.push(registry(&host));
    let (mut fake, _list, cx) = open_list(cx, state);
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b", "session-row-c"]);
    assert_eq!(count(cx).as_deref(), Some("3 marked"));
    press(cx);
    assert_eq!(
        paths(&settle_queries(&mut fake)),
        ["/api/sessions/b/restart"]
    );
    assert_waiting(cx, START_ID);
}

/// Both presses see the enabled bar. Dispatch must check the live holds or the second press will
/// report a conflict on rows the first press has just admitted.
#[gpui::test]
fn a_second_press_before_redraw_skips_both_held_rows(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(ended("a"), 0), (ended("b"), 0)], false));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    show_next_frame(cx);
    let button = test_support::center(cx, START_ID);
    cx.update(|window, cx| {
        test_support::click_before_redraw(button, window, cx);
        for key in ["a", "b"] {
            assert_eq!(
                outcome::in_flight(key, cx),
                Some(crate::operations::Work::Restart)
            );
        }
        test_support::click_before_redraw(button, window, cx);
    });
    test_support::settle(cx);
    assert_eq!(
        paths(&settle_queries(&mut fake)),
        ["/api/sessions/a/restart"]
    );
    assert_eq!(markers(cx), ["a", "b"]);
    assert_eq!(
        label_of(cx, "session-restart-queued-b").as_deref(),
        Some("Waiting to restart")
    );
    assert_eq!(label_of(cx, "session-outcome-a"), None);
    assert_eq!(label_of(cx, "session-outcome-b"), None);
}

/// Adding c on another host enables another press. It must neither warn about resuming a again nor
/// disturb b's place behind a. Sending c proves the second press reached dispatch.
#[gpui::test]
fn a_second_press_leaves_the_rows_already_starting_alone(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open_list(
        cx,
        snapshot(
            &[
                (claude_session("a"), 0),
                (ended("b"), 0),
                (ended("c").host(3), 0),
            ],
            false,
        ),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    assert!(
        hover_help(cx, START_ID)
            .unwrap()
            .contains(super::restart::CLAUDE_WARNING)
    );
    press(cx);
    let first = settle_queries(&mut fake);
    assert_eq!(paths(&first), ["/api/sessions/a/restart"]);
    // The press dismissed the Claude warning. Leave the button before asking for fresh hover help.
    let away = test_support::center(cx, COUNT_ID);
    cx.simulate_mouse_move(away, None, gpui::Modifiers::none());
    test_support::settle(cx);
    assert_waiting(cx, START_ID);
    mark(cx, &["session-row-c"]);
    assert_eq!(hover_help(cx, START_ID).as_deref(), Some(START_HELP));
    press(cx);
    let second: Vec<_> = fake.commands().into_iter().filter(starts).collect();
    assert_eq!(paths(&second), ["/api/sessions/c/restart"]);
    assert_eq!(
        label_of(cx, "session-restart-queued-b").as_deref(),
        Some("Waiting to restart")
    );
    assert_eq!(
        label_of(cx, "session-outcome-b"),
        None,
        "no skip or refusal"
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

// ---- Changes under a held click -------------------------------------------------------------------------------------

/// Restart keeps the conversation. Even with Skip on, losing Resume under a held click
/// can't turn that click into consent to discard the session. Separate hosts make both
/// requests observable immediately on the fresh click.
fn lose_resume_during_click(cx: &mut TestAppContext, control: &'static str) {
    use farhelm_proto::ui_channel::SessionRow;

    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(&[(ended("a"), 0), (ended("b").host(3), 0)], true),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    assert_eq!(markers(cx), ["a", "b"]);
    if control == MENU_START_ID {
        open_marked_menu(cx, "session-row-b");
    }
    let can_resume = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let store = crate::session::current_store(cx).unwrap();
            let a = store.read(cx).collections().get::<SessionRow>("a").unwrap();
            super::restart::offered(a)
        })
    };
    assert!(can_resume(cx));
    hold_marked_click(cx, control, |cx| {
        push(&mut fake, &["a", "b"], &[(unresumable("a"), 0)], cx);
        assert!(!can_resume(cx));
    });
    assert!(!drawn(cx, "prompt"));
    assert_eq!(drawn(cx, MENU_ID), control == MENU_START_ID);
    assert!(settle_queries(&mut fake).is_empty());

    test_support::click(cx, control);
    test_support::settle(cx);
    let sent = settle_queries(&mut fake);
    assert_eq!(
        paths(&sent),
        ["/api/sessions/a/replace", "/api/sessions/b/restart"]
    );
    assert_eq!(field(&sent[0], "only_if_nothing_alive"), json!(true));
}

/// The bar's label stays the same when a Restart becomes a Replace. The press must expire anyway.
#[gpui::test]
fn a_held_bar_click_cannot_turn_restart_into_replace(cx: &mut TestAppContext) {
    lose_resume_during_click(cx, START_ID);
}

/// The combined menu must also stay open so the user can make the new choice.
#[gpui::test]
fn a_held_menu_click_cannot_turn_restart_into_replace(cx: &mut TestAppContext) {
    lose_resume_during_click(cx, MENU_START_ID);
}

/// A refusal can make session a eligible again without a listing change. Marking b after
/// the first press keeps both marks alive when that batch finishes. Before redraw
/// the second click covers only b. Once both are offered, a held click covers neither.
fn refuse_during_next_start(cx: &mut TestAppContext, control: &'static str, redraw: bool) {
    use crate::operations::Work;

    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(&[(ended("a"), 0), (ended("b").host(3), 0)], false),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a"]);
    press(cx);
    let first = settle_queries(&mut fake);
    assert_eq!(paths(&first), ["/api/sessions/a/restart"]);
    mark(cx, &["session-row-b"]);
    if control == MENU_START_ID {
        open_marked_menu(cx, "session-row-b");
    }
    show_next_frame(cx);
    assert_eq!(markers(cx), ["a", "b"]);
    assert_eq!(
        cx.update(|_, cx| outcome::in_flight("a", cx)),
        Some(Work::Restart)
    );
    let refuse = |fake: &mut FakeHelm| fake.reply(first[0].id, 409, Some(json!("restart refused")));
    if redraw {
        hold_marked_click(cx, control, |cx| {
            refuse(&mut fake);
            test_support::settle(cx);
        });
        assert_eq!(drawn(cx, MENU_ID), control == MENU_START_ID);
        assert!(!drawn(cx, "prompt"));
        assert!(settle_queries(&mut fake).is_empty());
        assert_eq!(markers(cx), ["a", "b"]);
        assert!(
            label_of(cx, "session-outcome-a")
                .unwrap()
                .contains("restart refused")
        );

        test_support::click(cx, control);
        test_support::settle(cx);
        assert_eq!(
            paths(&settle_queries(&mut fake)),
            ["/api/sessions/a/restart", "/api/sessions/b/restart"]
        );
    } else {
        // The operation store notifies observers before the window draws again. Dispatch
        // here so the listener still has the old offer but its live check sees a free row.
        let at = test_support::center(cx, control);
        let watching = cx.update(|window, cx| {
            let operations = crate::session::current_operations(cx).unwrap();
            let mut clicked = false;
            window.observe(&operations, cx, move |_, window, cx| {
                if !clicked && outcome::in_flight("a", cx).is_none() {
                    clicked = true;
                    test_support::click_before_redraw(at, window, cx);
                }
            })
        });
        refuse(&mut fake);
        test_support::settle(cx);
        drop(watching);
        assert_eq!(
            paths(&settle_queries(&mut fake)),
            ["/api/sessions/b/restart"]
        );
        assert!(
            label_of(cx, "session-outcome-a")
                .unwrap()
                .contains("restart refused")
        );
    }
}

/// A refusal before redraw must not let the bar retry a session excluded at presentation.
#[gpui::test]
fn the_bar_keeps_a_just_refused_restart_out_until_redraw(cx: &mut TestAppContext) {
    refuse_during_next_start(cx, START_ID, false);
}

/// The menu can still send the other Restart while its first row's refusal awaits redraw.
#[gpui::test]
fn the_menu_keeps_a_just_refused_restart_out_until_redraw(cx: &mut TestAppContext) {
    refuse_during_next_start(cx, MENU_START_ID, false);
}

/// Reoffering a refused row on the bar changes the targets even if every mark stayed put.
#[gpui::test]
fn the_bar_needs_a_fresh_click_to_include_a_refused_restart(cx: &mut TestAppContext) {
    refuse_during_next_start(cx, START_ID, true);
}

/// The menu must also ignore the old click after the newly eligible row is presented.
#[gpui::test]
fn the_menu_needs_a_fresh_click_to_include_a_refused_restart(cx: &mut TestAppContext) {
    refuse_during_next_start(cx, MENU_START_ID, true);
}

// ---- Replace's own outcomes in a batch -------------------------------------------------------------------------------

/// Why this matters: a successful Replace removes its source, and the batch must still go on and finish; R-WPQ75: a
/// completed Replace "opens its replacement only if the source is still selected". Specified: with a open, exited and
/// not resumable, and b exited and not resumable, both on one host and marked, confirmation sends a's Replace; once the helm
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
    press(cx);
    confirm(cx);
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
/// marked, confirmation sends a's Replace; once the helm refuses it for YOLO, the YOLO question's Confirm is drawn in a's
/// row and b's Replace goes. The one-off answer must still request the batch's eligibility check after b settles.
#[gpui::test]
fn a_yolo_refusal_asks_on_its_row_and_the_queue_moves_on(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(&[(unresumable("a"), 0), (unresumable("b"), 0)], false),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    press(cx);
    confirm(cx);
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
    press(cx);
    confirm(cx);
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

/// A marked Restart can wait behind another request on its host. Even an
/// identical exit at the same generation cannot authorize restarting a replacement.
#[gpui::test]
fn a_waiting_restart_skips_a_replacement_agent(cx: &mut TestAppContext) {
    let before = ended("b").terminal_run(1);
    a_newer_run_is_not_restarted(before.clone(), before.agent_instance("second"), cx);
}
