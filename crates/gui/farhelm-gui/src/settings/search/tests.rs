//! Drive search through the actual Settings input and layer. The fake helm can leave a read pending on purpose to
//! distinguish a focus move caused by a result pick from one that steals focus when the read eventually answers.

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::FakeHelm;
use farhelm_input_mapping::Platform;
use farhelm_proto::LaunchHarness;
use farhelm_proto::ui_channel::{
    Collection, CollectionChanges, CollectionState, KeyedEntry, Preferences,
};
use gpui::{TestAppContext, VisualTestContext, px, size};
use serde_json::json;

use super::{Entry, Target, catalog, fold, highlights};
use crate::actions::THIS_PLATFORM;
use crate::layers;
use crate::settings::tests::{
    click_section, drawn, one_save, open_rail, open_rail_with, open_settings, push, section_button,
    sent, show_checkouts, switch_on, wheel,
};
use crate::settings::{Choice, Section, SettingsDialog, decide_tunnels_for_opened};
use crate::test_support::{
    any_open, click, focused_id, frame, keys, label, meta, press, select_all_text, settle,
};

/// Focus search through the Settings-only binding. A simulated edit could otherwise reach a different control.
fn focus_search(cx: &mut VisualTestContext) {
    keys(
        cx,
        match THIS_PLATFORM {
            Platform::Mac => "cmd-f",
            Platform::Linux => "ctrl-f",
        },
    );
    assert!(search_focused(cx), "the binding focused the Settings field");
}

fn search_focused(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| {
        let dialog = layers::last_opened::<SettingsDialog>(cx).expect("Settings is open");
        dialog
            .read(cx)
            .search
            .input
            .focus_handle(cx)
            .is_focused(window)
    })
}

fn type_query(cx: &mut VisualTestContext, query: &str) {
    assert!(search_focused(cx), "the edit reaches the search field");
    select_all_text(cx);
    cx.simulate_input(query);
    settle(cx);
    assert!(drawn(cx, "settings-search-heading"));
}

fn heading(cx: &mut VisualTestContext) -> Option<String> {
    label(cx, "settings-heading")
}

fn result_ids(cx: &mut VisualTestContext) -> Vec<String> {
    frame(cx)
        .into_iter()
        .filter_map(|node| node.element_id)
        .filter(|id| id.starts_with("settings-result-"))
        .map(|id| id.to_string())
        .collect()
}

/// Speechify asks for the focused control before sending a paste. Even if accessibility starts after the
/// dialog opens, it should find the search field. One paste edits the query once and opens no result.
#[gpui::test]
fn dictation_finds_settings_search_before_paste(cx: &mut TestAppContext) {
    let (_helm, cx, _) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    focus_search(cx);
    cx.simulate_accessibility_activation();
    settle(cx);
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap();
    let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
    let focused = &tree["nodes"][tree["gpui_focus"].as_str().expect("accessible focus")]["aria"];
    assert_eq!(focused["role"], "TextInput");
    cx.write_to_clipboard(gpui::ClipboardItem::new_string("folder trust".into()));
    keys(
        cx,
        match THIS_PLATFORM {
            Platform::Mac => "cmd-v",
            Platform::Linux => "ctrl-v",
        },
    );
    assert!(search_focused(cx));
    cx.update(|_, cx| {
        let dialog = layers::last_opened::<SettingsDialog>(cx).unwrap();
        assert_eq!(
            dialog.read(cx).search.input.text(cx).to_string(),
            "folder trust"
        );
    });
}

/// Announcements need a reachable opt-out on builds without the App updater.
/// A search hit lands on the Notifications switch, and saving changes only the shared check preference.
#[gpui::test]
fn announcement_search_reaches_the_shared_opt_out(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    focus_search(cx);
    type_query(cx, "check for announcements");
    let result = "settings-result-notifications-settings-check-announcements";
    assert_eq!(result_ids(cx), [result]);
    click(cx, result);
    assert_eq!(heading(cx).as_deref(), Some("Notifications"));
    let reads = sent(&mut helm);
    assert_eq!(reads.len(), 1);
    assert_eq!(
        (reads[0].method, reads[0].path.as_str()),
        (Method::Get, "/api/ntfy-alerts")
    );
    helm.reply(
        reads[0].id,
        200,
        Some(json!({
            "enabled": false, "server": "https://ntfy.sh", "topic": "",
            "priority": "default", "token_set": false
        })),
    );
    settle(cx);
    let switch = Choice::CheckAnnouncements.id();
    assert_eq!(focused_id(cx).as_deref(), Some(switch));
    assert_eq!(switch_on(cx, switch), Some(true));
    click(cx, switch);
    let (id, patch) = one_save(&mut helm);
    assert_eq!(patch, json!({"check_announcements": false}));
    push(
        &mut helm,
        &Preferences {
            check_announcements: Some(false),
            ..Default::default()
        },
        cx,
    );
    helm.reply(id, 204, None);
    settle(cx);
    assert_eq!(switch_on(cx, switch), Some(false));
}

fn selected(cx: &mut VisualTestContext) -> Option<String> {
    frame(cx)
        .into_iter()
        .filter(|node| node.selected == Some(true))
        .filter_map(|node| node.element_id)
        .find(|id| id.starts_with("settings-result-"))
        .map(|id| id.to_string())
}

/// A mixed-case query can find separate words in a section name and a setting's label or help. Exact setting order
/// still matters when a section name matches the whole section.
#[test]
fn words_match_across_fields_and_sections_keep_their_order() {
    let catalog = catalog(Platform::Linux);
    let all_hosts: Vec<_> = catalog
        .iter()
        .filter(|entry| entry.matches(&[fold("HoStS")]))
        .filter(|entry| entry.section == Section::Hosts)
        .map(|entry| entry.target)
        .collect();
    assert_eq!(
        all_hosts,
        [
            Target::Choice(Choice::AutoUpdateRemoteHosts),
            Target::Choice(Choice::SkipHostSetupConfirmation),
            Target::Choice(Choice::SkipHostRemoveConfirmation),
            Target::IdleAutoSuspend,
        ]
    );
    let words = |query: &str| query.split_whitespace().map(fold).collect::<Vec<_>>();
    let update = catalog
        .iter()
        .find(|entry| entry.target == Target::Choice(Choice::AutoUpdateRemoteHosts))
        .unwrap();
    assert!(update.matches(&words("HOSTS UPgraDE")));
    assert!(!update.matches(&words("HOSTS UPgraDE imaginary")));
    assert!(
        catalog
            .iter()
            .any(|entry| entry.section == Section::App && entry.matches(&words("upgrade")))
    );
}

/// Search should reach the picker below the Hosts switches even when the user knows only what it does.
/// Opening the result must neither open its menu nor save a new timeout.
#[gpui::test]
fn idle_auto_suspend_search_reveals_the_picker(cx: &mut TestAppContext) {
    use crate::settings::choices::IDLE_ID;
    use crate::settings::tests::{DIALOG_BODY, shows_whole};
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    cx.simulate_resize(size(px(720.), px(560.)));
    settle(cx);
    open_settings(cx);
    focus_search(cx);
    type_query(cx, "tensorlake billing timeout idle shell");
    assert_eq!(
        result_ids(cx),
        ["settings-result-hosts-settings-idle-auto-suspend"]
    );
    keys(cx, "enter");
    assert_eq!(heading(cx).as_deref(), Some("Hosts"));
    assert_eq!(focused_id(cx).as_deref(), Some(IDLE_ID));
    assert!(shows_whole(cx, IDLE_ID, DIALOG_BODY));
    assert!(sent(&mut helm).is_empty());
}

/// Use the exact row even when several sections share the same words. Keyboard selection also
/// works in a short window where clicking a matching row below the fold would miss.
fn pick_result(cx: &mut VisualTestContext, query: &str, row: &str) {
    click(cx, "settings-search-field");
    type_query(cx, query);
    let ids = result_ids(cx);
    let index = ids
        .iter()
        .position(|id| id == row)
        .unwrap_or_else(|| panic!("{row} missing from {ids:?}"));
    for _ in 0..index {
        keys(cx, "down");
    }
    assert_eq!(selected(cx).as_deref(), Some(row));
    keys(cx, "enter");
}

/// A first visit has no saved ntfy values yet. Search must reveal the group even before the read,
/// and use fresh bounds when a later visit starts on another page.
#[gpui::test]
fn search_reveals_notification_groups_without_leaving_search(cx: &mut TestAppContext) {
    use crate::settings::tests::{DIALOG_BODY, shows_whole};
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    cx.simulate_resize(size(px(1000.), px(560.)));
    settle(cx);
    open_settings(cx);
    for (query, id) in [
        ("delay", "ntfy-grace"),
        ("priority", "ntfy-priority"),
        ("quiet hours priority", "ntfy-quiet-priority"),
    ] {
        pick_result(cx, query, &format!("settings-result-notifications-{id}"));
        assert!(search_focused(cx));
        assert!(shows_whole(cx, id, DIALOG_BODY), "{id}");
        if id == "ntfy-grace" {
            let reads = sent(&mut helm);
            assert_eq!(reads.len(), 1);
            assert_eq!(reads[0].path, "/api/ntfy-alerts");
            helm.reply(
                reads[0].id,
                200,
                Some(json!(farhelm_proto::ntfy::Settings::default())),
            );
            settle(cx);
        }
        click_section(cx, Section::Sessions);
    }
}

/// Empty lists have no row to focus. Search should reveal their headings and keep the keyboard in Search.
#[gpui::test]
fn search_reveals_empty_lists(cx: &mut TestAppContext) {
    use crate::settings::tests::{DIALOG_BODY, shows_whole};
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    cx.simulate_resize(size(px(720.), px(560.)));
    settle(cx);
    show_checkouts(&mut helm, cx, json!(null), json!(null), false);
    pick_result(
        cx,
        "cached repositories",
        "settings-result-checkouts-checkout-cache",
    );
    assert!(search_focused(cx));
    let heading = frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some("checkout-cache"))
        .expect("cache heading");
    assert_eq!(heading.bounds, heading.visible_bounds);
    click_section(cx, Section::Containers);
    for read in sent(&mut helm) {
        assert_eq!(read.path, "/api/container-orphans");
        helm.reply(read.id, 200, Some(json!({"containers":[],"not_asked":[]})));
    }
    settle(cx);
    pick_result(
        cx,
        "containers not on this helm",
        "settings-result-containers-containers-leftovers-heading",
    );
    assert!(search_focused(cx));
    assert!(shows_whole(cx, "containers-leftovers-none", DIALOG_BODY));
}

/// A catalog read can complete after Enter. Reveal both Add buttons when available, but never let
/// a second Add displace a draft. The separate Tensorlake field remains available on the overview.
#[gpui::test]
fn search_reveals_credentials_without_losing_the_editor(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    let github = "settings-result-credentials-credentials-add-github";
    pick_result(cx, "github tokens", github);
    assert!(search_focused(cx));
    for read in sent(&mut helm) {
        let body = match read.path.as_str() {
            "/api/credentials" => json!([]),
            "/api/tensorlake" => crate::settings::tensorlake_tests::account(false, false),
            other => panic!("{other}"),
        };
        helm.reply(read.id, 200, Some(body));
    }
    settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("credentials-add-github"));
    pick_result(
        cx,
        "endpoint tokens",
        "settings-result-credentials-credentials-add-endpoint",
    );
    assert_eq!(focused_id(cx).as_deref(), Some("credentials-add-endpoint"));
    keys(cx, "space");
    crate::settings::tests::fill(cx, "credential-name", "draft-name");
    pick_result(cx, "github tokens", github);
    assert!(search_focused(cx) && drawn(cx, "credential-resume"));
    click(cx, "credential-resume");
    assert!(drawn(cx, "credential-editor"));
    let editor = crate::settings::credential_tests::editor(cx);
    assert_eq!(
        cx.update(|_, cx| editor.read(cx).edit_revision(cx).1),
        "draft-name"
    );
    pick_result(
        cx,
        "tensorlake api key",
        "settings-result-credentials-tensorlake-key",
    );
    assert!(crate::test_support::focus_in(cx, "tensorlake-key"));
    assert!(drawn(cx, "credential-resume"));
}

/// A search for the SSH key can land on Create before a key exists. An account with a saved API
/// key also offers Refresh even when no leftover rows have arrived.
#[gpui::test]
fn tensorlake_search_waits_for_the_account(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    pick_result(
        cx,
        "ssh key",
        "settings-result-tensorlake-tensorlake-ssh-key",
    );
    assert!(search_focused(cx));
    let reads = sent(&mut helm);
    assert_eq!(reads.len(), 1);
    assert_eq!(reads[0].path, "/api/tensorlake");
    helm.reply(
        reads[0].id,
        200,
        Some(crate::settings::tensorlake_tests::account(true, false)),
    );
    settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("tensorlake-ssh-key-create"));
    pick_result(
        cx,
        "sandboxes not on this helm",
        "settings-result-tensorlake-tensorlake-sandboxes",
    );
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("tensorlake-sandboxes-refresh")
    );
}

/// Copy replaces Create for an existing SSH key. Without a saved API key the sandboxes
/// section has no Refresh to move to, so the next query must still reach Search.
#[gpui::test]
fn tensorlake_search_uses_copy_but_skips_unavailable_refresh(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    pick_result(
        cx,
        "ssh key",
        "settings-result-tensorlake-tensorlake-ssh-key",
    );
    let reads = sent(&mut helm);
    assert_eq!(reads.len(), 1);
    assert_eq!(reads[0].path, "/api/tensorlake");
    let mut account = crate::settings::tensorlake_tests::account(false, false);
    account["ssh_key"] = crate::settings::tensorlake_tests::ready_ssh_key();
    helm.reply(reads[0].id, 200, Some(account));
    settle(cx);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("tensorlake-ssh-key-command-copy")
    );
    pick_result(
        cx,
        "sandboxes not on this helm",
        "settings-result-tensorlake-tensorlake-sandboxes",
    );
    assert!(search_focused(cx));
}

/// An agent's command can be far below the name in a short window. Enter should make it editable directly.
#[gpui::test]
fn command_search_focuses_the_command(cx: &mut TestAppContext) {
    let (_, cx) = open_with_alpha(cx);
    pick_result(cx, "command", ALPHA_ROW);
    assert!(crate::test_support::focus_in(cx, "custom-agent-command"));
}

/// The waiting note's prompt names are searchable alongside the usual push alert terms. A synonym hit
/// should still show the switch's ordinary help, never a list of search terms.
#[test]
fn waiting_search_finds_the_supported_prompts() {
    let entries = catalog(Platform::Linux);
    let waiting = entries
        .iter()
        .find(|entry| entry.id == "ntfy-waiting")
        .unwrap();
    for query in [
        "questions",
        "approvals",
        "folder-trust",
        "prompts",
        "push",
        "phone",
    ] {
        let words = [fold(query)];
        assert!(waiting.matches(&words), "{query:?}");
        assert_eq!(
            waiting.excerpt(&words).0,
            super::ntfy::Switch::Waiting.words().2
        );
    }
}

/// The bell names agents in its visible help, but indexing that list would put Notifications ahead of
/// Agents. Prompt synonyms belong to the ntfy switch alone.
#[test]
fn the_waiting_sound_indexes_only_its_static_help() {
    let entries = catalog(Platform::Linux);
    let sound = entries
        .iter()
        .find(|entry| entry.id == "settings-sound-waiting")
        .unwrap();
    assert!(sound.matches(&[fold("bell")]));
    for query in [
        "codex",
        "claude",
        "muse",
        "antigravity",
        "folder-trust",
        "prompts",
        "approvals",
        "questions",
    ] {
        assert!(!sound.matches(&[fold(query)]), "{query:?}");
    }
}

/// A substring of "prompts" would add the waiting switch to OMP searches. Restrict only the prompt
/// terms to word starts, including the start of either half of "folder-trust". Substrings of "push"
/// and "phone" must still work on the same switch.
#[test]
fn waiting_prompt_prefixes_keep_omp_out_of_the_waiting_results() {
    let entries = catalog(Platform::Linux);
    let waiting = entries
        .iter()
        .find(|entry| entry.id == "ntfy-waiting")
        .unwrap();
    for query in [
        "prompt",
        "approv",
        "question",
        "folder-tr",
        "trus",
        "ush",
        "hone",
    ] {
        assert!(waiting.matches(&[fold(query)]), "{query:?}");
    }
    for query in ["OMP", "proval", "older-tr", "rust"] {
        assert!(!waiting.matches(&[fold(query)]), "{query:?}");
    }
}

/// A generic trust query finds both the waiting alert and the agents' trust settings. Enter opens
/// the alert first because results follow section order even when only a synonym matched.
#[test]
fn folder_trust_finds_the_waiting_alert_before_agent_settings() {
    let entries = catalog(Platform::Linux);
    for query in ["trust", "folder trust"] {
        let words: Vec<_> = query.split_whitespace().map(fold).collect();
        let mut hits = entries.iter().filter(|entry| entry.matches(&words));
        assert_eq!(
            hits.next().map(|entry| entry.id),
            Some("ntfy-waiting"),
            "{query:?}"
        );
        assert!(
            hits.any(|entry| matches!(entry.target, Target::Trust(_))),
            "{query:?}"
        );
    }
}

/// Notifications precedes Agents in the catalog. Including either card's generated list of names in
/// the index would take a user looking for an agent's settings to Notifications first.
#[test]
fn agent_names_find_the_agents_own_settings_first() {
    let entries = catalog(Platform::Linux);
    let waiting = entries
        .iter()
        .find(|entry| entry.id == "ntfy-waiting")
        .unwrap();
    for (query, harness) in [
        ("codex", LaunchHarness::Codex),
        ("claude", LaunchHarness::Claude),
        ("muse", LaunchHarness::Muse),
        ("antigravity", LaunchHarness::Antigravity),
        ("claude folder trust", LaunchHarness::Claude),
    ] {
        let words: Vec<_> = query.split_whitespace().map(fold).collect();
        assert!(!waiting.matches(&words), "{query:?}");
        let first = entries.iter().find(|entry| entry.matches(&words));
        assert_eq!(
            first.map(|entry| &entry.section),
            Some(&Section::Agent(harness)),
            "{query:?}"
        );
    }
}

/// Mixed-length UTF-8 case conversions and overlapping hits must still produce sorted source ranges that GPUI can
/// paint. A match on the leading expansion of dotted I colors the original character as one unit.
#[test]
fn highlights_use_original_character_boundaries() {
    assert_eq!(
        highlights("İ Āanana", &[fold("i"), fold("āa"), fold("ana")]),
        vec![0..2, 3..10]
    );
}

/// Words from standalone help and option labels must be searchable even when the section never loaded. The agent
/// result carries its focus target independently from its label and page, so a correct label alone cannot prove it.
#[test]
fn authored_help_and_radio_options_lead_to_their_settings() {
    let entries = catalog(Platform::Linux);
    for (query, section, id) in [
        ("alias", Section::Checkouts, "checkout-post-clone"),
        (
            "file format",
            Section::Agent(LaunchHarness::Claude),
            super::agent_trust::CAUTION_ID,
        ),
        (
            "agent trust",
            Section::Agent(LaunchHarness::Claude),
            super::agent_trust::CAUTION_ID,
        ),
        (
            "agent trust",
            Section::Agent(LaunchHarness::Codex),
            Choice::ShowCodexTrustHint.id(),
        ),
        (
            "currently viewing",
            Section::Notifications,
            super::SOUNDS_ID,
        ),
        (
            "conversation tracking",
            Section::Agent(LaunchHarness::GrokBuild),
            "settings-grok-hook-setup",
        ),
        (
            "grok conversation hooks",
            Section::Agent(LaunchHarness::GrokBuild),
            "settings-grok-hook-setup",
        ),
        (
            "antigravity conversation hooks",
            Section::Agent(LaunchHarness::Antigravity),
            "settings-antigravity-hook-setup",
        ),
        // An experimental integration's page note (R-X7A0R), found by the word that marks it.
        (
            "experimental",
            Section::Agent(LaunchHarness::AntigravityAcp),
            super::EXPERIMENTAL_AGENT_ID,
        ),
        ("dashboard", Section::Credentials, super::tensorlake_key::ID),
        ("dashboard", Section::Tensorlake, super::tensorlake_key::ID),
        ("urgent", Section::Notifications, "ntfy-priority"),
        // The grace period: by its name, by its segments' words, and by the plainer "delay".
        (
            "grace period",
            Section::Notifications,
            super::ntfy::GRACE_ID,
        ),
        ("2 min", Section::Notifications, super::ntfy::GRACE_ID),
        (
            "delay alerts",
            Section::Notifications,
            super::ntfy::GRACE_ID,
        ),
        // Quiet hours: by name, by the words someone uses who has not met the name, and by an hour's label.
        ("quiet hours", Section::Notifications, "ntfy-quiet-hours"),
        ("do not disturb", Section::Notifications, "ntfy-quiet-hours"),
        ("night", Section::Notifications, super::ntfy::QUIET_START_ID),
        ("23:00", Section::Notifications, super::ntfy::QUIET_END_ID),
        (
            "silent",
            Section::Notifications,
            super::ntfy::QUIET_PRIORITY_ID,
        ),
    ] {
        let words: Vec<_> = query.split_whitespace().map(fold).collect();
        assert!(
            entries.iter().any(|entry| {
                entry.section == section && entry.id == id && entry.matches(&words)
            }),
            "{query:?} must find {section:?} {id}"
        );
    }
    assert!(
        entries
            .iter()
            .filter(|entry| entry.id == super::EXPERIMENTAL_AGENT_ID)
            .all(|entry| matches!(entry.section, Section::Agent(harness) if harness.is_experimental())),
        "only an experimental integration's page has the experimental note"
    );
    assert!(entries.iter().any(|entry| {
        entry.section == Section::Agent(LaunchHarness::Antigravity)
            && entry.id == super::TrustAgent::Antigravity.id()
            && entry.target == Target::Trust(super::TrustAgent::Antigravity)
            && entry.matches(&[fold("agent"), fold("trust")])
    }));
}

/// Search offers only what this build shows: with no updater, App's settings are not results (R-AP3N5 lists App only
/// in a desktop app whose updater is active). Enter goes directly to the switch without toggling it, and nothing
/// is read to search.
#[gpui::test]
fn search_skips_hidden_sections_and_enters_the_selected_switch(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(Choice::SkipSessionConfirmations.id())
    );
    assert!(!drawn(cx, section_button(Section::App)));
    focus_search(cx);
    type_query(cx, "UPGRADE");
    let ids = result_ids(cx);
    assert_eq!(
        ids,
        [format!(
            "settings-result-hosts-{}",
            Choice::AutoUpdateRemoteHosts.id()
        )],
        "App's update settings are not offered without an updater",
    );
    assert!(sent(&mut helm).is_empty(), "search sends no reads");
    assert_eq!(selected(cx).as_ref(), Some(&ids[0]));
    keys(cx, "enter");
    assert_eq!(heading(cx).as_deref(), Some("Hosts"));
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(Choice::AutoUpdateRemoteHosts.id())
    );
    assert!(
        sent(&mut helm).is_empty(),
        "opening a switch does not toggle it"
    );
}

/// A click that replaces the old section can leave focus on the layer itself. The shortcut has to be on that
/// layer's key path as well as on the paths of its controls.
#[gpui::test]
fn the_search_shortcut_reaches_the_field_from_dialog_fallback_focus(cx: &mut TestAppContext) {
    use crate::focus::{self, Mark};

    let (_, cx, _) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    let fallback = cx.update(|window, cx| {
        let container = layers::top_container(window, cx).expect("Settings is open");
        focus::focus_in_layer(&container, &Mark::take(cx), window, cx);
        container
    });
    settle(cx);
    assert!(cx.update(|window, _| fallback.is_focused(window)));
    focus_search(cx);
}

/// The keyboard selection must remain visible through several groups of results while the search field stays put.
/// This catches a result list that simply extends the body or counts group headings as selectable rows.
#[gpui::test]
fn moving_through_many_results_scrolls_the_selection_into_view(cx: &mut TestAppContext) {
    let (_, cx, _) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    focus_search(cx);
    type_query(cx, "a");
    let ids = result_ids(cx);
    let last = ids.last().expect("the query has matches");
    let row = |cx: &mut VisualTestContext| {
        frame(cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(last.as_str()))
            .expect("the last row is laid out")
    };
    let before = row(cx);
    assert_ne!(
        before.bounds, before.visible_bounds,
        "the last row starts below the fold"
    );
    for _ in 1..ids.len() {
        keys(cx, "down");
    }
    let after = row(cx);
    assert_eq!(after.selected, Some(true));
    assert_eq!(
        after.bounds, after.visible_bounds,
        "keyboard selection revealed the last row"
    );
    assert!(search_focused(cx));
}

/// Escape clears the focused search without changing the prior section. Header and footer Close bypass that field
/// handler, so either dismisses a search with text in one press.
#[gpui::test]
fn escape_restores_the_prior_section_and_close_controls_close(cx: &mut TestAppContext) {
    let (_helm, cx, _) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    click(cx, section_button(Section::Appearance));
    assert_eq!(heading(cx).as_deref(), Some("Appearance"));
    click(cx, "settings-search-field");
    type_query(cx, "wallpaper");
    assert!(result_ids(cx).is_empty());
    keys(cx, "escape");
    assert_eq!(heading(cx).as_deref(), Some("Appearance"));
    assert!(search_focused(cx));
    press(cx, "escape", true);
    assert!(any_open(cx), "one physical Escape only clears the search");
    keys(cx, "escape");
    assert!(!any_open(cx));
    for close in ["settings-close", "settings-footer-close"] {
        open_settings(cx);
        focus_search(cx);
        type_query(cx, "dark mode");
        assert_eq!(result_ids(cx).len(), 1);
        click(cx, close);
        assert!(
            !any_open(cx),
            "{close} dismisses the dialog even during search"
        );
    }
}

/// Clearing a query returns to the same place in the page. Opening a top-of-page result for that same section
/// instead reveals the section content from the top, even though the search field is outside its scroll area.
#[gpui::test]
fn a_top_result_reveals_the_start_of_the_current_scrolled_page(cx: &mut TestAppContext) {
    let (_, cx, _) = open_rail(cx, &Preferences::default());
    cx.simulate_resize(size(px(1000.), px(560.)));
    settle(cx);
    open_settings(cx);
    click(cx, section_button(Section::Notifications));
    let top = |cx: &mut VisualTestContext| {
        frame(cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(super::SOUNDS_ID))
            .expect("the Sounds group is laid out")
            .bounds
            .top()
    };
    let start = top(cx);
    wheel(cx, -5000.);
    let scrolled = top(cx);
    assert!(
        scrolled < start,
        "the Sounds group scrolled off its starting position"
    );

    focus_search(cx);
    type_query(cx, "sounds");
    keys(cx, "escape");
    assert_eq!(top(cx), scrolled);

    type_query(cx, "sounds");
    let sounds = "settings-result-notifications-settings-sounds";
    assert!(result_ids(cx).iter().any(|id| id == sounds));
    click(cx, sounds);
    assert_eq!(top(cx), start);
}

/// Filtering the navigation changes only which section buttons are listed, and a section this build hides is never
/// one of them. Clearing the query restores the old list.
#[gpui::test]
fn settings_search_narrows_sections_and_reports_their_match_counts(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    let sections = |cx: &mut VisualTestContext| {
        frame(cx)
            .into_iter()
            .filter(|node| {
                node.element_id
                    .as_ref()
                    .is_some_and(|id| id.starts_with("settings-section-"))
            })
            .filter_map(|node| node.label.map(|label| label.to_string()))
            .collect::<Vec<_>>()
    };
    let initial = sections(cx);
    assert!(initial.iter().any(|name| name == "Hosts"));
    assert!(
        !initial.iter().any(|name| name == "App"),
        "there is no updater"
    );
    focus_search(cx);
    type_query(cx, "upgrade");
    assert_eq!(sections(cx), ["Hosts (1 match)"], "no updater, so no App");
    assert_eq!(result_ids(cx).len(), 1);
    assert!(
        sent(&mut helm).is_empty(),
        "displaying counts does not read their sections"
    );
    type_query(cx, "no settings");
    for agent in [LaunchHarness::OpenCode, LaunchHarness::Goose] {
        let section = Section::Agent(agent);
        let id = format!("settings-result-{}-settings-agent-empty", section.key());
        assert_eq!(
            label(cx, &id),
            Some(format!("{}, {}", section.label(), super::NO_AGENT_SETTINGS))
        );
    }
    type_query(cx, "wallpaper");
    assert!(sections(cx).is_empty());
    assert!(result_ids(cx).is_empty());
    keys(cx, "escape");
    assert_eq!(sections(cx), initial);
    assert_eq!(heading(cx).as_deref(), Some("Sessions"));
}

/// The tunnel switch is drawn only on the Mac, so a Linux build's search must not offer it.
#[gpui::test]
fn the_tunnel_switch_is_searchable_only_where_it_is_drawn(_cx: &mut TestAppContext) {
    let tunnels = |platform| {
        super::catalog(platform)
            .iter()
            .any(|entry| entry.target == super::Target::Tunnels)
    };
    assert!(tunnels(Platform::Mac));
    assert!(!tunnels(Platform::Linux));
}

/// A fresh Enter opens the post-clone command and a held repeat still belongs to search. In an already-loaded
/// growing field, a repeat incorrectly handed to the new focus would insert a newline into the saved draft.
#[gpui::test]
fn repeated_search_enter_leaves_the_post_clone_command_untouched(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    show_checkouts(&mut helm, cx, json!(null), json!("echo fixture"), true);
    assert_eq!(heading(cx).as_deref(), Some("Checkouts"));
    let field = cx.update(|_, cx| {
        let dialog = layers::last_opened::<SettingsDialog>(cx).expect("Settings is open");
        dialog
            .read(cx)
            .checkout_fields
            .as_ref()
            .unwrap()
            .post_clone
            .clone()
    });
    assert_eq!(cx.update(|_, cx| field.read(cx).text(cx)), "echo fixture");
    click(cx, "settings-search-field");
    type_query(cx, "post-clone command");
    assert_eq!(
        result_ids(cx),
        ["settings-result-checkouts-checkout-post-clone"]
    );
    keys(cx, "enter");
    assert!(cx.update(|window, cx| field.read(cx).focused(window, cx)));
    press(cx, "enter", true);
    assert_eq!(cx.update(|_, cx| field.read(cx).text(cx)), "echo fixture");
}

/// Clicking a setting that is locked until its read answers first shows its section. A timely answer hands focus to
/// the newly available switch. A key the user presses in the meantime cancels that handover.
#[gpui::test]
fn ntfy_search_hands_focus_over_only_if_the_user_has_not_moved_on(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    for moved_on in [false, true] {
        open_settings(cx);
        focus_search(cx);
        type_query(cx, "send ntfy");
        assert_eq!(
            result_ids(cx),
            ["settings-result-notifications-ntfy-enabled"]
        );
        click(cx, "settings-result-notifications-ntfy-enabled");
        assert_eq!(heading(cx).as_deref(), Some("Notifications"));
        assert!(
            search_focused(cx),
            "while the switch is locked, focus stays on search"
        );
        let reads = sent(&mut helm);
        assert_eq!(reads.len(), 1);
        assert_eq!(
            (reads[0].method, reads[0].path.as_str()),
            (Method::Get, "/api/ntfy-alerts")
        );
        if moved_on {
            keys(cx, "tab");
            assert!(!search_focused(cx), "Tab moved focus away from search");
        }
        let before = focused_id(cx);
        helm.reply(
            reads[0].id,
            200,
            Some(json!(farhelm_proto::ntfy::Settings::default())),
        );
        settle(cx);
        if moved_on {
            assert_eq!(focused_id(cx), before);
        } else {
            assert_eq!(focused_id(cx).as_deref(), Some("ntfy-enabled"));
        }
        click(cx, "settings-footer-close");
        assert!(!any_open(cx));
    }
}

/// A quiet-hours Start or End result focuses that hour's select and scrolls it into view (R-2KR14). Both selects sit
/// at the bottom of the ntfy card, so a result that landed at the top of Notifications, as these did, left the control
/// off screen with focus back in search. Specified, in a window short enough that the selects start below the fold:
/// both "night" and "23:00" list both hours' results, and picking Start or End focuses and reveals that select. Picked
/// in an opening that has already loaded the ntfy form, focus moves at once. Picked while the form still waits for its
/// read (the selects are drawn disabled), focus stays in search and moves to the select once the read answers, as a
/// switch's handover does.
#[gpui::test]
fn a_quiet_hours_result_focuses_and_reveals_its_hour_select(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    cx.simulate_resize(size(px(1000.), px(560.)));
    settle(cx);
    let node = |cx: &mut VisualTestContext, id: &str| {
        frame(cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .unwrap_or_else(|| panic!("{id} is laid out"))
    };
    let answer_read = |helm: &mut FakeHelm, cx: &mut VisualTestContext| {
        let reads = sent(helm);
        assert_eq!(reads.len(), 1);
        assert_eq!(
            (reads[0].method, reads[0].path.as_str()),
            (Method::Get, "/api/ntfy-alerts")
        );
        helm.reply(
            reads[0].id,
            200,
            Some(json!(farhelm_proto::ntfy::Settings::default())),
        );
        settle(cx);
    };

    // The premise: on a freshly shown Notifications page, neither select is fully on screen.
    open_settings(cx);
    click_section(cx, Section::Notifications);
    answer_read(&mut helm, cx);
    for id in [super::ntfy::QUIET_START_ID, super::ntfy::QUIET_END_ID] {
        let select = node(cx, id);
        assert_ne!(
            select.bounds, select.visible_bounds,
            "{id} starts below the fold"
        );
    }
    // The form has loaded in this opening, so a pick focuses the select at once, with no read to wait for.
    focus_search(cx);
    type_query(cx, "23:00");
    click(cx, "settings-result-notifications-ntfy-quiet-end");
    assert!(
        sent(&mut helm).is_empty(),
        "the loaded form is not read again"
    );
    assert_eq!(focused_id(cx).as_deref(), Some(super::ntfy::QUIET_END_ID));
    let select = node(cx, super::ntfy::QUIET_END_ID);
    assert_eq!(
        select.bounds, select.visible_bounds,
        "the loaded form's End select is revealed"
    );
    click(cx, "settings-footer-close");
    assert!(!any_open(cx));

    for (query, id, result) in [
        (
            "night",
            super::ntfy::QUIET_START_ID,
            "settings-result-notifications-ntfy-quiet-start",
        ),
        (
            "23:00",
            super::ntfy::QUIET_END_ID,
            "settings-result-notifications-ntfy-quiet-end",
        ),
    ] {
        open_settings(cx);
        focus_search(cx);
        type_query(cx, query);
        assert!(
            result_ids(cx).iter().any(|listed| listed == result),
            "{query:?} lists {result}"
        );
        click(cx, result);
        assert_eq!(heading(cx).as_deref(), Some("Notifications"));
        assert!(
            search_focused(cx),
            "while the form waits for its read, focus stays on search"
        );
        answer_read(&mut helm, cx);
        assert_eq!(
            focused_id(cx).as_deref(),
            Some(id),
            "{query:?} focused {id}"
        );
        let select = node(cx, id);
        assert_eq!(
            select.bounds, select.visible_bounds,
            "{query:?} revealed {id}"
        );
        click(cx, "settings-footer-close");
        assert!(!any_open(cx));
    }
}

/// Every catalog entry names a control or group in its section. Use a Mac fixture with an updater that offers upgrade
/// highlights and both kinds of file warning so the conditional entries have something drawn. A saved Tensorlake key
/// draws the sandbox list.
#[gpui::test]
fn every_catalog_entry_corresponds_to_something_drawn(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(
        cx,
        &Preferences {
            open_extensions: Some("html, command".into()),
            ..Preferences::default()
        },
    );
    cx.update(|_, cx| {
        use crate::desktop::updates::fake::{Feed, Seen, fake_host};
        use crate::desktop::updates::notes::{UpgradeNotes, UpgradeNotesHost};
        let (feed, seen) = (
            std::rc::Rc::new(Feed::default()),
            std::rc::Rc::new(Seen::default()),
        );
        let mut host = fake_host(&feed, &seen, false);
        // The Show what's new switch is drawn only for an app that can show upgrade highlights.
        host.upgrade_notes = Some(UpgradeNotesHost {
            running: "1.0.0".to_owned(),
            check: Box::new(|_, _| Box::pin(async { Ok(UpgradeNotes::Current) })),
        });
        crate::desktop::updates::keep(Some(host), cx);
    });
    settle(cx);
    open_settings(cx);
    cx.update(|_, cx| decide_tunnels_for_opened(Platform::Mac, cx));
    settle(cx);
    let entries = catalog(Platform::Mac);
    for section in Section::all() {
        click_section(cx, section.clone());
        assert_eq!(
            heading(cx).as_deref(),
            Some(match section {
                Section::AddCustomAgent => "Add custom agent",
                _ => section.label(),
            }),
            "opened {section:?}"
        );
        for read in sent(&mut helm) {
            if read.path == "/api/tensorlake" {
                helm.reply(
                    read.id,
                    200,
                    Some(json!({
                        "api_key_set": true, "create_without_asking": false,
                        "helm_tag": "fixture", "ssh_key": { "state": "not_created" },
                    })),
                );
            } else {
                // Static catalog targets are present through a refusal. Answer in wire order so a section visited
                // before Tensorlake cannot leave an earlier read ahead of the account fixture.
                helm.reply(
                    read.id,
                    503,
                    Some(json!("not available in the catalog fixture")),
                );
            }
        }
        settle(cx);
        let observed = frame(cx);
        let drawn: Vec<_> = entries
            .iter()
            .filter(|entry| entry.section == section)
            .map(|Entry { id, .. }| {
                observed
                    .iter()
                    .position(|node| node.element_id.as_deref() == Some(*id))
                    .unwrap_or_else(|| panic!("{section:?} did not draw the catalog target {id}"))
            })
            .collect();
        assert!(
            drawn.is_sorted(),
            "{section:?} results must follow the drawing order"
        );
    }
}

/// One registered custom agent, as the helm would describe it in a catalog push.
fn custom_agent(id: &str, display_name: &str) -> KeyedEntry {
    KeyedEntry {
        key: id.into(),
        value: json!({
            "id": id,
            "display_name": display_name,
            "command": format!("~/bin/{id}"),
            "supports_resumption": false,
            "supports_reporting": false,
        }),
    }
}

/// How far the search results are scrolled; zero is the top of the list.
fn results_scroll(cx: &mut VisualTestContext) -> gpui::Pixels {
    cx.update(|_, cx| {
        let dialog = layers::last_opened::<SettingsDialog>(cx).expect("Settings is open");
        dialog.read(cx).search.scroll.offset().y
    })
}

/// The section a drawn result belongs to, read from the search's own results rather than parsed from the element id,
/// whose section key and entry id both contain hyphens.
fn result_section(cx: &mut VisualTestContext, result: &str) -> Section {
    cx.update(|_, cx| {
        let dialog = layers::last_opened::<SettingsDialog>(cx).expect("Settings is open");
        let search = &dialog.read(cx).search;
        search
            .matches
            .iter()
            .map(|&index| &search.catalog[index])
            .find(|entry| format!("settings-result-{}-{}", entry.section.key(), entry.id) == result)
            .map(|entry| entry.section.clone())
            .expect("the result is drawn")
    })
}

/// Both Alpha and Add should be searchable before either editor has been opened.
fn open_with_alpha(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let (helm, cx, _) = open_rail_with(
        cx,
        &Preferences::default(),
        vec![CollectionState {
            collection: Collection::CustomAgents,
            meta: meta(&["alpha"]),
            entries: vec![custom_agent("alpha", "Alpha")],
        }],
    );
    cx.simulate_resize(size(px(1000.), px(560.)));
    open_settings(cx);
    (helm, cx)
}

/// Search with "command" over one registered agent, Alpha, whose Command row is among the results.
fn search_command_with_alpha(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let (helm, cx) = open_with_alpha(cx);
    focus_search(cx);
    type_query(cx, "command");
    (helm, cx)
}

/// Someone looking up the difference between the two launcher tabs may know only the words
/// in the help. On either page, opening that result focuses the checkbox without opting in.
#[gpui::test]
fn custom_agent_restart_help_finds_the_resumption_checkbox(cx: &mut TestAppContext) {
    let (_helm, cx) = open_with_alpha(cx);
    for (query, section, title) in [
        ("Alpha Agent tab", "custom-alpha", "Alpha"),
        ("Add Command tab", "add-custom-agent", "Add custom agent"),
    ] {
        focus_search(cx);
        type_query(cx, query);
        let result = format!("settings-result-{section}-custom-agent-resumption");
        assert_eq!(result_ids(cx), [result]);
        keys(cx, "enter");
        assert_eq!(heading(cx).as_deref(), Some(title));
        assert_eq!(focused_id(cx).as_deref(), Some("custom-agent-resumption"));
        assert_eq!(switch_on(cx, "custom-agent-resumption"), Some(false));
    }
}

/// A result for the page already open must reset its scroll even when Save has disabled the
/// checkbox. The reply hands focus over only if the user has waited in Search.
#[gpui::test]
fn resumption_search_during_save_reveals_the_top(cx: &mut TestAppContext) {
    use crate::settings::tests::{click_nav, fill};
    use crate::test_support::{bounds, one_command};

    let (mut helm, cx) = open_with_alpha(cx);
    click_nav(cx, "settings-section-custom-alpha");
    let top = bounds(cx, "custom-agent-name").top();
    let checkbox = "custom-agent-resumption";
    for (command, moved_on) in [("~/bin/new", false), ("~/bin/other", true)] {
        fill(cx, "custom-agent-command", command);
        click(cx, "custom-agent-save-custom-alpha");
        let (save, draft) = one_command(&mut helm, Method::Put, "/api/custom-agents/alpha");
        assert_eq!(draft["command"], command);
        wheel(cx, -5000.);
        assert!(bounds(cx, "custom-agent-name").top() < top);
        assert!(
            frame(cx)
                .iter()
                .any(|node| { node.element_id.as_deref() == Some(checkbox) && node.disabled })
        );

        focus_search(cx);
        type_query(cx, "Alpha Agent tab");
        assert_eq!(
            result_ids(cx),
            ["settings-result-custom-alpha-custom-agent-resumption"]
        );
        keys(cx, "enter");
        assert_eq!(heading(cx).as_deref(), Some("Alpha"));
        assert_eq!(bounds(cx, "custom-agent-name").top(), top);
        assert!(search_focused(cx));
        if moved_on {
            keys(cx, "tab");
            assert!(!search_focused(cx));
        }
        let before = focused_id(cx);
        helm.push(CollectionChanges {
            collection: Collection::CustomAgents,
            meta: meta(&["alpha"]),
            upsert: vec![KeyedEntry {
                key: "alpha".into(),
                value: draft.clone(),
            }],
            remove: vec![],
        });
        helm.reply(save, 200, Some(draft));
        settle(cx);
        if moved_on {
            assert_eq!(focused_id(cx), before);
        } else {
            assert_eq!(focused_id(cx).as_deref(), Some(checkbox));
        }
    }
}

/// Select the last result with the keyboard and return its id; it sits below Alpha's row.
fn select_last(cx: &mut VisualTestContext) -> (usize, String) {
    let ids = result_ids(cx);
    let alpha = ids
        .iter()
        .position(|id| id == ALPHA_ROW)
        .expect("the premise: alpha's row matches");
    let last = ids.len() - 1;
    assert!(alpha < last, "the premise: results follow alpha's row");
    for _ in 0..last {
        keys(cx, "down");
    }
    assert_eq!(
        selected(cx).as_deref(),
        Some(ids[last].as_str()),
        "the premise"
    );
    (last, ids[last].clone())
}

/// The helm pushes Beta, which sorts after Alpha and also matches "command".
fn push_beta(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    helm.push(CollectionChanges {
        collection: Collection::CustomAgents,
        meta: meta(&["alpha", "beta"]),
        upsert: vec![custom_agent("beta", "Beta")],
        remove: vec![],
    });
    settle(cx);
    assert!(
        result_ids(cx)
            .iter()
            .any(|id| id == "settings-result-custom-beta-custom-agent-command"),
        "the premise: the push added a matching row"
    );
}

const ALPHA_ROW: &str = "settings-result-custom-alpha-custom-agent-command";

/// The helm pushes the custom agent catalog whenever any registration changes, from another window, the CLI or an
/// agent, and every such push used to send an open search's selection back to the first result and scroll the list to
/// the top. Specified: in a short window, with the last result selected (which scrolled the list), a push that adds a
/// matching agent above it and shifts every row below keeps that result selected and in view without the list going
/// back to the top; a selection on Alpha's own row falls back to the first result once a push removes Alpha.
#[gpui::test]
fn a_catalog_push_keeps_the_selected_search_result(cx: &mut TestAppContext) {
    let (mut helm, cx) = search_command_with_alpha(cx);
    let first = result_ids(cx)[0].clone();
    let (last, picked) = select_last(cx);
    assert!(
        results_scroll(cx) < px(0.),
        "the premise: selecting the last result scrolled the list"
    );

    push_beta(&mut helm, cx);
    let shifted = result_ids(cx);
    let now_at = shifted
        .iter()
        .position(|id| *id == picked)
        .expect("the picked setting still matches");
    assert_ne!(now_at, last, "the premise: the picked row moved");
    assert_eq!(selected(cx).as_deref(), Some(picked.as_str()));
    let row = frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(picked.as_str()))
        .expect("the picked row is laid out");
    assert_eq!(
        row.bounds, row.visible_bounds,
        "the picked row stays in view"
    );
    assert!(
        results_scroll(cx) < px(0.),
        "the list did not go back to the top"
    );
    assert!(search_focused(cx));

    // Back up to Alpha's own row; removing Alpha takes the selected entry away.
    let alpha_at = shifted
        .iter()
        .position(|id| id == ALPHA_ROW)
        .expect("alpha still matches");
    for _ in alpha_at..now_at {
        keys(cx, "up");
    }
    assert_eq!(selected(cx).as_deref(), Some(ALPHA_ROW), "the premise");
    helm.push(CollectionChanges {
        collection: Collection::CustomAgents,
        meta: meta(&["beta"]),
        upsert: vec![],
        remove: vec!["alpha".into()],
    });
    settle(cx);
    assert!(!result_ids(cx).iter().any(|id| id == ALPHA_ROW));
    assert_eq!(selected(cx).as_deref(), Some(first.as_str()));
}

/// Keeping the highlight is only half the fix: Enter opens the result at the selected position, so a selection
/// restored to the wrong index would open another page than the one highlighted when the user pressed it. Specified:
/// after a push moves the selected last result (a setting outside the custom agents, in another section than the first
/// result's), Enter opens the selected result's section.
#[gpui::test]
fn enter_after_a_catalog_push_opens_the_kept_result(cx: &mut TestAppContext) {
    let (mut helm, cx) = search_command_with_alpha(cx);
    let first = result_ids(cx)[0].clone();
    let (last, picked) = select_last(cx);
    let picked_section = result_section(cx, &picked);
    assert!(
        !matches!(picked_section, Section::CustomAgent(_))
            && picked_section != result_section(cx, &first),
        "the premise: the last result is a setting outside the custom agents, in another section than the first \
         result's: {picked}, first {first}"
    );
    push_beta(&mut helm, cx);
    assert_ne!(
        result_ids(cx).iter().position(|id| *id == picked),
        Some(last),
        "the premise: the push moved the picked row"
    );
    keys(cx, "enter");
    assert!(
        !drawn(cx, "settings-search-heading"),
        "Enter opened a result"
    );
    let shown = cx.update(|_, cx| {
        let dialog = layers::last_opened::<SettingsDialog>(cx).expect("Settings is open");
        dialog.read(cx).shown.clone()
    });
    assert_eq!(
        shown, picked_section,
        "Enter opened the picked result's section"
    );
}

/// Each result needs its own focus target so a keyboard user can reach
/// a specific control even if the page opens scrolled elsewhere.
#[gpui::test]
fn voice_search_targets_each_control(cx: &mut TestAppContext) {
    let (_helm, cx, _) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    for (term, id, target) in [
        (
            "voice shortcut",
            "settings-result-voice-settings-voice-shortcut",
            Target::VoiceShortcut,
        ),
        (
            "microphone",
            "settings-result-voice-settings-voice-device",
            Target::VoiceDevice,
        ),
        (
            "voice preamble",
            "settings-result-voice-settings-voice-preamble",
            Target::VoicePreamble,
        ),
    ] {
        focus_search(cx);
        type_query(cx, term);
        assert!(result_ids(cx).iter().any(|result| result == id));
        click(cx, id);
        assert_eq!(heading(cx).as_deref(), Some("Voice"));
        cx.update(|window, cx| {
            let dialog = layers::last_opened::<SettingsDialog>(cx).unwrap();
            assert!(
                dialog
                    .read(cx)
                    .search_target(target, cx)
                    .unwrap()
                    .is_focused(window)
            );
        });
    }
}
