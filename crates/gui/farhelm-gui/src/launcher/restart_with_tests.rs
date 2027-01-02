//! Tests of Restart with in the real main view over the helm client's fake: when it is offered and why not, what its
//! main action says and sends, how its reply settles, alike with plain Restart's, and what each answer to the YOLO
//! question sends; that a press never stops the agent for a launch not yet on screen; how it shows and compares a
//! stored launch (escaped stored values, older or omitted permissions, the changed markers); a directly integrated
//! agent's Restart with, which has no resume command to go by; and how clicks and keys settle a typed model.
//!
//! The fleet is the entry tests' (`entry_tests::window_with`): session `a` runs on host9, launched as the helm
//! fixture's Codex launch (gpt-5, high effort, YOLO, and workspace trust on, which no restart may send back) with its
//! conversation captured, so Restart with is offered. `a_stores` replaces a's stored launch where a test needs another,
//! and `a_runs_a_direct_agent` makes `a` an Antigravity (Farhelm) session with a chosen Restart offer.

use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_proto::launcher::TemplateFields;
use farhelm_proto::ui_channel::{
    Availability, Collection, CollectionChanges, CollectionState, HelmMarker, KeyedEntry,
    SessionRow,
};
use farhelm_proto::{
    LaunchEffort, LaunchEffortValue, LaunchHarness, LaunchPermission, SessionInfo,
};
use gpui::{Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext, point, px};
use serde_json::{Value, json};

use super::draft::{LaunchDraft, Mode};
use super::entry::{open_restart_with, restart_with_unavailable};
use super::entry_tests::{window_on, window_with};
use super::folder_default_tests::edit_draft;
use super::replace_with_tests::{
    reinstall_the_sources_host, tab_to_chip, window_with_marked_template,
};
use super::view_tests::{
    answer_catalog, click_in_body, draft, empty_custom_catalog, fixture_hosts, has_node,
    launch_help, name_of, shown_refusal,
};
use super::yolo_tests::refuse_for_yolo;
use crate::hosts::identity::LOCAL_NAME;
use crate::layers;
use crate::local_state;
use crate::operations::{OpKey, Operations, Work};
use crate::session_list::outcome;
use crate::session_list::tests::{change, listing_meta, session};
use crate::test_support::{self, any_open, focus_in, focused_id, keys, settle};

/// Open Restart with of `key`, as the header's menu handler would, and settle.
fn restart_with(cx: &mut VisualTestContext, key: &str) -> bool {
    let opened = cx.update(|window, cx| open_restart_with(key, window, cx));
    settle(cx);
    opened
}

/// The restarts (`POST /api/sessions/{id}/restart`) the window sent since the last call. Every other command is
/// answered at once except a standalone Stop, which would bypass the restart's own consent check and fails the
/// test. The catalog read fails, since an unread catalog refuses no stored choice.
fn restarts(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> Vec<FakeCommand> {
    cx.run_until_parked();
    let mut sent = Vec::new();
    for command in helm.commands() {
        assert!(
            !command.path.ends_with("/stop"),
            "unexpected standalone Stop"
        );
        if command.path.ends_with("/restart") {
            sent.push(command);
        } else if command.path.ends_with("launch-catalog") {
            helm.reply(
                command.id,
                503,
                Some(json!("catalog unavailable in this test")),
            );
        } else {
            helm.reply(command.id, 200, None);
        }
    }
    settle(cx);
    sent
}

/// Change the open Restart with's effort to Medium, an edit, so its main action is not inactive.
fn edit_effort(cx: &mut VisualTestContext) {
    edit_draft(cx, |draft| draft.choose_effort(Some(LaunchEffort::Medium)));
}

const RESTART_HELP: &str = "Relaunch this session with these settings\n\n\
                            Restart can stop background jobs the agent started, even if the agent is idle or has exited. \
                            It leaves separate terminal tabs running.";

pub(super) const WORKING_RESTART_HELP: &str = "Stop the working agent, then relaunch this session with these settings\n\n\
     Restart can stop background jobs the agent started, even if the agent is idle or has exited. \
     It leaves separate terminal tabs running.";

/// A working session whose Restart with draft is ready to send. Move off the action after checking its ordinary
/// help so the test hovers afresh once the readiness changes. Answer background requests before the test starts
/// holding an operation, since the fake helm replies in order.
fn ready_to_restart(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(restart_with(cx, "a"));
    edit_effort(cx);
    assert!(restarts(&mut helm, cx).is_empty());
    assert_eq!(
        launch_help(cx).as_deref(),
        Some(WORKING_RESTART_HELP),
        "the premise: the edited launch is ready"
    );
    cx.simulate_mouse_move(point(px(0.), px(0.)), None, Modifiers::none());
    assert!(restarts(&mut helm, cx).is_empty(), "hover sends no restart");
    (helm, cx)
}

/// Check the reason while `path` is unanswered. The window may keep reading in the background, and the fake
/// cannot answer a read queued behind the held operation. Observe the commands and leave their replies pending.
fn hover_while_held(helm: &mut FakeHelm, cx: &mut VisualTestContext, path: &str, reason: &str) {
    let mut sent = helm.commands();
    assert!(
        sent.iter().any(|command| command.path == path),
        "the premise: {path} is out, saw {sent:?}"
    );
    assert_eq!(launch_help(cx).as_deref(), Some(reason));
    sent.extend(helm.commands());
    assert!(
        !sent
            .iter()
            .any(|command| command.path.ends_with("/restart")),
        "hover sends no restart: {sent:?}"
    );
}

/// A draft based on old launch settings needs to be reopened. Hovering after the helm pushes different source
/// settings tells the user to close and reopen Restart with before they press Restart.
#[gpui::test]
fn restart_with_hover_explains_a_changed_stored_launch(cx: &mut TestAppContext) {
    let (mut helm, cx) = ready_to_restart(cx);
    // Keep the source working and on its original install so the stored effort is the only launch change.
    let a = session("a").host(9).tabs(1);
    let mut changes = change(listing_meta(&["a", "b", "c", "d"], 5, false), &[a], &[]);
    let row = &mut changes.upsert[0].value;
    row["host_identity"] = json!("identity9");
    assert_eq!(row["launch"]["selection"]["effort"], json!("high"));
    row["launch"]["selection"]["effort"] = json!("low");
    helm.push(changes);
    settle(cx);
    assert_eq!(
        launch_help(cx).as_deref(),
        Some("This session's settings changed. Close this dialog and open Restart with… again.")
    );
    assert!(restarts(&mut helm, cx).is_empty(), "hover sends no restart");
}

/// Restart with shares the source session's operation key. While a Stop of that session is unanswered, hover help
/// tells the user to wait and sends no competing request.
#[gpui::test]
fn restart_with_hover_explains_its_sources_other_operation(cx: &mut TestAppContext) {
    let (mut helm, cx) = ready_to_restart(cx);
    cx.update(|_, cx| {
        crate::session_list::stop::send(
            &crate::session_list::stop::Frozen {
                key: "a".to_owned(),
                host: 9,
                guard: farhelm_proto::SessionStopRequest {
                    expected_agent_instance: None,
                    refuse_if_tabs_open: false,
                    refuse_if_agent_running: false,
                    refuse_if_working: false,
                    failed_run: None,
                },
            },
            cx,
        )
        .expect("the Stop was sent");
    });
    settle(cx);
    hover_while_held(
        &mut helm,
        cx,
        "/api/sessions/a/stop",
        "Wait for the current action on this session to finish",
    );
}

/// Host-registry changes exclude Restart with as well as New. Hover help tells the user to wait for an unanswered
/// removal even when it targets a different host, since the window excludes launches during a registry change.
#[gpui::test]
fn restart_with_hover_explains_a_host_registry_change(cx: &mut TestAppContext) {
    let (mut helm, cx) = ready_to_restart(cx);
    let path = super::launch_tests::start_host_change(cx, super::launch_tests::HostChange::Remove);
    hover_while_held(&mut helm, cx, path, "Wait for the host change to finish");
}

/// Press the main action and return the one restart it sent, checking that it sent exactly one and hid.
fn pressed(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> FakeCommand {
    assert!(
        restarts(helm, cx).is_empty(),
        "the premise: nothing sent yet"
    );
    test_support::click(cx, "launcher-launch");
    let sent = restarts(helm, cx);
    let [restart] = &sent[..] else {
        panic!(
            "one press sent one restart, not {} (the launcher says {:?})",
            sent.len(),
            name_of(cx, "launcher-refusal")
        );
    };
    assert!(!any_open(cx), "the launcher hid while its restart is out");
    restart.clone()
}

/// The replacement's editable Name is unrelated to the session being replaced. Both forms use
/// the same live source and, if it disappears, the title at open even after an intervening rename.
/// Even a refusal that says "reply lost" lacks the helm's signal for an unconfirmed Restart.
#[gpui::test]
fn waiting_forms_follow_the_source_title_until_it_disappears(cx: &mut TestAppContext) {
    for restart in [false, true] {
        let mut app = cx.new_app();
        let (mut helm, cx) = window_with(&mut app, Some("a"));
        let rename = |helm: &mut FakeHelm, cx: &mut VisualTestContext, title: &str| {
            let row = session("a").host(9).title(title).tabs(1);
            let mut push = change(listing_meta(&["a", "b", "c", "d"], 5, false), &[row], &[]);
            push.upsert[0].value["host_identity"] = json!("identity9");
            helm.push(push);
            settle(cx);
        };
        let verb = if restart { "Restart" } else { "Replace" };
        let check = |cx: &mut VisualTestContext, title: &str| {
            assert_eq!(
                name_of(cx, "launcher"),
                Some(format!("{verb} session · {title}"))
            );
            let summary = name_of(cx, "launcher-mode-summary").expect("mode explanation");
            assert!(
                summary.starts_with(&format!("{verb} “{title}” — ")),
                "{summary}"
            );
            assert!(paints_isolated_in(cx, "launcher-mode-summary", title));
        };
        rename(&mut helm, cx, "draft\u{202e}\u{200b}");
        if restart {
            assert!(restart_with(cx, "a"));
            edit_effort(cx);
        } else {
            assert!(cx.update(|window, cx| super::entry::open_replace_with("a", window, cx)));
            settle(cx);
            edit_draft(cx, |draft| draft.edit_name("replacement".into()));
        }
        check(cx, "draft<U+202E><U+200B>");
        rename(&mut helm, cx, "renamed");
        check(cx, "renamed");
        let request = if restart {
            pressed(&mut helm, cx)
        } else {
            super::replace_with_tests::pressed(&mut helm, cx)
        };
        keys(cx, "x");
        helm.reply(request.id, 502, Some(json!("reply lost")));
        settle(cx);
        assert!(!any_open(cx));
        let sequence = cx.update(|_, cx| crate::notices::posted_with_sequence(cx)[0].0);
        let notice = |cx: &mut VisualTestContext, title: &str| {
            let prefix = if restart {
                "There was a problem restarting"
            } else {
                "Couldn't replace"
            };
            let id = format!("notice-words-{sequence}");
            assert_eq!(
                test_support::announced(cx, &id),
                Some((
                    format!("{prefix} “{title}”."),
                    gpui::accesskit::Live::Polite
                ))
            );
            assert!(paints_isolated_in(cx, &id, title));
        };
        notice(cx, "renamed");
        let id = format!("notice-words-{sequence}");
        let node = test_support::accessible_node(cx, &id).expect("the live sentence");
        rename(&mut helm, cx, "later");
        notice(cx, "later");
        assert_eq!(test_support::accessible_node(cx, &id), Some(node));
        helm.push(change(
            listing_meta(&["b", "c", "d"], 4, false),
            &[],
            &["a"],
        ));
        settle(cx);
        notice(cx, "draft<U+202E><U+200B>");
        test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
        check(cx, "draft<U+202E><U+200B>");
    }
}

/// An untitled source has no name to distinguish it from the session now open. Keep its
/// escaped folder and host in both explanations even when its row disappears (R-9JKB8).
#[gpui::test]
fn an_untitled_source_keeps_its_folder_and_host(cx: &mut TestAppContext) {
    for restart in [false, true] {
        let mut app = cx.new_app();
        let (mut helm, cx) = window_with(&mut app, Some("a"));
        // The sentence exceeds the wrapping cutoff but the escaped folder and host fit.
        let row = session("a")
            .host(9)
            .title("")
            .cwd("/work/projects/shared/checkout/\u{202e}src");
        let mut push = change(listing_meta(&["a", "b", "c", "d"], 5, false), &[row], &[]);
        push.upsert[0].value["host_identity"] = json!("identity9");
        helm.push(push);
        settle(cx);
        let source = "untitled session in /work/projects/shared/checkout/<U+202E>src on host9";
        let (verb, words) = if restart {
            assert!(restart_with(cx, "a"));
            (
                "Restart",
                format!("Resume the {source} with different settings"),
            )
        } else {
            assert!(cx.update(|window, cx| super::entry::open_replace_with("a", window, cx)));
            settle(cx);
            edit_draft(cx, |draft| draft.edit_name("replacement".into()));
            (
                "Replace",
                format!("Start a new session, then delete the {source}"),
            )
        };
        let check = |cx: &mut VisualTestContext| {
            assert_eq!(
                name_of(cx, "launcher"),
                Some(format!("{verb} session · {source}"))
            );
            assert_eq!(name_of(cx, "launcher-mode-summary"), Some(words.clone()));
            assert!(paints_isolated_in(
                cx,
                "launcher-mode-summary",
                "/work/projects/shared/checkout/<U+202E>src"
            ));
            assert!(paints_isolated_in(cx, "launcher-mode-summary", "host9"));
        };
        check(cx);
        helm.push(change(
            listing_meta(&["b", "c", "d"], 4, false),
            &[],
            &["a"],
        ));
        settle(cx);
        check(cx);
    }
}

/// An unlisted host has no live display name. Keep the folder in both places without
/// suggesting that the current machine or a different host owns the original.
#[gpui::test]
fn an_untitled_source_omits_an_unlisted_host(cx: &mut TestAppContext) {
    use super::view_tests::{codex, fixture_hosts, launcher_with_hosts};
    let mut source = super::draft_tests::session(codex(None, None, None));
    source.title.clear();
    source.cwd = "/work".into();
    let draft = LaunchDraft::replace_with("missing", &source, Some(1));
    let (_helm, cx) = launcher_with_hosts(cx, draft, fixture_hosts(&[8]));
    settle(cx);
    assert_eq!(
        name_of(cx, "launcher").as_deref(),
        Some("Replace session · untitled session in /work")
    );
    assert_eq!(
        name_of(cx, "launcher-mode-summary").as_deref(),
        Some("Start a new session, then delete the untitled session in /work")
    );
}

/// When the session reports no folder, name the host without leaving a dangling "in"
/// in the warning or the title a screen reader announces.
#[gpui::test]
fn an_untitled_source_without_a_folder_still_names_the_host(cx: &mut TestAppContext) {
    use super::view_tests::{codex, launcher_on};
    let mut source = super::draft_tests::session(codex(None, None, None));
    source.title.clear();
    source.cwd.clear();
    let draft = LaunchDraft::replace_with("missing", &source, Some(1));
    let (_helm, cx) = launcher_on(cx, draft);
    settle(cx);
    assert_eq!(
        name_of(cx, "launcher").as_deref(),
        Some("Replace session · untitled session on host1")
    );
    assert_eq!(
        name_of(cx, "launcher-mode-summary").as_deref(),
        Some("Start a new session, then delete the untitled session on host1")
    );
}

/// A long folder can take the whole header. Cut only the source line and keep both
/// accessible names whole so the user can still tell which session will be deleted.
#[test]
fn a_long_folder_leaves_the_replacement_explanation_visible() {
    use super::view_tests::{
        codex, launcher_on, painted_under, paints_words_whole, with_real_text_system,
    };

    with_real_text_system(|cx| {
        let mut source = super::draft_tests::session(codex(None, None, None));
        source.title.clear();
        source.cwd = "/work".repeat(80);
        let draft = LaunchDraft::replace_with("missing", &source, Some(1));
        let (_helm, cx) = launcher_on(cx, draft);
        cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
        settle(cx);
        let name = format!("untitled session in {} on host1", source.cwd);
        let id = "launcher-mode-summary";
        assert_eq!(
            name_of(cx, "launcher"),
            Some(format!("Replace session · {name}"))
        );
        assert_eq!(
            name_of(cx, id),
            Some(format!("Start a new session, then delete the {name}"))
        );
        let lines = painted_under(cx, id);
        assert!(
            lines
                .iter()
                .any(|line| line.contains("/work") && line.contains('…')),
            "{lines:?}"
        );
        assert!(
            paints_words_whole(cx, id, "Start a new session, then delete the old one"),
            "{lines:?}"
        );
    });
}

/// Make the helm list `a` idle, as a push while the launcher stays open.
fn a_idles(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    a_becomes(helm, cx, "idle");
}

/// Make the helm list `a` in the status `state`, as a push.
fn a_becomes(helm: &mut FakeHelm, cx: &mut VisualTestContext, state: &str) {
    let changed = session("a").host(9).status(json!({"state": state}));
    helm.push(change(
        listing_meta(&["a", "b", "c", "d"], 5, false),
        &[changed],
        &[],
    ));
    settle(cx);
}

/// The helm's fixture session with `edit` applied to its JSON, as a row.
fn row(edit: impl FnOnce(&mut Value)) -> SessionRow {
    let mut value = crate::test_support::session_entry("a").value;
    edit(&mut value);
    serde_json::from_value(value).expect("the fixture still reads as a row")
}

/// Restart with can only continue a conversation. If the user can't supply the missing field,
/// either way of starting over needs to make the loss of the current session clear.
const REPLACE_HELP: &str = "If you don't have one, close Restart with… and choose Replace or Replace with… \
    to start a new conversation in the same folder. Both delete the current session.";

/// Ask for the selector this agent accepts. Suggesting an ID to someone who needs a file
/// sends them looking for a value the agent can't use.
#[gpui::test]
fn required_conversation_help_names_the_agents_field_and_explains_replace(cx: &mut TestAppContext) {
    use super::draft_tests::{agent_launch, selection, session};

    for (harness, field) in [
        (LaunchHarness::Pi, "session file"),
        (LaunchHarness::Omp, "session file"),
        (LaunchHarness::Goose, "session ID"),
        (LaunchHarness::OpenCode, "session ID"),
        (LaunchHarness::Claude, "conversation ID"),
        (LaunchHarness::Codex, "conversation ID"),
    ] {
        let mut app = cx.new_app();
        let mut source = session(agent_launch(selection(harness), true));
        source.restart_offer = farhelm_proto::RestartOffer::default();
        let restart = LaunchDraft::restart_with("missing", &source, Some(1)).unwrap();
        let (_helm, cx) = super::view_tests::launcher_on(&mut app, restart);
        assert!(draft(cx).requires_conversation(), "{harness:?}");
        let help = format!(
            "Farhelm doesn't have a saved conversation to resume. Enter the {field} to restart this session."
        );
        assert_eq!(name_of(cx, &help).as_ref(), Some(&help), "{harness:?}");
        assert_eq!(name_of(cx, REPLACE_HELP).as_deref(), Some(REPLACE_HELP));
    }
}

/// A relaunch can change why tracking was skipped without changing settings or the Restart offer. Refresh the
/// required field's spoken help from the pushed row, including a listing that omits the cause.
/// Neither the typing in progress nor the launch used to guard submission may follow those pushes.
#[gpui::test]
fn required_conversation_help_follows_the_current_launch(cx: &mut TestAppContext) {
    use farhelm_proto::{AgentKind, ReadinessWording, TrackingSkip};

    let (mut helm, cx) = window_with(cx, Some("a"));
    let source = session("a")
        .host(9)
        .tabs(1)
        .agent_kind("pi")
        .restart_offer("not_captured")
        .launch(json!({
            "kind": "agent", "selection": {"harness": "pi", "permissions": "yolo"},
            "start": ["pi", "{farhelm_args}"],
            "resume": ["pi", "--session", "{conversation}", "{farhelm_args}"]
        }));
    let mut listing = change(
        listing_meta(&["a", "b", "c", "d"], 5, false),
        &[source],
        &[],
    );
    listing.upsert[0].value["host_identity"] = json!("identity9");
    let push = |helm: &mut FakeHelm,
                cx: &mut VisualTestContext,
                listing: &CollectionChanges,
                skip: Option<TrackingSkip>| {
        let mut changes = listing.clone();
        if let Some(skip) = skip {
            changes.upsert[0].value["tracking_skip"] = json!(skip);
        }
        helm.push(changes);
        settle(cx);
    };
    let help = |skip: TrackingSkip| {
        let reason = skip
            .restart_blocker(AgentKind::Pi, ReadinessWording::ToTheUser)
            .unwrap();
        format!("{reason}. Enter the session file to restart this session.")
    };
    let host = help(TrackingSkip::HostPolicy);
    let reporter = help(TrackingSkip::ReporterUnavailable);
    assert_ne!(host, reporter);
    push(&mut helm, cx, &listing, Some(TrackingSkip::HostPolicy));
    assert!(restart_with(cx, "a"));
    assert!(draft(cx).requires_conversation());
    assert_eq!(name_of(cx, &host).as_ref(), Some(&host));
    assert_eq!(name_of(cx, REPLACE_HELP).as_deref(), Some(REPLACE_HELP));
    click_in_body(cx, "launcher-conversation");
    assert!(focus_in(cx, "launcher-conversation"));
    cx.simulate_input("chat.jsonl");
    settle(cx);
    keys(cx, "home");
    let edited = draft(cx);
    assert_eq!(edited.conversation, "chat.jsonl");

    push(
        &mut helm,
        cx,
        &listing,
        Some(TrackingSkip::ReporterUnavailable),
    );
    assert!(!has_node(cx, &host));
    assert_eq!(name_of(cx, &reporter).as_ref(), Some(&reporter));
    assert_eq!(draft(cx).mode, edited.mode);
    assert!(focus_in(cx, "launcher-conversation"));
    cx.simulate_input("my-");
    settle(cx);
    assert_eq!(
        draft(cx).conversation,
        "my-chat.jsonl",
        "the caret stayed at the start"
    );

    listing.upsert[0].value["status"] = json!({"state": "exited", "exit_code": 0});
    push(
        &mut helm,
        cx,
        &listing,
        Some(TrackingSkip::ReporterUnavailable),
    );
    assert_eq!(name_of(cx, &reporter).as_ref(), Some(&reporter));
    push(&mut helm, cx, &listing, None);
    assert!(!has_node(cx, &reporter));
    let ordinary = "Farhelm doesn't have a saved conversation to resume. Enter the session file to restart this session.";
    assert_eq!(name_of(cx, ordinary).as_deref(), Some(ordinary));

    listing.upsert[0].value["launch"]["selection"]["model"] = json!("different");
    push(&mut helm, cx, &listing, Some(TrackingSkip::HostPolicy));
    assert!(
        !has_node(cx, &host),
        "a changed launch can't explain the opening draft"
    );
    assert_eq!(draft(cx).mode, edited.mode);
    assert_eq!(draft(cx).conversation, "my-chat.jsonl");
    assert_eq!(
        launch_help(cx).as_deref(),
        Some("This session's settings changed. Close this dialog and open Restart with… again.")
    );
    assert!(restarts(&mut helm, cx).is_empty());
}

/// The header greys Restart with whenever the session's launch cannot be restarted with
/// edits (R-GAJC1: the entry "stays visible, greyed, with a tooltip saying why"; R-46TP5 adds the accessible
/// description), so its reasons are pinned. Specified: a resumable agent launch has none; a command launch without a
/// resume command, a legacy launch and a harness without conversation reporting name theirs; an agent launch with a
/// stored resume command, and a directly integrated agent's launch, which has none, are offered even before their
/// conversation is captured (R-0B625: the conversation field is then required). A command
/// that opted into Resume but missed tracking needs a capture and says why it has none.
#[test]
fn restart_with_names_why_it_is_not_offered() {
    let reason = |row: &SessionRow| {
        super::entry::restart_with_reason(row).map(|sentence| sentence.accessible_name())
    };
    assert_eq!(reason(&row(|_| {})), None);
    for status in [
        json!({"state": "running"}),
        json!({"state": "exited", "exit_code": 0}),
    ] {
        let session = row(|value| {
            value["launch"] = json!({
                "kind": "command", "agent": "claude", "yolo": false,
                "command": "claude --settings config.json {farhelm_args}",
                "resume": "claude --resume {conversation} {farhelm_args}"
            });
            value["agent_kind"] = json!("claude");
            value["status"] = status;
            value["restart_offer"] = json!("not_captured");
            value["tracking_skip"] = json!("user_settings_flag");
        });
        let words = reason(&session).expect("a command cannot take a named conversation");
        assert!(
            words.contains("Claude") && words.contains("--settings"),
            "{words}"
        );
        assert!(
            !words.contains("feedback") && !words.contains("becomes available"),
            "{words}"
        );
    }
    for offer in ["no_resume_command", "no_conversation_reporting"] {
        assert_eq!(reason(&row(|value| {
        value["launch"] = json!({"kind": "agent", "selection": {"harness": "custom", "custom_agent": "acme-code"},
            "start": ["acme-code", "{farhelm_args}"], "resume": null, "custom_reporting": false});
        value["restart_offer"] = json!(offer);
    })).as_deref(), Some("This session doesn't have a way to resume, so it can't be restarted. Use Clone or Replace with… instead"));
    }
    assert_eq!(
        reason(&row(|value| {
            value["launch"] = json!({"kind": "command", "command": "make watch", "yolo": false, "agent": null,
                "resume": null});
            value["restart_offer"] = json!("no_resume_command");
        }))
        .as_deref(),
        Some("This command has no resume command, so it can't be restarted. Use Replace with… instead")
    );
    assert_eq!(
        reason(&row(|value| {
            value["launch"] = json!({"kind": "legacy", "invocation": "bash", "agent_kind": "generic",
                "resume_template": null});
        }))
        .as_deref(),
        Some(
            "This session was created with an older version of Farhelm, so its settings can't be edited on restart. Use Replace with… instead"
        )
    );
    assert_eq!(
        reason(&row(|value| {
            value["restart_offer"] = json!("not_captured");
        })),
        None,
        "a stored resume command takes a named conversation"
    );
    assert_eq!(
        reason(&row(|value| {
            value["agent_kind"] = json!("antigravity-acp");
            value["launch"] = direct_launch();
            value["restart_offer"] = json!("not_captured");
        })),
        None,
        "a directly integrated agent's protocol takes a named conversation, with no resume command"
    );
}

/// Grok Build can report an ID before the saved records exist. The disabled Restart with item for a command
/// declaration explains both stages, and keeps the verification requirement when setup was off.
#[test]
fn grok_build_command_restart_with_needs_more_than_an_id() {
    use farhelm_proto::{PersistentHookSetup, SessionStatus};

    let mut session = row(|value| {
        value["agent_kind"] = json!("grok");
        value["launch"] = json!({
            "kind": "command", "agent": "grok-build", "yolo": false,
            "command": "grok --no-leader {farhelm_args}",
            "resume": "grok --no-leader --resume {conversation} {farhelm_args}"
        });
        value["restart_offer"] = json!("not_captured");
    });
    session.info.status = SessionStatus::Idle;
    session.info.persistent_hook_setup = PersistentHookSetup::Installed;
    let reason = |row: &SessionRow| {
        super::entry::restart_with_reason(row)
            .unwrap()
            .accessible_name()
    };
    let installed = reason(&session);
    for text in [
        "Grok Build 2.x",
        "ID at startup",
        "first reply",
        "Farhelm verifies the saved conversation",
        "feedback",
    ] {
        assert!(installed.contains(text), "missing {text} in {installed}");
    }
    session.info.persistent_hook_setup = PersistentHookSetup::NotRequested;
    let off = reason(&session);
    assert!(off.contains("Settings → Agents → Grok Build 2.x"), "{off}");
    assert!(off.contains("confirm Grok's saved conversation"), "{off}");
}

/// A stale Resume offer cannot reopen Restart with on old Grok. On either tab, the disabled item's accessible
/// explanation must lead to the editable replacement, even if there is a saved command for the conversation.
#[test]
fn restart_with_points_old_grok_to_replace_with_even_with_a_stale_offer() {
    for launch in [
        json!({"kind": "agent", "selection": {"harness": "grok"},
               "start": ["grok", "{farhelm_args}"], "resume": ["grok", "--resume", "{conversation}", "{farhelm_args}"]}),
        json!({"kind": "command", "agent": "grok", "yolo": false,
               "command": "grok {farhelm_args}", "resume": "grok --resume {conversation} {farhelm_args}"}),
    ] {
        let session = row(|value| {
            value["agent_kind"] = json!("grok");
            value["launch"] = launch;
            value["restart_offer"] = json!("resume");
        });
        assert!(session.info.launch.has_resume());
        let reason = super::entry::restart_with_reason(&session)
            .unwrap()
            .accessible_name();
        assert!(reason.contains("Replace with"), "{reason}");
    }
}

/// A captured restart that could otherwise submit and an uncaptured one that needs a selector both respect the live
/// registration. The old requirement must stop locking More options, and the menu must agree with the open editor.
#[gpui::test]
fn disabling_custom_resumption_updates_restart_with(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with_acme(cx);
    let mut changes = a_runs_acme(acme_agent_launch(), "not_captured");
    helm.push(changes.clone());
    settle(cx);
    assert_eq!(cx.update(|_, cx| restart_with_unavailable("a", cx)), None);
    assert!(restart_with(cx, "a"));
    let before = draft(cx);
    assert_eq!(before.agent.custom_agent.as_deref(), Some("acme-code"));
    assert!(before.offers_conversation() && before.requires_conversation());
    assert!(cx.debug_bounds("launcher-conversation-row").is_some());
    helm.push(acme_registered(false));
    settle(cx);
    let reason = cx
        .update(|_, cx| restart_with_unavailable("a", cx))
        .expect("the menu refuses")
        .accessible_name();
    assert!(reason.contains("no longer supports resuming conversations"));
    assert_eq!(
        name_of(cx, "launcher-custom-restart-blocked")
            .as_deref()
            .map(|text| text.trim_end_matches('.')),
        Some(reason.as_ref())
    );
    assert!(cx.debug_bounds("launcher-conversation-row").is_none());
    assert!(cx.debug_bounds("launcher-wrapper-row").is_some());
    click_in_body(cx, "launcher-more-options");
    assert!(
        cx.debug_bounds("launcher-wrapper-row").is_none(),
        "More options folds again"
    );
    test_support::keys(cx, "escape");
    assert!(!any_open(cx));
    assert!(!restart_with(cx, "a"));

    changes.upsert[0].value["restart_offer"] = json!("resume");
    helm.push(changes);
    helm.push(acme_registered(true));
    settle(cx);
    assert!(restart_with(cx, "a"));
    edit_draft(cx, |draft| {
        draft.choose_custom_model("fast-v2", None);
    });
    assert_eq!(launch_help(cx).as_deref(), Some(RESTART_HELP));
    helm.push(acme_registered(false));
    settle(cx);
    test_support::click(cx, "launcher-launch");
    assert!(
        shown_refusal(cx)
            .is_some_and(|reason| reason.contains("no longer supports resuming conversations"))
    );
    assert!(restarts(&mut helm, cx).is_empty());
}

/// The registered custom agent `acme-code`, resuming conversations as `resumes` says, as the helm pushes it.
fn acme_registered(resumes: bool) -> CollectionChanges {
    CollectionChanges {
        collection: Collection::CustomAgents,
        meta: test_support::meta(&["acme-code"]),
        upsert: vec![KeyedEntry {
            key: "acme-code".into(),
            value: json!({
                "id": "acme-code", "display_name": "Acme Code", "command": "acme-code",
                "supports_resumption": resumes, "supports_reporting": true,
            }),
        }],
        remove: vec![],
    }
}

/// The entry tests' window with `acme-code` registered and resuming conversations.
fn window_with_acme(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let registered = acme_registered(true);
    window_on(
        cx,
        Some("a"),
        fixture_hosts(&[0, 4, 8, 10]),
        vec![CollectionState {
            collection: registered.collection,
            meta: registered.meta,
            entries: registered.upsert,
        }],
    )
}

/// An agent launch of `acme-code` that stored how to resume.
fn acme_agent_launch() -> Value {
    json!({
        "kind": "agent", "selection": {"harness": "custom", "custom_agent": "acme-code"},
        "start": ["acme-code", "{farhelm_args}"], "resume": ["acme-code", "{conversation}", "{farhelm_args}"],
    })
}

/// The helm lists `a` idle, so that Restart with asks no consent, as `launch` with the Restart offer `offer`, on its
/// recorded install.
fn a_runs_acme(launch: Value, offer: &str) -> CollectionChanges {
    let a = session("a")
        .host(9)
        .status(json!({"state": "idle"}))
        .agent_kind("custom")
        .launch(launch);
    let mut changes = change(listing_meta(&["a", "b", "c", "d"], 5, false), &[a], &[]);
    changes.upsert[0].value["host_identity"] = json!("identity9");
    changes.upsert[0].value["restart_offer"] = json!(offer);
    changes
}

/// The button beside the launcher's refusal.
const FIX: &str = "launcher-refusal-fix";

/// R-9BKQW: a custom agent that lost resumption is one checkbox away from restarting again, and the user should not
/// have to find the agent and the checkbox, nor open Restart with a second time. Specified: the agent loses resumption
/// while an edited Restart with is open; pressing Restart shows the reason, which quotes the checkbox by its name, with
/// a button; the button opens that agent's page with focus on "Supports session resumption"; turning it on there and
/// saving sends one update of the registration; and back in Restart with, still open with its edit, the refusal and
/// its button are gone and Restart is ready. Focus returns to Cancel so another Enter cannot restart the session.
#[gpui::test]
fn turning_resumption_back_on_from_the_refusal_readies_restart_with(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with_acme(cx);
    helm.push(a_runs_acme(acme_agent_launch(), "resume"));
    settle(cx);
    assert!(restart_with(cx, "a"));
    edit_draft(cx, |draft| {
        draft.choose_custom_model("fast-v2", None);
    });
    let before = draft(cx);
    helm.push(acme_registered(false));
    settle(cx);
    assert!(
        !test_support::drawn(cx, FIX),
        "the premise: nothing is refused before a press"
    );
    test_support::click(cx, "launcher-launch");
    assert!(
        shown_refusal(cx).is_some_and(|reason| {
            reason.contains("Turn on \"Supports session resumption\" in Settings to restart it")
        }),
        "{:?}",
        shown_refusal(cx)
    );
    assert_eq!(
        name_of(cx, FIX).as_deref(),
        Some("Open Settings → Custom agents")
    );
    assert!(restarts(&mut helm, cx).is_empty());

    test_support::click(cx, FIX);
    assert_eq!(
        name_of(cx, "settings-heading").as_deref(),
        Some("Acme Code")
    );
    assert_eq!(focused_id(cx).as_deref(), Some("custom-agent-resumption"));
    keys(cx, "space");
    assert!(
        restarts(&mut helm, cx).is_empty(),
        "answers whatever Settings read"
    );
    test_support::click(cx, "custom-agent-save-custom-acme-code");
    let (save, body) = test_support::one_command(
        &mut helm,
        farhelm_helm_client::Method::Put,
        "/api/custom-agents/acme-code",
    );
    assert_eq!(body["supports_resumption"], json!(true), "{body}");
    helm.push(acme_registered(true));
    helm.reply(save, 200, Some(body));
    settle(cx);

    assert!(name_of(cx, "settings-heading").is_some());
    assert!(
        !test_support::drawn(cx, FIX),
        "the push took the button away under Settings"
    );
    keys(cx, "escape");
    assert_eq!(name_of(cx, "settings-heading"), None, "Settings closed");
    assert!(any_open(cx), "Restart with is still open");
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-cancel"));
    assert_eq!(shown_refusal(cx), None, "the fix was noticed");
    assert!(!test_support::drawn(cx, FIX));
    assert_eq!(draft(cx), before);
    assert_eq!(launch_help(cx).as_deref(), Some(RESTART_HELP));
    assert!(restarts(&mut helm, cx).is_empty());
}

/// Both sources of the refusal (a catalog push and a restart reply) owe the same advice for the same launch.
fn acme_deletion_cases() -> [(Value, &'static str); 2] {
    let command_launch = json!({
        "kind": "command", "command": "acme-code {farhelm_args}", "yolo": false,
        "agent": "custom", "custom_agent": "acme-code",
        "resume": "acme-code --resume {conversation} {farhelm_args}",
    });
    [
        (
            acme_agent_launch(),
            "The custom agent with ID acme-code was deleted. To use Restart with…, register it again in Settings and turn on \"Supports session resumption\".",
        ),
        (
            command_launch,
            "The custom agent with ID acme-code was deleted. To use Restart with…, register it again in Settings.",
        ),
    ]
}

/// Give each tab a real edit so only the registration stands between the draft and a restart.
fn edited_acme(cx: &mut TestAppContext, launch: Value) -> (FakeHelm, &mut VisualTestContext) {
    let (mut helm, cx) = window_with_acme(cx);
    helm.push(a_runs_acme(launch, "resume"));
    settle(cx);
    assert!(restart_with(cx, "a"));
    edit_draft(cx, |draft| match draft.tab {
        super::draft::Tab::Agent => {
            draft.choose_custom_model("fast-v2", None);
        }
        super::draft::Tab::Command => draft.edit_command("acme-code --fast {farhelm_args}".into()),
    });
    (helm, cx)
}

/// Check the destination as well as the button. A link to a retained registration would open the wrong page.
fn open_add_acme(cx: &mut VisualTestContext) {
    assert_eq!(
        name_of(cx, FIX).as_deref(),
        Some("Open Settings → Custom agents")
    );
    test_support::click(cx, FIX);
    assert_eq!(
        name_of(cx, "settings-heading").as_deref(),
        Some("Add custom agent")
    );
    assert!(
        focus_in(cx, "custom-agent-name"),
        "focus is on {:?}",
        focused_id(cx)
    );
    assert!(
        crate::session_list::tests::texts_within(&test_support::frame(cx), "custom-agent-id")
            .iter()
            .any(|line| line.text == "acme-code"),
        "the link carries the required ID"
    );
}

/// R-9BKQW: a deleted agent has no page to open, so the way back is to register it again, whichever way the session was
/// launched. Specified, for an agent launch and for a command launch that names the agent: the agent is deleted while an
/// edited Restart with is open. Pressing Restart opens the way to Add custom agent with the required ID already
/// filled in and focus on Display name. Escape returns directly to the button with the draft and reason as they were.
/// Nothing is sent.
#[gpui::test]
fn a_deleted_agents_refusal_leads_to_add_custom_agent(cx: &mut TestAppContext) {
    for (launch, words) in acme_deletion_cases() {
        let mut app = cx.new_app();
        let (mut helm, cx) = edited_acme(&mut app, launch);
        helm.push(CollectionChanges {
            collection: Collection::CustomAgents,
            meta: test_support::meta(&[]),
            upsert: vec![],
            remove: vec!["acme-code".into()],
        });
        settle(cx);
        test_support::click(cx, "launcher-launch");
        let refused = shown_refusal(cx);
        assert!(
            refused
                .as_ref()
                .is_some_and(|reason| reason.contains(words)),
            "{refused:?} says: {words}"
        );
        // Taken only now, because the draft also holds what is known of the agent's registration.
        let before = draft(cx);
        open_add_acme(cx);
        keys(cx, "escape");
        assert_eq!(name_of(cx, "settings-heading"), None, "Settings closed");
        assert_eq!(focused_id(cx).as_deref(), Some(FIX), "{words}");
        assert_eq!(shown_refusal(cx), refused, "{words}: nothing was fixed");
        assert_eq!(draft(cx), before, "{words}");
        assert!(restarts(&mut helm, cx).is_empty(), "{words}");
    }
}

/// Keep the last usable registration through a failed refresh. The draft can still submit, but the helm
/// may no longer find the agent when it handles the restart.
fn retain_acme(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    let mut meta = test_support::meta(&["acme-code"]);
    meta.availability = Availability::Unavailable {
        error: "refresh failed".into(),
    };
    helm.push(CollectionChanges {
        collection: Collection::CustomAgents,
        meta: meta.clone(),
        upsert: vec![],
        remove: vec![],
    });
    settle(cx);
    cx.update(|_, cx| {
        let store = crate::session::current_store(cx).unwrap();
        let catalog = store.read(cx).collections();
        assert_eq!(catalog.meta(Collection::CustomAgents), Some(&meta));
        assert!(
            catalog
                .get::<farhelm_proto::custom_agents::CustomAgent>("acme-code")
                .is_some()
        );
    });
}

/// Report deletion through the restart reply alone. A catalog removal would mask a lost marker.
fn refuse_missing_acme(helm: &mut FakeHelm, cx: &mut VisualTestContext, id: u64) {
    helm.reply_marked(
        id,
        404,
        vec![HelmMarker::RestartRegistrationMissing],
        Some(json!("registration not found")),
    );
    settle(cx);
}

/// A failed refresh retains the old entry and lets Restart go out. The helm can still find the registration
/// missing. Both tabs need the same link and advice as for a local deletion. The row and header need the
/// ID and the tab's own requirements too, since the launcher may wait behind a notice. Restoring the ID
/// under Settings must lift the refusal, preserve the edit and leave a second Enter on Cancel.
#[gpui::test]
fn a_restart_refused_for_a_missing_registration_offers_the_same_fix(cx: &mut TestAppContext) {
    for (launch, words) in acme_deletion_cases() {
        let mut app = cx.new_app();
        let (mut helm, cx) = edited_acme(&mut app, launch);
        retain_acme(&mut helm, cx);
        let before = draft(cx);
        let restart = pressed(&mut helm, cx);
        let body = restart.body.unwrap();
        let field = match before.tab {
            super::draft::Tab::Agent => "with",
            super::draft::Tab::Command => "with_command",
        };
        assert_eq!(body[field]["custom_agent"], json!("acme-code"), "{body}");
        refuse_missing_acme(&mut helm, cx, restart.id);
        assert_eq!(shown_refusal(cx), Some(format!("Restart error. {words}")));
        assert_eq!(launch_help(cx).as_deref(), Some(words));
        let expected = match before.tab {
            super::draft::Tab::Agent => {
                "Restart: Custom agent deleted. Restart with… requires \"Supports session resumption\" for ID acme-code"
            }
            super::draft::Tab::Command => {
                "Restart: Custom agent deleted. Restart with… requires ID acme-code"
            }
        };
        for line in ["session-header-outcome-a", "session-outcome-a"] {
            assert_eq!(name_of(cx, line).as_deref(), Some(expected), "{line}");
        }
        open_add_acme(cx);
        assert!(
            test_support::drawn(cx, FIX),
            "the retained entry did not clear the refusal"
        );
        helm.push(acme_registered(true));
        settle(cx);
        keys(cx, "escape");
        assert_eq!(focused_id(cx).as_deref(), Some("launcher-cancel"));
        assert_eq!(shown_refusal(cx), None);
        assert!(!test_support::drawn(cx, FIX));
        assert_eq!(draft(cx), before);
        assert!(restarts(&mut helm, cx).is_empty());
    }
}

/// The notice owes the user the error that sent the form there (R-G2CDR), even when they already fixed
/// it from the session row. A subsequent failed refresh retains the restored entry, so both tabs
/// must offer a working Restart on the first frame back.
#[gpui::test]
fn registering_again_while_restart_with_waits_behind_its_notice(cx: &mut TestAppContext) {
    for (launch, _) in acme_deletion_cases() {
        let mut app = cx.new_app();
        let (mut helm, cx) = edited_acme(&mut app, launch);
        retain_acme(&mut helm, cx);
        assert_eq!(launch_help(cx).as_deref(), Some(RESTART_HELP));
        let sent = pressed(&mut helm, cx);
        keys(cx, "x");
        refuse_missing_acme(&mut helm, cx, sent.id);
        assert!(!any_open(cx), "the refusal waits behind its notice");
        let outcome = name_of(cx, "session-header-outcome-a").unwrap();
        let words = outcome.strip_prefix("Restart: ").unwrap();
        assert!(words.contains("acme-code"), "{words}");
        helm.push(acme_registered(true));
        settle(cx);
        cx.update(|_, cx| {
            let store = crate::session::current_store(cx).unwrap();
            let catalog = store.read(cx).collections();
            assert_eq!(
                catalog.meta(Collection::CustomAgents),
                Some(&acme_registered(true).meta)
            );
            assert!(
                catalog
                    .get::<farhelm_proto::custom_agents::CustomAgent>("acme-code")
                    .is_some()
            );
        });
        retain_acme(&mut helm, cx);
        assert!(!any_open(cx));

        test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
        assert_eq!(shown_refusal(cx), Some(format!("Restart error. {words}")));
        assert!(
            !test_support::drawn(cx, FIX),
            "the ID is already registered"
        );
        assert_eq!(launch_help(cx).as_deref(), Some(RESTART_HELP));
        let retry = pressed(&mut helm, cx);
        assert_eq!(retry.body, sent.body);
    }
}

/// Command checks the registration cached on the draft. Editing the resume command and pressing
/// Restart again must keep the deletion in force. A competing host change temporarily takes precedence
/// on a new press, just as it does in hover help.
#[gpui::test]
fn a_command_keeps_the_deletion_across_edits_and_reports_the_current_blocker(
    cx: &mut TestAppContext,
) {
    let [_, (launch, words)] = acme_deletion_cases();
    let (mut helm, cx) = edited_acme(cx, launch);
    retain_acme(&mut helm, cx);
    let sent = pressed(&mut helm, cx);
    refuse_missing_acme(&mut helm, cx, sent.id);
    click_in_body(cx, "launcher-resume-command");
    assert!(focus_in(cx, "launcher-resume-command"));
    keys(cx, "end");
    cx.simulate_input(" --fast");
    settle(cx);
    let resume = draft(cx).command.resume;
    assert!(resume.ends_with(" --fast"), "{resume}");
    assert_eq!(launch_help(cx).as_deref(), Some(words));
    test_support::click(cx, "launcher-launch");
    assert_eq!(shown_refusal(cx), Some(format!("Restart error. {words}")));
    assert!(restarts(&mut helm, cx).is_empty());

    cx.simulate_mouse_move(point(px(0.), px(0.)), None, Modifiers::none());
    super::launch_tests::start_host_change(cx, super::launch_tests::HostChange::Remove);
    let busy = "Wait for the host change to finish";
    assert_eq!(launch_help(cx).as_deref(), Some(busy));
    test_support::click(cx, "launcher-launch");
    assert_eq!(shown_refusal(cx), Some(format!("Restart error. {busy}")));
    assert!(restarts(&mut helm, cx).is_empty());
    assert_eq!(shown_refusal(cx), Some(format!("Restart error. {words}")));
    helm.push(acme_registered(false));
    settle(cx);
    let retry = pressed(&mut helm, cx);
    assert_eq!(retry.body.unwrap()["with_command"]["resume"], json!(resume));
}

/// A retained registration would keep the conversation required forever after the helm reported deletion.
/// The field must go away, and editing another field or pressing Restart cannot make the stale entry usable.
/// Once registered again the conversation must come back with the value the user typed.
#[gpui::test]
fn a_missing_registration_reply_lifts_the_conversation_requirement(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with_acme(cx);
    helm.push(a_runs_acme(acme_agent_launch(), "not_captured"));
    settle(cx);
    assert!(restart_with(cx, "a"));
    assert!(draft(cx).requires_conversation());
    click_in_body(cx, "launcher-conversation");
    assert!(super::view_tests::focused(
        cx,
        super::view_tests::Field::Conversation
    ));
    cx.simulate_input("conv-7");
    settle(cx);
    retain_acme(&mut helm, cx);
    let sent = pressed(&mut helm, cx);
    assert_eq!(sent.body.unwrap()["conversation"], json!("conv-7"));
    refuse_missing_acme(&mut helm, cx, sent.id);

    let help = launch_help(cx).expect("Restart explains the missing registration");
    assert!(
        help.contains("acme-code") && help.contains("Supports session resumption"),
        "{help}"
    );
    assert_eq!(shown_refusal(cx), Some(format!("Restart error. {help}")));
    assert_eq!(
        name_of(cx, "launcher-custom-restart-blocked"),
        Some(help.clone())
    );
    assert!(!test_support::drawn(cx, "launcher-conversation-row"));
    assert!(test_support::drawn(cx, "launcher-wrapper-row"));
    click_in_body(cx, "launcher-wrapper");
    assert!(super::view_tests::focused(
        cx,
        super::view_tests::Field::Wrapper
    ));
    cx.simulate_input("env");
    settle(cx);
    assert_eq!(draft(cx).agent.wrapper, "env");
    click_in_body(cx, "launcher-more-options");
    assert!(
        !test_support::drawn(cx, "launcher-wrapper-row"),
        "More options can fold"
    );
    test_support::click(cx, "launcher-launch");
    assert!(restarts(&mut helm, cx).is_empty());
    assert_eq!(shown_refusal(cx), Some(format!("Restart error. {help}")));
    assert!(!test_support::drawn(cx, "launcher-conversation-row"));

    helm.push(acme_registered(true));
    settle(cx);
    assert_eq!(shown_refusal(cx), None);
    assert!(test_support::drawn(cx, "launcher-conversation-row"));
    assert_eq!(draft(cx).agent.wrapper, "env");
    assert_eq!(draft(cx).active_conversation(), Some("conv-7"));
    let retry = pressed(&mut helm, cx);
    assert_eq!(retry.body.unwrap()["conversation"], json!("conv-7"));
}

/// A deletion pushed before the reply does not explain an unrelated 404, even if its text looks like one.
/// Keep the actual failure and offer no registration fix until another press checks the draft.
#[gpui::test]
fn an_unmarked_restart_failure_keeps_its_own_words_after_deletion(cx: &mut TestAppContext) {
    let (mut helm, cx) = edited_acme(cx, acme_agent_launch());
    let restart = pressed(&mut helm, cx);
    helm.push(CollectionChanges {
        collection: Collection::CustomAgents,
        meta: test_support::meta(&[]),
        upsert: vec![],
        remove: vec!["acme-code".into()],
    });
    helm.reply(
        restart.id,
        404,
        Some(json!("the custom agent is no longer registered")),
    );
    settle(cx);
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Restart error. the custom agent is no longer registered")
    );
    assert!(!test_support::drawn(cx, FIX));
    test_support::click(cx, "launcher-launch");
    assert!(
        test_support::drawn(cx, FIX),
        "the catalog confirmed deletion"
    );
    assert!(restarts(&mut helm, cx).is_empty());
}

/// The Command tab checks the registration cached on the draft. A push restoring it must redirect focus to Cancel
/// even before the next render refreshes that cache. An import can hide the refusal for a frame first, while it
/// holds the host registry, without changing where closing Settings would return focus.
#[gpui::test]
fn restoring_a_commands_agent_under_settings_returns_to_cancel(cx: &mut TestAppContext) {
    #[derive(Debug)]
    enum Timing {
        BeforeRedraw,
        AfterRedraw,
        DuringImport,
    }
    for timing in [
        Timing::BeforeRedraw,
        Timing::AfterRedraw,
        Timing::DuringImport,
    ] {
        let mut app = cx.new_app();
        let (mut helm, cx) = window_with_acme(&mut app);
        let command = json!({
            "kind": "command", "command": "acme-code {farhelm_args}", "yolo": false,
            "agent": "custom", "custom_agent": "acme-code",
            "resume": "acme-code --resume {conversation} {farhelm_args}",
        });
        helm.push(a_runs_acme(command, "resume"));
        settle(cx);
        assert!(restart_with(cx, "a"));
        edit_draft(cx, |draft| {
            draft.edit_command("acme-code --fast {farhelm_args}".into())
        });
        helm.push(CollectionChanges {
            collection: Collection::CustomAgents,
            meta: test_support::meta(&[]),
            upsert: vec![],
            remove: vec!["acme-code".into()],
        });
        settle(cx);
        test_support::click(cx, "launcher-launch");
        assert!(test_support::drawn(cx, FIX));
        test_support::click(cx, FIX);
        assert!(restarts(&mut helm, cx).is_empty());
        assert!(focus_in(cx, "custom-agent-name"));
        assert!(test_support::drawn(cx, FIX));
        match timing {
            Timing::BeforeRedraw => {
                super::sandbox_view_tests::push_and_close_settings(cx, acme_registered(true));
            }
            Timing::AfterRedraw | Timing::DuringImport => {
                let operations = cx.update(|_, cx| crate::session::current_operations(cx).unwrap());
                let key = OpKey::config_import();
                if matches!(timing, Timing::DuringImport) {
                    cx.update(|_, cx| {
                        operations
                            .update(cx, |store, cx| store.hold(&key, Work::ImportConfig, cx))
                            .unwrap()
                    });
                    settle(cx);
                    assert!(
                        !test_support::drawn(cx, FIX),
                        "the import hid the link before the push"
                    );
                }
                helm.push(acme_registered(true));
                settle(cx);
                if matches!(timing, Timing::DuringImport) {
                    cx.update(|_, cx| operations.update(cx, |store, cx| store.release(&key, cx)));
                    settle(cx);
                }
                assert!(name_of(cx, "settings-heading").is_some());
                assert!(!test_support::drawn(cx, FIX));
                keys(cx, "escape");
            }
        }
        assert_eq!(name_of(cx, "settings-heading"), None);
        assert!(!test_support::drawn(cx, FIX));
        assert_eq!(
            focused_id(cx).as_deref(),
            Some("launcher-cancel"),
            "{timing:?}"
        );
        assert!(restarts(&mut helm, cx).is_empty());
    }
}

/// A session can supply text that a local registration would never accept. The menu must still open for Command
/// launches after deletion, and only Agent launches need the switch. Their status, hover and alert must all spell
/// out the ID, even with More options and the alert visible together.
#[gpui::test]
fn a_deleted_agents_id_is_escaped_everywhere_restart_with_explains_it(cx: &mut TestAppContext) {
    check_unusable_deleted_id(cx, "old\u{202e}id", "old<U+202E>id");
}

/// A word Farhelm reserved after the session was saved has a valid shape, but Save would refuse it. Offering Add
/// for it would send the user to a form that cannot help.
#[gpui::test]
fn a_reserved_deleted_id_offers_no_settings_button(cx: &mut TestAppContext) {
    check_unusable_deleted_id(cx, "cursor", "cursor");
}

/// Restart with on both tabs names `id` as `shown`, says that it can't be registered again and offers no setting.
fn check_unusable_deleted_id(cx: &mut TestAppContext, id: &str, shown: &str) {
    let mut agent = acme_agent_launch();
    agent["selection"]["custom_agent"] = json!(id);
    let command = json!({
        "kind": "command", "command": "acme-code {farhelm_args}", "yolo": false,
        "agent": "custom", "custom_agent": id,
        "resume": "acme-code --resume {conversation} {farhelm_args}",
    });
    for (launch, needs_switch) in [(agent, true), (command, false)] {
        let mut app = cx.new_app();
        // The Agent editor has to open before the catalog confirms deletion. A Command launch can open afterwards.
        let availability = if needs_switch {
            Availability::Unavailable {
                error: "unread".into(),
            }
        } else {
            Availability::Available
        };
        let (mut helm, cx) = window_on(
            &mut app,
            Some("a"),
            fixture_hosts(&[0, 4, 8, 10]),
            vec![empty_custom_catalog(availability)],
        );
        helm.push(a_runs_acme(launch, "resume"));
        settle(cx);
        assert_eq!(cx.update(|_, cx| restart_with_unavailable("a", cx)), None);
        assert!(restart_with(cx, "a"));
        if needs_switch {
            helm.push(CollectionChanges {
                collection: Collection::CustomAgents,
                meta: test_support::meta(&[]),
                upsert: vec![],
                remove: vec![],
            });
            settle(cx);
        }
        let help = launch_help(cx).expect("Restart explains the missing registration");
        assert!(help.contains(shown), "{help}");
        assert_eq!(help.contains(id), id == shown);
        assert_eq!(help.contains("Supports session resumption"), needs_switch);
        assert!(help.contains("can't register this ID again"), "{help}");
        test_support::click(cx, "launcher-launch");
        // Adding an agent in Settings cannot bring this ID back, so the refusal must not offer it.
        assert!(!test_support::drawn(cx, FIX));
        assert_eq!(shown_refusal(cx), Some(format!("Restart error. {help}")));
        if needs_switch {
            assert_eq!(name_of(cx, "launcher-custom-restart-blocked"), Some(help));
        }
        assert!(restarts(&mut helm, cx).is_empty());
    }
}

/// A saved resume command lets Restart with open while the registration is unread. Keep the required empty
/// selector in the form without claiming that the current entry supports resumption or capture.
#[gpui::test]
fn unread_custom_registration_keeps_the_required_restart_conversation_visible(
    cx: &mut TestAppContext,
) {
    assert_unread_registration_allows_entering_a_restart_conversation(cx, None);
}

/// A failed read also leaves the required selector in place, with the failure explaining why Restart waits.
#[gpui::test]
fn failed_custom_registration_keeps_the_required_restart_conversation_visible(
    cx: &mut TestAppContext,
) {
    assert_unread_registration_allows_entering_a_restart_conversation(
        cx,
        Some(Availability::Unavailable {
            error: "The registration list could not be opened".into(),
        }),
    );
}

/// Start with the catalog state the test needs. Install the failed collection in the snapshot so its metadata
/// is actually present before opening the editor.
fn assert_unread_registration_allows_entering_a_restart_conversation(
    cx: &mut TestAppContext,
    availability: Option<Availability>,
) {
    use farhelm_proto::custom_agents::CustomAgent;

    let (mut helm, cx) = window_on(
        cx,
        Some("a"),
        fixture_hosts(&[0, 4, 8, 10]),
        availability
            .clone()
            .map(empty_custom_catalog)
            .into_iter()
            .collect(),
    );
    let row = session("a").host(9).status(json!({"state": "idle"})).agent_kind("custom").launch(json!({
        "kind": "agent", "selection": {"harness": "custom", "custom_agent": "acme-code"},
        "start": ["acme-code", "{farhelm_args}"], "resume": ["acme-code", "{conversation}", "{farhelm_args}"],
    }));
    let mut changes = change(listing_meta(&["a", "b", "c", "d"], 5, false), &[row], &[]);
    changes.upsert[0].value["host_identity"] = json!("identity9");
    changes.upsert[0].value["restart_offer"] = json!("not_captured");
    helm.push(changes);
    settle(cx);
    assert_eq!(cx.update(|_, cx| restart_with_unavailable("a", cx)), None);
    assert!(restart_with(cx, "a"));
    assert!(restarts(&mut helm, cx).is_empty());

    cx.update(|_, cx| {
        let store = crate::session::current_store(cx).unwrap();
        let collections = store.read(cx).collections();
        assert_eq!(
            collections
                .meta(Collection::CustomAgents)
                .map(|meta| &meta.availability),
            availability.as_ref()
        );
        assert!(collections.get::<CustomAgent>("acme-code").is_none());
    });
    let draft = draft(cx);
    assert!(draft.requires_conversation() && draft.conversation.is_empty());
    assert!(
        !has_node(cx, REPLACE_HELP),
        "the registration is still unread"
    );
    assert!(test_support::drawn(cx, "launcher-conversation-row"));
    let reason = if availability.is_none() {
        "Loading custom agents…"
    } else {
        "Couldn't load custom agents"
    };
    assert!(
        name_of(cx, "launcher-custom-restart-blocked")
            .is_some_and(|words| words.starts_with(reason))
    );
    let frame = test_support::frame(cx);
    let words = crate::session_list::host_rail::tests::texts_within(&frame, "launcher-body");
    assert!(
        !words
            .iter()
            .any(|line| line.text.contains("won't be able to track"))
    );
    test_support::click(cx, "launcher-launch");
    assert!(
        name_of(cx, "launcher-custom-registration-status")
            .is_some_and(|words| words.starts_with(reason))
    );
    assert_eq!(
        shown_refusal(cx),
        None,
        "the status already explains the refusal"
    );
    assert!(
        !test_support::drawn(cx, FIX),
        "an unread list must not send the user to register an agent that may be there"
    );
    assert!(restarts(&mut helm, cx).is_empty());
}

/// A declared command requires a captured conversation for Restart with. Its greyed action uses the same
/// setup result as Restart while keeping its own action name and ordinary first-prompt timing.
#[test]
fn restart_with_explains_antigravity_hook_setup_from_the_launch() {
    use farhelm_proto::PersistentHookSetup;
    let restart_with_reason = |row: &SessionRow| {
        super::entry::restart_with_reason(row).map(|sentence| sentence.accessible_name())
    };

    let mut row = row(|value| {
        value["agent_kind"] = json!("antigravity");
        value["status"] = json!({"state": "running"});
        value["restart_offer"] = json!("not_captured");
        value["launch"] = json!({
            "kind": "command",
            "command": "agy {farhelm_args}",
            "yolo": false,
            "agent": "antigravity",
            "resume": "agy --resume {conversation} {farhelm_args}"
        });
    });
    row.info.persistent_hook_setup = PersistentHookSetup::NotRequested;
    let missing = restart_with_reason(&row).expect("a command needs a captured conversation");
    assert!(missing.contains("Settings → Agents → Antigravity"));
    assert!(missing.contains("start a new session"));
    row.info.persistent_hook_setup = PersistentHookSetup::Failed {
        reason: "read-only directory".into(),
    };
    let failed = restart_with_reason(&row).unwrap();
    assert!(failed.contains("read-only directory"));
    assert!(!failed.contains("after your first prompt"));
    row.info.persistent_hook_setup = PersistentHookSetup::Installed;
    assert!(
        restart_with_reason(&row)
            .unwrap()
            .contains("after your first prompt")
    );
}

/// R-V600X and R-6S5D7: the action reads "Stop and restart" while the shown agent is working, the launcher says it
/// stops the agent first, and a press is the consent to that stop; Restart with sends the edited launch through the
/// session's own restart route. Specified: with a running, Restart with of a after an effort edit marks the effort
/// "● Changed · was high" and nothing else, draws "Stop and restart" and the working warning, and Launch sends one
/// `POST /api/sessions/a/restart` whose `with` carries the Medium effort and not the stored workspace trust (R-3WWNF:
/// the old remembered trust value is neither read nor written; restart-with.spec's "restart with choice Enter applies
/// effort and permissions without old trust") and whose `stop_if_running` is set; the pill then says "Restarting on
/// host9…" and a's row waits.
#[gpui::test]
fn restart_with_stops_a_working_agent_with_consent(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(restart_with(cx, "a"), "Restart with opened");
    // Return can stop work even when the user never looks at the main button.
    assert_eq!(
        name_of(cx, "launcher-empty-launch-hint").as_deref(),
        Some("Enter on an empty field stops and restarts")
    );
    assert!(matches!(draft(cx).mode, Mode::RestartWith(_)));
    assert_eq!(
        name_of(cx, "launcher-changed-effort"),
        None,
        "the premise: nothing edited yet"
    );
    edit_effort(cx);
    assert_eq!(
        name_of(cx, "launcher-changed-effort").as_deref(),
        Some("● Changed · was high")
    );
    assert_eq!(name_of(cx, "launcher-changed-permissions"), None);
    let action = name_of(cx, "launcher-launch").unwrap_or_default();
    assert!(action.starts_with("Stop and restart"), "{action}");
    assert_eq!(
        name_of(cx, "launcher-source-warning").as_deref(),
        Some("The agent is working. This action stops it before restarting.")
    );
    let restart = pressed(&mut helm, cx);
    assert_eq!(restart.path, "/api/sessions/a/restart");
    let body = restart.body.expect("a restart carries a body");
    assert_eq!(body["with"]["effort"], json!("medium"));
    assert!(
        body["with"]["workspace_trust"].is_null(),
        "the stored trust is no choice to send: {body}"
    );
    assert_eq!(body["stop_if_running"], json!(true));
    test_support::advance(cx, std::time::Duration::from_millis(2_100));
    assert_eq!(
        name_of(cx, "launch-progress").as_deref(),
        Some("Restarting on host9…")
    );
    assert_eq!(
        cx.update(|_, cx| outcome::waited_seconds("a", Work::Restart, cx)),
        Some(2)
    );
}

/// R-TNNA4: the main action names the machine it will start the agent on, and every other mode names the local one
/// "Local (this machine)". Specified: Restart with of a session on the local host has that name in the action's
/// accessible name; on a remote host that calls itself `this machine`, the action keeps that name.
#[gpui::test]
fn restart_with_names_the_local_host_as_the_other_modes_do(cx: &mut TestAppContext) {
    for (local, on) in [
        (true, " · Local (this machine) · "),
        (false, " · this machine · "),
    ] {
        let mut app = cx.new_app();
        let mut hosts = fixture_hosts(&[0, 8]);
        // Position 0 is the fixture's local host 1, position 8 its connected SSH host 9, which a runs on.
        hosts.entries[1].value["name"] = json!(LOCAL_NAME);
        if local {
            hosts.entries[1].value["kind"] = json!("local");
            hosts.entries.remove(0);
            hosts.meta = crate::test_support::meta(&["9"]);
        }
        let (mut helm, cx) = window_on(&mut app, Some("a"), hosts, Vec::new());
        let a = session("a").host(9).host_name(LOCAL_NAME);
        let mut changes = change(listing_meta(&["a", "b", "c", "d"], 5, false), &[a], &[]);
        changes.upsert[0].value["host_identity"] = json!("identity9");
        helm.push(changes);
        settle(cx);
        assert!(restart_with(cx, "a"), "Restart with opened");
        let action = name_of(cx, "launcher-launch").unwrap_or_default();
        assert!(action.contains(on), "{action}");
    }
}

/// Start a click on plain Restart, leaving the button down so the test can present a frame
/// before release. The ordinary click helper sends both events together.
fn hold_restart(cx: &mut VisualTestContext) -> gpui::Point<gpui::Pixels> {
    let action = name_of(cx, "launcher-launch").unwrap_or_default();
    assert!(action.starts_with("Restart "), "{action}");
    test_support::show_next_frame(cx);
    let at = test_support::center(cx, "launcher-launch");
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    at
}

/// A child can start working while the parent waits for the same answer. Even if the new
/// warning appears before release, only a fresh click can authorize stopping that work.
#[gpui::test]
fn restart_with_warns_when_work_starts_behind_a_question(cx: &mut TestAppContext) {
    let (mut helm, cx) = ready_to_restart(cx);
    a_becomes(&mut helm, cx, "waiting");
    assert_eq!(name_of(cx, "launcher-source-warning"), None);
    hold_restart(cx);
    let mut update = change(
        listing_meta(&["a", "b", "c", "d"], 5, false),
        &[session("a").host(9).status(json!({"state": "waiting"}))],
        &[],
    );
    update.upsert[0].value["has_background_work"] = json!(true);
    helm.push(update);
    test_support::show_next_frame(cx);
    let action = name_of(cx, "launcher-launch").unwrap_or_default();
    assert!(action.starts_with("Stop and restart"), "{action}");
    // The longer label can move the center. Release over the new button so a miss can't explain the no-op.
    let at = test_support::center(cx, "launcher-launch");
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    settle(cx);
    assert!(restarts(&mut helm, cx).is_empty());
    assert!(any_open(cx));
    cx.simulate_mouse_move(point(px(0.), px(0.)), None, Modifiers::none());
    assert_eq!(launch_help(cx).as_deref(), Some(WORKING_RESTART_HELP));
    let request = pressed(&mut helm, cx);
    assert_eq!(request.body.unwrap()["stop_if_running"], json!(true));
}

/// The working warning goes away as the agent idles or exits. Jobs can outlive both transitions,
/// so the edited launch must still explain what Restart can stop and which tabs stay open.
#[gpui::test]
fn restart_with_keeps_the_job_warning_when_the_agent_idles_or_exits(cx: &mut TestAppContext) {
    for state in ["idle", "exited"] {
        // Both states show the same help. Start each from a working agent so a missed push fails the test.
        let mut app = cx.new_app();
        let (mut helm, cx) = ready_to_restart(&mut app);
        a_becomes(&mut helm, cx, state);
        assert_eq!(name_of(cx, "launcher-source-warning"), None);
        assert_eq!(launch_help(cx).as_deref(), Some(RESTART_HELP), "{state}");
    }
}

/// An idle agent is stopped without asking, by the supervisor's own rule, so the action reads plain "Restart" and the
/// press gives no stop consent. Enter on the first edit still launches immediately using the shown warning, even
/// when Restart was unavailable until that edit. With a listed idle, the restart's `stop_if_running` is false.
#[gpui::test]
fn restart_with_an_idle_agent_asks_no_consent(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(restart_with(cx, "a"));
    a_idles(&mut helm, cx);
    assert_eq!(
        name_of(cx, "launcher-empty-launch-hint").as_deref(),
        Some("Enter on an empty field restarts")
    );
    let action = name_of(cx, "launcher-launch").unwrap_or_default();
    assert!(action.starts_with("Restart "), "{action}");
    assert_eq!(name_of(cx, "launcher-source-warning"), None);
    assert!(restarts(&mut helm, cx).is_empty());
    test_support::click(cx, "launcher-effort-High");
    test_support::keys(cx, "shift-tab");
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-effort-Default"));
    assert_eq!(name_of(cx, "launcher-changed-effort"), None);
    test_support::keys(cx, "enter");
    let [request] = &restarts(&mut helm, cx)[..] else {
        panic!("one restart")
    };
    let body = request.body.as_ref().expect("a body");
    assert!(body["with"].is_object());
    assert!(body["with"]["effort"].is_null());
    assert_eq!(body["stop_if_running"], json!(false));
}

/// Restart with open on a working agent, with a template that sets Low effort on the quick-launch chord. Low
/// differs from the stored High and from [`edit_effort`]'s Medium, so a sent body says which edit it carries.
fn restarting_with_low_effort_template(
    cx: &mut TestAppContext,
) -> (FakeHelm, &mut VisualTestContext) {
    let (helm, cx) = window_with_marked_template(
        cx,
        session("a"),
        TemplateFields {
            effort: Some(Some(LaunchEffortValue::Known(LaunchEffort::Low))),
            ..Default::default()
        },
    );
    assert!(restart_with(cx, "a"));
    assert!(
        name_of(cx, "launcher-source-warning").is_some(),
        "the premise: a restart would stop the working agent"
    );
    (helm, cx)
}

/// Check that `sent` is one restart that stops the working agent and starts it again with `effort`.
fn assert_stops_for(sent: &[FakeCommand], effort: &str) {
    let [restart] = sent else {
        panic!("one press sends one restart, not {}", sent.len());
    };
    let body = restart.body.as_ref().expect("a restart carries a body");
    assert_eq!(body["with"]["effort"], json!(effort));
    assert_eq!(body["stop_if_running"], json!(true));
}

/// A template can turn a refused "Stop and restart" into a ready one while it holds focus. If a key pressed before
/// the user sees that counted, it would stop a working agent for settings never shown (R-MSEN9).
///
/// Specified: focus the action refused for having no edits, and apply a waiting template when the catalog read ends.
/// Space before the repaired frame is shown sends nothing. Space afterwards sends one restart with the template's
/// effort.
#[gpui::test]
fn restart_with_waits_for_the_template_repair_to_be_shown(cx: &mut TestAppContext) {
    let (mut helm, cx) = restarting_with_low_effort_template(cx);
    test_support::click(cx, "launcher-launch");
    assert!(shown_refusal(cx).is_some(), "the premise: nothing edited");
    keys(cx, crate::actions::QUICK_LAUNCH_CHORD);
    test_support::show_next_frame(cx);
    assert_eq!(draft(cx).agent.effort, Some(LaunchEffort::High));
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-launch"));

    // Draw the repaired launch, but don't run the next-frame callbacks before the key.
    answer_catalog(&mut helm, cx, None);
    assert_eq!(draft(cx).agent.effort, Some(LaunchEffort::Low));
    assert_eq!(shown_refusal(cx), None);
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-launch"));
    cx.simulate_keystrokes("space");
    assert!(restarts(&mut helm, cx).is_empty());

    keys(cx, "space");
    assert_stops_for(&restarts(&mut helm, cx), "low");
}

/// Restart with waits for a picked template as New does, and says so in its own words: without the wait it would stop a
/// working agent and start it again without the settings just picked (R-4VP47).
///
/// Specified: with an edit that could restart, and the template picked while the catalog read is out, a press sends no
/// restart and says to wait for the model list. Once the read ends, a press restarts with the template's effort.
#[gpui::test]
fn restart_with_waits_for_a_picked_template(cx: &mut TestAppContext) {
    let (mut helm, cx) = restarting_with_low_effort_template(cx);
    edit_effort(cx);
    assert_eq!(shown_refusal(cx), None, "the premise: Medium could restart");
    keys(cx, crate::actions::QUICK_LAUNCH_CHORD);
    test_support::click(cx, "launcher-launch");
    assert!(any_open(cx), "the launcher stays");
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Restart error. Wait for the model list to load before restarting")
    );
    // Its answer to the catalog read ends the wait.
    assert!(restarts(&mut helm, cx).is_empty());
    assert_eq!(draft(cx).agent.effort, Some(LaunchEffort::Low));
    assert_stops_for(&[pressed(&mut helm, cx)], "low");
}

/// The action can be ready both before and after a template, with the same warning. Only the template itself tells
/// the launch on screen from the one a click would send, so an old button must not send the new settings.
///
/// Specified: with Medium effort chosen and shown, apply the Low template and click the old button before any redraw.
/// Nothing is sent. A fresh press restarts with Low.
#[gpui::test]
fn restart_with_ignores_a_click_on_the_settings_before_a_template(cx: &mut TestAppContext) {
    let (mut helm, cx) = restarting_with_low_effort_template(cx);
    answer_catalog(&mut helm, cx, None);
    edit_effort(cx);
    assert_eq!(shown_refusal(cx), None, "the premise: Medium could launch");
    test_support::show_next_frame(cx);
    let at = test_support::center(cx, "launcher-launch");
    cx.update(|window, cx| {
        crate::templates::quick_launch(window, cx);
        let launcher = super::entry::open_launcher(window, cx).unwrap();
        assert_eq!(
            launcher.read(cx).draft.agent.effort,
            Some(LaunchEffort::Low)
        );
        test_support::click_before_redraw(at, window, cx);
    });
    assert!(restarts(&mut helm, cx).is_empty());
    assert_stops_for(&[pressed(&mut helm, cx)], "low");
}

/// An edited Restart with whose session is held by another operation, with the refused action focused and shown.
/// The test ends the hold itself: a reply from the fake helm would give the launcher time to redraw first.
fn with_held_source(
    cx: &mut TestAppContext,
) -> (FakeHelm, &mut VisualTestContext, Entity<Operations>, OpKey) {
    let (helm, cx) = ready_to_restart(cx);
    let key = OpKey::session("a");
    let operations = cx.update(|_, cx| {
        let operations = crate::session::current_operations(cx).unwrap();
        operations
            .update(cx, |store, cx| store.hold(&key, Work::Stop, cx))
            .unwrap();
        operations
    });
    settle(cx);
    test_support::click(cx, "launcher-launch");
    assert!(
        shown_refusal(cx)
            .unwrap()
            .contains("Wait for the current action on this session to finish")
    );
    test_support::show_next_frame(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-launch"));
    (helm, cx, operations, key)
}

/// A click on a refused button can ask why Restart is unavailable. Even if the same warning
/// stays visible, freeing the session during that click must not turn it into a restart.
#[gpui::test]
fn a_held_restart_cannot_outlast_a_source_refusal(cx: &mut TestAppContext) {
    let (mut helm, cx, operations, key) = with_held_source(cx);
    a_idles(&mut helm, cx);
    assert!(shown_refusal(cx).is_some());
    hold_restart(cx);
    cx.update(|_, cx| operations.update(cx, |store, cx| store.release(&key, cx)));
    test_support::show_next_frame(cx);
    assert_eq!(shown_refusal(cx), None);
    let at = test_support::center(cx, "launcher-launch");
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    settle(cx);
    assert!(restarts(&mut helm, cx).is_empty());
    let body = pressed(&mut helm, cx)
        .body
        .expect("a restart carries a body");
    assert_eq!(body["with"]["effort"], json!("medium"));
}

/// Another operation on the session can end at any moment, with no edit to the launch and no change to the warning.
/// A key aimed at the refused action must not stop the agent because of when that happened.
///
/// Specified: once the operation ends, Enter before the ready action is shown sends nothing, and Enter afterwards
/// sends one restart with the edit.
#[gpui::test]
fn restart_with_waits_until_its_free_source_is_shown(cx: &mut TestAppContext) {
    let (mut helm, cx, operations, key) = with_held_source(cx);
    cx.update(|_, cx| operations.update(cx, |store, cx| store.release(&key, cx)));
    settle(cx);
    assert_eq!(shown_refusal(cx), None);
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-launch"));
    cx.simulate_keystrokes("enter");
    assert!(restarts(&mut helm, cx).is_empty());

    keys(cx, "enter");
    assert_stops_for(&restarts(&mut helm, cx), "medium");
}

/// An idle agent's restart asks for no consent, so a wait tied to the working agent's warning would let an early key
/// through here. The rule covers Restart with whatever the agent is doing (R-XRNS6).
///
/// Specified: with the agent idle and no warning shown, Enter after the operation ends but before the ready action is
/// shown sends nothing. Enter afterwards sends one restart that is not allowed to stop a working agent.
#[gpui::test]
fn restart_with_an_idle_agent_waits_until_its_free_source_is_shown(cx: &mut TestAppContext) {
    let (mut helm, cx, operations, key) = with_held_source(cx);
    a_idles(&mut helm, cx);
    assert_eq!(name_of(cx, "launcher-source-warning"), None);
    assert!(shown_refusal(cx).is_some(), "the premise: still held");
    test_support::show_next_frame(cx);
    cx.update(|_, cx| operations.update(cx, |store, cx| store.release(&key, cx)));
    settle(cx);
    assert_eq!(shown_refusal(cx), None);
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-launch"));
    cx.simulate_keystrokes("enter");
    assert!(restarts(&mut helm, cx).is_empty());

    keys(cx, "enter");
    let [restart] = &restarts(&mut helm, cx)[..] else {
        panic!("one press sends one restart")
    };
    let body = restart.body.as_ref().expect("a restart carries a body");
    assert_eq!(body["with"]["effort"], json!("medium"));
    assert_eq!(body["stop_if_running"], json!(false));
}

/// Enter on a choice reads the footer's current state instead of the button's own copy, so it needs its own check.
/// On the choice already made it completes nothing, and must wait for a freed session like the button does.
///
/// Specified: with focus on the chosen Medium effort, Enter after the operation ends but before the ready action is
/// shown sends nothing, and Enter afterwards sends one restart.
#[gpui::test]
fn restart_with_waits_on_the_chosen_effort_until_its_free_source_is_shown(cx: &mut TestAppContext) {
    const EFFORT: &str = "launcher-effort-Medium";
    let (mut helm, cx, operations, key) = with_held_source(cx);
    tab_to_chip(cx, EFFORT);
    assert_eq!(draft(cx).agent.effort, Some(LaunchEffort::Medium));
    test_support::show_next_frame(cx);
    cx.update(|_, cx| operations.update(cx, |store, cx| store.release(&key, cx)));
    settle(cx);
    assert_eq!(shown_refusal(cx), None);
    assert_eq!(focused_id(cx).as_deref(), Some(EFFORT));
    cx.simulate_keystrokes("enter");
    assert!(restarts(&mut helm, cx).is_empty());

    assert_eq!(focused_id(cx).as_deref(), Some(EFFORT));
    keys(cx, "enter");
    assert_stops_for(&restarts(&mut helm, cx), "medium");
}

/// The click counterpart: the button that showed the refusal can still take a click after the session is free but
/// before a redraw.
///
/// Specified: that click sends nothing, and a fresh press sends one restart.
#[gpui::test]
fn restart_with_ignores_a_click_on_the_busy_source_before_redraw(cx: &mut TestAppContext) {
    let (mut helm, cx, operations, key) = with_held_source(cx);
    let at = test_support::center(cx, "launcher-launch");
    cx.update(|window, cx| {
        operations.update(cx, |store, cx| store.release(&key, cx));
        assert!(operations.read(cx).in_flight(&key).is_none());
        test_support::click_before_redraw(at, window, cx);
    });
    assert!(restarts(&mut helm, cx).is_empty());
    assert_stops_for(&[pressed(&mut helm, cx)], "medium");
}

/// "Restart with never navigates", and a refusal "leaves the dialog and its edits visible with the reason", led by
/// "Restart error." as the old launcher's, while the session's row keeps the same words as a refused plain Restart.
/// Specified: with b opened after the press, a success leaves b open (a navigating restart would have opened a) and the
/// launcher closed; then a refused Restart with brings the launcher back with "Restart error. <words>" and the Medium
/// effort, and the store's line for a is that Restart refusal.
#[gpui::test]
fn restart_with_settles_as_plain_restart_does(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(restart_with(cx, "a"));
    edit_effort(cx);
    let restart = pressed(&mut helm, cx);
    cx.update(|_, cx| local_state::select("b", cx));
    settle(cx);
    helm.reply(restart.id, 200, None);
    settle(cx);
    assert!(!any_open(cx), "a success closes the launcher for good");
    assert_eq!(
        cx.update(|_, cx| local_state::selected(cx)).as_deref(),
        Some("b")
    );
    cx.update(|_, cx| local_state::select("a", cx));
    settle(cx);

    assert!(restart_with(cx, "a"));
    edit_effort(cx);
    let restart = pressed(&mut helm, cx);
    helm.reply(restart.id, 409, Some(json!("a's host is unreachable")));
    settle(cx);
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Restart error. a's host is unreachable")
    );
    assert_eq!(draft(cx).agent.effort, Some(LaunchEffort::Medium));
    let line = cx.update(|_, cx| outcome::current_line("a", cx));
    let line = line.expect("the session's row has a line");
    assert_eq!(line.work, Work::Restart);
}

/// R-BQP53: Restart with brings an interrupted session back as plain Restart does, so the card saying that its agent was
/// ended goes on the reply too. Before, it stayed until the next listing, and its Restart could be pressed again on a
/// session that was already running. Specified: the reply takes the card down while the list still says interrupted.
#[gpui::test]
fn restart_with_takes_the_recovery_card_down_on_its_reply(cx: &mut TestAppContext) {
    assert!(!card_after_restart_with(cx, json!({})));
}

/// See [`restart_with_takes_the_recovery_card_down_on_its_reply`]: without a terminal there is still something to
/// recover from, so a reply that reports none keeps the card.
#[gpui::test]
fn restart_with_keeps_the_recovery_card_while_the_terminal_is_missing(cx: &mut TestAppContext) {
    assert!(card_after_restart_with(
        cx,
        json!({"terminal_missing": true})
    ));
}

/// Restart with the open, interrupted `a`, answer it with `reply`, and return whether the recovery card still shows
/// while the list says interrupted.
fn card_after_restart_with(cx: &mut TestAppContext, reply: Value) -> bool {
    const CARD: &str = "session-interrupted-card";
    let (mut helm, cx) = window_with(cx, Some("a"));
    a_becomes(&mut helm, cx, "interrupted");
    assert!(has_node(cx, CARD), "the premise: the card shows");
    assert!(restart_with(cx, "a"));
    edit_effort(cx);
    let restart = pressed(&mut helm, cx);
    helm.reply(restart.id, 200, Some(reply));
    settle(cx);
    cx.update(|_, cx| {
        assert!(
            !crate::session_list::restart::in_flight("a", cx),
            "the reply was handled"
        );
        let store = crate::session::current_store(cx).unwrap();
        let a = store
            .read(cx)
            .collections()
            .get::<farhelm_proto::ui_channel::SessionRow>("a");
        assert_eq!(
            a.unwrap().info.status,
            farhelm_proto::SessionStatus::Interrupted,
            "the premise: the list has not caught up"
        );
    });
    has_node(cx, CARD)
}

/// R-F8ZQN: the YOLO question offers "Restart guarded instead" for Restart with "only when the resulting draft
/// still differs from the stored launch"; a guarded restart equal to the stored launch would have nothing to send (the
/// old `restart_guarded_changes`). Specified: Restart with of a guarded Codex launch switched to YOLO would return to
/// the stored launch on the guarded answer, so it is not offered; of the fixture's YOLO launch, guarded changes it.
#[test]
fn restart_with_offers_guarded_only_when_it_changes_the_launch() {
    let info = |permissions: &str| -> SessionInfo {
        let mut value = crate::test_support::session_entry("a").value;
        value["launch"]["selection"]["permissions"] = json!(permissions);
        serde_json::from_value(value).expect("a session")
    };
    let mut back_to_stored =
        LaunchDraft::restart_with("a", &info("guarded"), Some(9)).expect("offered");
    back_to_stored.choose_permissions(Some(LaunchPermission::Yolo));
    assert!(!back_to_stored.guarded_still_changes());
    back_to_stored.edit_conversation("named-thread".into());
    assert!(
        back_to_stored.guarded_still_changes(),
        "a named conversation is a change a guarded restart keeps"
    );
    let from_yolo = LaunchDraft::restart_with("a", &info("yolo"), Some(9)).expect("offered");
    assert!(from_yolo.guarded_still_changes());
    let new = LaunchDraft::new(Some(1), "~".into(), None);
    assert!(
        new.guarded_still_changes(),
        "every other mode starts something new"
    );
}

/// A host that asks before YOLO launches refuses the Restart with until the user answers, and that question is the
/// launcher's, not a failed Restart on the session's row (the old "with YOLO cancellation leaves no source failure"
/// cases). Specified: a YOLO refusal of a Restart with of a brings the launcher back asking, and the store holds no line
/// for a.
#[gpui::test]
fn the_yolo_question_of_a_restart_with_leaves_no_failure_on_the_session(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(restart_with(cx, "a"));
    edit_effort(cx);
    let restart = pressed(&mut helm, cx);
    helm.reply_marked(
        restart.id,
        409,
        vec![crate::operations::HelmMarker::YoloConfirmation],
        Some(json!("YOLO launches on host9 need --yolo")),
    );
    settle(cx);
    assert!(
        test_support::frame(cx)
            .iter()
            .any(|node| node.element_id.as_deref() == Some("prompt-cancel")),
        "the premise: the launcher asks the question"
    );
    assert_eq!(cx.update(|_, cx| outcome::current_line("a", cx)), None);
}

/// Restart with's button changes its name as the agent starts and stops working (R-V600X), so advice that kept the name
/// it had at the answer would soon name a button that is gone. Specified: with a idle, an answer that went stale asks
/// for another press of Restart; once a is listed as running, the same line asks for "Stop and restart", in quotes, since
/// "Press Stop and restart again" would read as two things to do.
#[gpui::test]
fn a_stale_yolo_answer_names_the_button_as_it_is_now(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(restart_with(cx, "a"));
    edit_effort(cx);
    a_idles(&mut helm, cx);
    let refused = pressed(&mut helm, cx);
    refuse_for_yolo(&mut helm, cx, refused.id);
    reinstall_the_sources_host(&mut helm, cx);
    test_support::click(cx, "prompt-alternative-1");
    settle(cx);
    for (state, button, named) in [
        ("idle", "Restart", "Restart"),
        ("running", "Stop and restart", "\"Stop and restart\""),
    ] {
        a_becomes(&mut helm, cx, state);
        let action = name_of(cx, "launcher-launch").unwrap_or_default();
        assert!(
            action.starts_with(&format!("{button} ")),
            "the premise: {action}"
        );
        let said = name_of(cx, "launcher-refusal").unwrap_or_default();
        assert!(
            said.ends_with(&format!("Press {named} again to confirm.")),
            "{state}: {said}"
        );
    }
}

/// Adding `{conversation}` to the start command is forbidden. Adding it again to the resume command duplicates
/// a required argument. Hover and press must explain which mistake to fix and leave the edit and session alone.
#[gpui::test]
fn restart_with_explains_each_command_mistake_before_stopping(cx: &mut TestAppContext) {
    for (field, reason) in [
        (
            "launcher-command",
            "Command must not contain {conversation}",
        ),
        (
            "launcher-resume-command",
            "Resume command must contain {conversation} only once",
        ),
    ] {
        let mut app = cx.new_app();
        let (mut helm, cx) = window_with(&mut app, Some("a"));
        assert!(restart_with(cx, "e"));
        assert_eq!(draft(cx).command_launch().unwrap().validate(), Ok(()));
        click_in_body(cx, field);
        assert!(focus_in(cx, field));
        keys(cx, "end");
        cx.simulate_input(" {conversation}");
        settle(cx);
        let edited = draft(cx).command;
        assert_eq!(launch_help(cx).as_deref(), Some(reason));
        test_support::click(cx, "launcher-launch");
        assert_eq!(shown_refusal(cx), Some(format!("Restart error. {reason}")));
        assert_eq!(draft(cx).command, edited);
        assert!(restarts(&mut helm, cx).is_empty());
    }
}

/// The command tab marks its edits too, with the old bare "● Changed", and Restart with of a resumable session is
/// offered (no greyed reason). Specified: `restart_with_unavailable` says nothing for e, a resumable command launch;
/// Restart with of e marks nothing until its command is edited, then marks the command and nothing else; an edited
/// resume command then marks the resume command too, and a changed YOLO answer the answer; Restart sends all three
/// edits (restart-with.spec's "restart with edits a command launch's command, resume command and YOLO answer").
#[gpui::test]
fn restart_with_marks_an_edited_command(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert_eq!(cx.update(|_, cx| restart_with_unavailable("e", cx)), None);
    assert!(restart_with(cx, "e"));
    assert_eq!(name_of(cx, "launcher-changed-command"), None, "the premise");
    edit_draft(cx, |draft| {
        draft.edit_command("make watch --fast {farhelm_args}".into())
    });
    assert_eq!(
        name_of(cx, "launcher-changed-command").as_deref(),
        Some("● Changed")
    );
    assert_eq!(name_of(cx, "launcher-changed-resume"), None);
    assert_eq!(name_of(cx, "launcher-changed-yolo"), None);
    // The resume command and the YOLO answer are marked as they are edited, each on its own.
    edit_draft(cx, |draft| {
        draft.edit_command_resume("make watch --fast --resume {conversation} {farhelm_args}".into())
    });
    assert_eq!(
        name_of(cx, "launcher-changed-resume").as_deref(),
        Some("● Changed")
    );
    assert_eq!(name_of(cx, "launcher-changed-yolo"), None);
    edit_draft(cx, |draft| draft.choose_command_yolo(true));
    assert_eq!(
        name_of(cx, "launcher-changed-yolo").as_deref(),
        Some("● Changed")
    );
    let body = pressed(&mut helm, cx).body.expect("a body");
    let sent = &body["with_command"];
    assert_eq!(
        (&sent["command"], &sent["resume"], &sent["yolo"]),
        (
            &json!("make watch --fast {farhelm_args}"),
            &json!("make watch --fast --resume {conversation} {farhelm_args}"),
            &json!(true)
        ),
        "the three edits are sent whole: {body}"
    );
}

// ---- Stored command values shown escaped ---------------------------------------------------------------------------

/// `e`'s stored command and resume command for the escaped-display tests: an invisible character in each, a doubled
/// space and trailing spaces (the bytes most easily lost to a trim), which must all reach the helm exactly as stored.
const RAW_COMMAND: &str = "make\u{200b}  watch {farhelm_args}  ";
const RAW_RESUME: &str = "make\u{202e} watch --resume {conversation} {farhelm_args}  ";

/// The helm lists `e` idle (so Restart with asks no consent) with [`RAW_COMMAND`] and [`RAW_RESUME`] as its stored
/// command launch, keeping its recorded install.
fn e_stores_invisible_characters(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    let e = session("e")
        .host(9)
        .title("fix login")
        .unmanaged()
        .not_launched_as_checkout()
        .status(json!({"state": "idle"}))
        .launch(json!({
            "kind": "command",
            "command": RAW_COMMAND,
            "yolo": false,
            "agent": "codex",
            "resume": RAW_RESUME,
        }));
    let mut changes = change(listing_meta(&["a", "b", "c", "d"], 5, false), &[e], &[]);
    changes.upsert[0].value["host_identity"] = json!("identity9");
    helm.push(changes);
    settle(cx);
}

/// Restart with shows a stored command line and resume command holding invisible characters escaped and read-only,
/// each with its own Clear (the old launcher's Clear agent command and Clear resume command), so a stored command that
/// came from elsewhere cannot hide what it runs. Both fields show their `<U+…>` spellings and refuse typing until Clear.
/// Typing the same command after Clear keeps its spelling editable and preserves its original bytes on later edits.
#[gpui::test]
fn restart_with_shows_stored_command_values_escaped(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    e_stores_invisible_characters(&mut helm, cx);
    assert!(restart_with(cx, "e"));
    super::view_tests::escaped_until_cleared(
        cx,
        "launcher-command",
        "launcher-clear-command",
        "make<U+200B>  watch {farhelm_args}  ",
        |launcher| &launcher.command,
    );
    super::view_tests::escaped_until_cleared(
        cx,
        "launcher-resume-command",
        "launcher-clear-resume",
        "make<U+202E> watch --resume {conversation} {farhelm_args}  ",
        |launcher| &launcher.resume,
    );
    click_in_body(cx, "launcher-command");
    assert!(super::view_tests::read(cx, |launcher, window, cx| launcher
        .command
        .focus_handle(cx)
        .is_focused(window)));
    test_support::keys(cx, "end backspace");
    cx.simulate_input(RAW_COMMAND);
    settle(cx);
    assert_eq!(
        cx.update(|_, cx| {
            let launcher =
                layers::last_opened::<super::view::Launcher>(cx).expect("a launcher is open");
            launcher.read(cx).command.text(cx).to_string()
        }),
        "make<U+200B>  watch {farhelm_args}  ",
        "typed back in, the stored command is spelled out again"
    );
    assert!(cx.debug_bounds("launcher-clear-command").is_none());
    test_support::keys(cx, "end x");
    assert_eq!(
        super::view_tests::draft(cx).command.command,
        format!("{RAW_COMMAND}x")
    );
    test_support::keys(cx, "backspace");
    assert_eq!(super::view_tests::draft(cx).command.command, RAW_COMMAND);
}

/// What is shown escaped is still sent as stored (restart-with.spec's "restart with preserves raw command bytes for a
/// YOLO-only edit"): the escaped spelling never reaches the draft. Specified: with only the YOLO assertion changed, the
/// restart carries the command and resume command byte for byte as stored.
#[gpui::test]
fn restart_with_sends_stored_command_bytes_for_a_yolo_only_edit(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    e_stores_invisible_characters(&mut helm, cx);
    assert!(restart_with(cx, "e"));
    test_support::click(cx, "launcher-yolo-Yes (YOLO)");
    let body = pressed(&mut helm, cx)
        .body
        .expect("a restart carries a body");
    assert_eq!(
        body["with_command"]["yolo"],
        json!(true),
        "the premise: the edit went out"
    );
    assert_eq!(
        body["with_command"]["command"],
        json!(RAW_COMMAND),
        "{body}"
    );
    assert_eq!(body["with_command"]["resume"], json!(RAW_RESUME), "{body}");
}

/// The other half of restart-with.spec's raw-bytes case ("beside an edited command"): replacing the command leaves the
/// untouched resume command as stored. Specified: Clear agent command, a new command typed, Restart pressed: the
/// restart carries the new command and the stored resume command byte for byte.
#[gpui::test]
fn restart_with_sends_the_stored_resume_beside_an_edited_command(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    e_stores_invisible_characters(&mut helm, cx);
    assert!(restart_with(cx, "e"));
    test_support::click(cx, "launcher-clear-command");
    click_in_body(cx, "launcher-command");
    test_support::keys(cx, "r u n space { f a r h e l m _ a r g s }");
    let body = pressed(&mut helm, cx)
        .body
        .expect("a restart carries a body");
    assert_eq!(
        body["with_command"]["command"],
        json!("run {farhelm_args}"),
        "{body}"
    );
    assert_eq!(body["with_command"]["resume"], json!(RAW_RESUME), "{body}");
}

// ---- Stored agent launches, refusals and the YOLO question's answers ------------------------------------------------

/// Publish the row the helm selected after Rename and Restart raced. The GUI receives the result of that
/// comparison, so the title and the launch may legitimately come from different replies.
fn renamed_launch(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    order: farhelm_proto::LaunchOrder,
    permission: &str,
    model: &str,
) {
    let a = session("a").host(9).launch(json!({
        "kind": "agent",
        "selection": {"harness": "codex", "model": model, "permissions": permission},
        "start": ["codex", "{farhelm_args}"],
        "resume": ["codex", "resume", "{conversation}", "{farhelm_args}"],
    }));
    let mut changes = change(listing_meta(&["a", "b", "c", "d"], 5, false), &[a], &[]);
    let row = &mut changes.upsert[0].value;
    row["host_identity"] = json!("identity9");
    row["title"] = json!("Renamed");
    row["launch_order"] = json!(order);
    helm.push(changes);
    settle(cx);
}

/// A delayed Rename must neither reoffer YOLO after a Guarded restart nor suggest Guarded after the opposite
/// change. If the helm cannot order the launches, each entry waits. Once open, the choices belong to the user.
#[gpui::test]
fn disputed_launch_waits_then_copies_the_resolved_settings_once(cx: &mut TestAppContext) {
    use crate::session_list::availability::{SessionAction, SessionAvailability};
    use farhelm_proto::LaunchOrder;
    type Open = fn(&str, &mut gpui::Window, &mut gpui::App) -> bool;
    for (action, open) in [
        (SessionAction::Clone, super::entry::open_clone as Open),
        (SessionAction::ReplaceWith, super::entry::open_replace_with),
        (SessionAction::RestartWith, open_restart_with),
    ] {
        for (old, new, expected) in [
            ("yolo", "guarded", LaunchPermission::Guarded),
            ("guarded", "yolo", LaunchPermission::Yolo),
        ] {
            let (mut helm, cx) = window_with(cx, Some("a"));
            renamed_launch(&mut helm, cx, LaunchOrder::Disputed(Some(1)), old, "gpt-5");
            let offer = cx.update(|_, cx| {
                SessionAvailability::for_live_dispatch("a", cx)
                    .unwrap()
                    .get(action)
            });
            assert!(!offer.is_available(), "{action:?}");
            let reason = if action == SessionAction::RestartWith {
                cx.update(|_, cx| {
                    restart_with_unavailable("a", cx)
                        .unwrap()
                        .accessible_name()
                        .to_string()
                })
            } else {
                offer.reason().unwrap().to_owned()
            };
            assert!(
                reason.contains("conflicting launch settings"),
                "{action:?}: {reason}"
            );
            assert!(!cx.update(|window, cx| open("a", window, cx)), "{action:?}");

            renamed_launch(&mut helm, cx, LaunchOrder::Known(2), new, "gpt-6-astra");
            assert!(cx.update(|window, cx| open("a", window, cx)), "{action:?}");
            settle(cx);
            let check = |cx: &mut VisualTestContext| {
                let agent = draft(cx).agent;
                assert_eq!(agent.permissions, Some(expected), "{action:?}");
                assert_eq!(agent.model.as_deref(), Some("gpt-6-astra"), "{action:?}");
            };
            check(cx);
            renamed_launch(&mut helm, cx, LaunchOrder::Known(3), old, "gpt-5");
            check(cx);
        }
    }
}

/// The helm lists `a` idle (so Restart with asks no consent) as an agent launch of `selection` with a stored resume
/// command, keeping its recorded install, so Restart with edits that selection.
fn a_stores(helm: &mut FakeHelm, cx: &mut VisualTestContext, selection: Value) {
    let a = session("a")
        .host(9)
        .status(json!({"state": "idle"}))
        .launch(json!({
            "kind": "agent",
            "selection": selection,
            "start": ["agent", "{farhelm_args}"],
            "resume": ["agent", "resume", "{conversation}", "{farhelm_args}"],
        }));
    let mut changes = change(listing_meta(&["a", "b", "c", "d"], 5, false), &[a], &[]);
    changes.upsert[0].value["host_identity"] = json!("identity9");
    helm.push(changes);
    settle(cx);
}

/// Whether a fresh frame paints `shown`, a host value's escaped spelling, inside its own direction isolate within the
/// element `id`, as every host value in a sentence is drawn (`host_text`), so its hidden characters cannot reorder the
/// words around it. Scoped to the element because the same host words can be painted elsewhere in the window: a refused
/// restart's words are also on the session's row and in its header.
fn paints_isolated_in(cx: &mut VisualTestContext, id: &str, shown: &str) -> bool {
    crate::session_list::host_rail::tests::texts_within(&test_support::frame(cx), id)
        .iter()
        .any(|text| crate::host_text::tests::paints_isolated(&text.text, shown))
}

/// The one restart `helm` received since the last look, with no host write beside it.
fn one_restart_and_no_host_write(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> Value {
    cx.run_until_parked();
    let commands = helm.commands();
    assert!(
        !commands
            .iter()
            .any(|command| command.path.ends_with("yolo-without-asking")),
        "no answer here writes the host setting"
    );
    let restarts: Vec<_> = commands
        .iter()
        .filter(|command| command.path.ends_with("/restart"))
        .collect();
    let [restart] = &restarts[..] else {
        panic!("one restart, not {}", restarts.len());
    };
    restart.body.clone().expect("a restart carries a body")
}

/// Restart with treats an older Codex session with no recorded mode as YOLO.
/// Guarded is an edit that resends the existing model and effort with the
/// new permission.
#[gpui::test]
fn guarded_over_an_older_launch_with_no_permission_is_an_edit(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    a_stores(
        &mut helm,
        cx,
        json!({"harness": "codex", "model": "gpt-6-astra", "effort": "high", "permissions": null}),
    );
    assert!(restart_with(cx, "a"));
    assert_eq!(
        draft(cx).agent.permissions,
        Some(LaunchPermission::Yolo),
        "premise: the missing permission is shown as YOLO"
    );
    test_support::click(cx, "launcher-permissions-Guarded");
    assert_eq!(
        name_of(cx, "launcher-changed-permissions").as_deref(),
        Some("● Changed · was YOLO")
    );
    let body = pressed(&mut helm, cx).body.expect("a body");
    assert_eq!(
        (
            &body["with"]["model"],
            &body["with"]["effort"],
            &body["with"]["permissions"]
        ),
        (&json!("gpt-6-astra"), &json!("high"), &json!("guarded"))
    );
}

/// What the marker under `field` of the open launcher says, if it is drawn.
fn changed(cx: &mut VisualTestContext, field: &str) -> Option<String> {
    name_of(cx, &format!("launcher-changed-{field}"))
}

/// A wrapper runs before the agent on every restart, so an edit to it must show like any other (R-RXD4A), and the mark
/// must agree with the main button on what an edit is. Specified, for a, stored with the wrapper `nice -n 5`: nothing is
/// marked as Restart with opens; another number marks the wrapper alone; more spaces between the stored words mark
/// nothing; a wrapper that doesn't parse and a cleared one are marked; the stored text typed back takes the mark away.
#[gpui::test]
fn restart_with_marks_an_edited_wrapper(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    a_stores(
        &mut helm,
        cx,
        json!({"harness": "codex", "model": "gpt-5", "effort": "high", "permissions": "yolo",
               "wrapper_prefix": ["nice", "-n", "5"]}),
    );
    assert!(restart_with(cx, "a"));
    click_in_body(cx, "launcher-more-options");
    assert!(
        test_support::drawn(cx, "launcher-wrapper-row"),
        "the premise: the wrapper's editor is open"
    );
    assert_eq!(draft(cx).agent.wrapper, "nice -n 5");
    assert_eq!(changed(cx, "wrapper"), None);
    for (typed, marked) in [
        ("nice -n 6", true),
        ("nice  -n   5", false),
        ("nice -n '5", true),
        ("", true),
        ("nice -n 5", false),
    ] {
        edit_draft(cx, |draft| draft.edit_wrapper(typed.into()));
        let expected = marked.then_some("● Changed");
        assert_eq!(changed(cx, "wrapper").as_deref(), expected, "{typed:?}");
        for other in ["model", "effort", "permissions"] {
            assert_eq!(changed(cx, other), None, "{typed:?}: {other}");
        }
    }
}

/// Custom flags decide what the agent may do unasked, and the permission mode's own mark can't show an edit to them,
/// since the mode stays Custom. Specified, for a, stored with Custom and `--sandbox 'read only'`: nothing is marked as
/// Restart with opens; other flags mark the flags and not the permission; flags that don't parse are marked; the stored
/// flags in another quoting take the mark away. With another permission chosen the flags' editor goes, and its mark too.
#[gpui::test]
fn restart_with_marks_edited_custom_flags(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    a_stores(
        &mut helm,
        cx,
        json!({"harness": "codex", "model": "gpt-5", "effort": "high", "permissions": "custom",
               "permission_flags": ["--sandbox", "read only"]}),
    );
    assert!(restart_with(cx, "a"));
    assert!(has_node(cx, "launcher-flags"), "the premise: Custom");
    assert_eq!(changed(cx, "flags"), None);
    for (typed, marked) in [
        ("--sandbox workspace-write", true),
        ("--sandbox 'read only", true),
        ("--sandbox \"read only\"", false),
    ] {
        edit_draft(cx, |draft| draft.edit_permission_flags(typed.into()));
        let expected = marked.then_some("● Changed");
        assert_eq!(changed(cx, "flags").as_deref(), expected, "{typed:?}");
        assert_eq!(changed(cx, "permissions"), None, "{typed:?}");
    }
    edit_draft(cx, |draft| {
        draft.edit_permission_flags("--sandbox workspace-write".into());
        draft.choose_permissions(Some(LaunchPermission::Guarded));
    });
    assert_eq!(changed(cx, "flags"), None);
    assert!(changed(cx, "permissions").is_some());
}

/// A session keeps a wrapper stored before today's limits (R-NQHRB), and calling it changed would blame the user for an
/// edit nobody made. Specified: with a stored wrapper of 257 words, one over the limit, Restart with shows the wrapper's
/// error and no mark; one more word marks it.
#[gpui::test]
fn restart_with_leaves_an_untouched_oversized_wrapper_unmarked(cx: &mut TestAppContext) {
    let words = vec!["w"; farhelm_proto::WRAPPER_PREFIX_MAX_WORDS + 1];
    let (mut helm, cx) = window_with(cx, Some("a"));
    a_stores(
        &mut helm,
        cx,
        json!({"harness": "codex", "model": "gpt-5", "effort": "high", "permissions": "yolo",
               "wrapper_prefix": words}),
    );
    assert!(restart_with(cx, "a"));
    assert!(
        has_node(cx, "launcher-wrapper-error"),
        "the premise: the stored wrapper is over the limit"
    );
    assert_eq!(changed(cx, "wrapper"), None);
    edit_draft(cx, |draft| {
        draft.edit_wrapper(format!("{} w", words.join(" ")))
    });
    assert_eq!(changed(cx, "wrapper").as_deref(), Some("● Changed"));
}

/// A launch stored with neither has nothing to compare unreadable text with, and such text must not pass for the missing
/// value (R-RXD4A). Specified, for a, stored as YOLO without a wrapper: nothing is marked as Restart with opens; a
/// wrapper with an unmatched quote is marked, and clearing it takes the mark away; choosing Custom marks the permission
/// and not the empty flags field, and flags with an unmatched quote are marked.
#[gpui::test]
fn restart_with_marks_unreadable_text_where_nothing_was_stored(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    a_stores(
        &mut helm,
        cx,
        json!({"harness": "codex", "model": "gpt-5", "effort": "high", "permissions": "yolo"}),
    );
    assert!(restart_with(cx, "a"));
    click_in_body(cx, "launcher-more-options");
    assert!(has_node(cx, "launcher-wrapper"), "the premise");
    assert_eq!(changed(cx, "wrapper"), None);
    edit_draft(cx, |draft| draft.edit_wrapper("nice -n '5".into()));
    assert_eq!(changed(cx, "wrapper").as_deref(), Some("● Changed"));
    edit_draft(cx, |draft| {
        draft.edit_wrapper(String::new());
        draft.choose_permissions(Some(LaunchPermission::Custom));
    });
    assert!(has_node(cx, "launcher-flags"), "the premise: Custom");
    assert_eq!(changed(cx, "wrapper"), None);
    assert!(changed(cx, "permissions").is_some());
    assert_eq!(changed(cx, "flags"), None);
    edit_draft(cx, |draft| {
        draft.edit_permission_flags("--sandbox 'read only".into())
    });
    assert_eq!(changed(cx, "flags").as_deref(), Some("● Changed"));
}

/// A stored wrapper is shown as its words joined with spaces, so a word that holds a space reads back as two. Nobody
/// edited it, whatever it parses to now. Specified: with `["nice -n", "5"]` stored, Restart with opens without a mark.
#[gpui::test]
fn restart_with_leaves_an_untouched_wrapper_word_with_a_space_unmarked(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    a_stores(
        &mut helm,
        cx,
        json!({"harness": "codex", "model": "gpt-5", "effort": "high", "permissions": "yolo",
               "wrapper_prefix": ["nice -n", "5"]}),
    );
    assert!(restart_with(cx, "a"));
    click_in_body(cx, "launcher-more-options");
    assert!(
        has_node(cx, "launcher-wrapper-row"),
        "the premise: the wrapper is shown"
    );
    assert_eq!(draft(cx).agent.wrapper, "nice -n 5");
    assert_eq!(changed(cx, "wrapper"), None);
}

/// Only Restart with has a stored launch to compare with. Specified: New, with a wrapper and Custom flags typed, marks
/// neither.
#[gpui::test]
fn new_marks_no_wrapper_or_flags(cx: &mut TestAppContext) {
    let mut typed = LaunchDraft::new(Some(1), "~".into(), None);
    typed.choose_harness(LaunchHarness::Codex, None, None);
    typed.choose_permissions(Some(LaunchPermission::Custom));
    typed.edit_permission_flags("--sandbox workspace-write".into());
    typed.edit_wrapper("nice -n 6".into());
    let (_helm, cx) = super::view_tests::launcher_with_hosts(cx, typed, fixture_hosts(&[0]));
    click_in_body(cx, "launcher-more-options");
    assert!(has_node(cx, "launcher-wrapper") && has_node(cx, "launcher-flags"));
    assert_eq!((changed(cx, "wrapper"), changed(cx, "flags")), (None, None));
}

/// An omitted permission is compared by the mode it ran with, not as a mode of its own: an OMP launch stored with none
/// ran YOLO, so YOLO chosen again after another mode is no edit (restart-with.spec's "restart with compares an older
/// omitted permission by its effective mode"). Specified: a stores OMP with nothing chosen; it shows YOLO; Approve
/// marks the permission; YOLO again takes the marker away, and a press sends nothing, refused as unchanged.
#[gpui::test]
fn an_omitted_permission_is_compared_by_the_mode_it_ran_with(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    a_stores(
        &mut helm,
        cx,
        json!({"harness": "omp", "model": null, "effort": null, "permissions": null}),
    );
    assert!(restart_with(cx, "a"));
    assert_eq!(
        draft(cx).agent.permissions,
        Some(LaunchPermission::Yolo),
        "the premise: shown as the YOLO it ran with"
    );
    test_support::click(cx, "launcher-permissions-Approve");
    assert!(name_of(cx, "launcher-changed-permissions").is_some());
    test_support::click(cx, "launcher-permissions-YOLO");
    assert_eq!(name_of(cx, "launcher-changed-permissions"), None);
    restarts(&mut helm, cx);
    test_support::click(cx, "launcher-launch");
    assert!(
        restarts(&mut helm, cx).is_empty(),
        "an unchanged launch has nothing to restart with"
    );
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Restart error. Change a setting before restarting"),
        "refused as unchanged"
    );
}

/// The old model in a changed marker is the host's text, so a hidden character in it is spelled out
/// (restart-with.spec's "restart with escapes the old model in its changed marker"). Specified: a stores Codex with the
/// model `gpt\u{202e}5x`; choosing the default model marks "● Changed · was gpt<U+202E>5x", the old model painted
/// inside its own direction isolate.
#[gpui::test]
fn the_changed_marker_spells_out_the_old_models_hidden_characters(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    a_stores(
        &mut helm,
        cx,
        json!({"harness": "codex", "model": "gpt\u{202e}5x", "effort": null, "permissions": "guarded"}),
    );
    assert!(restart_with(cx, "a"));
    edit_draft(cx, LaunchDraft::choose_default_model);
    assert_eq!(
        name_of(cx, "launcher-changed-model").as_deref(),
        Some("● Changed · was gpt<U+202E>5x")
    );
    assert!(
        paints_isolated_in(cx, "launcher-changed-model", "gpt<U+202E>5x"),
        "the old model is drawn in its own isolate"
    );
}

/// The helm's refusal can quote a peer's hidden characters, which Restart with spells out beside its action, the
/// launcher staying open with the edit (restart-with.spec's "Restart with escapes and isolates peer refusal text").
/// Specified: a refusal "refused \u{202e}host\u{200b}" reads "Restart error. refused <U+202E>host<U+200B>", the helm's
/// words painted inside their own direction isolate.
#[gpui::test]
fn a_restart_refusal_spells_out_hidden_characters(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(restart_with(cx, "a"));
    edit_effort(cx);
    let restart = pressed(&mut helm, cx);
    helm.reply(restart.id, 400, Some(json!("refused \u{202e}host\u{200b}")));
    settle(cx);
    assert!(any_open(cx), "the launcher came back");
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Restart error. refused <U+202E>host<U+200B>")
    );
    assert!(
        paints_isolated_in(cx, "launcher-refusal", "refused <U+202E>host<U+200B>"),
        "the helm's words are drawn in their own isolate"
    );
}

/// Work can start while the user reads the YOLO question. The warning then needs to say the restart will
/// stop work, while the answers must still describe a restart of this session in both states.
#[gpui::test]
fn restart_with_keeps_restart_answers_when_work_starts(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(restart_with(cx, "a"));
    edit_effort(cx);
    a_idles(&mut helm, cx);
    let first = pressed(&mut helm, cx);
    refuse_for_yolo(&mut helm, cx, first.id);
    let answers = |cx: &mut VisualTestContext| {
        super::yolo_tests::assert_yolo_answers(
            cx,
            "Restart",
            (
                "Restart guarded instead",
                "Restart this session in guarded mode instead, where the agent's own safety checks stay on",
            ),
            (
                "Restart YOLO session anyway",
                "Restart the session in YOLO mode, where the agent acts without asking",
            ),
        );
    };
    assert_eq!(name_of(cx, "launcher-source-warning"), None);
    answers(cx);
    a_becomes(&mut helm, cx, "running");
    assert_eq!(
        name_of(cx, "launcher-source-warning").as_deref(),
        Some("The agent is working. This action stops it before restarting.")
    );
    answers(cx);
}

/// Restart with asks the YOLO question as New does, and its one-time answer sends the same restart again with consent
/// (restart-with.spec's "a YOLO restart-with requires confirmation inside the dialog"). Specified: after a YOLO refusal
/// of an edited Restart with of a, "Restart YOLO session anyway" sends one restart with the same `with` and stop consent,
/// and `confirm_yolo` set.
#[gpui::test]
fn the_one_time_yolo_answer_resends_the_restart(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(restart_with(cx, "a"));
    edit_effort(cx);
    let first = pressed(&mut helm, cx);
    refuse_for_yolo(&mut helm, cx, first.id);
    test_support::click(cx, "prompt-confirm");
    let retry = one_restart_and_no_host_write(&mut helm, cx);
    let first = first.body.expect("a body");
    assert_eq!(retry["confirm_yolo"], json!(true));
    assert_eq!(retry["with"], first["with"]);
    assert_eq!(retry["stop_if_running"], first["stop_if_running"]);
}

/// With YOLO shown, the question's guarded answer restarts with the edit made guarded, without consent or a host write
/// (restart-with.spec's "restart with can answer the YOLO question by restarting guarded"). Specified: Medium effort
/// chosen on a, whose stored launch is YOLO, refused for YOLO: "Restart guarded instead" sends one restart with
/// Medium and Guarded and no `confirm_yolo`.
#[gpui::test]
fn the_guarded_answer_restarts_guarded(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(restart_with(cx, "a"));
    edit_effort(cx);
    let first = pressed(&mut helm, cx);
    refuse_for_yolo(&mut helm, cx, first.id);
    assert_eq!(
        name_of(cx, "prompt-alternative-0").as_deref(),
        Some("Restart guarded instead")
    );
    test_support::click(cx, "prompt-alternative-0");
    let retry = one_restart_and_no_host_write(&mut helm, cx);
    assert_eq!(retry["confirm_yolo"], json!(false));
    assert_eq!(
        (&retry["with"]["effort"], &retry["with"]["permissions"]),
        (&json!("medium"), &json!("guarded"))
    );
}

/// The guarded answer both edits the launch and sends it, so a template picked while the question is open must not be
/// lost without a word, nor turn YOLO back on afterwards (R-4VP47).
///
/// Specified: with the question open and the model list being read again after a failure, the Low template is picked
/// and the guarded answer given. Nothing is sent, the form is Guarded with its own Medium effort, and the launcher says
/// that the template was not applied. The next press restarts with exactly that.
#[gpui::test]
fn the_guarded_answer_drops_a_waiting_template_and_sends_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx) = restarting_with_low_effort_template(cx);
    edit_effort(cx);
    let first = pressed(&mut helm, cx);
    refuse_for_yolo(&mut helm, cx, first.id);
    super::view_tests::click_in_body(cx, "launcher-catalog-retry");
    keys(cx, crate::actions::QUICK_LAUNCH_CHORD);
    assert_eq!(
        name_of(cx, "prompt-alternative-0").as_deref(),
        Some("Restart guarded instead"),
        "the premise: the question is still open"
    );
    test_support::click(cx, "prompt-alternative-0");
    assert!(any_open(cx), "the launcher stays");
    assert_eq!(
        name_of(cx, "launcher-note").as_deref(),
        Some("Template not applied because you changed the setup.")
    );
    assert!(restarts(&mut helm, cx).is_empty());
    let restart = pressed(&mut helm, cx);
    let body = restart.body.expect("a restart carries a body");
    assert_eq!(
        (&body["with"]["effort"], &body["with"]["permissions"]),
        (&json!("medium"), &json!("guarded"))
    );
}

/// A command restart asserted YOLO gets the question worded for an assertion, and its one-time answer resends the
/// edited command launch whole (restart-with.spec's "a YOLO command restart-with asks inside the dialog, worded for an
/// assertion"). Specified: e's YOLO answer changed to yes, refused for YOLO: the question says the command was asserted
/// to bypass its safety checks, and "Restart YOLO session anyway" sends one restart with the same `with_command` and
/// `confirm_yolo`.
#[gpui::test]
fn a_command_restarts_yolo_question_speaks_of_the_assertion(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    e_stores_invisible_characters(&mut helm, cx);
    assert!(restart_with(cx, "e"));
    test_support::click(cx, "launcher-yolo-Yes (YOLO)");
    let first = pressed(&mut helm, cx);
    assert_eq!(
        first.body.as_ref().expect("a body")["with_command"]["yolo"],
        json!(true),
        "the premise: the restart asserted YOLO"
    );
    refuse_for_yolo(&mut helm, cx, first.id);
    assert_eq!(
        name_of(cx, "yolo-reason").as_deref(),
        Some("You marked this command as running in YOLO mode (bypassing safety checks).")
    );
    test_support::click(cx, "prompt-confirm");
    let retry = one_restart_and_no_host_write(&mut helm, cx);
    assert_eq!(retry["confirm_yolo"], json!(true));
    assert_eq!(
        retry["with_command"],
        first.body.expect("a body")["with_command"]
    );
}

// ---- Directly integrated agents ----------------------------------------------------------------------------------

/// An Antigravity (Farhelm) agent launch as the helm stores one: Guarded, a model and an effort, a start command that
/// speaks the protocol, and no resume command, because the agent resumes over its protocol (R-CWSC0).
pub(super) fn direct_launch() -> Value {
    json!({
        "kind": "agent",
        "selection": {
            "harness": "antigravity-acp", "model": "gemini-3-pro", "effort": "high", "permissions": "guarded",
        },
        "start": ["agy", "acp"],
        "resume": null,
    })
}

/// The helm lists `a` idle (so Restart with asks no consent) as a directly integrated agent's session of
/// [`direct_launch`] whose Restart offer is `offer`, in the helm's wire form, keeping its recorded install.
fn a_runs_a_direct_agent(helm: &mut FakeHelm, cx: &mut VisualTestContext, offer: &str) {
    a_runs_integration(
        helm,
        cx,
        offer,
        session("a"),
        "antigravity-acp",
        direct_launch(),
    );
}

/// Keep the session's install and conversation offer independent of which integration owns it.
fn a_runs_integration(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    offer: &str,
    source: crate::session_list::tests::Fixture,
    kind: &'static str,
    launch: Value,
) {
    let a = source
        .host(9)
        .status(json!({"state": "idle"}))
        .agent_kind(kind)
        .launch(launch);
    let mut changes = change(listing_meta(&["a", "b", "c", "d"], 5, false), &[a], &[]);
    changes.upsert[0].value["host_identity"] = json!("identity9");
    changes.upsert[0].value["restart_offer"] = json!(offer);
    helm.push(changes);
    settle(cx);
}

/// The SDK can resume the saved session only. Expand More options to distinguish
/// a missing ID field from an optional one that starts out folded away.
#[gpui::test]
fn claude_restart_with_requires_capture_and_never_asks_for_an_id(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    let launch = json!({
        "kind":"agent",
        "selection":{"harness":"claude-direct","permissions":"guarded","workspace_trust":true},
        "start":farhelm_proto::launch::claude_adapter_command(None).unwrap(),
        "resume":null
    });
    a_runs_integration(
        &mut helm,
        cx,
        "not_captured",
        session("a"),
        "claude-direct",
        launch.clone(),
    );
    let reason = cx
        .update(|_, cx| restart_with_unavailable("a", cx))
        .unwrap()
        .accessible_name();
    assert!(reason.contains("Start a new session"), "{reason}");
    assert!(reason.contains("please send feedback"), "{reason}");
    assert!(!restart_with(cx, "a"));

    a_runs_integration(
        &mut helm,
        cx,
        "resume",
        session("a"),
        "claude-direct",
        launch,
    );
    assert!(restart_with(cx, "a"));
    assert!(!draft(cx).offers_conversation());
    click_in_body(cx, "launcher-more-options");
    assert!(test_support::drawn(cx, "launcher-wrapper-row"));
    assert!(!test_support::drawn(cx, "launcher-conversation-row"));
}

/// Vary only the offer so both the optional and required fields use the same direct launch.
fn direct_codex<'a>(
    cx: &'a mut TestAppContext,
    offer: &str,
) -> (FakeHelm, &'a mut VisualTestContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    a_runs_integration(
        &mut helm,
        cx,
        offer,
        // A managed checkout would wait for a separate folder preview before Clone could launch.
        session("a").unmanaged().not_launched_as_checkout(),
        "codex-direct",
        json!({
            "kind": "agent",
            "selection": {"harness": "codex-direct", "model": "gpt-5", "permissions": "guarded", "effort": "high"},
            "start": ["codex", "--no-daemon", "app-server", "--listen", "stdio://"],
            "resume": null
        }),
    );
    (helm, cx)
}

/// A captured Codex (Farhelm) thread gives the two fresh starts and the restart different consent rules.
fn captured_codex(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    direct_codex(cx, "resume")
}

/// Codex (Farhelm) has its own restrictions on IDs. The way to start over must be visible
/// alongside them when an ID is required, and absent when the saved thread will do.
#[gpui::test]
fn direct_codex_explains_replace_only_when_an_id_is_required(cx: &mut TestAppContext) {
    for (offer, required) in [("not_captured", true), ("resume", false)] {
        let mut app = cx.new_app();
        let (_helm, cx) = direct_codex(&mut app, offer);
        assert!(restart_with(cx, "a"));
        assert_eq!(draft(cx).requires_conversation(), required);
        if !required {
            click_in_body(cx, "launcher-more-options");
        }
        assert!(has_node(cx, "launcher-conversation-row"));
        assert_eq!(has_node(cx, REPLACE_HELP), required);
    }
}

/// Clone and Replace with reuse the integration and its permissions, but starting a fresh thread must
/// neither resume the source's autonomous work nor silently switch to terminal Codex.
#[gpui::test]
fn clone_and_replace_with_keep_direct_codex_without_its_thread(cx: &mut TestAppContext) {
    use super::entry::{open_clone, open_replace_with};
    for replace in [false, true] {
        let mut app = cx.new_app();
        let (mut helm, cx) = captured_codex(&mut app);
        let open = if replace {
            open_replace_with
        } else {
            open_clone
        };
        assert!(cx.update(|window, cx| open("a", window, cx)));
        settle(cx);
        assert!(has_node(cx, "launcher-experimental-note"));
        let body = if replace {
            super::replace_with_tests::pressed(&mut helm, cx)
                .body
                .unwrap()["with"]
                .clone()
        } else {
            answer_catalog(&mut helm, cx, None);
            super::launch_tests::press(&mut helm, cx, "/api/sessions")
                .body
                .unwrap()
        };
        assert_eq!(body["launch"]["harness"], "codex-direct");
        assert_eq!(body["launch"]["permissions"], "guarded");
        assert!(body["conversation"].is_null());
        assert!(body["goal_consent"].is_null());
    }
}

/// Leave the inspection unanswered so the test controls how much of the wait precedes dispatch.
fn checking_captured_codex(
    cx: &mut TestAppContext,
) -> (FakeHelm, &mut VisualTestContext, FakeCommand) {
    let (mut helm, cx) = captured_codex(cx);
    assert!(restart_with(cx, "a"));
    edit_effort(cx);
    assert!(restarts(&mut helm, cx).is_empty());
    test_support::click(cx, "launcher-launch");
    cx.run_until_parked();
    let [inspection]: [FakeCommand; 1] = helm
        .commands()
        .try_into()
        .expect("expected only the goal inspection");
    assert_eq!(inspection.path, "/api/inspect-resume-goal");
    (helm, cx, inspection)
}

/// A blank conversation in Restart with keeps the captured thread. Editing effort must inspect that
/// thread before a restart can resume autonomous work, even though the user typed no conversation ID.
#[gpui::test]
fn restart_with_inspects_the_captured_direct_codex_thread(cx: &mut TestAppContext) {
    let (_, _, inspection) = checking_captured_codex(cx);
    let body = inspection.body.as_ref().unwrap();
    assert_eq!(body["kind"], "restart");
    assert_eq!(body["session_id"], "a");
    let request = &body["request"];
    assert_eq!(request["with"]["harness"], "codex-direct");
    assert_eq!(request["with"]["effort"], "medium");
    assert!(request["conversation"].is_null());
    assert!(request["goal_consent"].is_null());
}

/// An inactive goal lets Restart with proceed without a second press. The same two-second deadline
/// applies across both requests, and an already announced pill stays up counting from the original press.
#[gpui::test]
fn an_inactive_goal_keeps_restart_with_progress(cx: &mut TestAppContext) {
    use std::time::Duration;
    const LABEL: &str = "launch-progress-label";
    for already_shown in [false, true] {
        let mut app = cx.new_app();
        let (mut helm, cx, inspection) = checking_captured_codex(&mut app);
        // The inspection binds both the original high effort and the proposed medium effort.
        let stored = cx.update(|_, cx| {
            let store = crate::session::current_store(cx).unwrap();
            let row = store.read(cx).collections().get::<SessionRow>("a").unwrap();
            json!(row.info.launch)
        });
        let mut edited = stored.clone();
        edited["selection"] = inspection.body.unwrap()["request"]["with"].clone();
        let answer = json!({
            "host": 9, "identity": "identity9", "incarnation": 4, "entry_uuid": "entry",
            "inspection": {
                "thread_id": "thread", "goal": "inactive",
                "expected_launch": stored, "launch": edited,
            }
        });
        test_support::advance(
            cx,
            Duration::from_millis(if already_shown { 2100 } else { 1100 }),
        );
        // Reading the announcement connects the screen reader that supplies the node IDs.
        let status = test_support::announced(cx, LABEL);
        assert_eq!(status.is_some(), already_shown);
        let before = test_support::accessible_node(cx, LABEL);
        assert_eq!(before.is_some(), already_shown);
        helm.reply(inspection.id, 200, Some(answer.clone()));
        let sent = restarts(&mut helm, cx);
        let [restart] = &sent[..] else {
            panic!("expected one restart after inspection, got {sent:?}");
        };
        assert_eq!(restart.body.as_ref().unwrap()["goal_consent"], answer);
        assert_eq!(test_support::announced(cx, LABEL), status);
        assert_eq!(test_support::accessible_node(cx, LABEL), before);
        test_support::advance(cx, Duration::from_secs(1));
        assert_eq!(
            name_of(cx, "launch-progress").as_deref(),
            Some("Restarting on host9…")
        );
        let elapsed = if already_shown { 3 } else { 2 };
        assert_eq!(
            cx.update(|_, cx| outcome::waited_seconds("a", Work::Restart, cx)),
            Some(elapsed)
        );
        let lines = crate::session_list::tests::painted(&test_support::frame(cx));
        assert!(lines.contains(&format!("{elapsed} s")), "{lines:?}");
        helm.reply(restart.id, 200, None);
        settle(cx);
        assert_eq!(name_of(cx, "launch-progress"), None);
    }
}

/// What the required conversation field says for a directly integrated agent (R-0B625: the field "explains why"). It
/// names no resume command, which such a launch does not have, and must be true in every state a `not_captured` offer
/// covers for such an agent: nothing captured yet, a current run whose agent can continue no conversation, and a kept
/// conversation that run cannot continue. So it claims neither that a conversation exists nor that none was captured.
/// It asks for a launch whose agent can continue the conversation, since the supervisor refuses a Restart with the same
/// launch while the current run can continue none, and the error of a start or Restart that could not continue a
/// conversation names it.
const DIRECT_REQUIRED_HELP: &str = concat!(
    "Farhelm can't resume this session automatically. ",
    "Enter a conversation ID to continue ",
    "(if an earlier start or restart failed, check its error message for the ID)."
);

/// R-0B625's directly integrated half, through the window: with nothing the app can resume, Restart with of a directly
/// integrated agent opens, and its conversation field is required and says why. This is the app's only way back to a
/// conversation a failed Restart left unresumable: plain Restart is not offered then, and the session list's menu must
/// not grey the entry for want of a resume command such a launch never has.
///
/// Specified: `a` is an Antigravity (Farhelm) session offered `not_captured`. The menu gives no reason against Restart
/// with, which opens with the conversation row shown and [`DIRECT_REQUIRED_HELP`] under it. A press with the field
/// empty sends nothing and says "Enter a conversation to restart". With `conv-7` typed, a press sends one restart
/// naming `conv-7`, with the stored Antigravity (Farhelm) choices as `with`.
#[gpui::test]
fn a_direct_agents_restart_with_requires_a_conversation_while_none_can_be_resumed(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    a_runs_a_direct_agent(&mut helm, cx, "not_captured");
    assert_eq!(cx.update(|_, cx| restart_with_unavailable("a", cx)), None);
    assert!(restart_with(cx, "a"));
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::AntigravityAcp));
    assert!(draft(cx).requires_conversation());
    assert!(test_support::drawn(cx, "launcher-conversation-row"));
    assert_eq!(
        name_of(cx, DIRECT_REQUIRED_HELP).as_deref(),
        Some(DIRECT_REQUIRED_HELP)
    );
    assert_eq!(name_of(cx, REPLACE_HELP).as_deref(), Some(REPLACE_HELP));
    restarts(&mut helm, cx);
    test_support::click(cx, "launcher-launch");
    assert!(
        restarts(&mut helm, cx).is_empty(),
        "an empty field sends nothing"
    );
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Restart error. Enter a conversation ID to restart")
    );
    click_in_body(cx, "launcher-conversation");
    cx.simulate_input("conv-7");
    settle(cx);
    let body = pressed(&mut helm, cx).body.expect("a body");
    assert_eq!(body["conversation"], json!("conv-7"), "{body}");
    assert_eq!(
        (
            &body["with"]["harness"],
            &body["with"]["model"],
            &body["with"]["effort"],
            &body["with"]["permissions"]
        ),
        (
            &json!("antigravity-acp"),
            &json!("gemini-3-pro"),
            &json!("high"),
            &json!("guarded")
        )
    );
}

/// The other half of R-0B625's rule for a directly integrated agent: once the session's offer is `resume`, the
/// supervisor resumes the captured conversation, as for any other agent, so a conversation is not required and an edit
/// alone restarts.
///
/// Specified: `a` is an Antigravity (Farhelm) session offered `resume`. Restart with opens with the conversation field
/// optional and folded away under More options, and Medium effort then a press sends one restart with that effort and
/// no conversation.
#[gpui::test]
fn a_direct_agents_restart_with_needs_no_conversation_once_it_can_resume(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    a_runs_a_direct_agent(&mut helm, cx, "resume");
    assert!(restart_with(cx, "a"));
    assert!(!draft(cx).requires_conversation());
    assert!(
        !test_support::drawn(cx, "launcher-conversation-row"),
        "an optional field stays folded under More options"
    );
    edit_effort(cx);
    let body = pressed(&mut helm, cx).body.expect("a body");
    assert!(body["conversation"].is_null(), "{body}");
    assert_eq!(body["with"]["effort"], json!("medium"));
}

/// Restart with edits a directly integrated agent's launch with exactly the choices the launcher offers that agent
/// (R-V600X: "the launcher's ordinary controls"), so a restart can never send a launch the launcher would refuse; in
/// particular no Custom permission, since the supervisor owns the protocol mode a Custom flag set could contradict.
///
/// Specified: Restart with of an Antigravity (Farhelm) session draws a permission button for each mode
/// `LaunchHarness::offers_permission` allows it and none other (Guarded and YOLO, not Custom), the model field and the
/// effort row, and More options opens onto the wrapper prefix.
#[gpui::test]
fn a_direct_agents_restart_with_offers_the_launchers_own_choices(cx: &mut TestAppContext) {
    use crate::permission::words::permission_display;

    let (mut helm, cx) = window_with(cx, Some("a"));
    a_runs_a_direct_agent(&mut helm, cx, "resume");
    assert!(restart_with(cx, "a"));
    for permission in LaunchPermission::ALL {
        let id = format!(
            "launcher-permissions-{}",
            permission_display(Some(permission))
        );
        assert_eq!(
            has_node(cx, &id),
            LaunchHarness::AntigravityAcp.offers_permission(permission),
            "{id}"
        );
    }
    assert!(has_node(cx, "launcher-permissions-Guarded"));
    assert!(has_node(cx, "launcher-permissions-YOLO"));
    assert!(!has_node(cx, "launcher-permissions-Custom"));
    assert!(has_node(cx, "launcher-model"));
    assert!(has_node(cx, "launcher-effort-row"));
    assert!(
        !test_support::drawn(cx, "launcher-wrapper-row"),
        "the premise: folded"
    );
    click_in_body(cx, "launcher-more-options");
    assert!(test_support::drawn(cx, "launcher-wrapper-row"));
}

// ---- The catalog -------------------------------------------------------------------------------------------------

/// The catalog's Retry reads the catalog again without seeding the draft again, so an edit made while the read had
/// failed is kept and sent (restart-with.spec's "restart with retries the catalog without reseeding its draft").
/// Retry adds a choice from the returned inventory while keeping the user's permission edit and the stored model
/// and effort. Watching the error line alone would only show that pressing Retry cleared it.
#[gpui::test]
fn the_catalog_retry_keeps_an_edit(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(restart_with(cx, "a"));
    super::view_tests::answer_catalog(&mut helm, cx, None);
    assert!(
        name_of(cx, "launcher-catalog-error").is_some(),
        "the premise: the read failed"
    );
    test_support::click(cx, "launcher-permissions-Guarded");
    assert_eq!(draft(cx).agent.permissions, Some(LaunchPermission::Guarded));
    assert_eq!(
        name_of(cx, "launcher-effort-Low"),
        None,
        "the saved High effort does not provide Low without the catalog"
    );
    test_support::click(cx, "launcher-catalog-retry");
    super::view_tests::answer_catalog(
        &mut helm,
        cx,
        Some(json!([{ "id": "gpt-5", "harness": "codex", "efforts": ["high", "low"] }])),
    );
    assert_eq!(name_of(cx, "launcher-catalog-error"), None);
    assert_eq!(
        name_of(cx, "launcher-effort-Low").as_deref(),
        Some("Low"),
        "Retry's reply supplies Low for the stored model"
    );
    assert_eq!(draft(cx).agent.permissions, Some(LaunchPermission::Guarded));
    let body = pressed(&mut helm, cx).body.expect("a body");
    assert_eq!(
        (
            &body["with"]["model"],
            &body["with"]["effort"],
            &body["with"]["permissions"]
        ),
        (&json!("gpt-5"), &json!("high"), &json!("guarded"))
    );
}

// ---- A restart without a usable answer ----------------------------------------------------------------------------

/// Only the helm knows whether Restart went out. Even identical 500 bodies must get different leads,
/// both immediately and when the user opens the waiting draft. Switching must leave a's warning on a
/// and announce it once, without promising a later answer or starting another Restart (R-Q8HQG).
#[gpui::test]
fn only_an_unconfirmed_restart_with_omits_the_error_lead(cx: &mut TestAppContext) {
    const WORDS: &str = "The agent may already have restarted. Check the session once its host is connected. \
         The host didn't confirm the restart: the supervisor connection closed after the request was sent";
    for (marked, switched) in [(true, false), (false, false), (true, true), (false, true)] {
        let mut app = cx.new_app();
        let (mut helm, cx) = window_with(&mut app, Some("a"));
        assert!(restart_with(cx, "a"));
        edit_effort(cx);
        let restart = pressed(&mut helm, cx);
        assert_eq!(restart.path, "/api/sessions/a/restart");
        if switched {
            test_support::click(cx, "session-row-b");
            assert_eq!(
                cx.update(|_, cx| local_state::selected(cx)).as_deref(),
                Some("b")
            );
        }
        let markers = if marked {
            vec![HelmMarker::RestartUnconfirmed]
        } else {
            vec![]
        };
        helm.reply_marked(restart.id, 500, markers, Some(json!(WORDS)));
        settle(cx);
        let line = cx
            .update(|_, cx| outcome::current_line("a", cx))
            .expect("a's result");
        assert_eq!((line.work, line.message.raw()), (Work::Restart, WORDS));
        assert_eq!(line.tone, crate::operations::Tone::Danger);
        assert!(!cx.update(|_, cx| super::launch::busy(cx)));
        if switched {
            assert!(!any_open(cx));
            assert_eq!(
                cx.update(|_, cx| local_state::selected(cx)).as_deref(),
                Some("b")
            );
            assert!(cx.update(|_, cx| outcome::current_line("b", cx)).is_none());
            let posted = cx.update(|_, cx| crate::notices::posted_with_sequence(cx));
            let [(sequence, _)] = posted.as_slice() else {
                panic!("one waiting notice")
            };
            let (expected, button) = if marked {
                (
                    format!("“a” — {WORDS}"),
                    "notice-open-launcher-LaunchMayStillStart",
                )
            } else {
                (
                    "There was a problem restarting “a”.".into(),
                    "notice-open-launcher-LaunchNotStarted",
                )
            };
            assert_eq!(
                test_support::announced(cx, &format!("notice-words-{sequence}")),
                Some((expected, gpui::accesskit::Live::Polite))
            );
            test_support::click(cx, button);
        }
        assert!(cx.update(|_, cx| crate::notices::posted(cx)).is_empty());
        let expected = if marked {
            WORDS.to_owned()
        } else {
            format!("Restart error. {WORDS}")
        };
        assert_eq!(shown_refusal(cx), Some(expected));
        assert_eq!(draft(cx).agent.effort, Some(LaunchEffort::Medium));
        assert!(restarts(&mut helm, cx).is_empty());
    }
}

/// A supervisor timeout ends the restart. Even though it shares the helm deadline's 504, both the row and
/// the launcher must report a failure (R-Q8HQG).
#[gpui::test]
fn a_supervisor_timeout_keeps_restart_error(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(restart_with(cx, "a"));
    edit_effort(cx);
    let restart = pressed(&mut helm, cx);
    helm.reply(restart.id, 504, Some(json!("The supervisor timed out.")));
    settle(cx);
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Restart error. The supervisor timed out.")
    );
    let line = cx
        .update(|_, cx| outcome::current_line("a", cx))
        .expect("a's failure");
    assert_eq!(line.tone, crate::operations::Tone::Danger);
}

/// A Restart with still waiting at the helm's deadline can succeed. Show the waiting line on its row even
/// while the launcher waits behind its notice. Reopening shows the edit and no "Restart error." prefix.
#[gpui::test]
fn a_timed_out_restart_with_settles_its_row_before_the_launcher_returns(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(restart_with(cx, "a"));
    edit_effort(cx);
    let restart = pressed(&mut helm, cx);
    super::launch_tests::times_out_after_moving_on(&mut helm, cx, restart.id, "a", Work::Restart);
    assert_eq!(
        draft(cx).agent.effort,
        Some(LaunchEffort::Medium),
        "with its edit"
    );
}

// ---- Held keys ---------------------------------------------------------------------------------------------------

/// A held Enter in the model field applies nothing, as the old field's ignored an auto-repeat, so a key still down from
/// an earlier control cannot choose a model on its own (restart-with.spec's "restart with model Enter refuses an
/// unselected draft and held keys", its held half). Specified: `other` typed into Restart with's model field, with the
/// catalog read failed so typed text applies as a custom id; Enter delivered as an auto-repeat leaves the stored model
/// and the launcher open; a fresh Enter then applies `other`.
#[gpui::test]
fn a_held_enter_in_the_model_field_does_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(restart_with(cx, "a"));
    restarts(&mut helm, cx);
    click_in_body(cx, "launcher-model");
    cx.simulate_input("other");
    settle(cx);
    assert_eq!(
        super::view_tests::read(cx, |launcher, _, cx| launcher
            .model_input
            .text(cx)
            .to_string()),
        "other",
        "the premise: the model field has the typed text"
    );
    test_support::press(cx, "enter", true);
    assert!(any_open(cx));
    assert_eq!(
        draft(cx).agent.model.as_deref(),
        Some("gpt-5"),
        "a held Enter applied nothing"
    );
    test_support::keys(cx, "enter");
    assert_eq!(
        draft(cx).agent.model.as_deref(),
        Some("other"),
        "a fresh Enter applies the typed id"
    );
}

/// Restarting on the session's old model while the field showed another would stop the agent for nothing, so a model
/// typed in Restart with is applied by leaving the field, and until then no press restarts (R-BFTM7). A press sends
/// only what its frame showed (R-MSEN9), so the click that itself leaves the field may be refused, but never sends the
/// old model. Specified, for a, stored on gpt-5: `other` typed and Tab pressed chooses it, and Restart sends `other`.
#[gpui::test]
fn leaving_the_model_field_restarts_with_the_typed_model(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(restart_with(cx, "a"));
    restarts(&mut helm, cx);
    click_in_body(cx, "launcher-model");
    cx.simulate_input("other");
    settle(cx);
    keys(cx, "tab");
    assert_eq!(draft(cx).agent.model.as_deref(), Some("other"));
    let body = pressed(&mut helm, cx)
        .body
        .expect("a restart carries a body");
    assert_eq!(body["with"]["model"], json!("other"), "{body}");
}

/// Mouse-down applies the typed model, the only edit that enables Restart here. That same
/// click must restart with the new model once it has appeared, without a Tab or a second click.
#[gpui::test]
fn restart_with_uses_the_model_typed_in_the_field(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(restart_with(cx, "a"));
    a_idles(&mut helm, cx);
    assert!(restarts(&mut helm, cx).is_empty());
    click_in_body(cx, "launcher-model");
    cx.simulate_input("other");
    settle(cx);
    assert_eq!(draft(cx).agent.model.as_deref(), Some("gpt-5"));
    assert!(!has_node(cx, "launcher-changed-model"));
    assert_eq!(
        launch_help(cx).as_deref(),
        Some("Choose a model before restarting"),
        "the typed model has not enabled Restart yet"
    );
    let at = hold_restart(cx);
    test_support::show_next_frame(cx);
    assert_eq!(draft(cx).agent.model.as_deref(), Some("other"));
    assert!(!has_node(cx, "launcher-changed-model"));
    assert!(restarts(&mut helm, cx).is_empty());
    assert_eq!(test_support::center(cx, "launcher-launch"), at);
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    let [request] = &restarts(&mut helm, cx)[..] else {
        panic!("one restart")
    };
    let body = request.body.as_ref().expect("a restart carries a body");
    assert_eq!(body["with"]["model"], json!("other"), "{body}");
    assert_eq!(body["stop_if_running"], json!(false));
}

/// A shorter row of segments can move even the choices common to both models.
/// Hold the drawn row until release, but refuse a click on a vanished choice.
/// During the hold Enter must restart with a retained choice and refuse a vanished one.
#[gpui::test]
fn a_model_change_keeps_effort_segments_under_the_pointer(cx: &mut TestAppContext) {
    for (target, retained, enter) in [
        ("launcher-effort-Low", true, false),
        ("launcher-effort-Medium", false, false),
        ("launcher-effort-Medium", false, true),
        ("launcher-effort-Low", true, true),
    ] {
        let mut app = cx.new_app();
        let (mut helm, cx) = window_with(&mut app, Some("a"));
        assert!(restart_with(cx, "a"));
        answer_catalog(
            &mut helm,
            cx,
            Some(json!([
                {"id":"gpt-5", "harness":"codex", "efforts":["low","medium","high"]},
                {"id":"gpt-5-mini", "harness":"codex", "efforts":["low","high"]}
            ])),
        );
        if enter {
            // A valid guarded restart goes straight to the helm, so the absence of a
            // request cannot be explained by waiting for a YOLO confirmation.
            click_in_body(cx, "launcher-permissions-Guarded");
            assert_eq!(draft(cx).agent.permissions, Some(LaunchPermission::Guarded));
        }
        click_in_body(cx, "launcher-model");
        assert!(super::view_tests::focused(
            cx,
            super::view_tests::Field::Model
        ));
        cx.simulate_input("gpt-5-mini");
        settle(cx);
        assert_eq!(draft(cx).agent.effort, Some(LaunchEffort::High));
        let at = super::view_tests::target_in_body(cx, target);
        assert!(!test_support::bounds(cx, "launcher-model-list").contains(&at));
        cx.simulate_mouse_move(at, None, Modifiers::none());
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        settle(cx);
        assert_eq!(draft(cx).agent.model.as_deref(), Some("gpt-5-mini"));
        assert_eq!(test_support::center(cx, target), at);
        if enter {
            // A click doesn't focus buttons on macOS. Present the settled draft so
            // the ordinary frame guard alone can't prevent an unintended restart.
            tab_to_chip(cx, target);
            test_support::show_next_frame(cx);
            assert_eq!(shown_refusal(cx), None);
            keys(cx, "enter");
            if retained {
                let [request] = &restarts(&mut helm, cx)[..] else {
                    panic!("expected one restart");
                };
                assert_eq!(
                    request.body.as_ref().unwrap()["with"]["effort"],
                    json!("low")
                );
                cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
                settle(cx);
                assert!(restarts(&mut helm, cx).is_empty());
                continue;
            }
            assert!(restarts(&mut helm, cx).is_empty());
        }
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        settle(cx);
        assert!(restarts(&mut helm, cx).is_empty());
        assert!(!has_node(cx, "launcher-effort-Medium"));
        if retained {
            assert_eq!(draft(cx).agent.effort, Some(LaunchEffort::Low));
        } else {
            assert_eq!(draft(cx).agent.effort, Some(LaunchEffort::High));
            assert_eq!(
                name_of(cx, "launcher-choice-notice").as_deref(),
                Some("That effort is no longer available. Choose another effort.")
            );
        }
    }
}

/// Press Guarded while leaving Model. The draft must settle immediately, but the
/// same lines must stay under the fields until the click has reached Guarded.
fn settle_on_guarded(cx: &mut VisualTestContext, model: &str) {
    click_in_body(cx, "launcher-model");
    assert!(super::view_tests::focused(
        cx,
        super::view_tests::Field::Model
    ));
    cx.simulate_input(model);
    settle(cx);
    assert_ne!(draft(cx).agent.model.as_deref(), Some(model));
    assert_eq!(draft(cx).agent.permissions, Some(LaunchPermission::Yolo));
    const TARGET: &str = "launcher-permissions-Guarded";
    let at = super::view_tests::target_in_body(cx, TARGET);
    assert!(!test_support::bounds(cx, "launcher-model-list").contains(&at));
    let lines = |cx: &mut VisualTestContext| {
        [
            "launcher-changed-model",
            "launcher-changed-effort",
            "launcher-choice-notice",
            "launcher-effort-error",
        ]
        .map(|id| name_of(cx, id))
    };
    let before = lines(cx);
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    settle(cx);
    assert_eq!(draft(cx).agent.model.as_deref(), Some(model));
    assert_eq!(lines(cx), before);
    assert_eq!(test_support::center(cx, TARGET), at);
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    settle(cx);
    assert_eq!(draft(cx).agent.permissions, Some(LaunchPermission::Guarded));
}

/// Returning to the stored model removes a line. Removing it on press can lose
/// the permission click just as adding it can.
#[gpui::test]
fn restoring_the_model_keeps_the_marker_until_release(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(restart_with(cx, "a"));
    answer_catalog(&mut helm, cx, Some(super::view_tests::model_catalog()));
    edit_draft(cx, |draft| {
        draft.choose_custom_model("other", None);
    });
    assert!(has_node(cx, "launcher-changed-model"));
    settle_on_guarded(cx, "gpt-5");
    assert!(!has_node(cx, "launcher-changed-model"));
}

/// High is stored. Switching to a model without it adds both an Effort marker
/// and a notice, while switching away from an incompatible model removes a warning.
/// Neither transition may move Permissions under the pointer.
#[gpui::test]
fn model_effort_messages_wait_for_release(cx: &mut TestAppContext) {
    for clears in [true, false] {
        let (mut helm, cx) = window_with(cx, Some("a"));
        assert!(restart_with(cx, "a"));
        let (old, new) = if clears {
            ("high", "low")
        } else {
            ("low", "high")
        };
        answer_catalog(
            &mut helm,
            cx,
            Some(json!([
                {"id":"gpt-5", "harness":"codex", "efforts":[old]},
                {"id":"gpt-5-mini", "harness":"codex", "efforts":[new]}
            ])),
        );
        assert_eq!(draft(cx).agent.effort, Some(LaunchEffort::High));
        assert_eq!(has_node(cx, "launcher-effort-error"), !clears);
        assert!(!has_node(cx, "launcher-choice-notice"));
        assert!(!has_node(cx, "launcher-changed-effort"));
        settle_on_guarded(cx, "gpt-5-mini");
        assert!(has_node(cx, "launcher-changed-model"));
        assert!(!has_node(cx, "launcher-effort-error"));
        // Guarded is itself a new choice. Its release clears any notice the
        // model change produced while the button was down.
        assert!(!has_node(cx, "launcher-choice-notice"));
        assert_eq!(draft(cx).agent.effort.is_none(), clears);
        assert_eq!(has_node(cx, "launcher-changed-effort"), clears);
    }
}

/// Restart must not stay refused for a model the user has already settled another way. Either way of settling it here
/// makes the draft the stored launch again, which by itself has nothing to restart with (R-RXD4A), so the reason has to
/// become that one. Specified, for a, stored on gpt-5: `sonnet` typed and refused under Codex, then the search pick of
/// gpt-5, or Reset choices, takes the message away; Restart then says that a setting has to change, and once the effort
/// does it sends gpt-5.
#[gpui::test]
fn restart_goes_out_once_a_refused_model_is_settled_elsewhere(cx: &mut TestAppContext) {
    for settled_by in ["search", "reset"] {
        let mut app = cx.new_app();
        let (mut helm, cx) = window_with(&mut app, Some("a"));
        assert!(restart_with(cx, "a"));
        super::view_tests::answer_catalog(&mut helm, cx, Some(super::view_tests::model_catalog()));
        click_in_body(cx, "launcher-model");
        cx.simulate_input("sonnet");
        settle(cx);
        keys(cx, "enter");
        assert!(
            has_node(cx, "launcher-model-error"),
            "the premise: the text was refused"
        );
        if settled_by == "search" {
            test_support::click(cx, "launcher-search-row");
            cx.simulate_input("model:gpt-5");
            settle(cx);
            keys(cx, "enter");
        } else {
            test_support::click(cx, "launcher-reset");
        }
        assert!(!has_node(cx, "launcher-model-error"), "{settled_by}");
        restarts(&mut helm, cx);
        test_support::click(cx, "launcher-launch");
        assert!(restarts(&mut helm, cx).is_empty(), "{settled_by}");
        assert_eq!(
            shown_refusal(cx).as_deref(),
            Some("Restart error. Change a setting before restarting"),
            "{settled_by}: the model is no longer what refuses it"
        );
        edit_draft(cx, |draft| draft.choose_effort(None));
        let body = pressed(&mut helm, cx)
            .body
            .expect("a restart carries a body");
        assert_eq!(
            body["with"]["model"],
            json!("gpt-5"),
            "{settled_by}: {body}"
        );
    }
}

/// Restart with of a directly integrated agent's session holds the harness rather than offering chips, and the held
/// harness is marked as prominently as a chip would be (R-X7A0R: Restart with badges "its held agent"): it carries the
/// amber Experimental badge and is named with it, and the amber callout sits right under it, before the model field.
/// Why this matters: Restart with is how a user relaunches such a session, often days after first choosing it, so
/// without the marking here they could relaunch it without seeing that it is experimental.
///
/// Specified: `a` is an Antigravity (Farhelm) session offered `resume`. Restart with draws `launcher-held-harness`,
/// named "Agent: Antigravity (Farhelm) · Experimental" and painting the badge's word, and `launcher-experimental-note`
/// below it and above `launcher-model`.
#[gpui::test]
fn a_direct_agents_held_harness_is_badged_and_warned(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    a_runs_a_direct_agent(&mut helm, cx, "resume");
    assert!(restart_with(cx, "a"));
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::AntigravityAcp));
    let held = "launcher-held-harness";
    assert_eq!(
        name_of(cx, held).as_deref(),
        Some("Agent: Antigravity (Farhelm) · Experimental")
    );
    assert!(
        super::view_tests::shows_badge(cx, held),
        "the held harness paints its badge: {:?}",
        super::view_tests::painted_under(cx, held)
    );
    let held = super::view_tests::node_of(cx, held)
        .expect("the held harness is drawn")
        .bounds;
    let callout = super::view_tests::node_of(cx, "launcher-experimental-note")
        .expect("the callout is drawn")
        .bounds;
    let model = super::view_tests::node_of(cx, "launcher-model")
        .expect("the model field is drawn")
        .bounds;
    assert!(
        callout.top() >= held.bottom() && callout.bottom() <= model.top(),
        "the callout sits between the held harness and the model field: {held:?} {callout:?} {model:?}"
    );
}

/// Clone and Replace with of a directly integrated agent's session open with that agent chosen, so they draw the
/// amber callout right under the agent choice, before the model field, as New does once it is chosen (R-X7A0R). Why
/// this matters: both reopen an existing session's setup, where a user may never touch the agent chips at all, so
/// the warning has to be in place from the moment the launcher opens.
///
/// Specified, for Clone and for Replace with of `a`, an Antigravity (Farhelm) session: the draft's agent is Antigravity
/// (Farhelm), and `launcher-experimental-note` sits below the agent choice (its chip, or the held agent where the mode
/// holds it) and above `launcher-model`.
#[gpui::test]
fn a_direct_agents_clone_and_replace_with_warn_right_under_the_agent_choice(
    cx: &mut TestAppContext,
) {
    use super::entry::{open_clone, open_replace_with};
    type Open = fn(&str, &mut gpui::Window, &mut gpui::App) -> bool;
    for (mode, open) in [
        ("Clone", open_clone as Open),
        ("Replace with", open_replace_with),
    ] {
        let (mut helm, cx) = window_with(cx, Some("a"));
        a_runs_a_direct_agent(&mut helm, cx, "resume");
        assert!(
            cx.update(|window, cx| open("a", window, cx)),
            "{mode} opens"
        );
        settle(cx);
        assert_eq!(
            draft(cx).agent.harness,
            Some(LaunchHarness::AntigravityAcp),
            "{mode}: the premise: the session's agent is chosen"
        );
        let node = |cx: &mut VisualTestContext, id| {
            super::view_tests::node_of(cx, id).map(|node| node.bounds)
        };
        let choice = node(cx, "launcher-harness-Antigravity (Farhelm)")
            .or_else(|| node(cx, "launcher-held-harness"))
            .unwrap_or_else(|| panic!("{mode}: the agent choice is drawn"));
        let callout = node(cx, "launcher-experimental-note")
            .unwrap_or_else(|| panic!("{mode}: the callout is drawn"));
        let model = node(cx, "launcher-model")
            .unwrap_or_else(|| panic!("{mode}: the model field is drawn"));
        assert!(
            callout.top() >= choice.bottom() && callout.bottom() <= model.top(),
            "{mode}: the callout sits between the agent choice and the model field: {choice:?} {callout:?} {model:?}"
        );
    }
}

/// Restart with keeps the session and Replace with deletes it, so one's waiting form must not answer for the other even
/// on the same session (R-G2CDR). Nor may the second launch take the first form's refusal away: both requests run on
/// the same session, and the app's record of a session's requests keeps one failure. Specified: with a's refused
/// Restart with waiting, Replace with of a opens a Replace with form with no refusal; with that one refused as well,
/// each action brings back its own form with its own refusal, Restart with's with its edit.
#[gpui::test]
fn a_waiting_restart_with_comes_back_only_through_restart_with(cx: &mut TestAppContext) {
    let (mut helm, cx) = ready_to_restart(cx);
    let restart = pressed(&mut helm, cx);
    keys(cx, "x");
    helm.reply(restart.id, 409, Some(json!("a was refused")));
    settle(cx);
    assert!(!any_open(cx), "the premise: the refused form waits");

    assert!(cx.update(|window, cx| super::entry::open_replace_with("a", window, cx)));
    settle(cx);
    let replacing = Mode::ReplaceWith { source: "a".into() };
    assert_eq!(draft(cx).mode, replacing);
    assert_eq!(shown_refusal(cx), None);
    // The fake helm takes replies in order, so the form's own reads are answered before the Replace goes out.
    assert!(restarts(&mut helm, cx).is_empty());
    test_support::click(cx, "launcher-launch");
    let sent = helm.commands();
    let replace = sent
        .iter()
        .find(|command| command.path == "/api/sessions/a/replace")
        .expect("the Replace was sent");
    keys(cx, "x");
    helm.reply(replace.id, 409, Some(json!("the replace was refused")));
    settle(cx);
    assert!(!any_open(cx), "the premise: both forms wait");

    assert!(restart_with(cx, "a"));
    let returned = draft(cx);
    assert!(matches!(returned.mode, Mode::RestartWith(_)));
    assert_eq!(returned.agent.effort, Some(LaunchEffort::Medium));
    assert!(
        shown_refusal(cx).is_some_and(|words| words.ends_with("a was refused")),
        "with its refusal"
    );
    keys(cx, "escape");
    assert!(cx.update(|window, cx| super::entry::open_replace_with("a", window, cx)));
    settle(cx);
    assert_eq!(draft(cx).mode, replacing);
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. the replace was refused")
    );
}

/// The replacement can use exactly the same settings. Restart with must
/// still tell the user to reopen the form, including in the alert after a refused press.
#[gpui::test]
fn restart_with_requires_reopening_for_a_replacement(cx: &mut TestAppContext) {
    let (mut helm, cx) = ready_to_restart(cx);
    let a = session("a").host(9).tabs(1).agent_instance("second");
    let mut changes = change(listing_meta(&["a", "b", "c", "d"], 5, false), &[a], &[]);
    changes.upsert[0].value["host_identity"] = json!("identity9");
    helm.push(changes);
    settle(cx);
    let reason = launch_help(cx).unwrap();
    assert!(reason.contains("main program was replaced"));
    assert!(reason.contains("Close this dialog and open Restart with… again."));
    test_support::click(cx, "launcher-launch");
    assert_eq!(shown_refusal(cx), Some(format!("Restart error. {reason}")));
    assert!(restarts(&mut helm, cx).is_empty());
}
