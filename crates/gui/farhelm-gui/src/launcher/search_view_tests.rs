//! Tests of the composer search box in the real launcher over the helm client's fake: what typing shows, what Enter,
//! the arrows, Escape and a click on a row do, and which rows a mode refuses. Which rows a query offers, and in what
//! order, is `search_tests`' (the search's own rules, without a window); these tests show that the box draws those
//! rows and that taking one makes the same edit as the hand control it stands for.
//!
//! Every step ends in one of the shared harness's step helpers, so the focus and layer invariants are checked after
//! each.

use farhelm_proto::launcher::LaunchTemplate;
use farhelm_proto::ui_channel::HostView;
use farhelm_proto::{LaunchEffort, LaunchHarness, LaunchPermission, RestartOffer};
use gpui::{TestAppContext, VisualTestContext};

use super::draft::{LaunchDraft, Tab};
use super::recents_view_tests::{
    answer_history, chosen, creates, history, launched, new_in_tmp, recent_help, retired_container,
    two_setups,
};
use super::view_tests::{
    answer_catalog, click_in_body, codex, draft, fixture_hosts, launcher_on, launcher_with_hosts,
    name_of, option_name, option_selected, read, retarget_history_host, search_focused,
    search_option, search_text, selected_state, shown_refusal,
};
use crate::layers;
use crate::test_support::{self, keys, settle, withdraw_presented_choice};

/// Whether the search results were drawn in the last frame.
fn results_shown(cx: &mut VisualTestContext) -> bool {
    test_support::frame(cx);
    cx.debug_bounds("launcher-search-results").is_some()
}

/// The rejection is beneath the command field with the query still ready to edit.
pub(super) fn assert_stale_choice(cx: &mut VisualTestContext, query: &str) {
    assert_eq!(
        name_of(cx, "launcher-search-refusal").as_deref(),
        Some("That option is no longer available. Pick another from the list.")
    );
    assert_eq!(search_text(cx), query);
    assert!(search_focused(cx));
    assert!(!results_shown(cx), "the results cannot cover the warning");
}

/// Type `text` into the focused field, as one input, and let it settle.
pub(super) fn type_in(cx: &mut VisualTestContext, text: &str) {
    cx.simulate_input(text);
    settle(cx);
}

/// New on host1 at `~`, with focus where the launcher starts it.
fn new_launcher(
    cx: &mut TestAppContext,
) -> (farhelm_helm_client::fake::FakeHelm, &mut VisualTestContext) {
    launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None))
}

/// R-E3V4R: New opens with focus in the command field, and a word and Enter make one choice: typing `codex` shows the
/// results with the agent type, and Enter chooses it, empties the box, closes the results and leaves focus in the box
/// for the next word. Why: this is the keyboard path a whole setup is built by, word, Enter, word, Enter.
#[gpui::test]
fn a_word_and_enter_choose_it_and_empty_the_box(cx: &mut TestAppContext) {
    let (_helm, cx) = new_launcher(cx);
    assert!(search_focused(cx), "focus starts in the search box");
    type_in(cx, "codex");
    assert!(results_shown(cx), "typing shows the results");
    assert_eq!(option_name(cx, 0).as_deref(), Some("Agent: Codex"));
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Codex));
    assert_eq!(search_text(cx), "", "the box is emptied");
    assert!(!results_shown(cx), "and the results close");
    assert!(search_focused(cx), "focus stays in the box");
}

/// A pushed display-name edit leaves the selected ID in the live results. Enter still picks that registration
/// when the query matches its ID and the user explicitly highlighted it before the rename.
#[gpui::test]
fn a_custom_agent_rename_keeps_its_search_highlight(cx: &mut TestAppContext) {
    use farhelm_proto::ui_channel::{Collection, CollectionChanges, CollectionState, KeyedEntry};

    let mut agent = super::view_tests::acme_agent();
    let mut entry = KeyedEntry {
        key: agent.id.clone(),
        value: serde_json::to_value(&agent).unwrap(),
    };
    let meta = test_support::meta(&[&agent.id]);
    let (mut helm, cx) = super::view_tests::launcher_over(
        cx,
        LaunchDraft::new(Some(1), "~".into(), None),
        vec![
            fixture_hosts(&[0]),
            CollectionState {
                collection: Collection::CustomAgents,
                meta: meta.clone(),
                entries: vec![entry.clone()],
            },
        ],
    );
    assert!(search_focused(cx));
    type_in(cx, &agent.id);
    // Captured before the rename: the row keeps its id because a registration's ID, not its name, is its choice.
    let row = search_option(cx, 0);
    assert!(name_of(cx, row).is_some_and(|name| name.starts_with("Acme Code")));
    keys(cx, "down");
    assert_eq!(selected_state(cx, row), Some(true));
    assert!(read(cx, |launcher, _, _| launcher.has_explicit_search_choice()));

    agent.display_name = "New Acme".into();
    entry.value = serde_json::to_value(&agent).unwrap();
    helm.push(CollectionChanges {
        collection: Collection::CustomAgents,
        meta,
        upsert: vec![entry],
        remove: Vec::new(),
    });
    settle(cx);
    assert!(name_of(cx, row).is_some_and(|name| name.starts_with("New Acme")));
    assert_eq!(selected_state(cx, row), Some(true));
    keys(cx, "enter");
    assert_eq!(
        draft(cx).agent.custom_agent.as_deref(),
        Some(agent.id.as_str())
    );
    assert_eq!(search_text(cx), "");
    assert!(creates(&mut helm, cx).is_empty());
}

/// An exact shell word preselects its result, and the second Enter sends
/// the normal create. An existing Guarded choice belongs to the agent draft
/// and must never become a shell option or trigger an escalation banner.
fn assert_shell_shortcut(cx: &mut TestAppContext, word: &str, harness: LaunchHarness) {
    let (mut helm, cx) = new_launcher(cx);
    assert!(search_focused(cx));
    type_in(cx, "codex");
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.permissions, Some(LaunchPermission::Guarded));
    test_support::frame(cx);
    assert!(cx.debug_bounds("launcher-permissions-row").is_some());

    type_in(cx, word);
    assert_eq!(search_text(cx), word);
    assert!(results_shown(cx), "typing a shell word opens its results");
    let results = read(cx, |launcher, _, cx| launcher.search_results(cx));
    assert_eq!(
        results.rows.get(results.default),
        Some(&super::search::Row::Harness(harness))
    );
    assert_eq!(
        results.rows[results.default].group(),
        super::search::Group::Shells
    );
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.harness, Some(harness));
    assert_eq!(draft(cx).agent.permissions, None);
    assert!(search_focused(cx));
    assert_eq!(search_text(cx), "");
    test_support::frame(cx);
    assert!(cx.debug_bounds("launcher-permissions-row").is_none());
    assert!(cx.debug_bounds("launcher-escalation").is_none());
    keys(cx, "enter");
    let sent = super::launch_tests::creates(&mut helm, cx);
    let [create] = &sent[..] else {
        panic!("expected one create for {word}, got {}", sent.len());
    };
    let launch = &create.body.as_ref().unwrap()["launch"];
    assert_eq!(launch["harness"], word);
    assert!(launch["permissions"].is_null());
}

/// The Bash shortcut follows the normal create path and clears agent options.
#[gpui::test]
fn exact_bash_word_picks_and_launches_without_agent_options(cx: &mut TestAppContext) {
    assert_shell_shortcut(cx, "bash", LaunchHarness::Bash);
}

/// Zsh reaches the same keyboard path with its own launch type on the wire.
#[gpui::test]
fn exact_zsh_word_picks_and_launches_without_agent_options(cx: &mut TestAppContext) {
    assert_shell_shortcut(cx, "zsh", LaunchHarness::Zsh);
}

/// Composer search must draw its older-model group while keeping the group's rows in keyboard order.
/// A partial model query lets Down move from the current match through the heading to the older match.
#[gpui::test]
fn model_search_draws_the_older_group_and_selects_with_enter(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_launcher(cx);
    answer_catalog(
        &mut helm,
        cx,
        Some(serde_json::json!([
            {"id":"sol-old", "family":"sol", "latest":false, "harness":"codex", "efforts":["high"]},
            {"id":"sol-current", "family":"sol", "latest":true, "harness":"codex", "efforts":["high"]},
        ])),
    );
    assert!(search_focused(cx));
    type_in(cx, "model:sol");
    assert!(results_shown(cx));
    assert_eq!(
        option_name(cx, 0).as_deref(),
        Some("Model: sol-current · Codex")
    );
    assert_eq!(
        name_of(cx, "launcher-search-group-Older models").as_deref(),
        Some("Older models")
    );
    assert_eq!(
        option_name(cx, 1).as_deref(),
        Some("Model: sol-old · Codex")
    );

    keys(cx, "down enter");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Codex));
    assert_eq!(draft(cx).agent.model.as_deref(), Some("sol-old"));
}

/// Text that matches nothing offers "Set session name", and Enter names the session, the name field showing it. Why:
/// typing a name and pressing Enter is how the old launcher named a session from search (R-CZ78B: "unmatched unlabelled
/// search text offers one visible Set session name row").
#[gpui::test]
fn unmatched_text_and_enter_name_the_session(cx: &mut TestAppContext) {
    let (_helm, cx) = new_launcher(cx);
    type_in(cx, "fix parser");
    assert_eq!(
        option_name(cx, 0).as_deref(),
        Some("Set session name: fix parser")
    );
    keys(cx, "enter");
    assert_eq!(draft(cx).name.value(), "fix parser");
    assert_eq!(
        read(cx, |launcher, _, cx| launcher.name.text(cx).to_string()),
        "fix parser",
        "the name field follows the draft"
    );
    // The box is empty again, so a second Enter presses the main action (the old "Clone search Enter picks an
    // unmatched name before a second Enter launches"); this New has no agent type, so it says why instead.
    keys(cx, "enter");
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. Choose an agent or shell before launching")
    );
}

/// Before an agent type is chosen, `yolo` (bare, or after `perms:`) chooses YOLO and leaves the agent unchosen. Why:
/// R-6HS4Y: "On the Agent tab, Guarded and YOLO can be chosen before a harness by their bare words or `perms:` choices"
/// (the old `${query} selects YOLO before choosing a harness`).
#[gpui::test]
fn yolo_from_search_before_an_agent_type(cx: &mut TestAppContext) {
    for query in ["yolo", "perms:yolo"] {
        let (_helm, cx) = new_launcher(cx);
        type_in(cx, query);
        keys(cx, "enter");
        let draft = draft(cx);
        assert_eq!(
            draft.agent.permissions,
            Some(LaunchPermission::Yolo),
            "{query}"
        );
        assert_eq!(draft.agent.harness, None, "{query}");
    }
}

/// A Clone launcher over a session of `harness` that Farhelm no longer offers, saved with these permissions.
pub(super) fn clone_of_retired<'a>(
    cx: &'a mut TestAppContext,
    harness: LaunchHarness,
    permissions: Option<LaunchPermission>,
    flags: Option<&str>,
) -> (
    farhelm_helm_client::fake::FakeHelm,
    &'a mut VisualTestContext,
) {
    let mut selection = chosen(harness, None, None, permissions);
    selection.permission_flags = flags.map(|flag| vec![flag.to_owned()]);
    let source = super::draft_tests::session(super::draft_tests::agent_launch(selection, false));
    let (helm, cx) = launcher_on(cx, LaunchDraft::clone_of(&source, Some(1)));
    assert_eq!(
        draft(cx).agent.harness,
        Some(harness),
        "the premise: the old agent is still chosen"
    );
    assert!(search_focused(cx));
    (helm, cx)
}

/// In a Clone of an old Grok session with saved Custom flags, `yolo` offers nothing, asks for a harness and leaves the
/// flags shown; after switching to an offered agent it chooses YOLO. Why: the flags have to stay readable until the user
/// switches agents (R-P2C21), and one word and Enter would have removed them.
#[gpui::test]
fn yolo_from_search_leaves_a_retired_agents_custom_flags_shown(cx: &mut TestAppContext) {
    let (_helm, cx) = clone_of_retired(
        cx,
        LaunchHarness::Grok,
        Some(LaunchPermission::Custom),
        Some("--keep-me"),
    );
    let shown = |cx: &mut VisualTestContext| {
        name_of(cx, "launcher-retired-agent").is_some_and(|name| name.contains("--keep-me"))
    };
    assert!(shown(cx), "the premise: the saved flags are shown");
    let name = draft(cx).name.value().to_owned();
    type_in(cx, "yolo");
    let results = read(cx, |launcher, _, cx| launcher.search_results(cx));
    assert!(results.rows.is_empty(), "{results:?}");
    assert_eq!(
        results.message.map(|message| message.text),
        Some("Choose an agent first")
    );
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.permission_flags, "--keep-me");
    assert_eq!(
        draft(cx).name.value(),
        &name,
        "nor does it name the session"
    );
    assert!(shown(cx));

    test_support::select_all_text(cx);
    keys(cx, "backspace");
    assert_eq!(search_text(cx), "");
    type_in(cx, "codex");
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Codex));
    type_in(cx, "yolo");
    keys(cx, "enter");
    assert_eq!(
        draft(cx).agent.permissions,
        Some(LaunchPermission::Yolo),
        "an offered agent takes the word"
    );
}

/// The help of a Guarded row says to choose an agent while an old one is chosen, instead of explaining the guarded mode
/// of an agent nobody can start (R-6HS4Y).
#[gpui::test]
fn a_guarded_rows_help_over_a_retired_agent_asks_for_an_agent(cx: &mut TestAppContext) {
    let (_helm, cx) = clone_of_retired(cx, LaunchHarness::Grok, None, None);
    type_in(cx, "guarded");
    assert_eq!(option_name(cx, 0).as_deref(), Some("Permissions: Guarded"));
    let row = search_option(cx, 0);
    let at = test_support::center(cx, row);
    cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
    test_support::advance(cx, layers::HOVER_DELAY);
    assert_eq!(
        cx.update(|window, cx| layers::shown_tooltip(window, cx))
            .map(|shown| shown.text.to_string())
            .as_deref(),
        Some("Choose an agent to see how its guarded mode works")
    );
}

/// A permission picked for a retired agent that equals that agent's own default is dropped by the switch, as a default
/// always is (R-8RFZD): YOLO on old Cursor and then Claude gives Guarded. Before that, a Guarded pick is named on the
/// line about the old agent. Why: search can set a permission while the retired agent is chosen. That pick must not
/// carry a default YOLO to an agent that starts Guarded, and the line is the only place that shows it was taken.
#[gpui::test]
fn a_permission_equal_to_a_retired_agents_default_is_dropped_on_the_switch(
    cx: &mut TestAppContext,
) {
    let (_helm, cx) = clone_of_retired(cx, LaunchHarness::Cursor, None, None);
    // The Clone opens as YOLO already, so leave it first: the YOLO below then comes from the search.
    type_in(cx, "guarded");
    keys(cx, "enter");
    assert_eq!(
        draft(cx).agent.permissions,
        Some(LaunchPermission::Guarded),
        "the premise"
    );
    let line = name_of(cx, "launcher-retired-agent").unwrap();
    assert!(
        line.contains("Guarded") && !line.contains("YOLO"),
        "the form names the permission picked: {line}"
    );
    type_in(cx, "yolo");
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.permissions, Some(LaunchPermission::Yolo));
    type_in(cx, "claude");
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Claude));
    assert_eq!(draft(cx).agent.permissions, Some(LaunchPermission::Guarded));
}

/// Enter on an empty box presses the main action, so an incomplete draft says why beside it (R-ZVB57: "Enter on an
/// empty search with no highlight launches only a complete, valid selection"); a box holding only spaces is a query,
/// and says it has nothing to offer instead of pressing. Why: Enter in the box must never launch by accident while a
/// query is in it.
#[gpui::test]
fn enter_on_an_empty_box_presses_launch_and_spaces_do_not(cx: &mut TestAppContext) {
    let (_helm, cx) = new_launcher(cx);
    type_in(cx, "  ");
    keys(cx, "enter");
    assert_eq!(shown_refusal(cx), None, "spaces are a query, not a press");
    assert_eq!(
        name_of(cx, "launcher-search-message").as_deref(),
        Some("Type to filter options, or clear this box to launch")
    );
    keys(cx, "backspace backspace enter");
    assert_eq!(search_text(cx), "");
    assert_eq!(
        shown_refusal(cx),
        None,
        "Enter before presentation still belongs to the query"
    );
    keys(cx, "enter");
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. Choose an agent or shell before launching")
    );
}

/// Enter on the empty search box launches a complete setup (R-ZVB57), also while the agent's setup setting is read.
/// Specified: Grok Build 2.x picked in the search and Enter again on the emptied box: nothing before the answer, and one
/// session when setup turns out to be on.
#[gpui::test]
fn enter_on_the_empty_box_waits_for_the_setup_setting(cx: &mut TestAppContext) {
    use super::view_tests::{answer_read, grok_read};
    let (mut helm, cx) = new_launcher(cx);
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    type_in(cx, "harness:grok");
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::GrokBuild));
    let read = grok_read(&mut helm, cx);
    test_support::show_next_frame(cx);
    keys(cx, "enter");
    assert!(helm.commands().is_empty(), "nothing before the answer");
    answer_read(&mut helm, cx, read, Some(true));
    assert_eq!(super::launch_tests::creates(&mut helm, cx).len(), 1);
}

/// The arrows move the highlighted row, wrapping, and Enter takes the highlighted one; a click takes the row clicked.
/// `c` names no row exactly, so the first row is highlighted at first, and Up from it wraps to the last. Why: Enter
/// must take the row the user moved to, which is the one drawn highlighted.
#[gpui::test]
fn arrows_move_the_highlight_and_enter_or_a_click_takes_a_row(cx: &mut TestAppContext) {
    let (_helm, cx) = new_launcher(cx);
    type_in(cx, "c");
    assert_eq!(
        option_name(cx, 1).as_deref(),
        Some("Agent: Codex (Farhelm) · Experimental"),
        "the direct choice follows terminal Codex and announces its badge"
    );
    keys(cx, "down enter");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::CodexDirect));
    assert_eq!(
        name_of(cx, "launcher-experimental-note").as_deref(),
        Some(super::words::EXPERIMENTAL_NOTE)
    );
    type_in(cx, "c");
    let rows = read(cx, |launcher, _, cx| launcher.search_results(cx).rows);
    assert_eq!(
        rows.last(),
        Some(&super::search::Row::Harness(LaunchHarness::OpenCode)),
        "the premise: OpenCode is the last row"
    );
    keys(cx, "up enter");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::OpenCode));
    type_in(cx, "cod");
    let row = search_option(cx, 0);
    test_support::click(cx, row);
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Codex));
    assert!(search_focused(cx), "a click leaves focus in the box");
}

/// Escape closes open results and keeps what was typed; with them closed it is the dialog's, and closes the launcher.
/// Enter on closed results opens them again rather than taking a row the user cannot see. Why: R-9TKH5, "Escape or an
/// outside click closes results without clearing the query".
#[gpui::test]
fn escape_closes_the_results_and_keeps_the_query(cx: &mut TestAppContext) {
    let (_helm, cx) = new_launcher(cx);
    type_in(cx, "cod");
    keys(cx, "escape");
    assert!(!results_shown(cx), "Escape closes the results");
    assert_eq!(search_text(cx), "cod", "and keeps the query");
    assert_eq!(draft(cx).agent.harness, None);
    keys(cx, "enter");
    assert!(results_shown(cx), "Enter opens them again");
    assert_eq!(draft(cx).agent.harness, None, "without taking a row");
    keys(cx, "escape escape");
    assert!(
        cx.update(|_, cx| layers::last_opened::<super::view::Launcher>(cx).is_none()),
        "Escape with the results closed closes the launcher"
    );
}

/// In either layout Enter belongs to the template the user reached with Down,
/// even after another app was in front. Returning to Name ends that choice.
#[gpui::test]
fn switching_apps_keeps_the_search_pick_in_both_layouts(cx: &mut TestAppContext) {
    for narrow in [false, true] {
        let mut app = cx.new_app();
        let (mut helm, cx) = new_launcher_with_templates(&mut app, None);
        if narrow {
            cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
            settle(cx);
        }
        assert_eq!(cx.debug_bounds("launcher-command-pane").is_none(), narrow);
        answer_catalog(&mut helm, cx, Some(serde_json::json!([])));
        type_in(cx, "tl:");
        assert!(search_focused(cx));
        keys(cx, "down");
        assert_eq!(option_name(cx, 1).as_deref(), Some("Template: go"));
        assert_eq!(option_selected(cx, 1), Some(true));
        super::view_tests::switch_apps(cx, false);
        assert!(search_focused(cx));
        assert_eq!(option_selected(cx, 1), Some(true));
        keys(cx, "enter");
        assert_eq!(draft(cx).command.command, "true");

        type_in(cx, "tl:");
        assert!(results_shown(cx));
        super::view_tests::switch_apps(cx, true);
        assert!(!results_shown(cx));
        assert_eq!(search_text(cx), "tl:");
    }
}

/// With no query, Enter can launch. Switching apps must preserve the template
/// highlight so that Enter still fills in the template instead.
#[gpui::test]
fn switching_apps_keeps_the_empty_search_highlight(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_launcher_with_templates(cx, None);
    answer_catalog(&mut helm, cx, Some(serde_json::json!([])));
    assert!(search_focused(cx));
    assert_eq!(search_text(cx), "");
    keys(cx, "down");
    assert_eq!(selected_state(cx, "launcher-template-partial"), Some(true));
    super::view_tests::switch_apps(cx, false);
    assert!(search_focused(cx));
    assert_eq!(selected_state(cx, "launcher-template-partial"), Some(true));
    keys(cx, "enter");
    assert_eq!(draft(cx).folder.value(), "/srv/partial");
}

/// The narrow popover closes through the layer manager. Reopening starts at the query's default, with no edit yet.
#[gpui::test]
fn reopening_the_narrow_popover_drops_its_old_arrow_pick(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_launcher_with_templates(cx, None);
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    settle(cx);
    answer_catalog(&mut helm, cx, Some(serde_json::json!([])));
    type_in(cx, "tl:");
    keys(cx, "down");
    assert_eq!(option_selected(cx, 1), Some(true));
    keys(cx, "escape");
    assert!(!results_shown(cx));
    let before = draft(cx);
    keys(cx, "enter");
    assert!(results_shown(cx));
    assert_eq!(option_selected(cx, 0), Some(true));
    assert_eq!(draft(cx), before);
}

/// A labelled query with no match says why in the results, in the warning ink, and Enter changes nothing. Why: a
/// scoped query that matched nothing must not quietly become a name.
#[gpui::test]
fn a_scoped_miss_says_why_and_enter_changes_nothing(cx: &mut TestAppContext) {
    let (_helm, cx) = new_launcher(cx);
    type_in(cx, "host:nowhere");
    assert_eq!(
        name_of(cx, "launcher-search-message").as_deref(),
        Some("No host matches")
    );
    let before = draft(cx);
    keys(cx, "enter");
    assert_eq!(draft(cx), before, "nothing changed");
    assert_eq!(search_text(cx), "host:nowhere", "and the query stays");
}

/// Arrow navigation scrolls the chosen result into view. Going through an unmatched scoped query and back
/// restores the first result as the selection, so Enter cannot use the previous position.
#[gpui::test]
fn navigation_reveals_the_highlight_and_a_miss_clears_it(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_launcher(cx);
    let models: Vec<_> = (0..24)
        .map(|n| {
            serde_json::json!({
                "id": format!("scroll-model-{n:02}"), "harness": "codex", "efforts": []
            })
        })
        .collect();
    answer_catalog(&mut helm, cx, Some(serde_json::Value::Array(models)));
    assert!(search_focused(cx), "the search has focus");
    type_in(cx, "scroll-model");
    assert_eq!(
        read(cx, |launcher, _, cx| launcher.search_results(cx).rows.len()),
        24
    );
    let target = |cx: &mut VisualTestContext| {
        let nodes = test_support::frame(cx);
        test_support::search_option(&nodes, 20)
            .cloned()
            .expect("the catalog contributed the distant row")
    };
    let before = target(cx);
    assert_ne!(
        before.visible_bounds, before.bounds,
        "the row begins below the clip"
    );
    for _ in 0..20 {
        keys(cx, "down");
    }
    let after = target(cx);
    assert_eq!(after.selected, Some(true));
    assert_eq!(
        after.visible_bounds, after.bounds,
        "the whole highlighted row is shown"
    );

    crate::test_support::select_all_text(cx);
    type_in(cx, "host:no-such-composer-result");
    assert_eq!(
        name_of(cx, "launcher-search-message").as_deref(),
        Some("No host matches")
    );
    assert!(test_support::frame(cx).iter().all(|node| {
        !node
            .element_id
            .as_deref()
            .is_some_and(|id| id.starts_with("launcher-search-option-"))
    }));
    assert!(search_focused(cx));
    crate::test_support::select_all_text(cx);
    type_in(cx, "scroll-model");
    assert_eq!(option_selected(cx, 0), Some(true));
    assert_eq!(
        target(cx).selected,
        Some(false),
        "the old position is no longer selected"
    );
}

/// A defaults-only setup replaces all explicit model, effort and permission choices. Accepting its search result
/// fills the draft and leaves Launch to a separate press.
#[gpui::test]
fn a_defaults_only_setup_clears_explicit_choices_without_launching(cx: &mut TestAppContext) {
    let saved = history(vec![launched(
        "/saved-defaults",
        &chosen(LaunchHarness::Codex, None, None, None),
    )]);
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "/tmp".into(), None));
    let catalog =
        serde_json::json!([{ "id": "custom-model", "harness": "codex", "efforts": ["high"] }]);
    assert!(
        super::launch_tests::creates_answering_with(&mut helm, cx, &catalog, &saved)
            .0
            .is_empty()
    );
    for query in [
        "harness:codex",
        "model:custom-model",
        "effort:high",
        "perms:yolo",
    ] {
        assert!(search_focused(cx));
        type_in(cx, query);
        keys(cx, "enter");
    }
    let before = draft(cx);
    assert_eq!(before.agent.model.as_deref(), Some("custom-model"));
    assert_eq!(before.agent.effort, Some(LaunchEffort::High));
    assert_eq!(before.agent.permissions, Some(LaunchPermission::Yolo));

    type_in(cx, "recent:saved-defaults");
    assert!(option_name(cx, 0).is_some_and(|label| label.contains("/saved-defaults")));
    keys(cx, "enter");
    let after = draft(cx);
    assert_eq!(after.folder.value(), "/saved-defaults");
    assert_eq!(after.agent.harness, Some(LaunchHarness::Codex));
    assert_eq!((after.agent.model, after.agent.effort), (None, None));
    // Codex's request permission defaults to Guarded after it drops the earlier explicit YOLO.
    assert_eq!(after.agent.permissions, Some(LaunchPermission::Guarded));
    assert!(creates(&mut helm, cx).is_empty());
}

/// `host:` rows choose the host as the host picker does. Taking a typed path in search edits only the folder,
/// so the user can choose a destination without losing the Command tab or the command being written.
#[gpui::test]
fn host_and_folder_rows_set_the_destination(cx: &mut TestAppContext) {
    let mut start = LaunchDraft::new(Some(1), "~".into(), None);
    start.choose_tab(Tab::Command);
    start.edit_command("make watch".into());
    let (_helm, cx) = launcher_with_hosts(cx, start, fixture_hosts(&[0, 1]));
    type_in(cx, "host:host2");
    keys(cx, "enter");
    assert_eq!(draft(cx).host, Some(2));
    let before = draft(cx);
    assert_eq!(before.tab, Tab::Command);
    assert_eq!(before.command.command, "make watch");
    type_in(cx, "/src/app");
    let rows = read(cx, |launcher, _, cx| launcher.search_results(cx).rows);
    assert_eq!(
        rows.first(),
        Some(&super::search::Row::UsePath("/src/app".into()))
    );
    let row = search_option(cx, 0);
    test_support::click(cx, row);
    let after = draft(cx);
    assert_eq!(after.folder.value(), "/src/app");
    assert_eq!(after.tab, Tab::Command);
    assert_eq!(after.command.command, "make watch");
    assert_eq!(
        read(cx, |launcher, _, cx| launcher.folder.text(cx).to_string()),
        "/src/app",
        "the folder field follows the draft"
    );
}

/// An agent type or model taken on the Command tab switches to the Agent tab, where it belongs, even a model of the
/// agent type already chosen (which changes no agent). Why: R-GV6GH: search on that tab "still offers agents, models
/// and recent setups (taking one switches to the agent tab)".
#[gpui::test]
fn a_model_taken_on_the_command_tab_switches_to_the_agent_tab(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_launcher(cx);
    answer_catalog(
        &mut helm,
        cx,
        Some(serde_json::json!([{ "id": "gpt-5", "harness": "codex", "efforts": [] }])),
    );
    test_support::click(cx, "launcher-tabs-Command");
    assert_eq!(
        draft(cx).tab,
        Tab::Command,
        "the premise: the click chose Command"
    );
    test_support::click(cx, "launcher-search-row");
    assert!(search_focused(cx), "the premise: the click focused the box");
    type_in(cx, "codex");
    keys(cx, "enter");
    let chosen = draft(cx);
    assert_eq!(chosen.agent.harness, Some(LaunchHarness::Codex));
    assert_eq!(
        chosen.tab,
        Tab::Agent,
        "an agent type taken on Command switches to Agent"
    );
    // Back on Command with Codex chosen, a Codex model changes no agent: only the row's own switch moves the tab.
    test_support::click(cx, "launcher-tabs-Command");
    assert_eq!(draft(cx).tab, Tab::Command, "the premise: back on Command");
    test_support::click(cx, "launcher-search-row");
    type_in(cx, "gpt-5");
    keys(cx, "enter");
    let draft = draft(cx);
    assert_eq!(draft.tab, Tab::Agent);
    assert_eq!(draft.agent.harness, Some(LaunchHarness::Codex));
    assert_eq!(draft.agent.model.as_deref(), Some("gpt-5"));
}

/// The normal helpers present a frame before each input. Keep all three launch attempts
/// ahead of presentation, including a press whose release sees the new form. A fresh
/// click must then send exactly one request, so a disabled form cannot pass this check.
pub(super) fn launch_after_presentation(
    helm: &mut farhelm_helm_client::fake::FakeHelm,
    cx: &mut VisualTestContext,
) -> serde_json::Value {
    use gpui::{Modifiers, MouseButton};

    test_support::press(cx, "enter", false);
    test_support::release(cx, "enter");
    assert!(creates(helm, cx).is_empty(), "early Enter");
    let at = test_support::center(cx, "launcher-launch");
    cx.simulate_click(at, Modifiers::none());
    settle(cx);
    assert!(creates(helm, cx).is_empty(), "early click");
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    test_support::show_next_frame(cx);
    let at = test_support::nudge_held_pointer(cx, at);
    assert!(test_support::bounds(cx, "launcher-launch").contains(&at));
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    settle(cx);
    assert!(creates(helm, cx).is_empty(), "press across presentation");
    test_support::click(cx, "launcher-launch");
    let sent = creates(helm, cx);
    assert_eq!(sent.len(), 1);
    sent.into_iter().next().unwrap().body.unwrap()
}

/// The starting list filters by folder, but a query can replace it. Both
/// fills must appear even with the same agent and permissions.
#[gpui::test]
fn recent_fills_wait_for_the_new_folder(cx: &mut TestAppContext) {
    for query in [false, true] {
        let mut app = cx.new_app();
        let folder = if query { "~" } else { "/work" };
        let mut start = LaunchDraft::new(Some(1), folder.into(), None);
        start.choose_harness(LaunchHarness::Claude, None, None);
        start.choose_permissions(Some(LaunchPermission::Guarded));
        let (mut helm, cx) = launcher_on(&mut app, start);
        let selection = chosen(
            LaunchHarness::Claude,
            Some("saved-model"),
            None,
            Some(LaunchPermission::Guarded),
        );
        answer_history(&mut helm, cx, &history(vec![launched("/work", &selection)]));
        if query {
            type_in(cx, "recent:claude");
            keys(cx, "enter");
        } else {
            super::view_tests::click_recent(cx, 0);
        }
        assert_eq!(draft(cx).folder.value(), "/work");
        let body = launch_after_presentation(&mut helm, cx);
        assert_eq!(body["cwd"], "/work");
        assert_eq!(body["launch"]["model"], "saved-model");
        assert_eq!(body["launch"]["harness"], "claude");
        assert_eq!(body["launch"]["permissions"], "guarded");
    }
}

/// A recent can leave the same tracking question over a different wrapper.
/// Its launch answer must wait even when the agent and destination match.
#[gpui::test]
fn launch_without_waits_for_the_recent_wrapper(cx: &mut TestAppContext) {
    use super::view_tests::{GROK, answer_read, click_recent, grok_read};
    let mut setup = chosen(
        LaunchHarness::GrokBuild,
        None,
        None,
        Some(LaunchPermission::Guarded),
    );
    setup.wrapper_prefix = Some(vec!["env".into(), "CI=1".into()]);
    // A default folder becoming explicit already invalidates the answer on its own.
    let mut start = LaunchDraft::new(Some(1), "~".into(), None);
    start.edit_folder("/work".into());
    let (mut helm, cx) = launcher_on(cx, start);
    answer_history(&mut helm, cx, &history(vec![launched("/work", &setup)]));
    assert!(!draft(cx).folder_is_the_default());
    test_support::click(cx, GROK);
    let read = grok_read(&mut helm, cx);
    answer_read(&mut helm, cx, read, Some(false));
    let answer = "prompt-alternative-1";
    assert_eq!(name_of(cx, answer).as_deref(), Some("Launch without"));
    click_recent(cx, 0);
    assert!(draft(cx).agent.wrapper.contains("CI=1"));
    let at = test_support::center(cx, answer);
    cx.simulate_click(at, gpui::Modifiers::none());
    settle(cx);
    assert!(creates(&mut helm, cx).is_empty());
    test_support::click(cx, answer);
    let sent = creates(&mut helm, cx);
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0].body.as_ref().unwrap()["launch"]["wrapper_prefix"],
        serde_json::json!(["env", "CI=1"])
    );
}

/// Start Command at the same risk as the search result (R-MNKMN). With host
/// confirmation off, only the change of tab can stop an early launch.
#[gpui::test]
fn custom_search_waits_for_the_agent_tab(cx: &mut TestAppContext) {
    let mut start = super::launch_tests::command_draft();
    start.choose_command_yolo(true);
    let (mut helm, cx) = super::view_tests::permission_window(cx, start);
    assert_eq!(draft(cx).tab, Tab::Command);
    assert_eq!(draft(cx).command.effective_yolo(), Some(true));
    test_support::click(cx, "launcher-search-row");
    type_in(cx, "acme-code");
    keys(cx, "enter");
    assert_eq!(draft(cx).tab, Tab::Agent);
    assert_eq!(draft(cx).agent.permissions, Some(LaunchPermission::Yolo));
    let body = launch_after_presentation(&mut helm, cx);
    assert_eq!(body["launch"]["custom_agent"], "acme-code");
}

/// Search can leave a non-YOLO command for an equally safe agent. Neither
/// a harness nor a model pick can rely on the permission increase guard.
#[gpui::test]
fn search_waits_for_the_agent_tab_at_equal_risk(cx: &mut TestAppContext) {
    for query in ["harness:claude", "model:catalog-demo", "model:past-demo"] {
        let mut app = cx.new_app();
        let mut start = super::launch_tests::command_draft();
        start.edit_folder("/work".into());
        let (mut helm, cx) = launcher_on(&mut app, start);
        if query == "model:past-demo" {
            let past = chosen(LaunchHarness::Claude, Some("past-demo"), None, None);
            answer_history(&mut helm, cx, &history(vec![launched("/work", &past)]));
        } else {
            answer_catalog(
                &mut helm,
                cx,
                Some(serde_json::json!([
                    {"id":"catalog-demo", "harness":"claude", "efforts":[]}
                ])),
            );
        }
        assert_eq!(draft(cx).tab, Tab::Command);
        assert_eq!(draft(cx).command.effective_yolo(), Some(false));
        test_support::click(cx, "launcher-search-row");
        type_in(cx, query);
        keys(cx, "enter");
        assert_eq!(draft(cx).tab, Tab::Agent, "{query}");
        assert_eq!(
            LaunchHarness::Claude.request_permission(draft(cx).agent.permissions),
            Some(LaunchPermission::Guarded)
        );
        let body = launch_after_presentation(&mut helm, cx);
        assert_eq!(body["cwd"], "/work");
        assert_eq!(body["launch"]["harness"], "claude");
        if let Some(model) = query.strip_prefix("model:") {
            assert_eq!(body["launch"]["model"], model);
        }
    }
}

/// A model pick can raise permissions from a shell or a non-YOLO command, even with OpenCode
/// already selected behind Command. Both Enter and Launch must wait until YOLO appears.
/// The click matters because Enter in the newly emptied search box has its own presentation guard.
#[gpui::test]
fn a_model_pick_waits_for_yolo_to_be_shown(cx: &mut TestAppContext) {
    use super::search::Row;
    use LaunchHarness::{Bash, Claude, OpenCode};

    let catalog = serde_json::json!([
        {"id": "opencode/gpt-6-luna", "harness": OpenCode, "efforts": []},
    ]);
    let past = history(vec![launched(
        "/tmp",
        &chosen(OpenCode, Some("custom-x"), None, None),
    )]);
    // A shell leaves search open to every agent's models on the Agent tab.
    for (tab, previous) in [
        (Tab::Agent, Bash),
        (Tab::Command, Claude),
        (Tab::Command, OpenCode),
    ] {
        for (query, model) in [
            ("model:gpt-6-luna", "opencode/gpt-6-luna"),
            ("model:custom-x", "custom-x"),
        ] {
            let mut app = cx.new_app();
            let mut start = LaunchDraft::new(Some(1), "/tmp".into(), None);
            start.choose_harness(previous, None, None);
            if tab == Tab::Command {
                start.choose_tab(tab);
                start.edit_command("make watch".into());
                start.choose_command_yolo(false);
            }
            let mut hosts = fixture_hosts(&[0]);
            hosts.entries[0].value["yolo_without_asking"] = true.into();
            let (mut helm, cx) = launcher_with_hosts(&mut app, start, hosts);
            answer_history_and_catalog(&mut helm, cx, &past, &catalog);
            assert!(read(cx, |launcher, _, cx| launcher
                .chosen_host(cx)
                .unwrap()
                .yolo_without_asking));
            let before = draft(cx);
            assert_eq!(before.tab, tab);
            if tab == Tab::Command {
                assert_eq!(before.command.effective_yolo(), Some(false));
            }
            assert_eq!(before.agent.harness, Some(previous));
            assert!(search_focused(cx));
            type_in(cx, query);
            let results = read(cx, |launcher, _, cx| launcher.search_results(cx));
            assert!(matches!(
                &results.rows[results.default],
                Row::Model { id, harness: OpenCode, .. } | Row::HistoryModel { id, harness: OpenCode }
                    if id == model
            ));
            keys(cx, "enter");
            let picked = draft(cx);
            assert_eq!(picked.tab, Tab::Agent);
            assert_eq!(picked.agent.harness, Some(OpenCode));
            assert_eq!(picked.agent.model.as_deref(), Some(model));
            assert_eq!(picked.agent.permissions, Some(LaunchPermission::Yolo));
            assert!(search_focused(cx));
            assert_eq!(search_text(cx), "");

            // Keep both actions ahead of presentation. The helper then presents YOLO
            // and checks that a fresh click launches with those permissions.
            test_support::press(cx, "enter", false);
            test_support::release(cx, "enter");
            assert!(creates(&mut helm, cx).is_empty());
            super::view_tests::check_rapid_launch(&mut helm, cx, true, LaunchPermission::Yolo);
        }
    }
}

/// Specified: taking `name:fix-login` on Command keeps that tab and its typed `make watch` command while setting the
/// name. Why: naming is shared by both tabs and must not throw away the command being written ("search on the command
/// tab switches to the agent tab only for an agent choice", `e2e/tests/launcher-tabs.spec.ts` at `24bc0580`, its `name:`
/// half).
#[gpui::test]
fn a_name_row_on_the_command_tab_keeps_the_tab_and_its_command(cx: &mut TestAppContext) {
    let (_helm, cx) = new_launcher(cx);
    test_support::click(cx, "launcher-tabs-Command");
    assert_eq!(
        draft(cx).tab,
        Tab::Command,
        "the premise: Command is chosen"
    );
    click_in_body(cx, "launcher-command");
    type_in(cx, "make watch");
    test_support::click(cx, "launcher-search-row");
    assert!(search_focused(cx), "the premise: the search box has focus");
    type_in(cx, "name:fix-login");
    keys(cx, "enter");
    let chosen = draft(cx);
    assert_eq!(chosen.tab, Tab::Command);
    assert_eq!(chosen.name.value(), "fix-login");
    assert_eq!(chosen.command.command, "make watch");
}

/// Specified: words and Enter in one search box choose Codex, `gpt-5`, High, Default effort, High again, YOLO and
/// Guarded; each choice leaves the emptied box focused, and a final Enter sends one create carrying Codex, `gpt-5`,
/// High and Guarded. Why: separate picker tests do not prove that the whole keyboard path reaches the ordinary launch
/// with its choices intact ("composer word search drives a structured launch", `e2e/tests/composer-word-search.spec.ts`
/// at `24bc0580`).
#[gpui::test]
fn the_whole_keyboard_path_builds_a_launch_and_sends_it(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_launcher(cx);
    answer_catalog(
        &mut helm,
        cx,
        Some(
            serde_json::json!([{ "id": "gpt-5", "harness": "codex", "efforts": ["low", "high"] }]),
        ),
    );
    assert!(search_focused(cx), "the premise: search starts focused");
    type_in(cx, "codex");
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Codex));
    assert_eq!(search_text(cx), "");
    assert!(search_focused(cx), "after codex");

    type_in(cx, "gpt-5");
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.model.as_deref(), Some("gpt-5"));
    assert_eq!(search_text(cx), "");
    assert!(search_focused(cx), "after gpt-5");

    type_in(cx, "high");
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.effort, Some(LaunchEffort::High));
    assert_eq!(search_text(cx), "");
    assert!(search_focused(cx), "after high");

    type_in(cx, "effort:default");
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.effort, None);
    assert_eq!(search_text(cx), "");
    assert!(search_focused(cx), "after effort:default");

    type_in(cx, "high");
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.effort, Some(LaunchEffort::High));
    assert_eq!(search_text(cx), "");
    assert!(search_focused(cx), "after high again");

    type_in(cx, "perms:yolo");
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.permissions, Some(LaunchPermission::Yolo));
    assert_eq!(search_text(cx), "");
    assert!(search_focused(cx), "after perms:yolo");

    type_in(cx, "guarded");
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.permissions, Some(LaunchPermission::Guarded));
    assert_eq!(
        search_text(cx),
        "",
        "the premise: the launch Enter sees an empty box"
    );
    assert!(search_focused(cx), "after guarded");

    keys(cx, "enter");
    let sent = super::launch_tests::creates(&mut helm, cx);
    let [create] = &sent[..] else {
        panic!("one create, not {}", sent.len());
    };
    let launch = &create.body.as_ref().unwrap()["launch"];
    assert_eq!(launch["harness"], serde_json::json!("codex"));
    assert_eq!(launch["model"], serde_json::json!("gpt-5"));
    assert_eq!(launch["effort"], serde_json::json!("high"));
    assert_eq!(launch["permissions"], serde_json::json!("guarded"));
}

/// Enter on an empty box launches a complete draft, once; a query that offers nothing sends nothing; and a held Enter
/// right after taking a row, which empties the box, sends nothing either (R-9RDJC: "A held Enter never launches").
/// Why: the auto-repeat of the Enter that took a row would otherwise land on the emptied box and launch the setup
/// the user was still building.
#[gpui::test]
fn only_a_fresh_enter_on_an_empty_box_launches(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, super::launch_tests::command_draft());
    super::launch_tests::creates(&mut helm, cx);
    assert!(search_focused(cx), "the premise: focus starts in the box");
    type_in(cx, "host:nowhere");
    assert_eq!(
        name_of(cx, "launcher-search-message").as_deref(),
        Some("No host matches"),
        "the premise: the query offers nothing"
    );
    keys(cx, "enter");
    assert!(
        super::launch_tests::creates(&mut helm, cx).is_empty(),
        "a query that offers nothing sends nothing"
    );
    for _ in 0.."host:nowhere".len() {
        keys(cx, "backspace");
    }
    type_in(cx, "fix parser");
    keys(cx, "enter");
    assert_eq!(
        draft(cx).name.value(),
        "fix parser",
        "the premise: Enter took the row"
    );
    assert!(
        search_focused(cx) && search_text(cx).is_empty(),
        "the premise: the box has focus and is empty"
    );
    test_support::press(cx, "enter", true);
    assert!(
        super::launch_tests::creates(&mut helm, cx).is_empty(),
        "a held Enter sends nothing"
    );
    keys(cx, "enter");
    assert_eq!(
        super::launch_tests::creates(&mut helm, cx).len(),
        1,
        "a fresh Enter on the empty box launches"
    );
}

/// Custom taken from search moves focus on to its flags, as choosing it by hand does; every other row leaves focus in
/// the box. Why: Custom is useless without its flags, and the old launcher moved focus there the same way.
#[gpui::test]
fn custom_from_search_moves_focus_to_its_flags(cx: &mut TestAppContext) {
    let (_helm, cx) = new_launcher(cx);
    type_in(cx, "codex");
    keys(cx, "enter");
    type_in(cx, "perms:custom");
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.permissions, Some(LaunchPermission::Custom));
    settle(cx);
    assert!(
        read(cx, |launcher, window, cx| launcher
            .flags
            .focus_handle(cx)
            .is_focused(window)),
        "focus moved to the flags"
    );
}

/// A long title must never push the warning that Replace deletes the old session out of the header.
/// Check what the real text system paints in both modes, since a clipped explanation can still be
/// present in the accessible name. Only the drawn title may be shortened.
#[test]
fn a_long_title_leaves_the_mode_explanation_visible() {
    use super::view_tests::{painted_under, paints_words_whole, with_real_text_system};

    for (verb, explanation, separate_line) in [
        (
            "Replace",
            "start a new session, then delete the old one",
            "Start a new session, then delete the old one",
        ),
        (
            "Restart",
            "resume this session with different settings",
            "Resume this session with different settings",
        ),
    ] {
        with_real_text_system(|cx| {
            let mut source = super::draft_tests::session(codex(None, None, None));
            source.restart_offer = RestartOffer::Resume;
            source.title = "work in progress ".repeat(40) + "last";
            let draft = if verb == "Replace" {
                LaunchDraft::replace_with("missing", &source, Some(1))
            } else {
                LaunchDraft::restart_with("missing", &source, Some(1)).unwrap()
            };
            let (_helm, cx) = launcher_on(cx, draft);
            cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
            settle(cx);
            let id = "launcher-mode-summary";
            assert_eq!(
                name_of(cx, id),
                Some(format!("{verb} “{}” — {explanation}", source.title))
            );
            let lines = painted_under(cx, id);
            assert!(
                lines
                    .iter()
                    .any(|line| line.contains("work in progress") && line.contains('…')),
                "{lines:?}"
            );
            assert!(lines.iter().any(|line| line == separate_line), "{lines:?}");
            assert!(paints_words_whole(cx, id, separate_line), "{lines:?}");
        });
    }
}

/// Restart with refuses a row that would change what it holds, even one naming the current value, and says why above
/// the box in the old words; the box keeps its text and the draft is unchanged. Rows it does not hold still apply.
/// Why: R-THAT6: "search results and recent setups that set a held field never apply, even when they name its current
/// value".
#[gpui::test]
fn restart_with_refuses_a_held_field_and_says_why(cx: &mut TestAppContext) {
    let mut source = super::draft_tests::session(codex(None, None, None));
    source.restart_offer = RestartOffer::Resume;
    let restart = LaunchDraft::restart_with("missing", &source, Some(1)).unwrap();
    let (_helm, cx) = launcher_on(cx, restart);
    test_support::click(cx, "launcher-search-row");
    assert!(search_focused(cx), "the premise: the click focused the box");
    let before = draft(cx);
    type_in(cx, "codex");
    keys(cx, "enter");
    assert_eq!(
        name_of(cx, "launcher-search-refusal").as_deref(),
        Some("You can't change the agent type during a restart.")
    );
    assert_eq!(draft(cx), before, "nothing changed");
    assert_eq!(search_text(cx), "codex", "the box keeps its text");
    assert!(
        !results_shown(cx),
        "the results close, so they cannot cover the reason"
    );
    keys(cx, "backspace backspace backspace backspace backspace");
    type_in(cx, "folder:/elsewhere");
    keys(cx, "enter");
    assert_eq!(
        name_of(cx, "launcher-search-refusal").as_deref(),
        Some("You can't change the destination during a restart.")
    );
    for _ in 0.."folder:/elsewhere".len() {
        keys(cx, "backspace");
    }
    type_in(cx, "name:x");
    keys(cx, "enter");
    assert_eq!(
        name_of(cx, "launcher-search-refusal").as_deref(),
        Some("You can't change the session name during a restart.")
    );
    for _ in 0.."name:x".len() {
        keys(cx, "backspace");
    }
    assert_eq!(
        name_of(cx, "launcher-search-refusal"),
        None,
        "typing takes the refusal away"
    );
    type_in(cx, "yolo");
    keys(cx, "enter");
    assert_eq!(
        draft(cx).agent.permissions,
        Some(LaunchPermission::Yolo),
        "a permission is not held"
    );
}

/// Clone and Replace with start focus in the search box too; only Restart with starts on Cancel. Why: R-E3V4R, "New,
/// Clone and Replace with open in the command field, Restart with on Cancel", and the old Clone and Replace with tests
/// typed into search first.
#[gpui::test]
fn clone_and_replace_with_start_focus_in_the_search_box(cx: &mut TestAppContext) {
    let source = super::draft_tests::session(codex(None, None, None));
    for opened in [
        LaunchDraft::clone_of(&source, Some(1)),
        LaunchDraft::replace_with("a", &source, Some(1)),
    ] {
        let (_helm, cx) = launcher_on(cx, opened);
        assert!(search_focused(cx), "focus starts in the search box");
    }
}

/// The example in the empty header uses a short query that still selects its host. A full SSH login and domain
/// would consume space meant for the other examples.
#[gpui::test]
fn the_command_field_shows_a_searchable_short_host_example(cx: &mut TestAppContext) {
    let mut hosts = fixture_hosts(&[0, 1]);
    let host = &mut hosts.entries[1].value;
    host["name"] = serde_json::json!("deploy@buildbox.example.invalid");
    host["alias"] = serde_json::Value::Null;
    host["destination"] = host["name"].clone();
    let (_helm, cx) = launcher_with_hosts(cx, LaunchDraft::new(Some(1), "~".into(), None), hosts);
    assert!(
        crate::session_list::tests::painted(&test_support::frame(cx))
            .iter()
            .any(|text| text == "host:buildbox"),
        "the header offers the actual host's short name"
    );
    assert!(search_focused(cx), "typing goes to the command editor");
    type_in(cx, "host:buildbox");
    assert!(
        option_name(cx, 0).is_some_and(|name| name.contains("deploy@buildbox.example.invalid")),
        "the displayed example matched the host"
    );
    keys(cx, "enter");
    assert_eq!(draft(cx).host, Some(2));
}

/// An accidental launch can use either route, depending on whether it ran before
/// or after the provider pick changed the destination.
fn assert_no_launch(helm: &mut farhelm_helm_client::fake::FakeHelm, cx: &mut VisualTestContext) {
    let sent = super::environment_launch_tests::answer_except(helm, cx, |command| {
        matches!(
            command.path.as_str(),
            "/api/sessions" | "/api/environment-sessions"
        )
    });
    assert!(sent.is_empty(), "unexpected launch: {sent:?}");
}

/// Picking a provider from search must enter the same environment as the Host menu.
/// The next word belongs in the cleared search field, without starting the session.
#[gpui::test]
fn host_search_picks_a_new_environment(cx: &mut TestAppContext) {
    let (mut helm, cx) = super::environment_launch_tests::window_with(
        cx,
        super::launch_tests::command_draft(),
        fixture_hosts(&[0]),
        super::environment_launch_tests::plain_preferences(),
    );
    // Finish the initial reads with a runnable command so a stray Enter could launch it.
    assert_no_launch(&mut helm, cx);
    assert!(search_focused(cx));
    type_in(cx, "host:container");
    assert_eq!(
        option_name(cx, 0).as_deref(),
        Some("New container · experimental")
    );
    keys(cx, "enter");
    assert_eq!(
        draft(cx).target,
        Some(super::environment_tests::container("web", 1))
    );
    assert!(search_text(cx).is_empty());
    assert!(search_focused(cx));
    assert!(!results_shown(cx));
    assert_no_launch(&mut helm, cx);
}

/// Losing the last host withdraws the Host menu's environment offers too. A click
/// on the previous frame must preserve the query and explain why it did nothing.
#[gpui::test]
fn a_withdrawn_environment_preserves_the_query(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_launcher(cx);
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    settle(cx);
    assert!(search_focused(cx));
    type_in(cx, "host:sandbox");
    assert!(option_name(cx, 0).is_some_and(|name| name.starts_with("New sandbox")));
    let row = search_option(cx, 0);
    let at = test_support::center(cx, row);
    cx.update(|window, cx| {
        withdraw_presented_choice::<HostView>("1", cx);
        test_support::click_before_redraw(at, window, cx);
    });
    settle(cx);
    assert_stale_choice(cx, "host:sandbox");
    assert!(draft(cx).target.is_none());
    assert_no_launch(&mut helm, cx);
}

/// Replace holds the host even when the proposed destination would be new.
#[gpui::test]
fn replace_refuses_a_new_environment_from_search(cx: &mut TestAppContext) {
    let source = super::draft_tests::session(codex(None, None, None));
    let (_helm, cx) = launcher_on(cx, LaunchDraft::replace_with("a", &source, Some(1)));
    assert!(search_focused(cx));
    type_in(cx, "host:sandbox");
    keys(cx, "enter");
    assert_eq!(
        name_of(cx, "launcher-search-refusal").as_deref(),
        Some("You can't change the host during a replace.")
    );
    assert!(draft(cx).target.is_none());
}

/// A host result can be withdrawn between paint and click. In a narrow launcher the old popover must close so the
/// inline warning is visible, with the query and destination still intact.
#[gpui::test]
fn clicking_a_withdrawn_host_result_preserves_the_query(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_with_hosts(
        cx,
        LaunchDraft::new(Some(1), "~".into(), None),
        fixture_hosts(&[0, 1]),
    );
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    settle(cx);
    assert!(search_focused(cx));
    type_in(cx, "host:host2");
    assert!(option_name(cx, 0).is_some_and(|name| name.contains("host2")));
    let row = search_option(cx, 0);
    let at = test_support::center(cx, row);
    cx.update(|window, cx| {
        withdraw_presented_choice::<HostView>("2", cx);
        test_support::click_before_redraw(at, window, cx);
    });
    settle(cx);
    assert_stale_choice(cx, "host:host2");
    assert_eq!(draft(cx).host, Some(1));
    assert!(creates(&mut helm, cx).is_empty());
}

/// A drawn result can lose its registration before the click. Confirmed deletion should tell the user that
/// the registration is gone, while leaving the query ready to choose a replacement.
#[gpui::test]
fn clicking_a_withdrawn_custom_registration_explains_deletion(cx: &mut TestAppContext) {
    assert_withdrawn_custom_registration(cx, farhelm_proto::ui_channel::Availability::Available);
}

/// A failed catalog read that has no entry to retain needs its own explanation, even from an old search row.
#[gpui::test]
fn clicking_a_withdrawn_custom_registration_explains_the_failed_read(cx: &mut TestAppContext) {
    assert_withdrawn_custom_registration(
        cx,
        farhelm_proto::ui_channel::Availability::Unavailable {
            error: "The registration list could not be opened".into(),
        },
    );
}

/// Click the last rendered result after changing what the live result lookup sees.
fn assert_withdrawn_custom_registration(
    cx: &mut TestAppContext,
    availability: farhelm_proto::ui_channel::Availability,
) {
    use farhelm_helm_client::collections::decode_changes;
    use farhelm_proto::custom_agents::CustomAgent;
    use farhelm_proto::ui_channel::{
        Availability, Collection, CollectionChanges, CollectionState, KeyedEntry,
    };

    let agent = super::view_tests::acme_agent();
    let (mut helm, cx) = super::view_tests::launcher_over(
        cx,
        LaunchDraft::new(Some(1), "~".into(), None),
        vec![
            fixture_hosts(&[0]),
            CollectionState {
                collection: Collection::CustomAgents,
                meta: test_support::meta(&[&agent.id]),
                entries: vec![KeyedEntry {
                    key: agent.id.clone(),
                    value: serde_json::to_value(&agent).unwrap(),
                }],
            },
        ],
    );
    assert!(search_focused(cx));
    type_in(cx, &agent.id);
    let row = search_option(cx, 0);
    assert!(name_of(cx, row).is_some_and(|name| name.starts_with("Acme Code")));
    let at = test_support::center(cx, row);
    let before = draft(cx);
    cx.update(|window, cx| {
        withdraw_presented_choice::<CustomAgent>(&agent.id, cx);
        let store = crate::session::current_store(cx).unwrap();
        // A failure after a successful withdrawal retains the now-empty list. Apply both events between
        // frames so the user can still press the entry from the previous successful read.
        if matches!(availability, Availability::Unavailable { .. }) {
            let changes = decode_changes(CollectionChanges {
                collection: Collection::CustomAgents,
                meta: super::view_tests::empty_custom_catalog(availability.clone()).meta,
                upsert: Vec::new(),
                remove: Vec::new(),
            })
            .unwrap();
            store.update(cx, |store, cx| store.apply(&changes, cx));
        }
        let collections = store.read(cx).collections();
        assert!(collections.get::<CustomAgent>(&agent.id).is_none());
        assert_eq!(
            collections
                .meta(Collection::CustomAgents)
                .unwrap()
                .availability,
            availability
        );
        test_support::click_before_redraw(at, window, cx);
    });
    settle(cx);
    let reason = match availability {
        Availability::Available => "That custom agent is no longer registered",
        Availability::Unavailable { .. } => {
            "Couldn't load custom agents. The registration list could not be opened"
        }
    };
    assert_eq!(
        name_of(cx, "launcher-search-refusal").as_deref(),
        Some(reason)
    );
    assert_eq!(search_text(cx), agent.id);
    assert!(search_focused(cx));
    assert!(!results_shown(cx), "the results cannot cover the warning");
    let after = draft(cx);
    assert_eq!(after.agent.harness, before.agent.harness);
    assert_eq!(after.agent.custom_agent, before.agent.custom_agent);
    assert!(creates(&mut helm, cx).is_empty());
}

/// Replace with keeps its host fixed. Even if the user has scrolled the form down, taking a host result must explain
/// that refusal at the command field and leave the launch action reachable.
#[gpui::test]
fn replace_with_refuses_a_host_row(cx: &mut TestAppContext) {
    let source = super::draft_tests::session(codex(None, None, None));
    let (_helm, cx) = launcher_with_hosts(
        cx,
        LaunchDraft::replace_with("a", &source, Some(1)),
        fixture_hosts(&[0, 1]),
    );
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    settle(cx);
    let top = test_support::bounds(cx, "launcher-folder-row").top();
    super::browse_tests::scroll_body(cx, -4000.);
    assert!(
        test_support::bounds(cx, "launcher-folder-row").top() < top,
        "the premise: the form scrolled down separately from the field"
    );
    assert!(search_focused(cx), "the command editor still has focus");
    type_in(cx, "host:host2");
    keys(cx, "enter");
    assert_eq!(
        name_of(cx, "launcher-search-refusal").as_deref(),
        Some("You can't change the host during a replace.")
    );
    assert_eq!(draft(cx).host, Some(1), "the host stays");
    let nodes = test_support::frame(cx);
    for id in ["launcher-search-refusal", "launcher-launch"] {
        let node = nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .expect("the command refusal and launch action are both drawn");
        assert_eq!(node.visible_bounds, node.bounds, "{id} stays in view");
    }
}

// ---- Templates -------------------------------------------------------------------------------------------------------

/// The templates collection as the helm sends it: `partial` sets only a folder, `go` is a command launch of `true`,
/// and `nowhere` names a host no install has; with `unavailable`, marked unavailable with the helm's words for why.
fn templates_state(unavailable: Option<&str>) -> farhelm_proto::ui_channel::CollectionState {
    use farhelm_proto::launcher::{
        LaunchTemplate, LauncherKind, TemplateDestination, TemplateFields,
    };
    use farhelm_proto::ui_channel::{Availability, Collection, CollectionState, KeyedEntry};
    let all = [
        LaunchTemplate {
            name: "partial".into(),
            fields: TemplateFields {
                destination: Some(TemplateDestination::Folder("/srv/partial".into())),
                ..TemplateFields::default()
            },
        },
        LaunchTemplate {
            name: "go".into(),
            fields: TemplateFields {
                kind: Some(LauncherKind::Command),
                command: Some("true".into()),
                yolo: Some(false),
                ..TemplateFields::default()
            },
        },
        LaunchTemplate {
            name: "nowhere".into(),
            fields: TemplateFields {
                host: Some("no-such-install".into()),
                ..TemplateFields::default()
            },
        },
        LaunchTemplate {
            name: "reset-codex".into(),
            fields: TemplateFields {
                agent: Some(LaunchHarness::Codex),
                permissions: Some(None),
                ..TemplateFields::default()
            },
        },
        LaunchTemplate {
            name: "reset-goose".into(),
            fields: TemplateFields {
                agent: Some(LaunchHarness::Goose),
                permissions: Some(None),
                ..TemplateFields::default()
            },
        },
        // An agent and nothing about permissions: applied over an explicit Guarded, it escalates.
        LaunchTemplate {
            name: "to-opencode".into(),
            fields: TemplateFields {
                agent: Some(LaunchHarness::OpenCode),
                ..TemplateFields::default()
            },
        },
    ];
    let mut meta = test_support::meta(&[
        "partial",
        "go",
        "nowhere",
        "reset-codex",
        "reset-goose",
        "to-opencode",
    ]);
    if let Some(error) = unavailable {
        meta.availability = Availability::Unavailable {
            error: error.into(),
        };
    }
    CollectionState {
        collection: Collection::Templates,
        meta,
        entries: all
            .iter()
            .map(|template| KeyedEntry {
                key: template.name.clone(),
                value: serde_json::to_value(template).unwrap(),
            })
            .collect(),
    }
}

/// New on host1 at `~` in the real main view over the fake helm, whose first snapshot carries [`templates_state`].
fn new_launcher_with_templates<'a>(
    cx: &'a mut TestAppContext,
    unavailable: Option<&str>,
) -> (
    farhelm_helm_client::fake::FakeHelm,
    &'a mut VisualTestContext,
) {
    launcher_with_templates_on(cx, unavailable, LaunchDraft::new(Some(1), "~".into(), None))
}

/// [`new_launcher_with_templates`] with the launcher opened on `draft` instead of New's bare draft.
fn launcher_with_templates_on<'a>(
    cx: &'a mut TestAppContext,
    unavailable: Option<&str>,
    draft: LaunchDraft,
) -> (
    farhelm_helm_client::fake::FakeHelm,
    &'a mut VisualTestContext,
) {
    launcher_with_these_templates(cx, templates_state(unavailable), draft)
}

/// [`launcher_with_templates_on`] with the templates collection `templates` in place of the shared set, for a test that
/// needs templates of its own.
pub(super) fn launcher_with_these_templates(
    cx: &mut TestAppContext,
    templates: farhelm_proto::ui_channel::CollectionState,
    draft: LaunchDraft,
) -> (farhelm_helm_client::fake::FakeHelm, &mut VisualTestContext) {
    let (mut helm, _connection) = crate::test_support::started(cx);
    helm.connect(vec![
        crate::session_list::tests::listing(&["a"], &[crate::session_list::tests::session("a")]),
        fixture_hosts(&[0]),
        crate::session_list::tests::preferences(&[], None),
        templates,
    ]);
    cx.run_until_parked();
    let (_, window) = test_support::open_view(cx, crate::main_view::MainView::new);
    window.update(|window, cx| {
        let mark = crate::focus::Mark::take(cx);
        assert!(
            super::view::open(draft, &mark, window, cx).is_some(),
            "the launcher opened"
        );
    });
    settle(window);
    (helm, window)
}

/// R-5D77E: "`tl:name` in launcher search offers templates by name; accepting one applies it", and (R-GV6GH) applying
/// keeps the launch kind unless the template sets one. Taking the row is the keyboard path to a template's edits, so it
/// must make them exactly as applying elsewhere does. Specified: with New open and its catalog read, `tl:partial`
/// offers "Template: partial", and Enter puts its folder in the draft, keeps the Agent tab and empties the box; `tl:go`
/// and Enter then switch to the Command tab with the command `true`, the template's own launch kind.
#[gpui::test]
fn a_tl_row_applies_its_template_and_keeps_the_launch_kind(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_launcher_with_templates(cx, None);
    answer_catalog(&mut helm, cx, Some(serde_json::json!([])));
    type_in(cx, "tl:partial");
    assert_eq!(option_name(cx, 0).as_deref(), Some("Template: partial"));
    keys(cx, "enter");
    let applied = draft(cx);
    assert_eq!(applied.folder.value(), "/srv/partial", "the folder applied");
    assert_eq!(applied.tab, Tab::Agent, "the launch kind kept");
    assert_eq!(search_text(cx), "", "the box is emptied");

    type_in(cx, "tl:go");
    keys(cx, "enter");
    let applied = draft(cx);
    assert_eq!(applied.tab, Tab::Command, "the template's launch kind");
    assert_eq!(applied.command.command, "true");
}

/// The launcher with two templates, `bench-acp` choosing the experimental Antigravity (Farhelm) and `bench-codex`
/// choosing Codex, listed in that order, and `tl:bench` typed so the experimental one is the first result and the
/// ordinary one the second. Removing `bench-acp` then shifts `bench-codex` into the slot it held, which is the live
/// update the two tests below need: before results were keyed by their choice (R-SAMRN), that shift handed the removed
/// row's hover, tooltip and pending press to its replacement.
fn shifted_template_fixture(
    cx: &mut TestAppContext,
) -> (farhelm_helm_client::fake::FakeHelm, &mut VisualTestContext) {
    let (helm, cx) = launcher_with_these_templates(
        cx,
        templates_choosing(&[
            ("bench-acp", LaunchHarness::AntigravityAcp),
            ("bench-codex", LaunchHarness::Codex),
        ]),
        LaunchDraft::new(Some(1), "~".into(), None),
    );
    assert!(
        search_focused(cx),
        "the premise: the search field has focus"
    );
    type_in(cx, "tl:bench");
    assert!(
        option_name(cx, 0).is_some_and(|name| name.contains("bench-acp"))
            && option_name(cx, 1).is_some_and(|name| name.contains("bench-codex")),
        "the premise: the experimental template leads the results"
    );
    (helm, cx)
}

/// After the removal and its redraw, `at` lies on `bench-codex`, now the first result: the premise that the pointer did
/// not move off the slot while the row under it changed.
fn assert_replacement_under(cx: &mut VisualTestContext, at: gpui::Point<gpui::Pixels>) {
    assert!(
        option_name(cx, 0).is_some_and(|name| name.contains("bench-codex")),
        "the premise: the ordinary template moved into the first slot"
    );
    let row = search_option(cx, 0);
    assert!(
        test_support::bounds(cx, row).contains(&at),
        "the premise: the pointer rests on the replacement"
    );
}

/// A template removed from under a resting pointer takes its tooltip with it. Why this matters: the Experimental
/// badge's hover help warns about one template, and when a live update slid an ordinary template into the removed
/// one's slot, a slot-keyed row kept the warning up over the ordinary template until the pointer left (the
/// stationary-pointer case of the triage outcome behind R-SAMRN and R-KYSGE).
///
/// Specified: with the pointer resting on `bench-acp` until its help shows the Experimental hint, removing that
/// template while the pointer stays put leaves no tooltip carrying the hint, both right after the redraw and after
/// another full hover delay.
#[gpui::test]
fn a_removed_templates_tooltip_does_not_stay_over_its_replacement(cx: &mut TestAppContext) {
    let (_helm, cx) = shifted_template_fixture(cx);
    let removed = search_option(cx, 0);
    let at = test_support::center(cx, removed);
    cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
    test_support::advance(cx, layers::HOVER_DELAY);
    let shown = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| layers::shown_tooltip(window, cx))
            .map(|shown| shown.text.to_string())
    };
    assert!(
        shown(cx).is_some_and(|help| help.ends_with(super::words::EXPERIMENTAL_HINT)),
        "the premise: the experimental template's help is showing: {:?}",
        shown(cx)
    );

    cx.update(|_, cx| withdraw_presented_choice::<LaunchTemplate>("bench-acp", cx));
    settle(cx);
    test_support::show_next_frame(cx);
    assert_replacement_under(cx, at);
    let warns = |help: &Option<String>| {
        help.as_deref()
            .is_some_and(|help| help.contains(super::words::EXPERIMENTAL_HINT))
    };
    let after = shown(cx);
    assert!(
        !warns(&after),
        "the removed row's warning left with it: {after:?}"
    );
    test_support::advance(cx, layers::HOVER_DELAY);
    let later = shown(cx);
    assert!(
        !warns(&later),
        "the replacement never shows the warning: {later:?}"
    );
}

/// A press whose template is removed and redrawn before the release does nothing. Why this matters: the release
/// landed on whatever row had slid into the slot, so a slot-keyed row applied a template the user never pressed
/// (R-2J825, R-G9KB0). The maintainer settled on 2026-12-13 that such a press is dropped silently: no template is
/// applied and the query stays, while a click on a row that vanished before any redraw still gets the stale-choice
/// refusal (R-WHFSN; `clicking_a_withdrawn_template_warns_in_both_lists`).
///
/// Specified: press on `bench-acp`, remove it and redraw with the button still down, release at the same point; the
/// draft's agent is unchanged, the query still reads `tl:bench`, no refusal is shown and nothing is launched.
#[gpui::test]
fn a_press_whose_template_is_removed_before_release_applies_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx) = shifted_template_fixture(cx);
    let pressed = search_option(cx, 0);
    let at = test_support::center(cx, pressed);
    let before = draft(cx).agent.harness;
    let [down, up] = test_support::click_at(at);
    cx.update(|window, cx| {
        window.dispatch_event(down, cx);
    });
    cx.update(|_, cx| withdraw_presented_choice::<LaunchTemplate>("bench-acp", cx));
    settle(cx);
    test_support::show_next_frame(cx);
    assert_replacement_under(cx, at);

    cx.update(|window, cx| {
        window.dispatch_event(up, cx);
    });
    settle(cx);
    assert_eq!(
        draft(cx).agent.harness,
        before,
        "neither the removed template nor its replacement was applied"
    );
    assert_eq!(search_text(cx), "tl:bench", "the query stays");
    assert_eq!(
        name_of(cx, "launcher-search-refusal"),
        None,
        "a press across a redraw is dropped silently"
    );
    assert!(creates(&mut helm, cx).is_empty());
}

/// A template may be called `heading`. Its row is named after it, and the section's title sits in the same list, so the
/// title must have an id no template name can produce: two elements with one id stop a debug build that has assistive
/// technology attached (R-VZ0AB), and leave it unclear which of them a press or a reading is about.
///
/// Specified: with only a template `heading`, its row and the "Templates" title are drawn once each under different
/// ids, and a click on the row applies the template.
#[gpui::test]
fn a_template_named_heading_does_not_share_the_section_titles_id(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_with_these_templates(
        cx,
        templates_choosing(&[("heading", LaunchHarness::Codex)]),
        LaunchDraft::new(Some(1), "~".into(), None),
    );
    answer_catalog(&mut helm, cx, Some(serde_json::json!([])));
    let nodes = test_support::frame(cx);
    let drawn = |id: &str| {
        nodes
            .iter()
            .filter(|node| node.element_id.as_deref() == Some(id))
            .count()
    };
    assert_eq!(drawn("launcher-templates-heading"), 1, "the section title");
    assert_eq!(drawn("launcher-template-heading"), 1, "the template's row");
    assert_eq!(
        name_of(cx, "launcher-template-heading").as_deref(),
        Some("Template: heading")
    );
    assert_eq!(draft(cx).agent.harness, None, "the premise: no agent yet");
    test_support::click(cx, "launcher-template-heading");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Codex));
}

/// The matched letters' underlines inside the row drawn as `id`, in the color they were painted, with its opacity. An
/// underline takes its text's color, and the driver's record of a frame has no colors, so this is how a test reads the
/// ink of a result's title. The other text of a row is never underlined, so its ink cannot be read here.
fn match_inks(cx: &mut VisualTestContext, id: &'static str) -> Vec<gpui::Hsla> {
    let row = test_support::bounds(cx, id);
    cx.update(|window, _| {
        let row = row.scale(window.scale_factor());
        window
            .painted_underlines()
            .into_iter()
            .filter(|line| row.contains(&line.bounds.center()))
            .map(|line| line.color)
            .collect()
    })
}

/// A highlighted result is as readable when it cannot be used as when it can. Why: an unavailable row is dimmed as a
/// whole, and on the accent fill that brought the words and the fill so close together that someone going through the
/// results with the arrow keys could not read which one they were on.
///
/// Specified, in the wide layout during a Restart with, whose agent type is fixed: the highlighted, refused `Codex`
/// result paints the accent fill and its matched words at full strength, in the ink for that fill, and shows no Enter
/// cap, since Enter does not take it. A refused result beside it that is not highlighted stays dimmed in the resting
/// ink.
///
/// NOTE: The row's mark and second line take the highlight's inks as well, but this window paints no glyphs, so no
/// test here can see their colors.
#[gpui::test]
fn a_highlighted_refused_result_is_drawn_at_full_strength(cx: &mut TestAppContext) {
    let mut source = super::draft_tests::session(codex(None, None, None));
    source.restart_offer = RestartOffer::Resume;
    let restart = LaunchDraft::restart_with("missing", &source, Some(1)).unwrap();
    let (_helm, cx) = launcher_on(cx, restart);
    assert!(
        test_support::drawn(cx, "launcher-command-pane"),
        "the premise: the wide layout"
    );
    test_support::click(cx, "launcher-search-row");
    assert!(search_focused(cx), "the premise: the click focused the box");
    type_in(cx, "harness:co");
    let highlighted = search_option(cx, 0);
    let other = search_option(cx, 1);
    assert_eq!(selected_state(cx, highlighted), Some(true));
    assert_eq!(selected_state(cx, other), Some(false));
    assert!(
        test_support::frame(cx)
            .iter()
            .filter(|node| node
                .element_id
                .as_deref()
                .is_some_and(|id| id == highlighted || id == other))
            .all(|node| !node.flags.click),
        "the premise: both results are refused"
    );
    let (fill, on_fill, resting) = cx.update(|_, cx| {
        let palette = crate::theme::palette(cx);
        (
            crate::theme::color(palette.accent_fill),
            crate::theme::color(palette.on_fill),
            crate::theme::color(palette.fg_0),
        )
    });
    assert_ne!(on_fill, resting, "the premise: the two inks differ");
    let bounds = test_support::bounds(cx, highlighted);
    let filled = cx.update(|window, _| {
        let bounds = bounds.scale(window.scale_factor());
        test_support::painted_boxes(window)
            .iter()
            .any(|painted| painted.bounds == bounds && painted.fill == Some(fill.into()))
    });
    assert!(filled, "the highlighted result's fill is undimmed");
    let inks = match_inks(cx, highlighted);
    assert!(
        !inks.is_empty() && inks.iter().all(|ink| *ink == on_fill),
        "the highlighted result's words: {inks:?}, not {on_fill:?}"
    );
    let inks = match_inks(cx, other);
    assert!(
        !inks.is_empty()
            && inks
                .iter()
                .all(|ink| ink.alpha(1.) == resting && ink.a < resting.a),
        "the other result's words: {inks:?}, not a dimmed {resting:?}"
    );
    assert!(
        !super::view_tests::painted_under(cx, highlighted)
            .iter()
            .any(|text| text == "⏎"),
        "a refused result offers no Enter"
    );
}

/// With and without a query, clicking a template from a catalog frame that has since changed keeps the draft intact.
/// The template would edit the folder if the handler accidentally used the withdrawn row.
#[gpui::test]
fn clicking_a_withdrawn_template_warns_in_both_lists(cx: &mut TestAppContext) {
    for (query, id) in [
        ("tl:partial", None),
        ("", Some("launcher-template-partial")),
    ] {
        let (mut helm, cx) = new_launcher_with_templates(cx, None);
        if !query.is_empty() {
            assert!(search_focused(cx));
            type_in(cx, query);
        }
        // A typed result's id names its choice, so the typed list's only row is found by position.
        let id = id.unwrap_or_else(|| search_option(cx, 0));
        assert_eq!(name_of(cx, id).as_deref(), Some("Template: partial"));
        let at = test_support::center(cx, id);
        cx.update(|window, cx| {
            withdraw_presented_choice::<LaunchTemplate>("partial", cx);
            test_support::click_before_redraw(at, window, cx);
        });
        settle(cx);
        assert_stale_choice(cx, query);
        assert_eq!(draft(cx).folder.value(), "~");
        assert!(creates(&mut helm, cx).is_empty());
    }
}

/// A disabled row's help and the refusal shown on Enter have to give the same remedy.
const SAVING_TEMPLATE: &str = "Finish or cancel saving the template before applying one.";

/// Save as template shows a captured draft. A click on a visible template must explain
/// why the row is unavailable without moving focus away from the name being entered.
#[gpui::test]
fn a_template_click_leaves_the_save_panel_and_draft_untouched(cx: &mut TestAppContext) {
    let mut launch = LaunchDraft::new(Some(1), "~".into(), None);
    launch.choose_harness(LaunchHarness::Codex, None, None);
    let (mut helm, cx) = launcher_with_templates_on(cx, None, launch);
    answer_catalog(&mut helm, cx, Some(serde_json::json!([])));
    test_support::click(cx, "launcher-save-template");
    let name_field = test_support::bounds(cx, "save-template-name");
    let name_has_focus = |cx: &mut VisualTestContext| {
        test_support::frame(cx)
            .iter()
            .any(|node| node.flags.focused && name_field.contains(&node.bounds.center()))
    };
    assert!(name_has_focus(cx));
    assert_eq!(
        name_of(cx, "launcher-template-partial").as_deref(),
        Some("Template: partial")
    );
    let before = draft(cx);
    test_support::click(cx, "launcher-template-partial");
    assert_eq!(
        cx.update(|window, cx| layers::shown_tooltip(window, cx))
            .map(|help| help.text.to_string())
            .as_deref(),
        Some(SAVING_TEMPLATE)
    );
    assert!(read(cx, |launcher, _, _| launcher.save_panel_open()));
    assert_eq!(draft(cx), before);
    assert!(name_has_focus(cx));
}

/// Both lists have a keyboard path to a disabled template. The user needs its reason
/// without hovering, and Cancel must remove that reason as soon as the row works again.
#[gpui::test]
fn enter_explains_unavailable_templates_until_save_is_canceled(cx: &mut TestAppContext) {
    for query in ["", "tl:partial"] {
        let mut app = cx.new_app();
        let (mut helm, cx) = new_launcher_with_templates(&mut app, None);
        answer_catalog(&mut helm, cx, Some(serde_json::json!([])));
        cx.simulate_accessibility_activation();
        test_support::redraw(cx);
        test_support::click(cx, "launcher-save-template");
        assert!(read(cx, |launcher, _, _| launcher.save_panel_open()));
        let before = draft(cx);
        test_support::click(cx, "launcher-search-box");
        assert!(search_focused(cx));
        let id = if query.is_empty() {
            keys(cx, "down");
            "launcher-template-partial"
        } else {
            type_in(cx, query);
            search_option(cx, 0)
        };
        let nodes = test_support::frame(cx);
        let row = nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .unwrap();
        assert_eq!(row.label.as_deref(), Some("Template: partial"));
        assert_eq!(row.selected, Some(true));
        assert!(row.disabled && !row.flags.click);
        let tree = test_support::accessibility_tree(cx);
        let spoken = tree.iter().find(|node| node["element_id"] == id).unwrap();
        assert_eq!(spoken["aria"]["description"], SAVING_TEMPLATE);
        assert_eq!(recent_help(cx, id).as_deref(), Some(SAVING_TEMPLATE));
        assert!(search_focused(cx));
        keys(cx, "enter");
        assert_eq!(
            name_of(cx, "launcher-search-refusal").as_deref(),
            Some(SAVING_TEMPLATE)
        );
        assert!(!results_shown(cx));
        assert_eq!(search_text(cx), query);
        assert_eq!(draft(cx), before);
        assert!(read(cx, |launcher, _, _| launcher.save_panel_open()));

        click_in_body(cx, "save-template-cancel");
        assert!(!read(cx, |launcher, _, _| launcher.save_panel_open()));
        assert_eq!(name_of(cx, "launcher-search-refusal"), None);
        assert_eq!(draft(cx), before);
    }
}

/// A withdrawn choice still cannot apply after the panel closes. Keep that warning
/// distinct from the temporary refusal for a template that's still in the list.
#[gpui::test]
fn closing_save_keeps_a_withdrawn_template_warning(cx: &mut TestAppContext) {
    for query in ["", "tl:partial"] {
        let mut app = cx.new_app();
        let (_helm, cx) = new_launcher_with_templates(&mut app, None);
        test_support::click(cx, "launcher-save-template");
        assert!(read(cx, |launcher, _, _| launcher.save_panel_open()));
        test_support::click(cx, "launcher-search-box");
        assert!(search_focused(cx));
        let id = if query.is_empty() {
            "launcher-template-partial"
        } else {
            type_in(cx, query);
            search_option(cx, 0)
        };
        // Down wraps the single result to itself, making it an explicit pick.
        keys(cx, "down");
        assert_eq!(selected_state(cx, id), Some(true));
        cx.update(|_, cx| withdraw_presented_choice::<LaunchTemplate>("partial", cx));
        settle(cx);
        assert_eq!(name_of(cx, id), None);
        keys(cx, "enter");
        assert_stale_choice(cx, query);
        keys(cx, "escape");
        assert!(!read(cx, |launcher, _, _| launcher.save_panel_open()));
        assert_stale_choice(cx, query);
    }
}

/// Clearing the keyboard highlight uses one Escape press. Its repeats must leave the editable launcher open.
#[gpui::test]
fn a_held_escape_clears_the_template_highlight_without_closing_the_launcher(
    cx: &mut TestAppContext,
) {
    let (_helm, cx) = new_launcher_with_templates(cx, None);
    assert!(search_focused(cx));
    keys(cx, "down");
    assert_eq!(selected_state(cx, "launcher-template-partial"), Some(true));
    test_support::press(cx, "escape", false);
    assert_eq!(selected_state(cx, "launcher-template-partial"), Some(false));
    test_support::press(cx, "escape", true);
    assert!(test_support::any_open(cx));
    assert!(search_focused(cx));
    test_support::press(cx, "escape", false);
    assert!(
        !test_support::any_open(cx),
        "a fresh Escape can still close it"
    );
}

/// Inline results have no separate layer, so closing them must fence held Escape just like a popover does.
#[gpui::test]
fn a_held_escape_closes_inline_results_without_discarding_the_launcher(cx: &mut TestAppContext) {
    let (_helm, cx) = new_launcher_with_templates(cx, None);
    assert!(search_focused(cx));
    type_in(cx, "tl:partial");
    assert!(results_shown(cx));
    let before = draft(cx);

    test_support::press(cx, "escape", false);
    assert!(!results_shown(cx));
    test_support::press(cx, "escape", true);
    assert!(test_support::any_open(cx));
    assert_eq!(draft(cx), before);
    assert_eq!(search_text(cx), "tl:partial");
    test_support::press(cx, "escape", false);
    assert!(!test_support::any_open(cx));
}

/// Escape from Save as template returns focus to the original draft. A held repeat still belongs to the panel.
#[gpui::test]
fn a_held_escape_closes_save_as_template_without_discarding_the_launcher(cx: &mut TestAppContext) {
    let (_helm, cx) = new_launcher_with_templates(cx, None);
    test_support::click(cx, "launcher-save-template");
    assert!(read(cx, |launcher, _, _| launcher.save_panel_open()));
    assert!(!search_focused(cx));
    let before = draft(cx);

    test_support::press(cx, "escape", false);
    assert!(!read(cx, |launcher, _, _| launcher.save_panel_open()));
    assert!(search_focused(cx));
    test_support::press(cx, "escape", true);
    assert!(test_support::any_open(cx));
    assert_eq!(draft(cx), before);
    test_support::press(cx, "escape", false);
    assert!(!test_support::any_open(cx));
}

/// The empty field normally launches with Enter. A removed template must consume the Enter meant for that template.
#[gpui::test]
fn enter_on_a_withdrawn_empty_pane_template_cannot_launch(cx: &mut TestAppContext) {
    let mut launch = LaunchDraft::new(Some(1), "~".into(), None);
    launch.choose_harness(LaunchHarness::Codex, None, None);
    let (mut helm, cx) = launcher_with_templates_on(cx, None, launch);
    assert!(search_focused(cx));
    keys(cx, "down");
    assert_eq!(selected_state(cx, "launcher-template-partial"), Some(true));
    cx.update(|_, cx| withdraw_presented_choice::<LaunchTemplate>("partial", cx));
    settle(cx);
    assert_eq!(name_of(cx, "launcher-template-partial"), None);
    assert!(search_focused(cx));
    keys(cx, "enter");
    assert_stale_choice(cx, "");
    assert_eq!(draft(cx).folder.value(), "~");
    assert!(creates(&mut helm, cx).is_empty());
}

/// Give the same row both shortcuts while New is open, so the next frame has to fit the bolt and the key chip.
fn bind_both_shortcuts(
    helm: &mut farhelm_helm_client::fake::FakeHelm,
    cx: &mut VisualTestContext,
    name: &str,
) {
    use farhelm_proto::ui_channel::{CollectionChanges, Preferences};

    let state = crate::session_list::tests::preferences_state(Preferences {
        quick_launch_template: Some(name.into()),
        template_shortcuts: [("1".into(), name.into())].into(),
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

/// A bare digit types into the command field. The chip must give the full chord and the row must name
/// both shortcuts before a long summary can crowd them out of hover help.
#[gpui::test]
fn a_template_row_paints_and_names_its_shortcuts_before_the_summary(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_launcher_with_templates(cx, None);
    cx.simulate_resize(gpui::size(gpui::px(1080.), gpui::px(900.)));
    answer_catalog(&mut helm, cx, Some(serde_json::json!([])));
    let row = "launcher-template-partial";
    assert_eq!(name_of(cx, row).as_deref(), Some("Template: partial"));
    bind_both_shortcuts(&mut helm, cx, "partial");
    let chord = crate::templates::number_key_name("1");
    let label = format!("Template: partial · {chord} · Quick launch");
    assert_eq!(name_of(cx, row), Some(label.clone()));
    assert_eq!(
        name_of(cx, "launcher-template-go").as_deref(),
        Some("Template: go")
    );
    let painted = super::view_tests::painted_under(cx, row);
    assert!(painted.contains(&chord), "{painted:?}");
    assert_eq!(
        recent_help(cx, row),
        Some(format!("{label} · /srv/partial"))
    );
}

/// Down adds a Return chip to the highlighted row. With a bolt and the longer Linux chord already there,
/// the Experimental badge used to crowd out even a short name and run into the shortcut. Check the painted
/// text with real glyph widths, since the accessible name survives both clipping and overlap.
#[test]
fn a_highlighted_experimental_template_fits_its_name_badge_and_shortcuts() {
    use super::view_tests::{paints_words_whole, texts_under, with_real_text_system};

    with_real_text_system(|cx| {
        let (mut helm, cx) = launcher_with_these_templates(
            cx,
            templates_choosing(&[("Review", LaunchHarness::AntigravityAcp)]),
            LaunchDraft::new(Some(1), "~".into(), None),
        );
        cx.simulate_resize(gpui::size(gpui::px(1080.), gpui::px(900.)));
        answer_catalog(&mut helm, cx, Some(serde_json::json!([])));
        bind_both_shortcuts(&mut helm, cx, "Review");
        let row = "launcher-template-Review";
        let chord = crate::templates::number_key_name("1");
        assert_eq!(
            test_support::bounds(cx, "launcher-command-pane").size.width,
            gpui::px(250.)
        );
        assert_eq!(
            name_of(cx, row),
            Some(format!(
                "Template: Review · {chord} · Quick launch · Experimental"
            ))
        );
        assert!(search_focused(cx));
        keys(cx, "down");
        assert_eq!(selected_state(cx, row), Some(true));

        let texts = texts_under(cx, row);
        let labels = ["Review", super::words::EXPERIMENTAL_BADGE, &chord, "⏎"];
        let lines = labels.map(|label| {
            assert!(
                paints_words_whole(cx, row, label),
                "{label} clipped or missing: {texts:?}"
            );
            texts.iter().find(|line| line.text.contains(label)).unwrap()
        });
        for (index, line) in lines.iter().enumerate() {
            for previous in &lines[..index] {
                assert!(
                    !line.bounds.intersects(&previous.bounds),
                    "overlapping text: {line:?} and {previous:?}"
                );
            }
        }
    });
}

/// Taking a template from the empty command field applies its edits once and keeps the editor ready for a query.
/// The source mark remains while editing, but only the row that Enter would choose reports being selected.
#[gpui::test]
fn the_empty_field_can_apply_a_template_and_reset_its_source(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_launcher_with_templates(cx, None);
    cx.simulate_resize(gpui::size(gpui::px(1080.), gpui::px(900.)));
    answer_catalog(&mut helm, cx, Some(serde_json::json!([])));
    assert_eq!(
        name_of(cx, "launcher-template-partial").as_deref(),
        Some("Template: partial")
    );
    assert_eq!(selected_state(cx, "launcher-template-partial"), Some(false));
    keys(cx, "down");
    assert_eq!(selected_state(cx, "launcher-template-partial"), Some(true));
    assert!(search_focused(cx));
    keys(cx, "enter");
    assert_eq!(draft(cx).folder.value(), "/srv/partial");
    assert!(search_focused(cx));
    test_support::click(cx, "launcher-harness-Codex");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Codex));
    assert_eq!(
        name_of(cx, "launcher-provenance-label").as_deref(),
        Some("From a template: partial")
    );
    assert_eq!(selected_state(cx, "launcher-template-partial"), Some(false));
    test_support::click(cx, "launcher-search-row");
    assert!(search_focused(cx));
    keys(cx, "down down");
    assert_eq!(selected_state(cx, "launcher-template-go"), Some(true));
    assert_eq!(selected_state(cx, "launcher-template-partial"), Some(false));
    assert!(super::recents_view_tests::creates(&mut helm, cx).is_empty());
    test_support::click(cx, "launcher-reset");
    assert_eq!(name_of(cx, "launcher-provenance-label"), None);
    assert_eq!(selected_state(cx, "launcher-template-partial"), Some(false));
}

/// Show a valid Restart with edit and the empty command field. Enter can already stop a working agent,
/// and the first template would undo the edit, so either action is observable.
fn restart_with_template(
    cx: &mut TestAppContext,
) -> (farhelm_helm_client::fake::FakeHelm, &mut VisualTestContext) {
    let (mut helm, cx) = super::entry_tests::window_on(
        cx,
        Some("a"),
        fixture_hosts(&[0, 4, 8, 10]),
        vec![yolo_templates()],
    );
    assert!(cx.update(|window, cx| super::entry::open_restart_with("a", window, cx)));
    cx.simulate_resize(gpui::size(gpui::px(1080.), gpui::px(900.)));
    // An empty catalog would reject the stored High effort, so even an unintended restart would send nothing.
    answer_catalog(
        &mut helm,
        cx,
        Some(serde_json::json!([{ "id": "gpt-5", "harness": "codex", "efforts": ["high"] }])),
    );
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Codex));
    assert_eq!(draft(cx).agent.permissions, Some(LaunchPermission::Yolo));
    test_support::click(cx, "launcher-permissions-Guarded");
    assert_eq!(draft(cx).agent.permissions, Some(LaunchPermission::Guarded));
    assert_eq!(
        super::view_tests::launch_help(cx).as_deref(),
        Some(super::restart_with_tests::WORKING_RESTART_HELP),
        "the edited draft must be ready to stop a working agent"
    );
    test_support::click(cx, "launcher-search-row");
    test_support::show_next_frame(cx);
    assert!(search_focused(cx));
    assert_eq!(search_text(cx), "");
    assert_eq!(
        selected_state(cx, "launcher-template-yolo-codex"),
        Some(false)
    );
    (helm, cx)
}

/// A shown template still takes Enter away from Stop and restart. Its edits leave the field ready for
/// another choice, even when applying the template restores the session's original permissions.
#[gpui::test]
fn restart_with_enter_applies_a_shown_template_without_restarting(cx: &mut TestAppContext) {
    let (mut helm, cx) = restart_with_template(cx);
    keys(cx, "down");
    test_support::show_next_frame(cx);
    assert_eq!(
        selected_state(cx, "launcher-template-yolo-codex"),
        Some(true)
    );
    assert!(search_focused(cx));
    keys(cx, "enter");
    assert!(super::launch_tests::sent_to(&mut helm, cx, "/api/sessions/a/restart").is_empty());
    assert_eq!(draft(cx).agent.permissions, Some(LaunchPermission::Yolo));
    assert!(search_focused(cx));
    assert_eq!(search_text(cx), "");
}

/// Lose the pick before it even gets drawn. The frame shown before Down and the narrow one waiting
/// for presentation both have no highlight, but Down withdrew permission to take the main action.
fn narrow_before_down_is_drawn(cx: &mut VisualTestContext) {
    // GPUI's test window draws at the end of an update. Separate updates would draw the wide highlight.
    cx.update(|window, cx| {
        assert!(window.dispatch_keystroke(gpui::Keystroke::parse("down").unwrap(), cx));
        window.resize(crate::bootstrap::MIN_WINDOW_SIZE);
        window.bounds_changed(cx);
    });
    settle(cx);
    assert_eq!(name_of(cx, "launcher-search-refusal"), None);
    assert!(cx.debug_bounds("launcher-command-pane").is_none());
    assert!(search_focused(cx));
}

/// Down takes Enter away from Stop and restart immediately. Even a drag back across the width threshold
/// and back again cannot dismiss the lost pick before the user sees what Enter does now.
#[gpui::test]
fn narrowing_before_down_is_drawn_cannot_restart(cx: &mut TestAppContext) {
    let (mut helm, cx) = restart_with_template(cx);
    let before = draft(cx);
    narrow_before_down_is_drawn(cx);
    // Draw both layouts again without presenting either. Widening must leave the dismissed row unselected.
    cx.simulate_resize(gpui::size(gpui::px(1080.), gpui::px(900.)));
    assert_eq!(
        selected_state(cx, "launcher-template-yolo-codex"),
        Some(false)
    );
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    assert_eq!(name_of(cx, "launcher-search-refusal"), None);
    assert!(cx.debug_bounds("launcher-command-pane").is_none());
    assert!(search_focused(cx));
    cx.simulate_keystrokes("enter");
    assert!(super::launch_tests::sent_to(&mut helm, cx, "/api/sessions/a/restart").is_empty());
    assert_eq!(draft(cx), before);
    assert_stale_choice(cx, "");
}

/// Replace with can retire the source session. Enter after Down must wait for the new main action
/// even if the window never had a chance to draw the highlighted template, and explains the lost pick (R-WHFSN).
#[gpui::test]
fn narrowing_before_down_is_drawn_cannot_replace(cx: &mut TestAppContext) {
    let source = super::draft_tests::session(super::view_tests::codex(None, None, None));
    let (mut helm, cx) =
        launcher_with_templates_on(cx, None, LaunchDraft::replace_with("a", &source, Some(1)));
    cx.simulate_resize(gpui::size(gpui::px(1080.), gpui::px(900.)));
    answer_catalog(&mut helm, cx, Some(serde_json::json!([])));
    test_support::show_next_frame(cx);
    assert!(search_focused(cx));
    assert_eq!(search_text(cx), "");
    assert_eq!(selected_state(cx, "launcher-template-partial"), Some(false));
    let before = draft(cx);
    narrow_before_down_is_drawn(cx);
    let route = "/api/sessions/a/replace";
    cx.simulate_keystrokes("enter");
    assert!(super::launch_tests::sent_to(&mut helm, cx, route).is_empty());
    assert_eq!(draft(cx), before);
    assert_stale_choice(cx, "");
    keys(cx, "enter");
    assert_eq!(super::launch_tests::sent_to(&mut helm, cx, route).len(), 1);
}

/// In Restart with the main action itself gives permission to stop a working agent. Enter on a highlighted
/// template as the window narrows must explain the lost choice without giving that permission. A fresh Enter
/// after presentation restarts with the user's Guarded edit, even though the template would have selected YOLO.
#[gpui::test]
fn narrowing_restart_with_cannot_turn_a_template_pick_into_a_stop(cx: &mut TestAppContext) {
    let (mut helm, cx) = restart_with_template(cx);
    let restart = narrow_over_template(
        &mut helm,
        cx,
        "launcher-template-yolo-codex",
        "/api/sessions/a/restart",
    );
    let body = restart.body.expect("a restart carries a body");
    assert_eq!(body["with"]["permissions"], "guarded");
    assert_eq!(body["stop_if_running"], true);
}

/// A resize can hide the template that Enter was about to apply. Replace with must wait until the main action is shown.
#[gpui::test]
fn narrowing_replace_with_cannot_turn_a_template_pick_into_a_launch(cx: &mut TestAppContext) {
    let source = super::draft_tests::session(super::view_tests::codex(None, None, None));
    assert_narrowing_drops_enter(
        cx,
        LaunchDraft::replace_with("a", &source, Some(1)),
        "/api/sessions/a/replace",
    );
}

/// A New launch must not take the Enter meant for a template removed by the narrow layout.
#[gpui::test]
fn narrowing_new_cannot_turn_a_template_pick_into_a_launch(cx: &mut TestAppContext) {
    let mut draft = LaunchDraft::new(Some(1), "~".into(), None);
    draft.choose_harness(LaunchHarness::Codex, None, None);
    assert_narrowing_drops_enter(cx, draft, "/api/sessions");
}

/// Clone has a ready draft from its source, so an unintended Enter can submit it without any further choices.
#[gpui::test]
fn narrowing_clone_cannot_turn_a_template_pick_into_a_launch(cx: &mut TestAppContext) {
    let source = super::draft_tests::session(super::view_tests::codex(None, None, None));
    assert_narrowing_drops_enter(cx, LaunchDraft::clone_of(&source, Some(1)), "/api/sessions");
}

/// In New, Clone and Replace with, Enter meant for a template hidden by narrowing must not submit the draft; it
/// explains the lost choice instead, as Restart with does. Each caller supplies a complete draft so validation alone
/// cannot prevent the unintended launch.
fn assert_narrowing_drops_enter(cx: &mut TestAppContext, draft: LaunchDraft, route: &str) {
    let (mut helm, cx) = launcher_with_templates_on(cx, None, draft);
    cx.simulate_resize(gpui::size(gpui::px(1080.), gpui::px(900.)));
    answer_catalog(&mut helm, cx, Some(serde_json::json!([])));
    narrow_over_template(&mut helm, cx, "launcher-template-partial", route);
}

/// Enter before the narrow frame is shown must neither apply the template nor submit the draft, and must show the
/// vanished-choice notice with the field still empty (R-WHFSN). Return the one request a fresh Enter sends after
/// presentation so the caller can check what it authorized.
fn narrow_over_template(
    helm: &mut farhelm_helm_client::fake::FakeHelm,
    cx: &mut VisualTestContext,
    template: &str,
    route: &str,
) -> farhelm_helm_client::fake::FakeCommand {
    assert!(search_focused(cx));
    assert_eq!(search_text(cx), "");
    keys(cx, "down");
    test_support::show_next_frame(cx);
    assert_eq!(selected_state(cx, template), Some(true));
    assert!(search_focused(cx));
    let before = draft(cx);

    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    // Draw the narrow frame without presenting it. Losing the pane alone should say nothing.
    assert_eq!(name_of(cx, "launcher-search-refusal"), None);
    assert!(cx.debug_bounds("launcher-command-pane").is_none());
    assert!(search_focused(cx));

    // Raw input beats presentation. The keys helper below shows the narrow frame first.
    cx.simulate_keystrokes("enter");
    assert!(super::launch_tests::sent_to(helm, cx, route).is_empty());
    assert!(cx.debug_bounds("launcher-command-pane").is_none());
    assert_eq!(draft(cx), before);
    // Every mode says why the key did nothing (R-WHFSN), so the user does not press it again blind.
    assert_stale_choice(cx, "");
    keys(cx, "enter");
    let mut sent = super::launch_tests::sent_to(helm, cx, route);
    assert_eq!(sent.len(), 1);
    sent.pop().unwrap()
}

/// Resizing preserves the query and its highlighted choice while moving between the pane and the popover. A press
/// on the form closes the wide results and still reaches the control the user pressed.
#[gpui::test]
fn the_inline_search_reflows_and_a_form_click_still_edits(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_launcher_with_templates(cx, None);
    let wide = gpui::size(gpui::px(1080.), gpui::px(900.));
    cx.simulate_resize(wide);
    settle(cx);
    answer_catalog(&mut helm, cx, Some(serde_json::json!([])));
    type_in(cx, "tl:");
    assert!(results_shown(cx));
    assert!(
        test_support::bounds(cx, "launcher-search-results").right()
            <= test_support::bounds(cx, "launcher-body").left()
    );
    keys(cx, "down");
    assert_eq!(option_selected(cx, 1), Some(true));
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    settle(cx);
    assert!(cx.debug_bounds("launcher-command-pane").is_none());
    assert!(results_shown(cx));
    assert_eq!(search_text(cx), "tl:");
    assert_eq!(option_selected(cx, 1), Some(true));
    cx.simulate_resize(wide);
    settle(cx);
    assert!(results_shown(cx));
    assert_eq!(option_selected(cx, 1), Some(true));
    test_support::click(cx, "launcher-harness-Codex");
    assert!(!results_shown(cx));
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Codex));
    assert_eq!(search_text(cx), "tl:");
}

/// A live template edit can move a highlighted row. Enter still takes the user's choice, not its former position.
#[gpui::test]
fn the_arrow_choice_follows_a_template_after_a_catalog_push(cx: &mut TestAppContext) {
    use farhelm_proto::ui_channel::{Collection, CollectionChanges};
    let (mut helm, cx) = new_launcher_with_templates(cx, None);
    answer_catalog(&mut helm, cx, Some(serde_json::json!([])));
    type_in(cx, "tl:");
    keys(cx, "down");
    assert_eq!(option_name(cx, 1).as_deref(), Some("Template: go"));
    assert_eq!(option_selected(cx, 1), Some(true));
    helm.push(CollectionChanges {
        collection: Collection::Templates,
        meta: test_support::meta(&["go", "nowhere", "reset-codex", "reset-goose", "to-opencode"]),
        upsert: Vec::new(),
        remove: vec!["partial".into()],
    });
    settle(cx);
    assert_eq!(option_name(cx, 0).as_deref(), Some("Template: go"));
    assert_eq!(option_selected(cx, 0), Some(true));
    keys(cx, "enter");
    assert_eq!(draft(cx).tab, Tab::Command);
    assert_eq!(draft(cx).command.command, "true");
}

/// A template disabled while a model catalog is pending must never enqueue an edit in case its name is reused.
/// Specified: Enter on the refused `nowhere` row keeps the query; the template is then replaced under the same name by
/// one setting only the session name, which Replace with neither holds nor refuses, and the catalog answers; the draft
/// is unchanged, so nothing was queued for it (a queued edit setting only the name would now apply).
#[gpui::test]
fn enter_on_a_held_template_keeps_its_query_and_never_queues_the_edit(cx: &mut TestAppContext) {
    use farhelm_proto::launcher::{LaunchTemplate, TemplateFields};
    use farhelm_proto::ui_channel::{Collection, CollectionChanges, KeyedEntry};
    let source = super::draft_tests::session(codex(None, None, None));
    let (mut helm, cx) =
        launcher_with_templates_on(cx, None, LaunchDraft::replace_with("a", &source, Some(1)));
    type_in(cx, "tl:nowhere");
    assert_eq!(option_name(cx, 0).as_deref(), Some("Template: nowhere"));
    let before = draft(cx);
    keys(cx, "enter");
    assert_eq!(search_text(cx), "tl:nowhere");
    assert_eq!(
        name_of(cx, "launcher-search-refusal").as_deref(),
        Some("Template \"nowhere\" was not applied. Host: This session's host cannot change.")
    );
    let replacement = LaunchTemplate {
        name: "nowhere".into(),
        fields: TemplateFields {
            name: Some("queued".into()),
            ..TemplateFields::default()
        },
    };
    helm.push(CollectionChanges {
        collection: Collection::Templates,
        meta: test_support::meta(&["nowhere"]),
        upsert: vec![KeyedEntry {
            key: "nowhere".into(),
            value: serde_json::to_value(replacement).unwrap(),
        }],
        remove: Vec::new(),
    });
    settle(cx);
    answer_catalog(&mut helm, cx, Some(serde_json::json!([])));
    assert_eq!(draft(cx), before);
}

/// A template whose agent cannot run an explicitly chosen permission raises the escalation banner, as the hand switch
/// would, judged once for the whole template. Undo must also restore the prior source, which names the draft it restored.
#[gpui::test]
fn a_tl_row_that_escalates_raises_the_banner(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_launcher_with_templates(cx, None);
    answer_catalog(&mut helm, cx, Some(serde_json::json!([])));
    type_in(cx, "tl:partial");
    keys(cx, "enter");
    type_in(cx, "perms:guarded");
    keys(cx, "enter");
    assert_eq!(super::escalation_tests::banner(cx), None, "the premise");
    type_in(cx, "tl:to-opencode");
    keys(cx, "enter");
    assert_eq!(
        draft(cx).agent.harness,
        Some(LaunchHarness::OpenCode),
        "the premise"
    );
    assert_eq!(
        super::escalation_tests::banner(cx).as_deref(),
        Some("Permissions changed: Guarded → YOLO - OpenCode doesn't support Guarded.")
    );
    assert_eq!(
        name_of(cx, "launcher-provenance-label").as_deref(),
        Some("From a template: to-opencode")
    );
    test_support::click(cx, "launcher-escalation-undo");
    assert_eq!(
        name_of(cx, "launcher-provenance-label").as_deref(),
        Some("From a template: partial")
    );
}

/// R-94924: a template that does not apply "is refused naming the field and applies nothing", and the launcher says so
/// beneath its command field. Applying part of it would leave a draft the user did not ask for. Specified: `tl:nowhere`
/// and Enter leave the folder `~` and show the refusal, naming `nowhere`, in the launcher's note, drawn below the
/// field.
#[gpui::test]
fn a_refused_tl_row_changes_nothing_and_says_why_below_the_field(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_launcher_with_templates(cx, None);
    answer_catalog(&mut helm, cx, Some(serde_json::json!([])));
    type_in(cx, "tl:nowhere");
    keys(cx, "enter");
    assert_eq!(draft(cx).folder.value(), "~", "nothing applied");
    let shown = name_of(cx, "launcher-note").expect("the refusal is shown");
    assert!(shown.contains("nowhere"), "{shown:?}");
    let (note, field) = (
        test_support::bounds(cx, "launcher-note"),
        test_support::bounds(cx, "launcher-search-box"),
    );
    assert!(
        note.top() >= field.bottom(),
        "the refusal is drawn below the field: {note:?} after {field:?}"
    );
}

/// A taken `tl:` row waits for New's catalog read, and the store can change meanwhile: the batch applies the template
/// the store holds when it applies, and says so in the old launcher's words when it cannot (the old `tl:` acceptance's
/// "No template is named …; it may have been deleted" and "Couldn't load templates: …; search tl: and retry").
/// Applying a template the user saw deleted, or saying nothing, would hide what happened. Specified: `tl:partial` and
/// Enter before the catalog answers, then `partial` deleted, then the answer: the folder stays `~` and the note reads
/// `No template is named "partial"; it may have been deleted`; in a second launcher, the same press with the templates
/// made unavailable ("busy") meanwhile says "Couldn't load templates: busy; search tl: and retry".
#[gpui::test]
fn a_tl_row_waiting_for_the_catalog_refuses_when_its_template_goes(cx: &mut TestAppContext) {
    use farhelm_proto::ui_channel::{Collection, CollectionChanges};
    let (mut helm, cx) = new_launcher_with_templates(cx, None);
    type_in(cx, "tl:partial");
    keys(cx, "enter");
    helm.push(CollectionChanges {
        collection: Collection::Templates,
        meta: test_support::meta(&["go", "nowhere"]),
        upsert: Vec::new(),
        remove: vec!["partial".into()],
    });
    settle(cx);
    answer_catalog(&mut helm, cx, Some(serde_json::json!([])));
    assert_eq!(draft(cx).folder.value(), "~", "nothing applied");
    assert_eq!(
        name_of(cx, "launcher-note").as_deref(),
        Some("No template named \"partial\" was found. It may have been deleted.")
    );
}

/// The unavailable half of [`a_tl_row_waiting_for_the_catalog_refuses_when_its_template_goes`]: the old words for a
/// failed read, with the helm's, when the templates become unavailable while the taken row waits for the catalog.
#[gpui::test]
fn a_tl_row_waiting_for_the_catalog_refuses_when_the_templates_become_unavailable(
    cx: &mut TestAppContext,
) {
    use farhelm_proto::ui_channel::{Availability, Collection, CollectionChanges};
    let (mut helm, cx) = new_launcher_with_templates(cx, None);
    type_in(cx, "tl:partial");
    keys(cx, "enter");
    let mut meta = test_support::meta(&["partial", "go", "nowhere"]);
    meta.availability = Availability::Unavailable {
        error: "busy".into(),
    };
    helm.push(CollectionChanges {
        collection: Collection::Templates,
        meta,
        upsert: Vec::new(),
        remove: Vec::new(),
    });
    settle(cx);
    answer_catalog(&mut helm, cx, Some(serde_json::json!([])));
    assert_eq!(draft(cx).folder.value(), "~", "nothing applied");
    assert_eq!(
        name_of(cx, "launcher-note").as_deref(),
        Some("Couldn't load templates: busy. Try searching tl: again.")
    );
}

/// R-PZ31S: for a template list that cannot be read, "the reason shows in the results area", in the old launcher's
/// words. Saying "No template matches" instead would tell the user their templates are gone. Specified: with the helm's
/// templates unavailable ("busy"), `tl:` shows "Couldn't load templates: busy" in the results and offers no row.
#[gpui::test]
fn unavailable_templates_are_the_reason_in_the_results(cx: &mut TestAppContext) {
    let (_helm, cx) = new_launcher_with_templates(cx, Some("busy"));
    type_in(cx, "tl:");
    assert!(results_shown(cx), "the results open with the reason");
    assert_eq!(
        name_of(cx, "launcher-search-reason").as_deref(),
        Some("Couldn't load templates: busy")
    );
    assert_eq!(option_name(cx, 0), None, "no row");
}

// ---- Rows from the launch history ----------------------------------------------------------------------------------

/// The helm's history answer holding no launches and the one saved folder `path`.
pub(super) fn saved_folder(path: &str) -> serde_json::Value {
    let mut answer = history(Vec::new());
    answer["folders"] = serde_json::json!([{
        "host": 1,
        "canonical_cwd": path,
        "canonical_proven": true,
        "display_cwd": path,
        "created_at": 1,
        "creation_seq": null,
    }]);
    answer
}

/// Pair a container in the command pane with a sandbox in the popover. Both retain the existing host's
/// history even though their own folder is fixed.
fn environment_search(
    cx: &mut TestAppContext,
    wide: bool,
    answer: serde_json::Value,
) -> (farhelm_helm_client::fake::FakeHelm, &mut VisualTestContext) {
    let target = if wide {
        super::environment_tests::container("web", 1)
    } else {
        super::environment_tests::sandbox("web")
    };
    let mut opened = LaunchDraft::new(Some(1), "~".into(), None);
    opened.choose_placement(Some(target.clone()));
    let (mut helm, cx) = launcher_with_hosts(cx, opened, fixture_hosts(&[0]));
    answer_histories(&mut helm, cx, Some(answer), Some(serde_json::json!([])));
    if !wide {
        cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
        settle(cx);
    }
    assert_eq!(test_support::drawn(cx, "launcher-command-pane"), wide);
    assert_eq!(draft(cx).target, Some(target));
    assert!(search_focused(cx));
    (helm, cx)
}

/// The typed path, Browse and the host's saved folder all show disabled. A click does nothing, whereas Enter
/// explains the refusal in the same words as hover help. Otherwise the keyboard user gets no explanation.
#[gpui::test]
fn new_environments_disable_folder_results_wide_and_narrow(cx: &mut TestAppContext) {
    let home = "New containers and sandboxes always start in their home folder.";
    let browse = "You can't browse folders in a new container or sandbox before it starts.";
    for wide in [true, false] {
        // Bootstrapping twice in one app binds Enter twice. The second press would reopen the refused list.
        let mut app = cx.new_app();
        let (_helm, cx) = environment_search(&mut app, wide, saved_folder("/srv/project"));
        let before = draft(cx);
        type_in(cx, "folder:/srv");
        for (index, label, reason) in [
            (0, "Use this path: /srv", home),
            (1, "Browse this path: /srv", browse),
            (2, "Use this path: /srv/project", home),
        ] {
            if index > 0 {
                // The previous refusal closed the results. Reopen them on the same query.
                keys(cx, "enter");
                for _ in 0..index {
                    keys(cx, "down");
                }
            }
            let nodes = test_support::frame(cx);
            let row = search_result(&nodes, index, label);
            assert_eq!(row.selected, Some(true), "{label}");
            assert!(row.disabled && !row.flags.click, "{label}");
            let id = search_option(cx, index);
            assert_eq!(recent_help(cx, id).as_deref(), Some(reason));
            test_support::click(cx, id);
            assert_eq!(draft(cx), before);
            assert_eq!(name_of(cx, "launcher-search-refusal"), None);
            assert!(results_shown(cx) && search_focused(cx));
            keys(cx, "enter");
            assert_eq!(
                name_of(cx, "launcher-search-refusal").as_deref(),
                Some(reason)
            );
            assert_eq!(search_text(cx), "folder:/srv");
            assert!(
                !results_shown(cx),
                "wide={wide}, {label}, first row {:?}",
                option_name(cx, 0)
            );
            assert_eq!(draft(cx), before);
        }
    }
}

/// Read the option at its position in the drawn list, skipping headings. This catches a default applied to
/// the wrong row even when the intended choice appears somewhere in the results.
fn search_result<'a>(
    nodes: &'a [gpui::DriverNode],
    index: usize,
    prefix: &str,
) -> &'a gpui::DriverNode {
    let row = test_support::search_option(nodes, index)
        .unwrap_or_else(|| panic!("missing result {index}: {prefix}"));
    assert!(
        row.label
            .as_deref()
            .is_some_and(|name| name.starts_with(prefix)),
        "result {index}: expected {prefix}, got {:?}",
        row.label
    );
    row
}

/// All three direct agents match "farhelm". Check the group in the
/// drawn order and return the first position after it, so assertions
/// about folders and recent setups don't each encode its size.
fn after_farhelm_agents(nodes: &[gpui::DriverNode], start: usize) -> usize {
    let agents = [
        "Agent: Codex (Farhelm)",
        "Agent: Claude (Farhelm)",
        "Agent: Antigravity (Farhelm)",
    ];
    for (offset, prefix) in agents.iter().enumerate() {
        search_result(nodes, start + offset, prefix);
    }
    start + agents.len()
}

/// In either layout Enter must leave the folder alone for a suffix-only match. A real project match
/// below it can take Enter, unless a pending Browse makes that setup unavailable.
#[gpui::test]
fn enter_on_farhelm_only_changes_projects_for_a_match_beyond_the_suffix(cx: &mut TestAppContext) {
    for wide in [true, false] {
        for (project, pending) in [(false, false), (true, false), (true, true)] {
            let mut launches = vec![launched(
                "/unrelated",
                &chosen(LaunchHarness::AntigravityAcp, None, None, None),
            )];
            if project {
                launches.push(launched(
                    "/farhelm-live",
                    &chosen(LaunchHarness::Claude, None, None, None),
                ));
            }
            let mut app = cx.new_app();
            let (mut helm, cx) = new_in_tmp(&mut app, &history(launches));
            if !wide {
                cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
                settle(cx);
            }
            assert_eq!(test_support::drawn(cx, "launcher-command-pane"), wide);
            assert_eq!(draft(cx).folder.value(), "/tmp");
            if pending {
                // Present the resized form before pressing Browse. Keep the explicit request
                // unanswered through Enter so a settled read can't pass for a disabled setup.
                test_support::show_next_frame(cx);
                test_support::click(cx, "launcher-browse");
                super::browse_tests::asked(&mut helm, cx, "/tmp");
                test_support::click(cx, "launcher-search-row");
                assert!(super::view_tests::has_node(cx, "launcher-browse-pending"));
            }
            assert!(search_focused(cx));
            type_in(cx, "farhelm");
            let nodes = test_support::frame(cx);
            let preferred = project && !pending;
            let recent = if preferred {
                0
            } else {
                after_farhelm_agents(&nodes, 0)
            };
            let weak = search_result(&nodes, recent, "Recent setup: /unrelated · ");
            assert_eq!(weak.disabled, pending);
            assert_eq!(weak.selected, Some(false));
            if pending {
                assert!(
                    search_result(&nodes, recent + 1, "Recent setup: /farhelm-live · ").disabled
                );
            }
            let (index, label, harness, folder) = if preferred {
                (
                    1,
                    "Recent setup: /farhelm-live · ",
                    LaunchHarness::Claude,
                    "/farhelm-live",
                )
            } else {
                (
                    0,
                    "Agent: Codex (Farhelm)",
                    LaunchHarness::CodexDirect,
                    "/tmp",
                )
            };
            assert_eq!(search_result(&nodes, index, label).selected, Some(true));
            keys(cx, "enter");
            let after = draft(cx);
            assert_eq!(after.agent.harness, Some(harness));
            assert_eq!(after.folder.value(), folder);
            assert_eq!(search_text(cx), "");
            assert!(search_focused(cx));
            assert!(creates(&mut helm, cx).is_empty());
        }
    }
}

/// A labelled search bypasses the ranking against agents. It must still skip a retired
/// setup for Enter while keeping that row in history order for inspection.
#[gpui::test]
fn recent_search_skips_a_retired_default(cx: &mut TestAppContext) {
    let retired = retired_container(chosen(LaunchHarness::Codex, None, None, None));
    let live = chosen(LaunchHarness::Claude, None, None, None);
    let (_helm, cx) = new_in_tmp(
        cx,
        &history(vec![
            launched("/farhelm-old", &retired),
            launched("/farhelm-live", &live),
        ]),
    );
    type_in(cx, "recent:farhelm");
    let nodes = test_support::frame(cx);
    assert_eq!(
        search_result(&nodes, 0, "Recent setup: /farhelm-old · ").selected,
        Some(false)
    );
    assert_eq!(
        search_result(&nodes, 1, "Recent setup: /farhelm-live · ").selected,
        Some(true)
    );
    keys(cx, "enter");
    assert_eq!(draft(cx).folder.value(), "/farhelm-live");
}

/// The first usable setup can be the second row under one heading. Moving that row to the top would reorder
/// history. Taking the first row instead would refuse Enter even though both a setup and an agent match.
#[gpui::test]
fn a_retired_setup_keeps_its_place_but_never_takes_the_default_in_a_new_environment(
    cx: &mut TestAppContext,
) {
    let retired = retired_container(chosen(LaunchHarness::Codex, None, None, None));
    for wide in [true, false] {
        for usable in [true, false] {
            let mut launches = vec![launched("/farhelm-old", &retired)];
            if usable {
                launches.push(launched(
                    "/farhelm-live",
                    &chosen(LaunchHarness::Claude, None, None, None),
                ));
            }
            let mut answer = history(launches);
            answer["folders"] = saved_folder("/farhelm-folder")["folders"].clone();
            let mut app = cx.new_app();
            let (mut helm, cx) = environment_search(&mut app, wide, answer);
            let target = draft(cx).target;
            type_in(cx, "farhelm");
            let nodes = test_support::frame(cx);
            let headings: Vec<_> = nodes
                .iter()
                .filter_map(|node| {
                    node.element_id
                        .as_deref()?
                        .strip_prefix("launcher-search-group-")
                })
                .collect();
            let expected = if usable {
                ["Recent setups", "Agents", "Folders"]
            } else {
                ["Agents", "Folders", "Recent setups"]
            };
            assert_eq!(headings, expected);
            let agent = if usable { 2 } else { 0 };
            let folder = after_farhelm_agents(&nodes, agent);
            let recent = if usable { 0 } else { folder + 1 };
            let agent = search_result(&nodes, agent, "Agent: Codex (Farhelm) · Experimental");
            assert_eq!(agent.selected, Some(!usable));
            assert!(search_result(&nodes, folder, "Use this path: /farhelm-folder").disabled);
            let retired = search_result(&nodes, recent, "Recent setup: /farhelm-old · ");
            assert_eq!(retired.selected, Some(false));
            if usable {
                let live = search_result(&nodes, 1, "Recent setup: /farhelm-live · ");
                assert_eq!(live.selected, Some(true));
                assert!(!live.disabled);
            }
            keys(cx, "enter");
            let after = draft(cx);
            if usable {
                assert_eq!(after.agent.harness, Some(LaunchHarness::Claude));
                assert_eq!(after.target, None);
                assert_eq!(after.folder.value(), "/farhelm-live");
            } else {
                assert_eq!(after.agent.harness, Some(LaunchHarness::CodexDirect));
                assert_eq!(after.target, target);
            }
            assert_eq!(search_text(cx), "");
            assert!(search_focused(cx));
            assert!(creates(&mut helm, cx).is_empty());
        }
    }
}

/// Replace can change agent but neither mode can take a setup. Restart must still refuse the highlighted agent
/// rather than letting the new default bypass the held agent type.
#[gpui::test]
fn a_held_destination_puts_agents_before_folders_and_setups(cx: &mut TestAppContext) {
    let mut source = super::draft_tests::session(codex(None, None, None));
    source.restart_offer = RestartOffer::Resume;
    let mut answer = history(vec![launched(
        "/farhelm-live",
        &chosen(LaunchHarness::Claude, None, None, None),
    )]);
    answer["folders"] = saved_folder("/farhelm-folder")["folders"].clone();
    for wide in [true, false] {
        for (opened, restart) in [
            (LaunchDraft::replace_with("a", &source, Some(1)), false),
            (
                LaunchDraft::restart_with("missing", &source, Some(1)).unwrap(),
                true,
            ),
        ] {
            let mut app = cx.new_app();
            let (mut helm, cx) = launcher_with_hosts(&mut app, opened, fixture_hosts(&[0]));
            answer_history(&mut helm, cx, &answer);
            if !wide {
                cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
                settle(cx);
            }
            assert_eq!(test_support::drawn(cx, "launcher-command-pane"), wide);
            test_support::click(cx, "launcher-search-row");
            assert!(search_focused(cx));
            let before = draft(cx);
            type_in(cx, "farhelm");
            let nodes = test_support::frame(cx);
            let first = search_result(&nodes, 0, "Agent: Codex (Farhelm) · Experimental");
            assert_eq!(first.selected, Some(true));
            assert_eq!(first.disabled, restart);
            let folder = after_farhelm_agents(&nodes, 0);
            for (index, prefix) in [
                (folder, "Use this path: /farhelm-folder"),
                (folder + 1, "Recent setup: /farhelm-live"),
            ] {
                // The extra agent can push a disabled row below the
                // viewport. Its unclipped center would hit the form
                // underneath. Reveal it before testing the click.
                for _ in 0..index {
                    keys(cx, "down");
                }
                let shown = test_support::frame(cx);
                let row = search_result(&shown, index, prefix);
                assert_eq!(row.selected, Some(true), "{prefix}");
                assert_eq!(row.visible_bounds, row.bounds, "{prefix}");
                assert!(row.disabled && !row.flags.click, "{prefix}");
                let id = search_option(cx, index);
                test_support::click(cx, id);
                assert_eq!(draft(cx), before);
                assert_eq!(name_of(cx, "launcher-search-refusal"), None);
                assert!(results_shown(cx) && search_focused(cx));
                for _ in 0..index {
                    keys(cx, "up");
                }
                assert_eq!(
                    search_result(&test_support::frame(cx), 0, "Agent: Codex (Farhelm)").selected,
                    Some(true)
                );
            }
            keys(cx, "enter");
            if restart {
                assert_eq!(draft(cx), before);
                assert_eq!(
                    name_of(cx, "launcher-search-refusal").as_deref(),
                    Some("You can't change the agent type during a restart.")
                );
            } else {
                assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::CodexDirect));
                assert_eq!(draft(cx).folder, before.folder);
                assert_eq!(search_text(cx), "");
            }
        }
    }
}

/// A recent setup taken from search fills the draft as a click on the strip's row does (its choices, its folder, the
/// Agent tab), empties the box and keeps focus there, and launches nothing, from Enter either. Why: the old search's
/// Recent row only filled; R-Q6GC6's "Enter on its highlight from the empty field launches" is the strip's row, which
/// has focus, not a search row picked from the box (old `sidebar.spec.ts` composer search recents, and
/// `apply_search_result`'s Recent arm).
#[gpui::test]
fn a_recent_setup_from_search_fills_and_launches_nothing(cx: &mut TestAppContext) {
    // The launcher starts at home, so only taking the setup can put the folder in `/tmp`.
    let (mut helm, cx) = launcher_with_hosts(
        cx,
        LaunchDraft::new(Some(1), "~".into(), None),
        fixture_hosts(&[0]),
    );
    answer_history(&mut helm, cx, &two_setups());
    assert_eq!(
        draft(cx).folder.value(),
        "~",
        "the premise: the launcher starts at home"
    );
    test_support::click(cx, "launcher-tabs-Command");
    test_support::click(cx, "launcher-search-row");
    type_in(cx, "recent:claude");
    let name = option_name(cx, 0).unwrap_or_default();
    assert!(
        name.starts_with("Recent setup: /tmp · ") && name.contains(" · Claude · "),
        "the premise: the Claude setup is the first row: {name}"
    );
    keys(cx, "enter");
    let filled = draft(cx);
    assert_eq!(filled.tab, Tab::Agent);
    assert_eq!(filled.agent.harness, Some(LaunchHarness::Claude));
    assert_eq!(filled.folder.value(), "/tmp");
    assert_eq!(search_text(cx), "");
    assert!(search_focused(cx));
    assert!(
        creates(&mut helm, cx).is_empty(),
        "Enter here launches nothing"
    );
}

/// A saved folder taken from search becomes the folder, and the field shows it (that the folder list then stops
/// filtering is `folder_list_tests::a_path_from_search_does_not_filter_the_next_list`, through the same arm). Why:
/// R-EYQVX: the launch-composer search matches "folders and recent setups", and R-BMT37: "Folder search uses the
/// bounded history".
#[gpui::test]
fn a_saved_folder_from_search_sets_the_folder(cx: &mut TestAppContext) {
    let (_helm, cx) = new_in_tmp(cx, &saved_folder("/srv/project"));
    type_in(cx, "project");
    assert_eq!(
        option_name(cx, 0).as_deref(),
        Some("Use this path: /srv/project"),
        "the premise: the saved folder is offered"
    );
    keys(cx, "enter");
    assert_eq!(draft(cx).folder.value(), "/srv/project");
    assert_eq!(
        read(cx, |launcher, _, cx| launcher.folder.text(cx).to_string()),
        "/srv/project",
        "the folder field follows the draft"
    );
}

/// A model from a past launch that the catalog does not list chooses the agent type it ran with and the model as that
/// type's custom id. Why: a custom model typed once is offered again, and it only means something to its own agent
/// type (old `search_offers_a_used_custom_model_with_its_harness`, taken).
#[gpui::test]
fn a_past_model_from_search_chooses_its_agent_type(cx: &mut TestAppContext) {
    let answer = history(vec![launched(
        "/tmp",
        &chosen(LaunchHarness::Claude, Some("custom-x"), None, None),
    )]);
    let (_helm, cx) = new_in_tmp(cx, &answer);
    assert_eq!(draft(cx).agent.harness, None, "the premise: no agent type");
    type_in(cx, "model:custom");
    keys(cx, "enter");
    let chosen = draft(cx);
    assert_eq!(chosen.agent.harness, Some(LaunchHarness::Claude));
    assert_eq!(chosen.agent.model.as_deref(), Some("custom-x"));
    assert_eq!(chosen.agent.model_owner, Some(LaunchHarness::Claude));
}

/// Restart with refuses a recent setup and a saved folder from search with the destination's words, and so does Replace
/// with, which holds the source's folder too. A setup with a retired container choice is refused above the box
/// with the shared reason. Why: R-THAT6: "search results and recent setups that set a held field never apply", and a
/// container setup supports Delete only (old `retired_recent_is_refused_without_changing_the_draft`).
#[gpui::test]
fn history_rows_are_refused_where_they_cannot_apply(cx: &mut TestAppContext) {
    let mut answer = history(vec![launched(
        "/src/project",
        &chosen(LaunchHarness::Codex, None, None, None),
    )]);
    answer["folders"] = saved_folder("/srv/project")["folders"].clone();
    let mut source = super::draft_tests::session(codex(None, None, None));
    source.restart_offer = RestartOffer::Resume;
    let (mut helm, cx) = launcher_with_hosts(
        cx,
        LaunchDraft::restart_with("missing", &source, Some(1)).unwrap(),
        fixture_hosts(&[0]),
    );
    answer_history(&mut helm, cx, &answer);
    test_support::click(cx, "launcher-search-row");
    let before = draft(cx);
    type_in(cx, "recent:");
    assert!(
        option_name(cx, 0).is_some_and(|name| name.starts_with("Recent setup: /src/project · ")),
        "the first result is the recent setup"
    );
    keys(cx, "enter");
    assert_eq!(
        name_of(cx, "launcher-search-refusal").as_deref(),
        Some("You can't change the destination during a restart.")
    );
    assert_eq!(draft(cx), before, "nothing changed");
    for _ in 0.."recent:".len() {
        keys(cx, "backspace");
    }
    type_in(cx, "folder:project");
    assert_eq!(
        option_name(cx, 0).as_deref(),
        Some("Use this path: /srv/project"),
        "the premise: the saved folder is offered"
    );
    keys(cx, "enter");
    assert_eq!(
        name_of(cx, "launcher-search-refusal").as_deref(),
        Some("You can't change the destination during a restart.")
    );
    assert_eq!(draft(cx), before, "nothing changed");

    let replaced = super::draft_tests::session(codex(None, None, None));
    let (mut helm, cx) = launcher_with_hosts(
        cx,
        LaunchDraft::replace_with("a", &replaced, Some(1)),
        fixture_hosts(&[0]),
    );
    answer_history(&mut helm, cx, &answer);
    let before = draft(cx);
    type_in(cx, "recent:project");
    keys(cx, "enter");
    assert_eq!(
        name_of(cx, "launcher-search-refusal").as_deref(),
        Some("You can't change the destination during a replace.")
    );
    assert_eq!(
        draft(cx),
        before,
        "Replace with keeps its folder and takes nothing"
    );
    for _ in 0.."recent:project".len() {
        keys(cx, "backspace");
    }
    type_in(cx, "folder:project");
    keys(cx, "enter");
    assert_eq!(
        name_of(cx, "launcher-search-refusal").as_deref(),
        Some("You can't change the destination during a replace."),
        "a saved folder is refused too"
    );
    assert_eq!(draft(cx), before);

    let retired = retired_container(chosen(LaunchHarness::Codex, None, None, None));
    let (_helm, cx) = new_in_tmp(cx, &history(vec![launched("/tmp", &retired)]));
    let before = draft(cx);
    type_in(cx, "recent:");
    assert_eq!(option_selected(cx, 0), Some(false));
    assert_eq!(name_of(cx, "launcher-recent-enter"), None);
    keys(cx, "enter");
    assert!(
        name_of(cx, "launcher-search-refusal").is_some_and(|words| words.contains("Delete only")),
        "the shared reason is said above the box"
    );
    assert_eq!(draft(cx), before, "nothing changed");
    assert_eq!(search_text(cx), "recent:", "the box keeps its text");
}

/// A saved folder still ranks ahead of parenthetical agent matches when a checkout makes the Folder line read-only.
/// Picking it must leave checkout mode and keep the command, or launching could clone a repository the user has
/// already decided against.
#[gpui::test]
fn a_saved_folder_from_search_leaves_a_managed_checkout(cx: &mut TestAppContext) {
    let mut checkout = LaunchDraft::new(Some(1), "/tmp".into(), None);
    checkout.choose_tab(Tab::Command);
    checkout.choose_destination(super::draft::DestinationKind::Checkout);
    checkout.choose_repository(farhelm_proto::GithubRepo {
        owner: "acme".into(),
        name: "bar".into(),
    });
    let (mut helm, cx) = launcher_with_hosts(cx, checkout, fixture_hosts(&[0]));
    answer_history(&mut helm, cx, &saved_folder("/srv/farhelm"));
    assert_eq!(
        draft(cx).destination_kind(),
        super::draft::DestinationKind::Checkout,
        "the premise: a managed checkout is chosen"
    );
    assert!(search_focused(cx));
    type_in(cx, "farhelm");
    let nodes = test_support::frame(cx);
    let folder = search_result(&nodes, 0, "Use this path: /srv/farhelm");
    assert_eq!(folder.selected, Some(true));
    assert!(!folder.disabled);
    search_result(&nodes, 1, "Agent: Codex (Farhelm)");
    keys(cx, "enter");
    let after = draft(cx);
    assert_eq!(
        after.destination_kind(),
        super::draft::DestinationKind::Folder
    );
    assert_eq!(after.folder.value(), "/srv/farhelm");
    assert_eq!(after.tab, Tab::Command, "the tab stays");
}

/// Type `o`, choose the second agent and let `answer` rebuild the rows. That agent must stay selected even while the
/// search picks up new catalog or history entries.
fn arrow_then_answer(
    cx: &mut TestAppContext,
    answer: impl FnOnce(&mut farhelm_helm_client::fake::FakeHelm, &mut VisualTestContext),
) -> (Option<LaunchHarness>, LaunchHarness) {
    let (mut helm, cx) = launcher_with_hosts(
        cx,
        LaunchDraft::new(Some(1), "~".into(), None),
        fixture_hosts(&[0]),
    );
    type_in(cx, "o");
    let first = read(cx, |launcher, _, cx| launcher.search_results(cx).rows);
    let Some(super::search::Row::Harness(picked)) = first.get(1) else {
        panic!("the premise: `o` offers an agent type in position two: {first:?}");
    };
    let picked = *picked;
    keys(cx, "down");
    assert_eq!(
        option_selected(cx, 1),
        Some(true),
        "the premise: Down highlighted the second row"
    );
    answer(&mut helm, cx);
    let rows = read(cx, |launcher, _, cx| launcher.search_results(cx).rows);
    assert_ne!(rows, first, "the premise: the answer rebuilt the rows");
    let index = rows
        .iter()
        .position(|row| *row == super::search::Row::Harness(picked))
        .unwrap();
    assert_eq!(option_selected(cx, index), Some(true));
    keys(cx, "enter");
    (draft(cx).agent.harness, picked)
}

/// A history answer may add folders, recent setups and past models. Enter still takes the user-selected agent.
#[gpui::test]
fn a_history_answer_preserves_the_arrow_choice(cx: &mut TestAppContext) {
    let (chosen_harness, picked) = arrow_then_answer(cx, |helm, cx| {
        answer_history(
            helm,
            cx,
            &history(vec![launched(
                "/tmp",
                &chosen(LaunchHarness::Codex, Some("o-model"), None, None),
            )]),
        )
    });
    assert_eq!(
        chosen_harness,
        Some(picked),
        "Enter took the row chosen with the arrow"
    );
}

/// The line the results area shows in place of rows.
fn search_message(cx: &mut VisualTestContext) -> Option<String> {
    name_of(cx, "launcher-search-message")
}

/// Answer both of the launcher's history reads, the host's with `host` and the new environments' with `environments`;
/// `None` refuses that read. Everything else is answered with no body.
fn answer_histories(
    helm: &mut farhelm_helm_client::fake::FakeHelm,
    cx: &mut VisualTestContext,
    host: Option<serde_json::Value>,
    environments: Option<serde_json::Value>,
) {
    cx.run_until_parked();
    let mut read = [false; 2];
    for command in helm.commands() {
        let answer = if command.path == "/api/environment-launch-history" {
            read[1] = true;
            &environments
        } else if command.path.starts_with("/api/launch-history") {
            read[0] = true;
            &host
        } else {
            helm.reply(command.id, 200, None);
            continue;
        };
        match answer {
            Some(answer) => helm.reply(command.id, 200, Some(answer.clone())),
            None => helm.reply(command.id, 500, None),
        }
    }
    assert_eq!(
        read, [true; 2],
        "the premise: the launcher read both histories"
    );
    settle(cx);
}

/// While the histories are read, `folder:` and `recent:` say that they are loading; the answers replace the line, and
/// offer their rows, without another key. Why: "No folder matches" during the read said that a folder the user had used
/// was gone, and the user had to guess that typing again later would find it.
#[gpui::test]
fn a_history_search_says_loading_until_the_answer_arrives(cx: &mut TestAppContext) {
    for (query, loading, miss) in [
        (
            "folder:nope",
            "Loading recent folders…",
            "No folder matches",
        ),
        (
            "recent:nope",
            "Loading recent setups…",
            "No recent setup matches",
        ),
    ] {
        let (mut helm, cx) = new_launcher(cx);
        type_in(cx, query);
        assert_eq!(search_message(cx).as_deref(), Some(loading));
        answer_histories(
            &mut helm,
            cx,
            Some(history(Vec::new())),
            Some(serde_json::json!([])),
        );
        assert_eq!(search_message(cx).as_deref(), Some(miss));
    }
    let (mut helm, cx) = new_launcher(cx);
    type_in(cx, "folder:project");
    assert_eq!(
        search_message(cx).as_deref(),
        Some("Loading recent folders…")
    );
    answer_histories(
        &mut helm,
        cx,
        Some(saved_folder("/work/project")),
        Some(serde_json::json!([])),
    );
    assert_eq!(search_message(cx), None);
    assert_eq!(
        option_name(cx, 0).as_deref(),
        Some("Use this path: /work/project")
    );
}

/// A refused read of the host's history says that it failed, for both labels. A refused read of the launches into new
/// environments says so for `recent:` alone, because folders never come from it. Why: a failure presented as "no match"
/// hides that the search looked at nothing, and the user is told what works instead.
#[gpui::test]
fn a_failed_history_read_is_said_where_it_was_searched(cx: &mut TestAppContext) {
    let recent_failed =
        "Couldn't load all recent setups. Close this dialog and reopen it to try again.";
    let read = || Some(history(Vec::new()));
    let none = || Some(serde_json::json!([]));
    for (host, environments, folder) in [
        (
            None,
            none(),
            "Couldn't load recent folders. Type a path instead.",
        ),
        (read(), None, "No folder matches"),
    ] {
        let (mut helm, cx) = new_launcher(cx);
        answer_histories(&mut helm, cx, host, environments);
        type_in(cx, "folder:nope");
        assert_eq!(search_message(cx).as_deref(), Some(folder));
        test_support::select_all_text(cx);
        type_in(cx, "recent:nope");
        assert_eq!(search_message(cx).as_deref(), Some(recent_failed));
    }
}

/// With a host chosen that is not connected, both labels say that its history cannot be searched. With a new
/// environment as the destination they never speak of the host chosen before while it is not connected, and still say
/// "loading" for a connected one. With no host chosen there is no host's history to wait for. Why: the history is read
/// only over a connection, so waiting or typing again finds nothing, but a launch into a new environment does not need
/// that host at all (R-SM6K2). Where no host's read is out, `recent:` still says "loading" until the read of the setups
/// in new environments is answered, because that read alone may hold the match.
#[gpui::test]
fn a_disconnected_host_is_named_only_as_the_destination(cx: &mut TestAppContext) {
    let host2_offline = 1;
    let misses = ("No folder matches", "No recent setup matches");
    for (host, environment, (folder, recent)) in [
        (
            Some(host2_offline),
            false,
            (
                "This host isn't connected, so its recent folders can't be searched. Type a path instead.",
                "This host isn't connected, so its recent setups can't be searched.",
            ),
        ),
        (Some(host2_offline), true, misses),
        (
            Some(0),
            true,
            ("Loading recent folders…", "Loading recent setups…"),
        ),
        (None, false, misses),
    ] {
        let mut opened = if environment {
            super::environment_launch_tests::container_draft()
        } else {
            LaunchDraft::new(None, "~".into(), None)
        };
        opened.host = host.map(|position| position as i64 + 1);
        let hosts = fixture_hosts(&[host.unwrap_or(0)]);
        let mut window = cx.new_app();
        let (mut helm, cx) = launcher_with_hosts(&mut window, opened, hosts);
        read(cx, |launcher, _, cx| {
            assert_eq!(launcher.draft.target.is_some(), environment, "the premise");
            assert_eq!(
                launcher.chosen_host(cx).is_some(),
                host.is_some(),
                "the premise"
            );
        });
        cx.run_until_parked();
        let sent = helm.commands();
        let of_the_host = |path: &str| path.starts_with("/api/launch-history");
        let asks_the_host = sent.iter().any(|command| of_the_host(&command.path));
        assert_eq!(
            asks_the_host,
            host == Some(0),
            "the premise: only a connected host's history is read"
        );
        test_support::click(cx, "launcher-search-row");
        type_in(cx, "recent:nope");
        assert_eq!(
            search_message(cx).as_deref(),
            Some("Loading recent setups…"),
            "the setups in new environments are still being read"
        );
        // The helm answers in order, so with the connected host's read left out, nothing sent after it is answered
        // either. The setups in new environments were asked for before it, so only the host's read is still out.
        let mut environments_answered = false;
        for command in sent {
            if of_the_host(&command.path) {
                break;
            }
            let environments = command.path == "/api/environment-launch-history";
            environments_answered |= environments;
            helm.reply(command.id, 200, environments.then(|| serde_json::json!([])));
        }
        assert!(
            environments_answered,
            "the premise: the new environments' setups are read"
        );
        settle(cx);
        assert_eq!(search_message(cx).as_deref(), Some(recent));
        test_support::select_all_text(cx);
        type_in(cx, "folder:nope");
        assert_eq!(search_message(cx).as_deref(), Some(folder));
    }
}

/// A path typed under `folder:` can be taken while the chosen host is not connected. Why: the line that says its recent
/// folders cannot be searched tells the user to type a path instead, so that has to work right there. Specified: with
/// the path typed in place of the word, the results offer it, Enter takes it as the draft's folder, and the form's Folder
/// field shows it.
#[gpui::test]
fn a_typed_path_replaces_a_folder_search_on_a_disconnected_host(cx: &mut TestAppContext) {
    let host2_offline = 1;
    let mut opened = LaunchDraft::new(None, "~".into(), None);
    opened.host = Some(host2_offline + 1);
    let hosts = fixture_hosts(&[host2_offline as usize]);
    let (_helm, cx) = launcher_with_hosts(cx, opened, hosts);
    test_support::click(cx, "launcher-search-row");
    type_in(cx, "folder:app");
    assert_eq!(
        search_message(cx).as_deref(),
        Some(
            "This host isn't connected, so its recent folders can't be searched. Type a path instead."
        ),
        "the premise: the line that gives the advice"
    );
    test_support::select_all_text(cx);
    type_in(cx, "folder:/srv/app");
    assert_eq!(search_message(cx), None);
    assert_eq!(
        option_name(cx, 0).as_deref(),
        Some("Use this path: /srv/app")
    );
    keys(cx, "enter");
    settle(cx);
    assert_eq!(draft(cx).folder.value(), "/srv/app");
    assert_eq!(
        read(cx, |launcher, _, cx| launcher.folder.text(cx).to_string()),
        "/srv/app",
        "the Folder field follows the draft"
    );
    assert_eq!(draft(cx).host, Some(host2_offline + 1));
}

/// A reconnect replaces the history underneath a query. Template choices belong to the helm catalog, so a
/// reconnect between Down and Enter must leave the deliberately chosen template selected.
#[gpui::test]
fn a_reconnect_preserves_the_template_arrow_choice(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_launcher_with_templates(cx, None);
    answer_catalog(&mut helm, cx, Some(serde_json::json!([])));
    type_in(cx, "tl:reset");
    keys(cx, "down");
    assert_eq!(option_name(cx, 1).as_deref(), Some("Template: reset-goose"),);
    assert_eq!(option_selected(cx, 1), Some(true));

    let mut hosts = fixture_hosts(&[0]);
    let host = &mut hosts.entries[0].value;
    host["incarnation"] = serde_json::json!(host["incarnation"].as_u64().unwrap() + 1);
    helm.push(farhelm_proto::ui_channel::CollectionChanges {
        collection: hosts.collection,
        meta: hosts.meta,
        upsert: hosts.entries,
        remove: Vec::new(),
    });
    settle(cx);
    assert!(
        helm.commands()
            .iter()
            .any(|cmd| cmd.path.starts_with("/api/launch-history")),
        "the premise: the replacement connection caused another history read"
    );
    assert_eq!(option_selected(cx, 1), Some(true));
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Goose));
}

/// The default host row is still usable after the arrow-picked host goes away. Enter belongs to the explicit
/// choice even then, and another Enter reopens search so the user can choose what's left.
#[gpui::test]
fn enter_on_a_withdrawn_typed_host_does_not_take_the_default(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_with_hosts(
        cx,
        LaunchDraft::new(Some(1), "~".into(), None),
        fixture_hosts(&[0, 1, 2]),
    );
    assert!(search_focused(cx));
    type_in(cx, "host:host");
    keys(cx, "down");
    assert!(option_name(cx, 1).is_some_and(|name| name.contains("host2")));
    assert_eq!(option_selected(cx, 1), Some(true));
    cx.update(|_, cx| withdraw_presented_choice::<HostView>("2", cx));
    settle(cx);
    assert!(option_name(cx, 1).is_some_and(|name| name.contains("host3")));
    assert_eq!(option_selected(cx, 0), Some(false));
    assert!(search_focused(cx));
    keys(cx, "enter");
    assert_stale_choice(cx, "host:host");
    assert!(creates(&mut helm, cx).is_empty());
    keys(cx, "enter");
    assert!(results_shown(cx));
    keys(cx, "down enter");
    assert_eq!(draft(cx).host, Some(3));
    assert_eq!(search_text(cx), "");
    assert_eq!(name_of(cx, "launcher-search-refusal"), None);
}

/// Matching folder text on the same registry row does not identify the installation that offered it.
#[gpui::test]
fn enter_refuses_a_folder_from_the_previous_installation(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_launcher(cx);
    let answer = saved_folder("/srv/project");
    answer_history(&mut helm, cx, &answer);
    assert!(search_focused(cx));
    type_in(cx, "folder:project");
    let row = search_option(cx, 0);
    let saved = Some("Use this path: /srv/project");
    assert_eq!(name_of(cx, row).as_deref(), saved);
    keys(cx, "down");
    assert_eq!(selected_state(cx, row), Some(true));
    retarget_history_host(&mut helm, cx);
    assert_ne!(name_of(cx, row).as_deref(), saved);
    answer_history(&mut helm, cx, &answer);
    assert_eq!(name_of(cx, row).as_deref(), saved);
    assert_eq!(selected_state(cx, row), Some(false));
    let before = draft(cx).folder.value().to_owned();
    keys(cx, "enter");
    assert_stale_choice(cx, "folder:project");
    assert_eq!(draft(cx).folder.value(), &before);
    assert!(creates(&mut helm, cx).is_empty());
}

/// A catalog answer may add models or replace a past model. Unrelated changes keep the user's chosen agent.
#[gpui::test]
fn a_catalog_answer_preserves_the_arrow_choice(cx: &mut TestAppContext) {
    let (chosen_harness, picked) = arrow_then_answer(cx, |helm, cx| {
        answer_catalog(
            helm,
            cx,
            Some(serde_json::json!([{ "id": "o-cat", "harness": "codex", "efforts": [] }])),
        )
    });
    assert_eq!(
        chosen_harness,
        Some(picked),
        "Enter took the row chosen with the arrow"
    );
}

/// New with `harness` and `chosen` picked by hand, then `tl:<template>` (a template of that agent type with
/// `permissions: null`) taken with Enter and Launch pressed: checks that the template reset the permission, and returns
/// the permission the one create carried.
fn reset_by_template_and_launch(
    cx: &mut TestAppContext,
    harness: LaunchHarness,
    chosen: LaunchPermission,
    template: &str,
) -> serde_json::Value {
    let mut start = LaunchDraft::new(Some(1), "~".into(), None);
    let _ = start.choose_harness(harness, None, None);
    start.choose_permissions(Some(chosen));
    let (mut helm, cx) = launcher_with_templates_on(cx, None, start);
    answer_catalog(&mut helm, cx, Some(serde_json::json!([])));
    assert_eq!(
        draft(cx).agent.permissions,
        Some(chosen),
        "the premise: the hand choice"
    );
    type_in(cx, &format!("tl:{template}"));
    keys(cx, "enter");
    let applied = draft(cx);
    assert_eq!(applied.agent.harness, Some(harness));
    assert_eq!(
        applied.agent.permissions, None,
        "the template reset the permission"
    );
    test_support::click(cx, "launcher-launch");
    let sent = super::launch_tests::creates(&mut helm, cx);
    let [create] = &sent[..] else {
        panic!("one create, not {}", sent.len());
    };
    create.body.clone().unwrap_or_default()["launch"]["permissions"].clone()
}

/// A template's `permissions: null` is "a real template reset, not a visible permission click" (the old
/// terminal-create-idempotency spec): it puts back the agent type's own default, overriding a choice the user made by
/// hand, and the launch carries that default. Keeping the hand choice would launch with a permission the template meant
/// to clear. Specified: New with Codex and YOLO chosen by hand, `tl:reset-codex` and Enter leave the permission unset
/// (the default), and Launch sends a create with `guarded`, Codex's default.
#[gpui::test]
fn a_tl_reset_of_codexs_permission_launches_guarded(cx: &mut TestAppContext) {
    let sent = reset_by_template_and_launch(
        cx,
        LaunchHarness::Codex,
        LaunchPermission::Yolo,
        "reset-codex",
    );
    assert_eq!(sent, serde_json::json!("guarded"));
}

/// The Goose twin of the case above, whose default is the other way round (the old spec ran both): a reset must give
/// the agent type's own default, not a fixed one. Specified: New with Goose and Approve chosen by hand,
/// `tl:reset-goose` and Enter leave the permission unset, and Launch sends a create with `yolo`, Goose's default.
#[gpui::test]
fn a_tl_reset_of_gooses_permission_launches_yolo(cx: &mut TestAppContext) {
    let sent = reset_by_template_and_launch(
        cx,
        LaunchHarness::Goose,
        LaunchPermission::Approve,
        "reset-goose",
    );
    assert_eq!(sent, serde_json::json!("yolo"));
}

// ---- Templates applied over an open YOLO question -------------------------------------------------------------------

/// The templates collection for the YOLO question tests: `yolo-codex` (Codex with YOLO), `guarded` (Guarded
/// permissions), `cmd-true` (the command `true`, asserted YOLO) and `cmd-other` (another command, asserted YOLO).
fn yolo_templates() -> farhelm_proto::ui_channel::CollectionState {
    use farhelm_proto::launcher::{LaunchTemplate, LauncherKind, TemplateFields};
    use farhelm_proto::ui_channel::{Collection, CollectionState, KeyedEntry};
    let command = |name: &str, command: &str| LaunchTemplate {
        name: name.into(),
        fields: TemplateFields {
            kind: Some(LauncherKind::Command),
            command: Some(command.into()),
            yolo: Some(true),
            ..TemplateFields::default()
        },
    };
    let all = [
        LaunchTemplate {
            name: "yolo-codex".into(),
            fields: TemplateFields {
                agent: Some(LaunchHarness::Codex),
                permissions: Some(Some(LaunchPermission::Yolo)),
                ..TemplateFields::default()
            },
        },
        LaunchTemplate {
            name: "guarded".into(),
            fields: TemplateFields {
                permissions: Some(Some(LaunchPermission::Guarded)),
                ..TemplateFields::default()
            },
        },
        command("cmd-true", "true"),
        command("cmd-other", "printf second"),
    ];
    CollectionState {
        collection: Collection::Templates,
        meta: test_support::meta(&["yolo-codex", "guarded", "cmd-true", "cmd-other"]),
        entries: all
            .iter()
            .map(|template| KeyedEntry {
                key: template.name.clone(),
                value: serde_json::to_value(template).unwrap(),
            })
            .collect(),
    }
}

/// The shared body of the two YOLO question tests below: open the launcher on `draft`, press Launch and have the helm
/// refuse for YOLO; apply `same` (a template that leaves the launch as it was) and check the question stays and its
/// one-off answer sends the first create again with consent; have that refused, press Launch again for a new question;
/// apply `other` (one that changes the launch) and check the question goes; apply `same` again and check it does not
/// come back. Applying a template sends no create.
fn yolo_question_across_templates(
    cx: &mut TestAppContext,
    draft: LaunchDraft,
    same: &str,
    other: &str,
) {
    let (mut helm, cx) = launcher_with_these_templates(cx, yolo_templates(), draft);
    // Read now, so a template's application never waits for the catalog and the step after it sees it applied.
    answer_catalog(&mut helm, cx, Some(serde_json::json!([])));
    let question_up = |cx: &mut VisualTestContext| name_of(cx, "yolo-reason").is_some();
    let apply = |cx: &mut VisualTestContext, name: &str| {
        test_support::click(cx, "launcher-search-row");
        type_in(cx, &format!("tl:{name}"));
        keys(cx, "enter");
    };
    let launch = |helm: &mut farhelm_helm_client::fake::FakeHelm, cx: &mut VisualTestContext| {
        test_support::click(cx, "launcher-launch");
        let sent = super::launch_tests::creates(helm, cx);
        let [create] = &sent[..] else {
            panic!("Launch sent one create, not {}", sent.len());
        };
        create.clone()
    };

    let first = launch(&mut helm, cx);
    super::yolo_tests::refuse_for_yolo(&mut helm, cx, first.id);
    assert!(question_up(cx), "the premise: the question is up");
    apply(cx, same);
    // The premise: the template applied (the box emptied, no note says it was refused) and the launcher took no new
    // question, which would have moved focus to its Cancel.
    assert_eq!(search_text(cx), "", "the premise: {same} applied");
    assert!(
        name_of(cx, "launcher-note").is_none(),
        "the premise: nothing refused {same}"
    );
    assert!(search_focused(cx), "focus stays in the search box");
    assert!(
        question_up(cx),
        "{same} left the launch as it was, so the question stays"
    );
    assert!(
        super::launch_tests::creates(&mut helm, cx).is_empty(),
        "applying sent nothing"
    );
    test_support::click(cx, "prompt-confirm");
    let sent = super::launch_tests::creates(&mut helm, cx);
    let [consented] = &sent[..] else {
        panic!("the one-off answer sent one create, not {}", sent.len());
    };
    let mut expected = first.body.clone().expect("a create body");
    expected["confirm_yolo"] = serde_json::json!(true);
    assert_eq!(
        consented.body.as_ref(),
        Some(&expected),
        "the same create, with consent"
    );
    helm.reply(
        consented.id,
        503,
        Some(serde_json::json!("refused in this test")),
    );
    settle(cx);

    let second = launch(&mut helm, cx);
    super::yolo_tests::refuse_for_yolo(&mut helm, cx, second.id);
    assert!(question_up(cx), "the premise: a new question is up");
    apply(cx, other);
    assert!(
        !question_up(cx),
        "{other} changed the launch, so the question went"
    );
    apply(cx, same);
    assert!(!question_up(cx), "and going back does not bring it back");
    assert!(
        super::launch_tests::creates(&mut helm, cx).is_empty(),
        "nothing more was sent"
    );
}

/// An agent template applied over an open YOLO question keeps it when the launch stays the same, and retires it when
/// the permission changes (yolo-guard.spec's "template edits retain an unchanged YOLO question and retire a changed
/// one"). Why: the question answers for the launch that was sent, so an application that leaves it so must not make
/// the user launch again to be asked again. Specified: on a Codex YOLO draft, `tl:yolo-codex` keeps the question and its
/// one-off answer resends the first create with consent; `tl:guarded` retires a new question; `tl:yolo-codex` again
/// does not bring it back.
#[gpui::test]
fn an_unchanged_agent_template_keeps_the_yolo_question(cx: &mut TestAppContext) {
    yolo_question_across_templates(
        cx,
        super::yolo_tests::yolo_codex_draft(),
        "yolo-codex",
        "guarded",
    );
}

/// The Command tab's case (yolo-guard.spec's "command templates preserve equal YOLO questions and retire changed
/// commands"). Specified: on a YOLO-asserted `true`, `tl:cmd-true` keeps the question and its one-off answer resends the
/// first create with consent; `tl:cmd-other` retires a new question; `tl:cmd-true` again does not bring it back.
#[gpui::test]
fn an_unchanged_command_template_keeps_the_yolo_question(cx: &mut TestAppContext) {
    yolo_question_across_templates(
        cx,
        super::yolo_tests::yolo_command_draft(),
        "cmd-true",
        "cmd-other",
    );
}

/// The id of the search result a fresh frame names `name`, if one is drawn.
fn result_named(cx: &mut VisualTestContext, name: &str) -> Option<String> {
    test_support::frame(cx)
        .into_iter()
        .find(|node| {
            node.label.as_deref() == Some(name)
                && node
                    .element_id
                    .as_deref()
                    .is_some_and(|id| id.starts_with("launcher-search-option-"))
        })
        .and_then(|node| node.element_id.map(|id| id.to_string()))
}

/// An experimental integration's search result carries the amber Experimental badge in the wide command pane and in
/// the narrow popover alike (R-X7A0R: search results are among the places "where the user chooses the agent";
/// R-W091R, R-KJ5VF: the two layouts agree), and its accessible name says so. Why this matters: search is the keyboard
/// way to choose an agent, and a result that looked like its terminal-mode sibling would let a user pick the
/// experimental one without ever seeing the warning the chip shows.
///
/// Specified, at 1080 by 900 (the command pane) and at the minimum window size (the popover): typing `antigravity`
/// lists a result named "Agent: Antigravity (Farhelm) · Experimental" that paints the word Experimental after its
/// words, and a result named "Agent: Antigravity" that paints no badge. Highlighted with Down, where the wide row
/// also makes room for its Enter cap, the ACP result still paints its badge and "Antigravity (Farhelm)" whole, so the
/// badge never stands beside a name the row cut away.
#[gpui::test]
fn an_experimental_agents_result_is_badged_wide_and_narrow(cx: &mut TestAppContext) {
    for (layout, size) in [
        ("wide", gpui::size(gpui::px(1080.), gpui::px(900.))),
        ("narrow", crate::bootstrap::MIN_WINDOW_SIZE),
    ] {
        let (_helm, cx) = new_launcher(cx);
        cx.simulate_resize(size);
        settle(cx);
        assert_eq!(
            test_support::drawn(cx, "launcher-command-pane"),
            layout == "wide",
            "the premise: the {layout} layout"
        );
        assert!(
            search_focused(cx),
            "{layout}: the premise: the command field has focus"
        );
        type_in(cx, "antigravity");
        let acp = result_named(cx, "Agent: Antigravity (Farhelm) · Experimental")
            .unwrap_or_else(|| panic!("{layout}: the ACP result is named with its badge"));
        assert!(
            super::view_tests::shows_badge(cx, &acp),
            "{layout}: the ACP result paints its badge: {:?}",
            super::view_tests::painted_under(cx, &acp)
        );
        let plain = result_named(cx, "Agent: Antigravity")
            .unwrap_or_else(|| panic!("{layout}: the terminal-mode result is listed"));
        assert!(
            !super::view_tests::painted_under(cx, &plain)
                .iter()
                .any(|text| text.contains("Experimental")),
            "{layout}: the terminal-mode result paints no badge"
        );
        keys(cx, "down");
        assert_eq!(
            selected_state(cx, &acp),
            Some(true),
            "{layout}: the premise: Down highlighted the ACP result"
        );
        assert!(
            super::view_tests::shows_badge(cx, &acp)
                && super::view_tests::paints_words_whole(cx, &acp, "Antigravity (Farhelm)"),
            "{layout}: the highlighted ACP result paints its name and badge whole: {:?}",
            super::view_tests::painted_under(cx, &acp)
        );
    }
}

/// The id and accessible name of the first search result a fresh frame names with `start`.
fn result_starting(cx: &mut VisualTestContext, start: &str) -> Option<(String, String)> {
    test_support::frame(cx).into_iter().find_map(|node| {
        let id = node.element_id?;
        let label = node.label?;
        (id.starts_with("launcher-search-option-") && label.starts_with(start))
            .then(|| (id.to_string(), label.to_string()))
    })
}

/// Answer the launcher's opening reads in one pass: its history read (`GET /api/launch-history`) with `history`, its
/// catalog read (`GET /api/launch-catalog`) with `catalog`, and everything else with plain success. The launcher sends
/// both reads as it opens, so answering them one helper at a time does not work: whichever helper runs first answers
/// the other read with an empty body as one of the "everything else" commands, and the second helper then finds
/// nothing to answer.
fn answer_history_and_catalog(
    helm: &mut farhelm_helm_client::fake::FakeHelm,
    cx: &mut VisualTestContext,
    history: &serde_json::Value,
    catalog: &serde_json::Value,
) {
    cx.run_until_parked();
    let (mut history_read, mut catalog_read) = (false, false);
    for command in helm.commands() {
        if command.path.starts_with("/api/launch-history") {
            history_read = true;
            helm.reply(command.id, 200, Some(history.clone()));
        } else if command.path.ends_with("launch-catalog") {
            catalog_read = true;
            helm.reply(command.id, 200, Some(catalog.clone()));
        } else {
            helm.reply(command.id, 200, None);
        }
    }
    assert!(
        history_read && catalog_read,
        "the premise: the launcher read its history ({history_read}) and the catalog ({catalog_read})"
    );
    settle(cx);
}

/// With an experimental integration chosen, its model results carry the amber badge too, in the wide command pane
/// and in the narrow popover alike: a catalog model it borrows and a model only a past launch of it used (R-X7A0R,
/// R-W091R, R-KJ5VF). Why this matters: picking a model row chooses its agent type, so an unmarked model row would be a
/// way to pick the experimental agent past every badge, and the two rows are drawn by separate code in each layout.
///
/// Specified, with Antigravity (Farhelm) chosen in `/tmp`, a catalog offering the Antigravity model `gemini-4-neon` and
/// a past Antigravity (Farhelm) launch with `gemini-old`, at 1080 by 900 and at the minimum window size: typing
/// `gemini` lists a result for each model whose name ends with " · Experimental" and which paints the whole badge, and
/// the hover help of each ends with the sentence that explains the badge.
#[gpui::test]
fn an_experimental_agents_models_are_badged_wide_and_narrow(cx: &mut TestAppContext) {
    use super::recents_view_tests::{chosen, history, launched};
    use super::view_tests::{fixture_hosts, launcher_with_hosts};

    let acp = LaunchHarness::AntigravityAcp;
    let catalog = serde_json::json!([
        {"id": "gemini-4-neon", "family": "neon", "harness": "antigravity", "efforts": ["low", "high"]},
    ]);
    for (layout, size) in [
        ("wide", gpui::size(gpui::px(1080.), gpui::px(900.))),
        ("narrow", crate::bootstrap::MIN_WINDOW_SIZE),
    ] {
        let mut draft = LaunchDraft::new(Some(1), "/tmp".into(), None);
        draft.choose_harness(acp, None, None);
        let (mut helm, cx) = launcher_with_hosts(cx, draft, fixture_hosts(&[0]));
        answer_history_and_catalog(
            &mut helm,
            cx,
            &history(vec![launched(
                "/tmp",
                &chosen(acp, Some("gemini-old"), None, None),
            )]),
            &catalog,
        );
        cx.simulate_resize(size);
        settle(cx);
        assert_eq!(
            test_support::drawn(cx, "launcher-command-pane"),
            layout == "wide",
            "the premise: the {layout} layout"
        );
        assert!(
            search_focused(cx),
            "{layout}: the premise: the command field has focus"
        );
        type_in(cx, "gemini");
        for model in ["Model: gemini-4-neon", "Model: gemini-old"] {
            let (id, label) =
                result_starting(cx, model).unwrap_or_else(|| panic!("{layout}: {model} is listed"));
            assert!(
                label.ends_with(" · Experimental"),
                "{layout}: {model} is named with its badge: {label}"
            );
            assert!(
                super::view_tests::shows_badge(cx, &id),
                "{layout}: {model} paints its whole badge: {:?}",
                super::view_tests::painted_under(cx, &id)
            );
            // The hover helper takes a `&'static str` selector; a result's id names its model, so leak this one.
            let id: &'static str = id.leak();
            let help = super::recents_view_tests::recent_help(cx, id);
            assert!(
                help.as_deref()
                    .is_some_and(|help| help.ends_with(super::words::EXPERIMENTAL_HINT)),
                "{layout}: {model}'s hover help explains the badge: {help:?}"
            );
        }
    }
}

/// Two experimental models whose long IDs differ only at the end, and a past launch's model with a long ID, stay
/// distinguishable in the narrow popover: each result paints its whole ID, its agent suffix and its whole badge, none of
/// them cut to an ellipsis or clipped (R-X7A0R, R-W091R). Why this matters: a narrow badged result used to cut its
/// words' tail beside the badge, so two such models drew identically, a user could not tell which one a click would
/// pick, and a past launch's model lost the "past launch" note that says where it came from. Only real glyph widths
/// say where a line runs out, so this runs on the real text system (R-VE9DD).
///
/// Specified, at the minimum window size with Antigravity (Farhelm) chosen in `/tmp`, a catalog offering two
/// Antigravity models whose IDs share a prefix of more than a hundred characters and end in `alpha` and `beta`, and a
/// past Antigravity (Farhelm) launch with the same prefix ending in `gamma`: typing `gemini` lists the two catalog
/// models, and typing on to the past launch's whole ID lists it; each result's words run past one line (the premise:
/// otherwise a tail cut would not show), and each paints a text line holding its whole ID and one holding
/// "Antigravity (Farhelm)", plus one holding "past launch" for `gamma`, all unclipped, along with the whole badge.
#[test]
fn long_experimental_model_ids_stay_whole_in_the_narrow_results() {
    use super::recents_view_tests::{chosen, history, launched};
    use super::view_tests::{fixture_hosts, launcher_with_hosts, paints_words_whole, shows_badge};

    let acp = LaunchHarness::AntigravityAcp;
    let prefix = format!("gemini-{}", "shared-prefix-".repeat(8));
    let ids = [format!("{prefix}alpha"), format!("{prefix}beta")];
    let past = format!("{prefix}gamma");
    let catalog = serde_json::Value::Array(
        ids.iter()
            .map(|id| serde_json::json!({"id": id, "family": "neon", "harness": "antigravity", "efforts": ["low"]}))
            .collect(),
    );
    super::view_tests::with_real_text_system(|cx| {
        let mut draft = LaunchDraft::new(Some(1), "/tmp".into(), None);
        draft.choose_harness(acp, None, None);
        let (mut helm, cx) = launcher_with_hosts(cx, draft, fixture_hosts(&[0]));
        answer_history_and_catalog(
            &mut helm,
            cx,
            &history(vec![launched(
                "/tmp",
                &chosen(acp, Some(&past), None, None),
            )]),
            &catalog,
        );
        cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
        settle(cx);
        assert!(
            !test_support::drawn(cx, "launcher-command-pane"),
            "the premise: the narrow layout"
        );
        assert!(
            search_focused(cx),
            "the premise: the command field has focus"
        );
        // Three results this tall overflow the popover's height, so the past launch is checked on a query of its own:
        // extending `gemini` to its whole ID lists it alone, instead of scrolled partly out of view. Its suffix is
        // checked part by part, since a line may wrap between the agent and "past launch".
        let agent = "Antigravity (Farhelm)";
        let passes = [
            (
                "gemini",
                vec![(&ids[0], vec![agent]), (&ids[1], vec![agent])],
            ),
            (
                &past["gemini".len()..],
                vec![(&past, vec![agent, "past launch"])],
            ),
        ];
        for (typed, cases) in passes {
            type_in(cx, typed);
            for (id, suffixes) in cases {
                let (row, _) = result_starting(cx, &format!("Model: {id}"))
                    .unwrap_or_else(|| panic!("{id} is listed"));
                assert!(
                    runs_past_one_line(cx, &row, id),
                    "the premise: {id}'s words do not fit one line: {:?}",
                    super::view_tests::texts_under(cx, &row)
                );
                assert!(
                    paints_words_whole(cx, &row, id)
                        && suffixes
                            .iter()
                            .all(|suffix| paints_words_whole(cx, &row, suffix))
                        && shows_badge(cx, &row),
                    "{id} paints its whole ID, {suffixes:?} and badge: {:?}",
                    super::view_tests::painted_under(cx, &row)
                );
            }
        }
    });
}

/// The template half of the case above: two experimental templates whose long names differ only at the end stay
/// distinguishable in the narrow `tl:` results, each painting its whole name and its whole badge (R-X7A0R, R-W091R).
/// Why this matters: template rows build their words apart from model rows, and a template name may run to 128 bytes,
/// so a narrow badged template row could cut away the only part that tells two templates apart. Real glyph widths
/// decide where the line runs out (R-VE9DD).
///
/// Specified, at the minimum window size with templates choosing Antigravity (Farhelm) whose names share a prefix of
/// more than a hundred characters and end in `alpha` and `beta`: typing `tl:acp-shared` lists a result for each, each
/// result's name runs past one line (the premise), and each paints a text line holding its whole name, unclipped,
/// along with the whole badge.
#[test]
fn long_experimental_template_names_stay_whole_in_the_narrow_results() {
    use super::view_tests::{paints_words_whole, shows_badge};

    let prefix = format!("acp-{}", "shared-prefix-".repeat(8));
    let names = [format!("{prefix}alpha"), format!("{prefix}beta")];
    super::view_tests::with_real_text_system(|cx| {
        let (mut helm, cx) = launcher_with_these_templates(
            cx,
            templates_choosing(&[
                (&names[0], LaunchHarness::AntigravityAcp),
                (&names[1], LaunchHarness::AntigravityAcp),
            ]),
            LaunchDraft::new(Some(1), "~".into(), None),
        );
        answer_catalog(&mut helm, cx, Some(serde_json::json!([])));
        cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
        settle(cx);
        assert!(
            !test_support::drawn(cx, "launcher-command-pane"),
            "the premise: the narrow layout"
        );
        type_in(cx, "tl:acp-shared");
        for name in &names {
            let (row, _) = result_starting(cx, &format!("Template: {name}"))
                .unwrap_or_else(|| panic!("{name} is listed"));
            assert!(
                runs_past_one_line(cx, &row, name),
                "the premise: {name} does not fit one line: {:?}",
                super::view_tests::texts_under(cx, &row)
            );
            assert!(
                paints_words_whole(cx, &row, name) && shows_badge(cx, &row),
                "{name} paints its whole name and badge: {:?}",
                super::view_tests::painted_under(cx, &row)
            );
        }
    });
}

/// Whether the text line under `row` that holds `words` was laid out over more than one line, measured against the
/// badge's own one-line text. The long-name tests need this as their premise: a name that fits on one line passes
/// whether the row wraps or cuts its tail, so without it a wider popover or a narrower font would leave those tests
/// unable to catch the cut they exist for. A line cut to an ellipsis no longer holds `words`, so it counts as not
/// wrapped, and the premise fails with the painted lines in the message instead of the main assertion.
fn runs_past_one_line(cx: &mut VisualTestContext, row: &str, words: &str) -> bool {
    let texts = super::view_tests::texts_under(cx, row);
    let height =
        |found: Option<&gpui::DriverText>| found.map(|text| text.bounds.size.height.as_f32());
    let words_height = height(texts.iter().find(|text| text.text.contains(words)));
    let badge_height = height(
        texts
            .iter()
            .find(|text| text.text.as_ref() == super::words::EXPERIMENTAL_BADGE),
    );
    matches!((words_height, badge_height), (Some(words), Some(badge)) if words > 1.5 * badge)
}

/// A templates collection holding `acp-review`, which chooses Antigravity (Farhelm), and `codex-review`, which chooses
/// Codex, for the experimental template test.
fn experimental_templates() -> farhelm_proto::ui_channel::CollectionState {
    templates_choosing(&[
        ("acp-review", LaunchHarness::AntigravityAcp),
        ("codex-review", LaunchHarness::Codex),
    ])
}

/// A templates collection holding one template per `(name, agent)` pair, in that order, each choosing only its agent
/// type: the fixture for tests about how a template's row marks the agent it chooses.
fn templates_choosing(all: &[(&str, LaunchHarness)]) -> farhelm_proto::ui_channel::CollectionState {
    use farhelm_proto::launcher::{LaunchTemplate, TemplateFields};
    use farhelm_proto::ui_channel::{Collection, CollectionState, KeyedEntry};
    let names: Vec<&str> = all.iter().map(|(name, _)| *name).collect();
    CollectionState {
        collection: Collection::Templates,
        meta: test_support::meta(&names),
        entries: all
            .iter()
            .map(|(name, agent)| {
                let template = LaunchTemplate {
                    name: (*name).into(),
                    fields: TemplateFields {
                        agent: Some(*agent),
                        ..TemplateFields::default()
                    },
                };
                KeyedEntry {
                    key: template.name.clone(),
                    value: serde_json::to_value(&template).unwrap(),
                }
            })
            .collect(),
    }
}

/// A template that chooses an experimental integration is marked wherever the launcher lists it: in the start column
/// and in `tl:` results, wide and narrow (R-X7A0R; R-W091R, R-KJ5VF: the two layouts agree). Why this matters: applying
/// the template chooses its agent type, and the start column's summary names the agent, so an unmarked row would
/// name the experimental agent without its badge and offer a way to pick it past every warning.
///
/// Specified, with templates `acp-review` (Antigravity (Farhelm)) and `codex-review` (Codex): in the wide start column,
/// `launcher-template-acp-review` is named "Template: acp-review · Experimental", paints the whole badge, and its hover
/// help opens with the sentence explaining it, ahead of the summary whose length the template decides, while `launcher-template-codex-review` is named plainly and paints no
/// badge. At 1080 by 900 and at the minimum window size, `tl:review` lists "Template: acp-review · Experimental"
/// painting the whole badge and "Template: codex-review" without one.
#[gpui::test]
fn an_experimental_template_is_badged_in_the_start_column_and_results(cx: &mut TestAppContext) {
    for (layout, size) in [
        ("wide", gpui::size(gpui::px(1080.), gpui::px(900.))),
        ("narrow", crate::bootstrap::MIN_WINDOW_SIZE),
    ] {
        let (mut helm, cx) = launcher_with_these_templates(
            cx,
            experimental_templates(),
            LaunchDraft::new(Some(1), "~".into(), None),
        );
        answer_catalog(&mut helm, cx, Some(serde_json::json!([])));
        cx.simulate_resize(size);
        settle(cx);
        assert_eq!(
            test_support::drawn(cx, "launcher-command-pane"),
            layout == "wide",
            "the premise: the {layout} layout"
        );
        if layout == "wide" {
            let acp = "launcher-template-acp-review";
            assert_eq!(
                name_of(cx, acp).as_deref(),
                Some("Template: acp-review · Experimental")
            );
            assert!(
                super::view_tests::shows_badge(cx, acp),
                "the start column's template paints its whole badge: {:?}",
                super::view_tests::painted_under(cx, acp)
            );
            let help = super::recents_view_tests::recent_help(cx, acp);
            assert!(
                help.as_deref()
                    .is_some_and(|help| help.starts_with(super::words::EXPERIMENTAL_HINT)),
                "the template's hover help explains the badge ahead of its summary: {help:?}"
            );
            let codex = "launcher-template-codex-review";
            assert_eq!(
                name_of(cx, codex).as_deref(),
                Some("Template: codex-review")
            );
            assert!(
                !super::view_tests::painted_under(cx, codex)
                    .iter()
                    .any(|text| text.contains("Experimental")),
                "a terminal-mode agent's template paints no badge"
            );
        }
        assert!(
            search_focused(cx),
            "{layout}: the premise: the command field has focus"
        );
        type_in(cx, "tl:review");
        let acp = result_named(cx, "Template: acp-review · Experimental")
            .unwrap_or_else(|| panic!("{layout}: the ACP template is named with its badge"));
        assert!(
            super::view_tests::shows_badge(cx, &acp),
            "{layout}: the ACP template result paints its whole badge: {:?}",
            super::view_tests::painted_under(cx, &acp)
        );
        let codex = result_named(cx, "Template: codex-review")
            .unwrap_or_else(|| panic!("{layout}: the Codex template is listed plainly"));
        assert!(
            !super::view_tests::painted_under(cx, &codex)
                .iter()
                .any(|text| text.contains("Experimental")),
            "{layout}: the Codex template result paints no badge"
        );
    }
}
