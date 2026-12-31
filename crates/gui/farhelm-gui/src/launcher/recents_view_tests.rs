//! Tests of recent setups in the real launcher's command pane over the helm client's fake: when they show, what a row says,
//! and what a click and Enter on a row do. The rules for which setups and in what order are `recents_tests`'.
//!
//! Ported from the composer cases of the old `e2e/tests/sidebar.spec.ts` at reference commit `24bc0580` ("composer
//! recent slots appear only with matches", "composer Enter on a focused recent launches the filled setup", "composer
//! recent rows lead with the harness"), and the Replace with hint of `replace.spec.ts`.

use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_proto::ui_channel::HostView;
use farhelm_proto::{
    LaunchEffort, LaunchHarness, LaunchPermission, LaunchSelection, RETIRED_CONTAINER_REASON,
    RestartOffer,
};
use gpui::{TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use super::draft::{LaunchDraft, Tab};
use super::search_view_tests::assert_stale_choice;
use super::view_tests::{
    click_in_body, click_recent, codex, draft, fixture_hosts, launcher_with_hosts, name_of,
    recent_name, recent_row, recent_selected, retarget_history_host, search_focused, search_option,
};
use crate::test_support::{self, keys, settle, withdraw_presented_choice};

/// `harness` launched with `model`, `effort` and `permissions`.
pub(super) fn chosen(
    harness: LaunchHarness,
    model: Option<&str>,
    effort: Option<LaunchEffort>,
    permissions: Option<LaunchPermission>,
) -> LaunchSelection {
    LaunchSelection {
        custom_agent: None,
        harness,
        model: model.map(str::to_owned),
        effort: effort.map(Into::into),
        permissions,
        permission_flags: None,
        guarded_reviewer: None,
        workspace_trust: None,
        wrapper_prefix: None,
        container: None,
    }
}

/// One launch in the helm's history, of `selection` in the folder `cwd`.
pub(super) fn launched(cwd: &str, selection: &LaunchSelection) -> Value {
    json!({
        "host": 1,
        "github_repo": null,
        "canonical_cwd": cwd,
        "cwd": cwd,
        "selection": serde_json::to_value(selection).unwrap(),
        "created_at": 1,
        "creation_seq": null,
    })
}

/// The helm's history answer holding `launches`, newest first.
pub(super) fn history(launches: Vec<Value>) -> Value {
    json!({ "launches": launches, "folders": [], "checkout_config_revision": 1 })
}

/// Answer every command the window sent since the last call: the history read with `answer`, the rest with no body.
pub(super) fn answer_history(helm: &mut FakeHelm, cx: &mut VisualTestContext, answer: &Value) {
    cx.run_until_parked();
    let mut read = false;
    for command in helm.commands() {
        if command.path.starts_with("/api/launch-history") {
            read = true;
            helm.reply(command.id, 200, Some(answer.clone()));
        } else {
            helm.reply(command.id, 200, None);
        }
    }
    assert!(read, "the premise: the launcher read the history");
    settle(cx);
}

/// The creates (`POST /api/sessions`) the window sent since the last call; everything else is answered with no body.
pub(super) fn creates(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> Vec<FakeCommand> {
    cx.run_until_parked();
    let mut creates = Vec::new();
    for command in helm.commands() {
        if command.path == "/api/sessions" {
            creates.push(command);
        } else {
            helm.reply(command.id, 200, None);
        }
    }
    creates
}

/// Whether the pane has a Recent group. The template list remains available without it.
fn strip_shown(cx: &mut VisualTestContext) -> bool {
    name_of(cx, "launcher-recent-heading").is_some()
}

/// The YOLO Codex setup and the default Claude one, both in `/tmp`.
pub(crate) fn two_setups() -> Value {
    history(vec![
        launched(
            "/tmp",
            &chosen(
                LaunchHarness::Codex,
                Some("enter-model"),
                Some(LaunchEffort::High),
                Some(LaunchPermission::Yolo),
            ),
        ),
        launched("/tmp", &chosen(LaunchHarness::Claude, None, None, None)),
    ])
}

/// Two otherwise identical setups whose flags share several lines. The last argument is the only way to tell
/// the saved approvals apart, and the short wrapper must still have room in the row.
pub(crate) fn custom_flag_setups() -> Value {
    repeated_flag_setups(1)
}

/// A longer common prefix makes the footer itself scroll. Use exactly the same choices as the short fixture.
fn repeated_flag_setups(repeats: usize) -> Value {
    let setup = |policy: &str| {
        let mut selection = chosen(
            LaunchHarness::Codex,
            None,
            None,
            Some(LaunchPermission::Custom),
        );
        selection.wrapper_prefix = Some(vec!["env".into(), "CI=1".into()]);
        let mut flags: Vec<_> = [
            "--allow-workspace-reads",
            "--allow-project-edits",
            "--deny-outside-workspace",
            "--deny-network-by-default",
            "--confirm-before-running-tools",
        ]
        .repeat(repeats)
        .into_iter()
        .map(str::to_owned)
        .collect();
        if repeats > 1 {
            flags.push(format!("--allowed-path={}", "fixture-scope/".repeat(18)));
        }
        flags.push(policy.to_owned());
        selection.permission_flags = Some(flags);
        launched("/tmp", &selection)
    };
    history(vec![
        setup("--policy=review-only"),
        setup("--policy=ask-every-time"),
    ])
}

/// Down moves between indistinguishable summaries in the empty command pane. The footer identifies the setup
/// before Enter launches it, even when the last argument would not fit in the row.
#[gpui::test]
fn wide_recents_show_custom_flags_before_enter(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_in_tmp(cx, &custom_flag_setups());
    assert!(test_support::drawn(cx, "launcher-command-pane"));
    let rows = [recent_row(cx, 0), recent_row(cx, 1)];
    assert_recent_flag_choices(cx, rows);
    assert!(name_of(cx, "launcher-recent-permission-flags").is_none());
    keys(cx, "down");
    assert_recent_flag_detail(cx, "launcher-recents", rows[0], "--policy=review-only");
    keys(cx, "down");
    assert_recent_flag_detail(cx, "launcher-recents", rows[1], "--policy=ask-every-time");
    assert!(creates(&mut helm, cx).is_empty());
    keys(cx, "enter");
    let sent = creates(&mut helm, cx);
    let [create] = &sent[..] else {
        panic!("expected one launch from the highlighted setup, got {sent:?}");
    };
    assert_eq!(
        create.body.as_ref().unwrap()["launch"]["permission_flags"]
            .as_array()
            .unwrap()
            .last(),
        Some(&json!("--policy=ask-every-time"))
    );
}

/// Typed results in the narrow window keep their own pinned footer. Enter fills the selection without launching.
#[gpui::test]
fn narrow_recent_search_shows_custom_flags_before_enter(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_in_tmp(cx, &custom_flag_setups());
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    settle(cx);
    assert!(!test_support::drawn(cx, "launcher-command-pane"));
    assert!(search_focused(cx));
    super::search_view_tests::type_in(cx, "recent:codex");
    let rows = [search_option(cx, 0), search_option(cx, 1)];
    assert_recent_flag_choices(cx, rows);
    assert_recent_flag_detail(
        cx,
        "launcher-search-results-viewport",
        rows[0],
        "--policy=review-only",
    );
    keys(cx, "down");
    assert_recent_flag_detail(
        cx,
        "launcher-search-results-viewport",
        rows[1],
        "--policy=ask-every-time",
    );
    assert!(creates(&mut helm, cx).is_empty());
    keys(cx, "enter");
    let flags = farhelm_proto::split_permission_flags(&draft(cx).agent.permission_flags).unwrap();
    assert_eq!(
        flags.last().map(String::as_str),
        Some("--policy=ask-every-time")
    );
    assert!(name_of(cx, "launcher-recent-permission-flags").is_none());
    assert!(creates(&mut helm, cx).is_empty());
}

/// Long flags must leave both the selected row and the command field usable at the shortest wide window height.
#[gpui::test]
fn wide_recent_flag_overflow_pages_without_moving_the_choice(cx: &mut TestAppContext) {
    assert_can_page_recent_flags(cx, false);
}

/// The narrow popover measures itself differently from the wide pane. It still owns the same independent scroll.
#[gpui::test]
fn narrow_recent_flag_overflow_pages_without_moving_the_choice(cx: &mut TestAppContext) {
    assert_can_page_recent_flags(cx, true);
}

/// Prove the last word is clipped initially, then reveal it using only the command field's page keys.
fn assert_can_page_recent_flags(cx: &mut TestAppContext, narrow: bool) {
    let (mut helm, cx) = new_in_tmp(cx, &repeated_flag_setups(6));
    let minimum = crate::bootstrap::MIN_WINDOW_SIZE;
    let (first, second) = if narrow {
        cx.simulate_resize(minimum);
        settle(cx);
        assert!(!test_support::drawn(cx, "launcher-command-pane"));
        assert!(search_focused(cx));
        super::search_view_tests::type_in(cx, "recent:codex");
        (search_option(cx, 0), search_option(cx, 1))
    } else {
        cx.simulate_resize(gpui::size(gpui::px(1080.), minimum.height));
        settle(cx);
        assert!(test_support::drawn(cx, "launcher-command-pane"));
        assert!(search_focused(cx));
        (recent_row(cx, 0), recent_row(cx, 1))
    };
    assert_recent_flag_choices(cx, [first, second]);
    if !narrow {
        keys(cx, "down");
    }
    assert!(
        test_support::frame(cx).iter().any(|node| {
            node.element_id.as_deref() == Some(first)
                && node.selected == Some(true)
                && node.visible_bounds == node.bounds
                && !node.visible_bounds.is_empty()
        }),
        "the viewport still shows the entire selected row"
    );
    let first_block = recent_flags_block(cx, "--policy=review-only");
    assert_eq!(first_block.visible_bounds.top(), first_block.bounds.top());
    assert!(
        first_block.visible_bounds.bottom() < first_block.bounds.bottom(),
        "the fixture must require scrolling to the last word"
    );
    // This fixture's prefix and its long path fit in fewer than sixteen pages in either viewport.
    let mut block = first_block;
    for _ in 0..16 {
        if block.visible_bounds.bottom() == block.bounds.bottom() {
            break;
        }
        let previous = block.bounds.top();
        keys(cx, "pagedown");
        block = recent_flags_block(cx, "--policy=review-only");
        assert!(
            block.bounds.top() < previous,
            "Page Down scrolled the detail"
        );
    }
    assert_eq!(
        block.visible_bounds.bottom(),
        block.bounds.bottom(),
        "the last flag is visible"
    );
    assert!(!block.visible_bounds.is_empty());
    assert!(recent_highlighted(cx, first));
    assert!(search_focused(cx));
    let previous = block.bounds.top();
    keys(cx, "pageup");
    assert!(recent_flags_block(cx, "--policy=review-only").bounds.top() > previous);
    assert!(recent_highlighted(cx, first));
    assert!(search_focused(cx));
    keys(cx, "pagedown");
    let scrolled = recent_flags_block(cx, "--policy=review-only");
    assert!(
        scrolled.visible_bounds.top() > scrolled.bounds.top(),
        "the previous choice still has an offset when the highlight moves"
    );
    keys(cx, "down");
    assert!(recent_highlighted(cx, second));
    let second_block = recent_flags_block(cx, "--policy=ask-every-time");
    assert_eq!(
        second_block.visible_bounds.top(),
        second_block.bounds.top(),
        "a new choice starts at its first flag"
    );
    assert!(creates(&mut helm, cx).is_empty());
}

/// Witness both saved choices before moving the highlight. Their accessibility labels already include all
/// the flags and the wrapper. The keyboard footer gives the same distinction in painted text.
fn assert_recent_flag_choices(cx: &mut VisualTestContext, rows: [&'static str; 2]) {
    assert!(search_focused(cx));
    for (row, policy) in rows
        .into_iter()
        .zip(["--policy=review-only", "--policy=ask-every-time"])
    {
        let name = name_of(cx, row).expect("both setups are offered");
        assert!(
            name.contains("Codex") && name.contains("Permissions: Custom"),
            "{name}"
        );
        assert!(
            name.contains("Wrapper: env CI=1") && name.contains(policy),
            "{name}"
        );
    }
}

/// Check the painted text block. The renderer records all wrapped lines as one block, even if the last is clipped.
fn assert_recent_flag_detail(
    cx: &mut VisualTestContext,
    list: &'static str,
    row: &'static str,
    last: &str,
) {
    assert!(recent_highlighted(cx, row));
    assert!(search_focused(cx));
    let flags = recent_flags_block(cx, last);
    assert!(
        flags.bounds.size.height > crate::theme::metrics::TEXT_SM * 2.,
        "the long flag list wraps: {flags:?}"
    );
    assert_eq!(
        flags.visible_bounds, flags.bounds,
        "the flag tail remains in view"
    );
    assert!(
        flags.bounds.top() >= test_support::bounds(cx, list).bottom(),
        "the flags are below the scroll viewport"
    );
}

/// Read painted text at the last rendered offset. The record keeps the full text even when its bounds are clipped.
fn recent_flags_block(cx: &mut VisualTestContext, last: &str) -> gpui::DriverText {
    crate::session_list::host_rail::tests::texts_within(
        &test_support::frame(cx),
        "launcher-recent-permission-flags",
    )
    .into_iter()
    .find(|block| block.text.contains(last))
    .expect("the highlighted setup supplies its last argument")
}

/// Two otherwise identical Guarded Codex setups whose wrapper prefixes differ in one word with long common text on
/// both sides of it: the narrow row's middle ellipsis and the wide row's end cut each hide that word, so only the
/// detail footer can tell the two apart in painted text.
fn wrapper_setups() -> Value {
    let setup = |network: &str| {
        let mut selection = chosen(LaunchHarness::Codex, None, None, None);
        selection.wrapper_prefix = Some(wrapper_words(network).map(str::to_owned).to_vec());
        launched("/tmp", &selection)
    };
    history(vec![setup("--net=off"), setup("--net=on")])
}

/// The saved wrapper words of one [`wrapper_setups`] entry, with `network` as the only word that differs.
fn wrapper_words(network: &str) -> [&str; 6] {
    [
        "sandbox-run",
        "--profile=fixture-project-alpha",
        "--mount=/var/cache/fixture-scope/shared/build-artifacts",
        network,
        "--mount=/var/cache/fixture-scope/shared/package-downloads",
        "--",
    ]
}

/// The fixture's premise, in painted text: neither `rows` shows the word that tells the setups apart, so the footer
/// is the only painted place a keyboard user can read it. Without this, a wider row or a smaller font could quietly
/// turn the wrapper tests into checks of a case the rows already handle.
fn assert_rows_hide_network_word(cx: &mut VisualTestContext, rows: [&str; 2]) {
    let frame = test_support::frame(cx);
    for row in rows {
        let painted = crate::session_list::host_rail::tests::texts_within(&frame, row);
        assert!(!painted.is_empty(), "{row} paints its summary");
        assert!(
            painted.iter().all(|block| !block.text.contains("--net=")),
            "{row} must cut the distinguishing word: {painted:?}"
        );
    }
}

/// The painted wrapper block of the highlighted setup, found by a word it must contain.
fn recent_wrapper_block(cx: &mut VisualTestContext, word: &str) -> gpui::DriverText {
    crate::session_list::host_rail::tests::texts_within(
        &test_support::frame(cx),
        "launcher-recent-wrapper-prefix",
    )
    .into_iter()
    .find(|block| block.text.contains(word))
    .expect("the highlighted setup's footer shows its wrapper")
}

/// The highlighted `row` is the one the footer describes: its wrapper, whose distinguishing word is `word`, is painted
/// whole and wrapped, in view, below the results `list`, and the setups' Custom flags section is absent because neither
/// setup has any.
fn assert_recent_wrapper_detail(
    cx: &mut VisualTestContext,
    list: &'static str,
    row: &'static str,
    word: &str,
) {
    assert!(recent_highlighted(cx, row));
    assert!(search_focused(cx));
    let wrapper = recent_wrapper_block(cx, word);
    // Host text is direction-isolated (R-V21EK), so the painted block carries isolate marks around the words.
    let words = wrapper.text.trim_matches(['\u{2066}', '\u{2069}']);
    assert_eq!(
        words,
        wrapper_words(word).join(" "),
        "the footer shows the whole prefix"
    );
    assert!(
        wrapper.bounds.size.height > crate::theme::metrics::TEXT_SM * 2.,
        "the long prefix wraps: {wrapper:?}"
    );
    assert_eq!(
        wrapper.visible_bounds, wrapper.bounds,
        "the whole wrapper is in view"
    );
    assert!(
        wrapper.bounds.top() >= test_support::bounds(cx, list).bottom(),
        "the wrapper is below the scroll viewport"
    );
    assert!(name_of(cx, "launcher-recent-permission-flags").is_none());
}

/// Why: two recent setups that differ only inside a long wrapper prefix look the same on their rows, and Enter on a
/// highlighted empty-field recent launches it at once (R-Q6GC6), so a keyboard user must be able to read the whole
/// prefix before pressing it. What (R-BW6CV): Down highlights each setup in the wide pane, the footer below the results
/// paints that setup's complete wrapper prefix, and Enter launches the highlighted setup with its own prefix.
#[gpui::test]
fn wide_recents_show_long_wrapper_prefixes_before_enter(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_in_tmp(cx, &wrapper_setups());
    assert!(test_support::drawn(cx, "launcher-command-pane"));
    let rows = [recent_row(cx, 0), recent_row(cx, 1)];
    for (row, word) in rows.into_iter().zip(["--net=off", "--net=on"]) {
        let name = name_of(cx, row).expect("both setups are offered");
        assert!(name.contains(word), "the premise: {name}");
    }
    assert_rows_hide_network_word(cx, rows);
    assert!(name_of(cx, "launcher-recent-wrapper-prefix").is_none());
    keys(cx, "down");
    assert_recent_wrapper_detail(cx, "launcher-recents", rows[0], "--net=off");
    keys(cx, "down");
    assert_recent_wrapper_detail(cx, "launcher-recents", rows[1], "--net=on");
    assert!(creates(&mut helm, cx).is_empty());
    keys(cx, "enter");
    let sent = creates(&mut helm, cx);
    let [create] = &sent[..] else {
        panic!("expected one launch from the highlighted setup, got {sent:?}");
    };
    let wrapper = &create.body.as_ref().unwrap()["launch"]["wrapper_prefix"];
    assert!(
        wrapper
            .as_array()
            .is_some_and(|words| words.contains(&json!("--net=on"))),
        "the highlighted setup launched: {wrapper}"
    );
}

/// Why: the narrow window's typed results middle-ellipsize the wrapper at a fixed width, which hides exactly the
/// word that tells these setups apart. What (R-BW6CV): with `recent:` results open in the narrow popover, the footer
/// paints the highlighted setup's whole prefix, following Down, and Enter fills the form with that setup's prefix.
#[gpui::test]
fn narrow_recent_search_shows_long_wrapper_prefixes_before_enter(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_in_tmp(cx, &wrapper_setups());
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    settle(cx);
    assert!(!test_support::drawn(cx, "launcher-command-pane"));
    assert!(search_focused(cx));
    super::search_view_tests::type_in(cx, "recent:codex");
    // Typed results are keyed by their choice, not their slot, so the rows are found by position among the options.
    let rows = [search_option(cx, 0), search_option(cx, 1)];
    assert_rows_hide_network_word(cx, rows);
    assert_recent_wrapper_detail(cx, "launcher-search-results-viewport", rows[0], "--net=off");
    keys(cx, "down");
    assert_recent_wrapper_detail(cx, "launcher-search-results-viewport", rows[1], "--net=on");
    assert!(creates(&mut helm, cx).is_empty());
    keys(cx, "enter");
    let wrapper = draft(cx).agent.wrapper;
    assert!(
        wrapper.split(' ').any(|word| word == "--net=on"),
        "Enter filled the highlighted setup's wrapper: {wrapper}"
    );
    assert!(name_of(cx, "launcher-recent-wrapper-prefix").is_none());
    assert!(creates(&mut helm, cx).is_empty());
}

/// Why: Enter on a highlighted empty-field recent setup launches it at once (R-Q6GC6). If the window narrows and hides
/// the start column between the highlight and the Enter, the Enter must not launch, and dropping it silently leaves the
/// user thinking the key was missed. What (R-WHFSN): in New with Codex chosen (so the main action could launch too),
/// with the saved Codex setup highlighted and shown in the wide column, narrowing and pressing Enter before the narrow
/// frame is presented launches nothing, leaves the draft as it was, and shows the vanished-choice notice with the
/// field still empty and focused. A fresh Enter after presentation launches the form as it stands, not the setup.
#[gpui::test]
fn narrowing_over_a_highlighted_recent_explains_the_lost_choice(cx: &mut TestAppContext) {
    let mut draft_codex = LaunchDraft::new(Some(1), "/tmp".into(), None);
    draft_codex.choose_harness(LaunchHarness::Codex, None, None);
    let (mut helm, cx) = launcher_with_hosts(cx, draft_codex, fixture_hosts(&[0]));
    answer_history(&mut helm, cx, &two_setups());
    assert!(test_support::drawn(cx, "launcher-command-pane"));
    keys(cx, "down");
    test_support::show_next_frame(cx);
    assert_eq!(recent_selected(cx, 0), Some(true));
    assert!(
        recent_name(cx, 0).is_some_and(|name| name.contains("enter-model")),
        "the premise: the highlighted setup saved a model the form does not have"
    );
    let before = draft(cx);
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    assert!(cx.debug_bounds("launcher-command-pane").is_none());
    assert_eq!(name_of(cx, "launcher-search-refusal"), None);
    // Raw input, so the Enter beats presentation of the narrow frame.
    cx.simulate_keystrokes("enter");
    assert!(creates(&mut helm, cx).is_empty());
    assert_eq!(draft(cx), before);
    assert_stale_choice(cx, "");
    keys(cx, "enter");
    let sent = creates(&mut helm, cx);
    let [create] = &sent[..] else {
        panic!("expected one launch of the form after presentation, got {sent:?}");
    };
    let launch = &create.body.as_ref().unwrap()["launch"];
    assert_eq!(launch["harness"], "codex");
    assert_ne!(
        launch["model"], "enter-model",
        "the lost setup was not applied"
    );
}

/// New on host1 in `/tmp` with `answer` as its history.
pub(super) fn new_in_tmp<'a>(
    cx: &'a mut TestAppContext,
    answer: &Value,
) -> (FakeHelm, &'a mut VisualTestContext) {
    let (mut helm, cx) = launcher_with_hosts(
        cx,
        LaunchDraft::new(Some(1), "/tmp".into(), None),
        fixture_hosts(&[0]),
    );
    answer_history(&mut helm, cx, answer);
    (helm, cx)
}

/// The strip shows only while some setup matches the draft, takes no room otherwise, lists the matching setups agent
/// type first, and narrows as the user chooses an agent type. Why: R-CHJ9S, the Recent group appears only when it has
/// matches for the current filter, and the beside-the-form column is R-7Y3X4's; that the dialog reserves no space for
/// the strip otherwise is the old launcher's behavior this test keeps (old "composer recent slots appear only with
/// matches").
#[gpui::test]
fn the_strip_shows_matching_setups_only(cx: &mut TestAppContext) {
    let (_helm, cx) = new_in_tmp(cx, &two_setups());
    assert!(strip_shown(cx), "two setups match /tmp");
    assert_eq!(
        recent_name(cx, 0).as_deref(),
        Some("/tmp · host1 · Codex · Model: enter-model · Effort: High · Permissions: YOLO")
    );
    assert_eq!(
        recent_name(cx, 1).as_deref(),
        Some("/tmp · host1 · Claude · Model: Default · Effort: Default · Permissions: Guarded")
    );
    cx.simulate_input("claude");
    settle(cx);
    keys(cx, "enter");
    assert_eq!(
        draft(cx).agent.harness,
        Some(LaunchHarness::Claude),
        "the premise: Claude is chosen"
    );
    assert!(
        recent_name(cx, 0).is_some_and(|name| name.contains("Claude")),
        "Claude's setup is the row left"
    );
    assert!(recent_name(cx, 1).is_none(), "and the only one");
    click_in_body(cx, "launcher-folder");
    keys(cx, "backspace backspace backspace backspace");
    cx.simulate_input("/nowhere");
    settle(cx);
    assert_eq!(
        draft(cx).folder.value(),
        "/nowhere",
        "the premise: the folder is /nowhere"
    );
    assert!(!strip_shown(cx), "no setup matches /nowhere, so no strip");
}

/// An empty history shows no strip, and no heading either. Why: R-CHJ9S shows the Recent group only when it has
/// matches; that the dialog reserves no space for recent setups when none match is the old launcher's behavior this
/// test keeps (old "composer reserves no space for recents when launch history is empty").
#[gpui::test]
fn an_empty_history_shows_no_strip(cx: &mut TestAppContext) {
    let (_helm, cx) = new_in_tmp(cx, &history(Vec::new()));
    assert!(!strip_shown(cx));
}

/// Permission Undo must restore the alternatives as well as the selected setup.
/// Otherwise a mistaken agent switch makes the next preview impossible.
#[gpui::test]
fn permission_undo_restores_recent_choices(cx: &mut TestAppContext) {
    let mut setups = two_setups();
    let guarded = chosen(
        LaunchHarness::Codex,
        None,
        None,
        Some(LaunchPermission::Guarded),
    );
    setups["launches"][0] = launched("/tmp", &guarded);
    let (_helm, cx) = new_in_tmp(cx, &setups);
    click_recent(cx, 0);
    super::search_view_tests::type_in(cx, "opencode");
    keys(cx, "enter");
    test_support::click(cx, "launcher-escalation-undo");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Codex));
    click_recent(cx, 1);
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Claude));
}

/// A click previews a setup. Keep the alternatives one click away even after
/// the first preview filled an agent and model that exclude the other setup.
#[gpui::test]
fn recent_clicks_keep_the_original_choices(cx: &mut TestAppContext) {
    let (_helm, cx) = new_in_tmp(cx, &two_setups());
    click_recent(cx, 0);
    let first = draft(cx).agent.clone();
    super::search_view_tests::type_in(cx, "name:compare");
    keys(cx, "enter");
    assert_eq!(draft(cx).name.value(), "compare");
    click_recent(cx, 1);
    assert_ne!(draft(cx).agent, first);
    click_recent(cx, 0);
    assert_eq!(draft(cx).agent, first);
    // Search is independent of the strip. A search pick should immediately
    // show just the matching row, even after multiple previews.
    super::search_view_tests::type_in(cx, "recent:claude");
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Claude));
    assert!(recent_name(cx, 0).is_some_and(|name| name.contains("Claude")));
    assert!(recent_name(cx, 1).is_none());
}

/// An empty template changes no draft field and sets no source mark. Its successful
/// application must still end the comparison and filter Recent by the chosen agent.
#[gpui::test]
fn an_empty_template_ends_a_recent_comparison(cx: &mut TestAppContext) {
    use super::search_view_tests::{launcher_with_these_templates, type_in};
    use farhelm_proto::launcher::LaunchTemplate;
    use farhelm_proto::ui_channel::{Collection, CollectionState, KeyedEntry};

    let template = LaunchTemplate {
        name: "empty".into(),
        fields: Default::default(),
    };
    let templates = CollectionState {
        collection: Collection::Templates,
        meta: test_support::meta(&["empty"]),
        entries: vec![KeyedEntry {
            key: template.name.clone(),
            value: serde_json::to_value(template).unwrap(),
        }],
    };
    let (mut helm, cx) = launcher_with_these_templates(
        cx,
        templates,
        LaunchDraft::new(Some(1), "/tmp".into(), None),
    );
    answer_history(&mut helm, cx, &two_setups());
    click_recent(cx, 0);
    assert!(recent_name(cx, 1).is_some_and(|name| name.contains("Claude")));
    type_in(cx, "tl:empty");
    keys(cx, "enter");
    assert_eq!(super::view_tests::search_text(cx), "");
    assert!(recent_name(cx, 0).is_some_and(|name| name.contains("Codex")));
    assert!(recent_name(cx, 1).is_none());
}

/// A click fills the setup and returns focus to the command field. This lets the user keep refining the draft.
/// Down moves only the highlight, and plain Enter on that row launches through the ordinary path. Modified or held
/// Enter leaves the launch for a fresh plain press.
#[gpui::test]
fn a_click_fills_and_enter_launches(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_in_tmp(cx, &two_setups());
    test_support::click(cx, "launcher-tabs-Command");
    assert_eq!(draft(cx).tab, Tab::Command, "the premise: the Command tab");
    click_recent(cx, 0);
    let filled = draft(cx);
    assert_eq!(filled.tab, Tab::Agent);
    assert_eq!(filled.agent.harness, Some(LaunchHarness::Codex));
    assert_eq!(filled.agent.model.as_deref(), Some("enter-model"));
    assert_eq!(filled.agent.effort, Some(LaunchEffort::High));
    assert_eq!(filled.agent.permissions, Some(LaunchPermission::Yolo));
    assert_eq!(filled.folder.value(), "/tmp");
    assert!(
        super::view_tests::search_focused(cx),
        "the click returned focus to the command field"
    );
    assert!(
        creates(&mut helm, cx).is_empty(),
        "a click launches nothing"
    );

    test_support::click(cx, "launcher-tabs-Command");
    test_support::click(cx, "launcher-search-row");
    keys(cx, "down");
    assert_eq!(recent_selected(cx, 0), Some(true));
    assert!(super::view_tests::search_focused(cx));
    keys(cx, "shift-enter ctrl-enter cmd-enter");
    assert_eq!(recent_selected(cx, 0), Some(true));
    assert_eq!(draft(cx).tab, Tab::Command, "modified Enter fills nothing");
    assert!(creates(&mut helm, cx).is_empty(), "and launches nothing");
    test_support::press(cx, "enter", true);
    assert_eq!(draft(cx).tab, Tab::Command, "a held Enter fills nothing");
    assert!(creates(&mut helm, cx).is_empty(), "and launches nothing");
    keys(cx, "enter");
    let sent = creates(&mut helm, cx);
    let [create] = &sent[..] else {
        panic!("one create, not {}", sent.len());
    };
    let body = create.body.as_ref().unwrap();
    assert_eq!(body["cwd"], json!("/tmp"));
    assert_eq!(body["launch"]["harness"], json!("codex"));
    assert_eq!(body["launch"]["model"], json!("enter-model"));
    assert_eq!(body["launch"]["permissions"], json!("yolo"));
}

/// Two otherwise identical Codex setups must remain separate. The row marked Experimental must launch
/// the integration the user chose, even when the terminal setup is newer.
#[gpui::test]
fn a_direct_codex_recent_keeps_its_integration(cx: &mut TestAppContext) {
    let setup = |agent| {
        launched(
            "/tmp",
            &chosen(agent, None, None, Some(LaunchPermission::Guarded)),
        )
    };
    let setups = history(vec![
        setup(LaunchHarness::Codex),
        setup(LaunchHarness::CodexDirect),
    ]);
    let (mut helm, cx) = new_in_tmp(cx, &setups);
    assert!(recent_name(cx, 1).is_some(), "both setups are listed");
    let row = row_naming(cx, "launcher-recent-", "Codex (Farhelm) · Experimental")
        .expect("the direct setup names its integration");
    test_support::click(cx, row);
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::CodexDirect));
    test_support::click(cx, "launcher-launch");
    let [create] = &creates(&mut helm, cx)[..] else {
        panic!("expected a single create");
    };
    let launch = &create.body.as_ref().unwrap()["launch"];
    assert_eq!(launch["harness"], "codex-direct");
    assert_eq!(launch["permissions"], "guarded");
}

/// A replacement installation can have the same recent setup. The old highlight cannot launch that setup.
#[gpui::test]
fn enter_on_a_withdrawn_empty_pane_recent_cannot_launch(cx: &mut TestAppContext) {
    let mut launch = LaunchDraft::new(Some(1), "/tmp".into(), None);
    launch.choose_harness(LaunchHarness::Codex, None, None);
    let (mut helm, cx) = launcher_with_hosts(cx, launch, fixture_hosts(&[0]));
    answer_history(&mut helm, cx, &two_setups());
    assert!(search_focused(cx));
    keys(cx, "down");
    let row = recent_row(cx, 0);
    let setup = name_of(cx, row).expect("the old installation offers the setup");
    assert!(recent_highlighted(cx, row));

    retarget_history_host(&mut helm, cx);
    assert!(!strip_shown(cx));
    answer_history(&mut helm, cx, &two_setups());
    assert_eq!(name_of(cx, row).as_deref(), Some(setup.as_str()));
    assert!(!recent_highlighted(cx, row));
    assert!(search_focused(cx));
    keys(cx, "enter");
    assert_stale_choice(cx, "");
    assert!(draft(cx).agent.model.is_none());
    assert!(creates(&mut helm, cx).is_empty());
    keys(cx, "enter");
    let sent = creates(&mut helm, cx);
    let [create] = sent.as_slice() else {
        panic!("another Enter should launch the existing form: {sent:?}");
    };
    assert!(create.body.as_ref().unwrap()["launch"]["model"].is_null());
}

/// Click the rendered setup after the live store withdraws its host and before the command pane can redraw.
#[gpui::test]
fn clicking_a_withdrawn_empty_pane_recent_warns(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_in_tmp(cx, &two_setups());
    assert!(recent_name(cx, 0).is_some_and(|name| name.contains("enter-model")));
    let row = recent_row(cx, 0);
    let at = test_support::center(cx, row);
    cx.update(|window, cx| {
        withdraw_presented_choice::<HostView>("1", cx);
        test_support::click_before_redraw(at, window, cx);
    });
    settle(cx);
    assert_stale_choice(cx, "");
    assert!(draft(cx).agent.model.is_none());
    assert!(creates(&mut helm, cx).is_empty());
}

/// Up at the first recent gives Enter back to the draft, so browsing a saved setup cannot change the next launch.
#[gpui::test]
fn up_from_the_first_recent_restores_the_forms_enter(cx: &mut TestAppContext) {
    let mut draft = LaunchDraft::new(Some(1), "/tmp".into(), None);
    draft.choose_harness(LaunchHarness::Codex, None, None);
    let (mut helm, cx) = launcher_with_hosts(cx, draft, fixture_hosts(&[0]));
    answer_history(&mut helm, cx, &two_setups());
    keys(cx, "down");
    assert_eq!(recent_selected(cx, 0), Some(true));
    assert_eq!(
        name_of(cx, "launcher-recent-enter").as_deref(),
        Some("⏎"),
        "outside Replace with the cap is the bare key"
    );
    keys(cx, "up");
    assert!(recent_name(cx, 0).is_some(), "the setup is still listed");
    assert_ne!(recent_selected(cx, 0), Some(true));
    assert!(super::view_tests::search_focused(cx));
    keys(cx, "enter");
    let sent = creates(&mut helm, cx);
    let [create] = sent.as_slice() else {
        panic!("expected one create from the form: {sent:?}");
    };
    assert!(create.body.as_ref().unwrap()["launch"]["model"].is_null());
}

/// Replace with and Restart with hold the destination every recent setup sets, so both show their recent setups
/// disabled with that reason (R-NY78N: "Replace with and Restart with show recent setups disabled with the reason").
/// Why: taking a setup there would either move the replacement out of the source's folder or checkout, or silently drop
/// the setup's destination while applying the rest. Specified: in each mode the row is shown, cannot be clicked,
/// explains that the destination stays fixed for that mode, and neither a click, a keyboard Enter nor a `recent:`
/// result changes the draft or sends anything. Enter says that reason under the command field and leaves the row
/// highlighted: whoever got there with the arrow keys has no hover help to read it from.
#[gpui::test]
fn replace_and_restart_show_recent_setups_disabled(cx: &mut TestAppContext) {
    let answer = history(vec![launched(
        "/src/project",
        &chosen(LaunchHarness::Codex, Some("recent-model"), None, None),
    )]);
    let replace_source = super::draft_tests::session(codex(None, None, None));
    // A Guarded source, so the strip's permission narrowing keeps the recent Codex setup (which composes as Guarded).
    // A source with no recorded permission now restarts as YOLO, and its strip would hide that setup.
    let mut restart_source =
        super::draft_tests::session(codex(None, None, Some(LaunchPermission::Guarded)));
    restart_source.restart_offer = RestartOffer::Resume;
    for (opened, verb) in [
        (
            LaunchDraft::replace_with("a", &replace_source, Some(1)),
            "replace",
        ),
        (
            LaunchDraft::restart_with("missing", &restart_source, Some(1)).unwrap(),
            "restart",
        ),
    ] {
        let (mut helm, cx) = launcher_with_hosts(cx, opened, fixture_hosts(&[0]));
        answer_history(&mut helm, cx, &answer);
        let before = draft(cx);
        let row = recent_row(cx, 0);
        assert!(
            test_support::frame(cx)
                .iter()
                .any(|node| node.element_id.as_deref() == Some(row) && !node.flags.click),
            "{verb}: held rows cannot be taken by clicking"
        );
        let help = recent_help(cx, row).unwrap_or_default();
        assert!(
            help.contains(&format!(
                "You can't change the destination during a {verb}."
            )),
            "{verb}: {help}"
        );
        click_recent(cx, 0);
        test_support::click(cx, "launcher-search-row");
        // Two calls, since Enter counts only from a frame that has shown the highlight.
        keys(cx, "down");
        keys(cx, "enter");
        assert_eq!(draft(cx), before, "{verb}: nothing was taken");
        assert_eq!(
            name_of(cx, "launcher-search-refusal"),
            Some(format!("You can't change the destination during a {verb}.")),
            "{verb}: Enter says why"
        );
        assert!(
            recent_selected(cx, 0) == Some(true),
            "{verb}: the refused row stays highlighted"
        );
        assert_eq!(
            name_of(cx, "launcher-recent-enter"),
            None,
            "{verb}: no Enter cap"
        );
        super::search_view_tests::type_in(cx, "recent:project");
        keys(cx, "enter");
        assert_eq!(
            draft(cx).agent.model,
            before.agent.model,
            "{verb}: the result fills nothing"
        );
        assert!(
            helm.commands()
                .iter()
                .all(|command| !command.path.ends_with("/replace")
                    && !command.path.ends_with("/restart")),
            "{verb}: nothing was sent"
        );
    }
}

/// Read the real hover help after the layer tracker's delay has elapsed.
pub(super) fn recent_help(cx: &mut VisualTestContext, id: &'static str) -> Option<String> {
    let at = test_support::center(cx, id);
    cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
    test_support::advance(cx, crate::layers::HOVER_DELAY);
    cx.update(|window, cx| crate::layers::shown_tooltip(window, cx))
        .map(|shown| shown.text.to_string())
}

/// A selected row is reported without moving focus out of the command field.
fn recent_highlighted(cx: &mut VisualTestContext, id: &str) -> bool {
    test_support::frame(cx)
        .iter()
        .any(|node| node.element_id.as_deref() == Some(id) && node.selected == Some(true))
}

/// `selection` with a retired container choice, which leaves Delete as the only thing its setup can still be used for.
pub(super) fn retired_container(mut selection: LaunchSelection) -> LaunchSelection {
    selection.container = Some(
        serde_json::from_value(json!({ "engine": "podman", "image": "old", "api_proxy_port": 1 }))
            .unwrap(),
    );
    selection
}

/// Put the retired setup beside a usable one so a refusal can be tested both alone and before a second choice.
fn retired_and_usable_setups() -> serde_json::Value {
    let retired = retired_container(chosen(LaunchHarness::Codex, None, None, None));
    history(vec![
        launched("/tmp", &retired),
        launched("/tmp", &chosen(LaunchHarness::Claude, None, None, None)),
    ])
}

/// A setup carrying a retired container choice supports Delete only. Refuse it with that reason and keep the draft.
/// Both tabs list the setup, so both must say why: a reason drawn among the agent choices would leave a click on the
/// Command tab looking as though nothing happened (R-TWC9W). Reset choices, which only the Agent tab has, takes the
/// reason away with the rest, so that it does not seem to be about the emptied form.
#[gpui::test]
fn a_retired_container_setup_is_refused(cx: &mut TestAppContext) {
    for (tab, shown) in [
        ("launcher-tabs-Agent", Tab::Agent),
        ("launcher-tabs-Command", Tab::Command),
    ] {
        let (_helm, cx) = new_in_tmp(cx, &retired_and_usable_setups());
        test_support::click(cx, tab);
        let before = draft(cx);
        assert_eq!(before.tab, shown, "the premise: {tab} is open");
        click_recent(cx, 1);
        assert_eq!(draft(cx), before, "{tab}: nothing changed");
        assert!(
            name_of(cx, "launcher-search-refusal")
                .is_some_and(|reason| reason.contains("Delete only")),
            "{tab}: the shared reason is said under the command field"
        );
        if shown == Tab::Agent {
            test_support::click(cx, "launcher-reset");
            assert_eq!(name_of(cx, "launcher-search-refusal"), None, "after Reset");
        }
    }
}

/// Enter on a highlighted recent setup is a press of Launch, so when it is refused, a launch pressed before it must not
/// go out by itself later: the user was just told that the last press did nothing (R-P8CTX). In Replace with, that
/// launch would delete the old session. Specified, in New and in Replace with, with Enter on Grok Build 2.x waiting for
/// its setup setting and a recent setup then highlighted: with no second Enter the launch goes out once the setting is
/// read. With Enter on a setup that cannot be taken (one that can only be deleted, and in Replace with any setup), and
/// with Enter on one that disappears because the window narrows, the search box says why and nothing is launched.
#[gpui::test]
fn a_refused_recent_setup_drops_a_launch_waiting_for_the_setup_setting(cx: &mut TestAppContext) {
    use super::view_tests::{answer_read, enter_on_grok};
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Second {
        NoPress,
        Unusable,
        Withdrawn,
    }
    // Grok's, since choosing an agent narrows the list to that agent's setups.
    let retired = retired_container(chosen(LaunchHarness::GrokBuild, None, None, None));
    for replace in [false, true] {
        for second in [Second::NoPress, Second::Unusable, Second::Withdrawn] {
            let case = format!("replace: {replace}, {second:?}");
            let (opened, cwd, reason) = if replace {
                let source = super::draft_tests::session(codex(None, None, None));
                (
                    LaunchDraft::replace_with("a", &source, Some(1)),
                    "/src/project",
                    "You can't change the destination during a replace.",
                )
            } else {
                (
                    LaunchDraft::new(Some(1), "/tmp".into(), None),
                    "/tmp",
                    RETIRED_CONTAINER_REASON,
                )
            };
            let mut app = cx.new_app();
            let (mut helm, cx) = launcher_with_hosts(&mut app, opened, fixture_hosts(&[0]));
            answer_history(&mut helm, cx, &history(vec![launched(cwd, &retired)]));
            let setting = enter_on_grok(&mut helm, cx);
            test_support::click(cx, "launcher-search-row");
            keys(cx, "down");
            test_support::show_next_frame(cx);
            assert_eq!(recent_selected(cx, 0), Some(true), "{case}: the premise");
            match second {
                Second::NoPress => {}
                Second::Unusable => {
                    keys(cx, "enter");
                    assert_eq!(
                        name_of(cx, "launcher-search-refusal").as_deref(),
                        Some(reason),
                        "{case}: the refused press says why"
                    );
                }
                Second::Withdrawn => {
                    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
                    // Raw input, so the Enter beats presentation of the narrow frame.
                    cx.simulate_keystrokes("enter");
                    assert_stale_choice(cx, "");
                }
            }
            assert_eq!(
                name_of(cx, "launcher-canceled"),
                None,
                "{case}: nothing was edited"
            );
            assert!(helm.commands().is_empty(), "{case}: still waiting");
            answer_read(&mut helm, cx, setting, Some(true));
            let launches = helm
                .commands()
                .iter()
                .filter(|command| {
                    command.path == "/api/sessions" || command.path.ends_with("/replace")
                })
                .count();
            assert_eq!(launches, usize::from(second == Second::NoPress), "{case}");
        }
    }
}

/// A usable choice clears the refusal from the previous row, so it never appears to describe the new draft.
#[gpui::test]
fn taking_a_usable_setup_clears_the_retired_container_refusal(cx: &mut TestAppContext) {
    let (_helm, cx) = new_in_tmp(cx, &retired_and_usable_setups());
    click_recent(cx, 1);
    assert!(
        name_of(cx, "launcher-search-refusal").is_some_and(|reason| reason.contains("Delete only"))
    );
    assert!(recent_name(cx, 0).is_some_and(|label| label.contains("Claude")));
    click_recent(cx, 0);
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Claude));
    assert_eq!(name_of(cx, "launcher-search-refusal"), None);
}

/// A row's cells name the agent type first and only the choices the setup set: an explicit model, effort and YOLO
/// say so, and a setup that set nothing but the agent's default Guarded mode reads "Defaults". Why: the row must be
/// told apart from its neighbours at a glance (old "composer recent rows lead with the harness" and "composer recent
/// rows list only explicit choices").
#[gpui::test]
fn a_row_names_its_agent_and_only_explicit_choices(cx: &mut TestAppContext) {
    let (_helm, cx) = new_in_tmp(cx, &two_setups());
    let nodes = test_support::frame(cx);
    let words = |index| {
        let id = test_support::recent_row(&nodes, index)
            .and_then(|row| row.element_id.as_deref())
            .expect("both setups are listed");
        crate::session_list::host_rail::tests::within(&nodes, id)
            .iter()
            .flat_map(|node| node.texts.iter())
            .map(|line| line.text.as_ref())
            .collect::<Vec<_>>()
            .join(" ")
    };
    let first = words(0);
    assert!(first.contains("Codex") && first.contains("YOLO"), "{first}");
    assert!(first.contains("enter-model"), "{first}");
    let full = recent_name(cx, 0).unwrap();
    assert!(
        full.contains("Effort: High"),
        "the truncated choice remains accessible: {full}"
    );
    let second = words(1);
    assert!(
        second.contains("Claude") && second.contains("Defaults"),
        "{second}"
    );
}

/// A permission the launcher only remembered from the last launch does not narrow the rows. Why: a remembered value is
/// not a choice, and hiding setups for it would hide what the user came for (the old regression where a remembered YOLO
/// hid every setup that left its permission to the default).
#[gpui::test]
fn a_remembered_permission_does_not_narrow_the_rows(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_with_hosts(
        cx,
        LaunchDraft::new(Some(1), "/tmp".into(), Some(LaunchPermission::Yolo)),
        fixture_hosts(&[0]),
    );
    answer_history(&mut helm, cx, &two_setups());
    assert_eq!(
        draft(cx).agent.permissions,
        Some(LaunchPermission::Yolo),
        "the premise: the remembered permission is the draft's"
    );
    assert!(
        recent_name(cx, 1).is_some_and(|name| name.contains("Claude")),
        "Claude's Guarded setup still shows"
    );
}

/// Taking a checkout setup asks for a fresh managed checkout of its repository, never the folder an earlier checkout
/// happened to get. Why: that folder belonged to that session; a new launch gets a new checkout.
#[gpui::test]
fn a_checkout_setup_chooses_its_repository(cx: &mut TestAppContext) {
    let mut checkout = launched(
        "/work/bar-1",
        &chosen(LaunchHarness::Codex, None, None, None),
    );
    checkout["github_repo"] = json!({ "owner": "acme", "name": "bar" });
    let (_helm, cx) = new_in_tmp(cx, &history(vec![checkout]));
    click_recent(cx, 0);
    let repo = draft(cx).checkout.and_then(|checkout| checkout.repo);
    assert_eq!(
        repo.map(|repo| (repo.owner, repo.name)),
        Some(("acme".to_owned(), "bar".to_owned()))
    );
}

/// The highlight follows the setup when the draft narrows the list. Launching whatever moved into the old position
/// could be a different host or directory.
#[gpui::test]
fn focus_follows_the_setup_when_the_rows_change(cx: &mut TestAppContext) {
    let codex = chosen(LaunchHarness::Codex, None, Some(LaunchEffort::High), None);
    let mut checkout = launched("/work/bar-1", &codex);
    checkout["github_repo"] = json!({ "owner": "acme", "name": "bar" });
    let answer = history(vec![
        launched("/tmp", &chosen(LaunchHarness::Claude, None, None, None)),
        launched("/tmp", &codex),
        checkout,
    ]);
    let (mut helm, cx) = new_in_tmp(cx, &answer);
    assert!(
        recent_name(cx, 1).is_some_and(|name| name.starts_with("/tmp · ")),
        "the premise: the Codex folder setup is the second row"
    );
    keys(cx, "down down");
    assert_eq!(recent_selected(cx, 1), Some(true));
    cx.update(|_, cx| {
        let launcher = crate::layers::last_opened::<super::view::Launcher>(cx).unwrap();
        launcher.update(cx, |launcher, cx| {
            launcher
                .draft
                .choose_harness(LaunchHarness::Codex, None, None);
            cx.notify();
        });
    });
    settle(cx);
    assert!(
        recent_name(cx, 1).is_some_and(|name| name.starts_with("gh:acme/bar")),
        "the premise: the checkout setup now sits in the second place"
    );
    assert!(
        recent_selected(cx, 0) == Some(true),
        "the highlight moved with the setup"
    );
    keys(cx, "enter");
    let sent = creates(&mut helm, cx);
    let [create] = &sent[..] else {
        panic!("one create, not {}", sent.len());
    };
    assert_eq!(
        create.body.as_ref().unwrap()["cwd"],
        json!("/tmp"),
        "the folder setup launched"
    );
}

/// One custom model with a direction override, to distinguish its displayed spelling from its launch value.
const HIDDEN_MODEL: &str = "m\u{202e}x";

/// A recent setup carrying the model that both the row and the launcher field must present safely.
fn hidden_model_setup() -> serde_json::Value {
    history(vec![launched(
        "/tmp",
        &chosen(LaunchHarness::Codex, Some(HIDDEN_MODEL), None, None),
    )])
}

/// Escape the custom model in the row's accessible name, where a hidden direction mark could reorder the words.
#[gpui::test]
fn a_row_names_a_custom_model_escaped(cx: &mut TestAppContext) {
    let (_helm, cx) = new_in_tmp(cx, &hidden_model_setup());
    let name = recent_name(cx, 0).unwrap_or_default();
    assert!(name.contains("Model: m<U+202E>x"), "{name}");
    assert!(!name.contains('\u{202e}'), "{name}");
}

/// The visible name distinguishes recent agents before selection, and its saved ID can still be typed as a query
/// even when the current display name spells it differently. Both command layouts draw the same identity.
#[gpui::test]
fn recent_custom_agent_uses_its_current_name_in_both_layouts(cx: &mut TestAppContext) {
    use farhelm_proto::ui_channel::{Collection, CollectionState, KeyedEntry};
    let agent = super::view_tests::acme_agent();
    let mut setup = chosen(LaunchHarness::Custom, None, None, None);
    setup.custom_agent = Some(agent.id.clone());
    let folder = format!("/tmp/{}agent-checkout", "build-artifacts/".repeat(12));
    let (mut helm, cx) = super::view_tests::launcher_over(
        cx,
        LaunchDraft::new(Some(1), folder.clone(), None),
        vec![
            fixture_hosts(&[0]),
            crate::session_list::tests::preferences(&[], None),
            CollectionState {
                collection: Collection::CustomAgents,
                meta: test_support::meta(&[&agent.id]),
                entries: vec![KeyedEntry {
                    key: agent.id.clone(),
                    value: serde_json::to_value(agent).unwrap(),
                }],
            },
        ],
    );
    answer_history(&mut helm, cx, &history(vec![launched(&folder, &setup)]));
    let paints_name = |cx: &mut VisualTestContext, row| {
        assert!(
            crate::session_list::host_rail::tests::texts_within(&test_support::frame(cx), row)
                .iter()
                .any(|line| line.text.contains("Acme Code") && !line.visible_bounds.is_empty())
        );
        assert!(name_of(cx, row).is_some_and(|name| name.contains("Acme Code (acme-code)")));
    };
    let row = recent_row(cx, 0);
    paints_name(cx, row);
    super::search_view_tests::type_in(cx, "recent:acme-code");
    let row = search_option(cx, 0);
    paints_name(cx, row);
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    settle(cx);
    paints_name(cx, row);
    assert!(creates(&mut helm, cx).is_empty());
}

/// Why: registration enforces no unique display names, and Enter on a highlighted empty-field recent setup launches it
/// at once (R-Q6GC6), so two custom agents showing one name would otherwise paint identical rows and a keyboard user
/// could launch the wrong one. That includes a setup whose registration was deleted, which shows its saved ID as its
/// name, beside a live registration whose display name is that ID.
///
/// What: with registrations "Acme Code" and "Acme Code " (outer spaces trimmed, since the rows would not show them),
/// "Acme Solo", and "old-acme" (the saved ID of a deleted registration that also has a recent setup), the wide start
/// column (for the three setups it draws) and the narrow `recent:` results paint each row sharing a name with its ID in
/// parentheses, while the uniquely named row and the deleted registration's row paint their name alone.
#[gpui::test]
fn recent_custom_agents_sharing_a_name_paint_their_ids_in_both_layouts(cx: &mut TestAppContext) {
    use farhelm_proto::custom_agents::CustomAgent;
    use farhelm_proto::ui_channel::{Collection, CollectionState, KeyedEntry};
    let agent = |id: &str, name: &str| CustomAgent {
        id: id.into(),
        display_name: name.into(),
        ..super::view_tests::acme_agent()
    };
    let agents = [
        agent("acme-code", "Acme Code"),
        agent("acme-fork", "Acme Code "),
        agent("acme-solo", "Acme Solo"),
        agent("acme-live", "old-acme"),
    ];
    // Newest first: the wide column draws only the first STRIP_ROWS setups, so the deleted registration's setup, the
    // live registration that took its name, and one half of the trailing-space pair lead.
    let setups = [
        "acme-live",
        "old-acme",
        "acme-fork",
        "acme-code",
        "acme-solo",
    ]
    .into_iter()
    .map(|id| {
        let mut setup = chosen(LaunchHarness::Custom, None, None, None);
        setup.custom_agent = Some(id.to_owned());
        launched("/tmp", &setup)
    })
    .collect();
    let ids: Vec<&str> = agents.iter().map(|agent| agent.id.as_str()).collect();
    let (mut helm, cx) = super::view_tests::launcher_over(
        cx,
        LaunchDraft::new(Some(1), "/tmp".into(), None),
        vec![
            fixture_hosts(&[0]),
            crate::session_list::tests::preferences(&[], None),
            CollectionState {
                collection: Collection::CustomAgents,
                meta: test_support::meta(&ids),
                entries: agents
                    .iter()
                    .map(|agent| KeyedEntry {
                        key: agent.id.clone(),
                        value: serde_json::to_value(agent).unwrap(),
                    })
                    .collect(),
            },
        ],
    );
    answer_history(&mut helm, cx, &history(setups));
    // Rows are found by their accessible names, which already carried a registration's ID before the fix, so the
    // check does not depend on history order; the painted text is what this test is about. The deleted
    // registration's row is the one naming "old-acme" without the live registration's ID.
    let cases = [
        ("(acme-live)", "old-acme", Some("(acme-live)")),
        ("old-acme", "old-acme", None),
        ("(acme-fork)", "Acme Code", Some("(acme-fork)")),
        ("(acme-code)", "Acme Code", Some("(acme-code)")),
        ("(acme-solo)", "Acme Solo", None),
    ];
    let paints = |cx: &mut VisualTestContext, prefix: &str, rows: usize| {
        for &(finds, name, id) in &cases[..rows] {
            let frame = test_support::frame(cx);
            let row = frame
                .iter()
                .find_map(|node| {
                    let id = node.element_id.as_deref()?;
                    let label = node.label.as_deref()?;
                    // Other elements share the prefix, so the option role tells a row from its parts and the title.
                    (id.starts_with(prefix)
                        && node.role == Some(gpui::Role::ListBoxOption)
                        && label.contains(finds)
                        && (finds != "old-acme" || !label.contains("(acme-live)")))
                    .then(|| id.to_owned())
                })
                .unwrap_or_else(|| panic!("a {prefix} row offers {finds}"));
            let painted = crate::session_list::host_rail::tests::texts_within(&frame, &row);
            // Host text is direction-isolated (R-V21EK), so the name and the ID each carry isolate marks.
            let plain = |line: &gpui::DriverText| line.text.replace(['\u{2066}', '\u{2069}'], "");
            // The painted words count even below the narrow popover's fold, where a fifth row sits until the highlight
            // scrolls it into view; the words are what the row would show there.
            let paints_words = |words: &str| painted.iter().any(|line| plain(line).contains(words));
            assert!(paints_words(name), "{row} paints {name:?}: {painted:?}");
            match id {
                Some(id) => assert!(paints_words(id), "{row} paints {id:?}: {painted:?}"),
                None => assert!(
                    painted.iter().all(|line| !plain(line).contains('(')),
                    "{row} needs no ID: {painted:?}"
                ),
            }
        }
    };
    assert_eq!(
        crate::launcher::recents::STRIP_ROWS,
        3,
        "the wide cases below assume three rows"
    );
    paints(cx, "launcher-recent-", 3);
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    settle(cx);
    assert!(!test_support::drawn(cx, "launcher-command-pane"));
    super::search_view_tests::type_in(cx, "recent:acme");
    paints(cx, "launcher-search-option-", cases.len());
    assert!(creates(&mut helm, cx).is_empty());
}

/// Picking the row fills the draft without launching. The field shows the model escaped and Launch sends its raw value.
#[gpui::test]
fn a_recent_model_fills_escaped_and_launches_verbatim(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_in_tmp(cx, &hidden_model_setup());
    click_recent(cx, 0);
    assert_eq!(super::view_tests::model_text(cx), "m<U+202E>x");
    assert!(
        creates(&mut helm, cx).is_empty(),
        "the click fills the draft"
    );
    test_support::click(cx, "launcher-launch");
    let sent = creates(&mut helm, cx);
    let [create] = sent.as_slice() else {
        panic!("expected one create with the saved model: {sent:?}");
    };
    assert_eq!(
        create.body.as_ref().unwrap()["launch"]["model"],
        HIDDEN_MODEL
    );
}

/// The id of the first row a fresh frame draws under `prefix` whose accessible name contains `words`. Only the row
/// itself matches, by its option role, not ids its parts derive from it (`launcher-recent-<setup>-...`): both lists'
/// ids name the choice rather than an index (R-SAMRN), so the id's tail cannot tell a row from its parts. The id is
/// leaked because the pointer helpers take `&'static str`.
fn row_naming(cx: &mut VisualTestContext, prefix: &str, words: &str) -> Option<&'static str> {
    test_support::frame(cx).into_iter().find_map(|node| {
        let id = node.element_id?;
        let label = node.label?;
        (id.starts_with(prefix)
            && node.role == Some(gpui::Role::ListBoxOption)
            && label.contains(words))
        .then(|| &*id.to_string().leak())
    })
}

/// A recent setup that ran an experimental integration carries the amber Experimental badge in the start column and
/// in narrow search results alike, and says so in its accessible name and hover help (R-X7A0R, R-NJES0, R-4J7VJ). Why
/// this matters: a recent setup relaunches the whole choice in one press, so it is the one place a user could pick the
/// experimental agent again without passing its chip or its callout.
///
/// Specified, with a Codex and an Antigravity (Farhelm) setup in `/tmp` and another Antigravity (Farhelm) setup in a
/// folder too deep for any line: in the wide start column, which lists the `/tmp` setups, the ACP setup's row is named
/// with "Antigravity (Farhelm) · Experimental", paints the word Experimental, and its hover help opens with the
/// sentence explaining the badge, ahead of the setup whose folder may be long, and says "Antigravity (Farhelm) ·
/// Experimental"; the Codex row paints no badge. In the narrow popover, `recent:antigravity` lists an ACP setup named
/// the same way and painting the badge, and the deep folder's setup paints its badge and "Antigravity (Farhelm)" whole
/// while the folder gives way.
#[gpui::test]
fn an_experimental_agents_recent_setup_is_badged_wide_and_narrow(cx: &mut TestAppContext) {
    let setups = history(vec![
        launched("/tmp", &chosen(LaunchHarness::Codex, None, None, None)),
        launched(
            "/tmp",
            &chosen(LaunchHarness::AntigravityAcp, None, None, None),
        ),
        launched(
            DEEP_FOLDER,
            &chosen(LaunchHarness::AntigravityAcp, None, None, None),
        ),
    ]);
    let marked = "Antigravity (Farhelm) · Experimental";
    let (_helm, cx) = new_in_tmp(cx, &setups);
    assert!(
        test_support::drawn(cx, "launcher-command-pane"),
        "the premise: the wide layout"
    );
    let acp = row_naming(cx, "launcher-recent-", marked)
        .expect("the ACP setup is named with its badge's word");
    assert!(
        super::view_tests::shows_badge(cx, acp),
        "the ACP setup paints its badge: {:?}",
        super::view_tests::painted_under(cx, acp)
    );
    let codex_row = row_naming(cx, "launcher-recent-", "Codex").expect("the Codex setup is listed");
    assert!(
        !super::view_tests::painted_under(cx, codex_row)
            .iter()
            .any(|text| text.contains("Experimental")),
        "the Codex setup paints no badge"
    );
    let help = recent_help(cx, acp);
    assert!(
        help.as_deref().is_some_and(
            |help| help.starts_with(super::words::EXPERIMENTAL_HINT) && help.contains(marked)
        ),
        "the ACP setup's hover help explains the badge first and names the agent with it: {help:?}"
    );

    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    settle(cx);
    assert!(
        !test_support::drawn(cx, "launcher-command-pane"),
        "the premise: the narrow layout"
    );
    assert!(
        search_focused(cx),
        "the premise: the narrow layout's search field has focus"
    );
    super::search_view_tests::type_in(cx, "recent:antigravity");
    let result = row_naming(cx, "launcher-search-option-", marked)
        .expect("the narrow result is named with the badge's word");
    assert!(
        super::view_tests::shows_badge(cx, result),
        "the narrow result paints its badge: {:?}",
        super::view_tests::painted_under(cx, result)
    );
    let deep = row_naming(cx, "launcher-search-option-", "recorded-sessions")
        .expect("the deep folder's setup is listed");
    assert!(
        super::view_tests::shows_badge(cx, deep)
            && super::view_tests::paints_words_whole(cx, deep, "Antigravity (Farhelm)"),
        "the deep folder's result paints its badge and the agent's name whole: {:?}",
        super::view_tests::painted_under(cx, deep)
    );
}

/// In narrow search results, an experimental recent setup's folder and host take a line of their own under the agent's
/// name and badge (R-X7A0R). Why this matters: the name and badge must stay whole, and on a shared line they would
/// leave the folder half the row, so two setups whose folders differ only in their last name would end at the same
/// ellipsis and look alike to someone choosing between them by sight.
///
/// Specified, at the minimum window size with two Antigravity (Farhelm) setups in folders that differ only in their
/// last name: `recent:antigravity` lists both, each painting the badge, "Antigravity (Farhelm)" and its whole folder.
#[gpui::test]
fn an_experimental_recent_setups_folder_has_its_own_line_when_narrow(cx: &mut TestAppContext) {
    let setups = history(
        SIBLING_FOLDERS
            .iter()
            .map(|folder| {
                launched(
                    folder,
                    &chosen(LaunchHarness::AntigravityAcp, None, None, None),
                )
            })
            .collect(),
    );
    let (_helm, cx) = new_in_tmp(cx, &setups);
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    settle(cx);
    assert!(
        !test_support::drawn(cx, "launcher-command-pane") && search_focused(cx),
        "the premise: the narrow layout, with its search field focused"
    );
    super::search_view_tests::type_in(cx, "recent:antigravity");
    for folder in SIBLING_FOLDERS {
        let row = row_naming(cx, "launcher-search-option-", folder)
            .unwrap_or_else(|| panic!("the setup in {folder} is listed"));
        assert!(
            super::view_tests::shows_badge(cx, row)
                && super::view_tests::paints_words_whole(cx, row, "Antigravity (Farhelm)")
                && super::view_tests::paints_words_whole(cx, row, folder),
            "the setup in {folder} paints its badge, the agent's name and the whole folder: {:?}",
            super::view_tests::painted_under(cx, row)
        );
    }
}

/// Two folders that differ only in their last name, each short enough for a line of its own in a narrow result but
/// not for what the agent's name and badge would leave of a line they shared.
const SIBLING_FOLDERS: [&str; 2] = [
    "/home/user/src/workspaces/farhelm/integration/api",
    "/home/user/src/workspaces/farhelm/integration/web",
];

/// A folder deep enough that a narrow result's first line cannot hold it, so the experimental recent setup test shows
/// the agent's name and badge are not what gives way.
const DEEP_FOLDER: &str = "/tmp/a-checkout-with-a-long-name/services/billing-gateway/integration-tests/fixtures/recorded-sessions";

/// Recent setups with Custom permission flags keep their permission indicator visible even when a long model ID,
/// effort, and wrapper prefix fill the details line, in both the wide side column and the narrow search dropdown,
/// whether resting or highlighted. Why this matters: Farhelm treats Custom flags in the same high-risk tier as YOLO,
/// and putting "Permissions: Custom" at the end of a single truncated line made a Custom setup look identical to a
/// Guarded setup in the same folder until hovered or highlighted.
///
/// Specified, with two Codex setups in `/tmp` sharing a long model ID, High effort, and a wrapper prefix — one with
/// Custom permission flags and one Guarded: in the wide side column, the Custom setup paints "Permissions: Custom"
/// whole once (on its wrapping header chip, not repeated on the truncated details line) both before and after keyboard
/// highlighting, while the Guarded setup paints no Custom badge. In the narrow search dropdown at the minimum window
/// size, `recent:codex` lists both rows, and the Custom setup paints `" · Permissions: "` and `"Custom"` whole (both
/// resting and highlighted) while the long model details give way ahead of them.
#[gpui::test]
fn custom_permission_recent_stays_visible_with_long_details_wide_and_narrow(
    cx: &mut TestAppContext,
) {
    let long_model = "gpt-6.3-codex-extra-long-custom-snapshot-2026-12-31-preview";
    let wrapper = vec![
        "sandbox-run".to_owned(),
        "--profile=fixture-long-wrapper-prefix".to_owned(),
        "--".to_owned(),
    ];
    let mut custom = chosen(
        LaunchHarness::Codex,
        Some(long_model),
        Some(LaunchEffort::High),
        Some(LaunchPermission::Custom),
    );
    custom.permission_flags = Some(vec!["--policy=review-only".to_owned()]);
    custom.wrapper_prefix = Some(wrapper.clone());

    let mut guarded = chosen(
        LaunchHarness::Codex,
        Some(long_model),
        Some(LaunchEffort::High),
        Some(LaunchPermission::Guarded),
    );
    guarded.wrapper_prefix = Some(wrapper);

    let setups = history(vec![launched("/tmp", &custom), launched("/tmp", &guarded)]);
    let (_helm, cx) = new_in_tmp(cx, &setups);
    assert!(
        test_support::drawn(cx, "launcher-command-pane"),
        "the premise: the wide side column is shown"
    );

    let custom_row = row_naming(cx, "launcher-recent-", "Permissions: Custom")
        .expect("the Custom setup is listed in the side column");
    let guarded_row = row_naming(cx, "launcher-recent-", "Permissions: Guarded")
        .expect("the Guarded setup is listed in the side column");

    // Resting state in the wide side column: the chip paints whole once, without duplicating on the details line.
    assert!(
        super::view_tests::paints_words_whole(cx, custom_row, "Permissions: Custom"),
        "the Custom badge must paint whole in the wide side column: {:?}",
        super::view_tests::painted_under(cx, custom_row)
    );
    let custom_occurrences = super::view_tests::painted_under(cx, custom_row)
        .iter()
        .filter(|text| text.contains("Permissions: Custom"))
        .count();
    assert_eq!(
        custom_occurrences,
        1,
        "Permissions: Custom appears only on the header chip, not repeated on the details line: {:?}",
        super::view_tests::painted_under(cx, custom_row)
    );
    assert!(
        !super::view_tests::painted_under(cx, guarded_row)
            .iter()
            .any(|text| text.contains("Permissions: Custom")),
        "the Guarded setup paints no Custom badge"
    );

    // Highlighted state in the wide side column keeps the chip whole alongside the Enter keycap.
    keys(cx, "down");
    assert!(
        recent_highlighted(cx, custom_row),
        "Down highlights the first (Custom) recent setup"
    );
    assert!(
        super::view_tests::paints_words_whole(cx, custom_row, "Permissions: Custom"),
        "the highlighted Custom badge must still paint whole: {:?}",
        super::view_tests::painted_under(cx, custom_row)
    );

    // Narrow search dropdown at minimum window size: long model/effort details truncate ahead of Permissions: Custom.
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    settle(cx);
    assert!(
        !test_support::drawn(cx, "launcher-command-pane") && search_focused(cx),
        "the premise: the narrow layout with its search field focused"
    );
    super::search_view_tests::type_in(cx, "recent:codex");
    let narrow_custom = row_naming(cx, "launcher-search-option-", "Permissions: Custom")
        .expect("the Custom setup appears in narrow search results");
    let narrow_guarded = row_naming(cx, "launcher-search-option-", "Permissions: Guarded")
        .expect("the Guarded setup appears in narrow search results");
    assert!(
        recent_highlighted(cx, narrow_custom),
        "the first narrow search match (Custom) starts highlighted"
    );
    assert!(
        super::view_tests::paints_words_whole(cx, narrow_custom, " · Permissions: ")
            && super::view_tests::paints_words_whole(cx, narrow_custom, "Custom"),
        "the highlighted narrow Custom row keeps its permission label and word whole: {:?}",
        super::view_tests::painted_under(cx, narrow_custom)
    );
    // Move the highlight off the Custom row and confirm the resting narrow row keeps the permission visible too.
    keys(cx, "down");
    assert!(
        recent_highlighted(cx, narrow_guarded),
        "Down moves the highlight to the Guarded row"
    );
    assert!(
        super::view_tests::paints_words_whole(cx, narrow_custom, " · Permissions: ")
            && super::view_tests::paints_words_whole(cx, narrow_custom, "Custom"),
        "the resting narrow Custom row keeps its permission label and word whole: {:?}",
        super::view_tests::painted_under(cx, narrow_custom)
    );
}
