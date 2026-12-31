//! Tests of the permission-escalation banner in the real launcher over the helm client's fake: what raises it and what
//! does not, what Undo and Dismiss do, how long it shows and what holds it, and the Reset choices button beside it.
//! `draft_tests` and the templates' `apply_tests` cover the comparisons behind the banner.
//!
//! Ported from the old `e2e/tests/permission-switch.spec.ts` at reference commit `24bc0580` (named in each test's docs).

use std::time::Duration;

use farhelm_proto::ui_channel::{Collection, CollectionState, KeyedEntry};
use farhelm_proto::{LaunchHarness, LaunchPermission};
use gpui::accesskit::Live;
use gpui::{Modifiers, TestAppContext, VisualTestContext};
use serde_json::json;

use super::draft::{LaunchDraft, Tab};
use super::view_tests::{click_in_body, draft, launcher_on, read};
use crate::test_support::{self, keys, settle};

/// The banner's words for an explicit Guarded moved to OpenCode, which runs only in YOLO.
const OPENCODE_FROM_GUARDED: &str =
    "Permissions changed: Guarded → YOLO - OpenCode doesn't support Guarded.";

/// Type `text` into the focused field as one input, and let it settle.
fn type_in(cx: &mut VisualTestContext, text: &str) {
    cx.simulate_input(text);
    settle(cx);
}

/// Type `word` into the search box, which holds focus, and take its highlighted row.
fn search(cx: &mut VisualTestContext, word: &str) {
    type_in(cx, word);
    keys(cx, "enter");
}

/// The banner's accessible name, if it shows. Its element id carries the banner's count
/// (`launcher-escalation-<n>`), so each new banner is a new element to assistive technology; this finds whichever is
/// drawn.
pub(crate) fn banner(cx: &mut VisualTestContext) -> Option<String> {
    test_support::frame(cx)
        .into_iter()
        .find(|node| {
            node.element_id
                .as_deref()
                .and_then(|id| id.strip_prefix("launcher-escalation-"))
                .is_some_and(|count| !count.is_empty() && count.chars().all(|c| c.is_ascii_digit()))
        })
        .and_then(|node| node.label.map(|label| label.to_string()))
}

/// New with Guarded chosen explicitly and then OpenCode, which cannot run Guarded: the switch makes the permission
/// YOLO by itself, which raises the banner.
fn escalated(
    cx: &mut TestAppContext,
) -> (farhelm_helm_client::fake::FakeHelm, &mut VisualTestContext) {
    let (helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    search(cx, "perms:guarded");
    assert!(
        draft(cx).agent.permissions_explicit,
        "the premise: Guarded chosen deliberately"
    );
    assert_eq!(banner(cx), None, "the premise: a direct choice raises none");
    search(cx, "opencode");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::OpenCode));
    assert_eq!(
        banner(cx).as_deref(),
        Some(OPENCODE_FROM_GUARDED),
        "the switch must show a banner before later actions can clear it"
    );
    (helm, cx)
}

/// Guarded picked in search over a saved Cursor, which itself only ever ran as YOLO, and then OpenCode raises the same
/// banner as with no agent chosen (R-2456G). Why: read as Cursor's own YOLO, the pick would vanish and OpenCode would
/// start with YOLO unannounced.
#[gpui::test]
fn guarded_picked_over_a_retired_agent_still_warns_on_the_switch(cx: &mut TestAppContext) {
    let (_helm, cx) =
        super::search_view_tests::clone_of_retired(cx, LaunchHarness::Cursor, None, None);
    search(cx, "guarded");
    assert_eq!(
        draft(cx).agent.permissions,
        Some(LaunchPermission::Guarded),
        "the premise"
    );
    search(cx, "opencode");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::OpenCode));
    assert_eq!(banner(cx).as_deref(), Some(OPENCODE_FROM_GUARDED));
}

/// The same reset can look harmless from Command or on a retired agent. Check the actual
/// permission shown before it and verify that Undo puts the user back on the original tab.
#[gpui::test]
fn a_template_reset_warns_and_undo_restores_the_original_tab(cx: &mut TestAppContext) {
    for (agent, tab, permission, words) in [
        (
            LaunchHarness::Goose,
            Tab::Agent,
            LaunchPermission::Approve,
            "Permissions changed: Approve → YOLO - a template reset permissions to Goose's default.",
        ),
        (
            LaunchHarness::Goose,
            Tab::Command,
            LaunchPermission::Approve,
            "Permissions changed: Approve → YOLO - a template reset permissions to Goose's default.",
        ),
        (
            LaunchHarness::Cursor,
            Tab::Agent,
            LaunchPermission::Guarded,
            "Permissions changed: Guarded → YOLO - a template reset permissions to Cursor's default.",
        ),
    ] {
        let mut start = if agent.is_retired() {
            let source = super::draft_tests::session(super::draft_tests::agent_launch(
                super::draft_tests::selection(agent),
                false,
            ));
            LaunchDraft::clone_of(&source, Some(1))
        } else {
            let mut start = LaunchDraft::new(Some(1), "~".into(), None);
            start.choose_harness(agent, None, None);
            start.choose_permissions(Some(permission));
            start
        };
        start.choose_tab(tab);
        let (mut helm, cx) = super::search_view_tests::launcher_with_these_templates(
            cx,
            CollectionState {
                collection: Collection::Templates,
                meta: test_support::meta(&["reset"]),
                entries: vec![KeyedEntry {
                    key: "reset".into(),
                    value: json!({"name": "reset", "fields": {"kind":"agent", "permissions": null}}),
                }],
            },
            start,
        );
        super::view_tests::answer_catalog(&mut helm, cx, Some(json!([])));
        if agent.is_retired() {
            search(cx, "guarded");
        }
        let before = draft(cx);
        assert_eq!(
            (before.tab, before.agent.permissions),
            (tab, Some(permission))
        );
        assert_eq!(banner(cx), None);
        search(cx, "tl:reset");
        assert_eq!(
            (draft(cx).tab, draft(cx).agent.permissions),
            (Tab::Agent, None)
        );
        assert_eq!(banner(cx).as_deref(), Some(words));
        test_support::click(cx, "launcher-escalation-undo");
        assert_eq!(draft(cx), before);
        assert_eq!(banner(cx), None);
    }
}

/// The danger banner owns the pre-batch draft, including the two locks (R-VBMRS). Undo must unlock text
/// the user had pasted before a template replaced it with identical bytes. In the other direction, editing
/// the replacements before Undo must not unlock the loaded originals.
#[gpui::test]
fn permission_undo_restores_the_prompt_and_wrapper_locks(cx: &mut TestAppContext) {
    use super::view_tests::{assert_hidden_pair, paste_hidden_pair};

    for locked in [false, true] {
        let mut start = LaunchDraft::new(Some(1), "~".into(), None);
        start.choose_harness(LaunchHarness::Codex, None, None);
        start.choose_permissions(Some(LaunchPermission::Guarded));
        if locked {
            start.edit_wrapper("go\u{200b}".into());
            start.edit_prompt("go\u{200b}".into());
        }
        let templates = CollectionState {
            collection: Collection::Templates,
            meta: test_support::meta(&["switch"]),
            entries: vec![KeyedEntry {
                key: "switch".into(),
                value: json!({"name":"switch", "fields":{
                    "agent": LaunchHarness::OpenCode,
                    "prompt":"go\u{200b}",
                    "wrapper_prefix":["go\u{200b}"]
                }}),
            }],
        };
        let (mut helm, cx) =
            super::search_view_tests::launcher_with_these_templates(cx, templates, start);
        super::view_tests::answer_catalog(&mut helm, cx, Some(json!([])));
        click_in_body(cx, "launcher-more-options");
        if !locked {
            paste_hidden_pair(cx);
        }
        assert_hidden_pair(cx, locked, locked);
        test_support::click(cx, "launcher-template-switch");
        settle(cx);
        assert_eq!(banner(cx).as_deref(), Some(OPENCODE_FROM_GUARDED));
        assert_hidden_pair(cx, true, true);
        if locked {
            click_in_body(cx, "launcher-clear-wrapper");
            click_in_body(cx, "launcher-clear-prompt");
            paste_hidden_pair(cx);
        }
        test_support::click(cx, "launcher-escalation-undo");
        assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Codex));
        assert_hidden_pair(cx, locked, locked);
    }
}

/// Between a second reset and the next paint, both buttons still belong to the
/// first reset. Neither may take down the new warning or use its Undo snapshot.
#[gpui::test]
fn old_banner_buttons_leave_a_newer_reset_alone(cx: &mut TestAppContext) {
    for button in ["launcher-escalation-undo", "launcher-escalation-dismiss"] {
        let mut start = LaunchDraft::new(Some(1), "~".into(), None);
        start.choose_harness(LaunchHarness::Goose, None, None);
        start.choose_permissions(Some(LaunchPermission::Approve));
        let (mut helm, cx) = super::search_view_tests::launcher_with_these_templates(
            cx,
            CollectionState {
                collection: Collection::Templates,
                meta: test_support::meta(&["first", "second"]),
                entries: vec![
                    KeyedEntry {
                        key: "first".into(),
                        value: json!({"name": "first", "fields": {"permissions": null}}),
                    },
                    KeyedEntry {
                        key: "second".into(),
                        value: json!({"name": "second", "fields": {"permissions": null, "name": "later"}}),
                    },
                ],
            },
            start,
        );
        super::view_tests::answer_catalog(&mut helm, cx, Some(json!([])));
        cx.update(|_, cx| crate::ticker::set_reduced_motion(true, cx));
        search(cx, "tl:first");
        assert_eq!(draft(cx).agent.permissions, None);
        search(cx, "perms:approve");
        let before = draft(cx);
        assert_eq!(before.agent.permissions, Some(LaunchPermission::Approve));
        assert_eq!(before.name.value(), "");
        assert!(test_support::announced(cx, "launcher-escalation-words").is_some());
        let first = test_support::accessible_node(cx, "launcher-escalation-words").unwrap();
        let at = test_support::center(cx, button);
        cx.simulate_mouse_move(at, None, Modifiers::none());
        test_support::show_next_frame(cx);
        assert_eq!(test_support::center(cx, button), at);
        // Applying through the normal search edit without pressing a key lets
        // us deliver the click before GPUI can paint the replacement.
        cx.update(|window, cx| {
            let launcher = super::entry::open_launcher(window, cx).unwrap();
            launcher.update(cx, |launcher, cx| {
                launcher.apply_batch(
                    crate::templates::dispatch::search_row_batch("second".into()),
                    window,
                    cx,
                );
                assert_eq!(launcher.draft.name.value(), "later");
                assert_eq!(launcher.draft.agent.permissions, None);
            });
            test_support::click_before_redraw(at, window, cx);
        });
        settle(cx);
        assert_eq!(draft(cx).name.value(), "later", "{button}");
        assert_eq!(draft(cx).agent.permissions, None, "{button}");
        assert!(banner(cx).is_some(), "{button}");
        assert_ne!(
            test_support::accessible_node(cx, "launcher-escalation-words").unwrap(),
            first
        );
        test_support::click(cx, "launcher-escalation-undo");
        assert_eq!(draft(cx), before);
    }
}

/// A template that only resets the permission leaves a Clone of an old Grok session holding none, while the form goes on
/// showing Grok's own Guarded. OpenCode after that raises the banner from Guarded (R-T7TEN). Why: read as "nothing
/// chosen", the form would go from Guarded to YOLO without a word.
#[gpui::test]
fn a_retired_agents_own_default_warns_on_the_switch(cx: &mut TestAppContext) {
    let source = super::draft_tests::session(super::draft_tests::agent_launch(
        super::recents_view_tests::chosen(
            LaunchHarness::Grok,
            None,
            None,
            Some(LaunchPermission::Guarded),
        ),
        false,
    ));
    let (mut helm, cx) = super::view_tests::launcher_over(
        cx,
        LaunchDraft::clone_of(&source, Some(1)),
        vec![
            super::view_tests::fixture_hosts(&[0]),
            crate::session_list::tests::preferences(&[], None),
            CollectionState {
                collection: Collection::Templates,
                meta: test_support::meta(&["reset"]),
                entries: vec![KeyedEntry {
                    key: "reset".into(),
                    value: json!({"name": "reset", "fields": {"permissions": null}}),
                }],
            },
        ],
    );
    super::view_tests::answer_catalog(&mut helm, cx, Some(json!([])));
    search(cx, "tl:reset");
    let reset = draft(cx).agent;
    assert_eq!(
        (reset.harness, reset.permissions),
        (Some(LaunchHarness::Grok), None),
        "the premise: the old agent stays, holding no permission"
    );
    assert!(
        super::view_tests::name_of(cx, "launcher-retired-agent")
            .is_some_and(|name| name.contains("Guarded")),
        "the premise: the form shows Guarded"
    );
    assert_eq!(banner(cx), None, "the reset kept the same level");
    search(cx, "opencode");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::OpenCode));
    assert_eq!(banner(cx).as_deref(), Some(OPENCODE_FROM_GUARDED));
}

/// An explicit Guarded, then an agent that cannot run it, raises the banner naming both modes; an edit after the switch
/// leaves it up, and Undo puts back the whole draft
/// from before the switch (no agent, Guarded chosen) and goes on in the search box. Why: R-2456G, and the old "first
/// harness escalation warns after Guarded chosen by ${source}" and "… escalation Undo restores the pre-switch draft".
///
/// The banner's words interrupt a screen reader, and a second warning's are a new element: the same words on the same
/// element would be silent.
#[gpui::test]
fn an_escalating_switch_shows_the_banner_and_undo_restores_the_draft(cx: &mut TestAppContext) {
    let (_helm, cx) = escalated(cx);
    search(cx, "name:after the switch");
    assert_eq!(draft(cx).name.value(), "after the switch", "the premise");
    assert_eq!(
        banner(cx).as_deref(),
        Some(OPENCODE_FROM_GUARDED),
        "an edit leaves it up"
    );
    const WORDS: &str = "launcher-escalation-words";
    let interrupts = Some((OPENCODE_FROM_GUARDED.to_owned(), Live::Assertive));
    assert_eq!(test_support::announced(cx, WORDS), interrupts);
    let first = test_support::accessible_node(cx, WORDS);
    test_support::click(cx, "launcher-escalation-undo");
    let undone = draft(cx);
    assert_eq!(undone.agent.harness, None);
    assert_eq!(undone.agent.permissions, Some(LaunchPermission::Guarded));
    assert!(undone.agent.permissions_explicit);
    assert_eq!(undone.name.value(), "", "the draft from before the switch");
    assert_eq!(banner(cx), None);
    assert!(
        read(cx, |launcher, window, cx| launcher
            .search
            .focus_handle(cx)
            .is_focused(window)),
        "focus goes on in the search box"
    );
    // Undo put back where the user's choice stood, so the same switch warns again.
    search(cx, "opencode");
    assert_eq!(banner(cx).as_deref(), Some(OPENCODE_FROM_GUARDED));
    assert_eq!(test_support::announced(cx, WORDS), interrupts);
    assert_ne!(test_support::accessible_node(cx, WORDS), first);
}

/// Dismiss takes the banner away and keeps the switch. Why: R-2456G, "dismiss closes the banner" (old "… escalation
/// Undo restores the pre-switch draft", its Dismiss step).
#[gpui::test]
fn dismiss_keeps_the_switch(cx: &mut TestAppContext) {
    let (_helm, cx) = escalated(cx);
    test_support::click(cx, "launcher-escalation-dismiss");
    assert_eq!(banner(cx), None);
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::OpenCode));
    assert_eq!(draft(cx).agent.permissions, Some(LaunchPermission::Yolo));
}

/// Another agent switch takes an earlier banner away, since its Undo would restore a draft from before a switch that
/// is no longer the last. Why: the old banner was cleared on any later harness change.
#[gpui::test]
fn a_later_switch_clears_the_banner(cx: &mut TestAppContext) {
    let (_helm, cx) = escalated(cx);
    search(cx, "harness:codex");
    assert_eq!(
        draft(cx).agent.harness,
        Some(LaunchHarness::Codex),
        "the premise"
    );
    assert_eq!(banner(cx), None, "a later switch takes it away");
}

/// The banner shows for eight seconds of not being held: hovering it, or focus on one of its buttons, stops the count,
/// and the rest of the eight seconds runs once both end. Why: R-2456G, "lasts about eight seconds, paused while hovered
/// or focused" (old "permission banner lifetime pauses for hover and focus …").
#[gpui::test]
fn the_banner_shows_eight_seconds_unless_hovered_or_focused(cx: &mut TestAppContext) {
    let (_helm, cx) = escalated(cx);
    test_support::advance(cx, Duration::from_millis(6_000));
    assert!(banner(cx).is_some(), "still up after six seconds");
    // Hovered: the count stops with two seconds left.
    let over = test_support::center(cx, "launcher-escalation");
    cx.simulate_mouse_move(over, None, Modifiers::none());
    settle(cx);
    test_support::advance(cx, Duration::from_secs(5));
    assert!(banner(cx).is_some(), "held while hovered");
    // A key typed with the pointer still resting on it does not count as the pointer leaving.
    type_in(cx, "x");
    keys(cx, "backspace");
    test_support::advance(cx, Duration::from_secs(5));
    assert!(
        banner(cx).is_some(),
        "still held after typing under the pointer"
    );
    // The pointer leaves for the search box: the last two seconds run.
    let away = test_support::center(cx, "launcher-search-row");
    cx.simulate_mouse_move(away, None, Modifiers::none());
    settle(cx);
    test_support::advance(cx, Duration::from_millis(1_500));
    assert!(banner(cx).is_some(), "the rest still running");
    // Tab from the command field through Close and Undo to Dismiss. Focus inside the band stops its timer.
    keys(cx, "tab tab tab");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("launcher-escalation-dismiss"),
        "the premise: focus on the banner's Dismiss"
    );
    test_support::advance(cx, Duration::from_secs(10));
    assert!(banner(cx).is_some(), "held while focused");
    keys(cx, "tab");
    test_support::advance(cx, Duration::from_millis(400));
    assert!(banner(cx).is_some(), "half a second was left");
    test_support::advance(cx, Duration::from_millis(200));
    assert_eq!(banner(cx), None, "gone once its eight seconds are up");
}

/// A permission chosen directly never raises the banner, even a more dangerous one. Why: R-5RZZ4, "choosing a
/// permission directly never does" (old "… direct permission choices do not").
#[gpui::test]
fn a_direct_permission_choice_raises_no_banner(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    search(cx, "codex");
    search(cx, "perms:yolo");
    assert_eq!(
        draft(cx).agent.permissions,
        Some(LaunchPermission::Yolo),
        "the premise"
    );
    assert_eq!(banner(cx), None);
}

/// Taking another agent's model from Show all also changes the agent. The banner must explain an automatic
/// permission escalation from this path just as it does when the user picks the agent itself.
#[gpui::test]
fn a_cross_agent_model_pick_shows_the_escalation_banner(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    super::view_tests::answer_catalog(
        &mut helm,
        cx,
        Some(serde_json::json!([{ "id": "pi-warning-model", "harness": "pi", "efforts": [] }])),
    );
    search(cx, "harness:claude");
    search(cx, "perms:guarded");
    let before = draft(cx);
    assert_eq!(before.agent.harness, Some(LaunchHarness::Claude));
    assert_eq!(before.agent.permissions, Some(LaunchPermission::Guarded));
    assert!(before.agent.permissions_explicit);
    assert_eq!(banner(cx), None);

    click_in_body(cx, "launcher-model");
    test_support::click(cx, "launcher-model-show-all");
    test_support::click(cx, "launcher-model-option-Pi-pi-warning-model");
    assert_eq!(draft(cx).agent.model.as_deref(), Some("pi-warning-model"));
    assert_eq!(
        banner(cx).as_deref(),
        Some("Permissions changed: Guarded → YOLO - Pi doesn't support Guarded.")
    );
    test_support::click(cx, "launcher-escalation-undo");
    assert_eq!(draft(cx), before);
    assert_eq!(banner(cx), None);
}

/// Undo puts back a whole earlier draft, so a click that reaches it before it is drawn busy would throw away the launch
/// the user has just confirmed, as Reset choices would. Specified: with the banner up and a permanent YOLO answer's host
/// write out, Undo clicked on the old frame changes nothing, and the write's success starts the OpenCode launch the
/// answer was given for.
#[gpui::test]
fn undo_does_nothing_while_stop_asking_is_out(cx: &mut TestAppContext) {
    let (mut helm, cx) = escalated(cx);
    test_support::click(cx, "launcher-launch");
    let create = only_create(&mut helm, cx);
    super::yolo_tests::refuse_for_yolo(&mut helm, cx, create.id);
    test_support::show_next_frame(cx);
    assert!(banner(cx).is_some(), "the premise: Undo is on screen");
    let answer = test_support::center(cx, "prompt-alternative-0");
    let undo = test_support::center(cx, "launcher-escalation-undo");
    cx.update(|window, cx| {
        test_support::click_before_redraw(answer, window, cx);
        test_support::click_before_redraw(undo, window, cx);
    });
    settle(cx);
    let write = helm
        .commands()
        .pop()
        .expect("the premise: a command is out");
    assert_eq!(
        write.path, "/api/hosts/1/yolo-without-asking",
        "the premise: it is the host write"
    );
    assert_eq!(
        draft(cx).agent.harness,
        Some(LaunchHarness::OpenCode),
        "the draft keeps its agent"
    );
    helm.reply(write.id, 200, Some(json!({})));
    let launch = only_create(&mut helm, cx);
    let body = launch.body.expect("a create carries a body");
    assert_eq!(body["confirm_yolo"], json!(true));
    assert_eq!(body["launch"]["harness"], json!("open_code"));
}

/// The one create `helm` received since the last look. The reads sent along with it are answered, because the fake
/// takes replies only in order and the test goes on to answer the create.
fn only_create(
    helm: &mut farhelm_helm_client::fake::FakeHelm,
    cx: &mut VisualTestContext,
) -> farhelm_helm_client::fake::FakeCommand {
    let sent = super::launch_tests::creates(helm, cx);
    let [create] = &sent[..] else {
        panic!("one create expected, got {sent:?}")
    };
    create.clone()
}

/// Reset choices empties the search box and closes its results, as the old button did, besides resetting the agent
/// choices. Why: Reset starts the agent choices over, and a half-typed word in the box belongs to the choices it
/// replaces.
#[gpui::test]
fn reset_choices_empties_the_search_box(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    search(cx, "codex");
    type_in(cx, "gpt");
    assert_eq!(
        read(cx, |launcher, _, cx| launcher.search.text(cx).to_string()),
        "gpt",
        "the premise"
    );
    test_support::frame(cx);
    assert!(
        cx.debug_bounds("launcher-search-results").is_some(),
        "the premise: the results are open"
    );
    test_support::click(cx, "launcher-reset");
    assert_eq!(draft(cx).agent.harness, None);
    assert_eq!(
        read(cx, |launcher, _, cx| launcher.search.text(cx).to_string()),
        ""
    );
    test_support::frame(cx);
    assert!(
        cx.debug_bounds("launcher-search-results").is_none(),
        "and the results closed"
    );
}

/// Taking a recent setup takes the banner away. Why: its Undo would put back the draft from before the earlier switch
/// and silently throw the taken setup away (the old strip cleared it whatever the setup's agent).
#[gpui::test]
fn taking_a_recent_setup_of_another_agent_clears_the_banner(cx: &mut TestAppContext) {
    let (_helm, cx) =
        super::recents_view_tests::new_in_tmp(cx, &super::recents_view_tests::two_setups());
    search(cx, "perms:guarded");
    search(cx, "opencode");
    assert_eq!(
        banner(cx).as_deref(),
        Some(OPENCODE_FROM_GUARDED),
        "the premise"
    );
    search(cx, "recent:codex");
    assert_eq!(
        draft(cx).agent.harness,
        Some(LaunchHarness::Codex),
        "the premise"
    );
    assert_eq!(banner(cx), None);
}

/// A search pick from Command can loosen the permission kept on Agent.
/// All three routes must show the same warning before launch. Undo needs
/// the original Command editors, while Dismiss keeps the new agent.
#[gpui::test]
fn search_from_command_warns_and_restores_both_drafts(cx: &mut TestAppContext) {
    use super::recents_view_tests::{answer_history, chosen, history, launched};
    use super::view_tests::{answer_catalog, search_focused, search_text};

    for (query, model) in [
        ("harness:opencode", None),
        ("model:catalog-demo", Some("catalog-demo")),
        ("model:past-demo", Some("past-demo")),
    ] {
        let mut start = LaunchDraft::new(Some(1), "/tmp".into(), None);
        start.choose_harness(LaunchHarness::Codex, None, None);
        start.choose_permissions(Some(LaunchPermission::Guarded));
        start.choose_tab(Tab::Command);
        start.edit_command("run {farhelm_args}".into());
        start.choose_command_agent(Some(LaunchHarness::Codex));
        start.choose_command_resume(true);
        start.edit_command_resume("resume {conversation}".into());
        let (mut helm, cx) = launcher_on(cx, start);
        if model == Some("past-demo") {
            let past = chosen(LaunchHarness::OpenCode, model, None, None);
            answer_history(&mut helm, cx, &history(vec![launched("/tmp", &past)]));
        } else {
            answer_catalog(
                &mut helm,
                cx,
                Some(json!([
                    {"id":"catalog-demo", "harness":"open_code", "efforts":[]}
                ])),
            );
        }
        let before = draft(cx);
        assert_eq!(before.tab, Tab::Command);
        assert_eq!(before.agent.harness, Some(LaunchHarness::Codex));
        assert_eq!(before.agent.permissions, Some(LaunchPermission::Guarded));
        assert_eq!(banner(cx), None);
        for undo in [true, false] {
            test_support::click(cx, "launcher-search-row");
            search(cx, query);
            let switched = draft(cx);
            assert_eq!(switched.tab, Tab::Agent, "{query}");
            assert_eq!(switched.agent.harness, Some(LaunchHarness::OpenCode));
            assert_eq!(switched.agent.permissions, Some(LaunchPermission::Yolo));
            assert_eq!(switched.agent.model.as_deref(), model);
            assert_eq!(banner(cx).as_deref(), Some(OPENCODE_FROM_GUARDED));
            assert!(search_focused(cx));
            assert!(search_text(cx).is_empty());
            assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
            if undo {
                test_support::click(cx, "launcher-escalation-undo");
                assert_eq!(draft(cx), before);
                read(cx, |launcher, _, cx| {
                    assert_eq!(
                        launcher.command.text(cx).to_string(),
                        before.command.command
                    );
                    assert_eq!(launcher.resume.text(cx).to_string(), before.command.resume);
                });
            } else {
                test_support::click(cx, "launcher-escalation-dismiss");
                assert_eq!(draft(cx), switched);
            }
            assert_eq!(banner(cx), None);
        }
    }
}

/// A same-agent model can clear effort without changing permissions.
/// Its notice belongs to the retained choices, so Undo of a later
/// escalation must bring it back when the user returns to Agent.
#[gpui::test]
fn undo_from_command_preserves_the_previous_model_notice(cx: &mut TestAppContext) {
    use super::view_tests::{answer_catalog, name_of};
    let mut start = LaunchDraft::new(Some(1), "~".into(), None);
    start.choose_harness(LaunchHarness::Codex, None, None);
    start.choose_permissions(Some(LaunchPermission::Guarded));
    start.choose_effort(Some(farhelm_proto::LaunchEffort::High));
    start.choose_tab(Tab::Command);
    let (mut helm, cx) = launcher_on(cx, start);
    answer_catalog(
        &mut helm,
        cx,
        Some(json!([
            {"id":"full", "harness":"codex", "efforts":["high"]},
            {"id":"limited", "harness":"codex", "efforts":["low"]}
        ])),
    );
    assert_eq!(draft(cx).tab, Tab::Command);
    assert_eq!(
        draft(cx).agent.effort,
        Some(farhelm_proto::LaunchEffort::High)
    );
    test_support::click(cx, "launcher-search-row");
    search(cx, "model:limited");
    assert_eq!(draft(cx).tab, Tab::Agent);
    assert_eq!(draft(cx).agent.model.as_deref(), Some("limited"));
    assert_eq!(draft(cx).agent.permissions, Some(LaunchPermission::Guarded));
    assert_eq!(draft(cx).agent.effort, None);
    assert_eq!(banner(cx), None);
    let notice = name_of(cx, "launcher-choice-notice").expect("effort was cleared");
    test_support::click(cx, "launcher-tabs-Command");
    test_support::click(cx, "launcher-search-row");
    search(cx, "opencode");
    assert_eq!(banner(cx).as_deref(), Some(OPENCODE_FROM_GUARDED));
    assert_ne!(name_of(cx, "launcher-choice-notice"), Some(notice.clone()));
    test_support::click(cx, "launcher-escalation-undo");
    assert_eq!(draft(cx).tab, Tab::Command);
    test_support::click(cx, "launcher-tabs-Agent");
    assert_eq!(name_of(cx, "launcher-choice-notice"), Some(notice));
}

/// Undo can bring back either tab. The restored draft needs to appear even
/// when it is safer than the choice that raised the warning.
#[gpui::test]
fn undo_waits_for_the_restored_tab(cx: &mut TestAppContext) {
    for tab in [Tab::Agent, Tab::Command] {
        let mut app = cx.new_app();
        let mut start = super::launch_tests::command_draft();
        start.edit_folder("/work".into());
        start.choose_harness(LaunchHarness::Codex, None, None);
        start.choose_permissions(Some(LaunchPermission::Guarded));
        start.choose_tab(tab);
        let (mut helm, cx) = launcher_on(&mut app, start);
        super::view_tests::answer_catalog(&mut helm, cx, Some(json!([])));
        test_support::click(cx, "launcher-search-row");
        search(cx, "harness:opencode");
        assert_eq!(banner(cx).as_deref(), Some(OPENCODE_FROM_GUARDED));
        if tab == Tab::Agent {
            test_support::click(cx, "launcher-tabs-Command");
        }
        assert_ne!(draft(cx).tab, tab);
        test_support::click(cx, "launcher-escalation-undo");
        assert_eq!(draft(cx).tab, tab);
        let body = super::search_view_tests::launch_after_presentation(&mut helm, cx);
        assert_eq!(body["cwd"], "/work");
        match tab {
            Tab::Agent => assert_eq!(body["launch"]["harness"], "codex"),
            Tab::Command => assert_eq!(body["command"]["command"], "true"),
        }
    }
}

/// Undo returns to the declared Command agent. A setup read left behind
/// by search must stay retired, and a fresh read must restore the offer.
#[gpui::test]
fn undo_to_command_rechecks_unanswered_setup(cx: &mut TestAppContext) {
    use super::view_tests::{answer_read, grok_read, has_node};
    let mut start = LaunchDraft::new(Some(1), "~".into(), None);
    start.choose_harness(LaunchHarness::Codex, None, None);
    start.choose_permissions(Some(LaunchPermission::Guarded));
    let (mut helm, cx) = launcher_on(cx, start);
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    test_support::click(cx, "launcher-tabs-Command");
    test_support::click(cx, "launcher-command-agent");
    test_support::click(cx, "launcher-command-agent-option-Grok Build 2.x");
    let original = grok_read(&mut helm, cx);
    test_support::click(cx, "launcher-search-row");
    search(cx, "opencode");
    assert_eq!(banner(cx).as_deref(), Some(OPENCODE_FROM_GUARDED));
    test_support::click(cx, "launcher-escalation-undo");
    assert_eq!(draft(cx).tab, Tab::Command);
    let fresh = grok_read(&mut helm, cx);
    answer_read(&mut helm, cx, original, Some(false));
    assert!(!has_node(cx, "hook-setup-consent"));
    answer_read(&mut helm, cx, fresh, Some(false));
    assert!(has_node(cx, "hook-setup-consent"));
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
}

/// Undo restores the whole draft, so a later Command edit can displace an offer
/// too. Picking Grok again and cancelling before Undo must retire that offer.
#[gpui::test]
fn undo_respects_later_command_choices(cx: &mut TestAppContext) {
    use super::view_tests::{answer_read, grok_read, has_node};

    for cancelled in [false, true] {
        let mut app = cx.new_app();
        let mut start = LaunchDraft::new(Some(1), "~".into(), None);
        start.choose_harness(LaunchHarness::Codex, None, None);
        start.choose_permissions(Some(LaunchPermission::Guarded));
        let (mut helm, cx) = launcher_on(&mut app, start);
        assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
        test_support::click(cx, "launcher-tabs-Command");
        click_in_body(cx, "launcher-command-agent");
        test_support::click(cx, "launcher-command-agent-option-Grok Build 2.x");
        let first = grok_read(&mut helm, cx);
        answer_read(&mut helm, cx, first, Some(false));
        assert!(has_node(cx, "hook-setup-consent"));
        let before = draft(cx);
        test_support::click(cx, "launcher-search-row");
        search(cx, "opencode");
        assert_eq!(banner(cx).as_deref(), Some(OPENCODE_FROM_GUARDED));
        test_support::click(cx, "launcher-tabs-Command");
        let renewed = grok_read(&mut helm, cx);
        answer_read(&mut helm, cx, renewed, Some(false));
        assert!(has_node(cx, "hook-setup-consent"));
        click_in_body(cx, "launcher-command-agent");
        test_support::click(cx, "launcher-command-agent-option-Codex");
        assert_eq!(draft(cx).command.agent, Some(LaunchHarness::Codex));
        if cancelled {
            click_in_body(cx, "launcher-command-agent");
            test_support::click(cx, "launcher-command-agent-option-Grok Build 2.x");
            let picked = grok_read(&mut helm, cx);
            answer_read(&mut helm, cx, picked, Some(false));
            test_support::click(cx, "prompt-cancel");
        }
        assert!(!has_node(cx, "hook-setup-consent"));
        assert!(banner(cx).is_some());
        test_support::click(cx, "launcher-escalation-undo");
        settle(cx);
        assert_eq!(draft(cx), before);
        if !cancelled {
            let restored = grok_read(&mut helm, cx);
            answer_read(&mut helm, cx, restored, Some(false));
        }
        assert_eq!(has_node(cx, "hook-setup-consent"), !cancelled);
        assert!(helm.commands().is_empty());
    }
}

/// Undo also restores the Agent choice hidden behind Command. Its old
/// setup reply is stale, but returning to Agent must renew the offer.
#[gpui::test]
fn undo_restores_the_offer_parked_on_agent(cx: &mut TestAppContext) {
    use super::view_tests::{answer_read, grok_read, has_node};
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    test_support::click(cx, "launcher-harness-Grok Build 2.x");
    let old = grok_read(&mut helm, cx);
    test_support::click(cx, "launcher-tabs-Command");
    let before = draft(cx);
    assert_eq!(before.tab, Tab::Command);
    test_support::click(cx, "launcher-search-row");
    search(cx, "opencode");
    assert_eq!(banner(cx).as_deref(), Some(OPENCODE_FROM_GUARDED));
    test_support::click(cx, "launcher-escalation-undo");
    assert_eq!(draft(cx), before);
    assert!(helm.commands().is_empty(), "Agent is still hidden");
    test_support::click(cx, "launcher-tabs-Agent");
    let fresh = grok_read(&mut helm, cx);
    answer_read(&mut helm, cx, old, Some(false));
    assert!(!has_node(cx, "hook-setup-consent"));
    answer_read(&mut helm, cx, fresh, Some(false));
    assert!(has_node(cx, "hook-setup-consent"));
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
}

/// Enter on Grok also asked to launch. Switching agents takes that press back.
/// Undo must ignore the first reply, then accept that setup is now enabled without launching.
#[gpui::test]
fn undo_after_a_chip_switch_rechecks_setup_without_restoring_launch(cx: &mut TestAppContext) {
    use super::view_tests::{answer_read, enter_on_grok, grok_read, has_node, name_of};

    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "/tmp".into(), None));
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    let old = enter_on_grok(&mut helm, cx);
    let before = draft(cx);
    assert_eq!(before.agent.harness, Some(LaunchHarness::GrokBuild));
    click_in_body(cx, "launcher-harness-OpenCode");
    assert_eq!(banner(cx).as_deref(), Some(OPENCODE_FROM_GUARDED));
    assert_eq!(
        name_of(cx, "launcher-canceled").as_deref(),
        Some(super::view::LAUNCH_CANCELED)
    );
    test_support::click(cx, "launcher-escalation-undo");
    assert_eq!(draft(cx), before);
    let fresh = grok_read(&mut helm, cx);
    answer_read(&mut helm, cx, old, Some(false));
    assert!(!has_node(cx, "hook-setup-consent"));
    answer_read(&mut helm, cx, fresh, Some(true));
    assert!(!has_node(cx, "hook-setup-consent"));
    assert!(helm.commands().is_empty(), "no create or settings write");
}

/// A visible question can become obsolete while another agent is selected.
/// Undo looks up the setting again and respects a dismissal pushed during that read.
#[gpui::test]
fn undo_after_search_rechecks_an_open_antigravity_offer(cx: &mut TestAppContext) {
    use super::view_tests::{answer_read, has_node, search_focused};
    use farhelm_proto::ui_channel::{CollectionChanges, Preferences};

    for dismissed in [false, true] {
        let mut app = cx.new_app();
        let (mut helm, cx) = launcher_on(&mut app, LaunchDraft::new(Some(1), "~".into(), None));
        assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
        let setup_read = |helm: &mut farhelm_helm_client::fake::FakeHelm| {
            let sent = helm.commands();
            let [read] = sent.as_slice() else {
                panic!("expected one setup read, got {sent:?}");
            };
            assert_eq!(read.method, farhelm_helm_client::Method::Get);
            assert_eq!(read.path, "/api/agent-hook-setup/antigravity");
            read.id
        };
        test_support::click(cx, "launcher-harness-Antigravity");
        let initial = setup_read(&mut helm);
        answer_read(&mut helm, cx, initial, Some(false));
        assert!(has_node(cx, "hook-setup-consent"));
        test_support::click(cx, "launcher-search-row");
        assert!(search_focused(cx));
        search(cx, "opencode");
        assert_eq!(banner(cx).as_deref(), Some(OPENCODE_FROM_GUARDED));
        assert!(!has_node(cx, "hook-setup-consent"));
        test_support::click(cx, "launcher-escalation-undo");
        assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Antigravity));
        assert!(!has_node(cx, "hook-setup-consent"));
        let fresh = setup_read(&mut helm);
        if dismissed {
            let state = crate::session_list::tests::preferences_state(Preferences {
                welcome_seen: Some(true),
                antigravity_hook_hint_dismissed: Some(true),
                ..Preferences::default()
            });
            helm.push(CollectionChanges {
                collection: state.collection,
                meta: state.meta,
                upsert: state.entries,
                remove: Vec::new(),
            });
            settle(cx);
        }
        answer_read(&mut helm, cx, fresh, Some(false));
        assert_eq!(has_node(cx, "hook-setup-consent"), !dismissed);
        assert!(helm.commands().is_empty(), "no create or settings write");
    }
}

/// The template can displace an open offer or one parked behind Command. The
/// latter must wait for Agent even when both tabs independently picked Grok.
/// Cancelling Command's surviving offer while the banner shows must stick.
#[gpui::test]
fn undo_after_a_template_rechecks_only_displaced_offers(cx: &mut TestAppContext) {
    use super::view_tests::{GROK, answer_read, grok_read, has_node, search_focused};

    for parked in [false, true] {
        let mut app = cx.new_app();
        let (mut helm, cx) = super::search_view_tests::launcher_with_these_templates(
            &mut app,
            CollectionState {
                collection: Collection::Templates,
                meta: test_support::meta(&["switch", "reveal"]),
                entries: vec![
                    KeyedEntry {
                        key: "switch".into(),
                        value: json!({"name":"switch","fields":{"kind":"agent","agent":"open_code"}}),
                    },
                    KeyedEntry {
                        key: "reveal".into(),
                        value: json!({"name":"reveal","fields":{"kind":"agent"}}),
                    },
                ],
            },
            LaunchDraft::new(Some(1), "~".into(), None),
        );
        assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
        test_support::click(cx, GROK);
        let initial = grok_read(&mut helm, cx);
        answer_read(&mut helm, cx, initial, Some(false));
        assert!(has_node(cx, "hook-setup-consent"));
        if parked {
            test_support::click(cx, "launcher-tabs-Command");
            test_support::click(cx, "launcher-command-agent");
            test_support::click(cx, "launcher-command-agent-option-Grok Build 2.x");
            let declared = grok_read(&mut helm, cx);
            answer_read(&mut helm, cx, declared, Some(false));
            assert!(has_node(cx, "hook-setup-consent"));
        }
        let before = draft(cx);
        test_support::click(cx, "launcher-search-row");
        assert!(search_focused(cx));
        search(cx, "tl:switch");
        assert_eq!(draft(cx).tab, Tab::Agent);
        assert_eq!(banner(cx).as_deref(), Some(OPENCODE_FROM_GUARDED));
        assert!(!has_node(cx, "hook-setup-consent"));
        if parked {
            test_support::click(cx, "launcher-tabs-Command");
            let renewed = grok_read(&mut helm, cx);
            answer_read(&mut helm, cx, renewed, Some(false));
            assert!(has_node(cx, "hook-setup-consent"));
            test_support::click(cx, "prompt-cancel");
            assert!(!has_node(cx, "hook-setup-consent"));
            assert!(banner(cx).is_some());
        }
        test_support::click(cx, "launcher-escalation-undo");
        assert_eq!(draft(cx), before);
        if parked {
            settle(cx);
            assert!(
                helm.commands().is_empty(),
                "Command was cancelled and Agent is hidden"
            );
            assert!(search_focused(cx));
            search(cx, "tl:reveal");
            assert_eq!(draft(cx).tab, Tab::Agent);
        }
        let fresh = grok_read(&mut helm, cx);
        answer_read(&mut helm, cx, fresh, Some(false));
        assert!(has_node(cx, "hook-setup-consent"));
        assert!(helm.commands().is_empty(), "no create or settings write");
    }
}

/// Enter on a recent setup reveals Agent. Only the same agent inherits a
/// parked question, and no launch may bypass the renewed offer.
#[gpui::test]
fn a_recent_setup_reveals_only_the_matching_parked_offer(cx: &mut TestAppContext) {
    use super::recents_view_tests::{chosen, history, launched, new_in_tmp};
    use super::view_tests::{GROK, answer_read, grok_read, has_node, recent_selected};

    for agent in [LaunchHarness::GrokBuild, LaunchHarness::Codex] {
        let mut app = cx.new_app();
        let setup = chosen(agent, None, None, Some(LaunchPermission::Guarded));
        let (mut helm, cx) = new_in_tmp(&mut app, &history(vec![launched("/tmp", &setup)]));
        test_support::click(cx, GROK);
        let read = grok_read(&mut helm, cx);
        answer_read(&mut helm, cx, read, Some(false));
        assert!(has_node(cx, "hook-setup-consent"));
        test_support::click(cx, "launcher-tabs-Command");
        test_support::click(cx, "launcher-search-row");
        assert_eq!(draft(cx).tab, Tab::Command);
        if agent == LaunchHarness::GrokBuild {
            keys(cx, "down");
            assert_eq!(recent_selected(cx, 0), Some(true));
            keys(cx, "enter");
            let fresh = grok_read(&mut helm, cx);
            answer_read(&mut helm, cx, fresh, Some(false));
            assert!(has_node(cx, "hook-setup-consent"));
        } else {
            // The empty pane filters by agent. Explicit search can pick another.
            search(cx, "recent:codex");
            assert!(!has_node(cx, "hook-setup-consent"));
        }
        assert_eq!(draft(cx).tab, Tab::Agent);
        assert_eq!(draft(cx).agent.harness, Some(agent));
        assert!(helm.commands().is_empty());
    }
}

/// A template can reveal Agent long after the key that chose it. Input while
/// the catalog loads keeps focus in search even when the offer returns.
#[gpui::test]
fn a_delayed_tab_return_respects_input_since_the_template_pick(cx: &mut TestAppContext) {
    use super::view_tests::{GROK, answer_read, grok_read, has_node, search_focused};

    let (mut helm, cx) = super::search_view_tests::launcher_with_these_templates(
        cx,
        CollectionState {
            collection: Collection::Templates,
            meta: test_support::meta(&["reveal"]),
            entries: vec![KeyedEntry {
                key: "reveal".into(),
                value: json!({"name":"reveal","fields":{"kind":"agent"}}),
            }],
        },
        LaunchDraft::new(Some(1), "~".into(), None),
    );
    let startup = helm.commands();
    assert!(
        startup
            .iter()
            .any(|command| command.path.ends_with("launch-catalog"))
    );
    test_support::click(cx, GROK);
    let first = grok_read(&mut helm, cx);
    // Setup shares the ordered reply lane with startup. Park the pending
    // check so its original reply can arrive after the template applies.
    test_support::click(cx, "launcher-tabs-Command");
    test_support::click(cx, "launcher-search-row");
    search(cx, "tl:reveal");
    assert_eq!(draft(cx).tab, Tab::Command);
    keys(cx, "left");
    assert!(search_focused(cx));
    for command in startup {
        let rows = command.path.ends_with("launch-catalog").then(|| json!([]));
        helm.reply(command.id, 200, rows);
    }
    settle(cx);
    assert_eq!(draft(cx).tab, Tab::Agent);
    let fresh = grok_read(&mut helm, cx);
    answer_read(&mut helm, cx, first, Some(false));
    assert!(!has_node(cx, "hook-setup-consent"));
    answer_read(&mut helm, cx, fresh, Some(false));
    assert!(has_node(cx, "hook-setup-consent"));
    assert!(search_focused(cx));
    assert!(helm.commands().is_empty());
}

/// A Restart setup save makes Undo unavailable, so it must cost none of the user's
/// eight seconds. Count from the press, even before the busy frame, and hold through
/// presentation of a refusal. Neither banner button may act on the old frame.
#[gpui::test]
fn either_setup_save_pauses_undo_with_the_remaining_time(cx: &mut TestAppContext) {
    use super::view_tests::{GROK, answer_read, grok_read, has_node};

    for (answer, body, refused) in [
        ("prompt-confirm", json!({"enabled": true}), true),
        (
            "prompt-alternative-0",
            json!({"grok_hook_hint_dismissed": true}),
            false,
        ),
    ] {
        let mut app = cx.new_app();
        let mut start = LaunchDraft::new(Some(1), "~".into(), None);
        start.choose_harness(LaunchHarness::Goose, None, None);
        start.choose_permissions(Some(LaunchPermission::Approve));
        let (mut helm, cx) = launcher_on(&mut app, start);
        assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
        test_support::click(cx, GROK);
        let read = grok_read(&mut helm, cx);
        answer_read(&mut helm, cx, read, Some(false));
        assert!(has_node(cx, "hook-setup-consent"));
        let warning = banner(cx).expect("Grok replaces Approve with Guarded");
        test_support::advance(cx, Duration::from_secs(6));
        // The folder check starts after 150 ms and shares the setup write's ordered
        // reply lane. Answer it before pressing so only the save is outstanding.
        let [check] = &helm.commands()[..] else {
            panic!("expected only the initial folder check");
        };
        assert_eq!(check.path, "/api/browse-directory");
        assert_eq!(check.body.as_ref().unwrap()["membership_only"], json!(true));
        helm.reply(
            check.id,
            200,
            Some(
                json!({"cwd": "/home/user", "parent": "/home", "children": [], "truncated": false}),
            ),
        );
        test_support::show_next_frame(cx);
        let press = test_support::center(cx, answer);
        let undo = test_support::center(cx, "launcher-escalation-undo");
        let dismiss = test_support::center(cx, "launcher-escalation-dismiss");
        cx.update(|window, cx| {
            test_support::click_before_redraw(press, window, cx);
            test_support::click_before_redraw(undo, window, cx);
            test_support::click_before_redraw(dismiss, window, cx);
        });
        // Advancing the executor runs callbacks that borrow the app. Release the click
        // handler's borrow first, without asking for a frame in between.
        test_support::advance(cx, Duration::from_secs(1));
        let sent = helm.commands();
        let [write] = sent.as_slice() else {
            panic!("expected one setup write for {answer}, got {sent:?}");
        };
        assert_eq!(write.body.as_ref(), Some(&body));
        assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::GrokBuild));
        // On Linux the old buttons can also take focus. Leave both focus and
        // the pointer off the banner so neither can mask a running deadline.
        cx.simulate_mouse_move(press, None, Modifiers::none());
        cx.simulate_click(press, Modifiers::none());
        settle(cx);
        assert!(!matches!(
            test_support::focused_id(cx).as_deref(),
            Some("launcher-escalation-undo" | "launcher-escalation-dismiss")
        ));
        test_support::advance(cx, Duration::from_secs(10));
        assert_eq!(banner(cx).as_ref(), Some(&warning));
        if refused {
            helm.reply(write.id, 503, Some(json!("setup refused")));
            settle(cx);
            // Draw the failure but withhold the presentation callback.
            assert!(has_node(cx, "hook-setup-save-error"));
            test_support::advance(cx, Duration::from_secs(10));
            assert_eq!(banner(cx).as_ref(), Some(&warning));
        } else {
            helm.reply(write.id, 204, None);
        }
        test_support::show_next_frame(cx);
        assert_eq!(has_node(cx, "hook-setup-consent"), refused);
        test_support::advance(cx, Duration::from_millis(1_500));
        assert_eq!(banner(cx).as_ref(), Some(&warning), "two seconds were left");
        test_support::advance(cx, Duration::from_millis(600));
        assert_eq!(banner(cx), None, "the save must not reset the countdown");
        assert!(helm.commands().is_empty());
    }
}

/// A successful save settles the offer even when the draft cannot launch.
/// Switching away and undoing the switch must neither ask again nor launch.
#[gpui::test]
fn undo_after_setup_save_does_not_repeat_the_offer(cx: &mut TestAppContext) {
    use super::view_tests::{GROK, answer_read, grok_read, has_node};

    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(None, "~".into(), None));
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    test_support::click(cx, GROK);
    let read = grok_read(&mut helm, cx);
    answer_read(&mut helm, cx, read, Some(false));
    assert_eq!(draft(cx).host, None, "without a host the form stays open");
    test_support::click(cx, "prompt-confirm");
    settle(cx);
    let writes = helm.commands();
    let [write] = writes.as_slice() else {
        panic!("expected one setup write: {writes:?}");
    };
    assert_eq!(write.path, "/api/agent-hook-setup/grok");
    assert_eq!(write.body, Some(json!({"enabled": true})));
    assert!(has_node(cx, "hook-setup-consent"));
    helm.reply(write.id, 204, None);
    settle(cx);
    assert!(!has_node(cx, "hook-setup-consent"));
    assert!(helm.commands().is_empty());
    click_in_body(cx, "launcher-harness-OpenCode");
    assert_eq!(banner(cx).as_deref(), Some(OPENCODE_FROM_GUARDED));
    test_support::click(cx, "launcher-escalation-undo");
    settle(cx);
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::GrokBuild));
    assert!(!has_node(cx, "hook-setup-consent"));
    assert!(helm.commands().is_empty());
}

/// Undo isn't an explicit pick. A prefill never asked, and a cancelled or
/// answered offer stays closed even if the one-off launch was refused.
#[gpui::test]
fn undo_never_turns_a_prefill_or_settled_offer_into_a_pick(cx: &mut TestAppContext) {
    use super::view_tests::{GROK, answer_read, grok_read, has_node};

    for answer in [None, Some("prompt-cancel"), Some("prompt-alternative-1")] {
        let mut app = cx.new_app();
        // No host, so Launch without leaves the launcher open for the switch.
        let mut start = LaunchDraft::new(None, "~".into(), None);
        if answer.is_none() {
            start.choose_harness(LaunchHarness::GrokBuild, None, None);
        }
        let (mut helm, cx) = launcher_on(&mut app, start);
        assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
        if let Some(answer) = answer {
            test_support::click(cx, GROK);
            let read = grok_read(&mut helm, cx);
            answer_read(&mut helm, cx, read, Some(false));
            assert!(has_node(cx, "hook-setup-consent"));
            assert_eq!(draft(cx).host, None);
            test_support::click(cx, answer);
            assert_eq!(
                super::view_tests::shown_refusal(cx).is_some(),
                answer == "prompt-alternative-1"
            );
        }
        assert!(!has_node(cx, "hook-setup-consent"));
        assert!(helm.commands().is_empty());
        click_in_body(cx, "launcher-harness-OpenCode");
        assert_eq!(banner(cx).as_deref(), Some(OPENCODE_FROM_GUARDED));
        test_support::click(cx, "launcher-escalation-undo");
        settle(cx);
        assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::GrokBuild));
        assert!(helm.commands().is_empty(), "{answer:?}");
        assert!(!has_node(cx, "hook-setup-consent"));
    }
}

/// Under reduced motion the permission control's outline stays while the banner shows, and goes when the banner does
/// (that it does not fade is the transition's own test, `components::tests::transition`). Why: R-2456G, "Under reduced
/// motion the banner does not slide, and the outline stays, without fading, for as long as the banner shows": a static
/// outline that outlived its banner would warn about nothing.
#[gpui::test]
fn under_reduced_motion_the_outline_lasts_as_long_as_the_banner(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    cx.update(|_, cx| crate::ticker::set_reduced_motion(true, cx));
    search(cx, "perms:guarded");
    search(cx, "opencode");
    assert!(banner(cx).is_some(), "the premise: the banner shows");
    test_support::frame(cx);
    assert!(
        cx.debug_bounds("launcher-escalation-outline").is_some(),
        "the outline shows with it"
    );
    test_support::advance(cx, Duration::from_secs(5));
    test_support::frame(cx);
    assert!(
        cx.debug_bounds("launcher-escalation-outline").is_some(),
        "and stays while it shows"
    );
    test_support::click(cx, "launcher-escalation-dismiss");
    test_support::frame(cx);
    assert!(
        cx.debug_bounds("launcher-escalation-outline").is_none(),
        "and goes with it"
    );
}

/// A switch to Custom still marks its fixed YOLO pill. A template that selects a different registration takes
/// ownership of the agent choice, so Undo for the earlier switch must disappear with the old outline.
#[gpui::test]
fn custom_escalation_marks_yolo_until_a_template_switches_registrations(cx: &mut TestAppContext) {
    let first = super::view_tests::acme_agent();
    let other = farhelm_proto::custom_agents::CustomAgent {
        id: "other-code".into(),
        display_name: "Other Code".into(),
        ..first.clone()
    };
    let (mut helm, cx) = super::view_tests::launcher_over(
        cx,
        LaunchDraft::new(Some(1), "~".into(), None),
        vec![
            super::view_tests::fixture_hosts(&[0]),
            crate::session_list::tests::preferences(&[], None),
            CollectionState {
                collection: Collection::CustomAgents,
                meta: test_support::meta(&["acme-code", "other-code"]),
                entries: [first, other]
                    .into_iter()
                    .map(|agent| KeyedEntry {
                        key: agent.id.clone(),
                        value: serde_json::to_value(agent).unwrap(),
                    })
                    .collect(),
            },
            CollectionState {
                collection: Collection::Templates,
                meta: test_support::meta(&["other"]),
                entries: vec![KeyedEntry {
                    key: "other".into(),
                    value: json!({"name": "other", "fields": {"agent": "custom", "custom_agent": "other-code"}}),
                }],
            },
        ],
    );
    super::view_tests::answer_catalog(&mut helm, cx, Some(json!([])));
    cx.update(|_, cx| crate::ticker::set_reduced_motion(true, cx));
    search(cx, "harness:codex");
    search(cx, "perms:guarded");
    assert_eq!(draft(cx).agent.permissions, Some(LaunchPermission::Guarded));
    click_in_body(cx, "launcher-custom-acme-code");
    assert_eq!(draft(cx).agent.custom_agent.as_deref(), Some("acme-code"));
    assert!(banner(cx).is_some());
    assert!(cx.debug_bounds("launcher-escalation-outline").is_some());

    test_support::click(cx, "launcher-search-row");
    assert!(super::view_tests::search_focused(cx));
    search(cx, "tl:other");
    assert_eq!(draft(cx).agent.custom_agent.as_deref(), Some("other-code"));
    assert_eq!(banner(cx), None);
    assert!(cx.debug_bounds("launcher-escalation-outline").is_none());
}
