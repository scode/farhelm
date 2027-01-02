//! Tests of a row's Stop and Replace: when each asks, the preconditions each request carries for what the row showed,
//! what a pending one shows and refuses, what a refusal or a success leaves on the row, and where a finished Replace
//! leaves the selection and focus.
//!
//! Everything runs in the real main view over the helm client's fake, as the menu's own tests do (whose fixtures and
//! helpers these share), and reads what the window sent from the fake and what it drew from GPUI's driver record of
//! the frame. A row's menu button is `session-menu-<key>`, its Replace and Stop are `session-menu-replace` and
//! `session-menu-stop`, a question's answers are `prompt-confirm` and `prompt-cancel`, and the lines under a row are
//! named `session-outcome-<key>` (a refusal or a notice) and `session-replace-progress-label-<key>` (a long Replace).
//! The YOLO question keeps its reason at `yolo-reason`. A guarded replacement,
//! when offered, is the first alternative, followed by the permanent host answer.

use std::time::Duration;

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_proto::DeleteGuard;
use farhelm_proto::notices::{LateAction, LateOutcome, LateProblem};
use farhelm_proto::ui_channel::{
    Collection, CollectionChanges, CollectionState, KeyedEntry, SessionRow,
};
use gpui::{AppContext as _, Modifiers, Pixels, TestAppContext, VisualTestContext, px};
use gpui_component::Root;
use serde_json::{Value, json};

use super::delete_notice_tests::{band_notices, dismiss_saved_notice};
use super::groups_tests::group;
use super::host_rail::tests::filtered;
use super::menu_tests::{
    any_layer, click_at, drawn, ended, entry, label_of, lit, plain_snapshot as snapshot, push,
};
use super::outcome::PROGRESS_SHOWS_AFTER;
use super::tests::{
    Fixture, ancestors, carrying, change, choose_menu_item as choose, inside, launcher_drawn,
    listing_meta, open_main, painted_frame as texts, scroll_list, selected, sent, session,
};
use crate::focus::Mark;
use crate::hosts::identity::LOCAL_NAME;
use crate::main_view::MainView;
use crate::operations::{HelmMarker, OpKey, Tone, Work};
use crate::test_support::{focused_id, frame, started, terminal_focused};
use crate::{layers, session, test_support};

// ---- Helpers -------------------------------------------------------------------------------------------------------

/// A command can run OpenCode with or without declaring it. Both launches have the same generic integration
/// and Restart offer, so only the declaration tells the desktop whether to use agent wording.
pub(crate) fn opencode_command(declared: bool) -> Fixture {
    let command = if declared {
        "opencode {farhelm_args}"
    } else {
        "opencode"
    };
    session("a")
        .launch(json!({
            "kind": "command", "command": command, "yolo": false,
            "agent": declared.then_some(farhelm_proto::LaunchHarness::OpenCode), "resume": null
        }))
        .invocation(command)
        .agent_kind("generic")
        .restart_offer("no_conversation_reporting")
}

/// Whether `command` is a Stop or a Replace.
fn is_lifecycle(command: &FakeCommand) -> bool {
    command.method == Method::Post
        && (command.path.ends_with("/stop") || command.path.ends_with("/replace"))
}

/// The Stops and Replaces the window sent since the last call, as (id, path, body), left unanswered for the test to
/// answer. Every other command is answered with success at once, as the helm answers a preference write or a seen
/// mark. Tests use `sent` instead when they need to keep later commands unanswered alongside Stop or Replace.
fn pending(fake: &mut FakeHelm) -> Vec<(u64, String, Value)> {
    let mut found = Vec::new();
    for command in fake.commands() {
        if is_lifecycle(&command) {
            found.push((command.id, command.path, command.body.unwrap_or_default()));
        } else {
            fake.reply(command.id, 200, None);
        }
    }
    found
}

/// [`pending`]'s requests without their ids.
fn requests(sent: Vec<(u64, String, Value)>) -> Vec<(String, Value)> {
    sent.into_iter()
        .map(|(_, path, body)| (path, body))
        .collect()
}

/// The Stops and Replaces the window sent since the last call, as (path, body), with every command answered in order:
/// each Stop and Replace as a success with an empty reply (which leaves nothing on its row and selects nothing), the
/// rest as for [`pending`]. For tests about what is sent, so that nothing waits behind a request they do not answer.
fn answered(fake: &mut FakeHelm) -> Vec<(String, Value)> {
    let mut found = Vec::new();
    for command in fake.commands() {
        if is_lifecycle(&command) {
            fake.reply(command.id, 200, Some(json!({})));
            found.push((command.path, command.body.unwrap_or_default()));
        } else {
            fake.reply(command.id, 200, None);
        }
    }
    found
}

/// A Stop of `key` with these preconditions, as the window sends it.
fn stop(
    key: &str,
    refuse_if_tabs_open: bool,
    refuse_if_agent_running: bool,
    refuse_if_working: bool,
) -> (String, Value) {
    (
        format!("/api/sessions/{key}/stop"),
        json!({
            "refuse_if_tabs_open": refuse_if_tabs_open,
            "refuse_if_agent_running": refuse_if_agent_running,
            "refuse_if_working": refuse_if_working,
        }),
    )
}

/// The exact plain Replace request expected for the source's guard. Spell out the fields independently of the
/// builder so dropping a precondition or adding one to an all-tabs warning fails the window tests.
pub(crate) fn replace(key: &str, guard: DeleteGuard) -> (String, Value) {
    let mut body = json!({
        "confirm_yolo": false,
        "with": null,
        "only_if_nothing_alive": guard == DeleteGuard::NothingAlive,
        "only_if_agent_ended": guard == DeleteGuard::AgentEnded,
    });
    if guard == DeleteGuard::NoTabs {
        body["refuse_if_tabs_open"] = json!(true);
    }
    (format!("/api/sessions/{key}/replace"), body)
}

/// [`replace`] sent again with the user's YOLO consent: the same body with `confirm_yolo` set and the launch the
/// question showed, for a session with the fixture's own launch. The launch goes through the listing's type, because
/// the window sends it as it decoded it.
pub(crate) fn consented(key: &'static str, guard: DeleteGuard) -> (String, Value) {
    let (path, mut body) = replace(key, guard);
    let shown: SessionRow = serde_json::from_value(session(key).entry().value).unwrap();
    body["confirm_yolo"] = json!(true);
    body["expected_launch"] = serde_json::to_value(shown.info.launch).unwrap();
    (path, body)
}

/// The helm's words for a YOLO refusal of a Replace on the fixtures' host, as its `YoloNeedsConfirmation` writes them.
/// Written for the command line: the YOLO question never shows them.
pub(crate) const YOLO_WORDS: &str = "buildbox asks before YOLO launches. Nothing was started.";

/// The helm refuses command `id` for YOLO, as it does for a YOLO launch on a host that asks first: a 409 carrying the
/// helm's YOLO marker.
pub(crate) fn refuse_for_yolo(fake: &mut FakeHelm, cx: &mut VisualTestContext, id: u64) {
    fake.reply_marked(
        id,
        409,
        vec![HelmMarker::YoloConfirmation],
        Some(json!(YOLO_WORDS)),
    );
    test_support::settle(cx);
}

/// Whether a fresh frame draws the element `id` inside the element `ancestor`, by the frame's own parent links.
pub(crate) fn drawn_inside(cx: &mut VisualTestContext, id: &str, ancestor: &str) -> bool {
    inside(&frame(cx), id, ancestor)
}

/// The hover help of the open question's Cancel, as shown once the pointer has rested on it for the hover delay.
fn cancel_help(cx: &mut VisualTestContext) -> Option<String> {
    let cancel = test_support::center(cx, "prompt-cancel");
    cx.simulate_mouse_move(cancel, None, Modifiers::none());
    test_support::advance(cx, layers::HOVER_DELAY);
    cx.update(|window, cx| layers::shown_tooltip(window, cx))
        .map(|shown| shown.text.to_string())
}

// ---- When each asks, and what each sends ---------------------------------------------------------------------------

/// Tabs and work require independent consent. A blocked mark hides a busy agent's normal
/// indicator, but its work is still at risk. An ended agent can still have tabs to close.
/// The host must check the consequences that the question didn't authorize.
#[gpui::test]
fn stop_asks_about_work_and_tabs_and_carries_what_its_row_showed(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(
        cx,
        snapshot(
            &[
                (session("a").blocked(), 0),
                (ended("b"), 0),
                (session("c"), 1),
                (ended("d"), 2),
            ],
            false,
        ),
    );
    pending(&mut fake);

    choose(cx, "session-menu-a", "session-menu-stop");
    assert!(
        texts(cx)
            .iter()
            .any(|text| text.contains("ends the agent's current work"))
    );
    assert!(pending(&mut fake).is_empty());
    test_support::click(cx, "prompt-confirm");
    choose(cx, "session-menu-b", "session-menu-stop");
    assert!(!any_layer(cx), "an ended agent without tabs asks nothing");

    choose(cx, "session-menu-c", "session-menu-stop");
    assert!(drawn(cx, "prompt"), "a row with a tab asks");
    assert!(
        texts(cx)
            .iter()
            .any(|text| text == "Stop the agent and close 1 terminal tab?")
    );
    assert_eq!(
        label_of(cx, "session-stop-title-c").as_deref(),
        Some("\"c\"")
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    assert_eq!(
        cancel_help(cx).as_deref(),
        Some("Keep the agent and terminal tab running"),
        "Cancel describes the one tab that stays open"
    );
    test_support::click(cx, "prompt-confirm");

    choose(cx, "session-menu-d", "session-menu-stop");
    assert!(
        texts(cx)
            .iter()
            .any(|text| text == "Close 2 terminal tabs? This can also stop background jobs.")
    );
    test_support::click(cx, "prompt-confirm");

    assert_eq!(
        answered(&mut fake),
        [
            stop("a", true, false, false),
            stop("b", true, true, true),
            stop("c", false, false, false),
            stop("d", false, true, true),
        ]
    );
}

/// No work is shown at the click, so there is no question. A refusal if the agent became
/// busy needs a fresh click. Automatically reopening a question could authorize a different run.
#[gpui::test]
fn an_idle_stop_refused_by_the_host_does_not_prompt_again(cx: &mut TestAppContext) {
    let row = super::environment_tests::idle("a");
    let (mut fake, cx) = open_main(cx, snapshot(&[(row, 0)], false));
    pending(&mut fake);
    choose(cx, "session-menu-a", "session-menu-stop");
    let [(id, path, body)] = &pending(&mut fake)[..] else {
        panic!("expected one guarded Stop");
    };
    assert_eq!((path.clone(), body.clone()), stop("a", true, false, true));
    fake.reply(*id, 409, Some(json!("the agent is working")));
    test_support::settle(cx);
    assert!(!any_layer(cx));
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some("Stop: the agent is working")
    );
    assert!(pending(&mut fake).is_empty());
}

/// The row menu describes the session before a click can end it. Naming the program by its executable
/// would wrongly promise a fresh conversation for the plain command.
#[gpui::test]
fn command_menu_descriptions_follow_the_declaration(cx: &mut TestAppContext) {
    for (declared, program, description) in [
        (
            false,
            "command",
            "Run the command again with the same settings",
        ),
        (true, "agent", "Fresh conversation, same settings"),
    ] {
        let mut app = cx.new_app();
        let (_fake, cx) = open_main(
            &mut app,
            snapshot(&[(opencode_command(declared), 0)], false),
        );
        test_support::click(cx, "session-menu-a");
        let words = texts(cx);
        assert!(words.iter().any(|line| line == description), "{words:?}");
        assert!(
            words.contains(&format!(
                "Ends the {program} and its processes, and closes terminal tabs"
            )),
            "{words:?}"
        );
        app.quit();
    }
}

/// A quiet shell can still have background jobs. Choosing Cancel must leave them running.
/// Skipping confirmations permits the same Stop but still protects a newly opened tab.
#[gpui::test]
fn a_live_shell_asks_without_tabs_unless_skipped(cx: &mut TestAppContext) {
    for (state, skipped) in [("idle", false), ("unknown", false), ("idle", true)] {
        let mut app = cx.new_app();
        let shell = super::environment_tests::bash_session("a").status(json!({"state":state}));
        let (mut fake, cx) = open_main(&mut app, snapshot(&[(shell, 0)], skipped));
        pending(&mut fake);
        choose(cx, "session-menu-a", "session-menu-stop");
        if skipped {
            assert_eq!(answered(&mut fake), [stop("a", true, false, false)]);
        } else {
            assert!(
                texts(cx)
                    .iter()
                    .any(|text| text.contains("ends any work running in the shell"))
            );
            test_support::click(cx, "prompt-cancel");
            assert!(pending(&mut fake).is_empty());
        }
        app.quit();
    }
}

/// R-9H18Q: Replace keeps its confirmation whatever the agent is doing, unlike Delete, which goes ahead on a row with
/// nothing alive; and the source's removal carries Delete's precondition for what the question showed. Cancel must send
/// nothing. A row's colon introduces the quoted title even after the program exits. On a running row, focus is on
/// Confirm and Cancel's help says what it keeps. For every combination of ended agent and open tabs,
/// the requests guard exactly the processes the question left out. Only a warning about both the agent and
/// the tabs allows an unconditional Delete.
#[gpui::test]
fn replace_always_asks_and_carries_the_delete_guard_of_its_row(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(
        cx,
        snapshot(
            &[
                (session("a"), 0),
                (ended("b"), 1),
                (ended("c"), 0),
                (session("d"), 1),
            ],
            false,
        ),
    );
    pending(&mut fake);

    choose(cx, "session-menu-a", "session-menu-replace");
    assert!(drawn(cx, "prompt"));
    assert!(texts(cx).iter().any(|text| text
        == "Still running — replacing kills the agent and discards the conversation; a fresh session with the same folder and settings takes its place:"));
    assert_eq!(
        label_of(cx, "session-replace-title-a").as_deref(),
        Some("\"a\"")
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    assert_eq!(
        cancel_help(cx).as_deref(),
        Some("Cancel: keep this session as it is")
    );
    test_support::click(cx, "prompt-cancel");
    assert!(!any_layer(cx));
    assert_eq!(pending(&mut fake), [], "Cancel sends nothing");

    choose(cx, "session-menu-a", "session-menu-replace");
    test_support::click(cx, "prompt-confirm");
    choose(cx, "session-menu-b", "session-menu-replace");
    assert!(drawn(cx, "prompt"), "an ended row with a tab asks");
    test_support::click(cx, "prompt-confirm");
    choose(cx, "session-menu-c", "session-menu-replace");
    assert!(drawn(cx, "prompt"), "so does a row with nothing alive");
    assert!(
        texts(cx)
            .iter()
            .any(|text| text.ends_with("with the same folder and settings takes its place:"))
    );
    assert_eq!(
        label_of(cx, "session-replace-title-c").as_deref(),
        Some("\"c\"")
    );
    test_support::click(cx, "prompt-confirm");
    choose(cx, "session-menu-d", "session-menu-replace");
    assert!(drawn(cx, "prompt"), "a running row with a tab asks");
    test_support::click(cx, "prompt-confirm");

    assert_eq!(
        answered(&mut fake),
        [
            replace("a", DeleteGuard::NoTabs),
            replace("b", DeleteGuard::AgentEnded),
            replace("c", DeleteGuard::NothingAlive),
            replace("d", DeleteGuard::Unconditional),
        ]
    );
}

/// R-CR7XB: with **Skip session confirmations** on, row Stop and row Replace each run "on the first click through the
/// ordinary action path, with consent from the state shown by that render", under the same guards. A known running
/// agent on its own is no reason to ask before replacing a tabless session. With the preference on, Stop on a
/// running row with a tab, Replace from the menu of a running row without one, and Replace from the header of an ended
/// session without one open no question, and send a Stop authorizing the tab, a Replace refused if a tab has opened,
/// and a Replace that requires nothing alive.
#[gpui::test]
fn skipped_confirmations_stop_and_replace_on_the_click_with_their_rows_guards(
    cx: &mut TestAppContext,
) {
    let rows = [(ended("a"), 0), (session("b"), 0), (session("c"), 1)];
    let (mut fake, cx) = open_main(cx, snapshot(&rows, true));
    pending(&mut fake);
    choose(cx, "session-menu-c", "session-menu-stop");
    assert!(!any_layer(cx));
    choose(cx, "session-menu-b", "session-menu-replace");
    assert!(!any_layer(cx));
    test_support::click(cx, "session-header-replace");
    assert!(!any_layer(cx));
    assert_eq!(
        answered(&mut fake),
        [
            stop("c", false, false, false),
            replace("b", DeleteGuard::NoTabs),
            replace("a", DeleteGuard::NothingAlive),
        ]
    );
}

/// A blocked mark hides the raw unknown behind Waiting. With confirmations skipped the menu's Replace must still
/// warn before discarding that session and guard against a newly opened tab. Restart of a session with the same
/// unreliable last status still runs without consent to stop a working agent.
#[gpui::test]
fn a_lost_status_makes_replace_ask_but_not_restart(cx: &mut TestAppContext) {
    let rows = [
        (session("a").status_lost(), 0),
        (session("b").status_lost().blocked(), 0),
    ];
    let (mut fake, cx) = open_main(cx, snapshot(&rows, true));
    pending(&mut fake);
    choose(cx, "session-menu-b", "session-menu-replace");
    assert!(drawn(cx, "prompt-confirm"));
    assert!(
        texts(cx)
            .iter()
            .any(|line| line.contains("may still be running"))
    );
    assert_eq!(pending(&mut fake), []);
    test_support::click(cx, "prompt-confirm");
    assert_eq!(answered(&mut fake), [replace("b", DeleteGuard::NoTabs)]);
    test_support::click(cx, "session-header-restart");
    assert!(!any_layer(cx), "Restart asks nothing");
    let sent = fake.commands();
    let restart = sent
        .iter()
        .find(|command| command.path == "/api/sessions/a/restart")
        .expect("the Restart was sent");
    let body = restart.body.as_ref().expect("a Restart has a body");
    assert_eq!(body["stop_if_running"], json!(false));
}

/// Waiting for the first status after a supervisor restart is routine. The same tabless,
/// blocked row as above with a provisional unknown should send Replace on the first click.
#[gpui::test]
fn a_provisional_unknown_keeps_replace_unasked_with_confirmations_skipped(cx: &mut TestAppContext) {
    let row = session("b").status(json!({"state": "unknown"})).blocked();
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (row, 0)], true));
    pending(&mut fake);
    choose(cx, "session-menu-b", "session-menu-replace");
    assert!(!any_layer(cx));
    assert_eq!(answered(&mut fake), [replace("b", DeleteGuard::NoTabs)]);
}

/// R-CR7XB, R-KJ5VF: with **Skip session confirmations** on, a Replace that would close an open terminal tab still
/// asks, wherever it is pressed, as Delete does (R-PAD9D): the maintainer decided on 2026-12-24 that a click must not
/// end programs in a tab the user may not be looking at. Specified: with the preference on, Replace of an ended session
/// with two tabs asks from the row's menu and from the header, the question counts both tabs, and Cancel sends nothing;
/// Confirm then sends one Replace whose guard lets it close the tabs the question named.
#[gpui::test]
fn with_confirmations_skipped_replace_still_asks_about_open_tabs(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(ended("a"), 2), (session("b"), 0)], true));
    pending(&mut fake);
    let press = |from: &str, cx: &mut VisualTestContext| match from {
        "menu" => choose(cx, "session-menu-a", "session-menu-replace"),
        _ => test_support::click(cx, "session-header-replace"),
    };
    for from in ["menu", "header"] {
        press(from, cx);
        assert!(
            texts(cx).iter().any(|text| text
                == "2 terminal tabs are still open — replacing closes them and anything running inside. Replacing \
                    discards the conversation and can stop background jobs; a fresh session with the same folder and settings takes its place:"),
            "{from}: the question names the tabs"
        );
        test_support::click(cx, "prompt-cancel");
        assert!(!any_layer(cx), "{from}");
        assert_eq!(pending(&mut fake), [], "{from}: Cancel sends nothing");
    }
    press("menu", cx);
    test_support::click(cx, "prompt-confirm");
    assert_eq!(answered(&mut fake), [replace("a", DeleteGuard::AgentEnded)]);
}

/// Seed the offscreen state shared by all three Replace surfaces. The only words
/// left are under Up. Keep the blank draft verbatim so trimming on write can't
/// accidentally make a check for the mere presence of a draft pass.
pub(crate) fn keep_history_and_whitespace(key: &str, cx: &mut gpui::App) {
    use crate::drafts;

    let mut old = drafts::PromptDraft::default();
    old.draft.text = "older message".into();
    drafts::prompt_history_mut(key, cx).push(old);
    let mut blank = drafts::PromptDraft::default();
    blank.draft.text = " \n\t".into();
    drafts::keep_prompt(key, blank, cx);
    assert_eq!(drafts::prompt_text(key, cx), Some(" \n\t"));
    assert_eq!(
        drafts::prompt_history(key, cx).last().unwrap().draft.text,
        "older message"
    );
}

/// Skip should replace on the first press when opening the chat would show
/// no unfinished text. The usual guard against a newly running agent still applies.
#[gpui::test]
fn skipped_replace_ignores_history_and_blank_input(cx: &mut TestAppContext) {
    let rows = [
        (session("a"), 0),
        (ended("b").agent_kind("antigravity-acp"), 0),
    ];
    let (mut fake, cx) = open_main(cx, snapshot(&rows, true));
    assert_eq!(selected(cx).as_deref(), Some("a"));
    pending(&mut fake);
    cx.update(|_, cx| keep_history_and_whitespace("b", cx));
    choose(cx, "session-menu-b", "session-menu-replace");
    assert!(!any_layer(cx));
    assert_eq!(
        answered(&mut fake),
        [replace("b", DeleteGuard::NothingAlive)]
    );
}

/// A draft can be stranded even while another session is open. Skip must leave the row's
/// question in place, without quoting private text, and Cancel must leave it available.
/// A fresh confirmation still carries the ended-agent and no-tabs guard.
#[gpui::test]
fn with_confirmations_skipped_replace_still_asks_about_an_unsent_draft(cx: &mut TestAppContext) {
    let rows = [
        (session("a"), 0),
        (ended("b").agent_kind("antigravity-acp"), 0),
    ];
    let (mut fake, cx) = open_main(cx, snapshot(&rows, true));
    assert_eq!(selected(cx).as_deref(), Some("a"));
    pending(&mut fake);
    cx.update(|_, cx| {
        let mut draft = crate::drafts::PromptDraft::default();
        draft.draft.text = "private text".into();
        crate::drafts::keep_prompt("b", draft, cx);
        assert_eq!(crate::drafts::prompt_text("b", cx), Some("private text"));
    });
    for answer in ["prompt-cancel", "prompt-confirm"] {
        choose(cx, "session-menu-b", "session-menu-replace");
        let lines = texts(cx);
        assert!(
            lines
                .iter()
                .any(|line| line == crate::drafts::DRAFT_LOSS_WARNING)
        );
        assert!(!lines.iter().any(|line| line.contains("private text")));
        assert_eq!(pending(&mut fake), []);
        test_support::click(cx, answer);
        assert!(!any_layer(cx));
        if answer == "prompt-cancel" {
            assert_eq!(pending(&mut fake), []);
            cx.update(|_, cx| {
                assert_eq!(crate::drafts::prompt_text("b", cx), Some("private text"));
            });
        }
    }
    assert_eq!(
        answered(&mut fake),
        [replace("b", DeleteGuard::NothingAlive)]
    );
}

/// A failed launch can leave its first message on the recovery card without ever
/// opening an editor. Skip must still ask and Cancel must preserve the copy.
#[gpui::test]
fn replace_asks_before_losing_only_the_first_message(cx: &mut TestAppContext) {
    let source = session("b").ended_failed_direct(&"ab".repeat(16));
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (source, 0)], true));
    pending(&mut fake);
    cx.update(|_, cx| {
        crate::drafts::keep_initial("b", "private message".into(), cx);
        assert!(crate::drafts::prompt_text("b", cx).is_none());
        assert!(crate::drafts::replacement_loss("b", cx));
    });
    choose(cx, "session-menu-b", "session-menu-replace");
    let lines = texts(cx);
    assert!(
        lines
            .iter()
            .any(|line| line.contains("failed or unconfirmed messages"))
    );
    assert!(!lines.iter().any(|line| line.contains("private message")));
    assert_eq!(pending(&mut fake), []);
    test_support::click(cx, "prompt-cancel");
    assert_eq!(pending(&mut fake), []);
    cx.update(|_, cx| {
        let copy = crate::drafts::last_queue("b", cx).unwrap();
        assert_eq!(copy.borrow().initial(), Some(("private message", false)));
    });
}

/// A running agent has no ended line, but Replace still strands its draft. Skip
/// must ask about the loss without changing which running programs Replace may stop.
#[gpui::test]
fn a_live_agents_draft_also_prevents_skipping_replace(cx: &mut TestAppContext) {
    let rows = [
        (session("a"), 0),
        (session("b").agent_kind("antigravity-acp"), 0),
    ];
    let (mut fake, cx) = open_main(cx, snapshot(&rows, true));
    pending(&mut fake);
    cx.update(|_, cx| {
        let mut draft = crate::drafts::PromptDraft::default();
        draft.draft.text = "unfinished".into();
        crate::drafts::keep_prompt("b", draft, cx);
    });
    choose(cx, "session-menu-b", "session-menu-replace");
    assert!(texts(cx).iter().any(|line| line.contains("unsent draft")));
    assert_eq!(pending(&mut fake), []);
    test_support::click(cx, "prompt-confirm");
    assert_eq!(answered(&mut fake), [replace("b", DeleteGuard::NoTabs)]);
}

/// A draft can appear after the question opens. Neither ordinary consent nor a later YOLO answer covers a loss the
/// user didn't see. An attachment without text is no such loss (R-MSEN9), so it never adds the warning.
#[gpui::test]
fn a_new_draft_refuses_an_unwarned_replace_and_its_yolo_retry(cx: &mut TestAppContext) {
    let rows = [
        (session("a"), 0),
        (ended("b").agent_kind("antigravity-acp"), 0),
    ];
    let (mut fake, cx) = open_main(cx, snapshot(&rows, false));
    pending(&mut fake);
    for yolo in [false, true] {
        cx.update(|_, cx| {
            let mut draft = crate::drafts::PromptDraft::default();
            draft.attachments.push((
                crate::host_text::HostText::from_host("file"),
                "/file".into(),
            ));
            crate::drafts::keep_prompt("b", draft, cx);
            assert!(!crate::drafts::replacement_loss("b", cx));
        });
        choose(cx, "session-menu-b", "session-menu-replace");
        assert!(drawn(cx, "prompt-confirm"));
        assert!(!texts(cx).iter().any(|line| line.contains("unsent draft")));
        if yolo {
            test_support::click(cx, "prompt-confirm");
            let [(id, _, _)] = pending(&mut fake)[..] else {
                panic!("expected one Replace");
            };
            refuse_for_yolo(&mut fake, cx, id);
            assert!(drawn(cx, PERMANENT_REPLACE_ANSWER));
        }
        assert_eq!(label_of(cx, "session-outcome-b"), None);
        cx.update(|_, cx| {
            let mut draft = crate::drafts::PromptDraft::default();
            draft.draft.text = "typed later".to_owned();
            crate::drafts::keep_prompt("b", draft, cx);
            assert!(crate::drafts::replacement_loss("b", cx));
        });
        test_support::click(
            cx,
            if yolo {
                PERMANENT_REPLACE_ANSWER
            } else {
                "prompt-confirm"
            },
        );
        test_support::settle(cx);
        assert!(answer_requests(&mut fake).is_empty());
        assert_eq!(label_of(cx, "session-outcome-b").as_deref(), Some(CHANGED));
    }
}

/// Skipping session confirmations still limits Stop and Replace to the displayed failed run. A later YOLO
/// answer can authorize the new launch, but it cannot transfer the Delete to a different failed run.
#[gpui::test]
fn a_skipped_stop_and_a_replace_yolo_retry_keep_the_displayed_failed_runs(cx: &mut TestAppContext) {
    let a = "ab".repeat(16);
    let b = "cd".repeat(16);
    let rows = [
        (session("a").failed_direct(&a), 1),
        (session("b").failed_direct(&b), 0),
    ];
    let (mut fake, cx) = open_main(cx, snapshot(&rows, true));
    pending(&mut fake);
    choose(cx, "session-menu-a", "session-menu-stop");
    assert!(!any_layer(cx));
    let (path, mut body) = stop("a", false, false, false);
    body["failed_run"] = json!(a);
    assert_eq!(answered(&mut fake), [(path, body)]);

    choose(cx, "session-menu-b", "session-menu-replace");
    assert!(!any_layer(cx));
    let sent = pending(&mut fake);
    let [(id, _, _)] = sent[..] else {
        panic!("expected one Replace")
    };
    let (path, mut body) = replace("b", DeleteGuard::NoTabs);
    body["failed_run"] = json!(b);
    assert_eq!(requests(sent), [(path.clone(), body.clone())]);

    refuse_for_yolo(&mut fake, cx, id);
    push(
        &mut fake,
        &["a", "b"],
        &[(session("b").failed_direct(&"ef".repeat(16)), 0)],
        cx,
    );
    assert_eq!(
        guard_now(cx, "b").unwrap().failed_run(),
        Some(farhelm_proto::FailedRun::Id([0xef; 16]))
    );
    assert!(in_row(cx, "prompt-confirm", "b").is_some());
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    let (_, mut body) = consented("b", DeleteGuard::NoTabs);
    body["failed_run"] = json!(b);
    assert_eq!(requests(pending(&mut fake)), [(path, body)]);
}

/// The prompt's guarantee at the real Stop and Replace questions (R-CYFE7): whatever runs acts on the state the
/// question froze when it opened, even after the session changed under it, and only the first of two answers delivered
/// with no redraw between them runs. Each question here is opened on a running row, then the helm pushes that row with
/// its agent ended and no tabs, which would have given other preconditions. Specified: Stop's Cancel then Confirm sends
/// nothing; Stop's Confirm then Cancel sends the Stop of the row as asked (tabs shown, a live agent); the same two
/// orders on Replace send nothing, then the Replace guarded against new tabs.
#[gpui::test]
fn an_answer_sends_the_preconditions_its_question_was_drawn_from(cx: &mut TestAppContext) {
    let rows = [
        (session("a"), 1),
        (session("b"), 1),
        (session("c"), 0),
        (session("d"), 0),
    ];
    let (mut fake, cx) = open_main(cx, snapshot(&rows, false));
    pending(&mut fake);

    for (key, button, item, order, expected) in [
        (
            "a",
            "session-menu-a",
            "session-menu-stop",
            ["prompt-cancel", "prompt-confirm"],
            vec![],
        ),
        (
            "b",
            "session-menu-b",
            "session-menu-stop",
            ["prompt-confirm", "prompt-cancel"],
            vec![stop("b", false, false, false)],
        ),
        (
            "c",
            "session-menu-c",
            "session-menu-replace",
            ["prompt-cancel", "prompt-confirm"],
            vec![],
        ),
        (
            "d",
            "session-menu-d",
            "session-menu-replace",
            ["prompt-confirm", "prompt-cancel"],
            vec![replace("d", DeleteGuard::NoTabs)],
        ),
    ] {
        choose(cx, button, item);
        assert!(any_layer(cx), "the premise: {key}'s question is open");
        // Confirm waits for the question to be on screen (R-45WFZ), and the raw clicks below show no frame.
        test_support::show_next_frame(cx);
        push(&mut fake, &["a", "b", "c", "d"], &[(ended(key), 0)], cx);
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
        assert_eq!(answered(&mut fake), expected, "{key}: {order:?}");
        assert!(!any_layer(cx), "{key}: the question closed");
    }
}

/// Why this matters: the menu and the header refuse a busy session before they ask, but other work can start while the
/// question is open. Confirming then closed the question as if the action had worked (R-08Z5Q).
///
/// Specified for Stop and Replace from the row's menu and Restart from the header, with other work taking the session
/// while the question is open: Confirm closes the question, sends nothing, and the row says the action wasn't started.
#[gpui::test]
fn an_action_confirmed_on_a_busy_session_says_it_was_not_started(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 1)], false));
    pending(&mut fake);
    for name in ["Stop", "Replace", "Restart"] {
        match name {
            "Stop" => choose(cx, "session-menu-a", "session-menu-stop"),
            "Replace" => choose(cx, "session-menu-a", "session-menu-replace"),
            _ => test_support::click(cx, "session-header-restart"),
        }
        assert!(drawn(cx, "prompt"), "the premise: {name} asks");
        cx.update(|_, cx| super::bulk::hold("a", crate::operations::Work::Rename, cx))
            .expect("the premise: a was free");
        test_support::click(cx, "prompt-confirm");
        test_support::settle(cx);
        assert!(!any_layer(cx), "{name}'s question closed");
        assert_eq!(pending(&mut fake), [], "{name} sent nothing");
        assert_eq!(
            label_of(cx, "session-outcome-a"),
            Some(format!(
                "{name}: not started, another operation was in progress. Try again."
            ))
        );
        cx.update(|_, cx| super::bulk::release("a", cx));
        test_support::settle(cx);
    }
}

/// Why this matters: Replace also waits for host changes, and that check used to swallow the answer without a word when
/// the session was busy too (R-0GZCQ).
///
/// Specified: with Replace's question open, Add host's probe starts and other work takes the session. Confirm sends no
/// Replace, and the row says it was not started because of the other work.
#[gpui::test]
fn a_busy_session_says_so_during_a_host_change_too(cx: &mut TestAppContext) {
    use crate::launcher::launch_tests::{HostChange, start_host_change};
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0)], false));
    pending(&mut fake);
    choose(cx, "session-menu-a", "session-menu-replace");
    start_host_change(cx, HostChange::Probe);
    assert!(
        cx.update(|_, cx| crate::hosts::host_change_in_flight(cx)),
        "the premise: a host change runs"
    );
    assert!(drawn(cx, "prompt"), "the premise: the question stays open");
    cx.update(|_, cx| super::bulk::hold("a", crate::operations::Work::Rename, cx))
        .expect("the premise: a was free");
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    assert_eq!(pending(&mut fake), [], "Replace was not sent");
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some("Replace: not started, another operation was in progress. Try again.")
    );
}

// ---- While a Stop or a Replace runs --------------------------------------------------------------------------------

/// R-2VNK1: "A Stop shows a spinner and "Stopping…" on the session's row", and R-DEXZZ: each session excludes its own
/// competing actions, but "opening it stays possible", while other sessions act normally. Unlike Delete's, a Stop's row
/// keeps its title, since the session stays. Specified: with a's Stop sent and unanswered, a's row paints "Stopping…"
/// and its title; in a's menu, Rename, Clone, Replace with…, Replace, Stop and Delete each ignore a click (the menu
/// stays open; R-DEXZZ names Clone among what a pending request refuses); b's Replace still asks; a click on a's row
/// opens a; nothing but the opening's preference write and seen mark is sent. Once the Stop is answered, "Stopping…" is
/// gone and a's Replace asks again.
#[gpui::test]
fn a_pending_stop_shows_beside_the_title_and_refuses_only_its_own_sessions_actions(
    cx: &mut TestAppContext,
) {
    // Use the known local host so opening a session has no unrelated remote tunnel read. This
    // keeps the check below strict about every request made while Stop is outstanding.
    let local = |key| session(key).host(1).host_name("this machine");
    let (mut fake, cx) = open_main(cx, snapshot(&[(local("b"), 0), (local("a"), 0)], false));
    assert_eq!(selected(cx).as_deref(), Some("b"), "the premise: b is open");
    pending(&mut fake);
    choose(cx, "session-menu-a", "session-menu-stop");
    test_support::click(cx, "prompt-confirm");
    let [(id, _, _)] = pending(&mut fake)[..] else {
        panic!("one Stop was sent");
    };

    let painted = texts(cx);
    assert!(painted.iter().any(|text| text == "Stopping…"));
    assert!(painted.iter().any(|text| text == "a"), "the title stays");
    test_support::click(cx, "session-menu-a");
    for item in [
        "session-menu-rename",
        "session-menu-clone",
        "session-menu-replace-with",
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

    choose(cx, "session-menu-b", "session-menu-replace");
    assert!(drawn(cx, "prompt"), "b's Replace still asks");
    test_support::click(cx, "prompt-cancel");
    test_support::click(cx, "session-row-a");
    assert_eq!(selected(cx).as_deref(), Some("a"));
    // The opening's writes are read, not answered: nothing here depends on their answers.
    // Leaving the running b sends b's on-leave seen mark, which is one of them.
    for (path, _) in sent(&mut fake) {
        assert!(
            path == "/api/preferences"
                || path == "/api/sessions/a/seen"
                || path == "/api/sessions/b/seen"
                || path == farhelm_proto::ui_channel::SESSION_QUERY_PATH,
            "only the opening's writes were sent: {path}"
        );
    }

    fake.reply(id, 200, Some(json!({})));
    test_support::settle(cx);
    assert!(!texts(cx).iter().any(|text| text == "Stopping…"));
    choose(cx, "session-menu-a", "session-menu-replace");
    assert!(
        drawn(cx, "prompt"),
        "a's Replace asks once its Stop settled"
    );
}

/// An unavailable command stays focusable (`components/menu_item.rs`), so a menu gone wholly unavailable under a
/// pending request still takes its keys and Escape, but it must neither run nor wear the highlight's fill ([`lit`]),
/// which would make it read as ready. The old `sidebar.spec.ts` "a reopened busy menu stays navigable while refusing to
/// act" and `menu-highlight.spec.ts` "host menu hover transfers focus and disabled actions never fill or run"
/// (reference commit `24bc0580`); the latter used the host menu's Update, and the item is one component every menu
/// shares. Run under macOS's click rule, where the click never focuses a's button, so the menu returns focus to where
/// it was before the click (R-DK175).
///
/// Specified, with b open: a's menu opens on Rename, which alone wears the fill (the premise that the fill is read at
/// all); choosing Stop by a click closes the menu with focus back where it was and sends a's one Stop, left unanswered;
/// a click opens the menu again on Rename, now with no fill anywhere; Down moves focus through Mark unread, Pin to top,
/// Clone, Replace with…, Replace and Stop, none of them filled; Enter on Stop leaves the menu open with focus on Stop;
/// the pointer entering Replace moves focus there, still unfilled, and a click on it leaves the menu open and asks
/// nothing; Home goes back to Rename; Escape closes the menu with focus back where it was; no other Stop or Replace is
/// sent.
#[gpui::test]
fn a_busy_menu_walks_its_unavailable_commands_without_filling_or_running_them(
    cx: &mut TestAppContext,
) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("b"), 0), (session("a"), 0)], false));
    assert_eq!(selected(cx).as_deref(), Some("b"), "the premise: b is open");
    pending(&mut fake);
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    let none: [&str; 0] = [];
    let before = focused_id(cx);
    assert_ne!(before.as_deref(), Some("session-menu-a"), "the premise");

    test_support::click(cx, "session-menu-a");
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-rename"));
    assert_eq!(
        lit(cx, "session-menu"),
        ["session-menu-rename"],
        "the premise: an available command's highlight is painted"
    );
    test_support::click(cx, "session-menu-stop");
    test_support::click(cx, "prompt-confirm");
    let [(_, path, _)] = &pending(&mut fake)[..] else {
        panic!("one Stop was sent");
    };
    assert_eq!(path, "/api/sessions/a/stop");
    assert!(!any_layer(cx), "choosing Stop closed the menu");
    assert_eq!(focused_id(cx), before);

    test_support::click(cx, "session-menu-a");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-rename"),
        "the busy menu still opens on its first command"
    );
    assert_eq!(lit(cx, "session-menu"), none, "Rename is unavailable");
    for next in [
        "session-menu-seen",
        "session-menu-pin",
        "session-menu-group",
        "session-menu-mute",
        "session-menu-clone",
        "session-menu-replace-with",
        "session-menu-replace",
        "session-menu-stop",
    ] {
        test_support::keys(cx, "down");
        assert_eq!(focused_id(cx).as_deref(), Some(next));
        assert_eq!(lit(cx, "session-menu"), none, "{next} is unavailable");
    }
    test_support::keys(cx, "enter");
    assert!(
        drawn(cx, "session-menu"),
        "Enter on Stop left the menu open"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-stop"));

    let replace = test_support::center(cx, "session-menu-replace");
    cx.simulate_mouse_move(replace, None, Modifiers::none());
    test_support::settle(cx);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-replace"),
        "the pointer moves the highlight onto an unavailable command too"
    );
    assert_eq!(lit(cx, "session-menu"), none, "and it stays unfilled");
    test_support::click(cx, "session-menu-replace");
    assert!(drawn(cx, "session-menu"), "the click left the menu open");
    assert!(!drawn(cx, "prompt"), "and asked nothing");

    test_support::keys(cx, "home");
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-rename"));
    test_support::keys(cx, "escape");
    assert!(!any_layer(cx));
    assert_eq!(focused_id(cx), before);
    assert!(
        fake.commands().iter().all(|command| !is_lifecycle(command)),
        "no other Stop or Replace was sent"
    );
}

/// The old `session-action-completion.spec.ts`, "Stop settles before its held status refresh": Stop's own reply ends
/// its hold on the session, whether or not any listing has shown the agent end, so Clone (and New terminal, which reads
/// the same session key) works at once. A hold that waited for the status would keep both refused while the agent
/// winds down. Specified: with b's Stop unanswered, b's row says "Stopping…" and Clone from b's menu opens nothing;
/// once the helm answers with a partial-Stop notice, and with no push since, "Stopping…" is gone, the notice shows on
/// b's row and Clone opens the launcher.
#[gpui::test]
fn a_stops_reply_alone_frees_its_sessions_clone(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    pending(&mut fake);
    choose(cx, "session-menu-b", "session-menu-stop");
    test_support::click(cx, "prompt-confirm");
    let [(id, _, _)] = pending(&mut fake)[..] else {
        panic!("one Stop was sent");
    };
    assert!(
        texts(cx).iter().any(|text| text == "Stopping…"),
        "the premise"
    );
    choose(cx, "session-menu-b", "session-menu-clone");
    assert!(!launcher_drawn(cx), "the premise: Clone waits for the Stop");
    test_support::keys(cx, "escape");

    let notice = "Terminal 2 could not be closed: fixture partial Stop";
    fake.reply(id, 200, Some(json!({ "notice": notice })));
    test_support::settle(cx);
    assert!(!texts(cx).iter().any(|text| text == "Stopping…"));
    assert_eq!(
        label_of(cx, "session-outcome-b"),
        Some(format!("Stop: {notice}"))
    );
    choose(cx, "session-menu-b", "session-menu-clone");
    assert!(launcher_drawn(cx), "Clone opened the launcher");
}

/// R-4WWSV: "After about two seconds waiting for the reply, the sidebar … share a spinner, the host and elapsed
/// seconds, updated about once a second. The status disappears on the reply." The old `LaunchProgress` showed nothing
/// before two whole seconds, so a quick reply adds no height to the row. Time is the executor's clock, moved by the
/// test. Specified: with a's Replace confirmed and unanswered, nothing shows 1.9 seconds in; at two seconds the row says
/// "Replacing on buildbox…" (the row's host by its display name) and "2 s", then "3 s" and "4 s" a second apart, while
/// a's Stop in its menu is unavailable; once the helm refuses, the line is gone and the refusal shows instead.
#[gpui::test]
fn a_replace_says_after_two_seconds_how_long_it_has_waited(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0)], false));
    pending(&mut fake);
    choose(cx, "session-menu-a", "session-menu-replace");
    test_support::click(cx, "prompt-confirm");
    let [(id, _, _)] = pending(&mut fake)[..] else {
        panic!("one Replace was sent");
    };
    let progress = |cx: &mut VisualTestContext| label_of(cx, "session-replace-progress-label-a");

    test_support::advance(cx, PROGRESS_SHOWS_AFTER - Duration::from_millis(100));
    assert_eq!(progress(cx), None, "nothing before two seconds");
    test_support::advance(cx, Duration::from_millis(100));
    assert_eq!(progress(cx).as_deref(), Some("Replacing on buildbox…"));
    assert!(texts(cx).iter().any(|text| text == "2 s"));
    for seconds in ["3 s", "4 s"] {
        test_support::advance(cx, Duration::from_secs(1));
        assert!(texts(cx).iter().any(|text| text == seconds), "{seconds}");
    }
    test_support::click(cx, "session-menu-a");
    test_support::click(cx, "session-menu-stop");
    assert!(
        drawn(cx, "session-menu"),
        "a's Stop is unavailable meanwhile"
    );
    test_support::keys(cx, "escape");

    fake.reply(id, 409, Some(json!("the host refused this operation")));
    test_support::settle(cx);
    assert_eq!(progress(cx), None, "the line goes with the reply");
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some("Replace: the host refused this operation")
    );
}

/// R-4WWSV and R-TNNA4: the wait line names the session's host, and the local one must have the same name here as in the
/// session's own details, or the user could take it for another machine. Specified: a Replace of a that has waited two
/// seconds says "Replacing on Local (this machine)…" on the local host, and "Replacing on this machine…" on a remote
/// host that calls itself that.
#[gpui::test]
fn the_wait_line_names_the_local_host_as_the_rest_of_the_app_does(cx: &mut TestAppContext) {
    use super::host_rail::tests::{hosts, local, remote};
    for (host, line) in [
        (1, "Replacing on Local (this machine)…"),
        (3, "Replacing on this machine…"),
    ] {
        let mut app = cx.new_app();
        let a = session("a").host(host).host_name(LOCAL_NAME);
        let mut fleet = snapshot(&[(a, 0)], false);
        fleet.push(hosts(&[local(), remote(3, LOCAL_NAME)]));
        let (mut fake, cx) = open_main(&mut app, fleet);
        pending(&mut fake);
        choose(cx, "session-menu-a", "session-menu-replace");
        test_support::click(cx, "prompt-confirm");
        assert_eq!(pending(&mut fake).len(), 1, "one Replace was sent");
        test_support::advance(cx, PROGRESS_SHOWS_AFTER);
        assert_eq!(
            label_of(cx, "session-replace-progress-label-a").as_deref(),
            Some(line)
        );
    }
}

/// Why this matters: the row and the header show the same waiting line, and the row's spinner is turned by the list's
/// own pass over its sessions. That pass once left out a Restart, so its row said "Restarting…" beside a frozen
/// spinner, which looks like an app that hangs (R-N3XXK, R-4WWSV).
///
/// Specified: with nothing else going on, a Restart unanswered for 1.9 seconds holds no spinner in the list; at two
/// seconds its row says it is restarting and the list holds one, whose step changes within a second; the reply lets go
/// of it.
#[gpui::test]
fn a_restart_that_waited_two_seconds_turns_its_rows_spinner(cx: &mut TestAppContext) {
    let (mut fake, list, cx) =
        super::marking_tests::open_list(cx, snapshot(&[(session("a"), 0)], true));
    pending(&mut fake);
    test_support::click(cx, "session-header-restart");
    let sent = fake.commands();
    let restart = sent
        .iter()
        .find(|command| command.path == "/api/sessions/a/restart")
        .expect("the premise: the Restart was sent");
    let step = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            list.read(cx)
                .spinner
                .as_ref()
                .map(|spinner| spinner.step(cx))
        })
    };

    test_support::advance(cx, PROGRESS_SHOWS_AFTER - Duration::from_millis(100));
    assert_eq!(step(cx), None, "nothing turns before two seconds");
    test_support::advance(cx, Duration::from_millis(100));
    assert_eq!(
        label_of(cx, "session-restart-progress-label-a").as_deref(),
        Some("Restarting on buildbox…"),
        "the premise: the row says so"
    );
    let first = step(cx).expect("the list holds the row's spinner");
    let mut turned = false;
    for _ in 0..10 {
        test_support::advance(cx, Duration::from_millis(100));
        turned |= step(cx).is_some_and(|step| step != first);
    }
    assert!(turned, "the spinner turns");

    fake.reply(
        restart.id,
        409,
        Some(json!("the host refused this operation")),
    );
    test_support::settle(cx);
    assert_eq!(step(cx), None, "and is let go with the reply");
}

/// R-Y9ZAR: pending Stop batches do not delay automatic selection, and only Deletes hold it back; a
/// selection that went away while a Stop or Replace of another session runs must not wait for them. Specified: with b
/// open and a Stop of a and a Replace of c in flight, a pushed complete listing without b opens a, the first of the
/// newest (b was the only visit). Both requests are left unanswered, and the store is asked that they are still in
/// flight, since a test whose requests had settled would pass whatever pending work did to the choice.
#[gpui::test]
fn a_pending_stop_or_replace_holds_no_automatic_choice_back(cx: &mut TestAppContext) {
    let rows = [(session("b"), 0), (session("a"), 0), (session("c"), 0)];
    let (mut fake, cx) = open_main(cx, snapshot(&rows, true));
    assert_eq!(selected(cx).as_deref(), Some("b"), "the premise: b is open");
    pending(&mut fake);
    choose(cx, "session-menu-a", "session-menu-stop");
    choose(cx, "session-menu-c", "session-menu-replace");
    assert_eq!(
        requests(pending(&mut fake)),
        [
            stop("a", true, false, false),
            replace("c", DeleteGuard::NoTabs)
        ],
    );
    assert!(
        cx.update(|_, cx| super::stop::in_flight("a", cx) && super::replace::in_flight("c", cx)),
        "the premise: both are in flight"
    );

    fake.push(change(listing_meta(&["a", "c"], 2, false), &[], &["b"]));
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("a"));
}

// ---- What a settled Stop or Replace leaves -------------------------------------------------------------------------

/// R-FYHV7: "a failure or partial result shows on the source row", and the old app kept it there, named by
/// its operation ("Stop: …", "Replace: …"), until the next operation on the session started; the open menu covers the
/// row's copy, so the menu shows it too. Only the helm's marker asks the YOLO question, never its words (which can
/// quote a supervisor), so a refusal without the marker shows the same way even when its words speak of YOLO.
/// Specified: a refused Stop of a shows "Stop: <the helm's words>" on a's row and in a's menu, stays through an
/// unrelated pushed change, and goes once a's next Stop is sent; a Replace of b refused with the helm's YOLO words and
/// no marker shows them after "Replace: " and asks nothing.
#[gpui::test]
fn a_refusal_shows_on_the_row_and_in_its_menu_until_the_next_operation(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    pending(&mut fake);
    choose(cx, "session-menu-a", "session-menu-stop");
    test_support::click(cx, "prompt-confirm");
    let [(id, _, _)] = pending(&mut fake)[..] else {
        panic!("one Stop was sent");
    };
    fake.reply(id, 409, Some(json!("the agent is busy")));
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some("Stop: the agent is busy")
    );
    test_support::click(cx, "session-menu-a");
    assert_eq!(
        label_of(cx, "session-menu-outcome-a").as_deref(),
        Some("Stop: the agent is busy")
    );
    test_support::keys(cx, "escape");
    push(
        &mut fake,
        &["a", "b"],
        &[(session("b").title("renamed"), 0)],
        cx,
    );
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some("Stop: the agent is busy")
    );

    choose(cx, "session-menu-a", "session-menu-stop");
    test_support::click(cx, "prompt-confirm");
    let [(again, _, _)] = pending(&mut fake)[..] else {
        panic!("a's next Stop was sent");
    };
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        None,
        "the refusal goes when the next Stop starts, not when it settles"
    );

    let yolo = "buildbox asks before YOLO launches. Nothing was started.";
    choose(cx, "session-menu-b", "session-menu-replace");
    test_support::click(cx, "prompt-confirm");
    let [(replaced, _, _)] = pending(&mut fake)[..] else {
        panic!("b's Replace was sent");
    };
    fake.reply(again, 200, Some(json!({})));
    fake.reply(replaced, 409, Some(json!(yolo)));
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "session-outcome-b").as_deref(),
        Some(format!("Replace: {yolo}").as_str())
    );
    assert!(
        !drawn(cx, "prompt-confirm"),
        "no YOLO question without the marker"
    );
}

// ---- Results that outlive the reply ---------------------------------------------------------------------------------

/// The bell uses the same title for every session here. Only the full session key identifies the action's row.
pub(crate) fn late_problem(
    id: i64,
    session: &str,
    action: LateAction,
    outcome: LateOutcome,
    detail: &str,
) -> KeyedEntry {
    let problem = LateProblem {
        agent_replace: false,
        action,
        outcome,
        session_id: Some(session.to_owned()),
        tab_id: None,
        session_title: "same title".into(),
    };
    KeyedEntry {
        key: id.to_string(),
        value: json!({
            "id": id, "host": 2, "raised_at": 100, "read": false, "resolved": false,
            "content": {"kind": "late_delete", "detail": detail, "problem": problem}
        }),
    }
}

/// Use identical words for both 504s. Only the helm's marker distinguishes the ongoing request.
const WAIT: &str = "Waiting for buildbox.";

/// Keep only the fake host ends alive. Returning to a chat outside the pane's five recent visits must
/// create a new editor, and the host must be ready to replay the conversation for that editor too.
/// Supply transfers before connecting so the chat can show a download result under the real header.
fn open_chats(
    cx: &mut TestAppContext,
    transfers: Option<farhelm_helm_client::transfers::Transfers>,
) -> (FakeHelm, gpui::Entity<MainView>, &mut VisualTestContext) {
    use crate::direct_agent::tests::{deliver, snapshot as conversation};
    use farhelm_helm_client::fake::terminal::FakeDirectAgent;

    let (mut fake, connection) = started(cx);
    cx.update(|cx| {
        connection.update(cx, |connection, _| {
            if let Some(transfers) = transfers {
                connection.serve_transfers(transfers);
            }
            let streams = std::cell::RefCell::new(Vec::new());
            connection.serve_direct_agents(move |attach| {
                let (mut agent, handle, events) = FakeDirectAgent::open(&attach);
                agent.attach();
                deliver(&mut agent, conversation(vec![], None, vec![]));
                agent.replay_complete();
                streams.borrow_mut().push(agent);
                (handle, events)
            });
        });
    });
    let rows = ["a", "b", "c", "d", "e", "f"].map(|key| {
        let row = session(key).agent_kind("antigravity-acp");
        let mut launch = row.entry().value["launch"].take();
        launch["selection"]["harness"] = json!("antigravity-acp");
        (row.launch(launch), 0)
    });
    let mut state = snapshot(&rows, false);
    state.push(CollectionState {
        collection: Collection::Notices,
        meta: test_support::meta(&[]),
        entries: vec![],
    });
    fake.connect(state);
    cx.run_until_parked();
    let (main, cx) = test_support::open_view(cx, MainView::new);
    assert!(pending(&mut fake).is_empty());
    (fake, main, cx)
}

/// Send a real keystroke to the mounted editor. A missing editor or a focus move could otherwise
/// look like a successful lock. Return only the view's identity so a switch can evict it.
#[track_caller]
fn type_in_chat(
    main: &gpui::Entity<MainView>,
    cx: &mut VisualTestContext,
    key: &str,
    keys: &str,
    expected: &str,
) -> gpui::EntityId {
    let chat = cx.update(|_, cx| {
        let (mounted, set) = main.read(cx).session_pane().read(cx).voice_set(cx).unwrap();
        assert_eq!(mounted, key);
        set.read(cx).main().direct_agent().unwrap().clone()
    });
    assert!(cx.update(|_, cx| chat.read(cx).is_live()));
    let editor = cx.update(|_, cx| chat.read(cx).composer_state().unwrap());
    assert!(cx.update(|window, cx| editor.focus_handle(cx).is_focused(window)));
    test_support::keys(cx, keys);
    assert_eq!(cx.update(|_, cx| editor.text(cx)).as_ref(), expected);
    chat.entity_id()
}

/// Two identical 504s differ only by the helm's marker. An ordinary refusal unlocks immediately. At
/// the reply bound the lock must follow the session even into a new view after Dismiss,
/// then lift there only when the app's own failure reaches Notifications.
/// An agent can independently fail to replace the same session.
#[gpui::test]
fn replace_locks_only_its_chat_across_switches_until_a_late_failure(cx: &mut TestAppContext) {
    use crate::direct_agent::view::{COMPOSER_ID, REPLACE_STATUS_ID as STATUS};

    let (mut fake, main, cx) = open_chats(cx, None);
    let first = type_in_chat(&main, cx, "a", "x", "x");
    let confirm = |fake: &mut FakeHelm, cx: &mut VisualTestContext, draft: &str| {
        choose(cx, "session-menu-a", "session-menu-replace");
        assert!(texts(cx).iter().any(|line| line.contains("unsent draft")));
        assert_eq!(label_of(cx, STATUS), None);
        test_support::click(cx, "prompt-confirm");
        let [(id, path, _)] = &pending(fake)[..] else {
            panic!("one Replace expected");
        };
        assert_eq!(path, "/api/sessions/a/replace");
        assert!(
            label_of(cx, STATUS)
                .unwrap()
                .starts_with("Replacing this session.")
        );
        let editor = node_bounds(cx, COMPOSER_ID).center();
        cx.simulate_click(editor, Modifiers::none());
        test_support::settle(cx);
        type_in_chat(&main, cx, "a", "z", draft);
        *id
    };

    let id = confirm(&mut fake, cx, "x");
    fake.reply(id, 504, Some(json!(WAIT)));
    test_support::settle(cx);
    assert_eq!(label_of(cx, STATUS), None);
    type_in_chat(&main, cx, "a", "right y", "xy");

    let id = confirm(&mut fake, cx, "xy");
    test_support::click(cx, "session-row-b");
    assert_eq!(label_of(cx, STATUS), None);
    type_in_chat(&main, cx, "b", "z", "z");
    test_support::click(cx, "session-row-a");
    assert!(
        label_of(cx, STATUS)
            .unwrap()
            .starts_with("Replacing this session.")
    );
    assert_eq!(type_in_chat(&main, cx, "a", "z", "xy"), first);
    fake.reply_marked(id, 504, vec![HelmMarker::HostReplyBound], Some(json!(WAIT)));
    test_support::settle(cx);
    assert_eq!(label_of(cx, "session-outcome-a").as_deref(), Some(WAIT));
    assert!(
        label_of(cx, STATUS)
            .unwrap()
            .starts_with("Host reply timed out.")
    );
    type_in_chat(&main, cx, "a", "z", "xy");

    // Dismiss clears the message on both surfaces. The host can still remove the chat.
    test_support::click(cx, "session-header-dismiss-a");
    assert_eq!(label_of(cx, "session-outcome-a"), None);
    assert_eq!(label_of(cx, "session-header-outcome-a"), None);
    type_in_chat(&main, cx, "a", "z", "xy");

    // A later skip has its own words to dismiss. It must neither resurrect
    // the timeout nor replace the outstanding wait that keeps editing locked.
    cx.update(|_, cx| skip_stop(cx));
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some("Stop skipped")
    );
    test_support::click(cx, "session-line-dismiss-a");
    assert_eq!(label_of(cx, "session-outcome-a"), None);
    type_in_chat(&main, cx, "a", "z", "xy");

    // Evict a so an editor that learned the lock only from the original dispatch can't pass.
    for row in [
        "session-row-b",
        "session-row-c",
        "session-row-d",
        "session-row-e",
        "session-row-f",
        "session-row-a",
    ] {
        test_support::click(cx, row);
    }
    assert!(
        label_of(cx, STATUS)
            .unwrap()
            .starts_with("Host reply timed out.")
    );
    let second = type_in_chat(&main, cx, "a", "z", "xy");
    assert_eq!(label_of(cx, "session-header-outcome-a"), None);
    assert_ne!(first, second, "the pane remounted the source");
    let mut agent = late_problem(
        1,
        "a",
        LateAction::Replace,
        LateOutcome::Failed,
        "replace failed",
    );
    agent.value["content"]["problem"]["agent_replace"] = json!(true);
    fake.push(CollectionChanges {
        collection: Collection::Notices,
        meta: test_support::meta(&["1"]),
        upsert: vec![agent],
        remove: vec![],
    });
    test_support::settle(cx);
    assert_eq!(type_in_chat(&main, cx, "a", "z", "xy"), second);
    fake.push(CollectionChanges {
        collection: Collection::Notices,
        meta: test_support::meta(&["2", "1"]),
        upsert: vec![late_problem(
            2,
            "a",
            LateAction::Replace,
            LateOutcome::Failed,
            "replace failed",
        )],
        remove: vec![],
    });
    test_support::settle(cx);
    assert_eq!(label_of(cx, "session-outcome-a"), None);
    assert_eq!(label_of(cx, STATUS), None);
    // Move to the end without assuming where a remount put the caret.
    assert_eq!(type_in_chat(&main, cx, "a", "right right z", "xyz"), second);
}

/// A lost answer before the deadline is the final result the window gets (R-N3XXK). The user can switch
/// away, read it on the source row and come back to the same warning in the header. Only another explicit
/// action clears it here. A retry or a second notice would be misleading.
#[gpui::test]
fn an_unconfirmed_restart_stays_on_its_source(cx: &mut TestAppContext) {
    const WORDS: &str = "The agent may already have restarted. Check the session once its host is connected. \
         The host didn't confirm the restart: the supervisor connection closed after the request was sent";
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], true));
    pending(&mut fake);
    assert_eq!(selected(cx).as_deref(), Some("a"));
    test_support::click(cx, "session-header-restart");
    let sent = fake.commands();
    let restart = sent
        .iter()
        .find(|command| command.path == "/api/sessions/a/restart")
        .expect("a's Restart");
    test_support::click(cx, "session-row-b");
    assert_eq!(selected(cx).as_deref(), Some("b"));
    fake.reply_marked(
        restart.id,
        500,
        vec![HelmMarker::RestartUnconfirmed],
        Some(json!(WORDS)),
    );
    test_support::settle(cx);
    let expected = format!("Restart: {WORDS}");
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some(expected.as_str())
    );
    assert_eq!(selected(cx).as_deref(), Some("b"));
    assert_eq!(label_of(cx, "session-header-outcome-b"), None);
    assert!(cx.update(|_, cx| crate::notices::posted(cx)).is_empty());
    test_support::click(cx, "session-row-a");
    assert_eq!(label_of(cx, "session-header-outcome-a"), Some(expected));
    assert!(
        !fake
            .commands()
            .iter()
            .any(|command| command.path.ends_with("/restart"))
    );
    test_support::click(cx, "session-header-restart");
    assert!(
        fake.commands()
            .iter()
            .any(|command| command.path == "/api/sessions/a/restart")
    );
    assert_eq!(label_of(cx, "session-outcome-a"), None);
    assert_eq!(label_of(cx, "session-header-outcome-a"), None);
}

/// The row and header must agree on a supervisor timeout and a wait at the helm. A live-to-live Restart
/// can leave the whole row unchanged except for its late-success number (R-S3ZQR). Neither timeout
/// risks replacing the session, so neither should take Replace's prompt lock.
#[gpui::test]
fn only_the_helms_timeout_waits_for_a_late_restart(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0)], true));
    pending(&mut fake);
    for marked in [false, true] {
        test_support::click(cx, "session-header-restart");
        let sent = fake.commands();
        let restart = sent
            .iter()
            .find(|command| command.path == "/api/sessions/a/restart")
            .expect("Restart sent");
        let markers = if marked {
            vec![HelmMarker::HostReplyBound]
        } else {
            vec![]
        };
        fake.reply_marked(restart.id, 504, markers, Some(json!(WAIT)));
        test_support::settle(cx);
        assert_eq!(cx.update(|_, cx| super::replace::lock_state("a", cx)), None);
        let tone = cx
            .update(|_, cx| super::outcome::current_line("a", cx))
            .unwrap()
            .tone;
        let expected = if marked {
            assert!(matches!(tone, Tone::ReplyBound(_)));
            WAIT.to_owned()
        } else {
            assert_eq!(tone, Tone::Danger);
            format!("Restart: {WAIT}")
        };
        for id in ["session-outcome-a", "session-header-outcome-a"] {
            assert_eq!(label_of(cx, id).as_deref(), Some(expected.as_str()));
        }
    }
    let mut updates = change(listing_meta(&["a"], 1, false), &[session("a")], &[]);
    updates.upsert[0].value["late_successes"] = json!({"stop": 7});
    fake.push(updates.clone());
    test_support::settle(cx);
    assert_eq!(label_of(cx, "session-outcome-a").as_deref(), Some(WAIT));
    updates.upsert[0].value["late_successes"]["restart"] = json!(8);
    fake.push(updates);
    test_support::settle(cx);
    assert_eq!(label_of(cx, "session-outcome-a"), None);
    assert_eq!(label_of(cx, "session-header-outcome-a"), None);
}

/// The channel may push a success between the deadline and the reply. Waiting for one more push would
/// leave a finished Stop on screen indefinitely (R-6XCCZ).
#[gpui::test]
fn a_late_stop_can_settle_before_the_timeout_reply(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0)], true));
    pending(&mut fake);
    choose(cx, "session-menu-a", "session-menu-stop");
    let [(id, _, _)] = pending(&mut fake)[..] else {
        panic!("one Stop was sent")
    };
    let mut updates = change(listing_meta(&["a"], 1, false), &[ended("a")], &[]);
    updates.upsert[0].value["late_successes"] = json!({"stop": 1});
    fake.push(updates);
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "session-stop-progress-a").as_deref(),
        Some("Stopping…")
    );
    fake.reply_marked(id, 504, vec![HelmMarker::HostReplyBound], Some(json!(WAIT)));
    test_support::settle(cx);
    assert_eq!(label_of(cx, "session-stop-progress-a"), None);
    assert_eq!(label_of(cx, "session-outcome-a"), None);
}

/// Old failures can still be in Notifications when Stop is tried again. A fresh one must match both the
/// action and the session. The reason stays in Notifications even when the outcome is unconfirmed.
#[gpui::test]
fn only_a_new_problem_for_this_stop_clears_its_line(cx: &mut TestAppContext) {
    let mut state = snapshot(&[(session("a"), 0), (session("b"), 0)], true);
    state.push(CollectionState {
        collection: Collection::Notices,
        meta: test_support::meta(&["1"]),
        entries: vec![late_problem(
            1,
            "a",
            LateAction::Stop,
            LateOutcome::Failed,
            "old",
        )],
    });
    let (mut fake, cx) = open_main(cx, state);
    pending(&mut fake);
    choose(cx, "session-menu-a", "session-menu-stop");
    let [(id, _, _)] = pending(&mut fake)[..] else {
        panic!("one Stop was sent")
    };
    fake.reply_marked(id, 504, vec![HelmMarker::HostReplyBound], Some(json!(WAIT)));
    test_support::settle(cx);
    assert_eq!(label_of(cx, "session-outcome-a").as_deref(), Some(WAIT));
    fake.push(CollectionChanges {
        collection: Collection::Notices,
        meta: test_support::meta(&["3", "2", "1"]),
        upsert: vec![
            late_problem(2, "a", LateAction::Rename, LateOutcome::Failed, "rename"),
            late_problem(
                3,
                "b",
                LateAction::Stop,
                LateOutcome::Failed,
                "other session",
            ),
        ],
        remove: vec![],
    });
    test_support::settle(cx);
    assert_eq!(label_of(cx, "session-outcome-a").as_deref(), Some(WAIT));
    fake.push(CollectionChanges {
        collection: Collection::Notices,
        meta: test_support::meta(&["4", "3", "2"]),
        upsert: vec![late_problem(
            4,
            "a",
            LateAction::Stop,
            LateOutcome::Unconfirmed,
            "lost reply",
        )],
        remove: vec!["1".into()],
    });
    test_support::settle(cx);
    assert_eq!(label_of(cx, "session-outcome-a"), None);
    assert_eq!(label_of(cx, "session-header-outcome-a"), None);
}

/// A press in the transcript clears a download failure during capture, before a
/// button could consume the click. Only a fresh press should do that when the
/// header's Dismiss uncovers the transcript (R-6V6DF).
#[test]
fn repeated_header_dismiss_clicks_keep_the_download_failure() {
    use crate::direct_agent::view::TRANSCRIPT_ID;
    use farhelm_helm_client::fake::transfers::{FakeTransfer, FakeTransfers};

    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (mut transfers, handle) = FakeTransfers::new();
        let (_fake, main, cx) = open_chats(cx, Some(handle));
        cx.update(|window, cx| {
            let (key, set) = main.read(cx).session_pane().read(cx).voice_set(cx).unwrap();
            assert_eq!(key, "a");
            let chat = set.read(cx).main().direct_agent().unwrap().clone();
            assert!(chat.read(cx).is_live());
            chat.update(cx, |chat, cx| {
                chat.start_test_save(window.window_handle(), cx)
            });
        });
        test_support::settle(cx);
        let [FakeTransfer::Download { answer, .. }]: [FakeTransfer; 1] =
            transfers.take().try_into().expect("one save")
        else {
            panic!("expected a download");
        };
        answer.answer(Err(farhelm_helm_client::TransferError::Lost(
            "link lost".into(),
        )));
        // Make the refusal tall enough for the button to clear the tab strip
        // when the line disappears. Check the resulting hit point below.
        cx.update(|_, cx| {
            session::current_operations(cx)
                .unwrap()
                .update(cx, |operations, cx| {
                    operations.note(
                        &OpKey::session("a"),
                        Work::Stop,
                        crate::host_text::HostText::from_host("Host is busy. ".repeat(120)),
                        cx,
                    );
                });
        });
        test_support::settle(cx);
        let status = "terminal-file-message-line";
        let failure = test_support::label(cx, status).expect("failed download");
        assert!(failure.contains("link lost"), "{failure}");
        let dismiss = "session-header-dismiss-a";
        test_support::show_next_frame(cx);
        let button = test_support::bounds(cx, dismiss);
        let at = gpui::point(button.left() + px(4.), button.center().y);
        cx.simulate_mouse_move(at, None, Modifiers::none());
        cx.simulate_click(at, Modifiers::none());
        test_support::show_next_frame(cx);
        assert!(!test_support::drawn(cx, dismiss));
        // The download line itself ignores repeat clicks. Aim below it so
        // the transcript's own capture listener has to protect the failure.
        let transcript = test_support::bounds(cx, TRANSCRIPT_ID);
        let message = test_support::bounds(cx, status);
        assert!(
            transcript.contains(&at) && at.y > message.bottom(),
            "{at:?} {transcript:?} {message:?}"
        );
        assert_eq!(test_support::label(cx, status).as_ref(), Some(&failure));
        test_support::click_again(cx, at);
        assert_eq!(test_support::label(cx, status).as_ref(), Some(&failure));
        // The old button sits near the right edge, where another layer can
        // intercept a press. Exercise capture directly over the body too.
        // The fresh click at the same point proves the transcript heard it.
        let at = transcript.center();
        cx.simulate_mouse_move(at, None, Modifiers::none());
        test_support::click_again(cx, at);
        assert_eq!(test_support::label(cx, status), Some(failure));
        cx.simulate_click(at, Modifiers::none());
        test_support::settle(cx);
        test_support::redraw(cx);
        assert_eq!(
            test_support::label(cx, status),
            None,
            "{at:?} {transcript:?} {message:?}"
        );
    });
}

/// Draw a wait shared by the row and the header. Return the window with the
/// button presented so a test can change the store before the next frame.
fn waiting_restart(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0)], true));
    pending(&mut fake);
    test_support::click(cx, "session-header-restart");
    let restart = fake
        .commands()
        .into_iter()
        .find(|command| command.path == "/api/sessions/a/restart")
        .expect("Restart sent");
    fake.reply_marked(
        restart.id,
        504,
        vec![HelmMarker::HostReplyBound],
        Some(json!(WAIT)),
    );
    test_support::settle(cx);
    assert_eq!(label_of(cx, "session-outcome-a").as_deref(), Some(WAIT));
    test_support::show_next_frame(cx);
    (fake, cx)
}

/// A filtered row can return with a success number nobody saw at dispatch.
/// Learning that number changes no words, so the presented Dismiss still works.
#[gpui::test]
fn dismiss_accepts_a_learned_waiting_baseline(cx: &mut TestAppContext) {
    let (_fake, cx) = waiting_restart(cx);
    // Recreate the unknown baseline without needing a whole queued batch. The
    // row is already present so the next settlement pass will learn its number.
    cx.update(|_, cx| {
        session::current_operations(cx)
            .unwrap()
            .update(cx, |operations, cx| {
                operations.forget_settled(
                    |wait, _, _, _| {
                        wait.seen = None;
                        false
                    },
                    cx,
                );
            });
    });
    test_support::redraw(cx);
    test_support::show_next_frame(cx);
    let at = test_support::center(cx, "session-line-dismiss-a");
    cx.update(|window, cx| {
        let drawn = super::outcome::current_line("a", cx).unwrap();
        super::outcome::forget_settled(cx);
        let live = super::outcome::current_line("a", cx).unwrap();
        assert_ne!(drawn.tone, live.tone);
        test_support::click_before_redraw(at, window, cx);
    });
    test_support::settle(cx);
    assert_eq!(label_of(cx, "session-outcome-a"), None);
    assert_eq!(label_of(cx, "session-header-outcome-a"), None);
}

/// Check the store separately because the frame can reuse the first payload
/// it drew. Give it a copy from before the success number was known, while
/// the store already knows it. That number alone cannot invalidate Dismiss.
#[gpui::test]
fn dismiss_session_line_ignores_a_learned_baseline(cx: &mut TestAppContext) {
    let (_fake, cx) = waiting_restart(cx);
    cx.update(|_, cx| {
        let mut shown = super::outcome::current_line("a", cx).unwrap();
        let Tone::ReplyBound(wait) = &mut shown.tone else {
            panic!("expected a waiting line");
        };
        assert_eq!(wait.seen.take(), Some(0));
        session::current_operations(cx)
            .unwrap()
            .update(cx, |operations, cx| {
                let key = OpKey::session("a");
                assert!(operations.dismiss_session_line(&key, &shown, cx));
                assert!(operations.failure(&key).is_none());
            });
    });
}

/// Record a skipped Stop without presenting a frame. A waiting line can
/// still be visible under the pointer when the batch adds its explanation.
fn skip_stop(cx: &mut gpui::App) {
    session::current_operations(cx)
        .unwrap()
        .update(cx, |operations, cx| {
            operations.skipped(
                &OpKey::session("a"),
                Work::Stop,
                crate::host_text::HostText::from_host("busy"),
                "Stop skipped".into(),
                cx,
            );
        });
}

/// A skipped bulk operation appends its reason to the original wait. Deliver
/// the click before redraw so a guard checking just the request would lose it.
#[gpui::test]
fn dismiss_rejects_a_new_bulk_skip(cx: &mut TestAppContext) {
    let (_fake, cx) = waiting_restart(cx);
    let at = test_support::center(cx, "session-line-dismiss-a");
    cx.update(|window, cx| {
        skip_stop(cx);
        test_support::click_before_redraw(at, window, cx);
    });
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        Some(format!("{WAIT} · Stop skipped"))
    );
    test_support::click(cx, "session-line-dismiss-a");
    assert_eq!(label_of(cx, "session-outcome-a"), None);
}

/// Choose Stop from the menu of the row whose menu button is `button`, and answer the one Stop that sends with
/// `status` and `reply`.
fn stop_answered(
    fake: &mut FakeHelm,
    cx: &mut VisualTestContext,
    button: &'static str,
    status: u16,
    reply: Value,
) {
    choose(cx, button, "session-menu-stop");
    test_support::click(cx, "prompt-confirm");
    let [(id, _, _)] = pending(fake)[..] else {
        panic!("one Stop was sent from {button}");
    };
    fake.reply(id, status, Some(reply));
    test_support::settle(cx);
}

/// A wheel scroll leaves the focused button mounted. Even with the row's
/// title visible, Enter must reveal a hidden Dismiss before it can erase
/// the error on every surface.
#[gpui::test]
fn enter_reveals_a_hidden_dismiss_before_clearing_the_error(cx: &mut TestAppContext) {
    let (mut fake, cx, _) = sixty_idle_sessions(cx);
    let (row, id) = replace_lowest_row(&mut fake, cx);
    fake.reply(id, 409, Some(json!("A long refusal. ".repeat(10))));
    test_support::settle(cx);
    let menu: &'static str = Box::leak(format!("session-menu-{row}").into_boxed_str());
    let dismiss: &'static str = Box::leak(format!("session-line-dismiss-{row}").into_boxed_str());
    test_support::click(cx, menu);
    test_support::keys(cx, "escape");
    test_support::keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some(dismiss));
    let list = test_support::bounds(cx, "session-rows");
    let button = test_support::bounds(cx, dismiss);
    scroll_list(cx, button.top() - list.bottom() - px(4.));
    assert!(test_support::bounds(cx, menu).intersects(&list));
    assert!(!test_support::bounds(cx, dismiss).intersects(&list));
    test_support::keys(cx, "enter");
    assert!(test_support::bounds(cx, dismiss).intersects(&list));
    test_support::keys(cx, "enter");
    assert!(!drawn(cx, dismiss));
}

/// The next row slides up when the refusal goes away. The second click must
/// leave both the open session and the marked set alone, even over that row.
#[gpui::test]
fn double_clicking_dismiss_keeps_marks_and_opens_no_row(cx: &mut TestAppContext) {
    use super::marking_tests::{click_with, ctrl, markers};
    let rows = [(session("a"), 0), (session("b"), 0), (session("c"), 0)];
    let (mut fake, cx) = open_main(cx, snapshot(&rows, false));
    pending(&mut fake);
    stop_answered(&mut fake, cx, "session-menu-b", 409, json!("busy"));
    click_with(cx, "session-row-b", ctrl());
    assert_eq!(markers(cx), ["b"]);
    assert_eq!(selected(cx).as_deref(), Some("a"));
    assert_eq!(
        label_of(cx, "session-line-dismiss-b").as_deref(),
        Some("Dismiss")
    );
    test_support::click(cx, "session-line-dismiss-b");
    assert_eq!(label_of(cx, "session-outcome-b"), None);
    let next = test_support::center(cx, "session-row-c");
    test_support::click_again(cx, next);
    assert_eq!(markers(cx), ["b"]);
    assert_eq!(selected(cx).as_deref(), Some("a"));
    test_support::click(cx, "session-row-c");
    assert_eq!(selected(cx).as_deref(), Some("c"));
    assert!(markers(cx).is_empty());
}

/// The operation store files a refusal under its own session, so one row's failure is never another row's, nor
/// cleared by another row's work. The old `terminal.spec.ts` case "a failed action's error is keyed to its own
/// session, not shared across rows" (reference commit `24bc0580`) pinned it; this guards the per-session key against
/// a refactor that shares one slot. Specified: a refused Stop of a shows "Stop: a is busy" on a's row and nothing on
/// b's; b's Stop succeeding leaves a's line and draws none on b; b's Stop refused shows "Stop: b is busy" on b's row
/// and leaves a's; a's next Stop, once sent, takes a's line away and leaves b's.
#[gpui::test]
fn a_refusal_stays_on_its_own_row_whatever_another_rows_stops_do(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    pending(&mut fake);
    let lines = |cx: &mut VisualTestContext| {
        (
            label_of(cx, "session-outcome-a"),
            label_of(cx, "session-outcome-b"),
        )
    };
    let a_busy = || Some("Stop: a is busy".to_owned());

    stop_answered(&mut fake, cx, "session-menu-a", 409, json!("a is busy"));
    assert_eq!(lines(cx), (a_busy(), None), "a's refusal is a's alone");
    stop_answered(&mut fake, cx, "session-menu-b", 200, json!({}));
    assert_eq!(lines(cx), (a_busy(), None), "b's success leaves a's");
    stop_answered(&mut fake, cx, "session-menu-b", 409, json!("b is busy"));
    let b_busy = Some("Stop: b is busy".to_owned());
    assert_eq!(lines(cx), (a_busy(), b_busy.clone()), "b's refusal is b's");

    choose(cx, "session-menu-a", "session-menu-stop");
    test_support::click(cx, "prompt-confirm");
    assert_eq!(
        pending(&mut fake).len(),
        1,
        "the premise: a's next Stop was sent"
    );
    assert_eq!(lines(cx), (None, b_busy), "a's next Stop clears a's alone");
}

/// R-PHXYW: "A tab that cannot be closed does not stop Stop from closing the others; the reply
/// names the failed tabs and the client shows that notice", which the old app put in the row's one slot as "Stop: …"
/// until the next operation. The completion notes it in the operation store's slot for the session, which must give it
/// up when any next operation of the session starts, not only a Stop. Specified: a Stop answered with a notice shows
/// "Stop: <notice>" on the row; it stays through a pushed change; a Rename of the session started through the operation
/// store takes it away, and it does not come back when that Rename succeeds.
#[gpui::test]
fn a_stops_notice_stays_on_its_row_until_the_next_operation_starts(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    pending(&mut fake);
    choose(cx, "session-menu-a", "session-menu-stop");
    test_support::click(cx, "prompt-confirm");
    let [(id, _, _)] = pending(&mut fake)[..] else {
        panic!("one Stop was sent");
    };
    let notice = "Terminal 2 could not be closed: host unavailable";
    fake.reply(id, 200, Some(json!({ "notice": notice })));
    test_support::settle(cx);
    let shown = format!("Stop: {notice}");
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some(shown.as_str())
    );
    push(&mut fake, &["a", "b"], &[(session("a").title("a"), 0)], cx);
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some(shown.as_str())
    );

    cx.update(|_, cx| {
        let operations = session::current_operations(cx).unwrap();
        let rename = super::rename::command("a", "renamed").unwrap();
        operations.update(cx, |operations, cx| {
            operations
                .start(&OpKey::session("a"), rename, cx, |_, _| {})
                .unwrap()
        });
    });
    test_support::settle(cx);
    assert_eq!(label_of(cx, "session-outcome-a"), None);
    let [rename] = &fake.commands()[..] else {
        panic!("one Rename was sent");
    };
    fake.reply(rename.id, 200, None);
    test_support::settle(cx);
    assert_eq!(label_of(cx, "session-outcome-a"), None);
}

/// a and b with a open, and a's Replace asked from its row, confirmed and sent: the window, the fake, and the Replace's
/// id for the test to answer.
fn replacing_the_open_session(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext, u64) {
    replacing_open(cx, session("a"))
}

/// [`replacing_the_open_session`] with `a` as the open session's fixture (its key must be `a`), so a test can choose
/// the Delete guard its Replace question freezes.
fn replacing_open(cx: &mut TestAppContext, a: Fixture) -> (FakeHelm, &mut VisualTestContext, u64) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(a, 0), (session("b"), 0)], false));
    assert_eq!(selected(cx).as_deref(), Some("a"), "the premise: a is open");
    pending(&mut fake);
    choose(cx, "session-menu-a", "session-menu-replace");
    test_support::click(cx, "prompt-confirm");
    let [(id, _, _)] = pending(&mut fake)[..] else {
        panic!("one Replace was sent");
    };
    (fake, cx, id)
}

/// The helm's reply to a's Replace once it has made n: n's own session, as the helm's fixture shapes one, and the notice
/// the source's Delete carried with its saved ID.
fn replacement_reply() -> Value {
    let mut reply = session("n").entry().value;
    reply["delete_notice"] = json!("the checkout moved to the trash");
    reply["delete_notice_id"] = json!(57);
    reply
}

/// What the helm does once a's Replace has made n: it pushes a gone and n listed, then answers with n's session and the
/// notice the source's Delete carried. Between the two, the selection must not have moved for the removal: `selected`
/// is what was open just before.
fn the_helm_replaces_a_with_n(
    fake: &mut FakeHelm,
    cx: &mut VisualTestContext,
    id: u64,
    selected_before: &str,
) {
    fake.push(change(
        listing_meta(&["n", "b"], 2, false),
        &[session("n")],
        &["a"],
    ));
    test_support::settle(cx);
    assert_eq!(
        selected(cx).as_deref(),
        Some(selected_before),
        "the source's removal moves no selection while its Replace runs"
    );
    fake.reply(id, 200, Some(replacement_reply()));
    test_support::settle(cx);
}

/// R-WPQ75: "A completed Replace opens its replacement only if the source is still selected", and R-DJG9G: "If the user
/// has not moved on, a result may take focus": the user sat and waited for this one. The reply must move focus itself:
/// the replacement's terminal only becoming home would leave focus on whatever control held it. So a control holds
/// focus when the reply lands, with no input since Confirm: b's menu button, focused before the question was asked (its
/// menu opened and closed), which is where closing the question returns focus. The question is asked through the list's
/// own Replace, as the menu's item asks it, so that its opener is that button. The reply's `delete_notice` is the
/// source's Delete reporting, and the source's row is gone, so it shows in the list's Delete notice band as an ordinary
/// Delete's notice does, unprefixed, and not on the replacement's row (which once stood in for the band). Specified:
/// focus on b's button, a's Replace asked and confirmed with Enter, focus back on b's button; the helm removes a and
/// lists n; the reply opens n, whose terminal takes focus, the band shows the notice's words, and n's row shows no
/// line.
#[gpui::test]
fn a_replace_of_the_open_session_opens_its_replacement_and_focuses_it(cx: &mut TestAppContext) {
    replace_the_open_session_from_bs_button(cx, Confirm::Enter);
}

/// The same as [`a_replace_of_the_open_session_opens_its_replacement_and_focuses_it`] with Confirm clicked. The
/// question's card sits partly over the terminal, and a click on Confirm once also reached the terminal under it,
/// which took focus, so a click left focus on the terminal where Enter left it on the question's opener. Specified: the
/// same, with Confirm pressed by a mouse click.
#[gpui::test]
fn a_replace_confirmed_with_a_click_returns_focus_like_enter(cx: &mut TestAppContext) {
    replace_the_open_session_from_bs_button(cx, Confirm::Click);
}

/// How a test presses a question's Confirm.
#[derive(Clone, Copy)]
enum Confirm {
    Enter,
    Click,
}

/// The two focus tests above: see the first's docs.
fn replace_the_open_session_from_bs_button(cx: &mut TestAppContext, confirm: Confirm) {
    let (mut fake, _connection) = started(cx);
    fake.connect(snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    cx.run_until_parked();
    let (root, cx) = cx.add_window_view(|window, cx| {
        let main = cx.new(|cx| MainView::new(window, cx));
        Root::new(main, window, cx)
    });
    cx.update(|window, _| window.activate_window());
    test_support::settle(cx);
    let list = cx.update(|_, cx| {
        let main = root.read(cx).view().clone().downcast::<MainView>().unwrap();
        main.read(cx).session_list().clone()
    });
    assert_eq!(selected(cx).as_deref(), Some("a"), "the premise: a is open");
    pending(&mut fake);
    test_support::click(cx, "session-menu-b");
    test_support::keys(cx, "escape");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-b"),
        "the premise: focus is on b's button"
    );

    cx.update(|window, cx| {
        let mark = Mark::take(cx);
        let target = super::menu::actionable("a", cx).expect("the row offers Replace");
        list.update(cx, |list, cx| list.replace(&target, &mark, window, cx));
    });
    test_support::settle(cx);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("prompt-confirm"),
        "the premise: the question starts on Confirm"
    );
    match confirm {
        Confirm::Enter => test_support::keys(cx, "enter"),
        Confirm::Click => test_support::click(cx, "prompt-confirm"),
    }
    let [(id, _, _)] = pending(&mut fake)[..] else {
        panic!("one Replace was sent");
    };
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-b"),
        "the premise: the question gave focus back to b's button, and nothing was touched since Confirm"
    );
    the_helm_replaces_a_with_n(&mut fake, cx, id, "a");
    assert_eq!(selected(cx).as_deref(), Some("n"));
    assert!(
        terminal_focused(cx),
        "the replacement's terminal took focus from b's button"
    );
    assert_eq!(band_notices(cx), ["the checkout moved to the trash"]);
    assert_eq!(label_of(cx, "session-outcome-n"), None);
}

/// Replace can lose the reply after the host has already removed the original.
/// The list must release the selection it held for Replace, even on that error.
/// The words belong to the source, whose row is gone, so
/// nothing shows them (recorded in the parity file's deviations). Specified: with a's Replace sent, a pushed removal of
/// a with n listed keeps a selected; a refusal then moves the selection off a, to n, and the refusal's words are
/// painted nowhere.
#[gpui::test]
fn a_replace_refused_after_its_source_went_lets_the_selection_move_on(cx: &mut TestAppContext) {
    let (mut fake, cx, id) = replacing_the_open_session(cx);
    fake.push(change(
        listing_meta(&["n", "b"], 2, false),
        &[session("n")],
        &["a"],
    ));
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("a"), "the premise: a is held");
    let words = "The new session started, but Farhelm couldn't confirm that the original (older) \
                 session was removed (a lost reply). If the original is still listed once the host \
                 is connected, delete it.";
    fake.reply_marked(
        id,
        500,
        vec![crate::operations::HelmMarker::ReplacementExists],
        Some(json!(words)),
    );
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("n"));
    assert!(
        !texts(cx)
            .iter()
            .any(|text| text.contains("The new session started")),
        "the source's refusal has no row to show on"
    );
}

/// The helm lists the replacement before it removes the source and answers, so the user can Stop it meanwhile. When the
/// notice went on the replacement's row it had to be dropped then (a note under that Stop would have outlived it), so
/// the one outcome R-74JV4 says is never silent went unseen. The band belongs to no session's operations, so nothing
/// running anywhere keeps the notice out of it. Specified: with a's Replace sent and n listed without tabs, n's Stop is
/// sent; the Replace's reply carries a delete notice, which the band shows at once; once n's Stop succeeds, the band
/// still shows it and n's row shows no line. Copy path and Dismiss belong to a's notice even after its row is gone.
#[gpui::test]
fn a_replaces_delete_notice_shows_in_the_band_while_the_replacement_has_work_running(
    cx: &mut TestAppContext,
) {
    let (mut fake, cx, id) = replacing_the_open_session(cx);
    let mut listed = change(listing_meta(&["n", "b"], 2, false), &[], &["a"]);
    listed.upsert = vec![entry(&session("n"), 0)];
    fake.push(listed);
    test_support::settle(cx);
    choose(cx, "session-menu-n", "session-menu-stop");
    test_support::click(cx, "prompt-confirm");
    let [(stopped, _, _)] = pending(&mut fake)[..] else {
        panic!("n's Stop was sent");
    };
    let mut reply = replacement_reply();
    reply["delete_notice"] = json!("The checkout stayed at /work/a.");
    reply["delete_notice_paths"] = json!(["/work/a"]);
    fake.reply(id, 200, Some(reply));
    test_support::settle(cx);
    assert_eq!(
        selected(cx).as_deref(),
        Some("n"),
        "the premise: the reply was read and opened n (a was open and held, so only a decoded reply moves it)"
    );
    assert_eq!(
        band_notices(cx),
        ["The checkout stayed at /work/a."],
        "shown while n's Stop runs"
    );
    assert_eq!(
        label_of(cx, "session-delete-notice-context-0").as_deref(),
        Some("a on buildbox")
    );
    assert_eq!(
        label_of(cx, "session-delete-notice-0-copy-path-/work/a").as_deref(),
        Some("Copy path")
    );
    fake.reply(stopped, 200, Some(json!({})));
    test_support::settle(cx);
    assert_eq!(band_notices(cx), ["The checkout stayed at /work/a."]);
    assert_eq!(label_of(cx, "session-outcome-n"), None);
    dismiss_saved_notice(&mut fake, cx, 57);
}

/// R-V4P1S: "Once the user has moved on, a later result moves no focus". The replacement still opens,
/// since its source is still the open session, but focus stays where the user put it. Focus is put on a control (b's
/// menu button) so the difference shows: a terminal that took focus away from a control would be the result moving it.
/// Specified: with a's Replace sent, the user opens b's menu and closes it with Escape, leaving focus on b's menu
/// button; the reply opens n, and focus is still on b's button.
#[gpui::test]
fn a_replace_after_the_user_moved_on_opens_its_replacement_without_focus(cx: &mut TestAppContext) {
    let (mut fake, cx, id) = replacing_the_open_session(cx);
    test_support::click(cx, "session-menu-b");
    test_support::keys(cx, "escape");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-b"),
        "the premise: focus is on b's button"
    );
    the_helm_replaces_a_with_n(&mut fake, cx, id, "a");
    assert_eq!(selected(cx).as_deref(), Some("n"));
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-b"));
}

/// R-WPQ75: a completed Replace whose source is no longer selected "just appears in the list", and the user stays where
/// they are. Specified: with a's Replace sent, the user opens b; the pushed removal and the reply leave b open, with n
/// listed.
#[gpui::test]
fn a_replace_after_the_user_opened_another_session_leaves_them_there(cx: &mut TestAppContext) {
    let (mut fake, cx, id) = replacing_the_open_session(cx);
    test_support::click(cx, "session-row-b");
    the_helm_replaces_a_with_n(&mut fake, cx, id, "b");
    assert_eq!(selected(cx).as_deref(), Some("b"));
    assert_eq!(label_of(cx, "session-row-n").as_deref(), Some("n"));
}

// ---- The YOLO question a Replace meets -----------------------------------------------------------------------------

/// The standard Codex fixture offers Guarded before the permanent answer.
pub(crate) const PERMANENT_REPLACE_ANSWER: &str = "prompt-alternative-1";

/// The bounds a fresh frame draws the element `id` at, by the frame's own record (rows' items carry an id but no debug
/// selector).
pub(crate) fn node_bounds(cx: &mut VisualTestContext, id: &str) -> gpui::Bounds<Pixels> {
    frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("{id} is drawn"))
        .bounds
}

/// R-1QBY8: the GUI answers the helm's YOLO refusal with a prominent confirmation, "shown with the control or surface
/// that started the launch", and R-V6G9Y: "a plain Replace's question, which arrives after its reply, takes focus only
/// if the user has not moved on since answering Replace", on Cancel. The question's words and answers are the
/// launcher's and tested there; this pins where it shows and that the helm's command-line sentence does not. Specified:
/// with a's Replace confirmed from its row's menu and nothing touched since, a YOLO refusal draws the question inside
/// a's row, focus on Cancel; no "Replace: …" line shows on a's row, and nothing more is sent.
#[gpui::test]
fn a_yolo_refused_replace_asks_the_launchers_question_in_its_row(cx: &mut TestAppContext) {
    let (mut fake, cx, id) = replacing_the_open_session(cx);
    refuse_for_yolo(&mut fake, cx, id);
    assert!(
        drawn_inside(cx, "prompt-confirm", "session-item-a"),
        "the question is drawn in a's row"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        None,
        "the helm's sentence is not shown"
    );
    assert!(fake.commands().is_empty(), "nothing more was sent");
}

/// The launcher's YOLO question for a Replace (`launcher::entry::ask_yolo_for_replace`) names the
/// machine an agent would act on unchecked, so a wrong or generic name would leave the user unable to tell which host
/// they are agreeing for. The registry and the row both name this host buildbox.
/// Specified: the question's line about asking names the row's host, `buildbox`, not "this host".
#[gpui::test]
fn the_question_names_the_sources_host(cx: &mut TestAppContext) {
    let (mut fake, cx, id) = replacing_the_open_session(cx);
    refuse_for_yolo(&mut fake, cx, id);
    assert_eq!(
        label_of(cx, "yolo-asks").as_deref(),
        Some("buildbox asks before every YOLO launch. Nothing has been started.")
    );
}

/// Two environments can share a recipe. Plain Replace must identify the particular one both when asking for
/// permission and when reporting a setting that took effect even though the replacement failed.
#[gpui::test]
fn replace_names_the_environment_in_the_yolo_question_and_saved_setting(cx: &mut TestAppContext) {
    use super::environment_tests::{Provider, connected, environment_host, registry};

    for (provider, expected) in [
        (Provider::Sandbox, "dev sandbox (owned-environment)"),
        (
            Provider::Container,
            "dev container on Build machine (owned-environment)",
        ),
    ] {
        let mut app = cx.new_app();
        let mut host = environment_host(provider, connected());
        host.name = "owned-environment".into();
        let mut state = super::menu_tests::snapshot(&[(session("a"), 0)], false);
        state.push(registry(&host));
        let (mut fake, cx) = open_main(&mut app, state);
        pending(&mut fake);
        choose(cx, "session-menu-a", "session-menu-replace");
        test_support::click(cx, "prompt-confirm");
        let [(id, path, _)] = &pending(&mut fake)[..] else {
            panic!("expected one Replace");
        };
        assert!(path.ends_with("/replace"));
        refuse_for_yolo(&mut fake, cx, *id);
        assert_eq!(
            label_of(cx, "yolo-asks"),
            Some(format!(
                "{expected} asks before every YOLO launch. Nothing has been started."
            ))
        );
        test_support::click(cx, PERMANENT_REPLACE_ANSWER);
        let [write] = &fake.commands()[..] else {
            panic!("expected one host setting write");
        };
        assert_eq!(write.path, "/api/hosts/2/yolo-without-asking");
        fake.reply(write.id, 200, Some(json!({})));
        test_support::settle(cx);
        let [(retry, _, _)] = pending(&mut fake)[..] else {
            panic!("expected one retry after saving");
        };
        fake.reply(retry, 409, Some(json!("Refused.")));
        test_support::settle(cx);
        assert_eq!(
            label_of(cx, "session-outcome-a"),
            Some(format!(
                "Replace: Refused. {expected} will now start YOLO sessions without asking."
            ))
        );
    }
}

/// R-1QBY8: the GUI "retries with the override only when the user confirms", and the retry is the same Replace (the
/// source and the Delete guard the user's Replace question froze; that the frozen guard survives the source coming back
/// to life is [`nothing_alive_guard_survives`]'s). Exactly once: a second Replace would be refused for a source the
/// first already removed, after creating a second replacement. Its success follows Replace's own rule. Specified: on an
/// ended a without tabs, the one-off answer sends one Replace of a, the body pinned with `confirm_yolo` set and
/// `only_if_nothing_alive` as its question froze it; the question goes; the helm's replacement n opens and its terminal
/// takes focus; nothing else is sent.
#[gpui::test]
fn the_one_off_answer_replaces_again_with_consent_exactly_once(cx: &mut TestAppContext) {
    let (mut fake, cx, id) = replacing_open(cx, ended("a"));
    refuse_for_yolo(&mut fake, cx, id);
    test_support::click(cx, "prompt-confirm");
    let sent = pending(&mut fake);
    let [(again, _, _)] = sent[..] else {
        panic!("one Replace was sent again, not {}", sent.len());
    };
    assert_eq!(requests(sent), [consented("a", DeleteGuard::NothingAlive)]);
    assert!(!drawn(cx, "prompt-confirm"), "the question went");
    the_helm_replaces_a_with_n(&mut fake, cx, again, "a");
    assert_eq!(selected(cx).as_deref(), Some("n"));
    assert!(
        terminal_focused(cx),
        "the replacement's terminal took focus"
    );
    assert_eq!(pending(&mut fake), [], "no second Replace");
}

/// R-G9KB0, for plain Replace's YOLO question. The refusal arrives while the user may be typing, and GPUI draws the
/// question before it handles a queued key, so a Tab and Enter meant for something else could replace the session, or
/// turn the host's YOLO question off for good, before the user ever saw it. Specified: with the question drawn but not
/// shown, Tab reaches each answer after Cancel (the guarded, permanent and one-off ones), Enter on each sends nothing
/// and leaves the question open; once the frame is shown, Enter on the one-off answer sends its Replace.
#[gpui::test]
fn yolo_answers_do_nothing_until_the_question_is_on_screen(cx: &mut TestAppContext) {
    let (mut fake, cx, id) = replacing_the_open_session(cx);
    refuse_for_yolo(&mut fake, cx, id);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    // Raw keys throughout: `test_support::keys` would show the frame first.
    for answer in [
        "prompt-alternative-0",
        PERMANENT_REPLACE_ANSWER,
        "prompt-confirm",
    ] {
        cx.simulate_keystrokes("tab");
        assert_eq!(focused_id(cx).as_deref(), Some(answer));
        cx.simulate_keystrokes("enter");
        test_support::settle(cx);
        assert!(fake.commands().is_empty(), "{answer} sent nothing");
        assert!(
            cx.update(|_, cx| super::replace_yolo::open("a", cx)),
            "{answer} left the question open"
        );
    }

    test_support::show_next_frame(cx);
    assert!(
        fake.commands().is_empty(),
        "showing the question replays no refused press"
    );
    cx.simulate_keystrokes("enter");
    assert_eq!(
        requests(pending(&mut fake)),
        [consented("a", DeleteGuard::NoTabs)]
    );
}

/// Waiting for the screen must not trap the user: dismissing starts nothing, so it needs no shown frame. Specified: a
/// question drawn but not shown closes on Enter on Cancel, and one asked again the same way closes on Escape; neither
/// sends anything.
#[gpui::test]
fn cancel_and_escape_close_a_yolo_question_not_yet_on_screen(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    pending(&mut fake);
    for key in ["enter", "escape"] {
        choose(cx, "session-menu-a", "session-menu-replace");
        test_support::click(cx, "prompt-confirm");
        let [(id, _, _)] = pending(&mut fake)[..] else {
            panic!("one Replace was sent");
        };
        refuse_for_yolo(&mut fake, cx, id);
        cx.simulate_keystrokes("tab enter");
        test_support::settle(cx);
        assert!(
            cx.update(|_, cx| super::replace_yolo::open("a", cx)),
            "the premise: not shown yet, so an answer other than Cancel is refused"
        );
        cx.simulate_keystrokes("shift-tab");
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
        cx.simulate_keystrokes(key);
        test_support::settle(cx);
        assert!(
            !cx.update(|_, cx| super::replace_yolo::open("a", cx)),
            "{key} closed the question"
        );
        assert!(fake.commands().is_empty(), "{key} sent nothing");
    }
}

/// A saved Codex session whose mode is unknown can be replaced in Guarded
/// mode. Tab reaches that answer before the host setting, and answering sends
/// one guarded Replace with the original deletion precondition and choices.
/// A rename received while the question is open carries into the new session.
/// The request also says its settings were copied from the row, which is what
/// keeps the listed wrapper from becoming the user's default (R-2ET33).
/// This is an intentional individual Replace of a resumable source, so the batch check would refuse it.
#[gpui::test]
fn guarded_answer_replaces_with_the_saved_choices_and_delete_guard(cx: &mut TestAppContext) {
    let source = ended("a")
        .host(2)
        .title("Release notes")
        .cwd("/work")
        .launch(json!({
            "kind": "agent",
            "selection": {
                "harness": "codex", "model": "gpt-6-astra", "effort": "high", "permissions": null,
                "wrapper_prefix": ["env", "TERM=xterm"],
            },
            "start": ["env", "TERM=xterm", "codex", "{farhelm_args}"],
            "resume": null,
        }));
    let renamed = source.clone().title("Final release notes");
    let (mut helm, cx, id) = replacing_open(cx, source);
    assert_eq!(guard_now(cx, "a"), Some(DeleteGuard::NothingAlive));
    refuse_for_yolo(&mut helm, cx, id);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert_eq!(
        label_of(cx, "prompt-alternative-0").as_deref(),
        Some("Replace as guarded instead")
    );
    test_support::keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-alternative-0"));
    test_support::keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some(PERMANENT_REPLACE_ANSWER));
    push(&mut helm, &["a", "b"], &[(renamed, 0)], cx);
    assert_eq!(
        label_of(cx, "session-row-a").as_deref(),
        Some("Final release notes")
    );
    test_support::click(cx, "prompt-alternative-0");

    let commands = helm.commands();
    let [command] = commands.as_slice() else {
        panic!(
            "expected one guarded Replace, got {} requests",
            commands.len()
        );
    };
    assert_eq!(command.method, Method::Post);
    assert_eq!(command.path, "/api/sessions/a/replace");
    let body = command.body.as_ref().expect("the Replace body");
    assert!(body.get("bulk").is_none());
    assert_eq!(body["confirm_yolo"], json!(false));
    assert_eq!(body["settings_from_source"], json!(true));
    assert_eq!(body["only_if_nothing_alive"], json!(true));
    assert_eq!(body["only_if_agent_ended"], json!(false));
    let with = &body["with"];
    assert_eq!(with["host"], json!(2));
    assert_eq!(with["cwd"], json!("/work"));
    assert_eq!(with["title"], json!("Final release notes"));
    assert_eq!(with["confirm_yolo"], json!(false));
    assert_eq!(
        with["launch"],
        json!({
            "harness": "codex", "model": "gpt-6-astra", "effort": "high", "permissions": "guarded",
            "wrapper_prefix": ["env", "TERM=xterm"],
        })
    );
    assert!(!drawn(cx, "prompt-alternative-0"));
}

/// A row can leave the listing before an already-drawn answer is clicked. Every answer that starts a session should
/// then leave an explanation on that session's operation line instead of silently closing or sending a replacement, and
/// the permanent one must not change the host's setting for a session the window no longer knows (R-WCVME).
/// Specified: for the guarded, permanent and one-off answers in turn, a click on the drawn answer after a has left the
/// listing records the note, closes the question and sends nothing.
#[gpui::test]
fn an_answer_leaves_a_note_if_the_source_left_the_listing(cx: &mut TestAppContext) {
    let source = ended("a").launch(json!({
        "kind": "agent",
        "selection": {"harness": "codex", "permissions": "yolo"},
        "start": ["codex", "{farhelm_args}"],
        "resume": null,
    }));
    let (mut helm, cx) = open_main(
        cx,
        snapshot(&[(source.clone(), 0), (session("b"), 0)], false),
    );
    pending(&mut helm);
    for answer in [
        "prompt-alternative-0",
        PERMANENT_REPLACE_ANSWER,
        "prompt-confirm",
    ] {
        push(&mut helm, &["a", "b"], &[(source.clone(), 0)], cx);
        choose(cx, "session-menu-a", "session-menu-replace");
        test_support::click(cx, "prompt-confirm");
        let [(id, _, _)] = pending(&mut helm)[..] else {
            panic!("one Replace was sent");
        };
        refuse_for_yolo(&mut helm, cx, id);
        assert_eq!(
            label_of(cx, "prompt-alternative-0").as_deref(),
            Some("Replace as guarded instead")
        );
        let at = test_support::center(cx, answer);
        test_support::show_next_frame(cx);
        cx.update(|window, cx| {
            test_support::withdraw_presented_choice::<SessionRow>("a", cx);
            test_support::click_before_redraw(at, window, cx);
            let operations = session::current_operations(cx).unwrap();
            let note = operations.read(cx).failure(&OpKey::session("a")).unwrap();
            assert_eq!(
                note.message.raw(),
                "This session changed, so nothing was replaced. Try Replace again."
            );
            assert_eq!(note.yolo_allowed_on, None, "{answer} saved no setting");
        });
        test_support::settle(cx);
        assert!(answer_requests(&mut helm).is_empty(), "{answer}");
        assert!(!drawn(cx, "prompt-alternative-0"));
    }
}

/// The line of a session whose Replace question was answered after the session had changed.
const CHANGED: &str = "Replace: This session changed, so nothing was replaced. Try Replace again.";

/// What a line ends with when the permanent answer changed the host's setting and its Replace then started nothing.
const NOW_ALLOWED: &str = " buildbox will now start YOLO sessions without asking.";

/// The paths of the Replaces and of the writes of a host's YOLO setting sent since the last call: everything an answer
/// to the YOLO question can send. They stay unanswered, and every other command is answered with success.
fn answer_requests(fake: &mut FakeHelm) -> Vec<String> {
    let mut found = Vec::new();
    for command in fake.commands() {
        if command.path.ends_with("/replace") || command.path.ends_with("/yolo-without-asking") {
            found.push(command.path);
        } else {
            fake.reply(command.id, 200, None);
        }
    }
    found
}

/// Dispatch b's Replace after seeing the loss warning. Leave the request out so the test can distinguish
/// consent at dispatch from a fresh snapshot taken when the YOLO refusal comes back.
fn replace_warned_chat(fake: &mut FakeHelm, cx: &mut VisualTestContext) -> u64 {
    choose(cx, "session-menu-b", "session-menu-replace");
    assert!(texts(cx).iter().any(|line| line.contains("unsent draft")));
    test_support::click(cx, "prompt-confirm");
    let [(id, path, _)] = &pending(fake)[..] else {
        panic!("expected one Replace");
    };
    assert_eq!(path, "/api/sessions/b/replace");
    *id
}

/// A loss warning covers only the messages at risk when Replace starts. More can arrive even in a read-only chat.
/// Each approving YOLO answer must refuse a new recovery copy, and Stop asking must check both before and
/// after saving the setting. Once the user confirms a fresh warning, those same messages allow the write.
#[gpui::test]
fn yolo_answers_recheck_each_recovery_source(cx: &mut TestAppContext) {
    use crate::drafts;
    use farhelm_proto::direct_agent::{QueuedPrompt, queued_prompt_bytes};

    let b = session("b")
        .agent_kind("codex-direct")
        .status(json!({"state": "interrupted"}));
    let mut launch = b.entry().value["launch"].take();
    launch["selection"]["harness"] = json!("codex-direct");
    let rows = [(session("a"), 0), (b.launch(launch), 0)];
    let (mut fake, cx) = open_main(cx, snapshot(&rows, false));
    assert_eq!(selected(cx).as_deref(), Some("a"));
    pending(&mut fake);
    let waiting = cx.update(|_, cx| {
        let mut draft = drafts::PromptDraft::default();
        draft.draft.text = "unfinished".into();
        drafts::keep_prompt("b", draft, cx);
        drafts::waiting("b", cx)
    });
    let queue = |id: &str| {
        waiting.borrow_mut().replace_messages(&[QueuedPrompt {
            wait: None,
            synthetic: false,
            prompt_id: id.into(),
            text: "private return".into(),
            attachments: vec![],
            recordings: vec![],
            checkpoint_bytes: queued_prompt_bytes("private return", &[], &[], Some(id)),
        }]);
    };
    let reject = |fake: &mut FakeHelm, cx: &mut VisualTestContext, answer: &'static str| {
        assert_eq!(label_of(cx, "session-outcome-b"), None);
        assert!(drawn(cx, answer));
        test_support::click(cx, answer);
        test_support::settle(cx);
        assert!(answer_requests(fake).is_empty(), "{answer}");
        assert!(!drawn(cx, answer));
        assert_eq!(label_of(cx, "session-outcome-b").as_deref(), Some(CHANGED));
    };

    // The first warning covered only a draft. The interrupted queue arrives before the YOLO question.
    let id = replace_warned_chat(&mut fake, cx);
    queue("first");
    refuse_for_yolo(&mut fake, cx, id);
    reject(&mut fake, cx, "prompt-confirm");

    // From here on the warning is for recovery alone. A send fails while the question waits.
    cx.update(|_, cx| drafts::keep_prompt("b", drafts::PromptDraft::default(), cx));
    let id = replace_warned_chat(&mut fake, cx);
    refuse_for_yolo(&mut fake, cx, id);
    assert!(drawn(cx, "prompt-alternative-0"));
    cx.update(|_, cx| {
        let outbox = drafts::outbox("b", cx);
        assert!(!outbox.has_recovery(false));
        outbox.refuse_before_draw();
        assert!(outbox.has_recovery(false));
    });
    reject(&mut fake, cx, "prompt-alternative-0");

    let id = replace_warned_chat(&mut fake, cx);
    refuse_for_yolo(&mut fake, cx, id);
    assert!(drawn(cx, PERMANENT_REPLACE_ANSWER));
    cx.update(|_, cx| drafts::keep_initial("b", "launch message".into(), cx));
    assert_eq!(waiting.borrow().initial().unwrap().0, "launch message");
    reject(&mut fake, cx, PERMANENT_REPLACE_ANSWER);

    // The interrupted queue can show the same message as refuse_before_draw's outbox entry.
    // Seeing that ID from a second source must still let Stop asking write the setting.
    let id = replace_warned_chat(&mut fake, cx);
    refuse_for_yolo(&mut fake, cx, id);
    queue("pending");
    test_support::click(cx, PERMANENT_REPLACE_ANSWER);
    let [write] = &fake.commands()[..] else {
        panic!("only the host write is out");
    };
    assert_eq!(write.path, "/api/hosts/2/yolo-without-asking");
    // A different ID with identical text during the write does require another warning.
    assert_eq!(waiting.borrow().messages[0].prompt_id, "pending");
    queue("second");
    fake.reply(write.id, 200, Some(json!({})));
    test_support::settle(cx);
    assert!(answer_requests(&mut fake).is_empty());
    assert_eq!(
        label_of(cx, "session-outcome-b"),
        Some(format!("{CHANGED}{NOW_ALLOWED}"))
    );
}

/// a's permanent answer given, and its write of the host's setting out: the window, the fake and the write's id. For
/// tests of what can still happen before the Replace goes.
fn permanent_answer_out(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext, u64) {
    let (mut fake, cx, id) = replacing_the_open_session(cx);
    refuse_for_yolo(&mut fake, cx, id);
    test_support::click(cx, PERMANENT_REPLACE_ANSWER);
    let [write] = &fake.commands()[..] else {
        panic!("only the host write is out");
    };
    assert_eq!(write.path, "/api/hosts/2/yolo-without-asking");
    let write = write.id;
    (fake, cx, write)
}

/// The first plain Replace asks the host to use its own settings. A YOLO retry instead relies on the listed
/// launch, even recompiling it for Guarded. A dispute must prevent the question or invalidate every answer
/// without writing the host setting, even if the displayed launch itself hasn't changed.
#[gpui::test]
fn disputed_launch_prevents_replace_from_copying_unconfirmed_settings(cx: &mut TestAppContext) {
    let dispute = |fake: &mut FakeHelm, cx: &mut VisualTestContext| {
        let mut changes = change(listing_meta(&["a", "b"], 2, false), &[], &[]);
        let mut row = entry(&session("a"), 0);
        row.value["launch_order"] = json!(farhelm_proto::LaunchOrder::Disputed(Some(1)));
        changes.upsert.push(row);
        fake.push(changes);
        test_support::settle(cx);
    };
    let (mut fake, window, id) = replacing_the_open_session(cx);
    dispute(&mut fake, window);
    refuse_for_yolo(&mut fake, window, id);
    assert!(!drawn(window, "prompt-confirm"));
    assert!(label_of(window, "session-outcome-a").is_some_and(|line| line.contains(YOLO_WORDS)));
    for answer in [
        "prompt-confirm",
        "prompt-alternative-0",
        PERMANENT_REPLACE_ANSWER,
    ] {
        let (mut fake, window, id) = replacing_the_open_session(cx);
        refuse_for_yolo(&mut fake, window, id);
        dispute(&mut fake, window);
        test_support::click(window, answer);
        test_support::settle(window);
        assert!(answer_requests(&mut fake).is_empty(), "{answer}");
        assert_eq!(
            label_of(window, "session-outcome-a").as_deref(),
            Some(CHANGED)
        );
    }
}

/// a with another launch than the fixture's, which the YOLO question showed.
fn relaunched_a() -> Fixture {
    session("a").launch(json!({
        "kind": "command", "command": "other-agent", "yolo": true, "agent": null, "resume": null,
    }))
}

/// R-WCVME: the user agreed to run one launch on one host unchecked, and the session can get another launch or host
/// while the question is open. An answer that went ahead would start something the user never saw, and the permanent
/// one would first turn off the host's question for good.
///
/// Specified: with a's question open, a's launch changes, or a moves to another host. The one-off and the permanent
/// answer then send nothing, not even the setting; the question goes, and a's row says that the session changed.
#[gpui::test]
fn an_approving_answer_sends_nothing_once_the_source_changed(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    pending(&mut fake);
    for (change, now) in [
        ("the launch", relaunched_a()),
        ("the host", session("a").host(1)),
    ] {
        for answer in ["prompt-confirm", PERMANENT_REPLACE_ANSWER] {
            push(&mut fake, &["a", "b"], &[(session("a"), 0)], cx);
            choose(cx, "session-menu-a", "session-menu-replace");
            test_support::click(cx, "prompt-confirm");
            let [(id, _, _)] = pending(&mut fake)[..] else {
                panic!("one Replace was sent");
            };
            refuse_for_yolo(&mut fake, cx, id);
            assert_eq!(label_of(cx, "session-outcome-a"), None, "the premise");
            push(&mut fake, &["a", "b"], &[(now.clone(), 0)], cx);
            test_support::click(cx, answer);
            test_support::settle(cx);
            assert!(
                answer_requests(&mut fake).is_empty(),
                "{answer} sent nothing after {change} changed"
            );
            assert!(!drawn(cx, answer), "the question went");
            assert_eq!(
                label_of(cx, "session-outcome-a").as_deref(),
                Some(CHANGED),
                "{answer} after {change} changed"
            );
        }
    }
}

/// R-WCVME: Cancel starts nothing whatever became of the session, so a note about the change would only alarm.
/// Specified: with a's question open, a's launch changes; Cancel closes the question, sends nothing and leaves no line.
#[gpui::test]
fn cancel_leaves_no_note_after_the_source_changed(cx: &mut TestAppContext) {
    let (mut fake, cx, id) = replacing_the_open_session(cx);
    refuse_for_yolo(&mut fake, cx, id);
    push(&mut fake, &["a", "b"], &[(relaunched_a(), 0)], cx);
    test_support::click(cx, "prompt-cancel");
    assert!(!drawn(cx, "prompt-confirm"), "the question went");
    assert!(answer_requests(&mut fake).is_empty());
    assert_eq!(label_of(cx, "session-outcome-a"), None);
}

/// R-WCVME: the permanent answer is two requests, and the session can change between them. The setting is then already
/// saved, and a user told only that nothing was replaced would believe the host still asks.
/// Specified: a's launch changes while the setting's write is out. Once the write succeeds no Replace goes, and a's row
/// says that the session changed and that the host now starts YOLO sessions without asking.
#[gpui::test]
fn a_change_after_the_setting_was_saved_says_the_host_no_longer_asks(cx: &mut TestAppContext) {
    let (mut fake, cx, write) = permanent_answer_out(cx);
    push(&mut fake, &["a", "b"], &[(relaunched_a(), 0)], cx);
    fake.reply(write, 200, Some(json!({})));
    test_support::settle(cx);
    assert!(answer_requests(&mut fake).is_empty(), "no Replace");
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        Some(format!("{CHANGED}{NOW_ALLOWED}"))
    );
}

/// R-WCVME: a session can leave the list while the setting is being saved, taking the row that would show the note.
/// The note is kept for the session, since the saved setting stays true. Specified: a leaves the list while the write
/// is out; once the write succeeds no Replace goes; when a is listed again, its row shows the longer note.
#[gpui::test]
fn the_note_about_a_saved_setting_waits_for_the_row_to_come_back(cx: &mut TestAppContext) {
    let (mut fake, cx, write) = permanent_answer_out(cx);
    fake.push(change(listing_meta(&["b"], 1, false), &[], &["a"]));
    test_support::settle(cx);
    assert!(!drawn(cx, "session-row-a"), "the premise: a is gone");
    fake.reply(write, 200, Some(json!({})));
    test_support::settle(cx);
    assert!(answer_requests(&mut fake).is_empty(), "no Replace");
    push(&mut fake, &["a", "b"], &[(session("a"), 0)], cx);
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        Some(format!("{CHANGED}{NOW_ALLOWED}"))
    );
}

/// R-4J40Y keeps the open session's outcome in its header, which is all that can show it while a filter hides the row.
/// Specified: a, open, is asked for Replace from its header and answered permanently. While the write is out a filter
/// hides a's row and a's launch changes. Once the write succeeds no Replace goes, and the header shows the longer note.
#[gpui::test]
fn the_header_shows_the_note_while_a_filter_hides_the_row(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    pending(&mut fake);
    test_support::click(cx, "session-header-replace");
    test_support::click(cx, "prompt-confirm");
    let [(id, _, _)] = pending(&mut fake)[..] else {
        panic!("one Replace was sent");
    };
    refuse_for_yolo(&mut fake, cx, id);
    test_support::click(cx, PERMANENT_REPLACE_ANSWER);
    let [write] = &fake.commands()[..] else {
        panic!("only the host write is out");
    };
    fake.push(change(
        carrying(listing_meta(&["b"], 2, false), "a"),
        &[relaunched_a()],
        &[],
    ));
    test_support::settle(cx);
    assert!(
        !drawn(cx, "session-row-a"),
        "the premise: a's row is hidden"
    );
    assert_eq!(selected(cx).as_deref(), Some("a"), "the premise: a is open");
    fake.reply(write.id, 200, Some(json!({})));
    test_support::settle(cx);
    assert!(answer_requests(&mut fake).is_empty(), "no Replace");
    assert_eq!(
        label_of(cx, "session-header-outcome-a"),
        Some(format!("{CHANGED}{NOW_ALLOWED}"))
    );
}

/// R-WCVME: the helm can still refuse the permanent answer's Replace, for one because the launch on the host is newer
/// than the list. Its words say that nothing was replaced, which leaves the saved setting unsaid. Specified: the
/// setting is saved and the helm refuses the Replace; a's row shows the helm's words, then that the host no longer
/// asks. Its next Replace takes the line away as usual.
#[gpui::test]
fn a_helm_refusal_after_the_setting_was_saved_says_both(cx: &mut TestAppContext) {
    const REFUSAL: &str =
        "This session's settings changed, so nothing was replaced. Try Replace again.";
    let (mut fake, cx, write) = permanent_answer_out(cx);
    fake.reply(write, 200, Some(json!({})));
    test_support::settle(cx);
    let [(again, _, _)] = pending(&mut fake)[..] else {
        panic!("one Replace was sent again");
    };
    fake.reply(again, 409, Some(json!(REFUSAL)));
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        Some(format!("Replace: {REFUSAL}{NOW_ALLOWED}"))
    );
    choose(cx, "session-menu-a", "session-menu-replace");
    test_support::click(cx, "prompt-confirm");
    assert_eq!(pending(&mut fake).len(), 1, "a's next Replace");
    assert_eq!(label_of(cx, "session-outcome-a"), None);
}

/// R-WCVME: the window itself holds a Replace back while a host change runs, after the permanent answer has saved the
/// setting. Specified: Add host's probe starts while the write is out. Once the write succeeds no Replace goes, and a's
/// row says why and that the host no longer asks.
#[gpui::test]
fn a_host_change_after_the_setting_was_saved_says_both(cx: &mut TestAppContext) {
    use crate::launcher::launch_tests::{HostChange, start_host_change};
    let (mut fake, cx, write) = permanent_answer_out(cx);
    start_host_change(cx, HostChange::Probe);
    fake.reply(write, 200, Some(json!({})));
    test_support::settle(cx);
    assert!(answer_requests(&mut fake).is_empty(), "no Replace");
    let line = label_of(cx, "session-outcome-a").expect("a line");
    assert!(
        line.starts_with("Replace: Wait for the host change"),
        "{line}"
    );
    assert!(line.ends_with(NOW_ALLOWED), "{line}");
}

/// R-WCVME: a session that is busy again when the setting is saved also holds the Replace back, and unlike the other
/// refusals of the operation store this one leaves a line. The open question does not refuse every action (Pin and Mark
/// unread use the session's key too), so this can happen. Specified: a is held while the write is out. Once the write
/// succeeds no Replace goes, and a's row says why and that the host no longer asks.
#[gpui::test]
fn a_session_busy_again_after_the_setting_was_saved_says_both(cx: &mut TestAppContext) {
    let (mut fake, cx, write) = permanent_answer_out(cx);
    cx.update(|_, cx| super::bulk::hold("a", crate::operations::Work::Rename, cx))
        .expect("a is free while the host's setting is written");
    fake.reply(write, 200, Some(json!({})));
    test_support::settle(cx);
    assert!(answer_requests(&mut fake).is_empty(), "no Replace");
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        Some(format!(
            "Replace: not started, another operation was in progress. Try again.{NOW_ALLOWED}"
        ))
    );
}

/// R-WCVME: a Replace whose reply the helm gave up waiting for goes on, so nothing has failed and its words stay as
/// they are. Every other failure has ended the Replace, also one with the same status: the helm answers 504 for a
/// create whose answer was lost, and the user must then learn that the next Replace won't ask
/// (`an_unanswered_create_after_the_setting_was_saved_says_both`). Specified: the setting is saved and the Replace is
/// answered 504 with the helm's marker. The row keeps the helm's words alone until the listing proves it gone.
#[gpui::test]
fn a_timed_out_replace_says_nothing_about_the_setting(cx: &mut TestAppContext) {
    const LATE: &str = "buildbox did not answer in time";
    let (mut fake, cx, write) = permanent_answer_out(cx);
    fake.reply(write, 200, Some(json!({})));
    test_support::settle(cx);
    let [(again, _, _)] = pending(&mut fake)[..] else {
        panic!("one Replace was sent again");
    };
    fake.reply_marked(
        again,
        504,
        vec![HelmMarker::HostReplyBound],
        Some(json!(LATE)),
    );
    test_support::settle(cx);
    assert_eq!(label_of(cx, "session-outcome-a").as_deref(), Some(LATE));
    fake.push(change(filtered(&["b"], 2, 1), &[], &["a"]));
    test_support::settle(cx);
    assert!(
        cx.update(|_, cx| super::outcome::current_line("a", cx))
            .is_some()
    );
    fake.push(change(listing_meta(&["b"], 1, false), &[], &[]));
    test_support::settle(cx);
    assert_eq!(
        cx.update(|_, cx| super::outcome::current_line("a", cx)),
        None
    );
}

/// The other half of [`a_timed_out_replace_says_nothing_about_the_setting`]: a 504 without the helm's marker.
#[gpui::test]
fn an_unanswered_create_after_the_setting_was_saved_says_both(cx: &mut TestAppContext) {
    const LOST: &str = "The host didn't confirm the launch";
    let (mut fake, cx, write) = permanent_answer_out(cx);
    fake.reply(write, 200, Some(json!({})));
    test_support::settle(cx);
    let [(again, _, _)] = pending(&mut fake)[..] else {
        panic!("one Replace was sent again");
    };
    fake.reply(again, 504, Some(json!(LOST)));
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        Some(format!("Replace: {LOST}.{NOW_ALLOWED}"))
    );
}

/// Custom flags may opt out of checks. The confirmation keeps those flags
/// under the YOLO answers and offers no automatic guarded equivalent.
#[gpui::test]
fn replace_with_saved_custom_flags_offers_no_guarded_answer(cx: &mut TestAppContext) {
    let source = ended("a").launch(json!({
        "kind": "agent",
        "selection": {"harness": "codex", "permissions": "custom", "permission_flags": ["--yolo"]},
        "start": ["codex", "--yolo", "{farhelm_args}"],
        "resume": null,
    }));
    let (mut helm, cx, id) = replacing_open(cx, source);
    refuse_for_yolo(&mut helm, cx, id);
    assert_eq!(
        label_of(cx, "prompt-alternative-0").as_deref(),
        Some("Replace, and don't ask again on this host")
    );
    assert!(!drawn(cx, PERMANENT_REPLACE_ANSWER));
    assert!(helm.commands().is_empty());
}

/// Where a fresh frame draws the element `id` inside `key`'s row item, by the frame's own parent links, if it does. For
/// a test with a question open in more than one row: their answers share their ids, so [`drawn_inside`], which follows
/// only the first element drawn under an id, and a click by id cannot tell them apart.
fn in_row(cx: &mut VisualTestContext, id: &str, key: &str) -> Option<gpui::Bounds<Pixels>> {
    let item = format!("session-item-{key}");
    let nodes = frame(cx);
    nodes
        .iter()
        .enumerate()
        .find(|(at, node)| {
            node.element_id.as_deref() == Some(id)
                && ancestors(&nodes, *at)
                    .any(|parent| nodes[parent].element_id.as_deref() == Some(item.as_str()))
        })
        .map(|(_, node)| node.bounds)
}

/// The old `replace.spec.ts` case "plain Replace preserves two sources' YOLO questions and answers independently".
/// R-1QBY8 keeps a plain Replace's YOLO question "with the control or surface that started the launch", and a session
/// has one Replace in flight at most, so two sessions' Replaces may both be refused and wait at once; the replace
/// module keeps one question per session for that reason. An answer that reached the other question, or a refusal that
/// replaced or closed it, would replace the wrong session or lose the other's. Replace uses the ordered lane, so a's
/// refusal comes first (the old case released the second source's first). Specified: with a's and then b's Replace
/// confirmed from their rows' menus and both out, YOLO refusals of both draw a question in each row; b's one-off answer
/// sends one Replace, of b with consent, takes b's question away and leaves a's; the helm's refusal of that Replace
/// shows on b's row, a's question still drawn. Both retries keep the guard against new tabs, even though a tab
/// appeared on b while the questions were open.
#[gpui::test]
fn two_sources_yolo_questions_wait_and_answer_independently(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    pending(&mut fake);
    let mut ids = Vec::new();
    for button in ["session-menu-a", "session-menu-b"] {
        choose(cx, button, "session-menu-replace");
        test_support::click(cx, "prompt-confirm");
        let [(id, _, _)] = pending(&mut fake)[..] else {
            panic!("one Replace was sent from {button}");
        };
        ids.push(id);
    }
    for id in ids {
        refuse_for_yolo(&mut fake, cx, id);
    }
    assert!(in_row(cx, "prompt-confirm", "a").is_some(), "a's question");
    assert!(in_row(cx, "prompt-confirm", "b").is_some(), "b's question");

    push(&mut fake, &["a", "b"], &[(session("b"), 1)], cx);
    assert_eq!(guard_now(cx, "b"), Some(DeleteGuard::Unconditional));
    // The answers wait for the screen, and a raw click, unlike `test_support::click`, shows no frame of its own.
    test_support::show_next_frame(cx);
    let answer = in_row(cx, "prompt-confirm", "b").expect("b's question");
    cx.simulate_click(answer.center(), Modifiers::none());
    test_support::check(cx);
    let sent = pending(&mut fake);
    let [(again, _, _)] = sent[..] else {
        panic!("one Replace was sent, not {}", sent.len());
    };
    assert_eq!(requests(sent), [consented("b", DeleteGuard::NoTabs)]);
    assert!(in_row(cx, "prompt-confirm", "b").is_none(), "b's went");
    assert!(in_row(cx, "prompt-confirm", "a").is_some(), "a's stays");

    fake.reply(again, 409, Some(json!("the host refused b")));
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "session-outcome-b").as_deref(),
        Some("Replace: the host refused b")
    );
    let answer = in_row(cx, "prompt-confirm", "a").expect("a's question survives b's refusal");
    cx.simulate_click(answer.center(), Modifiers::none());
    test_support::check(cx);
    assert_eq!(
        requests(pending(&mut fake)),
        [consented("a", DeleteGuard::NoTabs)]
    );
}

/// While the permanent answer's host write is out (the launcher's to send and test), the question must stay up with
/// its answers frozen, and the session's own Replace must not race the write's retry with a second request. Specified:
/// after the permanent answer only one command is out; meanwhile the question is still drawn in a's row through a
/// pushed change of another row, and a's menu Replace is unavailable and sends nothing; once the write succeeds,
/// exactly one Replace of a with consent is sent.
#[gpui::test]
fn the_permanent_answer_writes_the_host_setting_then_replaces_with_consent(
    cx: &mut TestAppContext,
) {
    let (mut fake, cx, id) = replacing_the_open_session(cx);
    refuse_for_yolo(&mut fake, cx, id);
    test_support::click(cx, PERMANENT_REPLACE_ANSWER);
    let sent = fake.commands();
    let [write] = &sent[..] else {
        panic!("only the host write is out, not {} commands", sent.len());
    };

    push(
        &mut fake,
        &["a", "b"],
        &[(session("b").title("renamed"), 0)],
        cx,
    );
    assert!(
        drawn_inside(cx, PERMANENT_REPLACE_ANSWER, "session-item-a"),
        "the question stays while its write is out"
    );
    choose(cx, "session-menu-a", "session-menu-replace");
    assert!(
        drawn(cx, "session-menu"),
        "a's Replace is unavailable meanwhile: the menu is still open"
    );
    assert!(fake.commands().is_empty(), "and nothing was sent");
    test_support::keys(cx, "escape");

    fake.reply(write.id, 200, Some(json!({})));
    test_support::settle(cx);
    assert_eq!(
        requests(pending(&mut fake)),
        [consented("a", DeleteGuard::NoTabs)]
    );
}

/// Where a test asks a plain Replace, which is where its YOLO question shows and where its refusal is read.
#[derive(Clone, Copy, Debug)]
pub(crate) enum ReplaceFrom {
    /// The Replace of the source's row menu, with another session open: the old sidebar case never opened the source.
    Row,
    /// The Replace of the open session's header.
    Header,
}

/// Which of the YOLO question's two answers that send the Replace again a test gives.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Consent {
    /// The one-off answer (`prompt-confirm`), which sends the Replace again at once.
    Once,
    /// The permanent answer, which first writes the host's "Start YOLO sessions without
    /// asking" and sends the Replace again only once that write succeeds.
    StopAsking,
}

/// The Delete guard a Replace asked of `key`'s row now would send ([`super::delete::guard`]), read from the store, or
/// `None` while the store lists no such row.
fn guard_now(cx: &mut VisualTestContext, key: &str) -> Option<DeleteGuard> {
    cx.update(|_, cx| {
        session::current_store(cx)?
            .read(cx)
            .collections()
            .get::<SessionRow>(key)
            .map(super::delete::guard)
    })
}

/// The old `yolo-guard.spec.ts` cases "a header replace keeps its confirmed nothing-alive answer" and "a sidebar
/// replace keeps its confirmed nothing-alive answer" (reference commit `24bc0580`), each answered "when confirmed once"
/// or "when told not to ask again": the body their thin tests share, here for the row's and in
/// `session_pane::header_tests` for the header's.
///
/// The Replace question that said nothing was alive is what the user agreed to, so the Replace sent again after the YOLO
/// question must carry that question's guard, and the supervisor then refuses to remove a source that came back to life
/// meanwhile. The old app once recomputed the guard when the YOLO answer arrived, so a session restarted in the meantime
/// lost the precondition, and its new agent was killed after a question that said nothing was running.
///
/// Specified, on an ended a without tabs beside a running b (b open for a Replace from a's row, a open for one from the
/// header): the Replace question warns only about leftover jobs and conversation loss; the helm refuses the confirmed Replace for YOLO and the YOLO
/// question is drawn. The helm then lists a running with a tab, so its row now gives no guard. The question stays
/// open. `consent` (the permanent answer once its host write succeeds) sends one Replace of a with `confirm_yolo` and
/// `only_if_nothing_alive` set; the helm's explanation of how to clean up shows as "Replace: …" where the
/// Replace was asked (a's row line, or the header's); and the refusal moves nothing: the open session stays the same
/// and a is still listed. After the permanent answer the line also says that the host no longer asks (R-WCVME).
pub(crate) fn nothing_alive_guard_survives(
    cx: &mut TestAppContext,
    from: ReplaceFrom,
    consent: Consent,
) {
    const NOTHING_ALIVE: &str = "Replacing discards the conversation and can stop background jobs; a fresh session with the same folder and settings takes its place:";
    // The first session of the snapshot is the open one, and the refusal shows on the line of where it was asked.
    let (rows, order, open, line) = match from {
        ReplaceFrom::Row => (
            [(session("b"), 0), (ended("a"), 0)],
            ["b", "a"],
            "b",
            "session-outcome-a",
        ),
        ReplaceFrom::Header => (
            [(ended("a"), 0), (session("b"), 0)],
            ["a", "b"],
            "a",
            "session-header-outcome-a",
        ),
    };
    let (mut fake, cx) = open_main(cx, snapshot(&rows, false));
    pending(&mut fake);
    assert_eq!(
        selected(cx).as_deref(),
        Some(open),
        "the premise: {open} is open"
    );

    match from {
        ReplaceFrom::Row => choose(cx, "session-menu-a", "session-menu-replace"),
        ReplaceFrom::Header => test_support::click(cx, "session-header-replace"),
    }
    assert!(
        texts(cx).iter().any(|text| text == NOTHING_ALIVE),
        "the premise: the question warns about background jobs without claiming any are still running"
    );
    test_support::click(cx, "prompt-confirm");
    let sent = pending(&mut fake);
    let [(id, _, _)] = sent[..] else {
        panic!("one Replace was sent, not {}", sent.len());
    };
    refuse_for_yolo(&mut fake, cx, id);
    // Only the YOLO question has a permanent answer; the Replace question has closed.
    assert!(
        drawn(cx, PERMANENT_REPLACE_ANSWER),
        "the premise: the YOLO question is drawn"
    );

    // Both the agent and a tab appear while the question is open. Recomputing at the answer would drop both checks.
    push(&mut fake, &order, &[(session("a"), 1)], cx);
    assert_eq!(
        guard_now(cx, "a"),
        Some(DeleteGuard::Unconditional),
        "the premise: a's row now shows something alive"
    );
    assert!(
        drawn(cx, PERMANENT_REPLACE_ANSWER),
        "the premise: the YOLO question is still drawn"
    );

    match consent {
        Consent::Once => test_support::click(cx, "prompt-confirm"),
        Consent::StopAsking => {
            test_support::click(cx, PERMANENT_REPLACE_ANSWER);
            let sent = fake.commands();
            let [write] = &sent[..] else {
                panic!("only the host write is out, not {} commands", sent.len());
            };
            fake.reply(write.id, 200, Some(json!({})));
            test_support::settle(cx);
        }
    }
    let sent = pending(&mut fake);
    let [(again, _, _)] = sent[..] else {
        panic!("one Replace was sent again, not {}", sent.len());
    };
    assert_eq!(
        requests(sent),
        [consented("a", DeleteGuard::NothingAlive)],
        "the question's guard, with consent"
    );

    let words = "The new session started, but the original (older) session couldn't be removed: \
                 the session is alive. Delete the original when you're ready.";
    fake.reply_marked(
        again,
        500,
        vec![crate::operations::HelmMarker::ReplacementExists],
        Some(json!(words)),
    );
    test_support::settle(cx);
    let setting = match consent {
        Consent::Once => "",
        Consent::StopAsking => NOW_ALLOWED,
    };
    assert_eq!(
        label_of(cx, line),
        Some(format!("Replace: {words}{setting}"))
    );
    assert_eq!(
        selected(cx).as_deref(),
        Some(open),
        "the selection stays where it was"
    );
    assert!(
        frame(cx)
            .iter()
            .any(|node| node.element_id.as_deref() == Some("session-row-a")),
        "a's row is still drawn"
    );
}

/// [`nothing_alive_guard_survives`] for the row's Replace answered once: the old "a sidebar replace keeps its confirmed
/// nothing-alive answer when confirmed once". See the driver for why and what is specified.
#[gpui::test]
fn a_sidebar_replace_keeps_its_confirmed_nothing_alive_answer_when_confirmed_once(
    cx: &mut TestAppContext,
) {
    nothing_alive_guard_survives(cx, ReplaceFrom::Row, Consent::Once);
}

/// Answering the row's Replace with "Replace, and don't ask again on this host" delays the retry until the host
/// setting is saved. The retry must still carry the original guard ([`nothing_alive_guard_survives`]).
#[gpui::test]
fn a_sidebar_replace_keeps_its_confirmed_nothing_alive_answer_when_told_not_to_ask_again(
    cx: &mut TestAppContext,
) {
    nothing_alive_guard_survives(cx, ReplaceFrom::Row, Consent::StopAsking);
}

/// R-DEXZZ: an open lifecycle confirmation or a pending request refuses another lifecycle action, and the YOLO question
/// is the Replace's confirmation. A Stop or Delete meanwhile would also take the session's key, so the answer's Replace
/// would be refused after the question closed. Specified: with a's YOLO question open in its row, a's
/// menu draws Rename, Clone, Replace with…, Replace, Stop and Delete unavailable (a click on each leaves the menu
/// open), and a click on each of the open session's header's Stop, Restart and its caret, Replace and its caret, Clone
/// and Delete (a is open) opens nothing; nothing is sent. Once the question is cancelled, a's menu Stop sends a's Stop.
/// New terminal and its shortcut send nothing either, until the question is cancelled.
#[gpui::test]
fn an_open_yolo_question_refuses_the_sessions_other_lifecycle_actions(cx: &mut TestAppContext) {
    let (mut fake, cx, id) = replacing_the_open_session(cx);
    refuse_for_yolo(&mut fake, cx, id);
    assert!(
        cx.update(|_, cx| super::replace_yolo::open("a", cx)),
        "the premise: the question is open"
    );
    test_support::click(cx, "session-menu-a");
    for item in [
        "session-menu-rename",
        "session-menu-clone",
        "session-menu-replace-with",
        "session-menu-replace",
        "session-menu-stop",
        "session-menu-delete",
    ] {
        test_support::click(cx, item);
        assert!(
            drawn(cx, "session-menu"),
            "{item} is unavailable: the menu is still open"
        );
    }
    test_support::keys(cx, "escape");
    // a is the open session, running without tabs, so its header's Stop would stop it at once and its Delete would ask.
    for button in [
        "session-header-stop",
        "session-header-restart",
        "session-header-restart-options",
        "session-header-replace",
        "session-header-replace-options",
        "session-header-clone",
        "session-header-delete",
        crate::terminal::set::ADD_ID,
    ] {
        assert!(drawn(cx, button), "the premise: {button} is there");
        test_support::click(cx, button);
        assert!(!any_layer(cx), "{button} opens nothing");
    }
    test_support::keys(cx, crate::actions::NEW_TERMINAL_TAB_CHORD);
    assert!(fake.commands().is_empty(), "nothing was sent");

    test_support::click(cx, "prompt-cancel");
    test_support::click(cx, crate::terminal::set::ADD_ID);
    let open = fake.commands().remove(0);
    assert_eq!(open.path, "/api/sessions/a/tabs");
    fake.reply(open.id, 409, Some(json!("no tab")));
    test_support::settle(cx);
    choose(cx, "session-menu-a", "session-menu-stop");
    test_support::click(cx, "prompt-confirm");
    assert_eq!(
        requests(pending(&mut fake)),
        [stop("a", true, false, false)]
    );
}

/// R-0GZCQ: the YOLO question closes when it is answered, so a consented Replace that finds another request holding the
/// session would otherwise vanish without a word, and the user would wait for a replacement that is not coming.
/// With a's YOLO question open, another request takes a's key. “Replace as YOLO anyway” then sends nothing, closes
/// the question and leaves "Replace: not started, another operation was in progress. Try again." on a's row.
#[gpui::test]
fn a_consented_replace_that_finds_its_session_busy_says_so(cx: &mut TestAppContext) {
    let (mut fake, cx, id) = replacing_the_open_session(cx);
    refuse_for_yolo(&mut fake, cx, id);
    cx.update(|_, cx| {
        let operations = session::current_operations(cx).unwrap();
        operations.update(cx, |operations, cx| {
            operations
                .hold(&OpKey::session("a"), Work::TabOpen, cx)
                .unwrap()
        });
    });
    test_support::click(cx, "prompt-confirm");
    assert!(!drawn(cx, "prompt-confirm"), "the question has closed");
    assert!(fake.commands().is_empty(), "nothing was sent");
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some("Replace: not started, another operation was in progress. Try again.")
    );
}

/// The launcher's YOLO question for a Replace (`launcher::entry::ask_yolo_for_replace`) hands its retry the answer's
/// mark, for the sidebar to combine with its own operation's moved-on flag (`Settled::user_moved_on`). The permanent
/// answer's retry is sent from the host write's reply, so the operation store's own mark, taken then, misses a press
/// the user made while the write was out; only the answer's mark sees it. Without the combination the replacement would
/// pull focus from wherever the user went. Specified: after the permanent answer, the user opens b's menu and closes it
/// with Escape while the write is out, leaving focus on b's menu button; the write succeeds, the consented Replace is
/// sent with nothing touched since, and the helm's replacement n opens with focus still on b's button.
#[gpui::test]
fn a_press_during_the_host_write_keeps_the_replacement_from_taking_focus(cx: &mut TestAppContext) {
    let (mut fake, cx, id) = replacing_the_open_session(cx);
    refuse_for_yolo(&mut fake, cx, id);
    test_support::click(cx, PERMANENT_REPLACE_ANSWER);
    let sent = fake.commands();
    let [write] = &sent[..] else {
        panic!("only the host write is out, not {} commands", sent.len());
    };
    test_support::click(cx, "session-menu-b");
    test_support::keys(cx, "escape");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-b"),
        "the premise: focus is on b's button"
    );
    fake.reply(write.id, 200, Some(json!({})));
    test_support::settle(cx);
    let [(again, _, _)] = pending(&mut fake)[..] else {
        panic!("one Replace was sent again");
    };
    the_helm_replaces_a_with_n(&mut fake, cx, again, "a");
    assert_eq!(selected(cx).as_deref(), Some("n"));
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-b"));
}

/// The launcher's YOLO question for a Replace (`launcher::entry::ask_yolo_for_replace`) is to be dropped with the UI
/// session. A reset drops the host write's reply, so a question whose write was out would otherwise stay frozen for
/// good, and with it the guard that keeps the session's own Replace back. Specified: with the permanent answer's write
/// out, the channel breaks and reconnects with the same sessions; a's row draws no question, and a's menu Replace asks
/// its Replace question again.
#[gpui::test]
fn a_reset_drops_the_question(cx: &mut TestAppContext) {
    let (mut fake, cx, id) = replacing_the_open_session(cx);
    refuse_for_yolo(&mut fake, cx, id);
    test_support::click(cx, PERMANENT_REPLACE_ANSWER);
    assert!(
        cx.update(|_, cx| super::replace_yolo::open("a", cx)),
        "the premise: the question is open, its write out"
    );
    fake.break_channel();
    test_support::settle(cx);
    fake.connect(snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    test_support::settle(cx);
    pending(&mut fake);
    assert!(
        !drawn(cx, PERMANENT_REPLACE_ANSWER),
        "the question went with the reset"
    );
    choose(cx, "session-menu-a", "session-menu-replace");
    assert!(
        drawn(cx, "prompt-confirm"),
        "a's Replace asks again after the reset"
    );
}

/// R-DK175: "Closing something the user opened returns focus to where it was before it opened", and Cancel starts
/// nothing; and a closed question must give its row back the height it took, since nothing shows there any more. The
/// question arrived where the Replace question had left focus, a's menu button, so that is where Cancel returns it.
/// Specified: a's row is as tall after the refused Replace's question is cancelled as before the Replace was asked;
/// Cancel sent nothing, the question went, a's row shows no line, and focus is back on a's menu button.
#[gpui::test]
fn cancel_drops_the_question_and_gives_focus_back_to_the_rows_button(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    pending(&mut fake);
    let before = node_bounds(cx, "session-item-a").size.height;
    choose(cx, "session-menu-a", "session-menu-replace");
    test_support::click(cx, "prompt-confirm");
    let [(id, _, _)] = pending(&mut fake)[..] else {
        panic!("one Replace was sent");
    };
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-a"),
        "the premise: the Replace question gave focus back to a's button"
    );
    refuse_for_yolo(&mut fake, cx, id);
    assert!(
        node_bounds(cx, "session-item-a").size.height > before,
        "the premise: the question made a's row taller"
    );
    test_support::click(cx, "prompt-cancel");
    assert!(!drawn(cx, "prompt-confirm"), "the question went");
    assert!(fake.commands().is_empty(), "Cancel sent nothing");
    assert_eq!(label_of(cx, "session-outcome-a"), None);
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-a"));
    assert_eq!(
        node_bounds(cx, "session-item-a").size.height,
        before,
        "a's row is as tall as before"
    );
}

/// The old app's "row Replace YOLO arrival respects focus" case: a user who went on to something else while the
/// Replace was out must not have focus pulled into the question, which waits where it belongs. Specified: with a's
/// Replace out, the user opens b's menu and closes it with Escape, leaving focus on b's menu button; the YOLO refusal
/// draws the question in a's row, and focus is still on b's button.
#[gpui::test]
fn a_yolo_question_after_the_user_moved_on_waits_without_focus(cx: &mut TestAppContext) {
    let (mut fake, cx, id) = replacing_the_open_session(cx);
    test_support::click(cx, "session-menu-b");
    test_support::keys(cx, "escape");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-b"),
        "the premise: focus is on b's button"
    );
    refuse_for_yolo(&mut fake, cx, id);
    assert!(drawn_inside(cx, "prompt-confirm", "session-item-a"));
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-b"));
}

/// R-1QBY8: the confirmation is "scrolled into view". A wheel scroll is not moving on (only key presses and clicks
/// are), so a user who scrolled the list while the Replace was out still gets the question with focus, and a focused
/// control the list scrolled away would leave Cancel off screen. Specified: with 200 idle sessions, s000's Replace from
/// its row's menu is out while the list is scrolled far down (s001 no longer drawn); the YOLO refusal moves focus to
/// the question's Cancel, which lies wholly inside the window.
///
/// The list also goes on drawing a scrolled-away row that holds focus, so Enter used to start the YOLO session from a
/// button nobody could see (R-G9KB0). Specified: with focus on "Replace as YOLO anyway" and the list scrolled far
/// down again, Enter sends nothing and brings that button wholly into the list's view; the next Enter sends the Replace
/// with consent.
#[gpui::test]
fn a_yolo_question_that_takes_focus_scrolls_its_row_into_view(cx: &mut TestAppContext) {
    let rows: Vec<_> = (0..200)
        .map(|index| {
            // The fixture keeps a `&'static str` key, as every fixed key in these tests is; the test leaks a few.
            let key: &'static str = Box::leak(format!("s{index:03}").into_boxed_str());
            session(key).status(json!({"state": "idle"}))
        })
        .collect();
    let keys: Vec<&str> = rows.iter().map(|row| row.key).collect();
    let (mut fake, cx) = open_main(
        cx,
        vec![
            super::tests::listing(&keys, &rows),
            super::tests::preferences(&["s001"], None),
        ],
    );
    pending(&mut fake);
    choose(cx, "session-menu-s000", "session-menu-replace");
    test_support::click(cx, "prompt-confirm");
    let [(id, _, _)] = pending(&mut fake)[..] else {
        panic!("one Replace was sent");
    };
    scroll_list(cx, px(5_000.));
    assert!(
        !frame(cx)
            .iter()
            .any(|node| node.element_id.as_deref() == Some("session-row-s001")),
        "the premise: the rows around s000 are scrolled away"
    );

    refuse_for_yolo(&mut fake, cx, id);
    test_support::settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    let view = cx.update(|window, _| window.viewport_size().height);
    let cancel = test_support::bounds(cx, "prompt-cancel");
    assert!(
        cancel.top() >= px(0.) && cancel.bottom() <= view,
        "Cancel is in view: {cancel:?} in a window {view:?} high"
    );

    focus_the_yolo_answer(cx);
    scroll_list(cx, px(5_000.));
    let list = test_support::bounds(cx, "session-rows");
    let hidden = test_support::bounds(cx, "prompt-confirm");
    assert!(
        !hidden.intersects(&list),
        "the premise: the answer is out of view: {hidden:?} in {list:?}"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    test_support::keys(cx, "enter");
    assert!(
        pending(&mut fake).is_empty(),
        "Enter on an answer out of view launches nothing"
    );
    let back = test_support::bounds(cx, "prompt-confirm");
    assert!(
        back.top() >= list.top() && back.bottom() <= list.bottom(),
        "and brings the answer back: {back:?} in {list:?}"
    );
    test_support::keys(cx, "enter");
    let [(_, _, body)] = &pending(&mut fake)[..] else {
        panic!("the next Enter sent one Replace");
    };
    assert_eq!(body["confirm_yolo"], json!(true));
}

/// The first reveal sees the row's old height and can leave it where it is. Once the list measures the row with
/// the YOLO question under it, the answers would be below the fold. With no further input, the list must draw
/// them in view with Cancel focused.
#[test]
fn a_yolo_question_below_its_rows_last_line_is_scrolled_into_view_too() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        use super::row_tests::node;

        let (mut fake, cx, _) = sixty_idle_sessions(cx);
        let (key, id) = replace_lowest_row(&mut fake, cx);
        let item = format!("session-item-{key}");
        let before = node_bounds(cx, &item);
        let view = test_support::bounds(cx, "session-rows");
        assert!(
            before.top() >= view.top() && before.bottom() <= view.bottom(),
            "the premise: the pending row fits before the reply: {before:?} in {view:?}"
        );

        refuse_for_yolo(&mut fake, cx, id);
        // node_bounds enabled recording before the reply. Both frame and focused_id would draw again and could
        // finish a scroll that the idle window never drew.
        cx.update(|window, _| {
            let nodes = window.driver_nodes();
            let list = node(nodes, "session-rows").unwrap().bounds;
            let row = node(nodes, &item).unwrap().bounds;
            let cancel = node(nodes, "prompt-cancel").unwrap();
            assert!(
                before.top() + (cancel.bounds.top() - row.top()) >= view.bottom(),
                "Cancel would start below the fold: {before:?}, {row:?}, {:?} in {view:?}",
                cancel.bounds
            );
            assert!(cancel.flags.focused, "Cancel took focus");
            for answer in ANSWERS {
                assert!(inside(nodes, answer, &item), "{answer} belongs to {item}");
                let bounds = node(nodes, answer).unwrap().bounds;
                assert!(
                    bounds.top() >= list.top() && bounds.bottom() <= list.bottom(),
                    "{answer} should be wholly in view at idle: {bounds:?} in {list:?}"
                );
            }
        });
    });
}

/// The main view listing s000 to s059, all idle, with s001 open and the opening's own commands read.
fn sixty_idle_sessions(
    cx: &mut TestAppContext,
) -> (FakeHelm, &mut VisualTestContext, Vec<&'static str>) {
    let rows: Vec<_> = (0..60)
        .map(|index| {
            // The fixture keeps a `&'static str` key, as every fixed key in these tests is; the test leaks a few.
            let key: &'static str = Box::leak(format!("s{index:03}").into_boxed_str());
            session(key).status(json!({"state": "idle"}))
        })
        .collect();
    let keys: Vec<&'static str> = rows.iter().map(|row| row.key).collect();
    let (mut fake, cx) = open_main(
        cx,
        vec![
            super::tests::listing(&keys, &rows),
            super::tests::preferences(&["s001"], None),
        ],
    );
    pending(&mut fake);
    (fake, cx, keys)
}

/// Leave a Replace pending on the lowest fully visible row. Return its key and command ID so the test can
/// measure the row before the helm's YOLO refusal adds the question.
fn replace_lowest_row(fake: &mut FakeHelm, cx: &mut VisualTestContext) -> (String, u64) {
    let list = test_support::bounds(cx, "session-rows");
    let lowest = frame(cx)
        .into_iter()
        .filter_map(|node| {
            let key = node
                .element_id
                .as_deref()?
                .strip_prefix("session-item-")?
                .to_owned();
            (node.bounds.top() >= list.top() && node.bounds.bottom() <= list.bottom())
                .then_some((node.bounds.bottom(), key))
        })
        .max_by(|a, b| f32::from(a.0).total_cmp(&f32::from(b.0)))
        .map(|(_, key)| key)
        .expect("the premise: some row is wholly in view");
    assert_ne!(
        lowest, "s059",
        "the premise: the list has rows below the view"
    );
    let button: &'static str = Box::leak(format!("session-menu-{lowest}").into_boxed_str());
    choose(cx, button, "session-menu-replace");
    test_support::click(cx, "prompt-confirm");
    let [(id, _, _)] = pending(fake)[..] else {
        panic!("one Replace was sent");
    };
    (lowest, id)
}

/// Tab from the open YOLO question's Cancel to its "Replace as YOLO anyway".
fn focus_the_yolo_answer(cx: &mut VisualTestContext) {
    while focused_id(cx).as_deref() != Some("prompt-confirm") {
        let before = focused_id(cx);
        test_support::keys(cx, "tab");
        assert!(
            focused_id(cx).is_some_and(|id| id.starts_with("prompt-")),
            "Tab from {before:?} stays on the question's answers until the last"
        );
    }
}

/// Whether the YOLO question's confirming answer is drawn `(wholly, at all)` inside the list's view.
fn yolo_answer_in_view(cx: &mut VisualTestContext) -> (bool, bool) {
    let list = test_support::bounds(cx, "session-rows");
    let answer = test_support::bounds(cx, "prompt-confirm");
    (
        answer.top() >= list.top() && answer.bottom() <= list.bottom(),
        answer.intersects(&list),
    )
}

/// A row can be in view while its question's answers are not, and the list's own reveal leaves such a row where it is,
/// which would make every Enter do nothing at all (R-G9KB0). Specified: with focus on "Replace as YOLO anyway"
/// under the lowest row, scrolled so that the row's top is in view and the answer is just below it, Enter sends nothing
/// and brings the answer wholly into view; the next Enter sends the Replace with consent.
#[gpui::test]
fn enter_reveals_a_yolo_answer_below_a_row_still_in_view(cx: &mut TestAppContext) {
    let (mut fake, cx, _) = sixty_idle_sessions(cx);
    let (row, id) = replace_lowest_row(&mut fake, cx);
    refuse_for_yolo(&mut fake, cx, id);
    focus_the_yolo_answer(cx);
    let list = test_support::bounds(cx, "session-rows");
    let answer = test_support::bounds(cx, "prompt-confirm");
    scroll_list(cx, answer.top() - list.bottom() - px(4.));
    // The row's menu button, on its first line.
    let button: &'static str = Box::leak(format!("session-menu-{row}").into_boxed_str());
    assert!(
        test_support::bounds(cx, button).intersects(&list),
        "the premise: the row is partly in view"
    );
    assert_eq!(
        yolo_answer_in_view(cx),
        (false, false),
        "the premise: its answer is not"
    );

    test_support::keys(cx, "enter");
    assert!(
        pending(&mut fake).is_empty(),
        "Enter on an answer out of view launches nothing"
    );
    assert_eq!(yolo_answer_in_view(cx), (true, true));
    test_support::keys(cx, "enter");
    let [(_, _, body)] = &pending(&mut fake)[..] else {
        panic!("the next Enter sent one Replace");
    };
    assert_eq!(body["confirm_yolo"], json!(true));
}

/// A changed listing makes the list forget its rows' heights, so a scroll that relies on them allows for a plain row
/// and leaves the question under it hidden, and the user needs one more Enter for no visible reason. Specified: with
/// focus on "Replace as YOLO anyway" under a row far down the list, the list scrolled to its top and another session
/// removed, Enter sends nothing and brings the answer wholly into view; the next Enter sends the Replace with consent.
#[gpui::test]
fn enter_reveals_a_yolo_answer_after_the_listing_changed(cx: &mut TestAppContext) {
    let (mut fake, cx, mut keys) = sixty_idle_sessions(cx);
    scroll_list(cx, px(1_000.));
    let (_, id) = replace_lowest_row(&mut fake, cx);
    refuse_for_yolo(&mut fake, cx, id);
    focus_the_yolo_answer(cx);
    scroll_list(cx, px(-5_000.));
    keys.retain(|key| *key != "s003");
    fake.push(change(
        listing_meta(&keys, keys.len() as u64, false),
        &[],
        &["s003"],
    ));
    test_support::settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    assert_eq!(
        yolo_answer_in_view(cx),
        (false, false),
        "the premise: the answer is out of view"
    );

    test_support::keys(cx, "enter");
    assert!(
        pending(&mut fake).is_empty(),
        "Enter on an answer out of view launches nothing"
    );
    assert_eq!(yolo_answer_in_view(cx), (true, true));
    test_support::keys(cx, "enter");
    let [(_, _, body)] = &pending(&mut fake)[..] else {
        panic!("the next Enter sent one Replace");
    };
    assert_eq!(body["confirm_yolo"], json!(true));
}

// ---- A row's YOLO question while the sidebar does not draw the row ---------------------------------------------------

/// Where a's YOLO question is drawn, after checking that exactly one is: every step of a move asserts through this, so
/// a frame that drew it twice or nowhere fails whatever the step was about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Row,
    /// Below the open session's top row.
    Header,
    /// In its recovery card.
    Card,
}

fn place(cx: &mut VisualTestContext) -> Place {
    let nodes = frame(cx);
    let questions = nodes
        .iter()
        .filter(|node| node.element_id.as_deref() == Some("prompt-confirm"))
        .count();
    assert_eq!(questions, 1, "exactly one question is drawn");
    if inside(&nodes, "prompt-confirm", "session-item-a") {
        return Place::Row;
    }
    if inside(&nodes, "prompt-confirm", "session-interrupted-card") {
        return Place::Card;
    }
    let question = test_support::bounds(cx, "prompt-confirm");
    let header = test_support::bounds(cx, "session-header");
    assert!(
        question.top() >= header.bottom() && question.left() >= header.left(),
        "a question neither on the row nor on the card is below the top row: {question:?}, {header:?}"
    );
    Place::Header
}

/// Push a filter that leaves the open a out. The helm still sends a's entry, since the query names the open session.
fn filter_a_out(fake: &mut FakeHelm, cx: &mut VisualTestContext) {
    fake.push(change(carrying(filtered(&["b"], 2, 1), "a"), &[], &[]));
    test_support::settle(cx);
    assert!(!drawn(cx, "session-row-a"), "the premise: a's row is gone");
    assert_eq!(selected(cx).as_deref(), Some("a"), "the premise: a is open");
}

/// Push the whole listing again.
fn clear_the_filter(fake: &mut FakeHelm, cx: &mut VisualTestContext) {
    fake.push(change(listing_meta(&["a", "b"], 2, false), &[], &[]));
    test_support::settle(cx);
    assert!(drawn(cx, "session-row-a"), "the premise: a's row is back");
}

/// Why this matters: the open question makes every other action of its session unavailable, so with its row gone the
/// open session's buttons were dead and nothing on screen said why or could be answered (R-1QBY8, R-FYHV7).
///
/// Specified: a is open, and its row's Replace met the YOLO refusal, so the question is on the row. It moves below the
/// open session's top row when a filter leaves the row out, when the row's group collapses, and when Hosts takes the
/// list's place, and returns to the row each time that ends. Exactly one question is drawn at every step.
/// Below the top row, all of it fits in the smallest window.
#[gpui::test]
fn a_rows_yolo_question_shows_at_the_open_session_while_its_row_is_not_drawn(
    cx: &mut TestAppContext,
) {
    let (mut fake, cx, id) = replacing_open(cx, session("a").grouped(10));
    let grouped = |collapsed| {
        let mut meta = listing_meta(&["a", "b"], 2, false);
        meta.session_groups = vec![group(10, "Review", 1, collapsed)];
        change(meta, &[], &[])
    };
    refuse_for_yolo(&mut fake, cx, id);
    assert_eq!(place(cx), Place::Row);

    filter_a_out(&mut fake, cx);
    assert_eq!(place(cx), Place::Header, "a filter leaves the row out");
    clear_the_filter(&mut fake, cx);
    assert_eq!(place(cx), Place::Row, "the filter is cleared");

    fake.push(grouped(true));
    test_support::settle(cx);
    assert!(
        !drawn(cx, "session-row-a"),
        "the premise: the collapsed group hides a"
    );
    assert_eq!(place(cx), Place::Header, "the group is collapsed");
    fake.push(grouped(false));
    test_support::settle(cx);
    assert_eq!(place(cx), Place::Row, "the group is expanded");

    let hosts = |shown: bool, cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            let list = super::window_list(window, cx).expect("the main view's list");
            list.update(cx, |list, cx| {
                if shown {
                    list.show_hosts(cx);
                } else {
                    list.hide_hosts(cx);
                }
            });
        });
        test_support::settle(cx);
    };
    hosts(true, cx);
    assert!(
        !drawn(cx, "session-row-a"),
        "the premise: Hosts stands in the list's place"
    );
    assert_eq!(place(cx), Place::Header, "Hosts is open");
    hosts(false, cx);
    assert_eq!(place(cx), Place::Row, "Hosts is closed");

    // Nothing scrolls below the top row, so the question has to fit there.
    filter_a_out(&mut fake, cx);
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    test_support::settle(cx);
    assert_eq!(place(cx), Place::Header);
    let last = test_support::bounds(cx, "prompt-confirm");
    assert!(
        last.bottom() <= crate::bootstrap::MIN_WINDOW_SIZE.height,
        "the whole question is inside the smallest window: {last:?}"
    );
}

/// Why this matters: the interrupted card takes the header's lines while it is drawn, so a moved question that only
/// knew the header would show nowhere (R-ZW3YM).
///
/// Specified: as above for a filter, with a interrupted: the question moves into the recovery card and back.
#[gpui::test]
fn a_hidden_rows_yolo_question_shows_in_the_recovery_card(cx: &mut TestAppContext) {
    let a = session("a")
        .status(json!({"state": "interrupted"}))
        .launch(json!({
            "kind": "agent",
            "selection": {"harness": "codex", "permissions": "yolo"},
            "start": ["codex", "{farhelm_args}"],
            "resume": null,
        }));
    let (mut fake, cx, id) = replacing_open(cx, a);
    refuse_for_yolo(&mut fake, cx, id);
    assert_eq!(place(cx), Place::Row);
    filter_a_out(&mut fake, cx);
    assert_eq!(place(cx), Place::Card);
    clear_the_filter(&mut fake, cx);
    assert_eq!(place(cx), Place::Row);
}

/// The question's answers in Tab's order.
const ANSWERS: [&str; 4] = [
    "prompt-cancel",
    "prompt-alternative-0",
    PERMANENT_REPLACE_ANSWER,
    "prompt-confirm",
];

/// Assert that `answer` holds focus and is drawn wholly inside `area`.
#[track_caller]
fn focused_inside(cx: &mut VisualTestContext, answer: &str, area: &'static str) {
    assert_eq!(focused_id(cx).as_deref(), Some(answer));
    let area = test_support::bounds(cx, area);
    let drawn = node_bounds(cx, answer);
    assert!(
        drawn.top() >= area.top() && drawn.bottom() <= area.bottom(),
        "{answer} is in view: {drawn:?} in {area:?}"
    );
}

/// The recovery card can't hold the whole question in a small window. A focused "Replace as YOLO anyway" that moved
/// there past the card's edge would still take Enter, unseen (R-1QBY8, R-G9KB0).
///
/// Specified, in the smallest window with a interrupted: the question's last answer has focus when a filter leaves a's
/// row out. In the recovery card it still has focus and is wholly in view, though the card is taller than its area. Tab
/// and Shift+Tab then show each answer they reach, and Home and Page Down scroll the card from an answer (R-Q56DY).
#[gpui::test]
fn a_question_too_tall_for_the_recovery_card_keeps_its_focused_answer_in_view(
    cx: &mut TestAppContext,
) {
    let a = session("a")
        .status(json!({"state": "interrupted"}))
        .launch(json!({
            "kind": "agent",
            "selection": {"harness": "codex", "permissions": "yolo"},
            "start": ["codex", "{farhelm_args}"],
            "resume": null,
        }));
    let (mut fake, cx, id) = replacing_open(cx, a);
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    refuse_for_yolo(&mut fake, cx, id);
    for _ in 1..ANSWERS.len() {
        test_support::keys(cx, "tab");
    }
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    filter_a_out(&mut fake, cx);
    assert_eq!(place(cx), Place::Card);
    let area = "session-interrupted-scroller";
    let card = test_support::bounds(cx, "session-interrupted-card");
    let last = test_support::bounds(cx, "prompt-confirm");
    assert!(
        last.bottom() - card.top() > test_support::bounds(cx, area).size.height,
        "the premise: with the card at its top, the last answer would be out of view"
    );
    focused_inside(cx, "prompt-confirm", area);
    for answer in ANSWERS.iter().rev().skip(1) {
        test_support::keys(cx, "shift-tab");
        focused_inside(cx, answer, area);
    }
    for answer in &ANSWERS[1..] {
        test_support::keys(cx, "tab");
        focused_inside(cx, answer, area);
    }
    let view = test_support::bounds(cx, area);
    test_support::keys(cx, "home");
    let card = test_support::bounds(cx, "session-interrupted-card");
    assert_eq!(card.top(), view.top(), "Home shows the card's top");
    test_support::keys(cx, "pagedown");
    let card = test_support::bounds(cx, "session-interrupted-card");
    assert!(card.top() < view.top(), "Page Down scrolls the card");
}

/// Why this matters: the question sends a Replace, which deletes the session it replaces, so moving it must not change
/// what its answers send or let one go out twice (R-W7PNN, R-JW1F1).
///
/// Specified, with a filtered out and its row's question below the top row: the one-off answer sends one Replace of a
/// with consent, the launch the question showed and the Delete guard the Replace question froze; the permanent answer
/// writes the host's setting and then sends the same; and the guarded answer sends one Replace with a guarded launch,
/// that guard, and a's folder and title, the title as a rename that arrived while the row was gone left it (R-GR8HA).
fn answer_a_moved_question(cx: &mut TestAppContext, answer: &'static str) {
    let source = ended("a").title("Notes").cwd("/work").launch(json!({
        "kind": "agent",
        "selection": {"harness": "codex", "permissions": "yolo"},
        "start": ["codex", "{farhelm_args}"],
        "resume": null,
    }));
    let shown: SessionRow = serde_json::from_value(source.entry().value).unwrap();
    let renamed = source.clone().title("Final notes");
    let (mut fake, cx, id) = replacing_open(cx, source);
    refuse_for_yolo(&mut fake, cx, id);
    filter_a_out(&mut fake, cx);
    let hidden = carrying(filtered(&["b"], 2, 1), "a");
    fake.push(change(hidden, &[renamed], &[]));
    test_support::settle(cx);
    assert_eq!(place(cx), Place::Header);
    test_support::show_next_frame(cx);
    test_support::click(cx, answer);
    test_support::settle(cx);
    if answer == PERMANENT_REPLACE_ANSWER {
        let sent = fake.commands();
        let [write] = &sent[..] else {
            panic!("only the host write is out, not {} commands", sent.len());
        };
        assert!(write.path.ends_with("/yolo-without-asking"));
        fake.reply(write.id, 200, Some(json!({})));
        test_support::settle(cx);
    }
    let sent = requests(pending(&mut fake));
    if answer == "prompt-alternative-0" {
        let [(path, body)] = &sent[..] else {
            panic!("one guarded Replace was sent, not {sent:?}");
        };
        assert_eq!(path, "/api/sessions/a/replace");
        assert_eq!(body["only_if_nothing_alive"], json!(true));
        assert_eq!(body["confirm_yolo"], json!(false));
        assert_eq!(body["with"]["launch"]["permissions"], json!("guarded"));
        assert_eq!(body["with"]["title"], json!("Final notes"));
        assert_eq!(body["with"]["cwd"], json!("/work"));
    } else {
        let mut expected = consented("a", DeleteGuard::NothingAlive);
        expected.1["expected_launch"] = serde_json::to_value(shown.info.launch).unwrap();
        assert_eq!(sent, [expected], "{answer}");
    }
    assert!(!drawn(cx, "prompt-confirm"), "{answer} closed the question");
}

/// [`answer_a_moved_question`] for the one-off answer.
#[gpui::test]
fn a_moved_yolo_questions_one_off_answer_sends_the_frozen_replace_once(cx: &mut TestAppContext) {
    answer_a_moved_question(cx, "prompt-confirm");
}

/// [`answer_a_moved_question`] for the permanent answer.
#[gpui::test]
fn a_moved_yolo_questions_permanent_answer_sends_the_frozen_replace_once(cx: &mut TestAppContext) {
    answer_a_moved_question(cx, PERMANENT_REPLACE_ANSWER);
}

/// [`answer_a_moved_question`] for the guarded answer.
#[gpui::test]
fn a_moved_yolo_questions_guarded_answer_sends_the_frozen_replace_once(cx: &mut TestAppContext) {
    answer_a_moved_question(cx, "prompt-alternative-0");
}

/// Why this matters: Cancel gives focus back to where it was, which was the menu button of a row that is no longer
/// drawn. Focus must not vanish with it (R-DK175, R-S0XCJ).
///
/// Specified: the question arrived with focus on a's menu button and then moved below the top row. Escape, and
/// likewise a click on Cancel, closes it, sends nothing and leaves focus on a's terminal.
fn leave_a_moved_question(cx: &mut TestAppContext, escape: bool) {
    let (mut fake, cx, id) = replacing_the_open_session(cx);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-a"),
        "the premise: a's menu button held focus before the question"
    );
    refuse_for_yolo(&mut fake, cx, id);
    filter_a_out(&mut fake, cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    if escape {
        test_support::keys(cx, "escape");
    } else {
        test_support::click(cx, "prompt-cancel");
    }
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt-confirm"), "the question went");
    assert!(pending(&mut fake).is_empty(), "nothing was sent");
    assert!(terminal_focused(cx), "escape: {escape}");
}

/// [`leave_a_moved_question`] with Escape.
#[gpui::test]
fn escape_on_a_moved_yolo_question_focuses_the_terminal(cx: &mut TestAppContext) {
    leave_a_moved_question(cx, true);
}

/// [`leave_a_moved_question`] with a click on Cancel.
#[gpui::test]
fn cancelling_a_moved_yolo_question_focuses_the_terminal(cx: &mut TestAppContext) {
    leave_a_moved_question(cx, false);
}

/// Why this matters: focus on Cancel went home to the terminal when the row vanished under it, and the Enter the user
/// was about to press for Cancel reached the agent instead (R-ZQ9X6).
///
/// Specified: a is open with a live terminal, and its row's question has focus on Cancel. A status change that a
/// filter reacts to takes the row out of the listing: the question is below the top row with Cancel still focused, and
/// Enter cancels it, sending no Replace and no input to the terminal's program.
#[gpui::test]
fn a_yolo_question_keeps_focus_when_its_row_goes(cx: &mut TestAppContext) {
    let mut main =
        test_support::open_main(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    pending(&mut main.helm);
    main.terminal_live();
    choose(main.cx, "session-menu-a", "session-menu-replace");
    test_support::click(main.cx, "prompt-confirm");
    let [(id, _, _)] = pending(&mut main.helm)[..] else {
        panic!("one Replace was sent");
    };
    refuse_for_yolo(&mut main.helm, main.cx, id);
    assert_eq!(focused_id(main.cx).as_deref(), Some("prompt-cancel"));
    main.program_input();

    let idle = session("a").status(json!({"state": "idle"}));
    main.helm
        .push(change(carrying(filtered(&["b"], 2, 1), "a"), &[idle], &[]));
    test_support::settle(main.cx);
    assert_eq!(place(main.cx), Place::Header);
    assert_eq!(focused_id(main.cx).as_deref(), Some("prompt-cancel"));
    test_support::keys(main.cx, "enter");
    assert!(!drawn(main.cx, "prompt-confirm"), "Enter cancelled");
    assert!(pending(&mut main.helm).is_empty(), "no Replace was sent");
    assert_eq!(main.program_input(), 0, "Enter did not reach the terminal");
}

/// Why this matters: the way back is as risky as the way out. The list draws only the rows near its view, so a question
/// that returned to a row far below it lost focus to the terminal (R-ZQ9X6). Without focus in the question, moving the
/// list under a user who is reading it would be the fault.
///
/// Specified: with s001 open among 60 sessions and its question below the top row because a filter leaves s001 out, a
/// push lists it again as the last row. With Cancel focused, that row is scrolled into view and Cancel still holds
/// focus, wholly inside the list's view. With focus on another control, the question goes back to its row, out of view,
/// and the list keeps its place, and so does focus.
///
/// In a `short` window the row and its question are taller than the list, so not all of it can be in view. The last
/// answer then is, with Cancel: a row left at its top would hide the answers the user has to choose from. Tab from
/// answer to answer keeps each one it reaches in view, rather than scrolling to the row above.
fn return_to_a_far_row(cx: &mut TestAppContext, focused: bool, short: bool) {
    let (mut fake, cx, keys) = sixty_idle_sessions(cx);
    if short {
        cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
        test_support::settle(cx);
    }
    choose(cx, "session-menu-s001", "session-menu-replace");
    test_support::click(cx, "prompt-confirm");
    let [(id, _, _)] = pending(&mut fake)[..] else {
        panic!("one Replace was sent");
    };
    refuse_for_yolo(&mut fake, cx, id);
    let others: Vec<&str> = keys.iter().copied().filter(|key| *key != "s001").collect();
    fake.push(change(
        carrying(filtered(&others, 60, 59), "s001"),
        &[],
        &[],
    ));
    test_support::settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    if !focused {
        test_support::click(cx, "session-menu-s000");
        test_support::keys(cx, "escape");
        assert_eq!(focused_id(cx).as_deref(), Some("session-menu-s000"));
    }
    assert!(
        !drawn(cx, "session-row-s001"),
        "the premise: s001's row is gone"
    );
    assert!(
        drawn(cx, "prompt-confirm"),
        "the premise: the question is in the pane"
    );
    // Revealing the answers in a short window can scroll the first row out of the rendered set.
    // Only the moved-on case starts there and needs its exact position for comparison.
    let first = (!focused).then(|| node_bounds(cx, "session-item-s000"));
    assert!(
        !drawn(cx, "session-row-s059"),
        "the premise: the list ends below the fold"
    );

    let mut order = others.clone();
    order.push("s001");
    fake.push(change(listing_meta(&order, 60, false), &[], &[]));
    test_support::settle(cx);
    if focused {
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
        assert!(drawn_inside(cx, "prompt-cancel", "session-item-s001"));
        let list = test_support::bounds(cx, "session-rows");
        let cancel = test_support::bounds(cx, "prompt-cancel");
        assert!(
            cancel.top() >= list.top() && cancel.bottom() <= list.bottom(),
            "Cancel is in the list's view: {cancel:?} in {list:?}"
        );
        let row = node_bounds(cx, "session-item-s001");
        assert_eq!(
            row.size.height > list.size.height,
            short,
            "the premise: only a short window cannot hold the row: {row:?} in {list:?}"
        );
        let last = test_support::bounds(cx, "prompt-confirm");
        assert!(
            last.top() >= list.top() && last.bottom() <= list.bottom(),
            "the last answer is in the list's view: {last:?} in {list:?}"
        );
        assert_eq!(
            last.bottom() - row.top() > list.size.height,
            short,
            "the premise: only in a short window would a row at its top hide the last answer"
        );
        for answer in &ANSWERS[1..] {
            test_support::keys(cx, "tab");
            focused_inside(cx, answer, "session-rows");
        }
    } else {
        assert!(!drawn(cx, "prompt-confirm"), "the question left the pane");
        assert_eq!(focused_id(cx).as_deref(), Some("session-menu-s000"));
        assert_eq!(
            node_bounds(cx, "session-item-s000"),
            first.unwrap(),
            "the list did not scroll"
        );
    }
}

/// A query can settle after the list has already revealed a focused answer in the pushed rows (R-6XCCZ).
/// The scroll reset on that later frame must leave Cancel visible even without another focus move (R-1QBY8).
#[gpui::test]
fn a_late_filter_reply_keeps_the_focused_answer_in_view(cx: &mut TestAppContext) {
    let (mut fake, cx, mut order) = sixty_idle_sessions(cx);
    choose(cx, "session-menu-s001", "session-menu-replace");
    test_support::click(cx, "prompt-confirm");
    let [(id, _, _)] = pending(&mut fake)[..] else {
        panic!("one Replace was sent");
    };
    refuse_for_yolo(&mut fake, cx, id);
    // Let the question move to the pane. Bringing its row back at the end of the list will reveal it once
    // before the reply, so the second reveal cannot rely on a transition from the pane.
    let others: Vec<_> = order.iter().copied().filter(|key| *key != "s001").collect();
    fake.push(change(
        carrying(filtered(&others, 60, 59), "s001"),
        &[],
        &[],
    ));
    test_support::settle(cx);
    assert!(!drawn(cx, "session-row-s001"));
    // Send the filter without clicking away from the answer.
    cx.update(|window, cx| {
        let list = super::window_list(window, cx).unwrap();
        list.update(cx, |list, cx| {
            list.choose_status(super::filters::Status::Idle, cx)
        });
    });
    test_support::settle(cx);
    let (query, _) = super::host_rail::tests::one_query(&mut fake);
    order.rotate_left(2);
    fake.push(change(listing_meta(&order, 60, false), &[], &[]));
    test_support::settle(cx);
    focused_inside(cx, "prompt-cancel", "session-rows");
    fake.reply(query.id, 204, None);
    test_support::settle(cx);
    focused_inside(cx, "prompt-cancel", "session-rows");
}

/// [`return_to_a_far_row`] with Cancel focused.
#[gpui::test]
fn a_focused_yolo_question_returning_to_a_far_row_is_scrolled_into_view(cx: &mut TestAppContext) {
    return_to_a_far_row(cx, true, false);
}

/// [`return_to_a_far_row`] with Cancel focused, in a window too short for the row and its question.
#[gpui::test]
fn a_yolo_question_too_tall_for_the_list_shows_its_answers_when_it_returns(
    cx: &mut TestAppContext,
) {
    return_to_a_far_row(cx, true, true);
}

/// Why this matters: a row with its question can be taller than the list, and the list also scrolls to a row's
/// neighbors, so that Tab can go on to them. In a small window that scrolled the focused control itself out of view, and
/// Enter then acted on something the user could not see (R-1QBY8, R-W4PPP).
///
/// Specified, in the smallest window, with the question on the second of 60 rows, whether it was asked on that row or at
/// the open session's top before another session was opened: Tab goes from the row through its menu button and every
/// answer to the next row, and Shift+Tab goes back the same way. Each control is wholly in the list's view as it takes
/// focus.
fn tab_through_a_row_too_tall_for_the_list(cx: &mut TestAppContext, asked_at_top: bool) {
    let (mut fake, cx, _) = sixty_idle_sessions(cx);
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    test_support::settle(cx);
    if asked_at_top {
        test_support::click(cx, "session-header-replace");
    } else {
        choose(cx, "session-menu-s001", "session-menu-replace");
    }
    test_support::click(cx, "prompt-confirm");
    let [(id, _, _)] = pending(&mut fake)[..] else {
        panic!("one Replace was sent");
    };
    refuse_for_yolo(&mut fake, cx, id);
    if asked_at_top {
        test_support::click(cx, "session-row-s000");
        test_support::settle(cx);
        test_support::click(cx, "session-menu-s001");
        test_support::keys(cx, "escape");
    } else {
        // Revealing Cancel puts the menu above the fold. Walk back to it from the answer
        // instead of sending a click to its offscreen coordinates.
        focused_inside(cx, "prompt-cancel", "session-rows");
        test_support::keys(cx, "shift-tab");
    }
    focused_inside(cx, "session-menu-s001", "session-rows");
    assert!(
        drawn_inside(cx, "prompt-confirm", "session-item-s001"),
        "the premise: the question is on the row"
    );
    let row = node_bounds(cx, "session-item-s001");
    let list = test_support::bounds(cx, "session-rows");
    assert!(
        row.size.height > list.size.height,
        "the premise: the row is taller than the list: {row:?} in {list:?}"
    );
    test_support::keys(cx, "shift-tab");
    let order: Vec<&str> = ["session-row-s001", "session-menu-s001"]
        .into_iter()
        .chain(ANSWERS)
        .chain(["session-row-s002"])
        .collect();
    focused_inside(cx, order[0], "session-rows");
    for control in &order[1..] {
        test_support::keys(cx, "tab");
        focused_inside(cx, control, "session-rows");
        if *control == "prompt-cancel" {
            // An order push resets the scroll while focus stays put. Even a question originally asked at
            // the top now belongs to this row, and its answers would be below the fold without a reveal.
            super::order::tests::stored_order(&mut fake, Some("title"), cx);
            focused_inside(cx, control, "session-rows");
        }
    }
    for control in order.iter().rev().skip(1) {
        test_support::keys(cx, "shift-tab");
        focused_inside(cx, control, "session-rows");
    }
}

/// [`tab_through_a_row_too_tall_for_the_list`] with the question asked on the row.
#[gpui::test]
fn tab_shows_every_control_of_a_row_whose_question_is_too_tall(cx: &mut TestAppContext) {
    tab_through_a_row_too_tall_for_the_list(cx, false);
}

/// [`tab_through_a_row_too_tall_for_the_list`] with the question asked at the open session's top.
#[gpui::test]
fn tab_shows_every_control_of_a_row_with_a_tall_question_asked_at_the_top(cx: &mut TestAppContext) {
    tab_through_a_row_too_tall_for_the_list(cx, true);
}

/// [`return_to_a_far_row`] with focus elsewhere.
#[gpui::test]
fn an_unfocused_yolo_question_returning_to_a_far_row_moves_nothing(cx: &mut TestAppContext) {
    return_to_a_far_row(cx, false, false);
}

/// Why this matters: a question may take focus as it arrives, but a move is not an arrival: a user who is in another
/// control by then must stay there (R-1AA63). And one that arrives with its row already hidden follows the ordinary
/// arrival rule (R-V6G9Y).
///
/// Specified: with a's Replace out, a filter leaves a's row out, and then the YOLO refusal arrives. The question is
/// below the top row, with Cancel focused when the user did nothing since answering Replace, and with focus still on
/// b's menu button when the user went there. In the latter case the question's return to its row leaves focus there too.
fn refuse_for_a_hidden_row(cx: &mut TestAppContext, moved_on: bool) {
    let (mut fake, cx, id) = replacing_the_open_session(cx);
    filter_a_out(&mut fake, cx);
    if moved_on {
        test_support::click(cx, "session-menu-b");
        test_support::keys(cx, "escape");
    }
    refuse_for_yolo(&mut fake, cx, id);
    assert_eq!(place(cx), Place::Header);
    let holder = if moved_on {
        "session-menu-b"
    } else {
        "prompt-cancel"
    };
    assert_eq!(focused_id(cx).as_deref(), Some(holder));
    clear_the_filter(&mut fake, cx);
    assert_eq!(place(cx), Place::Row);
    assert_eq!(focused_id(cx).as_deref(), Some(holder), "the move back");
    filter_a_out(&mut fake, cx);
    assert_eq!(place(cx), Place::Header);
    assert_eq!(focused_id(cx).as_deref(), Some(holder), "the move out");
}

/// [`refuse_for_a_hidden_row`] for a user who did nothing since.
#[gpui::test]
fn a_yolo_question_for_a_hidden_row_takes_focus_from_a_user_who_waited(cx: &mut TestAppContext) {
    refuse_for_a_hidden_row(cx, false);
}

/// [`refuse_for_a_hidden_row`] for a user in another control.
#[gpui::test]
fn a_yolo_question_for_a_hidden_row_leaves_focus_with_a_user_who_moved_on(cx: &mut TestAppContext) {
    refuse_for_a_hidden_row(cx, true);
}

/// Why this matters: the question belongs to the session it is about, so it must not follow the user to another one or
/// hold focus back there (R-CAC7H).
///
/// Specified: with a's question below a's top row and Cancel focused, opening b shows no question, and focus is on b's
/// terminal. Opening a again shows the question again, still open.
#[gpui::test]
fn opening_another_session_leaves_a_moved_yolo_question_behind(cx: &mut TestAppContext) {
    let (mut fake, cx, id) = replacing_the_open_session(cx);
    refuse_for_yolo(&mut fake, cx, id);
    filter_a_out(&mut fake, cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    test_support::click(cx, "session-row-b");
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("b"));
    assert!(!drawn(cx, "prompt-confirm"), "b shows no question of a's");
    assert!(terminal_focused(cx));
    cx.update(|_, cx| super::selection::choose("a", cx));
    test_support::settle(cx);
    assert_eq!(place(cx), Place::Header);
}

/// Why this matters: scrolling is not hiding. If a scrolled-away row gave its question up, the question would jump
/// across the window under a user who only looked further down the list (R-1QBY8).
///
/// Specified: with s001 open and its question on its row without focus, the list is scrolled until the row is no longer
/// drawn: no question shows below the top row, and scrolling back shows it on the row.
#[gpui::test]
fn a_row_that_is_only_scrolled_away_keeps_its_yolo_question(cx: &mut TestAppContext) {
    let (mut fake, cx, _) = sixty_idle_sessions(cx);
    choose(cx, "session-menu-s001", "session-menu-replace");
    test_support::click(cx, "prompt-confirm");
    let [(id, _, _)] = pending(&mut fake)[..] else {
        panic!("one Replace was sent");
    };
    // The list goes on drawing a row that holds focus, so focus goes elsewhere before the question arrives.
    test_support::click(cx, "session-menu-s000");
    test_support::keys(cx, "escape");
    refuse_for_yolo(&mut fake, cx, id);
    assert!(drawn_inside(cx, "prompt-confirm", "session-item-s001"));
    scroll_list(cx, px(5_000.));
    assert!(
        !drawn(cx, "session-row-s001"),
        "the premise: the row is scrolled away"
    );
    assert!(!drawn(cx, "prompt-confirm"), "the question stayed with it");
    scroll_list(cx, px(-5_000.));
    assert!(drawn_inside(cx, "prompt-confirm", "session-item-s001"));
}

// ---- Cancelling a row's YOLO question from the open chat ------------------------------------------------------------

use crate::direct_agent::view::{
    COMPOSER_ID, DirectAgentView, REPLACE_CANCEL_ID as CANCEL, REPLACE_STATUS_ID as STATUS,
};
use farhelm_proto::direct_agent::DirectAgentOutput;

const CHIP: &str = "direct-agent-chip-0";

/// Start with b's attachment already on the host. Mount b only after saving the draft so
/// its chip is a real keyboard stop between the editor and the new Cancel button.
fn chat_awaiting_yolo(
    cx: &mut TestAppContext,
) -> (FakeHelm, gpui::Entity<MainView>, &mut VisualTestContext) {
    let (mut fake, main, cx) = open_chats(cx, None);
    let reach = std::rc::Rc::new(std::cell::Cell::new(crate::focus::TabReach::EveryControl));
    test_support::follow(cx, &reach);
    cx.update(|_, cx| {
        crate::drafts::keep_prompt(
            "b",
            crate::drafts::PromptDraft {
                attachments: vec![(
                    crate::host_text::HostText::from_host("a.txt"),
                    "/srv/a.txt".into(),
                )],
                ..Default::default()
            },
            cx,
        );
    });
    test_support::click(cx, "session-row-b");
    type_in_chat(&main, cx, "b", "x", "x");
    choose(cx, "session-menu-b", "session-menu-replace");
    assert!(texts(cx).iter().any(|line| line.contains("unsent draft")));
    test_support::click(cx, "prompt-confirm");
    let [(id, path, _)] = &pending(&mut fake)[..] else {
        panic!("one Replace expected");
    };
    assert_eq!(path, "/api/sessions/b/replace");
    assert!(!drawn(cx, CANCEL));
    refuse_for_yolo(&mut fake, cx, *id);
    assert!(drawn_inside(cx, "prompt-confirm", "session-item-b"));
    assert_eq!(
        label_of(cx, STATUS).as_deref(),
        Some("Replace is waiting for YOLO confirmation. The prompt box is read-only.")
    );
    assert_eq!(label_of(cx, CANCEL).as_deref(), Some("Cancel"));
    assert!(!chat_control(cx, CANCEL).disabled);
    assert!(chat_control(cx, CHIP).disabled);
    (fake, main, cx)
}

/// Read the state exposed to assistive technology. The fixture turns on GPUI's
/// driver before the YOLO reply. Read the last frame so a test-triggered redraw
/// can't hide a missed notification when the host write starts or finishes.
fn chat_control(cx: &mut VisualTestContext, id: &str) -> gpui::DriverNode {
    cx.update(|window, _| {
        window
            .driver_nodes()
            .iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .cloned()
            .unwrap_or_else(|| panic!("expected {id} in the chat"))
    })
}

/// Start on the editor to make sure the busy chip stays reachable and Cancel is
/// immediately before it, even while the permanent answer is saving.
fn focus_chat_cancel(cx: &mut VisualTestContext) {
    let editor = node_bounds(cx, COMPOSER_ID).center();
    cx.simulate_click(editor, Modifiers::none());
    test_support::settle(cx);
    assert!(test_support::focus_in(cx, COMPOSER_ID));
    for id in [CHIP, CANCEL] {
        test_support::keys(cx, "shift-tab");
        assert_eq!(focused_id(cx).as_deref(), Some(id));
    }
}

/// The session row and the chat must agree on cancellation. No refusal replaces the
/// question and the next letter goes into the same draft, with the attachment intact.
fn assert_chat_cancelled(
    fake: &mut FakeHelm,
    main: &gpui::Entity<MainView>,
    cx: &mut VisualTestContext,
) {
    assert!(!drawn(cx, "prompt-confirm"));
    assert!(!drawn(cx, CANCEL));
    assert_eq!(label_of(cx, STATUS), None);
    assert_eq!(label_of(cx, "session-outcome-b"), None);
    assert!(answer_requests(fake).is_empty());
    assert!(!chat_control(cx, CHIP).disabled);
    type_in_chat(main, cx, "b", "right y", "xy");
}

/// A second click can land on a button that has only just appeared. Ignore it, then
/// allow either a fresh click or a keyboard activation to cancel and resume typing.
#[gpui::test]
fn replace_yolo_cancel_from_chat(mouse: &mut TestAppContext, keyboard: &mut TestAppContext) {
    for (app, by_mouse) in [(mouse, true), (keyboard, false)] {
        let (mut fake, main, cx) = chat_awaiting_yolo(app);
        let at = node_bounds(cx, CANCEL).center();
        test_support::click_again(cx, at);
        assert!(drawn(cx, "prompt-confirm"));
        focus_chat_cancel(cx);
        test_support::keys(cx, "tab");
        assert_eq!(focused_id(cx).as_deref(), Some(CHIP));
        test_support::keys(cx, "tab");
        type_in_chat(&main, cx, "b", "z enter", "x");
        if by_mouse {
            test_support::click(cx, CANCEL);
        } else {
            focus_chat_cancel(cx);
            test_support::keys(cx, "enter");
        }
        assert_chat_cancelled(&mut fake, &main, cx);
    }
}

/// The chat's second Cancel is outside the row question. Escape there
/// must cancel Replace and return to typing in the same draft.
#[gpui::test]
fn replace_yolo_escape_from_chat_cancel(cx: &mut TestAppContext) {
    let (mut fake, main, cx) = chat_awaiting_yolo(cx);
    focus_chat_cancel(cx);
    test_support::keys(cx, "escape");
    assert_chat_cancelled(&mut fake, &main, cx);
}

/// Cancelling on the original row must release the mounted editor. Switching away
/// and back would let an editor that only checks on mount pass.
#[gpui::test]
fn replace_yolo_row_cancel_restores_chat(cx: &mut TestAppContext) {
    let (mut fake, main, cx) = chat_awaiting_yolo(cx);
    test_support::click(cx, "prompt-cancel");
    assert_eq!(test_support::last_label(cx, STATUS), None);
    let editor = node_bounds(cx, COMPOSER_ID).center();
    cx.simulate_click(editor, Modifiers::none());
    test_support::settle(cx);
    assert_chat_cancelled(&mut fake, &main, cx);
}

/// The currently mounted chat lets the test place an agent event exactly while
/// the user is deciding what to do about Replace.
fn waiting_chat(
    main: &gpui::Entity<MainView>,
    cx: &mut VisualTestContext,
) -> gpui::Entity<DirectAgentView> {
    cx.update(|_, cx| {
        let (key, set) = main.read(cx).session_pane().read(cx).voice_set(cx).unwrap();
        assert_eq!(key, "b");
        set.read(cx).main().direct_agent().unwrap().clone()
    })
}

/// An engaged agent question takes the editor's place. The next stop after its
/// Submit is Replace's Cancel, and cancelling Replace must leave that question open
/// and ready for input instead of focusing an editor the user can't see.
#[gpui::test]
fn replace_yolo_cancel_after_form(cx: &mut TestAppContext) {
    use crate::direct_agent::question::tests::coffee;
    use crate::direct_agent::view::question_dock::{DOCK_ACT_ID, DOCK_BODY_ID};

    let (mut fake, main, cx) = chat_awaiting_yolo(cx);
    let chat = waiting_chat(&main, cx);
    cx.update(|_, cx| {
        chat.update(cx, |chat, cx| {
            chat.deliver_now(DirectAgentOutput::QuestionRequested(coffee("drink")), cx);
        })
    });
    test_support::settle(cx);
    test_support::click(cx, "direct-agent-question-answer");
    assert_eq!(focused_id(cx).as_deref(), Some(DOCK_BODY_ID));
    assert!(
        frame(cx)
            .iter()
            .all(|node| node.element_id.as_deref() != Some(COMPOSER_ID))
    );
    let submit = format!("{DOCK_ACT_ID}-submit-");
    for _ in 0..8 {
        if focused_id(cx).is_some_and(|id| id.starts_with(&submit)) {
            break;
        }
        test_support::keys(cx, "tab");
    }
    assert!(focused_id(cx).is_some_and(|id| id.starts_with(&submit)));
    test_support::keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some(CANCEL));
    test_support::click(cx, CANCEL);
    assert_eq!(focused_id(cx).as_deref(), Some(DOCK_BODY_ID));
    assert!(!drawn(cx, "prompt-confirm"));
    assert_eq!(label_of(cx, "session-outcome-b"), None);
    assert!(answer_requests(&mut fake).is_empty());
    test_support::click(cx, "direct-agent-question-minimize");
    type_in_chat(&main, cx, "b", "right y", "xy");
}

/// Cancel shares the question's busy state. Failure re-enables it. Success removes
/// it while focused, so focus must return to the still read-only editor until the
/// second Replace itself settles. While busy, Escape dismisses the button's
/// keyboard help without answering the question or moving focus.
#[gpui::test]
fn replace_yolo_busy_cancel(cx: &mut TestAppContext) {
    let (mut fake, main, cx) = chat_awaiting_yolo(cx);
    for status in [500, 200] {
        test_support::click(cx, PERMANENT_REPLACE_ANSWER);
        test_support::settle(cx);
        let [write] = &fake.commands()[..] else {
            panic!("only the host write is out");
        };
        assert_eq!(write.path, "/api/hosts/2/yolo-without-asking");
        assert!(chat_control(cx, CANCEL).disabled);
        test_support::click(cx, CANCEL);
        assert!(drawn(cx, "prompt-confirm"));
        focus_chat_cancel(cx);
        test_support::keys(cx, "enter");
        test_support::advance(cx, layers::HOVER_DELAY);
        assert_eq!(
            cx.update(|window, cx| layers::shown_tooltip(window, cx))
                .map(|shown| shown.text.to_string()),
            Some("Cancel Replace and unlock the prompt box".into())
        );
        test_support::keys(cx, "escape");
        test_support::advance(cx, layers::HOVER_DELAY);
        assert!(cx.update(|window, cx| layers::shown_tooltip(window, cx).is_none()));
        assert!(chat_control(cx, CANCEL).disabled);
        assert_eq!(focused_id(cx).as_deref(), Some(CANCEL));
        assert!(answer_requests(&mut fake).is_empty());
        if status == 500 {
            fake.reply(write.id, status, Some(json!("could not save")));
            test_support::settle(cx);
            assert!(!chat_control(cx, CANCEL).disabled);
            assert_eq!(focused_id(cx).as_deref(), Some(CANCEL));
        } else {
            fake.reply(write.id, status, Some(json!({})));
            test_support::settle(cx);
            assert_eq!(answer_requests(&mut fake), ["/api/sessions/b/replace"]);
            assert!(!drawn(cx, CANCEL));
            assert!(
                label_of(cx, STATUS)
                    .unwrap()
                    .starts_with("Replacing this session.")
            );
            type_in_chat(&main, cx, "b", "z", "x");
        }
    }
}

/// The agent can exit or its host can disconnect while Replace waits. The focused
/// shortcut goes away in either case, even though the original question stays open.
#[gpui::test]
fn replace_yolo_cancel_loses_its_chat(closed: &mut TestAppContext, offline: &mut TestAppContext) {
    use crate::direct_agent::view::TRANSCRIPT_STOP_ID;
    use crate::session_pane::unavailable::CARD_ID;

    let (_fake, main, cx) = chat_awaiting_yolo(closed);
    let chat = waiting_chat(&main, cx);
    focus_chat_cancel(cx);
    cx.update(|_, cx| {
        chat.update(cx, |chat, cx| {
            chat.deliver_now(
                DirectAgentOutput::Exited {
                    code: Some(0),
                    signal: None,
                },
                cx,
            );
        })
    });
    test_support::settle(cx);
    assert!(!drawn(cx, CANCEL));
    assert!(drawn(cx, "prompt-confirm"));
    assert_eq!(focused_id(cx).as_deref(), Some(TRANSCRIPT_STOP_ID));

    let (mut fake, _main, cx) = chat_awaiting_yolo(offline);
    focus_chat_cancel(cx);
    let row = session("b").agent_kind("antigravity-acp").stale();
    let mut launch = row.entry().value["launch"].take();
    launch["selection"]["harness"] = json!("antigravity-acp");
    push(
        &mut fake,
        &["a", "b", "c", "d", "e", "f"],
        &[(row.launch(launch), 0)],
        cx,
    );
    assert!(!drawn(cx, CANCEL));
    assert!(drawn(cx, "prompt-confirm"));
    // As in unavailable_tests::settled_focus, the coordinator can rest on the
    // root for a frame between losing the old handle and reaching the card.
    for _ in 0..3 {
        test_support::redraw(cx);
    }
    assert_eq!(focused_id(cx).as_deref(), Some(CARD_ID));
}

/// A replacement can leave both the title and the work warning unchanged.
/// Close the old question and bind the next Stop to the newly displayed agent.
#[gpui::test]
fn a_stop_question_ends_with_its_agent(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 1)], false));
    pending(&mut fake);
    choose(cx, "session-menu-a", "session-menu-stop");
    assert!(any_layer(cx));
    test_support::show_next_frame(cx);
    push(
        &mut fake,
        &["a"],
        &[(session("a").agent_instance("second"), 1)],
        cx,
    );
    assert!(!any_layer(cx));
    assert!(pending(&mut fake).is_empty());
    choose(cx, "session-menu-a", "session-menu-stop");
    test_support::show_next_frame(cx);
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    let (path, mut body) = stop("a", false, false, false);
    body["expected_agent_instance"] = json!("second");
    assert_eq!(answered(&mut fake), [(path, body)]);
}
