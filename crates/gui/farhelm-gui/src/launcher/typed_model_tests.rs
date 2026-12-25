//! Tests of a model typed into the launcher's model field and not confirmed with Enter, in the real main view over the
//! helm client's fake: that leaving the field applies it, that a launch never leaves it out, and what happens to text
//! that can't be applied (R-BFTM7). A launch that quietly used the model chosen before would run an agent, and spend
//! money, on something the user had already replaced on screen.
//!
//! The field's list, its rows and Enter are covered in `view_tests`; Replace with, Restart with and templates have
//! their own cases beside their own fixtures.

use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_proto::ui_channel::{Collection, CollectionState, KeyedEntry};
use farhelm_proto::{LaunchHarness, LaunchPermission};
use gpui::{TestAppContext, VisualTestContext};
use serde_json::json;

use super::draft::LaunchDraft;
use super::launch_tests::creates;
use super::view_tests::{
    Field, answer_catalog, click_in_body, codex, draft, fixture_hosts, focused, has_node,
    launch_help, launcher_on, model_catalog, model_text, name_of, shown_refusal,
};
use crate::test_support::{self, keys, settle};

/// What the launcher says when Launch is pressed over a model it could not apply.
const CHOOSE_A_MODEL: &str = "Not launched. Choose a model before launching";
/// The same while the text only waits for the model list.
const WAIT_FOR_MODELS: &str = "Not launched. Wait for the model list to load before launching";

/// The line under the model field, if one is drawn.
fn reason(cx: &mut VisualTestContext) -> Option<String> {
    name_of(cx, "launcher-model-error")
}

/// New on host1 with no agent type chosen and the model catalog read.
fn new_form(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    answer_catalog(&mut helm, cx, Some(model_catalog()));
    (helm, cx)
}

/// A Clone of a Guarded Codex session on gpt-5, the model catalog read: a complete draft with a model already in it,
/// so a launch that leaves the typed one out is seen to send gpt-5.
fn clone_form(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let source =
        super::draft_tests::session(codex(Some("gpt-5"), None, Some(LaunchPermission::Guarded)));
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::clone_of(&source, Some(1)));
    answer_catalog(&mut helm, cx, Some(model_catalog()));
    assert_eq!(
        model_text(cx),
        "gpt-5",
        "the premise: the source's model is chosen"
    );
    (helm, cx)
}

/// Click into the model field and type `text` there.
fn type_model(cx: &mut VisualTestContext, text: &str) {
    click_in_body(cx, "launcher-model");
    assert!(
        focused(cx, Field::Model),
        "the premise: the click focused the model field"
    );
    cx.simulate_input(text);
    settle(cx);
}

/// The model of the one create sent since the last call.
fn launched_model(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> Option<String> {
    let sent = creates(helm, cx);
    let [create] = &sent[..] else {
        panic!(
            "one press sent one create, not {} (the launcher says {:?})",
            sent.len(),
            shown_refusal(cx)
        );
    };
    model_of(create)
}

/// The model a create asks for.
fn model_of(create: &FakeCommand) -> Option<String> {
    let body = create.body.as_ref().expect("a create has a body");
    assert!(
        body["launch"]["harness"].is_string(),
        "the premise: an agent launch: {body}"
    );
    body["launch"]["model"].as_str().map(str::to_owned)
}

/// Use macOS's click rule from here on, where a click focuses no button and so leaves focus in the model field. The
/// shared harness runs under Linux's.
fn click_as_on_macos(cx: &mut VisualTestContext) {
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
}

/// What the user does between typing a model and clicking Launch.
#[derive(Clone, Copy, Debug)]
enum Between {
    Nothing,
    Tab,
    /// A click on the launcher's empty padding, which keeps focus in the field on every platform.
    EmptyClick,
}

/// The promise itself: the model on screen is the model that launches, whether the user presses Launch straight from
/// the field or leaves the field first. Specified, for New and for a Clone of a gpt-5 session, under Linux's and
/// macOS's click rules: with `my-model` typed, a click on Launch, or Tab or a click on empty space and then the click,
/// sends one create with `my-model`.
#[gpui::test]
fn launch_uses_the_model_typed_in_the_field(cx: &mut TestAppContext) {
    for clone in [false, true] {
        for macos in [false, true] {
            for between in [Between::Nothing, Between::Tab, Between::EmptyClick] {
                let mut window = cx.new_app();
                let (mut helm, cx) = if clone {
                    clone_form(&mut window)
                } else {
                    let (helm, cx) = new_form(&mut window);
                    test_support::click(cx, "launcher-harness-Codex");
                    (helm, cx)
                };
                if macos {
                    click_as_on_macos(cx);
                }
                let case = format!("clone: {clone}, macOS: {macos}, {between:?}");
                type_model(cx, "my-model");
                match between {
                    Between::Nothing => {}
                    Between::Tab => keys(cx, "tab"),
                    Between::EmptyClick => {
                        let panel = test_support::bounds(cx, "launcher");
                        let padding =
                            gpui::point(panel.left() + gpui::px(4.), panel.top() + gpui::px(4.));
                        cx.simulate_click(padding, gpui::Modifiers::none());
                        settle(cx);
                        assert!(
                            focused(cx, Field::Model),
                            "the premise: empty space keeps focus: {case}"
                        );
                    }
                }
                if !matches!(between, Between::Nothing) {
                    assert_eq!(draft(cx).agent.model.as_deref(), Some("my-model"), "{case}");
                    assert_eq!(
                        model_text(cx),
                        "my-model",
                        "the field shows the choice: {case}"
                    );
                    assert!(
                        !has_node(cx, "launcher-model-list"),
                        "the list closed: {case}"
                    );
                }
                test_support::click(cx, "launcher-launch");
                assert_eq!(
                    launched_model(&mut helm, cx).as_deref(),
                    Some("my-model"),
                    "{case}"
                );
            }
        }
    }
}

/// A half-typed filter must not become a model id when the user has moved to a row, and a row the user only passed
/// over is no choice. Specified, in a Clone of a gpt-5 session: `mini` typed and the arrows moved to gpt-5-mini,
/// leaving picks gpt-5-mini; nothing typed and the arrows moved to the same row, leaving keeps gpt-5.
#[gpui::test]
fn leaving_picks_the_highlighted_row_only_after_typing(cx: &mut TestAppContext) {
    for (typed, chosen) in [("mini", "gpt-5-mini"), ("", "gpt-5")] {
        let mut window = cx.new_app();
        let (_helm, cx) = clone_form(&mut window);
        type_model(cx, typed);
        for _ in 0..4 {
            if super::view_tests::selected_state(cx, "launcher-model-option-Codex-gpt-5-mini")
                == Some(true)
            {
                break;
            }
            keys(cx, "down");
        }
        assert_eq!(
            super::view_tests::selected_state(cx, "launcher-model-option-Codex-gpt-5-mini"),
            Some(true),
            "the premise: the arrows reached gpt-5-mini"
        );
        keys(cx, "tab");
        assert_eq!(draft(cx).agent.model.as_deref(), Some(chosen), "{typed:?}");
        assert_eq!(model_text(cx), chosen);
    }
}

/// The user chose a row, not the letters that filtered it, so once the row is gone nothing stands in for it
/// (R-0S9JG, R-WHFSN). Specified: `mini` typed with its Codex row highlighted, the agent type becomes Claude under the
/// open list; two clicks on Launch send nothing, and the field keeps the text and says that the option is gone.
/// Pressing Enter on the kept text is the user asking for it as text, so it becomes the model.
#[gpui::test]
fn a_filter_whose_row_left_the_list_is_never_launched(cx: &mut TestAppContext) {
    let (mut helm, cx) = clone_form(cx);
    type_model(cx, "mini");
    keys(cx, "down down");
    let row = "launcher-model-option-Codex-gpt-5-mini";
    assert_eq!(
        super::view_tests::selected_state(cx, row),
        Some(true),
        "the premise: the arrows reached gpt-5-mini"
    );
    super::folder_default_tests::edit_draft(cx, |draft| {
        draft.agent.harness = Some(LaunchHarness::Claude);
    });
    assert!(!has_node(cx, row), "the premise: the row left the list");
    for press in 1..=2 {
        test_support::click(cx, "launcher-launch");
        assert!(creates(&mut helm, cx).is_empty(), "press {press}");
        assert_eq!(model_text(cx), "mini", "press {press}");
        assert_eq!(
            reason(cx).as_deref(),
            Some("That option is no longer available. Pick another from the list.")
        );
        assert_eq!(shown_refusal(cx).as_deref(), Some(CHOOSE_A_MODEL));
    }
    click_in_body(cx, "launcher-model");
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.model.as_deref(), Some("mini"));
    assert_eq!(reason(cx), None);
}

/// Text that can't be applied is neither lost nor launched over, and fixing what it names is enough: the user should
/// not have to type it again, or press Launch twice. Specified, in New with no agent type: `my-model` typed and Launch
/// clicked sends nothing, keeps the text with its reason, and says to choose a model; so it stays after going back to
/// the field and leaving again; after choosing Codex the next click launches with it.
#[gpui::test]
fn a_model_without_an_agent_waits_for_one(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_form(cx);
    type_model(cx, "my-model");
    let needs_agent = Some("Choose an agent before entering a custom model ID.");
    let refused = |helm: &mut FakeHelm, cx: &mut VisualTestContext, when: &str| {
        test_support::click(cx, "launcher-launch");
        assert!(creates(helm, cx).is_empty(), "{when}");
        assert_eq!(shown_refusal(cx).as_deref(), Some(CHOOSE_A_MODEL), "{when}");
        assert_eq!(model_text(cx), "my-model", "{when}");
        assert_eq!(reason(cx).as_deref(), needs_agent, "{when}");
    };
    refused(&mut helm, cx, "pressed from the field");
    click_in_body(cx, "launcher-model");
    assert!(focused(cx, Field::Model), "the premise: back in the field");
    assert_eq!(model_text(cx), "my-model", "the text is there to correct");
    assert_eq!(reason(cx).as_deref(), needs_agent);
    keys(cx, "tab");
    refused(&mut helm, cx, "pressed after a second visit");

    test_support::click(cx, "launcher-harness-Codex");
    assert_eq!(draft(cx).agent.model.as_deref(), Some("my-model"));
    assert_eq!(reason(cx), None, "the reason went with its cause");
    test_support::click(cx, "launcher-launch");
    assert_eq!(launched_model(&mut helm, cx).as_deref(), Some("my-model"));
}

/// The same on macOS, where the click on the agent type leaves focus in the model field. That must not read as the
/// user still typing there, or the text would wait on with nothing said about it. Specified, in New with no agent type
/// under macOS's click rule: `my-model` typed and Launch clicked is refused with its reason; a click on Codex applies
/// the text, and the next click on Launch sends it.
#[gpui::test]
fn on_macos_choosing_the_agent_applies_the_waiting_model(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_form(cx);
    click_as_on_macos(cx);
    type_model(cx, "my-model");
    test_support::click(cx, "launcher-launch");
    assert!(creates(&mut helm, cx).is_empty());
    assert!(reason(cx).is_some(), "the premise: the text was refused");
    test_support::click(cx, "launcher-harness-Codex");
    assert!(
        focused(cx, Field::Model),
        "the premise: the click left focus in the field"
    );
    assert_eq!(draft(cx).agent.model.as_deref(), Some("my-model"));
    assert_eq!(reason(cx), None);
    test_support::click(cx, "launcher-launch");
    assert_eq!(launched_model(&mut helm, cx).as_deref(), Some("my-model"));
}

/// Going back to correct refused text must work when focus never left the field, which gives it no new focus to open
/// the list on. Without the list the arrows do nothing, and Escape would close the launcher with everything in it.
/// Specified, in New with no agent type under macOS's click rule: `my-model` refused by a click on Launch, a click on
/// the field opens the list with the text and reason kept; Escape then discards the text and leaves the launcher open.
#[gpui::test]
fn clicking_back_to_refused_text_opens_its_list(cx: &mut TestAppContext) {
    let (_helm, cx) = new_form(cx);
    click_as_on_macos(cx);
    type_model(cx, "my-model");
    test_support::click(cx, "launcher-launch");
    assert!(
        focused(cx, Field::Model) && !has_node(cx, "launcher-model-list"),
        "the premise: the list closed and focus stayed"
    );
    click_in_body(cx, "launcher-model");
    assert!(has_node(cx, "launcher-model-list"));
    assert_eq!(model_text(cx), "my-model");
    assert!(reason(cx).is_some());
    keys(cx, "escape");
    assert_eq!(model_text(cx), "Harness default");
    assert_eq!(reason(cx), None);
    assert!(has_node(cx, "launcher"), "the launcher is still open");
}

/// Text kept on the Agent tab must not reach over and pull the user off the Command tab, where a press of Launch would
/// then start an agent instead of their command. Specified, in New with no agent type and the model list unread:
/// `sonnet` typed and left waiting, the Command tab chosen; the list answering changes neither the tab nor the agent;
/// back on the Agent tab the word is applied.
#[gpui::test]
fn the_model_list_arriving_leaves_the_command_tab_alone(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    type_model(cx, "sonnet");
    keys(cx, "tab");
    assert_eq!(
        reason(cx).as_deref(),
        Some("Models are still loading."),
        "the premise: the word waits for the list"
    );
    test_support::click(cx, "launcher-tabs-Command");
    answer_catalog(
        &mut helm,
        cx,
        Some(
            json!([{ "id": "claude-sonnet-9", "family": "sonnet", "harness": "claude", "efforts": [] }]),
        ),
    );
    assert_eq!(draft(cx).tab, super::draft::Tab::Command);
    assert_eq!(draft(cx).agent.harness, None);
    test_support::click(cx, "launcher-tabs-Agent");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Claude));
    assert_eq!(draft(cx).agent.model.as_deref(), Some("claude-sonnet-9"));
    assert_eq!(reason(cx), None);
}

/// A family word names a model only once the list is read, and the user has already moved on by then. Specified, in New
/// with Claude chosen and the read unanswered: `sonnet` typed and Launch clicked sends nothing, says to wait, and
/// keeps the word with "Models are still loading."; the answer applies the word's model; a failed read says so under
/// the field instead, and Launch asks for a model. The same under macOS's click rule, where the click on Launch leaves
/// focus in the field.
#[gpui::test]
fn a_family_word_is_applied_when_the_model_list_arrives(cx: &mut TestAppContext) {
    for (answered, macos) in [(true, false), (false, false), (true, true), (false, true)] {
        let mut window = cx.new_app();
        let (mut helm, cx) = launcher_on(&mut window, LaunchDraft::new(Some(1), "~".into(), None));
        if macos {
            click_as_on_macos(cx);
        }
        test_support::click(cx, "launcher-harness-Claude");
        type_model(cx, "sonnet");
        test_support::click(cx, "launcher-launch");
        assert_eq!(reason(cx).as_deref(), Some("Models are still loading."));
        assert_eq!(shown_refusal(cx).as_deref(), Some(WAIT_FOR_MODELS));
        assert_eq!(draft(cx).agent.model, None, "the word is no model id");
        answer_catalog(
            &mut helm,
            cx,
            answered
                .then(|| json!([{ "id": "claude-sonnet-9", "family": "sonnet", "harness": "claude", "efforts": [] }])),
        );
        if answered {
            assert_eq!(draft(cx).agent.model.as_deref(), Some("claude-sonnet-9"));
            assert_eq!(model_text(cx), "claude-sonnet-9");
            assert_eq!(reason(cx), None);
            test_support::click(cx, "launcher-launch");
            assert_eq!(
                launched_model(&mut helm, cx).as_deref(),
                Some("claude-sonnet-9")
            );
        } else {
            assert_eq!(draft(cx).agent.model, None);
            assert_eq!(model_text(cx), "sonnet");
            assert!(
                reason(cx).is_some_and(|line| line.contains("the model list didn't load")),
                "{:?}",
                reason(cx)
            );
            test_support::click(cx, "launcher-launch");
            assert_eq!(shown_refusal(cx).as_deref(), Some(CHOOSE_A_MODEL));
            assert!(creates(&mut helm, cx).is_empty());
        }
    }
}

/// Text never changes under the user's caret (R-RBT5F): the list arriving is no reason to act on a word they may still
/// be typing. Specified: `sonnet` typed under Claude and the field still focused, the answer leaves the text and the
/// draft alone; leaving the field then applies it.
#[gpui::test]
fn the_model_list_arriving_changes_no_text_being_typed(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    test_support::click(cx, "launcher-harness-Claude");
    type_model(cx, "sonnet");
    answer_catalog(&mut helm, cx, Some(model_catalog()));
    assert!(focused(cx, Field::Model), "the premise: still in the field");
    assert_eq!(model_text(cx), "sonnet");
    assert_eq!(draft(cx).agent.model, None);
    keys(cx, "tab");
    assert_eq!(draft(cx).agent.model.as_deref(), Some("sonnet"));
}

/// Escape is how the user takes typed text back, so nothing of it may launch. Specified, in a Clone of a gpt-5
/// session: `my-model` typed, Escape, then Launch sends gpt-5.
#[gpui::test]
fn a_model_discarded_with_escape_is_not_launched(cx: &mut TestAppContext) {
    let (mut helm, cx) = clone_form(cx);
    type_model(cx, "my-model");
    keys(cx, "escape");
    assert_eq!(model_text(cx), "gpt-5");
    test_support::click(cx, "launcher-launch");
    assert_eq!(launched_model(&mut helm, cx).as_deref(), Some("gpt-5"));
}

/// After Escape or Enter the field shows the chosen model to a user who may well type again, and that text must not
/// become part of the new one: a model named "Harness defaultopus" doesn't exist. Specified, in New under Codex:
/// `first` typed, Escape, then `second` typed, with or without a click into the field before it, launches `second`;
/// the same with Enter in place of Escape.
#[gpui::test]
fn typing_again_replaces_the_model_shown(cx: &mut TestAppContext) {
    for ended_by in ["escape", "enter"] {
        for click_first in [false, true] {
            let mut window = cx.new_app();
            let (mut helm, cx) = new_form(&mut window);
            test_support::click(cx, "launcher-harness-Codex");
            type_model(cx, "first");
            keys(cx, ended_by);
            assert!(
                focused(cx, Field::Model) && !model_text(cx).is_empty(),
                "the premise: the field shows a model and has focus"
            );
            if click_first {
                click_in_body(cx, "launcher-model");
                assert_eq!(model_text(cx), "", "a click empties the field");
                assert!(has_node(cx, "launcher-model-list"), "and opens its list");
            }
            cx.simulate_input("second");
            settle(cx);
            assert_eq!(model_text(cx), "second");
            test_support::click(cx, "launcher-launch");
            assert_eq!(
                launched_model(&mut helm, cx).as_deref(),
                Some("second"),
                "{ended_by}, click first: {click_first}"
            );
        }
    }
}

/// The latest choice of a model wins, wherever it was made. Specified: with `my-model` refused for want of an agent
/// type, gpt-5-mini picked in the search box replaces the text and its reason, and is what launches.
#[gpui::test]
fn a_model_picked_by_search_replaces_refused_text(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_form(cx);
    type_model(cx, "my-model");
    keys(cx, "tab");
    assert!(reason(cx).is_some(), "the premise: the text was refused");
    test_support::click(cx, "launcher-search-row");
    cx.simulate_input("gpt-5-mini");
    settle(cx);
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.model.as_deref(), Some("gpt-5-mini"));
    assert_eq!(model_text(cx), "gpt-5-mini");
    assert_eq!(reason(cx), None);
    test_support::click(cx, "launcher-launch");
    assert_eq!(launched_model(&mut helm, cx).as_deref(), Some("gpt-5-mini"));
}

/// A reason that appears as the user presses must not push the control they are pressing out from under the pointer, or
/// that click does nothing. Specified, in New with no agent type: `my-model` typed and More options clicked; while the
/// button is down More options has not moved, and once it is up More options has opened and the reason shows.
#[gpui::test]
fn a_new_reason_does_not_move_the_control_being_clicked(cx: &mut TestAppContext) {
    let (_helm, cx) = new_form(cx);
    // Shown and hidden again, which scrolls the body to where More options can be clicked.
    click_in_body(cx, "launcher-more-options");
    click_in_body(cx, "launcher-more-options");
    assert!(!has_node(cx, "launcher-wrapper"), "the premise: closed");
    type_model(cx, "my-model");
    let before = test_support::bounds(cx, "launcher-more-options");
    // Its right end, clear of the model list, which floats over the left of it.
    let at = gpui::point(before.right() - gpui::px(12.), before.center().y);
    let list = test_support::bounds(cx, "launcher-model-list");
    assert!(
        !list.contains(&at),
        "the premise: the press misses the list"
    );
    cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
    cx.simulate_mouse_down(at, gpui::MouseButton::Left, gpui::Modifiers::none());
    settle(cx);
    assert_eq!(
        test_support::bounds(cx, "launcher-more-options"),
        before,
        "nothing moved under the pressed pointer"
    );
    cx.simulate_mouse_up(at, gpui::MouseButton::Left, gpui::Modifiers::none());
    settle(cx);
    assert!(has_node(cx, "launcher-wrapper"), "the click opened it");
    assert!(reason(cx).is_some(), "and the reason shows");
}

/// A custom agent has a model field of its own that takes any id, so text that was only waiting for an agent type goes
/// there rather than being lost. Specified, in New with `my-model` refused for want of an agent type: choosing a
/// registered custom agent makes `my-model` its model.
#[gpui::test]
fn a_custom_agent_takes_the_typed_model(cx: &mut TestAppContext) {
    let acme = super::view_tests::acme_agent();
    let (mut helm, cx) = super::view_tests::launcher_over(
        cx,
        LaunchDraft::new(Some(1), "~".into(), None),
        vec![
            fixture_hosts(&[0]),
            CollectionState {
                collection: Collection::CustomAgents,
                meta: test_support::meta(&[&acme.id]),
                entries: vec![KeyedEntry {
                    key: acme.id.clone(),
                    value: json!(acme),
                }],
            },
        ],
    );
    answer_catalog(&mut helm, cx, Some(model_catalog()));
    type_model(cx, "my-model");
    keys(cx, "tab");
    assert!(reason(cx).is_some(), "the premise: the text was refused");
    click_in_body(cx, "launcher-custom-acme-code");
    let agent = draft(cx).agent;
    assert_eq!(agent.custom_agent.as_deref(), Some("acme-code"));
    assert_eq!(agent.model.as_deref(), Some("my-model"));
}

/// Going to another app is not finishing with the field, so it chooses nothing. Text still being typed is dropped
/// there, a known gap of R-BFTM7; text already refused stays, since Launch is still refused because of it. Specified,
/// in New: `my-model` typed under Codex, the window going inactive leaves no model chosen; typed with no agent type
/// and refused, it is still there with its reason after the window went inactive with the field focused.
#[gpui::test]
fn switching_to_another_app_applies_no_typed_model(cx: &mut TestAppContext) {
    let mut window = cx.new_app();
    {
        let (_helm, cx) = new_form(&mut window);
        test_support::click(cx, "launcher-harness-Codex");
        type_model(cx, "my-model");
        cx.deactivate_window();
        settle(cx);
        assert_eq!(draft(cx).agent.model, None);
        assert_eq!(model_text(cx), "Harness default");
    }
    let (_helm, cx) = new_form(cx);
    type_model(cx, "my-model");
    keys(cx, "enter");
    assert!(reason(cx).is_some(), "the premise: the text was refused");
    cx.deactivate_window();
    settle(cx);
    assert!(
        cx.update(|window, _| !window.is_window_active()),
        "the premise: the window is inactive"
    );
    assert_eq!(model_text(cx), "my-model");
    assert!(reason(cx).is_some());
}

/// A refusal must name something the user can see and correct, so kept text counts only where the model field is
/// shown. Specified, in New with `my-model` refused for want of an agent type: Bash, and a command on the Command tab,
/// each launch without a model; Grok makes Launch ready (its launch would first ask about its hooks), and Codex chosen
/// after it shows no trace of the text.
#[gpui::test]
fn kept_text_does_not_block_a_launch_without_a_model_field(cx: &mut TestAppContext) {
    for chip in [
        "launcher-harness-Grok Build 2.x",
        "launcher-shells-Bash",
        "launcher-tabs-Command",
    ] {
        let mut window = cx.new_app();
        let (mut helm, cx) = new_form(&mut window);
        type_model(cx, "my-model");
        keys(cx, "tab");
        assert!(reason(cx).is_some(), "the premise: the text was refused");
        test_support::click(cx, chip);
        if chip == "launcher-tabs-Command" {
            super::folder_default_tests::edit_draft(cx, |draft| {
                draft.edit_command("true".into());
                draft.choose_command_yolo(false);
            });
        }
        assert_eq!(launch_help(cx).as_deref(), Some("Start the session"));
        if chip.contains("Grok") {
            test_support::click(cx, "launcher-harness-Codex");
            assert_eq!(model_text(cx), "Harness default");
            assert_eq!(reason(cx), None);
            continue;
        }
        test_support::click(cx, "launcher-launch");
        let sent = creates(&mut helm, cx);
        assert_eq!(sent.len(), 1, "{chip}: {:?}", shown_refusal(cx));
        let body = sent[0].body.as_ref().unwrap();
        assert!(!body.to_string().contains("my-model"), "{chip}: {body}");
    }
}
