//! Tests of Settings → Credentials over the helm client's fake: the catalog's read and its two lists, the in-place
//! editor's saves, refusals, checks and Delete, delivery failures after a done replacement, the storage warnings, and
//! the Tensorlake API key form.
//!
//! The dialog is opened from the gear as in the dialog's own tests (`super::tests`), whose helpers these share. Every
//! step ends in one of the shared harness's step helpers, so the focus and layer invariants are checked after each.

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_proto::ui_channel::Preferences;
use gpui::{Entity, TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use super::Section;
use super::credentials::Editor;
use super::tests::{
    available, click_section, drawn, fill, label_of, open_rail, open_settings, painted, reach,
    section_button, sent,
};
use crate::layers;
use crate::local_time;
use crate::operations::{OpKey, Work};
use crate::session;
use crate::test_support::{any_open, click, focused_id, keys, settle};

// ---- Helpers -------------------------------------------------------------------------------------------------------

/// A catalog entry as `GET /api/credentials` lists it: `name` of `kind`, saved once (`revision` 1) or replaced, at
/// 2026-11-14 09:05:00 UTC, used by `recipes`.
fn entry(name: &str, kind: &str, revision: u64, recipes: &[&str]) -> Value {
    json!({ "name": name, "kind": kind, "created_at": 1_794_647_100, "updated_at": 1_794_647_100,
            "revision": revision, "used_by": recipes })
}

/// [`entry`] saved once and used by `recipes` and by the ordinary SSH hosts named `hosts` (`used_by_hosts`, their
/// display names as the helm sends them, which are the hosts' own text).
fn entry_used_by_hosts(name: &str, kind: &str, recipes: &[&str], hosts: &[&str]) -> Value {
    let mut entry = entry(name, kind, 1, recipes);
    entry["used_by_hosts"] = json!(hosts);
    entry
}

/// The helm's Tensorlake settings as `GET /api/tensorlake` answers them, with or without a saved key.
fn account(key_set: bool) -> Value {
    json!({ "api_key_set": key_set, "create_without_asking": false, "helm_tag": "fixture",
            "ssh_key": { "state": "not_created" } })
}

/// The reads showing Credentials for the first time in an opening sends, by path, sorted: the catalog, and the account
/// the Tensorlake API key form shows.
const SHOWN_READS: &[&str] = &["/api/credentials", "/api/tensorlake"];

/// Answer `reads`, the section's reads, by path: the catalog with `catalog`, the Tensorlake account with no key saved.
fn answer(helm: &mut FakeHelm, reads: Vec<FakeCommand>, catalog: &Value) {
    for read in reads {
        let answer = match read.path.as_str() {
            "/api/credentials" => catalog.clone(),
            "/api/tensorlake" => account(false),
            other => panic!("an unexpected read of {other}"),
        };
        helm.reply(read.id, 200, Some(answer));
    }
}

/// Open Settings, show Credentials, and answer its reads with `catalog` (see [`answer`]). Checks that showing the
/// section sends exactly [`SHOWN_READS`].
fn show_credentials(helm: &mut FakeHelm, cx: &mut VisualTestContext, catalog: Value) {
    open_settings(cx);
    assert_eq!(sent(helm), [], "the premise: Sessions reads nothing");
    click(cx, section_button(Section::Credentials));
    let reads = sent(helm);
    let mut paths: Vec<&str> = reads.iter().map(|read| read.path.as_str()).collect();
    paths.sort();
    assert_eq!(paths, SHOWN_READS, "each read once");
    assert!(
        reads.iter().all(|read| read.method == Method::Get),
        "only reads"
    );
    answer(helm, reads, &catalog);
    settle(cx);
}

/// A page save reserves the same sequence as a closing save (R-2743Q). The editor keeps the draft
/// through both stale and busy presses and sends it only on a fresh press after the other save settles.
#[gpui::test]
fn credential_save_waits_for_a_page_save(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    super::tests::type_a_checkout_draft(&mut helm, cx);
    click_section(cx, Section::Credentials);
    let reads = sent(&mut helm);
    answer(
        &mut helm,
        reads,
        &json!([entry("ci-token", "github_token", 1, &[])]),
    );
    settle(cx);
    press(cx, "credential-edit-ci-token");
    fill(cx, "credential-secret", "fictional-token");
    let save = super::tests::press_save_during_page_save(&mut helm, cx, "credential-save");
    super::tests::finish_a_closing_checkout_save(&mut helm, cx, save);
    press(cx, "credential-save");
    let (_, method, path, body) = one_command(&mut helm);
    assert_eq!(
        (method, path.as_str()),
        (Method::Put, "/api/credentials/ci-token")
    );
    assert_eq!(body, json!({"secret": "fictional-token"}));
}

/// The heading of the question Delete asks in the editor's footer.
const DELETE_ASKED: &str = "Delete this credential?";

/// The one command sent since the last call: its id, method, path and body.
fn one_command(helm: &mut FakeHelm) -> (u64, Method, String, Value) {
    let sent = sent(helm);
    assert_eq!(sent.len(), 1, "one command was sent: {sent:?}");
    let command = sent.into_iter().next().unwrap();
    (
        command.id,
        command.method,
        command.path,
        command.body.unwrap_or_default(),
    )
}

/// Press the control with element id `id` the way a keyboard user does: Tab to it, which scrolls it into the dialog's
/// view, and Space. The section is taller than the dialog's body, so a click cannot reach its lower controls.
fn press(cx: &mut VisualTestContext, id: &str) {
    reach(cx, id);
    keys(cx, "space");
}

/// Delete the open editor's credential: press Delete and confirm its question.
fn delete_credential(cx: &mut VisualTestContext) {
    press(cx, "credential-delete");
    click(cx, "prompt-confirm");
}

/// Whether focus is where the open editor starts it: on Name for a new credential, on the secret for a saved one.
/// GPUI Kit's fields carry no element id of their own, so the editor's handle is asked.
fn editor_start_focused(cx: &mut VisualTestContext) -> bool {
    let editor = editor(cx);
    cx.update(|window, cx| editor.read(cx).start(cx).is_focused(window))
}

/// The open credential editor.
pub(super) fn editor(cx: &mut VisualTestContext) -> Entity<Editor> {
    cx.update(|_, cx| {
        let dialog = layers::last_opened::<super::SettingsDialog>(cx).expect("Settings is open");
        let credentials = dialog
            .read(cx)
            .credentials
            .clone()
            .expect("Credentials was shown");
        credentials.read(cx).editor().expect("an editor is open")
    })
}

/// The key the Tensorlake API key form's draft holds. The field is masked, so what it paints cannot show it.
fn key_typed(cx: &mut VisualTestContext) -> String {
    cx.update(|_, cx| {
        let dialog = layers::last_opened::<super::SettingsDialog>(cx).expect("Settings is open");
        let credentials = dialog
            .read(cx)
            .credentials
            .clone()
            .expect("Credentials was shown");
        let key = credentials.read(cx).key();
        key.read(cx).typed()
    })
}

/// The open editor's secret: the paste field's text and the value the editor would save.
fn secret(cx: &mut VisualTestContext) -> (String, String) {
    let editor = editor(cx);
    cx.update(|_, cx| editor.read(cx).secret(cx))
}

/// The work in flight on the credential `name`.
fn credential_work(cx: &mut VisualTestContext, name: &str) -> Option<Work> {
    cx.update(|_, cx| {
        session::current_operations(cx)
            .and_then(|operations| operations.read(cx).in_flight(&OpKey::credential(name)))
    })
}

/// A click on a card can leave focus on Cancel underneath the warning. Enter on
/// return must neither save nor lose the replacement. Deliberate Cancel still works.
#[gpui::test]
fn card_warning_skips_settings_cancel(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    show_credentials(
        &mut helm,
        cx,
        json!([entry("free", "endpoint_token", 1, &[])]),
    );
    press(cx, "credential-edit-free");
    fill(cx, "credential-secret", "replacement");
    reach(cx, "credential-cancel");
    let draft = secret(cx);
    assert_eq!(draft.1, "replacement");
    crate::layers_tests::cancel_card_warning(cx);
    assert!(editor_start_focused(cx));
    keys(cx, "enter");
    assert_eq!(secret(cx), draft);
    assert!(sent(&mut helm).is_empty());

    // Delete first asks a separate question. Its danger styling doesn't mean
    // that Enter would lose the draft, so ordinary focus return still applies.
    reach(cx, "credential-delete");
    crate::layers_tests::cancel_card_warning(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("credential-delete"));
    keys(cx, "enter");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    keys(cx, "enter");
    assert_eq!(secret(cx), draft);

    reach(cx, "credential-cancel");
    keys(cx, "enter");
    assert!(!drawn(cx, "credential-editor"));
}

/// A credential reply can arrive while a separately admitted tunnel question is open over Settings. Keep the same
/// unanswered question and its focus, and let a fresh Close finish after the person dismisses it.
#[gpui::test]
fn a_completed_close_save_keeps_the_newer_tunnel_question(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    let catalog = json!([entry("test-endpoint", "endpoint_token", 1, &[])]);
    show_credentials(&mut helm, cx, catalog);
    cx.update(|_, cx| super::decide_tunnels_for_opened(farhelm_input_mapping::Platform::Mac, cx));
    press(cx, "credential-edit-test-endpoint");
    fill(cx, "credential-secret", "fictional-replacement");
    click(cx, "settings-close");
    assert_eq!(
        label_of(cx, "prompt").as_deref(),
        Some("Save changes before closing?")
    );
    click(cx, "prompt-confirm");
    let (write, method, path, body) = one_command(&mut helm);
    assert_eq!(
        (method, path.as_str()),
        (Method::Put, "/api/credentials/test-endpoint")
    );
    assert_eq!(body, json!({"secret": "fictional-replacement"}));
    assert_eq!(credential_work(cx, "test-endpoint"), Some(Work::Save));

    click_section(cx, Section::Terminal);
    assert!(
        drawn(cx, super::terminal::TUNNEL_ID),
        "the Mac tunnel switch must be visible"
    );
    click(cx, super::terminal::TUNNEL_ID);
    assert_eq!(
        label_of(cx, "prompt").as_deref(),
        Some("Allow tunnels from remote sessions?")
    );
    let warning = cx.update(|window, cx| layers::top_layer(window, cx));
    assert!(warning.is_some());
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert!(sent(&mut helm).is_empty());
    helm.reply(write, 200, Some(json!({})));
    settle(cx);
    assert_eq!(credential_work(cx, "test-endpoint"), None);
    let (refresh, method, path, _) = one_command(&mut helm);
    assert_eq!((method, path.as_str()), (Method::Get, "/api/credentials"));
    helm.reply(
        refresh,
        200,
        Some(json!([entry("test-endpoint", "endpoint_token", 2, &[])])),
    );
    settle(cx);
    assert_eq!(
        cx.update(|window, cx| layers::top_layer(window, cx)),
        warning
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    click(cx, "prompt-cancel");
    assert!(drawn(cx, super::terminal::TUNNEL_ID));
    click(cx, "settings-close");
    assert!(!crate::test_support::any_open(cx));
    assert!(sent(&mut helm).is_empty());
}

/// Keyboard users should be able to work down a list without tabbing from Add each time. Even
/// before the catalog refresh, a deleted row cannot receive focus or cross into the other group.
#[gpui::test]
fn credential_edit_returns_to_the_row_or_its_neighbour(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    let mut names = vec!["alpha", "beta", "gamma"];
    let catalog = |names: &[&str]| {
        Value::Array(
            names
                .iter()
                .map(|name| entry(name, "github_token", 1, &[]))
                .chain([entry("last", "endpoint_token", 1, &[])])
                .collect(),
        )
    };
    show_credentials(&mut helm, cx, catalog(&names));
    for exit in ["credential-back", "credential-cancel", "credential-save"] {
        press(cx, "credential-edit-beta");
        fill(cx, "credential-secret", "fixture");
        press(cx, exit);
        if exit == "credential-save" {
            let (id, method, _, _) = one_command(&mut helm);
            assert_eq!(method, Method::Put);
            helm.reply(
                id,
                200,
                Some(
                    json!({"credential":entry("beta","github_token",2,&[]),"delivery_failures":[]}),
                ),
            );
            settle(cx);
        }
        let reads = sent(&mut helm);
        answer(&mut helm, reads, &catalog(&names));
        settle(cx);
        assert_eq!(
            focused_id(cx).as_deref(),
            Some("credential-edit-beta"),
            "{exit}"
        );
    }
    for (name, target) in [
        ("beta", "credential-edit-gamma"),
        ("gamma", "credential-edit-alpha"),
        ("alpha", "credentials-add-github"),
    ] {
        press(cx, &format!("credential-edit-{name}"));
        delete_credential(cx);
        let (id, method, _, _) = one_command(&mut helm);
        assert_eq!(method, Method::Delete);
        helm.reply(id, 200, Some(json!({})));
        settle(cx);
        assert_eq!(focused_id(cx).as_deref(), Some(target));
        names.retain(|n| *n != name);
        let reads = sent(&mut helm);
        answer(&mut helm, reads, &catalog(&names));
        settle(cx);
        assert_eq!(focused_id(cx).as_deref(), Some(target));
    }
}

/// On the first visit neither row has a link keeping its handle alive. Clicking alpha on a Mac
/// must still return to beta, or the next Space edits a different credential.
#[gpui::test]
fn first_credential_click_keeps_the_keyboard_row(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    show_credentials(
        &mut helm,
        cx,
        json!([
            entry("alpha", "github_token", 1, &[]),
            entry("beta", "github_token", 1, &[])
        ]),
    );
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    reach(cx, "credential-edit-beta");
    super::tests::into_view(cx, "credential-edit-alpha");
    assert_eq!(focused_id(cx).as_deref(), Some("credential-edit-beta"));
    click(cx, "credential-edit-alpha");
    assert!(drawn(cx, "credential-editor"));
    press(cx, "credential-back");
    assert_eq!(focused_id(cx).as_deref(), Some("credential-edit-beta"));
}

/// Search can put the overview in front while Delete waits. With a clean draft there is no
/// unsaved-changes question to warn the user. Show the refusal without requiring Resume.
#[gpui::test]
fn refused_delete_reaches_the_credentials_overview(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    show_credentials(
        &mut helm,
        cx,
        json!([entry("alpha", "github_token", 1, &[])]),
    );
    press(cx, "credential-edit-alpha");
    delete_credential(cx);
    let (id, method, _, _) = one_command(&mut helm);
    assert_eq!(method, Method::Delete);
    click(cx, "settings-search-field");
    cx.simulate_input("github tokens");
    settle(cx);
    click(cx, "settings-result-credentials-credentials-add-github");
    assert!(drawn(cx, "credential-resume") && !drawn(cx, "credential-editor"));
    let reason = "alpha is in use by a recipe";
    helm.reply(id, 409, Some(json!(reason)));
    settle(cx);
    assert_eq!(label_of(cx, "credential-error").as_deref(), Some(reason));
    assert!(drawn(cx, "credential-resume"));
    assert!(crate::test_support::focus_in(cx, "settings-search-field"));
}

/// Delete can also fail behind search. Close must show the reason, but calling it a failed
/// Save would suggest that the user had tried to replace the token.
#[gpui::test]
fn a_hidden_delete_refusal_stops_close_without_a_save_warning(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    show_credentials(
        &mut helm,
        cx,
        json!([entry("alpha", "github_token", 1, &[])]),
    );
    press(cx, "credential-edit-alpha");
    delete_credential(cx);
    let (id, method, _, _) = one_command(&mut helm);
    assert_eq!(method, Method::Delete);
    click(cx, "settings-search-field");
    cx.simulate_input("github tokens");
    settle(cx);
    assert!(drawn(
        cx,
        "settings-result-credentials-credentials-add-github"
    ));
    let reason = "alpha is in use by a recipe";
    helm.reply(id, 409, Some(json!(reason)));
    settle(cx);
    assert!(!drawn(cx, "credential-error"));
    let row = label_of(cx, section_button(Section::Credentials)).expect("Credentials matches");
    assert!(!row.contains("save failed"), "{row}");
    click(cx, "settings-footer-close");
    assert_eq!(label_of(cx, "credential-error").as_deref(), Some(reason));
}

/// A blank replacement can look like a delivery retry (R-4G1V6). The editor must disable
/// Save, and the close question's separate Save must refuse a whitespace draft locally.
#[gpui::test]
fn blank_replacements_disable_save_and_whitespace_blocks_close(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    show_credentials(
        &mut helm,
        cx,
        json!([entry("alpha", "github_token", 1, &[])]),
    );
    press(cx, "credential-edit-alpha");
    assert_eq!(available(cx, "credential-save"), Some(false));
    click(cx, "credential-save");
    assert_eq!(sent(&mut helm), []);
    fill(cx, "credential-secret", "fixture");
    assert_eq!(available(cx, "credential-save"), Some(true));
    fill(cx, "credential-secret", "   ");
    assert_eq!(secret(cx).1, "   ");
    assert_eq!(available(cx, "credential-save"), Some(false));
    click(cx, "credential-save");
    assert_eq!(sent(&mut helm), []);
    assert!(!drawn(cx, "credential-error"));

    super::tests::ask_to_close_over_a_draft(cx);
    click(cx, "prompt-confirm");
    assert_eq!(sent(&mut helm), []);
    assert_eq!(
        label_of(cx, "credential-error").as_deref(),
        Some("a credential value is required")
    );
    assert_eq!(secret(cx).1, "   ", "the refused draft stays open");
}

/// A click that did not take keyboard focus must not steal it on return (R-DK175).
#[gpui::test]
fn credential_click_returns_to_search(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    show_credentials(
        &mut helm,
        cx,
        json!([entry("alpha", "github_token", 1, &[])]),
    );
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    click(cx, "settings-search-field");
    assert!(crate::test_support::focus_in(cx, "settings-search-field"));
    super::tests::into_view(cx, "credential-edit-alpha");
    assert!(crate::test_support::focus_in(cx, "settings-search-field"));
    click(cx, "credential-edit-alpha");
    assert!(drawn(cx, "credential-editor"));
    press(cx, "credential-back");
    assert!(crate::test_support::focus_in(cx, "settings-search-field"));
}

/// A tall report separates the first failure from the last and the controls below it.
fn long_delivery_report() -> Value {
    let mut report = missed_example_host();
    report["delivery_failures"] = Value::Array(
        (0..24)
            .map(|i| json!({"host":format!("host-{i}"),"reason":"offline"}))
            .collect(),
    );
    report
}

/// Finish the save through the catalog refresh. Replacing the row can move focus
/// a second time, so an absent read would leave the regression untested.
fn refresh_saved_token(helm: &mut FakeHelm, mut catalog: Value, report: &Value) {
    let (read, _) = crate::test_support::one_command(helm, Method::Get, "/api/credentials");
    let row = catalog
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|row| row["name"] == "ci-token")
        .unwrap();
    *row = report["credential"].clone();
    helm.reply(read, 200, Some(catalog));
}

/// Save must respect Search both as the control focused before a click and as the
/// user's new destination after a keyboard edit while the reply is outstanding.
#[gpui::test]
fn missed_delivery_respects_previous_and_newer_search_focus(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    let catalog = json!([entry("ci-token", "github_token", 1, &[])]);
    show_credentials(&mut helm, cx, catalog.clone());
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    for moved_on in [false, true] {
        if moved_on {
            press(cx, "credential-edit-ci-token");
        } else {
            click(cx, "settings-search-field");
            super::tests::into_view(cx, "credential-edit-ci-token");
            assert!(crate::test_support::focus_in(cx, "settings-search-field"));
            click(cx, "credential-edit-ci-token");
        }
        assert!(drawn(cx, "credential-editor"));
        fill(cx, "credential-secret", "fixture");
        press(cx, "credential-save");
        let (id, _, _, _) = one_command(&mut helm);
        if moved_on {
            click(cx, "settings-search-field");
            assert!(crate::test_support::focus_in(cx, "settings-search-field"));
        }
        let mut report = missed_example_host();
        report["credential"]["revision"] = json!(if moved_on { 3 } else { 2 });
        helm.reply(id, 200, Some(report.clone()));
        settle(cx);
        refresh_saved_token(&mut helm, catalog.clone(), &report);
        settle(cx);
        assert!(drawn(cx, "credentials-delivery-warning"));
        assert!(crate::test_support::focus_in(cx, "settings-search-field"));
    }
}

/// Returning to a distant Edit scrolls the affected hosts off screen. The warning must
/// survive both that focus handoff and the catalog refresh, with the details still reachable.
#[gpui::test]
fn ordinary_missed_delivery_returns_to_edit_with_a_visible_warning(cx: &mut TestAppContext) {
    use super::tests::{DIALOG_BODY, into_view, shows_whole};
    use crate::test_support::bounds;

    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    settle(cx);
    let mut rows: Vec<_> = (0..20)
        .map(|i| entry(&format!("alpha-{i:02}"), "github_token", 1, &[]))
        .collect();
    rows.push(entry("ci-token", "github_token", 1, &[]));
    let catalog = Value::Array(rows);
    show_credentials(&mut helm, cx, catalog.clone());
    let edit = "credential-edit-ci-token";
    press(cx, edit);
    fill(cx, "credential-secret", "fixture");
    press(cx, "credential-save");
    let (id, _, _, _) = one_command(&mut helm);
    let report = long_delivery_report();
    helm.reply(id, 200, Some(report.clone()));
    settle(cx);
    refresh_saved_token(&mut helm, catalog, &report);
    settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some(edit));
    assert!(shows_whole(cx, edit, DIALOG_BODY));
    // Only the refreshed token has a revision above one. The old row also had Edit.
    assert!(painted(cx).contains("Replaced "));
    let first = "credentials-undelivered-0";
    let warning = "credentials-delivery-warning";
    assert!(bounds(cx, first).bottom() < bounds(cx, DIALOG_BODY).top());
    let pinned = bounds(cx, warning);
    assert!(pinned.bottom() <= bounds(cx, DIALOG_BODY).top());
    assert_eq!(
        label_of(cx, warning).as_deref(),
        Some("Saved ci-token with delivery warnings. See details at the top of this page.")
    );
    assert_eq!(
        label_of(cx, "credentials-delivery-retry").as_deref(),
        Some(
            "Farhelm retries delivery when a host reconnects. To retry now, replace the credential again or choose Retry from the host's menu in the main window's Hosts panel."
        )
    );
    assert_eq!(
        label_of(cx, "credentials-intro").as_deref(),
        Some(super::credentials::INTRO)
    );
    let before = bounds(cx, first).top();
    keys(cx, "pageup");
    assert!(bounds(cx, first).top() > before);
    keys(cx, "home");
    assert!(shows_whole(cx, first, DIALOG_BODY));
    assert_eq!(bounds(cx, warning), pinned);
    into_view(cx, "credentials-undelivered-23");
    assert_eq!(bounds(cx, warning), pinned);
}

/// A second edit can cover the previous save's delivery report. When search uncovers that
/// report again the user must still see how to get back to the draft without scrolling.
#[gpui::test]
fn resume_stays_above_retained_delivery_failures(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    settle(cx);
    let catalog = json!([entry("ci-token", "github_token", 1, &[])]);
    show_credentials(&mut helm, cx, catalog.clone());
    press(cx, "credential-edit-ci-token");
    fill(cx, "credential-secret", "fixture");
    press(cx, "credential-save");
    let (id, _, _, _) = one_command(&mut helm);
    let report = long_delivery_report();
    helm.reply(id, 200, Some(report.clone()));
    settle(cx);
    refresh_saved_token(&mut helm, catalog, &report);
    settle(cx);
    assert!(drawn(cx, "credentials-undelivered-23"));
    press(cx, "credential-edit-ci-token");
    assert!(drawn(cx, "credential-editor"));
    click(cx, "settings-search-field");
    cx.simulate_input("github tokens");
    settle(cx);
    click(cx, "settings-result-credentials-credentials-add-github");
    assert!(crate::test_support::focus_in(cx, "settings-search-field"));
    assert!(drawn(cx, "credentials-undelivered-23"));
    assert!(super::tests::shows_whole(
        cx,
        "credential-resume",
        super::tests::DIALOG_BODY
    ));
}

// ---- Closing while work is out -------------------------------------------------------------------------------------

/// The overview must identify the token even when its pinned warning is out of the reader's context.
const MISSED_EXAMPLE_LINE: &str =
    "Saved ci-token, but couldn't deliver to Example host: could not install the agent settings";

/// The answer a replacement of `ci-token` gets when the helm saved it but could not deliver it to Example host.
fn missed_example_host() -> Value {
    json!({ "credential": entry("ci-token", "github_token", 2, &[]), "delivery_failures": [
        { "host": "Example host", "reason": "could not install the agent settings" }] })
}

/// A replacement closes its own editor. With Search focused before the replacement even starts,
/// Add must leave focus there, including while the last save still has no answer.
#[gpui::test]
fn a_later_credential_save_leaves_focus_in_search(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    let saved = entry("ci-token", "github_token", 1, &[]);
    show_credentials(&mut helm, cx, json!([saved.clone()]));
    click_section(cx, Section::AddCustomAgent);
    fill(cx, "custom-agent-name", "Fixture Agent");
    fill(cx, "custom-agent-command", "fixture-agent");
    click_section(cx, Section::Credentials);
    let (read, _) = crate::test_support::one_command(&mut helm, Method::Get, "/api/credentials");
    helm.reply(read, 200, Some(json!([saved])));
    settle(cx);
    fill(cx, "tensorlake-key", "fictional-key");
    press(cx, "credential-edit-ci-token");
    fill(cx, "credential-secret", "fictional-replacement");
    super::tests::ask_to_close_over_a_draft(cx);
    click(cx, "prompt-confirm");
    super::tensorlake_tests::pass_key_check(&mut helm, cx);
    let (first, _) = super::tensorlake_tests::one_account_save(&mut helm);
    click(cx, "settings-search-field");
    assert!(crate::test_support::focus_in(cx, "settings-search-field"));
    helm.reply(first, 200, Some(account(true)));
    settle(cx);
    let (save, body) =
        crate::test_support::one_command(&mut helm, Method::Put, "/api/credentials/ci-token");
    assert_eq!(body, json!({"secret": "fictional-replacement"}));
    let replaced = entry("ci-token", "github_token", 2, &[]);
    helm.reply(
        save,
        200,
        Some(json!({"credential": replaced, "delivery_failures": []})),
    );
    settle(cx);
    assert!(!drawn(cx, "credential-editor"));
    assert!(drawn(cx, "credential-edit-ci-token"));
    assert!(crate::test_support::focus_in(cx, "settings-search-field"));
    let sent_now = sent(&mut helm);
    let [read, add] = sent_now.as_slice() else {
        panic!("expected the catalog refresh and Add, got {sent_now:?}")
    };
    assert_eq!(
        (read.method, read.path.as_str()),
        (Method::Get, "/api/credentials")
    );
    assert_eq!(
        (add.method, add.path.as_str()),
        (Method::Post, "/api/custom-agents")
    );
    helm.reply(read.id, 200, Some(json!([replaced])));
    helm.reply(add.id, 409, Some(json!("registration changed")));
    settle(cx);
    assert!(crate::test_support::focus_in(cx, "settings-search-field"));
    assert!(super::tests::close_outcome(cx).contains("Add custom agent"));
    assert_eq!(sent(&mut helm), []);
}

/// The same slot can flag a refusal. A successful replacement must never be called a failed save.
fn assert_delivery_mark(cx: &mut VisualTestContext, marked: bool) {
    let label = label_of(cx, section_button(Section::Credentials)).expect("Credentials row");
    assert_eq!(label.contains("delivery warning"), marked, "{label}");
    assert!(!label.contains("save failed"), "{label}");
}

/// Seeing the hosts retires just the mark. A second Close must find neither a draft nor a warning
/// that still needs showing, even if the catalog refresh hasn't finished.
fn close_after_report(cx: &mut VisualTestContext) {
    assert_eq!(super::tests::heading(cx).as_deref(), Some("Credentials"));
    assert_eq!(
        label_of(cx, "credentials-undelivered-0").as_deref(),
        Some(MISSED_EXAMPLE_LINE)
    );
    assert!(super::tests::shows_whole(
        cx,
        "credentials-undelivered-0",
        super::tests::DIALOG_BODY
    ));
    assert_delivery_mark(cx, false);
    click(cx, "settings-close");
    assert!(!any_open(cx));
}

/// Finish an ordinary replacement away from the overview, including the refresh that can
/// move focus again. Search keeps Credentials selected underneath its results.
fn missed_while_away(cx: &mut TestAppContext, search: bool) -> (FakeHelm, &mut VisualTestContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    cx.simulate_resize(gpui::size(gpui::px(720.), gpui::px(560.)));
    settle(cx);
    let catalog = json!([entry("ci-token", "github_token", 1, &[])]);
    show_credentials(&mut helm, cx, catalog.clone());
    press(cx, "credential-edit-ci-token");
    fill(cx, "credential-secret", "fixture");
    press(cx, "credential-save");
    let (save, _) =
        crate::test_support::one_command(&mut helm, Method::Put, "/api/credentials/ci-token");
    if search {
        click(cx, "settings-search-field");
        assert!(crate::test_support::focus_in(cx, "settings-search-field"));
        cx.simulate_input("github tokens");
        settle(cx);
    } else {
        click_section(cx, Section::Sessions);
        reach(cx, super::Choice::ColorTerminalFrames.id());
    }
    let report = missed_example_host();
    helm.reply(save, 200, Some(report.clone()));
    settle(cx);
    refresh_saved_token(&mut helm, catalog, &report);
    settle(cx);
    assert_delivery_mark(cx, true);
    assert!(!drawn(cx, "settings-close-outcome"));
    (helm, cx)
}

/// Escape from a departing page must recover focus outside the short viewport. Focusing an Add
/// button would scroll past the very line that explains why Settings stayed open.
#[gpui::test]
fn unseen_delivery_survives_a_section_switch_until_escape(cx: &mut TestAppContext) {
    let (_helm, cx) = missed_while_away(cx, false);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(super::Choice::ColorTerminalFrames.id())
    );
    keys(cx, "escape");
    assert_eq!(focused_id(cx).as_deref(), Some("settings-footer-close"));
    close_after_report(cx);
}

/// A query can hide the report even with Credentials selected. The sidebar must open the
/// overview at the top without making the user clear Search first.
#[gpui::test]
fn search_points_to_an_unseen_delivery(cx: &mut TestAppContext) {
    let (_helm, cx) = missed_while_away(cx, true);
    assert!(crate::test_support::focus_in(cx, "settings-search-field"));
    assert!(drawn(cx, "settings-search-heading"));
    assert!(
        label_of(cx, "settings-delivery-warning")
            .unwrap()
            .contains("Credentials")
    );
    click_section(cx, Section::Credentials);
    assert!(!drawn(cx, "settings-delivery-warning"));
    close_after_report(cx);
}

/// Import replaces the whole catalog. Even a report hidden by Search must go with it or a
/// later Close could point to hosts belonging to the previous configuration.
#[gpui::test]
fn replacing_configuration_retires_unseen_delivery(cx: &mut TestAppContext) {
    let (_helm, cx) = missed_while_away(cx, true);
    assert!(drawn(cx, "settings-delivery-warning"));
    cx.update(|_, cx| {
        let dialog = layers::last_opened::<super::SettingsDialog>(cx).unwrap();
        dialog.update(cx, |dialog, cx| {
            dialog.configuration_replaced(cx);
        });
    });
    settle(cx);
    assert!(!drawn(cx, "settings-delivery-warning"));
    assert_delivery_mark(cx, false);
    click(cx, "settings-close");
    assert!(!any_open(cx));
}

/// An approval card can open a dialog that covers Settings but isn't its child (R-9B0KF).
/// Keep the warning marked until dismissing that dialog actually exposes the overview.
#[gpui::test]
fn delivery_under_an_approval_dialog_stays_marked(cx: &mut TestAppContext) {
    use crate::test_support::{is_open, one_command, open_dialog};
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    let catalog = json!([entry("ci-token", "github_token", 1, &[])]);
    show_credentials(&mut helm, cx, catalog.clone());
    press(cx, "credential-edit-ci-token");
    fill(cx, "credential-secret", "fixture");
    press(cx, "credential-save");
    let (save, _) = one_command(&mut helm, Method::Put, "/api/credentials/ci-token");
    let button = cx.update(|_, cx| cx.focus_handle().tab_stop(true));
    let (dialog, _, _) = open_dialog(cx, vec![("card-dialog-button", button.clone())], &button);
    cx.update(|window, cx| layers::opened_from_approval_card(dialog, window, cx));
    let report = missed_example_host();
    helm.reply(save, 200, Some(report.clone()));
    settle(cx);
    refresh_saved_token(&mut helm, catalog, &report);
    settle(cx);
    assert!(is_open(cx, dialog));
    assert!(drawn(cx, "credentials-undelivered-0"));
    assert_delivery_mark(cx, true);
    keys(cx, "escape");
    assert!(!is_open(cx, dialog));
    close_after_report(cx);
}

/// A waiting Close can put the question about the key right over the newly saved token's
/// report. Both answers must leave the user a chance to see the hosts without the prompt.
#[gpui::test]
fn a_close_question_covering_missed_hosts_does_not_count_as_seen(cx: &mut TestAppContext) {
    use crate::test_support::one_command;
    for save_key in [false, true] {
        let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
        let catalog = json!([entry("ci-token", "github_token", 1, &[])]);
        show_credentials(&mut helm, cx, catalog.clone());
        fill(cx, "tensorlake-key", "fictional-key");
        press(cx, "credential-edit-ci-token");
        fill(cx, "credential-secret", "fixture");
        press(cx, "credential-save");
        let (save, _) = one_command(&mut helm, Method::Put, "/api/credentials/ci-token");
        click(cx, "settings-close");
        assert!(any_open(cx) && !drawn(cx, "prompt"));
        let report = missed_example_host();
        helm.reply(save, 200, Some(report.clone()));
        settle(cx);
        refresh_saved_token(&mut helm, catalog, &report);
        settle(cx);
        assert_eq!(
            label_of(cx, "settings-close-unsaved").as_deref(),
            Some("Unsaved: Tensorlake API key in Credentials")
        );
        assert!(drawn(cx, "credentials-undelivered-0"));
        assert_delivery_mark(cx, true);
        if save_key {
            click(cx, "prompt-confirm");
            super::tensorlake_tests::pass_key_check(&mut helm, cx);
            let (key, _) = one_command(&mut helm, Method::Put, "/api/tensorlake");
            helm.reply(key, 200, Some(account(true)));
            settle(cx);
        } else {
            click(cx, "prompt-alternative-0");
        }
        close_after_report(cx);
    }
}

/// Leave the last write of a closing Save outstanding. Draw the overview between replies to
/// exercise the frame that would otherwise retire the warning before Add can fail.
fn closing_with_add_pending(
    cx: &mut TestAppContext,
) -> (FakeHelm, &mut VisualTestContext, FakeCommand, Value) {
    use crate::test_support::{meta, one_command};
    use farhelm_proto::ui_channel::{Collection, CollectionState};
    let (mut helm, cx, _) = super::tests::open_rail_with(
        cx,
        &Preferences::default(),
        vec![CollectionState {
            collection: Collection::CustomAgents,
            meta: meta(&[]),
            entries: vec![],
        }],
    );
    let saved = json!([entry("ci-token", "github_token", 1, &[])]);
    show_credentials(&mut helm, cx, saved.clone());
    click_section(cx, Section::AddCustomAgent);
    fill(cx, "custom-agent-name", "Fixture Agent");
    fill(cx, "custom-agent-command", "fixture-agent");
    click_section(cx, Section::Credentials);
    let (read, _) = one_command(&mut helm, Method::Get, "/api/credentials");
    helm.reply(read, 200, Some(saved));
    settle(cx);
    press(cx, "credential-edit-ci-token");
    fill(cx, "credential-secret", "fictional-replacement");
    super::tests::ask_to_close_over_a_draft(cx);
    click(cx, "prompt-confirm");
    let (save, _) = one_command(&mut helm, Method::Put, "/api/credentials/ci-token");
    helm.reply(save, 200, Some(missed_example_host()));
    settle(cx);
    let writes = sent(&mut helm);
    let [read, add]: [FakeCommand; 2] = writes.try_into().expect("catalog and Add");
    assert_eq!(read.path, "/api/credentials");
    assert_eq!(add.path, "/api/custom-agents");
    let catalog = json!([entry("ci-token", "github_token", 2, &[])]);
    helm.reply(read.id, 200, Some(catalog.clone()));
    settle(cx);
    assert!(drawn(cx, "credentials-undelivered-0"));
    assert_delivery_mark(cx, true);
    (helm, cx, add, catalog)
}

/// Reopen the reported token while Add is out. The editor covers the overview when Add fails,
/// so only resolving the token can retire the mark while Search hides the next reply.
#[gpui::test]
fn resolving_a_hidden_report_retires_the_delivery_mark(cx: &mut TestAppContext) {
    for delete in [true, false] {
        let (mut helm, cx, add, _) = closing_with_add_pending(cx);
        press(cx, "credential-edit-ci-token");
        helm.reply(add.id, 409, Some(json!("registration changed")));
        settle(cx);
        assert!(drawn(cx, "credential-editor"));
        assert_delivery_mark(cx, true);
        let (method, reply) = if delete {
            delete_credential(cx);
            (Method::Delete, json!({}))
        } else {
            fill(cx, "credential-secret", "replacement");
            press(cx, "credential-save");
            (
                Method::Put,
                json!({"credential":entry("ci-token","github_token",3,&[]),"delivery_failures":[]}),
            )
        };
        let (request, _) =
            crate::test_support::one_command(&mut helm, method, "/api/credentials/ci-token");
        click(cx, "settings-search-field");
        assert!(crate::test_support::focus_in(cx, "settings-search-field"));
        cx.simulate_input("github tokens");
        settle(cx);
        assert!(drawn(cx, "settings-delivery-warning"));
        helm.reply(request, 200, Some(reply));
        settle(cx);
        assert!(drawn(cx, "settings-search-heading"));
        assert!(!drawn(cx, "settings-delivery-warning"));
        assert_delivery_mark(cx, false);
    }
}

/// When Add fails during Search its error must remain primary. Discard still has to drop
/// the refused draft before the earlier delivery report can hold the dialog open.
#[gpui::test]
fn discarding_a_refused_add_reveals_missed_hosts(cx: &mut TestAppContext) {
    let (mut helm, cx, add, _) = closing_with_add_pending(cx);
    click(cx, "settings-search-field");
    assert!(crate::test_support::focus_in(cx, "settings-search-field"));
    cx.simulate_input("checkout folder");
    settle(cx);
    helm.reply(add.id, 409, Some(json!("registration changed")));
    settle(cx);
    assert!(crate::test_support::focus_in(cx, "settings-search-field"));
    assert!(super::tests::close_outcome(cx).contains("Add custom agent"));
    assert!(drawn(cx, "settings-delivery-warning"));
    super::tests::ask_to_close_over_a_draft(cx);
    click(cx, "prompt-alternative-0");
    close_after_report(cx);
}

/// Retrying Add from its page must leave the warning alone. Retrying through Close should
/// reveal it immediately. Neither path should forget it along with the failed save sequence.
#[gpui::test]
fn fixing_a_refused_add_preserves_unseen_delivery(cx: &mut TestAppContext) {
    for closing in [true, false] {
        let (mut helm, cx, add, _) = closing_with_add_pending(cx);
        helm.reply(add.id, 409, Some(json!("registration changed")));
        settle(cx);
        assert_eq!(
            label_of(cx, "custom-agent-error").as_deref(),
            Some("registration changed")
        );
        assert_delivery_mark(cx, true);
        fill(cx, "custom-agent-command", "fixed-agent");
        if closing {
            super::tests::ask_to_close_over_a_draft(cx);
            click(cx, "prompt-confirm");
        } else {
            click(cx, "custom-agent-save-add-custom-agent");
        }
        let (id, body) =
            crate::test_support::one_command(&mut helm, Method::Post, "/api/custom-agents");
        accept_add(&mut helm, id, body);
        settle(cx);
        if !closing {
            assert_delivery_mark(cx, true);
            assert!(!drawn(cx, "settings-close-outcome"));
            click(cx, "settings-close");
        }
        close_after_report(cx);
    }
}

/// A close that missed hosts has to stay open even if the user cancels another edit
/// while the last approved write is out. The overview must still explain why.
#[gpui::test]
fn cancelling_another_edit_preserves_the_delivery_report_during_a_closing_save(
    cx: &mut TestAppContext,
) {
    use crate::test_support::one_command;
    let (mut helm, cx, add, catalog) = closing_with_add_pending(cx);
    press(cx, "credentials-add-endpoint");
    press(cx, "credential-cancel");
    let (refresh, _) = one_command(&mut helm, Method::Get, "/api/credentials");
    // The report must already be back while the catalog refresh queues behind Add.
    assert!(drawn(cx, "credentials-undelivered-0"));
    accept_add(&mut helm, add.id, add.body.expect("registration"));
    settle(cx);
    assert!(any_open(cx));
    // Cancel counts as moving on. The closing Save can still point to the
    // report, even though the catalog refresh hasn't come back yet.
    let outcome = super::tests::close_outcome(cx);
    assert!(
        outcome.contains("Credentials") && outcome.contains("hosts"),
        "{outcome}"
    );
    helm.reply(refresh, 200, Some(catalog));
    settle(cx);
    assert_eq!(super::tests::close_outcome(cx), outcome);
    assert!(drawn(cx, "credentials-undelivered-0"));
    assert_eq!(sent(&mut helm), []);
}

/// Model Add's reply ordering (R-6XCCZ). The new row can affect which page and control survive the reply.
fn accept_add(helm: &mut FakeHelm, request: u64, body: Value) {
    use crate::test_support::meta;
    use farhelm_proto::ui_channel::{Collection, CollectionChanges, KeyedEntry};
    let id = body["id"].as_str().expect("agent id");
    helm.push(CollectionChanges {
        collection: Collection::CustomAgents,
        meta: meta(&[id]),
        upsert: vec![KeyedEntry {
            key: id.into(),
            value: body.clone(),
        }],
        remove: vec![],
    });
    helm.reply(request, 201, Some(body));
}

/// A saved token that missed hosts needs a delivery report even when search excludes Credentials.
/// Keep the query and focus, and show the hosts on the overview once the user clears the search.
#[gpui::test]
fn missed_hosts_do_not_interrupt_search(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    show_credentials(
        &mut helm,
        cx,
        json!([entry("ci-token", "github_token", 1, &[])]),
    );
    press(cx, "credential-edit-ci-token");
    fill(cx, "credential-secret", "fictional-replacement");
    super::tests::ask_to_close_over_a_draft(cx);
    click(cx, "prompt-confirm");
    let (save, _) =
        crate::test_support::one_command(&mut helm, Method::Put, "/api/credentials/ci-token");
    click(cx, "settings-search-field");
    assert!(crate::test_support::focus_in(cx, "settings-search-field"));
    cx.simulate_input("checkout folder");
    settle(cx);
    assert!(!drawn(cx, section_button(Section::Credentials)));
    helm.reply(save, 200, Some(missed_example_host()));
    settle(cx);
    let (read, _) = crate::test_support::one_command(&mut helm, Method::Get, "/api/credentials");
    helm.reply(
        read,
        200,
        Some(json!([entry("ci-token", "github_token", 2, &[])])),
    );
    settle(cx);
    assert!(crate::test_support::focus_in(cx, "settings-search-field"));
    assert!(drawn(cx, "settings-search-heading"));
    assert!(!drawn(cx, section_button(Section::Credentials)));
    let outcome = super::tests::close_outcome(cx);
    assert!(
        outcome.contains("saved") && outcome.contains("Credentials") && outcome.contains("hosts"),
        "{outcome}"
    );
    keys(cx, "escape");
    assert!(!drawn(cx, "settings-close-outcome"));
    assert!(!drawn(cx, "credential-editor"));
    assert_eq!(
        label_of(cx, "credentials-undelivered-0").as_deref(),
        Some(MISSED_EXAMPLE_LINE)
    );
    assert_eq!(sent(&mut helm), []);
}

/// R-NR1D5: a close waits for the helm's answer, and a credential Delete has no draft for the close
/// question to name, so a close that went on over it would drop a refusal unseen. Specified: with the Delete of `free`
/// out, Escape keeps Settings open and asks nothing; the done answer closes the editor and Settings.
#[gpui::test]
fn a_close_waits_for_a_credential_delete(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_credentials(
        &mut helm,
        cx,
        json!([entry("free", "endpoint_token", 1, &[])]),
    );
    press(cx, "credential-edit-free");
    delete_credential(cx);
    let (delete, method, _, _) = one_command(&mut helm);
    assert_eq!(method, Method::Delete, "the premise: the Delete is out");
    keys(cx, "escape");
    assert!(any_open(cx), "Escape waits for the Delete");
    assert!(!drawn(cx, "prompt"));
    helm.reply(delete, 200, Some(json!({})));
    settle(cx);
    assert!(!any_open(cx), "the done Delete let the close go on");
}

/// The refusal is the reason the close in [`a_close_waits_for_a_credential_delete`] waits at all (R-NR1D5), so it needs
/// its own check: a close that went on over a refused Delete would hide the helm's reason the moment it arrived.
/// Specified: with the Delete of `free` out and Sessions shown, Escape keeps Settings open and asks nothing; the
/// helm's refusal then stops the close and brings Credentials back with the editor open on its reason, still asking
/// nothing.
#[gpui::test]
fn a_refused_credential_delete_stops_the_close_that_waited_for_it(cx: &mut TestAppContext) {
    const REFUSAL: &str = "a recipe uses this credential";
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_credentials(
        &mut helm,
        cx,
        json!([entry("free", "endpoint_token", 1, &[])]),
    );
    press(cx, "credential-edit-free");
    delete_credential(cx);
    let (delete, method, _, _) = one_command(&mut helm);
    assert_eq!(method, Method::Delete, "the premise: the Delete is out");
    // Away from Credentials, so the refusal has to bring the editor back rather than find it already shown.
    click_section(cx, Section::Sessions);
    assert_eq!(
        super::tests::heading(cx).as_deref(),
        Some("Sessions"),
        "the premise: the editor is out of view"
    );
    keys(cx, "escape");
    assert!(any_open(cx), "Escape waits for the Delete");
    assert!(!drawn(cx, "prompt"), "the wait asks nothing");
    helm.reply(delete, 409, Some(json!(REFUSAL)));
    settle(cx);
    assert!(any_open(cx), "the refusal stopped the close");
    assert!(!drawn(cx, "prompt"), "and asked nothing");
    assert_eq!(super::tests::heading(cx).as_deref(), Some("Credentials"));
    assert!(drawn(cx, "credential-editor"), "the editor is back in view");
    assert_eq!(label_of(cx, "credential-error").as_deref(), Some(REFUSAL));
}

/// A replacement the helm saved but did not deliver everywhere closes its editor, and the overview lists the hosts it
/// missed. A close that went on would hide that list the moment it appeared, so whether the save ran from the close
/// question or from the editor's own Save with Close pressed meanwhile, Settings stays open on the overview. Specified:
/// a replacement typed, Sessions shown, Close and Save send it; its answer with a missed host keeps Settings open on
/// Credentials with the line and nothing asked. In a new opening, the editor's own Save, then Escape, and the same
/// answer do the same.
#[gpui::test]
fn missed_hosts_reported_while_closing_keep_settings_on_the_overview(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    let saved = entry("ci-token", "github_token", 1, &[]);
    show_credentials(&mut helm, cx, json!([saved.clone()]));
    press(cx, "credential-edit-ci-token");
    fill(cx, "credential-secret", "fictional-replacement");
    click_section(cx, Section::Sessions);
    click(cx, "settings-close");
    click(cx, "prompt-confirm");
    // The question named one form, so it showed Credentials, which reads its catalog again.
    let sent_now = sent(&mut helm);
    let save = sent_now
        .iter()
        .find(|command| command.method == Method::Put)
        .expect("the premise: the close Save sent the replacement")
        .id;
    for read in sent_now
        .iter()
        .filter(|command| command.method == Method::Get)
    {
        helm.reply(
            read.id,
            200,
            Some(json!([entry("ci-token", "github_token", 1, &[])])),
        );
    }
    helm.reply(save, 200, Some(missed_example_host()));
    settle(cx);
    assert!(any_open(cx), "the missed host keeps Settings open");
    assert!(!drawn(cx, "prompt"));
    assert_eq!(super::tests::heading(cx).as_deref(), Some("Credentials"));
    assert!(drawn(cx, "credentials-undelivered-0"), "with the line");
    // At this window size the whole overview fits, so this shows the line is in view but not that the scroll stayed at
    // the top; missed_hosts_from_a_close_stay_in_view_in_a_short_window checks that in a window too short for the line
    // and the list's Add button together.
    assert!(
        super::tests::shows_whole(cx, "credentials-undelivered-0", super::tests::DIALOG_BODY),
        "the line is in view"
    );
    let (read, _, _, _) = one_command(&mut helm);
    helm.reply(
        read,
        200,
        Some(json!([entry("ci-token", "github_token", 2, &[])])),
    );
    settle(cx);
    keys(cx, "escape");
    assert!(
        !any_open(cx),
        "the report seen, nothing else holds the close"
    );

    show_credentials(&mut helm, cx, json!([saved]));
    press(cx, "credential-edit-ci-token");
    fill(cx, "credential-secret", "fictional-replacement");
    press(cx, "credential-save");
    let (save, _, _, _) = one_command(&mut helm);
    keys(cx, "escape");
    assert!(any_open(cx), "the premise: Escape waits for the save");
    helm.reply(save, 200, Some(missed_example_host()));
    settle(cx);
    assert!(any_open(cx), "the missed host keeps Settings open");
    assert!(!drawn(cx, "prompt"));
    assert!(drawn(cx, "credentials-undelivered-0"), "with the line");
}

/// How a close in [`missed_hosts_from_a_close_stay_in_view`] starts, once a replacement is typed in the editor.
#[derive(Clone, Copy, Debug)]
enum MissedHostsClose {
    /// Sessions shown, then Settings' own Close and the question's Save: focus stays on that Close.
    CloseFromAnotherPage,
    /// Escape pressed in the editor's secret field, then the question's Save: the field holding focus goes away with
    /// the editor.
    EscapeInTheSecretField,
    /// The editor's own Save clicked under macOS's click rule, which leaves focus in the secret field, then Escape
    /// while the save is out: the close waits, and the field holding focus goes away with the editor.
    EscapeWhileTheEditorSaves,
    /// As [`MissedHostsClose::EscapeInTheSecretField`], then Escape pressed again while the question's Save is out, as
    /// someone does when nothing seems to happen: the same close, not a sign of moving on.
    EscapeAgainWhileTheCloseSaves,
}

/// R-MBG7X and R-FCTN5: a close that met missed hosts stays open "on the Credentials overview, where those hosts are
/// listed", and R-FCTN5 keeps the reason it stayed open in view. The lines naming the hosts are the overview's first
/// rows, while focus leaving the closed editor lands on a control further down (its list's Add button, or the closest
/// remaining control when the editor took focus with it, R-KR9GC), and a focus move scrolls to the control it focuses
/// (R-4XB1H). In a window too short for both, that move used to undo the close's scroll to the top. Specified, for each
/// way of starting the close (`route`): in a window 560 pixels tall, the save's answer with a missed host keeps
/// Settings open on Credentials with the line wholly inside the body's visible part, the GitHub tokens Add button below
/// it, and focus on `focus_on`, outside the scrolling page.
fn missed_hosts_from_a_close_stay_in_view(
    cx: &mut TestAppContext,
    route: MissedHostsClose,
    focus_on: &str,
) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    cx.simulate_resize(gpui::size(gpui::px(720.), gpui::px(560.)));
    settle(cx);
    show_credentials(
        &mut helm,
        cx,
        json!([entry("ci-token", "github_token", 1, &[])]),
    );
    press(cx, "credential-edit-ci-token");
    fill(cx, "credential-secret", "fictional-replacement");
    match route {
        MissedHostsClose::CloseFromAnotherPage => {
            click_section(cx, Section::Sessions);
            click(cx, "settings-close");
            click(cx, "prompt-confirm");
        }
        MissedHostsClose::EscapeInTheSecretField => {
            assert!(
                editor_start_focused(cx),
                "the premise: focus is in the secret field"
            );
            keys(cx, "escape");
            assert!(drawn(cx, "prompt"), "the premise: the close asks");
            click(cx, "prompt-confirm");
            assert!(
                editor_start_focused(cx),
                "the premise: the answer returns focus to the secret field, inside the closing editor"
            );
        }
        MissedHostsClose::EscapeWhileTheEditorSaves => {
            cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
            click(cx, "credential-save");
            assert!(
                editor_start_focused(cx),
                "the premise: the click left focus in the secret field"
            );
            keys(cx, "escape");
            assert!(any_open(cx), "the premise: Escape waits for the save");
        }
        MissedHostsClose::EscapeAgainWhileTheCloseSaves => {
            assert!(
                editor_start_focused(cx),
                "the premise: focus is in the secret field"
            );
            keys(cx, "escape");
            assert!(drawn(cx, "prompt"), "the premise: the close asks");
            click(cx, "prompt-confirm");
            assert!(
                editor_start_focused(cx),
                "the premise: the answer returns focus to the secret field, inside the closing editor"
            );
            keys(cx, "escape");
            assert!(
                any_open(cx) && !drawn(cx, "prompt"),
                "the premise: the second Escape neither closes nor asks"
            );
        }
    }
    let sent_now = sent(&mut helm);
    let save = sent_now
        .iter()
        .find(|command| command.method == Method::Put)
        .expect("the premise: the replacement's save went out")
        .id;
    for read in sent_now
        .iter()
        .filter(|command| command.method == Method::Get)
    {
        helm.reply(
            read.id,
            200,
            Some(json!([entry("ci-token", "github_token", 1, &[])])),
        );
    }
    helm.reply(save, 200, Some(missed_example_host()));
    settle(cx);
    assert!(any_open(cx), "the missed host keeps Settings open");
    assert!(!drawn(cx, "prompt"), "and asks nothing");
    assert_eq!(super::tests::heading(cx).as_deref(), Some("Credentials"));
    let body = super::tests::DIALOG_BODY;
    assert!(
        super::tests::shows_whole(cx, "credentials-undelivered-0", body),
        "the line {:?} is inside the body's visible part {:?}",
        crate::test_support::bounds(cx, "credentials-undelivered-0"),
        crate::test_support::bounds(cx, body)
    );
    assert!(
        crate::test_support::bounds(cx, "credentials-add-github").bottom()
            > crate::test_support::bounds(cx, body).bottom(),
        "the premise: the window is too short for the line and Add together"
    );
    assert_eq!(focused_id(cx).as_deref(), Some(focus_on));
}

/// [`missed_hosts_from_a_close_stay_in_view`] for a close started from another page with Settings' Close, which keeps
/// focus: the close question's answer returns it there.
#[gpui::test]
fn missed_hosts_from_a_close_stay_in_view_in_a_short_window(cx: &mut TestAppContext) {
    missed_hosts_from_a_close_stay_in_view(
        cx,
        MissedHostsClose::CloseFromAnotherPage,
        "settings-close",
    );
}

/// [`missed_hosts_from_a_close_stay_in_view`] for Escape pressed in the secret field: the recovery for the field that
/// goes away with the editor used to pick the closest control in the page and scroll the line off.
#[gpui::test]
fn missed_hosts_from_escape_in_the_secret_field_stay_in_view(cx: &mut TestAppContext) {
    missed_hosts_from_a_close_stay_in_view(
        cx,
        MissedHostsClose::EscapeInTheSecretField,
        "settings-footer-close",
    );
}

/// [`missed_hosts_from_a_close_stay_in_view`] for a close that waits on the editor's own Save: Settings is closing
/// once that save settles, so it is the same report and the same move, although the Escape that started the close came
/// after the save's own press.
#[gpui::test]
fn missed_hosts_from_a_close_waiting_on_the_editors_save_stay_in_view(cx: &mut TestAppContext) {
    missed_hosts_from_a_close_stay_in_view(
        cx,
        MissedHostsClose::EscapeWhileTheEditorSaves,
        "settings-footer-close",
    );
}

/// R-RW94D and R-8E0C9: a closing save's preference for the footer's Close is stated from the close's latest press, so
/// it yields once the user moves on, like the waiting close itself. Without this a click in the editor while
/// its save is out would still send focus to Close when the reply came, and a keyboard user's next Space would then
/// close Settings although they never saw the close resume. Specified: under macOS's click rule, the editor's Save
/// clicked, Escape while it is out, then a click in the secret field; the save's answer with a missed host leaves
/// Settings open on Credentials and focus on a control other than the footer's Close: the one recovery picks.
#[gpui::test]
fn a_closing_save_that_missed_hosts_leaves_focus_to_recovery_once_the_user_moved_on(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_credentials(
        &mut helm,
        cx,
        json!([entry("ci-token", "github_token", 1, &[])]),
    );
    press(cx, "credential-edit-ci-token");
    fill(cx, "credential-secret", "fictional-replacement");
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    click(cx, "credential-save");
    let (save, _, _, _) = one_command(&mut helm);
    keys(cx, "escape");
    let waiting = cx.update(|_, cx| {
        layers::last_opened::<super::SettingsDialog>(cx)
            .is_some_and(|dialog| dialog.read(cx).close_waiting.is_some())
    });
    assert!(
        waiting,
        "the premise: Escape left a close waiting for the save"
    );
    click(cx, "credential-secret");
    assert!(
        editor_start_focused(cx),
        "the premise: focus is still in the secret field, inside the closing editor"
    );
    helm.reply(save, 200, Some(missed_example_host()));
    settle(cx);
    assert!(any_open(cx), "the moved-on close does not close Settings");
    assert_eq!(super::tests::heading(cx).as_deref(), Some("Credentials"));
    let focused = focused_id(cx);
    assert!(
        focused.is_some(),
        "recovery leaves focus on a drawn control"
    );
    assert_ne!(focused.as_deref(), Some("settings-footer-close"));
}

/// [`a_closing_save_that_missed_hosts_leaves_focus_to_recovery_once_the_user_moved_on`] for a close started by the
/// question's Save, whose loop keeps the answer as the close's press. A Close or Escape pressed again renews it
/// (`missed_hosts_stay_in_view_when_escape_is_pressed_again_while_the_close_saves`), but other input is moving on, and
/// a press taken when the reply arrives instead would hide that. Specified: Escape in the secret field and the
/// question's Save, then a click in the secret field while the save is out; the save's answer with a missed host leaves
/// Settings open on Credentials and focus on a control other than the footer's Close.
#[gpui::test]
fn missed_hosts_from_the_questions_save_leave_focus_to_recovery_once_the_user_moved_on(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_credentials(
        &mut helm,
        cx,
        json!([entry("ci-token", "github_token", 1, &[])]),
    );
    press(cx, "credential-edit-ci-token");
    fill(cx, "credential-secret", "fictional-replacement");
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    assert!(
        editor_start_focused(cx),
        "the premise: focus is in the secret field"
    );
    keys(cx, "escape");
    assert!(drawn(cx, "prompt"), "the premise: the close asks");
    click(cx, "prompt-confirm");
    let save = sent(&mut helm)
        .into_iter()
        .find(|command| command.method == Method::Put)
        .expect("the premise: the question's Save sent the replacement")
        .id;
    click(cx, "credential-secret");
    assert!(
        editor_start_focused(cx),
        "the premise: focus is still in the secret field, inside the closing editor"
    );
    helm.reply(save, 200, Some(missed_example_host()));
    settle(cx);
    assert!(any_open(cx), "the missed host keeps Settings open");
    assert_eq!(super::tests::heading(cx).as_deref(), Some("Credentials"));
    let focused = focused_id(cx);
    assert!(
        focused.is_some(),
        "recovery leaves focus on a drawn control"
    );
    assert_ne!(focused.as_deref(), Some("settings-footer-close"));
}

/// [`missed_hosts_from_a_close_stay_in_view`] for Escape pressed again while the close question's Save is out. That
/// press is the likeliest input while nothing seems to happen; taken as moving on, it used to let recovery pick a
/// control in the page and scroll the line off.
#[gpui::test]
fn missed_hosts_stay_in_view_when_escape_is_pressed_again_while_the_close_saves(
    cx: &mut TestAppContext,
) {
    missed_hosts_from_a_close_stay_in_view(
        cx,
        MissedHostsClose::EscapeAgainWhileTheCloseSaves,
        "settings-footer-close",
    );
}

/// R-7HPJ6: the close answers apply to the drafts listed when the question opened, and a changed draft stays in Settings
/// for a fresh action. A close Save sends its drafts one at a time and Settings stays editable meanwhile, so a token
/// typed while an earlier draft's save is out must not ride along unapproved; the editor's edit version (its token's
/// edit revision and its name) is the only thing that tells the two tokens apart. Specified: a Tensorlake key and a
/// replacement token typed, Close and Save send the key first; while it is out a different token is typed; the key's
/// answer sends nothing more and leaves Settings open with the newer token in the editor, whose own Save sends it.
/// That nothing is sent proves the point only because the loop does reach the credential after the key's answer, which
/// `a_refused_editor_save_comes_back_in_front_of_the_key_form` shows; keep the two together.
#[gpui::test]
fn a_close_save_does_not_send_a_token_typed_after_the_question(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_credentials(
        &mut helm,
        cx,
        json!([entry("ci-token", "github_token", 1, &[])]),
    );
    fill(cx, "tensorlake-key", "fictional-tensorlake-key");
    press(cx, "credential-edit-ci-token");
    fill(cx, "credential-secret", "fictional-approved-token");
    click(cx, "settings-close");
    let question = label_of(cx, "settings-close-unsaved").unwrap_or_default();
    assert!(
        question.contains("Tensorlake API key") && question.contains("Credential"),
        "the premise: the question lists both drafts: {question}"
    );
    click(cx, "prompt-confirm");
    super::tensorlake_tests::pass_key_check(&mut helm, cx);
    let (key_save, method, path, _) = one_command(&mut helm);
    assert_eq!(
        (method, path.as_str()),
        (Method::Put, "/api/tensorlake"),
        "the premise: the key's save goes out first"
    );
    fill(cx, "credential-secret", "fictional-later-token");
    press(cx, "credential-save");
    assert_eq!(sent(&mut helm), [], "Save cannot overtake the key write");
    helm.reply(key_save, 200, Some(account(true)));
    settle(cx);
    assert_eq!(
        sent(&mut helm),
        [],
        "the token typed after the question is not sent"
    );
    assert!(any_open(cx), "the changed draft keeps Settings open");
    assert_eq!(secret(cx).1, "fictional-later-token");
    press(cx, "credential-save");
    let (_, method, path, body) = one_command(&mut helm);
    assert_eq!(
        (method, path.as_str()),
        (Method::Put, "/api/credentials/ci-token")
    );
    assert_eq!(body, json!({ "secret": "fictional-later-token" }));
}

/// A close Save closes Settings once its drafts are saved, but work started while it ran (a switch's save, a Test) has
/// an outcome nobody would see if Settings closed over it. Specified: a credential replacement typed, Close and Save
/// send it; while it is out a frames-switch save starts on Sessions; the credential's done answer leaves Settings open
/// with the switch's save still out and nothing asked.
#[gpui::test]
fn a_close_save_does_not_close_over_work_started_while_it_ran(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_credentials(
        &mut helm,
        cx,
        json!([entry("ci-token", "github_token", 1, &[])]),
    );
    press(cx, "credential-edit-ci-token");
    fill(cx, "credential-secret", "fictional-replacement");
    click(cx, "settings-close");
    click(cx, "prompt-confirm");
    let save = sent(&mut helm)
        .into_iter()
        .find(|command| command.method == Method::Put)
        .expect("the premise: the close Save sent the replacement");
    click_section(cx, Section::Sessions);
    click(cx, crate::settings::Choice::ColorTerminalFrames.id());
    let switch = sent(&mut helm)
        .into_iter()
        .find(|command| command.path == "/api/preferences")
        .expect("the premise: the switch's save is out");
    helm.reply(
        save.id,
        200,
        Some(json!({ "credential": entry("ci-token", "github_token", 2, &[]), "delivery_failures": [] })),
    );
    settle(cx);
    assert!(any_open(cx), "the switch's save keeps Settings open");
    assert!(!drawn(cx, "prompt"));
    helm.reply(switch.id, 204, None);
    settle(cx);
    assert!(any_open(cx), "and nothing closes it later on its own");
}

/// R-NS0X3: the close question shows the affected page behind it when every affected form is on one page.
/// Credentials holds two forms, its Tensorlake key and a credential editor, which count as that one page. Specified:
/// with a key typed and a new endpoint token's draft open, Close from Sessions names both forms and shows Credentials.
#[gpui::test]
fn two_drafts_on_credentials_show_that_page_behind_the_close_question(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_credentials(&mut helm, cx, json!([]));
    fill(cx, "tensorlake-key", "fictional-tensorlake-key");
    press(cx, "credentials-add-endpoint");
    fill(cx, "credential-name", "test-endpoint");
    fill(cx, "credential-secret", "fictional-endpoint-token");
    click_section(cx, Section::Sessions);
    click(cx, "settings-close");
    assert_eq!(
        label_of(cx, "settings-close-unsaved").as_deref(),
        Some("Unsaved: Tensorlake API key in Credentials, Credential")
    );
    assert_eq!(super::tests::heading(cx).as_deref(), Some("Credentials"));
}

/// Once the overview has shown the missed host, Escape during an unrelated switch save should
/// close Settings as soon as that save finishes. Retaining the report must not hold every Close.
#[gpui::test]
fn a_delivery_report_already_seen_does_not_hold_a_later_close(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_credentials(
        &mut helm,
        cx,
        json!([entry("ci-token", "github_token", 1, &[])]),
    );
    press(cx, "credential-edit-ci-token");
    fill(cx, "credential-secret", "fictional-replacement");
    press(cx, "credential-save");
    let (save, _, _, _) = one_command(&mut helm);
    helm.reply(save, 200, Some(missed_example_host()));
    settle(cx);
    assert!(
        drawn(cx, "credentials-undelivered-0"),
        "the premise: the line shows"
    );
    let (read, _, _, _) = one_command(&mut helm);
    helm.reply(
        read,
        200,
        Some(json!([entry("ci-token", "github_token", 2, &[])])),
    );
    settle(cx);

    click_section(cx, Section::Sessions);
    click(cx, crate::settings::Choice::ColorTerminalFrames.id());
    let (switch, _, _, _) = one_command(&mut helm);
    keys(cx, "escape");
    assert!(any_open(cx), "the premise: Escape waits for the switch");
    helm.reply(switch, 204, None);
    settle(cx);
    assert!(
        !any_open(cx),
        "the report seen before Close does not hold it"
    );
}

// ---- The overview --------------------------------------------------------------------------------------------------

/// The catalog is helm state the helm does not push, so the section reads it each time it shows (coming back from
/// another section must show current recipe use), and must not offer Add before it knows the names already taken (the
/// old Add was unavailable until the list loaded). What the section's two lists hold is R-8C32M's. Specified: showing
/// Credentials sends the section's reads, one catalog read among them; before the catalog answers, Add GitHub token is
/// unavailable and "Loading credentials…" shows, to a screen reader too (R-R6TZG); once answered, each entry is drawn
/// as a row in its kind's list with its use and its time to the minute in the viewer's local time (the app's zone
/// pinned five and a half hours east of UTC here, with no zone named), Saved for a first revision and Replaced for a
/// later one; a list with no entries says "None saved."; showing Sessions and Credentials again reads the catalog once
/// more and nothing else.
#[gpui::test]
fn credentials_reads_its_catalog_whenever_shown_and_lists_each_entry_in_its_kinds_list(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    cx.update(|_, cx| local_time::pin(5 * 3_600 + 1_800, cx));
    open_settings(cx);
    click(cx, section_button(Section::Credentials));
    let reads = sent(&mut helm);
    assert_eq!(
        reads.len(),
        SHOWN_READS.len(),
        "the section's reads: {reads:?}"
    );
    assert_eq!(
        available(cx, "credentials-add-github"),
        Some(false),
        "Add waits for the list"
    );
    assert!(painted(cx).contains("Loading credentials…"));
    assert_eq!(
        label_of(cx, "credentials-loading").as_deref(),
        Some("Loading credentials…")
    );
    let catalog = json!([
        entry("ci-token", "github_token", 1, &["build"]),
        entry("work-endpoint", "endpoint_token", 2, &[]),
    ]);
    answer(&mut helm, reads, &catalog);
    settle(cx);

    assert_eq!(available(cx, "credentials-add-github"), Some(true));
    assert!(!drawn(cx, "credentials-loading"));
    let text = painted(cx);
    assert!(
        text.contains("ci-token Used by recipes: build. Saved 2026-11-14, 14:35"),
        "{text}"
    );
    assert!(
        text.contains(
            "API endpoint tokens Add endpoint token work-endpoint Not assigned. Choose this credential in a recipe or \
             an SSH host's settings. Replaced 2026-11-14, 14:35"
        ),
        "{text}"
    );
    assert!(
        text.find("ci-token").unwrap() < text.find("API endpoint tokens").unwrap(),
        "the GitHub token is in its own list: {text}"
    );
    assert!(
        !text.contains("subscription"),
        "no agent login list: {text}"
    );

    click(cx, section_button(Section::Sessions));
    click(cx, section_button(Section::Credentials));
    let again: Vec<(Method, String)> = sent(&mut helm)
        .into_iter()
        .map(|read| (read.method, read.path))
        .collect();
    assert_eq!(
        again,
        [(Method::Get, "/api/credentials".to_owned())],
        "the catalog alone, read again"
    );
}

/// R-Y6DQK: "The Credentials overview and each credential editor show one prominent, danger-tinted Not encrypted on
/// disk warning", and "The overview's warning names the Tensorlake API key, so the key form there shows none of its
/// own". A second warning, or one that forgot the key, would misstate what is stored in plain text. Specified: the
/// overview draws one warning, naming the Tensorlake API key; the editor draws one, without it, and the overview's is
/// gone while the editor shows.
#[gpui::test]
fn the_overview_and_the_editor_each_show_one_storage_warning(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_credentials(&mut helm, cx, json!([]));
    let overview = label_of(cx, "credentials-storage-warning").expect("the overview's warning");
    assert!(overview.starts_with("Not encrypted on disk."), "{overview}");
    assert!(
        overview.contains("including the Tensorlake API key"),
        "{overview}"
    );
    assert_eq!(painted(cx).matches("Not encrypted on disk").count(), 1);

    press(cx, "credentials-add-github");
    assert!(!drawn(cx, "credentials-storage-warning"));
    let editor = label_of(cx, "credential-storage-warning").expect("the editor's warning");
    assert!(!editor.contains("Tensorlake"), "{editor}");
    assert_eq!(painted(cx).matches("Not encrypted on disk").count(), 1);
}

/// A failed read must not look like an empty catalog, or the user would believe nothing is saved and try to add a name
/// that exists (the old "Keep a failed read distinct from an empty catalog so the editor can offer Retry"). Specified:
/// a refused catalog read shows the helm's words as an alert with Retry loading, and no list says "None saved."; Retry
/// sends the read again, and its answer lists the rows and drops the alert.
#[gpui::test]
fn a_failed_catalog_read_shows_its_reason_and_retry_reads_again(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    click(cx, section_button(Section::Credentials));
    for read in sent(&mut helm) {
        if read.path == "/api/credentials" {
            helm.reply(read.id, 500, Some(json!("could not read credentials")));
        } else {
            answer(&mut helm, vec![read], &json!([]));
        }
    }
    settle(cx);
    assert_eq!(
        label_of(cx, "credentials-load-error").as_deref(),
        Some("could not read credentials")
    );
    assert!(!painted(cx).contains("None saved."));

    press(cx, "credentials-retry");
    let (id, method, path, _) = one_command(&mut helm);
    assert_eq!((method, path.as_str()), (Method::Get, "/api/credentials"));
    helm.reply(
        id,
        200,
        Some(json!([entry("ci-token", "github_token", 1, &[])])),
    );
    settle(cx);
    assert!(!drawn(cx, "credentials-load-error"));
    assert!(painted(cx).contains("ci-token"));
}

// ---- The editor ----------------------------------------------------------------------------------------------------

/// Creation fixes a credential's name and kind, so Save must send all three in one creation, under the key of the
/// credential it creates, and a done save must show the new entry, which only a fresh read can (the catalog is not
/// pushed). Specified: Add GitHub token opens "New GitHub token" with focus on Name; Save is unavailable until a token
/// is typed; Save sends `POST /api/credentials` with the name, `github_token` and the token, as work on that name's key,
/// and shows "Saving…"; the helm's done answer closes the editor, puts focus back on Add GitHub token and reads the
/// catalog again, whose answer lists the new name.
#[gpui::test]
fn a_new_credential_saves_its_name_kind_and_secret_and_the_list_reads_again(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_credentials(&mut helm, cx, json!([]));
    press(cx, "credentials-add-github");
    assert_eq!(
        label_of(cx, "credential-editor-title").as_deref(),
        Some("New GitHub token")
    );
    assert!(editor_start_focused(cx), "focus starts on Name");
    fill(cx, "credential-name", "ci-token");
    assert_eq!(
        available(cx, "credential-save"),
        Some(false),
        "nothing to save yet"
    );
    fill(cx, "credential-secret", "fictional-token");

    reach(cx, "credential-save");
    keys(cx, "space");
    let (id, method, path, body) = one_command(&mut helm);
    assert_eq!((method, path.as_str()), (Method::Post, "/api/credentials"));
    assert_eq!(
        body,
        json!({ "name": "ci-token", "kind": "github_token", "secret": "fictional-token" })
    );
    assert_eq!(
        credential_work(cx, "ci-token"),
        Some(Work::Save),
        "under the credential's own key"
    );
    assert!(drawn(cx, "credential-saving"));

    helm.reply(id, 201, Some(entry("ci-token", "github_token", 1, &[])));
    settle(cx);
    assert!(
        !drawn(cx, "credential-editor"),
        "a done save closes the editor"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("credentials-add-github"));
    let (id, method, path, _) = one_command(&mut helm);
    assert_eq!(
        (method, path.as_str()),
        (Method::Get, "/api/credentials"),
        "read again"
    );
    helm.reply(
        id,
        200,
        Some(json!([entry("ci-token", "github_token", 1, &[])])),
    );
    settle(cx);
    assert!(painted(cx).contains("ci-token"));
}

/// Replacing a token sends only the new secret, and even a
/// save that missed a host clears the editor. Back from a second edit leaves the
/// warning intact until a replacement of that credential reports no failures (R-JTP60).
#[gpui::test]
fn a_replacement_sends_only_the_secret_and_shows_the_hosts_it_did_not_reach(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    let saved = entry("ci-token", "github_token", 1, &[]);
    show_credentials(&mut helm, cx, json!([saved.clone()]));
    press(cx, "credential-edit-ci-token");
    assert_eq!(
        label_of(cx, "credential-editor-title").as_deref(),
        Some("GitHub token: ci-token")
    );
    assert!(
        editor_start_focused(cx),
        "the name is fixed, so focus is on the secret"
    );
    assert_eq!(
        secret(cx),
        (String::new(), String::new()),
        "the saved secret is never shown"
    );
    fill(cx, "credential-name", "renamed");
    assert!(!painted(cx).contains("renamed"), "the name is read-only");

    fill(cx, "credential-secret", "fictional-replacement");
    reach(cx, "credential-save");
    keys(cx, "space");
    let (id, method, path, body) = one_command(&mut helm);
    assert_eq!(
        (method, path.as_str()),
        (Method::Put, "/api/credentials/ci-token")
    );
    assert_eq!(body, json!({ "secret": "fictional-replacement" }));
    helm.reply(id, 200, Some(missed_example_host()));
    settle(cx);
    assert!(!drawn(cx, "credential-editor"));
    let replaced = entry("ci-token", "github_token", 2, &[]);
    refresh_catalog(&mut helm, cx, json!([replaced]));
    assert_eq!(
        label_of(cx, "credentials-undelivered-0").as_deref(),
        Some(MISSED_EXAMPLE_LINE)
    );

    press(cx, "credential-edit-ci-token");
    assert_eq!(secret(cx), (String::new(), String::new()));
    press(cx, "credential-back");
    refresh_catalog(&mut helm, cx, json!([replaced]));
    assert_eq!(
        label_of(cx, "credentials-undelivered-0").as_deref(),
        Some(MISSED_EXAMPLE_LINE)
    );
    assert!(drawn(cx, "credentials-delivery-warning"));

    press(cx, "credential-edit-ci-token");
    fill(cx, "credential-secret", "fictional-retry");
    press(cx, "credential-save");
    let (id, body) =
        crate::test_support::one_command(&mut helm, Method::Put, "/api/credentials/ci-token");
    assert_eq!(body, json!({"secret": "fictional-retry"}));
    let delivered = entry("ci-token", "github_token", 3, &[]);
    helm.reply(
        id,
        200,
        Some(json!({"credential": delivered, "delivery_failures": []})),
    );
    settle(cx);
    refresh_catalog(&mut helm, cx, json!([delivered]));
    assert!(!drawn(cx, "credentials-delivery-warning"));
    assert!(!drawn(cx, "credentials-undelivered-0"));
}

/// Every return to the overview reads the catalog again. Check the report after
/// that read so a refresh that accidentally drops the warning fails the test.
fn refresh_catalog(helm: &mut FakeHelm, cx: &mut VisualTestContext, catalog: Value) {
    let (read, _) = crate::test_support::one_command(helm, Method::Get, "/api/credentials");
    helm.reply(read, 200, Some(catalog));
    settle(cx);
    assert!(!drawn(cx, "credential-editor"));
}

/// A successful write to another credential says nothing about the missed hosts.
/// A new failure supersedes the whole report, including which Delete clears it.
#[gpui::test]
fn only_resolving_the_reported_credential_clears_its_warning(cx: &mut TestAppContext) {
    use crate::test_support::one_command;

    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    show_credentials(
        &mut helm,
        cx,
        json!([entry("ci-token", "github_token", 1, &[])]),
    );
    press(cx, "credential-edit-ci-token");
    fill(cx, "credential-secret", "fixture");
    press(cx, "credential-save");
    let (save, _) = one_command(&mut helm, Method::Put, "/api/credentials/ci-token");
    let report = missed_example_host();
    let ci = &report["credential"];
    helm.reply(save, 200, Some(report.clone()));
    settle(cx);
    refresh_catalog(&mut helm, cx, json!([ci]));
    // The banner and the only host line must agree even after another credential
    // takes over the report. Appending the new failure would leave a stale line.
    let check_report = |cx: &mut VisualTestContext, name: &str, line: &str| {
        assert_eq!(
            label_of(cx, "credentials-undelivered-0").as_deref(),
            Some(line)
        );
        assert!(!drawn(cx, "credentials-undelivered-1"));
        assert!(
            label_of(cx, "credentials-delivery-warning")
                .unwrap()
                .contains(name)
        );
    };
    check_report(cx, "ci-token", MISSED_EXAMPLE_LINE);

    press(cx, "credentials-add-github");
    fill(cx, "credential-name", "other");
    fill(cx, "credential-secret", "fixture");
    press(cx, "credential-save");
    let (add, _) = one_command(&mut helm, Method::Post, "/api/credentials");
    let other = entry("other", "github_token", 1, &[]);
    helm.reply(add, 201, Some(other.clone()));
    settle(cx);
    refresh_catalog(&mut helm, cx, json!([ci, other]));
    check_report(cx, "ci-token", MISSED_EXAMPLE_LINE);

    press(cx, "credential-edit-other");
    fill(cx, "credential-secret", "replacement");
    press(cx, "credential-save");
    let (save, _) = one_command(&mut helm, Method::Put, "/api/credentials/other");
    let other = entry("other", "github_token", 2, &[]);
    helm.reply(
        save,
        200,
        Some(json!({"credential": other, "delivery_failures": []})),
    );
    settle(cx);
    refresh_catalog(&mut helm, cx, json!([ci, other]));
    check_report(cx, "ci-token", MISSED_EXAMPLE_LINE);

    press(cx, "credential-edit-other");
    fill(cx, "credential-secret", "next");
    press(cx, "credential-save");
    let (save, _) = one_command(&mut helm, Method::Put, "/api/credentials/other");
    let other = entry("other", "github_token", 3, &[]);
    helm.reply(
        save,
        200,
        Some(json!({"credential": other, "delivery_failures": [
            {"host": "Second host", "reason": "offline"}
        ]})),
    );
    settle(cx);
    refresh_catalog(&mut helm, cx, json!([ci, other]));
    let second = "Saved other, but couldn't deliver to Second host: offline";
    check_report(cx, "other", second);

    press(cx, "credential-edit-ci-token");
    delete_credential(cx);
    let (delete, _) = one_command(&mut helm, Method::Delete, "/api/credentials/ci-token");
    helm.reply(delete, 200, Some(json!({})));
    settle(cx);
    refresh_catalog(&mut helm, cx, json!([other]));
    check_report(cx, "other", second);

    press(cx, "credential-edit-other");
    delete_credential(cx);
    let (delete, _) = one_command(&mut helm, Method::Delete, "/api/credentials/other");
    helm.reply(delete, 200, Some(json!({})));
    settle(cx);
    refresh_catalog(&mut helm, cx, json!([]));
    assert!(!drawn(cx, "credentials-delivery-warning"));
    assert!(!drawn(cx, "credentials-undelivered-0"));
}

/// Reading the end of a refusal by keyboard must leave the write-only token
/// ready to send again. The user can't recover it from the catalog.
#[test]
fn a_credential_save_refusal_scrolls_before_retry() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
        show_credentials(&mut helm, cx, json!([]));
        press(cx, "credentials-add-github");
        fill(cx, "credential-name", "ci-token");
        fill(cx, "credential-secret", "fictional-token");
        super::tests::read_refusal_and_retry(
            &mut helm,
            cx,
            Method::Post,
            "/api/credentials",
            "credential-error",
            &["credential-cancel", "credential-save"],
        );
    });
}

/// R-87W6Z: "a failed save keeps the draft and shows its reason", and the old editor showed the helm's words in place.
/// A refused save treated as saved would lose a secret the user cannot read back. Specified: a creation the helm refuses
/// (409, the name taken) leaves the editor open with the helm's words as an alert and the typed secret in the field and
/// the draft, nothing read again; Save sends the same body again.
#[gpui::test]
fn a_refused_save_keeps_the_draft_with_the_helms_words(cx: &mut TestAppContext) {
    let refusal = "a credential named ci-token already exists";
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_credentials(&mut helm, cx, json!([]));
    press(cx, "credentials-add-github");
    fill(cx, "credential-name", "ci-token");
    fill(cx, "credential-secret", "fictional-token");
    reach(cx, "credential-save");
    keys(cx, "space");
    let (id, _, _, body) = one_command(&mut helm);
    helm.reply(id, 409, Some(json!(refusal)));
    settle(cx);

    assert!(drawn(cx, "credential-editor"), "the editor stays");
    assert_eq!(label_of(cx, "credential-error").as_deref(), Some(refusal));
    assert_eq!(
        secret(cx),
        ("fictional-token".to_owned(), "fictional-token".to_owned())
    );
    assert_eq!(sent(&mut helm), [], "nothing read again");
    keys(cx, "space");
    let (_, _, _, again) = one_command(&mut helm);
    assert_eq!(again, body, "the same draft is sent again");
}

/// The old editor checked the name's grammar and the secret's shape before sending, and R-FPK9Y bounds a token to 4096
/// visible ASCII characters. Sending a draft the helm must refuse would waste a request and, for a secret, put it on
/// the wire for nothing. Specified: a name with capitals sends nothing and says the grammar's rule; a valid name with a
/// token holding a space sends nothing and explains the whitespace rule. A new entry points to assignment after saving.
#[gpui::test]
fn the_editor_checks_the_name_and_the_secret_before_sending(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_credentials(&mut helm, cx, json!([]));
    press(cx, "credentials-add-endpoint");
    assert_eq!(
        label_of(cx, "credential-usage").as_deref(),
        Some("After saving, choose this credential in a recipe or an SSH host's settings.")
    );
    fill(cx, "credential-name", "Bad_Name");
    fill(cx, "credential-secret", "fictional token");
    reach(cx, "credential-save");
    keys(cx, "space");
    assert_eq!(sent(&mut helm), [], "a malformed name is not sent");
    assert!(
        label_of(cx, "credential-error")
            .unwrap()
            .starts_with("Use up to 32 lowercase letters")
    );

    // Save's reach scrolled Name out of view, so Shift+Tab back to it, which scrolls it in, and retype it.
    for _ in 0..10 {
        if editor_start_focused(cx) {
            break;
        }
        keys(cx, "shift-tab");
    }
    assert!(editor_start_focused(cx), "the premise: Name holds focus");
    crate::test_support::select_all_text(cx);
    cx.simulate_input("work-endpoint");
    assert!(!drawn(cx, "credential-error"), "an edit clears the line");
    reach(cx, "credential-save");
    keys(cx, "space");
    assert_eq!(sent(&mut helm), [], "a malformed token is not sent");
    assert_eq!(
        label_of(cx, "credential-error").as_deref(),
        Some("a token can't contain spaces, tabs or line breaks. Paste only the token.")
    );
}

/// R-CQFT2: "Delete is unavailable while a recipe uses a credential, with the recipe names shown", and a deleted
/// credential must leave the list, which only a fresh read shows. Specified: the editor of a credential a recipe uses
/// names the recipe, says why Delete is unavailable, and its Delete sends nothing; the confirmed Delete of an unused
/// one sends `DELETE /api/credentials/<name>` under its key, and the done answer closes the editor and reads the
/// catalog again; a refused Delete keeps the editor with the helm's words and focus on Delete.
#[gpui::test]
fn delete_is_unavailable_while_a_recipe_uses_the_credential(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    let catalog = json!([
        entry("used", "endpoint_token", 1, &["inference"]),
        entry("free", "endpoint_token", 1, &[])
    ]);
    show_credentials(&mut helm, cx, catalog.clone());
    press(cx, "credential-edit-used");
    // Tab to Cancel scrolls the editor's foot, where the use and the reason show, into view.
    reach(cx, "credential-cancel");
    assert!(painted(cx).contains("Used by recipes: inference."));
    assert_eq!(
        crate::test_support::label(cx, "credential-delete-unavailable").as_deref(),
        Some("Delete is unavailable while a recipe or SSH host uses this credential."),
        "the reason is there for a screen reader too"
    );
    assert_eq!(available(cx, "credential-delete"), Some(false));
    press(cx, "credential-back");
    let reads = sent(&mut helm);
    answer(&mut helm, reads, &catalog);
    settle(cx);

    press(cx, "credential-edit-free");
    delete_credential(cx);
    let (id, method, path, _) = one_command(&mut helm);
    assert_eq!(
        (method, path.as_str()),
        (Method::Delete, "/api/credentials/free")
    );
    assert_eq!(credential_work(cx, "free"), Some(Work::Save));
    helm.reply(id, 409, Some(json!("a recipe uses this credential")));
    settle(cx);
    assert_eq!(
        label_of(cx, "credential-error").as_deref(),
        Some("a recipe uses this credential")
    );

    assert_eq!(
        focused_id(cx).as_deref(),
        Some("credential-delete"),
        "the answered question returned focus to Delete"
    );
    delete_credential(cx);
    let (id, _, _, _) = one_command(&mut helm);
    helm.reply(id, 200, Some(json!({})));
    settle(cx);
    assert!(!drawn(cx, "credential-editor"));
    let (_, method, path, _) = one_command(&mut helm);
    assert_eq!(
        (method, path.as_str()),
        (Method::Get, "/api/credentials"),
        "read again"
    );
}

/// R-RW2E7, R-4PAGG: Farhelm never shows a saved token again, so a slip on Delete, which sits beside Cancel and Save,
/// would cost the only copy it has. Skip session confirmations is about sessions and must not take this question away.
/// Specified: with the switch on, Delete sends nothing and asks in the footer's place, naming the credential, with
/// focus on Cancel; Enter right away keeps the credential and returns focus to Delete, and so does Escape, which leaves
/// Settings open; pressed again and confirmed, one `DELETE /api/credentials/free` goes out.
#[gpui::test]
fn deleting_a_credential_asks_first_even_with_confirmations_skipped(cx: &mut TestAppContext) {
    let preferences = Preferences {
        skip_session_confirmations: Some(true),
        ..Preferences::default()
    };
    let (mut helm, cx, _gear) = open_rail(cx, &preferences);
    show_credentials(
        &mut helm,
        cx,
        json!([entry("free", "endpoint_token", 1, &[])]),
    );
    press(cx, "credential-edit-free");
    for keep in ["enter", "escape"] {
        press(cx, "credential-delete");
        assert_eq!(label_of(cx, "prompt").as_deref(), Some(DELETE_ASKED));
        assert_eq!(
            label_of(cx, "credential-delete-consequence").as_deref(),
            Some("Delete free? Farhelm can't show or restore its token.")
        );
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
        assert!(
            !drawn(cx, "credential-save") && !drawn(cx, "settings-footer-close"),
            "the question owns the footer"
        );
        keys(cx, keep);
        assert!(!drawn(cx, "prompt"), "{keep} answers the question");
        assert!(
            drawn(cx, "credential-editor"),
            "{keep} keeps the editor open"
        );
        assert_eq!(focused_id(cx).as_deref(), Some("credential-delete"));
        assert_eq!(sent(&mut helm), [], "{keep} deletes nothing");
    }
    delete_credential(cx);
    let (_, method, path, _) = one_command(&mut helm);
    assert_eq!(
        (method, path.as_str()),
        (Method::Delete, "/api/credentials/free")
    );
}

/// R-T2QB1, R-2805S: a Delete still answerable after the user chose to save that credential could delete what they just
/// kept, as for a recipe or a custom agent. Specified: with a new secret typed and Delete's question unanswered, Escape
/// in the secret field asks whether to save before closing, over that question; its Save sends the replacement, and the
/// Delete question is gone.
#[gpui::test]
fn a_close_save_takes_an_unanswered_credential_delete_question_away(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_credentials(
        &mut helm,
        cx,
        json!([entry("free", "endpoint_token", 1, &[])]),
    );
    press(cx, "credential-edit-free");
    fill(cx, "credential-secret", "fictional-replacement");
    press(cx, "credential-delete");
    click(cx, "credential-secret");
    assert_eq!(
        label_of(cx, "prompt").as_deref(),
        Some(DELETE_ASKED),
        "the premise: the Delete question is unanswered"
    );
    keys(cx, "escape");
    assert!(
        painted(cx).contains("Save changes before closing?"),
        "the premise: the close asks"
    );
    // Both questions have a `prompt-confirm`; the close question starts on its own.
    keys(cx, "enter");
    let (_, method, path, _) = one_command(&mut helm);
    assert_eq!(
        (method, path.as_str()),
        (Method::Put, "/api/credentials/free"),
        "the close question's Save sent the replacement"
    );
    assert!(!painted(cx).contains(DELETE_ASKED), "the question is gone");
}

/// R-CQFT2: a recipe can start using the credential while its Delete question is open, and the answer must not send a
/// Delete that the editor by then shows as unavailable. Specified: with the question of `free` open, Sessions and then
/// Credentials again, whose read lists `free` as used by a recipe; confirming the question sends nothing, and the
/// editor shows Delete unavailable and says why.
#[gpui::test]
fn a_credential_delete_confirmed_after_a_recipe_began_using_it_sends_nothing(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_credentials(
        &mut helm,
        cx,
        json!([entry("free", "endpoint_token", 1, &[])]),
    );
    press(cx, "credential-edit-free");
    press(cx, "credential-delete");
    click_section(cx, Section::Sessions);
    click_section(cx, Section::Credentials);
    let reads = sent(&mut helm);
    answer(
        &mut helm,
        reads,
        &json!([entry("free", "endpoint_token", 1, &["inference"])]),
    );
    settle(cx);
    assert_eq!(
        label_of(cx, "prompt").as_deref(),
        Some(DELETE_ASKED),
        "the premise: the question is still open"
    );
    click(cx, "prompt-confirm");
    assert_eq!(sent(&mut helm), [], "nothing was deleted");
    assert_eq!(available(cx, "credential-delete"), Some(false));
    reach(cx, "credential-cancel");
    assert!(
        painted(cx)
            .contains("Delete is unavailable while a recipe or SSH host uses this credential.")
    );
}

/// R-8C32M and R-CQFT2: the lists show which recipes and which ordinary SSH hosts use each credential, and Delete is
/// unavailable while either does, naming them; a host's name is the host's own text, which must reach the screen only
/// escaped (R-BHA03, R-07RYQ), or a host could make its name read as something else. Specified: an endpoint token only
/// an SSH host uses is listed as used by that host, its name's right-to-left override spelled `<U+202E>`, and one used
/// by a recipe and a host names both; the editor of the host-only one names the host the same way, says why Delete is
/// unavailable, and its Delete is unavailable.
#[gpui::test]
fn ssh_hosts_that_use_a_credential_are_named_as_host_text_and_hold_its_delete(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    let catalog = json!([
        entry_used_by_hosts("shared", "github_token", &["build"], &["gpu-1"]),
        entry_used_by_hosts("host-only", "endpoint_token", &[], &["box\u{202e}live"]),
    ]);
    show_credentials(&mut helm, cx, catalog);
    assert_eq!(
        label_of(cx, "credential-shared-usage").as_deref(),
        Some("Used by recipes: build. Used by SSH hosts: gpu-1.")
    );
    let usage = label_of(cx, "credential-host-only-usage").unwrap_or_default();
    assert_eq!(usage, "Used by SSH hosts: box<U+202E>live.");
    assert!(
        painted(cx).contains("box<U+202E>live"),
        "the override is drawn spelled out"
    );

    press(cx, "credential-edit-host-only");
    reach(cx, "credential-cancel");
    assert_eq!(
        label_of(cx, "credential-usage").as_deref(),
        Some("Used by SSH hosts: box<U+202E>live.")
    );
    assert!(
        painted(cx)
            .contains("Delete is unavailable while a recipe or SSH host uses this credential.")
    );
    assert_eq!(available(cx, "credential-delete"), Some(false));
    assert_eq!(sent(&mut helm), [], "nothing was deleted");
}

/// Both exits discard immediately, even with just a name typed. A card must give the keyboard
/// back to the current editor's first editable field. Enter there keeps both the text and the
/// draft Save would send. The same exit on a clean editor can still take focus.
#[gpui::test]
fn a_card_skips_credential_exits_only_while_they_drop_writing(cx: &mut TestAppContext) {
    for open in ["credentials-add-endpoint", "credential-edit-free"] {
        for exit in ["credential-back", "credential-cancel"] {
            let mut app = cx.new_app();
            let (mut helm, cx, _) = open_rail(&mut app, &Preferences::default());
            show_credentials(
                &mut helm,
                cx,
                json!([entry("free", "endpoint_token", 1, &[])]),
            );
            press(cx, open);
            let at = crate::test_support::bounds(cx, "credential-save").origin;
            let card = crate::layers_tests::install_card(cx, std::rc::Rc::new(move |_| Some(at)));
            reach(cx, exit);
            card.take_focus(cx);
            keys(cx, "escape");
            assert_eq!(focused_id(cx).as_deref(), Some(exit));

            let new = open == "credentials-add-endpoint";
            if new {
                fill(cx, "credential-name", "draft-name");
            } else {
                fill(cx, "credential-secret", "replacement");
                // The Delete question's Cancel only dismisses that question. It stays safe
                // even though the editor's own Cancel would drop the replacement.
                press(cx, "credential-delete");
                assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
                card.take_focus(cx);
                keys(cx, "escape");
                assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
                keys(cx, "enter");
                assert!(!drawn(cx, "prompt"));
                assert_eq!(secret(cx).1, "replacement");
            }

            for expires in [false, true] {
                // Exercise a name-only edit before making Save available for the second return.
                if new && expires {
                    fill(cx, "credential-secret", "new-token");
                }
                let expected = match (new, expires) {
                    (true, false) => "",
                    (true, true) => "new-token",
                    (false, _) => "replacement",
                };
                assert_eq!(secret(cx).1, expected);
                reach(cx, exit);
                card.take_focus(cx);
                if expires {
                    card.disappear(cx);
                } else {
                    keys(cx, "escape");
                }
                assert!(
                    editor_start_focused(cx),
                    "{open}, {exit}, expires={expires}"
                );
                keys(cx, "enter");
                let current = editor(cx);
                let name = cx.update(|_, cx| current.read(cx).edit_revision(cx).1);
                assert_eq!(name, if new { "draft-name" } else { "free" });
                assert_eq!(secret(cx), (expected.to_owned(), expected.to_owned()));
                assert_eq!(card.answers.get(), 0);
                assert!(sent(&mut helm).is_empty());
            }
            reach(cx, exit);
            keys(cx, "enter");
            assert!(!drawn(cx, "credential-editor"));
            let (_, method, path, _) = one_command(&mut helm);
            assert_eq!((method, path.as_str()), (Method::Get, "/api/credentials"));
        }
    }
}

/// Back and Cancel leave the credential editor without a recipe-style departure question, dropping its draft. A
/// draft that survived would put a secret back in front of the next person to press Add. (Closing Settings with a
/// typed secret is different: R-87W6Z, "Closing Settings includes the credential draft in the unsaved-changes
/// question".) Specified: Back closes the editor with no question and nothing saved (only the catalog is read again,
/// as the old editor's Back reloaded it), focus on its list's Add; Add again shows empty fields; Cancel does the same;
/// Escape with an empty editor closes Settings at once, and opening it again shows the overview.
#[gpui::test]
fn back_and_cancel_discard_the_draft_without_asking(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_credentials(&mut helm, cx, json!([]));
    press(cx, "credentials-add-endpoint");
    fill(cx, "credential-secret", "fictional-token");
    press(cx, "credential-back");
    assert!(!drawn(cx, "credential-editor"));
    assert_eq!(focused_id(cx).as_deref(), Some("credentials-add-endpoint"));
    press(cx, "credentials-add-endpoint");
    assert_eq!(
        secret(cx),
        (String::new(), String::new()),
        "a new editor starts empty"
    );
    fill(cx, "credential-secret", "fictional-token");
    press(cx, "credential-cancel");
    assert!(!drawn(cx, "credential-editor"));
    press(cx, "credentials-add-endpoint");
    keys(cx, "escape");
    let reads = sent(&mut helm);
    let sent: Vec<(Method, String)> = reads
        .iter()
        .map(|command| (command.method, command.path.clone()))
        .collect();
    let catalog_read = (Method::Get, "/api/credentials".to_owned());
    assert_eq!(
        sent,
        [catalog_read.clone(), catalog_read],
        "nothing was saved: Back and Cancel each read the catalog again"
    );
    answer(&mut helm, reads, &json!([]));
    settle(cx);
    show_credentials(&mut helm, cx, json!([]));
    assert!(
        !drawn(cx, "credential-editor"),
        "a new opening shows the overview"
    );
}

/// Check that the credential editor's progress line says `words`, on screen and to assistive technology.
fn assert_progress(cx: &mut VisualTestContext, words: &str) {
    assert_eq!(label_of(cx, "credential-saving").as_deref(), Some(words));
    assert!(painted(cx).contains(words), "{words} is on screen");
}

/// R-32JTB: waiting for the helm's round trip after Save is accepted, so the editor does not let the user
/// leave while its save or Delete is out. Leaving early used to drop the reply, so a replacement's delivery failures
/// never reached the overview, and a late Delete reply needed a guard against closing an editor opened since.
/// Specified: while a replacement's save is out, Back and Cancel are unavailable and a click on Cancel sends nothing and
/// keeps the editor; the done reply with a host it did not reach closes the editor and shows that host on the overview.
/// While a Delete is out, Back and Cancel are unavailable likewise and Cancel keeps the editor; the done reply closes it
/// and reads the catalog again. The line above the buttons names the work that is out, "Saving…" or "Deleting…": a
/// Delete that says it is saving reads as the opposite of what was asked for.
#[gpui::test]
fn back_and_cancel_wait_for_a_save_or_delete(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    let saved = entry("ci-token", "github_token", 1, &[]);
    show_credentials(&mut helm, cx, json!([saved.clone()]));
    press(cx, "credential-edit-ci-token");
    fill(cx, "credential-secret", "fictional-replacement");
    press(cx, "credential-save");
    let (save, method, _, _) = one_command(&mut helm);
    assert_eq!(method, Method::Put, "the premise: the save is out");
    assert_progress(cx, "Saving…");
    assert_eq!(available(cx, "credential-back"), Some(false));
    assert_eq!(available(cx, "credential-cancel"), Some(false));
    click(cx, "credential-cancel");
    assert!(drawn(cx, "credential-editor"), "Cancel waits for the save");
    assert_eq!(sent(&mut helm), [], "and sends nothing");

    let replaced = entry("ci-token", "github_token", 2, &[]);
    helm.reply(
        save,
        200,
        Some(json!({ "credential": replaced, "delivery_failures": [
            { "host": "Example host", "reason": "could not install the agent settings" }] })),
    );
    settle(cx);
    assert!(!drawn(cx, "credential-editor"), "the done save closes it");
    assert_eq!(
        label_of(cx, "credentials-undelivered-0").as_deref(),
        Some(MISSED_EXAMPLE_LINE),
        "and its delivery failures reach the overview"
    );
    let (read, _, _, _) = one_command(&mut helm);
    helm.reply(read, 200, Some(json!([replaced])));
    settle(cx);

    press(cx, "credential-edit-ci-token");
    delete_credential(cx);
    let (delete, method, _, _) = one_command(&mut helm);
    assert_eq!(method, Method::Delete, "the premise: the Delete is out");
    assert_progress(cx, "Deleting…");
    assert_eq!(available(cx, "credential-back"), Some(false));
    assert_eq!(available(cx, "credential-cancel"), Some(false));
    click(cx, "credential-cancel");
    assert!(
        drawn(cx, "credential-editor"),
        "Cancel waits for the Delete"
    );
    assert_eq!(sent(&mut helm), [], "and sends nothing");

    helm.reply(delete, 200, Some(json!({})));
    settle(cx);
    assert!(!drawn(cx, "credential-editor"), "the done Delete closes it");
    let (_, method, path, _) = one_command(&mut helm);
    assert_eq!(
        (method, path.as_str()),
        (Method::Get, "/api/credentials"),
        "read again"
    );
}

/// A refused Tensorlake key save in Credentials brings the overview forward over an open credential editor, so its
/// error shows. When a later Save and Close then sees the editor's own save refused, the page must show the editor
/// again, or the person sees the overview with no error and the editor's refusal stays hidden behind "Resume editing
/// credential". Specified: with a key typed on the overview and a new endpoint token's draft open, Close and Save sends
/// the key first; its refusal shows the overview and Resume editing credential. Close and Save again sends the key,
/// whose save is answered, then the credential, whose refusal shows the editor with the helm's words and no Resume
/// button.
#[gpui::test]
fn a_refused_editor_save_comes_back_in_front_of_the_key_form(cx: &mut TestAppContext) {
    let refusal = "a credential named test-endpoint already exists";
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_credentials(&mut helm, cx, json!([]));
    fill(cx, "tensorlake-key", "fictional-tensorlake-key");
    press(cx, "credentials-add-endpoint");
    fill(cx, "credential-name", "test-endpoint");
    fill(cx, "credential-secret", "fictional-endpoint-token");

    click(cx, "settings-close");
    click(cx, "prompt-confirm");
    super::tensorlake_tests::pass_key_check(&mut helm, cx);
    let (key_save, method, path, _) = one_command(&mut helm);
    assert_eq!(
        (method, path.as_str()),
        (Method::Put, "/api/tensorlake"),
        "the premise: the key is saved first"
    );
    helm.reply(key_save, 400, Some(json!("the key is not valid")));
    settle(cx);
    assert!(
        drawn(cx, "credential-resume"),
        "the premise: the key's refusal brought the overview forward"
    );
    assert!(!drawn(cx, "credential-editor"));

    click(cx, "settings-close");
    click(cx, "prompt-confirm");
    super::tensorlake_tests::pass_key_check(&mut helm, cx);
    let (key_save, _, path, _) = one_command(&mut helm);
    assert_eq!(path, "/api/tensorlake");
    helm.reply(key_save, 200, Some(account(true)));
    settle(cx);
    assert!(
        drawn(cx, "credential-resume") && !drawn(cx, "credential-editor"),
        "the premise: the key form still covers the editor when the credential's refusal arrives"
    );
    let (credential_save, method, path, _) = one_command(&mut helm);
    assert_eq!((method, path.as_str()), (Method::Post, "/api/credentials"));
    helm.reply(credential_save, 409, Some(json!(refusal)));
    settle(cx);
    assert!(
        drawn(cx, "credential-editor"),
        "the editor is in front again"
    );
    assert_eq!(label_of(cx, "credential-error").as_deref(), Some(refusal));
    assert!(!drawn(cx, "credential-resume"));
}

/// R-CQFT2: "Reference changes refresh an open credential editor without discarding its unsaved replacement text":
/// once Recipes shares the dialog, a recipe edit made while an editor stays open must free or block its Delete. The
/// old app copied each fresh read's use into the open editor. Specified: the editor of `used` shows its recipe and
/// an unavailable Delete; after Sessions and Credentials again, whose read lists `used` with no recipe, the editor
/// says no recipe uses it, Delete is available, and the typed secret is kept.
#[gpui::test]
fn an_open_editor_follows_a_fresh_read_and_keeps_its_secret(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_credentials(
        &mut helm,
        cx,
        json!([entry("used", "endpoint_token", 1, &["inference"])]),
    );
    press(cx, "credential-edit-used");
    fill(cx, "credential-secret", "fictional-typed-secret");
    assert_eq!(
        available(cx, "credential-delete"),
        Some(false),
        "the premise: in use"
    );

    super::tests::click_section(cx, Section::Sessions);
    assert_eq!(super::tests::heading(cx).as_deref(), Some("Sessions"));
    super::tests::click_section(cx, Section::Credentials);
    assert_eq!(super::tests::heading(cx).as_deref(), Some("Credentials"));
    let reads = sent(&mut helm);
    assert_eq!(
        reads.len(),
        1,
        "returning to Credentials refreshes its catalog"
    );
    assert_eq!(reads[0].path, "/api/credentials");
    answer(
        &mut helm,
        reads,
        &json!([entry("used", "endpoint_token", 1, &[])]),
    );
    settle(cx);
    assert_eq!(available(cx, "credential-delete"), Some(true));
    // The usage line belongs to the scrollable page. The pinned Cancel button does not reveal it.
    super::tests::wheel(cx, 1000.);
    let text = painted(cx);
    assert!(
        text.contains(
            "Not assigned. Choose this credential in a recipe or an SSH host's settings."
        ),
        "{text}"
    );
    assert_eq!(secret(cx).1, "fictional-typed-secret", "the secret is kept");
}

// ---- The Tensorlake API key ----------------------------------------------------------------------------------------

/// R-YX7JW: Credentials "includes the same Tensorlake API key form as Tensorlake, with Save, Test and Clear", the key
/// is write-only, and R-1TKV9: "A Tensorlake key save or clear in either form updates both forms' saved-key metadata at
/// once". Each control must send only the field it owns, and Test must use the saved key, never the field. Specified:
/// with no key saved the field says "No key saved"; a typed key's Save sends `PUT /api/tensorlake` with only the key
/// under the preference row's key, and the answer shows "API key saved", empties the field's draft and says a key is
/// saved; Test sends `POST /api/tensorlake/test` with no body and shows the count. A Close pressed during Test waits
/// for it, then asks about the typed replacement (R-32JTB: waiting for the helm's round trip is accepted). Clear sends
/// only the clear flag, shows "API key cleared" and "No key saved", and empties a key typed meanwhile, as the old form
/// did; a refused Save keeps the typed key with the helm's words.
#[gpui::test]
fn the_tensorlake_key_saves_tests_and_clears_with_write_only_metadata(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_credentials(&mut helm, cx, json!([]));
    assert!(painted(cx).contains("No key saved"));
    assert_eq!(
        available(cx, "tensorlake-key-test"),
        Some(false),
        "nothing saved to test"
    );
    fill(cx, "tensorlake-key", "fictional-tensorlake-key");
    reach(cx, super::tests::CREDENTIALS_SAVE);
    keys(cx, "space");
    super::tensorlake_tests::pass_key_check(&mut helm, cx);
    let (id, method, path, body) = one_command(&mut helm);
    assert_eq!((method, path.as_str()), (Method::Put, "/api/tensorlake"));
    assert_eq!(body, json!({ "api_key": "fictional-tensorlake-key" }));
    let preferences = cx.update(|_, cx| {
        session::current_operations(cx)
            .and_then(|operations| operations.read(cx).in_flight(&OpKey::preferences()))
    });
    assert_eq!(preferences, Some(Work::Save));
    helm.reply(id, 200, Some(account(true)));
    settle(cx);
    assert_eq!(
        label_of(cx, "tensorlake-key-outcome").as_deref(),
        Some("API key saved")
    );
    let text = painted(cx);
    assert!(
        text.contains("Key saved; paste a new one to replace it"),
        "{text}"
    );
    assert_eq!(key_typed(cx), "", "the field was emptied");

    fill(cx, "tensorlake-key", "fictional-unsaved-key");
    reach(cx, "tensorlake-key-test");
    keys(cx, "space");
    let (id, method, path, body) = one_command(&mut helm);
    assert_eq!(
        (method, path.as_str(), body),
        (Method::Post, "/api/tensorlake/test", Value::Null)
    );
    // The test uses the stored key, and holds the form: Close waits for it before asking about the replacement.
    assert!(drawn(cx, "tensorlake-key-working"));
    assert!(drawn(cx, "settings-unsaved"));
    click(cx, "settings-footer-close");
    assert!(!drawn(cx, "prompt"), "Close waits for the Test");
    assert!(sent(&mut helm).is_empty(), "the test is the only request");
    helm.reply(id, 200, Some(json!({ "sandboxes": 2 })));
    settle(cx);
    assert_eq!(
        label_of(cx, "tensorlake-key-outcome").as_deref(),
        Some("The key works. It can see 2 sandboxes.")
    );
    assert_eq!(
        label_of(cx, "prompt").as_deref(),
        Some("Save changes before closing?"),
        "the answered Test lets the close ask about the typed key"
    );
    click(cx, "prompt-cancel");

    assert_eq!(
        key_typed(cx),
        "fictional-unsaved-key",
        "the premise: a key typed"
    );
    reach(cx, "tensorlake-key-clear");
    keys(cx, "space");
    assert_eq!(sent(&mut helm), [], "Clear waits for confirmation");
    super::tensorlake_tests::confirm_clear(cx);
    let (id, _, _, body) = one_command(&mut helm);
    assert_eq!(body, json!({ "clear_api_key": true }));
    helm.reply(id, 200, Some(account(false)));
    settle(cx);
    assert_eq!(
        label_of(cx, "tensorlake-key-outcome").as_deref(),
        Some("API key cleared")
    );
    assert!(painted(cx).contains("No key saved"));
    assert_eq!(key_typed(cx), "", "Clear emptied the typed key");

    fill(cx, "tensorlake-key", "fictional-bad-key");
    reach(cx, super::tests::CREDENTIALS_SAVE);
    keys(cx, "space");
    super::tensorlake_tests::pass_key_check(&mut helm, cx);
    let (id, _, _, _) = one_command(&mut helm);
    helm.reply(id, 400, Some(json!("the key is not valid")));
    settle(cx);
    assert_eq!(
        label_of(cx, "tensorlake-key-outcome").as_deref(),
        Some("the key is not valid")
    );
    keys(cx, "space");
    super::tensorlake_tests::pass_key_check(&mut helm, cx);
    let (_, _, _, body) = one_command(&mut helm);
    assert_eq!(
        body,
        json!({ "api_key": "fictional-bad-key" }),
        "the typed key was kept"
    );
}

/// The form's controls must wait for the account read: before it answers, the form does not know whether a key is
/// saved, so Test and Clear would act on a guess, and a Save would overwrite a key the form never showed (the old "a
/// failed load seeds nothing editable"). Specified: before the section's reads answer, the field shows neither "No key
/// saved" nor "Key saved", typing into it leaves the draft empty, and Test, Clear and Save stay unavailable with a key
/// typed; once the account answers that no key is saved, the field says "No key saved" and a typed key makes Save
/// available.
#[gpui::test]
fn the_tensorlake_key_waits_for_the_account_read(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    click(cx, section_button(Section::Credentials));
    let reads = sent(&mut helm);
    assert!(
        reads.iter().any(|read| read.path == "/api/tensorlake"),
        "the premise: the account read is out"
    );
    let text = painted(cx);
    assert!(
        !text.contains("No key saved")
            && !text.contains("Key saved; paste a new one to replace it"),
        "{text}"
    );
    fill(cx, "tensorlake-key", "fictional-early-key");
    assert_eq!(
        key_typed(cx),
        "",
        "the field is read-only until the account answers"
    );
    for control in ["tensorlake-key-test", "tensorlake-key-clear"] {
        assert_eq!(
            available(cx, control),
            Some(false),
            "{control} waits for the account"
        );
    }
    assert!(!drawn(cx, super::tests::CREDENTIALS_SAVE));

    answer(&mut helm, reads, &json!([]));
    settle(cx);
    assert!(painted(cx).contains("No key saved"));
    fill(cx, "tensorlake-key", "fictional-tensorlake-key");
    assert_eq!(key_typed(cx), "fictional-tensorlake-key");
    assert_eq!(available(cx, super::tests::CREDENTIALS_SAVE), Some(true));
}

/// Discard can leave Settings open. Drop the form and Add custom agent drafts, and take the credential editor and
/// its pending Delete with them only if the replacement was one of the listed edits.
#[gpui::test]
fn discard_drops_only_listed_drafts_before_showing_a_checkout_refusal(cx: &mut TestAppContext) {
    for replace in [false, true] {
        let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
        show_credentials(
            &mut helm,
            cx,
            json!([entry("free", "endpoint_token", 1, &[])]),
        );
        press(cx, "credential-edit-free");
        if replace {
            fill(cx, "credential-secret", "fictional-replacement");
        }
        press(cx, "credential-delete");
        assert_eq!(label_of(cx, "prompt").as_deref(), Some(DELETE_ASKED));
        let before = editor(cx).downgrade();
        super::tests::type_a_checkout_draft(&mut helm, cx);
        let reload = super::tests::refuse_folder_away_from_checkouts(&mut helm, cx);
        assert_eq!(
            super::tests::text(cx, super::tests::Field::PostClone),
            "make setup"
        );
        click_section(cx, Section::AddCustomAgent);
        fill(cx, "custom-agent-name", "Fixture Agent");
        super::tests::ask_to_close_over_a_draft(cx);
        let listed = label_of(cx, "settings-close-unsaved").expect("the listed edits");
        assert!(
            listed.contains("Checkout settings") && listed.contains("Add custom agent"),
            "{listed}"
        );
        assert_eq!(listed.contains("Credential"), replace, "{listed}");
        super::tests::discard_after_matching_reload(&mut helm, cx, reload);
        assert_eq!(sent(&mut helm), [], "nothing saved or deleted");
        assert_eq!(super::tests::text(cx, super::tests::Field::PostClone), "");
        click_section(cx, Section::AddCustomAgent);
        assert!(super::tests::add_draft(cx).display_name.is_empty());
        click_section(cx, Section::Credentials);
        assert_eq!(drawn(cx, "credential-editor"), !replace);
        assert_eq!(
            label_of(cx, "prompt").as_deref(),
            (!replace).then_some(DELETE_ASKED)
        );
        if !replace {
            assert_eq!(
                editor(cx),
                before.upgrade().expect("the same unedited editor")
            );
        }
        click(cx, "settings-close");
        assert!(!any_open(cx), "nothing left to ask about");
    }
}

/// A failed credential delivery needs the overview even when a checkout Save also failed.
/// The warning takes precedence and Checkouts stays marked for the next Close.
#[gpui::test]
fn missed_hosts_take_precedence_over_an_unseen_checkout_refusal(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    let catalog = json!([entry("ci-token", "github_token", 1, &[])]);
    show_credentials(&mut helm, cx, catalog);
    press(cx, "credential-edit-ci-token");
    fill(cx, "credential-secret", "fictional-replacement");
    super::tests::load_empty_checkouts(&mut helm, cx);
    let reload = super::tests::refuse_folder_away_from_checkouts(&mut helm, cx);
    super::tests::ask_to_close_over_a_draft(cx);
    super::tests::match_folder_under_question(&mut helm, cx, reload);
    click(cx, "prompt-confirm");
    let (save, method, path, _) = one_command(&mut helm);
    assert_eq!(
        (method, path.as_str()),
        (Method::Put, "/api/credentials/ci-token")
    );
    helm.reply(save, 200, Some(missed_example_host()));
    settle(cx);
    assert_eq!(super::tests::heading(cx).as_deref(), Some("Credentials"));
    assert!(super::tests::shows_whole(
        cx,
        "credentials-undelivered-0",
        super::tests::DIALOG_BODY
    ));
    assert_eq!(
        super::tests::checkouts_row(cx).as_deref(),
        Some(super::tests::CHECKOUTS_FAILED)
    );
    click(cx, "settings-close");
    super::tests::assert_refusal_seen(cx, super::tests::Field::Folder);
}
