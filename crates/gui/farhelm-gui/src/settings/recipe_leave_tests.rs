//! Tests of leaving the recipe editor and deleting its recipe, over the helm client's fake: the question "Save these
//! changes before leaving?" that Back, Cancel, Escape and Settings' close controls ask for unsaved changes, with its
//! Keep editing, Discard and Save, and Delete with its confirmation, its refusals and the helm's bound on how long a
//! deletion's cleanup may take before it answers.
//!
//! The editor is opened as in its own tests (`super::recipe_editor_tests`), whose helpers these share. Every step ends
//! in one of the shared harness's step helpers, so the focus and layer invariants are checked after each.

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::tensorlake::{MachineRecord, MachineRole, RecordedEntry, UnconfirmedCleanup};
use gpui::{TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use super::Section;
use super::recipe_editor_tests::{draft, one_command, open_editor_with, show, show_with_hosts};
use super::recipe_tests::{answer_account, entry, idle};
use super::tests::{
    DIALOG_BODY, available, drawn, fill, finish_a_closing_checkout_save, into_view, label_of,
    open_settings, painted, push_hosts, reach, section_button, sent, shows_whole,
    start_a_closing_checkout_save,
};
use crate::host_text::tests::paints_isolated;
use crate::hosts::tests::{connected, host, made_from};
use crate::operations::{HelmMarker, OpKey, Work};
use crate::session;
use crate::test_support::{
    any_open, bounds, center, click, click_again, focus_in, focused_id, frame, keys, settle,
};

// ---- Helpers -------------------------------------------------------------------------------------------------------

/// The leave question's title, the old editor's words.
const LEAVE: &str = "Save these changes before leaving?";
/// The Settings-wide question also covers drafts in other sections.
const CLOSE: &str = "Save changes before closing?";

/// Settings at Recipes over one saved recipe, `rust-dev`, with its editor open on an empty credential catalog.
fn edit_rust_dev(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let (mut helm, cx) = show(cx, vec![entry("rust-dev", idle(), Value::Null)]);
    open_editor_with(&mut helm, cx, "recipe-edit-rust-dev", json!([]));
    (helm, cx)
}

/// Keep Recipes visible with two dirty pages so the user can press Back before the first write completes.
fn two_drafts(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let (mut helm, cx) = show(cx, vec![entry("rust-dev", idle(), Value::Null)]);
    super::tests::type_a_checkout_draft(&mut helm, cx);
    super::tests::click_section(cx, Section::Recipes);
    open_editor_with(&mut helm, cx, "recipe-edit-rust-dev", json!([]));
    fill(cx, "recipe-disk", "30");
    (helm, cx)
}

/// A closing Save can catch up with the question opened by Back. Once the recipe write starts, Discard can
/// no longer prevent it. Success must leave no question about a draft that no longer exists.
#[gpui::test]
fn the_leave_question_goes_with_the_recipe_saved_by_close(cx: &mut TestAppContext) {
    let (mut helm, cx) = two_drafts(cx);
    super::tests::ask_to_close_over_a_draft(cx);
    click(cx, "prompt-confirm");
    let checkout = one_command(&mut helm);
    assert_eq!(
        (checkout.method, checkout.path.as_str()),
        (Method::Put, "/api/checkout-post-clone")
    );
    into_view(cx, "recipe-back");
    click(cx, "recipe-back");
    assert_eq!(label_of(cx, "prompt").as_deref(), Some(LEAVE));
    assert_eq!(available(cx, "prompt-confirm"), Some(false));
    assert_eq!(available(cx, "prompt-alternative-0"), Some(true));
    helm.reply(checkout.id, 204, None);
    settle(cx);
    // Checkouts reads its value back before the recipe write on the same ordered channel.
    let requests = sent(&mut helm);
    let [read, recipe] = requests.as_slice() else {
        panic!("expected a checkout read and a recipe write, got {requests:?}");
    };
    assert_eq!(
        (read.method, read.path.as_str()),
        (Method::Get, "/api/checkout-post-clone")
    );
    assert_eq!(
        (recipe.method, recipe.path.as_str()),
        (Method::Put, "/api/tensorlake/recipes/rust-dev")
    );
    helm.reply(read.id, 200, Some(json!({"command": "make setup"})));
    settle(cx);
    assert_eq!(available(cx, "prompt-alternative-0"), Some(false));
    click(cx, "prompt-alternative-0");
    assert_eq!(label_of(cx, "prompt").as_deref(), Some(LEAVE));
    helm.reply(recipe.id, 200, Some(entry("rust-dev", idle(), Value::Null)));
    settle(cx);
    assert!(!drawn(cx, "prompt"));
    assert!(!drawn(cx, "recipe-editor"));
    assert!(drawn(cx, "recipe-edit-rust-dev"));
}

/// Back must still offer a way out while another page is saving. Neither the footer nor the question may send
/// the recipe early. The open question must track the reply without making the user leave and ask again.
#[gpui::test]
fn recipe_save_and_leave_wait_for_a_page_save(cx: &mut TestAppContext) {
    let (mut helm, cx) = two_drafts(cx);
    let save = super::tests::press_save_during_page_save(&mut helm, cx, "recipe-save");
    click(cx, "recipe-back");
    assert_eq!(label_of(cx, "prompt").as_deref(), Some(LEAVE));
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert_eq!(
        label_of(cx, "prompt-cancel").as_deref(),
        Some("Keep editing")
    );
    assert_eq!(available(cx, "prompt-confirm"), Some(false));
    assert_eq!(
        label_of(cx, "prompt-confirm").as_deref(),
        Some("Save: wait for Settings to finish saving.")
    );
    click(cx, "prompt-confirm");
    assert_eq!(sent(&mut helm), []);
    finish_a_closing_checkout_save(&mut helm, cx, save);
    assert_eq!(available(cx, "prompt-confirm"), Some(true));
    click(cx, "prompt-confirm");
    let write = one_command(&mut helm);
    assert_eq!(
        (write.method, write.path.as_str()),
        (Method::Put, "/api/tensorlake/recipes/rust-dev")
    );
}

/// The shared prompt's title and available answers, whether it is the leave layer or the inline delete band.
fn question(cx: &mut VisualTestContext) -> Option<(String, Vec<String>)> {
    let title = label_of(cx, "prompt")?;
    let answers = frame(cx)
        .into_iter()
        .filter(|node| {
            matches!(
                node.element_id.as_deref(),
                Some("prompt-cancel" | "prompt-alternative-0" | "prompt-confirm")
            )
        })
        .filter_map(|node| node.label.map(|label| label.to_string()))
        .collect();
    Some((title, answers))
}

/// How a test leaves the editor: a press on a control (the editor's Back or Cancel, or one of Settings' close
/// controls), or Escape.
#[derive(Clone, Copy, Debug)]
enum Leave {
    Press(&'static str),
    Escape,
}

/// Leave the editor `how`. Escape is pressed from the Name field, which the click puts focus in first, so where the
/// key lands does not depend on where an earlier step left focus.
fn leave_by(cx: &mut VisualTestContext, how: Leave) {
    match how {
        Leave::Press(control) => click(cx, control),
        Leave::Escape => {
            click(cx, "recipe-name");
            keys(cx, "escape");
        }
    }
}

/// What the operation store holds on `name`'s key: the work in flight, and the refusal kept.
fn recipe_key(cx: &mut VisualTestContext, name: &str) -> (Option<Work>, Option<String>) {
    cx.update(|_, cx| {
        let operations = session::current_operations(cx).expect("a UI session");
        let operations = operations.read(cx);
        let key = OpKey::recipe(name);
        (
            operations.in_flight(&key),
            operations
                .failure(&key)
                .map(|failure| failure.message.raw().to_owned()),
        )
    })
}

/// The Delete question's opening words for `rust-dev`, enough to tell whether it is drawn.
const DELETE_ASKED: &str = "Delete recipe rust-dev?";

/// The label of the focused control. Needed while an unsaved-changes question is up over an open Delete question: both
/// are drawn, and both use the shared prompt's answer ids, so an id cannot say which question holds focus.
fn focused_label(cx: &mut VisualTestContext) -> Option<String> {
    frame(cx)
        .into_iter()
        .find(|node| node.flags.focused && node.element_id.is_some())
        .and_then(|node| node.label.map(|label| label.to_string()))
}

/// Type a change into `rust-dev`'s editor and ask Delete, so its Delete question is up in the footer.
fn change_and_ask_delete(cx: &mut VisualTestContext) {
    fill(cx, "recipe-disk", "30");
    click(cx, "recipe-delete");
    assert!(
        painted(cx).contains(DELETE_ASKED),
        "the premise: the Delete question is up"
    );
}

/// Which unsaved-changes question a test asks over the Delete question.
#[derive(Clone, Copy, Debug)]
enum Over {
    /// The recipe editor's own question, asked by Back.
    Leave,
    /// Settings' question, asked by Escape from an editable field.
    Close,
}

impl Over {
    fn title(self) -> &'static str {
        match self {
            Over::Leave => LEAVE,
            Over::Close => CLOSE,
        }
    }
}

/// With the Delete question up, ask `over`'s question over it: the leave question by Back, or Settings' close question
/// by Escape from the disk field (the saved recipe's name is read-only and takes no focus). Back is the only way to the
/// leave question here: while the Delete question is up it replaces the footer row, the editor's own Cancel included.
/// Either question must open on its Save with the Delete question still drawn behind it; a test of what an answer does
/// to the Delete question needs that premise, or it would pass on an editor that took the question away on asking.
fn ask_over_delete(cx: &mut VisualTestContext, over: Over) {
    // Each control is wheeled into view first, as a user scrolls to it: typing into the disk field scrolls the body
    // down past Back, and scrolling back up for Back can leave the disk field below the fold, where a click misses.
    match over {
        Over::Leave => {
            into_view(cx, "recipe-back");
            click(cx, "recipe-back");
        }
        Over::Close => {
            into_view(cx, "recipe-disk");
            click(cx, "recipe-disk");
            keys(cx, "escape");
        }
    }
    let title = over.title();
    assert!(painted(cx).contains(title), "the premise: {title} is up");
    assert!(
        painted(cx).contains(DELETE_ASKED),
        "the premise: the Delete question stays behind {title}"
    );
    assert_eq!(
        focused_label(cx).as_deref(),
        Some("Save"),
        "the premise: {title} opens on its Save"
    );
}

// ---- The question before leaving -----------------------------------------------------------------------------------

/// R-H6N07: "Leaving it with unsaved changes by its own Back or Cancel asks whether to save, discard or keep editing",
/// and "Closing Settings includes the recipe draft in the dialog's unsaved-changes question"; leaving at once would
/// drop work the user typed. Specified: for each of Back, Cancel, Escape, the header's close control and the footer's
/// Close, with a new recipe's name typed, the question opens over the editor with Keep editing, Discard and Save in
/// order, focus on Save, nothing sent and Settings still open; Keep editing takes it away and the draft is as typed.
#[gpui::test]
fn every_way_out_asks_first_and_keep_editing_stays(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, Vec::new());
    open_editor_with(&mut helm, cx, "recipe-new", json!([]));
    fill(cx, "recipe-name", "scratch");
    for how in [
        Leave::Press("recipe-back"),
        Leave::Press("recipe-cancel"),
        Leave::Escape,
        Leave::Press("settings-close"),
        Leave::Press("settings-footer-close"),
    ] {
        leave_by(cx, how);
        let title = match how {
            Leave::Press("recipe-back" | "recipe-cancel") => LEAVE,
            Leave::Escape | Leave::Press(_) => CLOSE,
        };
        assert_eq!(
            question(cx),
            Some((
                title.to_owned(),
                vec!["Keep editing".into(), "Discard".into(), "Save".into()]
            )),
            "{how:?} asks"
        );
        assert!(
            drawn(cx, "recipe-save"),
            "{how:?}: the ordinary footer stays behind the question"
        );
        assert_eq!(
            focused_id(cx).as_deref(),
            Some("prompt-confirm"),
            "{how:?}: focus on Save"
        );
        assert!(
            any_open(cx) && drawn(cx, "recipe-editor"),
            "{how:?}: nothing left"
        );
        if matches!(how, Leave::Press("recipe-back")) {
            super::tests::assert_card_discard(cx, "prompt-alternative-0", true);
        }
        if matches!(how, Leave::Escape) {
            keys(cx, "escape");
        } else {
            click(cx, "prompt-cancel");
        }
        assert_eq!(
            question(cx),
            None,
            "{how:?}: Keep editing took the question away"
        );
        assert_eq!(draft(cx).name, "scratch", "{how:?}: the draft is kept");
    }
    assert_eq!(sent(&mut helm), [], "nothing was sent");
}

/// Nothing unsaved means nothing to ask about: the question would only slow the user down. Specified: on an Edit with
/// no change, Back returns to the list at once; opened again, Escape closes Settings at once; neither sends anything.
#[gpui::test]
fn an_unchanged_editor_leaves_without_asking(cx: &mut TestAppContext) {
    let (mut helm, cx) = edit_rust_dev(cx);
    click(cx, "recipe-back");
    assert!(!drawn(cx, "recipe-editor") && drawn(cx, "recipes-list"));
    open_editor_with(&mut helm, cx, "recipe-edit-rust-dev", json!([]));
    keys(cx, "escape");
    assert!(!any_open(cx), "Escape closed Settings");
    assert_eq!(sent(&mut helm), []);
}

/// "Saving or discarding then completes the close": Discard must finish what the user asked for, a return to the list
/// for Back and the dialog's close for a close control, without saving. Specified: Back then Discard shows the list
/// and sends nothing; reopened and changed, Escape then Discard closes Settings and sends nothing.
#[gpui::test]
fn discard_finishes_the_leave_without_saving(cx: &mut TestAppContext) {
    let (mut helm, cx) = edit_rust_dev(cx);
    fill(cx, "recipe-disk", "30");
    click(cx, "recipe-back");
    assert_eq!(question(cx).map(|(title, _)| title).as_deref(), Some(LEAVE));
    assert!(
        !bounds(cx, "prompt").contains(&center(cx, "settings-close")),
        "the host Close is outside the question"
    );
    click(cx, "settings-close");
    assert_eq!(question(cx).map(|(title, _)| title).as_deref(), Some(LEAVE));
    click(cx, "prompt-alternative-0");
    assert!(
        !drawn(cx, "recipe-editor") && drawn(cx, "recipes-list"),
        "back at the list"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("recipe-edit-rust-dev"));

    open_editor_with(&mut helm, cx, "recipe-edit-rust-dev", json!([]));
    fill(cx, "recipe-disk", "30");
    leave_by(cx, Leave::Escape);
    assert_eq!(question(cx).map(|(title, _)| title).as_deref(), Some(CLOSE));
    click(cx, "prompt-alternative-0");
    assert!(!any_open(cx), "Settings closed");
    assert_eq!(sent(&mut helm), [], "nothing was saved");
}

/// Save in the question saves as Save does and finishes the leave only once the helm took the save; a refused save
/// must keep the editor open with the helm's words, or the user would lose the draft and never learn why. Specified:
/// the header's close then Save sends the update and leaves Settings open while it is out; its done answer closes
/// Settings. Reopened and changed, Back then Save sends again; a refusal keeps the editor open with the helm's words
/// and the draft, the question gone and the ordinary answers back.
#[gpui::test]
fn the_questions_save_finishes_the_leave_once_the_save_is_done(cx: &mut TestAppContext) {
    let (mut helm, cx) = edit_rust_dev(cx);
    fill(cx, "recipe-disk", "30");
    click(cx, "settings-close");
    click(cx, "prompt-confirm");
    let save = one_command(&mut helm);
    assert_eq!(
        (save.method, save.path.as_str()),
        (Method::Put, "/api/tensorlake/recipes/rust-dev")
    );
    assert!(any_open(cx), "Settings waits for the save");
    helm.reply(save.id, 200, Some(entry("rust-dev", idle(), Value::Null)));
    settle(cx);
    assert!(!any_open(cx), "the done save finished the close");

    open_settings(cx);
    click(cx, section_button(Section::Recipes));
    answer_account(&mut helm, cx, true);
    open_editor_with(&mut helm, cx, "recipe-edit-rust-dev", json!([]));
    fill(cx, "recipe-disk", "40");
    click(cx, "recipe-back");
    click(cx, "prompt-confirm");
    let save = one_command(&mut helm);
    helm.reply(
        save.id,
        409,
        Some(json!("the recipe rust-dev is being deleted")),
    );
    settle(cx);
    assert!(
        drawn(cx, "recipe-editor"),
        "a refused save keeps the editor"
    );
    assert_eq!(
        label_of(cx, "recipe-editor-error").as_deref(),
        Some("the recipe rust-dev is being deleted")
    );
    assert_eq!(draft(cx).disk_gb, "40");
    assert_eq!(question(cx), None);
    assert!(drawn(cx, "recipe-save"));
}

/// Clearing just the destination port makes the recipe dirty. Scroll back to the name so
/// the test can distinguish revealing the failed input from merely showing its editor.
fn recipe_with_a_bad_tunnel(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let mut saved = entry("rust-dev", idle(), Value::Null);
    saved["tunnels"] = json!([{"sandbox_port": 8080, "host": "localhost", "port": 3000}]);
    let (mut helm, cx) = show(cx, vec![saved]);
    open_editor_with(&mut helm, cx, "recipe-edit-rust-dev", json!([]));
    cx.simulate_resize(size(px(720.), px(560.)));
    settle(cx);
    fill(cx, "recipe-tunnel-0-port", "");
    assert!(draft(cx).tunnels[0].port.is_empty());
    into_view(cx, "recipe-name");
    assert!(bounds(cx, "recipe-tunnel-0-port").top() > bounds(cx, DIALOG_BODY).bottom());
    (helm, cx)
}

/// With Recipes already visible there is no page switch to reset the scroll position.
/// Closing Save must still leave the port and its caption in view without writing the recipe.
#[gpui::test]
fn closing_on_recipes_reveals_the_bad_tunnel(cx: &mut TestAppContext) {
    let (mut helm, cx) = recipe_with_a_bad_tunnel(cx);
    click(cx, "settings-close");
    click(cx, "prompt-confirm");
    assert!(label_of(cx, "recipe-editor-error").is_some_and(|words| words.contains("Tunnel 1")));
    assert!(shows_whole(cx, "recipe-tunnel-0-port", DIALOG_BODY));
    assert!(shows_whole(cx, "recipe-tunnel-0-port-label", DIALOG_BODY));
    assert!(
        super::tests::sent_reads(&mut helm)
            .iter()
            .all(|(_, path)| path == "/api/credentials")
    );
}

/// Leave the first write unanswered so the user can move on before Save reaches the recipe.
fn closing_with_a_bad_tunnel(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext, u64) {
    let (mut helm, cx) = recipe_with_a_bad_tunnel(cx);
    let save = start_a_closing_checkout_save(&mut helm, cx);
    assert!(!drawn(cx, "recipe-editor"));
    (helm, cx, save)
}

/// A closing Save can reach a hidden recipe after another page's write. Show the failed field in
/// the space left by the pinned error and let the user correct it without finding it again.
#[gpui::test]
fn a_closing_save_reveals_the_invalid_recipe_tunnel_field(cx: &mut TestAppContext) {
    let (mut helm, cx, save) = closing_with_a_bad_tunnel(cx);
    helm.reply(save, 204, None);
    settle(cx);
    // Showing Recipes again refreshes its credential picker alongside the checkout read-back.
    // Neither request is a recipe write.
    let mut reads: Vec<_> = super::tests::sent_reads(&mut helm)
        .into_iter()
        .map(|(_, path)| path)
        .collect();
    reads.sort();
    assert_eq!(reads, ["/api/checkout-post-clone", "/api/credentials"]);
    assert!(label_of(cx, "recipe-editor-error").is_some_and(|words| words.contains("Tunnel 1")));
    assert!(shows_whole(cx, "recipe-tunnel-0-port", DIALOG_BODY));
    assert!(shows_whole(cx, "recipe-tunnel-0-port-label", DIALOG_BODY));
    click(cx, "recipe-tunnel-0-port");
    cx.simulate_input("4000");
    settle(cx);
    assert_eq!(draft(cx).tunnels[0].port, "4000");
    assert!(!drawn(cx, "recipe-editor-error"));
    assert_eq!(sent(&mut helm), []);
}

/// Local validation can run well after the question's Save. A search begun during the first
/// write keeps both its text and the keyboard, with a report pointing back to Recipes.
#[gpui::test]
fn a_closing_save_reports_a_bad_recipe_tunnel_without_interrupting_search(cx: &mut TestAppContext) {
    let (mut helm, cx, save) = closing_with_a_bad_tunnel(cx);
    click(cx, "settings-search-field");
    assert!(focus_in(cx, "settings-search-field"));
    cx.simulate_input("idle auto-suspend");
    settle(cx);
    let heading = label_of(cx, "settings-search-heading");
    assert!(
        heading
            .as_ref()
            .is_some_and(|text| text.contains("idle auto-suspend"))
    );
    finish_a_closing_checkout_save(&mut helm, cx, save);
    assert_eq!(super::tests::close_outcome(cx), "Save failed. See Recipes.");
    assert_eq!(label_of(cx, "settings-search-heading"), heading);
    assert!(focus_in(cx, "settings-search-field"));
    keys(cx, "escape");
    assert_eq!(super::tests::heading(cx).as_deref(), Some("Checkouts"));
    super::tests::click_section(cx, Section::Recipes);
    let read = one_command(&mut helm);
    assert_eq!(
        (read.method, read.path.as_str()),
        (Method::Get, "/api/credentials")
    );
    assert!(label_of(cx, "recipe-editor-error").is_some_and(|words| words.contains("Tunnel 1")));
    assert!(draft(cx).tunnels[0].port.is_empty());
    assert_eq!(sent(&mut helm), []);
}

/// New recipe becomes focusable when the saved editor goes away. The user clicked Search during the
/// preceding write, so even before the last draft fails, New recipe must leave the keyboard there.
#[gpui::test]
fn a_later_recipe_save_leaves_focus_in_search(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, vec![entry("rust-dev", idle(), Value::Null)]);
    super::tests::click_section(cx, Section::Terminal);
    fill(cx, super::file_types::ID, "md, pdf");
    super::tests::click_section(cx, Section::AddCustomAgent);
    fill(cx, "custom-agent-name", "Fixture Agent");
    fill(cx, "custom-agent-command", "fixture-agent");
    super::tests::click_section(cx, Section::Recipes);
    open_editor_with(&mut helm, cx, "recipe-edit-rust-dev", json!([]));
    fill(cx, "recipe-disk", "30");
    super::tests::focus_search_before_next_save(&mut helm, cx);
    let save = one_command(&mut helm);
    assert_eq!(
        (save.method, save.path.as_str()),
        (Method::Put, "/api/tensorlake/recipes/rust-dev")
    );
    let mut saved = entry("rust-dev", idle(), Value::Null);
    saved["size"]["disk_gb"] = json!(30);
    super::recipe_tests::push(&mut helm, vec![saved.clone()]);
    helm.reply(save.id, 200, Some(saved));
    settle(cx);
    let (add, _) = crate::test_support::one_command(&mut helm, Method::Post, "/api/custom-agents");
    assert!(drawn(cx, "recipe-new"));
    assert!(crate::test_support::focus_in(cx, "settings-search-field"));
    helm.reply(add, 409, Some(json!("registration changed")));
    settle(cx);
    assert!(drawn(cx, "recipe-new"));
    assert!(crate::test_support::focus_in(cx, "settings-search-field"));
    assert!(super::tests::close_outcome(cx).contains("Add custom agent"));
    assert_eq!(sent(&mut helm), []);
}

/// Closing Settings from another section must not ask about a draft the user cannot see: Settings shows Recipes again
/// behind the question, so the user knows which draft it is about. Specified: with a change typed and Hosts shown,
/// Escape shows Recipes again with the question up and focus on Save, and Settings stays open.
#[gpui::test]
fn a_close_from_another_section_shows_recipes_first(cx: &mut TestAppContext) {
    let (mut helm, cx) = edit_rust_dev(cx);
    fill(cx, "recipe-disk", "30");
    click(cx, section_button(Section::Hosts));
    assert!(
        !drawn(cx, "recipe-editor"),
        "the premise: Recipes is hidden"
    );
    let _ = sent(&mut helm);
    keys(cx, "escape");
    assert!(any_open(cx));
    assert!(drawn(cx, "recipe-editor"), "Recipes is shown again");
    assert_eq!(question(cx).map(|(title, _)| title).as_deref(), Some(CLOSE));
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
}

// ---- Delete --------------------------------------------------------------------------------------------------------

/// Deleting a recipe cancels its builds and deletes its images and snapshots, so it asks first, in the old words, and
/// sends the delete only when confirmed, as the recipe's own work under its key. A new recipe has nothing to delete.
/// Specified: New recipe draws no Delete; on an Edit, Delete asks "Delete recipe rust-dev? …" with Cancel and Delete;
/// Cancel sends nothing; Delete again and confirmed sends `DELETE /api/tensorlake/recipes/rust-dev` under the recipe's
/// key, the form locked meanwhile; the done answer closes the editor with focus on New recipe.
/// The whole warning and both answers must fit at the minimum window size.
#[gpui::test]
fn delete_asks_then_deletes_under_the_recipes_key(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, vec![entry("rust-dev", idle(), Value::Null)]);
    open_editor_with(&mut helm, cx, "recipe-new", json!([]));
    assert!(!drawn(cx, "recipe-delete"), "a new recipe has no Delete");
    click(cx, "recipe-back");
    open_editor_with(&mut helm, cx, "recipe-edit-rust-dev", json!([]));

    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    settle(cx);
    click(cx, "recipe-delete");
    assert_eq!(
        question(cx),
        Some((
            "Delete recipe rust-dev? Any running builds will be cancelled, and snapshots and images built for \
             this recipe will be deleted. If a container is still using an image, delete that container first."
                .to_owned(),
            vec!["Cancel".into(), "Delete".into()]
        ))
    );
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("prompt-cancel"),
        "a risky action starts on Cancel"
    );
    // The footer question's long warning must wrap inside the dialog, where the whole consequence can be read.
    let prompt_bounds = bounds(cx, "prompt");
    let footer_bounds = bounds(cx, "settings-answers");
    assert!(prompt_bounds.left() >= footer_bounds.left());
    assert!(prompt_bounds.right() <= footer_bounds.right());
    let shown = frame(cx);
    let painted = shown
        .iter()
        .flat_map(|node| &node.texts)
        .filter(|line| line.visible_bounds.intersect(&footer_bounds) == line.bounds)
        .map(|line| line.text.to_string())
        .collect::<Vec<_>>()
        .join(" ");
    let warning = question(cx).unwrap().0;
    assert!(painted.contains(&warning), "visible footer text: {painted}");
    for id in ["prompt-cancel", "prompt-confirm"] {
        let answer = shown
            .iter()
            .find(|node| node.element_id.as_deref() == Some(id));
        let answer = answer.unwrap_or_else(|| panic!("{id} was not drawn"));
        let visible = answer.visible_bounds.intersect(&footer_bounds);
        assert_eq!(visible, answer.bounds, "{id}");
    }
    assert!(
        !drawn(cx, "settings-footer-close"),
        "the question owns the footer"
    );
    click(cx, "prompt-cancel");
    assert_eq!(sent(&mut helm), [], "Cancel sends nothing");

    click(cx, "recipe-delete");
    click(cx, "prompt-confirm");
    let delete = one_command(&mut helm);
    assert_eq!(
        (delete.method, delete.path.as_str()),
        (Method::Delete, "/api/tensorlake/recipes/rust-dev")
    );
    assert_eq!(
        recipe_key(cx, "rust-dev").0,
        Some(Work::DeleteRecipe),
        "under the recipe's key"
    );
    // Asked of the drawn controls rather than by typing, which would move focus and so count as moving on.
    assert_eq!(
        available(cx, "recipe-base-Your image"),
        Some(false),
        "the form is locked"
    );
    assert_eq!(available(cx, "recipe-back"), Some(false));
    super::recipe_tests::push(&mut helm, vec![]);
    helm.reply(delete.id, 204, None);
    settle(cx);
    assert!(
        !drawn(cx, "recipe-editor"),
        "the done delete closed the editor"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("recipe-new"));
}

/// The pushed catalog decides where a deleted recipe's Edit went. The next row wins unless
/// the removed row was last. An empty list leaves only New recipe.
#[gpui::test]
fn recipe_delete_returns_to_a_listed_neighbour(cx: &mut TestAppContext) {
    let mut names = vec!["alpha", "beta", "gamma"];
    let rows = |names: &[&str]| {
        names
            .iter()
            .map(|name| entry(name, idle(), Value::Null))
            .collect()
    };
    let (mut helm, cx) = show(cx, rows(&names));
    for (name, target) in [
        ("beta", "recipe-edit-gamma"),
        ("gamma", "recipe-edit-alpha"),
        ("alpha", "recipe-new"),
    ] {
        reach(cx, &format!("recipe-edit-{name}"));
        keys(cx, "space");
        let read = one_command(&mut helm);
        assert_eq!(read.path, "/api/credentials");
        helm.reply(read.id, 200, Some(json!([])));
        settle(cx);
        click(cx, "recipe-delete");
        click(cx, "prompt-confirm");
        let delete = one_command(&mut helm);
        assert_eq!(delete.method, Method::Delete);
        names.retain(|n| *n != name);
        super::recipe_tests::push(&mut helm, rows(&names));
        helm.reply(delete.id, 204, None);
        settle(cx);
        assert_eq!(focused_id(cx).as_deref(), Some(target));
    }
}

/// Only a second explicit answer lets the helm forget a capture whose image
/// is absent. Cancel is the default and leaves the recipe open without
/// resending Delete. Confirm uses the existing recipe operation key.
///
/// The second question takes the first one's place, so the rest of a double-click on Delete lands on "Delete anyway"
/// before anyone can have read the warning. It answers nothing (R-45WFZ).
#[gpui::test]
fn an_unconfirmed_recipe_capture_requires_delete_anyway(cx: &mut TestAppContext) {
    let (mut helm, cx) = edit_rust_dev(cx);
    for confirm in [false, true] {
        click(cx, "recipe-delete");
        let pressed = center(cx, "prompt-confirm");
        click(cx, "prompt-confirm");
        let request = one_command(&mut helm);
        assert_eq!(
            (request.method, request.path.as_str()),
            (Method::Delete, "/api/tensorlake/recipes/rust-dev")
        );
        helm.reply_marked(
            request.id,
            409,
            vec![HelmMarker::RecipeCaptureConfirmation],
            Some(json!("the capture outcome is unknown")),
        );
        settle(cx);
        let (warning, answers) = question(cx).expect("missing capture asks in the footer");
        assert!(
            warning.contains("may be left behind on a container host"),
            "{warning}"
        );
        assert_eq!(answers, ["Cancel", "Delete anyway"]);
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
        assert_eq!(recipe_key(cx, "rust-dev"), (None, None));
        assert!(
            bounds(cx, "prompt-confirm").contains(&pressed),
            "the premise: Delete anyway is where Delete was"
        );
        click_again(cx, pressed);
        assert_eq!(sent(&mut helm), [], "the rest of a double-click");
        assert!(question(cx).is_some(), "and the warning stays up");
        if !confirm {
            click(cx, "prompt-cancel");
            assert!(drawn(cx, "recipe-editor"));
            assert_eq!(sent(&mut helm), []);
        }
    }
    click(cx, "prompt-confirm");
    let delete = one_command(&mut helm);
    assert_eq!(
        (delete.method, delete.path.as_str()),
        (
            Method::Delete,
            "/api/tensorlake/recipes/rust-dev?forget_missing_captures=true"
        )
    );
    assert_eq!(recipe_key(cx, "rust-dev").0, Some(Work::DeleteRecipe));
    helm.reply(delete.id, 204, None);
    settle(cx);
    assert!(!drawn(cx, "recipe-editor"));
}

/// The helm's reason in [`unconfirmed`].
const NOT_SEEN: &str =
    "The saved Tensorlake API key can't see this recipe's sandboxes and snapshots";

/// What the helm lists when no saved key can confirm part of `rust-dev`'s cleanup: a build machine, a create without an
/// answer under the same reserved name, and as many snapshots as `snapshots` names.
fn unconfirmed(snapshots: &[&str]) -> UnconfirmedCleanup {
    let machine = |role, record| RecordedEntry::Machine {
        recipe: "rust-dev".into(),
        role,
        name: "farhelm-build-ab12-rust-dev".into(),
        record,
    };
    let mut entries = vec![
        machine(MachineRole::Build, MachineRecord::Id { id: "sbx-1".into() }),
        machine(
            MachineRole::Preparation,
            MachineRecord::Create { sent_at: 42 },
        ),
    ];
    entries.extend(snapshots.iter().map(|id| RecordedEntry::Snapshot {
        recipe: "rust-dev".into(),
        id: (*id).into(),
    }));
    UnconfirmedCleanup {
        reason: NOT_SEEN.into(),
        entries,
    }
}

/// Refuse the Delete `request` with `cleanup`, marked as the offer to forget it.
fn refuse_unconfirmed(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    request: u64,
    cleanup: &UnconfirmedCleanup,
) {
    helm.reply_marked(
        request,
        409,
        vec![HelmMarker::TensorlakeForget],
        Some(serde_json::to_value(cleanup).unwrap()),
    );
    settle(cx);
}

/// One question has to cover everything the helm could not confirm, and its answer nothing else: a snapshot that turns
/// up later may still cost money and was never shown (R-MSEN9). The container question before it was answered once and
/// must not be lost by asking again.
/// Specified: after "Delete anyway" to the container question, a marked refusal asks again in the footer, starting on
/// Cancel, naming each machine and snapshot with its recipe, the reason and the way out. Its answer sends both
/// consents, with exactly the list shown. A refusal with a longer list asks again and sends the new list. Cancel sends
/// nothing and keeps the editor.
#[gpui::test]
fn a_recipe_is_forgotten_only_with_the_entries_the_question_named(cx: &mut TestAppContext) {
    let (mut helm, cx) = edit_rust_dev(cx);
    click(cx, "recipe-delete");
    click(cx, "prompt-confirm");
    let delete = one_command(&mut helm);
    assert_eq!(delete.body, None, "a first Delete carries no consent");
    helm.reply_marked(
        delete.id,
        409,
        vec![HelmMarker::RecipeCaptureConfirmation],
        Some(json!("the capture outcome is unknown")),
    );
    settle(cx);
    click(cx, "prompt-confirm");
    let mut delete = one_command(&mut helm);
    for snapshots in [&["snap-1"][..], &["snap-1", "snap-2"]] {
        let cleanup = unconfirmed(snapshots);
        refuse_unconfirmed(&mut helm, cx, delete.id, &cleanup);
        let (words, answers) = question(cx).expect("the footer asks");
        let named: Vec<String> = snapshots
            .iter()
            .map(|id| format!("snapshot {id} for recipe rust-dev"))
            .collect();
        assert_eq!(
            words,
            format!(
                "Delete recipe rust-dev anyway? {NOT_SEEN}. Farhelm can't confirm that these were deleted: build \
                 sandbox farhelm-build-ab12-rust-dev (sbx-1) for recipe rust-dev, preparation sandbox \
                 farhelm-build-ab12-rust-dev (may not have been created) for recipe rust-dev, {}. If you save a key \
                 that can see them, Farhelm can delete them. Delete anyway tries the deletion once more with the \
                 currently saved key. Anything that still can't be confirmed is forgotten with the recipe, and may \
                 still exist and cost money. Check your Tensorlake account.",
                named.join(", ")
            )
        );
        assert_eq!(answers, ["Cancel", "Delete anyway"]);
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
        assert_eq!(recipe_key(cx, "rust-dev"), (None, None));
        click(cx, "prompt-confirm");
        delete = one_command(&mut helm);
        assert_eq!(
            (delete.method, delete.path.as_str()),
            (
                Method::Delete,
                "/api/tensorlake/recipes/rust-dev?forget_missing_captures=true"
            )
        );
        assert_eq!(
            delete.body,
            Some(json!({ "forget": serde_json::to_value(&cleanup.entries).unwrap() }))
        );
    }
    refuse_unconfirmed(&mut helm, cx, delete.id, &unconfirmed(&[]));
    keys(cx, "enter");
    assert_eq!(sent(&mut helm), [], "Enter keeps the recipe");
    assert!(drawn(cx, "recipe-editor"));
}

/// A recipe usually leaves one snapshot, so the question has to read right for one entry too, and a reason in
/// Tensorlake's own words can end with a period.
/// Specified: with one entry, the question speaks of it in the singular, and still says that it may exist and cost
/// money. A reason that ends with a period gets no second one.
#[gpui::test]
fn the_recipe_question_reads_right_for_one_entry(cx: &mut TestAppContext) {
    let (mut helm, cx) = edit_rust_dev(cx);
    click(cx, "recipe-delete");
    click(cx, "prompt-confirm");
    let delete = one_command(&mut helm);
    let mut cleanup = unconfirmed(&["snap-1"]);
    cleanup.entries.drain(..2);
    cleanup.reason = "Tensorlake rejected the API key (HTTP 401): Key revoked.".into();
    refuse_unconfirmed(&mut helm, cx, delete.id, &cleanup);
    let (words, _) = question(cx).expect("the footer asks");
    assert_eq!(
        words,
        "Delete recipe rust-dev anyway? Tensorlake rejected the API key (HTTP 401): Key revoked. Farhelm can't confirm \
         that snapshot snap-1 for recipe rust-dev was deleted. If you save a key that can see it, Farhelm can delete \
         it. Delete anyway tries the deletion once more with the currently saved key. If deletion still can't be \
         confirmed, Farhelm forgets it with the recipe, and it may still exist and cost money. Check your Tensorlake account."
    );
}

/// The marker alone does not make a question: without a list there is nothing the user could agree to. The open editor
/// has its own Delete and no Edit, so its words must not send the user to one.
/// Specified: a marked refusal without a readable list keeps the editor open, asks nothing, and says that the recipe
/// stays and to try Delete again.
#[gpui::test]
fn an_offer_without_a_list_leaves_words_in_the_open_editor(cx: &mut TestAppContext) {
    let (mut helm, cx) = edit_rust_dev(cx);
    click(cx, "recipe-delete");
    click(cx, "prompt-confirm");
    let delete = one_command(&mut helm);
    helm.reply_marked(
        delete.id,
        409,
        vec![HelmMarker::TensorlakeForget],
        Some(json!("not a list")),
    );
    settle(cx);
    assert!(question(cx).is_none(), "nothing to agree to");
    assert_eq!(
        label_of(cx, "recipe-editor-error").as_deref(),
        Some(
            "Recipe rust-dev was not deleted. Farhelm can't confirm that all of its Tensorlake sandboxes and snapshots \
             were deleted. Try Delete again."
        )
    );
}

/// The inline question belongs where the user pressed Delete, so it opens there even after they moved on, but it may
/// not take their focus (R-4F46F).
/// Specified: Tab while the Delete is out, then the marked refusal: the question is drawn, and focus stays.
#[gpui::test]
fn the_recipes_offer_to_forget_takes_no_focus_from_a_user_who_moved_on(cx: &mut TestAppContext) {
    let (mut helm, cx) = edit_rust_dev(cx);
    click(cx, "recipe-delete");
    click(cx, "prompt-confirm");
    let delete = one_command(&mut helm);
    keys(cx, "tab");
    let put = focused_id(cx);
    refuse_unconfirmed(&mut helm, cx, delete.id, &unconfirmed(&["snap-1"]));
    assert!(question(cx).is_some(), "the question waits in its place");
    assert_eq!(focused_id(cx), put);
}

/// With the editor closed there is nothing to ask in, and the reply's body is a list for the app, not words for the
/// user. The row must still say what is left and where to go (R-G6YCY).
/// Specified: Settings closed while the Delete is out, then the marked refusal: the recipe's row names the entries and
/// Delete in words, and no JSON is drawn.
#[gpui::test]
fn an_unconfirmed_recipe_delete_after_the_editor_closed_shows_words_on_the_row(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx) = edit_rust_dev(cx);
    click(cx, "recipe-delete");
    click(cx, "prompt-confirm");
    let delete = one_command(&mut helm);
    click(cx, "settings-close");
    assert!(!any_open(cx), "the premise: nothing is left open");
    let mut cleanup = unconfirmed(&["snap-1"]);
    cleanup.entries.drain(..2);
    refuse_unconfirmed(&mut helm, cx, delete.id, &cleanup);
    open_settings(cx);
    click(cx, section_button(Section::Recipes));
    answer_account(&mut helm, cx, true);
    assert_eq!(
        label_of(cx, "recipe-rust-dev-build-error").as_deref(),
        Some(
            "Recipe rust-dev was not deleted. The saved Tensorlake API key can't see this recipe's sandboxes and \
             snapshots. Farhelm can't confirm that snapshot snap-1 for recipe rust-dev was deleted. To try again, use \
             Edit, then Delete."
        )
    );
    assert!(!painted(cx).contains("\"kind\""));
}

/// The helm refuses a delete at once while the recipe is in use or already being deleted; the user needs its words
/// where they pressed Delete, and the row must not show them again once the editor closes, as for a refused save.
/// Specified: a 409 keeps the editor open with the helm's words and an editable form, and the recipe's key keeps no
/// refusal. The button shows progress only until the reply so the user knows they can try again.
#[gpui::test]
fn a_refused_delete_stays_in_the_editor(cx: &mut TestAppContext) {
    let (mut helm, cx) = edit_rust_dev(cx);
    click(cx, "recipe-delete");
    click(cx, "prompt-confirm");
    let delete = one_command(&mut helm);
    assert_eq!(label_of(cx, "recipe-delete").as_deref(), Some("Deleting…"));
    let reason = "recipe rust-dev is already being deleted";
    helm.reply(delete.id, 409, Some(json!(reason)));
    settle(cx);
    assert!(drawn(cx, "recipe-editor"));
    assert_eq!(label_of(cx, "recipe-delete").as_deref(), Some("Delete"));
    assert_eq!(label_of(cx, "recipe-editor-error").as_deref(), Some(reason));
    assert_eq!(
        recipe_key(cx, "rust-dev"),
        (None, None),
        "the refusal left the key"
    );
    fill(cx, "recipe-disk", "30");
    assert_eq!(draft(cx).disk_gb, "30", "editable again");
}

/// Podman can explain an image removal failure over several lines. Whether the editor
/// or the row receives the refusal, the alert must keep the output readable.
fn check_delete_output(cx: &mut TestAppContext, close_editor: bool) {
    let (mut helm, cx) = edit_rust_dev(cx);
    click(cx, "recipe-delete");
    click(cx, "prompt-confirm");
    let delete = one_command(&mut helm);
    if close_editor {
        click(cx, "settings-close");
        assert!(!any_open(cx));
    }
    let reason = "Image removal failed\nImage in use";
    helm.reply(delete.id, 409, Some(json!(reason)));
    settle(cx);
    let id = if close_editor {
        open_settings(cx);
        click(cx, section_button(Section::Recipes));
        answer_account(&mut helm, cx, true);
        "recipe-rust-dev-build-error"
    } else {
        "recipe-editor-error"
    };
    let label = label_of(cx, id).expect("the refusal reaches the remaining surface");
    assert!(label.contains(reason), "{label}");
    let words = painted(cx);
    assert!(
        words.contains("Image in use") && !words.contains("<U+000A>"),
        "{words}"
    );
}

/// A user who stays in the editor must see both lines before retrying Delete there.
#[gpui::test]
fn a_delete_failure_keeps_output_lines_in_the_editor(cx: &mut TestAppContext) {
    check_delete_output(cx, false);
}

/// Closing Settings leaves the recipe row responsible for showing the same output.
#[gpui::test]
fn a_delete_failure_keeps_output_lines_on_the_recipe_row(cx: &mut TestAppContext) {
    check_delete_output(cx, true);
}

/// The hosts a list draws, as assistive technology hears them, in order. `id` is the element id of the box around the
/// list (`recipe-users` before Delete, `recipe-in-use` after a refusal). Hosts must be announced as a list, or a screen
/// reader cannot say how many there are, so this also checks that one with the list role is drawn exactly when hosts
/// are.
fn listed_hosts(cx: &mut VisualTestContext, id: &str) -> Vec<String> {
    let line = format!("{id}-");
    let list = format!("{id}-list");
    let nodes = frame(cx);
    let has_list = nodes.iter().any(|node| {
        node.role == Some(gpui::Role::List) && node.element_id.as_deref() == Some(list.as_str())
    });
    let hosts: Vec<String> = nodes
        .into_iter()
        .filter(|node| {
            node.role == Some(gpui::Role::ListItem)
                && node
                    .element_id
                    .as_deref()
                    .is_some_and(|element| element.starts_with(&line))
        })
        .filter_map(|node| node.label.map(|label| label.to_string()))
        .collect();
    assert_eq!(has_list, !hosts.is_empty(), "{id} is announced as a list");
    hosts
}

/// A recipe can't be deleted while a host uses it, so the user should learn that, and which hosts to look for, before
/// pressing Delete rather than from a refusal (R-M101V). The list only advises: it can lag, so it never takes Delete
/// away.
/// Specified: the editor lists exactly the pushed hosts made from its recipe, one a session owns included, and says to
/// delete them in the Hosts panel. Delete's question counts them and still offers Delete. The list follows the pushed
/// hosts and goes with the last of them. A new recipe shows no list.
#[gpui::test]
fn the_editor_lists_the_hosts_using_its_recipe_before_delete(cx: &mut TestAppContext) {
    let own = made_from(4, "gpubox", "rust-dev", false);
    let (mut helm, cx) = show_with_hosts(
        cx,
        vec![entry("rust-dev", idle(), Value::Null)],
        &[
            host(1, "local", connected()),
            own.clone(),
            made_from(5, "other", "web", false),
            made_from(6, "session box", "rust-dev", true),
        ],
    );
    open_editor_with(&mut helm, cx, "recipe-new", json!([]));
    assert!(
        !drawn(cx, "recipe-users-group"),
        "a new recipe has no hosts"
    );
    click(cx, "recipe-back");
    open_editor_with(&mut helm, cx, "recipe-edit-rust-dev", json!([]));
    assert_eq!(listed_hosts(cx, "recipe-users"), ["gpubox", "session box"]);
    assert!(
        painted(cx).contains("Delete these hosts in the Hosts panel first."),
        "{}",
        painted(cx)
    );
    click(cx, "recipe-delete");
    let (title, answers) = question(cx).expect("Delete still asks");
    assert!(
        title.starts_with(
            "Delete recipe rust-dev? 2 hosts use it. Delete them in the Hosts panel first, or this will be refused. \
             Any running"
        ),
        "{title}"
    );
    assert_eq!(answers, ["Cancel", "Delete"]);
    click(cx, "prompt-cancel");

    push_hosts(&mut helm, &[own], cx);
    assert_eq!(listed_hosts(cx, "recipe-users"), ["gpubox"]);
    click(cx, "recipe-delete");
    let (title, _) = question(cx).expect("Delete still asks");
    assert!(
        title.contains(
            "? A host uses it. Delete that host in the Hosts panel first, or this will be refused. Any"
        ),
        "{title}"
    );
    click(cx, "prompt-cancel");
    push_hosts(&mut helm, &[], cx);
    assert!(!drawn(cx, "recipe-users-group"), "the last host went");
}

/// The helm's refusal is the complete answer to "what is in the way", so the editor has to show every host in it, even
/// ones the app's own list missed (R-M101V). It is told from the route's other 409s by its marker, and the reply is the
/// file the helm's own test produces.
/// Specified: with no host known, a delete refused with the shared in-use reply keeps the editor open, says how many
/// hosts use the recipe and to delete them in the Hosts panel. It lists each host by its row's name if known,
/// otherwise by the reply's. The recipe's key keeps no refusal, and an edit takes the refusal away.
#[gpui::test]
fn a_delete_refused_over_hosts_lists_every_one_of_them(cx: &mut TestAppContext) {
    let recipe = vec![entry("rust-dev", idle(), Value::Null)];
    let (mut helm, cx) = show_with_hosts(cx, recipe, &[host(1, "local", connected())]);
    open_editor_with(&mut helm, cx, "recipe-edit-rust-dev", json!([]));
    assert!(
        !drawn(cx, "recipe-users-group"),
        "the premise: the app knows of no host using the recipe"
    );
    click(cx, "recipe-delete");
    click(cx, "prompt-confirm");
    let delete = one_command(&mut helm);
    helm.reply_marked(
        delete.id,
        409,
        vec![HelmMarker::RecipeInUse],
        Some(
            serde_json::from_str(include_str!(
                "../../../../farhelm-helm/http-contract/recipe-in-use.json"
            ))
            .unwrap(),
        ),
    );
    settle(cx);
    assert!(drawn(cx, "recipe-editor"));
    assert_eq!(
        label_of(cx, "recipe-editor-error").as_deref(),
        Some(
            "Recipe rust-dev can't be deleted because 2 hosts use it. Delete them in the Hosts panel, then try again."
        )
    );
    assert_eq!(
        listed_hosts(cx, "recipe-in-use"),
        ["farhelm-host-k7q2-host7-m3x9", "gpu box"]
    );
    assert_eq!(recipe_key(cx, "rust-dev"), (None, None));

    push_hosts(&mut helm, &[made_from(7, "renamed", "rust-dev", false)], cx);
    assert_eq!(
        listed_hosts(cx, "recipe-in-use"),
        ["renamed", "gpu box"],
        "a host the app has goes by its row's name"
    );
    fill(cx, "recipe-disk", "30");
    assert!(!drawn(cx, "recipe-in-use"), "an edit drops the refusal");
}

/// One host is a sentence of its own, and a reply this build can't read as a list must still reach the user.
/// Specified: a marked refusal with one host says "a host uses it"; a marked refusal whose body isn't the list shows
/// that body as the words of an ordinary refusal.
#[gpui::test]
fn a_delete_refused_over_one_host_or_an_unreadable_list(cx: &mut TestAppContext) {
    let (mut helm, cx) = edit_rust_dev(cx);
    for (body, shown, listed) in [
        (
            json!({ "hosts": [{ "id": 9, "name": "solo" }] }),
            "Recipe rust-dev can't be deleted because a host uses it. Delete that host in the Hosts panel, \
             then try again.",
            vec!["solo"],
        ),
        (json!("in use somehow"), "in use somehow", vec![]),
    ] {
        click(cx, "recipe-delete");
        click(cx, "prompt-confirm");
        let delete = one_command(&mut helm);
        helm.reply_marked(delete.id, 409, vec![HelmMarker::RecipeInUse], Some(body));
        settle(cx);
        assert_eq!(label_of(cx, "recipe-editor-error").as_deref(), Some(shown));
        assert_eq!(listed_hosts(cx, "recipe-in-use"), listed);
    }
}

/// A long list must neither be cut short nor push the editor's answers off a small window: it scrolls in place.
/// Specified: at the minimum window size and for a recipe with the longest name, a refusal naming 40 hosts keeps all 40
/// in the list, the footer's own scroll area cuts none of the list off, and Delete, Cancel and Save stay fully visible
/// under it; the last host starts out of sight, and with the list focused by Tab, End brings it into view.
#[gpui::test]
fn a_long_list_of_hosts_scrolls_above_the_answers(cx: &mut TestAppContext) {
    // 32 characters, the longest name a recipe can have, so the refusal's sentence is as long as it gets.
    let longest = entry("rust-dev-with-the-longest-name-1", idle(), Value::Null);
    let (mut helm, cx) = show(cx, vec![longest]);
    open_editor_with(
        &mut helm,
        cx,
        "recipe-edit-rust-dev-with-the-longest-name-1",
        json!([]),
    );
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    settle(cx);
    click(cx, "recipe-delete");
    click(cx, "prompt-confirm");
    let delete = one_command(&mut helm);
    let names: Vec<String> = (1..=40).map(|id| format!("sandbox-{id}")).collect();
    let hosts: Vec<Value> = names
        .iter()
        .zip(1..)
        .map(|(name, id)| json!({ "id": id, "name": name }))
        .collect();
    helm.reply_marked(
        delete.id,
        409,
        vec![HelmMarker::RecipeInUse],
        Some(json!({ "hosts": hosts })),
    );
    settle(cx);
    assert_eq!(listed_hosts(cx, "recipe-in-use"), names);
    let notices = bounds(cx, "settings-notices");
    let list = bounds(cx, "recipe-in-use");
    assert_eq!(notices.intersect(&list), list, "the list isn't cut off");
    let shown = frame(cx);
    for id in ["recipe-delete", "recipe-cancel", "recipe-save"] {
        let answer = shown
            .iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .unwrap_or_else(|| panic!("{id} was not drawn"));
        assert_eq!(answer.visible_bounds, answer.bounds, "{id}");
    }

    let last = |cx: &mut VisualTestContext| {
        frame(cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some("recipe-in-use-40"))
            .expect("the last host is in the list")
    };
    let hidden = last(cx);
    assert_ne!(
        hidden.visible_bounds, hidden.bounds,
        "the premise: the last host starts below the list's edge"
    );
    reach(cx, "recipe-in-use");
    keys(cx, "end");
    let reached = last(cx);
    assert_eq!(reached.visible_bounds, reached.bounds, "End shows it");
}

/// Settings closes at once while a delete is out, and the helm's last check comes after cleanup, so a refusal over
/// hosts can arrive with no editor to list them. The recipe's row is then the only place left to say it, and the reply
/// is data the user must never be shown raw (R-M101V). Names can be in any script, so two of them run together in the
/// app's words could be drawn in the wrong order (R-N9C6S).
/// Specified: Settings closed while the delete is out, then the shared in-use reply. With one of its hosts pushed under a
/// right-to-left name of its own, opening Recipes again shows the row's refusal with that name, the helm's name for the
/// host the app doesn't have, each painted in its own isolate, and Hosts; nothing on screen holds the reply's JSON.
#[gpui::test]
fn a_delete_refused_over_hosts_after_the_editor_closed_names_them_on_the_row(
    cx: &mut TestAppContext,
) {
    let recipe = vec![entry("rust-dev", idle(), Value::Null)];
    // The host list has to be known before the push below, since a change to a list the app never got is ignored.
    let (mut helm, cx) = show_with_hosts(cx, recipe, &[host(1, "local", connected())]);
    open_editor_with(&mut helm, cx, "recipe-edit-rust-dev", json!([]));
    click(cx, "recipe-delete");
    click(cx, "prompt-confirm");
    let delete = one_command(&mut helm);
    click(cx, "settings-close");
    assert!(!any_open(cx), "the premise: nothing is left open");
    helm.reply_marked(
        delete.id,
        409,
        vec![HelmMarker::RecipeInUse],
        Some(
            serde_json::from_str(include_str!(
                "../../../../farhelm-helm/http-contract/recipe-in-use.json"
            ))
            .unwrap(),
        ),
    );
    settle(cx);
    let alias = "\u{5d0}\u{5d1}\u{5d2}";
    push_hosts(&mut helm, &[made_from(7, alias, "rust-dev", false)], cx);
    open_settings(cx);
    click(cx, section_button(Section::Recipes));
    answer_account(&mut helm, cx, true);
    let line = label_of(cx, "recipe-rust-dev-build-error").expect("the row shows the refusal");
    assert_eq!(
        line,
        format!(
            "Recipe rust-dev wasn't deleted because hosts use it: {alias}, gpu box. Delete them in the Hosts panel, \
             then try again."
        )
    );
    // A narrow window may wrap the sentence, so each name is looked for on any painted line.
    let lines: Vec<String> = frame(cx)
        .into_iter()
        .flat_map(|node| node.texts.into_iter().map(|line| line.text.to_string()))
        .collect();
    for name in [alias, "gpu box"] {
        assert!(
            lines.iter().any(|line| paints_isolated(line, name)),
            "{name:?} in {lines:?}"
        );
    }
    let shown = painted(cx);
    assert!(!shown.contains("\"hosts\""), "{shown}");
}

/// The helm answers a delete within 20 seconds; a cleanup still running then carries on, and the helm says so with a
/// 504. The old app had no bound, so this is this app's decision (see "Deviations" in the parity doc): the editor has
/// nothing left to edit, so it closes, and the helm's words stay on the recipe's key, where the row shows them until
/// the push takes the recipe away. Specified: a 504 closes the editor, and the row's line under its build shows the
/// helm's words.
#[gpui::test]
fn a_delete_that_carries_on_closes_the_editor_and_the_row_says_so(cx: &mut TestAppContext) {
    let (mut helm, cx) = edit_rust_dev(cx);
    click(cx, "recipe-delete");
    click(cx, "prompt-confirm");
    let delete = one_command(&mut helm);
    let words = "recipe rust-dev's cleanup did not finish within 20 seconds; the deletion carries on, and the recipe \
                 leaves the recipe list once it is deleted; if it is still listed later, delete it again to see why";
    helm.reply(delete.id, 504, Some(json!(words)));
    settle(cx);
    assert!(!drawn(cx, "recipe-editor"), "the editor closed");
    assert_eq!(
        label_of(cx, "recipe-rust-dev-build-error").as_deref(),
        Some(words)
    );
}

/// The recipe's key admits one request at a time, and the row's build holds it while it is out; a confirmed Delete
/// that sends nothing must say why where it was pressed. Specified: with the recipe's build out, a confirmed Delete
/// sends nothing, the editor stays open and its error line reads "Not deleted: " and the operation store's shared
/// reason.
#[gpui::test]
fn a_delete_while_the_recipes_build_is_out_says_why_and_sends_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, vec![entry("rust-dev", idle(), Value::Null)]);
    click(cx, "recipe-build-rust-dev");
    let _build = one_command(&mut helm);
    // The editor's credential read waits behind the build, since the helm answers in order; Delete needs no answer.
    click(cx, "recipe-edit-rust-dev");
    assert_eq!(
        one_command(&mut helm).path,
        "/api/credentials",
        "the premise"
    );
    assert_eq!(
        recipe_key(cx, "rust-dev").0,
        Some(Work::Save),
        "the premise: the build is out on the recipe's key"
    );
    click(cx, "recipe-delete");
    click(cx, "prompt-confirm");
    assert_eq!(sent(&mut helm), [], "nothing more went out");
    assert!(drawn(cx, "recipe-editor"));
    assert_eq!(
        label_of(cx, "recipe-editor-error"),
        Some(format!(
            "Not deleted: {}",
            crate::operations::NotStarted::BUSY_REASON
        ))
    );
}

/// R-2805S: nothing closes a confirmation it did not open, and Keep editing is the user taking
/// back the leave or the close, not answering the Delete. Before this was aligned with Settings' close and custom
/// agents, merely asking the recipe editor's leave question took the Delete question away, so Keep editing came back
/// to a footer without it. Specified: with a change typed and Delete asked, Back's leave question, and then Settings'
/// close question, each leave the Delete question drawn behind them; each one's Keep editing sends nothing and returns
/// to the editor with the Delete question still up; that question still answers, and its Delete sends
/// `DELETE /api/tensorlake/recipes/rust-dev`.
#[gpui::test]
fn keep_editing_keeps_an_unanswered_delete_question(cx: &mut TestAppContext) {
    let (mut helm, cx) = edit_rust_dev(cx);
    change_and_ask_delete(cx);
    for over in [Over::Leave, Over::Close] {
        // Asserts, among its premises, that asking left the Delete question in the footer.
        ask_over_delete(cx, over);
        let title = over.title();
        // Keep editing is the first answer and Save the last, so two steps back from Save.
        keys(cx, "shift-tab shift-tab");
        assert_eq!(
            focused_label(cx).as_deref(),
            Some("Keep editing"),
            "{title}: the premise: Keep editing has focus"
        );
        keys(cx, "enter");
        assert!(
            !painted(cx).contains(title),
            "{title}: Keep editing took the question away"
        );
        assert!(
            any_open(cx) && drawn(cx, "recipe-editor"),
            "{title}: the editor stays"
        );
        assert!(
            painted(cx).contains(DELETE_ASKED),
            "{title}: the Delete question is still up"
        );
        assert_eq!(draft(cx).disk_gb, "30", "{title}: the draft is kept");
    }
    assert_eq!(sent(&mut helm), [], "Keep editing sends nothing");
    click(cx, "prompt-confirm");
    let delete = one_command(&mut helm);
    assert_eq!(
        (delete.method, delete.path.as_str()),
        (Method::Delete, "/api/tensorlake/recipes/rust-dev"),
        "the kept Delete question still answers"
    );
}

/// The leave question's Save is the newer answer, so it takes an unanswered Delete question away, as Settings' close
/// does (`a_close_save_takes_an_unanswered_delete_question_away`): a Delete still answerable after the user chose to
/// save could delete what they just kept. Specified: with a change typed and Delete asked, Back's leave question opens
/// with the Delete question still behind it; its Save sends the update, and the Delete question is gone while the save
/// is out.
#[gpui::test]
fn the_leave_questions_save_takes_an_unanswered_delete_question_away(cx: &mut TestAppContext) {
    let (mut helm, cx) = edit_rust_dev(cx);
    change_and_ask_delete(cx);
    ask_over_delete(cx, Over::Leave);
    keys(cx, "enter");
    let update = one_command(&mut helm);
    assert_eq!(
        (update.method, update.path.as_str()),
        (Method::Put, "/api/tensorlake/recipes/rust-dev"),
        "the leave question's Save sent the update"
    );
    assert!(drawn(cx, "recipe-editor"), "the editor waits for the save");
    assert!(
        !painted(cx).contains(DELETE_ASKED),
        "the unanswered Delete question is gone"
    );
}

// ---- Closing while work is out -------------------------------------------------------------------------------------

/// An unanswered inline Delete confirmation must not outlive a newer answer: once the close question's Save sends the
/// recipe, a Delete still answerable in the footer could delete what the person just chose to keep (as a custom
/// agent's Save takes its own Delete question away, `custom_agents.rs` `Editor::save`). Specified: with a change typed
/// and the inline Delete asked, Escape from a field asks the close question with the Delete question still behind it;
/// its Save sends the update, and the Delete confirmation is gone.
#[gpui::test]
fn a_close_save_takes_an_unanswered_delete_question_away(cx: &mut TestAppContext) {
    let (mut helm, cx) = edit_rust_dev(cx);
    change_and_ask_delete(cx);
    ask_over_delete(cx, Over::Close);
    keys(cx, "enter");
    let update = one_command(&mut helm);
    assert_eq!(update.method, Method::Put, "the close Save sent the update");
    assert!(
        !painted(cx).contains(DELETE_ASKED),
        "the unanswered Delete question is gone"
    );
}

/// R-32JTB: waiting for the helm's round trip before Settings closes is accepted, so a close asked while
/// the recipe's save is out asks nothing about a draft already on its way, and waits for it. Specified: with an update
/// out, Escape asks nothing, sends nothing more and leaves Settings open; the done answer closes Settings.
#[gpui::test]
fn a_close_while_the_save_is_out_waits_for_it(cx: &mut TestAppContext) {
    let (mut helm, cx) = edit_rust_dev(cx);
    fill(cx, "recipe-disk", "30");
    click(cx, "recipe-save");
    let save = one_command(&mut helm);
    leave_by(cx, Leave::Escape);
    assert_eq!(question(cx), None, "Escape waits for the save");
    assert_eq!(sent(&mut helm), [], "one save went out");
    assert!(any_open(cx), "Settings waits for the save");
    helm.reply(save.id, 200, Some(entry("rust-dev", idle(), Value::Null)));
    settle(cx);
    assert!(!any_open(cx), "the done save let the close go on");
}

/// A close while a delete is out has nothing to ask: the recipe is going, and the delete goes on in the operation
/// store as a save does. Specified: with a change typed and a confirmed delete out, Escape closes Settings at once with
/// no question.
#[gpui::test]
fn a_close_while_the_delete_is_out_closes_at_once(cx: &mut TestAppContext) {
    let (mut helm, cx) = edit_rust_dev(cx);
    fill(cx, "recipe-disk", "30");
    click(cx, "recipe-delete");
    click(cx, "prompt-confirm");
    let delete = one_command(&mut helm);
    assert_eq!(delete.method, Method::Delete, "the premise");
    assert_eq!(draft(cx).disk_gb, "30", "the premise: unsaved changes");
    leave_by(cx, Leave::Escape);
    assert!(!any_open(cx), "Settings closed without asking");
}

/// The close question's Save already closes Settings when its saves are done, so a second Escape while that Save runs
/// must not ask again or close early over the save. Specified: Escape then the question's Save sends the update; while
/// it is out, Escape asks nothing and Settings stays open; the done save closes Settings.
#[gpui::test]
fn a_second_close_during_the_close_save_asks_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx) = edit_rust_dev(cx);
    fill(cx, "recipe-disk", "30");
    leave_by(cx, Leave::Escape);
    click(cx, "prompt-confirm");
    let save = one_command(&mut helm);
    leave_by(cx, Leave::Escape);
    assert_eq!(question(cx), None, "not asked again");
    assert!(any_open(cx));
    helm.reply(save.id, 200, Some(entry("rust-dev", idle(), Value::Null)));
    settle(cx);
    assert!(!any_open(cx), "the close Save finished the close");
}

/// A close that waited on a save the helm then refuses must not close over the refusal or ask to resend what the helm
/// just refused. Specified: Escape while the save is out asks nothing; a 409 keeps Settings open on the editor with the
/// helm's words and its ordinary Save, and still asks nothing.
#[gpui::test]
fn a_refused_save_keeps_a_waiting_close_open_on_the_editor(cx: &mut TestAppContext) {
    let (mut helm, cx) = edit_rust_dev(cx);
    fill(cx, "recipe-disk", "30");
    click(cx, "recipe-save");
    let save = one_command(&mut helm);
    leave_by(cx, Leave::Escape);
    assert_eq!(question(cx), None, "the premise: the close waits");
    helm.reply(
        save.id,
        409,
        Some(json!("the recipe rust-dev is being deleted")),
    );
    settle(cx);
    assert!(any_open(cx), "the refusal keeps Settings open");
    assert_eq!(question(cx), None, "and asks nothing");
    assert_eq!(
        label_of(cx, "recipe-editor-error").as_deref(),
        Some("the recipe rust-dev is being deleted")
    );
    assert!(drawn(cx, "recipe-save"));
}

/// Start both Discard cases with the same edit and unanswered Delete. Returning to Recipes
/// reads the credential catalog again. Its answer has to wait behind the checkout reload.
fn recipe_delete_with_reload(
    cx: &mut TestAppContext,
) -> (FakeHelm, &mut VisualTestContext, u64, u64) {
    let (mut helm, cx) = edit_rust_dev(cx);
    super::tests::load_empty_checkouts(&mut helm, cx);
    let reload = super::tests::refuse_folder_away_from_checkouts(&mut helm, cx);
    super::tests::click_section(cx, Section::Recipes);
    let (catalog, _) = crate::test_support::one_command(&mut helm, Method::Get, "/api/credentials");
    change_and_ask_delete(cx);
    (helm, cx, reload, catalog)
}

/// An unanswered Delete belongs to the recipe editor. Discarding its draft must drop both,
/// even when the checkout refusal keeps Settings open and the user can go back to Recipes.
#[gpui::test]
fn discard_drops_a_listed_recipe_and_its_delete_question(cx: &mut TestAppContext) {
    let (mut helm, cx, reload, catalog) = recipe_delete_with_reload(cx);
    ask_over_delete(cx, Over::Close);
    assert_eq!(
        label_of(cx, "settings-close-unsaved").as_deref(),
        Some("Unsaved: Checkout settings, Recipe")
    );
    super::tests::discard_after_matching_reload(&mut helm, cx, reload);
    helm.reply(catalog, 200, Some(json!([])));
    settle(cx);
    assert_eq!(sent(&mut helm), [], "nothing saved or deleted");
    super::tests::click_section(cx, Section::Recipes);
    assert!(drawn(cx, "recipes-list"));
    assert!(!drawn(cx, "recipe-editor"));
    assert!(!drawn(cx, "prompt"));
    click(cx, "settings-close");
    assert!(!any_open(cx));
}

/// A recipe whose Delete is out was never listed for Discard. If the checkout refusal keeps Settings
/// open and Delete fails, its editor must still have the user's draft and show why Delete failed.
#[gpui::test]
fn discard_leaves_a_recipe_being_deleted_alone_after_a_checkout_refusal(cx: &mut TestAppContext) {
    let (mut helm, cx, reload, catalog) = recipe_delete_with_reload(cx);
    click(cx, "prompt-confirm");
    let delete = one_command(&mut helm);
    assert_eq!(delete.method, Method::Delete);
    assert_eq!(draft(cx).disk_gb, "30");
    super::tests::click_section(cx, Section::AddCustomAgent);
    fill(cx, "custom-agent-name", "Fixture Agent");
    super::tests::ask_to_close_over_a_draft(cx);
    assert_eq!(
        label_of(cx, "settings-close-unsaved").as_deref(),
        Some("Unsaved: Checkout settings, Add custom agent")
    );
    super::tests::discard_after_matching_reload(&mut helm, cx, reload);
    helm.reply(catalog, 200, Some(json!([])));
    settle(cx);
    assert_eq!(draft(cx).disk_gb, "30");
    let reason = "recipe is still in use";
    helm.reply(delete.id, 409, Some(json!(reason)));
    settle(cx);
    super::tests::click_section(cx, Section::Recipes);
    assert_eq!(label_of(cx, "recipe-editor-error").as_deref(), Some(reason));
    assert_eq!(draft(cx).disk_gb, "30");
}
