//! Drive sign-in through the real window and fake pushed collections so focus and wire behavior share the same test.

use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::provisioning::{ProvisioningOperation, ProvisioningView, RunStatus};
use farhelm_proto::ui_channel::{
    Collection, CollectionChanges, CollectionState, ConnectionFailure, ConnectionStage,
    HostStateView, HostView, KeyedEntry, Preferences, SignInOutcome, SshConnectionPurpose,
    SshQuestion,
};
use gpui::{Modifiers, TestAppContext, VisualTestContext, point, px, size};
use serde_json::json;

use crate::hosts::HOST_WORK_PENDING;
use crate::hosts::tests::{aliased, connected, connecting, host, hosts, progress, run, start_work};
use crate::operations::{OpKey, Work};
use crate::session;
use crate::session_list::host_rail::tests::{answer_everything, hover_help};
use crate::session_list::menu::LAUNCH_PENDING;
use crate::session_list::tests::{Fixture, listing, preferences_state, session as listed};
use crate::test_support::{
    MainWindow, any_open, click, focused_handle, focused_id, frame, keys, label, last_label, meta,
    open_main, request_focus, settle, terminal_focused,
};

const FIRST: &str = "question-one";
const SECOND: &str = "question-two";
const FIELD: &str = "ssh-sign-in-answer";
const ANSWER: &str = "host-attention-sign-in-2";

/// GPUI Kit gives every input the same inner id. Walk the focused node's ancestry to find this form's field wrapper.
fn answer_focused(cx: &mut VisualTestContext) -> bool {
    let nodes = frame(cx);
    nodes.iter().filter(|node| node.flags.focused).any(|node| {
        let mut at = Some(node);
        while let Some(node) = at {
            if node.element_id.as_deref() == Some(FIELD) {
                return true;
            }
            at = node.parent.map(|parent| &nodes[parent]);
        }
        false
    })
}

pub(crate) fn remote(id: i64, alias: &str, state: HostStateView) -> HostView {
    aliased(
        host(id, "ssh", state),
        alias,
        &format!("dev@{alias}.example.invalid"),
    )
}

/// Start a fresh sessions attempt. Tests continuing it supply the original
/// attempt id and clear first_prompt if SSH already took an answer.
pub(crate) fn question(id: &str, host: i64, prompt: &str, notice: bool) -> SshQuestion {
    SshQuestion {
        id: id.to_owned(),
        attempt: id.to_owned(),
        target: farhelm_proto::ui_channel::SshQuestionTarget::Host { host },
        purpose: SshConnectionPurpose::Sessions,
        startup: false,
        new_address: None,
        prompt: prompt.to_owned(),
        first_prompt: !notice,
        repeated_prompt: false,
        notice,
        link: None,
        expires_at: i64::MAX,
    }
}

/// Name the first-dial premise explicitly. A question from any later attempt uses the ordinary fixture above.
pub(crate) fn startup_question(id: &str, host: i64, prompt: &str, notice: bool) -> SshQuestion {
    SshQuestion {
        startup: true,
        ..question(id, host, prompt, notice)
    }
}

/// The full collection names each question by its reply id, just as the production helm does.
pub(crate) fn questions(questions: &[SshQuestion]) -> CollectionState {
    let order = questions
        .iter()
        .map(|question| question.id.as_str())
        .collect::<Vec<_>>();
    CollectionState {
        collection: Collection::SshQuestions,
        meta: meta(&order),
        entries: questions
            .iter()
            .map(|question| KeyedEntry {
                key: question.id.clone(),
                value: serde_json::to_value(question).unwrap(),
            })
            .collect(),
    }
}

fn publish(
    helm: &mut FakeHelm,
    pending: &[SshQuestion],
    gone: &[&str],
    cx: &mut VisualTestContext,
) {
    let state = questions(pending);
    helm.push(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: state.entries,
        remove: gone.iter().map(|id| (*id).to_owned()).collect(),
    });
    settle(cx);
}

/// Keep one ordinary local session alive so the tests can observe input sent to an actual terminal widget.
fn open<'a>(
    cx: &'a mut TestAppContext,
    pending: &[SshQuestion],
    remote_state: HostStateView,
) -> MainWindow<'a> {
    open_with_remote_states(cx, pending, [remote_state, connected()])
}

/// A startup handoff can begin while both remote connections are waiting for a user's answer.
fn open_with_remote_states<'a>(
    cx: &'a mut TestAppContext,
    pending: &[SshQuestion],
    remote_states: [HostStateView; 2],
) -> MainWindow<'a> {
    open_session(cx, listed("local").host(1), pending, remote_states)
}

/// [`open_with_remote_states`] with `open` as the open session, so that a test can look at the card a session shows
/// while its host needs a sign-in.
fn open_session<'a>(
    cx: &'a mut TestAppContext,
    open: Fixture,
    pending: &[SshQuestion],
    [build, bench]: [HostStateView; 2],
) -> MainWindow<'a> {
    let mut window = open_main(
        cx,
        vec![
            listing(&["local"], &[open]),
            preferences_state(Preferences {
                welcome_seen: Some(true),
                visit_history: vec!["local".to_owned()],
                ..Preferences::default()
            }),
            hosts(&[
                host(1, "local", connected()),
                remote(2, "build-box", build),
                remote(3, "bench-box", bench),
            ]),
            questions(pending),
            crate::approvals::region_tests::waiting(&[]),
            // Without a first state the store ignores every later change to a collection.
            CollectionState {
                collection: Collection::SshSignInCompletions,
                meta: meta(&[]),
                entries: Vec::new(),
            },
            progress(&[]),
        ],
    );
    window.cx.simulate_resize(size(px(1000.), px(700.)));
    settle(window.cx);
    answer_everything(&mut window.helm);
    settle(window.cx);
    window
}

/// The new host's setup master can ask and finish before the sessions master has any question. The accepted
/// setup answer carries the Add action to that distinct master while the user is still waiting for it. The run is
/// still going when the sessions question arrives: setup's last step waits for the sessions connection, so it
/// cannot finish while that connection is asking.
#[gpui::test]
fn add_run_focuses_the_sessions_question_while_setup_waits_for_it(cx: &mut TestAppContext) {
    let mut app = open(cx, &[], connecting(1, None));
    keys(app.cx, "escape");
    let run = run(2, ProvisioningOperation::Add, RunStatus::Running);
    let progress_state = |view| {
        let state = progress(&[view]);
        CollectionChanges {
            collection: state.collection,
            meta: state.meta,
            upsert: state.entries,
            remove: Vec::new(),
        }
    };
    app.helm.push(progress_state(run));
    settle(app.cx);
    app.cx.update(|window, cx| {
        let mark = crate::focus::Mark::take(cx);
        super::started_run(2, "run-2".to_owned(), true, mark, window, cx);
    });
    let mut setup = question(FIRST, 2, "Setup verification code:", false);
    setup.purpose = SshConnectionPurpose::Setup;
    publish(&mut app.helm, &[setup], &[], app.cx);
    assert!(answer_focused(app.cx), "the setup question opened first");
    keys(app.cx, "7 enter");
    let command = app
        .helm
        .commands()
        .into_iter()
        .find(|cmd| cmd.path == format!("/api/ssh-questions/{FIRST}"))
        .expect("the setup answer was sent");
    publish(&mut app.helm, &[], &[FIRST], app.cx);
    app.helm.reply(command.id, 204, None);
    settle(app.cx);
    assert!(!any_open(app.cx), "the sessions question has yet to arrive");

    publish(
        &mut app.helm,
        &[question(SECOND, 2, "Sessions verification code:", false)],
        &[],
        app.cx,
    );
    assert!(
        answer_focused(app.cx),
        "the separate master opened on its answer field while the run waits"
    );
}

/// Cancel is safe until there's an answer to lose. Once there is, a fresh Enter after
/// leaving a card must neither send nor reveal the answer, nor cancel the sign-in.
#[gpui::test]
fn a_card_returns_to_the_ssh_question_without_sending_revealing_or_cancelling(
    cx: &mut TestAppContext,
) {
    use crate::actions::FOCUS_APPROVAL_CHORD;
    use crate::approvals::region_tests::{push, stop};
    use crate::test_support::focus_in;

    let first = startup_question(FIRST, 2, "Password:", false);
    let mut app = open(cx, &[first], connecting(1, None));
    assert!(answer_focused(app.cx));
    let reach_cancel = |cx: &mut VisualTestContext| {
        for _ in 0..6 {
            if focused_id(cx).as_deref() == Some("ssh-sign-in-cancel") {
                return;
            }
            keys(cx, "tab");
        }
        panic!("Tab did not reach Cancel");
    };
    let visit_card = |cx: &mut VisualTestContext| {
        reach_cancel(cx);
        keys(cx, FOCUS_APPROVAL_CHORD);
        assert!(focus_in(cx, "approval-r-from-copy"));
    };
    push(&mut app.helm, &[stop("r", "box")], &[]);
    settle(app.cx);
    visit_card(app.cx);
    keys(app.cx, "escape");
    assert_eq!(focused_id(app.cx).as_deref(), Some("ssh-sign-in-cancel"));
    keys(app.cx, "tab tab");
    assert!(answer_focused(app.cx));
    keys(app.cx, "m n p");

    for escape in [true, false] {
        visit_card(app.cx);
        if escape {
            keys(app.cx, "escape");
        } else {
            push(&mut app.helm, &[], &["r"]);
            settle(app.cx);
        }
        assert_eq!(
            focused_id(app.cx).as_deref(),
            Some("ssh-sign-in-answer-row")
        );
        keys(app.cx, "enter");
        assert_eq!(
            label(app.cx, "ssh-sign-in-visibility").as_deref(),
            Some("Show")
        );
        assert!(
            app.helm
                .commands()
                .iter()
                .all(|cmd| !cmd.path.contains("/ssh-questions/")
                    && !cmd.path.contains("/approvals/"))
        );
    }

    // Show deliberately, now that the card can't cover the button, to check the
    // text itself survived both returns. Tab still reaches the real Cancel.
    click(app.cx, "ssh-sign-in-visibility");
    assert!(
        frame(app.cx)
            .into_iter()
            .flat_map(|node| node.texts)
            .any(|text| text.text.contains("mnp"))
    );
    reach_cancel(app.cx);
    keys(app.cx, "enter");
    let command = app
        .helm
        .commands()
        .into_iter()
        .find(|cmd| cmd.path == format!("/api/ssh-questions/{FIRST}"))
        .expect("deliberate Cancel reached the helm");
    assert_eq!(command.body, Some(json!({ "action": "cancel" })));
}

/// A startup question opens on its answer field before any key or click. Enter sends the exact question id, then
/// an accepted reply hands focus to another host that was waiting when the user sent it.
/// A touch notice needs an instruction alongside SSH's prompt because there's no field or Send button.
#[gpui::test]
fn startup_opens_the_question_and_send_can_focus_the_next_one(cx: &mut TestAppContext) {
    let first = startup_question(FIRST, 2, "Verification code: ", false);
    let second = question(SECOND, 3, "Confirm user presence for key", true);
    let waiting = HostStateView::Connecting {
        attempt: 0,
        stage: ConnectionStage::WaitingForSignIn,
        last_error: None,
    };
    let mut app = open_with_remote_states(cx, &[first, second.clone()], [waiting.clone(), waiting]);
    assert!(answer_focused(app.cx));
    assert_eq!(label(app.cx, ANSWER).as_deref(), Some("Answer"));

    keys(app.cx, "1 2 3 enter");
    let command = app
        .helm
        .commands()
        .into_iter()
        .find(|cmd| cmd.path.contains("/ssh-questions/"))
        .unwrap();
    assert_eq!(command.path, format!("/api/ssh-questions/{FIRST}"));
    assert_eq!(
        command.body,
        Some(json!({ "action": "send", "answer": "123" }))
    );

    publish(&mut app.helm, &[second], &[FIRST], app.cx);
    assert!(
        !any_open(app.cx),
        "the collection retired the answered question before the reply"
    );
    app.helm.reply(command.id, 204, None);
    settle(app.cx);
    assert_eq!(focused_id(app.cx).as_deref(), Some("ssh-sign-in-cancel"));
    assert!(
        frame(app.cx)
            .iter()
            .all(|node| node.element_id.as_deref() != Some(FIELD)),
        "a touch notice has no input"
    );
    assert!(
        label(app.cx, "ssh-sign-in-send").is_none(),
        "a touch notice has no Send"
    );
    assert_eq!(
        label(app.cx, "ssh-sign-in-explanation").as_deref(),
        Some("Touch your security key to continue.")
    );
    assert_eq!(
        label(app.cx, "ssh-sign-in-question-0").as_deref(),
        Some("Confirm user presence for key")
    );
    publish(&mut app.helm, &[], &[SECOND], app.cx);
    assert!(!any_open(app.cx), "the helper's exit removes the notice");
}

/// A physical touch is outside Farhelm. The same SSH process can follow it with a prompt, but a later reconnect
/// cannot borrow that focus opportunity after the answer was sent and the process finished.
#[gpui::test]
fn a_touch_and_answer_only_hand_focus_to_the_same_attempt_or_already_waiting_hosts(
    cx: &mut TestAppContext,
) {
    let touch = question(FIRST, 2, "Confirm user presence for key", true);
    let mut followup = question(SECOND, 2, "Verification code:", false);
    followup.attempt = touch.attempt.clone();
    let mut app = open(cx, &[touch], connected());
    assert!(
        !any_open(app.cx),
        "premise: the reconnect notice waits in the sidebar"
    );
    click(app.cx, ANSWER);
    assert_eq!(focused_id(app.cx).as_deref(), Some("ssh-sign-in-cancel"));

    publish(&mut app.helm, &[followup], &[FIRST], app.cx);
    assert!(answer_focused(app.cx));
    keys(app.cx, "9 enter");
    let command = app
        .helm
        .commands()
        .into_iter()
        .find(|cmd| cmd.path.contains("/ssh-questions/"))
        .unwrap();
    assert_eq!(command.path, format!("/api/ssh-questions/{SECOND}"));
    publish(&mut app.helm, &[], &[SECOND], app.cx);
    app.helm.reply(command.id, 204, None);
    settle(app.cx);
    assert!(!any_open(app.cx));

    publish(
        &mut app.helm,
        &[question("later-drop", 2, "Password:", false)],
        &[],
        app.cx,
    );
    assert_eq!(label(app.cx, ANSWER).as_deref(), Some("Answer"));
    assert!(
        !any_open(app.cx),
        "a later reconnect needs fresh intent even on the same host"
    );

    // Completing a touch notice can hand focus only to the same attempt.
    let touch = question("another-touch", 2, "Confirm user presence for key", true);
    publish(&mut app.helm, &[touch], &["later-drop"], app.cx);
    click(app.cx, ANSWER);
    assert_eq!(focused_id(app.cx).as_deref(), Some("ssh-sign-in-cancel"));
    publish(
        &mut app.helm,
        &[question("unrelated", 2, "Password:", false)],
        &["another-touch"],
        app.cx,
    );
    assert!(
        !any_open(app.cx),
        "the unrelated attempt waits in the sidebar"
    );
    assert_eq!(label(app.cx, ANSWER).as_deref(), Some("Answer"));
}

/// A pending action can be laid out below the visible attention region. The automatic popover must wait until it
/// has scrolled that control into view. The clipped row is never an acceptable placement.
#[gpui::test]
fn startup_reveals_the_waiting_row_before_anchoring_the_popup(cx: &mut TestAppContext) {
    use crate::session_list::host_rail::tests::unreachable;
    use crate::test_support::bounds;

    const ACTION: &str = "host-attention-sign-in-17";
    let mut fleet = vec![host(1, "local", connected())];
    fleet.extend((2..17).map(|id| remote(id, "offline", unreachable())));
    fleet.push(remote(17, "sign-in-box", HostStateView::SignInNeeded));
    let mut app = open_main(
        cx,
        vec![
            listing(&[], &[]),
            preferences_state(Preferences {
                welcome_seen: Some(true),
                ..Preferences::default()
            }),
            hosts(&fleet),
            questions(&[]),
        ],
    );
    app.cx.simulate_resize(size(px(1000.), px(600.)));
    settle(app.cx);
    answer_everything(&mut app.helm);
    settle(app.cx);
    let in_view = |cx: &mut VisualTestContext| {
        let body = bounds(cx, "host-attention-body");
        frame(cx)
            .iter()
            .any(|node| node.element_id.as_deref() == Some(ACTION) && body.intersects(&node.bounds))
    };
    assert!(
        !in_view(app.cx),
        "the premise: the sign-in action starts below the fold"
    );

    publish(
        &mut app.helm,
        &[startup_question(FIRST, 17, "Password:", false)],
        &[],
        app.cx,
    );
    assert!(in_view(app.cx));
    assert!(answer_focused(app.cx));
}

/// Typing in a live terminal ends the startup focus opportunity. A later prompt leaves Enter and ordinary keys
/// with the program, then an explicit Answer opens the field and Cancel sends no answer.
#[gpui::test]
fn an_ssh_question_mid_work_waits_without_taking_terminal_input(cx: &mut TestAppContext) {
    let mut app = open(cx, &[], connected());
    app.terminal_live();
    keys(app.cx, "x");
    assert_eq!(
        app.program_input(),
        1,
        "premise: the program accepted the first key"
    );
    publish(
        &mut app.helm,
        &[startup_question(FIRST, 2, "Verification code:", false)],
        &[],
        app.cx,
    );
    assert_eq!(label(app.cx, ANSWER).as_deref(), Some("Answer"));
    assert!(!any_open(app.cx));
    assert!(terminal_focused(app.cx));
    keys(app.cx, "a enter");
    assert_eq!(app.program_input(), 2);

    click(app.cx, ANSWER);
    assert!(answer_focused(app.cx));
    keys(app.cx, "m n p");
    let sees_answer = |cx: &mut VisualTestContext| {
        frame(cx)
            .into_iter()
            .flat_map(|node| node.texts)
            .any(|text| text.text.contains("mnp"))
    };
    assert!(!sees_answer(app.cx), "the answer starts masked");
    click(app.cx, "ssh-sign-in-visibility");
    assert_eq!(
        label(app.cx, "ssh-sign-in-visibility").as_deref(),
        Some("Hide")
    );
    assert!(sees_answer(app.cx), "Show displays the same answer");
    click(app.cx, "ssh-sign-in-visibility");
    assert!(!sees_answer(app.cx), "Hide masks the answer again");
    click(app.cx, "ssh-sign-in-cancel");
    let command = app
        .helm
        .commands()
        .into_iter()
        .find(|cmd| cmd.path.contains("/ssh-questions/"))
        .unwrap();
    assert_eq!(command.path, format!("/api/ssh-questions/{FIRST}"));
    assert_eq!(command.body, Some(json!({ "action": "cancel" })));
}

/// Force focus past the accessibility guard to check recovery. The question's popup lies over the page, and without
/// recovery the rest of a password would go to the agent in the terminal behind it (R-XBPQ5).
///
/// With the terminal live and the answer field open, a forced move to the terminal returns to the field, and what is
/// typed then is the answer. The program gets none of it.
#[gpui::test]
fn a_focus_request_for_the_terminal_leaves_the_answer_in_its_field(cx: &mut TestAppContext) {
    let mut app = open(cx, &[], connected());
    app.terminal_live();
    let terminal = focused_handle(app.cx);
    let asked = startup_question(FIRST, 2, "Verification code:", false);
    publish(&mut app.helm, &[asked], &[], app.cx);
    click(app.cx, ANSWER);
    keys(app.cx, "1");
    request_focus(app.cx, &terminal);
    keys(app.cx, "2 enter");
    let command = app
        .helm
        .commands()
        .into_iter()
        .find(|command| command.path.contains("/ssh-questions/"))
        .expect("Enter sent the answer");
    assert_eq!(
        command.body,
        Some(json!({ "action": "send", "answer": "12" }))
    );
    assert_eq!(app.program_input(), 0);
}

/// Expiry travels in the same update as removal. Deliberately leave the display time far in the future to
/// prove a clock change cannot make this look like an ordinary withdrawal.
pub(crate) fn expire_question(
    helm: &mut FakeHelm,
    id: &str,
    pending: &[SshQuestion],
    cx: &mut VisualTestContext,
) {
    let state = questions(pending);
    helm.push_with_expiry(
        CollectionChanges {
            collection: state.collection,
            meta: state.meta,
            upsert: state.entries,
            remove: vec![id.to_owned()],
        },
        vec![id.to_owned()],
    );
    settle(cx);
}

/// A password can straddle the deadline. Neither its last characters nor Enter may reach the program or
/// another waiting question, even if the helm's removal arrives while the user is still typing.
#[gpui::test]
fn an_expired_question_keeps_typing_out_of_the_terminal_until_dismissed(cx: &mut TestAppContext) {
    use crate::test_support::focus_in;

    let mut app = open(cx, &[], connected());
    app.terminal_live();
    keys(app.cx, "x");
    assert_eq!(app.program_input(), 1, "the terminal accepts input");

    let asked = question(FIRST, 2, "Password:", false);
    app.cx
        .update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    let waiting = question(SECOND, 3, "Verification code:", false);
    publish(&mut app.helm, &[asked, waiting.clone()], &[], app.cx);
    click(app.cx, ANSWER);
    click(app.cx, "ssh-sign-in-visibility");
    assert!(answer_focused(app.cx));
    keys(app.cx, "m n p");
    let partial_answer_drawn = |cx: &mut VisualTestContext| {
        frame(cx)
            .into_iter()
            .flat_map(|node| node.texts)
            .any(|text| text.text.contains("mnp"))
    };
    assert!(partial_answer_drawn(app.cx));

    expire_question(&mut app.helm, FIRST, &[waiting], app.cx);
    assert!(focus_in(app.cx, "ssh-sign-in-popover"));
    assert!(!partial_answer_drawn(app.cx));
    assert!(
        frame(app.cx)
            .iter()
            .all(|node| node.element_id.as_deref() != Some(FIELD))
    );
    assert!(label(app.cx, "ssh-sign-in-send").is_none());
    keys(app.cx, "q enter");
    assert!(any_open(app.cx));

    assert!(focus_in(app.cx, "ssh-sign-in-popover"));
    assert!(!answer_focused(app.cx));
    keys(app.cx, "r s enter");
    assert_eq!(app.program_input(), 0);
    assert!(focus_in(app.cx, "ssh-sign-in-popover"));
    keys(app.cx, "escape");
    assert!(!any_open(app.cx));
    assert!(terminal_focused(app.cx));
    assert!(
        app.helm
            .commands()
            .iter()
            .all(|cmd| !cmd.path.contains("/ssh-questions/")),
        "neither a late answer nor a cancellation should go to the helm"
    );
}

/// Retiring a focused Send must not turn a last Enter into Dismiss.
#[gpui::test]
fn expiry_recovers_send_to_the_expired_message(cx: &mut TestAppContext) {
    let mut app = open(cx, &[], connected());
    let asked = question(FIRST, 2, "Password:", false);
    publish(&mut app.helm, &[asked], &[], app.cx);
    click(app.cx, ANSWER);
    assert!(answer_focused(app.cx));
    for _ in 0..8 {
        if focused_id(app.cx).as_deref() == Some("ssh-sign-in-send") {
            break;
        }
        keys(app.cx, "tab");
    }
    assert_eq!(focused_id(app.cx).as_deref(), Some("ssh-sign-in-send"));
    expire_question(&mut app.helm, FIRST, &[], app.cx);
    keys(app.cx, "enter");
    assert!(crate::test_support::focus_in(app.cx, "ssh-sign-in-expired"));
    click(app.cx, "ssh-sign-in-cancel");
    assert!(!any_open(app.cx));
}

/// Removal precedes the receipt. An answer still in flight when the helm expires the ID must leave the notice
/// open, while an accepted answer must close normally even if the display clock says the deadline passed.
#[gpui::test]
fn the_helm_decides_whether_an_answer_arrived_in_time(cx: &mut TestAppContext) {
    for expired in [false, true] {
        let mut app = open(cx, &[], connected());
        let mut asked = question(FIRST, 2, "Password:", false);
        asked.expires_at = 1;
        publish(&mut app.helm, &[asked], &[], app.cx);
        click(app.cx, ANSWER);
        assert!(answer_focused(app.cx));
        keys(app.cx, "x enter");
        let sent = app
            .helm
            .commands()
            .into_iter()
            .find(|cmd| cmd.path.contains("/ssh-questions/"))
            .unwrap();
        if expired {
            expire_question(&mut app.helm, FIRST, &[], app.cx);
        } else {
            publish(&mut app.helm, &[], &[FIRST], app.cx);
        }
        assert_eq!(any_open(app.cx), expired);
        app.helm
            .reply(sent.id, if expired { 404 } else { 204 }, None);
        settle(app.cx);
        assert_eq!(any_open(app.cx), expired);
        if expired {
            assert!(label(app.cx, "ssh-sign-in-send").is_none());
            keys(app.cx, "escape");
        }
    }
}

/// A window left untouched since launch can still receive a later Sessions question. The next key
/// stays with the selected terminal even though the sidebar now has a live Answer action.
#[gpui::test]
fn a_later_question_keeps_focus_in_an_untouched_window(cx: &mut TestAppContext) {
    let mut app = open(cx, &[], connected());
    app.terminal_live();
    assert!(terminal_focused(app.cx), "premise: the terminal has focus");
    publish(
        &mut app.helm,
        &[question(FIRST, 2, "Verification code:", false)],
        &[],
        app.cx,
    );
    assert_eq!(label(app.cx, ANSWER).as_deref(), Some("Answer"));
    assert!(!any_open(app.cx));
    assert!(terminal_focused(app.cx));
    keys(app.cx, "x");
    assert_eq!(app.program_input(), 1);
}

/// An automatic Update's Setup question arrives without a manual input mark. Keep the selected terminal
/// focused even in an untouched window, and open the question only when the user presses Answer.
#[gpui::test]
fn an_automatic_setup_question_keeps_focus_in_an_untouched_window(cx: &mut TestAppContext) {
    let mut app = open(cx, &[], connected());
    app.terminal_live();
    assert!(terminal_focused(app.cx), "premise: the terminal has focus");
    let mut setup = question(FIRST, 2, "Setup verification code:", false);
    setup.purpose = SshConnectionPurpose::Setup;
    publish(&mut app.helm, &[setup], &[], app.cx);
    assert_eq!(label(app.cx, ANSWER).as_deref(), Some("Answer"));
    assert!(!any_open(app.cx));
    assert!(terminal_focused(app.cx));
    keys(app.cx, "x");
    assert_eq!(app.program_input(), 1);
    click(app.cx, ANSWER);
    assert!(answer_focused(app.cx));
}

/// After a Sessions answer, a new Setup question on the very same host has its own attempt.
/// It cannot inherit the Sessions focus handoff while the answer is still being acknowledged.
#[gpui::test]
fn automatic_setup_on_the_same_host_does_not_inherit_sessions_focus(cx: &mut TestAppContext) {
    let mut app = open(cx, &[], connected());
    app.terminal_live();
    publish(
        &mut app.helm,
        &[question(FIRST, 2, "Sessions verification code:", false)],
        &[],
        app.cx,
    );
    click(app.cx, ANSWER);
    assert!(
        answer_focused(app.cx),
        "premise: the Sessions question owned focus"
    );
    keys(app.cx, "7 enter");
    let send = app
        .helm
        .commands()
        .into_iter()
        .find(|command| command.path == format!("/api/ssh-questions/{FIRST}"))
        .expect("the Sessions answer was sent");

    let mut setup = question(SECOND, 2, "Setup verification code:", false);
    setup.purpose = SshConnectionPurpose::Setup;
    publish(&mut app.helm, &[setup], &[FIRST], app.cx);
    app.helm.reply(send.id, 204, None);
    settle(app.cx);
    assert_eq!(label(app.cx, ANSWER).as_deref(), Some("Answer"));
    assert!(!any_open(app.cx));
    assert_eq!(
        focused_id(app.cx).as_deref(),
        Some(ANSWER),
        "closing the Sessions form returns focus to Answer"
    );
    click(app.cx, ANSWER);
    assert!(answer_focused(app.cx));
    assert_eq!(
        label(app.cx, "ssh-sign-in-question-0").as_deref(),
        Some("Setup verification code:")
    );
}

/// An explicit Sign in renews the focus opportunity only for the host the user started. Its action uses the normal
/// retry route, and the question can arrive before retry itself returns.
#[gpui::test]
fn explicit_sign_in_waits_for_the_requested_hosts_question(cx: &mut TestAppContext) {
    let mut app = open(cx, &[], HostStateView::SignInNeeded);
    app.terminal_live();
    keys(app.cx, "x");
    assert_eq!(label(app.cx, ANSWER).as_deref(), Some("Sign in"));
    click(app.cx, ANSWER);
    let command = app
        .helm
        .commands()
        .into_iter()
        .find(|cmd| cmd.path.ends_with("/retry"))
        .unwrap();
    assert_eq!(command.path, "/api/hosts/2/retry");
    let other = question(SECOND, 3, "Password:", false);
    publish(&mut app.helm, std::slice::from_ref(&other), &[], app.cx);
    assert!(
        !any_open(app.cx),
        "the press was for the build box, not the bench box"
    );
    publish(
        &mut app.helm,
        &[other, question(FIRST, 2, "Verification code:", false)],
        &[],
        app.cx,
    );
    assert!(answer_focused(app.cx));
    // Both hosts use the same field selector. The distinct prompt identifies the focused form while Retry is out.
    assert_eq!(
        label(app.cx, "ssh-sign-in-question-0").as_deref(),
        Some("Verification code:")
    );
}

/// Keep the previous attempt's evidence on the build box even during a retry.
/// The command belongs in Hosts alone. Only the shorter error belongs on the card.
fn last_attempt(app: &mut MainWindow, state: HostStateView, outcome: Option<SignInOutcome>) {
    let mut build = remote(2, "build-box", state);
    build.connection_failure = Some(ConnectionFailure {
        detail: "SSH sign-in\nCommand: ssh private.invalid".into(),
        sign_in: Some("SSH sign-in".into()),
        sign_in_outcome: outcome,
        loss_incarnation: None,
    });
    let state = hosts(&[
        host(1, "local", connected()),
        build,
        remote(3, "bench-box", connected()),
    ]);
    app.helm.push(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: state.entries,
        remove: Vec::new(),
    });
    settle(app.cx);
}

/// Both connections can ask for the same password. The popover must explain the separate sign-ins
/// even on the first prompt, so a second prompt needn't look like a refusal (R-D1FSJ).
#[gpui::test]
fn a_saved_address_explains_both_ssh_connections(cx: &mut TestAppContext) {
    for (purpose, expected) in [
        (
            SshConnectionPurpose::Sessions,
            "For sessions. Farhelm signs in separately for setup and updates.",
        ),
        (
            SshConnectionPurpose::Setup,
            "For setup and updates. Farhelm signs in separately for sessions.",
        ),
    ] {
        let mut app = open(cx, &[], connecting(2, None));
        let prompt = SshQuestion {
            purpose,
            ..question(FIRST, 2, "Password:", false)
        };
        publish(&mut app.helm, &[prompt], &[], app.cx);
        assert_eq!(label(app.cx, ANSWER).as_deref(), Some("Answer"));
        click(app.cx, ANSWER);
        assert_eq!(
            label(app.cx, "ssh-sign-in-purpose").as_deref(),
            Some(expected)
        );
    }
}

/// A refusal describes the previous attempt. It says nothing about the
/// passphrase just entered when SSH goes on to ask for a code.
#[gpui::test]
fn only_the_first_prompt_of_a_sessions_retry_explains_the_refusal(cx: &mut TestAppContext) {
    let mut app = open(cx, &[], connecting(2, None));
    last_attempt(&mut app, connecting(2, None), Some(SignInOutcome::Rejected));
    let first = question(FIRST, 2, "Key passphrase:", false);
    let second = SshQuestion {
        attempt: first.attempt.clone(),
        first_prompt: false,
        ..question(SECOND, 2, "Verification code:", false)
    };
    publish(&mut app.helm, &[first], &[], app.cx);
    click(app.cx, ANSWER);
    assert!(answer_focused(app.cx));
    assert_eq!(
        label(app.cx, "ssh-sign-in-explanation").as_deref(),
        Some("The last sign-in was not accepted.")
    );
    keys(app.cx, "a enter");
    let command = app
        .helm
        .commands()
        .into_iter()
        .find(|cmd| cmd.path == format!("/api/ssh-questions/{FIRST}"))
        .unwrap();
    publish(&mut app.helm, &[second], &[FIRST], app.cx);
    app.helm.reply(command.id, 204, None);
    settle(app.cx);
    assert_eq!(
        label(app.cx, "ssh-sign-in-question-0").as_deref(),
        Some("Verification code:")
    );
    assert_eq!(label(app.cx, "ssh-sign-in-explanation"), None);
}

/// Setup can ask about a host with a refused sessions connection, even when
/// checking a different address. Only a repeat within this attempt merits a notice.
#[gpui::test]
fn setup_prompts_explain_repeats_without_blaming_an_earlier_sign_in(cx: &mut TestAppContext) {
    for (address, repeated) in [(None, false), (Some("new.invalid"), false), (None, true)] {
        let mut app = open(cx, &[], HostStateView::SignInNeeded);
        last_attempt(
            &mut app,
            HostStateView::SignInNeeded,
            Some(SignInOutcome::Rejected),
        );
        let setup = SshQuestion {
            purpose: SshConnectionPurpose::Setup,
            new_address: address.map(str::to_owned),
            repeated_prompt: repeated,
            first_prompt: !repeated,
            ..question(FIRST, 2, "Key passphrase:", false)
        };
        publish(&mut app.helm, &[setup], &[], app.cx);
        click(app.cx, ANSWER);
        assert_eq!(
            label(app.cx, "ssh-sign-in-question-0").as_deref(),
            Some("Key passphrase:")
        );
        let expected = repeated.then_some(
            "SSH is asking this again. Another server on the way may need the same answer, or the previous one may not have been accepted.",
        );
        assert_eq!(
            label(app.cx, "ssh-sign-in-explanation").as_deref(),
            expected
        );
    }
}

/// An earlier SSH error alone doesn't establish a refusal. Neither a cancelled
/// nor an expired question gives the user a reason to change the next answer.
#[gpui::test]
fn a_sessions_retry_without_a_refusal_shows_only_the_prompt(cx: &mut TestAppContext) {
    for outcome in [
        None,
        Some(SignInOutcome::Cancelled),
        Some(SignInOutcome::Expired),
    ] {
        let mut app = open(cx, &[], connecting(2, None));
        last_attempt(&mut app, connecting(2, None), outcome);
        publish(
            &mut app.helm,
            &[question(FIRST, 2, "Key passphrase:", false)],
            &[],
            app.cx,
        );
        click(app.cx, ANSWER);
        assert!(answer_focused(app.cx));
        assert_eq!(label(app.cx, "ssh-sign-in-explanation"), None);
    }
}

/// The status and action stay the same across failed attempts. Each surface
/// must still expose the specific outcome, even if the phase never changes.
#[gpui::test]
fn sign_in_outcomes_reach_the_sidebar_hosts_and_session_card(cx: &mut TestAppContext) {
    for surface in SURFACES {
        let mut app = open_on(cx, surface);
        if surface == IN_HOSTS {
            click(app.cx, "host-details-toggle");
        }
        for (outcome, words) in [
            (SignInOutcome::Rejected, "SSH refused the last sign-in."),
            (SignInOutcome::Cancelled, "The last sign-in was cancelled."),
            (SignInOutcome::Expired, "The last sign-in prompt expired."),
        ] {
            last_attempt(&mut app, HostStateView::SignInNeeded, Some(outcome));
            assert_eq!(label(app.cx, surface).as_deref(), Some("Sign in"));
            match surface {
                IN_HOSTS => {
                    assert_eq!(
                        label(app.cx, "host-status-2").as_deref(),
                        Some("Sign-in needed")
                    );
                    assert!(
                        crate::hosts::tests::details(&frame(app.cx), 2)
                            .iter()
                            .any(|line| line == words)
                    );
                }
                ON_CARD => {
                    let detail = label(app.cx, "session-unavailable-detail").unwrap();
                    assert!(
                        detail.ends_with(&format!("{words} SSH sign-in")),
                        "{detail}"
                    );
                    assert!(!detail.contains("private.invalid"));
                }
                _ => {
                    let row = label(app.cx, "host-attention-open-2").unwrap();
                    let clause = words.trim_end_matches('.');
                    assert!(row.contains(&format!("Sign-in needed — {clause}")), "{row}");
                    assert!(!row.contains(".;"), "{row}");
                }
            }
        }
    }
}

/// The three places that draw Sign in for a host, each by its button's id: the sidebar's attention row, the host's row
/// in Hosts, and the card over a session on that host.
const SURFACES: [&str; 3] = [ANSWER, IN_HOSTS, ON_CARD];
const IN_HOSTS: &str = "host-sign-in-2";
const ON_CARD: &str = "session-unavailable-sign-in";

/// A window in which `surface` shows Sign in for the build box, which needs one.
fn open_on<'a>(cx: &'a mut TestAppContext, surface: &str) -> MainWindow<'a> {
    let open = if surface == ON_CARD {
        listed("local").host(2).stale()
    } else {
        listed("local").host(1)
    };
    let mut app = open_session(cx, open, &[], [HostStateView::SignInNeeded, connected()]);
    if surface == IN_HOSTS {
        click(app.cx, "hosts-panel-toggle");
        settle(app.cx);
        answer_everything(&mut app.helm);
        settle(app.cx);
    }
    assert_eq!(
        label(app.cx, surface).as_deref(),
        Some("Sign in"),
        "{surface}: the premise"
    );
    app
}

/// `surface`'s Sign in is unavailable for `reason`: it says so in its help and in its name, which is all a screen
/// reader gets, it stays keyboard-reachable without taking a click, and a click sends no Retry. The name is read from
/// the frame the window drew by itself, so this also shows that the surface follows what holds the button back.
fn assert_held_back(app: &mut MainWindow, surface: &'static str, reason: &str) {
    assert_eq!(
        last_label(app.cx, surface),
        Some(crate::components::unavailable_name("Sign in", reason)),
        "{surface}"
    );
    assert_eq!(reached_and_clicked(app.cx, surface), (true, false));
    // A click closes the help until the pointer comes back, so bring it back.
    app.cx
        .simulate_mouse_move(point(px(1.), px(1.)), None, Modifiers::none());
    assert_eq!(
        hover_help(app.cx, surface).as_deref(),
        Some(reason),
        "{surface}"
    );
    assert!(!sends_retry(app, surface), "{surface} sent a Retry");
}

/// `surface`'s Sign in is available again, in the frame the window drew by itself.
fn assert_available(app: &mut MainWindow, surface: &'static str) {
    let name = last_label(app.cx, surface);
    assert_eq!(name.as_deref(), Some("Sign in"), "{surface}");
    assert_eq!(reached_and_clicked(app.cx, surface), (true, true));
}

/// Whether the keyboard reaches the button drawn under `id`, and whether it takes clicks. That Farhelm sends nothing on
/// a click does not show the latter: what a press starts has its own refusals.
fn reached_and_clicked(cx: &mut VisualTestContext, id: &str) -> (bool, bool) {
    let nodes = frame(cx);
    let button = nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .expect("the button is drawn");
    (button.flags.focusable, button.flags.click)
}

/// Whether a click on `surface`'s Sign in asks the build box to connect again.
fn sends_retry(app: &mut MainWindow, surface: &'static str) -> bool {
    click(app.cx, surface);
    settle(app.cx);
    app.helm
        .commands()
        .iter()
        .any(|command| command.path == "/api/hosts/2/retry")
}

/// R-9ZQ3Y, R-KJ5VF: a press on Sign in used to do nothing while a session was launching, with the reason only on a
/// line in Hosts, and nothing at all while the host had other work. A user who needs that host then presses again and
/// again without learning what to wait for. Nothing else redraws the three surfaces in these cases, so each must follow
/// the work starting and ending by itself.
///
/// Specified, on each surface: during a launch, Sign in is unavailable and says to wait for the launch.
/// Once the launch ends it is available again. During another request for this host it is unavailable and says to wait
/// for that work. After it, a click asks the host to connect again.
#[gpui::test]
fn sign_in_says_what_it_waits_for_on_every_surface(cx: &mut TestAppContext) {
    for surface in SURFACES {
        let mut app = open_on(cx, surface);
        let launch = start_work(&mut app.helm, app.cx, Work::Launch, OpKey::session("new"));
        assert_held_back(&mut app, surface, LAUNCH_PENDING);
        app.helm.reply(launch, 200, None);
        settle(app.cx);
        assert_available(&mut app, surface);

        let other = start_work(&mut app.helm, app.cx, Work::Probe, OpKey::host("2"));
        assert_held_back(&mut app, surface, HOST_WORK_PENDING);
        app.helm.reply(other, 200, None);
        settle(app.cx);
        assert_available(&mut app, surface);
        assert!(sends_retry(&mut app, surface), "{surface}");
    }
}

/// R-9ZQ3Y, R-0GZCQ: a setup, update or uninstall check signs in on its own, and may ask several questions. Between two
/// of them no question is open, but the check still holds the host, so a Sign in would be dropped. The check's hold is
/// taken here directly, as it is after the helm's pending reply; the flow that takes it is tested in
/// `hosts/setup/tests.rs`.
///
/// Specified, on each surface: while the check holds the host with no question open, Sign in is unavailable and says to
/// wait for the host's work. A question makes the button available, and it opens that question. When the question is
/// answered and the check still holds the host, the button is unavailable again, and it is available once the check is
/// done.
#[gpui::test]
fn sign_in_waits_between_the_questions_of_a_setup_check(cx: &mut TestAppContext) {
    for surface in SURFACES {
        let mut app = open_on(cx, surface);
        let key = OpKey::host("2");
        let operations = app
            .cx
            .update(|_, cx| session::current_operations(cx).expect("a UI session"));
        app.cx.update(|_, cx| {
            operations.update(cx, |operations, cx| {
                operations
                    .hold_setup_sign_in(&key, Work::Probe, cx)
                    .expect("the host was idle");
            });
        });
        settle(app.cx);
        assert_held_back(&mut app, surface, HOST_WORK_PENDING);

        let mut asked = question(FIRST, 2, "Setup verification code:", false);
        asked.purpose = SshConnectionPurpose::Setup;
        publish(&mut app.helm, &[asked], &[], app.cx);
        click(app.cx, surface);
        assert!(answer_focused(app.cx), "{surface} opened the question");
        publish(&mut app.helm, &[], &[FIRST], app.cx);
        assert!(!any_open(app.cx), "premise: the question is gone");
        assert_held_back(&mut app, surface, HOST_WORK_PENDING);

        app.cx.update(|_, cx| {
            operations.update(cx, |operations, cx| operations.release(&key, cx));
        });
        settle(app.cx);
        assert_available(&mut app, surface);
    }
}

/// R-9ZQ3Y, R-MX1T3, R-SWJ9D: the last step of a run fails on a host that still reads Sign-in needed, and the run
/// cannot lift that by itself. If the run made Sign in unavailable, as it does Host settings, the user could not save
/// it.
///
/// Specified, on each surface: with a setup, an update and an uninstall run going on and no request out, Sign in stays
/// available and a click asks the host to connect again.
#[gpui::test]
fn a_run_in_progress_does_not_hold_sign_in_back(cx: &mut TestAppContext) {
    for surface in SURFACES {
        let mut app = open_on(cx, surface);
        for operation in [
            ProvisioningOperation::Add,
            ProvisioningOperation::Update,
            ProvisioningOperation::Uninstall,
        ] {
            let going_on = progress(&[run(2, operation, RunStatus::Running)]);
            app.helm.push(CollectionChanges {
                collection: going_on.collection,
                meta: going_on.meta,
                upsert: going_on.entries,
                remove: Vec::new(),
            });
            settle(app.cx);
            let shown = app.cx.update(|_, cx| {
                let store = session::current_store(cx).expect("a UI session");
                let run = store.read(cx).collections().get::<ProvisioningView>("2");
                run.map(|run| (run.operation, run.status.clone()))
            });
            let running = Some((Some(operation), RunStatus::Running));
            assert_eq!(shown, running, "the premise: the run is going on");
            assert_eq!(
                label(app.cx, surface).as_deref(),
                Some("Sign in"),
                "{surface} during {operation:?}"
            );
            click(app.cx, surface);
            let retry = app
                .helm
                .commands()
                .into_iter()
                .find(|command| command.path == "/api/hosts/2/retry")
                .unwrap_or_else(|| panic!("{surface} sent nothing during {operation:?}"));
            app.helm.reply(retry.id, 200, None);
            settle(app.cx);
        }
    }
}

/// R-9ZQ3Y, R-XTSRJ: an SSH question expires after two minutes, and a launch can take longer, so a launch must not keep
/// the user from answering one.
///
/// Specified, on each surface: with a launch out and a question open for the host, the button is available and a click
/// opens the question on its answer field.
#[gpui::test]
fn a_question_can_be_answered_during_a_launch(cx: &mut TestAppContext) {
    for surface in SURFACES {
        let mut app = open_on(cx, surface);
        start_work(&mut app.helm, app.cx, Work::Launch, OpKey::session("new"));
        let asked = question(FIRST, 2, "Verification code:", false);
        publish(&mut app.helm, &[asked], &[], app.cx);
        assert!(!any_open(app.cx), "premise: nothing opens by itself");
        let expected = if surface == ANSWER {
            "Answer"
        } else {
            "Sign in"
        };
        assert_eq!(label(app.cx, surface).as_deref(), Some(expected));
        click(app.cx, surface);
        assert!(answer_focused(app.cx), "{surface} opened the question");
    }
}

/// Why this matters: a question about a container host's new address shows in Host settings, under the field the user
/// typed it in, and on the host's attention row. The popover opens by itself for other questions a user's action led to,
/// which here would put a second copy of the question over the dialog that shows it (R-17698). The two are one question,
/// so settling it anywhere settles both. Specified, in the whole window: with the settings showing the question, the
/// attention row offers Answer and no popover opens; once the question is answered elsewhere and the sign-in is ready,
/// both are gone and the save goes out. With no dialog open, Answer opens the popover, which names the new address.
#[gpui::test]
fn a_new_address_question_shows_in_both_places_without_opening_the_popover(
    cx: &mut TestAppContext,
) {
    let mut window = open(cx, &[], connected());
    let about_move = SshQuestion {
        attempt: "move".to_owned(),
        purpose: SshConnectionPurpose::Setup,
        new_address: Some("dev@newbox".to_owned()),
        ..question(FIRST, 2, "Verification code:", false)
    };
    let opened = window.cx.update(|window, cx| {
        let opener = cx.focus_handle();
        let mark = crate::focus::Mark::take(cx);
        crate::hosts::open_settings(2, &opener, &mark, window, cx)
    });
    assert!(opened.is_some(), "the premise: the settings opened");
    settle(window.cx);
    answer_everything(&mut window.helm);
    settle(window.cx);
    click(window.cx, "host-settings-edit-destination");
    crate::test_support::select_all_text(window.cx);
    keys(window.cx, "n e w b o x enter");
    let sent = window.helm.commands();
    assert_eq!(sent.len(), 1, "the save: {sent:?}");
    assert_eq!(sent[0].path, "/api/hosts/2/destination");
    window
        .helm
        .reply(sent[0].id, 202, Some(json!({ "attempt": "move" })));
    settle(window.cx);
    publish(
        &mut window.helm,
        std::slice::from_ref(&about_move),
        &[],
        window.cx,
    );

    assert!(answer_focused(window.cx), "the field's question has focus");
    assert_eq!(label(window.cx, ANSWER).as_deref(), Some("Answer"));
    assert_eq!(
        label(window.cx, "ssh-sign-in-purpose"),
        None,
        "no popover opened"
    );

    publish(&mut window.helm, &[], &[FIRST], window.cx);
    window.helm.push(CollectionChanges {
        collection: Collection::SshSignInCompletions,
        meta: meta(&["move"]),
        upsert: vec![KeyedEntry {
            key: "move".to_owned(),
            value: json!({ "attempt": "move", "result": "ready" }),
        }],
        remove: Vec::new(),
    });
    settle(window.cx);
    assert_eq!(label(window.cx, ANSWER), None, "the row's copy went too");
    let sent = window.helm.commands();
    assert_eq!(sent.len(), 1, "the repeated save: {sent:?}");
    assert_eq!(sent[0].path, "/api/hosts/2/destination");
    window.helm.reply(sent[0].id, 200, None);
    settle(window.cx);
    keys(window.cx, "escape");
    assert!(!any_open(window.cx), "the premise: the settings closed");

    let about_move = SshQuestion {
        id: SECOND.to_owned(),
        ..about_move
    };
    publish(&mut window.helm, &[about_move], &[], window.cx);
    assert!(!any_open(window.cx), "still nothing opens by itself");
    click(window.cx, ANSWER);
    assert_eq!(
        label(window.cx, "ssh-sign-in-purpose").as_deref(),
        Some("To check the new address dev@newbox")
    );
}

const LINK: &str = "https://login.tailscale.com/a/1a2b3c4d5e6f?next=%2Fssh&check=0123456789abcdef";

fn browser_check(id: &str) -> SshQuestion {
    SshQuestion {
        link: Some(LINK.to_owned()),
        ..question(
            id,
            2,
            "The host sent a Tailscale link and is waiting.",
            true,
        )
    }
}

/// The user judges a link by its address and decides with a press, so the notice shows all of it and opens exactly that.
/// It starts on Cancel: a stray Enter must not open what a host sent (R-REZPK, R-DJG9G).
#[gpui::test]
fn a_browser_check_shows_its_whole_link_and_opens_it_only_on_a_press(cx: &mut TestAppContext) {
    for by_keyboard in [false, true] {
        let mut app = open(cx, &[browser_check(FIRST)], connected());
        assert_eq!(label(app.cx, ANSWER).as_deref(), Some("Answer"));
        click(app.cx, ANSWER);
        assert_eq!(focused_id(app.cx).as_deref(), Some("ssh-sign-in-cancel"));
        assert_eq!(
            label(app.cx, "ssh-sign-in-question-0").as_deref(),
            Some(LINK),
            "the whole address"
        );
        assert_eq!(
            label(app.cx, "ssh-sign-in-explanation").as_deref(),
            Some("The host sent a Tailscale link and is waiting.")
        );
        assert!(
            label(app.cx, "ssh-sign-in-send").is_none(),
            "there is nothing to answer"
        );
        assert_ne!(
            app.cx.opened_url().as_deref(),
            Some(LINK),
            "showing it opens nothing"
        );
        if by_keyboard {
            keys(app.cx, "tab");
            assert_eq!(focused_id(app.cx).as_deref(), Some("ssh-sign-in-open-link"));
            keys(app.cx, "enter");
        } else {
            click(app.cx, "ssh-sign-in-open-link");
        }
        assert_eq!(app.cx.opened_url().as_deref(), Some(LINK));
        assert!(
            any_open(app.cx),
            "the notice stays until SSH goes on, for a second try and for Cancel"
        );
        assert!(
            !app.helm
                .commands()
                .iter()
                .any(|command| command.path.contains("/ssh-questions/")),
            "opening the link is no answer"
        );
        // Overwrite the last opened address, so the next round can tell its own.
        app.cx.update(|_, cx| cx.open_url("about:blank"));
        publish(&mut app.helm, &[], &[FIRST], app.cx);
    }
}

/// Enter on the notice as it appears is Cancel, never the link.
#[gpui::test]
fn enter_on_a_new_browser_check_opens_nothing(cx: &mut TestAppContext) {
    let mut check = browser_check(FIRST);
    check.startup = true;
    let mut app = open(cx, &[check], connecting(0, None));
    assert_eq!(
        focused_id(app.cx).as_deref(),
        Some("ssh-sign-in-cancel"),
        "premise: a startup notice opens on its own"
    );
    keys(app.cx, "enter");
    assert_eq!(app.cx.opened_url(), None);
    let command = app
        .helm
        .commands()
        .into_iter()
        .find(|command| command.path == format!("/api/ssh-questions/{FIRST}"))
        .expect("Enter pressed Cancel");
    assert_eq!(command.body, Some(json!({ "action": "cancel" })));
}

/// The touch notice hands focus to the same sign-in's next question, because the touch happens outside Farhelm. A
/// browser check starts with a press in this window, so what follows it waits in the sidebar (R-AMC9A, R-8E0C9).
#[gpui::test]
fn a_question_after_a_browser_check_waits_in_the_sidebar(cx: &mut TestAppContext) {
    let check = browser_check(FIRST);
    let mut followup = question(SECOND, 2, "Password:", false);
    followup.attempt = check.attempt.clone();
    let mut app = open(cx, &[check], connected());
    click(app.cx, ANSWER);
    assert_eq!(focused_id(app.cx).as_deref(), Some("ssh-sign-in-cancel"));
    publish(&mut app.helm, &[followup], &[FIRST], app.cx);
    assert!(!any_open(app.cx));
    assert_eq!(label(app.cx, ANSWER).as_deref(), Some("Answer"));
}
