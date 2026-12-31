//! Tests of a model typed into the launcher's model field, in the real main view over the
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
    Field, answer_catalog, click_in_body, codex, draft, field_words, fixture_hosts, focused,
    has_node, launch_help, launcher_on, model_catalog, model_text, name_of, selected_state,
    shown_refusal,
};
use crate::test_support::{self, keys, settle};

/// The line under text that waited for the model list while the user stayed in the field.
const LIST_ARRIVED: &str = "Model list loaded. Press Enter to apply what you typed.";
/// The line under a highlighted row, or its filter, that left the list.
const ROW_GONE: &str = "That option is no longer available. Pick another from the list.";
/// What the launcher says when Launch is pressed over a model it could not apply.
const CHOOSE_A_MODEL: &str = "Not launched. Choose a model before launching";
/// The same while the text only waits for the model list.
const WAIT_FOR_MODELS: &str = "Not launched. Wait for the model list to load before launching";

/// The line under the model field, if one is drawn.
fn reason(cx: &mut VisualTestContext) -> Option<String> {
    name_of(cx, "launcher-model-error")
}

/// A point on the bare edge of the form beside the model field, where a press gives nothing focus.
fn beside_the_field(cx: &mut VisualTestContext) -> gpui::Point<gpui::Pixels> {
    let body = test_support::bounds(cx, "launcher-body");
    let field = test_support::frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some("launcher-model"))
        .expect("the model field is drawn")
        .bounds;
    let at = gpui::point(body.left() + gpui::px(3.), field.center().y);
    assert!(
        body.contains(&at) && !field.contains(&at),
        "the premise: beside the field, in the form"
    );
    at
}

/// Click there.
fn click_beside_the_field(cx: &mut VisualTestContext) {
    let at = beside_the_field(cx);
    cx.simulate_click(at, gpui::Modifiers::none());
    settle(cx);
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
    let (mut helm, cx) = clone_with_id(cx, "gpt-5");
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

/// A filter and Enter must agree about pasted whitespace, or the row being picked won't be highlighted.
#[gpui::test]
fn a_spaced_family_word_filters_and_highlights_its_model(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    answer_catalog(
        &mut helm,
        cx,
        Some(json!([
            {"id":"gpt-6-luna", "family":"luna", "harness":"codex", "efforts":[]},
            {"id":"gpt-6-astra", "family":"astra", "harness":"codex", "efforts":[]}
        ])),
    );
    test_support::click(cx, "launcher-harness-Codex");
    type_model(cx, " luna ");
    assert_eq!(
        super::view_tests::selected_state(cx, "launcher-model-option-Codex-gpt-6-luna"),
        Some(true)
    );
    assert!(!has_node(cx, "launcher-model-option-Codex-gpt-6-astra"));
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.model.as_deref(), Some("gpt-6-luna"));
}

/// Spaces alone mustn't block launching a Clone's existing model. With nothing typed, leaving after browsing
/// the default row mustn't pick it either.
#[gpui::test]
fn spaces_alone_keep_the_chosen_model(cx: &mut TestAppContext) {
    for key in ["tab", "enter", "down tab"] {
        let mut window = cx.new_app();
        let (mut helm, cx) = clone_form(&mut window);
        type_model(cx, "   ");
        assert_eq!(model_text(cx), "   ");
        keys(cx, key);
        assert_eq!(model_text(cx), "gpt-5");
        assert_eq!(reason(cx), None);
        test_support::click(cx, "launcher-launch");
        assert_eq!(launched_model(&mut helm, cx).as_deref(), Some("gpt-5"));
    }
}

/// A model needs an agent before its spelling can be checked. Choosing one retries the text immediately,
/// and a failed retry must keep the text editable and stop Launch from using the default.
#[gpui::test]
fn invalid_text_waits_for_an_agent_then_blocks_launch(cx: &mut TestAppContext) {
    for id in ["GPT 6 Luna", "{cwd}"] {
        let mut window = cx.new_app();
        let (mut helm, cx) = new_form(&mut window);
        let pasted = format!(" {id} ");
        type_model(cx, &pasted);
        keys(cx, "enter");
        assert_eq!(reason(cx).as_deref(), Some(super::model::NEEDS_HARNESS));
        test_support::click(cx, "launcher-harness-Codex");
        let expected = LaunchHarness::Codex
            .validate_builtin_model_id(id)
            .unwrap_err();
        assert_eq!(reason(cx).as_ref(), Some(&expected));
        assert_eq!(model_text(cx), pasted);
        test_support::click(cx, "launcher-launch");
        assert!(creates(&mut helm, cx).is_empty());
        assert_eq!(shown_refusal(cx).as_deref(), Some(CHOOSE_A_MODEL));
        assert_eq!(reason(cx), Some(expected));
        assert_eq!(model_text(cx), pasted);
    }
}

/// Enter leaves the choices open so the user can still pick Agent default. The list must leave the
/// provider remedy visible, even when it opens below Model (R-BFTM7, R-DZD9X).
#[gpui::test]
fn model_choices_leave_the_provider_remedy_visible(cx: &mut TestAppContext) {
    let (_helm, cx) = new_form(cx);
    cx.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(1400.)));
    settle(cx);
    click_in_body(cx, "launcher-harness-OpenCode");
    type_model(cx, "anthropic/claude-x");
    keys(cx, "enter");
    assert!(reason(cx).is_some_and(|line| line.contains("Agent default")));
    let error = test_support::frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some("launcher-model-error"))
        .expect("the provider refusal is drawn");
    let list = test_support::bounds(cx, "launcher-model-list");
    assert!(
        list.top() >= error.bounds.bottom(),
        "expected suggestions below the remedy, got {list:?} and {:?}",
        error.bounds
    );
    keys(cx, "escape");
    assert!(!has_node(cx, "launcher-model-list"));
    assert_eq!(reason(cx), None);
}

/// The space above a warning is outside Model even though the list opens below both. Clicking
/// there must apply the highlighted default while the field still has focus (R-BFTM7).
#[gpui::test]
fn pressing_the_gap_above_a_model_error_applies_the_highlight(cx: &mut TestAppContext) {
    let (_helm, cx) = clone_form(cx);
    type_model(cx, "bad id");
    keys(cx, "enter down");
    assert!(has_node(cx, "launcher-model-list"));
    assert_eq!(draft(cx).agent.model.as_deref(), Some("gpt-5"));
    let nodes = test_support::frame(cx);
    let bounds = |id| {
        nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .unwrap()
            .bounds
    };
    let input = bounds("launcher-model");
    let error = bounds("launcher-model-error");
    assert!(error.top() > input.bottom());
    let gap = gpui::point(input.center().x, (input.bottom() + error.top()) / 2.);
    cx.simulate_click(gap, gpui::Modifiers::none());
    settle(cx);
    assert!(focused(cx, Field::Model));
    assert!(!has_node(cx, "launcher-model-list"));
    assert_eq!(reason(cx), None);
    assert_eq!(draft(cx).agent.model, None);
}

/// The provider refusal belongs to the selected agent. Switching to Pi should use the kept ID on the first
/// click, without making the user retype it or confirm it again.
#[gpui::test]
fn a_provider_refusal_clears_when_the_agent_accepts_it(cx: &mut TestAppContext) {
    let (_helm, cx) = new_form(cx);
    let id = "anthropic/claude-x";
    type_model(cx, id);
    keys(cx, "tab");
    assert_eq!(reason(cx).as_deref(), Some(super::model::NEEDS_HARNESS));
    click_in_body(cx, "launcher-harness-OpenCode");
    assert_eq!(model_text(cx), id);
    assert_eq!(
        reason(cx),
        LaunchHarness::OpenCode.validate_builtin_model_id(id).err()
    );
    assert!(reason(cx).is_some_and(|line| line.contains("Agent default")));
    click_in_body(cx, "launcher-harness-Pi");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Pi));
    assert_eq!(draft(cx).agent.model.as_deref(), Some(id));
    assert_eq!(reason(cx), None);
}

/// The promise itself: the model on screen is the model that launches, whether the user presses Launch straight from
/// the field or leaves the field first. Specified, for New and for a Clone of a gpt-5 session, under Linux's and
/// macOS's click rules: with ` my-model ` typed, a click on Launch, or Tab or a click on empty space and then the click,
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
                type_model(cx, " my-model ");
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
    assert_eq!(model_text(cx), "");
    assert_eq!(field_words(cx), ["Agent default"]);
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
/// with Claude chosen and the read unanswered: ` sonnet ` typed and Launch clicked sends nothing, says to wait, and
/// keeps the word with "Models are still loading."; the answer applies the word's model; a failed read says so under
/// the field instead, and Launch asks for a model. Under macOS's click rule the click on Launch leaves focus in the
/// field, so the answer changes only the reason (R-RBT5F), and a later click on Launch, or Enter, applies the word. That
/// click must also launch: applying the word on the press answers the footer's refusal, and losing that line before the
/// release would move the button from under the pointer.
#[gpui::test]
fn a_family_word_is_applied_when_the_model_list_arrives(cx: &mut TestAppContext) {
    for (answered, macos, applied_by) in [
        (true, false, "the answer"),
        (false, false, ""),
        (true, true, "enter"),
        (true, true, "launch"),
        (false, true, ""),
    ] {
        let mut window = cx.new_app();
        let (mut helm, cx) = launcher_on(&mut window, LaunchDraft::new(Some(1), "~".into(), None));
        if macos {
            click_as_on_macos(cx);
        }
        test_support::click(cx, "launcher-harness-Claude");
        type_model(cx, " sonnet ");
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
            if macos {
                assert_eq!(
                    model_text(cx),
                    " sonnet ",
                    "no text changes under the caret"
                );
                assert_eq!(draft(cx).agent.model, None);
                assert_eq!(reason(cx).as_deref(), Some(LIST_ARRIVED));
            }
            if applied_by == "enter" {
                keys(cx, "enter");
            }
            if applied_by != "launch" {
                assert_eq!(draft(cx).agent.model.as_deref(), Some("claude-sonnet-9"));
                assert_eq!(model_text(cx), "claude-sonnet-9");
                assert_eq!(reason(cx), None);
            }
            test_support::click(cx, "launcher-launch");
            assert_eq!(
                launched_model(&mut helm, cx).as_deref(),
                Some("claude-sonnet-9")
            );
        } else {
            assert_eq!(draft(cx).agent.model, None);
            assert_eq!(model_text(cx), " sonnet ");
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

/// Fail the catalog read before picking Antigravity so the ordered channel can answer the setup read.
fn setup_with_default_model(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    answer_catalog(&mut helm, cx, None);
    assert!(has_node(cx, "launcher-catalog-error"));
    test_support::click(cx, "launcher-harness-Antigravity");
    settle(cx);
    let [read] = &helm.commands()[..] else {
        panic!("expected only the setup read");
    };
    assert_eq!(read.path, "/api/agent-hook-setup/antigravity");
    helm.reply(read.id, 200, Some(json!({"enabled": false})));
    settle(cx);
    assert!(has_node(cx, "hook-setup-consent"));
    (helm, cx)
}

/// Leaving Model keeps a family word that needs the catalog, alongside the open setup question.
fn setup_with_unresolved_model(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let (helm, cx) = setup_with_default_model(cx);
    type_model(cx, "neon");
    keys(cx, "tab");
    assert!(!focused(cx, Field::Model));
    assert!(!has_node(cx, "launcher-model-list"));
    assert_eq!(model_text(cx), "neon");
    assert_eq!(draft(cx).agent.model, None);
    assert!(reason(cx).is_some_and(|line| line.contains("the model list didn't load")));
    (helm, cx)
}

/// Leave the setting write unanswered. The test must reach the hold even when Model has no usable choice.
fn start_setup_save(helm: &mut FakeHelm, cx: &mut VisualTestContext, answer: &'static str) -> u64 {
    test_support::click(cx, answer);
    settle(cx);
    let [write] = &helm.commands()[..] else {
        panic!("expected only the setup write for {answer}");
    };
    assert_eq!(write.method, farhelm_helm_client::Method::Put);
    if answer == "prompt-confirm" {
        assert_eq!(write.path, "/api/agent-hook-setup/antigravity");
        assert_eq!(write.body, Some(json!({"enabled": true})));
    } else {
        assert_eq!(write.path, "/api/preferences");
        assert_eq!(
            write.body,
            Some(json!({"antigravity_hook_hint_dismissed": true}))
        );
    }
    write.id
}

/// Focus can stay in Model as the save finishes. Even after moving the caret, typing must never
/// send the display label as part of the custom model ID.
#[gpui::test]
fn focusing_model_during_a_setup_save_keeps_the_label_out_of_the_id(cx: &mut TestAppContext) {
    let (mut helm, cx) = setup_with_default_model(cx);
    assert_eq!(model_text(cx), "Agent default");
    let write = start_setup_save(&mut helm, cx, "prompt-alternative-0");
    click_in_body(cx, "launcher-model");
    assert!(focused(cx, Field::Model));
    helm.reply(write, 204, None);
    test_support::show_next_frame(cx);
    assert!(focused(cx, Field::Model));
    keys(cx, "home");
    cx.simulate_input("custom-id");
    settle(cx);
    assert_eq!(model_text(cx), "custom-id");
    test_support::click(cx, "launcher-launch");
    assert_eq!(launched_model(&mut helm, cx).as_deref(), Some("custom-id"));
}

/// Escape normally discards the model filter. While Restart setup holds the draft, focusing Model
/// must leave the list closed and preserve both the unresolved word and why it blocks Launch.
#[gpui::test]
fn escape_keeps_the_unapplied_model_during_a_setup_save(cx: &mut TestAppContext) {
    let (mut helm, cx) = setup_with_unresolved_model(cx);
    let error = reason(cx).unwrap();
    start_setup_save(&mut helm, cx, "prompt-alternative-0");
    click_in_body(cx, "launcher-model");
    assert!(focused(cx, Field::Model));
    assert!(!has_node(cx, "launcher-model-list"));
    assert_eq!(model_text(cx), "neon");
    keys(cx, "escape");
    assert!(!has_node(cx, "launcher-model-list"));
    assert!(has_node(cx, "hook-setup-consent"));
    assert_eq!(model_text(cx), "neon");
    assert_eq!(reason(cx), Some(error));
    assert_eq!(draft(cx).agent.model, None);
    assert!(helm.commands().is_empty());
}

/// A list that arrives after the user left Model normally applies the family word immediately. During a setup
/// save the word must wait. Once released it applies without another edit, but the draft wasn't ready when the
/// user answered, so even Set up and launch still needs a fresh press.
#[gpui::test]
fn the_model_list_arriving_during_a_setup_save_applies_the_word_after_release(
    cx: &mut TestAppContext,
) {
    for answer in ["prompt-alternative-0", "prompt-confirm"] {
        let mut app = cx.new_app();
        let (mut helm, cx) = setup_with_unresolved_model(&mut app);
        click_in_body(cx, "launcher-catalog-retry");
        settle(cx);
        let [retry] = &helm.commands()[..] else {
            panic!("expected only the catalog retry");
        };
        assert_eq!(retry.path, "/api/launch-catalog");
        assert_eq!(reason(cx).as_deref(), Some("Models are still loading."));
        assert_eq!(
            launch_help(cx).as_deref(),
            Some("Wait for the model list to load before launching")
        );
        // Waiting for hover help also starts the folder check. Its reply must
        // follow the catalog and precede the preference write on the same lane.
        let [check] = &helm.commands()[..] else {
            panic!("expected only the initial folder check");
        };
        assert_eq!(check.path, "/api/browse-directory");
        assert_eq!(check.body.as_ref().unwrap()["membership_only"], json!(true));
        let write = start_setup_save(&mut helm, cx, answer);
        assert!(
            !focused(cx, Field::Model),
            "focus alone would defer the edit"
        );
        helm.reply(
            retry.id,
            200,
            Some(json!([{
                "id": "gemini-4-neon", "family": "neon", "harness": "antigravity", "efforts": []
            }])),
        );
        helm.reply(
            check.id,
            200,
            Some(
                json!({"cwd": "/home/user", "parent": "/home", "children": [], "truncated": false}),
            ),
        );
        settle(cx);
        assert_eq!(
            name_of(cx, "launcher-model-hint").as_deref(),
            Some("1 for Antigravity")
        );
        assert_eq!(model_text(cx), "neon");
        assert_eq!(draft(cx).agent.model, None);
        assert!(has_node(cx, "hook-setup-consent"));
        assert!(helm.commands().is_empty());

        helm.reply(write, 204, None);
        test_support::show_next_frame(cx);
        assert!(!has_node(cx, "hook-setup-consent"));
        assert_eq!(
            has_node(cx, "launcher-hook-setup-saved"),
            answer == "prompt-confirm"
        );
        assert_eq!(draft(cx).agent.model.as_deref(), Some("gemini-4-neon"));
        assert_eq!(model_text(cx), "gemini-4-neon");
        assert_eq!(reason(cx), None);
        assert!(
            helm.commands().is_empty(),
            "the answer authorized no launch"
        );
        test_support::click(cx, "launcher-launch");
        assert_eq!(
            launched_model(&mut helm, cx).as_deref(),
            Some("gemini-4-neon")
        );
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
/// become part of the new one: a model named "Agent defaultopus" doesn't exist. Specified, in New under Codex:
/// `first` typed, Escape, then `second` typed, directly, after a click into the field, or after Home, launches `second`;
/// the same with Enter in place of Escape, except that Home there is how the user edits the id in place.
#[gpui::test]
fn typing_again_replaces_the_model_shown(cx: &mut TestAppContext) {
    for ended_by in ["escape", "enter"] {
        for first in ["", "click", "home"] {
            let mut window = cx.new_app();
            let (mut helm, cx) = new_form(&mut window);
            test_support::click(cx, "launcher-harness-Codex");
            type_model(cx, "first");
            keys(cx, ended_by);
            let shown = if ended_by == "enter" {
                "first"
            } else {
                "Agent default"
            };
            assert!(focused(cx, Field::Model), "the premise: still in the field");
            assert_eq!(field_words(cx), [shown], "the field shows the choice");
            match first {
                "click" => {
                    click_in_body(cx, "launcher-model");
                    assert_eq!(
                        model_text(cx),
                        if ended_by == "enter" { "first" } else { "" }
                    );
                    assert!(has_node(cx, "launcher-model-list"), "and opens its list");
                }
                "home" => keys(cx, "home"),
                _ => {}
            }
            cx.simulate_input("second");
            settle(cx);
            let typed = if (ended_by, first) == ("enter", "home") {
                "secondfirst"
            } else {
                "second"
            };
            assert_eq!(model_text(cx), typed, "{ended_by} then {first:?}");
            test_support::click(cx, "launcher-launch");
            assert_eq!(
                launched_model(&mut helm, cx).as_deref(),
                Some(typed),
                "{ended_by} then {first:?}"
            );
        }
    }
}

/// Open a Clone with an applied Codex id before the model list answers. This lets the test decide when an id
/// becomes known to the launcher without typing it as a query first.
fn clone_with_id<'a>(
    cx: &'a mut TestAppContext,
    id: &str,
) -> (FakeHelm, &'a mut VisualTestContext) {
    let source =
        super::draft_tests::session(codex(Some(id), None, Some(LaunchPermission::Guarded)));
    let (helm, cx) = launcher_on(cx, LaunchDraft::clone_of(&source, Some(1)));
    assert_eq!(model_text(cx), id);
    (helm, cx)
}

/// A custom id has no row to pick again. Focusing Model selects it for Copy without filtering the rows, then
/// Left, Right or another click places the caret for a correction without retyping the rest of the id.
#[gpui::test]
fn an_applied_custom_id_can_be_copied_and_edited(cx: &mut TestAppContext) {
    for (place, expected) in [("left", "xmine"), ("right", "minex"), ("click", "minex")] {
        let mut app = cx.new_app();
        let (mut helm, cx) = clone_with_id(&mut app, "mine");
        answer_catalog(&mut helm, cx, Some(model_catalog()));
        click_in_body(cx, "launcher-model");
        assert!(focused(cx, Field::Model));
        assert_eq!(model_text(cx), "mine");
        assert!(has_node(cx, "launcher-model-option-Codex-gpt-5"));
        cx.update(|window, cx| window.dispatch_action(Box::new(gpui_component::input::Copy), cx));
        settle(cx);
        let copied = cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()));
        assert_eq!(copied.as_deref(), Some("mine"));
        if place == "click" {
            // The middle of the field is beyond the end of this short id.
            click_in_body(cx, "launcher-model");
        } else {
            keys(cx, place);
        }
        cx.simulate_input("x");
        settle(cx);
        keys(cx, "enter");
        assert_eq!(draft(cx).agent.model.as_deref(), Some(expected), "{place}");
    }
}

/// A stored id can happen to be a family word. Enter without an edit must keep that literal choice even when
/// the launcher couldn't yet turn a typed family word into a model.
#[gpui::test]
fn a_kept_family_word_never_waits_for_the_catalog(cx: &mut TestAppContext) {
    for failed in [false, true] {
        let mut app = cx.new_app();
        let (mut helm, cx) = clone_with_id(&mut app, "sol");
        if failed {
            answer_catalog(&mut helm, cx, None);
            assert!(has_node(cx, "launcher-catalog-error"));
        }
        click_in_body(cx, "launcher-model");
        assert!(focused(cx, Field::Model) && has_node(cx, "launcher-model-list"));
        assert_eq!(model_text(cx), "sol");
        assert_eq!(
            name_of(cx, "launcher-model-hint").as_deref(),
            Some("0 for Codex")
        );
        keys(cx, "enter");
        assert_eq!(reason(cx), None);
        assert!(!has_node(cx, "launcher-model-list"));
        assert_eq!(draft(cx).agent.model.as_deref(), Some("sol"));
    }
}

/// A late catalog can identify a kept id as a catalog model. It must leave both the initial selection and a caret
/// the user has already moved intact, or the next edit could apply a different model.
#[gpui::test]
fn a_catalog_answer_leaves_the_kept_ids_selection_alone(cx: &mut TestAppContext) {
    for (move_caret, expected) in [(false, "x"), (true, "xgpt-5")] {
        let mut app = cx.new_app();
        let (mut helm, cx) = clone_with_id(&mut app, "gpt-5");
        click_in_body(cx, "launcher-model");
        assert!(focused(cx, Field::Model));
        assert_eq!(model_text(cx), "gpt-5");
        if move_caret {
            keys(cx, "left");
        }
        answer_catalog(&mut helm, cx, Some(model_catalog()));
        assert!(has_node(cx, "launcher-model-option-Codex-gpt-5-mini"));
        assert_eq!(model_text(cx), "gpt-5");
        cx.simulate_input("x");
        settle(cx);
        assert_eq!(model_text(cx), expected);
    }
}

/// A kept id is no query, but Enter still acts on an explicit highlight. If that row vanished, report the loss
/// and keep the original id editable instead of quietly closing the list.
#[gpui::test]
fn a_vanished_highlight_is_reported_over_a_kept_id(cx: &mut TestAppContext) {
    let (mut helm, cx) = clone_with_id(cx, "mine");
    answer_catalog(&mut helm, cx, Some(model_catalog()));
    click_in_body(cx, "launcher-model");
    assert!(focused(cx, Field::Model));
    keys(cx, "down down");
    let row = "launcher-model-option-Codex-gpt-5";
    assert_eq!(selected_state(cx, row), Some(true));
    super::folder_default_tests::edit_draft(cx, |draft| {
        draft.agent.harness = Some(LaunchHarness::Claude);
    });
    assert!(has_node(cx, "launcher-model-list") && !has_node(cx, row));
    keys(cx, "enter");
    assert_eq!(reason(cx).as_deref(), Some(ROW_GONE));
    assert_eq!(draft(cx).agent.model.as_deref(), Some("mine"));
    assert_eq!(model_text(cx), "mine");
    assert!(has_node(cx, "launcher-model-list"));
}

/// A message is about a row or a text, and goes with it. With nothing left in the field to correct it would refuse
/// every launch for no reason the user can act on. Specified, under Codex with nothing typed: the highlighted model
/// leaves the list as the agent type changes, and Enter says that the option is gone; a second Enter, or Tab, closes the
/// list and takes the message away, and Launch then goes out with the agent's default model.
#[gpui::test]
fn a_vanished_rows_message_goes_once_the_empty_field_is_done_with(cx: &mut TestAppContext) {
    for done in ["enter", "tab"] {
        let mut window = cx.new_app();
        let (mut helm, cx) = clone_form(&mut window);
        click_in_body(cx, "launcher-model");
        keys(cx, "down down");
        super::folder_default_tests::edit_draft(cx, |draft| {
            draft.agent.harness = Some(LaunchHarness::Claude);
            draft.agent.model = None;
        });
        keys(cx, "enter");
        assert_eq!(reason(cx).as_deref(), Some(ROW_GONE), "the premise: {done}");
        assert_eq!(model_text(cx), "", "the premise: nothing was typed");
        keys(cx, done);
        assert_eq!(reason(cx), None, "{done}");
        assert!(!has_node(cx, "launcher-model-list"), "{done}");
        test_support::click(cx, "launcher-launch");
        assert_eq!(launched_model(&mut helm, cx), None, "{done}");
    }
}

/// A filter for a row of the earlier agent's list means nothing under another agent, and is never tried again by itself
/// (R-WHFSN), so choosing one drops it with its message. Left there it would refuse Launch over a row the user has moved
/// on from. Specified: `mini` typed with its Codex row highlighted, the agent type becomes Claude and Enter says that
/// the option is gone; a click on the Claude already chosen keeps both, and a click on Codex drops both, choosing no
/// model.
#[gpui::test]
fn another_agent_drops_a_vanished_rows_filter(cx: &mut TestAppContext) {
    let (_helm, cx) = clone_form(cx);
    type_model(cx, "mini");
    keys(cx, "down down");
    super::folder_default_tests::edit_draft(cx, |draft| {
        draft.agent.harness = Some(LaunchHarness::Claude);
        draft.agent.model = None;
    });
    keys(cx, "enter");
    assert_eq!(reason(cx).as_deref(), Some(ROW_GONE), "the premise");
    test_support::click(cx, "launcher-harness-Claude");
    assert_eq!(model_text(cx), "mini", "the same agent settles nothing");
    assert_eq!(reason(cx).as_deref(), Some(ROW_GONE));
    test_support::click(cx, "launcher-harness-Codex");
    assert_eq!(model_text(cx), "Agent default");
    assert_eq!(reason(cx), None);
    assert_eq!(draft(cx).agent.model, None);
}

/// The line that says "Press Enter to apply what you typed" shows only where Enter does that. Otherwise the user would
/// lose the instruction that helps. Specified, with the model list unread and focus kept in the field: under no agent,
/// `my-model` refused for want of one still asks for an agent once the list arrives; under Claude, `sonnet` then says
/// that Enter applies it, until Down moves to a row, which Enter would pick instead. With Down pressed before the list
/// arrives, nothing is said, and the text is still there.
#[gpui::test]
fn the_list_arriving_says_only_what_enter_would_do(cx: &mut TestAppContext) {
    let unread = || LaunchDraft::new(Some(1), "~".into(), None);
    {
        let mut window = cx.new_app();
        let (mut helm, cx) = launcher_on(&mut window, unread());
        type_model(cx, "my-model");
        keys(cx, "enter");
        let needs_agent = Some("Choose an agent before entering a custom model ID.");
        assert_eq!(reason(cx).as_deref(), needs_agent, "the premise");
        answer_catalog(&mut helm, cx, Some(model_catalog()));
        assert!(focused(cx, Field::Model), "the premise: still in the field");
        assert_eq!(reason(cx).as_deref(), needs_agent);
    }
    for down_first in [false, true] {
        let mut window = cx.new_app();
        let (mut helm, cx) = launcher_on(&mut window, unread());
        test_support::click(cx, "launcher-harness-Claude");
        type_model(cx, "sonnet");
        click_beside_the_field(cx);
        assert_eq!(
            reason(cx).as_deref(),
            Some("Models are still loading."),
            "the premise"
        );
        if down_first {
            keys(cx, "down");
        }
        answer_catalog(&mut helm, cx, Some(model_catalog()));
        assert!(focused(cx, Field::Model), "the premise: still in the field");
        if !down_first {
            assert_eq!(reason(cx).as_deref(), Some(LIST_ARRIVED));
            keys(cx, "down");
        }
        assert_eq!(reason(cx), None);
        assert_eq!(model_text(cx), "sonnet");
    }
}

/// Undo puts back the agent and model from before a switch, and with them the reason to refuse text typed since.
/// Without that, Launch would stay refused for a text about an agent that is gone. Specified, in New: Guarded, then
/// Pi, which cannot run it, raises the banner; `sonnet` typed there is refused; Undo leaves no message and no text.
#[gpui::test]
fn undo_takes_the_message_of_text_typed_since_away(cx: &mut TestAppContext) {
    let (_helm, cx) = new_form(cx);
    for word in ["perms:guarded", "harness:pi"] {
        test_support::click(cx, "launcher-search-row");
        cx.simulate_input(word);
        settle(cx);
        keys(cx, "enter");
    }
    assert!(
        has_node(cx, "launcher-escalation-undo"),
        "the premise: the switch can be undone"
    );
    type_model(cx, "sonnet");
    keys(cx, "enter");
    assert!(reason(cx).is_some(), "the premise: the text was refused");
    test_support::click(cx, "launcher-escalation-undo");
    assert_eq!(draft(cx).agent.harness, None, "the premise: undone");
    assert_eq!(reason(cx), None);
    assert_eq!(model_text(cx), "Agent default");
}

/// The message under the field goes when the model is settled by any other control, also when the draft ends up as it
/// was. Otherwise Launch stays refused for a text the user has already replaced. Specified, in a Clone of a gpt-5
/// session with "Codex doesn't offer sonnet" showing: a click on Claude, which offers it, the search pick of the gpt-5
/// already chosen, and Reset choices each leave no message.
#[gpui::test]
fn settling_the_model_elsewhere_takes_the_message_away(cx: &mut TestAppContext) {
    for settled_by in ["agent", "search", "reset"] {
        let mut window = cx.new_app();
        let (_helm, cx) = clone_form(&mut window);
        type_model(cx, "sonnet");
        keys(cx, "enter");
        assert_eq!(
            reason(cx).as_deref(),
            Some("Codex doesn't offer sonnet. Switch to Claude to use it."),
            "the premise"
        );
        let model = match settled_by {
            "agent" => {
                test_support::click(cx, "launcher-harness-Claude");
                Some("sonnet")
            }
            "search" => {
                test_support::click(cx, "launcher-search-row");
                cx.simulate_input("model:gpt-5");
                settle(cx);
                keys(cx, "enter");
                Some("gpt-5")
            }
            _ => {
                test_support::click(cx, "launcher-reset");
                None
            }
        };
        assert_eq!(draft(cx).agent.model.as_deref(), model, "{settled_by}");
        assert_eq!(reason(cx), None, "{settled_by}");
        assert_eq!(
            model_text(cx),
            model.unwrap_or("Agent default"),
            "{settled_by}"
        );
    }
}

/// Everything works with only the keyboard: with the list closed by Escape and the field still focused, an arrow brings
/// the list back instead of doing nothing (R-CE2QH). Specified, in a Clone of a gpt-5 session: Down opens the list on an
/// emptied field that still says which model is chosen, with the first row highlighted; the next keys filter the rows.
#[gpui::test]
fn an_arrow_reopens_the_closed_list(cx: &mut TestAppContext) {
    let (_helm, cx) = clone_form(cx);
    click_in_body(cx, "launcher-model");
    keys(cx, "escape");
    assert!(
        focused(cx, Field::Model) && !has_node(cx, "launcher-model-list"),
        "the premise: closed, with focus still in the field"
    );
    keys(cx, "down");
    assert!(has_node(cx, "launcher-model-list"));
    assert_eq!(model_text(cx), "", "emptied for typing, as focusing does");
    assert_eq!(field_words(cx), ["gpt-5"]);
    assert_eq!(
        super::view_tests::selected_state(cx, "launcher-model-default"),
        Some(true)
    );
    keys(cx, "m i n i");
    assert!(has_node(cx, "launcher-model-option-Codex-gpt-5-mini"));
    assert!(!has_node(cx, "launcher-model-option-Codex-gpt-5"));
    assert_eq!(draft(cx).agent.model.as_deref(), Some("gpt-5"));
}

/// An id with an invisible character is shown spelled out, and that spelling is another id, which must never be saved
/// (R-3K9DF). Specified, in a Clone of a session whose model hides a zero-width space: after Escape the focused field
/// is empty with the spelling as its placeholder; `x` typed there and applied is the whole id; leaving the field with
/// nothing typed shows the spelling again and keeps the stored id.
#[gpui::test]
fn a_spelled_out_id_never_becomes_part_of_a_typed_one(cx: &mut TestAppContext) {
    let stored = "gpt\u{200b}5";
    let spelled = "gpt<U+200B>5";
    for typed in ["", "x"] {
        let mut window = cx.new_app();
        let source =
            super::draft_tests::session(codex(Some(stored), None, Some(LaunchPermission::Guarded)));
        let (mut helm, cx) = launcher_on(&mut window, LaunchDraft::clone_of(&source, Some(1)));
        answer_catalog(&mut helm, cx, Some(model_catalog()));
        assert_eq!(model_text(cx), spelled, "the premise");
        click_in_body(cx, "launcher-model");
        keys(cx, "escape");
        assert_eq!(model_text(cx), "");
        assert_eq!(field_words(cx), [spelled]);
        cx.simulate_input(typed);
        settle(cx);
        keys(cx, "tab");
        if typed.is_empty() {
            assert_eq!(draft(cx).agent.model.as_deref(), Some(stored));
            assert_eq!(model_text(cx), spelled);
        } else {
            assert_eq!(draft(cx).agent.model.as_deref(), Some("x"));
        }
    }
}

/// Text left in the closed field by a click elsewhere is still the user's to apply with Enter, also when it was a filter
/// whose row had left the list, which nothing applies by itself. Specified, in a Clone of a gpt-5 session: `mini` typed
/// with its row highlighted, the agent type becomes Claude; a click on the form's bare edge says that the option is gone
/// and closes the list with focus still in the field; Enter there applies `mini`.
#[gpui::test]
fn enter_applies_kept_text_with_the_list_closed(cx: &mut TestAppContext) {
    let (_helm, cx) = clone_form(cx);
    type_model(cx, "mini");
    keys(cx, "down down");
    super::folder_default_tests::edit_draft(cx, |draft| {
        draft.agent.harness = Some(LaunchHarness::Claude);
    });
    click_beside_the_field(cx);
    assert_eq!(reason(cx).as_deref(), Some(ROW_GONE));
    assert!(
        focused(cx, Field::Model) && !has_node(cx, "launcher-model-list"),
        "the premise: the click closed the list and moved no focus"
    );
    click_beside_the_field(cx);
    assert_eq!(
        model_text(cx),
        "mini",
        "another click still applies nothing"
    );
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.model.as_deref(), Some("mini"));
    assert_eq!(reason(cx), None);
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

/// The same for a reason that the press answers: the line may not go before the release. Specified, in New under Claude:
/// `sonnet` waiting in the focused field with the model list just arrived, and More options pressed; while the button is
/// down the model is applied, More options has not moved and the line is still there, and once it is up More options
/// has opened and the line is gone.
#[gpui::test]
fn an_answered_reason_does_not_move_the_control_being_clicked(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    test_support::click(cx, "launcher-harness-Claude");
    assert!(!has_node(cx, "launcher-wrapper"), "the premise: closed");
    type_model(cx, "sonnet");
    click_beside_the_field(cx);
    answer_catalog(&mut helm, cx, Some(model_catalog()));
    assert_eq!(reason(cx).as_deref(), Some(LIST_ARRIVED), "the premise");
    // The reason can push More options behind the pinned footer. Scroll after the list arrives so
    // the down and up below go to the button even when the harness chips wrap differently.
    let at = super::view_tests::target_in_body(cx, "launcher-more-options");
    let before = test_support::bounds(cx, "launcher-more-options");
    cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
    cx.simulate_mouse_down(at, gpui::MouseButton::Left, gpui::Modifiers::none());
    settle(cx);
    assert_eq!(draft(cx).agent.model.as_deref(), Some("sonnet"));
    assert_eq!(
        test_support::bounds(cx, "launcher-more-options"),
        before,
        "nothing moved under the pressed pointer"
    );
    assert_eq!(reason(cx).as_deref(), Some(LIST_ARRIVED));
    cx.simulate_mouse_up(at, gpui::MouseButton::Left, gpui::Modifiers::none());
    settle(cx);
    assert!(has_node(cx, "launcher-wrapper"), "the click opened it");
    assert_eq!(reason(cx), None);
}

/// The app never hears some releases: a press on the window's edge can become a resize that the compositor finishes. A
/// reason held back for the release would then stay hidden, and Launch would be refused without a word under the field.
/// Specified, in New with no agent type: `my-model` typed and the form's edge pressed shows no reason yet; the pointer
/// then moving over the form with no button down shows it.
#[gpui::test]
fn a_release_nobody_hears_does_not_hide_the_reason(cx: &mut TestAppContext) {
    let (_helm, cx) = new_form(cx);
    type_model(cx, "my-model");
    let at = beside_the_field(cx);
    cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
    cx.simulate_mouse_down(at, gpui::MouseButton::Left, gpui::Modifiers::none());
    settle(cx);
    assert_eq!(reason(cx), None, "the premise: held back");
    let moved = at + gpui::point(gpui::px(1.), gpui::px(1.));
    cx.simulate_mouse_move(moved, None, gpui::Modifiers::none());
    settle(cx);
    assert!(reason(cx).is_some());
}

/// Choosing a registered agent passes the trimmed ID to its own model field. Whitespace alone mustn't supply
/// a model to an agent whose own grammar would reject it.
#[gpui::test]
fn a_custom_agent_takes_the_typed_model(cx: &mut TestAppContext) {
    for (typed, expected) in [(" my-model ", Some("my-model")), ("   ", None)] {
        let mut window = cx.new_app();
        let acme = super::view_tests::acme_agent();
        let (mut helm, cx) = super::view_tests::launcher_over(
            &mut window,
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
        type_model(cx, typed);
        keys(cx, "tab");
        assert_eq!(reason(cx).is_some(), expected.is_some());
        click_in_body(cx, "launcher-custom-acme-code");
        let agent = draft(cx).agent;
        assert_eq!(agent.custom_agent.as_deref(), Some("acme-code"));
        assert_eq!(agent.model.as_deref(), expected);
    }
}

/// The window goes inactive and comes back with focus where it was, as when the user switches to another app and back.
fn visit_another_app(cx: &mut VisualTestContext) {
    cx.deactivate_window();
    settle(cx);
    assert!(
        cx.update(|window, _| !window.is_window_active()),
        "the premise: the window is inactive"
    );
    assert!(
        focused(cx, Field::Model),
        "the premise: the field keeps the window's focus"
    );
    cx.update(|window, _| window.activate_window());
    settle(cx);
    assert!(cx.update(|window, _| window.is_window_active()));
}

/// Going to another app is not finishing with the field: users go there to look up the very id they are typing
/// (R-BFTM7), and nothing closes a list the user did not close (R-2805S). Specified, in a Clone of a gpt-5 session,
/// after a visit to another app: `mini` typed with its row highlighted and the list open are all still there, and Enter
/// applies the row; a list closed with Escape stays closed; a refused text keeps its message and stays unapplied.
#[gpui::test]
fn another_app_and_back_leaves_the_field_as_it_was(cx: &mut TestAppContext) {
    let row = "launcher-model-option-Codex-gpt-5-mini";
    {
        let mut window = cx.new_app();
        let (_helm, cx) = clone_form(&mut window);
        type_model(cx, "mini");
        keys(cx, "down down");
        assert_eq!(
            super::view_tests::selected_state(cx, row),
            Some(true),
            "the premise: the arrows reached gpt-5-mini"
        );
        visit_another_app(cx);
        assert_eq!(model_text(cx), "mini");
        assert_eq!(super::view_tests::selected_state(cx, row), Some(true));
        assert_eq!(
            draft(cx).agent.model.as_deref(),
            Some("gpt-5"),
            "nothing was applied"
        );
        keys(cx, "enter");
        assert_eq!(draft(cx).agent.model.as_deref(), Some("gpt-5-mini"));
    }
    {
        let mut window = cx.new_app();
        let (_helm, cx) = clone_form(&mut window);
        click_in_body(cx, "launcher-model");
        keys(cx, "escape");
        visit_another_app(cx);
        assert!(!has_node(cx, "launcher-model-list"));
        assert_eq!(model_text(cx), "gpt-5");
    }
    let (_helm, cx) = clone_form(cx);
    type_model(cx, "sonnet");
    keys(cx, "enter");
    let refused = reason(cx);
    assert!(refused.is_some(), "the premise: the text was refused");
    visit_another_app(cx);
    assert_eq!(model_text(cx), "sonnet");
    assert_eq!(reason(cx), refused);
    assert_eq!(draft(cx).agent.model.as_deref(), Some("gpt-5"));
}

/// Coming back to another control is leaving the field, though the field gets no focus event for it: the text is settled
/// (R-BFTM7), and the next visit to the field is an ordinary one. Specified, in a Clone of a gpt-5 session: `my-model`
/// typed, another app, and the window active again with focus in the name field chooses `my-model` and closes the list; a
/// click on the model field then keeps the custom ID and opens the list. Both for a click on the name field that brings the
/// window back, and for focus that moved there without a press, which only the row's own check can notice.
#[gpui::test]
fn coming_back_to_another_control_leaves_the_field(cx: &mut TestAppContext) {
    for by_click in [true, false] {
        let mut window = cx.new_app();
        let (_helm, cx) = clone_form(&mut window);
        type_model(cx, "my-model");
        cx.deactivate_window();
        settle(cx);
        assert_eq!(
            draft(cx).agent.model.as_deref(),
            Some("gpt-5"),
            "the premise: not applied yet"
        );
        if by_click {
            click_in_body(cx, "launcher-name");
        }
        cx.update(|window, cx| {
            assert!(!window.is_window_active(), "the premise: still inactive");
            if !by_click {
                let launcher = crate::layers::last_opened::<super::view::Launcher>(cx)
                    .expect("a launcher is open");
                let name = launcher.read(cx).name.focus_handle(cx);
                let now = crate::focus::Mark::take(cx);
                crate::focus::focus_in_layer(&name, &now, window, cx);
            }
            window.activate_window();
        });
        settle(cx);
        assert!(!focused(cx, Field::Model), "the premise: focus moved");
        assert_eq!(draft(cx).agent.model.as_deref(), Some("my-model"));
        assert_eq!(model_text(cx), "my-model");
        assert!(!has_node(cx, "launcher-model-list"));
        click_in_body(cx, "launcher-model");
        assert_eq!(model_text(cx), "my-model");
        assert!(has_node(cx, "launcher-model-list"));
    }
}

/// Two agents can share the same custom model ID. A switch that retains
/// the ID stays eligible as the control the user left before visiting a card.
#[gpui::test]
fn a_card_keeps_a_switch_that_preserves_the_model(cx: &mut TestAppContext) {
    let (_helm, cx) = new_form(cx);
    test_support::click(cx, "launcher-harness-Antigravity (Farhelm)");
    type_model(cx, "gemini-preview-x");
    keys(cx, "tab");
    assert_eq!(
        super::view_tests::draft(cx).agent.model.as_deref(),
        Some("gemini-preview-x")
    );
    let card = crate::layers_tests::install_card(
        cx,
        std::rc::Rc::new(|_| Some(gpui::point(gpui::px(4.), gpui::px(4.)))),
    );
    let target = "launcher-harness-Antigravity";
    super::replace_with_tests::tab_to_chip(cx, target);
    card.take_focus(cx);
    keys(cx, "escape");
    assert_eq!(test_support::focused_id(cx).as_deref(), Some(target));
    test_support::click(cx, target);
    assert_eq!(
        super::view_tests::draft(cx).agent.harness,
        Some(LaunchHarness::Antigravity)
    );
    assert_eq!(
        super::view_tests::draft(cx).agent.model.as_deref(),
        Some("gemini-preview-x")
    );
}

/// Bash has no model field. Returning there after a refusal would let Enter
/// throw away the ID and launch before the user could choose an agent.
#[gpui::test]
fn a_card_keeps_a_refused_model(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_form(cx);
    let card = crate::layers_tests::install_card(
        cx,
        std::rc::Rc::new(|_| Some(gpui::point(gpui::px(4.), gpui::px(4.)))),
    );
    type_model(cx, "my-model");
    keys(cx, "tab");
    assert!(reason(cx).is_some());
    for disappear in [false, true] {
        super::replace_with_tests::tab_to_chip(cx, "launcher-shells-Bash");
        card.take_focus(cx);
        if disappear {
            card.disappear(cx);
        } else {
            keys(cx, "escape");
        }
        assert_eq!(
            test_support::focused_id(cx).as_deref(),
            Some("launcher-search-row")
        );
        keys(cx, "enter");
        assert_eq!(model_text(cx), "my-model");
        assert!(reason(cx).is_some());
        assert!(helm.commands().is_empty());
        assert_eq!(card.answers.get(), 0);
    }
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
            assert_eq!(model_text(cx), "Agent default");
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
