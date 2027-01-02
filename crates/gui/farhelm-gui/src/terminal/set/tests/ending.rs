//! What the user consented to can change between pressing New terminal and the shell's first screen.
//! Keep those events separate. A Stop must discard at the press or confirmation, even if the host
//! refuses it. A question alone matters only if it's still on screen when the shell can take input.

use super::*;
use crate::launcher::{entry, view_tests, wake_tests};
use crate::operations::{OpKey, Work};
use crate::session_list::{environment_tests as env, lifecycle_tests::refuse_for_yolo, menu_tests};
use farhelm_helm_client::Method;
use farhelm_proto::DeleteGuard;
use farhelm_proto::ui_channel::HostView;

/// Use the host and install from the launcher's Replace with tests. Keep the row that the shell
/// will join on that same install. Changing it at delivery would invalidate the launch independently.
fn launcher_state(sandbox: bool) -> (Vec<CollectionState>, HostView) {
    let mut state = snapshot(&[]);
    for row in &mut state[0].entries {
        row.value["host"] = json!(9);
        row.value["host_identity"] = json!("identity9");
    }
    state[1].entries[0].value["remembered_permissions"] = json!("yolo");
    let mut hosts = view_tests::fixture_hosts(&[0, 8]);
    let mut host: HostView = serde_json::from_value(hosts.entries[1].value.clone()).unwrap();
    assert_eq!(host.id, 9);
    if sandbox {
        host.kind = "tensorlake".into();
        host.state = env::connected();
        if let farhelm_proto::ui_channel::HostStateView::Connected { identity, .. } =
            &mut host.state
        {
            identity.clone_from(&host.identity);
        }
        hosts.entries[1].value = serde_json::to_value(&host).unwrap();
    }
    state.push(hosts);
    (state, host)
}

/// The tab reply frees the session key, but there's no shell in the listing yet. This is the
/// interval when Stop could miss the shell entirely in its warning.
fn waiting<'a>(
    cx: &'a mut TestAppContext,
    state: Vec<CollectionState>,
    type_now: bool,
) -> Window<'a> {
    let mut window = open(cx, state);
    window.go_live(window.stream_of(None), "agent");
    let request = window.start_opening();
    if type_now {
        keys(window.cx, "x enter");
    }
    window.reply_open(request, "t1");
    assert_opening_focused(&mut window);
    assert_message(&mut window, WAITING_TEXT);
    window
}

/// A modal question or a launcher can own the keyboard here, so check the message independently
/// of where focus went after typing.
#[track_caller]
fn assert_message(window: &mut Window<'_>, expected: &str) {
    assert_eq!(
        test_support::label(window.cx, "terminal-opening").as_deref(),
        Some(expected)
    );
}

/// The shell really becomes live in both outcomes. Nothing sent on a failed connection would
/// tell us little about whether an action or an unanswered question protected the session.
fn ready(window: &mut Window<'_>, send: bool) {
    let shell = window.stream_of(Some("t1"));
    assert_eq!(window.phase(shell), FakePhase::Attaching);
    window.go_live(shell, "shell");
    assert!(!window.typed_into(window.stream_of(None)));
    if send {
        assert_eq!(window.delivered_keys(shell), ["x", "Enter"]);
        assert_eq!(window.chosen().as_deref(), Some("t1"));
    } else {
        assert_message(window, DISCARDED_TEXT);
        assert!(!window.typed_into(shell));
    }
}

/// The fake orders replies. A seen mark or preference write ahead of the command under test
/// must settle before we refuse that command.
#[track_caller]
fn sent(window: &mut Window<'_>, path: &str) -> u64 {
    settle(window.cx);
    let mut result = None;
    for command in window.helm.commands() {
        if command.path == path {
            assert!(result.replace(command.id).is_none(), "duplicate {path}");
        } else {
            window.helm.reply(command.id, 200, None);
        }
    }
    result.unwrap_or_else(|| panic!("no request for {path}"))
}

/// As in the launcher tests, an unread catalog leaves the session's stored model available.
fn open_form(window: &mut Window<'_>, key: &str) {
    assert!(
        window
            .cx
            .update(|w, cx| entry::open_replace_with(key, w, cx))
    );
    settle(window.cx);
    for command in window.helm.commands() {
        let status = if command.path.ends_with("launch-catalog") {
            503
        } else {
            200
        };
        window.helm.reply(command.id, status, None);
    }
    settle(window.cx);
    assert!(drawn(window.cx, "launcher-source-warning"));
}

/// Showing the source warning alone leaves the opening tab's typing intact.
fn replace_with(window: &mut Window<'_>, key: &str, expected: &str) {
    open_form(window, key);
    assert_message(window, expected);
}

/// Stop and suspend skips its Stop question in these fixtures. A later question about activity
/// elsewhere on the host cannot restore the input, even if the user cancels it.
fn stopping(window: &mut Window<'_>, bulk: bool, cancel: bool) {
    if bulk {
        let at = test_support::center(window.cx, "session-row-a");
        let marks = window.cx.update(|_, cx| Modifiers::secondary_key(cx));
        window.cx.simulate_click(at, marks);
        settle(window.cx);
        assert!(drawn(window.cx, CLEAR_MARKED));
        click(window.cx, "session-marked-stop-and-suspend");
    } else {
        click(window.cx, "session-menu-a");
        click(window.cx, "session-menu-stop-and-suspend");
    }
    settle(window.cx);
    let (read, _) = env::one(&mut window.helm, Method::Get, "/api/sessions?host=2");
    assert_message(window, DISCARDED_TEXT);
    if cancel {
        window
            .helm
            .reply(read, 200, Some(env::listing(&[session("a")], true)));
        settle(window.cx);
        click(window.cx, "prompt-cancel");
        assert!(env::pending(&mut window.helm).is_empty());
    }
}

/// Distinguish the user's decision from what happens to the request afterwards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ending {
    Confirmed,
    Skipped,
    Refused,
    Late,
    StopAndSuspend { bulk: bool, cancel: bool },
    QueuedDelete,
    ReleasedDelete,
    EnvironmentDelete,
    Replace,
    Launch,
    Wake,
    Reading,
    Edited,
}

/// A queued Delete reserves the key before going on the wire. Release it in the same update in
/// one case so an observer relying on the current busy state would miss the reservation.
fn queue_delete(window: &mut Window<'_>, release: bool) {
    window.cx.update(|_, cx| {
        let ops = crate::session::current_operations(cx).unwrap();
        ops.update(cx, |ops, cx| {
            let key = OpKey::session("a");
            let work = Work::Delete(DeleteGuard::Unconditional);
            ops.hold_queued(&key, work, cx).unwrap();
            assert_eq!(ops.in_flight(&key), Some(work));
            if release {
                ops.release(&key, cx);
                assert_eq!(ops.in_flight(&key), None);
            }
        });
    });
    settle(window.cx);
}

/// The press in Replace with can authorize stopping the source well before the Replace is
/// dispatched. Hold the wake or setup read out, with the source itself still available.
fn launch(window: &mut Window<'_>, action: Ending, mut host: HostView) {
    replace_with(window, "a", WAITING_TEXT);
    match action {
        Ending::Launch => {
            click(window.cx, "launcher-launch");
            sent(window, "/api/sessions/a/replace");
        }
        Ending::Wake => {
            wake_tests::push_host(&mut window.helm, &mut host, env::suspended_at(100));
            settle(window.cx);
            assert_message(window, WAITING_TEXT);
            click(window.cx, "launcher-launch");
            sent(window, "/api/hosts/9/resume");
        }
        Ending::Reading | Ending::Edited => {
            let read = view_tests::enter_on_grok(&mut window.helm, window.cx);
            assert_message(window, DISCARDED_TEXT);
            if action == Ending::Edited {
                view_tests::click_in_body(window.cx, "launcher-name");
                keys(window.cx, "n");
                assert!(drawn(window.cx, "launcher-canceled"));
                view_tests::answer_read(&mut window.helm, window.cx, read, Some(true));
                assert!(window.helm.commands().is_empty());
            }
        }
        _ => unreachable!(),
    }
}

/// A new shell can start after the user has already tried to end its session. The discard must
/// be visible immediately and survive even a refusal, a late reply or withdrawal of the action.
#[gpui::test]
fn ending_the_session_discards_early_typing(cx: &mut TestAppContext) {
    use Ending::*;
    for action in [
        Confirmed,
        Skipped,
        Refused,
        Late,
        StopAndSuspend {
            bulk: false,
            cancel: false,
        },
        StopAndSuspend {
            bulk: false,
            cancel: true,
        },
        StopAndSuspend {
            bulk: true,
            cancel: false,
        },
        StopAndSuspend {
            bulk: true,
            cancel: true,
        },
        QueuedDelete,
        ReleasedDelete,
        EnvironmentDelete,
        Replace,
        Launch,
        Wake,
        Reading,
        Edited,
    ] {
        let mut app = cx.new_app();
        let mut state = match action {
            Skipped | StopAndSuspend { .. } => skipping(&[]),
            _ => snapshot(&[]),
        };
        let mut host = None;
        match action {
            StopAndSuspend { .. } | EnvironmentDelete => {
                state.push(env::registry(&env::environment_host(
                    env::Provider::Sandbox,
                    env::connected(),
                )));
            }
            Launch | Wake | Reading | Edited => {
                let launcher = launcher_state(action == Wake);
                state = launcher.0;
                host = Some(launcher.1);
            }
            _ => state.push(menu_tests::plain_hosts()),
        }
        let mut listed = state[0].entries[0].clone();
        listed.value["tabs"] = json!([{"id":"t1"}]);
        let mut window = waiting(&mut app, state, true);
        match action {
            Confirmed | Skipped | Refused | Late => {
                click(window.cx, "session-header-stop");
                if action != Skipped {
                    assert_message(&mut window, WAITING_TEXT);
                    click(window.cx, "prompt-confirm");
                }
                let request = sent(&mut window, "/api/sessions/a/stop");
                assert_message(&mut window, DISCARDED_TEXT);
                if action == Late {
                    still_waiting(&mut window, request);
                } else if action == Refused {
                    window.helm.reply(request, 409, Some(json!("Stop refused")));
                    settle(window.cx);
                }
            }
            StopAndSuspend { bulk, cancel } => stopping(&mut window, bulk, cancel),
            QueuedDelete | ReleasedDelete => queue_delete(&mut window, action == ReleasedDelete),
            EnvironmentDelete => {
                click(window.cx, "session-menu-a");
                click(window.cx, "session-menu-delete");
                click(window.cx, "prompt-confirm");
                sent(
                    &mut window,
                    "/api/sessions/a?delete_environment_session=true",
                );
            }
            Replace => {
                click(window.cx, "session-menu-a");
                click(window.cx, "session-menu-replace");
                click(window.cx, "prompt-confirm");
                sent(&mut window, "/api/sessions/a/replace");
            }
            Launch | Wake | Reading | Edited => launch(&mut window, action, host.unwrap()),
        }
        assert_message(&mut window, DISCARDED_TEXT);
        window.push_row(listed);
        ready(&mut window, false);
    }
}

/// Leave the setting write unanswered until the tab has had a chance to report the discard.
/// Refuse it and close the form so neither a Replace request nor an open question can explain
/// why the shell got nothing.
fn refuse_save(window: &mut Window<'_>, button: &'static str, path: &str, expected: &str) {
    assert_message(window, WAITING_TEXT);
    click(window.cx, button);
    let write = sent(window, path);
    assert_message(window, expected);
    window
        .helm
        .reply(write, 503, Some(json!("Setting refused")));
    settle(window.cx);
    assert!(drawn(window.cx, "prompt-refusal"));
    click(window.cx, "prompt-cancel");
    click(window.cx, "launcher-cancel");
    assert!(!test_support::any_open(window.cx));
}

/// Only an accepted answer that can launch the replacement discards early typing. A setting
/// write by itself is harmless, even an enabling answer beside a draft that can't launch.
#[gpui::test]
fn replacement_consent_counts_when_a_setting_write_starts(cx: &mut TestAppContext) {
    #[derive(Clone, Copy, PartialEq)]
    enum Answer {
        Setup,
        DismissHint,
        InvalidDraft,
        Claude,
    }
    use Answer::*;
    for answer in [Setup, DismissHint, InvalidDraft, Claude] {
        let mut app = cx.new_app();
        let (state, _) = launcher_state(false);
        let mut listed = state[0].entries[0].clone();
        listed.value["tabs"] = json!([{"id":"t1"}]);
        let mut window = waiting(&mut app, state, true);
        replace_with(&mut window, "a", WAITING_TEXT);
        let (button, path) = if answer == Claude {
            click(window.cx, "launcher-harness-Claude (Farhelm)");
            settle(window.cx);
            click(window.cx, "launcher-launch");
            ("prompt-confirm", "/api/preferences")
        } else {
            // A click picks Grok without pressing Launch. Enter would already authorize replacement
            // while the read waits, masking a missed answer here.
            click(window.cx, "launcher-harness-Grok Build 2.x");
            let read = view_tests::grok_read(&mut window.helm, window.cx);
            view_tests::answer_read(&mut window.helm, window.cx, read, Some(false));
            assert!(test_support::label(window.cx, "hook-setup-consent").is_some());
            if answer == InvalidDraft {
                crate::launcher::folder_default_tests::edit_draft(window.cx, |draft| {
                    draft.edit_wrapper("'unclosed".into());
                });
                assert_eq!(view_tests::draft(window.cx).agent.wrapper, "'unclosed");
            }
            if answer == DismissHint {
                ("prompt-alternative-0", "/api/preferences")
            } else {
                ("prompt-confirm", "/api/agent-hook-setup/grok")
            }
        };
        let send = matches!(answer, DismissHint | InvalidDraft);
        let expected = if send { WAITING_TEXT } else { DISCARDED_TEXT };
        refuse_save(&mut window, button, path, expected);
        window.push_row(listed);
        ready(&mut window, send);
    }
}

/// A YOLO refusal can leave the form in a notice. Open a tab after the refusal so only the
/// permanent answer can account for the discard, independently of the first Replace attempt.
#[gpui::test]
fn permanent_yolo_consent_on_a_returned_form_discards_early_typing(cx: &mut TestAppContext) {
    let (state, _) = launcher_state(false);
    let mut listed = state[0].entries[0].clone();
    listed.value["tabs"] = json!([{"id":"t1"}]);
    let mut window = open(cx, state);
    window.go_live(window.stream_of(None), "agent");
    open_form(&mut window, "a");
    click(window.cx, "launcher-launch");
    let request = sent(&mut window, "/api/sessions/a/replace");
    keys(window.cx, "x");
    refuse_for_yolo(&mut window.helm, window.cx, request);
    let notice = "notice-open-launcher-LaunchNotStarted";
    assert!(drawn(window.cx, notice));
    // The key used to move on above belongs to the agent.
    assert!(window.typed_into(window.stream_of(None)));
    let request = window.start_opening();
    keys(window.cx, "x enter");
    window.reply_open(request, "t1");
    click(window.cx, notice);
    settle(window.cx);
    assert_eq!(
        test_support::label(window.cx, "prompt").as_deref(),
        Some("Confirm YOLO launch")
    );
    refuse_save(
        &mut window,
        "prompt-alternative-1",
        "/api/hosts/9/yolo-without-asking",
        DISCARDED_TEXT,
    );
    window.push_row(listed);
    ready(&mut window, false);
}

/// There is no lost typing to report when Stop starts on an empty opening tab. It must
/// still reject a first key typed later, or otherwise give way to the live shell as usual.
#[gpui::test]
fn a_stop_before_typing_only_reports_a_discard_on_the_first_key(cx: &mut TestAppContext) {
    for type_later in [true, false] {
        let mut app = cx.new_app();
        let mut state = skipping(&[]);
        state.push(menu_tests::plain_hosts());
        let mut window = waiting(&mut app, state, false);
        click(window.cx, "session-header-stop");
        sent(&mut window, "/api/sessions/a/stop");
        assert_message(&mut window, WAITING_TEXT);
        if type_later {
            // Stop can leave focus in the header.
            click(window.cx, "terminal-opening");
            assert_opening_focused(&mut window);
            // Scrolling has no effect here and doesn't count as typing.
            keys(window.cx, "shift-pageup");
            assert_message(&mut window, WAITING_TEXT);
            keys(window.cx, "x");
            assert_message(&mut window, DISCARDED_TEXT);
        }
        window.push_tabs(&["t1"]);
        let shell = window.stream_of(Some("t1"));
        window.go_live(shell, "shell");
        assert!(!window.typed_into(shell));
        if type_later {
            assert_message(&mut window, DISCARDED_TEXT);
        } else {
            assert!(!drawn(window.cx, "terminal-opening"));
            assert_eq!(window.chosen().as_deref(), Some("t1"));
        }
    }
}

/// A question can affect more than one session. Even a question about another one must
/// prevent delivery, but only while it is still on screen. Use b's launcher so the refused
/// Replace itself can't account for the discard in a.
#[gpui::test]
fn an_open_question_prevents_delivery(cx: &mut TestAppContext) {
    for launcher in [false, true] {
        let mut app = cx.new_app();
        let state = if launcher {
            launcher_state(false).0
        } else {
            menu_tests::plain_snapshot(&[(session("a"), 0), (session("b"), 0)], false)
        };
        let mut listed = state[0].entries[0].clone();
        listed.value["tabs"] = json!([{"id":"t1"}]);
        let mut window = waiting(&mut app, state, true);
        if launcher {
            replace_with(&mut window, "b", WAITING_TEXT);
            click(window.cx, "launcher-launch");
            let request = sent(&mut window, "/api/sessions/b/replace");
            refuse_for_yolo(&mut window.helm, window.cx, request);
            assert!(drawn(window.cx, "launcher-source-warning"));
        } else {
            click(window.cx, "session-header-stop");
        }
        assert!(drawn(window.cx, "prompt-cancel"));
        window.push_row(listed);
        assert!(drawn(window.cx, "prompt-cancel"));
        assert_message(&mut window, OPENING_TEXT);
        ready(&mut window, false);
    }
}

/// The recovery card and its inline Replace question have no layer. Keep another tab
/// listed so the card itself doesn't end the wait, and choose it to expose the question.
#[gpui::test]
fn a_recovery_question_prevents_delivery_behind_the_card(cx: &mut TestAppContext) {
    let mut window = waiting(cx, snapshot(&["t2"]), true);
    window.push_missing(&["t2", "t1"]);
    assert_message(&mut window, OPENING_TEXT);
    click(window.cx, AGENT_TAB_ID);
    assert!(drawn(window.cx, CARD));
    click(window.cx, "session-card-replace");
    assert!(drawn(window.cx, "prompt-cancel"));
    assert!(notice_texts(&mut window).is_empty());
    let shell = window.stream_of(Some("t1"));
    window.go_live(shell, "shell");
    assert!(!window.typed_into(shell));
    let message = "Your input for a new terminal tab in a couldn't be sent and was discarded. If that terminal is open, try again there.";
    assert_eq!(notice_texts(&mut window), [message]);
    assert_eq!(
        test_support::notice_words(window.cx).as_deref(),
        Some(message)
    );
}

/// Sending a held command is safe beside a form or menu, after cancellation, and during
/// work that leaves shell tabs alone. In particular a hidden question can outlive its row.
#[gpui::test]
fn only_a_shown_question_or_an_action_ending_the_session_stops_delivery(cx: &mut TestAppContext) {
    #[derive(Clone, Copy)]
    enum Safe {
        Rename,
        Restart,
        Suspend,
        CancelStop,
        Menu,
        Form,
        CancelLaunch,
        ApprovedStop,
        HiddenQuestion,
    }
    use Safe::*;
    for action in [
        Rename,
        Restart,
        Suspend,
        CancelStop,
        Menu,
        Form,
        CancelLaunch,
        ApprovedStop,
        HiddenQuestion,
    ] {
        let mut app = cx.new_app();
        let mut state = snapshot(&[]);
        match action {
            Form | CancelLaunch => state = launcher_state(false).0,
            ApprovedStop => state.push(crate::approvals::region_tests::waiting(&[])),
            Suspend => state.push(env::registry(&env::environment_host(
                env::Provider::Sandbox,
                env::connected(),
            ))),
            _ => state.push(menu_tests::plain_hosts()),
        }
        let mut listed = state[0].entries[0].clone();
        listed.value["tabs"] = json!([{"id":"t1"}]);
        let mut window = waiting(&mut app, state, true);
        window.push_row(listed);
        match action {
            Rename => {
                click(window.cx, "session-menu-a");
                click(window.cx, "session-menu-rename");
                assert!(window.focus_inside("rename-title"));
                keys(window.cx, "n enter");
                sent(&mut window, "/api/sessions/a/rename");
            }
            Restart => {
                window.send_restart();
            }
            Suspend => {
                click(window.cx, "session-menu-a");
                click(window.cx, "session-menu-suspend");
                sent(&mut window, "/api/sessions?host=2");
            }
            CancelStop => {
                click(window.cx, "session-header-stop");
                click(window.cx, "prompt-cancel");
            }
            Menu => {
                click(window.cx, "session-menu-a");
                assert!(drawn(window.cx, "session-menu-rename"));
            }
            Form => replace_with(&mut window, "a", OPENING_TEXT),
            CancelLaunch => {
                replace_with(&mut window, "a", OPENING_TEXT);
                click(window.cx, "launcher-harness-Claude (Farhelm)");
                settle(window.cx);
                click(window.cx, "launcher-launch");
                click(window.cx, "prompt-cancel");
                assert!(drawn(window.cx, "launcher-source-warning"));
            }
            ApprovedStop => {
                use crate::approvals::region_tests::{push, stop};
                use farhelm_proto::approvals::ApprovalAction;
                let mut request = stop("r", "buildbox");
                let ApprovalAction::Stop { target, .. } = &mut request.action else {
                    unreachable!()
                };
                target.id = "a".into();
                push(&mut window.helm, &[request], &[]);
                settle(window.cx);
                test_support::advance(window.cx, crate::approvals::answers::ARM_DELAY);
                click(window.cx, "approval-r-answer-allow");
                sent(&mut window, "/api/approvals/r");
            }
            HiddenQuestion => {
                click(window.cx, "session-menu-b");
                click(window.cx, "session-menu-replace");
                click(window.cx, "prompt-confirm");
                let request = sent(&mut window, "/api/sessions/b/replace");
                refuse_for_yolo(&mut window.helm, window.cx, request);
                assert!(drawn(window.cx, "prompt-cancel"));
                window.helm.push(change(filtered(&["a"], 2, 1), &[], &[]));
                settle(window.cx);
                assert!(!drawn(window.cx, "session-row-b"));
                assert!(!drawn(window.cx, "prompt-cancel"));
                assert!(
                    window
                        .cx
                        .update(|_, cx| crate::session_list::replace_yolo::open("b", cx))
                );
            }
        }
        assert_message(&mut window, OPENING_TEXT);
        ready(&mut window, true);
    }
}
