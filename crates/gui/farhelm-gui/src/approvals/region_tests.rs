//! Tests of the approval region: where it places itself, which request opens, what it does as requests come and go,
//! and how the keyboard reaches, follows and leaves waiting requests, including over an open dialog.
//!
//! They matter because the region is the only way the user sees an agent's request: a card placed off the pane, a
//! request that never opens, a card that takes focus from a terminal (so Enter typed there answers it), or a card that
//! cannot be answered while a dialog is open would each leave an agent waiting nine minutes or answer something the
//! user did not mean to. Placement is a pure function, tested on numbers; the rest runs in a window over the helm
//! client's fake, with the region installed as the main view installs it and the shared harness's focus and overlay
//! checks after every step. Layout uses the test context's one-width text except where wrapping matters, when
//! the tests use the app's fonts. The running app's `app-approval-card` screenshot scene checks the region's look.
//!
//! Several tests drive the region as a user does, where the old app's layout spec did: with the keyboard, the wheel and
//! window resizes, with a dialog open, and in the real main window.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::approvals::{
    ApprovalAction, ApprovalLaunchKind, ApprovalSession, HostFieldChange, LaunchVerb,
    PendingApproval, QuickLaunchCard, StopFacts, StopGuard, StopStatus, TemplateKeyCard,
    TemplateShortcutCard,
};
use farhelm_proto::launcher::TemplateFields;
use farhelm_proto::ui_channel::{Collection, CollectionChanges, CollectionState, KeyedEntry};
use farhelm_proto::{
    CommandLaunch, DeleteGuard, LaunchHarness, LaunchPermission, LaunchSelection, SessionLaunch,
};
use gpui::{
    Bounds, Context, DriverNode, FocusHandle, Global, InteractiveElement as _, IntoElement,
    Modifiers, ParentElement as _, Pixels, Render, ScrollDelta, ScrollEvent, Styled as _,
    TestAppContext, VisualTestContext, Window, div, point, px, size,
};
use serde_json::json;

use super::answers::ARM_DELAY;
use super::card::BOX_MIN_HEIGHT;
use super::card_tests::{assert_fact_label, texts_within};
use super::model::{OWN_HOST_HELP, TunnelOffer};
use super::model_tests::custom_agents;
use super::region::{self, Place, place};
use crate::actions::{FOCUS_APPROVAL_CHORD, FOCUS_APPROVAL_SHORTCUT_NAME};
use crate::focus;
use crate::host_text::tests::paints_isolated;
use crate::layers::{self, Anchor};
use crate::notices::{self, Notice};
use crate::root;
use crate::session_list::environment_tests::{Provider, connected, environment_host, push_host};
use crate::test_support::{
    self, any_open, button, center, click, focused, focused_id, frame, keys, label, meta,
    one_command, press, release, settle, started,
};

// ---- Placement -------------------------------------------------------------------------------------------------------

/// A pane at (300, 0), 1000 by 800.
fn pane() -> Bounds<gpui::Pixels> {
    Bounds::new(point(px(300.), px(0.)), size(px(1000.), px(800.)))
}

/// The old layout script's placement: the card's width capped at 660 and centered in the pane, 12 pixels below the
/// terminal area's top (the pane's top with no session), at most three quarters of the pane and the room left below.
/// Specified: in a 1000-pixel pane the region is 660 wide at x 470; below a terminal area at 80 it starts at 92 with a
/// cap of 600 (three quarters of 800); with no session it starts at 12; in a 500-pixel pane it is 476 wide.
#[test]
fn the_region_is_centered_below_the_terminal_area_and_capped() {
    assert_eq!(
        place(pane(), Some(px(80.)), px(800.), px(200.)),
        Place {
            left: px(470.),
            width: px(660.),
            top: px(92.),
            cap: px(600.),
            scrolls: false
        }
    );
    assert_eq!(place(pane(), None, px(800.), px(200.)).top, px(12.));
    let narrow = Bounds::new(point(px(300.), px(0.)), size(px(500.), px(800.)));
    let placed = place(narrow, None, px(800.), px(200.));
    assert_eq!((placed.width, placed.left), (px(476.), px(312.)));
}

/// R-AVDHZ: the card's header and answer bar stay visible within the cap; if session chrome leaves less than they
/// need, the region uses the whole viewport and may cover that chrome; below that minimum the region scrolls as a
/// whole. Specified: below a terminal area at 700 in an 800-pixel pane the cap is 76; fixed parts of 200 then take the
/// whole 800-pixel window from its top, unscrolled; fixed parts of 900 scroll it.
#[test]
fn a_short_pane_gives_the_region_the_window_and_a_tiny_one_scrolls_it() {
    assert_eq!(
        place(pane(), Some(px(700.)), px(800.), px(50.)).cap,
        px(76.)
    );
    let tall = place(pane(), Some(px(700.)), px(800.), px(200.));
    assert_eq!(
        (tall.top, tall.cap, tall.scrolls),
        (px(0.), px(800.), false)
    );
    let tiny = place(pane(), Some(px(700.)), px(800.), px(900.));
    assert!(
        tiny.scrolls,
        "even the window is shorter than the fixed parts"
    );
}

// ---- The window --------------------------------------------------------------------------------------------------------

/// A waiting stop request `id` from host `host`.
/// Used by another module's tests (`templates::save_tests`), so it is `pub(crate)`.
pub(crate) fn stop(id: &str, host: &str) -> PendingApproval {
    PendingApproval {
        id: id.to_owned(),
        host_id: 1,
        host_name: host.to_owned(),
        session: ApprovalSession {
            agent_instance: None,
            id: "7f8c2b1e-6d0e-4c51-9a8e-1e2f3a4b5c6d:asker".to_owned(),
            title: None,
            host_name: None,
            launch_kind: None,
        },
        action: ApprovalAction::Stop {
            facts: None,
            target: ApprovalSession {
                agent_instance: None,
                id: "7f8c2b1e-6d0e-4c51-9a8e-1e2f3a4b5c6d:target".to_owned(),
                title: None,
                host_name: None,
                launch_kind: Some(ApprovalLaunchKind::Shell),
            },
        },
        own_host_session_action: false,
        expires_at_ms: 1,
    }
}

/// The approvals collection holding `approvals`, oldest first.
/// Used by another module's tests (`templates::save_tests`), so it is `pub(crate)`.
pub(crate) fn waiting(approvals: &[PendingApproval]) -> CollectionState {
    let ids: Vec<&str> = approvals
        .iter()
        .map(|approval| approval.id.as_str())
        .collect();
    CollectionState {
        collection: Collection::Approvals,
        meta: meta(&ids),
        entries: approvals
            .iter()
            .map(|approval| KeyedEntry {
                key: approval.id.clone(),
                value: serde_json::to_value(approval).expect("an approval encodes"),
            })
            .collect(),
    }
}

/// The pushed list becomes `approvals`, oldest first.
/// Used by another module's tests (`templates::save_tests`), so it is `pub(crate)`.
pub(crate) fn push(helm: &mut FakeHelm, approvals: &[PendingApproval], gone: &[&str]) {
    let ids: Vec<&str> = approvals
        .iter()
        .map(|approval| approval.id.as_str())
        .collect();
    helm.push(CollectionChanges {
        collection: Collection::Approvals,
        meta: meta(&ids),
        upsert: waiting(approvals).entries,
        remove: gone.iter().map(|id| (*id).to_owned()).collect(),
    });
}

/// How tall a band the [`Shell`] draws above its pane: a stand-in for whatever appears above the terminal while a card is
/// up (a tab strip, a notice line). None unless [`band`] sets one.
struct BandAbove(Pixels);

impl Global for BandAbove {}

/// How many keys the [`Shell`]'s stand-in terminal received, standing in for what would be typed into the agent.
#[derive(Default)]
struct TerminalKeys(usize);

impl Global for TerminalKeys {}

/// How many keys the stand-in terminal has received ([`TerminalKeys`]).
fn terminal_keys(cx: &mut VisualTestContext) -> usize {
    cx.update(|_, cx| cx.default_global::<TerminalKeys>().0)
}

/// Make the stand-in `terminal` the window's home, as the selected session's terminal is, and show that a letter typed
/// there counts: without both, "nothing reached the terminal" would hold for any behavior.
fn terminal_at_home(cx: &mut VisualTestContext, terminal: &FocusHandle) {
    cx.update(|window, cx| crate::focus::set_home(Some(terminal), window, cx));
    let before = terminal_keys(cx);
    keys(cx, "x");
    assert_eq!(
        terminal_keys(cx),
        before + 1,
        "premise: a key typed in the terminal counts"
    );
}

/// Give the band above the pane `height`, which moves the pane and the card in it, and settle.
fn band(cx: &mut VisualTestContext, height: Pixels) {
    cx.update(|window, cx| {
        cx.set_global(BandAbove(height));
        window.refresh();
    });
    settle(cx);
}

/// The main view's shape for the region: a pane the region centers in, below the band, holding a control standing in for
/// a focused terminal.
struct Shell {
    root: root::Attachment,
    terminal: FocusHandle,
}

/// Record the brief warning before keyboard recovery scrolls it away.
struct WatchSummary(Rc<Cell<bool>>);

impl Global for WatchSummary {}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The final frame only tells us where focus landed. Inspect the preceding frames
        // too, without asking for extra redraws that could mask a missing reveal.
        if let Some(watch) = cx.try_global::<WatchSummary>() {
            let nodes = window.driver_nodes();
            if let (Some(region), Some(strip)) = (
                bounds_of(nodes, "approval-region"),
                bounds_of(nodes, STOP_SUMMARY),
            ) && inside(region, strip)
            {
                visible_stop_summary(nodes, ONE_TAB);
                watch.0.set(true);
            }
        }
        let pane = Anchor::for_element("test-pane-anchor", window, cx);
        region::set_pane(pane.clone(), cx);
        let band = cx.try_global::<BandAbove>().map_or(px(0.), |band| band.0);
        let content = div()
            .size_full()
            .flex()
            .flex_col()
            .child(div().flex_none().h(band))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .relative()
                    .child(
                        div()
                            .on_key_down(|_, _, cx| cx.default_global::<TerminalKeys>().0 += 1)
                            .child(button("terminal", &self.terminal)),
                    )
                    .child(pane.track()),
            );
        root::wrap(content, &self.root, window, cx)
    }
}

/// The app over the fake helm with `approvals` waiting, a window with the region installed as the main view installs
/// it, focus on the stand-in terminal, and the answer bar's pause run out.
fn open<'a>(
    cx: &'a mut TestAppContext,
    approvals: &[PendingApproval],
) -> (FakeHelm, &'a mut VisualTestContext, FocusHandle) {
    open_with(cx, approvals, region::install)
}

/// [`open`], with the region installed by `install`.
fn open_with<'a>(
    cx: &'a mut TestAppContext,
    approvals: &[PendingApproval],
    install: fn(&mut Window, &mut gpui::App),
) -> (FakeHelm, &'a mut VisualTestContext, FocusHandle) {
    let (mut helm, _connection) = started(cx);
    // The client only applies later registration changes to a collection installed at connect.
    helm.connect(vec![
        waiting(approvals),
        custom_agents(&[]),
        crate::hosts::tests::hosts(&[crate::hosts::tests::host(1, "local", connected())]),
    ]);
    cx.run_until_parked();
    let terminal = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let held = terminal.clone();
    let (_, window) = test_support::open_view(cx, move |window, cx| {
        let root = root::attach(window, cx);
        install(window, cx);
        Shell {
            root,
            terminal: held,
        }
    });
    window.simulate_resize(size(px(1200.), px(900.)));
    window.update(|window, cx| {
        let mark = crate::focus::Mark::take(cx);
        crate::focus::focus_control(&terminal, &mark, window, cx);
    });
    settle(window);
    assert!(
        focused(window, &terminal),
        "premise: the stand-in terminal holds focus"
    );
    window.executor().advance_clock(ARM_DELAY);
    settle(window);
    (helm, window, terminal)
}

/// Whether the region draws anything.
fn drawn(cx: &mut VisualTestContext) -> bool {
    frame(cx)
        .iter()
        .any(|node| node.element_id.as_deref() == Some("approval-region"))
}

/// The id of the request whose card is expanded.
fn expanded(cx: &mut VisualTestContext) -> Option<String> {
    frame(cx).into_iter().find_map(|node| {
        node.element_id
            .as_deref()?
            .strip_prefix("approval-")?
            .strip_suffix("-card")
            .map(str::to_owned)
    })
}

// ---- What shows ------------------------------------------------------------------------------------------------------

/// An empty region covers nothing: with no request waiting and no notice, it draws nothing at all (the slot's
/// contract). Specified: nothing waiting, no region; one request, the region with its card.
#[gpui::test]
fn the_region_draws_only_while_a_request_waits(cx: &mut TestAppContext) {
    let (mut helm, cx, _terminal) = open(cx, &[]);
    assert!(!drawn(cx), "nothing waits: nothing drawn");
    push(&mut helm, &[stop("a", "box")], &[]);
    settle(cx);
    assert!(drawn(cx), "a request waits: the region shows it");
    assert_eq!(expanded(cx).as_deref(), Some("a"));
}

/// R-8H1WV: the oldest waiting request opens first; a selected header stays selected until that request is answered or
/// expires, then the oldest remaining one opens; the others are listed below as headers. Specified: with a and b
/// waiting, a opens and b identifies its action, target, requester and host. Choosing b opens it. A newer request c arriving
/// leaves b open; b ending opens a, the oldest.
#[gpui::test]
fn the_oldest_opens_and_a_chosen_header_stays_until_its_request_ends(cx: &mut TestAppContext) {
    let (mut helm, cx, _terminal) = open(cx, &[stop("a", "box"), stop("b", "other")]);
    assert_eq!(expanded(cx).as_deref(), Some("a"));
    assert_eq!(
        label(cx, "approval-b-waiting").as_deref(),
        Some(
            "Stop a session's shell and close its terminal tabs, Session ID: 7f8c2b1e-6d0e-4c51-9a8e-1e2f3a4b5c6d:target, From session ID: 7f8c2b1e-6d0e-4c51-9a8e-1e2f3a4b5c6d:asker, From host: other"
        )
    );
    click(cx, "approval-b-waiting");
    assert_eq!(
        expanded(cx).as_deref(),
        Some("b"),
        "the chosen header opens"
    );
    push(
        &mut helm,
        &[stop("a", "box"), stop("b", "other"), stop("c", "box")],
        &[],
    );
    settle(cx);
    assert_eq!(
        expanded(cx).as_deref(),
        Some("b"),
        "a new arrival leaves the choice"
    );
    push(&mut helm, &[stop("a", "box"), stop("c", "box")], &["b"]);
    settle(cx);
    assert_eq!(
        expanded(cx).as_deref(),
        Some("a"),
        "the chosen request ended: the oldest opens"
    );
}

// ---- Focus and answers -------------------------------------------------------------------------------------------------

/// R-GF2M4, R-Y35VV: a request arriving moves no focus, and Enter typed into a focused terminal keeps going to
/// it, never answering a card. Specified: with focus on the stand-in terminal, a request arrives; focus stays there,
/// and Enter sends nothing.
#[gpui::test]
fn an_arriving_request_takes_no_focus_and_enter_answers_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx, terminal) = open(cx, &[]);
    push(&mut helm, &[stop("a", "box")], &[]);
    settle(cx);
    assert!(drawn(cx), "premise: the card is up");
    assert!(focused(cx, &terminal), "focus stayed on the terminal");
    // Past the answer bar's pause, so Enter would answer if focus had gone to a card's button.
    cx.executor().advance_clock(ARM_DELAY);
    settle(cx);
    keys(cx, "enter");
    assert!(helm.commands().is_empty(), "Enter answered nothing");
}

/// R-6DGH0: the answer buttons pause for 700 ms when the waiting list changes. Specified: a
/// press on Deny right after the list changed sends nothing; once 700 ms have passed, it sends the Deny.
#[gpui::test]
fn the_answers_pause_after_the_list_changes(cx: &mut TestAppContext) {
    let (mut helm, cx, _terminal) = open(cx, &[stop("a", "box")]);
    push(&mut helm, &[stop("a", "box"), stop("b", "box")], &[]);
    settle(cx);
    click(cx, "approval-a-answer-deny");
    assert!(helm.commands().is_empty(), "paused: nothing sent");
    cx.executor().advance_clock(ARM_DELAY);
    settle(cx);
    click(cx, "approval-a-answer-deny");
    let (_, body) = one_command(&mut helm, Method::Post, "/api/approvals/a");
    assert_eq!(body, json!({ "answer": "deny" }));
}

/// A request for another session on the asking host. The request id and target stay fixed across pushes.
fn live_stop(status: Option<StopStatus>, open_tabs: Option<u32>, stale: bool) -> PendingApproval {
    let mut request = stop("a", "box");
    request.own_host_session_action = true;
    let ApprovalAction::Stop { target, facts } = &mut request.action else {
        unreachable!()
    };
    target.launch_kind = Some(ApprovalLaunchKind::Agent);
    *facts = Some(StopFacts {
        status,
        open_tabs,
        stale,
    });
    request
}

/// A new run can replace a direct agent showing Error without moving any button. The count and
/// freshness can change independently too. Each change must buy another full pause (R-4VRJV).
#[gpui::test]
fn stop_facts_pause_every_answer_without_moving_the_bar(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open(cx, &[live_stop(Some(StopStatus::Error), Some(1), false)]);
    let answers = [
        "approval-a-answer-allow",
        "approval-a-answer-always-allow-own-host",
        "approval-a-answer-always-allow",
        "approval-a-answer-deny",
    ];
    let first = frame(cx);
    assert_fact_label(&first, "Status: Error");
    let position = drawn_at(&first, answers[0]);
    assert!(
        answers
            .into_iter()
            .all(|answer| answers_presses(cx, answer))
    );
    for (tabs, stale) in [(1, false), (2, false), (2, true)] {
        let updated = live_stop(Some(StopStatus::Running), Some(tabs), stale);
        push(&mut helm, &[updated], &[]);
        settle(cx);
        let nodes = frame(cx);
        let qualifier = if stale { " — last known" } else { "" };
        assert_fact_label(&nodes, &format!("Status: Running{qualifier}"));
        assert_fact_label(&nodes, &format!("Open terminal tabs: {tabs}{qualifier}"));
        assert_eq!(
            drawn_at(&nodes, answers[0]),
            position,
            "premise: same geometry"
        );
        test_support::advance(cx, Duration::from_millis(699));
        for answer in answers {
            assert!(!answers_presses(cx, answer), "{answer} armed too soon");
        }
    }
    test_support::advance(cx, Duration::from_millis(1));
    let same = live_stop(Some(StopStatus::Running), Some(2), true);
    push(&mut helm, &[same], &[]);
    settle(cx);
    assert!(
        answers
            .into_iter()
            .all(|answer| answers_presses(cx, answer))
    );
    click(cx, answers[1]);
    let (_, body) = one_command(&mut helm, Method::Post, "/api/approvals/a");
    assert_eq!(body, json!({"answer":"always_allow_own_host"}));
}

/// A long Replace card with every grant available and no listing needed for the target.
fn replacement(target: &ApprovalSession) -> PendingApproval {
    let mut request = stop("a", "build-box");
    request.own_host_session_action = true;
    request.action = ApprovalAction::Replace {
        target: target.clone(),
        guard: DeleteGuard::NothingAlive,
        managed_checkout: Some(true),
        resumable: true,
        host_name: "build-box".into(),
        cwd: "/work".into(),
        title: Some("new".into()),
        launch: long_command(),
        prompt: None,
        agent_wrapper: false,
    };
    request
}

/// Typing can add a loss the user wasn't approving a moment ago, with no helm push or
/// change in geometry. Warn even without a row for the target and pause on either edge
/// of the warning. More typing with the same warning must leave the answers usable.
#[gpui::test]
fn replace_draft_warning_pauses_every_answer_without_moving_the_bar(cx: &mut TestAppContext) {
    let target = session("target");
    let (_helm, cx, _) = open(cx, &[replacement(&target)]);
    let answers = [
        "approval-a-answer-allow",
        "approval-a-answer-always-allow-own-host",
        "approval-a-answer-always-allow",
        "approval-a-answer-deny",
    ];
    let first = frame(cx);
    let position = drawn_at(&first, answers[0]);
    assert!(answers.iter().all(|answer| answers_presses(cx, answer)));
    let warning = format!("Unsent text: {}", crate::drafts::DRAFT_LOSS_WARNING);
    for (text, changed) in [
        ("private draft", true),
        ("private draft edited", false),
        ("", true),
    ] {
        cx.update(|_, cx| {
            let mut draft = crate::drafts::PromptDraft::default();
            draft.draft.text = text.into();
            crate::drafts::keep_prompt(&target.id, draft, cx);
            assert_eq!(
                crate::drafts::replacement_loss(&target.id, cx),
                !text.is_empty()
            );
        });
        settle(cx);
        let nodes = frame(cx);
        assert_eq!(drawn_at(&nodes, answers[0]), position);
        if text.is_empty() {
            assert!(
                !nodes
                    .iter()
                    .any(|node| node.label.as_deref() == Some(warning.as_str()))
            );
        } else {
            assert_fact_label(&nodes, &warning);
        }
        test_support::advance(cx, Duration::from_millis(699));
        for answer in answers {
            assert_eq!(answers_presses(cx, answer), !changed, "{answer}");
        }
        test_support::advance(cx, Duration::from_millis(1));
        assert!(answers.iter().all(|answer| answers_presses(cx, answer)));
    }
}

/// An outbox can get back the only copy before the draft observer runs. Allow
/// must notice even without a mounted editor, and only the next press can send.
#[gpui::test]
fn replace_rechecks_recovery_before_answering(cx: &mut TestAppContext) {
    let target = session("target");
    let (mut helm, cx, _) = open(cx, &[replacement(&target)]);
    let outbox = cx.update(|_, cx| crate::drafts::outbox(&target.id, cx));
    settle(cx);
    let allow = "approval-a-answer-allow";
    let warning = "approval-a-fact-unsent text";
    assert!(answers_presses(cx, allow));
    assert!(bounds_of(&frame(cx), warning).is_none());
    outbox.refuse_before_draw();
    assert!(cx.update(|_, cx| crate::drafts::replacement_loss(&target.id, cx)));
    assert!(answers_presses(cx, allow), "premise: no notification yet");
    click(cx, allow);
    assert!(helm.commands().is_empty());
    assert!(bounds_of(&frame(cx), warning).is_some());
    test_support::advance(cx, Duration::from_millis(699));
    assert!(!answers_presses(cx, allow));
    test_support::advance(cx, Duration::from_millis(1));
    click(cx, allow);
    let (_, body) = one_command(&mut helm, Method::Post, "/api/approvals/a");
    assert_eq!(body, json!({"answer":"allow"}));
}

/// The warning arrives above the grant notes. Bring it into view once in either
/// scrolling layout, without stealing focus or trapping the user at the top.
#[test]
fn a_scrolled_replace_card_reveals_new_loss_once() {
    for (height, scroller) in [(500., "approval-a-body"), (96., "approval-region")] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let target = session("target");
            let (_helm, cx, terminal) = open(cx, &[replacement(&target)]);
            cx.simulate_resize(size(px(1200.), px(height)));
            settle(cx);
            let viewport = drawn_at(&frame(cx), scroller);
            wheel(cx, viewport, px(4000.));
            let end = frame(cx);
            assert!(
                drawn_at(&end, "approval-a-fact-what deletion stops").bottom() < viewport.top()
            );
            assert!(focused(cx, &terminal));
            let edit = |cx: &mut VisualTestContext, text: &str| {
                cx.update(|_, cx| {
                    let mut draft = crate::drafts::PromptDraft::default();
                    draft.draft.text = text.into();
                    crate::drafts::keep_prompt(&target.id, draft, cx);
                });
                settle(cx);
            };
            edit(cx, "unsent");
            let warning = "approval-a-fact-unsent text";
            let shown = frame(cx);
            assert!(inside(
                drawn_at(&shown, scroller),
                drawn_at(&shown, warning)
            ));
            assert!(focused(cx, &terminal));
            wheel(cx, viewport, px(4000.));
            assert!(drawn_at(&frame(cx), warning).bottom() < viewport.top());
            edit(cx, "unsent again");
            test_support::advance(cx, ARM_DELAY);
            assert!(drawn_at(&frame(cx), warning).bottom() < viewport.top());
        });
    }
}

/// A rename can change what the user is about to approve without changing the request or moving
/// the answers. Even a press held across the pause must expire. Updating a different registration
/// leaves the displayed offer alone (R-4VRJV).
#[gpui::test]
fn a_custom_agent_rename_pauses_answers_without_moving_the_bar(cx: &mut TestAppContext) {
    let mut request = stop("a", "box");
    request.action = ApprovalAction::TemplateWrite {
        name: "review".into(),
        replaces_existing: false,
        fields: TemplateFields {
            agent: Some(LaunchHarness::Custom),
            custom_agent: Some(Some("acme-code".into())),
            ..TemplateFields::default()
        },
        host_name: None,
    };
    let (mut helm, cx, _) = open(cx, &[request]);
    let allow = "approval-a-answer-allow";
    let deny = "approval-a-answer-deny";
    let register = |helm: &mut FakeHelm, name: &str, other: &str| {
        let agents = custom_agents(&[("acme-code", name), ("other", other)]);
        helm.push(CollectionChanges {
            collection: agents.collection,
            meta: agents.meta,
            upsert: agents.entries,
            remove: vec![],
        });
    };
    assert_fact_label(&frame(cx), "Custom agent ID: acme-code");
    assert!(answers_presses(cx, allow));
    register(&mut helm, "Acme One", "Other");
    settle(cx);
    assert!(!answers_presses(cx, allow));
    test_support::advance(cx, ARM_DELAY);
    test_support::show_next_frame(cx);
    let before = frame(cx);
    assert_fact_label(&before, "Custom agent: Acme One");
    assert!(answers_presses(cx, allow) && answers_presses(cx, deny));
    let position = drawn_at(&before, allow);
    let left = gpui::MouseButton::Left;
    cx.simulate_mouse_down(position.center(), left, Modifiers::none());
    register(&mut helm, "Acme Two", "Other");
    settle(cx);
    let after = frame(cx);
    assert_fact_label(&after, "Custom agent: Acme Two");
    assert_eq!(drawn_at(&after, allow), position, "premise: same geometry");
    test_support::advance(cx, Duration::from_millis(699));
    assert!(!answers_presses(cx, allow) && !answers_presses(cx, deny));
    test_support::advance(cx, Duration::from_millis(1));
    test_support::show_next_frame(cx);
    assert!(answers_presses(cx, allow) && answers_presses(cx, deny));
    cx.simulate_mouse_up(position.center(), left, Modifiers::none());
    settle(cx);
    assert!(
        helm.commands().is_empty(),
        "a press on the old name survived"
    );
    register(&mut helm, "Acme Two", "Renamed");
    settle(cx);
    assert!(answers_presses(cx, allow) && answers_presses(cx, deny));
    click(cx, allow);
    let (_, body) = one_command(&mut helm, Method::Post, "/api/approvals/a");
    assert_eq!(body, json!({"answer": "allow"}));
}

/// Two sessions can ask for the same action on one host, and one session can have
/// several links pending. Check the painted fields as well as what a screen reader gets.
#[gpui::test]
fn waiting_headers_distinguish_requesters_targets_and_sites(cx: &mut TestAppContext) {
    let rename = |id: &str, asker: &str, target: &str| {
        let mut request = stop(id, "box\u{202e}");
        request.session = session(&format!("asker-{id}"));
        request.session.title = Some(format!("{asker} title"));
        let mut subject = session(&format!("target-{id}"));
        subject.title = Some(format!("{target} title"));
        request.action = ApprovalAction::Rename {
            target: subject,
            title: "new".into(),
        };
        request
    };
    let (mut helm, cx, _) = open(
        cx,
        &[
            stop("a", "box"),
            rename("b", "one", "first"),
            rename("c", "two\u{200b}", "אב\u{202e}"),
        ],
    );
    for (id, asker, target) in [
        ("b", "one title", "first title"),
        ("c", "two<U+200B> title", "אב<U+202E> title"),
    ] {
        let button = format!("approval-{id}-waiting");
        assert_eq!(
            label(cx, &button),
            Some(format!(
                "Rename a session, Session: “{target}”, From session: “{asker}”, From host: box<U+202E>"
            ))
        );
        let texts = texts_within(&frame(cx), &button);
        for field in [asker, target, "box<U+202E>"] {
            assert!(
                texts.iter().any(|text| paints_isolated(&text.text, field)),
                "{texts:?}"
            );
        }
    }
    let link = |id: &str, site: &str| {
        let mut request = stop(id, "box");
        request.session = session("one");
        request.action = ApprovalAction::OpenUrl {
            url: format!("https://{site}/page"),
            local_network: false,
            preapproved: false,
            tunnel_available: false,
        };
        request
    };
    push(
        &mut helm,
        &[
            stop("a", "box"),
            link("d", "one.example"),
            link("e", "two.example"),
        ],
        &["b", "c"],
    );
    settle(cx);
    for (id, site) in [("d", "one.example"), ("e", "two.example")] {
        let button = format!("approval-{id}-waiting");
        assert_eq!(
            label(cx, &button),
            Some(format!(
                "Open a link in your browser, Site: {site}, From session: “one title”, From host: box"
            ))
        );
        assert!(
            texts_within(&frame(cx), &button)
                .iter()
                .any(|text| paints_isolated(&text.text, site))
        );
    }
}

/// Compact IDs omit the entry and middle on screen only. Reusing the painted spelling
/// for the button name would leave assistive technology without the full references.
#[gpui::test]
fn untitled_waiting_sessions_draw_short_ids_and_speak_full_references(cx: &mut TestAppContext) {
    let mut request = stop("b", "box");
    request.session.id.push_str("1234567890ending");
    let ApprovalAction::Stop { target, .. } = &mut request.action else {
        unreachable!()
    };
    target.id.push_str("1234567890last");
    let expected = format!(
        "Stop a session's shell and close its terminal tabs, Session ID: {}, From session ID: {}, From host: box",
        target.id, request.session.id
    );
    let (_helm, cx, _) = open(cx, &[stop("a", "box"), request]);
    let button = "approval-b-waiting";
    assert_eq!(label(cx, button), Some(expected));
    let texts = texts_within(&frame(cx), button);
    for short in ["asker123…ding", "target12…last"] {
        assert!(
            texts.iter().any(|text| paints_isolated(&text.text, short)),
            "{texts:?}"
        );
    }
}

/// A wrapped header can scroll within the waiting list. Even at its narrowest, the
/// list must let the user read the suffix that distinguishes two instances of one recipe.
#[test]
fn waiting_headers_keep_the_end_of_each_environment_name_visible() {
    for (provider, friendly, suffix) in [
        (Provider::Sandbox, "dev sandbox", "a12f"),
        (Provider::Sandbox, "dev sandbox", "b34c"),
        (
            Provider::Container,
            "dev container on Build machine",
            "c56d",
        ),
    ] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let exact = format!("farhelm-sess-abcd-1234567890{suffix}");
            let mut request = stop("b", &exact);
            request.host_id = 2;
            let (mut helm, cx, _) = open(cx, &[stop("a", "box"), request]);
            push_host(&mut helm, &environment_host(provider, connected()), cx);
            let id = "approval-b-waiting";
            for width in [960., 320.] {
                cx.simulate_resize(size(px(width), px(900.)));
                settle(cx);
                let list = drawn_at(&frame(cx), "approval-waiting-list");
                assert_eq!(list.size.width, px(if width > 660. { 660. } else { 296. }));
                wheel(cx, list, px(5000.));
                let name = format!("From host: {friendly} ({exact})");
                assert!(label(cx, id).unwrap().ends_with(&name));
                let nodes = frame(cx);
                let text = texts_within(&nodes, id)
                    .into_iter()
                    .find(|text| paints_isolated(&text.text, &exact))
                    .expect("exact name in its own isolate");
                assert_eq!(crate::host_text::tests::painted_words(&text.text), name);
                assert!(inside(list, text.bounds), "{text:?} in {list:?}");
                assert!(inside(text.visible_bounds, text.bounds), "{text:?}");
                if width < 660. {
                    assert!(text.bounds.size.height > px(20.), "premise: the name wraps");
                }
            }
        });
    }
}

/// Tab alone can't reveal both ends of a header taller than the waiting list. From
/// that header End must reveal the host suffix and Home the heading, even when the
/// card itself can scroll off screen. Neither key should switch requests or move focus.
#[test]
fn home_and_end_scroll_a_tall_waiting_header_without_moving_the_card() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let exact = "farhelm-sess-abcd-1234567890c56d";
        let mut request = stop("b", exact);
        request.host_id = 2;
        request.session.title = Some("Review the changes to the build pipeline".into());
        let ApprovalAction::Stop { target, .. } = &mut request.action else {
            unreachable!()
        };
        target.title = Some("Check the build on each supported platform".into());
        let (mut helm, cx, _) = open(cx, &[stop("a", "box"), request]);
        push_host(
            &mut helm,
            &environment_host(Provider::Container, connected()),
            cx,
        );
        cx.simulate_resize(size(px(320.), px(240.)));
        settle(cx);
        let id = "approval-b-waiting";
        tab_to(cx, id);
        let before = frame(cx);
        let list = drawn_at(&before, "approval-waiting-list");
        let region = drawn_at(&before, "approval-region");
        assert!(inside(region, list));
        assert!(
            drawn_at(&before, "approval-a-card").top() < region.top(),
            "premise: Home on the outer region would move the card"
        );
        assert!(drawn_at(&before, id).size.height > list.size.height);
        let host = |nodes: &[DriverNode]| {
            texts_within(nodes, id)
                .into_iter()
                .find(|text| paints_isolated(&text.text, exact))
                .expect("the exact name is part of the wrapped host sentence")
        };
        assert!(
            host(&before).bounds.bottom() > list.bottom(),
            "premise: Tab left the suffix below the fold"
        );

        keys(cx, "end");
        let end = frame(cx);
        assert_eq!(focused_id(cx).as_deref(), Some(id));
        assert_eq!(drawn_at(&end, "approval-waiting-list"), list);
        let name = host(&end);
        assert!(inside(list, name.bounds));
        assert!(inside(name.visible_bounds, name.bounds), "{name:?}");
        assert!(drawn_at(&end, id).top() < list.top());

        keys(cx, "home");
        let home = frame(cx);
        assert_eq!(focused_id(cx).as_deref(), Some(id));
        assert_eq!(drawn_at(&home, "approval-waiting-list"), list);
        let heading = texts_within(&home, id)
            .into_iter()
            .find(|text| text.text.starts_with("Stop a session"))
            .expect("the action is back in view");
        assert!(inside(list, heading.bounds));
        assert!(
            inside(heading.visible_bounds, heading.bounds),
            "{heading:?}"
        );
        assert_eq!(expanded(cx).as_deref(), Some("a"));
        assert!(helm.commands().is_empty());
    });
}

/// Loading the host registry and later renaming a container's machine both change the
/// consent text. Even a press held through a same-size rename must expire, whereas a
/// repeat reading of that name must leave the rearmed buttons usable.
#[gpui::test]
fn a_requesting_host_rename_pauses_answers_without_moving_the_bar(cx: &mut TestAppContext) {
    let mut request = stop("a", "original");
    request.host_id = 2;
    let (mut helm, cx, _) = open(cx, &[request]);
    assert!(answers_presses(cx, STOP_ALLOW));
    let mut host = environment_host(Provider::Container, connected());
    push_host(&mut helm, &host, cx);
    assert!(!answers_presses(cx, STOP_ALLOW));
    test_support::advance(cx, ARM_DELAY);
    test_support::show_next_frame(cx);
    let from = "approval-a-from-host";
    assert_eq!(
        label(cx, from).as_deref(),
        Some("From host: dev container on Build machine (original)")
    );
    assert!(answers_presses(cx, STOP_ALLOW));
    let position = drawn_at(&frame(cx), STOP_ALLOW);
    let left = gpui::MouseButton::Left;
    cx.simulate_mouse_down(position.center(), left, Modifiers::none());
    host.environment.as_mut().unwrap().place_name = Some("Other machine".into());
    push_host(&mut helm, &host, cx);
    assert_eq!(
        label(cx, from).as_deref(),
        Some("From host: dev container on Other machine (original)")
    );
    assert_eq!(drawn_at(&frame(cx), STOP_ALLOW), position);
    test_support::advance(cx, Duration::from_millis(699));
    assert!(!answers_presses(cx, STOP_ALLOW));
    test_support::advance(cx, Duration::from_millis(1));
    test_support::show_next_frame(cx);
    assert!(answers_presses(cx, STOP_ALLOW));
    cx.simulate_mouse_up(position.center(), left, Modifiers::none());
    settle(cx);
    assert!(helm.commands().is_empty(), "the previous press survived");
    // Force another registry update. The exact name stays the one the request carried.
    host.name = "different alias".into();
    push_host(&mut helm, &host, cx);
    assert_eq!(
        label(cx, from).as_deref(),
        Some("From host: dev container on Other machine (original)")
    );
    assert!(answers_presses(cx, STOP_ALLOW));
}

const STOP_SUMMARY: &str = "approval-a-stop-tab-summary";
const STOP_ALLOW: &str = "approval-a-answer-allow";
const ZERO_TABS: &str = "0 open terminal tabs — Stop will refuse if any tab is open.";
const ONE_TAB: &str = "1 open terminal tab — Stop will close all open tabs.";
const STALE_TABS: &str = "2 open terminal tabs (last known) — Stop will close all open tabs.";

/// A summary can have the right accessible name even when the user cannot see the line
/// that says what Stop costs. Check the words and the clipping of the painted text too.
fn visible_stop_summary(nodes: &[DriverNode], expected: &str) -> Bounds<Pixels> {
    let region = drawn_at(nodes, "approval-region");
    let strip = drawn_at(nodes, STOP_SUMMARY);
    assert!(inside(region, strip), "summary {strip:?} in {region:?}");
    let texts = texts_within(nodes, STOP_SUMMARY);
    for line in &texts {
        assert!(
            inside(strip, line.bounds) && inside(line.visible_bounds, line.bounds),
            "{line:?} in {strip:?}"
        );
    }
    let words = texts
        .iter()
        .flat_map(|line| line.text.split_whitespace())
        .collect::<Vec<_>>();
    assert_eq!(words.join(" "), expected);
    strip
}

/// Once the user scrolls down to read a grant, the body can no longer explain why Allow
/// lost its zero-tab guard. Show the changed cost above Allow throughout the pause, then
/// send exactly the answer the user saw (R-ZGZWJ, R-1K60C, R-4VRJV).
#[test]
fn a_scrolled_stop_card_shows_an_opened_tab_before_allow_rearms() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (mut helm, cx, _) = open(cx, &[live_stop(Some(StopStatus::Running), Some(0), false)]);
        cx.simulate_resize(size(px(650.), px(500.)));
        settle(cx);
        tab_to(cx, "approval-a-from-copy");
        test_support::advance(cx, ARM_DELAY);
        assert!(answers_presses(cx, STOP_ALLOW));
        let before = frame(cx);
        let pinned = visible_stop_summary(&before, ZERO_TABS);
        let allow = drawn_at(&before, STOP_ALLOW);
        assert!(pinned.bottom() <= allow.top());
        assert!(
            drawn_at(&before, "approval-a-grant").bottom()
                > drawn_at(&before, "approval-a-body").bottom()
        );
        keys(cx, "end");
        let end = frame(cx);
        let body = drawn_at(&end, "approval-a-body");
        for fact in ["open terminal tabs", "tab check"] {
            let row = drawn_at(&end, &format!("approval-a-fact-{fact}"));
            assert!(
                row.bottom() <= body.top(),
                "premise: {fact} at {row:?} above {body:?}"
            );
        }
        assert!(drawn_at(&end, "approval-a-grant").bottom() <= body.bottom() + px(1.));
        assert_eq!(visible_stop_summary(&end, ZERO_TABS), pinned);
        push(
            &mut helm,
            &[live_stop(Some(StopStatus::Running), Some(1), false)],
            &[],
        );
        settle(cx);
        let updated = frame(cx);
        assert_eq!(visible_stop_summary(&updated, ONE_TAB), pinned);
        assert_eq!(drawn_at(&updated, STOP_ALLOW), allow);
        assert!(inside(drawn_at(&updated, "approval-region"), allow));
        test_support::advance(cx, Duration::from_millis(699));
        assert!(!answers_presses(cx, STOP_ALLOW));
        click(cx, STOP_ALLOW);
        assert!(helm.commands().is_empty());
        test_support::advance(cx, Duration::from_millis(1));
        assert!(answers_presses(cx, STOP_ALLOW));
        // click presents the newly armed button before the press.
        click(cx, STOP_ALLOW);
        let (_, body) = one_command(&mut helm, Method::Post, "/api/approvals/a");
        assert_eq!(body, json!({"answer": "allow"}));
    });
}

/// A tiny viewport can show Allow with the warning entirely above it. Each count or
/// freshness change should bring the warning back once, leaving keyboard focus alone.
/// Neither a resize nor a new program status warrants undoing the user's scroll (R-AVDHZ).
#[test]
fn a_tiny_stop_card_reveals_each_new_tab_reading_once() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        // With just the broader grant all three buttons fit on the bottom row.
        let request = |status, count, stale| {
            let mut request = live_stop(Some(status), count, stale);
            request.own_host_session_action = false;
            request
        };
        let (mut helm, cx, terminal) = open(cx, &[request(StopStatus::Running, Some(0), false)]);
        cx.simulate_resize(size(px(1200.), px(48.)));
        settle(cx);
        let start = frame(cx);
        let region = drawn_at(&start, "approval-region");
        assert!(
            drawn_at(&start, STOP_SUMMARY).top() > region.bottom(),
            "resize alone scrolled to the summary"
        );
        for (count, stale, expected) in [
            (Some(1), false, ONE_TAB),
            (
                Some(1),
                true,
                "1 open terminal tab (last known) — Stop will close all open tabs.",
            ),
            (
                None,
                true,
                "Open terminal tabs unavailable — Stop will close all open tabs.",
            ),
        ] {
            wheel(cx, region, px(2000.));
            let end = frame(cx);
            assert!(inside(region, drawn_at(&end, STOP_ALLOW)));
            assert!(drawn_at(&end, STOP_SUMMARY).top() < region.top());
            assert!(focused(cx, &terminal));
            push(
                &mut helm,
                &[request(StopStatus::Running, count, stale)],
                &[],
            );
            settle(cx);
            visible_stop_summary(&frame(cx), expected);
            assert!(focused(cx, &terminal));
        }
        wheel(cx, region, px(-2000.));
        let heading = drawn_at(&frame(cx), "approval-a-heading");
        assert_eq!(heading, drawn_at(&start, "approval-a-heading"));
        push(&mut helm, &[request(StopStatus::Idle, None, true)], &[]);
        settle(cx);
        let changed = frame(cx);
        assert_fact_label(&changed, "Status: Idle — last known");
        assert_eq!(drawn_at(&changed, "approval-a-heading"), heading);
        assert!(focused(cx, &terminal));
    });
}

/// Selecting a different request keeps the region's scroll position. On returning by mouse,
/// the user still needs to see that the zero-tab safeguard disappeared while the card was closed.
#[test]
fn returning_to_a_stop_card_reveals_a_tab_opened_while_away() {
    for (count, keyboard) in [(1, false), (0, false), (1, true)] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let request = |count| live_stop(Some(StopStatus::Running), Some(count), false);
            // Keep both cards the same height so a layout change cannot expose the summary by accident.
            let mut other = request(0);
            other.id = "b".into();
            let (mut helm, cx, terminal) = open(cx, &[request(0), other.clone()]);
            visible_stop_summary(&frame(cx), ZERO_TABS);
            cx.simulate_resize(size(px(1200.), px(96.)));
            settle(cx);
            let region = drawn_at(&frame(cx), "approval-region");
            wheel(cx, region, px(2000.));
            click(cx, "approval-b-waiting");
            assert_eq!(expanded(cx).as_deref(), Some("b"));
            push(&mut helm, &[request(count), other], &[]);
            settle(cx);
            assert_eq!(expanded(cx).as_deref(), Some("b"));
            wheel(cx, region, px(2000.));
            let seen = Rc::new(Cell::new(false));
            if keyboard {
                cx.update(|_, cx| cx.set_global(WatchSummary(seen.clone())));
                tab_to(cx, "approval-a-waiting");
                keys(cx, "enter");
            } else {
                click(cx, "approval-a-waiting");
            }
            settle(cx);
            assert_eq!(
                expanded(cx).as_deref(),
                Some("a"),
                "count {count}, keyboard {keyboard}"
            );
            if keyboard {
                assert!(seen.get(), "the changed warning was never in view");
                // A focused header still lands on the harmless Copy ID control, even though
                // the changed summary needs its own reveal in another part of the card.
                assert_eq!(focused_id(cx).as_deref(), Some("approval-a-from-copy"));
                assert!(inside(region, drawn_at(&frame(cx), "approval-a-from-copy")));
            } else {
                assert!(focused(cx, &terminal));
                if count == 0 {
                    // Unchanged terms leave the reader at the waiting list.
                    assert!(drawn_at(&frame(cx), STOP_SUMMARY).top() < region.top());
                } else {
                    visible_stop_summary(&frame(cx), ONE_TAB);
                }
            }
        });
    }
}

/// Withdrawal can reopen a Stop with different consequences. In a short window the warning
/// and the keyboard landing are too far apart to see both in the same frame.
#[test]
fn withdrawing_the_focused_request_shows_the_changed_stop_before_copy_id() {
    for remeasure in [false, true] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let request = |count| live_stop(Some(StopStatus::Running), Some(count), false);
            let (mut helm, cx, _) = open(cx, &[request(0)]);
            visible_stop_summary(&frame(cx), ZERO_TABS);
            // Just below Stop's fixed height, the shorter link's measurements still let the
            // replacement pin until its first draw. At 48 px both cards scroll from the start.
            let (height, other) = if remeasure {
                (
                    fixed_and_body(cx, "a").0.ceil() - px(2.),
                    short_request("b"),
                )
            } else {
                let mut other = request(0);
                other.id = "b".into();
                (px(48.), other)
            };
            push(&mut helm, &[request(0), other.clone()], &[]);
            settle(cx);
            click(cx, "approval-b-waiting");
            assert_eq!(expanded(cx).as_deref(), Some("b"));
            push(&mut helm, &[request(1), other], &[]);
            settle(cx);
            keys(cx, FOCUS_APPROVAL_CHORD);
            test_support::advance(cx, ARM_DELAY);
            tab_to(cx, "approval-b-answer-deny");
            cx.simulate_resize(size(px(1200.), height));
            settle(cx);
            let region = drawn_at(&frame(cx), "approval-region");
            tab_to(cx, "approval-b-from-copy");
            tab_to(cx, "approval-b-answer-deny");
            assert_eq!(focused_id(cx).as_deref(), Some("approval-b-answer-deny"));
            let seen = Rc::new(Cell::new(false));
            cx.update(|_, cx| cx.set_global(WatchSummary(seen.clone())));
            push(&mut helm, &[request(1)], &["b"]);
            settle(cx);
            let after = frame(cx);
            assert!(seen.get(), "the changed warning was never in view");
            assert_eq!(focused_id(cx).as_deref(), Some("approval-a-from-copy"));
            assert!(inside(region, drawn_at(&after, "approval-a-from-copy")));
        });
    }
}

/// The first draw after an update uses the old pinned height. If the summary grew,
/// the whole region can start scrolling one frame later. Losing the reveal on that
/// first draw would put the new warning below the window (R-83KZX).
#[test]
fn a_wrapped_stop_summary_reveals_when_the_region_starts_scrolling() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let zero = || live_stop(Some(StopStatus::Running), Some(0), false);
        let stale = || live_stop(Some(StopStatus::Running), Some(2), true);
        let (mut helm, cx, terminal) = open(cx, &[zero()]);
        // Find a line break in the bundled font. Keep the width fixed from here on
        // so only the tab reading can change how much pinned space the card needs.
        let (width, fixed, short) = (280..=420)
            .rev()
            .step_by(10)
            .find_map(|width| {
                let width = px(width as f32);
                cx.simulate_resize(size(width, px(2000.)));
                settle(cx);
                let short = visible_stop_summary(&frame(cx), ZERO_TABS).size.height;
                let (fixed, _) = fixed_and_body(cx, "a");
                push(&mut helm, &[stale()], &[]);
                settle(cx);
                let tall = visible_stop_summary(&frame(cx), STALE_TABS).size.height;
                push(&mut helm, &[zero()], &[]);
                settle(cx);
                (tall > short + px(4.)).then_some((width, fixed, short))
            })
            .expect("premise: adding last known wraps the summary");
        let height = fixed.ceil() + px(2.);
        cx.simulate_resize(size(width, height));
        settle(cx);
        let before = frame(cx);
        visible_stop_summary(&before, ZERO_TABS);
        assert!(inside(
            drawn_at(&before, "approval-region"),
            drawn_at(&before, "approval-a-answer-deny")
        ));
        assert!(overflow_below(&before, "approval-a-body") > px(1.));
        assert!(focused(cx, &terminal));
        push(&mut helm, &[stale()], &[]);
        settle(cx);
        let after = frame(cx);
        assert!(visible_stop_summary(&after, STALE_TABS).size.height > short);
        assert!(drawn_at(&after, "approval-a-heading").bottom() < px(0.));
        assert!(focused(cx, &terminal));
        wheel(cx, drawn_at(&after, "approval-region"), px(-2000.));
        assert!(drawn_at(&frame(cx), STOP_SUMMARY).top() > height);
    });
}

/// Wrapping must leave all answers reachable when the fixed parts fit. The taller
/// warning can move a button under the pointer, so Allow still has to pause and rearm.
#[test]
fn a_narrow_stop_card_wraps_the_summary_and_rearms_allow() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (mut helm, cx, _) = open(cx, &[live_stop(Some(StopStatus::Running), Some(0), false)]);
        let single = visible_stop_summary(&frame(cx), ZERO_TABS).size.height;
        cx.simulate_resize(size(px(320.), px(800.)));
        settle(cx);
        test_support::advance(cx, ARM_DELAY);
        visible_stop_summary(&frame(cx), ZERO_TABS);
        assert!(answers_presses(cx, STOP_ALLOW));
        push(
            &mut helm,
            &[live_stop(Some(StopStatus::Running), Some(2), true)],
            &[],
        );
        settle(cx);
        let nodes = frame(cx);
        let strip = visible_stop_summary(&nodes, STALE_TABS);
        assert!(strip.size.height > single);
        let region = drawn_at(&nodes, "approval-region");
        for part in ["allow", "always-allow-own-host", "always-allow", "deny"] {
            let button = drawn_at(&nodes, &format!("approval-a-answer-{part}"));
            assert!(strip.bottom() <= button.top() && inside(region, button));
        }
        assert!(!answers_presses(cx, STOP_ALLOW));
        test_support::advance(cx, ARM_DELAY);
        assert!(answers_presses(cx, STOP_ALLOW));
    });
}

/// Clearing a Blocked mark can take Waiting back to unclassified with no change to the tab count.
/// A key or screen reader press on the newly enabled button must wait for presentation, even when
/// the updated facts were already shown during the pause.
#[gpui::test]
fn stop_requires_the_rearmed_card_to_be_shown(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open(cx, &[live_stop(Some(StopStatus::Waiting), Some(0), false)]);
    cx.simulate_accessibility_activation();
    let allow = "approval-a-answer-allow";
    tab_to(cx, allow);
    assert_fact_label(&frame(cx), "Status: Waiting");
    push(&mut helm, &[live_stop(None, Some(0), false)], &[]);
    test_support::show_next_frame(cx);
    assert_fact_label(&frame(cx), "Status: Unavailable");
    assert!(!answers_presses(cx, allow));
    test_support::advance(cx, ARM_DELAY);
    assert!(answers_presses(cx, allow));
    assert_eq!(focused_id(cx).as_deref(), Some(allow));
    press(cx, "enter", false);
    release(cx, "enter");
    cx.simulate_accessibility_press("Allow");
    settle(cx);
    assert!(
        helm.commands().is_empty(),
        "the active offer was never shown"
    );
    test_support::show_next_frame(cx);
    cx.simulate_accessibility_press("Allow");
    settle(cx);
    let (_, body) = one_command(&mut helm, Method::Post, "/api/approvals/a");
    assert_eq!(
        body,
        json!({"answer": "allow", "stop_guard": StopGuard::NoOpenTabs})
    );
}

/// A pushed entry can reach the store before the region observes it. A press delivered to the old
/// listeners in that update must still send the zero shown in this window (R-XRNS6).
#[gpui::test]
fn an_unseen_tab_cannot_remove_the_shown_zero_guard(cx: &mut TestAppContext) {
    use farhelm_helm_client::collections::decode_changes;
    let (mut helm, cx, _) = open(cx, &[live_stop(Some(StopStatus::Idle), Some(0), true)]);
    test_support::show_next_frame(cx);
    assert_fact_label(&frame(cx), "Open terminal tabs: 0 — last known");
    let at = center(cx, "approval-a-answer-always-allow");
    let state = waiting(&[live_stop(Some(StopStatus::Idle), Some(1), false)]);
    let changes = decode_changes(CollectionChanges {
        collection: Collection::Approvals,
        meta: state.meta,
        upsert: state.entries,
        remove: vec![],
    })
    .unwrap();
    cx.update(|window, cx| {
        let store = crate::session::current_store(cx).unwrap();
        store.update(cx, |store, cx| store.apply(&changes, cx));
        assert_eq!(
            store.read(cx).collections().get::<PendingApproval>("a"),
            Some(&live_stop(Some(StopStatus::Idle), Some(1), false))
        );
        test_support::click_before_redraw(at, window, cx);
    });
    settle(cx);
    let (_, body) = one_command(&mut helm, Method::Post, "/api/approvals/a");
    assert_eq!(
        body,
        json!({"answer":"always_allow","stop_guard":StopGuard::NoOpenTabs})
    );
}

/// Why: R-6DGH0. Slower accessibility double-click settings can outlast the 700 ms answer pause, so the second click
/// of a double-click could still answer a card that appeared under the pointer.
///
/// Spec: once the 700 ms pause has elapsed and the card is armed, a press with `click_count: 2` on Allow or Deny sends
/// nothing, leaves focus where it was (even when clicks focus controls), and keeps the card waiting; a separate fresh
/// click on Deny then sends the answer once.
#[gpui::test]
fn a_double_click_never_answers_an_approval_card(cx: &mut TestAppContext) {
    let (mut helm, cx, _terminal) = open(cx, &[stop("a", "box")]);
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
    let before_focus = focused_id(cx);
    for id in ["approval-a-answer-allow", "approval-a-answer-deny"] {
        let at = center(cx, id);
        test_support::click_again(cx, at);
        assert!(
            helm.commands().is_empty(),
            "{id}: second click of a double-click must send nothing"
        );
        assert_eq!(
            focused_id(cx),
            before_focus,
            "{id}: ignored double-click must leave focus alone"
        );
    }
    click(cx, "approval-a-answer-deny");
    let (_, body) = one_command(&mut helm, Method::Post, "/api/approvals/a");
    assert_eq!(body, json!({ "answer": "deny" }));
}

/// R-WSGMQ: cards remain answerable over open dialogs. Specified: with a dialog open, Deny on the card sends the answer
/// and the dialog stays open.
#[gpui::test]
fn a_card_is_answerable_over_an_open_dialog(cx: &mut TestAppContext) {
    let (mut helm, cx, _terminal) = open(cx, &[stop("a", "box")]);
    let inside = cx.update(|_, cx| cx.focus_handle().tab_stop(true));
    test_support::open_dialog(cx, vec![("dialog-control", inside.clone())], &inside);
    assert!(any_open(cx), "premise: a dialog is open");
    click(cx, "approval-a-answer-deny");
    let (_, body) = one_command(&mut helm, Method::Post, "/api/approvals/a");
    assert_eq!(body, json!({ "answer": "deny" }));
    assert!(any_open(cx), "the dialog stays open");
}

// ---- The late notice ---------------------------------------------------------------------------------------------------

/// R-ZGZWJ: an answer that arrives after its request stopped waiting says so, in the region, above the card, until
/// dismissed. Specified: with a request waiting, the posted late-answer notice is drawn with its words above that
/// request's card; with nothing waiting it still draws the region; Dismiss withdraws it and the region draws nothing
/// again.
#[gpui::test]
fn the_late_notice_shows_in_the_region_until_dismissed(cx: &mut TestAppContext) {
    let (mut helm, cx, _terminal) = open(cx, &[stop("a", "box")]);
    cx.update(|_, cx| notices::post(Notice::LateAnswer { always: false }, cx));
    settle(cx);
    assert_eq!(
        label(cx, "approval-late"),
        Some(Notice::LateAnswer { always: false }.text().to_string())
    );
    let top = |cx: &mut VisualTestContext, id: &str| {
        frame(cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .map(|node| node.bounds.origin.y)
            .unwrap_or_else(|| panic!("{id} is drawn"))
    };
    assert!(
        top(cx, "approval-late") < top(cx, "approval-a-card"),
        "the notice sits above the card"
    );
    push(&mut helm, &[], &["a"]);
    settle(cx);
    assert!(drawn(cx), "the notice alone still draws the region");
    click(cx, "approval-late-dismiss");
    assert!(!drawn(cx), "dismissed: nothing left to draw");
}

/// R-AVDHZ: if session chrome leaves less than the card's header and answer bar need, the region uses the whole
/// viewport. What those need is measured as they are drawn, so the first frame of a new card cannot know it: the region
/// must draw again by itself once it does, not wait for something else to redraw the window. Specified: in a window
/// 150 pixels high (a cap of 112, less than a card's header, From line and answer bar), a request arriving puts the region at the window's top (the fallback) once the window settles,
/// with no time passing.
#[gpui::test]
fn a_short_window_gives_the_region_the_whole_window_without_waiting(cx: &mut TestAppContext) {
    let (mut helm, cx, _terminal) = open(cx, &[]);
    cx.simulate_resize(size(px(1200.), px(150.)));
    settle(cx);
    push(&mut helm, &[stop("a", "box")], &[]);
    settle(cx);
    let region = frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some("approval-region"))
        .expect("the region is drawn");
    assert_eq!(
        region.bounds.origin.y,
        px(0.),
        "the region took the whole window"
    );
}

// ---- Every kind at the old pane widths --------------------------------------------------------------------------------

/// A session reference for the layout fixtures.
fn session(name: &str) -> ApprovalSession {
    ApprovalSession {
        agent_instance: None,
        id: format!("7f8c2b1e-6d0e-4c51-9a8e-1e2f3a4b5c6d:{name}"),
        title: Some(format!("{name} title")),
        host_name: Some("build-box".to_owned()),
        launch_kind: None,
    }
}

/// A command launch whose command line is long enough to need its box's whole width and more.
fn long_command() -> SessionLaunch {
    SessionLaunch::Command(CommandLaunch {
        custom_agent: None,
        command: format!("run-agent --flag {} --then resume", "segment/".repeat(30)),
        yolo: false,
        agent: None,
        resume: Some("run-agent --resume last".to_owned()),
    })
}

/// An agent launch whose agent-supplied wrapper words, command and resume command each run past their box's cap at
/// the usual card width, so a wrapper launch with a long prompt has four long boxes competing for space: the old
/// two-step resize's boxes, built from the old `layoutRequests()`'s wrapper launch. A named start puts the selector
/// in this terminal agent's command as well as in the card's own conversation field.
fn wrapped_agent_launch(conversation: Option<&str>) -> SessionLaunch {
    let wrapper = vec![
        "env".to_owned(),
        format!("WRAPPER={}", "wrapper".repeat(90)),
    ];
    let command = format!("agent {}", "--review-long-command-argument ".repeat(60));
    let words = |tail: &[&str]| -> Vec<String> {
        wrapper
            .iter()
            .cloned()
            .chain(tail.iter().map(|word| (*word).to_owned()))
            .collect()
    };
    SessionLaunch::Agent {
        custom_reporting: None,
        selection: LaunchSelection {
            custom_agent: None,
            harness: LaunchHarness::Claude,
            model: None,
            effort: None,
            permissions: Some(LaunchPermission::Guarded),
            permission_flags: None,
            wrapper_prefix: Some(wrapper.clone()),
            container: None,
            guarded_reviewer: None,
            workspace_trust: None,
        },
        start: match conversation {
            None => words(&["claude", "{farhelm_args}", command.as_str()]),
            Some(id) => words(&["claude", "{farhelm_args}", "--resume", id, command.as_str()]),
        },
        resume: Some(words(&[
            "claude",
            "{farhelm_args}",
            "--resume",
            "{conversation}",
            command.as_str(),
        ])),
    }
}

/// One request of every kind the helm sends, each with the longest values its card shows (a deep folder, a long
/// command, long wrapper words, a long conversation ID, a prompt of many lines, a long URL). None of these should
/// push a card's header or answers out of the region. The ids name the kinds.
pub(super) fn every_kind() -> Vec<PendingApproval> {
    let folder = format!("/srv/{}", "nested-folder/".repeat(12));
    let conversation = format!("{}(<U+0020>)", "review-".repeat(15));
    let prompt = (1..=40)
        .map(|line| format!("Line {line} of the prompt.\n"))
        .collect::<String>();
    let fields = TemplateFields {
        kind: Some(farhelm_proto::launcher::LauncherKind::Agent),
        agent: Some(LaunchHarness::Codex),
        ..TemplateFields::default()
    };
    let actions = [
        ApprovalAction::Launch {
            verb: LaunchVerb::Spawn,
            host_name: "build-box".into(),
            cwd: folder.clone(),
            repo: Some("example/repository".into()),
            title: Some("child".into()),
            launch: long_command(),
            source: None,
        },
        ApprovalAction::LaunchWithPrompt {
            verb: LaunchVerb::Create,
            host_name: "build-box".into(),
            cwd: folder.clone(),
            repo: None,
            title: None,
            launch: long_command(),
            source: None,
            prompt: prompt.clone(),
        },
        ApprovalAction::LaunchWithAgentWrapper {
            verb: LaunchVerb::Clone,
            host_name: "build-box".into(),
            cwd: folder.clone(),
            repo: None,
            title: None,
            launch: wrapped_agent_launch(None),
            source: Some(session("source")),
            prompt: Some(prompt.clone()),
        },
        ApprovalAction::LaunchWithGoal {
            verb: LaunchVerb::Create,
            host_name: "build-box".into(),
            cwd: folder.clone(),
            repo: None,
            title: None,
            launch: wrapped_agent_launch(None),
            source: None,
            conversation: conversation.clone(),
            agent_wrapper: true,
            prompt: Some(prompt.clone()),
            goal: farhelm_proto::ResumeGoal::Active([1; 32]),
        },
        ApprovalAction::RestartWithGoal {
            target: session("target"),
            stop_if_running: true,
            launch: Some(wrapped_agent_launch(None)),
            conversation: conversation.clone(),
            goal: farhelm_proto::ResumeGoal::Unknown,
        },
        ApprovalAction::LaunchWithConversation {
            verb: LaunchVerb::Create,
            host_name: "build-box".into(),
            cwd: folder.clone(),
            repo: None,
            title: None,
            launch: wrapped_agent_launch(Some(&conversation)),
            source: None,
            conversation,
            agent_wrapper: true,
            prompt: Some(prompt.clone()),
        },
        ApprovalAction::LaunchEnvironment {
            verb: LaunchVerb::Create,
            scope: farhelm_proto::environment::CreationScope::new(
                "dev",
                farhelm_proto::Place::TensorlakeAccount,
                farhelm_proto::environment::CreationOwnership::Session,
                Some(farhelm_proto::recipes::RecipeSize {
                    cpus: 2,
                    memory_gb: 4,
                    disk_gb: 20,
                }),
            ),
            place_name: None,
            cwd: folder.clone(),
            repo: None,
            title: None,
            launch: long_command(),
            source: None,
            prompt: Some(prompt.clone()),
        },
        ApprovalAction::Rename {
            target: session("target"),
            title: "a new title".into(),
        },
        ApprovalAction::Stop {
            facts: None,
            target: session("target"),
        },
        ApprovalAction::Prompt {
            target: session("target"),
            launch: long_command(),
            screen_yolo: false,
            permission_summary: None,
            attached: true,
            prompt: prompt.clone(),
        },
        ApprovalAction::Delete {
            target: session("target"),
            guard: DeleteGuard::Unconditional,
            managed_checkout: Some(true),
        },
        ApprovalAction::Replace {
            target: session("target"),
            guard: DeleteGuard::NoTabs,
            managed_checkout: Some(true),
            resumable: true,
            host_name: "build-box".into(),
            cwd: folder.clone(),
            title: Some("new title".into()),
            launch: wrapped_agent_launch(None),
            prompt: Some(prompt.clone()),
            agent_wrapper: true,
        },
        ApprovalAction::Restart {
            folder: None,
            target: session("target"),
            stop_if_running: true,
            launch: Some(long_command()),
        },
        ApprovalAction::TemplateWrite {
            name: "t".into(),
            replaces_existing: true,
            fields: fields.clone(),
            host_name: None,
        },
        ApprovalAction::TemplateWriteWithShortcuts {
            name: "t".into(),
            replaces_existing: false,
            fields: fields.clone(),
            host_name: None,
            shortcuts: TemplateShortcutCard {
                quick_launch: Some(QuickLaunchCard::Set {
                    moved_from: Some("old".into()),
                }),
                key: Some(TemplateKeyCard::Set {
                    key: "1".into(),
                    replaced_key: Some("2".into()),
                    moved_from: Some("old".into()),
                }),
            },
        },
        ApprovalAction::TemplateDelete {
            name: "t".into(),
            fields,
            host_name: None,
        },
        ApprovalAction::HostAdd {
            destination: format!("ops@{}example", "long-host-name.".repeat(8)),
            alias: Some("new".into()),
            tailscale: false,
        },
        ApprovalAction::HostEdit {
            host_name: "build-box".into(),
            destination: Some("ops@build-box.example".into()),
            alias: Some(HostFieldChange {
                old: Some("old".into()),
                new: Some("new".into()),
            }),
            icon: None,
            color: None,
        },
        ApprovalAction::HostRemove {
            host_name: "build-box".into(),
            destination: "ops@build-box.example".into(),
        },
        ApprovalAction::OpenUrl {
            url: format!("https://example.com/{}?end=1", "path-part/".repeat(40)),
            local_network: false,
            preapproved: false,
            tunnel_available: false,
        },
    ];
    // Exhaustive on purpose: a new request kind does not compile until it has a slot here, and the assertion then
    // asks for a fixture of it above.
    let slot = |action: &ApprovalAction| match action {
        ApprovalAction::HostAdd { .. } => 0,
        ApprovalAction::OpenUrl { .. } => 1,
        ApprovalAction::Launch { .. } => 2,
        ApprovalAction::LaunchWithPrompt { .. } => 3,
        ApprovalAction::LaunchWithAgentWrapper { .. } => 4,
        ApprovalAction::LaunchEnvironment { .. } => 5,
        ApprovalAction::Rename { .. } => 6,
        ApprovalAction::Stop { .. } => 7,
        ApprovalAction::Prompt { .. } => 8,
        ApprovalAction::Delete { .. } => 9,
        ApprovalAction::Restart { .. } => 10,
        ApprovalAction::TemplateWrite { .. } => 11,
        ApprovalAction::TemplateWriteWithShortcuts { .. } => 12,
        ApprovalAction::TemplateDelete { .. } => 13,
        ApprovalAction::HostEdit { .. } => 14,
        ApprovalAction::HostRemove { .. } => 15,
        ApprovalAction::LaunchWithConversation { .. } => 16,
        ApprovalAction::LaunchWithGoal { .. } => 17,
        ApprovalAction::RestartWithGoal { .. } => 18,
        ApprovalAction::Replace { .. } => 19,
    };
    let mut covered = [false; 20];
    for action in &actions {
        covered[slot(action)] = true;
    }
    assert!(
        covered.iter().all(|kind| *kind),
        "a fixture of every request kind"
    );
    actions
        .into_iter()
        .map(|action| {
            let mut approval = stop("", "build-box");
            approval.id = super::model::kind(&action).replace('_', "-");
            approval.own_host_session_action = matches!(action, ApprovalAction::Launch { .. });
            approval.action = action;
            approval
        })
        .collect()
}

/// The lasting grants come after the last control in the body. From Copy ID, End must
/// reveal the last warning without moving the pinned answers or making a choice. A tiny
/// window must instead scroll the whole region, including the answers. Enter on an
/// answer scrolled away must only bring it back (R-ZGZWJ, R-AVDHZ, R-G9KB0).
#[test]
fn scroll_keys_reach_the_stop_grants_from_copy_id() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (mut helm, cx, _) = open(cx, &[live_stop(Some(StopStatus::Running), Some(0), false)]);
        cx.simulate_resize(size(px(650.), px(500.)));
        settle(cx);
        tab_to(cx, "approval-a-from-copy");
        let bottom = |cx: &mut VisualTestContext, id| bounds_of(&frame(cx), id).unwrap().bottom();
        let deny = "approval-a-answer-deny";
        let grant = "approval-a-grant";
        let pinned = bottom(cx, deny);
        assert!(bottom(cx, grant) > pinned);
        keys(cx, "end");
        assert!(bottom(cx, grant) <= bottom(cx, "approval-a-body") + px(1.));
        assert_eq!(bottom(cx, deny), pinned);
        keys(cx, "home");
        cx.simulate_resize(size(px(650.), px(150.)));
        settle(cx);
        assert!(bottom(cx, deny) > px(150.));
        keys(cx, "end");
        assert!(bottom(cx, deny) <= px(151.));
        test_support::advance(cx, ARM_DELAY);
        tab_to(cx, deny);
        keys(cx, "home");
        assert!(bounds_of(&frame(cx), deny).unwrap().top() > px(150.));
        assert_eq!(focused_id(cx).as_deref(), Some(deny));
        keys(cx, "enter");
        assert!(bottom(cx, deny) <= px(151.));
        assert!(helm.commands().is_empty());
    });
}

const LINK_BODY: &str = "approval-a-body";
const LINK_STOP: &str = "approval-a-body-stop";
const LINK_ALLOW: &str = "approval-a-answer-allow";
const LINK_URL: &str = "approval-a-fact-URL";

/// A short site and a long address make the body scroll without giving the
/// keyboard any way in through a sideways scroll stop or a command box.
fn long_link() -> PendingApproval {
    let url = format!("http://printer.local/{}tail", "path/".repeat(295));
    assert_eq!(url.len(), 1500);
    PendingApproval {
        action: ApprovalAction::OpenUrl {
            url,
            local_network: true,
            preapproved: false,
            tunnel_available: false,
        },
        ..stop("a", "box")
    }
}

/// Start with the address cut off above the pinned answers. The note follows the address
/// and the grant explanation follows the note. Leave room to read all three at the end.
fn open_long_link(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext, FocusHandle) {
    let (helm, cx, terminal) = open(cx, &[long_link()]);
    cx.simulate_resize(size(px(960.), px(560.)));
    settle(cx);
    test_support::advance(cx, ARM_DELAY);
    let nodes = frame(cx);
    assert!(overflow_below(&nodes, "approval-region") < px(1.));
    assert!(drawn_at(&nodes, LINK_URL).bottom() > drawn_at(&nodes, LINK_BODY).bottom() + px(50.));
    assert!(answers_presses(cx, LINK_ALLOW));
    (helm, cx, terminal)
}

/// The driver reports a wrapped paragraph as one rectangle. The bottom row of the
/// address and the whole permission note have to be inside the actual paint clip.
fn assert_link_end(nodes: &[DriverNode]) {
    let address = texts_within(nodes, LINK_URL)
        .into_iter()
        .find(|text| text.text.contains("tail"))
        .expect("the address includes its last path component");
    assert!(address.visible_bounds.size.height >= px(20.));
    assert!((address.bounds.bottom() - address.visible_bounds.bottom()).abs() <= px(1.));
    let note = texts_within(nodes, LINK_BODY)
        .into_iter()
        .find(|text| text.text.as_ref() == super::model::LeadNote::LOCAL_NETWORK)
        .expect("the separate permission for local links is explained");
    assert!(inside(note.visible_bounds, note.bounds), "{note:?}");
}

/// A user already on Allow must be able to read what the link opens and why it
/// needs permission without leaving the button or answering the request.
#[test]
fn end_from_allow_reveals_the_link_and_local_network_note() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (mut helm, cx, _) = open_long_link(cx);
        tab_to(cx, LINK_ALLOW);
        let before = frame(cx);
        assert!(drawn_at(&before, LINK_URL).bottom() > drawn_at(&before, LINK_BODY).bottom());
        step_to(cx, "end", LINK_ALLOW);
        let after = frame(cx);
        assert_link_end(&after);
        assert_eq!(drawn_at(&after, LINK_ALLOW), drawn_at(&before, LINK_ALLOW));
        assert!(helm.commands().is_empty());
    });
}

/// The page keys work from buttons too. Only the body's own named stop gives
/// keyboard users line-by-line control of a link with no controls inside it.
#[test]
fn tab_reaches_a_long_links_request_details() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (_helm, cx, _) = open_long_link(cx);
        tab_to(cx, "approval-a-from-copy");
        step_to(cx, "tab", LINK_STOP);
        let before = frame(cx);
        let stop = before
            .iter()
            .find(|node| node.element_id.as_deref() == Some(LINK_STOP))
            .unwrap();
        assert_eq!(stop.role, Some(gpui::Role::Region));
        assert_eq!(stop.label.as_deref(), Some("Request details"));
        step_to(cx, "down", LINK_STOP);
        let after = frame(cx);
        assert!(drawn_at(&after, LINK_URL).top() < drawn_at(&before, LINK_URL).top());
        assert!(drawn_at(&after, LINK_URL).bottom() > drawn_at(&after, LINK_BODY).bottom());
        step_to(cx, "end", LINK_STOP);
        assert_link_end(&frame(cx));
    });
}

/// The new stop is for Tab. A click in the text must leave the terminal ready to
/// type into, even where a press normally focuses controls (R-EN4P4).
#[test]
fn clicking_request_details_leaves_focus_alone() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (_helm, cx, terminal) = open_long_link(cx);
        cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
        let nodes = frame(cx);
        let at = drawn_at(&nodes, LINK_BODY).center();
        assert!(
            nodes
                .iter()
                .any(|node| node.element_id.as_deref() == Some(LINK_STOP)
                    && node.flags.focusable
                    && node.bounds.contains(&at))
        );
        assert!(drawn_at(&nodes, LINK_URL).contains(&at));
        assert!(focused(cx, &terminal));
        cx.simulate_mouse_move(at, None, Modifiers::none());
        cx.simulate_click(at, Modifiers::none());
        settle(cx);
        assert!(focused(cx, &terminal));
    });
}

/// A waiting header can push the answers below the window. Keep the original
/// focus handle and redirect its keys to the region so the answers remain reachable.
#[test]
fn request_details_keep_focus_when_the_whole_region_scrolls() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (mut helm, cx, _) = open_long_link(cx);
        // Leave a little body space, less than one waiting header. Use measured heights
        // so the arrival itself tips the card into whole-region scrolling on both platforms.
        let nodes = frame(cx);
        let fixed = drawn_at(&nodes, "approval-region").size.height
            - drawn_at(&nodes, LINK_BODY).size.height;
        cx.simulate_resize(size(px(960.), fixed.ceil() + px(16.)));
        settle(cx);
        tab_to(cx, "approval-a-from-copy");
        step_to(cx, "tab", LINK_STOP);
        let held = test_support::focused_handle(cx);
        step_to(cx, "down", LINK_STOP);
        let before = frame(cx);
        assert!(overflow_below(&before, LINK_BODY) > px(1.));
        assert!(overflow_below(&before, "approval-region") < px(1.));
        push(&mut helm, &[long_link(), short_request("b")], &[]);
        settle(cx);
        let start = frame(cx);
        assert!(overflow_below(&start, "approval-region") > px(1.));
        assert!(overflow_below(&start, LINK_BODY) < px(1.));
        assert!(inside(
            drawn_at(&start, LINK_BODY),
            drawn_at(&start, "approval-a-fact-site")
        ));
        assert!(focused(cx, &held));
        step_to(cx, "down", LINK_STOP);
        let moved = frame(cx);
        assert!(
            drawn_at(&moved, "approval-a-heading").top()
                < drawn_at(&start, "approval-a-heading").top()
        );
        assert!(drawn_at(&moved, LINK_ALLOW).top() > drawn_at(&moved, "approval-region").bottom());
        step_to(cx, "end", LINK_STOP);
        let end = frame(cx);
        assert!(inside(
            drawn_at(&end, "approval-region"),
            drawn_at(&end, "approval-b-waiting")
        ));
        assert!(focused(cx, &held));
    });
}

/// A site that no longer fits gains its own horizontal stop. That new way
/// into the body must not strand a reader already scrolling vertically.
#[test]
fn request_details_keep_focus_when_the_site_gains_a_stop() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut request = long_link();
        let ApprovalAction::OpenUrl { url, .. } = &mut request.action else {
            unreachable!()
        };
        *url = url.replace("printer.local", "printing-service-down-the-hall.local");
        let (_helm, cx, _) = open(cx, &[request]);
        cx.simulate_resize(size(px(960.), px(600.)));
        settle(cx);
        tab_to(cx, "approval-a-from-copy");
        step_to(cx, "tab", LINK_STOP);
        let held = test_support::focused_handle(cx);
        cx.simulate_resize(size(px(320.), px(600.)));
        settle(cx);
        let nodes = frame(cx);
        assert!(overflow_below(&nodes, "approval-region") < px(1.));
        assert!(nodes.iter().any(|node| node.element_id.as_deref()
            == Some("approval-a-fact-site")
            && node.flags.focusable));
        assert!(focused(cx, &held));
    });
}

/// A resize must not evict the keyboard user. Once they move away, a body
/// that now fits no longer needs a Tab stop.
#[test]
fn request_details_keep_focus_when_the_link_fits() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (_helm, cx, _) = open_long_link(cx);
        tab_to(cx, "approval-a-from-copy");
        step_to(cx, "tab", LINK_STOP);
        let held = test_support::focused_handle(cx);
        cx.simulate_resize(size(px(960.), px(1800.)));
        settle(cx);
        assert!(overflow_below(&frame(cx), LINK_BODY) < px(1.));
        assert!(focused(cx, &held));
        step_to(cx, "shift-tab", "approval-a-from-copy");
        assert!(
            !frame(cx)
                .iter()
                .any(|node| node.element_id.as_deref() == Some(LINK_STOP) && node.flags.focusable)
        );
    });
}

/// The conversation row must distinguish literal escape notation from the character it resembles, even at the
/// end of a long ID. The accessible label names it in full. With real glyph widths, Tab reaches the clipped
/// value and the shared scroll keys reveal the part that distinguishes the target before the user answers.
#[test]
fn a_named_launch_draws_and_names_the_escaped_conversation() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let approval = every_kind()
            .into_iter()
            .find(|approval| approval.id == "launch-with-conversation")
            .expect("the fixtures hold a named launch");
        let (_helm, cx, _terminal) = open(cx, &[approval]);
        let nodes = frame(cx);
        let shown = format!("{}<U+0028><U+003C>U+0020><U+0029>", "review-".repeat(15));
        let texts = texts_within(&nodes, "approval-launch-with-conversation-card");
        assert!(
            texts
                .iter()
                .any(|text| text.text.as_ref() == "Conversation")
        );
        assert_fact_label(&nodes, &format!("Conversation: {shown}"));
        let id = "approval-launch-with-conversation-fact-conversation";
        assert_eq!(label(cx, id).as_deref(), Some("Conversation"));
        for _ in 0..10 {
            if focused_id(cx).as_deref() == Some(id) {
                break;
            }
            keys(cx, "tab");
        }
        assert_eq!(focused_id(cx).as_deref(), Some(id), "Tab reaches the ID");
        let line = |cx: &mut VisualTestContext| {
            texts_within(&frame(cx), id)
                .into_iter()
                .find(|text| text.text.as_ref() == shown.as_str())
                .expect("the complete escaped ID on one line")
        };
        let start = line(cx);
        assert!(start.visible_bounds.size.width > px(0.));
        assert!(
            start.visible_bounds.right() < start.bounds.right(),
            "the escaped tail starts out of view"
        );
        let moved = |cx: &mut VisualTestContext, key: &str| {
            keys(cx, key);
            start.bounds.left() - line(cx).bounds.left()
        };
        let step = moved(cx, "right");
        assert!(step > px(0.));
        assert_eq!(moved(cx, "left"), px(0.));
        assert_eq!(moved(cx, "down"), step);
        assert_eq!(moved(cx, "up"), px(0.));
        let page = moved(cx, "pagedown");
        assert!(page > step, "a page uses the row's width");
        assert_eq!(moved(cx, "pageup"), px(0.));
        assert_eq!(moved(cx, "space"), page);
        assert_eq!(moved(cx, "home"), px(0.));
        keys(cx, "end");
        let end = line(cx);
        // Allow for subpixel differences between the layout box and the shaped line.
        assert!(
            (end.bounds.right() - end.visible_bounds.right()).abs() <= px(1.),
            "End reveals the escaped tail"
        );
        assert_eq!(moved(cx, "home"), px(0.));
    });
}

/// The bounds of the element with id `id` in the last frame, if it was drawn.
fn bounds_of(nodes: &[gpui::DriverNode], id: &str) -> Option<Bounds<gpui::Pixels>> {
    nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .map(|node| node.bounds)
}

/// R-J2DEK, R-ZGZWJ: the card's header and answer bar stay visible within the region's cap; long texts give way first.
/// The old app checked every request kind in panes 960, 650 and 320 pixels wide ("every approval kind keeps its header
/// and answers visible in a <width>px pane"), stepping one region through the kinds so that geometry a previous kind
/// left behind is caught too. Specified: in windows of those widths, 900 and 500 pixels high, each kind's expanded card
/// has its heading and every answer button inside the region, and the region inside the window, with at least two
/// answers; and the card keeps one left edge and width across the kinds. This test context's text gives every character
/// one width, so the real fonts' version of the same layout is the running app's screenshot scene.
#[gpui::test]
fn every_kind_keeps_its_heading_and_answers_inside_the_region_at_the_old_pane_widths(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx, _terminal) = open(cx, &[]);
    let kinds = every_kind();
    // Whether a box taller than its minimum in a tall window was held at the minimum in a short one: without one, the
    // minimum check below would only ever see boxes at their natural height (a one-line box sits at its minimum in any
    // window). The tall windows come first at each width, so each box's tall height is known when its short one is.
    let mut tall_heights = std::collections::HashMap::new();
    let mut squeezed = false;
    for (width, height) in [
        (960., 900.),
        (650., 900.),
        (320., 900.),
        (960., 500.),
        (320., 500.),
    ] {
        cx.simulate_resize(size(px(width), px(height)));
        let mut left_and_width = None;
        let mut previous: Option<&str> = None;
        for approval in &kinds {
            let gone: Vec<&str> = previous.into_iter().collect();
            push(&mut helm, std::slice::from_ref(approval), &gone);
            settle(cx);
            previous = Some(&approval.id);
            let at = format!("{} in a {width}x{height} window", approval.id);
            let nodes = frame(cx);
            let region =
                bounds_of(&nodes, "approval-region").unwrap_or_else(|| panic!("{at}: drawn"));
            let window = Bounds::new(point(px(0.), px(0.)), size(px(width), px(height)));
            assert!(
                inside(window, region),
                "{at}: the region is inside the window"
            );
            let card = bounds_of(&nodes, &format!("approval-{}-card", approval.id))
                .unwrap_or_else(|| panic!("{at}: its card is expanded"));
            let heading = bounds_of(&nodes, &format!("approval-{}-heading", approval.id))
                .unwrap_or_else(|| panic!("{at}: its heading is drawn"));
            assert!(
                inside(region, heading),
                "{at}: the heading is inside the region"
            );
            let answers: Vec<_> = [
                "allow",
                "always-allow",
                "always-allow-own-host",
                "tunnel-and-open",
                "deny",
            ]
            .iter()
            .filter_map(|word| {
                bounds_of(&nodes, &format!("approval-{}-answer-{word}", approval.id))
            })
            .collect();
            assert!(
                answers.len() >= 2,
                "{at}: at least two answers, got {}",
                answers.len()
            );
            for answer in &answers {
                assert!(
                    inside(region, *answer),
                    "{at}: every answer is inside the region"
                );
            }
            // The old "long boxes shrink to their computed minima before the body scrolls": a box gives way, but never
            // below its minimum, about two lines and its padding.
            for index in 0.. {
                let Some(text_box) =
                    bounds_of(&nodes, &format!("approval-{}-box-{index}", approval.id))
                else {
                    break;
                };
                assert!(
                    text_box.size.height >= BOX_MIN_HEIGHT - px(1.),
                    "{at}: box {index} is {:?} high, below its minimum",
                    text_box.size.height
                );
                let key = (approval.id.clone(), index, width as u32);
                if height == 900. {
                    tall_heights.insert(key.clone(), text_box.size.height);
                }
                squeezed |= tall_heights
                    .get(&key)
                    .is_some_and(|tall| *tall > BOX_MIN_HEIGHT + px(1.))
                    && text_box.size.height <= BOX_MIN_HEIGHT + px(1.);
            }
            let placed = (card.origin.x, card.size.width);
            assert_eq!(
                *left_and_width.get_or_insert(placed),
                placed,
                "{at}: one left edge and width"
            );
        }
    }
    assert!(
        squeezed,
        "premise: a short window held a box at its minimum that a tall one drew taller"
    );
}

/// The region over `queue` with the plain late-answer notice posted, in a window `width` by `height`, settled: the
/// long-queue test's start in each of its windows. Returns the window's bounds beside the usual parts.
fn queued_with_the_late_notice<'a>(
    cx: &'a mut TestAppContext,
    queue: &[PendingApproval],
    width: f32,
    height: f32,
) -> (FakeHelm, &'a mut VisualTestContext, Bounds<Pixels>) {
    let (helm, cx, _terminal) = open(cx, queue);
    cx.update(|_, cx| notices::post(Notice::LateAnswer { always: false }, cx));
    let window = Bounds::new(point(px(0.), px(0.)), size(px(width), px(height)));
    cx.simulate_resize(window.size);
    settle(cx);
    (helm, cx, window)
}

/// R-ZGZWJ: the other waiting requests are listed below the card in a list of their own, which scrolls by itself, and
/// the late-answer notice sits above the card; neither may push the card's answers out of reach, and in a window too
/// short even for those the region scrolls as a whole. The old app checked a long queue below a tall card ("waiting
/// requests scroll independently below a tall card and fixed late notice") and the same in a short, narrow window ("a
/// narrow short queue and late notice keep every answer reachable"), and in both scrolled the list to its end for real
/// and chose its last request, which must be choosable, not merely drawn. Each window gets an app of its own, since the
/// press changes which card is open. Both start with the notice posted, a long-prompt card expanded and eleven more
/// requests waiting.
///
/// Specified, in a 960 by 900 window: the region lies inside the window, below its top; the notice is above the card,
/// and the notice, Allow, Deny and the waiting list are inside the region, the list below the card with its last header
/// past the list's bottom; a wheel over the list scrolls the last header inside it while the region, the notice, the
/// card, its heading and its Allow and Deny stay where they were, inside the region; a press on the last header opens
/// its card, and the notice still shows.
///
/// Specified, in a 320 by 430 window, where the region's parts do not fit even the window: the region lies inside the
/// window and its content runs past its bottom; after a wheel over it, every answer (Allow, Always allow and Deny) is
/// inside the region and the window while the last header still lies past the list's bottom; after a wheel over the
/// list, the last header is inside the list, the region and the window; and a press on it opens its card, the notice
/// still showing.
#[gpui::test]
fn a_long_queue_scrolls_in_its_own_list_below_the_card_and_the_notice(
    wide: &mut TestAppContext,
    narrow: &mut TestAppContext,
) {
    let tall = every_kind()
        .into_iter()
        .find(|approval| approval.id == "launch-with-prompt")
        .expect("the fixtures hold a launch with a prompt");
    let mut queue = vec![tall.clone()];
    queue.extend((1..=11).map(|n| stop(&format!("waiting-{n}"), "build-box")));
    let id = |part: &str| format!("approval-{}-{part}", tall.id);
    let last = "approval-waiting-11-waiting";
    let chosen_with_the_notice = |cx: &mut VisualTestContext, at: &str| {
        click(cx, last);
        assert_eq!(
            expanded(cx).as_deref(),
            Some("waiting-11"),
            "{at}: the last header opened its card"
        );
        assert_eq!(
            label(cx, "approval-late"),
            Some(Notice::LateAnswer { always: false }.text().to_string()),
            "{at}: the notice still shows"
        );
    };

    let (_helm, cx, window) = queued_with_the_late_notice(wide, &queue, 960., 900.);
    let before = frame(cx);
    let region = drawn_at(&before, "approval-region");
    let notice = drawn_at(&before, "approval-late");
    let card = drawn_at(&before, &id("card"));
    assert!(
        inside(window, region),
        "wide: the region is inside the window"
    );
    assert!(
        region.top() > px(0.),
        "wide: premise: the region is placed below the top, not the whole-window fallback"
    );
    assert!(
        inside(region, notice),
        "wide: the notice is inside the region"
    );
    assert!(
        notice.top() < card.top(),
        "wide: the notice is above the card"
    );
    for word in ["allow", "deny"] {
        let answer = drawn_at(&before, &id(&format!("answer-{word}")));
        assert!(inside(region, answer), "wide: {word} is inside the region");
    }
    let list = drawn_at(&before, "approval-waiting-list");
    assert!(
        inside(region, list),
        "wide: the waiting list is inside the region"
    );
    assert!(
        list.top() > card.top(),
        "wide: the waiting list is below the card"
    );
    assert!(
        drawn_at(&before, last).top() >= list.bottom(),
        "wide: the last header is past the list's bottom, for the list's own scroll to reach"
    );
    wheel(cx, list, px(5000.));
    let after = frame(cx);
    assert!(
        inside(
            drawn_at(&after, "approval-waiting-list"),
            drawn_at(&after, last)
        ),
        "wide: the wheel scrolled the list to its last header"
    );
    let region = drawn_at(&after, "approval-region");
    let held = [
        "approval-region".to_owned(),
        "approval-late".to_owned(),
        id("card"),
        id("heading"),
        id("answer-allow"),
        id("answer-deny"),
    ];
    for part in &held {
        let (was, is) = (drawn_at(&before, part), drawn_at(&after, part));
        assert!(
            same_place(was, is),
            "wide: {part} stayed put: {was:?} then {is:?}"
        );
        assert!(inside(region, is), "wide: {part} is inside the region");
    }
    chosen_with_the_notice(cx, "wide");

    // The region scrolls as a whole here, and the list keeps its own scroll inside it, as the old narrow case had it.
    let (_helm, cx, window) = queued_with_the_late_notice(narrow, &queue, 320., 430.);
    let nodes = frame(cx);
    let region = drawn_at(&nodes, "approval-region");
    assert!(
        inside(window, region),
        "narrow: the region is inside the window"
    );
    assert!(
        overflow_below(&nodes, "approval-region") > px(1.),
        "narrow: premise: the region's parts run past it, so it scrolls as a whole"
    );
    wheel(cx, region, px(5000.));
    let nodes = frame(cx);
    let region = drawn_at(&nodes, "approval-region");
    for word in ["allow", "always-allow", "deny"] {
        let answer = drawn_at(&nodes, &id(&format!("answer-{word}")));
        assert!(
            inside(region, answer) && inside(window, answer),
            "narrow: after the region's own scroll, {word} is inside the region and the window: {answer:?}"
        );
    }
    let list = drawn_at(&nodes, "approval-waiting-list");
    assert!(
        drawn_at(&nodes, last).top() >= list.bottom(),
        "narrow: premise: the region's scroll left the last header past the list's bottom, for the list's own scroll"
    );
    wheel(cx, list, px(5000.));
    let nodes = frame(cx);
    let header = drawn_at(&nodes, last);
    for (what, outer) in [
        ("list", drawn_at(&nodes, "approval-waiting-list")),
        ("region", drawn_at(&nodes, "approval-region")),
        ("window", window),
    ] {
        assert!(
            inside(outer, header),
            "narrow: the last header is inside the {what}: {header:?} in {outer:?}"
        );
    }
    chosen_with_the_notice(cx, "narrow");
}

// ---- Driving the region as a user does ------------------------------------------------------------------------------

/// Whether `inner` lies inside `outer`, with a pixel of rounding allowed on every side.
fn inside(outer: Bounds<Pixels>, inner: Bounds<Pixels>) -> bool {
    inner.left() >= outer.left() - px(1.)
        && inner.top() >= outer.top() - px(1.)
        && inner.right() <= outer.right() + px(1.)
        && inner.bottom() <= outer.bottom() + px(1.)
}

/// Whether `a` and `b` start at the same point, to half a pixel: an element that did not move.
fn same_place(a: Bounds<Pixels>, b: Bounds<Pixels>) -> bool {
    (a.left() - b.left()).abs() < px(0.5) && (a.top() - b.top()).abs() < px(0.5)
}

/// The bounds of the element drawn as `id` in `nodes`, which the test needs drawn.
fn drawn_at(nodes: &[DriverNode], id: &str) -> Bounds<Pixels> {
    bounds_of(nodes, id).unwrap_or_else(|| panic!("{id} is drawn"))
}

/// How far the content of the element drawn as `id` runs past its bottom: the lowest bottom among its own children less
/// its own bottom, the driver record's stand-in for the old `scrollHeight - clientHeight`. Positive when the content
/// overflows. Only direct children count, so a box that clips its own long text inside the element does not read as
/// the element overflowing.
fn overflow_below(nodes: &[DriverNode], id: &str) -> Pixels {
    let Some(at) = nodes
        .iter()
        .position(|node| node.element_id.as_deref() == Some(id))
    else {
        panic!("{id} is drawn");
    };
    let lowest = nodes
        .iter()
        .filter(|node| node.parent == Some(at))
        .map(|node| node.bounds.bottom())
        .fold(nodes[at].bounds.top(), |lowest, bottom| lowest.max(bottom));
    lowest - nodes[at].bounds.bottom()
}

/// Turn the wheel `by` pixels toward the end of whatever scrolls under the middle of `over`, the pointer resting there
/// first, as a wheel or a trackpad does, and settle. Every scrolling element under the pointer takes the turn.
fn wheel(cx: &mut VisualTestContext, over: Bounds<Pixels>, by: Pixels) {
    let at = over.center();
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.simulate_event(ScrollEvent {
        position: at,
        delta: ScrollDelta::Pixels(point(px(0.), -by)),
        modifiers: Modifiers::none(),
        ..Default::default()
    });
    settle(cx);
}

/// Whether the element drawn as `id` has a click listener, which an answer button draws only while it answers: a busy
/// one, paused or with an answer out, draws none ([`crate::components::Button::busy`]).
fn answers_presses(cx: &mut VisualTestContext, id: &str) -> bool {
    frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("{id} is drawn"))
        .flags
        .click
}

/// R-8H1WV, R-6DGH0: the other waiting requests are headers that open their card, every control is reachable from the
/// keyboard, and the answers pause whenever the expanded request changes. The old app chose a header from the keyboard
/// ("one request stays selected across refreshes and rapid switches rearm the buttons": the second header focused, then
/// Enter), and the choice must pause the answers as a click on a header does, or an Enter or a press already aimed at
/// the card shown before could answer the one that replaced it. Specified: with first, second and third waiting and
/// first's answers armed, Tab reaches second's header; Enter there opens second's card; a press on its Deny right away
/// sends nothing; once the pause has run out, the same press sends second's Deny.
///
/// R-613A0: the chosen header goes away, and focus would go home to the terminal, where the next key is typed into the
/// agent. Specified, after that Enter: focus is on second's Copy ID; Enter held on repeats there and copies nothing
/// (R-9K1CK); a letter typed then doesn't reach the stand-in terminal; and Tab moves on to another control of the same
/// card.
#[gpui::test]
fn a_header_chosen_from_the_keyboard_opens_its_card_and_pauses_the_answers(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx, terminal) = open(
        cx,
        &[
            stop("first", "box"),
            stop("second", "laptop"),
            stop("third", "box"),
        ],
    );
    terminal_at_home(cx, &terminal);
    assert_eq!(
        expanded(cx).as_deref(),
        Some("first"),
        "premise: the oldest is open"
    );
    assert!(
        answers_presses(cx, "approval-first-answer-deny"),
        "premise: the answers are armed before the choice"
    );
    // Bounded: the stand-in terminal, the card's Copy buttons and its answers come before the headers in Tab's order.
    for _ in 0..20 {
        if focused_id(cx).as_deref() == Some("approval-second-waiting") {
            break;
        }
        keys(cx, "tab");
    }
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("approval-second-waiting"),
        "premise: Tab reaches the waiting header"
    );
    let typed = terminal_keys(cx);
    test_support::show_next_frame(cx);
    press(cx, "enter", false);
    assert_eq!(
        expanded(cx).as_deref(),
        Some("second"),
        "Enter on the header opened its card"
    );
    let copy_id = "approval-second-from-copy";
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(copy_id),
        "focus moved to the card that opened"
    );
    press(cx, "enter", true);
    release(cx, "enter");
    assert!(
        cx.update(|_, cx| cx.read_from_clipboard()).is_none(),
        "the held Enter pressed nothing on the card"
    );
    keys(cx, "x");
    assert_eq!(terminal_keys(cx), typed, "nothing reached the terminal");
    click(cx, "approval-second-answer-deny");
    assert!(
        helm.commands().is_empty(),
        "the choice paused the answers: nothing sent"
    );
    cx.executor().advance_clock(ARM_DELAY);
    settle(cx);
    click(cx, "approval-second-answer-deny");
    let (_, body) = one_command(&mut helm, Method::Post, "/api/approvals/second");
    assert_eq!(body, json!({ "answer": "deny" }));

    assert_eq!(
        focused_id(cx).as_deref(),
        Some(copy_id),
        "premise: the clicks moved no focus"
    );
    keys(cx, "tab");
    let next = focused_id(cx).expect("Tab moved focus to a control");
    assert!(
        next.starts_with("approval-second-") && next != copy_id,
        "Tab moved on inside the card, to {next}"
    );
}

/// The waiting header disappears when selected. Even over a dialog, Enter and a click on that focused header
/// both put the keyboard on Copy ID so the next Enter can neither answer the request nor dismiss the dialog.
#[gpui::test]
fn a_focused_header_over_a_dialog_takes_focus_to_copy_id(cx: &mut TestAppContext) {
    let (mut helm, cx, terminal) = open(cx, &[stop("first", "box"), stop("second", "laptop")]);
    terminal_at_home(cx, &terminal);
    tab_to(cx, "approval-second-waiting");
    let header = cx
        .update(|window, cx| window.focused(cx))
        .expect("premise: the header holds focus");
    let answer = test_support::handle(cx);
    test_support::open_dialog(cx, vec![("dialog-control", answer.clone())], &answer);
    assert!(
        focused(cx, &answer),
        "premise: the dialog took focus as it opened"
    );
    test_support::request_focus(cx, &header);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("approval-second-waiting"),
        "premise: focus is on the header, over the dialog"
    );
    let typed = terminal_keys(cx);
    keys(cx, "enter");
    settle(cx);
    on_copy_id(cx, "second");
    assert!(any_open(cx), "premise: the dialog is still open");
    // Walk in both directions on real card controls. A trap that swallowed Tab would pass a test
    // with only one focusable button in the region.
    keys(cx, "tab");
    assert_ne!(focused_id(cx).as_deref(), Some("approval-second-from-copy"));
    keys(cx, "shift-tab");
    on_copy_id(cx, "second");
    tab_to(cx, "approval-first-waiting");
    click_drawn(cx, "approval-first-waiting");
    on_copy_id(cx, "first");
    keys(cx, "x");
    assert_eq!(terminal_keys(cx), typed, "nothing reached the terminal");
    keys(cx, "escape");
    assert!(focused(cx, &answer));
    assert!(any_open(cx));
    assert!(helm.commands().is_empty());
}

/// The next card must not get the keyboard from someone typing, or from a user who switched to the mouse
/// while on a card. In both cases Deny removes the first request and the next one opens with focus at home.
#[gpui::test]
fn arrivals_and_mouse_answers_never_focus_a_card(cx: &mut TestAppContext) {
    let (mut helm, cx, terminal) = open(cx, &[]);
    terminal_at_home(cx, &terminal);
    for on_card in [false, true] {
        push(
            &mut helm,
            &[stop("first", "box"), stop("second", "laptop")],
            &[],
        );
        settle(cx);
        assert_eq!(expanded(cx).as_deref(), Some("first"));
        assert!(focused(cx, &terminal));
        test_support::advance(cx, ARM_DELAY);
        if on_card {
            tab_to(cx, "approval-first-from-copy");
        }
        let before = test_support::focused_handle(cx);
        click(cx, "approval-first-answer-deny");
        let (command, body) = one_command(&mut helm, Method::Post, "/api/approvals/first");
        assert_eq!(body, json!({"answer": "deny"}));
        assert!(focused(cx, &before));
        push(&mut helm, &[stop("second", "laptop")], &["first"]);
        helm.reply(command, 204, None);
        settle(cx);
        assert_eq!(expanded(cx).as_deref(), Some("second"));
        assert!(
            focused(cx, &terminal),
            "on card before the click: {on_card}"
        );
        push(&mut helm, &[], &["second"]);
        settle(cx);
        assert!(!drawn(cx));
    }
}

/// The open card itself must show the platform's shortcut so users can find it while a request waits.
#[gpui::test]
fn the_open_card_shows_the_approval_shortcut(cx: &mut TestAppContext) {
    let (_helm, cx, _terminal) = open(cx, &[stop("first", "box")]);
    assert!(
        texts_within(&frame(cx), "approval-first-card")
            .iter()
            .any(|text| text.text.as_ref() == FOCUS_APPROVAL_SHORTCUT_NAME)
    );
}

// ---- The approval shortcut in the main window ----------------------------------------------------------------------

/// An interrupted session gives the test three distinct destinations on the page. The recovery card is home,
/// Restart is a harmless return target, and Replace's inline confirmation is destructive. The real main view
/// handles the shortcut, including when focus is in a layer.
fn interrupted_window(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let session = crate::session_list::tests::session("a").status(json!({"state": "interrupted"}));
    let mut snapshot = crate::session_list::menu_tests::snapshot(&[(session, 0)], false);
    snapshot.push(waiting(&[]));
    let mut main = test_support::open_main(cx, snapshot);
    main.cx.simulate_resize(size(px(1400.), px(1100.)));
    settle(main.cx);
    // Settle startup writes (e.g. marking the open session seen) before counting approval answers.
    for command in main.helm.commands() {
        main.helm.reply(command.id, 200, None);
    }
    settle(main.cx);
    assert_eq!(
        focused_id(main.cx).as_deref(),
        Some("session-interrupted-card")
    );
    keys(main.cx, "tab");
    assert_eq!(focused_id(main.cx).as_deref(), Some("session-card-restart"));
    (main.helm, main.cx)
}

/// Check both the expanded request and the control. A stale focus handle must not count as a landing.
fn on_copy_id(cx: &mut VisualTestContext, id: &str) {
    assert_eq!(expanded(cx).as_deref(), Some(id));
    assert_eq!(focused_id(cx), Some(format!("approval-{id}-from-copy")));
}

/// Three short requests give us two distinct waiting headers and no intervening scroll stops.
/// Inject the default Mac setting even on Linux so both platforms exercise the same walk.
fn restricted_requests(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    test_support::follow(
        cx,
        &Rc::new(Cell::new(focus::TabReach::TextFieldsAndPopups)),
    );
    push(helm, &["first", "second", "third"].map(short_request), &[]);
    settle(cx);
    test_support::advance(cx, ARM_DELAY);
    assert!(answers_presses(cx, "approval-first-answer-allow"));
    assert!(answers_presses(cx, "approval-first-answer-deny"));
}

/// Check every stop along the way. Searching for just the last header would miss a skipped answer.
#[track_caller]
fn step_to(cx: &mut VisualTestContext, key: &str, target: &str) {
    keys(cx, key);
    assert_eq!(focused_id(cx).as_deref(), Some(target), "after {key}");
}

/// The card and its waiting list have the same order on the page and over a dialog.
const REQUEST_STOPS: [&str; 5] = [
    "approval-first-from-copy",
    "approval-first-answer-allow",
    "approval-first-answer-deny",
    "approval-second-waiting",
    "approval-third-waiting",
];

/// The shortcut lets the user walk the card, but it must leave the page's Tab order intact.
/// Ordinary page buttons still get skipped on the way out. Option-Shift-Tab can enter from the page.
#[gpui::test]
fn restricted_tab_walks_the_card_and_waiting_headers_on_the_page(cx: &mut TestAppContext) {
    let (mut helm, cx) = interrupted_window(cx);
    restricted_requests(&mut helm, cx);
    assert_eq!(focused_id(cx).as_deref(), Some("session-card-restart"));
    keys(cx, FOCUS_APPROVAL_CHORD);
    on_copy_id(cx, "first");
    for target in &REQUEST_STOPS[1..] {
        step_to(cx, "tab", target);
    }
    keys(cx, "tab");
    assert!(!test_support::focus_in(cx, "approval-region"));
    let page = test_support::focused_handle(cx);
    // The interrupted session is the last non-button stop on the page. Moving back to it
    // from the page must skip even the waiting headers that were just reachable.
    step_to(cx, "shift-tab", "session-interrupted-card");
    keys(cx, "tab");
    assert!(focused(cx, &page));
    // Ordinary buttons can precede the first field. Approach the region from
    // its immediate neighbor to test Option-Tab without assuming their order.
    keys(cx, FOCUS_APPROVAL_CHORD);
    on_copy_id(cx, "first");
    keys(cx, "alt-shift-tab");
    assert!(!test_support::focus_in(cx, "approval-region"));
    step_to(cx, "alt-tab", "approval-first-from-copy");
    tab_to(cx, "approval-third-waiting");
    for target in REQUEST_STOPS.iter().rev().skip(1) {
        step_to(cx, "shift-tab", target);
    }
    step_to(cx, "shift-tab", "session-interrupted-card");
    assert!(helm.commands().is_empty());
}

/// A dialog underneath must neither take Tab from the cards nor send it there. Choosing a header
/// moves focus to the new Copy ID, and its answers stay reachable throughout the accidental-press
/// guard. The same Enter that does nothing during the pause must answer once the pause ends.
#[gpui::test]
fn restricted_tab_wraps_over_a_dialog_and_keeps_paused_answers_inert(cx: &mut TestAppContext) {
    let (mut helm, cx) = interrupted_window(cx);
    restricted_requests(&mut helm, cx);
    cx.update(|window, cx| {
        let mark = focus::Mark::take(cx);
        crate::prompt::ask(
            test_support::question("alpha"),
            None,
            &mark,
            |_, _, _| panic!("deleted"),
            window,
            cx,
        )
    })
    .expect("Delete opened");
    settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    step_to(cx, "tab", "prompt-cancel");
    step_to(cx, "shift-tab", "prompt-confirm");
    keys(cx, FOCUS_APPROVAL_CHORD);
    on_copy_id(cx, "first");
    for target in REQUEST_STOPS.iter().rev() {
        step_to(cx, "shift-tab", target);
    }
    for target in &REQUEST_STOPS[1..] {
        step_to(cx, "tab", target);
    }
    step_to(cx, "tab", "approval-first-from-copy");
    step_to(cx, "shift-tab", "approval-third-waiting");
    keys(cx, "enter");
    settle(cx);
    on_copy_id(cx, "third");
    step_to(cx, "tab", "approval-third-answer-allow");
    let deny = "approval-third-answer-deny";
    step_to(cx, "tab", deny);
    assert!(!answers_presses(cx, deny));
    keys(cx, "enter");
    assert!(any_open(cx));
    assert!(helm.commands().is_empty());
    test_support::advance(cx, ARM_DELAY);
    assert!(answers_presses(cx, deny));
    assert_eq!(focused_id(cx).as_deref(), Some(deny));
    keys(cx, "enter");
    let (_, body) = one_command(&mut helm, Method::Post, "/api/approvals/third");
    assert_eq!(body, json!({"answer": "deny"}));
    assert!(any_open(cx));
}

/// Keyboard answers, expiry racing an answer (410), and withdrawal without a reply all hand focus to the
/// next Copy ID. Once only the late notice is left, the user gets the page control back, or Cancel if
/// the shortcut was pressed on Delete. The next Enter must never delete the session.
#[gpui::test]
fn keyboard_focus_follows_waiting_cards_until_the_queue_empties(cx: &mut TestAppContext) {
    let (mut helm, cx) = interrupted_window(cx);
    for over_delete in [false, true] {
        if over_delete {
            cx.update(|window, cx| {
                let mark = focus::Mark::take(cx);
                crate::prompt::ask(
                    test_support::question("alpha"),
                    None,
                    &mark,
                    |_, _, _| panic!("deleted"),
                    window,
                    cx,
                )
            })
            .expect("Delete opened");
            settle(cx);
        }
        let requests = ["accepted", "expired", "withdrawn", "last"].map(|id| stop(id, "box"));
        push(&mut helm, &requests, &[]);
        settle(cx);
        let from = if over_delete {
            "prompt-confirm"
        } else {
            "session-card-restart"
        };
        assert_eq!(focused_id(cx).as_deref(), Some(from));
        keys(cx, FOCUS_APPROVAL_CHORD);
        on_copy_id(cx, "accepted");
        for (index, status) in [(0, 204), (1, 410)] {
            let id = &requests[index].id;
            let deny = format!("approval-{id}-answer-deny");
            test_support::advance(cx, ARM_DELAY);
            assert!(answers_presses(cx, &deny));
            tab_to(cx, &deny);
            keys(cx, "enter");
            let (command, body) =
                one_command(&mut helm, Method::Post, &format!("/api/approvals/{id}"));
            assert_eq!(body, json!({"answer": "deny"}));
            // Follow R-6XCCZ so the 410 exercises a late answer after the card has gone.
            push(&mut helm, &requests[index + 1..], &[id]);
            helm.reply(
                command,
                status,
                (status == 410).then(|| json!("request expired")),
            );
            settle(cx);
            on_copy_id(cx, &requests[index + 1].id);
        }
        assert!(label(cx, "approval-late").is_some());
        push(&mut helm, &requests[3..], &["withdrawn"]);
        settle(cx);
        on_copy_id(cx, "last");
        test_support::advance(cx, ARM_DELAY);
        assert!(answers_presses(cx, "approval-last-answer-deny"));
        keys(cx, "enter");
        assert_eq!(
            cx.update(|_, cx| cx.read_from_clipboard())
                .and_then(|item| item.text()),
            Some(requests[3].session.id.clone())
        );
        assert!(helm.commands().is_empty());
        push(&mut helm, &[], &["last"]);
        settle(cx);
        assert!(
            drawn(cx) && expanded(cx).is_none(),
            "only the notice remains"
        );
        let target = if over_delete {
            "prompt-cancel"
        } else {
            "session-card-restart"
        };
        assert_eq!(focused_id(cx).as_deref(), Some(target));
        keys(cx, FOCUS_APPROVAL_CHORD);
        assert_eq!(focused_id(cx).as_deref(), Some(target));
        assert_eq!(any_open(cx), over_delete);
        assert!(helm.commands().is_empty());
        click(cx, "approval-late-dismiss");
    }
}

/// Choosing with the mouse only carries focus along if the header itself had it. A click from Deny
/// replaces the card, leaving the keyboard in the underlying dialog.
#[gpui::test]
fn clicking_a_header_from_deny_returns_to_the_dialog(cx: &mut TestAppContext) {
    let (mut helm, cx) = interrupted_window(cx);
    let save = test_support::handle(cx);
    test_support::open_dialog(cx, vec![("save", save.clone())], &save);
    push(&mut helm, &[stop("a", "box"), stop("b", "box")], &[]);
    settle(cx);
    assert!(focused(cx, &save));
    keys(cx, FOCUS_APPROVAL_CHORD);
    on_copy_id(cx, "a");
    test_support::advance(cx, ARM_DELAY);
    tab_to(cx, "approval-a-answer-deny");
    click_drawn(cx, "approval-b-waiting");
    assert_eq!(expanded(cx).as_deref(), Some("b"));
    assert!(focused(cx, &save));
    assert!(helm.commands().is_empty());
}

/// Replace asks inline, so there is no layer to supply Cancel. Both Escape and answering the last request
/// must go home while Confirm replace is still drawn. Otherwise an extra Enter would discard a conversation.
#[gpui::test]
fn a_card_never_returns_to_the_interrupted_sessions_replace_answer(cx: &mut TestAppContext) {
    let (mut helm, cx) = interrupted_window(cx);
    keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some("session-card-replace"));
    keys(cx, "enter");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    assert!(!any_open(cx));
    let confirm = test_support::focused_handle(cx);
    push(&mut helm, &[stop("first", "box")], &[]);
    settle(cx);
    assert!(focused(cx, &confirm));
    keys(cx, FOCUS_APPROVAL_CHORD);
    on_copy_id(cx, "first");
    keys(cx, "escape");
    assert_eq!(focused_id(cx).as_deref(), Some("session-interrupted-card"));
    assert!(test_support::drawn(cx, "prompt-confirm"));
    assert!(helm.commands().is_empty());

    test_support::request_focus(cx, &confirm);
    assert!(focused(cx, &confirm));
    keys(cx, FOCUS_APPROVAL_CHORD);
    on_copy_id(cx, "first");
    test_support::advance(cx, ARM_DELAY);
    tab_to(cx, "approval-first-answer-deny");
    keys(cx, "enter");
    let (command, body) = one_command(&mut helm, Method::Post, "/api/approvals/first");
    assert_eq!(body, json!({"answer": "deny"}));
    push(&mut helm, &[], &["first"]);
    helm.reply(command, 204, None);
    settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("session-interrupted-card"));
    assert!(test_support::drawn(cx, "prompt-confirm"));
}

/// Open the same raised warning as Tunnel and open on both platforms. Linux has no such button, so
/// this uses the warning's entry point directly. The real button and expiry path are exercised below.
fn raise_warning(cx: &mut VisualTestContext) -> layers::LayerId {
    let warning = cx
        .update(|window, cx| {
            let mark = focus::Mark::take(cx);
            crate::terminal::tunnels::ask_consent(&mark, window, cx)
        })
        .expect("the tunnel warning opened");
    settle(cx);
    assert!(cx.update(|window, cx| layers::top_is_above_approval_region(window, cx)));
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    warning
}

/// The shortcut must not reach behind the trust decision, even if another layer covers the warning.
/// A visible part of the card beside the warning still accepts clicks without taking focus.
/// If focus lands on the card anyway, restricted Tab must go to the warning's scroll stop in
/// either direction. Only Option-Tab reaches the warning's ordinary buttons in this mode.
#[gpui::test]
fn the_approval_shortcut_stops_at_the_tunnel_warning(cx: &mut TestAppContext) {
    let (mut helm, cx) = interrupted_window(cx);
    let first = stop("first", "box");
    let expected = first.session.id.clone();
    push(&mut helm, &[first], &[]);
    settle(cx);
    keys(cx, FOCUS_APPROVAL_CHORD);
    on_copy_id(cx, "first");
    let copy = test_support::focused_handle(cx);
    keys(cx, "escape");
    assert_eq!(focused_id(cx).as_deref(), Some("session-card-restart"));
    let warning = raise_warning(cx);
    let cancel = test_support::focused_handle(cx);
    keys(cx, FOCUS_APPROVAL_CHORD);
    assert!(focused(cx, &cancel));
    assert!(cx.update(|_, cx| cx.read_from_clipboard()).is_none());
    click(cx, "approval-first-from-copy");
    assert_eq!(
        cx.update(|_, cx| cx.read_from_clipboard())
            .and_then(|item| item.text()),
        Some(expected)
    );
    assert!(focused(cx, &cancel));
    test_support::follow(
        cx,
        &Rc::new(Cell::new(focus::TabReach::TextFieldsAndPopups)),
    );
    for key in ["tab", "shift-tab"] {
        test_support::request_focus(cx, &copy);
        on_copy_id(cx, "first");
        step_to(cx, key, "prompt-body-stop");
        step_to(cx, key, "prompt-body-stop");
    }
    step_to(cx, "alt-tab", "prompt-cancel");
    step_to(cx, "alt-tab", "prompt-confirm");
    step_to(cx, "alt-shift-tab", "prompt-cancel");
    let save = test_support::handle(cx);
    let (dialog, _, _) = test_support::open_dialog(cx, vec![("save", save.clone())], &save);
    assert!(test_support::is_open(cx, warning) && focused(cx, &save));
    keys(cx, FOCUS_APPROVAL_CHORD);
    assert!(focused(cx, &save));
    assert!(test_support::is_open(cx, warning) && test_support::is_open(cx, dialog));
    assert!(helm.commands().is_empty());
}

/// Neither pressing the shortcut twice nor a round trip through a card's warning should forget
/// where the user was. Escape from the card must still find Restart, distinct from home.
#[gpui::test]
fn cancelling_a_tunnel_warning_preserves_the_way_back_to_the_page(cx: &mut TestAppContext) {
    let (mut helm, cx) = interrupted_window(cx);
    push(&mut helm, &[tunnel_link()], &[]);
    settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("session-card-restart"));
    keys(cx, FOCUS_APPROVAL_CHORD);
    on_copy_id(cx, "a");
    keys(cx, FOCUS_APPROVAL_CHORD);
    on_copy_id(cx, "a");
    raise_warning(cx);
    keys(cx, "enter");
    assert!(!any_open(cx));
    on_copy_id(cx, "a");
    keys(cx, "escape");
    assert_eq!(focused_id(cx).as_deref(), Some("session-card-restart"));
    assert_eq!(expanded(cx).as_deref(), Some("a"));
    assert!(helm.commands().is_empty());
}

/// Escape in Add host denies its request. The keyboard was in the dialog when the card went,
/// so it must go back to the page even if the queue advanced before the reply closed the dialog.
#[gpui::test]
fn denying_in_add_host_returns_to_the_page_even_with_another_card_waiting(cx: &mut TestAppContext) {
    let (mut helm, cx) = interrupted_window(cx);
    for another in [false, true] {
        let requests = [
            host_add("add", "build", "ops@new.example"),
            stop("next", "box"),
        ];
        let waiting = if another {
            &requests[..]
        } else {
            &requests[..1]
        };
        push(&mut helm, waiting, &[]);
        settle(cx);
        assert_eq!(focused_id(cx).as_deref(), Some("session-card-restart"));
        keys(cx, FOCUS_APPROVAL_CHORD);
        on_copy_id(cx, "add");
        test_support::advance(cx, ARM_DELAY);
        tab_to(cx, "approval-add-answer-allow");
        keys(cx, "enter");
        assert!(crate::hosts::add::tests::destination_focused(cx));
        keys(cx, "escape");
        let (command, body) = one_command(&mut helm, Method::Post, "/api/approvals/add");
        assert_eq!(body, json!({"answer":"deny"}));
        assert!(any_open(cx));
        push(&mut helm, &waiting[1..], &["add"]);
        settle(cx);
        assert!(any_open(cx));
        assert_eq!(expanded(cx).as_deref(), another.then_some("next"));
        helm.reply(command, 204, None);
        settle(cx);
        assert!(!any_open(cx));
        assert_eq!(focused_id(cx).as_deref(), Some("session-card-restart"));
    }
}

// ---- Scrolling and pressing the cards ------------------------------------------------------------------------------

/// A region that scrolls as a whole (R-AVDHZ) starts at its top, whatever the user scrolled when it last had to. A card
/// that opens can be the one that makes it scroll, and with the old place kept, the top of the card and the Copy ID that
/// has just taken focus would be out of view (R-613A0). Specified: in a 48 pixel high window a wheel moves the heading
/// up; after the window was tall for a while, the same short window shows the heading where it was at first.
#[gpui::test]
fn a_region_that_scrolls_again_starts_at_its_top(cx: &mut TestAppContext) {
    let (_helm, cx, _terminal) = open(cx, &[stop("a", "box")]);
    let resize = |cx: &mut VisualTestContext, height: f32| {
        cx.simulate_resize(size(px(1200.), px(height)));
        settle(cx);
    };
    let heading = |cx: &mut VisualTestContext| drawn_at(&frame(cx), "approval-a-heading");
    resize(cx, 48.);
    let first = heading(cx);
    let region = drawn_at(&frame(cx), "approval-region");
    wheel(cx, region, px(2000.));
    assert!(
        heading(cx).top() < first.top() - px(1.),
        "premise: the wheel scrolled the region"
    );
    resize(cx, 900.);
    resize(cx, 48.);
    assert!(
        same_place(heading(cx), first),
        "the region starts at its top again"
    );
}

/// In a window so short that the region scrolls as a whole (R-AVDHZ), the headers lie below the card, so the control
/// that takes focus when one is chosen can be above what shows, and a keyboard user would not see where they are
/// (R-613A0, R-4XB1H). The focus module can't scroll to it at once, because no frame has drawn it yet (R-RQADB).
///
/// Specified, with three stop requests waiting, in a 1200 by 48 window: Tab to the last header scrolls the first card's
/// Copy ID out of view; Enter opens the header's card and its Copy ID holds focus and is inside the region.
#[gpui::test]
fn in_a_tiny_window_a_chosen_header_scrolls_to_the_focused_control(cx: &mut TestAppContext) {
    let (_helm, cx, _terminal) = open(
        cx,
        &[
            stop("first", "box"),
            stop("second", "laptop"),
            stop("third", "box"),
        ],
    );
    cx.simulate_resize(size(px(1200.), px(48.)));
    settle(cx);
    tab_to(cx, "approval-third-waiting");
    let nodes = frame(cx);
    let region = drawn_at(&nodes, "approval-region");
    assert!(
        drawn_at(&nodes, "approval-first-from-copy").bottom() < region.top(),
        "premise: the open card's Copy ID is scrolled out of view"
    );
    keys(cx, "enter");
    settle(cx);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("approval-third-from-copy"),
        "premise: focus moved to the card that opened"
    );
    let nodes = frame(cx);
    let copy_id = drawn_at(&nodes, "approval-third-from-copy");
    let region = drawn_at(&nodes, "approval-region");
    assert!(
        inside(region, copy_id),
        "the focused control is in view: {copy_id:?} in {region:?}"
    );
}

/// Keep the body short for tests that need the entire request visible in a small window. A preapproved link
/// offers no lasting permission, so it has no grant explanation to wrap.
fn short_request(id: &str) -> PendingApproval {
    PendingApproval {
        action: ApprovalAction::OpenUrl {
            url: "https://example.com/".into(),
            local_network: false,
            preapproved: true,
            tunnel_available: false,
        },
        ..stop(id, "box")
    }
}

/// The other half of the test above: a card that jumps for no reason loses the user's place, and moving focus scrolls
/// by the least distance, so not at all when the control already shows (R-4XB1H).
///
/// Specified, in a window short enough that the region scrolls as a whole but tall enough for a card and one header,
/// with the late-answer notice up and several requests waiting: with the region scrolled a little and both the first
/// header and Copy ID in view, Enter on that header leaves the new card's Copy ID where the old one's was.
#[gpui::test]
fn a_chosen_header_scrolls_nothing_when_the_focused_control_shows(cx: &mut TestAppContext) {
    let queue: Vec<_> = ["a", "b", "c", "d", "e"]
        .into_iter()
        .map(short_request)
        .collect();
    let (_helm, cx, window) = queued_with_the_late_notice(cx, &queue, 1200., 268.);
    let unscrolled = drawn_at(&frame(cx), "approval-a-from-copy");
    tab_to(cx, "approval-b-waiting");
    let nodes = frame(cx);
    let region = drawn_at(&nodes, "approval-region");
    let before = drawn_at(&nodes, "approval-a-from-copy");
    assert!(
        overflow_below(&nodes, "approval-region") > px(0.) && inside(window, region),
        "premise: the region scrolls as a whole: {region:?}, {:?}",
        overflow_below(&nodes, "approval-region")
    );
    assert!(
        before.top() < unscrolled.top() - px(1.)
            && before.top() >= region.top() + crate::focus::REVEAL_MARGIN
            && inside(region, before),
        "premise: Tab scrolled the region a little and left Copy ID in view: {unscrolled:?}, then {before:?} in {region:?}"
    );
    keys(cx, "enter");
    settle(cx);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("approval-b-from-copy"),
        "premise: focus moved to the card that opened"
    );
    let after = drawn_at(&frame(cx), "approval-b-from-copy");
    assert!(
        same_place(before, after),
        "nothing scrolled: {before:?}, then {after:?}"
    );
}

// ---- Presses and focus -----------------------------------------------------------------------------------------------

/// A create request `a` whose card has each kind of scrolling text a press could focus: a folder too long for its line,
/// and a command and a prompt too long for their boxes. It also has the From line's Copy button and the answers. The one
/// other Copy button, beside a session's ID, is only on cards about an existing session, such as [`stop`]'s.
fn everything_pressable() -> PendingApproval {
    let prompt: Vec<String> = (1..=20).map(|line| format!("Line {line}")).collect();
    let mut approval = create_with_prompt(
        "a",
        &format!("/srv/{}", "nested-folder/".repeat(12)),
        &prompt.join("\n"),
    );
    let ApprovalAction::LaunchWithPrompt { launch, .. } = &mut approval.action else {
        unreachable!("create_with_prompt makes a launch with a prompt");
    };
    // Without its resume command, so that the card's two boxes are the command and the message.
    let SessionLaunch::Command(mut command) = long_command() else {
        unreachable!("long_command is a command launch");
    };
    command.resume = None;
    *launch = SessionLaunch::Command(command);
    approval
}

/// Like [`click`], press a presented control. Use the driver's record because a scroll stop has no
/// debug selector and some answer ids are built from the request under test.
fn click_drawn(cx: &mut VisualTestContext, id: &str) {
    test_support::show_next_frame(cx);
    let at = drawn_at(&frame(cx), id).center();
    cx.simulate_click(at, Modifiers::none());
    settle(cx);
}

/// Press Tab until the element drawn as `id` holds focus; fails if it never does. Bounded well above the number of
/// stops on a card.
pub(crate) fn tab_to(cx: &mut VisualTestContext, id: &str) {
    for _ in 0..30 {
        if focused_id(cx).as_deref() == Some(id) {
            return;
        }
        keys(cx, "tab");
    }
    panic!("Tab never reached {id}");
}

/// A card going away used to put focus on the nearest control underneath, which could be Delete. Even with safe
/// return, a mouse answer must leave the keyboard where the user put it (R-EN4P4). A move away and back would
/// still interrupt someone typing, so check focus while each control the pointer can press is still on screen.
///
/// Specified, where a click focuses controls: with a first request whose folder, command and message overflow, a second
/// one waiting and the late-answer notice up, a click on the overflowing folder, on each scrolling box, on the card's
/// Copy ID, on its bare heading, on the notice's Dismiss, on the waiting header, and then on the session ID's Copy
/// button and the answer of the card that opens leaves focus where it was; so does each of the cards going. It holds
/// with focus in the stand-in terminal and no dialog, and with focus on the first of two controls of an open dialog.
///
/// Focus also stays put when a click misses, so the test checks that the scrolling text is in view where it clicks.
#[gpui::test]
fn a_press_on_a_card_leaves_the_keyboard_where_it_was(cx: &mut TestAppContext) {
    let both = [everything_pressable(), stop("b", "other")];
    let (mut helm, cx, terminal) = open(cx, &both);
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));

    for over_dialog in [false, true] {
        let held = if over_dialog {
            let (cancel, delete) = (test_support::handle(cx), test_support::handle(cx));
            test_support::open_dialog(
                cx,
                vec![("cancel", cancel.clone()), ("delete", delete)],
                &cancel,
            );
            push(&mut helm, &both, &[]);
            cancel
        } else {
            terminal.clone()
        };
        cx.update(|_, cx| notices::post(Notice::LateAnswer { always: false }, cx));
        settle(cx);
        cx.executor().advance_clock(ARM_DELAY);
        settle(cx);
        assert!(
            focused(cx, &held),
            "premise: focus is off the card, over a dialog: {over_dialog}"
        );
        let nodes = frame(cx);
        for (scrolls, of) in [
            ("approval-a-fact-folder", "Folder"),
            ("approval-a-box-0", "Command"),
            ("approval-a-box-1", "Initial prompt"),
        ] {
            assert!(
                more(&nodes, &format!("{scrolls}-more"), of).is_some(),
                "premise: {scrolls} has more than it shows, so it is a scroll stop"
            );
            assert!(
                drawn_at(&nodes, "approval-a-body").contains(&drawn_at(&nodes, scrolls).center()),
                "premise: the middle of {scrolls} is in view, so the click below reaches it"
            );
        }
        for pressed in [
            "approval-a-fact-folder",
            "approval-a-box-0",
            "approval-a-box-1",
            "approval-a-from-copy",
            "approval-a-heading",
            "approval-late-dismiss",
            "approval-b-waiting",
        ] {
            click_drawn(cx, pressed);
            assert!(
                focused(cx, &held),
                "a click on {pressed} moved focus to {:?}, over a dialog: {over_dialog}",
                focused_id(cx)
            );
        }
        assert_eq!(
            expanded(cx).as_deref(),
            Some("b"),
            "premise: the click on the waiting header chose it"
        );
        click_drawn(cx, "approval-b-fact-session id-copy");
        assert!(
            focused(cx, &held),
            "a click on the session ID's Copy button moved focus to {:?}, over a dialog: {over_dialog}",
            focused_id(cx)
        );
        cx.executor().advance_clock(ARM_DELAY);
        settle(cx);
        click(cx, "approval-b-answer-deny");
        let (command, body) = one_command(&mut helm, Method::Post, "/api/approvals/b");
        assert_eq!(body, json!({ "answer": "deny" }), "the click answered");
        assert!(focused(cx, &held), "and moved no focus");
        // As the helm does: the request goes before the reply to the answer that ended it.
        push(&mut helm, &[], &["a", "b"]);
        helm.reply(command, 204, None);
        settle(cx);
        assert!(!drawn(cx), "premise: the cards are gone");
        assert!(focused(cx, &held), "the cards going moved no focus either");
    }
}

/// Why this matters: leaving focus alone on a press must not take a card's controls out of the keyboard's reach (every
/// control and scrolling region is a tab stop: R-MC09V, R-A06TZ), or a keyboard user could neither read a long command
/// nor answer. Specified, on Linux's click rule and with no dialog: Tab reaches the message's box, where Page Down
/// scrolls its text; Tab reaches Deny, where Enter answers; and on a new card Space on Deny answers too.
#[gpui::test]
fn a_card_still_scrolls_and_answers_from_the_keyboard(cx: &mut TestAppContext) {
    let (mut helm, cx, _terminal) = open(cx, &[everything_pressable()]);
    tab_to(cx, "approval-a-box-1");
    let before = rows_out_of_view(&frame(cx), "approval-a-box-1");
    keys(cx, "pagedown");
    let after = rows_out_of_view(&frame(cx), "approval-a-box-1");
    assert!(
        after < before,
        "Page Down scrolled the box: {before} lines below the fold, then {after}"
    );

    tab_to(cx, "approval-a-answer-deny");
    keys(cx, "enter");
    let (_, body) = one_command(&mut helm, Method::Post, "/api/approvals/a");
    assert_eq!(body, json!({ "answer": "deny" }), "Enter answered");

    push(&mut helm, &[stop("b", "box")], &["a"]);
    settle(cx);
    cx.executor().advance_clock(ARM_DELAY);
    settle(cx);
    tab_to(cx, "approval-b-answer-deny");
    keys(cx, "space");
    let (_, body) = one_command(&mut helm, Method::Post, "/api/approvals/b");
    assert_eq!(body, json!({ "answer": "deny" }), "Space answered");
}

/// Add host refuses to open over another dialog, but Replace asks inline. A click can therefore
/// leave Replace focused underneath. Denying the request must send the keyboard home (R-BTVHC).
#[gpui::test]
fn denying_add_host_over_replace_returns_home(cx: &mut TestAppContext) {
    let (mut helm, cx) = interrupted_window(cx);
    keys(cx, "tab enter");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    push(
        &mut helm,
        &[host_add("add", "build", "ops@new.example")],
        &[],
    );
    settle(cx);
    test_support::advance(cx, ARM_DELAY);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    assert!(!any_open(cx));
    click(cx, "approval-add-answer-allow");
    assert!(crate::hosts::add::tests::destination_focused(cx));
    keys(cx, "escape");
    let (command, body) = one_command(&mut helm, Method::Post, "/api/approvals/add");
    assert_eq!(body, json!({"answer": "deny"}));
    helm.reply(command, 204, None);
    settle(cx);
    assert!(!any_open(cx));
    assert!(test_support::drawn(cx, "prompt-confirm"));
    assert_eq!(focused_id(cx).as_deref(), Some("session-interrupted-card"));
}

/// Why this matters: the Add host dialog a card opens names the control in use as where focus returns, and since a click
/// no longer focuses the card's button, that has to be where the user came from and not a card that may be gone
/// (R-EN4P4, R-DK175). Specified, where a click focuses controls: with focus in the stand-in terminal, a click on an
/// agent's host add opens the dialog; Escape answers Deny, and once the helm took it the dialog is gone and focus is
/// back in the terminal.
#[gpui::test]
fn add_host_opened_with_a_click_returns_focus_to_where_it_was(cx: &mut TestAppContext) {
    let mut add = stop("add-1", "build");
    add.action = ApprovalAction::HostAdd {
        destination: "ops@new.example".to_owned(),
        alias: Some("newbox".to_owned()),
        tailscale: false,
    };
    let (mut helm, cx, terminal) = open(cx, &[add]);
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
    click(cx, "approval-add-1-answer-allow");
    assert!(any_open(cx), "premise: the click opened Add host");
    assert!(
        !focused(cx, &terminal),
        "premise: the dialog took the keyboard"
    );
    keys(cx, "escape");
    let (command, body) = one_command(&mut helm, Method::Post, "/api/approvals/add-1");
    assert_eq!(body, json!({ "answer": "deny" }));
    helm.reply(command, 204, None);
    settle(cx);
    assert!(!any_open(cx), "premise: the dialog closed");
    assert!(focused(cx, &terminal), "focus is back where it was");
}

// ---- The pause when the answers move --------------------------------------------------------------------------------

/// Check that Deny on `id`'s card, which `change` has just moved or resized, is paused: a press sends nothing until
/// [`ARM_DELAY`] has passed, and then it sends the Deny. Returns the sent command, unanswered.
fn paused_then_denied(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    id: &str,
    change: &str,
) -> u64 {
    let deny = format!("approval-{id}-answer-deny");
    click_drawn(cx, &deny);
    assert!(
        helm.commands().is_empty(),
        "{change}: a press right after it sends nothing"
    );
    cx.executor().advance_clock(ARM_DELAY);
    settle(cx);
    click_drawn(cx, &deny);
    let (command, body) = one_command(helm, Method::Post, &format!("/api/approvals/{id}"));
    assert_eq!(
        body,
        json!({ "answer": "deny" }),
        "{change}: then it answers"
    );
    command
}

/// Moving the card interrupts a press on Allow. Once the pause ends, releasing a press that began in
/// the empty band must not approve the request. Only a new click on the answer may stop the session.
#[gpui::test]
fn a_moved_approval_needs_a_fresh_press_after_the_pause(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open(cx, &[live_stop(None, Some(0), false)]);
    let allow = "approval-a-answer-allow";
    let left = gpui::MouseButton::Left;
    let plain = Modifiers::none();
    test_support::show_next_frame(cx);
    assert!(answers_presses(cx, allow));
    let before = drawn_at(&frame(cx), allow).center();
    cx.simulate_mouse_down(before, left, plain);
    band(cx, px(24.));
    assert!(!answers_presses(cx, allow));
    cx.simulate_mouse_up(before, left, plain);
    test_support::advance(cx, ARM_DELAY);
    test_support::show_next_frame(cx);
    assert!(answers_presses(cx, allow));
    let after = drawn_at(&frame(cx), allow).center();
    assert!(after.y > before.y, "the card moved down");
    cx.simulate_mouse_down(point(px(5.), px(5.)), left, plain);
    cx.simulate_mouse_up(after, left, plain);
    settle(cx);
    assert!(
        helm.commands().is_empty(),
        "a release alone approved the stop"
    );

    click_drawn(cx, allow);
    let (_, body) = one_command(&mut helm, Method::Post, "/api/approvals/a");
    assert_eq!(
        body,
        json!({"answer": "allow", "stop_guard": StopGuard::NoOpenTabs})
    );
}

/// Why this matters (R-6DGH0): a click aimed at one answer takes a moment to arrive, and if the card moves in that
/// moment it lands on another answer, which can approve what the user meant to refuse. The region doesn't know what can
/// move a card, so the pause has to follow the buttons themselves, whatever the cause.
///
/// Specified, each time with the answers armed: a line appearing above the pane, which moves the card down; the helm's
/// refusal of an answer, whose line makes the card taller; and a narrower window, in which a launch's heading takes
/// another line. After each one Deny has moved, a press on it sends nothing, and 700 ms later the same press sends the
/// Deny.
#[gpui::test]
fn the_answers_pause_when_the_card_moves(cx: &mut TestAppContext) {
    let (mut helm, cx, _terminal) = open(cx, &[stop("a", "box")]);
    let deny = |cx: &mut VisualTestContext, id: &str| {
        drawn_at(&frame(cx), &format!("approval-{id}-answer-deny"))
    };
    let armed = |cx: &mut VisualTestContext, id: &str| {
        assert!(
            answers_presses(cx, &format!("approval-{id}-answer-deny")),
            "premise: the answers of {id} are armed"
        );
    };

    armed(cx, "a");
    let before = deny(cx, "a");
    band(cx, px(24.));
    assert_eq!(
        deny(cx, "a").top() - before.top(),
        px(24.),
        "premise: the line above moved the card"
    );
    let command = paused_then_denied(&mut helm, cx, "a", "a line above the pane");

    let before = deny(cx, "a");
    helm.reply(command, 409, Some(json!("refused for a test")));
    settle(cx);
    assert!(
        deny(cx, "a").top() > before.top() + px(1.),
        "premise: the refusal's line made the card taller"
    );
    let command = paused_then_denied(&mut helm, cx, "a", "a refusal line");
    let mut launch = every_kind()
        .into_iter()
        .find(|approval| approval.id == "launch")
        .expect("the fixtures hold a launch");
    // The launch with the longest heading: one line in the wide window, more in the narrow one.
    let ApprovalAction::Launch { verb, .. } = &mut launch.action else {
        unreachable!("the fixture named launch is a plain launch");
    };
    *verb = LaunchVerb::SpawnInherited;
    push(&mut helm, &[launch], &["a"]);
    helm.reply(command, 204, None);
    settle(cx);
    cx.executor().advance_clock(ARM_DELAY);
    settle(cx);

    armed(cx, "launch");
    let heading = drawn_at(&frame(cx), "approval-launch-heading").size.height;
    cx.simulate_resize(size(px(340.), px(900.)));
    settle(cx);
    assert!(
        drawn_at(&frame(cx), "approval-launch-heading").size.height > heading + px(1.),
        "premise: the heading takes another line in the narrow window"
    );
    paused_then_denied(&mut helm, cx, "launch", "a heading on another line");
}

/// Why this matters (R-4VRJV): while a card is still moving, the pause of its first move must not run out and arm the
/// buttons under a click that was aimed before the last one. Specified: 400 ms after a first move a second one follows;
/// 699 ms after that the answers are still paused, though the first move's pause would have ended long ago; 1 ms later
/// they answer.
#[gpui::test]
fn a_second_move_starts_the_pause_again(cx: &mut TestAppContext) {
    let (_helm, cx, _terminal) = open(cx, &[stop("a", "box")]);
    let deny = "approval-a-answer-deny";
    assert!(answers_presses(cx, deny), "premise: armed");
    band(cx, px(24.));
    assert!(!answers_presses(cx, deny), "the first move paused them");
    cx.executor().advance_clock(Duration::from_millis(400));
    settle(cx);
    band(cx, px(48.));
    cx.executor().advance_clock(Duration::from_millis(699));
    settle(cx);
    assert!(
        !answers_presses(cx, deny),
        "only the second move's pause counts"
    );
    cx.executor().advance_clock(Duration::from_millis(1));
    settle(cx);
    assert!(answers_presses(cx, deny), "700 ms after the last move");
}

/// Why this matters: a pause without a reason makes the user wait for buttons that stood still, and one that started
/// itself again on every frame would never let a card be answered. The line directly above the buttons is the likely
/// mistake, since it changes as the user reads down the card and is part of what holds the buttons; it keeps its height
/// (R-ZGZWJ), so its words must not count.
///
/// Specified, with a card whose body goes on below: drawing the window again leaves the answers armed; so does reading
/// to the end, after which the line above the buttons is blank, and going back to the top, where its words return.
#[gpui::test]
fn the_answers_stay_armed_while_they_stand_still(cx: &mut TestAppContext) {
    let (_helm, cx, _terminal) = open(cx, &[everything_pressable()]);
    cx.simulate_resize(size(px(1200.), px(420.)));
    settle(cx);
    cx.executor().advance_clock(ARM_DELAY);
    settle(cx);
    let deny = "approval-a-answer-deny";
    let words = |cx: &mut VisualTestContext| more(&frame(cx), "approval-a-more", "Request");
    let place = drawn_at(&frame(cx), deny);
    assert!(answers_presses(cx, deny), "premise: armed");
    assert!(words(cx).is_some(), "premise: the body goes on below");

    cx.update(|window, _| window.refresh());
    settle(cx);
    assert!(answers_presses(cx, deny), "a redraw starts no pause");

    let body = drawn_at(&frame(cx), "approval-a-body");
    for (by, blank) in [(px(10_000.), true), (px(-10_000.), false)] {
        // A box under the pointer takes part of a turn for itself, so one turn may not get there.
        for _ in 0..8 {
            wheel(cx, body, by);
            if words(cx).is_none() == blank {
                break;
            }
        }
        assert_eq!(
            words(cx).is_none(),
            blank,
            "premise: the line above the buttons changed"
        );
        assert_eq!(
            drawn_at(&frame(cx), deny),
            place,
            "premise: Deny stood still"
        );
        assert!(
            answers_presses(cx, deny),
            "the line above the buttons starts no pause, blank: {blank}"
        );
    }
}

/// Why this matters (R-6DGH0): the user's own scrolling of the region must not pause the answers. GPUI draws a scrolled
/// region at a whole device pixel, while a trackpad scrolls by fractions of one. Comparing the bar's place by the exact
/// offset would see it jump by up to a pixel, and keep pausing the answers of a user who scrolls to reach them.
///
/// Specified, on a screen with one device pixel per logical one, where the difference is largest: with the region of a
/// very short window scrolled by 10.4 pixels when the next card opens, a further turn of 10.2 pixels moves Deny by 11
/// and leaves the answers armed.
#[gpui::test]
fn scrolling_the_region_by_part_of_a_pixel_starts_no_pause(cx: &mut TestAppContext) {
    let (mut helm, cx, _terminal) = open(cx, &[stop("a", "box")]);
    cx.simulate_scale_factor_change(1.);
    cx.simulate_resize(size(px(1200.), px(48.)));
    settle(cx);
    let region = drawn_at(&frame(cx), "approval-region");
    wheel(cx, region, px(10.4));
    push(&mut helm, &[stop("b", "box")], &["a"]);
    settle(cx);
    cx.executor().advance_clock(ARM_DELAY);
    settle(cx);

    let deny = "approval-b-answer-deny";
    assert!(answers_presses(cx, deny), "premise: armed");
    let before = drawn_at(&frame(cx), deny).top();
    wheel(cx, region, px(10.2));
    assert_eq!(
        before - drawn_at(&frame(cx), deny).top(),
        px(11.),
        "premise: from 10.4 to 20.6, drawn at 10 and at 21"
    );
    assert!(answers_presses(cx, deny), "scrolling starts no pause");
}

/// Why this matters (R-6DGH0): scrolling the region starts no pause, but a resize that moves it must not pass for that. A
/// region scrolled to its end moves its content by itself when the window gets taller, and that looks like scrolling to
/// anything that asks only the scroll offset.
///
/// Specified: in a very short window, with the region scrolled to its end and the answers armed, making the window 20
/// pixels taller moves Deny down; a press on it sends nothing, and 700 ms later the same press sends the Deny.
#[gpui::test]
fn a_taller_window_pauses_the_answers_of_a_scrolled_region(cx: &mut TestAppContext) {
    let (mut helm, cx, _terminal) = open(cx, &[stop("a", "box")]);
    cx.simulate_resize(size(px(1200.), px(48.)));
    settle(cx);
    cx.executor().advance_clock(ARM_DELAY);
    settle(cx);
    let region = drawn_at(&frame(cx), "approval-region");
    wheel(cx, region, px(2000.));
    let deny = "approval-a-answer-deny";
    assert!(answers_presses(cx, deny), "premise: armed after scrolling");
    let before = drawn_at(&frame(cx), deny).top();

    cx.simulate_resize(size(px(1200.), px(68.)));
    settle(cx);
    assert!(
        drawn_at(&frame(cx), deny).top() > before + px(1.),
        "premise: the taller window moved Deny"
    );
    paused_then_denied(&mut helm, cx, "a", "a taller window");
}

/// Why this matters (R-3YG60): the Add host dialog that an agent's request opens gives the card's answer, so it shares
/// the card's pause, and a card that moves behind it pauses it too. The dialog must come out of that pause by itself, or
/// its Add would stay dead. Specified: with the dialog open from a card and a line appearing above the pane, a press on
/// Add sends nothing; 700 ms later the same press sends the Allow.
#[gpui::test]
fn a_moving_card_pauses_the_add_host_dialog_too(cx: &mut TestAppContext) {
    let mut add = stop("add-1", "build");
    add.action = ApprovalAction::HostAdd {
        destination: "ops@new.example".to_owned(),
        alias: Some("newbox".to_owned()),
        tailscale: false,
    };
    let (mut helm, cx, _terminal) = open(cx, &[add]);
    click(cx, "approval-add-1-answer-allow");
    assert!(any_open(cx), "premise: Allow opened Add host");
    band(cx, px(24.));
    click(cx, "add-host-submit");
    assert!(
        helm.commands().is_empty(),
        "Add is paused with the card behind it"
    );
    cx.executor().advance_clock(ARM_DELAY);
    settle(cx);
    click(cx, "add-host-submit");
    let (_, body) = one_command(&mut helm, Method::Post, "/api/approvals/add-1");
    assert_eq!(body["answer"], json!("allow"));
}

// ---- Why a press or an answer came to nothing -----------------------------------------------------------------------

/// The words on the refusal line of request `id`'s card, without the invisible marks that isolate host text, or `None`
/// when the card draws none.
fn refusal(cx: &mut VisualTestContext, id: &str) -> Option<String> {
    refusal_in(&frame(cx), id)
}

/// [`refusal`] as the user sees it now: in the frame the app drew last by itself, where [`frame`] asks for a new one. For
/// what has to change on screen without anyone asking for a frame. Needs the driver record on, which [`frame`] does.
fn refusal_on_screen(cx: &mut VisualTestContext, id: &str) -> Option<String> {
    settle(cx);
    let nodes = cx.update(|window, _| window.driver_nodes().to_vec());
    assert!(
        bounds_of(&nodes, &format!("approval-{id}-card")).is_some(),
        "premise: the record holds the drawn card"
    );
    refusal_in(&nodes, id)
}

/// The refusal line in `nodes`, for [`refusal`] and [`refusal_on_screen`].
fn refusal_in(nodes: &[DriverNode], id: &str) -> Option<String> {
    let line = format!("approval-{id}-refusal");
    bounds_of(nodes, &line)?;
    Some(
        texts_within(nodes, &line)
            .iter()
            .map(|text| text.text.replace(['\u{2068}', '\u{2069}'], ""))
            .collect(),
    )
}

/// Exercise real card expiry in a main window on either platform. Only the Mac offers this button in production.
pub(crate) fn offer_tunnel(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    cx.update(|window, cx| region::install_offering(TunnelOffer::Offered, window, cx));
    push(helm, &[tunnel_link()], &[]);
    settle(cx);
    cx.executor().advance_clock(ARM_DELAY);
    settle(cx);
}

/// A link whose card offers Tunnel and open when the region is installed with the Mac app's offer.
fn tunnel_link() -> PendingApproval {
    let mut link = stop("a", "box");
    link.action = ApprovalAction::OpenUrl {
        url: "http://127.0.0.1:8080/".into(),
        local_network: true,
        preapproved: false,
        tunnel_available: true,
    };
    link
}

/// Prepare a real Delete question under the card (R-EN4P4). Only the keyboard path visits the card
/// before opening the warning. A click leaves focus on the question's control until the warning takes it.
fn ready_for_tunnel<'a>(
    app: &'a mut TestAppContext,
    requests: &[PendingApproval],
    prior: &str,
    keyboard: bool,
) -> (FakeHelm, &'a mut VisualTestContext, layers::LayerId) {
    const TUNNEL: &str = "approval-a-answer-tunnel-and-open";
    let (helm, cx, terminal) = open_with(app, requests, |window, cx| {
        region::install_offering(TunnelOffer::Offered, window, cx)
    });
    // Find the button before the question traps Tab, then restore focus so the question has a page opener.
    let opener = keyboard.then(|| {
        tab_to(cx, TUNNEL);
        let opener = test_support::focused_handle(cx);
        test_support::request_focus(cx, &terminal);
        assert!(focused(cx, &terminal));
        opener
    });
    let delete = cx
        .update(|window, cx| {
            let mark = focus::Mark::take(cx);
            crate::prompt::ask(
                test_support::question("alpha").link(
                    "Details",
                    "https://example.com/",
                    crate::components::HoverHelp::tooltip("Read the details"),
                ),
                None,
                &mark,
                |_, _, _| panic!("deleted"),
                window,
                cx,
            )
        })
        .expect("Delete opened");
    settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    if prior == "prompt-link" {
        keys(cx, "shift-tab shift-tab");
    }
    assert_eq!(focused_id(cx).as_deref(), Some(prior));
    assert!(answers_presses(cx, TUNNEL));
    if let Some(opener) = opener {
        test_support::request_focus(cx, &opener);
        assert!(focused(cx, &opener));
    }
    (helm, cx, delete)
}

/// Present the warning before the request changes, unlike the early expiry case.
fn tunnel_over_delete<'a>(
    app: &'a mut TestAppContext,
    requests: &[PendingApproval],
    prior: &str,
    keyboard: bool,
) -> (FakeHelm, &'a mut VisualTestContext, layers::LayerId) {
    let (helm, cx, delete) = ready_for_tunnel(app, requests, prior, keyboard);
    if keyboard {
        keys(cx, "enter");
    } else {
        click(cx, "approval-a-answer-tunnel-and-open");
    }
    assert!(cx.update(|window, cx| layers::top_is_above_approval_region(window, cx)));
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert!(test_support::is_open(cx, delete));
    (helm, cx, delete)
}

/// Expire the request before GPUI can draw the warning's focus tree. Its start must return to
/// Cancel, but a deliberate move away from that start must survive the close.
/// If the question is new too, its first frame must put focus on Cancel.
#[gpui::test]
fn tunnel_expiry_before_paint_respects_new_focus(cx: &mut TestAppContext) {
    use farhelm_helm_client::collections::decode_changes;
    for (moved, fresh, expected) in [
        (false, false, "prompt-cancel"),
        (true, false, "prompt-link"),
        (false, true, "prompt-cancel"),
    ] {
        let mut app = cx.new_app();
        let (mut helm, cx, mut delete) =
            ready_for_tunnel(&mut app, &[tunnel_link()], "prompt-link", false);
        let link = test_support::focused_handle(cx);
        keys(cx, "tab tab");
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
        let at = center(cx, "approval-a-answer-tunnel-and-open");
        let gone = decode_changes(CollectionChanges {
            collection: Collection::Approvals,
            meta: meta(&[]),
            upsert: vec![],
            remove: vec!["a".into()],
        })
        .unwrap();
        cx.update(|window, cx| {
            // A new question can open while the armed card is still on screen.
            // Neither the question nor the warning has drawn its Cancel yet.
            if fresh {
                layers::close(delete, window, cx);
                let mark = focus::Mark::take(cx);
                let question = test_support::question("beta");
                let confirm = |_, _: &mut Window, _: &mut gpui::App| panic!("deleted");
                delete = crate::prompt::ask(question, None, &mark, confirm, window, cx).unwrap();
                let question = layers::top_container(window, cx).unwrap();
                assert!(!question.contains_focused(window, cx));
            }
            test_support::click_before_redraw(at, window, cx);
            assert!(layers::top_is_above_approval_region(window, cx));
            let container = layers::top_container(window, cx).unwrap();
            assert!(!container.contains_focused(window, cx));
            if moved {
                focus::force_focus(&link, window, cx);
            }
            let store = crate::session::current_store(cx).unwrap();
            store.update(cx, |store, cx| store.apply(&gone, cx));
        });
        settle(cx);
        check_delete_return(cx, delete, expected);
        assert!(helm.commands().is_empty());
    }
}

/// The warning and the underlying question both have a Cancel button. Check which question is left
/// and what the next Enter actually does after the redraw.
fn check_delete_return(cx: &mut VisualTestContext, delete: layers::LayerId, expected: &str) {
    test_support::show_next_frame(cx);
    assert!(!cx.update(|window, cx| layers::above_approval_region_open(window, cx)));
    assert!(test_support::is_open(cx, delete));
    assert_eq!(focused_id(cx).as_deref(), Some(expected));
    if expected == "prompt-cancel" {
        keys(cx, "enter");
        assert!(!any_open(cx));
    }
}

/// Expiry closes the warning without waiting for an answer. An Enter meant for its Cancel must never
/// land on Delete underneath. A harmless prior link gets focus back, even with another request waiting.
#[gpui::test]
fn an_expiring_tunnel_warning_returns_to_cancel_over_delete(cx: &mut TestAppContext) {
    for (prior, expected, next, keyboard) in [
        ("prompt-confirm", "prompt-cancel", false, true),
        ("prompt-confirm", "prompt-cancel", true, true),
        ("prompt-link", "prompt-link", false, true),
        ("prompt-link", "prompt-link", true, true),
        ("prompt-confirm", "prompt-cancel", false, false),
    ] {
        let mut app = cx.new_app();
        let mut requests = vec![tunnel_link()];
        if next {
            requests.push(stop("b", "box"));
        }
        let (mut helm, cx, delete) = tunnel_over_delete(&mut app, &requests, prior, keyboard);
        // A return to a still-drawn opener on the way out of the warning isn't a keyboard
        // answer. Even with another Copy ID drawn, the confirmation must get focus back.
        push(&mut helm, &requests[1..], &["a"]);
        settle(cx);
        assert_eq!(expanded(cx).as_deref(), next.then_some("b"));
        assert_eq!(drawn(cx), next);
        check_delete_return(cx, delete, expected);
        assert!(
            helm.commands().is_empty(),
            "expiry grants no consent and sends no answer"
        );
    }
}

/// A second Enter after Cancel or while Allow finishes saving can be just as destructive as one at
/// expiry. Return to a safe control in the question even if the card is still there to take focus.
#[gpui::test]
fn a_card_warning_returns_safely_while_its_opener_survives(cx: &mut TestAppContext) {
    for (prior, expected, keyboard) in [
        ("prompt-confirm", "prompt-cancel", false),
        ("prompt-confirm", "prompt-cancel", true),
        ("prompt-link", "prompt-link", false),
        ("prompt-link", "prompt-link", true),
    ] {
        let mut app = cx.new_app();
        let (mut helm, cx, delete) =
            tunnel_over_delete(&mut app, &[tunnel_link()], prior, keyboard);
        keys(cx, "enter");
        assert_eq!(expanded(cx).as_deref(), Some("a"));
        check_delete_return(cx, delete, expected);
        assert!(helm.commands().is_empty(), "Cancel sent no answer");
    }

    let (mut helm, cx, delete) = tunnel_over_delete(cx, &[tunnel_link()], "prompt-confirm", false);
    step_to(cx, "tab", "prompt-confirm");
    let allow = test_support::focused_handle(cx);
    keys(cx, "enter");
    let (save, _) = one_command(&mut helm, Method::Put, "/api/preferences");
    // The keyboard is still in the warning for an entire frame while consent is being saved.
    test_support::show_next_frame(cx);
    assert!(focused(cx, &allow));
    assert!(cx.update(|window, cx| layers::top_is_above_approval_region(window, cx)));
    assert!(test_support::is_open(cx, delete));
    helm.reply(save, 204, None);
    settle(cx);
    let (_, answer) = one_command(&mut helm, Method::Post, "/api/approvals/a");
    assert_eq!(answer, json!({ "answer": "tunnel_and_open" }));
    assert_eq!(expanded(cx).as_deref(), Some("a"));
    check_delete_return(cx, delete, "prompt-cancel");
}

/// "Another tunnel action is already in progress" is about an open tunnel warning and has to go away with it. The line
/// used to stay until the next press on the card: false after Cancel, and after Allow it hid the helm's reason for
/// refusing the answer, so the user saw neither the page nor why it did not open.
///
/// Specified, on a link card that offers Tunnel and open, through its button: a second press while the warning is up
/// draws the line; Cancel in the warning removes it, and Settings' warning opening afterwards does not bring it back.
/// With the line drawn again, Allow in the warning removes it, and when the helm then refuses the answer, the helm's
/// words are on the card. The line has to go in the frame that closing the warning draws, since nothing else would
/// draw one.
#[gpui::test]
fn the_tunnel_line_goes_with_its_warning_and_hides_no_refusal(cx: &mut TestAppContext) {
    const BUSY: &str = "Another tunnel action is already in progress";
    let (mut helm, cx, _terminal) = open_with(cx, &[tunnel_link()], |window, cx| {
        region::install_offering(TunnelOffer::Offered, window, cx)
    });
    let press_twice = |cx: &mut VisualTestContext| {
        click(cx, "approval-a-answer-tunnel-and-open");
        assert!(any_open(cx), "premise: the first press asks the warning");
        assert_eq!(refusal(cx, "a"), None);
        click(cx, "approval-a-answer-tunnel-and-open");
        assert_eq!(refusal(cx, "a").as_deref(), Some(BUSY));
    };

    press_twice(cx);
    click(cx, "prompt-cancel");
    assert!(!any_open(cx), "premise: Cancel closed the warning");
    assert_eq!(
        refusal_on_screen(cx, "a"),
        None,
        "the line went with the warning"
    );
    let settings = cx.update(|window, cx| {
        let mark = crate::focus::Mark::take(cx);
        crate::terminal::tunnels::ask_consent(&mark, window, cx)
    });
    settle(cx);
    assert!(settings.is_some(), "premise: Settings' warning is up");
    assert_eq!(
        refusal(cx, "a"),
        None,
        "another warning does not bring it back"
    );
    click(cx, "prompt-cancel");
    // The card moved while the line was on it, which paused its answers.
    cx.executor().advance_clock(ARM_DELAY);
    settle(cx);

    press_twice(cx);
    click(cx, "prompt-confirm");
    let (save, _) = one_command(&mut helm, Method::Put, "/api/preferences");
    helm.reply(save, 204, None);
    assert_eq!(
        refusal_on_screen(cx, "a"),
        None,
        "the line went with the warning"
    );
    let (answer, body) = one_command(&mut helm, Method::Post, "/api/approvals/a");
    assert_eq!(body, json!({ "answer": "tunnel_and_open" }));
    helm.reply(answer, 409, Some(json!("the tunnel could not be opened")));
    settle(cx);
    assert_eq!(
        refusal(cx, "a").as_deref(),
        Some("the tunnel could not be opened")
    );
}

/// Where the refusal line of request `id`'s card is drawn, and the visible part of the card's text around it.
fn refusal_and_body(cx: &mut VisualTestContext, id: &str) -> (Bounds<Pixels>, Bounds<Pixels>) {
    let nodes = frame(cx);
    (
        drawn_at(&nodes, &format!("approval-{id}-refusal")),
        drawn_at(&nodes, &format!("approval-{id}-body")),
    )
}

/// Scroll the open card's text back to its top with the wheel, past whatever boxes take part of a turn for themselves.
fn scroll_body_to_top(cx: &mut VisualTestContext, id: &str) {
    let id = format!("approval-{id}-body");
    for _ in 0..8 {
        let nodes = frame(cx);
        let at = nodes
            .iter()
            .position(|node| node.element_id.as_deref() == Some(id.as_str()))
            .expect("the body is drawn");
        let body = nodes[at].bounds;
        let first = nodes
            .iter()
            .find(|node| node.parent == Some(at))
            .expect("the body has children");
        if first.bounds.top() > body.top() - px(1.) {
            return;
        }
        // At its left edge: a tunnel warning covers the middle of the window, over the card.
        let edge = Bounds::new(body.origin, size(px(8.), body.size.height));
        wheel(cx, edge, px(-10_000.));
    }
    panic!("the body never reached its top");
}

/// R-ZGZWJ, R-J5RH7: when the helm refuses an answer, the card stays and says why. On a long card the reason was drawn
/// below the visible part of the text, so the user saw the buttons go busy and come back, and no reason. Showing it
/// must not take the card from a user who then scrolls up to read the request again.
///
/// Specified, for the launch with a wrapper and a first message in a 960 by 500 window, where the card's text overflows:
/// a refused Deny brings the whole reason into view, directly above what is pinned with the answers; after a wheel back
/// to the top it stays out of view over later frames; and a second Deny refused in the same words brings it back.
#[gpui::test]
fn a_refusal_comes_into_view_once(cx: &mut TestAppContext) {
    let wrapper = every_kind()
        .into_iter()
        .find(|approval| approval.id == "launch-with-agent-wrapper")
        .expect("the fixtures hold a wrapper launch");
    let id = wrapper.id.clone();
    let (mut helm, cx, _terminal) = open(cx, &[wrapper]);
    cx.simulate_resize(size(px(960.), px(500.)));
    settle(cx);
    assert!(
        overflow_below(&frame(cx), &format!("approval-{id}-body")) > px(20.),
        "premise: the card's text overflows"
    );
    let mut refuse = |cx: &mut VisualTestContext| {
        cx.executor().advance_clock(ARM_DELAY);
        settle(cx);
        click_drawn(cx, &format!("approval-{id}-answer-deny"));
        let (answer, _) = one_command(&mut helm, Method::Post, &format!("/api/approvals/{id}"));
        assert_eq!(refusal(cx, &id), None, "premise: no reason while it is out");
        helm.reply(answer, 409, Some(json!("refused for a test")));
        settle(cx);
        let (reason, body) = refusal_and_body(cx, &id);
        assert!(
            inside(body, reason),
            "the reason is in view: {reason:?} in {body:?}"
        );
        assert!(
            body.bottom() - reason.bottom() < px(1.),
            "it is the last of the card's text: {reason:?} in {body:?}"
        );
    };

    refuse(cx);
    scroll_body_to_top(cx, &id);
    for _ in 0..3 {
        let (reason, body) = refusal_and_body(cx, &id);
        assert!(
            reason.top() >= body.bottom(),
            "it stays scrolled away: {reason:?} below {body:?}"
        );
    }
    refuse(cx);
}

/// The other ways a reason comes back (R-ZGZWJ). A press the app itself refuses at once repeats the words that are on the
/// card already, and no frame between the two draws the card without them, so the press has to count as a new refusal.
/// An answer the tunnel warning sends comes with no press on the card, so there the frame without a refusal has to count.
///
/// Specified, on a link card that offers Tunnel and open, in a window where its text overflows, with the tunnel warning
/// up: a press on Tunnel and open brings "Another tunnel action is already in progress" into view, and after a wheel
/// back to the top the same press brings it into view again. After another wheel back to the top, Allow in the warning
/// sends the answer without a press on the card, and the helm's reason for refusing it comes into view too.
#[gpui::test]
fn a_later_refusal_on_the_same_card_comes_into_view_too(cx: &mut TestAppContext) {
    let mut link = stop("a", "box");
    link.action = ApprovalAction::OpenUrl {
        url: format!("http://127.0.0.1:8080/{}", "path/".repeat(200)),
        local_network: true,
        preapproved: false,
        tunnel_available: true,
    };
    let (mut helm, cx, _terminal) = open_with(cx, &[link], |window, cx| {
        region::install_offering(TunnelOffer::Offered, window, cx)
    });
    cx.simulate_resize(size(px(960.), px(330.)));
    settle(cx);
    let nodes = frame(cx);
    assert!(
        overflow_below(&nodes, "approval-a-body") > px(20.)
            && overflow_below(&nodes, "approval-region") < px(1.),
        "premise: the card's text overflows, and not the region: {:?}, {:?}",
        overflow_below(&nodes, "approval-a-body"),
        overflow_below(&nodes, "approval-region")
    );
    let press = |cx: &mut VisualTestContext| {
        cx.executor().advance_clock(ARM_DELAY);
        settle(cx);
        click(cx, "approval-a-answer-tunnel-and-open");
    };
    press(cx);
    assert!(any_open(cx), "premise: the first press asks the warning");
    for round in ["the first refusal", "the same refusal again"] {
        press(cx);
        assert!(refusal(cx, "a").is_some(), "premise: {round} is drawn");
        let (reason, body) = refusal_and_body(cx, "a");
        assert!(
            inside(body, reason),
            "{round} is in view: {reason:?} in {body:?}"
        );
        scroll_body_to_top(cx, "a");
        let (reason, body) = refusal_and_body(cx, "a");
        assert!(
            reason.top() >= body.bottom(),
            "premise: the wheel scrolled it away"
        );
    }

    click(cx, "prompt-confirm");
    let (save, _) = one_command(&mut helm, Method::Put, "/api/preferences");
    helm.reply(save, 204, None);
    assert_eq!(
        refusal_on_screen(cx, "a"),
        None,
        "premise: the line went with the warning"
    );
    let (answer, _) = one_command(&mut helm, Method::Post, "/api/approvals/a");
    helm.reply(answer, 409, Some(json!("refused for a test")));
    settle(cx);
    assert!(
        refusal(cx, "a").is_some(),
        "premise: the helm's reason is drawn"
    );
    let (reason, body) = refusal_and_body(cx, "a");
    assert!(
        inside(body, reason),
        "the helm's reason is in view: {reason:?} in {body:?}"
    );
}

/// R-ZGZWJ, R-AVDHZ: in a window so short that the region scrolls as a whole, nothing is scrolled for a refusal. The
/// reason has to come up where the user is looking all the same: at the button just pressed.
///
/// Specified, in a window a little too short for the card's pinned parts, scrolled down to Deny: after a refused Deny
/// the heading is where it was, and the reason is inside the window, below the rest of the card's text and directly
/// above the overflow line and Stop tab summary.
#[gpui::test]
fn a_refusal_shows_beside_the_answers_where_the_region_scrolls_as_a_whole(cx: &mut TestAppContext) {
    let (mut helm, cx, _terminal) = open(cx, &[stop("a", "box")]);
    let (fixed, _) = fixed_and_body(cx, "a");
    let window = Bounds::new(
        point(px(0.), px(0.)),
        size(px(1200.), (fixed - MORE_LINE / 2.).round()),
    );
    cx.simulate_resize(window.size);
    settle(cx);
    let region = drawn_at(&frame(cx), "approval-region");
    wheel(cx, region, px(2000.));
    cx.executor().advance_clock(ARM_DELAY);
    settle(cx);
    let before = frame(cx);
    let heading = drawn_at(&before, "approval-a-heading");
    assert!(
        heading.top() < px(0.) && inside(window, drawn_at(&before, "approval-a-answer-deny")),
        "premise: the region is scrolled to its answers"
    );

    click(cx, "approval-a-answer-deny");
    let (answer, _) = one_command(&mut helm, Method::Post, "/api/approvals/a");
    helm.reply(answer, 409, Some(json!("refused for a test")));
    settle(cx);
    let nodes = frame(cx);
    let reason = drawn_at(&nodes, "approval-a-refusal");
    assert!(
        overflow_below(&nodes, "approval-region") > px(1.),
        "premise: the region still scrolls as a whole"
    );
    assert!(
        same_place(heading, drawn_at(&nodes, "approval-a-heading")),
        "nothing scrolled"
    );
    assert!(inside(window, reason), "the reason is in view: {reason:?}");
    let body = drawn_at(&nodes, "approval-a-body");
    assert!(
        body.bottom() - reason.bottom() < px(1.)
            && drawn_at(&nodes, "approval-a-answer-deny").top() > reason.bottom(),
        "it is between the card's text and the answers: {reason:?} at the end of {body:?}"
    );
}

// ---- What is out of view --------------------------------------------------------------------------------------------

/// How tall a box draws one row of its text: 1.6 times the card's 16 pixels, rounded to the test window's half pixels,
/// as on a Retina display. [`rows_out_of_view`] checks it against the painted text, so it can't share a wrong assumption
/// with the card.
const BOX_ROW: Pixels = px(25.5);

/// A create request `id` in `folder` with the first message `prompt`: one sideways value and one box of prose to fill.
fn create_with_prompt(id: &str, folder: &str, prompt: &str) -> PendingApproval {
    let mut approval = stop(id, "build-box");
    approval.action = ApprovalAction::LaunchWithPrompt {
        verb: LaunchVerb::Create,
        host_name: "build-box".into(),
        cwd: folder.into(),
        repo: None,
        title: None,
        launch: SessionLaunch::Command(CommandLaunch {
            custom_agent: None,
            command: "run-agent".into(),
            yolo: false,
            agent: None,
            resume: None,
        }),
        source: None,
        prompt: prompt.into(),
    };
    approval
}

/// The words of the mark drawn as `id`, or `None` when it is not drawn. Checks on the way that a screen reader gets
/// them too, after the name of the text they are about, `of` (R-R6TZG).
fn more(nodes: &[DriverNode], id: &str, of: &str) -> Option<String> {
    let mark = nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some(id))?;
    let words: String = texts_within(nodes, id)
        .iter()
        .map(|text| text.text.as_ref())
        .collect();
    let name = mark.label.as_deref().expect("the mark is named");
    assert!(
        name.strip_prefix(of)
            .and_then(|rest| rest.strip_prefix(": "))
            .is_some_and(|rest| rest.starts_with(&words)),
        "the mark's name {name:?} says what {words:?} is about"
    );
    assert_eq!(mark.role, Some(gpui::Role::Label));
    Some(words)
}

/// How many rows of the text in the box drawn as `id` end below the box's visible part, counted from the painted lines:
/// what the box's mark has to say. An empty line paints nothing, so a caller whose text has one hidden adds it.
fn rows_out_of_view(nodes: &[DriverNode], id: &str) -> usize {
    let view = drawn_at(nodes, &format!("{id}-scroller")).bottom();
    texts_within(nodes, id)
        .iter()
        .map(|text| {
            let rows = (text.bounds.size.height / BOX_ROW).round() as usize;
            assert_eq!(
                text.bounds.size.height,
                BOX_ROW * rows as f32,
                "premise: the box draws rows of this height"
            );
            (1..=rows)
                .filter(|row| text.bounds.top() + BOX_ROW * *row as f32 > view + px(1.))
                .count()
        })
        .sum()
}

/// R-NXJE0: a box whose text does not fit says beside its label how many more lines there are, before the user touches
/// it. Both of the box's height limits fall between two lines, so a cut-off command or message looked complete and an
/// agent could get lines allowed that the user never saw. The words must not move what they are about: a box that gave
/// up a line to them, or an answer that shifted under the pointer, would be a new way to allow the wrong thing.
/// Specified: twelve lines of a message say "6 more lines" at rest; wrapped rows count one each; the number falls with
/// every line scrolled, reads "1 more line" at the last one, and is gone at the end; the box, its text's row and Deny
/// stay where they were throughout. The number still matches the drawn rows for a paragraph of more than a hundred,
/// where an error of half a pixel per row adds up to whole lines. Scrolled back up by less than the box's own bottom
/// padding, there is still no mark. A message of six lines, the most that fit, has none, and neither has a short one.
#[gpui::test]
fn a_box_says_how_many_lines_are_out_of_view(cx: &mut TestAppContext) {
    let lines = |count: usize| -> String {
        let lines: Vec<String> = (1..=count).map(|line| format!("Line {line}")).collect();
        lines.join("\n")
    };
    let (mut helm, cx, _terminal) = open(cx, &[create_with_prompt("long", "/srv", &lines(12))]);
    // Measure the box at its own cap, with room for the grant explanation below it.
    cx.simulate_resize(size(px(1200.), px(1200.)));
    settle(cx);
    let id = |request: &str| format!("approval-{request}-box-1");
    let said = |nodes: &[DriverNode], request: &str| {
        more(nodes, &format!("{}-more", id(request)), "Initial prompt")
    };

    let start = frame(cx);
    assert_eq!(
        rows_out_of_view(&start, &id("long")),
        6,
        "premise: six of the twelve lines show"
    );
    assert_eq!(said(&start, "long").as_deref(), Some("6 more lines"));
    assert_eq!(
        more(&start, "approval-long-box-0-more", "Command"),
        None,
        "the one-line command above it fits"
    );

    let (text_box, deny) = (
        drawn_at(&start, &id("long")),
        drawn_at(&start, "approval-long-answer-deny"),
    );
    let stays = |nodes: &[DriverNode]| {
        assert_eq!(drawn_at(nodes, &id("long")), text_box, "the box stays");
        assert_eq!(
            drawn_at(nodes, "approval-long-answer-deny"),
            deny,
            "Deny stays"
        );
    };
    for left in (1..6).rev() {
        wheel(cx, text_box, BOX_ROW);
        let nodes = frame(cx);
        assert_eq!(
            rows_out_of_view(&nodes, &id("long")),
            left,
            "premise: one line further"
        );
        let expected = if left == 1 {
            "1 more line".to_owned()
        } else {
            format!("{left} more lines")
        };
        assert_eq!(said(&nodes, "long"), Some(expected));
        stays(&nodes);
    }
    wheel(cx, text_box, px(5000.));
    let end = frame(cx);
    assert_eq!(said(&end, "long"), None, "nothing is left below");
    stays(&end);

    // Back up by less than the box's six pixels of bottom padding: that much is out of view again, and no text is.
    let text_end = overflow_below(&end, &format!("{}-scroller", id("long")));
    wheel(cx, text_box, px(-4.));
    let padding = frame(cx);
    assert_eq!(
        overflow_below(&padding, &format!("{}-scroller", id("long"))),
        text_end + px(4.),
        "premise: the box scrolled back up"
    );
    assert_eq!(rows_out_of_view(&padding, &id("long")), 0);
    assert_eq!(said(&padding, "long"), None, "padding is not text");

    let wrapped = format!("{}\n{}", "word ".repeat(120), lines(4));
    push(
        &mut helm,
        &[create_with_prompt("wrapped", "/srv", &wrapped)],
        &["long"],
    );
    settle(cx);
    let nodes = frame(cx);
    let rows = rows_out_of_view(&nodes, &id("wrapped"));
    assert!(
        rows > 5,
        "premise: more rows than the message has lines: {rows}"
    );
    assert_eq!(said(&nodes, "wrapped"), Some(format!("{rows} more lines")));

    push(
        &mut helm,
        &[create_with_prompt(
            "paragraph",
            "/srv",
            &"word ".repeat(2_500),
        )],
        &["wrapped"],
    );
    settle(cx);
    let nodes = frame(cx);
    let rows = rows_out_of_view(&nodes, &id("paragraph"));
    assert!(rows > 100, "premise: a long paragraph: {rows} rows");
    assert_eq!(
        said(&nodes, "paragraph"),
        Some(format!("{rows} more lines"))
    );

    push(
        &mut helm,
        &[create_with_prompt("six", "/srv", &lines(6))],
        &["paragraph"],
    );
    settle(cx);
    let nodes = frame(cx);
    assert_eq!(
        rows_out_of_view(&nodes, &id("six")),
        0,
        "premise: all six lines show"
    );
    assert_eq!(said(&nodes, "six"), None);

    push(
        &mut helm,
        &[create_with_prompt("short", "/srv", "One line")],
        &["six"],
    );
    settle(cx);
    assert_eq!(said(&frame(cx), "short"), None);
}

/// R-NXJE0: a path that runs past the end of its line says how many more characters there are, because a path cut at a
/// plausible folder reads as a whole one. The words take their room from the value, so two things must hold. A path is
/// too long only when it does not fit the whole line, or the words would cut off a path that fits without them. And the
/// room stays while the value scrolls, or the value would change width under the user. Specified, with the drawn
/// characters all equally wide: a path half as long again as its line says how many of its characters are right of what
/// shows, the number falls as Right scrolls it, and at the end the words are gone while the value keeps its place and
/// width; a path as long as the line, and so longer than the line less the words' room, shows whole with no words and
/// no tab stop.
#[gpui::test]
fn a_sideways_value_says_how_many_characters_are_out_of_view(cx: &mut TestAppContext) {
    let (mut helm, cx, _terminal) = open(cx, &[create_with_prompt("probe", "/srv/probe", "Hi")]);
    let id = |request: &str| format!("approval-{request}-fact-folder");
    let nodes = frame(cx);
    let probe = texts_within(&nodes, &id("probe")).remove(0);
    let character = probe.bounds.size.width / probe.text.chars().count() as f32;
    let fits = (drawn_at(&nodes, &id("probe")).size.width / character).floor() as usize;
    let folder = |length: usize| format!("/{}", "f".repeat(length - 1));

    let length = fits * 3 / 2;
    push(
        &mut helm,
        &[create_with_prompt("long", &folder(length), "Hi")],
        &["probe"],
    );
    settle(cx);
    let said = |nodes: &[DriverNode], request: &str| {
        more(nodes, &format!("{}-more", id(request)), "Folder")
    };
    // The painted value and what must be said of it: the characters that end right of its visible part.
    let line = |nodes: &[DriverNode]| {
        let text = texts_within(nodes, &id("long")).remove(0);
        let after = (text.bounds.right() - text.visible_bounds.right()) / character;
        (text, (after - 0.01).ceil() as usize)
    };
    let start = frame(cx);
    let (value, after) = line(&start);
    assert!(
        after > length / 3,
        "premise: the path is cut: {after} of {length}"
    );
    assert_eq!(said(&start, "long"), Some(format!("{after} more")));
    assert!(
        start.iter().any(|node| node.label.as_deref()
            == Some(format!("Folder: {after} more characters").as_str())),
        "a screen reader hears what the number counts"
    );

    for _ in 0..10 {
        if focused_id(cx).as_deref() == Some(id("long").as_str()) {
            break;
        }
        keys(cx, "tab");
    }
    assert_eq!(focused_id(cx), Some(id("long")), "Tab reaches the cut path");
    keys(cx, "right");
    let nodes = frame(cx);
    let (scrolled, fewer) = line(&nodes);
    assert!(fewer < after, "premise: Right scrolls the path");
    assert_eq!(said(&nodes, "long"), Some(format!("{fewer} more")));
    assert_eq!(scrolled.visible_bounds, value.visible_bounds);

    keys(cx, "end");
    let nodes = frame(cx);
    let (end, left) = line(&nodes);
    assert_eq!(left, 0, "premise: End shows the path's last character");
    assert_eq!(said(&nodes, "long"), None);
    assert!(
        (end.visible_bounds.size.width - value.visible_bounds.size.width).abs() <= px(1.),
        "the value keeps its width when the words go: {:?} from {:?}",
        end.visible_bounds,
        value.visible_bounds
    );

    push(
        &mut helm,
        &[create_with_prompt("fits", &folder(fits), "Hi")],
        &["long"],
    );
    settle(cx);
    let nodes = frame(cx);
    let text = texts_within(&nodes, &id("fits")).remove(0);
    assert_eq!(text.visible_bounds, text.bounds, "all of it shows");
    assert_eq!(said(&nodes, "fits"), None);
    assert_ne!(
        nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some(id("fits").as_str()))
            .expect("the folder's row")
            .role,
        Some(gpui::Role::Region),
        "a value that fits is no tab stop"
    );
}

/// How tall the line above the answers is, which every card keeps free for saying that there is more below.
const MORE_LINE: Pixels = px(19.);

/// R-ZGZWJ: a card whose body goes on below its visible part says so at the top of the footer, before the user
/// scrolls, and one whose body fits does not. The answers are pinned, so a first message or a command further down is
/// easily never seen, and a card that showed nothing let the user allow it all the same. The line must not move the
/// answers as it comes and goes, or a press aimed at one lands beside it. Specified, for one request of every kind at
/// the old pane sizes: an overflowing body has the words between the body and the first answer, inside the region and no
/// more than a line's height above the Stop summary or, on other cards, the first answer, with the number of 19.5 pixel lines that its hidden height takes, give or take
/// one; after a wheel to the body's end they are gone; every answer, and the region itself, stays where it was. A
/// fitting body has none. Both cases occur, and in the short windows too.
#[gpui::test]
fn a_card_with_more_below_says_so_directly_above_its_answers(cx: &mut TestAppContext) {
    let (mut helm, cx, _terminal) = open(cx, &[]);
    let kinds = every_kind();
    // How many cards overflow and how many fit, in the tall windows and in the short ones.
    let mut seen = [[0, 0], [0, 0]];
    let mut previous: Option<String> = None;
    for (width, height) in [
        (960., 900.),
        (650., 900.),
        (320., 900.),
        (960., 500.),
        (320., 500.),
    ] {
        cx.simulate_resize(size(px(width), px(height)));
        for approval in &kinds {
            let gone: Vec<&str> = previous.as_deref().into_iter().collect();
            push(&mut helm, std::slice::from_ref(approval), &gone);
            settle(cx);
            previous = Some(approval.id.clone());
            let at = format!("{} in a {width}x{height} window", approval.id);
            let id = |part: &str| format!("approval-{}-{part}", approval.id);
            let answers = |nodes: &[DriverNode]| -> Vec<Bounds<Pixels>> {
                [
                    "allow",
                    "always-allow",
                    "always-allow-own-host",
                    "tunnel-and-open",
                    "deny",
                ]
                .iter()
                .filter_map(|word| bounds_of(nodes, &id(&format!("answer-{word}"))))
                .collect()
            };
            let nodes = frame(cx);
            let words = more(&nodes, &id("more"), "Request");
            let seen = &mut seen[usize::from(height < 900.)];
            let hidden = overflow_below(&nodes, &id("body"));
            // A row missing only its last pixel counts as visible (components::more_mark). The Stop
            // request can land exactly on that boundary when its grant explanation wraps.
            if hidden <= px(1.) {
                seen[1] += 1;
                assert_eq!(words, None, "{at}: all of the body shows");
                continue;
            }
            seen[0] += 1;
            let words = words.unwrap_or_else(|| {
                panic!("{at}: the card says that its body goes on ({hidden:?} hidden)")
            });
            let (count, unit) = words.split_once(' ').expect("a number and its unit");
            let count: usize = count.parse().expect("a number");
            assert_eq!(
                unit,
                if count == 1 {
                    "more line"
                } else {
                    "more lines"
                },
                "{at}"
            );
            assert!(
                (count as f32 - hidden / px(19.5)).abs() <= 1.,
                "{at}: {words:?} for {hidden:?} out of view"
            );
            let region = drawn_at(&nodes, "approval-region");
            let body = drawn_at(&nodes, &id("body"));
            let mark = drawn_at(&nodes, &id("more"));
            let before = answers(&nodes);
            let first = before
                .iter()
                .fold(px(f32::MAX), |top, answer| top.min(answer.top()));
            assert!(inside(region, mark), "{at}: {mark:?} is inside the region");
            assert!(
                mark.top() >= body.bottom() && mark.bottom() <= first,
                "{at}: {mark:?} is between the body and the answers"
            );
            let next = if matches!(approval.action, ApprovalAction::Stop { .. }) {
                let strip = drawn_at(&nodes, &id("stop-tab-summary"));
                assert!(inside(region, strip) && strip.bottom() <= first);
                assert!(first - strip.bottom() < MORE_LINE);
                strip.top()
            } else {
                first
            };
            assert!(
                mark.bottom() <= next && next - mark.bottom() < MORE_LINE,
                "{at}: {mark:?} is directly above the next footer row at {next:?}"
            );

            wheel(cx, body, px(10_000.));
            // The pointer now rests on whatever box is there, which may have taken part of the turn for itself.
            for _ in 0..8 {
                if more(&frame(cx), &id("more"), "Request").is_none() {
                    break;
                }
                wheel(cx, body, px(10_000.));
            }
            let end = frame(cx);
            assert_eq!(
                more(&end, &id("more"), "Request"),
                None,
                "{at}: nothing is left below at the end"
            );
            assert_eq!(answers(&end), before, "{at}: the answers stay");
            assert_eq!(
                drawn_at(&end, "approval-region"),
                region,
                "{at}: the region stays"
            );
        }
    }
    assert!(
        seen.iter().flatten().all(|cards| *cards > 0),
        "premise: both cases occur in tall windows and in short ones: {seen:?}"
    );
}

/// How much of the region at its natural height in a tall window is not the open card's body, and how tall that body
/// is: the parts that stay and the part that gives way.
fn fixed_and_body(cx: &mut VisualTestContext, id: &str) -> (Pixels, Pixels) {
    let nodes = frame(cx);
    assert!(
        overflow_below(&nodes, &format!("approval-{id}-body")) < px(1.),
        "premise: the whole body shows"
    );
    let region = drawn_at(&nodes, "approval-region").size.height;
    let body = drawn_at(&nodes, &format!("approval-{id}-body")).size.height;
    (region - body, body)
}

/// R-83KZX: the line above the answers counts toward the card's minimum on every card, blank or not. A line that took
/// room only while it had something to say could leave the region with no place to stay: below the tabs the fixed parts
/// fit only without the line, but there the body is cut and needs it; in the whole window the body shows whole, so the
/// line goes and the region moves back, and so on with every frame, the answers moving under the pointer. Specified: in
/// a window whose cap for the region is just short of the fixed parts with the line, and which is itself tall enough for
/// the whole card, the region takes the whole window with no words above the answers, and it stays there over the next
/// frames. Both can be true of one window only while the body is under a third of the fixed parts, hence the late notice
/// and the waiting requests around a short card.
#[gpui::test]
fn the_line_above_the_answers_never_moves_the_region_back_and_forth(cx: &mut TestAppContext) {
    let queue = ["a", "b", "c", "d"].map(short_request);
    let (_helm, cx, _window) = queued_with_the_late_notice(cx, &queue, 1200., 900.);
    let (fixed, body) = fixed_and_body(cx, "a");
    // The cap is three quarters of the window here, so it lies between the fixed parts without the line and with it.
    let height = ((fixed - MORE_LINE / 2.) / 0.75).round();
    assert!(
        height * 0.75 < fixed && height * 0.75 > fixed - MORE_LINE,
        "premise: only without the line do the fixed parts fit below the tabs"
    );
    assert!(
        height >= fixed + body,
        "premise: the whole card fits in the whole window: {fixed:?} and {body:?} in {height:?}"
    );
    cx.simulate_resize(size(px(1200.), height));
    settle(cx);
    let first = drawn_at(&frame(cx), "approval-region");
    assert_eq!(first.top(), px(0.), "the region has the whole window");
    for _ in 0..4 {
        let nodes = frame(cx);
        assert_eq!(drawn_at(&nodes, "approval-region"), first);
        assert_eq!(more(&nodes, "approval-a-more", "Request"), None);
    }
}

/// R-AVDHZ: a window that has room for the heading and the answers but not for the line above them scrolls the whole
/// region. Pinning the answers there would leave them over a body that is cut off with nothing to say so. Specified: in
/// such a window the body has its full height and no words say that there is more; the wheel moves the heading, and at
/// the end Deny, which starts out of view, is inside the window below all of the card's text.
#[gpui::test]
fn a_window_too_short_for_the_line_above_the_answers_scrolls_as_a_whole(cx: &mut TestAppContext) {
    let (_helm, cx, _terminal) = open(cx, &[stop("a", "box")]);
    let (fixed, body) = fixed_and_body(cx, "a");
    let window = Bounds::new(
        point(px(0.), px(0.)),
        size(px(1200.), (fixed - MORE_LINE / 2.).round()),
    );
    cx.simulate_resize(window.size);
    settle(cx);
    let start = frame(cx);
    assert_eq!(
        drawn_at(&start, "approval-a-body").size.height,
        body,
        "the body does not give way"
    );
    assert_eq!(more(&start, "approval-a-more", "Request"), None);
    let deny = "approval-a-answer-deny";
    assert!(
        !inside(window, drawn_at(&start, deny)),
        "premise: Deny starts below the window"
    );

    wheel(cx, drawn_at(&start, "approval-region"), px(2000.));
    let end = frame(cx);
    assert!(
        drawn_at(&end, "approval-a-heading").top()
            < drawn_at(&start, "approval-a-heading").top() - px(1.),
        "the wheel scrolls the region, its heading included"
    );
    assert!(inside(window, drawn_at(&end, deny)), "Deny is reached");
    assert!(
        drawn_at(&end, "approval-a-body").bottom() < drawn_at(&end, deny).top(),
        "the answers come after the card's text"
    );
}

/// R-2Q33Z: a request in the waiting list says that it sends a first message, also in a narrow pane. The words are the
/// end of a long heading, so a header that let them run past its edge would lose exactly them. Specified: in a 320
/// pixel wide window, the header of a waiting launch with a message is named with the full heading and draws it inside
/// the header.
#[gpui::test]
fn a_waiting_launch_shows_that_it_sends_a_first_message_in_a_narrow_pane(cx: &mut TestAppContext) {
    let queue = [stop("a", "box"), create_with_prompt("b", "/srv", "Do this")];
    let (_helm, cx, _terminal) = open(cx, &queue);
    cx.simulate_resize(size(px(320.), px(900.)));
    settle(cx);
    let heading = "Start a new session and send a first message";
    let id = "approval-b-waiting";
    let nodes = frame(cx);
    assert_eq!(
        label(cx, id).as_deref(),
        Some(
            format!(
                "{heading}, Folder: /srv, From session ID: {}, From host: build-box",
                queue[1].session.id
            )
            .as_str()
        )
    );
    let header = drawn_at(&nodes, id);
    let texts = texts_within(&nodes, id);
    let words = texts
        .iter()
        .find(|text| text.text.as_ref() == heading)
        .expect("the header draws the whole heading");
    assert!(
        words.bounds.size.height > px(20.),
        "premise: the heading is too long for one row here"
    );
    assert!(
        inside(header, words.bounds) && words.visible_bounds == words.bounds,
        "all of it is in view: {:?} in {header:?}",
        words.bounds
    );
}

/// R-ZGZWJ: inside the region's cap the card's body gives way first, its boxes shrinking toward two lines and only then
/// its fact list scrolling, so the header and the answer bar stay. The old app checked it in two steps ("long boxes
/// shrink to their computed minima before the body scrolls"): a first resize takes away half of what the boxes can give
/// up, which a card that scrolled its body at once, its boxes still at their caps, cannot pass; a second exhausts it,
/// and the body then scrolls with the answers pinned. Specified, 1280 pixels wide, over the wrapper launch's four long
/// boxes: at 2400 high each box overflows above its minimum and nothing else gives way; at the height whose cap takes
/// half the boxes' allowance off the card, the boxes shrink by more than a quarter of it, none below its minimum, and
/// the body does not overflow; at 500 high every box is at its minimum and the body overflows, and the wheel scrolls it
/// while Deny stays put. The heading, Allow and Deny stay inside the region throughout. A box that gives up height hides
/// more of its text, so its words beside the label say more lines at each step (R-NXJE0).
#[gpui::test]
fn long_boxes_give_way_before_the_body_scrolls_and_then_the_answers_stay(cx: &mut TestAppContext) {
    let wrapper = every_kind()
        .into_iter()
        .find(|approval| approval.id == "launch-with-agent-wrapper")
        .expect("the fixtures hold a wrapper launch");
    let (_helm, cx, _terminal) = open(cx, &[wrapper]);
    let id = |part: &str| format!("approval-launch-with-agent-wrapper-{part}");
    let boxes = |nodes: &[DriverNode]| -> Vec<Bounds<Pixels>> {
        (0..)
            .map_while(|index| bounds_of(nodes, &id(&format!("box-{index}"))))
            .collect()
    };
    let total = |boxes: &[Bounds<Pixels>]| {
        boxes
            .iter()
            .fold(px(0.), |sum, text_box| sum + text_box.size.height)
    };
    let labels = [
        "Agent-supplied wrapper",
        "Command",
        "Resume command",
        "Initial prompt",
    ];
    // Each box's hidden lines, as its words give them and as its painted rows confirm. The prompt ends with a line
    // break, so its last line is an empty one: the user scrolls past it like any other, but nothing is painted for it.
    let hidden = |nodes: &[DriverNode]| -> Vec<usize> {
        labels
            .iter()
            .enumerate()
            .map(|(index, of)| {
                let text_box = id(&format!("box-{index}"));
                let empty = usize::from(*of == "Initial prompt");
                let rows = rows_out_of_view(nodes, &text_box) + empty;
                assert_eq!(
                    more(nodes, &format!("{text_box}-more"), of),
                    Some(format!("{rows} more lines")),
                    "{of}: its text ends {:?} below the box's visible part",
                    overflow_below(nodes, &format!("{text_box}-scroller"))
                );
                rows
            })
            .collect()
    };
    let more_than = |now: &[usize], before: &[usize]| {
        assert!(
            now.iter().zip(before).all(|(now, before)| now > before),
            "each smaller box hides more lines: {now:?} from {before:?}"
        );
    };
    let fixed_inside_region = |nodes: &[DriverNode], at: &str| {
        let region = drawn_at(nodes, "approval-region");
        assert!(
            region.top() > px(0.),
            "{at}: the region is placed below the top, not the whole-window fallback"
        );
        for part in ["heading", "answer-allow", "answer-deny"] {
            let drawn = drawn_at(nodes, &id(part));
            assert!(
                inside(region, drawn),
                "{at}: {part} is inside the region: {drawn:?} in {region:?}"
            );
        }
    };

    let window = |height: f32| Bounds::new(point(px(0.), px(0.)), size(px(1280.), px(height)));
    cx.simulate_resize(size(px(1280.), px(2400.)));
    settle(cx);
    let tall = frame(cx);
    let initial = boxes(&tall);
    assert_eq!(
        initial.len(),
        4,
        "premise: the wrapper, the command, the resume command and the prompt compete for space"
    );
    for (index, text_box) in initial.iter().enumerate() {
        assert!(
            overflow_below(&tall, &id(&format!("box-{index}-scroller"))) > px(1.),
            "premise: box {index}'s text overflows it even at its cap"
        );
        assert!(
            text_box.size.height > BOX_MIN_HEIGHT + px(1.),
            "premise: box {index} is above its minimum"
        );
    }
    let cap = place(window(2400.), None, px(2400.), px(0.)).cap;
    assert!(
        drawn_at(&tall, "approval-region").size.height < cap - px(1.),
        "premise: the tall window holds nothing back"
    );
    assert!(
        overflow_below(&tall, &id("body")) <= px(1.),
        "premise: the facts and the capped boxes fit"
    );
    fixed_inside_region(&tall, "the tall window");
    let hidden_tall = hidden(&tall);

    // The first step: the window whose cap takes half the boxes' allowance off the card, found through the placement's
    // own share of the pane, as the old test divided by the measured cap's share.
    let allowance = initial.iter().fold(px(0.), |sum, text_box| {
        sum + text_box.size.height - BOX_MIN_HEIGHT
    });
    let wanted = drawn_at(&tall, &id("card")).size.height - allowance / 2.;
    let share = f32::from(cap) / 2400.;
    let height = (f32::from(wanted) / share).round();
    cx.simulate_resize(size(px(1280.), px(height)));
    settle(cx);
    let middle = frame(cx);
    let shrunk = boxes(&middle);
    assert!(
        total(&shrunk) < total(&initial) - allowance / 4.,
        "the boxes gave up height to the smaller cap: {:?} from {:?}",
        total(&shrunk),
        total(&initial)
    );
    for (index, text_box) in shrunk.iter().enumerate() {
        assert!(
            text_box.size.height >= BOX_MIN_HEIGHT - px(1.),
            "box {index} is {:?} high, below its minimum",
            text_box.size.height
        );
    }
    assert!(
        overflow_below(&middle, &id("body")) <= px(1.),
        "boxes still above their minima keep the fact list from scrolling"
    );
    fixed_inside_region(&middle, "the first step");
    let hidden_middle = hidden(&middle);
    more_than(&hidden_middle, &hidden_tall);

    cx.simulate_resize(size(px(1280.), px(500.)));
    settle(cx);
    let short = frame(cx);
    assert!(
        overflow_below(&short, &id("body")) > px(1.),
        "only with every box at its minimum does the body overflow"
    );
    for (index, text_box) in boxes(&short).iter().enumerate() {
        assert!(
            (text_box.size.height - BOX_MIN_HEIGHT).abs() < px(1.),
            "box {index} is {:?} high, not at its minimum",
            text_box.size.height
        );
    }
    fixed_inside_region(&short, "the second step");
    more_than(&hidden(&short), &hidden_middle);
    let first = boxes(&short)[0];
    let deny = drawn_at(&short, &id("answer-deny"));
    wheel(cx, drawn_at(&short, &id("body")), px(5000.));
    let scrolled = frame(cx);
    assert!(
        boxes(&scrolled)[0].top() < first.top() - px(1.),
        "the overflowing body really scrolls"
    );
    assert!(
        same_place(deny, drawn_at(&scrolled, &id("answer-deny"))),
        "Deny stayed where it was"
    );
    fixed_inside_region(&scrolled, "scrolled");
}

/// R-ZT5HP: the answer bar wraps in a narrow pane with every answer visible. The old app checked an 80-character host
/// name ending in a direction control in both Always allow buttons of a 320-pixel pane (the long-host half of "a
/// compact card follows the main pane and keeps the answer buttons visible"): a row that wraps whole buttons can still
/// leave one host token wider than the card, which runs the button's words past the card's edge where nothing scrolls
/// them back. The buttons' escaped names are `card_tests`'. Specified: in a 320 by 800 window, a launch from host
/// `remote-`, 80 x's and U+202E, eligible for the narrow grant, shows four answers; each Always allow button paints the
/// whole escaped host, isolated, and lies inside the card and the region with all its words inside it; the card lies
/// inside the region and the region inside the window; and the narrow grant's hover help names the escaped host twice.
#[gpui::test]
fn a_long_host_stays_whole_inside_both_always_allow_buttons_in_a_narrow_pane(
    cx: &mut TestAppContext,
) {
    let raw = format!("remote-{}\u{202e}", "x".repeat(80));
    let shown = farhelm_proto::text::escaped(&raw);
    assert_eq!(
        shown,
        format!("remote-{}<U+202E>", "x".repeat(80)),
        "premise: the host's direction control is spelled out"
    );
    let mut approval = every_kind()
        .into_iter()
        .find(|approval| approval.id == "launch")
        .expect("the fixtures hold a launch");
    approval.host_name = raw;
    assert!(
        approval.own_host_session_action,
        "premise: the launch is eligible for the narrow grant"
    );
    let (_helm, cx, _terminal) = open(cx, &[approval]);
    let window = Bounds::new(point(px(0.), px(0.)), size(px(320.), px(800.)));
    cx.simulate_resize(window.size);
    settle(cx);

    let nodes = frame(cx);
    for word in ["allow", "always-allow-own-host", "always-allow", "deny"] {
        drawn_at(&nodes, &format!("approval-launch-answer-{word}"));
    }
    let region = drawn_at(&nodes, "approval-region");
    let card = drawn_at(&nodes, "approval-launch-card");
    assert!(inside(window, region), "the region is inside the window");
    assert!(inside(region, card), "the card is inside the region");
    for word in ["always-allow-own-host", "always-allow"] {
        let id = format!("approval-launch-answer-{word}");
        let button = drawn_at(&nodes, &id);
        let texts = texts_within(&nodes, &id);
        assert!(
            texts.iter().any(|text| paints_isolated(&text.text, &shown)),
            "{word} paints the whole escaped host, isolated: {texts:?}"
        );
        assert!(inside(card, button), "{word} is inside the card");
        assert!(inside(region, button), "{word} is inside the region");
        for text in &texts {
            assert!(
                text.bounds.left() >= button.left() - px(0.5)
                    && text.bounds.right() <= button.right() + px(0.5),
                "{word}'s words at {:?} stay inside the button {button:?}",
                text.bounds
            );
        }
    }

    let at = center(cx, "approval-launch-answer-always-allow-own-host");
    cx.simulate_mouse_move(at, None, Modifiers::none());
    settle(cx);
    test_support::advance(cx, layers::HOVER_DELAY);
    assert_eq!(
        cx.update(|window, cx| layers::shown_tooltip(window, cx))
            .map(|shown| shown.text.to_string()),
        Some(format!(
            "{}{shown}{}{shown}{}",
            OWN_HOST_HELP[0], OWN_HOST_HELP[1], OWN_HOST_HELP[2]
        )),
        "the narrow grant's help names the escaped host twice"
    );
}

/// R-AVDHZ: below the minimum its fixed parts need, the region scrolls as a whole, so the request and its answers stay
/// reachable however short the window. The old app checked a 48-pixel window, whose top row and margins once used up
/// the whole region ("a short viewport keeps approval content and answers reachable"); a region with some height could
/// still hold Deny out of reach, so it turned the wheel over the region and pressed Deny. The fallback's arithmetic is
/// the placement tests'. Specified: in a 1200 by 48 window with a stop request waiting, the region has a height and
/// lies inside the window; a wheel over it scrolls it (its heading moves up), and Deny then lies inside the window and
/// the region; a press on Deny sends exactly that answer, and once the helm removes the request and accepts the answer,
/// the region draws nothing.
#[gpui::test]
fn in_a_tiny_window_the_wheel_scrolls_the_region_to_deny_and_deny_answers(cx: &mut TestAppContext) {
    let (mut helm, cx, _terminal) = open(cx, &[stop("a", "box")]);
    let window = Bounds::new(point(px(0.), px(0.)), size(px(1200.), px(48.)));
    cx.simulate_resize(window.size);
    settle(cx);
    let before = frame(cx);
    let region = drawn_at(&before, "approval-region");
    assert!(
        region.size.height > px(0.),
        "a short window does not collapse the region"
    );
    assert!(
        inside(window, region),
        "the region is inside the window: {region:?}"
    );
    let heading = drawn_at(&before, "approval-a-heading");
    // The smaller window moved the buttons, which pauses them (R-6DGH0). Nothing below waits again, so the press at the
    // end also shows that scrolling the region starts no pause.
    cx.executor().advance_clock(ARM_DELAY);
    settle(cx);

    wheel(cx, region, px(2000.));
    let after = frame(cx);
    assert!(
        drawn_at(&after, "approval-a-heading").top() < heading.top() - px(1.),
        "the wheel scrolled the region"
    );
    let deny = drawn_at(&after, "approval-a-answer-deny");
    assert!(
        inside(window, deny) && inside(drawn_at(&after, "approval-region"), deny),
        "Deny is in view: {deny:?}"
    );
    click(cx, "approval-a-answer-deny");
    let (id, body) = one_command(&mut helm, Method::Post, "/api/approvals/a");
    assert_eq!(body, json!({ "answer": "deny" }));
    push(&mut helm, &[], &["a"]);
    helm.reply(id, 204, None);
    settle(cx);
    assert!(!drawn(cx), "the answered card went");
}

/// R-P1Y6J, R-83KZX: the region draws nothing while nothing waits, and it places its card from what the card's fixed
/// parts need as they are drawn. The old app's region went when the last request did, and the next request's region
/// came back "with a fresh measured anchor" (the remount half of "placement follows the empty pane, session mount, and
/// approval remount"). This region is never removed: once it has had nothing to draw, the settled placement of the next
/// card must follow that card's own measurements, not hold it in the whole-window fallback for what earlier, taller
/// occupants needed. (The region also resets its measurements when it empties; that only spares the first frame after
/// the card arrives, which this test cannot observe.) Specified: in a 320 by 500 window, a long-host launch with four
/// more requests waiting needs more than the cap, so the region takes the window from its top; once every one of them
/// is gone the region draws nothing; a stop request arriving alone then puts the region 12 pixels below the pane's top.
#[gpui::test]
fn a_card_after_the_region_emptied_is_placed_by_its_own_needs(cx: &mut TestAppContext) {
    let mut tall = every_kind()
        .into_iter()
        .find(|approval| approval.id == "launch")
        .expect("the fixtures hold a launch");
    tall.host_name = format!("remote-{}\u{202e}", "x".repeat(80));
    let mut first = vec![tall];
    first.extend((0..4).map(|n| stop(&format!("queued-{n}"), "box")));
    let (mut helm, cx, _terminal) = open(cx, &first);
    cx.simulate_resize(size(px(320.), px(500.)));
    settle(cx);
    assert_eq!(
        drawn_at(&frame(cx), "approval-region").top(),
        px(0.),
        "premise: the first occupants need more than the cap, so the region took the whole window"
    );
    let gone: Vec<&str> = first.iter().map(|approval| approval.id.as_str()).collect();
    push(&mut helm, &[], &gone);
    settle(cx);
    assert!(!drawn(cx), "premise: nothing is left to draw");

    push(&mut helm, &[stop("later", "box")], &[]);
    settle(cx);
    assert_eq!(
        drawn_at(&frame(cx), "approval-region").top(),
        px(12.),
        "the new card is placed below the pane's top by what it needs itself"
    );
}

/// R-PMH0P: the card is centered at the top of the main area below the session's tabs. The old app moved the card
/// below a newly mounted session's terminal (the session-mount half of "placement follows the empty pane, session
/// mount, and approval remount"); the placement tests give the region an area's top as a number, and only a window
/// shows the session pane handing its terminal area over as the region's anchor. Specified: in the real main window,
/// 1200 by 900, with a session open on a reachable host, its terminal live and a request waiting, the session's tab
/// strip lies above its terminal, and the region starts at least 12 pixels below the strip's bottom and at most 12
/// below the terminal's top: 12 below the terminal area's top, which lies between the two.
#[gpui::test]
fn with_a_session_open_the_region_starts_below_its_tabs(cx: &mut TestAppContext) {
    let mut collections = crate::session_list::menu_tests::snapshot(
        &[(crate::session_list::tests::session("a"), 0)],
        false,
    );
    collections.push(crate::hosts::tests::hosts(&[crate::hosts::tests::host(
        2,
        "ssh",
        crate::hosts::tests::connected(),
    )]));
    collections.push(waiting(&[stop("req", "box")]));
    let mut main = test_support::open_main(cx, collections);
    main.terminal_live();
    let cx = main.cx;
    cx.simulate_resize(size(px(1200.), px(900.)));
    settle(cx);
    let nodes = frame(cx);
    let strip = drawn_at(&nodes, crate::terminal::set::STRIP_ID);
    let grid = drawn_at(&nodes, "terminal-grid");
    let region = drawn_at(&nodes, "approval-region");
    assert!(
        strip.bottom() <= grid.top(),
        "premise: the tabs are drawn above the terminal: {strip:?}, {grid:?}"
    );
    assert!(
        region.top() >= strip.bottom() + px(12.),
        "the region starts 12 pixels clear of the tabs: {region:?} under {strip:?}"
    );
    assert!(
        region.top() <= grid.top() + px(12.5),
        "and no further than 12 below the terminal's top: {region:?}, {grid:?}"
    );
}

/// R-GF2M4, R-G4PW5: a request arriving moves no focus and opens nothing, and "an existing draft or another
/// modal is kept". The old app let an agent's host add arrive while the user typed into the ordinary Add host dialog
/// (the arrival half of "host add preserves a manual draft and defers only an explicit open"): the card shows, and the
/// draft is untouched. The explicit open's half is the host add tests'. Specified: with the ordinary Add host open and
/// a destination and an alias typed into it, an agent's host add arriving draws its card, and the dialog stays open
/// with both typed values as they were and focus still in the alias.
#[gpui::test]
fn an_agents_host_add_arriving_leaves_a_typed_add_host_draft_alone(cx: &mut TestAppContext) {
    use crate::hosts::add::tests::{alias, alias_focused, destination, type_text};
    let (mut helm, cx, terminal) = open(cx, &[]);
    let opened = cx.update(|window, cx| {
        let mark = crate::focus::Mark::take(cx);
        crate::hosts::add::open(&terminal, &mark, window, cx)
    });
    settle(cx);
    assert!(opened.is_some(), "premise: the ordinary Add host opened");
    type_text(cx, "user@manualdraft.invalid");
    // The Tailscale host checkbox sits between the destination and the alias.
    keys(cx, "tab tab");
    assert!(alias_focused(cx), "premise: Tab reached the alias");
    type_text(cx, "manualalias");
    let typed = (
        "user@manualdraft.invalid".to_owned(),
        "manualalias".to_owned(),
    );
    assert_eq!(
        (destination(cx), alias(cx)),
        typed,
        "premise: the draft is typed"
    );

    let mut add = stop("add-1", "build");
    add.action = ApprovalAction::HostAdd {
        destination: "ops@new.example".to_owned(),
        alias: Some("newbox".to_owned()),
        tailscale: false,
    };
    push(&mut helm, &[add], &[]);
    settle(cx);
    assert_eq!(
        expanded(cx).as_deref(),
        Some("add-1"),
        "the request's card shows"
    );
    assert!(any_open(cx), "the dialog stays open");
    assert_eq!(
        (destination(cx), alias(cx)),
        typed,
        "the draft is untouched"
    );
    assert!(alias_focused(cx), "the arrival left focus in the alias");
}

/// An agent's request `id`, titled `title`, to add `destination` under the alias `newbox`.
pub(crate) fn host_add(id: &str, title: &str, destination: &str) -> PendingApproval {
    let mut add = stop(id, "build");
    add.session.title = Some(title.to_owned());
    add.action = ApprovalAction::HostAdd {
        destination: destination.to_owned(),
        alias: Some("newbox".to_owned()),
        tailscale: false,
    };
    add
}

/// R-G4PW5: while the request's own Add host dialog is open, its card's action does nothing and says nothing. The card
/// stays usable above the dialog it opened, so a double click on Review host… presses it a second time. The card used
/// to answer "Another dialog is open. Close it first", and closing it denies the request and drops what the user typed.
///
/// Specified: a double click on Review host… opens the dialog and draws no line on the card. With the alias edited, a
/// later separate press leaves the dialog, the edit, the request and the card as they were, and sends nothing. So does a
/// press while the dialog's own probe runs and the request is still listed. The helm pushes the request's end before it
/// answers the Allow (R-6XCCZ), so the test stages that state: it pins that whose dialog is open decides, not the work
/// on a host, for which R-G4PW5 refuses other requests. Escape afterwards still belongs to the dialog: it closes it and
/// denies nothing.
#[gpui::test]
fn review_host_does_nothing_while_the_requests_own_dialog_is_open(cx: &mut TestAppContext) {
    use crate::hosts::add::tests::{alias, alias_focused, destination, type_text};
    const REVIEW: &str = "approval-add-1-answer-allow";
    let (mut helm, cx, _terminal) = open(cx, &[host_add("add-1", "asker", "ops@new.example")]);
    let at = center(cx, REVIEW);
    assert!(answers_presses(cx, REVIEW), "premise: the card is armed");
    click(cx, REVIEW);
    test_support::click_again(cx, at);
    assert!(any_open(cx), "the first click opened Add host");
    assert_eq!(refusal(cx, "add-1"), None, "the second says nothing");

    // The Tailscale host checkbox sits between the destination and the alias.
    keys(cx, "tab tab");
    assert!(alias_focused(cx), "premise: Tab reached the alias");
    test_support::select_all_text(cx);
    type_text(cx, "mine");
    let edited = ("ops@new.example".to_owned(), "mine".to_owned());
    let unchanged = |cx: &mut VisualTestContext, when: &str| {
        assert!(any_open(cx), "{when}: the dialog stays open");
        assert_eq!(
            (destination(cx), alias(cx)),
            edited,
            "{when}: with its edits"
        );
        assert_eq!(
            expanded(cx).as_deref(),
            Some("add-1"),
            "{when}: the card stays"
        );
        assert_eq!(refusal(cx, "add-1"), None, "{when}: and says nothing");
    };
    cx.executor().advance_clock(ARM_DELAY);
    settle(cx);
    assert!(
        answers_presses(cx, REVIEW),
        "premise: the card answers presses"
    );
    click(cx, REVIEW);
    unchanged(cx, "a later press");
    assert!(helm.commands().is_empty(), "nothing was sent");

    click(cx, "add-host-submit");
    let (allow, _) = one_command(&mut helm, Method::Post, "/api/approvals/add-1");
    helm.reply(allow, 204, None);
    settle(cx);
    let (_probe, _) = one_command(&mut helm, Method::Post, "/api/hosts/probe");
    cx.executor().advance_clock(ARM_DELAY);
    settle(cx);
    assert!(
        answers_presses(cx, REVIEW),
        "premise: the card answers presses"
    );
    click(cx, REVIEW);
    unchanged(cx, "a press during the probe");
    assert!(helm.commands().is_empty(), "nothing more was sent");
    keys(cx, "escape");
    assert!(!any_open(cx), "Escape closed the dialog");
    assert!(helm.commands().is_empty(), "and denied nothing");
}

/// R-G4PW5: a card stays silent about its request's own dialog only while that dialog is open. The region remembers the
/// dialog after it closed, so without that check the press below would do nothing and say nothing, with no way for the
/// user to tell why.
///
/// Specified: Review host… opens the dialog, and the dialog closes without an answer, as every dialog does on a lost
/// connection, so the request keeps waiting. With an ordinary Add host open, a press on the same card gives the ordinary
/// reason.
#[gpui::test]
fn review_host_speaks_again_once_the_requests_own_dialog_closed(cx: &mut TestAppContext) {
    const REVIEW: &str = "approval-add-1-answer-allow";
    let (mut helm, cx, terminal) = open(cx, &[host_add("add-1", "asker", "ops@new.example")]);
    click(cx, REVIEW);
    assert!(any_open(cx), "premise: the request's dialog opened");
    // On a later turn, because closing every layer updates the window, which this closure already holds.
    cx.update(|_, cx| cx.defer(crate::layers::close_all));
    settle(cx);
    assert!(!any_open(cx), "premise: it closed without an answer");
    assert!(helm.commands().is_empty(), "premise: nothing was answered");
    cx.update(|window, cx| {
        let mark = crate::focus::Mark::take(cx);
        crate::hosts::add::open(&terminal, &mark, window, cx)
    })
    .expect("premise: the ordinary Add host opens");
    cx.executor().advance_clock(ARM_DELAY);
    settle(cx);
    assert!(
        answers_presses(cx, REVIEW),
        "premise: the card answers presses"
    );
    click(cx, REVIEW);
    assert_eq!(
        refusal(cx, "add-1").as_deref(),
        crate::hosts::add::NotOpened::AnotherDialog.reason(),
        "over an ordinary dialog"
    );
}

/// R-G4PW5, R-DJJX6: closing a request's Add host dialog denies the request, so with that dialog open, another
/// request's card must not advise closing it, as it does for any other dialog. The user would refuse the first request
/// by following the card's advice about the second.
///
/// Specified, with two host adds waiting and the first's dialog open: Review host… on the second's card says to finish
/// the first request because closing it denies it, and leaves the first's dialog open with nothing sent. Once the
/// first's Allow is accepted and its request has ended, that line goes by itself: the user did as it said. Closing the
/// first's dialog, which now shows its probe, denies nothing, so the same press gives the ordinary words. Those go
/// away when the dialog closes and stay gone over a new dialog until the next press.
#[gpui::test]
fn review_host_says_to_finish_another_request_first(cx: &mut TestAppContext) {
    use crate::hosts::add::tests::destination;
    const REVIEW: &str = "approval-second-answer-allow";
    let ordinary = crate::hosts::add::NotOpened::AnotherDialog.reason();
    let first = host_add("first", "one", "ops@one.example");
    let second = host_add("second", "two", "ops@two.example");
    let (mut helm, cx, terminal) = open(cx, &[first, second.clone()]);
    click(cx, "approval-first-answer-allow");
    assert_eq!(
        destination(cx),
        "ops@one.example",
        "premise: the first opened"
    );
    click_drawn(cx, "approval-second-waiting");
    cx.executor().advance_clock(ARM_DELAY);
    settle(cx);
    click(cx, REVIEW);
    assert_eq!(
        refusal(cx, "second").as_deref(),
        Some(
            "Add host is already open for another request. Finish that request first: closing the dialog denies it."
        )
    );
    assert_eq!(
        destination(cx),
        "ops@one.example",
        "the first's dialog stays"
    );
    assert!(helm.commands().is_empty(), "nothing was sent");

    cx.executor().advance_clock(ARM_DELAY);
    settle(cx);
    click(cx, "add-host-submit");
    let (allow, _) = one_command(&mut helm, Method::Post, "/api/approvals/first");
    push(&mut helm, std::slice::from_ref(&second), &["first"]);
    helm.reply(allow, 204, None);
    settle(cx);
    let (probe, _) = one_command(&mut helm, Method::Post, "/api/hosts/probe");
    cx.executor().advance_clock(ARM_DELAY);
    settle(cx);
    assert!(
        any_open(cx),
        "premise: the first's dialog waits for its probe"
    );
    assert_eq!(
        refusal(cx, "second"),
        None,
        "the line goes with the request"
    );
    assert!(answers_presses(cx, REVIEW), "premise: the card is armed");
    click(cx, REVIEW);
    assert_eq!(
        refusal(cx, "second").as_deref(),
        ordinary,
        "after the Allow"
    );
    helm.reply(probe, 409, Some(json!("refused for a test")));
    settle(cx);
    assert_eq!(
        refusal_on_screen(cx, "second").as_deref(),
        ordinary,
        "the dialog still blocks the card after the probe ends"
    );
    keys(cx, "escape");
    assert!(!any_open(cx), "premise: the first's dialog closed");
    assert!(helm.commands().is_empty(), "and denied nothing");
    assert_eq!(
        refusal_on_screen(cx, "second"),
        None,
        "the line goes with the dialog"
    );

    cx.update(|window, cx| {
        let mark = crate::focus::Mark::take(cx);
        crate::hosts::add::open(&terminal, &mark, window, cx)
    })
    .expect("premise: the ordinary Add host opens");
    cx.executor().advance_clock(ARM_DELAY);
    settle(cx);
    assert_eq!(
        refusal(cx, "second"),
        None,
        "a later dialog does not restore the line"
    );
    assert!(answers_presses(cx, REVIEW), "premise: the card is armed");
    click(cx, REVIEW);
    assert_eq!(
        refusal(cx, "second").as_deref(),
        ordinary,
        "over an ordinary dialog"
    );
}

/// R-G4PW5: Review host asks the user to wait only until the probe ends. A failed probe can leave the pushed
/// collections unchanged, so check the frame the app drew on its own after each reply. A new probe must not
/// bring the line back without a new press, and finishing a probe must never open the dialog by itself.
#[gpui::test]
fn review_host_forgets_a_finished_host_change(cx: &mut TestAppContext) {
    use crate::hosts::tests::{nothing_in_flight, start_work};
    use crate::operations::{OpKey, Work};

    const REVIEW: &str = "approval-add-1-answer-allow";
    let (mut helm, cx, _) = open(cx, &[host_add("add-1", "asker", "ops@new.example")]);
    for (status, body) in [(409, Some(json!("probe refused"))), (204, None)] {
        let probe = start_work(&mut helm, cx, Work::Probe, OpKey::new_host_add());
        assert_eq!(
            refusal(cx, "add-1"),
            None,
            "starting a probe brings no line back"
        );
        assert!(answers_presses(cx, REVIEW), "premise: the card is armed");
        click(cx, REVIEW);
        assert_eq!(
            refusal(cx, "add-1").as_deref(),
            crate::hosts::add::NotOpened::HostChangeInFlight.reason()
        );
        assert!(!any_open(cx), "the probe blocks Add host");
        helm.reply(probe, status, body);
        settle(cx);
        assert!(nothing_in_flight(cx), "premise: the probe ended");
        assert_eq!(
            refusal_on_screen(cx, "add-1"),
            None,
            "after a {status} reply"
        );
        assert!(!any_open(cx), "the press was not queued");
        assert!(helm.commands().is_empty(), "nothing was answered");
        cx.executor().advance_clock(ARM_DELAY);
        settle(cx);
    }
}

/// R-G4PW5: "opening it is not approval", and repeated Enter cannot answer a new question.
/// Opening the prefilled Add host dialog is a chance to review the agent's request. Enter on the armed card moves
/// focus to the destination on key-down. Repeats of that press must send neither Allow nor a probe. After release,
/// a fresh Enter in the destination sends exactly one Allow for the displayed destination.
#[gpui::test]
fn a_held_enter_that_opened_add_host_cannot_approve_it(cx: &mut TestAppContext) {
    use crate::hosts::add::tests::{alias, destination, destination_focused};

    let mut add = stop("add-1", "build");
    add.action = ApprovalAction::HostAdd {
        destination: "ops@new.example".to_owned(),
        alias: Some("newbox".to_owned()),
        tailscale: false,
    };
    let (mut helm, cx, _terminal) = open(cx, &[add]);
    let opener = "approval-add-1-answer-allow";
    assert!(answers_presses(cx, opener), "premise: the card is armed");
    for _ in 0..20 {
        if focused_id(cx).as_deref() == Some(opener) {
            break;
        }
        keys(cx, "tab");
    }
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(opener),
        "premise: Tab reached Open add dialog"
    );
    assert!(!any_open(cx), "premise: Add host has yet to open");

    press(cx, "enter", false);
    assert!(any_open(cx), "Enter opened Add host on key-down");
    assert!(
        destination_focused(cx),
        "premise: the destination has focus"
    );
    assert_eq!(destination(cx), "ops@new.example");
    assert_eq!(alias(cx), "newbox");
    assert!(helm.commands().is_empty(), "opening sent nothing");

    press(cx, "enter", true);
    cx.executor().advance_clock(ARM_DELAY);
    // Put Add on screen so the next repeat exercises the held-key guard even when the form can act.
    test_support::show_next_frame(cx);
    press(cx, "enter", true);
    let sent = helm.commands();
    assert!(sent.is_empty(), "held Enter sent requests: {sent:?}");

    release(cx, "enter");
    assert!(helm.commands().is_empty(), "releasing Enter sent nothing");
    assert!(
        destination_focused(cx),
        "premise: the destination still has focus"
    );
    press(cx, "enter", false);
    release(cx, "enter");
    let (_, body) = one_command(&mut helm, Method::Post, "/api/approvals/add-1");
    assert_eq!(
        body,
        json!({ "answer": "allow", "host_add": { "destination": "ops@new.example", "tailscale": false } })
    );
}
