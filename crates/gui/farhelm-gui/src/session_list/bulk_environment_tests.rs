//! Exercise the marked selection through the real session list, prompt and operation store. Press the bar and
//! menu controls when the frame that admitted the click matters. Otherwise invoke the action directly. Holding
//! fake helm replies lets us change a mark, a guard or a host phase during a read and finish hosts in either order.

use farhelm_helm_client::{
    Lane, Method,
    fake::{FakeCommand, FakeHelm},
};
use farhelm_proto::{
    HostStopAndSuspendOutcome, HostStopResult, HostStopSessionResult, HostSuspendOutcome,
    LifecycleDirection,
    ui_channel::{HelmMarker, HostStateView, HostView},
};
use gpui::{Entity, TestAppContext, VisualTestContext};
use serde_json::json;

use super::{
    SessionList,
    availability::Blocker,
    bulk_environment::DrawnEnvAction,
    bulk_tests::{hold_marked_click, open_marked_menu, skip_notices},
    environment::Verb,
    environment_tests::{
        Provider, bash_session, changing, connected, environment_host, idle, listing, push_host,
        suspended_at,
    },
    host_rail::tests::unreachable,
    marking::{COUNT_ID, MENU_ID},
    marking_tests::{click_with, ctrl, open_list, stored},
    menu_tests::{drawn, ended, label_of, push, snapshot},
    outcome,
    retired_tests::retired,
    tests::{Fixture, selected, session},
};
use crate::{
    environment_ui::EARLIER_CHECK,
    hosts::tests::{host, hosts},
    operations::{OpKey, Tone, Work},
    test_support::{self, click, focused_id, keys, press, release, settle, show_next_frame},
};

/// Give each provider its own host so a request to the wrong host shows up even when both have the same phase.
fn fleet() -> [HostView; 3] {
    let mut container = environment_host(Provider::Container, connected());
    container.id = 3;
    [
        host(1, "local", connected()),
        environment_host(Provider::Sandbox, connected()),
        container,
    ]
}

/// Use actual row gestures for the initial selection. Return only once the bar has drawn all its marks.
fn open<'a>(
    cx: &'a mut TestAppContext,
    rows: &[(Fixture, usize)],
    registry: &[HostView],
    skip: bool,
    selectors: &[&'static str],
) -> (FakeHelm, Entity<SessionList>, &'a mut VisualTestContext) {
    let mut state = snapshot(rows, skip);
    state.push(hosts(registry));
    let (mut fake, list, cx) = open_list(cx, state);
    for &selector in selectors {
        click_with(cx, selector, ctrl());
    }
    show_next_frame(cx);
    cx.update(|_, cx| assert_eq!(list.read(cx).marking.shown().len(), selectors.len()));
    assert!(commands(&mut fake).is_empty());
    (fake, list, cx)
}

/// Capture the same marks and guards as the bar, including the identity of the store that drew them.
fn capture(list: &Entity<SessionList>, verb: Verb, cx: &mut VisualTestContext) -> DrawnEnvAction {
    cx.update(|_, cx| {
        let store = crate::session::current_store(cx).unwrap();
        DrawnEnvAction::capture(
            verb,
            &list.read(cx).marking.shown(),
            store.entity_id(),
            store.read(cx).collections(),
            cx,
        )
    })
}

/// Stop at the outstanding request, before the fake answers even a read from the helm's cache.
fn begin(list: &Entity<SessionList>, verb: Verb, cx: &mut VisualTestContext) {
    let action = capture(list, verb, cx);
    assert!(action.offered());
    assert_eq!(action.unavailable(), None);
    cx.update(|window, cx| list.update(cx, |list, cx| list.bulk_environment(&action, window, cx)));
    settle(cx);
}

/// Keep every lifecycle command, including accidental single-session Stops. Acknowledge incidental
/// commands like preference writes so the fake's ordered lane doesn't obscure what the unordered lane did.
fn commands(fake: &mut FakeHelm) -> Vec<FakeCommand> {
    let mut sent = Vec::new();
    for command in fake.commands() {
        if command.path.starts_with("/api/sessions?host=")
            || ["/suspend", "/resume", "/stop", "/stop-and-suspend"]
                .iter()
                .any(|suffix| command.path.ends_with(suffix))
        {
            assert_eq!(command.lane, Lane::Unordered);
            sent.push(command);
        } else {
            fake.reply(command.id, 200, None);
        }
    }
    sent.sort_by(|a, b| a.path.cmp(&b.path));
    sent
}

/// Expect the entire wave before releasing any reply. Serializing across hosts would leave requests missing.
fn wave<const N: usize>(fake: &mut FakeHelm, method: Method, paths: [&str; N]) -> [FakeCommand; N] {
    let sent = commands(fake);
    assert_eq!(
        sent.iter()
            .map(|c| (c.method, c.path.as_str()))
            .collect::<Vec<_>>(),
        paths.map(|path| (method, path))
    );
    sent.try_into().unwrap_or_else(|_| unreachable!())
}

/// A complete host listing, independent of the pushed (possibly filtered) session list.
fn answer(fake: &mut FakeHelm, read: FakeCommand, rows: &[Fixture], cx: &mut VisualTestContext) {
    fake.reply(read.id, 200, Some(listing(rows, false)));
    settle(cx);
}

/// The session key must exclude competing work even when a sibling owns the request.
fn work(key: &str, cx: &mut VisualTestContext) -> Option<Work> {
    cx.update(|_, cx| outcome::in_flight(key, cx))
}

/// Construct the structured 200 reply independently of submission order. A cleanup notice means
/// Stop itself succeeded, which is why a result has both an error case and an optional notice.
fn reply(
    fake: &mut FakeHelm,
    post: FakeCommand,
    results: &[(&str, Result<Option<&str>, &str>)],
    suspend: HostSuspendOutcome,
    cx: &mut VisualTestContext,
) {
    let sessions = results
        .iter()
        .map(|&(id, result)| HostStopSessionResult {
            id: id.into(),
            result: match result {
                Ok(notice) => HostStopResult::Stopped {
                    notice: notice.map(str::to_owned),
                },
                Err(error) => HostStopResult::Failed {
                    duplicate_identity: None,
                    error: error.to_owned(),
                },
            },
        })
        .collect();
    fake.reply(
        post.id,
        200,
        Some(json!(HostStopAndSuspendOutcome { sessions, suspend })),
    );
    settle(cx);
}

const READ: &str = "/api/sessions?host=2";
const STOP: &str = "/api/hosts/2/stop-and-suspend";
const SUSPEND: &str = "/api/hosts/2/suspend";
const PAIR: [&str; 2] = ["session-row-a", "session-row-b"];
/// The bar's Suspend button.
const SUSPEND_ID: &str = "session-marked-suspend";

// What the user saw when the click began.

/// A rename changes the offer without moving the control. Releasing over the new offer must send nothing
/// and leave the menu open. A fresh click held through an unchanged redraw still works, including for Resume,
/// which starts the host without asking or checking activity first.
#[gpui::test]
fn marked_environment_clicks_need_the_same_offer(cx: &mut TestAppContext) {
    for (verb, bar, menu) in [
        (
            Verb::StopAndSuspend,
            "session-marked-stop-and-suspend",
            "session-marked-menu-stop-and-suspend",
        ),
        (Verb::Suspend, SUSPEND_ID, "session-marked-menu-suspend"),
        (
            Verb::Resume,
            "session-marked-resume",
            "session-marked-menu-resume",
        ),
    ] {
        for control in [bar, menu] {
            let mut app = cx.new_app();
            let mut registry = fleet();
            if verb == Verb::Resume {
                registry[1] = environment_host(Provider::Sandbox, suspended_at(1));
            }
            let (mut fake, list, cx) = open(
                &mut app,
                &[(idle("a"), 0), (idle("b"), 0)],
                &registry[..2],
                true,
                &PAIR,
            );
            if control == menu {
                open_marked_menu(cx, "session-row-b");
            }
            let original = capture(&list, verb, cx);
            assert_eq!(original.unavailable(), None);
            hold_marked_click(cx, control, |cx| {
                push(
                    &mut fake,
                    &["a", "b"],
                    &[(idle("b").title("renamed"), 0)],
                    cx,
                );
                assert_ne!(capture(&list, verb, cx), original);
            });
            assert!(commands(&mut fake).is_empty(), "{control}");
            assert!(!drawn(cx, "prompt-confirm"));
            assert_eq!(drawn(cx, MENU_ID), control == menu, "{control}");

            hold_marked_click(cx, control, test_support::redraw);
            assert!(!drawn(cx, MENU_ID));
            if verb == Verb::Resume {
                wave(&mut fake, Method::Post, ["/api/hosts/2/resume"]);
            } else {
                let [read] = wave(&mut fake, Method::Get, [READ]);
                answer(
                    &mut fake,
                    read,
                    &[idle("a"), idle("b").title("renamed")],
                    cx,
                );
                wave(
                    &mut fake,
                    Method::Post,
                    [if verb == Verb::Suspend { SUSPEND } else { STOP }],
                );
            }
        }
    }
}

/// Only a is in the first check. Mark its sibling b and a session c on another host while the read is out.
/// These clicks count as moving on, so the first check will report that it couldn't ask about a's work.
fn checking_a<'a>(
    cx: &'a mut TestAppContext,
    control: &'static str,
) -> (FakeHelm, FakeCommand, &'a mut VisualTestContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[(session("a"), 0), (idle("b"), 0), (idle("c").host(3), 0)],
        &fleet(),
        false,
        &["session-row-a"],
    );
    begin(&list, Verb::Suspend, cx);
    let [first] = wave(&mut fake, Method::Get, [READ]);
    click_with(cx, "session-row-b", ctrl());
    click_with(cx, "session-row-c", ctrl());
    if control != SUSPEND_ID {
        open_marked_menu(cx, "session-row-b");
    }
    show_next_frame(cx);
    assert!(cx.update(|_, cx| super::environment::reading("a", cx)));
    assert_eq!(capture(&list, Verb::Suspend, cx).unavailable(), None);
    (fake, first, cx)
}

/// When the earlier read settles, Suspend gains a host but stays enabled. Once that change is on screen
/// the held press cannot start even the other host's check. A fresh click must check both.
#[gpui::test]
fn a_finished_check_needs_a_fresh_click_after_presentation(cx: &mut TestAppContext) {
    for control in [SUSPEND_ID, "session-marked-menu-suspend"] {
        let mut app = cx.new_app();
        let (mut fake, first, cx) = checking_a(&mut app, control);
        hold_marked_click(cx, control, |cx| {
            answer(&mut fake, first, &[session("a"), idle("b")], cx);
            assert!(!cx.update(|_, cx| super::environment::reading("a", cx)));
        });
        assert!(commands(&mut fake).is_empty());
        assert!(!drawn(cx, "prompt-confirm"));
        assert_eq!(drawn(cx, MENU_ID), control != SUSPEND_ID);
        click(cx, control);
        wave(&mut fake, Method::Get, [READ, "/api/sessions?host=3"]);
    }
}

/// Before redraw, the click still belongs to the frame in which a's host was busy. Only c's host gets
/// checked. Even a quiet c needs a question explaining both skipped marks, and answering it must leave
/// the result of a's own check on its row.
#[gpui::test]
fn a_check_that_finishes_before_redraw_stays_out_of_the_press(cx: &mut TestAppContext) {
    use std::{cell::Cell, rc::Rc};

    for control in [SUSPEND_ID, "session-marked-menu-suspend"] {
        let mut app = cx.new_app();
        let (mut fake, first, cx) = checking_a(&mut app, control);
        let at = test_support::center(cx, control);
        let reached = Rc::new(Cell::new(false));
        let pressed = reached.clone();
        // The first check records its result after releasing a and before the next draw. Dispatch to
        // the listeners still on screen. An ordinary test click would present the wider offer first.
        let watching = cx.update(|window, cx| {
            let operations = crate::session::current_operations(cx).unwrap();
            window.observe(&operations, cx, move |_, window, cx| {
                if !super::environment::reading("a", cx) && !pressed.replace(true) {
                    test_support::click_before_redraw(at, window, cx);
                }
            })
        });
        answer(&mut fake, first, &[session("a"), idle("b")], cx);
        drop(watching);
        assert!(reached.get(), "the earlier check settled before the click");
        let [second] = wave(&mut fake, Method::Get, ["/api/sessions?host=3"]);
        let said = outcome_line("a", cx).expect("the earlier check left its result");
        assert!(said.contains("not started"), "{said}");
        let sibling = outcome_line("b", cx).expect("the sibling needs its own explanation");
        assert!(sibling.contains(EARLIER_CHECK), "{sibling}");
        answer(&mut fake, second, &[idle("c").host(3)], cx);
        for key in ["a", "b"] {
            let skip = label_of(cx, &format!("bulk-env-skip-{key}")).unwrap();
            assert!(skip.contains(EARLIER_CHECK), "{skip}");
        }
        click(cx, "prompt-confirm");
        wave(&mut fake, Method::Post, ["/api/hosts/3/suspend"]);
        assert_eq!(outcome_line("a", cx), Some(said));
    }
}

// Focus while the check runs.

/// Tab from the marked count to the bar's Suspend, as a keyboard user reaches it on every platform (a click focuses a
/// button on Linux only).
fn tab_to_suspend(list: &Entity<SessionList>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        let count = list.read(cx).marking.count_focus().clone();
        crate::focus::focus_control(&count, &crate::focus::Mark::take(cx), window, cx);
    });
    settle(cx);
    for _ in 0..12 {
        if focused_id(cx).as_deref() == Some(SUSPEND_ID) {
            return;
        }
        keys(cx, "tab");
    }
    panic!("Tab never reached Suspend, but {:?}", focused_id(cx));
}

/// Why this matters: someone working from the keyboard presses Suspend and waits. A button that is disabled for the
/// wait drops focus, which then goes to the open session's terminal, and what they type next reaches its agent
/// (R-0Q647, R-WDCMN).
///
/// Specified: with focus on the bar's Suspend, Enter keeps focus there in a frame drawn while the check runs. When the
/// check finds something running, the question's Cancel returns focus to Suspend. When it finds nothing, focus goes to
/// the marked count and one request goes out.
#[gpui::test]
fn a_check_keeps_focus_on_the_pressed_button(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[(idle("a"), 0)],
        &fleet()[..2],
        false,
        &["session-row-a"],
    );
    for (found, then) in [(session("a"), SUSPEND_ID), (idle("a"), COUNT_ID)] {
        tab_to_suspend(&list, cx);
        keys(cx, "enter");
        let [read] = wave(&mut fake, Method::Get, [READ]);
        show_next_frame(cx);
        assert!(
            capture(&list, Verb::Suspend, cx).unavailable().is_some(),
            "the premise: the check is running"
        );
        assert_eq!(focused_id(cx).as_deref(), Some(SUSPEND_ID));

        let asks = then == SUSPEND_ID;
        answer(&mut fake, read, &[found], cx);
        assert_eq!(drawn(cx, "prompt-confirm"), asks);
        if asks {
            click(cx, "prompt-cancel");
            assert!(commands(&mut fake).is_empty());
        } else {
            wave(&mut fake, Method::Post, [SUSPEND]);
        }
        assert_eq!(focused_id(cx).as_deref(), Some(then));
    }
}

/// A quiet host can let Stop and suspend go ahead without asking. Returning
/// from a card warning must keep a fresh Enter from even starting that check.
#[gpui::test]
fn card_warning_skips_marked_stop_and_suspend(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[(session("a"), 0)],
        &fleet()[..2],
        true,
        &["session-row-a"],
    );
    super::bulk_tests::keep_answer(cx, "a");
    let action = capture(&list, Verb::StopAndSuspend, cx);
    assert!(cx.update(|_, cx| action.discards_answers(cx)));
    let id = "session-marked-stop-and-suspend";
    test_support::focus_without_pressing(cx, id);
    crate::layers_tests::cancel_card_warning(cx);
    assert!(test_support::terminal_focused(cx));
    keys(cx, "enter");
    assert!(commands(&mut fake).is_empty());
    test_support::click(cx, id);
    wave(&mut fake, Method::Get, [READ]);
}

// Submission, sibling holds and per-row outcomes.

/// The host activity check can exempt a selected running agent, but Stop still needs its
/// own consent. Even an idle shell warrants that question. One answer covers the group
/// without giving the host permission to stop work that starts later on the idle agent.
#[gpui::test]
fn grouped_stop_asks_about_work_and_live_shells_without_tabs(cx: &mut TestAppContext) {
    for (target, consequence) in [
        (
            session("a"),
            "The agent is working. Stopping ends the agent and its processes.",
        ),
        (
            bash_session("a").status(json!({"state":"idle"})),
            "Stopping ends the shell and its processes.",
        ),
    ] {
        let mut app = cx.new_app();
        let (mut fake, list, cx) = open(
            &mut app,
            &[(target.clone(), 0), (idle("b"), 0)],
            &fleet()[..2],
            false,
            &PAIR,
        );
        begin(&list, Verb::StopAndSuspend, cx);
        let [read] = wave(&mut fake, Method::Get, [READ]);
        answer(&mut fake, read, &[target, idle("b")], cx);
        assert!(drawn(cx, "prompt-confirm"));
        assert!(
            label_of(cx, "bulk-env-warning-2").is_none(),
            "no activity warning"
        );
        assert_eq!(
            label_of(cx, "bulk-env-consequence-a").as_deref(),
            Some(consequence)
        );
        assert!(commands(&mut fake).is_empty());
        click(cx, "prompt-confirm");
        let [post] = wave(&mut fake, Method::Post, [STOP]);
        assert_eq!(
            post.body.as_ref().unwrap()["sessions"],
            json!([
                {"id":"a","request":{"refuse_if_tabs_open":true,"refuse_if_agent_running":false,"refuse_if_working":false}},
                {"id":"b","request":{"refuse_if_tabs_open":true,"refuse_if_agent_running":false,"refuse_if_working":true}}
            ])
        );
        reply(
            &mut fake,
            post,
            &[("a", Ok(None)), ("b", Err("the agent started working"))],
            HostSuspendOutcome::SkippedStopFailed,
            cx,
        );
        assert_eq!(
            label_of(cx, "session-outcome-b").as_deref(),
            Some("Stop: the agent started working")
        );
        assert!(label_of(cx, "session-recover-suspend-a").is_none());
        assert!(!drawn(cx, "prompt"));
        assert!(commands(&mut fake).is_empty());
    }
}

/// A host can report work before the list catches up. Confirming the warning about
/// suspension must not waive the Stop guard for a row still shown as idle.
#[gpui::test]
fn a_host_activity_warning_cannot_authorize_stopping_new_work(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[(idle("a"), 0), (idle("b"), 0)],
        &fleet()[..2],
        false,
        &PAIR,
    );
    begin(&list, Verb::StopAndSuspend, cx);
    let [read] = wave(&mut fake, Method::Get, [READ]);
    answer(&mut fake, read, &[session("a"), idle("b")], cx);
    assert!(
        label_of(cx, "bulk-env-warning-2")
            .unwrap()
            .contains("may interrupt")
    );
    assert_eq!(
        label_of(cx, "bulk-env-consequence-a").as_deref(),
        Some("Stopping ends the agent and its processes.")
    );
    assert!(commands(&mut fake).is_empty());
    click(cx, "prompt-confirm");
    let [post] = wave(&mut fake, Method::Post, [STOP]);
    let sessions = &post.body.as_ref().unwrap()["sessions"];
    assert_eq!(sessions[0]["id"], "a");
    assert_eq!(sessions[0]["request"]["refuse_if_working"], true);
}

/// A host can reconnect between Stops after the whole group passed preflight.
/// Only the session that failed should show the ID. Its sibling keeps its notice.
#[gpui::test]
fn duplicate_after_preflight_belongs_only_to_the_refused_stop(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[(session("a"), 0), (session("b"), 0)],
        &fleet(),
        true,
        &PAIR,
    );
    begin(&list, Verb::StopAndSuspend, cx);
    let [read] = wave(&mut fake, Method::Get, [READ]);
    answer(&mut fake, read, &[session("a"), session("b")], cx);
    let [post] = wave(&mut fake, Method::Post, [STOP]);
    fake.reply(post.id, 200, Some(json!({
        "sessions":[
            {"id":"a","result":{"state":"stopped","notice":"tab still open"}},
            {"id":"b","result":{"state":"failed","error":"fallback","duplicate_identity":{
                "identity":"prod 1","holder_name":"builder","surface":{"host_action":{"host_name":"test"}}
            }}}
        ],
        "suspend":{"state":"skipped_stop_failed"}
    })));
    settle(cx);
    let first = label_of(cx, "session-outcome-a").unwrap();
    let second = label_of(cx, "session-outcome-b").unwrap();
    assert!(
        first.contains("tab still open") && !first.contains("prod"),
        "{first}"
    );
    assert!(
        second.starts_with("Stop: ")
            && second.contains("prod<U+0020>1")
            && second.contains("builder"),
        "{second}"
    );
}

/// With Skip on, every selected Running session on the host is about to stop. An idle bystander shouldn't prompt
/// either. Both hosts can start before either finishes, but only the last reply owns mark cleanup.
/// A refused Stop withholds recovery even on a sibling whose own cleanup was incomplete.
#[gpui::test]
fn grouped_stop_holds_siblings_and_settles_each_result(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[
            (session("a"), 0),
            (session("b"), 1),
            (session("c"), 0),
            (session("d").host(3), 0),
        ],
        &fleet(),
        true,
        &[
            "session-row-a",
            "session-row-b",
            "session-row-c",
            "session-row-d",
        ],
    );
    begin(&list, Verb::StopAndSuspend, cx);
    let [sandbox, container] = wave(&mut fake, Method::Get, [READ, "/api/sessions?host=3"]);
    answer(&mut fake, container, &[session("d").host(3)], cx);
    assert!(commands(&mut fake).is_empty());
    answer(
        &mut fake,
        sandbox,
        &[
            session("a"),
            session("b").tabs(1),
            session("c"),
            idle("other"),
        ],
        cx,
    );
    let [sandbox, container] = wave(
        &mut fake,
        Method::Post,
        [STOP, "/api/hosts/3/stop-and-suspend"],
    );
    assert_eq!(
        sandbox.body,
        Some(json!({"sessions":[
            {"id":"a","request":{"refuse_if_tabs_open":true,"refuse_if_working":false,"refuse_if_agent_running":false}},
            {"id":"b","request":{"refuse_if_tabs_open":false,"refuse_if_working":false,"refuse_if_agent_running":false}},
            {"id":"c","request":{"refuse_if_tabs_open":true,"refuse_if_working":false,"refuse_if_agent_running":false}}
        ]}))
    );
    for key in ["a", "b", "c", "d"] {
        assert_eq!(work(key, cx), Some(Work::StopAndSuspend));
    }
    reply(
        &mut fake,
        container,
        &[("d", Ok(None))],
        HostSuspendOutcome::Suspended,
        cx,
    );
    assert_eq!(work("d", cx), None);
    assert!(stored(&list, "d", cx));
    assert_eq!(work("b", cx), Some(Work::StopAndSuspend));
    reply(
        &mut fake,
        sandbox,
        &[
            ("a", Err("refused")),
            ("b", Ok(Some("tab still open"))),
            ("c", Ok(None)),
        ],
        HostSuspendOutcome::SkippedStopFailed,
        cx,
    );
    for key in ["a", "b", "c", "d"] {
        assert_eq!(work(key, cx), None);
        assert!(!stored(&list, key, cx));
        assert!(label_of(cx, &format!("session-recover-suspend-{key}")).is_none());
    }
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some("Stop: refused")
    );
    assert!(label_of(cx, "session-outcome-d").is_none());
    for key in ["b", "c"] {
        let line = label_of(cx, &format!("session-outcome-{key}")).unwrap();
        assert!(
            !line.starts_with("Stop:") && line.to_lowercase().contains("suspend"),
            "{line}"
        );
        assert_eq!(line.contains("tab still open"), key == "b");
        assert_eq!(
            cx.update(|_, cx| outcome::current_line(key, cx).unwrap().tone),
            Tone::Notice { host: 2 }
        );
    }
}

/// The host can report suspension before the grouped Stop reply arrives.
/// Show the failed tab even when the push got here first, without offering a second Suspend.
#[gpui::test]
fn an_early_suspend_push_keeps_late_cleanup_details(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[(session("a"), 1), (session("b"), 0)],
        &fleet()[..2],
        true,
        &PAIR,
    );
    begin(&list, Verb::StopAndSuspend, cx);
    let [read] = wave(&mut fake, Method::Get, [READ]);
    answer(&mut fake, read, &[session("a").tabs(1), session("b")], cx);
    let [post] = wave(&mut fake, Method::Post, [STOP]);
    push_host(
        &mut fake,
        &environment_host(Provider::Sandbox, suspended_at(1)),
        cx,
    );
    reply(
        &mut fake,
        post,
        &[("a", Ok(Some("tab still open"))), ("b", Ok(None))],
        HostSuspendOutcome::SkippedCleanupIncomplete,
        cx,
    );
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some("tab still open")
    );
    assert!(label_of(cx, "session-outcome-b").is_none());
    assert!(label_of(cx, "session-recover-suspend-a").is_none());
}

/// With no Stop refusal, either incomplete cleanup or a failed Suspend leaves Suspend alone to retry.
/// The retry has to check activity again, including the session the earlier action stopped.
#[gpui::test]
fn only_post_stop_failures_offer_recovery(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[(idle("a"), 0), (idle("b").host(3), 0)],
        &fleet(),
        false,
        &PAIR,
    );
    begin(&list, Verb::StopAndSuspend, cx);
    let [a, b] = wave(&mut fake, Method::Get, [READ, "/api/sessions?host=3"]);
    answer(&mut fake, a, &[idle("a")], cx);
    answer(&mut fake, b, &[idle("b").host(3)], cx);
    let [a, b] = wave(
        &mut fake,
        Method::Post,
        [STOP, "/api/hosts/3/stop-and-suspend"],
    );
    reply(
        &mut fake,
        a,
        &[("a", Ok(Some("tab still open")))],
        HostSuspendOutcome::SkippedCleanupIncomplete,
        cx,
    );
    reply(
        &mut fake,
        b,
        &[("b", Ok(None))],
        HostSuspendOutcome::Failed {
            error: "pause refused".into(),
        },
        cx,
    );
    for (key, host, message) in [("a", 2, "tab still open"), ("b", 3, "pause refused")] {
        assert_eq!(
            cx.update(|_, cx| outcome::current_line(key, cx).unwrap().tone),
            Tone::RecoverSuspend { host }
        );
        let line = label_of(cx, &format!("session-outcome-{key}")).unwrap();
        assert!(
            !line.starts_with("Stop:") && line.contains(message),
            "{line}"
        );
        assert!(label_of(cx, &format!("session-recover-suspend-{key}")).is_some());
    }
    click(cx, "session-recover-suspend-a");
    let [read] = wave(&mut fake, Method::Get, [READ]);
    answer(&mut fake, read, &[session("a")], cx);
    assert!(drawn(cx, "prompt-confirm"));
    click(cx, "prompt-confirm");
    wave(&mut fake, Method::Post, [SUSPEND]);
}

/// The same status and message can also come from a Stop that actually failed. Only the helm
/// deadline marker leaves a neutral notice. Neither timeout authorizes a Suspend retry.
#[gpui::test]
fn only_a_marked_deadline_is_neutral(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[(idle("a"), 0), (idle("b"), 0), (idle("c").host(3), 0)],
        &fleet(),
        false,
        &["session-row-a", "session-row-b", "session-row-c"],
    );
    begin(&list, Verb::StopAndSuspend, cx);
    let [read, other] = wave(&mut fake, Method::Get, [READ, "/api/sessions?host=3"]);
    answer(&mut fake, read, &[idle("a"), idle("b")], cx);
    answer(&mut fake, other, &[idle("c").host(3)], cx);
    let [marked, plain] = wave(
        &mut fake,
        Method::Post,
        [STOP, "/api/hosts/3/stop-and-suspend"],
    );
    fake.reply_marked(
        marked.id,
        504,
        vec![HelmMarker::StopAndSuspendReplyBound],
        Some(json!("timeout")),
    );
    fake.reply(plain.id, 504, Some(json!("timeout")));
    settle(cx);
    for key in ["a", "b", "c"] {
        let tone = cx.update(|_, cx| outcome::current_line(key, cx).unwrap().tone);
        assert_eq!(
            tone,
            if key == "c" {
                Tone::Danger
            } else {
                Tone::Notice { host: 2 }
            }
        );
        assert!(label_of(cx, &format!("session-recover-suspend-{key}")).is_none());
    }
    assert_eq!(
        label_of(cx, "session-outcome-c").as_deref(),
        Some("Stop: timeout")
    );
}

/// A suspended host can have several stale rows. Resume sends one untagged request per host
/// immediately, keeps the unrelated mark and reports a refusal on every affected row.
#[gpui::test]
fn mixed_resume_skips_without_asking(cx: &mut TestAppContext) {
    let mut registry = fleet();
    registry[1] = environment_host(Provider::Sandbox, suspended_at(1));
    registry[2] = environment_host(Provider::Container, suspended_at(1));
    registry[2].id = 3;
    let (mut fake, list, cx) = open(
        cx,
        &[
            (session("a").stale(), 0),
            (session("b").stale(), 0),
            (session("c").host(1).title("local shell"), 0),
            (session("d").host(3).stale(), 0),
        ],
        &registry,
        false,
        &[
            "session-row-a",
            "session-row-b",
            "session-row-c",
            "session-row-d",
        ],
    );
    begin(&list, Verb::Resume, cx);
    let [sandbox, container] = wave(
        &mut fake,
        Method::Post,
        ["/api/hosts/2/resume", "/api/hosts/3/resume"],
    );
    assert!(sandbox.body.is_none() && container.body.is_none());
    assert!(!drawn(cx, "prompt-confirm"));
    assert!(
        label_of(cx, "session-outcome-c")
            .unwrap()
            .to_lowercase()
            .contains("skip")
    );
    for key in ["a", "b", "d"] {
        assert_eq!(work(key, cx), Some(Work::Resume));
    }
    fake.reply(sandbox.id, 409, Some(json!("refused")));
    fake.reply(container.id, 504, Some(json!("still resuming")));
    settle(cx);
    for key in ["a", "b", "c", "d"] {
        assert_eq!(stored(&list, key, cx), key == "c");
        assert_eq!(work(key, cx), None);
    }
    for key in ["a", "b"] {
        assert_eq!(
            label_of(cx, &format!("session-outcome-{key}")).as_deref(),
            Some("Resume: refused")
        );
    }
    assert!(label_of(cx, "session-outcome-d").is_none());
}

/// Resume has no question, so the row is the only place to tell a running host
/// from one whose state Farhelm can't verify. Only the suspended host gets a request.
#[gpui::test]
fn resume_only_calls_a_connected_host_already_running(cx: &mut TestAppContext) {
    for (state, skipped, why) in [
        (connected(), idle("a"), "Already running."),
        (
            unreachable(),
            idle("a").stale(),
            Blocker::WrongVerb.reason(),
        ),
        (
            changing(LifecycleDirection::Resuming),
            idle("a").stale(),
            "This sandbox is already resuming. Check its status in Hosts.",
        ),
    ] {
        let mut app = cx.new_app();
        let mut registry = fleet();
        registry[1] = environment_host(Provider::Sandbox, state);
        registry[2] = environment_host(Provider::Container, suspended_at(1));
        registry[2].id = 3;
        let (mut fake, list, cx) = open(
            &mut app,
            &[(skipped, 0), (idle("b").host(3).stale(), 0)],
            &registry,
            false,
            &PAIR,
        );
        begin(&list, Verb::Resume, cx);
        let [post] = wave(&mut fake, Method::Post, ["/api/hosts/3/resume"]);
        fake.reply(post.id, 200, None);
        settle(cx);
        assert_eq!(
            outcome_line("a", cx),
            Some(format!("Resume: skipped — {why}"))
        );
        assert!(stored(&list, "a", cx));
    }
}

/// Resume starts on the suspended host alone. The skipped host still needs its recovery
/// button and the reason for the previous failure alongside the explanation of the skip.
#[gpui::test]
fn skipped_resume_keeps_the_suspend_remedy(cx: &mut TestAppContext) {
    let mut registry = fleet();
    registry[2].state = suspended_at(1);
    let (mut fake, list, cx) = open(
        cx,
        &[(session("a"), 0), (session("b").host(3).stale(), 0)],
        &registry,
        false,
        &PAIR,
    );
    cx.update(|_, cx| {
        crate::session::current_operations(cx)
            .unwrap()
            .update(cx, |ops, cx| {
                ops.recover_suspend(
                    &OpKey::session("a"),
                    2,
                    crate::host_text::HostText::from_host("pause refused"),
                    cx,
                );
            });
    });
    begin(&list, Verb::Resume, cx);
    let [post] = wave(&mut fake, Method::Post, ["/api/hosts/3/resume"]);
    fake.reply(post.id, 200, None);
    settle(cx);
    let line = label_of(cx, "session-outcome-a").unwrap();
    assert!(
        line.contains("pause refused") && line.contains("Resume: skipped"),
        "{line}"
    );
    assert!(label_of(cx, "session-recover-suspend-a").is_some());
    assert!(stored(&list, "a", cx));
}

// The combined question and changes during an activity read.

/// A stopped container has no frozen processes to pick up on Resume. Both
/// suspension actions must distinguish it from a suspended container in the
/// question and on the row that stays marked afterwards.
#[gpui::test]
fn suspend_skips_distinguish_stopped_and_suspended_containers(cx: &mut TestAppContext) {
    for (verb, path) in [(Verb::Suspend, SUSPEND), (Verb::StopAndSuspend, STOP)] {
        for (state, why) in [
            (
                HostStateView::Stopped { start_failed: None },
                "Already stopped.",
            ),
            (suspended_at(1), "Already suspended."),
        ] {
            let mut app = cx.new_app();
            let mut registry = fleet();
            registry[2] = environment_host(Provider::Container, state);
            registry[2].id = 3;
            let (mut fake, list, cx) = open(
                &mut app,
                &[(idle("a"), 0), (idle("b").host(3).stale(), 0)],
                &registry,
                true,
                &PAIR,
            );
            begin(&list, verb, cx);
            let [read] = wave(&mut fake, Method::Get, [READ]);
            answer(&mut fake, read, &[idle("a")], cx);
            let skip = label_of(cx, "bulk-env-skip-b").expect("the question lists b");
            assert!(skip.ends_with(why), "{skip}");
            click(cx, "prompt-confirm");
            let [post] = wave(&mut fake, Method::Post, [path]);
            if verb == Verb::StopAndSuspend {
                reply(
                    &mut fake,
                    post,
                    &[("a", Ok(None))],
                    HostSuspendOutcome::Suspended,
                    cx,
                );
            } else {
                fake.reply(post.id, 200, None);
                settle(cx);
            }
            assert_eq!(
                outcome_line("b", cx),
                Some(format!("{}: skipped — {why}", verb.name()))
            );
            assert!(!stored(&list, "a", cx) && stored(&list, "b", cx));
        }
    }
}

/// Suspend rebuilds its own rows after checking host activity. New output on the open session must
/// leave its row reading Idle while the automatic mark is pending. A refusal updates the question
/// without sending a Suspend, even though no further session listing arrives.
#[gpui::test]
fn only_a_refused_read_mark_rewords_the_suspend_question(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[(idle("a"), 0), (session("b"), 0)],
        &fleet()[..2],
        false,
        &["session-row-a"],
    );
    assert_eq!(selected(cx).as_deref(), Some("a"));
    // The running bystander makes Suspend ask even though the marked session is idle.
    begin(&list, Verb::Suspend, cx);
    let [read] = wave(&mut fake, Method::Get, [READ]);
    answer(&mut fake, read, &[idle("a"), session("b")], cx);
    show_next_frame(cx);
    assert_eq!(label_of(cx, "bulk-env-status-a").as_deref(), Some("Idle"));

    push(&mut fake, &["a", "b"], &[(idle("a").activity(250), 0)], cx);
    // commands() would acknowledge the very write we need to leave unanswered.
    let sent = fake.commands();
    let [mark] = &sent[..] else {
        panic!("expected one automatic read, got {sent:?}");
    };
    assert_eq!(mark.path, "/api/sessions/a/seen");
    assert_eq!(mark.body, Some(json!({"seen_activity_at": 250})));
    assert_eq!(label_of(cx, "bulk-env-status-a").as_deref(), Some("Idle"));

    fake.reply(mark.id, 500, None);
    settle(cx);
    assert_eq!(
        label_of(cx, "bulk-env-status-a").as_deref(),
        Some("Idle — new output")
    );
    assert!(fake.commands().is_empty());
}

/// A suspended sandbox gets no group heading. Its skipped row must identify the
/// sandbox on its own so the user can tell which session will stay marked.
#[gpui::test]
fn a_skipped_sandbox_names_its_recipe_and_alias(cx: &mut TestAppContext) {
    let mut registry = fleet();
    let mut sandbox = environment_host(Provider::Sandbox, suspended_at(1));
    sandbox.name = "my-sandbox".into();
    sandbox.alias = Some(sandbox.name.clone());
    registry[1] = sandbox;
    let (mut fake, list, cx) = open(
        cx,
        &[
            (session("a").host_name("my-sandbox"), 0),
            (session("b").host(3), 0),
        ],
        &registry,
        false,
        &["session-row-a", "session-row-b"],
    );
    begin(&list, Verb::Suspend, cx);
    let [read] = wave(&mut fake, Method::Get, ["/api/sessions?host=3"]);
    answer(&mut fake, read, &[session("b").host(3)], cx);
    let skip = label_of(cx, "bulk-env-skip-a").expect("the suspended sandbox is skipped");
    assert!(skip.contains("dev sandbox (my-sandbox)"), "{skip}");
    assert!(commands(&mut fake).is_empty());
}

/// Mixed selection alone requires disclosure, even with session confirmations skipped and all
/// bystanders idle. The listing for a quiet host must survive until the other read finishes. Both
/// hosts' Stop rows state their consequences without asking the user to confirm a second time.
#[gpui::test]
fn one_question_includes_quiet_hosts_and_skips(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[
            (session("a"), 0),
            (session("b").host(3), 0),
            (
                session("c")
                    .host(1)
                    .host_name("this machine")
                    .title("local shell"),
                0,
            ),
        ],
        &fleet(),
        true,
        &["session-row-a", "session-row-b", "session-row-c"],
    );
    begin(&list, Verb::StopAndSuspend, cx);
    let [a, b] = wave(&mut fake, Method::Get, [READ, "/api/sessions?host=3"]);
    answer(
        &mut fake,
        a,
        &[session("a"), idle("x").title("sleeping shell")],
        cx,
    );
    assert!(!drawn(cx, "prompt-confirm"));
    answer(
        &mut fake,
        b,
        &[session("b").host(3), idle("y").host(3).title("idle editor")],
        cx,
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    for key in ["a", "b"] {
        assert_eq!(
            label_of(cx, &format!("bulk-env-consequence-{key}")).as_deref(),
            Some("The agent is working. Stopping ends the agent and its processes.")
        );
    }
    for (id, words) in [
        ("bulk-env-other-x", "sleeping shell"),
        (
            "bulk-env-others-2",
            "Other sessions that freeze until Resume",
        ),
        ("bulk-env-selected-3", "Sessions to stop"),
        ("bulk-env-caveat-3", "memory"),
        ("bulk-env-skipped", "Skipped sessions stay marked"),
        ("bulk-env-other-y", "idle editor"),
        ("bulk-env-skip-c", "local shell"),
        ("bulk-env-skip-c", "Local (this machine)"),
    ] {
        let text = label_of(cx, id).unwrap_or_else(|| panic!("missing {id}"));
        assert!(text.contains(words), "{text}");
    }
    assert!(commands(&mut fake).is_empty());
    click(cx, "prompt-confirm");
    assert_eq!(focused_id(cx).as_deref(), Some(COUNT_ID));
    let [a, b] = wave(
        &mut fake,
        Method::Post,
        [STOP, "/api/hosts/3/stop-and-suspend"],
    );
    reply(
        &mut fake,
        a,
        &[("a", Ok(None))],
        HostSuspendOutcome::Suspended,
        cx,
    );
    reply(
        &mut fake,
        b,
        &[("b", Ok(None))],
        HostSuspendOutcome::Suspended,
        cx,
    );
    assert!(stored(&list, "c", cx));
    assert!(
        label_of(cx, "session-outcome-c")
            .unwrap()
            .starts_with("Stop and suspend: skipped")
    );
    assert!(!stored(&list, "a", cx) && !stored(&list, "b", cx));
}

/// A host changing phase after the prompt opens drops out permanently. Bringing it back
/// cannot expand consent or keep an otherwise empty question alive. Neither the question
/// nor the final row should tell the user a host that resumed is still suspended.
#[gpui::test]
fn a_question_narrows_and_closes_without_regaining_hosts(cx: &mut TestAppContext) {
    let mut registry = fleet();
    let (mut fake, list, cx) = open(
        cx,
        &[(session("a"), 0), (session("b").host(3), 0)],
        &registry,
        true,
        &PAIR,
    );
    let previous = focused_id(cx);
    begin(&list, Verb::Suspend, cx);
    let [a, b] = wave(&mut fake, Method::Get, [READ, "/api/sessions?host=3"]);
    answer(&mut fake, a, &[session("a")], cx);
    answer(&mut fake, b, &[session("b").host(3)], cx);
    assert!(drawn(cx, "prompt-confirm"));
    let changed = "The host changed state. Try again.";
    for (index, state, reason) in [
        (1, suspended_at(0), Some("Already suspended.")),
        (1, connected(), Some(changed)),
        (2, suspended_at(0), None),
    ] {
        registry[index].state = state;
        let entries = hosts(&registry);
        fake.push(farhelm_proto::ui_channel::CollectionChanges {
            collection: entries.collection,
            meta: entries.meta,
            upsert: entries.entries,
            remove: Vec::new(),
        });
        settle(cx);
        assert_eq!(drawn(cx, "prompt-confirm"), index == 1);
        if let Some(reason) = reason {
            assert!(label_of(cx, "bulk-env-skip-a").unwrap().contains(reason));
        }
    }
    assert_eq!(
        outcome_line("a", cx),
        Some(format!("Suspend: skipped — {changed}"))
    );
    assert_eq!(focused_id(cx), previous);
    assert!(commands(&mut fake).is_empty());
    assert!(stored(&list, "a", cx) && stored(&list, "b", cx));
}

/// A grouped Suspend sends only on b's key, but starts for a too. A's held key should lose
/// its old Delete notice as soon as the request goes out, before the reply.
#[gpui::test]
fn a_grouped_request_supersedes_a_held_siblings_notice(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(cx, &[(idle("b"), 0), (idle("a"), 0)], &fleet(), false, &[]);
    super::environment_delete_tests::slow_delete(&mut fake, cx);
    for selector in ["session-row-b", "session-row-a"] {
        click_with(cx, selector, ctrl());
    }
    show_next_frame(cx);
    assert_eq!(cx.update(|_, cx| list.read(cx).marking.shown().len()), 2);
    begin(&list, Verb::Suspend, cx);
    let [read] = wave(&mut fake, Method::Get, [READ]);
    answer(&mut fake, read, &[idle("b"), idle("a")], cx);
    let [post] = wave(&mut fake, Method::Post, ["/api/hosts/2/suspend"]);
    assert_eq!(work("a", cx), Some(Work::Suspend));
    assert_eq!(cx.update(|_, cx| outcome::current_line("a", cx)), None);
    fake.reply(post.id, 200, None);
    settle(cx);
    assert_eq!(work("a", cx), None);
    assert_eq!(label_of(cx, "session-outcome-a"), None);
}

/// The second row becomes busy after the press. No Suspend starts on that host, so its first
/// row must keep the earlier Delete's notice alongside the skip. The other host still suspends.
#[gpui::test]
fn a_busy_sibling_withholds_only_its_host(cx: &mut TestAppContext) {
    use super::environment_delete_tests::{SLOW_DELETE, slow_delete};
    let (mut fake, list, cx) = open(
        cx,
        &[(idle("a"), 0), (idle("b"), 0), (idle("c").host(3), 0)],
        &fleet(),
        false,
        &[],
    );
    slow_delete(&mut fake, cx);
    for selector in ["session-row-a", "session-row-b", "session-row-c"] {
        click_with(cx, selector, ctrl());
    }
    show_next_frame(cx);
    assert_eq!(cx.update(|_, cx| list.read(cx).marking.shown().len()), 3);
    begin(&list, Verb::Suspend, cx);
    let [a, b] = wave(&mut fake, Method::Get, [READ, "/api/sessions?host=3"]);
    cx.update(|_, cx| {
        crate::session::current_operations(cx)
            .unwrap()
            .update(cx, |ops, cx| {
                ops.hold(&OpKey::session("b"), Work::Rename, cx).unwrap()
            })
    });
    assert_eq!(work("b", cx), Some(Work::Rename));
    answer(&mut fake, a, &[idle("a"), idle("b")], cx);
    answer(&mut fake, b, &[idle("c").host(3)], cx);
    let [other] = wave(&mut fake, Method::Post, ["/api/hosts/3/suspend"]);
    assert_eq!(work("a", cx), None);
    assert_eq!(work("b", cx), Some(Work::Rename));
    assert_eq!(work("c", cx), Some(Work::Suspend));
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        Some(format!(
            "{SLOW_DELETE} · Suspend: not started, another operation was in progress. Try again."
        ))
    );
    for key in ["a", "b"] {
        assert!(
            label_of(cx, &format!("session-outcome-{key}"))
                .unwrap()
                .contains("not started")
        );
    }
    fake.reply(other.id, 200, None);
    settle(cx);
    assert_eq!(work("c", cx), None);
    assert!(label_of(cx, "session-outcome-c").is_none());
    for key in ["a", "b", "c"] {
        assert!(!stored(&list, key, cx));
    }
}

/// A launch that acquires its destination during the read invalidates even a quiet Suspend.
/// The launch itself moves focus, so check the actual host refusal as well as the absence of a prompt.
#[gpui::test]
fn a_launch_during_the_read_excludes_its_host(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[(idle("a"), 0)],
        &fleet()[..2],
        false,
        &["session-row-a"],
    );
    begin(&list, Verb::Suspend, cx);
    let [read] = wave(&mut fake, Method::Get, [READ]);
    let create = crate::launcher::launch_tests::launch_to(&mut fake, cx, 2);
    assert_eq!(create.body.unwrap()["host"], 2);
    assert!(cx.update(|_, cx| super::environment::lifecycle_refusal(2, cx).is_some()));
    answer(&mut fake, read, &[idle("a")], cx);
    assert!(!drawn(cx, "prompt-confirm"));
    assert!(!capture(&list, Verb::Suspend, cx).offered());
    assert!(
        fake.commands()
            .iter()
            .all(|command| !command.path.ends_with("/suspend"))
    );
    assert!(stored(&list, "a", cx));
}

/// Activity that needs permission cannot interrupt the user's next action. A newer press while
/// the request waits leaves focus alone, preserves the marks and releases the read for another attempt.
#[gpui::test]
fn a_late_question_respects_moved_focus(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[(session("a"), 0)],
        &fleet()[..2],
        true,
        &["session-row-a"],
    );
    begin(&list, Verb::Suspend, cx);
    let [read] = wave(&mut fake, Method::Get, [READ]);
    assert!(capture(&list, Verb::Suspend, cx).unavailable().is_some());
    let mark = cx.update(|_, cx| crate::focus::Mark::take(cx));
    keys(cx, "tab");
    assert!(cx.update(|_, cx| crate::focus::has_moved_on(&mark, cx)));
    let focus = focused_id(cx);
    answer(&mut fake, read, &[session("a")], cx);
    assert!(!drawn(cx, "prompt-confirm"));
    assert_eq!(focused_id(cx), focus);
    assert!(commands(&mut fake).is_empty());
    assert!(
        label_of(cx, "session-outcome-a")
            .unwrap()
            .contains("not started")
    );
    assert!(stored(&list, "a", cx));
    begin(&list, Verb::Suspend, cx);
    wave(&mut fake, Method::Get, [READ]);
}

// Consent across changes to the listing and the marks.

/// The question opens when the last activity read finishes, which can be just as the user presses a key or clicks
/// for some other reason. Input that beats the first frame showing it must not stop agents and close tabs nobody
/// was warned about. Specified: focus starts on Cancel, so an early Enter dismisses the question and keeps the
/// mark. A click on Confirm, or Enter while Confirm has focus, does nothing until that frame is shown. After it, one
/// click sends one Stop and suspend.
#[gpui::test]
fn an_unseen_question_cannot_be_confirmed(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[(session("a"), 1)],
        &fleet()[..2],
        false,
        &["session-row-a"],
    );
    let ask = |fake: &mut FakeHelm, cx: &mut VisualTestContext| {
        begin(&list, Verb::StopAndSuspend, cx);
        let [read] = wave(fake, Method::Get, [READ]);
        answer(fake, read, &[session("a").tabs(1)], cx);
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    };
    // `keys` and `click` show a frame first, so the early input goes through the raw helpers.
    ask(&mut fake, cx);
    press(cx, "enter", false);
    release(cx, "enter");
    assert!(!drawn(cx, "prompt"));
    assert!(commands(&mut fake).is_empty());
    assert!(stored(&list, "a", cx));

    ask(&mut fake, cx);
    let at = test_support::center(cx, "prompt-confirm");
    cx.update(|window, cx| test_support::click_before_redraw(at, window, cx));
    settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    press(cx, "enter", false);
    release(cx, "enter");
    assert!(drawn(cx, "prompt"));
    assert!(commands(&mut fake).is_empty());

    click(cx, "prompt-confirm");
    wave(&mut fake, Method::Post, [STOP]);
}

/// Stop and suspend has its own question. The old answer must expire even
/// when a second run on the host exits with identical guards.
#[gpui::test]
fn a_new_exited_run_rearms_stop_and_suspend(cx: &mut TestAppContext) {
    check_a_new_exited_run_rearms_stop_and_suspend(cx, false);
}

/// Terminal rows have no direct permission summary. A new launch alone
/// must invalidate an answer or press that still looks applicable.
#[gpui::test]
fn a_new_exited_run_rearms_stop_and_suspend_terminal(cx: &mut TestAppContext) {
    check_a_new_exited_run_rearms_stop_and_suspend(cx, true);
}

/// Hold the words and action constant while varying only the run evidence.
fn check_a_new_exited_run_rearms_stop_and_suspend(cx: &mut TestAppContext, terminal: bool) {
    let run = |n| {
        if terminal {
            ended("a").terminal_run(n)
        } else {
            ended("a").direct_run(n)
        }
    };
    let row = |generation| run(generation);
    let (mut fake, list, cx) = open(cx, &[(row(1), 1)], &fleet()[..2], false, &["session-row-a"]);
    begin(&list, Verb::StopAndSuspend, cx);
    let [read] = wave(&mut fake, Method::Get, [READ]);
    answer(&mut fake, read, &[row(1).tabs(1)], cx);
    show_next_frame(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    let at = test_support::center(cx, "prompt-confirm");
    push(&mut fake, &["a"], &[(row(2), 1)], cx);
    cx.update(|window, cx| test_support::click_before_redraw(at, window, cx));
    settle(cx);
    assert!(commands(&mut fake).is_empty());
    assert!(drawn(cx, "prompt-confirm"));
    click(cx, "prompt-confirm");
    let [post] = wave(&mut fake, Method::Post, [STOP]);
    assert_eq!(post.body.unwrap()["sessions"][0]["id"], "a");
}

/// Two runs can fail with identical visible words. A click before the new frame is shown
/// must never send the new guard. A fresh answer carries that run and the tab consent together.
#[gpui::test]
fn a_reword_replaces_the_failed_run(cx: &mut TestAppContext) {
    let first = "ab".repeat(16);
    let second = "cd".repeat(16);
    let row = |run: &str| session("a").failed_direct(run);
    let (mut fake, list, cx) = open(
        cx,
        &[(row(&first), 1)],
        &fleet()[..2],
        false,
        &["session-row-a"],
    );
    begin(&list, Verb::StopAndSuspend, cx);
    let [read] = wave(&mut fake, Method::Get, [READ]);
    answer(&mut fake, read, &[row(&first).tabs(1)], cx);
    show_next_frame(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    let at = test_support::center(cx, "prompt-confirm");
    push(&mut fake, &["a"], &[(row(&second), 1)], cx);
    cx.update(|window, cx| test_support::click_before_redraw(at, window, cx));
    settle(cx);
    assert!(commands(&mut fake).is_empty());
    assert!(drawn(cx, "prompt-confirm"));
    click(cx, "prompt-confirm");
    let [post] = wave(&mut fake, Method::Post, [STOP]);
    assert_eq!(
        post.body.unwrap()["sessions"][0]["request"],
        json!({"failed_run":second,"refuse_if_working":true,"refuse_if_agent_running":false,"refuse_if_tabs_open":false})
    );
}

/// A stale registry can identify the environment yet cannot establish the Stop policy or
/// prove a quiet machine. Even a complete idle read must leave the decision with the user.
#[gpui::test]
fn a_failed_registry_still_allows_checked_suspend(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[(idle("a"), 0)],
        &fleet()[..2],
        true,
        &["session-row-a"],
    );
    assert!(capture(&list, Verb::StopAndSuspend, cx).offered());
    super::environment_delete_tests::push_failed_hosts_read(&mut fake, cx);
    assert!(!capture(&list, Verb::StopAndSuspend, cx).offered());
    begin(&list, Verb::Suspend, cx);
    let [read] = wave(&mut fake, Method::Get, [READ]);
    answer(&mut fake, read, &[idle("a")], cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    keys(cx, "escape");
    assert!(!drawn(cx, "prompt-confirm"));
    assert!(stored(&list, "a", cx));
    assert!(commands(&mut fake).is_empty());
    push_host(&mut fake, &fleet()[1], cx);
    assert!(capture(&list, Verb::StopAndSuspend, cx).offered());
}

/// If the user never sees another question, nothing after the press can expand Stop consent.
/// In particular a new failed run, replaced agent or newly opened tab needs the old guard.
#[gpui::test]
fn a_quiet_stop_keeps_press_time_guards(cx: &mut TestAppContext) {
    let first = "ab".repeat(16);
    let (mut fake, list, cx) = open(
        cx,
        &[
            (
                session("a").agent_instance("second").failed_direct(&first),
                0,
            ),
            (ended("b"), 0),
        ],
        &fleet()[..2],
        true,
        &PAIR,
    );
    begin(&list, Verb::StopAndSuspend, cx);
    let [read] = wave(&mut fake, Method::Get, [READ]);
    let next = session("a")
        .agent_instance("third")
        .failed_direct(&"cd".repeat(16));
    push(
        &mut fake,
        &["a", "b"],
        &[(next.clone(), 1), (idle("b"), 0)],
        cx,
    );
    answer(&mut fake, read, &[next.tabs(1), idle("b")], cx);
    let [post] = wave(&mut fake, Method::Post, [STOP]);
    assert_eq!(
        post.body.unwrap()["sessions"],
        json!([
            {"id":"a","request":{"refuse_if_tabs_open":true,"refuse_if_working":false,"refuse_if_agent_running":false,"failed_run":first,"expected_agent_instance":"second"}},
            {"id":"b","request":{"refuse_if_tabs_open":true,"refuse_if_working":false,"refuse_if_agent_running":true}}
        ])
    );
}

/// The fresh Running exemption belongs only to a program Stop has permission to end.
/// Stale and unknown readings on the selected session and a running bystander still ask.
#[gpui::test]
fn only_unconditionally_stopped_fresh_running_rows_are_exempt(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[(session("a"), 0), (ended("b"), 0)],
        &fleet()[..2],
        true,
        &PAIR,
    );
    for (rows, warning) in [
        vec![session("a"), session("b")],
        vec![session("a").stale(), ended("b")],
        vec![session("a").status(json!({"state":"unknown"})), ended("b")],
        vec![session("a"), ended("b"), session("other")],
    ]
    .into_iter()
    .zip([
        "may interrupt",
        "couldn't verify",
        "couldn't verify",
        "may interrupt",
    ]) {
        begin(&list, Verb::StopAndSuspend, cx);
        let [read] = wave(&mut fake, Method::Get, [READ]);
        answer(&mut fake, read, &rows, cx);
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
        assert!(
            label_of(cx, "bulk-env-warning-2")
                .unwrap()
                .contains(warning)
        );
        click(cx, "prompt-cancel");
        assert!(stored(&list, "a", cx) && stored(&list, "b", cx));
        assert!(commands(&mut fake).is_empty());
    }
}

/// Starting a second action is a marking choice in its own right. No mark gesture or
/// prompt intervenes between its press and the first batch's reply.
#[gpui::test]
fn an_activity_read_protects_marks_from_an_older_completion(cx: &mut TestAppContext) {
    let mut registry = fleet();
    registry[1] = environment_host(Provider::Sandbox, suspended_at(0));
    let (mut fake, list, cx) = open(
        cx,
        &[(session("a").stale(), 0), (idle("b").host(3), 0)],
        &registry,
        false,
        &PAIR,
    );
    begin(&list, Verb::Resume, cx);
    let [resume] = wave(&mut fake, Method::Post, ["/api/hosts/2/resume"]);
    begin(&list, Verb::Suspend, cx);
    let [read] = wave(&mut fake, Method::Get, ["/api/sessions?host=3"]);
    fake.reply(resume.id, 200, None);
    settle(cx);
    assert_eq!(work("a", cx), None);
    assert!(stored(&list, "a", cx));
    answer(&mut fake, read, &[idle("b").host(3)], cx);
    assert!(drawn(cx, "prompt-confirm"));
    keys(cx, "escape");
    assert!(stored(&list, "a", cx) && stored(&list, "b", cx));
}

/// A filtered omission leaves the question intact. Confirm must not turn a promised Stop
/// into a freeze by sending just the visible sibling to the same host. The sibling's row says so, and a notice counts
/// the hidden session, whose Stop was withheld too (R-G7ACS).
#[gpui::test]
fn filtering_a_stop_target_withholds_its_host(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[(session("a"), 1), (session("b"), 0)],
        &fleet()[..2],
        false,
        &PAIR,
    );
    begin(&list, Verb::StopAndSuspend, cx);
    let [read] = wave(&mut fake, Method::Get, [READ]);
    answer(&mut fake, read, &[session("a").tabs(1), session("b")], cx);
    assert!(drawn(cx, "prompt-confirm"));
    fake.push(super::tests::change(
        super::host_rail::tests::filtered(&["a"], 2, 1),
        &[],
        &["b"],
    ));
    settle(cx);
    assert!(!drawn(cx, "session-row-b"));
    assert!(stored(&list, "b", cx));
    click(cx, "prompt-confirm");
    assert!(commands(&mut fake).is_empty());
    assert!(stored(&list, "a", cx));
    assert!(
        label_of(cx, "session-outcome-a")
            .unwrap()
            .contains("selection changed")
    );
    assert_eq!(
        skip_notices(cx),
        ["Stop and suspend skipped 1 session because the list no longer shows it."]
    );
}

/// Push the sessions list with `gone` filtered out of `shown`, as the helm does when a session stops matching the
/// query. The helm still counts it, so nothing says it was deleted, and its mark stays.
fn filter_out(fake: &mut FakeHelm, shown: &[&str], gone: &str, cx: &mut VisualTestContext) {
    let matching = shown.len() as u64;
    fake.push(super::tests::change(
        super::host_rail::tests::filtered(shown, matching + 1, matching),
        &[],
        &[gone],
    ));
    settle(cx);
}

/// `key`'s row says that its host was left alone because the selection changed.
fn assert_selection_changed(key: &str, cx: &mut VisualTestContext) {
    let text = label_of(cx, &format!("session-outcome-{key}")).expect("the row says why");
    assert!(text.contains("selection changed"), "{key}: {text}");
}

/// Why this matters: a session can finish while Farhelm checks its host, and leave a list filtered to running ones.
/// Nothing asks at that point, so stopping the rest and suspending the host would freeze the session the user chose
/// to stop, with its tab still open and nothing on screen to say so (R-KS7NC).
///
/// Specified: with two marked sessions on one host, one leaves the filtered list during the check and is now idle with
/// a tab. No question opens and nothing is sent. The other stays marked and says that the selection changed. A window
/// notice says that one session was skipped, since the hidden one has no row to say it.
#[gpui::test]
fn a_stop_target_filtered_out_during_the_check_withholds_its_host(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[(session("a"), 0), (session("b"), 0)],
        &fleet()[..2],
        false,
        &PAIR,
    );
    begin(&list, Verb::StopAndSuspend, cx);
    let [read] = wave(&mut fake, Method::Get, [READ]);
    filter_out(&mut fake, &["a"], "b", cx);
    assert!(!drawn(cx, "session-row-b"), "the premise: b left the list");
    answer(&mut fake, read, &[session("a"), idle("b").tabs(1)], cx);
    assert!(!drawn(cx, "prompt-confirm"));
    assert!(commands(&mut fake).is_empty());
    assert!(stored(&list, "a", cx));
    assert_selection_changed("a", cx);
    assert_eq!(
        skip_notices(cx),
        ["Stop and suspend skipped 1 session because the list no longer shows it."]
    );
}

/// Why this matters: a session can also stop being a target while it stays listed and marked: a session from an old
/// container format can no longer be acted on, and one can turn up on another host. Its host is left alone just the
/// same, but its own row must say what happened to it. "The selection changed" would send the user looking for the wrong
/// thing (R-KS7NC, R-87FAP).
///
/// Specified: with two marked sessions on each of two hosts, during the check one session of the first host is listed as
/// retired and one of the second host moves to the first. No question opens and nothing is sent. Those two rows give
/// their own reason, and the other two say that the selection changed.
#[gpui::test]
fn a_stop_target_that_retires_or_changes_hosts_withholds_its_host(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[
            (session("a"), 0),
            (session("b"), 0),
            (session("c").host(3), 0),
            (session("d").host(3), 0),
        ],
        &fleet(),
        false,
        &[
            "session-row-a",
            "session-row-b",
            "session-row-c",
            "session-row-d",
        ],
    );
    begin(&list, Verb::StopAndSuspend, cx);
    let [first, second] = wave(&mut fake, Method::Get, [READ, "/api/sessions?host=3"]);
    push(
        &mut fake,
        &["a", "b", "c", "d"],
        &[(retired("b"), 0), (session("d").host(2), 0)],
        cx,
    );
    answer(&mut fake, first, &[session("a"), session("d")], cx);
    answer(&mut fake, second, &[session("c").host(3)], cx);
    assert!(!drawn(cx, "prompt-confirm"));
    assert!(commands(&mut fake).is_empty());
    for key in ["a", "c"] {
        assert_selection_changed(key, cx);
    }
    for (key, why) in [
        ("b", Blocker::Retired.reason()),
        ("d", "This session changed hosts."),
    ] {
        let text = label_of(cx, &format!("session-outcome-{key}")).expect("the row says why");
        assert!(text.contains(why), "{key}: {text}");
    }
}

/// Why this matters: the button the user pressed was drawn for two sessions. If one leaves the list between that frame
/// and the press, the press no longer describes what would happen to the host (R-KS7NC).
///
/// Specified: with an action drawn for two sessions on one host, one leaves the filtered list and then the drawn action
/// is pressed. Not even the activity check is sent, and the other session stays marked with the reason.
#[gpui::test]
fn a_stop_target_gone_before_the_press_withholds_its_host(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[(session("a"), 0), (session("b"), 0)],
        &fleet()[..2],
        false,
        &PAIR,
    );
    let pressed = capture(&list, Verb::StopAndSuspend, cx);
    filter_out(&mut fake, &["a"], "b", cx);
    cx.update(|window, cx| list.update(cx, |list, cx| list.bulk_environment(&pressed, window, cx)));
    settle(cx);
    assert!(
        commands(&mut fake).is_empty(),
        "not even the check was sent"
    );
    assert!(!drawn(cx, "prompt-confirm"));
    assert!(stored(&list, "a", cx));
    assert_selection_changed("a", cx);
}

/// Why this matters: one host's changed selection is no reason to hold back another host, but the user must see which
/// sessions were left out before anything goes ahead (R-BTHWQ, R-KS7NC).
///
/// Specified: with two sessions on one host and one on another, one of the two leaves the filtered list during the
/// check. A question opens that lists the other one as skipped. Confirming it sends one request, for the second host.
#[gpui::test]
fn a_withheld_host_leaves_the_others_going(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[
            (session("a"), 0),
            (session("b"), 0),
            (session("c").host(3), 0),
        ],
        &fleet(),
        false,
        &["session-row-a", "session-row-b", "session-row-c"],
    );
    begin(&list, Verb::StopAndSuspend, cx);
    let [first, second] = wave(&mut fake, Method::Get, [READ, "/api/sessions?host=3"]);
    filter_out(&mut fake, &["a", "c"], "b", cx);
    answer(&mut fake, first, &[session("a"), idle("b")], cx);
    answer(&mut fake, second, &[session("c").host(3)], cx);
    let skipped = label_of(cx, "bulk-env-skip-a").expect("the question lists a as skipped");
    assert!(skipped.contains("selection changed"), "{skipped}");
    assert!(commands(&mut fake).is_empty());
    click(cx, "prompt-confirm");
    let [post] = wave(&mut fake, Method::Post, ["/api/hosts/3/stop-and-suspend"]);
    reply(
        &mut fake,
        post,
        &[("c", Ok(None))],
        HostSuspendOutcome::Suspended,
        cx,
    );
    assert!(stored(&list, "a", cx) && !stored(&list, "c", cx));
    assert_selection_changed("a", cx);
}

/// Why this matters: a host whose only selected session leaves has no row left to explain anything on. A question
/// about it would name nothing, so the other hosts go on without it, and only a window notice can say that this one was
/// left alone (R-G7ACS).
///
/// Specified: with one session on each of two hosts, the first one's leaves the filtered list during the check and the
/// second host is quiet. No question opens, one request goes out, for the second host, and a notice says that one
/// session was skipped.
#[gpui::test]
fn a_host_that_loses_its_only_target_asks_nothing(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[(session("a"), 0), (idle("b").host(3), 0)],
        &fleet(),
        false,
        &PAIR,
    );
    begin(&list, Verb::StopAndSuspend, cx);
    let [first, second] = wave(&mut fake, Method::Get, [READ, "/api/sessions?host=3"]);
    filter_out(&mut fake, &["b"], "a", cx);
    answer(&mut fake, first, &[session("a")], cx);
    answer(&mut fake, second, &[idle("b").host(3)], cx);
    assert!(!drawn(cx, "prompt-confirm"));
    wave(&mut fake, Method::Post, ["/api/hosts/3/stop-and-suspend"]);
    assert_eq!(
        skip_notices(cx),
        ["Stop and suspend skipped 1 session because the list no longer shows it."]
    );
}

/// Why this matters: when the only marked session leaves during the check, the Suspend ends with nothing on screen, and
/// a billed sandbox keeps running (R-G7ACS).
///
/// Specified: the one marked session leaves the filtered list during a Suspend's check. No question opens, nothing is
/// sent, its mark stays, and a notice says that one session was skipped.
#[gpui::test]
fn the_only_session_leaving_during_the_check_is_reported(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[(idle("a"), 0), (idle("b"), 0)],
        &fleet()[..2],
        false,
        &["session-row-b"],
    );
    begin(&list, Verb::Suspend, cx);
    let [read] = wave(&mut fake, Method::Get, [READ]);
    filter_out(&mut fake, &["a"], "b", cx);
    answer(&mut fake, read, &[idle("a"), idle("b")], cx);
    assert!(!drawn(cx, "prompt-confirm"));
    assert!(commands(&mut fake).is_empty());
    assert!(stored(&list, "b", cx));
    assert_eq!(skip_notices(cx), [SUSPEND_SKIPPED_ONE]);
}

/// Suspend's notice about one session that left the list.
const SUSPEND_SKIPPED_ONE: &str = "Suspend skipped 1 session because the list no longer shows it.";

/// Why this matters: while another session of the host is still in the action, whether the host is suspended depends on
/// the answer, so a notice about the hidden one could turn out false. The rows that stay say what becomes of the host
/// (R-G7ACS).
///
/// Specified: of two marked sessions on one host, one leaves the filtered list during the check, and a question opens
/// about the other. No notice is posted then, nor once the question is confirmed or cancelled, as `confirmed` says.
fn a_sibling_left_in_the_action_leaves_no_notice(cx: &mut TestAppContext, confirmed: bool) {
    let (mut fake, list, cx) = open(
        cx,
        &[(session("a"), 0), (session("b"), 0)],
        &fleet()[..2],
        false,
        &PAIR,
    );
    begin(&list, Verb::Suspend, cx);
    let [read] = wave(&mut fake, Method::Get, [READ]);
    filter_out(&mut fake, &["a"], "b", cx);
    assert!(!drawn(cx, "session-row-b"), "the premise: b is hidden");
    answer(&mut fake, read, &[session("a"), session("b")], cx);
    assert!(
        drawn(cx, "prompt-confirm"),
        "the premise: a running agent asks"
    );
    assert_eq!(skip_notices(cx), [""; 0]);
    if confirmed {
        click(cx, "prompt-confirm");
        wave(&mut fake, Method::Post, ["/api/hosts/2/suspend"]);
    } else {
        click(cx, "prompt-cancel");
        assert!(commands(&mut fake).is_empty());
    }
    assert_eq!(skip_notices(cx), [""; 0]);
}

/// [`a_sibling_left_in_the_action_leaves_no_notice`], confirmed.
#[gpui::test]
fn a_session_hidden_during_the_check_beside_a_suspended_one_is_not_counted(
    cx: &mut TestAppContext,
) {
    a_sibling_left_in_the_action_leaves_no_notice(cx, true);
}

/// [`a_sibling_left_in_the_action_leaves_no_notice`], cancelled.
#[gpui::test]
fn a_session_hidden_during_the_check_is_not_counted_after_cancel(cx: &mut TestAppContext) {
    a_sibling_left_in_the_action_leaves_no_notice(cx, false);
}

/// Start a Suspend of running a and b on host 2 and of running c on host 3, let the question open, and hide b. Every
/// session is running, so the question asks about both hosts.
fn ask_then_hide_b(
    cx: &mut TestAppContext,
) -> (FakeHelm, Entity<SessionList>, &mut VisualTestContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[
            (session("a"), 0),
            (session("b"), 0),
            (session("c").host(3), 0),
        ],
        &fleet(),
        false,
        &["session-row-a", "session-row-b", "session-row-c"],
    );
    begin(&list, Verb::Suspend, cx);
    let [first, second] = wave(&mut fake, Method::Get, [READ, "/api/sessions?host=3"]);
    answer(&mut fake, first, &[session("a"), session("b")], cx);
    answer(&mut fake, second, &[session("c").host(3)], cx);
    assert!(drawn(cx, "prompt-confirm"), "the premise");
    filter_out(&mut fake, &["a", "c"], "b", cx);
    assert!(drawn(cx, "prompt-confirm"), "a filter removes no target");
    (fake, list, cx)
}

/// Why this matters: a host's Suspend freezes every session on it, the hidden one included, so counting it as skipped
/// would be false. If the Suspend fails, its row has to say so like the others, once it is back (R-G7ACS, R-87FAP).
///
/// Specified: with b hidden while the question is open, confirming sends both hosts' Suspends and posts no notice. b's
/// host refuses. Shown again, b gives the same reason as a and is still marked.
#[gpui::test]
fn a_hidden_session_hears_of_its_hosts_failed_suspend(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = ask_then_hide_b(cx);
    click(cx, "prompt-confirm");
    let [first, second] = wave(
        &mut fake,
        Method::Post,
        ["/api/hosts/2/suspend", "/api/hosts/3/suspend"],
    );
    assert_eq!(skip_notices(cx), [""; 0]);
    fake.reply(first.id, 502, Some(json!("the provider refused")));
    fake.reply(second.id, 200, None);
    settle(cx);
    push(&mut fake, &["a", "b", "c"], &[(session("b"), 0)], cx);
    for key in ["a", "b"] {
        let line = outcome_line(key, cx).expect("the row says why");
        assert!(line.contains("the provider refused"), "{key}: {line}");
    }
    assert!(!stored(&list, "a", cx) && stored(&list, "b", cx));
    assert_eq!(skip_notices(cx), [""; 0]);
}

/// Why this matters: the sessions sent lose their old line when they are held, but a hidden one is not held. Left
/// alone, it would still say that its Suspend was refused after this one has suspended it (R-87FAP).
///
/// Specified: as above, with b already saying that an earlier Suspend was refused. Both hosts are suspended this time,
/// and b, shown again, says nothing.
#[gpui::test]
fn a_hidden_session_loses_an_old_failure_once_its_host_is_suspended(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = ask_then_hide_b(cx);
    let failed = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let operations = crate::session::current_operations(cx).unwrap();
            operations.read(cx).failure(&OpKey::session("b")).is_some()
        })
    };
    cx.update(|_, cx| {
        super::bulk::leave_line("b", Work::Suspend, "", "the provider refused", cx);
    });
    assert!(failed(cx), "the premise: b has an old line");
    click(cx, "prompt-confirm");
    let sent = wave(
        &mut fake,
        Method::Post,
        ["/api/hosts/2/suspend", "/api/hosts/3/suspend"],
    );
    for post in sent {
        fake.reply(post.id, 200, None);
    }
    settle(cx);
    assert!(!failed(cx));
}

/// Why this matters: a busy session holds back its whole host at the last moment, so the hidden one beside it isn't
/// suspended after all and has no row to say so (R-G7ACS).
///
/// Specified: as above, with a's Rename in flight at the answer. Only the other host's Suspend goes out. a says it was
/// not started, and a notice says that one session was skipped.
#[gpui::test]
fn a_hidden_session_counts_when_a_busy_sibling_holds_its_host_back(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = ask_then_hide_b(cx);
    cx.update(|_, cx| super::bulk::hold("a", Work::Rename, cx).unwrap());
    click(cx, "prompt-confirm");
    wave(&mut fake, Method::Post, ["/api/hosts/3/suspend"]);
    let line = outcome_line("a", cx).expect("a says why");
    assert!(line.contains("not started"), "{line}");
    assert_eq!(skip_notices(cx), [SUSPEND_SKIPPED_ONE]);
}

/// Why this matters: the question already told the user which sessions it skips, so a notice counting one of them would
/// be about something they never asked for (R-G7ACS).
///
/// Specified: a question about c lists b as skipped, because b's host was suspended meanwhile. A filter then hides b.
/// A registry rename must still reach b's skipped row without making b eligible again.
/// Confirming suspends c's host and posts no notice.
#[gpui::test]
fn a_session_listed_as_skipped_is_not_counted_once_hidden(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[
            (session("a").host(1), 0),
            (session("b"), 0),
            (session("c").host(3), 0),
        ],
        &fleet(),
        false,
        &["session-row-b", "session-row-c"],
    );
    begin(&list, Verb::Suspend, cx);
    let [first, second] = wave(&mut fake, Method::Get, [READ, "/api/sessions?host=3"]);
    push_host(
        &mut fake,
        &environment_host(Provider::Sandbox, suspended_at(1)),
        cx,
    );
    answer(&mut fake, first, &[session("b")], cx);
    answer(&mut fake, second, &[session("c").host(3)], cx);
    assert!(label_of(cx, "bulk-env-skip-b").is_some(), "the premise");
    filter_out(&mut fake, &["a", "c"], "b", cx);
    assert!(!drawn(cx, "session-row-b"), "the premise: b is hidden");
    let mut host = environment_host(Provider::Sandbox, suspended_at(1));
    host.name = "renamed-sandbox".into();
    host.alias = Some(host.name.clone());
    push_host(&mut fake, &host, cx);
    let skip = label_of(cx, "bulk-env-skip-b").expect("the question retains b");
    assert!(skip.contains("dev sandbox (renamed-sandbox)"), "{skip}");
    assert!(commands(&mut fake).is_empty());
    click(cx, "prompt-confirm");
    wave(&mut fake, Method::Post, ["/api/hosts/3/suspend"]);
    assert_eq!(skip_notices(cx), [""; 0]);
}

/// The line `key`'s row shows, `None` without one.
fn outcome_line(key: &str, cx: &mut VisualTestContext) -> Option<String> {
    label_of(cx, &format!("session-outcome-{key}"))
}

/// Why this matters: marks are never acted on while the list doesn't show them, so opening Hosts during the check stops
/// the whole Suspend. Someone who comes back to a silent list believes their billed sandboxes are suspended
/// (R-KS7NC, R-PTEYX).
///
/// Specified: of three checked sessions, one is unmarked before Hosts opens and one has its host suspended while it is
/// open. The check then answers. No question opens and nothing is sent. Back in the list, the first says nothing, the
/// suspended session says it was already suspended, and the other says it was not started. Both stay marked.
#[gpui::test]
fn opening_hosts_during_the_check_says_it_was_not_started(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[(idle("a"), 0), (idle("b"), 0), (idle("c").host(3), 0)],
        &fleet(),
        false,
        &["session-row-a", "session-row-b", "session-row-c"],
    );
    begin(&list, Verb::Suspend, cx);
    let [first, second] = wave(&mut fake, Method::Get, [READ, "/api/sessions?host=3"]);
    click_with(cx, "session-row-b", ctrl());
    assert!(!stored(&list, "b", cx), "the premise: b is unmarked");
    click(cx, "hosts-panel-toggle");
    assert!(drawn(cx, "hosts-panel"), "the premise: Hosts shows");
    let mut suspended = environment_host(Provider::Container, suspended_at(1));
    suspended.id = 3;
    push_host(&mut fake, &suspended, cx);
    answer(&mut fake, first, &[idle("a"), idle("b")], cx);
    answer(&mut fake, second, &[idle("c").host(3)], cx);
    assert!(!drawn(cx, "prompt-confirm"));
    assert!(commands(&mut fake).is_empty());

    click(cx, "hosts-panel-toggle");
    assert_eq!(
        outcome_line("a", cx).as_deref(),
        Some("Suspend: not started. Try again.")
    );
    assert_eq!(outcome_line("b", cx), None);
    assert_eq!(
        outcome_line("c", cx).as_deref(),
        Some("Suspend: skipped — Already suspended.")
    );
    assert!(stored(&list, "a", cx) && stored(&list, "c", cx));
}

/// Why this matters: a second press leaves out a host whose check is still running. Without a word about it, someone
/// would believe that the second action covers that host too, and the first check speaks only for the sessions it
/// took, and only once it ends (R-87FAP, R-KS7NC).
///
/// Specified: a Suspend checks a, and a second one, with b on a's host and c elsewhere marked too, checks only c. At
/// once, a and b say that an earlier check was still running. Hosts opens, and the checks answer in that order. Then a
/// and c say they were not started, and b's line stays.
#[gpui::test]
fn overlapping_checks_each_explain_their_own_sessions(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[(idle("a"), 0), (idle("b"), 0), (idle("c").host(3), 0)],
        &fleet(),
        false,
        &["session-row-a"],
    );
    begin(&list, Verb::Suspend, cx);
    let [first] = wave(&mut fake, Method::Get, [READ]);
    click_with(cx, "session-row-b", ctrl());
    click_with(cx, "session-row-c", ctrl());
    begin(&list, Verb::Suspend, cx);
    let [second] = wave(&mut fake, Method::Get, ["/api/sessions?host=3"]);
    for key in ["a", "b"] {
        let line = outcome_line(key, cx).expect("the press says what it left out");
        assert!(line.contains(EARLIER_CHECK), "{key}: {line}");
    }
    click(cx, "hosts-panel-toggle");
    assert!(drawn(cx, "hosts-panel"), "the premise: Hosts shows");
    answer(&mut fake, first, &[idle("a"), idle("b")], cx);
    answer(&mut fake, second, &[idle("c").host(3)], cx);
    assert!(commands(&mut fake).is_empty());

    click(cx, "hosts-panel-toggle");
    for key in ["a", "c"] {
        let line = outcome_line(key, cx).expect("the row says it was not started");
        assert!(line.contains("not started"), "{key}: {line}");
    }
    let line = outcome_line("b", cx).expect("b says why");
    assert!(line.contains(EARLIER_CHECK), "{line}");
}

/// Why this matters: the second of two overlapping checks lists the first one's session as skipped. Writing that on its
/// row again at the answer would replace what the first check has said since.
///
/// Specified: a Suspend checks a, and a second one, with c on another host marked too, checks c. The first finds that
/// the user has moved on and says so on a. The second asks, listing a as skipped. Confirming suspends c's host, and a's
/// line stays as it was.
#[gpui::test]
fn a_later_check_keeps_what_an_earlier_one_said(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[(session("a"), 0), (session("c").host(3), 0)],
        &fleet(),
        false,
        &["session-row-a"],
    );
    begin(&list, Verb::Suspend, cx);
    let [first] = wave(&mut fake, Method::Get, [READ]);
    click_with(cx, "session-row-c", ctrl());
    begin(&list, Verb::Suspend, cx);
    let [second] = wave(&mut fake, Method::Get, ["/api/sessions?host=3"]);
    answer(&mut fake, first, &[session("a")], cx);
    let said = outcome_line("a", cx).expect("the premise: the first check said how it ended");
    assert!(said.contains("not started"), "the premise: {said}");
    answer(&mut fake, second, &[session("c").host(3)], cx);
    assert!(drawn(cx, "prompt-confirm"), "the premise: the second asks");
    click(cx, "prompt-confirm");
    wave(&mut fake, Method::Post, ["/api/hosts/3/suspend"]);
    assert_eq!(outcome_line("a", cx), Some(said));
}

/// Why this matters: a listing the helm could not read hides the marks just as Hosts does, and the user did nothing to
/// cause it, so the silence would be even harder to explain (R-KS7NC, R-PTEYX).
///
/// Specified: with two sessions being checked on one host, the listing fails before the check answers. Nothing opens and
/// nothing is sent. Once the listing is read again, both sessions are still marked and say they were not started.
#[gpui::test]
fn a_listing_that_fails_during_the_check_says_it_was_not_started(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[(idle("a"), 0), (idle("b"), 0)],
        &fleet()[..2],
        false,
        &PAIR,
    );
    begin(&list, Verb::Suspend, cx);
    let [read] = wave(&mut fake, Method::Get, [READ]);
    let mut failed = super::tests::listing_meta(&["a", "b"], 2, false);
    failed.availability = farhelm_proto::ui_channel::Availability::Unavailable {
        error: "the helm could not read its sessions".into(),
    };
    fake.push(super::tests::change(failed, &[], &[]));
    settle(cx);
    assert!(!drawn(cx, COUNT_ID), "the premise: no mark counts");
    answer(&mut fake, read, &[idle("a"), idle("b")], cx);
    assert!(!drawn(cx, "prompt-confirm"));
    assert!(commands(&mut fake).is_empty());

    fake.push(super::tests::change(
        super::tests::listing_meta(&["a", "b"], 2, false),
        &[],
        &[],
    ));
    settle(cx);
    for key in ["a", "b"] {
        assert!(stored(&list, key, cx));
        let line = outcome_line(key, cx).expect("the row says it was not started");
        assert!(line.contains("not started"), "{line}");
    }
}

/// Why this matters: unmarking a session during the check takes back the Stop the user asked for. Going on with its
/// siblings would still suspend the host and freeze it, so the maintainer decided that its host is left alone
/// (R-KS7NC).
///
/// Specified: of two marked sessions on one host, one is unmarked during the check and an idle third is marked. No
/// question opens and nothing is sent. The session still marked from the start says that the selection changed, and the
/// newly marked one never joins the request.
#[gpui::test]
fn a_stop_target_unmarked_during_the_check_withholds_its_host(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[(session("a"), 0), (session("b"), 0), (idle("c"), 0)],
        &fleet()[..2],
        true,
        &PAIR,
    );
    begin(&list, Verb::StopAndSuspend, cx);
    let [read] = wave(&mut fake, Method::Get, [READ]);
    // Change the marks without a focus gesture. A physical click would independently suppress
    // the question under the moved-on rule, and hide that the changed selection alone sends nothing.
    cx.update(|_, cx| {
        list.update(cx, |list, cx| {
            for key in ["b", "c"] {
                list.row_clicked(key, super::marking::Gesture::Toggle, cx);
            }
        })
    });
    show_next_frame(cx);
    assert!(!stored(&list, "b", cx) && stored(&list, "c", cx));
    answer(
        &mut fake,
        read,
        &[session("a"), session("b"), idle("c")],
        cx,
    );
    assert!(!drawn(cx, "prompt-confirm"));
    assert!(commands(&mut fake).is_empty());
    assert!(stored(&list, "a", cx) && stored(&list, "c", cx));
    assert_selection_changed("a", cx);
    assert!(
        label_of(cx, "session-outcome-c").is_none(),
        "a session marked during the check was never part of the action"
    );
}

/// Why this matters: a real click to unmark also counts as moving on. The host it leaves alone makes a question
/// necessary, and none may open over what the user does next (R-V4P1S), so nothing may be sent to the other host either.
///
/// Specified: with two sessions on one host and one on another, a click unmarks one of the two during the check. No
/// question opens and no request goes out. The rest of its host says that the selection changed, and the other host's
/// row says that it was not started.
#[gpui::test]
fn unmarking_with_a_click_during_the_check_starts_nothing_elsewhere(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[
            (session("a"), 0),
            (session("b"), 0),
            (session("c").host(3), 0),
        ],
        &fleet(),
        true,
        &["session-row-a", "session-row-b", "session-row-c"],
    );
    begin(&list, Verb::StopAndSuspend, cx);
    let [first, second] = wave(&mut fake, Method::Get, [READ, "/api/sessions?host=3"]);
    click_with(cx, "session-row-b", ctrl());
    assert!(!stored(&list, "b", cx), "the premise: the click unmarked b");
    answer(&mut fake, first, &[session("a"), session("b")], cx);
    answer(&mut fake, second, &[session("c").host(3)], cx);
    assert!(!drawn(cx, "prompt-confirm"));
    assert!(commands(&mut fake).is_empty());
    assert_selection_changed("a", cx);
    let other = label_of(cx, "session-outcome-c").expect("the other host's row says why");
    assert!(other.contains("not started"), "{other}");
    assert!(stored(&list, "a", cx) && stored(&list, "c", cx));
}

/// Why this matters: this is the limit of leaving a host alone. A question that rewords itself shows its shorter list,
/// and confirming that list is a fresh agreement (R-G7ACS), so the host must not be withheld for what the user already
/// saw leave.
///
/// Specified: with a question open for two sessions on one host, one is deleted. The question stays and drops it, and
/// Confirm sends the request for the other alone.
#[gpui::test]
fn a_deleted_stop_target_only_narrows_an_open_question(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open(
        cx,
        &[(session("a"), 1), (session("b"), 0)],
        &fleet()[..2],
        false,
        &PAIR,
    );
    begin(&list, Verb::StopAndSuspend, cx);
    let [read] = wave(&mut fake, Method::Get, [READ]);
    answer(&mut fake, read, &[session("a").tabs(1), session("b")], cx);
    assert!(
        drawn(cx, "prompt-confirm"),
        "the premise: a question opened"
    );
    fake.push(super::tests::change(
        super::tests::listing_meta(&["a"], 1, false),
        &[],
        &["b"],
    ));
    settle(cx);
    assert!(drawn(cx, "prompt-confirm"), "the question stays");
    click(cx, "prompt-confirm");
    let [post] = wave(&mut fake, Method::Post, [STOP]);
    assert_eq!(
        post.body.unwrap()["sessions"],
        json!([
            {"id":"a","request":{"refuse_if_tabs_open":false,"refuse_if_working":false,"refuse_if_agent_running":false}}
        ])
    );
}
