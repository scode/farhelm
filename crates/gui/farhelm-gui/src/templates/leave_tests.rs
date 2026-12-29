//! Tests of leaving the template editor and of deleting templates: the leave question every departure asks about an
//! unsaved draft, its three answers, and Delete with its Undo notice, "Delete permanently" and their refusals.
//!
//! Driven through the Templates dialog over the helm client's fake, as the editor tests are, with their helpers. The
//! helm pushes a command's changes before its reply, so each delete or save that succeeds pushes the list first.

use std::time::Duration;

use farhelm_helm_client::fake::FakeHelm;
use farhelm_helm_client::{ApiPath, Method};
use farhelm_proto::launcher::{LaunchTemplate, LauncherKind, TemplateDestination, TemplateFields};
use farhelm_proto::ui_channel::{Availability, CollectionChanges};
use gpui::{TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use super::dialog_tests::{open_header, painted, push, template, templates_state};
use super::editor::DeleteKind;
use super::editor_tests::{
    draft, drawn, name_focused, one, open_editor, push_preferences, push_replacement, renamed,
    templates,
};
use crate::layers;
use crate::test_support::{self, advance, any_open, click, frame, keys, settle};

// ---- Helpers -------------------------------------------------------------------------------------------------------

/// The leave question's title.
const QUESTION: &str = "Save these changes before leaving?";

/// Open `codex-deep` and make its draft unsaved by picking another model suggestion.
fn open_unsaved(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    open_editor(helm, "template-open-codex-deep", cx);
    click(cx, "templates-suggestion-gpt-6-luna");
    assert!(
        painted(cx).contains("Unsaved changes"),
        "the premise: an unsaved draft"
    );
}

/// The helm deletes `name` and pushes the deletion, leaving `remaining`.
fn push_removal(
    helm: &mut FakeHelm,
    remaining: &[LaunchTemplate],
    name: &str,
    cx: &mut VisualTestContext,
) {
    let state = templates_state(remaining, Availability::Available);
    helm.push(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: Vec::new(),
        remove: vec![name.to_owned()],
    });
    settle(cx);
}

/// Press Delete on the open template `name` and let the helm delete it, leaving `remaining`.
fn delete_open(
    helm: &mut FakeHelm,
    name: &str,
    remaining: &[LaunchTemplate],
    cx: &mut VisualTestContext,
) {
    click(cx, "templates-delete");
    finish_delete(helm, name, remaining, cx);
}

/// A permanent deletion must wait for an explicit answer even for a repaired draft.
fn confirm_delete(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("prompt-cancel")
    );
    assert!(helm.commands().is_empty());
    click(cx, "prompt-confirm");
}

/// The helm pushes the removal before replying to either kind of Delete.
fn finish_delete(
    helm: &mut FakeHelm,
    name: &str,
    remaining: &[LaunchTemplate],
    cx: &mut VisualTestContext,
) {
    let (id, _) = one(helm, Method::Delete, &format!("/api/templates/{name}"));
    push_removal(helm, remaining, name, cx);
    helm.reply(id, 200, None);
    settle(cx);
}

/// `templates()` without `name`.
fn without(name: &str) -> Vec<LaunchTemplate> {
    templates()
        .into_iter()
        .filter(|template| template.name != name)
        .collect()
}

// ---- The leave question --------------------------------------------------------------------------------------------

/// The question must stand in every way out the old dialog guarded, or an unsaved draft is lost by the one that forgot
/// it. Specified: a clean editor opens another row without asking; with an unsaved draft, another row, "+ New
/// template", Duplicate, the header Close and Escape each ask instead, with Keep editing, Discard and Save in that order
/// and focus on Save, and the editor and dialog stay; Keep editing (or Escape) then sends nothing and, under Linux's
/// click rule, puts focus back in the name field for the presses that moved it outside the editor (another row, New,
/// Close) and for Escape from the name field, and back on Duplicate, which sits inside the editor (R-W310D). Escape
/// asks again after that, and Discard then closes the dialog: the reported loop ends.
#[gpui::test]
fn every_departure_from_an_unsaved_draft_asks_first(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    // A click focuses the control it presses, as it does on Linux; pinned so the premise holds on every platform.
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
    open_editor(&mut helm, "template-open-webbuilder", cx);
    click(cx, "template-open-codex-deep");
    assert_eq!(draft(cx).name, "codex-deep", "a clean editor just leaves");
    click(cx, "templates-suggestion-gpt-6-luna");
    assert_eq!(draft(cx).fields.model, Some(Some("gpt-6-luna".into())));
    let departures: [fn(&mut VisualTestContext); 5] = [
        |cx| click(cx, "template-open-webbuilder"),
        |cx| click(cx, "templates-new"),
        |cx| click(cx, "templates-duplicate"),
        |cx| click(cx, "templates-close"),
        |cx| keys(cx, "escape"),
    ];
    for (index, depart) in departures.into_iter().enumerate() {
        depart(cx);
        settle(cx);
        assert!(painted(cx).contains(QUESTION), "departure {index} asks");
        let answers: Vec<String> = frame(cx)
            .into_iter()
            .filter_map(|node| node.element_id.map(|id| id.to_string()))
            .filter(|id| {
                matches!(
                    id.as_str(),
                    "prompt-cancel" | "prompt-alternative-0" | "prompt-confirm"
                )
            })
            .collect();
        assert_eq!(
            answers,
            ["prompt-cancel", "prompt-alternative-0", "prompt-confirm"]
        );
        assert_eq!(
            test_support::focused_id(cx).as_deref(),
            Some("prompt-confirm")
        );
        // The middle answer discards immediately even though it looks like a neutral button.
        keys(cx, "shift-tab");
        assert!(test_support::focus_in(cx, "prompt-alternative-0"));
        let discard = test_support::focused_handle(cx);
        assert!(cx.update(|window, cx| crate::focus::is_destructive(&discard, window, cx)));
        assert!(any_open(cx) && draft(cx).name == "codex-deep");
        // The question is a layer over the dialog, so the editor's own footer stays drawn behind the veil; the old
        // inline question took the footer's place.
        assert!(
            drawn(cx, "templates-save"),
            "the footer stays behind the question"
        );
        if index == 4 {
            keys(cx, "escape");
        } else {
            click(cx, "prompt-cancel");
        }
        settle(cx);
        assert!(!painted(cx).contains(QUESTION));
        if index == 2 {
            assert_eq!(
                test_support::focused_id(cx).as_deref(),
                Some("templates-duplicate"),
                "Keep editing returns to Duplicate, inside the editor"
            );
            // Back to the name field, as the next departures expect, by the path a user would take.
            click(cx, "templates-name");
            assert!(name_focused(cx), "the premise for the next departure");
        } else {
            assert!(
                name_focused(cx),
                "departure {index}: Keep editing returns to the name field"
            );
        }
    }
    keys(cx, "escape");
    settle(cx);
    assert!(
        painted(cx).contains(QUESTION),
        "Escape asks again with the draft still edited"
    );
    click(cx, "prompt-alternative-0");
    settle(cx);
    assert!(!any_open(cx), "Discard closes the Templates dialog");
    assert!(helm.commands().is_empty(), "nothing was sent");
}

/// Two departures from the same painted editor can arrive before the veil appears. The first question owns the
/// decision. Discard opens the named template and leaves no older Save that could write a different draft.
#[gpui::test]
fn two_departure_clicks_leave_only_the_first_question(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_unsaved(&mut helm, cx);
    let next = test_support::center(cx, "template-open-webbuilder");
    let duplicate = test_support::center(cx, "templates-duplicate");
    cx.update(|window, cx| {
        let editor_layer = layers::top_layer(window, cx);
        assert!(editor_layer.is_some());
        test_support::click_before_redraw(next, window, cx);
        let question = layers::top_layer(window, cx);
        assert!(question.is_some() && question != editor_layer);
        assert!(
            !window
                .driver_nodes()
                .iter()
                .any(|node| { node.element_id.as_deref() == Some("prompt-confirm") }),
            "the first question's veil has yet to draw"
        );
        test_support::click_before_redraw(duplicate, window, cx);
        assert_eq!(layers::top_layer(window, cx), question);
    });
    test_support::show_next_frame(cx);
    assert_eq!(draft(cx).name, "codex-deep");
    assert!(painted(cx).contains(QUESTION));
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("prompt-confirm")
    );
    click(cx, "prompt-alternative-0");
    settle(cx);
    assert_eq!(draft(cx).name, "webbuilder", "the first departure wins");
    assert!(
        !painted(cx).contains(QUESTION),
        "there is no second question"
    );
    assert!(helm.commands().is_empty());
}

/// The reported trap: a template saved before launcher switches existed, carrying the old workspace-trust field, opens
/// with Farhelm's own fill-ins (the inferred switch, the dropped field) showing as unsaved, and that alone made every
/// close ask. Those fill-ins keep Save available, but leaving must not ask about them. Specified: such a template,
/// untouched, closes on the first Escape and on the first header Close. It still closes after removing the inferred
/// switch to restore the stored choice, or toggling back to the inferred switch. None sends anything to the helm.
#[gpui::test]
fn untouched_legacy_template_closes_without_asking(cx: &mut TestAppContext) {
    let close_controls: [fn(&mut VisualTestContext); 4] = [
        |cx| keys(cx, "escape"),
        |cx| click(cx, "templates-close"),
        |cx| click(cx, "templates-close"),
        |cx| click(cx, "templates-close"),
    ];
    let mut stored = templates();
    let legacy = stored
        .iter_mut()
        .find(|template| template.name == "kindless")
        .unwrap();
    legacy.fields.workspace_trust = Some(Some(true));
    let (mut helm, cx) = open_header(cx, &stored, None);
    for (index, close) in close_controls.into_iter().enumerate() {
        open_editor(&mut helm, "template-open-kindless", cx);
        assert!(painted(cx).contains("Unsaved changes"));
        assert_eq!(draft(cx).fields.kind, Some(LauncherKind::Agent));
        assert!(draft(cx).fields.workspace_trust.is_none());
        if index >= 2 {
            click(cx, "templates-switch-Don't switch");
            assert_eq!(draft(cx).fields.kind, None);
            assert!(painted(cx).contains("Unsaved changes"));
        }
        if index == 3 {
            click(cx, "templates-switch-Agent");
            assert_eq!(draft(cx).fields.kind, Some(LauncherKind::Agent));
            assert!(painted(cx).contains("Unsaved changes"));
        }
        close(cx);
        settle(cx);
        assert!(!any_open(cx), "the first close leaves without asking");
        assert!(
            helm.commands().is_empty(),
            "leaving preserves the stored template"
        );
    }
}

/// Picking Don't switch on a template saved without a switch changes the draft from what opened but makes it match the
/// stored template again: "Unsaved changes" goes and Save greys out. Leaving then loses nothing, so a question whose
/// Save and Discard did the same thing must not appear. Specified: after Don't switch, Escape closes the dialog without
/// asking and sends nothing.
#[gpui::test]
fn an_edit_back_to_the_stored_template_leaves_without_asking(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-kindless", cx);
    assert_eq!(draft(cx).fields.kind, Some(LauncherKind::Agent));
    click(cx, "templates-switch-Don't switch");
    assert_eq!(draft(cx).fields.kind, None);
    assert!(
        !painted(cx).contains("Unsaved changes"),
        "the premise: the draft matches the stored template"
    );
    keys(cx, "escape");
    settle(cx);
    assert!(!any_open(cx), "Escape closes without asking");
    assert!(helm.commands().is_empty());
}

/// Why this matters: on macOS a click focuses no button, so the press on Keep editing falls through to the Templates
/// dialog, whose empty-space press focuses the dialog itself, and the question once closed with focus left there
/// instead of in the name field. [`every_departure_from_an_unsaved_draft_asks_first`] runs the harness's Linux click
/// rule, where the click focuses Keep editing first, so it never saw this. Specified, under the macOS click rule: with
/// an unsaved draft and focus in the name field, the leave question asked by a click on another row, focus on Save, a
/// click on Keep editing closes the question, puts focus back in the name field and sends nothing.
#[gpui::test]
fn keep_editing_by_pointer_returns_to_the_name_field_on_a_mac(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_unsaved(&mut helm, cx);
    click(cx, "templates-name");
    assert!(
        name_focused(cx),
        "the premise: the user is in the name field"
    );
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    click(cx, "template-open-webbuilder");
    settle(cx);
    assert!(
        painted(cx).contains(QUESTION),
        "the premise: the question is up"
    );
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("prompt-confirm"),
        "the premise: focus is on Save"
    );
    click(cx, "prompt-cancel");
    settle(cx);
    assert!(!painted(cx).contains(QUESTION), "Keep editing closed it");
    assert!(name_focused(cx), "Keep editing returns to the name field");
    assert!(helm.commands().is_empty(), "nothing was sent");
}

/// Why this matters: R-W310D and R-1AB5B: Keep editing and Escape return focus to where it was before the question
/// opened when that was inside the editor, and fall back to the name field only when focus had left the editor
/// (R-DK175's exception). Sending a user typing in Model back to the name field, as the question once always did, makes
/// them find their place again. On macOS that has to hold for a click too: a press on a button focuses nothing there
/// and falls through to the dialog, which takes focus itself (the Templates dialog is not one R-K8WN2 lists), so
/// judging by the focus the question finds would send every Mac click to Name. Specified, with an unsaved draft and
/// focus in its Model field each time: Escape asks and a second Escape (Keep editing) leaves focus in Model; under
/// macOS's click rule a click on another row, on Duplicate and on the header Close each ask and Keep editing leaves
/// focus in Model; under Linux's a click on another row moves focus to the row, so Keep editing focuses the name field;
/// and under macOS's, a press on the editor's empty space (which leaves focus on the dialog) followed by Escape asks
/// with focus outside the editor, so Keep editing focuses the name field. Nothing is sent.
#[gpui::test]
fn keep_editing_returns_focus_inside_the_editor_where_it_was(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_unsaved(&mut helm, cx);
    click(cx, "templates-model");
    let model_focused = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            let dialog = layers::last_opened::<super::dialog::TemplatesDialog>(cx)
                .expect("a dialog is open");
            dialog.read(cx).editor.as_ref().is_some_and(|editor| {
                editor.input_focused(
                    super::editor::Text::Field(super::fields::Field::Model),
                    window,
                    cx,
                )
            })
        })
    };
    assert!(model_focused(cx), "the premise: the user is in Model");

    keys(cx, "escape");
    settle(cx);
    assert!(painted(cx).contains(QUESTION), "Escape asks");
    keys(cx, "escape");
    settle(cx);
    assert!(!painted(cx).contains(QUESTION));
    assert!(model_focused(cx), "Escape from Model returns to Model");

    // Each case: the click rule (true is Linux's, where a click focuses its control), how the user leaves Model, and
    // whether Keep editing returns to Model (else Name).
    type Case = (bool, fn(&mut VisualTestContext), bool);
    let cases: [Case; 5] = [
        (false, |cx| click(cx, "template-open-webbuilder"), true),
        (false, |cx| click(cx, "templates-duplicate"), true),
        (false, |cx| click(cx, "templates-close"), true),
        (true, |cx| click(cx, "template-open-webbuilder"), false),
        (
            false,
            |cx| {
                click(cx, "templates-fields-hint");
                keys(cx, "escape");
            },
            false,
        ),
    ];
    for (index, (click_focuses, depart, back_to_model)) in cases.into_iter().enumerate() {
        // Back into Model, resetting the click rule so each case starts from the same state (a text field takes focus
        // on a press under either rule).
        cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
        click(cx, "templates-model");
        assert!(
            model_focused(cx),
            "case {index}: the premise: the user is in Model"
        );
        cx.update(|_, cx| crate::focus::set_click_focuses_controls(click_focuses, cx));
        depart(cx);
        settle(cx);
        assert!(
            painted(cx).contains(QUESTION),
            "case {index}: the premise: the question is up"
        );
        click(cx, "prompt-cancel");
        settle(cx);
        assert!(
            !painted(cx).contains(QUESTION),
            "case {index}: Keep editing closed it"
        );
        if back_to_model {
            assert!(
                model_focused(cx),
                "case {index}: Keep editing returns to Model"
            );
        } else {
            assert!(
                name_focused(cx),
                "case {index}: focus had left the editor, so Keep editing focuses the name"
            );
        }
    }
    assert!(helm.commands().is_empty(), "nothing was sent");
}

/// Discard must carry out the departure the user chose, not a generic one. Specified: Discard on another row opens
/// that row's template clean; asked again and discarded for the header Close, the dialog closes.
#[gpui::test]
fn discard_goes_where_the_user_was_heading(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_unsaved(&mut helm, cx);
    click(cx, "template-open-webbuilder");
    settle(cx);
    assert!(painted(cx).contains(QUESTION), "the row departure asked");
    assert!(
        !test_support::bounds(cx, "prompt").contains(&test_support::center(cx, "templates-close")),
        "the click targets the veiled header beyond the question"
    );
    click(cx, "templates-close");
    assert!(
        painted(cx).contains(QUESTION),
        "the veil keeps Close from replacing the question"
    );
    click(cx, "prompt-alternative-0");
    settle(cx);
    assert_eq!(draft(cx).name, "webbuilder");
    assert!(!painted(cx).contains("Unsaved changes"));
    assert!(name_focused(cx));
    click(cx, "templates-new");
    cx.simulate_input("fresh");
    settle(cx);
    assert!(
        painted(cx).contains("Unsaved changes"),
        "the premise: the new draft is unsaved"
    );
    click(cx, "templates-close");
    click(cx, "prompt-alternative-0");
    settle(cx);
    assert!(!any_open(cx));
}

/// The old prompt's departure waited for its save, so a refused save never threw the draft away. Specified: the
/// question's Save sends the save and stays on the draft while it is in flight; once the helm stores it, the
/// departure (another row) goes. A refused save stays, with the helm's words in the status line and the draft kept.
#[gpui::test]
fn save_leaves_only_once_the_save_succeeds(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_unsaved(&mut helm, cx);
    click(cx, "template-open-webbuilder");
    click(cx, "prompt-confirm");
    let (id, _) = one(&mut helm, Method::Put, "/api/templates/codex-deep");
    helm.reply(id, 409, Some(json!("fixture save refused")));
    settle(cx);
    let text = painted(cx);
    assert!(text.contains("fixture save refused"), "{text}");
    assert_eq!(draft(cx).name, "codex-deep", "a refused save stays");
    assert!(text.contains("Unsaved changes"), "{text}");

    click(cx, "template-open-webbuilder");
    click(cx, "prompt-confirm");
    let (id, body) = one(&mut helm, Method::Put, "/api/templates/codex-deep");
    assert_eq!(draft(cx).name, "codex-deep", "it waits for the save");
    let mut stored = templates();
    stored[0].fields = serde_json::from_value(body).expect("the fields decode");
    push(&mut helm, &stored, Availability::Available, cx);
    helm.reply(id, 200, None);
    settle(cx);
    assert_eq!(draft(cx).name, "webbuilder");
    assert!(name_focused(cx));
}

// ---- Delete and Undo -----------------------------------------------------------------------------------------------

/// Tab to Delete and present it before the change under test. On a pending Save, Tab also tells the focus
/// coordinator the user has moved on, so a deferred editor switch must leave the button focused.
fn focus_delete(cx: &mut VisualTestContext, label: &str, enabled: bool) {
    let stops = frame(cx).iter().filter(|node| node.flags.focusable).count();
    for _ in 0..=stops {
        if test_support::focused_id(cx).as_deref() == Some("templates-delete") {
            test_support::show_next_frame(cx);
            assert_focused_delete(cx, label, enabled);
            return;
        }
        keys(cx, "tab");
    }
    panic!("Tab never reached Delete among {stops} stops");
}

/// A rejected key proves little unless it reached the button with the expected Undo promise. Busy buttons
/// stay focusable but have no click handler, so the driver distinguishes them even when the label is unchanged.
fn assert_focused_delete(cx: &mut VisualTestContext, label: &str, enabled: bool) {
    let nodes = frame(cx);
    let delete = nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some("templates-delete"))
        .unwrap();
    assert!(delete.flags.focused, "Delete must still have focus");
    assert_eq!(delete.label.as_deref(), Some(label));
    assert_eq!(delete.flags.click, enabled);
}

/// A warning opened from a card mustn't hand Enter back to Delete. Even with Undo,
/// deleting the stored template would lose the model picked in the editor.
#[gpui::test]
fn a_card_warning_skips_delete_in_an_edited_template(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_unsaved(&mut helm, cx);
    focus_delete(cx, "Delete", true);
    crate::layers_tests::cancel_card_warning(cx);
    assert!(name_focused(cx));
    keys(cx, "enter");
    assert!(helm.commands().is_empty());
    assert_eq!(draft(cx).fields.model, Some(Some("gpt-6-luna".into())));
    focus_delete(cx, "Delete", true);
    keys(cx, "enter");
    finish_delete(&mut helm, "codex-deep", &without("codex-deep"), cx);
}

/// A fresh key may delete the new target only after presentation. Check the stored name and the end of the
/// write first, since a pending save or the old editor's name could reject the key for an unrelated reason.
fn delete_once_shown(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    name: &str,
    label: &str,
    key: &str,
) {
    settle(cx);
    assert_focused_delete(cx, label, true);
    cx.update(|_, cx| {
        let dialog = layers::last_opened::<super::dialog::TemplatesDialog>(cx).unwrap();
        let editor = dialog.read(cx).editor.as_ref().unwrap();
        assert_eq!(editor.previous(), Some(name));
        assert!(!editor.is_writing());
    });
    // The new footer is drawn. Only raw input lets the key beat the next presentation.
    cx.simulate_keystrokes(key);
    settle(cx);
    let sent = helm.commands();
    assert!(sent.is_empty(), "the unseen Delete sent {sent:?}");
    test_support::show_next_frame(cx);
    assert!(helm.commands().is_empty(), "presentation replayed the key");
    assert_focused_delete(cx, label, true);
    keys(cx, key);
    if label == "Delete permanently" {
        confirm_delete(helm, cx);
    }
    one(helm, Method::Delete, &format!("/api/templates/{name}"));
}

/// After a save on departure, the next editor can inherit focus on Delete. Enter must wait until the user
/// sees that this button would permanently delete a different template.
#[gpui::test]
fn delete_waits_for_the_editor_opened_after_save(cx: &mut TestAppContext) {
    let mut list = templates();
    list[2].fields.command = Some("make\u{200B}dev".into());
    let (mut helm, cx) = open_header(cx, &list, None);
    open_unsaved(&mut helm, cx);
    click(cx, "template-open-webbuilder");
    click(cx, "prompt-confirm");
    let (id, body) = one(&mut helm, Method::Put, "/api/templates/codex-deep");
    focus_delete(cx, "Delete", false);
    list[0].fields = serde_json::from_value(body).unwrap();
    push(&mut helm, &list, Availability::Available, cx);
    helm.reply(id, 200, None);
    delete_once_shown(&mut helm, cx, "webbuilder", "Delete permanently", "enter");
}

/// A rename changes the target of Delete. Space must wait until the enabled button for the new name appears.
#[gpui::test]
fn delete_waits_for_the_saved_name_after_rename(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    assert!(name_focused(cx));
    cx.simulate_input("er");
    settle(cx);
    click(cx, "templates-save");
    let (id, _) = one(&mut helm, Method::Post, "/api/template-rename");
    focus_delete(cx, "Delete", false);
    push_replacement(&mut helm, "codex-deep", &renamed(), cx);
    helm.reply(id, 200, Some(json!(renamed()[0])));
    delete_once_shown(&mut helm, cx, "codex-deeper", "Delete", "space");
}

/// Even with an unchanged name and label, the user saw a busy button. Saving an ordinary edit cannot arm
/// Enter until the enabled Delete has appeared again.
#[gpui::test]
fn delete_waits_for_the_enabled_button_after_save(cx: &mut TestAppContext) {
    let mut list = templates();
    let (mut helm, cx) = open_header(cx, &list, None);
    open_unsaved(&mut helm, cx);
    click(cx, "templates-save");
    let (id, body) = one(&mut helm, Method::Put, "/api/templates/codex-deep");
    focus_delete(cx, "Delete", false);
    list[0].fields = serde_json::from_value(body).unwrap();
    push(&mut helm, &list, Availability::Available, cx);
    helm.reply(id, 200, None);
    delete_once_shown(&mut helm, cx, "codex-deep", "Delete", "enter");
}

/// Repairing a legacy template changes Delete permanently to Delete. The store already knows about the repair
/// when Save answers, but Space must wait for the new label and enabled button together.
#[gpui::test]
fn delete_waits_for_the_repaired_template_after_save(cx: &mut TestAppContext) {
    let mut list = templates();
    list[2].fields.name = Some("old\u{200B}name".into());
    let (mut helm, cx) = open_header(cx, &list, None);
    open_editor(&mut helm, "template-open-webbuilder", cx);
    click(cx, "templates-remove-name");
    click(cx, "templates-save");
    let (id, body) = one(&mut helm, Method::Put, "/api/templates/webbuilder");
    focus_delete(cx, "Delete permanently", false);
    list[2].fields = serde_json::from_value(body).unwrap();
    push(&mut helm, &list, Availability::Available, cx);
    helm.reply(id, 200, None);
    delete_once_shown(&mut helm, cx, "webbuilder", "Delete", "space");
}

/// A repair elsewhere changes only the label. The editor stays open and idle, so neither the busy check nor
/// comparing names can stop Enter acting on the unseen change of kind.
#[gpui::test]
fn delete_waits_for_the_new_label_after_an_external_repair(cx: &mut TestAppContext) {
    let mut list = templates();
    list[2].fields.command = Some("make\u{200B}dev".into());
    let (mut helm, cx) = open_header(cx, &list, None);
    open_editor(&mut helm, "template-open-webbuilder", cx);
    focus_delete(cx, "Delete permanently", true);
    push(&mut helm, &templates(), Availability::Available, cx);
    delete_once_shown(&mut helm, cx, "webbuilder", "Delete", "enter");
}

/// Reopening the same row gives it a new editor. The old footer was shown, and its name and label still
/// match, so only checking which editor owns it can keep that click from deleting the reopened template.
#[gpui::test]
fn delete_waits_for_the_reopened_editor_even_with_the_same_name(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    test_support::show_next_frame(cx);
    let next = test_support::center(cx, "template-open-webbuilder");
    let back = test_support::center(cx, "template-open-codex-deep");
    let delete = test_support::center(cx, "templates-delete");
    cx.update(|window, cx| {
        let dialog = layers::last_opened::<super::dialog::TemplatesDialog>(cx).unwrap();
        let original = dialog
            .read(cx)
            .editor
            .as_ref()
            .unwrap()
            .name_focus(cx)
            .unwrap();
        test_support::click_before_redraw(next, window, cx);
        test_support::click_before_redraw(back, window, cx);
        let reopened = dialog.read(cx).editor.as_ref().unwrap();
        assert_eq!(reopened.previous(), Some("codex-deep"));
        assert_ne!(reopened.name_focus(cx).unwrap(), original);
        test_support::click_before_redraw(delete, window, cx);
    });
    test_support::show_next_frame(cx);
    assert!(helm.commands().is_empty());
    click(cx, "templates-delete");
    one(&mut helm, Method::Delete, "/api/templates/codex-deep");
}

/// R-F116A: Delete "is immediate with about ten seconds of in-dialog undo", and Undo "never restores the mark" (or a
/// key; R-ERVXQ, R-NE523). Specified: Delete on the marked `codex-deep` with an unsaved edit sends the deletion at
/// once; once deleted, the editor goes, focus moves to "+ New template" and the notice says "Deleted codex-deep."; Undo
/// saves the stored copy (not the edit) under its old name and nothing else, and the notice goes.
#[gpui::test]
fn delete_takes_effect_at_once_and_undo_restores_the_loaded_copy(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), Some("codex-deep"));
    open_unsaved(&mut helm, cx);
    delete_open(&mut helm, "codex-deep", &without("codex-deep"), cx);
    assert!(
        painted(cx).contains("Choose a template to edit"),
        "the editor went"
    );
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("templates-new")
    );
    // The name is host text, drawn as a block of its own, so the painted lines part it from the period.
    assert!(
        painted(cx).contains("Deleted codex-deep"),
        "{}",
        painted(cx)
    );

    click(cx, "templates-undo");
    let (id, body) = one(&mut helm, Method::Put, "/api/templates/codex-deep");
    assert_eq!(
        body,
        json!({"kind": "agent", "agent": "codex", "model": "gpt-6.1-sol", "effort": "high"})
    );
    push(&mut helm, &templates(), Availability::Available, cx);
    helm.reply(id, 200, None);
    settle(cx);
    assert!(!drawn(cx, "templates-undo-notice"));
    assert!(helm.commands().is_empty(), "no mark or key was written");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("templates-new"),
        "focus leaves the vanished Undo for + New template, as the old recovery put it"
    );
}

/// A user has only seconds to undo a deletion. When focus returns to the top of an overflowing list, the whole
/// offer must already be visible and clickable, even in the smallest window. If another template has taken the
/// name, the user must see why Undo failed without scrolling either.
#[test]
fn undo_stays_in_view_above_the_fold_of_a_long_list() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut list = templates();
        list.extend((0..16).map(|i| template(&format!("other-{i}"), TemplateFields::default())));
        let (mut helm, cx) = open_header(cx, &list, None);
        cx.simulate_resize(gpui::size(gpui::px(1600.), gpui::px(2400.)));
        settle(cx);
        open_editor(&mut helm, "template-open-codex-deep", cx);
        // Keep the editor's Delete button in reach for the click, then constrain the window before the reply.
        click(cx, "templates-delete");
        cx.simulate_resize(gpui::size(gpui::px(720.), gpui::px(560.)));
        settle(cx);
        finish_delete(&mut helm, "codex-deep", &list[1..], cx);

        assert_eq!(
            test_support::focused_id(cx).as_deref(),
            Some("templates-new")
        );
        let body = test_support::bounds(cx, "templates-body");
        assert!(test_support::bounds(cx, "templates-count").bottom() > body.bottom());
        let notice = test_support::bounds(cx, "templates-undo-notice");
        assert!(
            notice.top() >= body.bottom() && notice.bottom() <= gpui::px(560.),
            "{notice:?}"
        );
        let help = test_support::label(cx, "templates-undo-help").unwrap();
        assert!(help.contains("close Templates or delete another template"));
        assert!(painted(cx).contains(help.as_str()));

        push(&mut helm, &list, Availability::Available, cx);
        click(cx, "templates-undo");
        assert!(painted(cx).contains("Can't restore"));
        let reason = test_support::bounds(cx, "templates-editor-status");
        assert!(reason.top() >= test_support::bounds(cx, "templates-body").bottom());
        assert!(reason.bottom() <= gpui::px(560.), "{reason:?}");
    });
}

/// A template's name can be 128 bytes long. In the smallest window, such a name in wide letters and a refused Undo
/// need more room than the notice may take, so the end of the refusal is cut off. Specified (R-W4PPP): with focus on
/// Undo, Page Down brings the end of the refusal into view.
#[test]
fn a_refused_undo_of_a_long_name_scrolls_from_the_keyboard() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let name = "W".repeat(128);
        let long = template(&name, templates()[0].fields.clone());
        let (mut helm, cx) = open_header(cx, std::slice::from_ref(&long), None);
        open_editor(&mut helm, format!("template-open-{name}").leak(), cx);
        delete_open(&mut helm, &name, &[], cx);
        cx.simulate_resize(gpui::size(gpui::px(720.), gpui::px(560.)));
        push(&mut helm, &[long], Availability::Available, cx);
        click(cx, "templates-undo");
        settle(cx);
        let region = test_support::bounds(cx, "templates-notices");
        let refusal = test_support::bounds(cx, "templates-editor-status");
        assert!(
            refusal.bottom() > region.bottom(),
            "the premise: the refusal does not fit: {refusal:?} in {region:?}"
        );
        assert_eq!(
            test_support::focused_id(cx).as_deref(),
            Some("templates-undo")
        );
        keys(cx, "pagedown");
        settle(cx);
        assert!(
            test_support::bounds(cx, "templates-editor-status").bottom()
                <= region.bottom() + gpui::px(1.)
        );
    });
}

/// The notice's lifetime is R-F116A's: about ten seconds, replaced by a later deletion, ended by closing the dialog.
/// A replaced notice must not be cut short by the earlier one's deadline. Specified: a second deletion six seconds
/// after the first shows its own notice, which lasts past the first one's ten seconds and is gone ten seconds after
/// it; closing the dialog with a notice up drops the dialog, its notice and its deadline with it, and the dialog
/// opened again shows none.
#[gpui::test]
fn undo_lasts_ten_seconds_a_later_delete_replaces_it_and_closing_ends_it(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    delete_open(&mut helm, "codex-deep", &without("codex-deep"), cx);
    advance(cx, Duration::from_secs(6));
    click(cx, "template-open-webbuilder");
    let remaining = vec![templates()[1].clone()];
    delete_open(&mut helm, "webbuilder", &remaining, cx);
    assert!(painted(cx).contains("Deleted webbuilder"));
    advance(cx, Duration::from_secs(6));
    assert!(drawn(cx, "templates-undo-notice"), "its own ten seconds");
    advance(cx, Duration::from_secs(4));
    assert!(!drawn(cx, "templates-undo-notice"));

    click(cx, "template-open-kindless");
    delete_open(&mut helm, "kindless", &[], cx);
    assert!(drawn(cx, "templates-undo-notice"), "the premise");
    let closed = cx.update(|_, cx| {
        layers::last_opened_weak::<super::dialog::TemplatesDialog>(cx).expect("a dialog was opened")
    });
    keys(cx, "escape");
    assert!(!any_open(cx));
    assert!(closed.upgrade().is_none(), "the closed dialog is gone");
    click(cx, "templates-button");
    assert!(!drawn(cx, "templates-undo-notice"));
}

/// Why: the app could neither save nor delete a template stored as `web/api`, because the UI channel refuses such a
/// name in a path; only an agent could remove it. Specified (R-G1759): an edit of another field saves it under its own
/// name, Delete is the plain one, and Undo saves it back, all three with the name in the query (R-HQ281).
#[gpui::test]
fn a_stored_name_with_a_slash_saves_and_is_deleted_with_undo(cx: &mut TestAppContext) {
    const PATH: &str = "/api/templates?name=web%2Fapi";
    let mut stored = template("web/api", templates()[0].fields.clone());
    let (mut helm, cx) = open_header(cx, std::slice::from_ref(&stored), None);
    open_editor(&mut helm, "template-open-web/api", cx);
    click(cx, "templates-suggestion-gpt-6-luna");
    click(cx, "templates-save");
    let (id, body) = one(&mut helm, Method::Put, PATH);
    assert_eq!(body["model"], "gpt-6-luna", "{body}");
    stored.fields = serde_json::from_value(body.clone()).unwrap();
    push(&mut helm, &[stored], Availability::Available, cx);
    helm.reply(id, 200, None);
    settle(cx);

    assert!(!painted(cx).contains("Delete permanently"));
    click(cx, "templates-delete");
    let (id, _) = one(&mut helm, Method::Delete, PATH);
    push_removal(&mut helm, &[], "web/api", cx);
    helm.reply(id, 200, None);
    settle(cx);
    click(cx, "templates-undo");
    assert_eq!(one(&mut helm, Method::Put, PATH).1, body);
}

/// R-F116A: "undo refuses if the name was taken", while names stored before the new-name rule keep their Undo
/// (R-G1759). Specified: with `my review` (a spaced name storing workspace trust) deleted and then created
/// again by someone else, Undo is refused in the status line, sending nothing, and the notice stays; once the name is
/// free again, Undo saves it under the spaced name without workspace trust.
#[gpui::test]
fn undo_refuses_a_taken_name_and_keeps_a_spaced_one(cx: &mut TestAppContext) {
    let spaced = template(
        "my review",
        TemplateFields {
            kind: Some(LauncherKind::Command),
            command: Some("make review".into()),
            workspace_trust: Some(Some(true)),
            ..TemplateFields::default()
        },
    );
    let (mut helm, cx) = open_header(cx, std::slice::from_ref(&spaced), None);
    let path = ApiPath::api(&["templates", "my review"]).expect("a path");
    open_editor(&mut helm, "template-open-my review", cx);
    click(cx, "templates-delete");
    let (id, _) = one(&mut helm, Method::Delete, path.as_str());
    push_removal(&mut helm, &[], "my review", cx);
    helm.reply(id, 200, None);
    settle(cx);
    push(
        &mut helm,
        &[template("my review", TemplateFields::default())],
        Availability::Available,
        cx,
    );
    click(cx, "templates-undo");
    let text = painted(cx);
    assert!(
        text.contains("Can't restore") && text.contains("already uses that name"),
        "{text}"
    );
    assert!(helm.commands().is_empty());
    assert!(drawn(cx, "templates-undo-notice"));

    push_removal(&mut helm, &[], "my review", cx);
    click(cx, "templates-undo");
    let (_, body) = one(&mut helm, Method::Put, path.as_str());
    assert_eq!(body, json!({"kind": "command", "command": "make review"}));
}

/// R-NNAQK: a stored template "that fails the store's shape check" shows "Delete permanently" and gets no undo, since
/// Undo saves through the ordinary path the helm would refuse. Specified: a template whose command holds a zero-width
/// space needs explicit confirmation. Cancel keeps the earlier Undo, and only success ends it.
#[gpui::test]
fn a_template_failing_save_rules_is_deleted_permanently(cx: &mut TestAppContext) {
    let mut list = templates();
    list[2].fields.command = Some("make\u{200B}dev".into());
    let (mut helm, cx) = open_header(cx, &list, None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    let remaining: Vec<LaunchTemplate> = list[1..].to_vec();
    delete_open(&mut helm, "codex-deep", &remaining, cx);
    assert!(drawn(cx, "templates-undo-notice"), "the premise");
    click(cx, "template-open-webbuilder");
    assert!(painted(cx).contains("Delete permanently"));
    click(cx, "templates-delete");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("prompt-cancel")
    );
    let text = painted(cx);
    assert!(text.contains("no Undo"), "{text}");
    assert!(
        frame(cx)
            .iter()
            .any(|node| node.label.as_deref() == Some("webbuilder")
                && node.element_id.as_deref() == Some("template-delete-target")),
        "{text}"
    );
    keys(cx, "enter");
    assert!(!drawn(cx, "prompt-confirm"));
    assert!(helm.commands().is_empty());
    assert_eq!(draft(cx).name, "webbuilder");
    assert!(drawn(cx, "templates-undo-notice"));

    click(cx, "templates-delete");
    confirm_delete(&mut helm, cx);
    let (id, _) = one(&mut helm, Method::Delete, "/api/templates/webbuilder");
    keys(cx, "escape");
    assert!(drawn(cx, "prompt-confirm"));
    helm.reply(id, 409, Some(json!("fixture delete refused")));
    settle(cx);
    assert!(painted(cx).contains("fixture delete refused"));
    assert!(drawn(cx, "templates-undo-notice"));
    // Escape while waiting counts as moving on (R-HJR7J). The refusal must leave focus alone.
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("prompt-confirm")
    );
    assert!(helm.commands().is_empty());
    click(cx, "prompt-confirm");
    finish_delete(&mut helm, "webbuilder", &list[1..2], cx);
    assert!(!drawn(cx, "prompt-confirm"));
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("templates-new")
    );
    assert!(!drawn(cx, "templates-undo-notice"));
}

/// A macOS button press needn't focus the button. Escape must resume editing the draft,
/// while success moves to New template. Both attempts concern the saved name.
#[gpui::test]
fn permanent_delete_returns_to_the_draft_on_mac_cancel(cx: &mut TestAppContext) {
    let mut list = templates();
    list[2].fields.command = Some("make\u{200B}dev".into());
    let (mut helm, cx) = open_header(cx, &list, None);
    open_editor(&mut helm, "template-open-webbuilder", cx);
    click(cx, "templates-name");
    assert!(name_focused(cx));
    cx.simulate_input("x");
    settle(cx);
    let edited = draft(cx).name;
    assert_ne!(edited, "webbuilder");
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    click(cx, "templates-delete");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("prompt-cancel")
    );
    assert!(
        frame(cx)
            .iter()
            .any(|node| node.label.as_deref() == Some("webbuilder")
                && node.element_id.as_deref() == Some("template-delete-target"))
    );
    keys(cx, "escape");
    assert!(name_focused(cx));
    assert_eq!(draft(cx).name, edited);
    assert!(helm.commands().is_empty());
    click(cx, "templates-delete");
    confirm_delete(&mut helm, cx);
    finish_delete(&mut helm, "webbuilder", &list[..2], cx);
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("templates-new")
    );
}

/// The editor refuses to save a new environment without a recipe, but the store's shape check takes it, so Undo can put
/// such a template back (R-NNAQK). Why: calling its deletion
/// permanent would warn of a loss that does not happen. Specified: its Delete is the plain one, and Undo
/// saves it back with its empty recipe.
#[gpui::test]
fn a_stored_template_only_the_editor_refuses_is_deleted_with_undo(cx: &mut TestAppContext) {
    let body = delete_and_undo_a_stuck_template(
        cx,
        TemplateFields {
            kind: Some(LauncherKind::Agent),
            target: Some(farhelm_proto::LaunchTarget::Environment {
                recipe: String::new(),
                place: farhelm_proto::Place::TensorlakeAccount,
            }),
            ..TemplateFields::default()
        },
    );
    assert_eq!(body["target"]["recipe"], "", "{body}");
}

/// The same for a repository that is not `owner/repo` (R-6BFEX). Why: a template saved with one before the editor
/// refused it, or one that came with an imported configuration, still has to be removable without a false warning.
/// Specified: its Delete is the plain one, and Undo saves it back with the text it had.
#[gpui::test]
fn a_stored_template_with_a_bad_repository_is_deleted_with_undo(cx: &mut TestAppContext) {
    let body = delete_and_undo_a_stuck_template(
        cx,
        TemplateFields {
            kind: Some(LauncherKind::Agent),
            destination: Some(TemplateDestination::Github("project".into())),
            ..TemplateFields::default()
        },
    );
    assert_eq!(
        body,
        json!({"kind": "agent", "destination": {"github": "project"}})
    );
}

/// Undo restores the original bytes, including fields that now block an ordinary save. Including outer
/// model spaces catches accidentally routing the restore through the editor's normalization as well.
#[gpui::test]
fn a_stored_template_with_bad_save_values_is_deleted_with_undo(cx: &mut TestAppContext) {
    let fields = TemplateFields {
        kind: Some(LauncherKind::Agent),
        model: Some(Some(" old model ".into())),
        destination: Some(TemplateDestination::Folder("relative".into())),
        ..TemplateFields::default()
    };
    let body = delete_and_undo_a_stuck_template(cx, fields.clone());
    assert_eq!(body, json!(fields));
}

/// Open a stored template with `fields`, which the editor's own save check must refuse, delete it by the plain Delete
/// and press Undo; returns the body Undo saves it back with.
fn delete_and_undo_a_stuck_template(cx: &mut TestAppContext, fields: TemplateFields) -> Value {
    let saved = template("stuck", fields);
    let (mut helm, cx) = open_header(cx, &[saved], None);
    open_editor(&mut helm, "template-open-stuck", cx);
    assert!(
        draft(cx).refusal(None).is_some(),
        "the premise: the editor would not save it"
    );
    assert!(!painted(cx).contains("Delete permanently"));
    delete_open(&mut helm, "stuck", &[], cx);
    assert!(drawn(cx, "templates-undo-notice"));
    click(cx, "templates-undo");
    one(&mut helm, Method::Put, "/api/templates/stuck").1
}

/// Undo would have to recreate the retired declaration. Delete stays permanent even
/// after the user removes that declaration from the draft without saving it.
#[gpui::test]
fn a_saved_cursor_declaration_makes_deletion_permanent(cx: &mut TestAppContext) {
    check_permanent_deletion(cx, farhelm_proto::LaunchHarness::Cursor);
}

/// An old Grok declaration can't be recreated by Undo. Having a 2.x choice mustn't change that.
#[gpui::test]
fn a_saved_grok_declaration_makes_deletion_permanent(cx: &mut TestAppContext) {
    check_permanent_deletion(cx, farhelm_proto::LaunchHarness::Grok);
}

/// Removing the declaration makes the draft compatible. The saved copy still determines the delete label.
fn check_permanent_deletion(cx: &mut TestAppContext, retired: farhelm_proto::LaunchHarness) {
    let command = "my-tool {farhelm_args}";
    let saved = template(
        "old",
        TemplateFields {
            kind: Some(LauncherKind::Command),
            agent: Some(retired),
            command: Some(command.into()),
            yolo: Some(false),
            ..TemplateFields::default()
        },
    );
    let (mut helm, cx) = open_header(cx, &[saved], None);
    open_editor(&mut helm, "template-open-old", cx);
    assert!(drawn(cx, "templates-agent-refusal"));
    assert!(painted(cx).contains(&format!("{} · not supported", retired.display_name())));
    click(cx, "templates-remove-agent");
    assert_eq!(draft(cx).fields.agent, None);
    assert_eq!(draft(cx).fields.command.as_deref(), Some(command));
    assert!(painted(cx).contains("Delete permanently"));
    click(cx, "templates-delete");
    confirm_delete(&mut helm, cx);
    finish_delete(&mut helm, "old", &[], cx);
    assert!(!drawn(cx, "templates-undo-notice"));
}

/// A template saved before placeholder checks can still open with its command
/// intact. Delete is permanent because Undo would have to save that command.
/// A replacement under the same name changes the label on the next frame.
#[gpui::test]
fn a_template_with_a_quoted_placeholder_can_be_opened_and_deleted(cx: &mut TestAppContext) {
    let mut list = templates();
    let command = "tool '{cwd}'";
    list[2].fields.command = Some(command.into());
    let (mut helm, cx) = open_header(cx, &list, None);
    open_editor(&mut helm, "template-open-webbuilder", cx);
    assert_eq!(draft(cx).fields.command.as_deref(), Some(command));
    assert!(painted(cx).contains("Delete permanently"));
    let mut repaired = list.clone();
    repaired[2].fields.command = Some("tool {cwd}".into());
    push(&mut helm, &repaired, Availability::Available, cx);
    assert!(!painted(cx).contains("Delete permanently"));
    assert!(drawn(cx, "templates-delete"));
    push(&mut helm, &list, Availability::Available, cx);
    assert!(painted(cx).contains("Delete permanently"));
    click(cx, "templates-delete");
    confirm_delete(&mut helm, cx);
    finish_delete(&mut helm, "webbuilder", &list[..2], cx);
    assert!(!drawn(cx, "templates-undo-notice"));
}

/// R-NNAQK: "A click on "Delete permanently" never offers undo, and a click on plain "Delete" always does, even if the
/// stored copy changed in between". The press hands the dialog the kind its label was drawn with; this drives that
/// hand-over directly with a kind the store would no longer decide. Specified: the permanent kind on a template that
/// passes the rules offers no Undo, and the ordinary kind on one that fails them does.
#[gpui::test]
fn the_label_the_user_saw_decides_the_undo(cx: &mut TestAppContext) {
    let mut list = templates();
    list[2].fields.command = Some("make\u{200B}dev".into());
    let (mut helm, cx) = open_header(cx, &list, None);
    let cases = [
        ("codex-deep", DeleteKind::Permanent, false),
        ("webbuilder", DeleteKind::Restorable, true),
    ];
    for (round, (name, kind, undo)) in cases.into_iter().enumerate() {
        if round == 0 {
            open_editor(&mut helm, "template-open-codex-deep", cx);
        } else {
            click(cx, "template-open-webbuilder");
        }
        cx.update(|window, cx| {
            let dialog = layers::last_opened::<super::dialog::TemplatesDialog>(cx)
                .expect("a dialog is open");
            dialog.update(cx, |dialog, cx| {
                dialog.delete_editor(name, kind, window, cx)
            });
        });
        if kind == DeleteKind::Permanent {
            settle(cx);
            confirm_delete(&mut helm, cx);
        }
        let (id, _) = one(&mut helm, Method::Delete, &format!("/api/templates/{name}"));
        helm.reply(id, 200, None);
        settle(cx);
        assert_eq!(drawn(cx, "templates-undo-notice"), undo, "{name}");
    }
}

/// A click on an old Delete permanently footer must not delete the different template that just opened. A fresh
/// click after the new footer is shown still deletes the template it names.
#[gpui::test]
fn an_old_delete_footer_cannot_delete_the_new_editor(cx: &mut TestAppContext) {
    let mut list = templates();
    list[2].fields.command = Some("make\u{200B}dev".into());
    let (mut helm, cx) = open_header(cx, &list, None);
    open_editor(&mut helm, "template-open-webbuilder", cx);
    assert!(painted(cx).contains("Delete permanently"));
    // Make this a press on a shown action, so the presentation check alone cannot reject it.
    test_support::show_next_frame(cx);
    let next = test_support::center(cx, "template-open-codex-deep");
    let delete = test_support::center(cx, "templates-delete");
    cx.update(|window, cx| {
        test_support::click_before_redraw(next, window, cx);
        let dialog = layers::last_opened::<super::dialog::TemplatesDialog>(cx).unwrap();
        let editor = dialog.read(cx).editor.as_ref().unwrap();
        assert_eq!(editor.previous(), Some("codex-deep"));
        assert!(window.driver_nodes().iter().any(|node| {
            node.element_id.as_deref() == Some("templates-delete")
                && node.label.as_deref() == Some("Delete permanently")
        }));
        test_support::click_before_redraw(delete, window, cx);
    });
    test_support::show_next_frame(cx);
    assert!(
        helm.commands()
            .iter()
            .all(|command| command.method != Method::Delete)
    );
    assert_eq!(draft(cx).name, "codex-deep");
    assert!(!painted(cx).contains("Delete permanently"));
    click(cx, "templates-delete");
    one(&mut helm, Method::Delete, "/api/templates/codex-deep");
}

/// Legacy fill-ins make Save available on both templates without blocking a switch between them. The unpresented
/// editor must neither be saved nor copied when a press reaches the old footer after the switch.
#[gpui::test]
fn old_save_and_duplicate_cannot_act_on_the_new_editor(cx: &mut TestAppContext) {
    let mut list = templates();
    list[0].fields.kind = None;
    let (mut helm, cx) = open_header(cx, &list, None);
    open_editor(&mut helm, "template-open-kindless", cx);
    for button in ["templates-save", "templates-duplicate"] {
        assert!(
            painted(cx).contains("Unsaved changes"),
            "Save has legacy fill-ins"
        );
        let next = test_support::center(cx, "template-open-codex-deep");
        let action = test_support::center(cx, button);
        cx.update(|window, cx| {
            test_support::click_before_redraw(next, window, cx);
            let dialog = layers::last_opened::<super::dialog::TemplatesDialog>(cx).unwrap();
            let editor = dialog.read(cx).editor.as_ref().unwrap();
            assert_eq!(editor.previous(), Some("codex-deep"));
            assert!(editor.dirty(), "the new draft could also be saved");
            test_support::click_before_redraw(action, window, cx);
        });
        test_support::show_next_frame(cx);
        assert!(
            helm.commands().is_empty(),
            "the stale {button} sent nothing"
        );
        assert_eq!(
            draft(cx).name,
            "codex-deep",
            "the stale {button} left the new editor open"
        );
        click(cx, "template-open-kindless");
    }
}

/// The footer's Save, Duplicate and Delete check that the editor they were drawn for is still open; the field controls
/// used to reach "whatever editor is open" instead. A list row's press can open another template before the old
/// editor's controls are drawn again, and a press GPUI then dispatches to one of those old controls edited the
/// template that had just opened: an edit the user never made there, kept in its unsaved draft until discarded or
/// saved. Specified for a field's ✕, a switch choice and an "+ Add field" item: after the row press opened the other
/// template, the stale press leaves its draft exactly as opening it made it and sends nothing, and a fresh press on
/// the control the new editor shows still edits it.
#[gpui::test]
fn old_field_controls_cannot_edit_the_new_editor(cx: &mut TestAppContext) {
    let mut list = templates();
    list.push(template(
        "codex-fast",
        TemplateFields {
            kind: Some(LauncherKind::Agent),
            agent: Some(farhelm_proto::LaunchHarness::Codex),
            model: Some(Some("gpt-6-luna".into())),
            ..TemplateFields::default()
        },
    ));
    let (mut helm, cx) = open_header(cx, &list, None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    // Each control would change `codex-fast` if it reached it: it sets the model the ✕ removes, switches to Agent where
    // the choice is "Don't switch", and sets no prompt for the menu item to add.
    for control in [
        "templates-remove-model",
        "templates-switch-Don't switch",
        "templates-add-prompt",
    ] {
        if control == "templates-add-prompt" {
            click(cx, "templates-add");
        }
        assert!(
            drawn(cx, control),
            "the premise: the old editor draws {control}"
        );
        let next = test_support::center(cx, "template-open-codex-fast");
        let stale = test_support::center(cx, control);
        let opened = cx.update(|window, cx| {
            test_support::click_before_redraw(next, window, cx);
            let dialog = layers::last_opened::<super::dialog::TemplatesDialog>(cx).unwrap();
            let editor = dialog.read(cx).editor.as_ref().unwrap();
            assert_eq!(
                editor.previous(),
                Some("codex-fast"),
                "the row press opened the other template before the stale press"
            );
            let opened = editor.draft().clone();
            test_support::click_before_redraw(stale, window, cx);
            opened
        });
        // The premise: what each stale press would change is there to change.
        assert!(opened.fields.model.is_some());
        assert_eq!(opened.fields.kind, Some(LauncherKind::Agent));
        assert!(opened.fields.prompt.is_none());
        test_support::show_next_frame(cx);
        assert_eq!(
            draft(cx),
            opened,
            "the stale {control} left the new draft as it opened"
        );
        assert!(
            !painted(cx).contains("Unsaved changes"),
            "the stale {control} made no unsaved change"
        );
        assert!(
            helm.commands().is_empty(),
            "the stale {control} sent nothing"
        );
        click(cx, "template-open-codex-deep");
        assert_eq!(draft(cx).name, "codex-deep");
    }
    click(cx, "template-open-codex-fast");
    click(cx, "templates-remove-model");
    assert_eq!(
        draft(cx).fields.model,
        None,
        "a press on the ✕ the new editor shows still removes its model"
    );
}

/// A delete the helm refuses must say so and keep the template open, or the user believes it gone. Specified: the
/// helm's words show in the status line, the editor still holds the template, and no Undo is offered.
#[gpui::test]
fn a_refused_delete_is_reported_and_keeps_the_editor(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    click(cx, "templates-delete");
    let (id, _) = one(&mut helm, Method::Delete, "/api/templates/codex-deep");
    helm.reply(id, 409, Some(json!("fixture delete refused")));
    settle(cx);
    assert!(painted(cx).contains("fixture delete refused"));
    assert_eq!(draft(cx).name, "codex-deep");
    assert!(!drawn(cx, "templates-undo-notice"));
}

/// A press can reach the old footer after an agent deletes the open template. It must not send a deletion with no copy
/// to undo. Specified: with `codex-deep` deleted elsewhere, that press sends nothing and says the template has already
/// been deleted. The editor then shows the draft as a new template without Delete or Duplicate (R-Y3VFW).
#[gpui::test]
fn deleting_a_template_deleted_elsewhere_sends_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    // Present Delete first so the shown-frame check cannot reject the click on its own.
    test_support::show_next_frame(cx);
    let delete = test_support::center(cx, "templates-delete");
    cx.update(|window, cx| {
        test_support::withdraw_presented_choice::<LaunchTemplate>("codex-deep", cx);
        test_support::click_before_redraw(delete, window, cx);
    });
    settle(cx);
    assert!(!drawn(cx, "templates-delete"));
    assert!(!drawn(cx, "templates-duplicate"));
    assert!(painted(cx).contains("New template"));
    assert!(painted(cx).contains("This template has already been deleted."));
    assert!(helm.commands().is_empty());
}

/// Queue both changes before letting the executor run. A per-frame check would see only the replacement.
#[gpui::test]
fn leave_save_observes_a_deletion_between_frames(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), Some("codex-deep"));
    open_editor(&mut helm, "template-open-codex-deep", cx);
    cx.simulate_input("er");
    settle(cx);
    click(cx, "template-open-webbuilder");
    assert!(painted(cx).contains(QUESTION));
    let state = templates_state(&templates()[1..], Availability::Available);
    helm.push(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: vec![],
        remove: vec!["codex-deep".into()],
    });
    push(&mut helm, &templates(), Availability::Available, cx);
    click(cx, "prompt-confirm");
    one(&mut helm, Method::Put, "/api/templates/codex-deeper");
}

/// The permanent-delete question carries consent for the original only, even if the replacement
/// has the same defect and would also be deleted without Undo.
#[gpui::test]
fn permanent_delete_cannot_follow_a_reused_name(cx: &mut TestAppContext) {
    let mut list = templates();
    list[2].fields.command = Some("make\u{200B}dev".into());
    let (mut helm, cx) = open_header(cx, &list, None);
    open_editor(&mut helm, "template-open-webbuilder", cx);
    click(cx, "templates-delete");
    push_removal(&mut helm, &list[..2], "webbuilder", cx);
    push(&mut helm, &list, Availability::Available, cx);
    click(cx, "prompt-confirm");
    assert!(painted(cx).contains("already been deleted"));
    assert!(helm.commands().is_empty());
}

/// The stale Duplicate must refuse before asking to throw away edits to a now detached draft.
#[gpui::test]
fn stale_duplicate_keeps_edited_draft(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_unsaved(&mut helm, cx);
    let duplicate = test_support::center(cx, "templates-duplicate");
    cx.update(|window, cx| {
        test_support::withdraw_presented_choice::<LaunchTemplate>("codex-deep", cx);
        test_support::click_before_redraw(duplicate, window, cx);
    });
    settle(cx);
    assert!(!painted(cx).contains(QUESTION));
    assert!(painted(cx).contains("Can’t duplicate"));
    assert_eq!(draft(cx).fields.model, Some(Some("gpt-6-luna".into())));
    assert!(helm.commands().is_empty());
}

/// Discard meant to open a copy of the original. If it vanished, explain why the edited draft remains,
/// replacing the earlier Save error in the same line.
#[gpui::test]
fn discard_cannot_duplicate_a_missing_original(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_unsaved(&mut helm, cx);
    click(cx, "templates-save");
    let (id, _) = one(&mut helm, Method::Put, "/api/templates/codex-deep");
    helm.reply(id, 409, Some(json!("Save refused")));
    settle(cx);
    assert!(painted(cx).contains("Save refused"));
    click(cx, "templates-duplicate");
    push_removal(&mut helm, &templates()[1..], "codex-deep", cx);
    click(cx, "prompt-alternative-0");
    assert!(painted(cx).contains("Can’t duplicate"));
    assert_eq!(draft(cx).fields.model, Some(Some("gpt-6-luna".into())));
    assert!(helm.commands().is_empty());
}

/// Even a successful rename says nothing about a subsequent removal of its target. A queued Duplicate
/// must see the new draft state before it can replace that draft with a copy.
#[gpui::test]
fn deleted_rename_target_detaches_before_departure(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    cx.simulate_input("er");
    settle(cx);
    click(cx, "templates-duplicate");
    click(cx, "prompt-confirm");
    let (id, _) = one(&mut helm, Method::Post, "/api/template-rename");
    push_replacement(&mut helm, "codex-deep", &renamed(), cx);
    push_removal(&mut helm, &templates()[1..], "codex-deeper", cx);
    helm.reply(id, 200, Some(json!(renamed()[0])));
    settle(cx);
    assert_eq!(draft(cx).name, "codex-deeper");
    assert!(painted(cx).contains("Can’t duplicate"));
    assert!(!drawn(cx, "templates-delete"));
}

/// Detachment removes both stored-only controls. The shared focus checks must still pass and a fresh
/// Delete on a saved copy under the same name must wait for presentation.
#[gpui::test]
fn detaching_a_focused_footer_requires_a_fresh_delete(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    for button in ["templates-duplicate", "templates-delete"] {
        test_support::focus_without_pressing(cx, button);
        assert_eq!(test_support::focused_id(cx).as_deref(), Some(button));
        push_removal(&mut helm, &templates()[1..], "codex-deep", cx);
        assert!(!drawn(cx, button));
        click(cx, "templates-save");
        let (id, _) = one(&mut helm, Method::Put, "/api/templates/codex-deep");
        push(&mut helm, &templates(), Availability::Available, cx);
        helm.reply(id, 200, None);
        settle(cx);
        if button == "templates-delete" {
            let at = test_support::center(cx, "templates-delete");
            cx.update(|window, cx| test_support::click_before_redraw(at, window, cx));
            settle(cx);
            assert!(helm.commands().is_empty());
            test_support::show_next_frame(cx);
            click(cx, "templates-delete");
            one(&mut helm, Method::Delete, "/api/templates/codex-deep");
        }
    }
}

/// The old dialog had one status line, which every save cleared; an Undo refusal must not linger in the pinned messages as if
/// it answered a later, unrelated save. Specified: with `codex-deep` deleted and its name taken again, Undo's refusal
/// shows while `webbuilder` is open; an edit and a successful save of `webbuilder` clear it.
#[gpui::test]
fn a_later_save_clears_an_undo_refusal(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    delete_open(&mut helm, "codex-deep", &without("codex-deep"), cx);
    click(cx, "template-open-webbuilder");
    push(&mut helm, &templates(), Availability::Available, cx);
    click(cx, "templates-undo");
    assert!(
        painted(cx).contains("Can't restore"),
        "the premise: Undo was refused"
    );
    click(cx, "templates-command");
    cx.simulate_input("x");
    settle(cx);
    click(cx, "templates-save");
    let (id, _) = one(&mut helm, Method::Put, "/api/templates/webbuilder");
    helm.reply(id, 200, None);
    settle(cx);
    assert!(!painted(cx).contains("Can't restore"));
}

/// The other order of the case above, and the one that loses something: an editor's older message hid why Undo
/// failed, so the user could believe the deleted template was back (R-0GZCQ: "Every failed operation surfaces a
/// concrete, actionable error in the client"). Specified: with `codex-deep` deleted, a save of `webbuilder` is refused
/// and says so; Undo, whose save the helm then refuses too, shows the helm's words for the Undo and not the save's;
/// and once `codex-deep` is taken again, another Undo says it can't restore it.
#[gpui::test]
fn an_undo_refusal_replaces_an_earlier_save_refusal(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    delete_open(&mut helm, "codex-deep", &without("codex-deep"), cx);
    click(cx, "template-open-webbuilder");
    click(cx, "templates-command");
    cx.simulate_input("x");
    settle(cx);
    click(cx, "templates-save");
    let (id, _) = one(&mut helm, Method::Put, "/api/templates/webbuilder");
    helm.reply(id, 503, Some(json!("fixture save refused")));
    settle(cx);
    assert!(
        painted(cx).contains("fixture save refused"),
        "the premise: the editor shows its refused save"
    );
    click(cx, "templates-undo");
    let (id, _) = one(&mut helm, Method::Put, "/api/templates/codex-deep");
    helm.reply(id, 503, Some(json!("fixture undo refused")));
    settle(cx);
    let text = painted(cx);
    assert!(text.contains("fixture undo refused"), "{text}");
    assert!(!text.contains("fixture save refused"), "{text}");

    click(cx, "templates-save");
    let (id, _) = one(&mut helm, Method::Put, "/api/templates/webbuilder");
    helm.reply(id, 503, Some(json!("fixture save refused")));
    settle(cx);
    assert!(
        painted(cx).contains("fixture save refused"),
        "the premise again"
    );
    push(&mut helm, &templates(), Availability::Available, cx);
    click(cx, "templates-undo");
    let text = painted(cx);
    assert!(text.contains("Can't restore"), "{text}");
    assert!(!text.contains("fixture save refused"), "{text}");
    assert!(helm.commands().is_empty(), "nothing was sent");
}

/// The store can already show the new name and shortcuts while Save is busy. A departure must wait
/// for the rename's reply before replacing the draft with the other row's template.
#[gpui::test]
fn save_from_the_question_waits_for_a_whole_rename(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), Some("codex-deep"));
    push_preferences(&mut helm, Some("codex-deep"), &[("1", "codex-deep")], cx);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    assert!(name_focused(cx));
    cx.simulate_input("er");
    settle(cx);
    click(cx, "template-open-webbuilder");
    click(cx, "prompt-confirm");
    let (id, _) = one(&mut helm, Method::Post, "/api/template-rename");
    push_replacement(&mut helm, "codex-deep", &renamed(), cx);
    push_preferences(
        &mut helm,
        Some("codex-deeper"),
        &[("1", "codex-deeper")],
        cx,
    );
    assert_eq!(
        draft(cx).name,
        "codex-deeper",
        "still waiting for the reply"
    );
    helm.reply(id, 200, Some(json!(renamed()[0])));
    settle(cx);
    assert_eq!(draft(cx).name, "webbuilder");
    assert!(helm.commands().is_empty());
}

/// The dialog's writes go one at a time, and a bolt click delivered in the same frame as a Delete press reaches a bolt
/// not yet drawn busy. Specified: with a deletion in flight, a bolt's toggle, as that click would run it, sends nothing.
#[gpui::test]
fn a_bolt_write_waits_for_a_delete_in_flight(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    click(cx, "templates-delete");
    one(&mut helm, Method::Delete, "/api/templates/codex-deep");
    cx.update(|_, cx| {
        let dialog =
            layers::last_opened::<super::dialog::TemplatesDialog>(cx).expect("a dialog is open");
        dialog.update(cx, |dialog, cx| dialog.toggle_mark("webbuilder", false, cx));
    });
    settle(cx);
    assert!(helm.commands().is_empty());
}

/// The mirror of the case above, the old spec's "deletion waits for an in-flight quick mark before clearing it": the
/// helm clears a deleted template's ⚡ mark with the deletion, so a deletion sent while a mark write is out could race
/// it, leaving a mark on a name that is gone or a cleared mark the user just set. Specified: with `codex-deep` open and
/// its bolt's write unanswered, Delete sends nothing and the editor stays on `codex-deep`; once the helm stores the
/// mark and answers, the early press is not replayed, and a new Delete deletes it and the notice says so.
#[gpui::test]
fn delete_waits_for_a_bolt_write_in_flight(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    click(cx, "template-bolt-codex-deep");
    let (id, body) = one(&mut helm, Method::Put, "/api/preferences");
    assert_eq!(body, json!({"quick_launch_template": "codex-deep"}));
    click(cx, "templates-delete");
    assert!(
        helm.commands().is_empty(),
        "Delete waits for the bolt's write"
    );
    assert_eq!(draft(cx).name, "codex-deep", "and the editor stays");

    push_preferences(&mut helm, Some("codex-deep"), &[], cx);
    helm.reply(id, 204, None);
    settle(cx);
    assert!(
        helm.commands().is_empty(),
        "the early press was dropped, not replayed"
    );
    delete_open(&mut helm, "codex-deep", &without("codex-deep"), cx);
    assert!(
        painted(cx).contains("Deleted codex-deep"),
        "{}",
        painted(cx)
    );
}

/// The old "older template name deletion warns before permanently deleting": whether Delete can be undone depends on
/// the template as stored, which is what Undo would save back, never on the draft. A repaired draft that offered Undo
/// would promise a restore the helm refuses. Specified: a command template whose stored session name holds an emoji
/// joiner, its name field removed, added again and typed clean, still shows "Delete permanently", whose help says undo
/// is not available; deleting it sends the deletion and shows no Undo notice.
#[gpui::test]
fn a_repaired_draft_of_a_template_failing_save_rules_still_deletes_permanently(
    cx: &mut TestAppContext,
) {
    let mut list = templates();
    list[2].fields.name = Some("joined \u{1F469}\u{200D}\u{1F4BB}".into());
    let (mut helm, cx) = open_header(cx, &list, None);
    open_editor(&mut helm, "template-open-webbuilder", cx);
    click(cx, "templates-remove-name");
    click(cx, "templates-add");
    click(cx, "templates-add-name");
    click(cx, "templates-session-name");
    settle(cx);
    cx.simulate_input("repaired draft");
    settle(cx);
    assert_eq!(
        draft(cx).fields.name.as_deref(),
        Some("repaired draft"),
        "the premise: the draft's name is clean"
    );
    assert!(
        painted(cx).contains("Delete permanently"),
        "{}",
        painted(cx)
    );
    let help = crate::session_list::host_rail::tests::hover_help(cx, "templates-delete")
        .expect("the premise: Delete's help is showing");
    assert!(help.contains("Undo isn't available"), "{help}");
    let remaining: Vec<LaunchTemplate> = list[..2].to_vec();
    click(cx, "templates-delete");
    confirm_delete(&mut helm, cx);
    finish_delete(&mut helm, "webbuilder", &remaining, cx);
    assert!(!drawn(cx, "templates-undo-notice"), "no Undo is offered");
}
