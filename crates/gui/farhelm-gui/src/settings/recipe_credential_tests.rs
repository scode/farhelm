//! Tests of the recipe editor's credential choices over the helm client's fake: the catalog's read as the editor opens
//! and its Retry, the GitHub token and each agent's mode and endpoint pickers, a missing choice kept visible, and Save
//! sending the names chosen.
//!
//! The editor is opened as in its own tests (`super::recipe_editor_tests`), whose helpers these share. The pickers sit
//! below the dialog's fold, so they are reached the way a keyboard user reaches them: Tab, which scrolls each into view,
//! then Space to open a select's list, and a click on the option the list shows. Every step ends in one of the shared
//! harness's step helpers, so the focus and layer invariants are checked after each.

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::FakeHelm;
use gpui::{TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use super::Section;
use super::named_credentials::AgentMode;
use super::recipe_editor_tests::{
    draft, one_command, open_editor_with, show, type_into, with_credentials,
};
use super::recipe_tests::{entry, idle};
use super::tests::{available, drawn, fill, label_of, painted, reach, section_button, sent};
use crate::test_support::{click, frame, keys, settle};

/// A catalog entry as `GET /api/credentials` lists it: `name` of `kind`, used by no recipe.
fn credential(name: &str, kind: &str) -> Value {
    json!({ "name": name, "kind": kind, "created_at": 1_794_647_100, "updated_at": 1_794_647_100,
            "revision": 1, "used_by": [] })
}

/// A catalog with a GitHub token and two endpoint tokens, so each picker's options show which kind it offers.
fn catalog() -> Value {
    json!([
        credential("ci-token", "github_token"),
        credential("work-endpoint", "endpoint_token"),
        credential("home-endpoint", "endpoint_token"),
    ])
}

/// Tab to the select `id` and open its list.
fn open_list(cx: &mut VisualTestContext, id: &str) {
    reach(cx, id);
    keys(cx, "space");
}

/// The element ids of the options the open list shows, in order.
fn options(cx: &mut VisualTestContext) -> Vec<String> {
    frame(cx)
        .into_iter()
        .filter(|node| node.role == Some(gpui::Role::MenuListOption))
        .filter_map(|node| node.element_id.map(|id| id.to_string()))
        .collect()
}

/// What the closed select `id` shows as its value.
fn shown(cx: &mut VisualTestContext, id: &str) -> Option<String> {
    frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .and_then(|node| node.value.map(|value| value.to_string()))
}

/// Press Save and return the one command it sent, which must be the recipe's save: its body.
fn save(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> Value {
    click(cx, "recipe-save");
    let save = one_command(helm);
    assert!(
        matches!(save.method, Method::Post | Method::Put),
        "a save: {save:?}"
    );
    save.body.unwrap_or_default()
}

/// The body's recipe: the body itself for an update, its `recipe` for a creation.
fn recipe(body: &Value) -> &Value {
    body.get("recipe").unwrap_or(body)
}

/// R-CZ971: recipes select API endpoint tokens and GitHub tokens by name, so each picker must offer exactly its kind;
/// the old spec checked the options ("None", then the names). Specified: with the catalog read, the GitHub picker
/// offers None and `ci-token`; choosing it, Claude's API endpoint with a base URL and `work-endpoint`, and Codex's API
/// endpoint with a base URL and `home-endpoint`, whose token picker offers None and both endpoint tokens only, then Save
/// sends those names in the recipe.
#[gpui::test]
fn each_picker_offers_its_kind_and_save_sends_the_names_chosen(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, Vec::new());
    open_editor_with(&mut helm, cx, "recipe-new", catalog());
    fill(cx, "recipe-name", "rust-dev");

    open_list(cx, "recipe-github");
    assert_eq!(
        options(cx),
        ["recipe-github-option-", "recipe-github-option-ci-token"],
        "None, then the GitHub tokens"
    );
    click(cx, "recipe-github-option-ci-token");

    reach(cx, "recipe-claude-mode-None");
    keys(cx, "right");
    assert!(
        drawn(cx, "recipe-claude-endpoint"),
        "API endpoint shows its fields"
    );
    type_into(cx, "recipe-claude-url", "http://127.0.0.1:8080");
    open_list(cx, "recipe-claude-token");
    click(cx, "recipe-claude-token-option-work-endpoint");

    reach(cx, "recipe-codex-mode-None");
    keys(cx, "right");
    type_into(cx, "recipe-codex-url", "http://127.0.0.1:8081");
    open_list(cx, "recipe-codex-token");
    assert_eq!(
        options(cx),
        [
            "recipe-codex-token-option-",
            "recipe-codex-token-option-work-endpoint",
            "recipe-codex-token-option-home-endpoint"
        ],
        "None, then the endpoint tokens only"
    );
    click(cx, "recipe-codex-token-option-home-endpoint");

    let body = save(&mut helm, cx);
    let recipe = recipe(&body);
    assert_eq!(recipe["github_token_credential"], json!("ci-token"));
    assert_eq!(
        recipe["claude"],
        json!({ "base_url": "http://127.0.0.1:8080", "token_credential": "work-endpoint" })
    );
    assert_eq!(
        recipe["codex"],
        json!({ "base_url": "http://127.0.0.1:8081", "token_credential": "home-endpoint" })
    );
}

/// R-R7KJH: "switching between None and API endpoint retains the endpoint draft, but saving persists only the currently
/// selected choice", so a user who looks at None and comes back finds what they typed, and None never sends a hidden
/// endpoint. Specified: Edit on a recipe whose Claude endpoint names a token; None hides the endpoint's fields while the
/// draft still holds the base URL; back on API endpoint the fields show the token as loaded; None again, and Save sends
/// no Claude endpoint.
#[gpui::test]
fn switching_an_agents_mode_keeps_the_endpoint_draft(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, vec![with_credentials("rust-dev")]);
    open_editor_with(&mut helm, cx, "recipe-edit-rust-dev", catalog());
    assert_eq!(draft(cx).claude_mode, AgentMode::Endpoint, "the premise");

    reach(cx, "recipe-claude-mode-API endpoint");
    keys(cx, "left");
    assert!(!drawn(cx, "recipe-claude-endpoint"));
    assert_eq!(draft(cx).claude_mode, AgentMode::None);
    assert_eq!(draft(cx).claude.base_url, "http://127.0.0.1:8080", "kept");

    reach(cx, "recipe-claude-mode-None");
    keys(cx, "right");
    assert!(drawn(cx, "recipe-claude-endpoint"));
    assert_eq!(
        shown(cx, "recipe-claude-token").as_deref(),
        Some("work-endpoint")
    );
    assert_eq!(draft(cx).claude.token_credential, "work-endpoint");

    reach(cx, "recipe-claude-mode-API endpoint");
    keys(cx, "left");
    let body = save(&mut helm, cx);
    assert_eq!(
        recipe(&body)["claude"],
        Value::Null,
        "None sends no endpoint"
    );
}

/// R-CNNSD: "An unavailable draft choice stays visible until the user chooses another or None; it cannot be saved as a
/// missing reference" — showing None instead would hide that the saved recipe names something gone, and quietly
/// submitting the old name would be refused without the user seeing why. Specified: Edit on a recipe whose GitHub token
/// the catalog lacks shows it as "<name> (unavailable)" with the old line saying to choose another or None; choosing
/// None drops the line, and Save then sends no GitHub token.
#[gpui::test]
fn a_missing_choice_stays_visible_until_another_is_chosen(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, vec![with_credentials("rust-dev")]);
    open_editor_with(&mut helm, cx, "recipe-edit-rust-dev", json!([]));
    assert_eq!(
        shown(cx, "recipe-github").as_deref(),
        Some("ci-token (unavailable)")
    );
    assert_eq!(
        label_of(cx, "recipe-github-missing").as_deref(),
        Some("The selected GitHub token is no longer available. Choose another or None.")
    );

    open_list(cx, "recipe-github");
    click(cx, "recipe-github-option-");
    assert!(!drawn(cx, "recipe-github-missing"));
    assert_eq!(
        recipe(&save(&mut helm, cx))["github_token_credential"],
        Value::Null
    );
}

/// The catalog is not pushed, so the editor reads it once as it opens; until it answers the pickers cannot be trusted
/// to offer every name, and a failed read must not look like an empty catalog. The old editor said "Loading
/// credentials…", showed the reason with Retry loading credentials, and kept its pickers unavailable until a read
/// answered. Specified: before the read answers, "Loading credentials…" shows, to a screen reader too (R-R6TZG), and
/// the GitHub picker is unavailable; a refused read shows the helm's words and Retry loading credentials, the picker
/// still unavailable; Retry sends the read once more, and its answer drops the reason and makes the picker available.
#[gpui::test]
fn the_catalog_is_read_as_the_editor_opens_and_retry_reads_it_again(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, vec![entry("rust-dev", idle(), Value::Null)]);
    click(cx, "recipe-edit-rust-dev");
    let read = one_command(&mut helm);
    assert_eq!(read.path, "/api/credentials");
    assert!(painted(cx).contains("Loading credentials…"));
    assert_eq!(
        label_of(cx, "recipe-credentials-loading").as_deref(),
        Some("Loading credentials…")
    );
    assert_eq!(available(cx, "recipe-github"), Some(false));

    helm.reply(read.id, 500, Some(json!("could not read credentials")));
    settle(cx);
    assert_eq!(
        label_of(cx, "recipe-credentials-error").as_deref(),
        Some("could not read credentials")
    );
    assert!(!drawn(cx, "recipe-credentials-loading"));
    assert_eq!(available(cx, "recipe-github"), Some(false));

    reach(cx, "recipe-credentials-retry");
    keys(cx, "space");
    let again = one_command(&mut helm);
    assert_eq!(
        (again.method, again.path.as_str()),
        (Method::Get, "/api/credentials")
    );
    helm.reply(again.id, 200, Some(catalog()));
    settle(cx);
    assert!(!drawn(cx, "recipe-credentials-error"));
    assert_eq!(available(cx, "recipe-github"), Some(true));
}

/// Leave the open editor for Credentials, whose own reads are answered with `there`, and return to Recipes; the read
/// that sends, for the test to answer.
fn return_from_credentials(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    there: Value,
) -> farhelm_helm_client::fake::FakeCommand {
    click(cx, section_button(Section::Credentials));
    let reads = sent(helm);
    assert!(
        reads.iter().any(|read| read.path == "/api/credentials"),
        "the premise: Credentials reads its list: {reads:?}"
    );
    for read in reads {
        let answer = (read.path == "/api/credentials").then(|| there.clone());
        helm.reply(read.id, 200, answer);
    }
    settle(cx);
    click(cx, section_button(Section::Recipes));
    let read = one_command(helm);
    assert_eq!(
        (read.method, read.path.as_str()),
        (Method::Get, "/api/credentials")
    );
    read
}

/// The editor's own help sends the user to Settings → Credentials to add a token. Coming back to a picker without it
/// would leave closing the editor, and losing the draft, as the only way on (R-C5M7F). Specified: with a name typed and
/// `ci-token` chosen, `new-token` is added on Credentials. Back on Recipes, the GitHub picker offers it beside
/// `ci-token`, which stays chosen, and the whole draft is as it was.
#[gpui::test]
fn returning_to_an_open_editor_offers_a_credential_added_meanwhile(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, Vec::new());
    open_editor_with(&mut helm, cx, "recipe-new", catalog());
    fill(cx, "recipe-name", "rust-dev");
    open_list(cx, "recipe-github");
    click(cx, "recipe-github-option-ci-token");
    let before = draft(cx);
    assert_eq!(before.github_token_credential, "ci-token", "the premise");

    let mut added = catalog();
    added
        .as_array_mut()
        .unwrap()
        .push(credential("new-token", "github_token"));
    let read = return_from_credentials(&mut helm, cx, added.clone());
    helm.reply(read.id, 200, Some(added));
    settle(cx);

    assert_eq!(draft(cx), before);
    assert_eq!(shown(cx, "recipe-github").as_deref(), Some("ci-token"));
    open_list(cx, "recipe-github");
    assert_eq!(
        options(cx),
        [
            "recipe-github-option-",
            "recipe-github-option-ci-token",
            "recipe-github-option-new-token"
        ]
    );
}

/// A credential deleted on the Credentials page must not look usable when the user returns, and the editor must not
/// drop the choice on its own, since the draft is the user's (R-C5M7F). Specified: with `ci-token` chosen, it is gone
/// on return. The GitHub picker marks it unavailable, and the draft still names it.
#[gpui::test]
fn returning_to_an_open_editor_marks_a_credential_removed_meanwhile(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, Vec::new());
    open_editor_with(&mut helm, cx, "recipe-new", catalog());
    open_list(cx, "recipe-github");
    click(cx, "recipe-github-option-ci-token");
    assert_eq!(
        shown(cx, "recipe-github").as_deref(),
        Some("ci-token"),
        "the premise"
    );
    let read = return_from_credentials(&mut helm, cx, json!([]));
    helm.reply(read.id, 200, Some(json!([])));
    settle(cx);
    assert_eq!(
        shown(cx, "recipe-github").as_deref(),
        Some("ci-token (unavailable)")
    );
    assert_eq!(draft(cx).github_token_credential, "ci-token");
}

/// A read that fails on return says nothing about the credentials, so it must not take away the choices the user had
/// (R-C5M7F). Specified: back on Recipes, the helm refuses the read. Its reason shows with Retry loading credentials,
/// the GitHub picker still offers `ci-token`, and Retry reads the catalog again.
#[gpui::test]
fn a_failed_read_on_return_keeps_the_offered_credentials(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, Vec::new());
    open_editor_with(&mut helm, cx, "recipe-new", catalog());
    let read = return_from_credentials(&mut helm, cx, catalog());
    helm.reply(read.id, 500, Some(json!("could not read credentials")));
    settle(cx);
    assert_eq!(
        label_of(cx, "recipe-credentials-error").as_deref(),
        Some("could not read credentials")
    );
    assert_eq!(available(cx, "recipe-github"), Some(true));
    open_list(cx, "recipe-github");
    assert_eq!(
        options(cx),
        ["recipe-github-option-", "recipe-github-option-ci-token"]
    );
    keys(cx, "escape");

    reach(cx, "recipe-credentials-retry");
    keys(cx, "space");
    let again = one_command(&mut helm);
    assert_eq!(again.path, "/api/credentials");
    helm.reply(again.id, 200, Some(catalog()));
    settle(cx);
    assert!(!drawn(cx, "recipe-credentials-error"));
}

/// A saved recipe can put the same token on many hosts. Its Claude Code endpoint must show and read out the
/// conflict warning even before an edit. Leaving only Codex on API endpoint should hide it (R-8SJ0X).
#[gpui::test]
fn the_recipe_warns_about_conflicting_claude_settings(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, vec![with_credentials("rust-dev")]);
    open_editor_with(&mut helm, cx, "recipe-edit-rust-dev", catalog());
    assert!(drawn(cx, "recipe-claude-endpoint"));
    let warning = label_of(cx, "claude-endpoint-warning").expect("spoken endpoint warning");
    assert!(warning.contains("Claude Code's own settings"));
    assert!(warning.contains("send your token to the wrong server"));
    assert!(painted(cx).contains(&warning));

    reach(cx, "recipe-claude-mode-API endpoint");
    keys(cx, "left");
    assert!(drawn(cx, "recipe-codex-endpoint"));
    assert!(!drawn(cx, "claude-endpoint-warning"));
}

/// A session started before the host reconnects still gets the old endpoint, even after a removal.
/// Both agents' hints must put reconnecting before starting or restarting the session.
#[gpui::test]
fn both_agent_hints_explain_when_endpoint_edits_take_effect(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, vec![with_credentials("rust-dev")]);
    open_editor_with(&mut helm, cx, "recipe-edit-rust-dev", catalog());
    let text = painted(cx);
    for scope in ["Claude Code sessions and terminals", "Codex sessions"] {
        assert!(
            text.contains(&format!(
                "Applies to new {scope}. After you change or remove the endpoint, reconnect each existing \
                 sandbox or container using Retry from its menu in Hosts. Then start or restart a session"
            )),
            "missing reconnect advice for {scope}: {text}"
        );
    }
}

/// Why this matters: the pickers list only credentials already saved, so the editor must say where to add or replace
/// one, or a user whose token is not listed has no way on from the form; and it must say that the recipe keeps names,
/// not values, since the secret itself never comes back to the GUI. The old spec `tensorlake-recipes.spec.ts`, "a
/// managed recipe is created, edited and deleted without exposing its token", checked the endpoint tokens' line beside
/// the picker. Specified: with a recipe whose Claude endpoint names a token open in the editor, the painted text holds
/// the GitHub block's "Add or replace tokens in Settings → Credentials." and the Agents block's "Add or replace
/// endpoint tokens in Settings → Credentials. This recipe saves their names, not their values."
#[gpui::test]
fn the_editor_says_where_credentials_are_added_and_that_it_keeps_names(cx: &mut TestAppContext) {
    let (mut helm, cx) = show(cx, vec![with_credentials("rust-dev")]);
    open_editor_with(&mut helm, cx, "recipe-edit-rust-dev", catalog());
    assert!(
        drawn(cx, "recipe-claude-endpoint"),
        "the premise: Claude's endpoint shows"
    );
    let text = painted(cx);
    assert!(
        text.contains("Add or replace tokens in Settings → Credentials."),
        "{text}"
    );
    assert!(
        text.contains(
            "Add or replace endpoint tokens in Settings → Credentials. This recipe saves their names, not their values."
        ),
        "{text}"
    );
}
