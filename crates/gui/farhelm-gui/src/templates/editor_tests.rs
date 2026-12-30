//! Tests of the template editor, driven through the Templates dialog over the helm client's fake: opening a row or a
//! new template, editing, adding and removing fields, and Save, its refusals and its busy state.
//!
//! The dialog is opened from the dialog tests' header ([`super::dialog_tests::Header`]), as the list header's
//! Templates button will open it. The first editor a dialog opens reads the model catalog, which the tests answer
//! ([`open_editor`]); every step ends in one of the shared harness's step helpers, so the focus and layer invariants
//! are checked after each.

use farhelm_helm_client::fake::FakeHelm;
use farhelm_helm_client::{ApiPath, Method};
use farhelm_proto::launcher::{LaunchTemplate, LauncherKind, TemplateDestination, TemplateFields};
use farhelm_proto::ui_channel::{
    Availability, Collection, CollectionChanges, CollectionMeta, CollectionState, HostView,
    KeyedEntry, PREFERENCES_KEY, Preferences,
};
use farhelm_proto::{LaunchEffort, LaunchHarness, LaunchTarget, Place};
use gpui::{TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use super::dialog_tests::{open_header, open_header_with, painted, push, template};
use super::fields::Draft;
use crate::components::EditCommand;
use crate::focus;
use crate::launcher::entry_tests::check_retained_recipe;
use crate::layers;
use crate::test_support::{self, any_open, click, frame, keys, label, meta, settle};

// ---- Helpers -------------------------------------------------------------------------------------------------------

/// The templates most tests start with, in the helm's order (by name): one with a launch kind, which opens clean, one
/// without, which opens with its switch inferred, and a command launch.
pub(super) fn templates() -> Vec<LaunchTemplate> {
    vec![
        template(
            "codex-deep",
            TemplateFields {
                kind: Some(LauncherKind::Agent),
                agent: Some(LaunchHarness::Codex),
                model: Some(Some("gpt-6.1-sol".into())),
                effort: Some(Some(LaunchEffort::High.into())),
                ..TemplateFields::default()
            },
        ),
        template(
            "kindless",
            TemplateFields {
                agent: Some(LaunchHarness::Codex),
                ..TemplateFields::default()
            },
        ),
        template(
            "webbuilder",
            TemplateFields {
                kind: Some(LauncherKind::Command),
                command: Some("make dev".into()),
                ..TemplateFields::default()
            },
        ),
    ]
}

/// The model catalog the tests answer the editor's read with: two Codex models.
fn catalog() -> Value {
    json!([
        {"id": "gpt-6-luna", "harness": "codex", "efforts": ["low", "medium", "high"]},
        {"id": "gpt-6.1-sol", "harness": "codex", "efforts": ["low", "medium", "high"]},
    ])
}

/// Open the dialog from the header and click `opener` (a row's open button or "+ New template"), then answer the model
/// catalog read the first editor sends. Asserts that read was all that was sent, so a test's later commands are its
/// own.
pub(super) fn open_editor(helm: &mut FakeHelm, opener: &'static str, cx: &mut VisualTestContext) {
    click(cx, "templates-button");
    click(cx, opener);
    settle(cx);
    let sent = helm.commands();
    assert_eq!(sent.len(), 1, "only the catalog was read: {sent:?}");
    assert_eq!(
        (sent[0].method, sent[0].path.as_str()),
        (Method::Get, "/api/launch-catalog")
    );
    helm.reply(sent[0].id, 200, Some(catalog()));
    settle(cx);
}

/// The open editor's draft.
pub(super) fn draft(cx: &mut VisualTestContext) -> Draft {
    cx.update(|_, cx| {
        let dialog =
            layers::last_opened::<super::dialog::TemplatesDialog>(cx).expect("a dialog is open");
        let dialog = dialog.read(cx);
        dialog
            .editor
            .as_ref()
            .expect("an editor is open")
            .draft()
            .clone()
    })
}

/// Whether the open editor's name field holds focus.
pub(super) fn name_focused(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| {
        let dialog =
            layers::last_opened::<super::dialog::TemplatesDialog>(cx).expect("a dialog is open");
        let dialog = dialog.read(cx);
        dialog
            .editor
            .as_ref()
            .and_then(|editor| editor.name_focus(cx))
            .is_some_and(|name| name.is_focused(window))
    })
}

/// Replace all the text of the focused field with `text`, as selecting it all and typing does.
fn retype(cx: &mut VisualTestContext, text: &str) {
    cx.update(|window, cx| window.dispatch_action(EditCommand::SelectAll.action(), cx));
    cx.simulate_input(text);
    settle(cx);
}

/// The template writes sent since the last call: each one's path and body.
fn saves(helm: &mut FakeHelm) -> Vec<(String, Value)> {
    helm.commands()
        .into_iter()
        .map(|sent| {
            assert_eq!(sent.method, Method::Put, "only saves are sent: {sent:?}");
            (sent.path, sent.body.unwrap_or_default())
        })
        .collect()
}

/// Whether the element drawn under `id` reports itself pressed; `None` when it is not drawn.
fn pressed(cx: &mut VisualTestContext, id: &str) -> Option<bool> {
    frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .map(|node| node.toggled == Some(gpui::Toggled::True))
}

/// Whether anything is drawn under `id`.
pub(super) fn drawn(cx: &mut VisualTestContext, id: &str) -> bool {
    frame(cx)
        .into_iter()
        .any(|node| node.element_id.as_deref() == Some(id))
}

/// The ids of the editor's field rows, in drawn order.
fn field_rows(cx: &mut VisualTestContext) -> Vec<String> {
    frame(cx)
        .into_iter()
        .filter_map(|node| node.element_id.map(|id| id.to_string()))
        .filter(|id| id.starts_with("templates-field-"))
        .collect()
}

// ---- Opening ---------------------------------------------------------------------------------------------------------

/// The old dialog opened with nothing in the editor and focus on "+ New template", and R-7TM3J's editor is "the
/// selected template's editor": until a row is chosen there is nothing to edit. Specified: the pane says how to open
/// one, and focus starts on "+ New template".
#[gpui::test]
fn nothing_is_open_until_a_row_or_new_template_opens_one(cx: &mut TestAppContext) {
    let (_helm, cx) = open_header(cx, &templates(), None);
    click(cx, "templates-button");
    settle(cx);
    let text = painted(cx);
    assert!(
        text.contains("Choose a template to edit, or make a new one."),
        "{text}"
    );
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("templates-new")
    );
}

/// A row opens its template in the editor: the heading says it edits a stored template, the row is drawn pressed so
/// the list shows which template is open, and focus moves to the name field, as the old dialog's Open did. Opening
/// the same row again must not throw away what was typed (the old dialog's "reselecting preserves edits" case).
#[gpui::test]
fn a_row_opens_its_template_pressed_with_focus_on_its_name(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    let text = painted(cx);
    assert!(text.contains("Edit template"), "{text}");
    assert!(!text.contains("Unsaved changes"), "it opens clean: {text}");
    assert_eq!(pressed(cx, "template-open-codex-deep"), Some(true));
    assert_eq!(pressed(cx, "template-open-webbuilder"), Some(false));
    assert!(name_focused(cx), "focus is on the name field");
    assert_eq!(
        field_rows(cx),
        vec![
            "templates-field-agent",
            "templates-field-model",
            "templates-field-effort"
        ],
        "one row per field it sets, in the editor's order"
    );

    cx.simulate_input("-two");
    settle(cx);
    click(cx, "template-open-codex-deep");
    settle(cx);
    assert_eq!(draft(cx).name, "codex-deep-two", "reopening kept the edit");
    assert!(painted(cx).contains("Unsaved changes"));
    assert!(helm.commands().is_empty(), "nothing was sent");
}

/// The rest of the old "reselecting the current template preserves edits and renames": the row the editor holds stays a
/// no-op for any field, not just the name, and still after a save, when the editor holds the saved template as its
/// baseline; a reopen that reloaded the stored copy would silently drop the edit or the rename being typed. Specified:
/// with `codex-deep`'s model edited, a click on its row asks nothing and keeps the edit; after that edit is saved, a
/// new name typed in the name field survives another click on the row, which again asks nothing and sends nothing.
#[gpui::test]
fn reopening_the_open_row_keeps_any_edit_also_after_a_save(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    let luna = Some(Some("gpt-6-luna".to_owned()));
    click(cx, "templates-suggestion-gpt-6-luna");
    assert_eq!(draft(cx).fields.model, luna, "the premise: the model edit");
    click(cx, "template-open-codex-deep");
    assert!(!drawn(cx, "prompt-confirm"), "no leave question");
    assert_eq!(draft(cx).fields.model, luna, "reopening kept the model");

    click(cx, "templates-save");
    let (id, saved) = one(&mut helm, Method::Put, "/api/templates/codex-deep");
    let mut stored = templates();
    stored[0].fields = serde_json::from_value(saved).expect("the fields decode");
    push(&mut helm, &stored, Availability::Available, cx);
    helm.reply(id, 200, None);
    settle(cx);
    assert!(
        !painted(cx).contains("Unsaved changes"),
        "the premise: saved"
    );
    click(cx, "templates-name");
    retype(cx, "codex-renamed");
    click(cx, "template-open-codex-deep");
    assert!(!drawn(cx, "prompt-confirm"), "no leave question");
    assert_eq!(draft(cx).name, "codex-renamed", "reopening kept the rename");
    assert!(helm.commands().is_empty(), "nothing was sent");
}

/// "+ New template" opens an empty draft on the Agent switch (the old editor's new draft), headed "New template",
/// with no row pressed and focus in its empty name field. Even a launchable draft has no bolt until it's saved.
#[gpui::test]
fn new_template_opens_an_empty_draft(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "templates-new", cx);
    assert!(painted(cx).contains("New template"));
    assert_eq!(draft(cx), Draft::default());
    assert_eq!(pressed(cx, "template-open-codex-deep"), Some(false));
    assert!(name_focused(cx));
    assert!(field_rows(cx).is_empty(), "it sets nothing yet");
    click(cx, "templates-add");
    click(cx, "templates-add-agent");
    assert!(farhelm_proto::launcher::quick_launch_eligible(
        &draft(cx).fields
    ));
    assert!(
        painted(cx).contains("Save this template, then click ⚡"),
        "{}",
        painted(cx)
    );
}

/// R-867CZ: "Existing kindless templates keep applying as stored; opening one infers its switch in the draft only,
/// marked unsaved against its original baseline, and saving stores that switch." Specified: a kindless template opens
/// with the inferred switch chosen, the hint saying so, and unsaved changes; its Save stores the switch.
#[gpui::test]
fn a_kindless_template_opens_with_its_inferred_switch_unsaved(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-kindless", cx);
    let text = painted(cx);
    assert!(
        text.contains("This older template doesn't set a launch mode yet."),
        "{text}"
    );
    assert!(text.contains("Unsaved changes"), "{text}");
    assert_eq!(pressed(cx, "templates-switch-Agent"), Some(true));
    click(cx, "templates-save");
    assert_eq!(
        saves(&mut helm),
        vec![(
            "/api/templates/kindless".to_owned(),
            json!({"kind": "agent", "agent": "codex"})
        )]
    );
}

// ---- Saving ----------------------------------------------------------------------------------------------------------

/// The model stays as typed until the write succeeds. Then the box, draft and baselines must all agree
/// with the stored ID so another Save is inert and closing doesn't ask about an edit already saved.
#[gpui::test]
fn saving_trims_the_model_in_the_write_and_the_editor(cx: &mut TestAppContext) {
    let model = super::editor::Text::Field(super::fields::Field::Model);
    let mut stored = templates();
    let (mut helm, cx) = open_header(cx, &stored, None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    focus_input(cx, "templates-model", model);
    retype(cx, " gpt-6-luna ");
    assert_eq!(input_text(cx, model), " gpt-6-luna ");
    click(cx, "templates-save");
    let (id, body) = one(&mut helm, Method::Put, "/api/templates/codex-deep");
    assert_eq!(body["model"], "gpt-6-luna");
    assert_eq!(input_text(cx, model), " gpt-6-luna ");
    stored[0].fields = serde_json::from_value(body).unwrap();
    push(&mut helm, &stored, Availability::Available, cx);
    helm.reply(id, 200, None);
    settle(cx);
    assert_eq!(input_text(cx, model), "gpt-6-luna");
    assert_eq!(draft(cx).fields, stored[0].fields);
    assert!(!painted(cx).contains("Unsaved changes"));
    click(cx, "templates-save");
    keys(cx, "escape");
    settle(cx);
    assert!(!any_open(cx));
    assert!(helm.commands().is_empty());
}

/// Typing a trailing space on a clean model changes nothing. A stored space, though, is repairable on
/// opening and only removing it by hand counts as an edit on departure. A kindless template still lets
/// the user undo its inferred switch without a question even when the stored model needs trimming.
#[gpui::test]
fn outer_model_spaces_only_ask_about_real_edits(cx: &mut TestAppContext) {
    let model = super::editor::Text::Field(super::fields::Field::Model);
    let mut stored = templates();
    stored[1].fields.model = Some(Some("model ".into()));
    stored.push(template(
        "spaced",
        TemplateFields {
            kind: Some(LauncherKind::Agent),
            model: Some(Some("model ".into())),
            ..TemplateFields::default()
        },
    ));
    let (mut helm, cx) = open_header(cx, &stored, None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    focus_input(cx, "templates-model", model);
    retype(cx, "gpt-6.1-sol ");
    assert_eq!(input_text(cx, model), "gpt-6.1-sol ");
    assert!(!painted(cx).contains("Unsaved changes"));
    click(cx, "templates-save");
    assert!(helm.commands().is_empty());
    click(cx, "template-open-kindless");
    assert_eq!(draft(cx).name, "kindless");
    assert_eq!(draft(cx).fields.kind, Some(LauncherKind::Agent));
    click(cx, "templates-switch-Don't switch");
    assert_eq!(draft(cx).fields.kind, None);
    click(cx, "template-open-spaced");
    assert_eq!(draft(cx).name, "spaced");
    assert_eq!(input_text(cx, model), "model ");
    assert!(painted(cx).contains("Unsaved changes"));
    keys(cx, "escape");
    settle(cx);
    assert!(!any_open(cx));
    open_editor(&mut helm, "template-open-spaced", cx);
    focus_input(cx, "templates-model", model);
    retype(cx, "model");
    assert_eq!(input_text(cx, model), "model");
    keys(cx, "escape");
    settle(cx);
    assert!(drawn(cx, "prompt-confirm"));
    click(cx, "prompt-confirm");
    let (_, body) = one(&mut helm, Method::Put, "/api/templates/spaced");
    assert_eq!(body["model"], "model");
}

/// An inferred switch enables Save even without typing. A space that Save would trim must not turn
/// that automatic change into a reason to interrupt the user on departure.
#[gpui::test]
fn a_kindless_template_ignores_a_space_typed_after_the_model(cx: &mut TestAppContext) {
    let mut stored = templates();
    stored[1].fields.model = Some(Some("model".into()));
    let (mut helm, cx) = open_header(cx, &stored, None);
    open_editor(&mut helm, "template-open-kindless", cx);
    let model = super::editor::Text::Field(super::fields::Field::Model);
    focus_input(cx, "templates-model", model);
    retype(cx, "model ");
    assert_eq!(input_text(cx, model), "model ");
    assert!(painted(cx).contains("Unsaved changes"));
    keys(cx, "escape");
    settle(cx);
    assert!(!any_open(cx));
    assert!(helm.commands().is_empty());
}

/// A custom model also fails the store's grammar check. Save should name the field and explain
/// the whitespace problem even when that more general check would reject it too.
#[gpui::test]
fn a_custom_model_with_spaces_gets_the_field_remedy_on_save(cx: &mut TestAppContext) {
    let fields = TemplateFields {
        kind: Some(LauncherKind::Agent),
        agent: Some(LaunchHarness::Custom),
        custom_agent: Some(Some("acme".into())),
        model: Some(Some("bad model".into())),
        ..TemplateFields::default()
    };
    let (mut helm, cx) = open_header(cx, &[template("custom", fields)], None);
    open_editor(&mut helm, "template-open-custom", cx);
    assert!(drawn(cx, "templates-model-refusal"));
    retype(cx, "renamed");
    click(cx, "templates-save");
    assert!(
        painted(cx).contains("Model: enter a model ID without spaces"),
        "{}",
        painted(cx)
    );
    assert!(saves(&mut helm).is_empty());
}

/// Field messages use plain text. A stored line separator in a model or a hidden folder prefix must never
/// reach that text. Both rows explain the repair and removing the invalid fields makes Save work again.
#[gpui::test]
fn model_and_folder_refusals_keep_hidden_text_out_of_the_message(cx: &mut TestAppContext) {
    let fields = TemplateFields {
        kind: Some(LauncherKind::Agent),
        model: Some(Some("private\u{2028}model".into())),
        destination: Some(TemplateDestination::Folder("\u{202e}/private".into())),
        ..TemplateFields::default()
    };
    let (mut helm, cx) = open_header(cx, &[template("hidden", fields)], None);
    open_editor(&mut helm, "template-open-hidden", cx);
    assert!(drawn(cx, "templates-model-refusal"));
    assert!(drawn(cx, "templates-destination-refusal"));
    click(cx, "templates-add");
    click(cx, "templates-add-effort");
    for (field, fix) in [
        (
            "templates-remove-model",
            "Model: enter a model ID without spaces",
        ),
        (
            "templates-remove-destination",
            "Destination: start the folder path with / or ~/",
        ),
    ] {
        let reason = draft(cx).refusal(None).unwrap().accessible_name();
        assert!(
            reason.starts_with(fix) && !reason.contains("private"),
            "{reason}"
        );
        click(cx, "templates-save");
        assert!(painted(cx).contains(fix), "{}", painted(cx));
        assert!(helm.commands().is_empty());
        click(cx, field);
    }
    click(cx, "templates-save");
    let (_, body) = one(&mut helm, Method::Put, "/api/templates/hidden");
    assert_eq!(body, json!({"kind":"agent", "effort":null}));
}

/// R-1RSBF covers both Save and a fresh Enter in an editable one-line field. Exercise the button here,
/// including the busy interval (R-MFVYP). A clean Save sends nothing. After a model pick, Save writes
/// the whole template once and keeps focus. A second press does nothing during the write or after success.
#[gpui::test]
fn save_writes_the_whole_template_once_and_keeps_focus(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    // A click focuses the button it presses, as it does on Linux; pinned so the premise holds on every platform.
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    open_editor(&mut helm, "template-open-codex-deep", cx);
    click(cx, "templates-save");
    assert!(saves(&mut helm).is_empty(), "a clean Save does nothing");

    click(cx, "templates-suggestion-gpt-6-luna");
    assert!(painted(cx).contains("Unsaved changes"));
    click(cx, "templates-save");
    let sent = helm.commands();
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!(
        (sent[0].method, sent[0].path.as_str()),
        (Method::Put, "/api/templates/codex-deep")
    );
    let saved = json!({"kind": "agent", "agent": "codex", "model": "gpt-6-luna", "effort": "high"});
    assert_eq!(sent[0].body, Some(saved.clone()));

    click(cx, "templates-save");
    assert!(
        helm.commands().is_empty(),
        "a press while saving sends nothing"
    );
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("templates-save")
    );

    // The helm stores it and pushes the list before it replies, as the channel orders a command's changes.
    let mut stored = templates();
    stored[0].fields = serde_json::from_value(saved).expect("the fields decode");
    push(&mut helm, &stored, Availability::Available, cx);
    helm.reply(sent[0].id, 200, None);
    settle(cx);
    assert!(
        !painted(cx).contains("Unsaved changes"),
        "the saved draft is the baseline"
    );
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("templates-save"),
        "Save kept focus"
    );
    click(cx, "templates-save");
    assert!(helm.commands().is_empty(), "Save is inert again");
}

/// Enter in Name must take the same atomic rename path as Save. Model uses an ordinary save. Both must
/// keep the typing focus through the reply, and neither a repeat nor a second press mid-write may send again.
#[gpui::test]
fn fresh_enter_saves_name_and_model_without_moving_focus(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    assert!(name_focused(cx));
    retype(cx, "codex-deeper");
    assert!(painted(cx).contains("Unsaved changes"));
    test_support::press(cx, "enter", true);
    test_support::release(cx, "enter");
    assert!(helm.commands().is_empty());
    assert!(name_focused(cx));
    keys(cx, "enter");
    settle(cx);
    let (id, body) = one(&mut helm, Method::Post, "/api/template-rename");
    let mut list = renamed();
    assert_eq!(
        body,
        json!({"from":"codex-deep", "to":"codex-deeper", "fields":list[0].fields})
    );
    assert!(name_focused(cx));
    keys(cx, "enter");
    assert!(helm.commands().is_empty());
    push_replacement(&mut helm, "codex-deep", &list, cx);
    helm.reply(id, 200, None);
    settle(cx);
    assert!(name_focused(cx));
    assert!(!painted(cx).contains("Unsaved changes"));

    let model = super::editor::Text::Field(super::fields::Field::Model);
    focus_input(cx, "templates-model", model);
    retype(cx, "gpt-6-luna");
    assert!(input_focused(cx, model));
    keys(cx, "enter");
    settle(cx);
    let (id, body) = one(&mut helm, Method::Put, "/api/templates/codex-deeper");
    list[0].fields.model = Some(Some("gpt-6-luna".into()));
    assert_eq!(body, json!(list[0].fields));
    assert!(input_focused(cx, model));
    push(&mut helm, &list, Availability::Available, cx);
    helm.reply(id, 200, None);
    settle(cx);
    assert!(input_focused(cx, model));
    assert!(!painted(cx).contains("Unsaved changes"));
}

/// A misplaced click must leave the insertion point alone (R-K8WN2). Type in the middle so a field
/// refocused at the end would fail too. On macOS an Add field click also leaves the caret in Name.
#[gpui::test]
fn clicks_beside_a_template_field_keep_its_caret(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "templates-new", cx);
    assert!(name_focused(cx));
    keys(cx, "a d left");
    click(cx, "templates-fields-hint");
    assert!(name_focused(cx));
    keys(cx, "b");
    assert_eq!(draft(cx).name, "abd");
    cx.update(|_, cx| focus::set_click_focuses_controls(false, cx));
    click(cx, "templates-add");
    assert!(drawn(cx, "templates-add-menu"));
    assert!(name_focused(cx));
    keys(cx, "c");
    assert_eq!(draft(cx).name, "abcd");
}

/// R-ZMCGP and R-9VCZC: a save the helm refuses "is reported and the editor keeps the draft", so the user can correct
/// it, and the GUI "never retries or replays a failed save on its own". Specified: a refused save shows the helm's
/// words in the status line, the draft stays unsaved, nothing is sent again, and the fields take edits again.
#[gpui::test]
fn a_refused_save_is_reported_kept_and_never_retried(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    click(cx, "templates-suggestion-gpt-6-luna");
    click(cx, "templates-save");
    let sent = helm.commands();
    assert_eq!(sent.len(), 1, "the premise: one save was sent");
    helm.reply(
        sent[0].id,
        503,
        Some(json!("fixture template save refused")),
    );
    settle(cx);
    let text = painted(cx);
    assert!(text.contains("fixture template save refused"), "{text}");
    assert!(text.contains("Unsaved changes"), "{text}");
    assert!(
        helm.commands().is_empty(),
        "the failed save was not retried"
    );
    click(cx, "templates-name");
    settle(cx);
    cx.simulate_input("-x");
    settle(cx);
    assert_eq!(
        draft(cx).name,
        "codex-deep-x",
        "the field takes edits again"
    );
}

/// The old editor refused a save before sending it, in a fixed order, and said why in the dialog's status line; a
/// test of the order keeps a later refactor from showing a less useful reason first. Specified, on a new template: a
/// name with whitespace is refused first; then the draft's own reason (an empty session name); then a name another
/// template has; and none of them sends anything. A free name then saves.
#[gpui::test]
fn save_refusals_come_in_the_old_order_and_send_nothing(cx: &mut TestAppContext) {
    let taken = "סקירה";
    let mut templates = templates();
    templates[0].name = taken.into();
    let (mut helm, cx) = open_header(cx, &templates, None);
    open_editor(&mut helm, "templates-new", cx);
    assert!(
        cx.debug_bounds("template-open-סקירה").is_some(),
        "the conflicting template is already listed"
    );
    cx.simulate_input("my codex");
    settle(cx);
    click(cx, "templates-add");
    click(cx, "templates-add-name");
    click(cx, "templates-save");
    assert!(
        painted(cx).contains("A new template name cannot contain whitespace"),
        "{}",
        painted(cx)
    );

    click(cx, "templates-name");
    retype(cx, taken);
    click(cx, "templates-save");
    assert!(
        painted(cx).contains("Enter a session name, or remove this field"),
        "{}",
        painted(cx)
    );

    click(cx, "templates-remove-name");
    click(cx, "templates-save");
    let text = painted(cx);
    assert!(
        text.contains("A template named \"סקירה\" already exists"),
        "{text}"
    );
    // A long explanation and an RTL name share the line. The name must stay within its own direction boundary.
    assert!(
        frame(cx)
            .into_iter()
            .flat_map(|node| node.texts)
            .any(
                |line| crate::host_text::tests::paints_isolated(&line.text, taken)
                    && line.text.contains("already exists")
            )
    );
    assert!(saves(&mut helm).is_empty(), "no refused save was sent");

    click(cx, "templates-name");
    retype(cx, "fresh");
    click(cx, "templates-save");
    assert_eq!(
        saves(&mut helm),
        vec![("/api/templates/fresh".to_owned(), json!({"kind": "agent"}))]
    );
}

/// A new name cannot be proven free while the helm reports its templates unavailable: the list the editor checks
/// against is the store's, and an unavailable one is not "no templates". Specified: the save is refused with the
/// reason, and nothing is sent.
#[gpui::test]
fn a_new_name_is_refused_while_the_templates_are_unavailable(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "templates-new", cx);
    cx.simulate_input("fresh");
    settle(cx);
    push(
        &mut helm,
        &templates(),
        Availability::Unavailable {
            error: "database is locked".into(),
        },
        cx,
    );
    click(cx, "templates-save");
    let text = painted(cx);
    assert!(
        text.contains("Couldn't load the template list to check if this name is already taken"),
        "{text}"
    );
    assert!(saves(&mut helm).is_empty());
}

// ---- Fields ----------------------------------------------------------------------------------------------------------

/// Removing an edited row loses its text immediately. The heading must take a fresh Enter
/// harmlessly on both paths back from an approval card. Deliberate removal still works.
#[gpui::test]
fn a_card_keeps_a_typed_template_field(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    let card = crate::layers_tests::install_card(
        cx,
        std::rc::Rc::new(|_| Some(gpui::point(gpui::px(4.), gpui::px(4.)))),
    );
    let model = super::editor::Text::Field(super::fields::Field::Model);
    focus_input(cx, "templates-model", model);
    retype(cx, "my-model");
    assert_eq!(input_text(cx, model), "my-model");
    for disappear in [false, true] {
        let target = if disappear {
            "templates-remove-model"
        } else {
            "templates-suggestion-gpt-6-luna"
        };
        crate::launcher::replace_with_tests::tab_to_chip(cx, target);
        card.take_focus(cx);
        if disappear {
            card.disappear(cx);
        } else {
            keys(cx, "escape");
        }
        assert_eq!(
            test_support::focused_id(cx).as_deref(),
            Some("templates-editor-title")
        );
        keys(cx, "enter");
        assert_eq!(input_text(cx, model), "my-model");
        assert!(helm.commands().is_empty());
        assert_eq!(card.answers.get(), 0);
    }
    click(cx, "templates-remove-model");
    assert!(draft(cx).fields.model.is_none());
}

/// R-TPMHP: "explicit add and remove actions". "+ Add field" lists only the fields the template's switch and agent type
/// offer and it does not set yet; choosing one adds its row in the editor's order; its ✕ removes it again. Escape with
/// the menu open closes only the menu, focus going back to "+ Add field", as the old dialog's Escape did.
#[gpui::test]
fn add_field_offers_unset_fields_and_escape_closes_only_its_menu(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    click(cx, "templates-add");
    assert!(drawn(cx, "templates-add-host"), "host is offered");
    assert!(
        drawn(cx, "templates-add-permissions"),
        "approvals are offered"
    );
    assert!(
        !drawn(cx, "templates-add-model"),
        "a set field is not offered"
    );
    assert!(
        !drawn(cx, "templates-add-command"),
        "a command field does not fit the Agent switch"
    );
    keys(cx, "escape");
    assert!(any_open(cx), "the dialog stays");
    assert!(!drawn(cx, "templates-add-menu"), "the menu closed");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("templates-add")
    );

    click(cx, "templates-add");
    click(cx, "templates-add-host");
    assert!(!drawn(cx, "templates-add-menu"), "choosing closes the menu");
    assert_eq!(
        field_rows(cx),
        vec![
            "templates-field-agent",
            "templates-field-model",
            "templates-field-effort",
            "templates-field-host"
        ]
    );
    click(cx, "templates-remove-model");
    assert_eq!(draft(cx).fields.model, None, "removed, not reset");
    assert_eq!(
        field_rows(cx),
        vec![
            "templates-field-agent",
            "templates-field-effort",
            "templates-field-host"
        ]
    );
}

/// Don't switch can run out of rows before the user even sees the agent fields. The menu explains
/// the switch both alongside remaining choices and after the last one has been added.
#[gpui::test]
fn add_field_explains_the_switch_even_with_choices_left(cx: &mut TestAppContext) {
    let fields = TemplateFields {
        host: Some("identity1".into()),
        destination: Some(TemplateDestination::Folder("~".into())),
        ..TemplateFields::default()
    };
    let (mut helm, cx) = open_header(cx, &[template("location", fields)], None);
    open_editor(&mut helm, "template-open-location", cx);
    assert_eq!(draft(cx).fields.kind, None);
    for name_left in [true, false] {
        click(cx, "templates-add");
        assert!(drawn(cx, "templates-add-menu"));
        assert_eq!(drawn(cx, "templates-add-name"), name_left);
        assert!(!drawn(cx, "templates-add-agent"));
        assert_eq!(
            label(cx, "templates-add-switch-hint").as_deref(),
            Some("To add agent or command fields, choose Agent or Command above.")
        );
        assert!(!drawn(cx, "templates-add-empty"));
        if name_left {
            click(cx, "templates-add-name");
            assert!(draft(cx).fields.name.is_some());
        }
    }
}

/// An Agent template can exhaust all its fields too. A shell has a short enough list to show
/// everything at once, and the empty menu mustn't suggest switching to Agent again.
#[gpui::test]
fn add_field_explains_when_every_offered_field_is_set(cx: &mut TestAppContext) {
    let fields = TemplateFields {
        kind: Some(LauncherKind::Agent),
        agent: Some(LaunchHarness::Bash),
        wrapper_prefix: Some(None),
        host: Some("identity1".into()),
        destination: Some(TemplateDestination::Folder("~".into())),
        name: Some("work".into()),
        ..TemplateFields::default()
    };
    let (mut helm, cx) = open_header(cx, &[template("shell", fields)], None);
    open_editor(&mut helm, "template-open-shell", cx);
    let fields = draft(cx).fields;
    assert!(
        super::fields::Field::ALL
            .into_iter()
            .all(|field| !field.offered(&fields) || field.is_set(&fields))
    );
    crate::launcher::replace_with_tests::tab_to_chip(cx, "templates-add");
    keys(cx, "enter");
    assert!(drawn(cx, "templates-add-menu"));
    assert!(!drawn(cx, "templates-add-switch-hint"));
    assert_eq!(
        label(cx, "templates-add-empty").as_deref(),
        Some("All available fields are already added.")
    );
}

/// Choose a field without a pointer. Leave focus wherever the editor put it so the test can send the next key.
fn add_by_keyboard(cx: &mut VisualTestContext, field: &str) {
    use crate::launcher::replace_with_tests::tab_to_chip;

    tab_to_chip(cx, "templates-add");
    keys(cx, "enter");
    assert!(drawn(cx, "templates-add-menu"));
    tab_to_chip(cx, &format!("templates-add-{field}"));
    keys(cx, "enter");
    assert!(!drawn(cx, "templates-add-menu"));
}

/// The menu is below every field. Adding Model to a long template must bring its input back on screen and take
/// typing immediately, even when the entire row after the insertion point was already above the viewport.
#[test]
fn adding_model_above_the_viewport_reveals_it_for_typing() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let saved = template(
            "long",
            TemplateFields {
                kind: Some(LauncherKind::Agent),
                effort: Some(None),
                permissions: Some(None),
                wrapper_prefix: Some(None),
                prompt: Some("first line\nsecond line\nthird line\nfourth line".into()),
                host: Some("host".into()),
                destination: Some(TemplateDestination::Folder("~".into())),
                name: Some("review".into()),
                ..TemplateFields::default()
            },
        );
        let (mut helm, cx) = open_header(cx, &[saved], None);
        open_editor(&mut helm, "template-open-long", cx);
        cx.simulate_resize(gpui::size(gpui::px(1100.), gpui::px(560.)));
        settle(cx);
        crate::launcher::replace_with_tests::tab_to_chip(cx, "templates-add");
        let body = test_support::bounds(cx, "templates-body");
        let effort = test_support::bounds(cx, "templates-field-effort");
        assert!(effort.bottom() < body.top(), "{effort:?} in {body:?}");
        add_by_keyboard(cx, "model");
        assert!(test_support::focus_in(cx, "templates-model"));
        let body = test_support::bounds(cx, "templates-body");
        let model = test_support::bounds(cx, "templates-model");
        assert!(
            model.top() >= body.top() && model.bottom() <= body.bottom(),
            "{model:?} in {body:?}"
        );
        cx.simulate_input("my-model");
        settle(cx);
        assert_eq!(draft(cx).fields.model, Some(Some("my-model".into())));
    });
}

/// With no agent chosen, Approvals needs a list. Focus must land on the closed select without changing the
/// reset. The first arrow opens it. Agent type takes Space the same way, keeping its starting agent.
#[gpui::test]
fn added_selects_take_the_next_key_without_changing_the_choice(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "templates-new", cx);
    add_by_keyboard(cx, "permissions");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("templates-permissions")
    );
    assert_eq!(draft(cx).fields.permissions, Some(None));
    keys(cx, "down");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("templates-permissions-option-0")
    );
    assert_eq!(draft(cx).fields.permissions, Some(None));
    keys(cx, "escape");

    add_by_keyboard(cx, "agent");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("templates-agent")
    );
    let first = LaunchHarness::BUILT_INS[0];
    assert_eq!(draft(cx).fields.agent, Some(first));
    keys(cx, "space");
    let option = format!(
        "templates-agent-option-{}",
        crate::launcher::draft::harness_label(first)
    );
    assert_eq!(test_support::focused_id(cx), Some(option));
    assert_eq!(draft(cx).fields.agent, Some(first));
}

/// With a short catalog, Effort and Runs on are groups of buttons. Tab must reach the next option from the
/// first, still without changing the draft. Only Space applies it.
#[gpui::test]
fn added_segments_start_on_the_first_button_and_wait_for_space(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-kindless", cx);
    add_by_keyboard(cx, "effort");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("templates-effort-Default")
    );
    keys(cx, "tab");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("templates-effort-Low")
    );
    assert_eq!(draft(cx).fields.effort, Some(None));
    keys(cx, "space");
    assert_eq!(
        draft(cx).fields.effort,
        Some(Some(LaunchEffort::Low.into()))
    );

    add_by_keyboard(cx, "host");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("templates-runs-on-Existing host")
    );
    keys(cx, "tab");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("templates-runs-on-New sandbox")
    );
    assert_eq!(draft(cx).fields.host.as_deref(), Some(""));
    assert_eq!(target(cx), None);
    keys(cx, "space");
    assert!(target(cx).is_some());
}

/// A custom agent's Effort is a text box, even though a built-in agent in the same editor would have a choice.
/// The first word typed after adding it must reach the draft.
#[gpui::test]
fn adding_custom_effort_focuses_its_text_input(cx: &mut TestAppContext) {
    let saved = template(
        "custom",
        TemplateFields {
            kind: Some(LauncherKind::Agent),
            agent: Some(LaunchHarness::Custom),
            custom_agent: Some(Some("acme".into())),
            ..TemplateFields::default()
        },
    );
    let (mut helm, cx) = open_header(cx, &[saved], None);
    open_editor(&mut helm, "template-open-custom", cx);
    add_by_keyboard(cx, "effort");
    assert!(test_support::focus_in(cx, "templates-effort"));
    cx.simulate_input("deep");
    settle(cx);
    assert_eq!(
        draft(cx).fields.effort,
        Some(Some("deep".to_owned().into()))
    );
}

/// R-BKGDB: "Incompatible template fields stay visible and prevent saving until corrected or removed", and the switch
/// "never clears fields" (the old control). Specified: switching an agent template to Command keeps its model and
/// effort, each saying under it why it does not fit, and Save is refused with the first such field's reason.
#[gpui::test]
fn a_field_that_no_longer_fits_stays_and_refuses_saving(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    click(cx, "templates-switch-Command");
    assert_eq!(draft(cx).fields.model, Some(Some("gpt-6.1-sol".into())));
    assert!(drawn(cx, "templates-model-refusal"));
    assert!(drawn(cx, "templates-effort-refusal"));
    assert!(painted(cx).contains("Doesn't apply to this launch mode or agent. Remove it to save."));
    click(cx, "templates-save");
    assert!(
        painted(cx)
            .contains("Model: doesn't apply to this launch mode or agent. Remove it to save.")
    );
    assert!(saves(&mut helm).is_empty());
}

/// A partial template can set the model without picking an agent. Explain why there are no
/// suggestions even with a good catalog.
#[gpui::test]
fn model_suggestions_explain_the_missing_agent(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    assert!(drawn(cx, "templates-suggestion-gpt-6-luna"));
    click(cx, "templates-remove-agent");
    assert_eq!(draft(cx).fields.agent, None);
    assert!(!drawn(cx, "templates-suggestion-gpt-6-luna"));
    assert_eq!(
        label(cx, "templates-model-no-agent").as_deref(),
        Some("Choose an agent type to see model suggestions.")
    );
}

/// A custom agent reference alone already puts Agent type in the editor. Asking the user to
/// add it again would send them looking for an entry that Add field doesn't offer.
#[gpui::test]
fn model_guidance_also_fits_an_existing_agent_field(cx: &mut TestAppContext) {
    let fields = TemplateFields {
        kind: Some(LauncherKind::Agent),
        custom_agent: Some(Some("acme".into())),
        model: Some(None),
        ..TemplateFields::default()
    };
    let (mut helm, cx) = open_header(cx, &[template("partial", fields)], None);
    open_editor(&mut helm, "template-open-partial", cx);
    assert!(drawn(cx, "templates-agent"));
    assert_eq!(draft(cx).fields.agent, None);
    assert_eq!(
        label(cx, "templates-model-no-agent").as_deref(),
        Some("Choose an agent type to see model suggestions.")
    );
}

/// The catalog is shared. Model gets the only Retry when both fields need it, and removing Model
/// must leave the same actionable error under Effort. A second failure replaces the reason.
/// Keep focus on Retry while waiting for the successful reply.
#[gpui::test]
fn model_and_effort_share_one_catalog_error_and_retry(cx: &mut TestAppContext) {
    const ERROR: &str = "templates-model-catalog-error";
    const RETRY: &str = "templates-model-catalog-retry";
    let (mut helm, cx) = open_header(cx, &templates(), None);
    click(cx, "templates-button");
    click(cx, "template-open-codex-deep");
    let (read, _) = one(&mut helm, Method::Get, "/api/launch-catalog");
    helm.reply(read, 500, Some(json!("read \u{202e}failed")));
    settle(cx);
    for (owner, message) in [
        (
            "templates-field-model",
            "Couldn't load model suggestions: read <U+202E>failed",
        ),
        (
            "templates-field-effort",
            "Couldn't load effort options: read <U+202E>failed",
        ),
    ] {
        if owner == "templates-field-effort" {
            click(cx, "templates-remove-model");
            assert!(draft(cx).fields.model.is_none());
        }
        assert_eq!(label(cx, ERROR).as_deref(), Some(message));
        assert!(
            frame(cx)
                .iter()
                .any(|node| node.element_id.as_deref() == Some(ERROR)
                    && node.role == Some(gpui::Role::Status))
        );
        assert!(painted(cx).contains(message));
        let nodes = frame(cx);
        for id in [ERROR, RETRY] {
            let mut matches = nodes
                .iter()
                .filter(|node| node.element_id.as_deref() == Some(id));
            let mut node = matches.next().unwrap();
            assert!(matches.next().is_none(), "duplicate {id}");
            while node.element_id.as_deref() != Some(owner) {
                node = &nodes[node
                    .parent
                    .unwrap_or_else(|| panic!("{id} outside {owner}"))];
            }
        }
    }
    click(cx, RETRY);
    let (retry, _) = one(&mut helm, Method::Get, "/api/launch-catalog");
    helm.reply(retry, 500, Some(json!("second failure")));
    settle(cx);
    assert_eq!(
        label(cx, ERROR).as_deref(),
        Some("Couldn't load effort options: second failure")
    );
    add_by_keyboard(cx, "model");
    crate::launcher::replace_with_tests::tab_to_chip(cx, RETRY);
    click(cx, RETRY);
    let (retry, _) = one(&mut helm, Method::Get, "/api/launch-catalog");
    assert!(drawn(cx, ERROR));
    assert!(
        frame(cx)
            .iter()
            .any(|node| node.element_id.as_deref() == Some(RETRY)
                && node.disabled
                && node.flags.focused)
    );
    keys(cx, "enter");
    assert!(helm.commands().is_empty());
    helm.reply(retry, 200, Some(catalog()));
    settle(cx);
    assert!(!drawn(cx, ERROR));
    assert!(!drawn(cx, RETRY));
    assert!(drawn(cx, "templates-suggestion-gpt-6-luna"));
}

/// An unread catalog can't rule out a model. The same template that saves after a failed read must
/// show its actual owner and refuse Save once a new dialog reads the catalog successfully.
#[gpui::test]
fn a_missing_catalog_defers_the_model_ownership_check(cx: &mut TestAppContext) {
    let mut stored = [template(
        "foreign",
        TemplateFields {
            kind: Some(LauncherKind::Agent),
            agent: Some(LaunchHarness::Claude),
            model: Some(Some("gpt-6-luna".into())),
            ..TemplateFields::default()
        },
    )];
    let (mut helm, cx) = open_header(cx, &stored, None);
    click(cx, "templates-button");
    click(cx, "template-open-foreign");
    let (read, _) = one(&mut helm, Method::Get, "/api/launch-catalog");
    helm.reply(read, 500, Some(json!("catalog unavailable")));
    settle(cx);
    assert!(!drawn(cx, "templates-model-refusal"));
    click(cx, "templates-add");
    click(cx, "templates-add-effort");
    click(cx, "templates-save");
    let (id, body) = one(&mut helm, Method::Put, "/api/templates/foreign");
    assert_eq!(body["model"], "gpt-6-luna");
    stored[0].fields = serde_json::from_value(body).unwrap();
    push(&mut helm, &stored, Availability::Available, cx);
    helm.reply(id, 200, None);
    settle(cx);
    keys(cx, "escape");
    settle(cx);
    assert!(!any_open(cx));
    open_editor(&mut helm, "template-open-foreign", cx);
    assert!(drawn(cx, "templates-model-refusal"));
    click(cx, "templates-remove-effort");
    click(cx, "templates-save");
    assert!(painted(cx).contains("Model: this agent doesn't offer this model. Switch to Codex"));
    assert!(helm.commands().is_empty());
}

/// Why: a template that sets a model for Grok Build, which offers no model choice, used to save and was then refused at
/// every launch. Specified: such a stored template says under its model why it does not fit, without the model entry
/// hint (R-72V1B), and Save is refused with the same reason; with the agent type removed, which leaves
/// the model for another template's agent (R-5EZHH), the hint is back and the reason gone.
#[gpui::test]
fn a_model_for_an_agent_without_a_model_choice_refuses_saving(cx: &mut TestAppContext) {
    let grok = template(
        "grok",
        TemplateFields {
            kind: Some(LauncherKind::Agent),
            agent: Some(LaunchHarness::GrokBuild),
            model: Some(Some("grok-code".into())),
            ..TemplateFields::default()
        },
    );
    let (mut helm, cx) = open_header(cx, &[grok], None);
    open_editor(&mut helm, "template-open-grok", cx);
    assert!(drawn(cx, "templates-model-refusal"));
    assert_eq!(test_support::label(cx, "templates-model-hint"), None);
    retype(cx, "renamed");
    click(cx, "templates-save");
    assert!(
        painted(cx)
            .contains("Model: doesn't apply to this launch mode or agent. Remove it to save.")
    );
    assert!(saves(&mut helm).is_empty());

    click(cx, "templates-remove-agent");
    assert!(!drawn(cx, "templates-model-refusal"));
    assert!(test_support::label(cx, "templates-model-hint").is_some());
}

/// Why: the refusal of a repository that does not parse quotes the text, which may have been pasted or stored with
/// characters nobody can see, and a sentence quoting them unseen would call a name bad that looks right. No repository
/// has such characters (R-V4HG8), so these templates can't be saved, unlike others that hold some (R-FFS9P). Specified:
/// with a Hangul filler (U+3164) in the repository, saving another change is refused with a sentence that spells the
/// character out and never paints it raw (R-07RYQ), and nothing is sent.
#[gpui::test]
fn a_refused_repository_shows_its_hidden_characters(cx: &mut TestAppContext) {
    let hidden = template(
        "hidden",
        TemplateFields {
            kind: Some(LauncherKind::Agent),
            destination: Some(TemplateDestination::Github("acme/pro\u{3164}ject".into())),
            ..TemplateFields::default()
        },
    );
    let (mut helm, cx) = open_header(cx, &[hidden], None);
    open_editor(&mut helm, "template-open-hidden", cx);
    retype(cx, "renamed");
    click(cx, "templates-save");
    let text = painted(cx);
    assert!(
        text.contains("Destination: \"acme/pro<U+3164>ject\" is not a GitHub repository"),
        "{text}"
    );
    assert!(!text.contains('\u{3164}'), "{text}");
    assert!(saves(&mut helm).is_empty());
}

/// Keep the generic declaration visible after a switch and refuse saving it until the template fits the Agent tab.
#[gpui::test]
fn a_generic_custom_command_template_cannot_be_saved_on_the_agent_tab(cx: &mut TestAppContext) {
    let generic = template(
        "generic",
        TemplateFields {
            kind: Some(LauncherKind::Command),
            agent: Some(LaunchHarness::Custom),
            custom_agent: Some(None),
            ..TemplateFields::default()
        },
    );
    let (mut helm, cx) = open_header(cx, &[generic], None);
    open_editor(&mut helm, "template-open-generic", cx);
    assert!(!drawn(cx, "templates-agent-refusal"));
    click(cx, "templates-switch-Agent");
    assert_eq!(draft(cx).fields.agent, Some(LaunchHarness::Custom));
    assert!(drawn(cx, "templates-agent-refusal"));
    assert!(painted(cx).contains("Custom · not supported"));
    click(cx, "templates-save");
    assert!(painted(cx).contains("Agent type: Plain \"Custom\" is only for Command templates"));
    assert!(saves(&mut helm).is_empty());
}

/// Why: switching an Antigravity (Farhelm) Agent template to Command used to keep the agent visible yet save it, storing
/// a template application always refuses (R-BKGDB, R-MDN9D). Specified: after the switch the agent stays visible with
/// its refusal, Save is refused with application's reason and nothing is written; choosing an agent a command may
/// declare clears the refusal and saves.
#[gpui::test]
fn a_direct_agent_switched_to_command_refuses_saving_until_replaced(cx: &mut TestAppContext) {
    let acp = template(
        "acp",
        TemplateFields {
            kind: Some(LauncherKind::Agent),
            agent: Some(LaunchHarness::AntigravityAcp),
            ..TemplateFields::default()
        },
    );
    let (mut helm, cx) = open_header(cx, &[acp], None);
    open_editor(&mut helm, "template-open-acp", cx);
    assert!(!drawn(cx, "templates-agent-refusal"));
    click(cx, "templates-switch-Command");
    assert_eq!(draft(cx).fields.agent, Some(LaunchHarness::AntigravityAcp));
    assert!(drawn(cx, "templates-agent-refusal"));
    assert!(painted(cx).contains("Antigravity (Farhelm) · not supported"));
    click(cx, "templates-save");
    let painted_text = painted(cx);
    assert!(
        painted_text.contains(
            "Agent type: Antigravity (Farhelm) runs only as an agent launch. Choose it on the Agent tab."
        ),
        "{painted_text}"
    );
    assert!(saves(&mut helm).is_empty());

    click(cx, "templates-agent");
    click(cx, "templates-agent-option-Antigravity");
    assert_eq!(draft(cx).fields.agent, Some(LaunchHarness::Antigravity));
    assert!(!drawn(cx, "templates-agent-refusal"));
    click(cx, "templates-save");
    assert_eq!(
        saves(&mut helm),
        vec![(
            "/api/templates/acp".into(),
            json!({"kind": "command", "agent": "antigravity"})
        )]
    );
}

/// A comment changes the visible text without changing the arguments Save would
/// store. There is no leave question to catch an accidental Enter in this case.
#[gpui::test]
fn a_card_keeps_unparsed_template_text(cx: &mut TestAppContext) {
    let custom = template(
        "custom",
        TemplateFields {
            kind: Some(LauncherKind::Agent),
            permissions: Some(Some(farhelm_proto::LaunchPermission::Custom)),
            permission_flags: Some(vec!["--mode".into(), "ask".into()]),
            ..TemplateFields::default()
        },
    );
    let (mut helm, cx) = open_header(cx, &[custom], None);
    open_editor(&mut helm, "template-open-custom", cx);
    let card = crate::layers_tests::install_card(
        cx,
        std::rc::Rc::new(|_| Some(gpui::point(gpui::px(4.), gpui::px(4.)))),
    );
    let before = draft(cx);
    click(cx, "templates-flags");
    let spelling = "--mode ask # keep this note";
    retype(cx, spelling);
    assert_eq!(flags_text(cx), spelling);
    assert_eq!(draft(cx), before);
    // Without an agent the choices fill a list. Only the current option
    // leaves the text alone, and Enter on it just closes the list.
    click(cx, "templates-permissions");
    keys(cx, "down");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("templates-permissions-option-4")
    );
    card.take_focus(cx);
    keys(cx, "escape");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("templates-permissions-option-3")
    );
    keys(cx, "enter");
    assert_eq!(flags_text(cx), spelling);
    for target in [
        "templates-remove-permissions",
        "templates-new",
        "templates-duplicate",
        "templates-close",
    ] {
        // Unlike Escape, Close forgets the menu and leaves in the same press.
        if target == "templates-close" {
            click(cx, "templates-add");
            assert!(drawn(cx, "templates-add-menu"));
        }
        crate::launcher::replace_with_tests::tab_to_chip(cx, target);
        card.take_focus(cx);
        if target == "templates-close" {
            card.disappear(cx);
        } else {
            keys(cx, "escape");
        }
        assert_eq!(
            test_support::focused_id(cx).as_deref(),
            Some("templates-editor-title")
        );
        keys(cx, "enter");
        assert_eq!(flags_text(cx), spelling);
        assert!(helm.commands().is_empty());
        assert_eq!(card.answers.get(), 0);
    }
    click(cx, "templates-close");
    assert!(!test_support::any_open(cx));
}

/// Why: unlike the launcher, the Templates editor keeps Custom and its words across an agent-type change so an
/// accidental dropdown pick cannot wipe a template before Save (R-P2C21); a reader comparing it with the launcher's
/// clearing must not "fix" one to match the other. Specified: switching a Claude Code template with Custom words
/// straight to Codex, which also offers Custom, keeps the mode and the words, with the words box still showing them and
/// no refusal; switching on to Pi, which offers no Custom, keeps them visible with a refusal and Save sends nothing; back
/// on Codex, Save stores the same mode and words with the new agent.
#[gpui::test]
fn an_agent_switch_keeps_custom_words_for_review(cx: &mut TestAppContext) {
    let words = || Some(vec!["--allowedTools".to_owned(), "Read".to_owned()]);
    let custom = template(
        "custom",
        TemplateFields {
            kind: Some(LauncherKind::Agent),
            agent: Some(LaunchHarness::Claude),
            permissions: Some(Some(farhelm_proto::LaunchPermission::Custom)),
            permission_flags: words(),
            ..TemplateFields::default()
        },
    );
    let (mut helm, cx) = open_header(cx, &[custom], None);
    open_editor(&mut helm, "template-open-custom", cx);
    assert!(!drawn(cx, "templates-permissions-refusal"));
    assert!(
        drawn(cx, "templates-flags"),
        "the premise: the words box shows"
    );

    // Custom to Custom: the case the launcher clears.
    click(cx, "templates-agent");
    click(cx, "templates-agent-option-Codex");
    let fields = draft(cx).fields;
    assert_eq!(fields.agent, Some(LaunchHarness::Codex));
    assert_eq!(
        fields.permissions,
        Some(Some(farhelm_proto::LaunchPermission::Custom))
    );
    assert_eq!(fields.permission_flags, words());
    assert!(drawn(cx, "templates-flags"));
    assert!(painted(cx).contains("--allowedTools Read"));
    assert!(!drawn(cx, "templates-permissions-refusal"));

    click(cx, "templates-agent");
    click(cx, "templates-agent-option-Pi");
    let fields = draft(cx).fields;
    assert_eq!(fields.agent, Some(LaunchHarness::Pi));
    assert_eq!(
        fields.permissions,
        Some(Some(farhelm_proto::LaunchPermission::Custom))
    );
    assert_eq!(fields.permission_flags, words());
    assert!(painted(cx).contains("--allowedTools Read"));
    assert!(drawn(cx, "templates-permissions-refusal"));
    click(cx, "templates-save");
    assert!(saves(&mut helm).is_empty());

    click(cx, "templates-agent");
    click(cx, "templates-agent-option-Codex");
    assert_eq!(draft(cx).fields.permission_flags, words());
    assert!(!drawn(cx, "templates-permissions-refusal"));
    click(cx, "templates-save");
    assert_eq!(
        saves(&mut helm),
        vec![(
            "/api/templates/custom".into(),
            json!({
                "kind": "agent",
                "agent": "codex",
                "permissions": "custom",
                "permission_flags": ["--allowedTools", "Read"]
            })
        )]
    );
}

/// A retired value must be visible even though the picker no longer offers it. An unrelated edit
/// cannot save the old choice. Replacing the choice lets that same edit through.
#[gpui::test]
fn a_saved_cursor_template_stays_visible_until_repaired(cx: &mut TestAppContext) {
    let saved = template(
        "old",
        TemplateFields {
            kind: Some(LauncherKind::Agent),
            agent: Some(LaunchHarness::Cursor),
            model: Some(Some("auto".into())),
            ..TemplateFields::default()
        },
    );
    let (mut helm, cx) = open_header(cx, &[saved], Some("old"));
    open_editor(&mut helm, "template-open-old", cx);
    assert_eq!(draft(cx).fields.agent, Some(LaunchHarness::Cursor));
    assert!(drawn(cx, "templates-agent-refusal"));
    assert!(painted(cx).contains("Cursor · not supported"));
    assert!(painted(cx).contains("Marked for quick launch, but it needs fixing"));
    click(cx, "templates-remove-model");
    assert_eq!(draft(cx).fields.model, None);
    click(cx, "templates-save");
    assert!(painted(cx).contains("Change or remove the agent type"));
    assert!(saves(&mut helm).is_empty());

    click(cx, "templates-agent");
    click(cx, "templates-agent-option-Codex");
    assert_eq!(draft(cx).fields.agent, Some(LaunchHarness::Codex));
    assert!(!drawn(cx, "templates-agent-refusal"));
    click(cx, "templates-save");
    assert_eq!(
        saves(&mut helm),
        vec![(
            "/api/templates/old".into(),
            json!({"kind": "agent", "agent": "codex"})
        )]
    );
}

/// A command's declaration is a choice in its own right. Keep the saved choice visible and refuse
/// unrelated edits until the user repairs it, even if the same program could run unified Grok.
#[gpui::test]
fn an_old_grok_declaration_needs_explicit_repair(cx: &mut TestAppContext) {
    let command = "grok  --no-leader {farhelm_args}";
    let saved = template(
        "old",
        TemplateFields {
            kind: Some(LauncherKind::Command),
            agent: Some(LaunchHarness::Grok),
            command: Some(command.into()),
            yolo: Some(false),
            ..TemplateFields::default()
        },
    );
    let (mut helm, cx) = open_header(cx, &[saved], Some("old"));
    open_editor(&mut helm, "template-open-old", cx);
    assert_eq!(draft(cx).fields.agent, Some(LaunchHarness::Grok));
    assert!(painted(cx).contains("Grok (old) · not supported"));
    assert!(drawn(cx, "templates-agent-refusal"));
    assert!(painted(cx).contains("Marked for quick launch, but it needs fixing"));
    click(cx, "templates-remove-yolo");
    assert_eq!(draft(cx).fields.yolo, None);
    click(cx, "templates-save");
    let shown = painted(cx);
    assert!(
        shown.contains("Choose Grok Build 2.x instead.") && !shown.contains("--agent"),
        "the app has no command line to type the option into: {shown}"
    );
    assert!(saves(&mut helm).is_empty());

    click(cx, "templates-agent");
    click(cx, "templates-agent-option-Grok Build 2.x");
    assert_eq!(draft(cx).fields.agent, Some(LaunchHarness::GrokBuild));
    assert!(!drawn(cx, "templates-agent-refusal"));
    click(cx, "templates-save");
    assert_eq!(
        saves(&mut helm),
        vec![(
            "/api/templates/old".into(),
            json!({"kind": "command", "agent": "grok-build", "command": command})
        )]
    );
}

/// Only the retired agent needs repair here. Telling the user to remove the other fields would lose
/// the wrapper, prompt and reset, which can all stay when the user chooses a compatible replacement.
#[gpui::test]
fn a_retired_agent_refusal_keeps_the_other_template_fields(cx: &mut TestAppContext) {
    let saved = template(
        "old",
        TemplateFields {
            kind: Some(LauncherKind::Agent),
            agent: Some(LaunchHarness::Cursor),
            permissions: Some(None),
            wrapper_prefix: Some(Some(vec!["nice".into()])),
            prompt: Some("Review this change".into()),
            ..TemplateFields::default()
        },
    );
    let (mut helm, cx) = open_header(cx, &[saved], None);
    open_editor(&mut helm, "template-open-old", cx);
    assert_eq!(
        field_rows(cx),
        [
            "templates-field-agent",
            "templates-field-permissions",
            "templates-field-wrapper",
            "templates-field-prompt"
        ]
    );
    assert!(drawn(cx, "templates-agent-refusal"));
    for field in ["permissions", "wrapper", "prompt"] {
        assert!(!drawn(cx, &format!("templates-{field}-refusal")), "{field}");
    }
    assert!(frame(cx).iter().any(|node| {
        node.element_id.as_deref() == Some("templates-incompatible-permission-mode")
            && node.label.as_deref() == Some("YOLO (reset to default)")
    }));

    click(cx, "templates-agent");
    click(cx, "templates-agent-option-Codex");
    assert_eq!(draft(cx).fields.agent, Some(LaunchHarness::Codex));
    click(cx, "templates-save");
    assert_eq!(
        saves(&mut helm),
        vec![(
            "/api/templates/old".into(),
            json!({
                "kind": "agent", "agent": "codex", "permissions": null,
                "wrapper_prefix": ["nice"], "prompt": "Review this change"
            })
        )]
    );
}

/// A saved Custom choice and its words stay visible through retirement. A replacement that doesn't
/// accept Custom must still trigger the ordinary approvals refusal before the user can save.
#[gpui::test]
fn saved_cursor_approvals_are_checked_against_the_replacement(cx: &mut TestAppContext) {
    let saved = template(
        "old",
        TemplateFields {
            kind: Some(LauncherKind::Agent),
            agent: Some(LaunchHarness::Cursor),
            permissions: Some(Some(farhelm_proto::LaunchPermission::Custom)),
            permission_flags: Some(vec!["--mode".into(), "ask me".into()]),
            ..TemplateFields::default()
        },
    );
    let (mut helm, cx) = open_header(cx, &[saved], None);
    open_editor(&mut helm, "template-open-old", cx);
    assert!(drawn(cx, "templates-agent-refusal"));
    assert!(!drawn(cx, "templates-permissions-refusal"));
    let nodes = frame(cx);
    for (id, value) in [
        ("templates-incompatible-permission-mode", "Custom"),
        ("templates-incompatible-permission-flags", "--mode 'ask me'"),
    ] {
        assert!(
            nodes.iter().any(|node| {
                node.element_id.as_deref() == Some(id) && node.label.as_deref() == Some(value)
            }),
            "{id} should show {value}"
        );
    }
    click(cx, "templates-agent");
    click(cx, "templates-agent-option-Goose");
    assert_eq!(draft(cx).fields.agent, Some(LaunchHarness::Goose));
    assert!(!drawn(cx, "templates-agent-refusal"));
    assert!(drawn(cx, "templates-permissions-refusal"));
    click(cx, "templates-save");
    assert!(saves(&mut helm).is_empty());
}

/// Either command can prevent tracking. Both must expose the Claude caveat under separate IDs even when drawn
/// together, and editing the agent must remove it from both without losing their placeholder help.
#[gpui::test]
fn both_command_fields_explain_the_settings_clash(cx: &mut TestAppContext) {
    let command = template(
        "command",
        TemplateFields {
            kind: Some(LauncherKind::Command),
            agent: Some(LaunchHarness::Claude),
            command: Some("run {farhelm_args}".into()),
            resume_command: Some(Some("run {conversation} {farhelm_args}".into())),
            ..TemplateFields::default()
        },
    );
    let (mut helm, cx) = open_header(cx, &[command], None);
    // Keep the resume field and its help in view with both commands present.
    cx.simulate_resize(gpui::size(gpui::px(1600.), gpui::px(1600.)));
    settle(cx);
    open_editor(&mut helm, "template-open-command", cx);
    assert_eq!(draft(cx).fields.agent, Some(LaunchHarness::Claude));
    let hint = crate::harness::command_hint(LaunchHarness::Claude).unwrap();
    for key in ["command", "resume"] {
        assert!(
            label(cx, &format!("templates-{key}-hint"))
                .unwrap()
                .contains("{farhelm_args}")
        );
        assert_eq!(
            label(cx, &format!("templates-{key}-agent-hint")).as_deref(),
            Some(hint)
        );
    }
    assert!(painted(cx).contains("--settings"));

    click(cx, "templates-agent");
    click(cx, "templates-agent-option-Codex");
    assert_eq!(draft(cx).fields.agent, Some(LaunchHarness::Codex));
    for key in ["command", "resume"] {
        assert!(
            label(cx, &format!("templates-{key}-hint"))
                .unwrap()
                .contains("{farhelm_args}")
        );
        assert!(!drawn(cx, &format!("templates-{key}-agent-hint")));
    }
    assert!(!painted(cx).contains("--settings"));
}

/// A Command template's agent type lists exactly the built-in types a command may declare, so neither the shells nor
/// a directly integrated agent such as Antigravity (Farhelm) (R-GFBK1). Why this matters: applying a command
/// template that declares one is refused, so the editor must not offer to write it.
#[gpui::test]
fn a_command_templates_agent_type_offers_only_declarable_types(cx: &mut TestAppContext) {
    let command = template(
        "command",
        TemplateFields {
            kind: Some(LauncherKind::Command),
            agent: Some(LaunchHarness::Codex),
            command: Some("codex {farhelm_args}".into()),
            ..TemplateFields::default()
        },
    );
    let (mut helm, cx) = open_header(cx, &[command], None);
    open_editor(&mut helm, "template-open-command", cx);
    click(cx, "templates-agent");
    assert!(
        drawn(cx, "templates-agent-option-Codex"),
        "the premise: the list is open"
    );
    assert!(!drawn(cx, "templates-agent-option-Cursor"));
    assert!(!drawn(cx, "templates-agent-option-Grok (old)"));
    for &harness in LaunchHarness::BUILT_INS {
        let option = format!(
            "templates-agent-option-{}",
            crate::launcher::draft::harness_label(harness)
        );
        assert_eq!(
            drawn(cx, &option),
            harness.declarable_by_command(),
            "{harness:?}"
        );
    }
}

/// An old No must stay visible until repaired. Adding Approvals to the repaired template gives the only valid
/// answer. With no choice to edit, the keyboard returns to Add so Enter can't remove the field again.
#[gpui::test]
fn a_custom_command_template_can_repair_its_old_yolo_answer(cx: &mut TestAppContext) {
    let custom = template(
        "custom-command",
        TemplateFields {
            kind: Some(LauncherKind::Command),
            agent: Some(LaunchHarness::Custom),
            command: Some("my-agent {farhelm_args}".into()),
            yolo: Some(false),
            ..TemplateFields::default()
        },
    );
    let (mut helm, cx) = open_header(cx, &[custom], None);
    open_editor(&mut helm, "template-open-custom-command", cx);
    assert!(painted(cx).contains(
        "Custom agents always run in YOLO mode, so \"Keeps safety checks\" isn't supported."
    ));
    click(cx, "templates-add");
    click(cx, "templates-add-resume");
    assert!(painted(cx).contains("Unsaved changes"));
    click(cx, "templates-save");
    assert!(saves(&mut helm).is_empty(), "the old No cannot be saved");
    click(cx, "templates-remove-yolo");
    assert_eq!(draft(cx).fields.yolo, None);
    click(cx, "templates-agent");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("templates-agent-option-Custom")
    );
    keys(cx, "up enter");
    assert_ne!(draft(cx).fields.agent, Some(LaunchHarness::Custom));
    click(cx, "templates-agent");
    keys(cx, "down enter");
    assert_eq!(draft(cx).fields.agent, Some(LaunchHarness::Custom));
    assert_eq!(
        draft(cx).fields.yolo,
        None,
        "selecting Custom leaves Approvals absent"
    );
    add_by_keyboard(cx, "yolo");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("templates-add")
    );
    assert_eq!(draft(cx).fields.yolo, Some(true));
    click(cx, "templates-save");
    let saved = saves(&mut helm);
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].1["yolo"], true);
}

/// A literal effort can stack onto a custom agent. On a built-in template it stays visible until the user resets it.
#[gpui::test]
fn a_literal_effort_can_be_saved_without_an_agent_or_cleared_on_a_built_in(
    cx: &mut TestAppContext,
) {
    let with_effort = |name, agent| {
        template(
            name,
            TemplateFields {
                kind: Some(LauncherKind::Agent),
                agent,
                effort: Some(Some("deep_focus".to_owned().into())),
                ..TemplateFields::default()
            },
        )
    };
    let (mut helm, cx) = open_header(
        cx,
        &[
            with_effort("effort-only", None),
            with_effort("codex-effort", Some(LaunchHarness::Codex)),
        ],
        None,
    );
    open_editor(&mut helm, "template-open-effort-only", cx);
    assert_eq!(draft(cx).fields.agent, None);
    assert_eq!(
        test_support::label(cx, "templates-retained-effort").as_deref(),
        Some("deep_focus")
    );
    assert!(!drawn(cx, "templates-effort-refusal"));
    click(cx, "templates-add");
    click(cx, "templates-add-model");
    click(cx, "templates-save");
    let sent = helm.commands();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].path, "/api/templates/effort-only");
    assert_eq!(
        sent[0].body.as_ref().expect("template body")["effort"],
        "deep_focus"
    );
    helm.reply(sent[0].id, 200, None);
    settle(cx);
    click(cx, "template-open-codex-effort");
    assert_eq!(
        test_support::label(cx, "templates-retained-effort").as_deref(),
        Some("deep_focus")
    );
    assert!(drawn(cx, "templates-effort-refusal"));
    assert_eq!(value_of(cx, "templates-effort"), "Choose a replacement");
    click(cx, "templates-effort");
    click(cx, "templates-effort-option-0");
    assert_eq!(draft(cx).fields.effort, Some(None));
    assert!(!drawn(cx, "templates-effort-refusal"));
    click(cx, "templates-save");
    assert_eq!(
        saves(&mut helm),
        [(
            "/api/templates/codex-effort".into(),
            json!({"kind":"agent", "agent":"codex", "effort":null})
        )]
    );
}

/// A loaded name holding invisible formatting is host text: the editor shows it escaped and read-only, and an
/// unrelated save keeps its raw value (R-FFS9P).
/// Specified: the field shows the escapes with the old hint, and an unrelated save writes under the raw name. Replacing
/// the name is `replace_name_clears_the_name_and_focuses_it`'s.
#[gpui::test]
fn an_escaped_name_saves_raw_until_replaced(cx: &mut TestAppContext) {
    let sneaky = vec![template(
        "sneaky\u{200B}x",
        TemplateFields {
            kind: Some(LauncherKind::Agent),
            ..TemplateFields::default()
        },
    )];
    let (mut helm, cx) = open_header(cx, &sneaky, None);
    open_editor(&mut helm, "template-open-sneaky\u{200B}x", cx);
    assert!(
        painted(cx)
            .contains("This name contains hidden formatting characters, shown as escape codes."),
        "{}",
        painted(cx)
    );
    click(cx, "templates-switch-Don't switch");
    click(cx, "templates-save");
    let path = ApiPath::api(&["templates", "sneaky\u{200B}x"]).expect("a path");
    assert_eq!(
        saves(&mut helm),
        vec![(path.as_str().to_owned(), json!({}))]
    );
}

/// "Replace name" is the one way to edit an escaped name: it clears the name and puts focus in the field, so typing
/// replaces it.
#[gpui::test]
fn replace_name_clears_the_name_and_focuses_it(cx: &mut TestAppContext) {
    let sneaky = vec![template("sneaky\u{200B}x", TemplateFields::default())];
    let (mut helm, cx) = open_header(cx, &sneaky, None);
    open_editor(&mut helm, "template-open-sneaky\u{200B}x", cx);
    click(cx, "templates-replace-name");
    settle(cx);
    assert_eq!(draft(cx).name, "");
    assert!(name_focused(cx));
    cx.simulate_input("plain");
    settle(cx);
    assert_eq!(draft(cx).name, "plain");
}

/// The session name's kind and the destination's kind are choices beside their text (R-2FT2A: "base name | fixed name";
/// R-RP52A: "a folder or a managed checkout"), and both reach the saved template: Fixed is stored, Base is the kind's
/// absence, and switching the destination keeps its text. Specified: a new template with a fixed session name and a
/// managed checkout saves exactly those, and the managed checkout shows its hint that each session gets its own
/// checkout, which moves to the trash when the session is deleted (the old editor's `.templates-hint`).
#[gpui::test]
fn the_name_kind_and_destination_kind_are_saved(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "templates-new", cx);
    cx.simulate_input("review-web");
    settle(cx);
    click(cx, "templates-add");
    click(cx, "templates-add-name");
    click(cx, "templates-session-name");
    settle(cx);
    cx.simulate_input("review");
    settle(cx);
    assert_eq!(
        draft(cx).fields.name.as_deref(),
        Some("review"),
        "the premise: the session name was typed"
    );
    click(cx, "templates-name-kind-Fixed name");
    click(cx, "templates-add");
    click(cx, "templates-add-destination");
    click(cx, "templates-destination");
    settle(cx);
    cx.simulate_input("acme/web");
    settle(cx);
    click(cx, "templates-destination-type-Managed checkout");
    let made = draft(cx);
    assert_eq!(
        (made.name.as_str(), made.fields.destination.clone()),
        (
            "review-web",
            Some(farhelm_proto::launcher::TemplateDestination::Github(
                "acme/web".into()
            ))
        ),
        "the premise: the destination was typed and switched"
    );
    assert!(drawn(cx, "templates-checkout-hint"), "the checkout's hint");
    assert!(
        painted(cx).contains("moves to the trash"),
        "{}",
        painted(cx)
    );
    // Four fields with their hints run the editor past the dialog's height; a taller window keeps Save in view, where a
    // click reaches it.
    cx.simulate_resize(gpui::size(gpui::px(1600.), gpui::px(1600.)));
    settle(cx);
    click(cx, "templates-save");
    assert_eq!(
        saves(&mut helm),
        vec![(
            "/api/templates/review-web".to_owned(),
            json!({
                "kind": "agent",
                "destination": {"github": "acme/web"},
                "name": "review",
                "name_kind": "fixed",
            })
        )]
    );
}

/// A missing identity and an identity mismatch need different remedies. Neither can supply a new
/// template target, even though the Host menu needs to explain both. A recorded identity still
/// works while the host is connecting and a session's private host stays out altogether.
#[gpui::test]
fn hosts_without_a_usable_identity_explain_why_and_ignore_clicks(cx: &mut TestAppContext) {
    let mut hosts = crate::launcher::view_tests::fixture_hosts(&[1, 2, 4, 6, 8, 10]);
    // Strip the recorded identity from the unreachable, duplicate and legacy connected entries.
    // Keep the duplicate's report of its twin, which isn't an identity this template can use.
    for index in [1, 3, 4] {
        hosts.entries[index].value["identity"] = Value::Null;
    }
    let fields = TemplateFields {
        host: Some("old-install".into()),
        ..TemplateFields::default()
    };
    let (mut helm, cx) = open_header_with(cx, &[template("location", fields)], None, vec![hosts]);
    open_editor(&mut helm, "template-open-location", cx);
    cx.simulate_accessibility_activation();
    click(cx, "templates-host");
    assert!(drawn(cx, "templates-host-list"));
    assert!(!drawn(cx, "templates-host-option-install-identity11"));
    let tree = test_support::accessibility_tree(cx);
    for (id, host, reason) in [
        (
            "templates-host-option-unavailable-host-3",
            "host3",
            "Unreachable, retrying — see Hosts",
        ),
        (
            "templates-host-option-install-identity5",
            "host5",
            "Identity mismatch — see Hosts",
        ),
        (
            "templates-host-option-unavailable-host-7",
            "host7",
            "Duplicate — see Hosts",
        ),
        (
            "templates-host-option-unavailable-host-9",
            "host9",
            "Doesn't report a host ID, so it can't be saved in a template",
        ),
    ] {
        let row = frame(cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .unwrap();
        assert_eq!(row.label.as_deref(), Some(host));
        assert!(row.disabled);
        let entry = tree.iter().find(|node| node["element_id"] == id).unwrap();
        let description = entry["aria"]["description"].as_str().unwrap();
        assert!(description.contains(reason), "{description}");
        click(cx, id);
        assert!(drawn(cx, "templates-host-list"));
        assert_eq!(draft(cx).fields.host.as_deref(), Some("old-install"));
    }
    click(cx, "templates-host-option-install-identity2");
    assert_eq!(draft(cx).fields.host.as_deref(), Some("identity2"));
}

/// Arrows skip hosts without usable identities. Page keys must still expose the last reason,
/// even when no host is available. Paging away from the opening highlight must not let Enter
/// replace the saved host with one the user can't see.
#[test]
fn page_keys_reveal_unavailable_hosts_without_choosing_one() {
    use crate::test_support::{bounds, focused_id};
    use gpui::{px, size};

    for available in [true, false] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let mut hosts = crate::launcher::view_tests::fixture_hosts(if available {
                &[1, 4, 2]
            } else {
                &[4, 2]
            });
            // Keep the saved mismatch in the list. A missing identity would add a selectable
            // retained row, defeating the case with no available hosts.
            let unreachable = hosts.entries.last_mut().unwrap();
            unreachable.value["identity"] = Value::Null;
            let source = unreachable.clone();
            for id in 10..=39 {
                let mut entry = source.clone();
                entry.key = id.to_string();
                entry.value["id"] = json!(id);
                entry.value["name"] = json!(format!("host{id}"));
                entry.value["alias"] = Value::Null;
                entry.value["destination"] = json!(format!("host{id}"));
                hosts.meta.order.push(entry.key.clone());
                hosts.entries.push(entry);
            }
            let fields = TemplateFields {
                host: Some("identity5".into()),
                ..TemplateFields::default()
            };
            let (mut helm, cx) =
                open_header_with(cx, &[template("location", fields)], None, vec![hosts]);
            open_editor(&mut helm, "template-open-location", cx);
            cx.simulate_resize(size(px(720.), px(560.)));
            settle(cx);
            crate::launcher::replace_with_tests::tab_to_chip(cx, "templates-host");
            keys(cx, "space");
            let first = if available {
                "templates-host-option-install-identity2"
            } else {
                "templates-host-option-install-identity5"
            };
            let last = "templates-host-option-unavailable-host-39";
            assert_eq!(focused_id(cx).as_deref(), Some(first));
            assert_eq!(
                frame(cx)
                    .iter()
                    .filter(|node| node.role == Some(gpui::Role::MenuListOption) && !node.disabled)
                    .count(),
                usize::from(available)
            );
            let panel = bounds(cx, "templates-host-list");
            assert!(bounds(cx, last).top() >= panel.bottom());
            for _ in 0..8 {
                keys(cx, "pagedown");
                if bounds(cx, last).bottom() <= panel.bottom() {
                    break;
                }
            }
            let row = bounds(cx, last);
            assert!(
                row.top() >= panel.top() && row.bottom() <= panel.bottom(),
                "{row:?} in {panel:?}"
            );
            assert!(bounds(cx, first).bottom() <= panel.top());
            assert_eq!(focused_id(cx).as_deref(), Some(first));
            keys(cx, "enter");
            assert!(drawn(cx, "templates-host-list"));
            keys(cx, "pageup");
            assert!(bounds(cx, last).top() > row.top());
            if available {
                keys(cx, "down");
                assert_eq!(focused_id(cx).as_deref(), Some(first));
                assert!(bounds(cx, first).top() >= panel.top());
            }
            keys(cx, "escape");
            assert_eq!(focused_id(cx).as_deref(), Some("templates-host"));
            assert_eq!(draft(cx).fields.host.as_deref(), Some("identity5"));
        });
    }
}

/// A saved mismatch belongs to a known host. Show its name beside the phase, keeping the
/// right-to-left text isolated so it can't reorder the explanation.
#[gpui::test]
fn a_saved_mismatch_shows_the_isolated_host_name_and_reason(cx: &mut TestAppContext) {
    use crate::host_text::tests::paints_isolated;

    let mut hosts = crate::launcher::view_tests::fixture_hosts(&[4]);
    hosts.entries[0].value["name"] = json!("אב\u{202e}");
    let fields = TemplateFields {
        host: Some("identity5".into()),
        ..TemplateFields::default()
    };
    let (mut helm, cx) = open_header_with(cx, &[template("location", fields)], None, vec![hosts]);
    open_editor(&mut helm, "template-open-location", cx);
    assert_eq!(
        value_of(cx, "templates-host"),
        "אב<U+202E> · Identity mismatch — see Hosts"
    );
    assert!(frame(cx).iter().flat_map(|node| &node.texts).any(|line| {
        line.text.contains("Identity mismatch") && paints_isolated(&line.text, "אב<U+202E>")
    }));
    assert_eq!(draft(cx).fields.host.as_deref(), Some("identity5"));
}

/// A host we haven't reached must not shadow an installation whose opaque identity happens
/// to spell the menu's placeholder, even if that installation is no longer listed.
#[gpui::test]
fn an_unidentified_host_cannot_claim_a_recorded_identity(cx: &mut TestAppContext) {
    let mut hosts = crate::launcher::view_tests::fixture_hosts(&[2, 3]);
    hosts.entries[0].value["identity"] = Value::Null;
    hosts.entries[1].value["identity"] = json!("unavailable-host-3");
    let fields = TemplateFields {
        host: Some("old-install".into()),
        ..TemplateFields::default()
    };
    let (mut helm, cx) = open_header_with(cx, &[template("location", fields)], None, vec![hosts]);
    open_editor(&mut helm, "template-open-location", cx);
    click(cx, "templates-host");
    click(cx, "templates-host-option-install-unavailable-host-3");
    assert_eq!(draft(cx).fields.host.as_deref(), Some("unavailable-host-3"));
    assert_eq!(value_of(cx, "templates-host"), "host4");
}

/// A deleted host has no entry to explain its absence. Preserve its saved identity under the
/// generic label until the user chooses a replacement.
#[gpui::test]
fn an_unknown_host_identity_is_kept_as_retained(cx: &mut TestAppContext) {
    let gone = vec![template(
        "elsewhere",
        TemplateFields {
            kind: Some(LauncherKind::Agent),
            host: Some("unavailable-host-3".into()),
            ..TemplateFields::default()
        },
    )];
    let mut hosts = crate::launcher::view_tests::fixture_hosts(&[2]);
    hosts.entries[0].value["identity"] = Value::Null;
    let (mut helm, cx) = open_header_with(cx, &gone, None, vec![hosts]);
    open_editor(&mut helm, "template-open-elsewhere", cx);
    assert!(
        painted(cx).contains("Previously saved host (unavailable)"),
        "{}",
        painted(cx)
    );
    assert_eq!(draft(cx).fields.host.as_deref(), Some("unavailable-host-3"));
}

// ---- Where its sessions run ------------------------------------------------------------------------------------------

/// A recipe as the helm pushes it, keyed by its name: `name` on `base`, built nowhere.
fn recipe(name: &str, base: Value) -> KeyedEntry {
    let value = json!({
        "name": name, "size": {"cpus": 2, "memory_gb": 4, "disk_gb": 20}, "base": base, "packages": [],
        "claude": null, "codex": null, "github_token_credential": null, "tunnels": [], "snapshot": null, "build": {"state": "idle"},
        "prepared": null, "preparation": {"state": "idle"}, "cleanup_pending": false,
    });
    KeyedEntry {
        key: name.into(),
        value,
    }
}

/// [`open_header`] with the pinned fixture hosts at `hosts` (0: host1, local, Podman usable; 1: host2, SSH, Podman not
/// installed; 2: host3, SSH with no check at all, read as "this host cannot run containers"; install identities
/// `identity1` to `identity3`) and the recipe catalog `recipes`, in that order.
fn open_fleet<'a>(
    cx: &'a mut TestAppContext,
    templates: &[LaunchTemplate],
    hosts: &[usize],
    recipes: Vec<KeyedEntry>,
) -> (FakeHelm, &'a mut VisualTestContext) {
    let keys: Vec<String> = recipes.iter().map(|recipe| recipe.key.clone()).collect();
    let catalog = CollectionState {
        collection: Collection::Recipes,
        meta: meta(&keys.iter().map(String::as_str).collect::<Vec<_>>()),
        entries: recipes,
    };
    let hosts = crate::launcher::view_tests::fixture_hosts(hosts);
    open_header_with(cx, templates, None, vec![hosts, catalog])
}

/// What the control drawn under `id` reports as its value (a select's closed text), empty when it is not drawn.
fn value_of(cx: &mut VisualTestContext, id: &str) -> String {
    frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .and_then(|node| node.value.map(|value| value.to_string()))
        .unwrap_or_default()
}

/// The open editor's draft's environment, as its `target` field stores it.
fn target(cx: &mut VisualTestContext) -> Option<LaunchTarget> {
    draft(cx).fields.target
}

/// A new environment of `recipe` at `place`.
fn environment(recipe: &str, place: Place) -> LaunchTarget {
    LaunchTarget::Environment {
        recipe: recipe.into(),
        place,
    }
}

/// The old acceptance case "template placement keeps Host editable after leaving an environment"
/// (`tensorlake-sandbox-sessions.spec.ts`): leaving an environment must leave a Host the user can fill in, and the save
/// must store a plain host, since the helm refuses a template holding a host and a placement. Specified: a legacy
/// `{recipe: session-ready}` template opens on New sandbox with Recipe showing `session-ready` and no Host select;
/// Existing host shows the Host select on "Choose a host"; identity2 chosen there stays through a second press of
/// Existing host; Save stores `host` with no `target` and no `recipe`; and a Host field added to another template then
/// starts on Existing host, present and empty.
#[gpui::test]
fn leaving_an_environment_keeps_the_host_editable(cx: &mut TestAppContext) {
    let ordinary = TemplateFields {
        kind: Some(LauncherKind::Command),
        command: Some("sleep 300".into()),
        yolo: Some(false),
        ..TemplateFields::default()
    };
    let legacy = TemplateFields {
        recipe: Some("session-ready".into()),
        ..TemplateFields::default()
    };
    let stored = vec![
        template("ordinary", ordinary),
        template("sandboxed", legacy),
    ];
    let catalog = vec![recipe(
        "session-ready",
        json!({"kind": "tensorlake_ubuntu"}),
    )];
    let (mut helm, cx) = open_fleet(cx, &stored, &[0, 1, 2], catalog);
    open_editor(&mut helm, "template-open-sandboxed", cx);
    assert_eq!(pressed(cx, "templates-runs-on-New sandbox"), Some(true));
    assert_eq!(value_of(cx, "templates-recipe"), "session-ready");
    assert!(!drawn(cx, "templates-host"), "no Host select there");

    click(cx, "templates-runs-on-Existing host");
    assert_eq!(value_of(cx, "templates-host"), "Choose a host");
    click(cx, "templates-host");
    click(cx, "templates-host-option-install-identity2");
    let host = |cx: &mut VisualTestContext| draft(cx).fields.host;
    assert_eq!(
        host(cx).as_deref(),
        Some("identity2"),
        "the premise: chosen"
    );
    click(cx, "templates-runs-on-Existing host");
    assert_eq!(
        host(cx).as_deref(),
        Some("identity2"),
        "the chosen segment changes nothing"
    );

    click(cx, "templates-save");
    let (id, body) = one(&mut helm, Method::Put, "/api/templates/sandboxed");
    assert_eq!(body["host"], json!("identity2"));
    assert!(
        body.get("target").is_none() && body.get("recipe").is_none(),
        "{body}"
    );
    let mut saved = stored.clone();
    saved[1].fields = serde_json::from_value(body).expect("the fields decode");
    push(&mut helm, &saved, Availability::Available, cx);
    helm.reply(id, 200, None);
    settle(cx);
    assert!(
        !painted(cx).contains("Unsaved changes"),
        "the premise: saved"
    );

    click(cx, "template-open-ordinary");
    settle(cx);
    assert_eq!(draft(cx).name, "ordinary", "the premise: ordinary opened");
    click(cx, "templates-add");
    click(cx, "templates-add-host");
    assert_eq!(host(cx).as_deref(), Some(""));
    assert_eq!(pressed(cx, "templates-runs-on-Existing host"), Some(true));
    assert_eq!(value_of(cx, "templates-host"), "Choose a host");
}

/// The old `PlacementPicker`'s authoring mode (R-JWW47: the template editor does not check readiness):
/// entering a segment starts the template somewhere it can launch rather than half placed, and a template names a
/// recipe and place for later launches, so an unusable container host and an unbuilt sandbox recipe stay choosable
/// while a recipe whose base the provider cannot run does not. Specified, with `tl-image` (a Tensorlake image, which a
/// container cannot run) listed before `web` (managed Ubuntu), and host2 the last container host launched on: New
/// container enters `web` on host1, the first container host rather than the last one used, dropping the host identity;
/// host2, whose Podman is not installed, is offered with that reason and taken; `tl-image` is refused there; New
/// sandbox then enters `tl-image` at the Tensorlake account, where `web`, built nowhere, can be picked; Save stores
/// that as the `target`, with no `host` and no `recipe`.
#[gpui::test]
fn entering_an_environment_chooses_its_first_recipe_and_place(cx: &mut TestAppContext) {
    let on_host = TemplateFields {
        kind: Some(LauncherKind::Agent),
        host: Some("identity1".into()),
        ..TemplateFields::default()
    };
    let catalog = vec![
        recipe("tl-image", json!({"kind": "image", "image": "ubuntu"})),
        recipe("web", json!({"kind": "tensorlake_ubuntu"})),
    ];
    let (mut helm, cx) = open_fleet(cx, &[template("placed", on_host)], &[0, 1, 2], catalog);
    let remembered = Preferences {
        last_places: vec![Place::PodmanHost(2)],
        ..Preferences::default()
    };
    helm.push(CollectionChanges {
        collection: Collection::Preferences,
        meta: meta(&[PREFERENCES_KEY]),
        upsert: vec![KeyedEntry {
            key: PREFERENCES_KEY.into(),
            value: serde_json::to_value(&remembered).unwrap(),
        }],
        remove: Vec::new(),
    });
    settle(cx);
    // Starting on host1 is also what an app that never got the preference would do.
    cx.update(|_, cx| {
        let store = crate::session::current_store(cx).expect("the editor has a store");
        assert_eq!(
            store
                .read(cx)
                .collections()
                .get::<Preferences>(PREFERENCES_KEY)
                .map(|preferences| preferences.last_places.clone()),
            Some(vec![Place::PodmanHost(2)]),
            "the premise: host2 is the last container host used"
        );
    });
    open_editor(&mut helm, "template-open-placed", cx);
    click(cx, "templates-runs-on-New container");
    let fields = draft(cx).fields;
    let entered = Some(environment("web", Place::PodmanHost(1)));
    assert_eq!(
        (fields.target, fields.host, fields.recipe),
        (entered, None, None)
    );

    click(cx, "templates-container-host");
    assert!(painted(cx).contains("Podman is not installed on this host"));
    click(cx, "templates-container-host-option-2");
    assert_eq!(target(cx), Some(environment("web", Place::PodmanHost(2))));
    click(cx, "templates-recipe");
    click(cx, "templates-recipe-option-tl-image");
    keys(cx, "escape");
    assert_eq!(target(cx), Some(environment("web", Place::PodmanHost(2))));

    click(cx, "templates-runs-on-New sandbox");
    assert_eq!(
        target(cx),
        Some(environment("tl-image", Place::TensorlakeAccount))
    );
    click(cx, "templates-recipe");
    click(cx, "templates-recipe-option-web");
    let sandbox = environment("web", Place::TensorlakeAccount);
    assert_eq!(target(cx), Some(sandbox.clone()));
    click(cx, "templates-save");
    let (_, body) = one(&mut helm, Method::Put, "/api/templates/placed");
    let saved: TemplateFields = serde_json::from_value(body.clone()).expect("the fields decode");
    assert_eq!(
        (saved.target, saved.host, saved.recipe),
        (Some(sandbox), None, None),
        "{body}"
    );
}

/// Until a read succeeds the editor must distinguish waiting from failure
/// and display the escaped read error instead of suggesting a new recipe.
#[gpui::test]
fn recipe_menu_preserves_catalog_read_state(cx: &mut TestAppContext) {
    for failed in [false, true] {
        let mut app = cx.new_app();
        let kept = TemplateFields {
            kind: Some(LauncherKind::Agent),
            target: Some(environment("", Place::PodmanHost(1))),
            ..TemplateFields::default()
        };
        let mut more = vec![crate::launcher::view_tests::fixture_hosts(&[0])];
        if failed {
            let mut state = meta(&[]);
            state.availability = Availability::Unavailable {
                error: "read \u{202e}failed".into(),
            };
            more.push(CollectionState {
                collection: Collection::Recipes,
                meta: state,
                entries: vec![],
            });
        }
        let (mut helm, cx) = open_header_with(&mut app, &[template("kept", kept)], None, more);
        open_editor(&mut helm, "template-open-kept", cx);
        click(cx, "templates-recipe");
        let text = painted(cx);
        assert!(
            text.contains(if failed {
                "read <U+202E>failed"
            } else {
                "Loading recipes"
            }),
            "{text}"
        );
    }
}

/// An empty menu used to look like a broken picker. Explain how to get
/// the first recipe without turning the explanation into a saved value.
#[gpui::test]
fn empty_recipe_menu_explains_where_to_create_one(cx: &mut TestAppContext) {
    let kept = TemplateFields {
        kind: Some(LauncherKind::Agent),
        target: Some(environment("", Place::PodmanHost(1))),
        ..TemplateFields::default()
    };
    let (mut helm, cx) = open_fleet(cx, &[template("kept", kept)], &[0], vec![]);
    open_editor(&mut helm, "template-open-kept", cx);
    click(cx, "templates-recipe");
    assert!(painted(cx).contains("No recipes yet"));
    assert!(painted(cx).contains("Create a recipe in Settings → Recipes"));
    keys(cx, "escape");
    assert!(!painted(cx).contains("No recipes yet"));
    keys(cx, "down");
    assert!(painted(cx).contains("No recipes yet"));
    assert_eq!(target(cx), Some(environment("", Place::PodmanHost(1))));
}

/// An existing template must keep its placement when the catalog can't confirm whether the recipe exists.
fn check_saved_recipe(cx: &mut TestAppContext, mut snapshot: Vec<CollectionState>, help: &str) {
    let kept = environment("web", Place::PodmanHost(1));
    let fields = TemplateFields {
        kind: Some(LauncherKind::Agent),
        target: Some(kept.clone()),
        ..TemplateFields::default()
    };
    snapshot.push(crate::launcher::view_tests::fixture_hosts(&[0]));
    let (mut helm, cx) = open_header_with(cx, &[template("kept", fields)], None, snapshot);
    open_editor(&mut helm, "template-open-kept", cx);
    check_retained_recipe(cx, "templates-recipe", "web", help);
    assert_eq!(target(cx), Some(kept));
}

/// A slow read must not make an existing recipe look deleted while the user edits the template.
#[gpui::test]
fn saved_recipe_stays_named_while_waiting(cx: &mut TestAppContext) {
    check_saved_recipe(cx, vec![], "Loading recipes…");
}

/// A failed read explains the error without suggesting that the user recreate the recipe.
#[gpui::test]
fn saved_recipe_stays_named_after_a_failed_read(cx: &mut TestAppContext) {
    check_saved_recipe(
        cx,
        vec![crate::launcher::entry_tests::unreadable_recipes()],
        "Couldn't load recipes: bad<U+202E> data",
    );
}

/// A recipe or container host the store stops listing must not be lost, and since the
/// editor does not check readiness (R-JWW47), New container must be offered when its only host is
/// unusable, which the launcher's rule would hide. Specified, with only `tl-image` (no container base) and host2
/// (Podman not installed) listed: a container template of `gone` on host 9 shows both retained labels and keeps both;
/// Existing host and then New container enter host2 with no recipe, the Recipe select on "Choose a recipe". Save then
/// says to choose one and sends nothing, since no launch could ever use the template.
#[gpui::test]
fn retained_choices_and_an_unusable_only_host_stay_in_reach(cx: &mut TestAppContext) {
    let kept = TemplateFields {
        kind: Some(LauncherKind::Agent),
        target: Some(environment("gone", Place::PodmanHost(9))),
        ..TemplateFields::default()
    };
    let tl_image = recipe("tl-image", json!({"kind": "image", "image": "ubuntu"}));
    let (mut helm, cx) = open_fleet(cx, &[template("kept", kept)], &[1], vec![tl_image]);
    open_editor(&mut helm, "template-open-kept", cx);
    check_retained_recipe(
        cx,
        "templates-recipe",
        "gone (unavailable)",
        "Recipe gone is missing. Choose another recipe or create it in Settings → Recipes.",
    );
    assert_eq!(value_of(cx, "templates-container-host"), "Unavailable host");
    assert_eq!(target(cx), Some(environment("gone", Place::PodmanHost(9))));

    click(cx, "templates-runs-on-Existing host");
    click(cx, "templates-runs-on-New container");
    assert_eq!(target(cx), Some(environment("", Place::PodmanHost(2))));
    assert_eq!(value_of(cx, "templates-recipe"), "Choose a recipe");
    click(cx, "templates-save");
    assert!(
        painted(cx).contains("Choose a recipe to save the new container in the template."),
        "{}",
        painted(cx)
    );
    assert!(saves(&mut helm).is_empty(), "no refused save was sent");
}

/// The template can keep a container choice after its host is forgotten. Pressing the selected New container
/// segment in that state must keep its recipe and place. An absent destination otherwise looks like Existing host.
#[gpui::test]
fn pressing_selected_new_container_with_no_hosts_keeps_the_template_placement(
    cx: &mut TestAppContext,
) {
    let retained = environment("gone", Place::PodmanHost(9));
    let fields = TemplateFields {
        kind: Some(LauncherKind::Agent),
        target: Some(retained.clone()),
        ..TemplateFields::default()
    };
    let (mut helm, cx) = open_fleet(cx, &[template("kept", fields)], &[], vec![]);
    open_editor(&mut helm, "template-open-kept", cx);
    cx.update(|_, cx| {
        let store = crate::session::current_store(cx).expect("the editor has a helm listing");
        let collections = store.read(cx).collections();
        assert_eq!(
            collections
                .meta(Collection::Hosts)
                .map(|meta| &meta.availability),
            Some(&Availability::Available),
            "the premise: the helm has served its host listing"
        );
        assert!(
            collections.ordered::<HostView>().is_empty(),
            "the premise: no host can hold containers"
        );
    });
    assert_eq!(target(cx), Some(retained.clone()));
    let segment = frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some("templates-runs-on-New container"))
        .expect("the retained New container segment is drawn");
    assert_eq!(segment.toggled, Some(gpui::Toggled::True));
    assert!(
        !segment.disabled && segment.flags.click,
        "the segment takes a press"
    );

    click(cx, "templates-runs-on-New container");

    assert_eq!(target(cx), Some(retained));
    assert!(
        !drawn(cx, "templates-host"),
        "the editor is still on New container"
    );
}

/// The Custom words live only in their input, so two things the old separate copy of the words gave must still hold:
/// words a stored template keeps beside another choice (one failing today's save rules) come back when Custom is
/// chosen, as the old editor's seeded words did, and words that do not parse survive an unrelated edit instead of being
/// put back to the draft's none. Specified: a template storing `--mode` and `ask me` beside the reset shows them once
/// Custom is chosen; `--mode '` typed there is still the field's text after a session name is added.
#[gpui::test]
fn custom_words_come_back_on_custom_and_survive_an_unrelated_edit(cx: &mut TestAppContext) {
    let words = vec!["--mode".to_owned(), "ask me".to_owned()];
    let stray = TemplateFields {
        kind: Some(LauncherKind::Agent),
        permissions: Some(None),
        permission_flags: Some(words.clone()),
        ..TemplateFields::default()
    };
    let (mut helm, cx) = open_header(cx, &[template("stray", stray)], None);
    open_editor(&mut helm, "template-open-stray", cx);
    assert!(
        !drawn(cx, "templates-flags"),
        "the premise: no words beside the reset"
    );
    // No agent type: the reset and all six approvals, so a select; Custom is its fourth option.
    click(cx, "templates-permissions");
    click(cx, "templates-permissions-option-3");
    assert_eq!(draft(cx).fields.permission_flags, Some(words));
    assert_eq!(flags_text(cx), spelled(&["--mode", "ask me"]));

    click(cx, "templates-flags");
    retype(cx, "--mode '");
    click(cx, "templates-add");
    click(cx, "templates-add-name");
    assert!(
        draft(cx).fields.name.is_some(),
        "the premise: the name was added"
    );
    assert_eq!(flags_text(cx), "--mode '", "the typed text stays");
}

// ---- The dialog around the editor ----------------------------------------------------------------------------------

/// Only Escape closes the "+ Add field" menu on its own; the header Close leaves the dialog, as the old dialog's Close
/// did whatever was open in the editor. A Close that only closed the menu would make the user click it twice.
/// Specified: with the add menu open, a click on the header Close closes the dialog.
#[gpui::test]
fn the_header_close_closes_the_dialog_with_the_add_menu_open(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    click(cx, "templates-add");
    assert!(
        drawn(cx, "templates-add-menu"),
        "the premise: the menu is open"
    );
    click(cx, "templates-close");
    assert!(!any_open(cx), "the dialog closed");
}

/// A save can affect shortcuts even though it runs on a different key (R-MFVYP). While a ⚡ write is in
/// flight, Save must wait even with unsaved edits. Once the write is answered, Save writes the template.
#[gpui::test]
fn save_waits_for_a_bolt_write_in_flight(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    click(cx, "templates-suggestion-gpt-6-luna");
    assert!(
        painted(cx).contains("Unsaved changes"),
        "the premise: unsaved changes"
    );
    click(cx, "template-bolt-codex-deep");
    let sent = helm.commands();
    assert_eq!(
        sent.len(),
        1,
        "the premise: the bolt's write is in flight: {sent:?}"
    );
    click(cx, "templates-save");
    assert!(
        helm.commands().is_empty(),
        "Save waits for the bolt's write"
    );
    helm.reply(sent[0].id, 204, None);
    settle(cx);
    click(cx, "templates-save");
    let saved = saves(&mut helm);
    assert_eq!(saved.len(), 1, "{saved:?}");
    assert_eq!(saved[0].0, "/api/templates/codex-deep");
}

/// R-QDXYX's drafts rule for a keystroke while saving (R-MFVYP in this editor): the text on screen stays the text sent,
/// and an edit made while the save is in flight does not reach the draft (the save's success would otherwise take a
/// draft that was never sent as saved). Specified: with focus put in the name field while the save is in flight, typing
/// changes nothing; once the save is answered, typing reaches the draft again.
#[gpui::test]
fn an_edit_while_saving_changes_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    click(cx, "templates-suggestion-gpt-6-luna");
    click(cx, "templates-save");
    let sent = helm.commands();
    assert_eq!(sent.len(), 1, "the premise: the save is in flight");
    click(cx, "templates-name");
    settle(cx);
    assert!(name_focused(cx), "the premise: focus is in the name field");
    cx.simulate_input("-x");
    settle(cx);
    assert_eq!(
        draft(cx).name,
        "codex-deep",
        "the edit did not reach the draft"
    );
    helm.reply(sent[0].id, 503, Some(json!("fixture refusal")));
    settle(cx);
    cx.simulate_input("-y");
    settle(cx);
    assert_eq!(
        draft(cx).name,
        "codex-deep-y",
        "the field takes edits again"
    );
}

/// The old "templates busy root stays keyboard-scrollable": the old editor disabled every control while a save was out,
/// so the dialog itself had to become a stop that the keys scroll, or a keyboard user could not get back to the top of
/// a tall editor. Here the controls stay focusable while busy (the deviation "While a save is in flight") and the
/// dialog's body scrolls whatever focus moves to into view, which is how R-W4PPP's "Every scrollable region can be
/// reached and scrolled by keyboard alone" holds for a region of controls. The body also takes Home from a control
/// inside it with no use for the key, which is the old case's own step: Home brought the busy editor back to its top.
/// Specified: in the shortest window, with `codex-deep` edited, reaching Save by Tab scrolls the name field out of the
/// body, and Enter on it sends the save; Shift+Tab, walked back to the name field while the save is still out, scrolls
/// the body until the whole field shows; Tab walked on to Save again scrolls the name field away, and Home there (Save
/// is a button, so the key is the body's, where a text field would keep it for its caret) scrolls the body back until
/// the whole name field shows, focus staying on Save; nothing more is sent.
#[gpui::test]
fn the_busy_editor_scrolls_back_to_its_name_by_keyboard(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    // Edited while the whole editor fits, since a click needs its target on screen.
    click(cx, "templates-suggestion-gpt-6-luna");
    assert!(
        painted(cx).contains("Unsaved changes"),
        "the premise: an edit to save"
    );
    // Then the shortest window R-A373P allows, so that showing Save scrolls the editor's top well out of view.
    let height = gpui::px(560.);
    cx.simulate_resize(gpui::size(gpui::px(1600.), height));
    settle(cx);
    // Bounded walks: the editor has a few dozen stops at most, so each reaches its target or fails loudly.
    for _ in 0..40 {
        if test_support::focused_id(cx).as_deref() == Some("templates-save") {
            break;
        }
        keys(cx, "tab");
    }
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("templates-save"),
        "the premise: Tab reached Save"
    );
    keys(cx, "enter");
    assert_eq!(helm.commands().len(), 1, "the premise: the save is out");
    // Shown whole: inside the body and inside the window, whichever of the frame's two scrolling parts moved.
    let name_shown = |cx: &mut VisualTestContext| {
        let name = test_support::bounds(cx, "templates-name");
        let body = test_support::bounds(cx, "templates-body");
        let shown = name.top() >= body.top().max(gpui::px(0.))
            && name.bottom() <= body.bottom().min(height);
        (shown, format!("{name:?} in {body:?}"))
    };
    let (shown, at) = name_shown(cx);
    assert!(!shown, "the premise: the name field is scrolled away: {at}");
    for _ in 0..40 {
        if name_focused(cx) {
            break;
        }
        keys(cx, "shift-tab");
    }
    assert!(name_focused(cx), "Shift+Tab reached the name field");
    let (shown, at) = name_shown(cx);
    assert!(shown, "and it was scrolled into view: {at}");
    for _ in 0..40 {
        if test_support::focused_id(cx).as_deref() == Some("templates-save") {
            break;
        }
        keys(cx, "tab");
    }
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("templates-save"),
        "the premise: focus is on Save, a button, again"
    );
    let (shown, at) = name_shown(cx);
    assert!(
        !shown,
        "the premise: the name field is scrolled away again: {at}"
    );
    keys(cx, "home");
    let (shown, at) = name_shown(cx);
    assert!(shown, "Home scrolled the body back to its top: {at}");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("templates-save"),
        "focus stayed on Save"
    );
    assert!(helm.commands().is_empty(), "nothing more was sent");
}

// ---- More fields ----------------------------------------------------------------------------------------------------

/// Every text field locks a loaded value with invisible formatting and keeps its raw value through unrelated saves
/// (R-FFS9P), not only the name: the old "older template command stays read-only without
/// bypassing save refusal" and "unsafe template model and folder stay raw until explicitly replaced" cases. Specified:
/// typing into an escaped command changes nothing, and an unrelated edit (an added YOLO answer) still cannot save it,
/// since the helm's shape rule refuses the command itself, so nothing is sent; on another template an unrelated save
/// (an added effort reset) sends the escaped model's raw bytes, and a model suggestion then replaces it, after which
/// the escape hint is gone. The Custom approvals' words are
/// `escaped_custom_words_keep_their_raw_value_until_replaced`'s.
#[gpui::test]
fn an_escaped_field_keeps_its_raw_value_until_replaced(cx: &mut TestAppContext) {
    let list = vec![
        template(
            "hidden-command",
            TemplateFields {
                kind: Some(LauncherKind::Command),
                command: Some("make\u{200B}dev".into()),
                ..TemplateFields::default()
            },
        ),
        template(
            "hidden-model",
            TemplateFields {
                kind: Some(LauncherKind::Agent),
                agent: Some(LaunchHarness::Codex),
                model: Some(Some("gpt\u{200B}x".into())),
                ..TemplateFields::default()
            },
        ),
    ];
    let (mut helm, cx) = open_header(cx, &list, None);
    // The escaped fields' two hints and the added rows run the editor past the dialog's height; a taller window keeps
    // Save in view, where a click reaches it.
    cx.simulate_resize(gpui::size(gpui::px(1600.), gpui::px(1600.)));
    settle(cx);
    open_editor(&mut helm, "template-open-hidden-command", cx);
    assert!(
        drawn(cx, "templates-command-escaped"),
        "the premise: the command is escaped"
    );
    click(cx, "templates-command");
    settle(cx);
    cx.simulate_input("x");
    settle(cx);
    assert_eq!(draft(cx).fields.command.as_deref(), Some("make\u{200B}dev"));
    click(cx, "templates-add");
    click(cx, "templates-add-yolo");
    click(cx, "templates-save");
    assert!(
        saves(&mut helm).is_empty(),
        "the command is refused before any write"
    );
    assert!(
        painted(cx).contains("A template's launch command cannot contain"),
        "{}",
        painted(cx)
    );

    // The added YOLO answer is unsaved: leaving asks, and Discard goes on.
    click(cx, "template-open-hidden-model");
    click(cx, "prompt-alternative-0");
    settle(cx);
    assert!(
        drawn(cx, "templates-model-escaped"),
        "the premise: the model is escaped"
    );
    click(cx, "templates-add");
    click(cx, "templates-add-effort");
    // A dirty, savable draft distinguishes an inert Enter in a read-only field from a refused save.
    assert!(painted(cx).contains("Unsaved changes"));
    focus_input(
        cx,
        "templates-model",
        super::editor::Text::Field(super::fields::Field::Model),
    );
    keys(cx, "enter");
    settle(cx);
    assert!(helm.commands().is_empty());
    click(cx, "templates-save");
    let sent = helm.commands();
    assert_eq!(sent.len(), 1, "one save: {sent:?}");
    assert_eq!(sent[0].path, "/api/templates/hidden-model");
    assert_eq!(
        sent[0].body,
        Some(json!({"kind": "agent", "agent": "codex", "model": "gpt\u{200B}x", "effort": null}))
    );
    helm.reply(sent[0].id, 200, None);
    settle(cx);
    click(cx, "templates-suggestion-gpt-6-luna");
    assert_eq!(draft(cx).fields.model, Some(Some("gpt-6-luna".into())));
    assert!(
        !drawn(cx, "templates-model-escaped"),
        "the replaced model is editable"
    );
}

/// R-FFS9P: the initial prompt is "a growing multiline box", and "Newline and tab remain editable".
/// Typing immediately after adding Initial prompt must reach the new box. Enter there inserts a line break,
/// and the template is saved with the prompt's lines as typed.
#[gpui::test]
fn the_initial_prompt_keeps_its_line_breaks(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "templates-new", cx);
    cx.simulate_input("prompted");
    settle(cx);
    add_by_keyboard(cx, "prompt");
    assert!(test_support::focus_in(cx, "templates-prompt"));
    cx.simulate_input("first line");
    keys(cx, "enter");
    cx.simulate_input("second line");
    settle(cx);
    assert!(saves(&mut helm).is_empty(), "Enter did not save");
    assert_eq!(
        draft(cx).fields.prompt.as_deref(),
        Some("first line\nsecond line")
    );
    click(cx, "templates-save");
    assert_eq!(
        saves(&mut helm),
        vec![(
            "/api/templates/prompted".to_owned(),
            json!({"kind": "agent", "prompt": "first line\nsecond line"})
        )]
    );
}

/// R-2FT2A: "saving a base name leaves no unsaved changes". A base name is stored as the kind's absence, so the
/// saved draft and what the helm pushes back agree. Specified: a new template with a base session name, once saved
/// and pushed back as the helm stores it, shows no unsaved changes, and neither does reopening it from the list, which
/// compares the stored template (not the editor's own saved draft) with what the editor shows.
#[gpui::test]
fn saving_a_base_name_leaves_no_unsaved_changes(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "templates-new", cx);
    cx.simulate_input("based");
    settle(cx);
    click(cx, "templates-add");
    click(cx, "templates-add-name");
    click(cx, "templates-session-name");
    settle(cx);
    cx.simulate_input("review");
    settle(cx);
    assert_eq!(pressed(cx, "templates-name-kind-Base name"), Some(true));
    click(cx, "templates-save");
    let sent = helm.commands();
    assert_eq!(sent.len(), 1, "the premise: one save");
    assert_eq!(
        sent[0].body,
        Some(json!({"kind": "agent", "name": "review"}))
    );
    let mut stored = templates();
    stored.push(template(
        "based",
        serde_json::from_value(json!({"kind": "agent", "name": "review"})).expect("fields decode"),
    ));
    push(&mut helm, &stored, Availability::Available, cx);
    helm.reply(sent[0].id, 200, None);
    settle(cx);
    assert!(!painted(cx).contains("Unsaved changes"), "{}", painted(cx));
    click(cx, "template-open-webbuilder");
    click(cx, "template-open-based");
    settle(cx);
    assert_eq!(
        draft(cx).name,
        "based",
        "the premise: the saved template is open again"
    );
    assert!(
        !painted(cx).contains("Unsaved changes"),
        "reopened: {}",
        painted(cx)
    );
}

/// A shell template can arrive with incompatible stored approvals. Show the actual mode and flag words with the
/// reason Save is refused, so the user can tell what removing the field would drop.
#[gpui::test]
fn a_shell_template_shows_the_permissions_that_keep_it_from_saving(cx: &mut TestAppContext) {
    let shell = template(
        "shell",
        TemplateFields {
            kind: Some(LauncherKind::Agent),
            agent: Some(LaunchHarness::Bash),
            permissions: Some(Some(farhelm_proto::LaunchPermission::Custom)),
            permission_flags: Some(vec!["--profile".into(), "test only".into()]),
            ..TemplateFields::default()
        },
    );
    let (mut helm, cx) = open_header(cx, &[shell], None);
    open_editor(&mut helm, "template-open-shell", cx);
    assert_eq!(draft(cx).fields.agent, Some(LaunchHarness::Bash));
    assert!(drawn(cx, "templates-permissions-refusal"));
    let nodes = frame(cx);
    for (id, label) in [
        ("templates-incompatible-permission-mode", "Custom"),
        (
            "templates-incompatible-permission-flags",
            "--profile 'test only'",
        ),
    ] {
        assert!(
            nodes.iter().any(|node| {
                node.element_id.as_deref() == Some(id) && node.label.as_deref() == Some(label)
            }),
            "the editor shows {label} under {id}"
        );
    }
    click(cx, "templates-name");
    retype(cx, "shell-renamed");
    assert_eq!(
        draft(cx).name,
        "shell-renamed",
        "the premise: a real edit to save"
    );
    click(cx, "templates-save");
    assert!(painted(cx).contains("Approvals: doesn't apply to this launch mode or agent"));
    assert!(
        helm.commands().is_empty(),
        "the incompatible template cannot save"
    );
}

/// The template editor's Custom approvals carry their words (the old shared Custom flags block): choosing Custom shows
/// the words field, the words are saved parsed, and choosing another approval drops them, so a template never stores
/// words its choice does not use. Specified: Custom with `--yolo --sandbox off` saves those two words; switching to
/// Guarded then leaves no words in the draft.
#[gpui::test]
fn custom_approvals_carry_their_words(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "templates-new", cx);
    cx.simulate_input("custom");
    settle(cx);
    click(cx, "templates-add");
    click(cx, "templates-add-permissions");
    // No agent type: the reset and all six approvals, so a select; Custom is its fourth option.
    click(cx, "templates-permissions");
    click(cx, "templates-permissions-option-3");
    assert!(drawn(cx, "templates-flag-words") || drawn(cx, "templates-flags-error"));
    click(cx, "templates-flags");
    settle(cx);
    cx.simulate_input("--yolo --sandbox off");
    settle(cx);
    assert!(drawn(cx, "templates-flag-words"), "the words parse");
    click(cx, "templates-save");
    let sent = helm.commands();
    assert_eq!(sent.len(), 1, "one save: {sent:?}");
    assert_eq!(
        (sent[0].path.as_str(), sent[0].body.clone()),
        (
            "/api/templates/custom",
            Some(
                json!({"kind": "agent", "permissions": "custom", "permission_flags": ["--yolo", "--sandbox", "off"]})
            )
        )
    );
    helm.reply(sent[0].id, 200, None);
    settle(cx);
    click(cx, "templates-permissions");
    click(cx, "templates-permissions-option-1");
    assert_eq!(
        draft(cx).fields.permission_flags,
        None,
        "the words went with Custom"
    );
    assert!(!drawn(cx, "templates-flags"), "and so did their field");
}

/// The Custom approvals' words box locks loaded words with invisible formatting like every other text field, and keeps
/// their raw value through unrelated saves (R-FFS9P). The box drew stored words as typed until
/// 2026-12-13, though an agent can write a template's words and R-07RYQ wants host text escaped wherever it appears.
/// Specified, for a template whose words hold a zero-width space: the box shows the escapes with the Approvals field's
/// escape hint, and the parsed words under it are the stored ones, not the escapes' spelling; typing into the box
/// changes nothing, and neither does choosing Custom again; an unrelated save (an added session name) sends the raw
/// words; removing Approvals and adding them back drops the words and the hint, and Custom then takes typed words.
#[gpui::test]
fn escaped_custom_words_keep_their_raw_value_until_replaced(cx: &mut TestAppContext) {
    let raw = vec!["--mode".to_owned(), "ask\u{200B}me".to_owned()];
    let hidden = template(
        "hidden-flags",
        TemplateFields {
            kind: Some(LauncherKind::Agent),
            permissions: Some(Some(farhelm_proto::LaunchPermission::Custom)),
            permission_flags: Some(raw.clone()),
            ..TemplateFields::default()
        },
    );
    let (mut helm, cx) = open_header(cx, &[hidden], None);
    // The hint, the words and the added session name run the editor past the dialog's height; a taller window keeps
    // Save in view, where a click reaches it.
    cx.simulate_resize(gpui::size(gpui::px(1600.), gpui::px(1600.)));
    settle(cx);
    open_editor(&mut helm, "template-open-hidden-flags", cx);
    assert!(
        drawn(cx, "templates-permissions-escaped"),
        "the premise: the words are escaped"
    );
    let escaped = farhelm_proto::text::escaped(&spelled(&["--mode", "ask\u{200B}me"]));
    assert!(
        escaped.contains("<U+200B>"),
        "the premise: escaping shows the character"
    );
    assert_eq!(flags_text(cx), escaped);
    let words_label = frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some("templates-flag-words"))
        .and_then(|node| node.label);
    assert_eq!(
        words_label.as_deref(),
        Some("Permission arguments: --mode, ask<U+200B>me"),
        "the words are the stored ones, each escaped once"
    );

    click(cx, "templates-flags");
    settle(cx);
    cx.simulate_input("x");
    settle(cx);
    assert_eq!(draft(cx).fields.permission_flags, Some(raw.clone()));
    assert_eq!(flags_text(cx), escaped, "the box takes no typing");
    // Typing that landed in the template's name instead would leave the box alone too; the name shows it did not.
    assert_eq!(
        draft(cx).name,
        "hidden-flags",
        "the typing reached no other field"
    );
    // No agent type: the reset and all six approvals, so a select; Custom is its fourth option.
    click(cx, "templates-permissions");
    click(cx, "templates-permissions-option-3");
    assert_eq!(
        draft(cx).fields.permission_flags,
        Some(raw.clone()),
        "choosing Custom again keeps the stored words"
    );

    click(cx, "templates-add");
    click(cx, "templates-add-name");
    click(cx, "templates-session-name");
    settle(cx);
    cx.simulate_input("review");
    settle(cx);
    click(cx, "templates-save");
    let (id, body) = one(&mut helm, Method::Put, "/api/templates/hidden-flags");
    assert_eq!(body["permission_flags"], json!(["--mode", "ask\u{200B}me"]));
    helm.reply(id, 200, None);
    settle(cx);

    click(cx, "templates-remove-permissions");
    click(cx, "templates-add");
    click(cx, "templates-add-permissions");
    assert_eq!(draft(cx).fields.permissions, Some(None));
    assert_eq!(
        draft(cx).fields.permission_flags,
        None,
        "the words went with the field"
    );
    assert!(!drawn(cx, "templates-permissions-escaped"));
    click(cx, "templates-permissions");
    click(cx, "templates-permissions-option-3");
    click(cx, "templates-flags");
    settle(cx);
    cx.simulate_input("--safe");
    settle(cx);
    assert_eq!(
        draft(cx).fields.permission_flags,
        Some(vec!["--safe".to_owned()]),
        "the new box takes typed words"
    );
}

/// Two Claude templates with Custom approvals and their words: `one` with `--mode`, `ask me` and `$HOME`, `other` with
/// `--mode` and `second template words`.
fn custom_templates() -> Vec<LaunchTemplate> {
    let custom = |name: &str, words: &[&str]| {
        template(
            name,
            TemplateFields {
                kind: Some(LauncherKind::Agent),
                agent: Some(LaunchHarness::Claude),
                permissions: Some(Some(farhelm_proto::LaunchPermission::Custom)),
                permission_flags: Some(words.iter().map(|word| (*word).to_owned()).collect()),
                ..TemplateFields::default()
            },
        )
    };
    vec![
        custom("one", &["--mode", "ask me", "$HOME"]),
        custom("other", &["--mode", "second template words"]),
    ]
}

/// `words` as the Custom words field spells them, quoted where a word needs it.
fn spelled(words: &[&str]) -> String {
    let words: Vec<String> = words.iter().map(|word| (*word).to_owned()).collect();
    farhelm_proto::join_permission_flags(&words)
}

/// The Custom words field keeps what the user typed, quote and all, so a half-typed quote can be repaired in place; but
/// text that does not parse is no words, and saving it would store a template the helm refuses or one with other words
/// than shown (the old custom-permissions spec's template half). Each template's field shows its own stored words, and
/// leaving with Discard puts back what is stored. Specified: `one` opens with its words spelled `--mode 'ask me'
/// '$HOME'`; `--mode '` typed there shows the words error, Save sends nothing and says "Custom permissions need
/// permission flags"; `--mode "edited template words"` saves those two words; `other` then opens with its own words;
/// `--broken '` typed there and `one` opened with Discard shows `one`'s saved words and no error.
#[gpui::test]
fn custom_words_that_do_not_parse_refuse_save_and_each_template_shows_its_own(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx) = open_header(cx, &custom_templates(), None);
    open_editor(&mut helm, "template-open-one", cx);
    assert_eq!(
        flags_text(cx),
        "--mode 'ask me' '$HOME'",
        "the stored words, quoted where a word needs it"
    );
    assert!(drawn(cx, "templates-flag-words"), "the stored words parse");

    click(cx, "templates-flags");
    retype(cx, "--mode '");
    assert!(
        drawn(cx, "templates-flags-error"),
        "the words error is shown"
    );
    assert_eq!(flags_text(cx), "--mode '", "the text stays as typed");
    click(cx, "templates-save");
    assert!(saves(&mut helm).is_empty(), "nothing was saved");
    assert!(
        painted(cx).contains("Custom permissions need permission flags"),
        "{}",
        painted(cx)
    );

    click(cx, "templates-flags");
    retype(cx, "--mode \"edited template words\"");
    click(cx, "templates-save");
    let (id, body) = one(&mut helm, Method::Put, "/api/templates/one");
    assert_eq!(
        body["permission_flags"],
        json!(["--mode", "edited template words"])
    );
    // The helm pushes the stored template before its reply, as it does for every command.
    let mut stored = custom_templates();
    stored[0].fields.permission_flags = Some(vec!["--mode".into(), "edited template words".into()]);
    push(&mut helm, &stored, Availability::Available, cx);
    helm.reply(id, 200, None);
    settle(cx);
    assert!(
        !painted(cx).contains("Unsaved changes"),
        "the premise: saved"
    );

    click(cx, "template-open-other");
    settle(cx);
    assert_eq!(draft(cx).name, "other", "the premise: other opened");
    assert_eq!(
        flags_text(cx),
        spelled(&["--mode", "second template words"]),
        "the field shows other's words, not the text typed into one's"
    );

    click(cx, "templates-flags");
    retype(cx, "--broken '");
    assert!(
        drawn(cx, "templates-flags-error"),
        "the premise: broken words"
    );
    click(cx, "template-open-one");
    click(cx, "prompt-alternative-0");
    settle(cx);
    assert_eq!(draft(cx).name, "one");
    assert_eq!(
        flags_text(cx),
        spelled(&["--mode", "edited template words"]),
        "one's saved words"
    );
    assert!(!drawn(cx, "templates-flags-error"), "and no error");
}

/// What the open editor's Custom words field holds.
fn flags_text(cx: &mut VisualTestContext) -> String {
    cx.update(|_, cx| {
        let dialog =
            layers::last_opened::<super::dialog::TemplatesDialog>(cx).expect("a dialog is open");
        let dialog = dialog.read(cx);
        dialog
            .editor
            .as_ref()
            .expect("an editor is open")
            .flags_text(cx)
    })
}

/// The old "older template resume_command / name stays read-only without bypassing save refusal" cases: a field shown
/// escaped is read-only, and a save of an unrelated edit must still refuse its raw value, or the editor would write a
/// template the helm refuses, or one whose launch shows characters the field could not. The command's case is
/// `an_escaped_field_keeps_its_raw_value_until_replaced`. Specified: for a command template whose resume command holds
/// a carriage return and line feed, and one whose session name holds an emoji joiner, typing into the escaped field
/// changes nothing, and Save after an added YOLO answer sends nothing and says "A template's resume command" (or
/// "session name") "cannot contain control or invisible formatting characters".
#[gpui::test]
fn read_only_resume_and_session_name_still_refuse_an_unrelated_save(cx: &mut TestAppContext) {
    let raw = |name: &str, fields: TemplateFields| {
        template(
            name,
            TemplateFields {
                kind: Some(LauncherKind::Command),
                command: Some("echo safe".into()),
                ..fields
            },
        )
    };
    let list = vec![
        raw(
            "raw-name",
            TemplateFields {
                name: Some("joined \u{1F469}\u{200D}\u{1F4BB}".into()),
                ..TemplateFields::default()
            },
        ),
        raw(
            "raw-resume",
            TemplateFields {
                resume_command: Some(Some("echo 'first\r\nsecond'".into())),
                ..TemplateFields::default()
            },
        ),
    ];
    let (mut helm, cx) = open_header(cx, &list, None);
    // Two escaped hints and an added row run the editor past the dialog's height; a taller window keeps Save in view.
    cx.simulate_resize(gpui::size(gpui::px(1600.), gpui::px(1600.)));
    settle(cx);
    let cases = [
        (
            "raw-name",
            "templates-session-name",
            "templates-name-escaped",
            "session name",
        ),
        (
            "raw-resume",
            "templates-resume",
            "templates-resume-escaped",
            "resume command",
        ),
    ];
    for (round, (name, input, escaped, label)) in cases.into_iter().enumerate() {
        if round == 0 {
            open_editor(&mut helm, "template-open-raw-name", cx);
        } else {
            // The previous round's added YOLO answer is unsaved: leaving asks, and Discard goes on.
            click(cx, "template-open-raw-resume");
            click(cx, "prompt-alternative-0");
            settle(cx);
        }
        assert_eq!(draft(cx).name, name, "the premise: {name} is open");
        assert!(
            drawn(cx, escaped),
            "the premise: {name}'s field is shown escaped"
        );
        let before = draft(cx).fields;
        click(cx, input);
        settle(cx);
        cx.simulate_input("x");
        settle(cx);
        // Wherever focus is, the stray `x` must reach nothing that would be saved: the fields and the template's own
        // name are as they were.
        assert_eq!(draft(cx).fields, before, "{name}: typing changed nothing");
        assert_eq!(draft(cx).name, name, "{name}: nor the template's name");
        click(cx, "templates-add");
        click(cx, "templates-add-yolo");
        click(cx, "templates-save");
        assert!(saves(&mut helm).is_empty(), "{name}: nothing was saved");
        let expected = format!(
            "A template's {label} cannot contain control or invisible formatting characters"
        );
        assert!(painted(cx).contains(&expected), "{name}: {}", painted(cx));
    }
}

/// The old "unsafe template model and folder stay raw until explicitly replaced" for the folder, and "initial prompt
/// template escapes formatting while preserving raw saved text": an escaped field's raw value must reach the helm
/// unchanged through a save of an unrelated edit, since the editor saves the whole template and an escaped spelling
/// written back would change the folder a launch starts in. A catalog model is offered escaped too, so a suggestion
/// never hides what it would write. Specified: a Codex template whose folder holds U+202E and whose prompt holds
/// U+202E, with a catalog offering `gpt` + zero-width space + `x`, shows both fields escaped and the suggestion as
/// `gpt<U+200B>x`; Save after an added effort reset sends the folder and the prompt byte for byte.
#[gpui::test]
fn escaped_folder_and_prompt_save_raw_and_a_hidden_suggestion_is_escaped(cx: &mut TestAppContext) {
    let list = vec![template(
        "raw-folder",
        TemplateFields {
            kind: Some(LauncherKind::Agent),
            agent: Some(LaunchHarness::Codex),
            // A model field, so the catalog's suggestions are drawn under it.
            model: Some(None),
            destination: Some(farhelm_proto::launcher::TemplateDestination::Folder(
                "/tmp/\u{202E}project".into(),
            )),
            prompt: Some("hidden\u{202E}text".into()),
            ..TemplateFields::default()
        },
    )];
    let (mut helm, cx) = open_header(cx, &list, None);
    cx.simulate_resize(gpui::size(gpui::px(1600.), gpui::px(1600.)));
    settle(cx);
    click(cx, "templates-button");
    click(cx, "template-open-raw-folder");
    settle(cx);
    let (id, _) = one(&mut helm, Method::Get, "/api/launch-catalog");
    helm.reply(
        id,
        200,
        Some(json!([{"id": "gpt\u{200B}x", "harness": "codex", "efforts": ["high"]}])),
    );
    settle(cx);
    assert!(
        drawn(cx, "templates-destination-escaped"),
        "the folder is escaped"
    );
    assert!(
        drawn(cx, "templates-prompt-escaped"),
        "the prompt is escaped"
    );
    assert!(painted(cx).contains("gpt<U+200B>x"), "{}", painted(cx));
    click(cx, "templates-add");
    click(cx, "templates-add-effort");
    click(cx, "templates-save");
    let saved = saves(&mut helm);
    assert_eq!(saved.len(), 1, "{saved:?}");
    assert_eq!(
        saved[0].1["destination"],
        json!({"folder": "/tmp/\u{202E}project"})
    );
    assert_eq!(saved[0].1["prompt"], json!("hidden\u{202E}text"));
}

/// The editor groups the selected agent's older models separately. Its buttons must keep applying the exact ID
/// from that group, so a user can edit an older template without switching it to the current model.
#[gpui::test]
fn the_editor_groups_older_models_for_the_selected_agent(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    cx.simulate_resize(gpui::size(gpui::px(1600.), gpui::px(1300.)));
    settle(cx);
    click(cx, "templates-button");
    click(cx, "template-open-codex-deep");
    settle(cx);
    let (catalog_read, _) = one(&mut helm, Method::Get, "/api/launch-catalog");
    helm.reply(catalog_read, 200, Some(json!([
        {"id":"classic", "family":"runner", "latest":false, "harness":"codex", "efforts":["high"]},
        {"id":"current", "family":"runner", "latest":true, "harness":"codex", "efforts":["high"]},
        {"id":"another-classic", "family":"runner", "latest":false, "harness":"claude", "efforts":["high"]},
    ])));
    settle(cx);
    assert_eq!(draft(cx).fields.agent, Some(LaunchHarness::Codex));
    assert!(!drawn(cx, "templates-suggestion-another-classic"));
    assert!(painted(cx).contains("Older models"));
    let heading = test_support::bounds(cx, "templates-older-models").origin.y;
    assert!(
        test_support::bounds(cx, "templates-suggestion-current")
            .origin
            .y
            < heading
    );
    assert!(
        heading
            < test_support::bounds(cx, "templates-suggestion-classic")
                .origin
                .y
    );

    click(cx, "templates-suggestion-classic");
    assert_eq!(draft(cx).fields.model, Some(Some("classic".into())));
}

/// The editor's quick-launch line tells the user what ⚡ does for the template in front of them. A wrong line would send
/// the user to mark a template that is marked, or one that cannot launch, or promise a launch where the shortcut opens
/// New (R-4FH5Z). What ⚡ does now is judged on the stored template, which the shortcut uses until Save. Specified:
/// with ⚡ on `codex-deep`, its editor says it "starts a session from this saved template"; `webbuilder`'s says it is
/// not marked and how to mark it; an agent template with no agent type says it can't be used yet and what each launch
/// kind needs; once ⚡ is on that one, it says the shortcut opens the session launcher, also after the draft is given
/// an agent type that is not saved yet; and once an agent has given the stored one an agent type, it says that the
/// shortcut starts a session. Removing the mark before the repair is saved must explain why the bolt is disabled.
#[gpui::test]
fn the_quick_launch_line_says_whether_the_template_holds_the_mark(cx: &mut TestAppContext) {
    let mut list = templates();
    list.push(template(
        "no-agent",
        TemplateFields {
            kind: Some(LauncherKind::Agent),
            ..TemplateFields::default()
        },
    ));
    let (mut helm, cx) = open_header(cx, &list, Some("codex-deep"));
    open_editor(&mut helm, "template-open-codex-deep", cx);
    let marked = "starts a session from this saved template";
    let unmarked = "Not marked for quick launch. Click ⚡ in the list to mark it.";
    let ineligible = "Can't be used for quick launch yet. An agent template needs a built-in or registered custom \
                      agent, and a command template needs a command.";
    let shown = painted(cx);
    assert!(
        shown.contains(marked) && !shown.contains(unmarked),
        "{shown}"
    );
    click(cx, "template-open-webbuilder");
    let shown = painted(cx);
    assert!(
        shown.contains(unmarked) && !shown.contains(marked),
        "{shown}"
    );
    click(cx, "template-open-no-agent");
    let shown = painted(cx);
    assert!(
        shown.contains(ineligible) && !shown.contains(unmarked),
        "{shown}"
    );
    push_preferences(&mut helm, Some("no-agent"), &[], cx);
    let incomplete = "Marked for quick launch, but it can't launch on its own.";
    let shown = painted(cx);
    assert!(
        shown.contains(incomplete)
            && shown.contains("opens the session launcher with it applied.")
            && !shown.contains(marked),
        "{shown}"
    );
    click(cx, "templates-add");
    click(cx, "templates-add-agent");
    assert!(
        farhelm_proto::launcher::quick_launch_eligible(&draft(cx).fields),
        "the premise: the draft could launch"
    );
    assert!(painted(cx).contains(incomplete), "{}", painted(cx));
    push_preferences(&mut helm, None, &[], cx);
    let shown = painted(cx);
    assert!(
        shown.contains("Save this template, then click ⚡") && !shown.contains(unmarked),
        "{shown}"
    );
    // The bolt acts on the saved copy. A screen reader must get the
    // same prerequisite when only the unsaved draft can launch.
    let guidance = label(cx, "templates-quick-state").expect("quick launch guidance");
    assert!(guidance.contains("Save this template, then click ⚡"));
    assert!(shown.contains(guidance.as_str()));
    push_preferences(&mut helm, Some("no-agent"), &[], cx);
    let mut completed = list.clone();
    completed.last_mut().unwrap().fields.agent = Some(LaunchHarness::Codex);
    push(&mut helm, &completed, Availability::Available, cx);
    let shown = painted(cx);
    assert!(
        shown.contains(marked) && !shown.contains(incomplete),
        "an agent completed the stored template: {shown}"
    );
}

/// A wrapper prefix that does not parse stays as typed, so a half-typed quote is never lost, and refuses saving rather
/// than being saved as some other prefix. Specified: Farhelm's own placeholder typed as a wrapper prefix stays in the
/// field, Save sends nothing, and the status line gives the reason.
#[gpui::test]
fn a_wrapper_prefix_that_does_not_parse_refuses_save(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "templates-new", cx);
    cx.simulate_input("wrapped");
    settle(cx);
    click(cx, "templates-add");
    click(cx, "templates-add-wrapper");
    click(cx, "templates-wrapper");
    settle(cx);
    cx.simulate_input("env {farhelm_args}");
    settle(cx);
    assert_eq!(
        draft(cx).wrapper_input.as_deref(),
        Some("env {farhelm_args}"),
        "the premise: the text does not parse and is kept as typed"
    );
    click(cx, "templates-save");
    assert!(saves(&mut helm).is_empty(), "nothing was saved");
    // The status line's own node: "Wrapper prefix" is also the name of the field, which is on screen either way.
    assert_eq!(
        label(cx, "templates-editor-status-text").as_deref(),
        Some("Wrapper prefix cannot contain Farhelm placeholders"),
        "the reason is said"
    );
}

// ---- Rename and Duplicate ------------------------------------------------------------------------------------------

/// The helm stores and pushes the preferences holding `marked` as the ⚡ template and `keys` as the number keys.
pub(super) fn push_preferences(
    helm: &mut FakeHelm,
    marked: Option<&str>,
    keys: &[(&str, &str)],
    cx: &mut VisualTestContext,
) {
    let preferences = Preferences {
        quick_launch_template: marked.map(str::to_owned),
        template_shortcuts: keys
            .iter()
            .map(|(key, name)| ((*key).to_owned(), (*name).to_owned()))
            .collect(),
        ..Preferences::default()
    };
    helm.push(CollectionChanges {
        collection: Collection::Preferences,
        meta: test_support::meta(&[PREFERENCES_KEY]),
        upsert: vec![KeyedEntry {
            key: PREFERENCES_KEY.into(),
            value: serde_json::to_value(&preferences).expect("preferences encode"),
        }],
        remove: Vec::new(),
    });
    settle(cx);
}

/// The one command sent since the last call, which must be `method` on `path`: its id and body.
pub(super) fn one(helm: &mut FakeHelm, method: Method, path: &str) -> (u64, Value) {
    let sent = helm.commands();
    assert_eq!(sent.len(), 1, "one command was sent: {sent:?}");
    assert_eq!((sent[0].method, sent[0].path.as_str()), (method, path));
    (sent[0].id, sent[0].body.clone().unwrap_or_default())
}

/// The catalog after a rename with no field edits (R-HQ281).
pub(super) fn renamed() -> Vec<LaunchTemplate> {
    let mut list = templates();
    list[0].name = "codex-deeper".into();
    list
}

/// Model the channel's single catalog change before the reply (R-6XCCZ). A push of the new rows alone
/// would leave the old name in the store and could hide an editor that still acts on it.
pub(super) fn push_replacement(
    helm: &mut FakeHelm,
    old: &str,
    list: &[LaunchTemplate],
    cx: &mut VisualTestContext,
) {
    let state = super::dialog_tests::templates_state(list, Availability::Available);
    helm.push(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: state.entries,
        remove: vec![old.into()],
    });
    settle(cx);
}

/// Even when both shortcuts move, the editor sends the edited fields and both names in just one request
/// (R-TSDZ2, R-ERVXQ, R-NE523, R-HQ281). A second press while busy must do nothing. The reply makes the
/// new name the selected, clean baseline (R-Y3VFW).
#[gpui::test]
fn a_rename_with_both_shortcuts_sends_one_save(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), Some("codex-deep"));
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    push_preferences(
        &mut helm,
        Some("codex-deep"),
        &[("1", "codex-deep"), ("2", "webbuilder")],
        cx,
    );
    open_editor(&mut helm, "template-open-codex-deep", cx);
    click(cx, "templates-suggestion-gpt-6-luna");
    click(cx, "templates-name");
    assert!(name_focused(cx));
    retype(cx, "codex-deeper");
    click(cx, "templates-save");
    let (id, body) = one(&mut helm, Method::Post, "/api/template-rename");
    let mut list = renamed();
    list[0].fields.model = Some(Some("gpt-6-luna".into()));
    assert_eq!(
        body,
        json!({"from": "codex-deep", "to": "codex-deeper", "fields": list[0].fields})
    );
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("templates-save")
    );
    click(cx, "templates-save");
    assert!(
        helm.commands().is_empty(),
        "Save is busy while the rename runs"
    );
    push_replacement(&mut helm, "codex-deep", &list, cx);
    push_preferences(
        &mut helm,
        Some("codex-deeper"),
        &[("1", "codex-deeper"), ("2", "webbuilder")],
        cx,
    );
    helm.reply(id, 200, Some(json!(list[0])));
    settle(cx);
    assert!(helm.commands().is_empty(), "the rename is done");
    let text = painted(cx);
    assert!(!text.contains("Unsaved changes"), "{text}");
    assert!(text.contains("Edit template"), "{text}");
    assert_eq!(pressed(cx, "template-open-codex-deeper"), Some(true));
}

/// Check that a historical slash travels in the body (R-HQ281, R-B39R9) while the editor still refuses a new one
/// (R-G1759).
#[gpui::test]
fn a_stored_name_with_a_slash_is_renamed_away(cx: &mut TestAppContext) {
    let stored = template("web/api", templates()[0].fields.clone());
    let (mut helm, cx) = open_header(cx, std::slice::from_ref(&stored), None);
    open_editor(&mut helm, "template-open-web/api", cx);
    cx.simulate_input("-2");
    settle(cx);
    click(cx, "templates-save");
    assert!(
        painted(cx).contains("A new template name cannot contain / or \\"),
        "{}",
        painted(cx)
    );
    assert!(helm.commands().is_empty());

    click(cx, "templates-name");
    retype(cx, "web-api");
    click(cx, "templates-save");
    let (id, body) = one(&mut helm, Method::Post, "/api/template-rename");
    assert_eq!(
        body,
        json!({"from": "web/api", "to": "web-api", "fields": stored.fields})
    );
    let new = template("web-api", stored.fields);
    push_replacement(&mut helm, "web/api", std::slice::from_ref(&new), cx);
    helm.reply(id, 200, Some(json!(new)));
    settle(cx);
    assert!(helm.commands().is_empty());
    assert_eq!(pressed(cx, "template-open-web-api"), Some(true));
}

/// A name taken after the local check keeps the original association. A source removed in flight leaves
/// a new draft (R-Y3VFW). Only the user's next Save can try again. The editor's refusal must not replace
/// the list's separate message about an earlier shortcut edit.
#[gpui::test]
fn a_refused_rename_keeps_the_draft_and_the_list_refusal(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    click(cx, "template-key-webbuilder");
    click(cx, "templates-key-5-item");
    let (id, _) = one(&mut helm, Method::Put, "/api/preferences");
    helm.reply(id, 503, Some(json!("key save failed")));
    settle(cx);
    let refusal =
        label(cx, "templates-write-refused").expect("the list reported its failed key write");
    assert!(refusal.contains("key save failed"), "{refusal}");

    click(cx, "templates-suggestion-gpt-6-luna");
    for (name, status, message, previous) in [
        (
            "codex-deeper",
            409,
            "Another template already uses that name.",
            Some("codex-deep"),
        ),
        (
            "codex-other",
            404,
            "The original template no longer exists.",
            None,
        ),
    ] {
        click(cx, "templates-name");
        assert!(name_focused(cx));
        retype(cx, name);
        let edited = draft(cx);
        assert_eq!(edited.name, name);
        assert_eq!(edited.fields.model, Some(Some("gpt-6-luna".into())));
        click(cx, "templates-save");
        let (id, body) = one(&mut helm, Method::Post, "/api/template-rename");
        assert_eq!(
            body,
            json!({"from": "codex-deep", "to": name, "fields": edited.fields})
        );

        // Deliver the competing edit first so the next Save sees the changed catalog (R-6XCCZ).
        if status == 409 {
            let mut list = renamed();
            list.insert(0, templates().remove(0));
            push(&mut helm, &list, Availability::Available, cx);
        } else {
            push_replacement(&mut helm, "codex-deep", &renamed(), cx);
        }
        helm.reply(id, status, Some(json!(message)));
        settle(cx);
        let status = label(cx, "templates-editor-status-text").expect("editor refusal");
        assert!(status.contains(message), "{status}");
        assert_eq!(
            label(cx, "templates-write-refused").as_deref(),
            Some(refusal.as_str())
        );
        assert_eq!(draft(cx), edited);
        assert!(painted(cx).contains("Unsaved changes"));
        cx.update(|_, cx| {
            let dialog = layers::last_opened::<super::dialog::TemplatesDialog>(cx).unwrap();
            assert_eq!(
                dialog.read(cx).editor.as_ref().unwrap().previous(),
                previous
            );
        });
        assert!(helm.commands().is_empty(), "no automatic retry");
    }

    click(cx, "templates-name");
    assert!(name_focused(cx));
    retype(cx, "codex-final");
    click(cx, "templates-save");
    let (_, body) = one(&mut helm, Method::Put, "/api/templates/codex-final");
    assert_eq!(body, json!(draft(cx).fields));
}

/// The editor needs only the template catalog for a rename (R-HQ281). An unavailable preferences snapshot must
/// neither prevent the rename nor cause the editor to write a stale map after it.
#[gpui::test]
fn a_rename_succeeds_without_readable_preferences(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), Some("codex-deep"));
    open_editor(&mut helm, "template-open-codex-deep", cx);
    helm.push(CollectionChanges {
        collection: Collection::Preferences,
        meta: CollectionMeta {
            availability: Availability::Unavailable {
                error: "database is locked".into(),
            },
            ..test_support::meta(&[PREFERENCES_KEY])
        },
        upsert: Vec::new(),
        remove: Vec::new(),
    });
    settle(cx);
    cx.update(|_, cx| {
        assert!(matches!(
            super::shortcuts::Bindings::read(cx),
            Err(super::shortcuts::Unread::Unavailable(_))
        ))
    });
    assert!(name_focused(cx));
    retype(cx, "codex-deeper");
    click(cx, "templates-save");
    let (id, _) = one(&mut helm, Method::Post, "/api/template-rename");
    push_replacement(&mut helm, "codex-deep", &renamed(), cx);
    helm.reply(id, 200, Some(json!(renamed()[0])));
    settle(cx);
    assert!(helm.commands().is_empty());
    assert!(!painted(cx).contains("Unsaved changes"));
    assert_eq!(pressed(cx, "template-open-codex-deeper"), Some(true));
}

/// When another writer already deleted the original, a rename could only fail. Save the draft as a
/// new template after checking the name, so the user can still keep their edits (R-Y3VFW).
#[gpui::test]
fn a_missing_source_before_save_creates_the_new_template(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    assert!(name_focused(cx));
    retype(cx, "codex-deeper");
    push_replacement(&mut helm, "codex-deep", &templates()[1..], cx);
    assert!(!drawn(cx, "template-open-codex-deep"));
    assert!(painted(cx).contains("New template"));
    assert!(!drawn(cx, "templates-duplicate"));
    assert!(!drawn(cx, "templates-delete"));
    click(cx, "templates-save");
    let (id, body) = one(&mut helm, Method::Put, "/api/templates/codex-deeper");
    assert_eq!(body, json!(templates()[0].fields));
    push(&mut helm, &renamed(), Availability::Available, cx);
    helm.reply(id, 200, Some(json!(renamed()[0])));
    settle(cx);
    assert!(helm.commands().is_empty());
    assert!(!painted(cx).contains("Unsaved changes"));
    assert_eq!(pressed(cx, "template-open-codex-deeper"), Some(true));
}

/// Check the warning state used by the name input before pressing Save, independently of the refusal line.
fn name_invalid(cx: &mut VisualTestContext) -> bool {
    cx.update(|_, cx| {
        let dialog = layers::last_opened::<super::dialog::TemplatesDialog>(cx).unwrap();
        dialog.read(cx).editor.as_ref().unwrap().name_invalid(cx)
    })
}

/// A historical slash is legal only on the stored template. Detaching while typing must warn without
/// stealing focus or replacing the user's text, and correcting the name clears the warning (R-WNTDZ).
#[gpui::test]
fn losing_a_historical_name_marks_the_focused_input(cx: &mut TestAppContext) {
    let stored = template("web/api", templates()[0].fields.clone());
    let (mut helm, cx) = open_header(cx, &[stored], None);
    open_editor(&mut helm, "template-open-web/api", cx);
    assert!(!name_invalid(cx));
    assert!(name_focused(cx));
    push_replacement(&mut helm, "web/api", &[], cx);
    assert!(name_invalid(cx));
    assert!(name_focused(cx));
    assert_eq!(draft(cx).name, "web/api");
    retype(cx, "web-api");
    assert!(!name_invalid(cx));
    assert!(helm.commands().is_empty());
}

/// A replacement can have exactly the same fields. Even then a rename would steal its shortcuts (R-Y3VFW).
#[gpui::test]
fn footer_save_leaves_a_recreated_template_alone(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), Some("codex-deep"));
    open_editor(&mut helm, "template-open-codex-deep", cx);
    retype(cx, "codex-deeper");
    push_replacement(&mut helm, "codex-deep", &templates()[1..], cx);
    push(&mut helm, &templates(), Availability::Available, cx);
    assert_ne!(pressed(cx, "template-open-codex-deep"), Some(true));
    click(cx, "templates-save");
    one(&mut helm, Method::Put, "/api/templates/codex-deeper");
}

/// Losing the source makes even an untouched draft savable. Its old name now has to pass the same
/// collision check as a new template, but losing the source alone is no reason to ask before leaving.
#[gpui::test]
fn detached_clean_draft_cannot_overwrite_its_replacement(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    push_replacement(&mut helm, "codex-deep", &templates()[1..], cx);
    assert!(painted(cx).contains("Unsaved changes"));
    assert_eq!(
        label(cx, "templates-editor-title").as_deref(),
        Some("New template")
    );
    assert_eq!(
        label(cx, "templates-unsaved").as_deref(),
        Some("Unsaved changes")
    );
    assert!(!name_invalid(cx));
    push(&mut helm, &templates(), Availability::Available, cx);
    assert!(name_invalid(cx));
    assert!(name_focused(cx));
    click(cx, "templates-save");
    assert!(painted(cx).contains("already exists"));
    assert!(helm.commands().is_empty());
    click(cx, "template-open-webbuilder");
    assert_eq!(draft(cx).name, "webbuilder");
}

/// An unreadable collection with an empty order is no evidence of deletion. A later rename must
/// still move the original template and its shortcuts.
#[gpui::test]
fn failed_read_keeps_the_rename_source(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    retype(cx, "codex-deeper");
    let state = super::dialog_tests::templates_state(
        &[],
        Availability::Unavailable {
            error: "locked".into(),
        },
    );
    helm.push(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: vec![],
        remove: vec!["codex-deep".into()],
    });
    settle(cx);
    assert!(drawn(cx, "templates-duplicate"));
    push(&mut helm, &templates(), Availability::Available, cx);
    click(cx, "templates-save");
    one(&mut helm, Method::Post, "/api/template-rename");
}

/// A refusal proves the missing source was not removed by our rename. Remember that absence through
/// recreation, even though the catalog looks unchanged when the reply arrives.
#[gpui::test]
fn refused_rename_remembers_an_intervening_deletion(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    retype(cx, "codex-deeper");
    click(cx, "templates-save");
    let (id, _) = one(&mut helm, Method::Post, "/api/template-rename");
    push_replacement(&mut helm, "codex-deep", &templates()[1..], cx);
    push(&mut helm, &templates(), Availability::Available, cx);
    helm.reply(id, 409, Some(json!("Rename refused")));
    settle(cx);
    assert!(!drawn(cx, "templates-delete"));
    click(cx, "templates-save");
    one(&mut helm, Method::Put, "/api/templates/codex-deeper");
}

/// R-F39RC: "Duplicate opens an unsaved copy named `<name>-copy`, then `<name>-copy-2` and so on", counting up "until a
/// free name is found". The copy is of the saved template, not of edits the user has not saved (the old dialog copied
/// its baseline), and it is a new template that needs Save. Specified: with `codex-deep-copy` taken and an unsaved
/// model edit, Duplicate, once the edit is discarded, opens a new template named `codex-deep-copy-2` holding the stored
/// model, unsaved, with focus on its name and no Duplicate of its own; its Save writes it under that name.
#[gpui::test]
fn duplicate_opens_an_unsaved_copy_of_the_saved_template(cx: &mut TestAppContext) {
    let mut list = templates();
    let mut taken = list[0].clone();
    taken.name = "codex-deep-copy".into();
    list.insert(1, taken);
    let (mut helm, cx) = open_header(cx, &list, None);
    open_editor(&mut helm, "template-open-codex-deep", cx);
    click(cx, "templates-suggestion-gpt-6-luna");
    assert!(
        painted(cx).contains("Unsaved changes"),
        "the premise: an unsaved edit"
    );
    click(cx, "templates-duplicate");
    click(cx, "prompt-alternative-0");
    settle(cx);
    let copy = draft(cx);
    assert_eq!(copy.name, "codex-deep-copy-2");
    assert_eq!(copy.fields.model, Some(Some("gpt-6.1-sol".into())));
    let text = painted(cx);
    assert!(text.contains("New template"), "{text}");
    assert!(text.contains("Unsaved changes"), "{text}");
    assert!(name_focused(cx));
    assert!(
        !drawn(cx, "templates-duplicate"),
        "a new template has no Duplicate"
    );
    assert!(helm.commands().is_empty(), "Duplicate sends nothing");
    click(cx, "templates-save");
    one(&mut helm, Method::Put, "/api/templates/codex-deep-copy-2");
}

/// What the open editor's input `which` shows.
fn input_text(cx: &mut VisualTestContext, which: super::editor::Text) -> String {
    cx.update(|_, cx| {
        let dialog =
            layers::last_opened::<super::dialog::TemplatesDialog>(cx).expect("a dialog is open");
        let dialog = dialog.read(cx);
        dialog
            .editor
            .as_ref()
            .expect("an editor is open")
            .input_text(which, cx)
    })
}

/// Whether the open editor's input `which` holds focus: the premise of any test that types into one, since typing that
/// went nowhere also changes nothing.
fn input_focused(cx: &mut VisualTestContext, which: super::editor::Text) -> bool {
    cx.update(|window, cx| {
        let dialog =
            layers::last_opened::<super::dialog::TemplatesDialog>(cx).expect("a dialog is open");
        let dialog = dialog.read(cx);
        let editor = dialog.editor.as_ref().expect("an editor is open");
        editor.input_focused(which, window, cx)
    })
}

/// A selector that belongs to no emoji draws as nothing, so an input showing it raw would hide it from the person
/// reviewing a template an agent wrote (R-07RYQ, R-FFS9P). Unlike a zero-width space, a save accepts it (R-MHSFN), so
/// the raw value has to survive the save instead of being refused.
///
/// Specified: for a template named `ship` + U+FE0F whose command is `make` + U+FE0F + ` dev`, both inputs show
/// `<U+FE0F>` with their hints and take no typing, and Save after an added YOLO row, which starts at no, writes the command
/// byte for byte under the raw name.
#[gpui::test]
fn a_hidden_selector_is_shown_escaped_and_saved_raw(cx: &mut TestAppContext) {
    use super::editor::Text;
    use super::fields::Field;
    let list = vec![template(
        "ship\u{FE0F}",
        TemplateFields {
            kind: Some(LauncherKind::Command),
            command: Some("make\u{FE0F} dev".into()),
            ..TemplateFields::default()
        },
    )];
    let (mut helm, cx) = open_header(cx, &list, None);
    // Two escaped hints and an added row run the editor past the dialog's height; a taller window keeps Save in view.
    cx.simulate_resize(gpui::size(gpui::px(1600.), gpui::px(1600.)));
    settle(cx);
    open_editor(&mut helm, "template-open-ship\u{FE0F}", cx);
    assert_eq!(input_text(cx, Text::TemplateName), "ship<U+FE0F>");
    assert_eq!(
        input_text(cx, Text::Field(Field::Command)),
        "make<U+FE0F> dev"
    );
    assert!(
        painted(cx)
            .contains("This name contains hidden formatting characters, shown as escape codes."),
        "{}",
        painted(cx)
    );
    assert!(drawn(cx, "templates-command-escaped"), "the command's hint");

    let before = draft(cx);
    for (input, which) in [
        ("templates-name", Text::TemplateName),
        ("templates-command", Text::Field(Field::Command)),
    ] {
        click(cx, input);
        settle(cx);
        assert!(
            input_focused(cx, which),
            "premise: {input} takes what is typed"
        );
        cx.simulate_input("x");
        settle(cx);
        assert_eq!(draft(cx), before, "{input}: typing changed nothing");
    }

    click(cx, "templates-add");
    click(cx, "templates-add-yolo");
    click(cx, "templates-save");
    let path = ApiPath::api(&["templates", "ship\u{FE0F}"]).expect("a path");
    assert_eq!(
        saves(&mut helm),
        vec![(
            path.as_str().to_owned(),
            json!({"kind": "command", "command": "make\u{FE0F} dev", "yolo": false})
        )]
    );
}

/// "❤️" is a heart and an emoji selector, and the user sees the whole of it: treating that selector as hidden would
/// lock every template with an ordinary emoji in it and litter it with escape codes.
///
/// Specified: a template whose name and command hold "❤️" shows both as they are, with no hint that anything is
/// escaped, and a new command typed over the old one reaches the draft.
#[gpui::test]
fn an_emoji_with_its_own_selector_stays_editable(cx: &mut TestAppContext) {
    use super::editor::Text;
    use super::fields::Field;
    let list = vec![template(
        "ship-\u{2764}\u{FE0F}",
        TemplateFields {
            kind: Some(LauncherKind::Command),
            command: Some("echo \u{2764}\u{FE0F}".into()),
            ..TemplateFields::default()
        },
    )];
    let (mut helm, cx) = open_header(cx, &list, None);
    open_editor(&mut helm, "template-open-ship-\u{2764}\u{FE0F}", cx);
    assert_eq!(input_text(cx, Text::TemplateName), "ship-\u{2764}\u{FE0F}");
    assert_eq!(
        input_text(cx, Text::Field(Field::Command)),
        "echo \u{2764}\u{FE0F}"
    );
    assert!(!drawn(cx, "templates-name-escaped"));
    assert!(!drawn(cx, "templates-command-escaped"));
    click(cx, "templates-command");
    retype(cx, "make dev");
    assert_eq!(draft(cx).fields.command.as_deref(), Some("make dev"));
}

// ---- Hidden characters in text the user edits -----------------------------------------------------------------------

/// Paste `text` into the focused field, as this app's own copy.
fn paste(cx: &mut VisualTestContext, text: &str) {
    cx.update(|window, cx| {
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.into()));
        window.dispatch_action(EditCommand::Paste.action(), cx);
    });
    settle(cx);
}

/// Click the input drawn under `id` and check that it took focus, so that what a test types next goes there.
fn focus_input(cx: &mut VisualTestContext, id: &'static str, which: super::editor::Text) {
    click(cx, id);
    settle(cx);
    assert!(input_focused(cx, which), "the premise: {id} took focus");
}

/// Open a new template named `name` in a window tall enough that Save stays in view under several fields, and add
/// `fields` by their ids in the Add field menu.
fn open_new_with(
    helm: &mut FakeHelm,
    name: &str,
    fields: &[&'static str],
    cx: &mut VisualTestContext,
) {
    cx.simulate_resize(gpui::size(gpui::px(1600.), gpui::px(1600.)));
    settle(cx);
    open_editor(helm, "templates-new", cx);
    paste(cx, name);
    for field in fields {
        click(cx, "templates-add");
        click(cx, field);
        settle(cx);
    }
}

/// Choose Custom approvals, whose words box then shows. No agent type is set: the reset and all six approvals make a
/// select, and Custom is its fourth option.
fn choose_custom(cx: &mut VisualTestContext) {
    click(cx, "templates-permissions");
    click(cx, "templates-permissions-option-3");
    settle(cx);
}

/// Drive a field through the same Edit menu actions as the desktop. Each action needs to reach the
/// field in question, including after an Undo that restores the loaded value.
fn edit_command(cx: &mut VisualTestContext, which: super::editor::Text, command: EditCommand) {
    assert!(input_focused(cx, which), "{which:?} lost focus");
    cx.update(|window, cx| window.dispatch_action(command.action(), cx));
    settle(cx);
}

/// A paste over a selection must take one Undo and leave the earlier edit undoable. Compare the
/// drafts too, since two different raw values can look identical. Leave the paste redone for Save.
fn paste_over_edit(
    cx: &mut VisualTestContext,
    id: &'static str,
    which: super::editor::Text,
    pasted: &str,
    shown: &str,
) {
    focus_input(cx, id, which);
    let initial = (input_text(cx, which), draft(cx));
    // Kit groups typing after a selection replacement separately. A single key makes
    // the prior edit one step whether the box started empty or already held text.
    retype(cx, "p");
    assert_eq!(input_text(cx, which), "p", "{id}");
    let prior = draft(cx);
    assert_ne!(prior, initial.1, "{id}: the prior edit reached the draft");
    test_support::select_all_text(cx);
    paste(cx, pasted);
    assert_eq!(input_text(cx, which), shown, "{id}: immediate spelling");
    let after = draft(cx);
    edit_command(cx, which, EditCommand::Undo);
    assert_eq!(input_text(cx, which), "p", "{id}");
    assert_eq!(draft(cx), prior, "{id}: undo the paste");
    edit_command(cx, which, EditCommand::Undo);
    assert_eq!(
        (input_text(cx, which), draft(cx)),
        initial,
        "{id}: undo the prior edit"
    );
    edit_command(cx, which, EditCommand::Redo);
    assert_eq!(draft(cx), prior, "{id}: redo the prior edit");
    edit_command(cx, which, EditCommand::Redo);
    assert_eq!(input_text(cx, which), shown, "{id}");
    assert_eq!(draft(cx), after, "{id}: redo the paste");
}

/// Why this matters: a hidden character pasted into a template field used to stay invisible until the template was
/// opened again, so the user saved something the screen did not show (R-FFS9P, R-07RYQ).
///
/// Specified, for the name, the message, the wrapper prefix and the Custom flags of a new template: a pasted text with
/// a zero-width space shows it as `<U+200B>` at once, the field has no read-only hint, and "x" typed next lands behind
/// the paste. Save sends every value with the raw character. The fields show their codes while the save is out and take
/// typing again after it. Reopening the same template locks its saved prompt.
#[gpui::test]
fn a_hidden_character_pasted_into_a_field_shows_at_once_and_saves_raw(cx: &mut TestAppContext) {
    use super::editor::Text;
    use super::fields::Field;
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_new_with(
        &mut helm,
        "draft",
        &[
            "templates-add-prompt",
            "templates-add-wrapper",
            "templates-add-permissions",
        ],
        cx,
    );
    choose_custom(cx);
    let fields = [
        (
            "templates-name",
            Text::TemplateName,
            "na\u{200B}me",
            "na<U+200B>mex",
        ),
        (
            "templates-prompt",
            Text::Field(Field::Prompt),
            "do\r\n\u{200B}it",
            "do\n<U+200B>itx",
        ),
        (
            "templates-wrapper",
            Text::Field(Field::Wrapper),
            "env\u{200B} --",
            "env<U+200B> --x",
        ),
        (
            "templates-flags",
            Text::Flags,
            "--a\u{200B} b",
            "--a<U+200B> bx",
        ),
    ];
    for (id, which, pasted, shown) in fields {
        paste_over_edit(cx, id, which, pasted, shown.strip_suffix('x').unwrap());
        cx.simulate_input("x");
        settle(cx);
        assert_eq!(input_text(cx, which), shown, "{id}: it stays editable");
    }
    for hint in [
        "templates-name-escaped",
        "templates-prompt-escaped",
        "templates-wrapper-escaped",
        "templates-permissions-escaped",
    ] {
        assert!(!drawn(cx, hint), "{hint}: nothing is read-only");
    }

    click(cx, "templates-save");
    let path = ApiPath::api(&["templates", "na\u{200B}mex"]).expect("a path");
    let (id, body) = one(&mut helm, Method::Put, path.as_str());
    assert_eq!(
        body,
        json!({
            "kind": "agent",
            "prompt": "do\n\u{200B}itx",
            "wrapper_prefix": ["env\u{200B}", "--x"],
            "permissions": "custom",
            "permission_flags": ["--a\u{200B}", "bx"],
        })
    );
    for (field, which, _, shown) in fields {
        assert_eq!(input_text(cx, which), shown, "{field}: while saving");
    }
    let mut stored = templates();
    stored.push(template(
        "na\u{200B}mex",
        serde_json::from_value(body).expect("the fields decode"),
    ));
    push(&mut helm, &stored, Availability::Available, cx);
    helm.reply(id, 200, None);
    settle(cx);
    focus_input(cx, "templates-prompt", Text::Field(Field::Prompt));
    keys(
        cx,
        if cfg!(target_os = "macos") {
            "cmd-down"
        } else {
            "ctrl-end"
        },
    );
    cx.simulate_input("y");
    settle(cx);
    assert_eq!(
        draft(cx).fields.prompt.as_deref(),
        Some("do\n\u{200B}itxy"),
        "the saved message still takes typing"
    );
    click(cx, "template-open-kindless");
    click(cx, "prompt-alternative-0"); // Discard the extra "y".
    assert_eq!(draft(cx).name, "kindless");
    click(cx, "template-open-na\u{200B}mex");
    assert_eq!(draft(cx).name, "na\u{200B}mex");
    assert!(
        drawn(cx, "templates-prompt-escaped"),
        "reopening loads the same prompt afresh"
    );
    focus_input(cx, "templates-prompt", Text::Field(Field::Prompt));
    cx.simulate_input("z");
    settle(cx);
    assert_eq!(draft(cx).fields.prompt.as_deref(), Some("do\n\u{200B}itx"));
}

/// Legacy templates can hold an empty model and a single wrapper word with a space in it.
/// Re-parsing those boxes on Undo would silently change both choices. Even an unrelated sync
/// must leave Redo intact when the boxes once again show what was loaded.
#[gpui::test]
fn undo_keeps_a_stored_empty_model_and_wrapper_word_boundaries(cx: &mut TestAppContext) {
    use super::editor::Text;
    use super::fields::Field;
    let fields = TemplateFields {
        kind: Some(LauncherKind::Agent),
        model: Some(Some(String::new())),
        wrapper_prefix: Some(Some(vec!["env".into(), "a b".into()])),
        ..TemplateFields::default()
    };
    let (mut helm, cx) = open_header(cx, &[template("old", fields.clone())], None);
    open_editor(&mut helm, "template-open-old", cx);
    for (id, field, initial) in [
        ("templates-model", Field::Model, ""),
        ("templates-wrapper", Field::Wrapper, "env a b"),
    ] {
        let which = Text::Field(field);
        focus_input(cx, id, which);
        assert_eq!(input_text(cx, which), initial);
        test_support::select_all_text(cx);
        paste(cx, "new\u{200B}");
        assert_eq!(input_text(cx, which), "new<U+200B>");
        edit_command(cx, which, EditCommand::Undo);
        assert_eq!(draft(cx).fields, fields);
        click(cx, "templates-add");
        click(cx, "templates-add-effort");
        assert_eq!(draft(cx).fields.effort, Some(None));
        click(cx, "templates-remove-effort");
        focus_input(cx, id, which);
        edit_command(cx, which, EditCommand::Redo);
        assert_eq!(input_text(cx, which), "new<U+200B>");
        edit_command(cx, which, EditCommand::Undo);
        assert_eq!(draft(cx).fields, fields);
    }
}

/// The narrower save checks let a stray selector through in a session name. Spelling it in the
/// editor must preserve both the raw write and Undo, just as in the model and folder.
#[gpui::test]
fn model_folder_and_session_name_save_the_redone_paste(cx: &mut TestAppContext) {
    use super::editor::Text;
    use super::fields::Field;
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_new_with(
        &mut helm,
        "fields",
        &[
            "templates-add-model",
            "templates-add-destination",
            "templates-add-name",
        ],
        cx,
    );
    paste_over_edit(
        cx,
        "templates-model",
        Text::Field(Field::Model),
        "g\u{200B}pt",
        "g<U+200B>pt",
    );
    paste_over_edit(
        cx,
        "templates-destination",
        Text::Field(Field::Destination),
        "/dir\u{200B}",
        "/dir<U+200B>",
    );
    paste_over_edit(
        cx,
        "templates-session-name",
        Text::Field(Field::Name),
        "a\u{FE0F}",
        "a<U+FE0F>",
    );
    click(cx, "templates-save");
    let (_, body) = one(&mut helm, Method::Put, "/api/templates/fields");
    assert_eq!(body["model"], json!("g\u{200B}pt"));
    assert_eq!(body["destination"], json!({"folder": "/dir\u{200B}"}));
    assert_eq!(body["name"], json!("a\u{FE0F}"));
}

/// Both commands must keep the raw selector after a round trip through Undo and Redo.
/// A literal code here would reach Bash as a redirection. The resume command also has to
/// return to a stored empty string on the second Undo, distinct from an explicit reset.
#[gpui::test]
fn both_commands_save_the_redone_paste(cx: &mut TestAppContext) {
    use super::editor::Text;
    use super::fields::Field;
    let list = [template(
        "webbuilder",
        TemplateFields {
            kind: Some(LauncherKind::Command),
            command: Some("make dev".into()),
            resume_command: Some(Some(String::new())),
            ..TemplateFields::default()
        },
    )];
    let (mut helm, cx) = open_header(cx, &list, None);
    open_editor(&mut helm, "template-open-webbuilder", cx);
    paste_over_edit(
        cx,
        "templates-command",
        Text::Field(Field::Command),
        "run\u{FE0F}",
        "run<U+FE0F>",
    );
    paste_over_edit(
        cx,
        "templates-resume",
        Text::Field(Field::Resume),
        "again\u{FE0F}",
        "again<U+FE0F>",
    );
    click(cx, "templates-save");
    let (_, body) = one(&mut helm, Method::Put, "/api/templates/webbuilder");
    assert_eq!(body["command"], json!("run\u{FE0F}"));
    assert_eq!(body["resume_command"], json!("again\u{FE0F}"));
}

/// The repository input shares a box with Folder but has its own grammar. Undo must leave it in
/// repository mode. After Redo, validation must see the raw character and the refusal must
/// spell it out the same way as the input does.
#[gpui::test]
fn repository_still_refuses_a_redone_hidden_character(cx: &mut TestAppContext) {
    use super::editor::Text;
    use super::fields::Field;
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_new_with(&mut helm, "repo", &["templates-add-destination"], cx);
    click(cx, "templates-destination-type-Managed checkout");
    assert_eq!(
        draft(cx).fields.destination,
        Some(TemplateDestination::Github(String::new()))
    );
    paste_over_edit(
        cx,
        "templates-destination",
        Text::Field(Field::Destination),
        "acme/pro\u{3164}ject",
        "acme/pro<U+3164>ject",
    );
    assert_eq!(
        draft(cx).fields.destination,
        Some(TemplateDestination::Github("acme/pro\u{3164}ject".into()))
    );
    click(cx, "templates-save");
    assert!(saves(&mut helm).is_empty());
    assert!(
        painted(cx).contains("Destination: \"acme/pro<U+3164>ject\" is not a GitHub repository"),
        "{}",
        painted(cx)
    );
}

/// Why this matters: flags and a wrapper prefix with a quote still open have no words yet, so the draft has no value to
/// show codes from. The hidden character must show then too, and closing the quote must not turn its code into text
/// (R-FFS9P, R-9C8NF).
///
/// Specified, for the Custom flags and for the wrapper prefix: a paste of `run 'a` + zero-width space shows
/// `run 'a<U+200B>`, and Save is refused with nothing sent; once `'` is typed, Save sends the word with the raw
/// character.
#[gpui::test]
fn an_open_quote_shows_its_hidden_character_and_saves_raw_once_closed(cx: &mut TestAppContext) {
    use super::editor::Text;
    use super::fields::Field;
    for (add, id, which, (key, word)) in [
        (
            "templates-add-permissions",
            "templates-flags",
            Text::Flags,
            ("permission_flags", "a\u{200B}"),
        ),
        (
            "templates-add-wrapper",
            "templates-wrapper",
            Text::Field(Field::Wrapper),
            // A prefix is shell text, so its words keep their quotes.
            ("wrapper_prefix", "'a\u{200B}'"),
        ),
    ] {
        let (mut helm, cx) = open_header(cx, &templates(), None);
        open_new_with(&mut helm, "quoted", &[add], cx);
        if which == Text::Flags {
            choose_custom(cx);
        }
        focus_input(cx, id, which);
        paste(cx, "run 'a\u{200B}");
        assert_eq!(input_text(cx, which), "run 'a<U+200B>", "{id}");
        click(cx, "templates-save");
        assert!(saves(&mut helm).is_empty(), "{id}: the quote is open");
        assert_eq!(
            input_text(cx, which),
            "run 'a<U+200B>",
            "{id}: a refused save leaves the text"
        );

        focus_input(cx, id, which);
        keys(cx, "end");
        cx.simulate_input("'");
        settle(cx);
        click(cx, "templates-save");
        let (_, body) = one(&mut helm, Method::Put, "/api/templates/quoted");
        assert_eq!(body[key], json!(["run", word]), "{id}");
    }
}

/// Why this matters: a session name with a hidden character is still refused at save (R-MHSFN), and the user can now
/// see it and take it out without removing the field (R-FFS9P).
///
/// Specified: a pasted session name `re` + zero-width space shows `re<U+200B>`, and Save sends nothing and gives the
/// reason; with the code deleted, Save sends `re`.
#[gpui::test]
fn a_refused_hidden_character_in_a_session_name_can_be_deleted(cx: &mut TestAppContext) {
    use super::editor::Text;
    use super::fields::Field;
    let (mut helm, cx) = open_header(cx, &templates(), None);
    open_new_with(&mut helm, "named", &["templates-add-name"], cx);
    let name = Text::Field(Field::Name);
    focus_input(cx, "templates-session-name", name);
    paste(cx, "re\u{200B}");
    assert_eq!(input_text(cx, name), "re<U+200B>");
    click(cx, "templates-save");
    assert!(saves(&mut helm).is_empty(), "nothing was saved");
    assert!(
        painted(cx).contains("A template's session name cannot contain"),
        "{}",
        painted(cx)
    );

    focus_input(cx, "templates-session-name", name);
    keys(cx, "end");
    for _ in "<U+200B>".chars() {
        keys(cx, "backspace");
    }
    assert_eq!(input_text(cx, name), "re", "the premise: the code is gone");
    click(cx, "templates-save");
    let (_, body) = one(&mut helm, Method::Put, "/api/templates/named");
    assert_eq!(body["name"], json!("re"));
}

/// Why this matters: a stored message may mention `<U+200B>` as ordinary text. Nobody's edit may change it, and an edit
/// reads it as the character, wherever in the message the edit is (R-YQCPT, the maintainer's answer to
/// `typed-code-in-message`).
///
/// Specified: with such a message stored, a save after an added effort reset sends the text as it was; after "x" is
/// typed at the end of the message, Save sends the zero-width space.
#[gpui::test]
fn a_code_stored_as_text_becomes_its_character_only_when_its_field_is_edited(
    cx: &mut TestAppContext,
) {
    use super::editor::Text;
    use super::fields::Field;
    let list = vec![template(
        "literal",
        TemplateFields {
            kind: Some(LauncherKind::Agent),
            prompt: Some("see <U+200B> here".into()),
            ..TemplateFields::default()
        },
    )];
    let (mut helm, cx) = open_header(cx, &list, None);
    cx.simulate_resize(gpui::size(gpui::px(1600.), gpui::px(1600.)));
    settle(cx);
    open_editor(&mut helm, "template-open-literal", cx);
    click(cx, "templates-add");
    click(cx, "templates-add-effort");
    click(cx, "templates-save");
    let (id, body) = one(&mut helm, Method::Put, "/api/templates/literal");
    assert_eq!(
        body["prompt"],
        json!("see <U+200B> here"),
        "nobody edited it"
    );
    let stored = vec![template(
        "literal",
        serde_json::from_value(body).expect("the fields decode"),
    )];
    push(&mut helm, &stored, Availability::Available, cx);
    helm.reply(id, 200, None);
    settle(cx);

    focus_input(cx, "templates-prompt", Text::Field(Field::Prompt));
    keys(cx, "end");
    cx.simulate_input("x");
    settle(cx);
    click(cx, "templates-save");
    let (_, body) = one(&mut helm, Method::Put, "/api/templates/literal");
    assert_eq!(body["prompt"], json!("see \u{200B} herex"));
}

/// A paste can change the meaning of both the selected code and the one outside the selection
/// without changing the display. Undo must restore the whole literal prompt and its clean baseline.
#[gpui::test]
fn undo_restores_literal_codes_even_when_the_prompt_looks_identical(cx: &mut TestAppContext) {
    use super::editor::Text;
    use super::fields::Field;
    let literal = "<U+200D> and <U+200B>";
    let list = [template(
        "literal",
        TemplateFields {
            kind: Some(LauncherKind::Agent),
            prompt: Some(literal.into()),
            ..TemplateFields::default()
        },
    )];
    let (mut helm, cx) = open_header(cx, &list, None);
    open_editor(&mut helm, "template-open-literal", cx);
    let prompt = Text::Field(Field::Prompt);
    focus_input(cx, "templates-prompt", prompt);
    assert_eq!(draft(cx).fields.prompt.as_deref(), Some(literal));
    keys(cx, "end");
    for _ in "<U+200B>".chars() {
        keys(cx, "shift-left");
    }
    edit_command(cx, prompt, EditCommand::Copy);
    assert_eq!(
        cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()))
            .as_deref(),
        Some("<U+200B>")
    );
    paste(cx, "\u{200B}");
    assert_eq!(input_text(cx, prompt), literal);
    assert_eq!(
        draft(cx).fields.prompt.as_deref(),
        Some("\u{200D} and \u{200B}")
    );
    edit_command(cx, prompt, EditCommand::Undo);
    assert_eq!(input_text(cx, prompt), literal);
    assert_eq!(draft(cx).fields.prompt.as_deref(), Some(literal));
    assert!(!painted(cx).contains("Unsaved changes"));
    edit_command(cx, prompt, EditCommand::Redo);
    assert_eq!(input_text(cx, prompt), literal);
    click(cx, "templates-save");
    let (_, body) = one(&mut helm, Method::Put, "/api/templates/literal");
    assert_eq!(body["prompt"], json!("\u{200D} and \u{200B}"));
}

/// Why this matters: a picked model suggestion is not text the user typed, so one with a hidden character is locked
/// like a loaded value, even though the user was typing in that box a moment before (R-FFS9P).
///
/// An unrelated edit leaves the pasted model editable. Picking that exact model locks it even
/// though neither the displayed spelling nor the raw value changes. Typing then changes nothing.
#[gpui::test]
fn a_picked_suggestion_with_a_hidden_character_is_locked_after_typing(cx: &mut TestAppContext) {
    use super::editor::Text;
    use super::fields::Field;
    let list = vec![template(
        "suggested",
        TemplateFields {
            kind: Some(LauncherKind::Agent),
            agent: Some(LaunchHarness::Codex),
            model: Some(None),
            ..TemplateFields::default()
        },
    )];
    let (mut helm, cx) = open_header(cx, &list, None);
    cx.simulate_resize(gpui::size(gpui::px(1600.), gpui::px(1600.)));
    settle(cx);
    click(cx, "templates-button");
    click(cx, "template-open-suggested");
    settle(cx);
    let (id, _) = one(&mut helm, Method::Get, "/api/launch-catalog");
    helm.reply(
        id,
        200,
        Some(json!([{"id": "gpt\u{200B}x", "harness": "codex", "efforts": ["high"]}])),
    );
    settle(cx);
    let model = Text::Field(Field::Model);
    focus_input(cx, "templates-model", model);
    cx.simulate_input("gp");
    settle(cx);
    assert_eq!(draft(cx).fields.model, Some(Some("gp".into())));
    paste(cx, "t\u{200B}x");
    let picked = Some(Some("gpt\u{200B}x".to_owned()));
    click(cx, "templates-add");
    click(cx, "templates-add-effort");
    assert_eq!(draft(cx).fields.effort, Some(None));
    assert_eq!(draft(cx).fields.model, picked);
    assert_eq!(input_text(cx, model), "gpt<U+200B>x");
    assert!(!drawn(cx, "templates-model-escaped"));

    click(cx, "templates-suggestion-gpt\u{200B}x");
    settle(cx);
    assert_eq!(draft(cx).fields.model, picked, "the premise: it was picked");
    assert_eq!(input_text(cx, model), "gpt<U+200B>x");
    assert!(drawn(cx, "templates-model-escaped"), "the hint says so");
    focus_input(cx, "templates-model", model);
    cx.simulate_input("x");
    settle(cx);
    assert_eq!(draft(cx).fields.model, picked, "typing changed nothing");
}
