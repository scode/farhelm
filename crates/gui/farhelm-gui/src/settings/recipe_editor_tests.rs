//! Tests of the recipe editor in Settings → Recipes over the helm client's fake: New recipe and Edit opening it in place
//! of the list, Back, the base cards and their fields, tunnel rows, local refusals, Save as a create or an update under
//! the recipe's key with the credential choices it loaded, a refused save, and the answers Settings pins while Recipes
//! shows the editor.
//!
//! The dialog is opened from the gear as in the dialog's own tests (`super::tests`), whose helpers these share, over a
//! helm that pushes the catalog as the section's own tests have it (`super::recipe_tests`). Every step ends in one
//! of the shared harness's step helpers, so the focus and layer invariants are checked after each.

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_proto::ui_channel::{CollectionState, HostView, Preferences};
use gpui::{Entity, TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use super::Refused;
use super::Section;
use super::recipe_place_tests::{account_place, places_state};
use super::recipe_tests::{answer_account, catalog, entry, idle, push, snapshot};
use super::recipes::Editor;
use super::recipes::draft::Draft;
use super::tests::{
    available, drawn, fill, label_of, open_rail_with, open_settings, painted, reach,
    section_button, sent, switch_on, wheel,
};
use crate::layers;
use crate::operations::{OpKey, Work};
use crate::session;
use crate::test_support::{bounds, click, focus_in, focused_id, frame, keys, settle};

/// A second row must remain the keyboard user's place across repeated opens, including a
/// Save. Reopening also exercises the linked handle left by the first return.
#[gpui::test]
fn recipe_edit_returns_to_the_second_row(cx: &mut TestAppContext) {
    let rows = || {
        vec![
            entry("alpha", idle(), Value::Null),
            entry("beta", idle(), Value::Null),
        ]
    };
    let (mut helm, cx) = show(cx, rows());
    for exit in ["recipe-back", "recipe-cancel", "recipe-save"] {
        reach(cx, "recipe-edit-beta");
        keys(cx, "space");
        let read = one_command(&mut helm);
        assert_eq!(read.path, "/api/credentials");
        helm.reply(read.id, 200, Some(json!([])));
        settle(cx);
        if exit == "recipe-save" {
            fill(cx, "recipe-disk", "30");
        }
        click(cx, exit);
        if exit == "recipe-save" {
            let save = one_command(&mut helm);
            assert_eq!(save.method, Method::Put);
            helm.reply(save.id, 200, Some(entry("beta", idle(), Value::Null)));
            settle(cx);
        }
        assert_eq!(
            focused_id(cx).as_deref(),
            Some("recipe-edit-beta"),
            "{exit}"
        );
    }
    // A macOS click on another row should preserve the keyboard user's place on beta.
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    open_editor_with(&mut helm, cx, "recipe-edit-alpha", json!([]));
    click(cx, "recipe-back");
    assert_eq!(focused_id(cx).as_deref(), Some("recipe-edit-beta"));
}

/// Unlike a repeated open, a first click has no linked row. Keep the Tab position even though
/// opening another recipe replaces the entire list and drops its ordinary button handles.
#[gpui::test]
fn first_recipe_click_keeps_the_keyboard_row(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(
        cx,
        vec![
            entry("alpha", idle(), Value::Null),
            entry("beta", idle(), Value::Null),
        ],
    );
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    reach(cx, "recipe-edit-beta");
    open_editor_with(&mut helm, cx, "recipe-edit-alpha", json!([]));
    click(cx, "recipe-back");
    assert_eq!(focused_id(cx).as_deref(), Some("recipe-edit-beta"));
}

/// When button presses leave focus in Search, Back should restore Search instead of picking a row.
#[gpui::test]
fn recipe_click_returns_to_search(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, one_recipe());
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    click(cx, "settings-search-field");
    assert!(focus_in(cx, "settings-search-field"));
    open_editor_with(&mut helm, cx, "recipe-edit-rust-dev", json!([]));
    click(cx, "recipe-back");
    assert!(focus_in(cx, "settings-search-field"));
}

/// Kit's Paste shortcut in a text field on this platform.
const PASTE: &str = if cfg!(target_os = "macos") {
    "cmd-v"
} else {
    "ctrl-v"
};

// ---- Helpers -------------------------------------------------------------------------------------------------------

/// The gear's rail over a helm whose first snapshot pushes `recipes` as the catalog and its account places, with Settings open
/// at Recipes and its one read, the account's, answered with a saved API key.
pub(super) fn show(
    cx: &mut TestAppContext,
    recipes: Vec<Value>,
) -> (FakeHelm, &mut VisualTestContext) {
    show_beside(cx, recipes, Vec::new())
}

/// [`show`], with `hosts` as the helm's host list. A test that pushes host changes later needs this even for no hosts:
/// the client ignores changes to a collection its first snapshot didn't carry.
pub(super) fn show_with_hosts<'a>(
    cx: &'a mut TestAppContext,
    recipes: Vec<Value>,
    hosts: &[HostView],
) -> (FakeHelm, &'a mut VisualTestContext) {
    show_beside(cx, recipes, vec![crate::hosts::tests::hosts(hosts)])
}

/// [`show`], with `others` in the first snapshot beside the recipes and their places.
fn show_beside(
    cx: &mut TestAppContext,
    recipes: Vec<Value>,
    others: Vec<CollectionState>,
) -> (FakeHelm, &mut VisualTestContext) {
    let mut collections = vec![
        places_state(recipes.iter().map(account_place).collect()),
        catalog(recipes),
    ];
    collections.extend(others);
    let (mut helm, cx, _gear) = open_rail_with(cx, &Preferences::default(), collections);
    open_settings(cx);
    click(cx, section_button(Section::Recipes));
    answer_account(&mut helm, cx, true);
    (helm, cx)
}

/// The one command sent since the last call.
pub(super) fn one_command(helm: &mut FakeHelm) -> FakeCommand {
    let mut sent = sent(helm);
    assert_eq!(sent.len(), 1, "one command was sent: {sent:?}");
    sent.remove(0)
}

/// Press `id` (New recipe or a row's Edit) and answer the one read the editor sends as it opens, the credential
/// catalog's (`GET /api/credentials`), with nothing saved.
fn open_editor(helm: &mut FakeHelm, cx: &mut VisualTestContext, id: &'static str) {
    open_editor_with(helm, cx, id, json!([]));
}

/// [`open_editor`], with `catalog` as the credential catalog's answer.
pub(super) fn open_editor_with(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    id: &'static str,
    catalog: Value,
) {
    click(cx, id);
    let read = one_command(helm);
    assert_eq!(
        (read.method, read.path.as_str()),
        (Method::Get, "/api/credentials"),
        "the editor reads the credential catalog as it opens"
    );
    helm.reply(read.id, 200, Some(catalog));
    settle(cx);
}

/// The open recipe editor.
pub(super) fn editor(cx: &mut VisualTestContext) -> Entity<Editor> {
    cx.update(|_, cx| {
        let dialog = layers::last_opened::<super::SettingsDialog>(cx).expect("Settings is open");
        let recipes = dialog.read(cx).recipes.clone().expect("Recipes was shown");
        recipes.read(cx).editor().expect("an editor is open")
    })
}

/// The open editor's draft, as Save would read it.
pub(super) fn draft(cx: &mut VisualTestContext) -> Draft {
    let editor = editor(cx);
    cx.update(|_, cx| editor.read(cx).draft(cx))
}

/// Type `text` into the editor's field `id` (its element id) the way a keyboard user does: Tab until the field holds
/// focus, which scrolls it into the dialog's view, select what it holds, and type. The form is taller than the dialog's
/// body, so a click cannot reach its lower fields, and GPUI Kit's fields carry no element id of their own for
/// [`reach`] to find, so the editor's field is asked whether it holds focus.
pub(super) fn type_into(cx: &mut VisualTestContext, id: &str, text: &str) {
    let editor = editor(cx);
    // Returning from a base choice to Size can take a full lap through Settings, including
    // the navigation rows. Use the same bound as reach so adding a row can't cut that lap short.
    let focusable = frame(cx).iter().filter(|node| node.flags.focusable).count();
    for _ in 0..=focusable {
        let focused = cx.update(|window, cx| {
            editor
                .read(cx)
                .field(id)
                .is_some_and(|field| field.focus_handle(cx).is_focused(window))
        });
        if focused {
            crate::test_support::select_all_text(cx);
            cx.simulate_input(text);
            crate::test_support::check(cx);
            return;
        }
        keys(cx, "tab");
    }
    panic!("Tab never reached the field {id} in a frame with {focusable} focusable nodes");
}

/// Activate a button by keyboard. Cards and tunnel actions can lie below the dialog's view.
pub(super) fn choose(cx: &mut VisualTestContext, id: &str) {
    reach(cx, id);
    keys(cx, "space");
}

/// The work in flight on the recipe `name`, and the refusal its key records.
fn recipe_key(cx: &mut VisualTestContext, name: &str) -> (Option<Work>, Option<String>) {
    cx.update(|_, cx| {
        session::current_operations(cx)
            .map(|operations| {
                let operations = operations.read(cx);
                let key = OpKey::recipe(name);
                (
                    operations.in_flight(&key),
                    operations
                        .failure(&key)
                        .map(|failure| failure.message.raw().to_owned()),
                )
            })
            .unwrap_or_default()
    })
}

/// A saved recipe as the catalog lists it, with a Claude Code endpoint naming a token, a Codex endpoint without one, a
/// GitHub token and one tunnel: a credential choice in every place the draft holds one, so a save shows whether the
/// editor loaded and kept each of them.
pub(super) fn with_credentials(name: &str) -> Value {
    json!({
        "name": name,
        "size": { "cpus": 2, "memory_gb": 4, "disk_gb": 20 },
        "base": { "kind": "tensorlake_ubuntu" },
        "packages": ["git", "jq"],
        "claude": { "base_url": "http://127.0.0.1:8080", "token_credential": "work-endpoint" },
        "codex": { "base_url": "http://127.0.0.1:8081", "token_credential": null },
        "github_token_credential": "ci-token",
        "tunnels": [{ "sandbox_port": 8080, "host": "127.0.0.1", "port": 8080 }],
        "snapshot": null,
        "build": { "state": "idle" },
        "prepared": null,
        "preparation": { "state": "idle" },
        "cleanup_pending": false,
    })
}

/// An idle `rust-dev` with nothing built, the catalog most tests start from.
fn one_recipe() -> Vec<Value> {
    vec![entry("rust-dev", idle(), Value::Null)]
}

// ---- Opening and leaving -------------------------------------------------------------------------------------------

/// R-H6N07: "The editor replaces the list in place"; R-VZESP: it opens at its top with Back beside the title, and its
/// actions sit in the pinned footer next to Close. The answers are pinned in the dialog's footer region, not in the
/// scrolling body, or a long form would push Save out of view. Specified: the list offers New recipe and an Edit per
/// row. New recipe replaces the list with the editor, ready to type a name. Opening sends the credential
/// catalog's read and nothing else; Cancel and Save are drawn inside the dialog's pinned footer with Close; Back with a
/// typed name, then Discard in the question it asks, sends nothing (no save, and no read of the recipes: they are
/// pushed), closes the editor, shows the list and puts focus on New recipe.
#[gpui::test]
fn new_recipe_opens_the_editor_in_place_and_back_returns_to_the_list(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, one_recipe());
    assert!(drawn(cx, "recipe-new"));
    assert_eq!(
        label_of(cx, "recipe-edit-rust-dev").as_deref(),
        Some("Edit rust-dev")
    );

    open_editor(&mut helm, cx, "recipe-new");
    assert!(drawn(cx, "recipe-editor"));
    assert!(!drawn(cx, "recipes-list"), "the editor replaces the list");
    assert_eq!(
        label_of(cx, "recipe-editor-title").as_deref(),
        Some("New recipe")
    );
    assert!(focus_in(cx, "recipe-name"));
    let (close, save, cancel) = (
        bounds(cx, "settings-footer-close"),
        bounds(cx, "recipe-save"),
        bounds(cx, "recipe-cancel"),
    );
    assert!(cancel.right() < save.left() && save.right() < close.left());
    assert_eq!(
        save.center().y,
        close.center().y,
        "Save is pinned beside Close"
    );
    assert_eq!(
        cancel.center().y,
        close.center().y,
        "Cancel is pinned beside Close"
    );
    assert_eq!(
        sent(&mut helm),
        [],
        "opening sends nothing beyond the credentials read"
    );

    cx.simulate_input("scratch");
    settle(cx);
    assert_eq!(draft(cx).name, "scratch");
    assert_eq!(
        label_of(cx, "settings-unsaved").as_deref(),
        Some("Recipe has unsaved changes")
    );
    click(cx, "recipe-back");
    click(cx, "prompt-alternative-0");
    assert_eq!(sent(&mut helm), [], "closing sends nothing");
    assert!(!drawn(cx, "recipe-editor"));
    assert!(drawn(cx, "recipes-list"));
    assert!(!drawn(cx, "recipe-save"), "the answers go with the editor");
    assert_eq!(focused_id(cx).as_deref(), Some("recipe-new"));
}

/// A new recipe's name is its identity for good, so Save must create it under that name and that name's key, never
/// overwrite (the helm refuses an existing name); and a done save must show the new row, which the helm's push of the
/// catalog brings before its answer, with nothing read. Specified: New recipe, a name and Save send
/// `POST /api/tensorlake/recipes` with the name and the new recipe's defaults (2 CPUs, 4 GB, 20 GB, managed Ubuntu, no
/// packages, credentials or tunnels), as save work on the name's key; meanwhile Save reads "Saving…" and takes no press
/// and Back and Cancel are unavailable; the helm's push of the new recipe and then its done answer close the editor,
/// show the new row, send nothing and put focus on New recipe.
#[gpui::test]
fn a_new_recipe_is_created_under_its_key_and_its_pushed_row_shows(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, Vec::new());
    open_editor(&mut helm, cx, "recipe-new");
    fill(cx, "recipe-name", "rust-dev");
    click(cx, "recipe-save");
    let save = one_command(&mut helm);
    assert_eq!(
        (save.method, save.path.as_str()),
        (Method::Post, "/api/tensorlake/recipes")
    );
    assert_eq!(
        save.body,
        Some(json!({ "name": "rust-dev", "recipe": {
            "size": { "cpus": 2, "memory_gb": 4, "disk_gb": 20 },
            "base": { "kind": "tensorlake_ubuntu" },
            "packages": [],
            "claude": null, "codex": null,
            "github_token_credential": null,
            "tunnels": [],
        }}))
    );
    assert_eq!(recipe_key(cx, "rust-dev").0, Some(Work::Save));
    assert!(painted(cx).contains("Saving…"));
    assert_eq!(
        super::recipe_tests::pressable(cx, "recipe-save"),
        Some(false)
    );
    assert_eq!(available(cx, "recipe-back"), Some(false));
    assert_eq!(available(cx, "recipe-cancel"), Some(false));

    // The helm pushes what a command changed before its reply.
    push(&mut helm, one_recipe());
    helm.reply(
        save.id,
        201,
        Some(entry("rust-dev", json!({ "state": "idle" }), Value::Null)),
    );
    settle(cx);
    assert_eq!(sent(&mut helm), [], "nothing is read after the save");
    assert!(!drawn(cx, "recipe-editor"), "a done save closes the editor");
    assert!(drawn(cx, "recipe-rust-dev"), "the new row shows");
    assert_eq!(focused_id(cx).as_deref(), Some("recipe-new"));
}

/// The old editor's `readonly: locked`: while the save is out, nothing may change the draft being sent. An edit then
/// would also hide the helm's refusal the moment it arrived, since a refusal shows only while the draft is still the
/// one it answered. Specified: with a new recipe's save out (Claude on API endpoint with a base URL), typing into CPUs
/// and into Claude's base URL leaves the draft's values as sent, and every Software card, Add tunnel, the GitHub picker
/// and Claude's mode choice are unavailable; after the helm refuses the save, CPUs takes an edit again and the cards
/// are available.
#[gpui::test]
fn while_a_save_is_out_the_form_takes_no_edit(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, Vec::new());
    open_editor(&mut helm, cx, "recipe-new");
    fill(cx, "recipe-name", "rust-dev");
    reach(cx, "recipe-claude-mode-None");
    keys(cx, "right");
    type_into(cx, "recipe-claude-url", "http://127.0.0.1:8080");
    click(cx, "recipe-save");
    let save = one_command(&mut helm);
    assert_eq!(
        recipe_key(cx, "rust-dev").0,
        Some(Work::Save),
        "the premise: the save is out"
    );

    fill(cx, "recipe-cpus", "3");
    assert_eq!(draft(cx).cpus, "2", "CPUs takes no edit");
    type_into(cx, "recipe-claude-url", "http://127.0.0.1:9");
    assert_eq!(
        draft(cx).claude.base_url,
        "http://127.0.0.1:8080",
        "the base URL takes no edit"
    );
    for card in [
        "recipe-base-Managed Ubuntu",
        "recipe-base-Your image",
        "recipe-base-Your snapshot",
        "recipe-base-Container image",
        "recipe-add-tunnel",
        "recipe-github",
        "recipe-claude-mode-None",
    ] {
        assert_eq!(available(cx, card), Some(false), "{card} is unavailable");
    }

    helm.reply(save.id, 400, Some(json!("the helm refused it")));
    settle(cx);
    fill(cx, "recipe-cpus", "3");
    assert_eq!(draft(cx).cpus, "3", "editable again once the save settled");
    assert_eq!(available(cx, "recipe-base-Your image"), Some(true));
}

/// R-VZESP: "In Settings the recipe editor opens at its top", with Back. The editor replaces a list the user may have
/// scrolled, and the dialog's body keeps its scroll offset across that swap, so only the editor's own opening can bring
/// its top back into view; with a short list the rule holds trivially, which is why the old spec seeded enough recipes
/// to scroll first. Scroll the list with New recipe still visible, then open the editor from the New recipe button.
/// Return to the list, scroll to the last row's Edit, and open that editor too. Back must show whole in both editors,
/// even though it only takes focus for the saved recipe, whose name is fixed.
#[gpui::test]
fn the_editor_opens_at_its_top_from_a_scrolled_list(cx: &mut TestAppContext) {
    let names = ["dev-1", "dev-2", "dev-3", "dev-4", "dev-5", "dev-6"];
    let (_helm, cx) = show(
        cx,
        names
            .iter()
            .map(|name| entry(name, idle(), Value::Null))
            .collect(),
    );
    let back_shows_whole = |cx: &mut VisualTestContext| {
        let (body, back) = (bounds(cx, "settings-body"), bounds(cx, "recipe-back"));
        body.top() <= back.top() && back.bottom() <= body.bottom()
    };

    let list_top = bounds(cx, "recipe-new").top();
    reach(cx, "recipe-new");
    wheel(cx, -5.);
    assert!(
        bounds(cx, "recipe-new").top() < list_top,
        "the premise: the list is scrolled"
    );
    keys(cx, "space");
    assert!(drawn(cx, "recipe-editor"));
    assert!(back_shows_whole(cx), "New recipe opens at the editor's top");
    assert!(focus_in(cx, "recipe-name"));

    click(cx, "recipe-back");
    reach(cx, "recipe-edit-dev-6");
    assert!(
        bounds(cx, "recipe-new").top() < list_top,
        "the premise: the list is scrolled"
    );
    keys(cx, "space");
    assert_eq!(
        label_of(cx, "recipe-editor-title").as_deref(),
        Some("Recipe: dev-6")
    );
    assert!(back_shows_whole(cx), "Edit opens at the editor's top");
    assert_eq!(focused_id(cx).as_deref(), Some("recipe-back"));
}

/// Why this matters: the editor's Cancel and Save are pinned in the dialog's footer region, outside the scrolling body
/// the fields are in (see "Recipes" under the parity file's Deviations), so a keyboard user must still reach them from
/// the form, in the form's order, or the answers that keep the draft would be out of reach; the old spec
/// `tensorlake-recipes.spec.ts`, "Settings keeps recipe answers sticky and isolated to Tensorlake in ${palette}",
/// tabbed from the editor's last field to Cancel and then Save. Specified: with a new recipe's editor open and focus on
/// Name, Tab walks on through the editor's fields until it reaches Cancel, and one more Tab reaches Save.
#[gpui::test]
fn tab_from_the_editors_fields_reaches_its_pinned_cancel_then_save(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, one_recipe());
    open_editor(&mut helm, cx, "recipe-new");
    assert!(
        focus_in(cx, "recipe-name"),
        "the premise: focus starts in Name"
    );
    // The form is long (the base cards, each base's fields, packages, tunnels, the GitHub and Agents blocks), so the
    // walk is bounded by a count well above its stops rather than by a list of them that every new field would break;
    // it records each stop before Cancel, so the order can be checked against the form's later blocks.
    let mut before_cancel: Vec<String> = Vec::new();
    for _ in 0..80 {
        let Some(id) = focused_id(cx) else { break };
        if id == "recipe-cancel" {
            break;
        }
        before_cancel.push(id);
        keys(cx, "tab");
    }
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("recipe-cancel"),
        "Tab reached Cancel: {before_cancel:?}"
    );
    // Cancel comes after every field: the tunnels' Add, the GitHub picker and the Agents block's last choice, Codex's
    // mode, all come first.
    for field in ["recipe-add-tunnel", "recipe-github"] {
        assert!(
            before_cancel.iter().any(|id| id == field),
            "{field} comes before Cancel: {before_cancel:?}"
        );
    }
    assert!(
        before_cancel
            .last()
            .is_some_and(|id| id.starts_with("recipe-codex-mode-")),
        "the stop right before Cancel is the form's last, Codex's mode: {before_cancel:?}"
    );
    keys(cx, "tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("recipe-save"),
        "Save comes right after Cancel"
    );
}

/// The form can scroll independently of a long refusal. Tab must take the user
/// to the refusal itself to read its last line before retrying the creation.
#[test]
fn a_recipe_save_refusal_scrolls_before_retry() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (mut helm, cx) = show(cx, Vec::new());
        open_editor(&mut helm, cx, "recipe-new");
        fill(cx, "recipe-name", "rust-dev");
        super::tests::read_refusal_and_retry(
            &mut helm,
            cx,
            Method::Post,
            "/api/tensorlake/recipes",
            "recipe-editor-error",
            &["recipe-cancel", "recipe-save"],
        );
    });
}

// ---- Saving a recipe that exists -----------------------------------------------------------------------------------

/// Save writes the whole recipe, so a draft that dropped or blanked a choice the user never touched would silently
/// stop authenticating a recipe's agents and GitHub on every Edit, and an empty catalog makes every one of those
/// choices unavailable, which must not change what is sent either. Specified, with the catalog read answering empty:
/// Edit on a recipe with a Claude endpoint naming a token, a Codex endpoint, a GitHub token and a tunnel, a new disk size
/// and Save send `PUT /api/tensorlake/recipes/<name>` with the new size and every other field as the catalog listed it,
/// the credential names included.
#[gpui::test]
fn edit_then_save_sends_the_recipes_credential_choices_back_unchanged(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, vec![with_credentials("rust-dev")]);
    open_editor(&mut helm, cx, "recipe-edit-rust-dev");
    assert_eq!(
        label_of(cx, "recipe-editor-title").as_deref(),
        Some("Recipe: rust-dev")
    );
    fill(cx, "recipe-disk", "30");
    click(cx, "recipe-save");
    let save = one_command(&mut helm);
    assert_eq!(
        (save.method, save.path.as_str()),
        (Method::Put, "/api/tensorlake/recipes/rust-dev")
    );
    assert_eq!(
        save.body,
        Some(json!({
            "size": { "cpus": 2, "memory_gb": 4, "disk_gb": 30 },
            "base": { "kind": "tensorlake_ubuntu" },
            "packages": ["git", "jq"],
            "claude": { "base_url": "http://127.0.0.1:8080", "token_credential": "work-endpoint" },
            "codex": { "base_url": "http://127.0.0.1:8081", "token_credential": null },
            "github_token_credential": "ci-token",
            "tunnels": [{ "sandbox_port": 8080, "host": "127.0.0.1", "port": 8080 }],
        }))
    );
}

/// R-M101V: a recipe's name "never changes; renaming means creating a new recipe" (hosts refer to their recipe by
/// name). A Name field that took edits would show a name the update ignores, or a draft that never matches its
/// baseline. Specified: Edit shows the saved name; typing into Name changes neither the field nor the draft, also after
/// a refused save has unlocked the form again; Save goes to the saved name's route.
#[gpui::test]
fn a_saved_recipes_name_is_fixed(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, one_recipe());
    open_editor(&mut helm, cx, "recipe-edit-rust-dev");
    assert_eq!(draft(cx).name, "rust-dev");
    fill(cx, "recipe-name", "renamed");
    assert_eq!(draft(cx).name, "rust-dev", "Name takes no edit");
    assert!(!painted(cx).contains("renamed"));

    click(cx, "recipe-save");
    let save = one_command(&mut helm);
    assert_eq!(save.path, "/api/tensorlake/recipes/rust-dev");
    helm.reply(save.id, 400, Some(json!("the helm refused it")));
    settle(cx);
    fill(cx, "recipe-name", "renamed-again");
    assert_eq!(
        draft(cx).name,
        "rust-dev",
        "still fixed once the form is editable again"
    );
}

/// The label is what a user edits instead of the name, so it must save on the name's own route and show beside the name
/// it describes, not in its place. It is free text, so a hidden character in it is shown and right-to-left text cannot
/// run into the words around it (R-BHA03). Specified: typing a label into a saved recipe and Save send `PUT` to the
/// name's route with the label; once the helm pushes it, the row is still announced as the name and holds the name and
/// the label, escaped; Edit loads it again, and clearing it sends a save with no label.
#[gpui::test]
fn a_saved_recipes_label_changes_and_shows_beside_its_name(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, one_recipe());
    open_editor(&mut helm, cx, "recipe-edit-rust-dev");
    fill(cx, "recipe-label", "כלים\u{202e} tools");
    click(cx, "recipe-save");
    let save = one_command(&mut helm);
    assert_eq!(
        (save.method, save.path.as_str()),
        (Method::Put, "/api/tensorlake/recipes/rust-dev")
    );
    assert_eq!(save.body.unwrap()["label"], json!("כלים\u{202e} tools"));

    let mut labeled = entry("rust-dev", idle(), Value::Null);
    labeled["label"] = json!("כלים\u{202e} tools");
    push(&mut helm, vec![labeled.clone()]);
    helm.reply(save.id, 200, Some(labeled));
    settle(cx);
    assert!(!drawn(cx, "recipe-editor"));
    assert_eq!(label_of(cx, "recipe-rust-dev").as_deref(), Some("rust-dev"));
    assert_eq!(
        label_of(cx, "recipe-label-rust-dev").as_deref(),
        Some("כלים<U+202E> tools")
    );
    assert!(
        painted(cx).contains("rust-dev"),
        "the name stays beside its label"
    );

    open_editor(&mut helm, cx, "recipe-edit-rust-dev");
    assert_eq!(draft(cx).label, "כלים\u{202e} tools");
    fill(cx, "recipe-label", "");
    click(cx, "recipe-save");
    let save = one_command(&mut helm);
    assert_eq!(save.path, "/api/tensorlake/recipes/rust-dev");
    assert_eq!(save.body.unwrap().get("label"), None, "blank clears it");
}

/// Pasting is how a line break gets into a label, and a field that dropped it would save two lines joined into words
/// the user never typed. Specified: pasting two lines into Label and pressing Save sends nothing and shows the shared
/// rule's reason; the pasted text stays in the field; typing a one-line label over it drops the reason, and Save then
/// sends that label.
#[gpui::test]
fn a_label_pasted_with_a_line_break_is_refused_rather_than_joined(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, one_recipe());
    open_editor(&mut helm, cx, "recipe-edit-rust-dev");
    cx.update(|_, cx| {
        cx.write_to_clipboard(gpui::ClipboardItem::new_string("Team\ntools".into()));
    });
    click(cx, "recipe-label");
    keys(cx, PASTE);
    assert_eq!(draft(cx).label, "Team\ntools", "the field keeps the paste");
    click(cx, "recipe-save");
    assert_eq!(sent(&mut helm), [], "a local refusal sends nothing");
    assert_eq!(
        label_of(cx, "recipe-editor-error").as_deref(),
        Some("A recipe label must be a single line without control characters")
    );
    assert_eq!(draft(cx).label, "Team\ntools");

    fill(cx, "recipe-label", "Team tools");
    assert!(!drawn(cx, "recipe-editor-error"));
    click(cx, "recipe-save");
    let save = one_command(&mut helm);
    assert_eq!(save.body.unwrap()["label"], json!("Team tools"));
}

/// Making a disk smaller than the built snapshot stops new sandboxes, and rebuilding costs money, so the user has to
/// learn both before saving and still be the one who starts the rebuild. Specified: a recipe with a 20 GB snapshot shows
/// no disk note until its disk is set to 10, then one with both sizes and Rebuild snapshot; an emptied field and a disk
/// large enough take it away; a rebuilt 10 GB snapshot pushed while the editor is open takes it away too; Save with the
/// note showing sends the update and nothing else, and the row then offers Rebuild snapshot beside a warning with both
/// sizes.
#[gpui::test]
fn a_disk_smaller_than_the_snapshot_is_explained_before_save(cx: &mut TestAppContext) {
    let built = entry("rust-dev", idle(), snapshot());
    let (mut helm, cx) = show(cx, vec![built.clone()]);
    open_editor(&mut helm, cx, "recipe-edit-rust-dev");
    assert!(!drawn(cx, "recipe-disk-note"));
    type_into(cx, "recipe-disk", "10");
    let note = label_of(cx, "recipe-disk-note").expect("the note shows");
    for words in [
        "needs 20 GB",
        "size here is 10 GB",
        "Rebuild snapshot",
        "doesn't rebuild",
    ] {
        assert!(note.contains(words), "{words:?} in {note:?}");
    }
    for size in ["20", "30"] {
        type_into(cx, "recipe-disk", size);
        assert!(!drawn(cx, "recipe-disk-note"), "{size} GB");
    }
    type_into(cx, "recipe-disk", "10");
    crate::test_support::select_all_text(cx);
    keys(cx, "backspace");
    assert!(
        !drawn(cx, "recipe-disk-note"),
        "an empty field says nothing"
    );

    type_into(cx, "recipe-disk", "10");
    assert!(drawn(cx, "recipe-disk-note"));
    let mut rebuilt = built.clone();
    rebuilt["snapshot"]["disk_gb"] = json!(10);
    push(&mut helm, vec![rebuilt]);
    settle(cx);
    assert!(!drawn(cx, "recipe-disk-note"), "the new snapshot fits");
    push(&mut helm, vec![built.clone()]);
    settle(cx);
    assert!(drawn(cx, "recipe-disk-note"));

    click(cx, "recipe-save");
    let save = one_command(&mut helm);
    assert_eq!(
        (save.method, save.path.as_str()),
        (Method::Put, "/api/tensorlake/recipes/rust-dev")
    );
    assert_eq!(save.body.unwrap()["size"]["disk_gb"], json!(10));
    let mut smaller = built;
    smaller["size"]["disk_gb"] = json!(10);
    push(&mut helm, vec![smaller.clone()]);
    helm.reply(save.id, 200, Some(smaller));
    settle(cx);
    assert_eq!(sent(&mut helm), [], "saving starts no rebuild");
    let words = painted(cx);
    for expected in [
        "Disk size is now 10 GB, smaller than this snapshot's 20 GB",
        "Rebuild snapshot",
    ] {
        assert!(words.contains(expected), "{expected:?} in {words:?}");
    }
}

/// R-68T9A: a failed save keeps the draft and shows the reason, here beside the pinned answers. The refusal shares the
/// recipe's operation key with the row's build, whose refusal the row draws under its build button; one the editor
/// already showed must leave the key, or it would come back under the row as a build refusal once the editor closed.
/// Specified: a refused update shows the helm's words as the editor's error and keeps the edited disk size; the key
/// records no refusal afterwards; Back, then Discard, shows the list with no refusal under the row.
#[gpui::test]
fn a_refused_save_keeps_the_draft_and_leaves_no_refusal_under_the_row(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, one_recipe());
    open_editor(&mut helm, cx, "recipe-edit-rust-dev");
    fill(cx, "recipe-disk", "30");
    click(cx, "recipe-save");
    let save = one_command(&mut helm);
    let reason = "the recipe rust-dev is being deleted";
    helm.reply(save.id, 409, Some(json!(reason)));
    settle(cx);

    assert_eq!(label_of(cx, "recipe-editor-error").as_deref(), Some(reason));
    assert_eq!(draft(cx).disk_gb, "30", "the draft is kept");
    assert_eq!(
        recipe_key(cx, "rust-dev"),
        (None, None),
        "the refusal the editor showed left the key"
    );

    click(cx, "recipe-back");
    click(cx, "prompt-alternative-0");
    assert_eq!(sent(&mut helm), [], "discarding sends nothing");
    assert!(drawn(cx, "recipe-rust-dev"));
    assert!(
        !drawn(cx, "recipe-rust-dev-build-error"),
        "the row shows no refusal of its own"
    );
}

/// A sandbox deletion can claim the chosen snapshot while the editor is open. The refusal must explain why the
/// user needs another base and leave the entire edit intact, including changes unrelated to the snapshot.
#[gpui::test]
fn a_snapshot_deletion_refusal_keeps_the_edited_recipe(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, one_recipe());
    open_editor(&mut helm, cx, "recipe-edit-rust-dev");
    fill(cx, "recipe-disk", "30");
    choose(cx, "recipe-base-Your snapshot");
    type_into(cx, "recipe-snapshot-id", "snapshot1");
    let edited = draft(cx);
    click(cx, "recipe-save");
    let save = one_command(&mut helm);
    assert_eq!(
        (save.method, save.path.as_str()),
        (Method::Put, "/api/tensorlake/recipes/rust-dev")
    );
    let body = save.body.unwrap();
    assert_eq!(body["base"]["snapshot_id"], "snapshot1");
    assert_eq!(body["size"]["disk_gb"], 30);
    let reason =
        "Farhelm is deleting this snapshot along with its sandbox. Choose a different base.";
    helm.reply(save.id, 409, Some(json!(reason)));
    settle(cx);

    assert_eq!(label_of(cx, "recipe-editor-error").as_deref(), Some(reason));
    assert_eq!(draft(cx), edited);
    assert!(sent(&mut helm).is_empty());
}

/// A press the key cannot take must say why where it was pressed, not look lost: the recipe's key admits one request
/// at a time, and a build of the same recipe holds it. Specified: with the recipe's build out, Save sends nothing and
/// the line under the answers reads [`Refused::WORDS`]; the editor stays editable.
#[gpui::test]
fn a_save_while_the_recipes_build_is_out_says_why_and_sends_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, one_recipe());
    click(cx, "recipe-build-rust-dev");
    let build = one_command(&mut helm);
    assert_eq!(build.path, "/api/tensorlake/recipes/rust-dev/build");
    // The editor's credential read waits behind the build, since the helm answers in order; Save needs no answer to it.
    click(cx, "recipe-edit-rust-dev");
    assert_eq!(
        one_command(&mut helm).path,
        "/api/credentials",
        "the premise: the editor opened and read the catalog"
    );
    click(cx, "recipe-save");
    assert_eq!(sent(&mut helm), [], "nothing more went out");
    assert_eq!(
        label_of(cx, "recipe-save-busy").as_deref(),
        Some(Refused::WORDS)
    );
    assert_eq!(available(cx, "recipe-back"), Some(true));
}

// ---- Checks before sending -----------------------------------------------------------------------------------------

/// The old spec's "refuses an invalid name locally": a name outside the grammar can only be refused, and saying so
/// before a round trip keeps the user's typing in place; the reason must go with the next edit, as the old `oninput`
/// cleared it, or it would blame a name already fixed. Specified: "Bad Name" and Save send nothing and show the shared
/// rule's reason, capitalized, as the editor's error; an edit of Name drops it; a size that is not a whole number is
/// refused the same way, naming the field.
#[gpui::test]
fn a_bad_name_or_size_is_refused_locally_until_the_next_edit(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, Vec::new());
    open_editor(&mut helm, cx, "recipe-new");
    fill(cx, "recipe-name", "Bad Name");
    click(cx, "recipe-save");
    assert_eq!(sent(&mut helm), [], "a local refusal sends nothing");
    assert_eq!(
        label_of(cx, "recipe-editor-error").as_deref(),
        Some(
            "A recipe name uses lowercase letters, digits and hyphens, starts with a letter and does not end with a \
             hyphen"
        )
    );
    fill(cx, "recipe-name", "good-name");
    assert!(
        !drawn(cx, "recipe-editor-error"),
        "an edit drops the reason"
    );

    fill(cx, "recipe-cpus", "two");
    click(cx, "recipe-save");
    assert_eq!(sent(&mut helm), []);
    assert_eq!(
        label_of(cx, "recipe-editor-error").as_deref(),
        Some("CPUs must be a whole number")
    );
}

// ---- The form ------------------------------------------------------------------------------------------------------

/// The old spec's "saves a custom base": each card must show its own fields and the custom-base requirements, explain
/// what its build leaves without implying a billed snapshot for a container image, and never lose another base's text
/// or the packages, which belong to every base. Specified: a new recipe starts on Managed Ubuntu, pressed, with no
/// requirements note and the both-providers build help; Your image shows Image, the note and Tensorlake's help;
/// Container image hides the whole Size card. Switching back keeps a valid size edit along
/// with the image and packages, and Save sends all three.
#[gpui::test]
fn each_base_card_shows_its_fields_and_keeps_every_bases_text(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, Vec::new());
    open_editor(&mut helm, cx, "recipe-new");
    assert_eq!(switch_on(cx, "recipe-base-Managed Ubuntu"), Some(true));
    assert!(!drawn(cx, "recipe-base-requirements"));
    assert!(!drawn(cx, "recipe-image"));
    assert!(
        painted(cx)
            .contains("On Tensorlake it takes a snapshot; on a container host it saves an image")
    );

    fill(cx, "recipe-name", "custom");
    type_into(cx, "recipe-cpus", "3");
    type_into(cx, "recipe-packages", "jq\nripgrep");
    choose(cx, "recipe-base-Your image");
    assert_eq!(switch_on(cx, "recipe-base-Your image"), Some(true));
    assert!(drawn(cx, "recipe-image"));
    assert!(drawn(cx, "recipe-base-requirements"));
    assert!(painted(cx).contains("official installers and takes a snapshot."));
    type_into(cx, "recipe-image", "team-base");

    let login =
        "The account you enter in \"Container login user\" must already exist in the image.";
    assert!(!painted(cx).contains(login));
    choose(cx, "recipe-base-Your snapshot");
    assert!(drawn(cx, "recipe-base-requirements"));
    assert!(!painted(cx).contains(login));
    choose(cx, "recipe-base-Container image");
    assert!(painted(cx).contains(login));
    assert!(drawn(cx, "recipe-container-reference") && drawn(cx, "recipe-container-user"));
    assert!(!drawn(cx, "recipe-cpus"));
    assert!(!painted(cx).contains("Tensorlake decides which sizes"));
    assert!(!drawn(cx, "recipe-image"));
    assert!(painted(cx).contains("saves an image on the container host for launches there."));
    choose(cx, "recipe-base-Your image");
    assert_eq!(draft(cx).image, "team-base", "switching kept the image");
    assert!(drawn(cx, "recipe-cpus"));
    assert_eq!(draft(cx).cpus, "3");
    assert_eq!(draft(cx).packages, "jq\nripgrep", "and the packages");

    click(cx, "recipe-save");
    let save = one_command(&mut helm);
    let body = save.body.unwrap_or_default();
    assert_eq!(
        body["recipe"]["base"],
        json!({ "kind": "image", "image": "team-base" })
    );
    assert_eq!(body["recipe"]["packages"], json!(["jq", "ripgrep"]));
    assert_eq!(body["recipe"]["size"]["cpus"], 3);
}

/// Choosing a container base with a partly typed size restores the saved size so the
/// hidden fields can't block Save. That also loses a valid CPU edit, so Enter after a
/// card must leave the choice to the user. A choice that keeps the fields stays safe.
#[gpui::test]
fn hiding_an_invalid_size_restores_the_saved_fields(cx: &mut TestAppContext) {
    let mut recipe = with_credentials("rust-dev");
    recipe["size"]["disk_gb"] = json!(35);
    let (mut helm, cx) = show(cx, vec![recipe]);
    open_editor(&mut helm, cx, "recipe-edit-rust-dev");
    type_into(cx, "recipe-cpus", "3");
    assert_eq!(draft(cx).to_save().unwrap().size.unwrap().cpus, 3);
    let container = "recipe-base-Container image";
    super::tests::assert_card_discard(cx, container, false);
    type_into(cx, "recipe-disk", "0");
    assert_eq!(draft(cx).disk_gb, "0");
    assert!(draft(cx).to_save().is_err());
    super::tests::assert_card_discard(cx, "recipe-base-Your image", false);
    assert_safe_recipe_return(cx, &mut helm, container);
    reach(cx, container);
    keys(cx, "enter");
    assert_eq!(draft(cx).cpus, "2");
    type_into(cx, "recipe-container-reference", "ubuntu:24.04");
    type_into(cx, "recipe-container-user", "dev");
    assert_eq!(draft(cx).to_save().unwrap().size.unwrap().disk_gb, 35);
    choose(cx, "recipe-base-Managed Ubuntu");
    assert_eq!(draft(cx).disk_gb, "35");
    type_into(cx, "recipe-disk", "45");
    assert_eq!(draft(cx).to_save().unwrap().size.unwrap().disk_gb, 45);
}

/// Tunnel rows come and go by the user's explicit Add and Remove, and a removed row must take its own text with it, not
/// its neighbor's (the rows are keyed by themselves, not their position). An empty row cannot be saved, and saying why
/// before a round trip keeps the rows in place. Specified: Edit on a recipe with one tunnel shows "Tunnel 1"; Add tunnel
/// adds a second, empty row; removing the first leaves the new row, now named "Tunnel 1", and the draft holds only it;
/// Save then sends nothing and points to the missing Inside port. A screen reader can read both the limit and who
/// can use the tunnels (R-R6TZG).
#[gpui::test]
fn tunnel_rows_are_added_and_removed_by_row(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, vec![with_credentials("rust-dev")]);
    open_editor(&mut helm, cx, "recipe-edit-rust-dev");
    assert_eq!(label_of(cx, "recipe-tunnel-0").as_deref(), Some("Tunnel 1"));
    assert_eq!(
        label_of(cx, "recipe-tunnels-limit").as_deref(),
        Some("Up to 32 tunnels per recipe")
    );
    assert!(
        label_of(cx, "recipe-tunnels-help")
            .is_some_and(|words| words.contains("including agents, can use these tunnels")),
        "a screen reader can read who gets access"
    );
    reach(cx, "recipe-add-tunnel");
    keys(cx, "space");
    assert_eq!(label_of(cx, "recipe-tunnel-1").as_deref(), Some("Tunnel 2"));
    reach(cx, "recipe-tunnel-0-remove");
    keys(cx, "space");
    assert!(!drawn(cx, "recipe-tunnel-0"));
    assert_eq!(label_of(cx, "recipe-tunnel-1").as_deref(), Some("Tunnel 1"));
    assert_eq!(
        draft(cx).tunnels,
        [Default::default()],
        "only the new, empty row"
    );

    click(cx, "recipe-save");
    assert_eq!(sent(&mut helm), []);
    assert_eq!(
        label_of(cx, "recipe-editor-error").as_deref(),
        Some("Tunnel 1 — enter the Inside port (1–65535)")
    );
    assert!(crate::test_support::focus_in(
        cx,
        "recipe-tunnel-1-sandbox-port"
    ));
}

/// When a row disappears, its neighbors keep their text and keys but change numbers. Save must identify
/// the current row, reveal the missing destination port above the new refusal and accept a correction
/// typed there. At the window minimum the saved row must still explain which end is which. If the
/// user saves on the way out and starts searching, a later refusal must leave the search alone.
#[test]
fn saving_a_recipe_reveals_the_renumbered_tunnel_port() {
    use super::tests::{DIALOG_BODY, into_view, shows_whole};
    use crate::test_support::{check, focus_in};

    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut recipe = with_credentials("rust-dev");
        recipe["tunnels"] = json!([
            {"sandbox_port": 8080, "host": "localhost", "port": 3000},
            {"sandbox_port": 8081, "host": "db", "port": 5432}
        ]);
        let (mut helm, cx) = show(cx, vec![recipe]);
        open_editor(&mut helm, cx, "recipe-edit-rust-dev");
        cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
        settle(cx);
        into_view(cx, "recipe-tunnel-0-sandbox-port");
        into_view(cx, "recipe-tunnel-0-sandbox-port-label");
        let body = bounds(cx, DIALOG_BODY);
        let nodes = frame(cx);
        for caption in ["Inside port", "→", "Host", "Port"] {
            assert!(
                nodes.iter().flat_map(|node| &node.texts).any(|line| {
                    line.text.as_ref() == caption
                        && line.visible_bounds.intersect(&body) == line.bounds
                }),
                "missing or clipped {caption:?} on a filled row"
            );
        }

        choose(cx, "recipe-add-tunnel");
        assert!(focus_in(cx, "recipe-tunnel-2-sandbox-port"));
        cx.simulate_input("9000");
        check(cx);
        keys(cx, "tab");
        assert!(focus_in(cx, "recipe-tunnel-2-host"));
        cx.simulate_input("localhost");
        check(cx);
        choose(cx, "recipe-tunnel-0-remove");
        assert_eq!(label_of(cx, "recipe-tunnel-2").as_deref(), Some("Tunnel 2"));
        let edited = draft(cx);
        assert_eq!(edited.tunnels[1].sandbox_port, "9000");
        assert_eq!(edited.tunnels[1].host, "localhost");
        assert!(edited.tunnels[1].port.is_empty());

        let port = "recipe-tunnel-2-port";
        wheel(cx, 5000.);
        assert!(bounds(cx, port).top() > bounds(cx, DIALOG_BODY).bottom());
        click(cx, "recipe-save");
        assert_eq!(sent(&mut helm), []);
        assert_eq!(draft(cx), edited);
        assert_eq!(
            label_of(cx, "recipe-editor-error").as_deref(),
            Some("Tunnel 2 — enter the destination port (1–65535)")
        );
        assert!(focus_in(cx, port));
        assert!(shows_whole(cx, port, DIALOG_BODY));
        cx.simulate_input("22");
        check(cx);
        assert!(!drawn(cx, "recipe-editor-error"));
        click(cx, "recipe-cancel");
        assert!(painted(cx).contains("Save these changes before leaving?"));
        click(cx, "prompt-confirm");
        let save = one_command(&mut helm);
        assert_eq!(
            (save.method, save.path.as_str()),
            (Method::Put, "/api/tensorlake/recipes/rust-dev")
        );
        assert_eq!(
            save.body.unwrap()["tunnels"],
            json!([
                {"sandbox_port": 8081, "host": "db", "port": 5432},
                {"sandbox_port": 9000, "host": "localhost", "port": 22}
            ])
        );
        click(cx, "settings-search-field");
        assert!(focus_in(cx, "settings-search-field"));
        cx.simulate_input("idle auto-suspend");
        settle(cx);
        let search = label_of(cx, "settings-search-heading");
        assert!(
            search
                .as_deref()
                .is_some_and(|words| words.contains("idle auto-suspend"))
        );
        helm.reply(save.id, 409, Some(json!("recipe is busy")));
        settle(cx);
        assert_eq!(label_of(cx, "settings-search-heading"), search);
        assert!(focus_in(cx, "settings-search-field"));
        keys(cx, "escape");
        assert_eq!(draft(cx).tunnels[1].port, "22");
        assert_eq!(
            label_of(cx, "recipe-editor-error").as_deref(),
            Some("recipe is busy")
        );
    });
}

/// A tunnel has no separate Save or confirmation. Once the user types into a row,
/// returning from a card must let Enter keep that text until an explicit Remove.
#[gpui::test]
fn a_card_skips_remove_on_an_edited_recipe_tunnel(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, vec![with_credentials("rust-dev")]);
    open_editor(&mut helm, cx, "recipe-edit-rust-dev");
    let remove = "recipe-tunnel-0-remove";
    super::tests::assert_card_discard(cx, remove, false);
    fill(cx, "recipe-tunnel-0-port", "8081");
    assert_eq!(draft(cx).tunnels[0].port, "8081");
    assert_safe_recipe_return(cx, &mut helm, remove);
    reach(cx, remove);
    keys(cx, "enter");
    assert!(draft(cx).tunnels.is_empty());
}

/// Both ways out of an approval must skip a control that throws away writing.
/// Put the card beside Save so geometry alone wouldn't keep Enter harmless.
fn assert_safe_recipe_return(cx: &mut VisualTestContext, helm: &mut FakeHelm, control: &str) {
    let before = draft(cx);
    super::tests::assert_card_discard(cx, control, true);
    let at = bounds(cx, "recipe-save").origin;
    let card = crate::layers_tests::install_card(cx, std::rc::Rc::new(move |_| Some(at)));
    for expires in [false, true] {
        reach(cx, control);
        card.take_focus(cx);
        if expires {
            card.disappear(cx);
        } else {
            keys(cx, "escape");
        }
        assert!(crate::test_support::focus_in(cx, "recipe-label"));
        keys(cx, "enter");
        assert_eq!(draft(cx), before);
        assert!(sent(helm).is_empty());
        assert_eq!(card.answers.get(), 0);
    }
}

// ---- Switching sections --------------------------------------------------------------------------------------------

/// R-VZESP: "Switching Settings sections hides the editor and its actions", and switching sections preserves
/// unsaved fields. Pinned in the dialog's footer, the answers would otherwise stay under another section, where Save
/// would save a form nobody sees. Specified: with an editor open and a name typed, showing Sessions draws neither Save
/// nor Cancel and keeps the Close row; showing Recipes again reads only the credential catalog, which may have changed on
/// another page (R-C5M7F), and draws the editor with its answers and the typed name.
#[gpui::test]
fn switching_sections_hides_the_answers_and_keeps_the_open_editor(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, Vec::new());
    open_editor(&mut helm, cx, "recipe-new");
    fill(cx, "recipe-name", "keep-me");
    assert!(drawn(cx, "recipe-save"));

    click(cx, section_button(Section::Sessions));
    assert!(!drawn(cx, "recipe-save") && !drawn(cx, "recipe-cancel"));
    assert!(!drawn(cx, "settings-notices"), "no pinned region at all");
    assert!(drawn(cx, "settings-footer-close"));

    click(cx, section_button(Section::Recipes));
    let read = one_command(&mut helm);
    assert_eq!(
        (read.method, read.path.as_str()),
        (Method::Get, "/api/credentials"),
        "the account is read once per opening"
    );
    assert!(drawn(cx, "recipe-editor") && drawn(cx, "recipe-save"));
    assert_eq!(draft(cx).name, "keep-me");
}
