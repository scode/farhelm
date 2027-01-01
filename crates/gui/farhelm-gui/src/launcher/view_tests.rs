//! Tests of the launcher's dialog in the real main view over the helm client's fake: what it opens on, how input
//! reaches the draft, the tabs, and what a press of the main action shows.
//!
//! The launcher is opened through [`super::view::open`] from inside the window, as an entry point will open it; the
//! tests reach the open launcher through [`layers::last_opened`] (test builds only). Every step ends in one
//! of the shared harness's step helpers, so the focus and layer invariants are checked after each.

use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::ui_channel::{
    Availability, Collection, CollectionChanges, CollectionState, HostStateView, HostView,
    KeyedEntry,
};
use farhelm_proto::{
    LaunchEffort, LaunchHarness, LaunchPermission, LaunchSelection, RestartOffer, SessionLaunch,
};
use gpui::accesskit::Live;
use gpui::{Background, Bounds, Modifiers, TestAppContext, VisualTestContext, point, px};

use super::draft::{LaunchDraft, Tab};
use super::view::{Launcher, open};
use crate::components::{EditCommand, Role, TextInputState};
use crate::focus::Mark;
use crate::layers;
use crate::main_view::MainView;
use crate::session_list::tests::{change, listing, listing_meta, preferences, session};
use crate::test_support::{self, focused_id, keys, meta, settle, started};
use crate::theme::{self, Preference};

/// The helm's pinned host-list fixture's first host (id 1, "host1", connected), as the hosts collection.
fn hosts() -> CollectionState {
    fixture_hosts(&[0])
}

/// The helm's pinned host-list fixture's hosts at `positions`, in that order, as the hosts collection. The fixture's
/// first three are host1 (connected), host2 (connecting) and host3 (unreachable); the eleventh, host11, is owned by a
/// disposable environment.
pub(crate) fn fixture_hosts(positions: &[usize]) -> CollectionState {
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../farhelm-helm/http-contract/host-list.json"
    ))
    .unwrap();
    let hosts: Vec<HostView> = positions
        .iter()
        .map(|&index| serde_json::from_value(fixture["hosts"][index].clone()).unwrap())
        .collect();
    let keys: Vec<String> = hosts.iter().map(|host| host.id.to_string()).collect();
    let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
    CollectionState {
        collection: Collection::Hosts,
        meta: meta(&keys),
        entries: hosts
            .into_iter()
            .map(|host| KeyedEntry {
                key: host.id.to_string(),
                value: serde_json::to_value(host).unwrap(),
            })
            .collect(),
    }
}

/// Replace the fixture's connected host installation, keeping its registry id. A history pick or saved template
/// keyed only by host id would still match the new installation.
pub(crate) fn retarget_history_host(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    let mut hosts = fixture_hosts(&[0]);
    let host = &mut hosts.entries[0].value;
    host["identity"] = serde_json::json!("replacement-installation");
    host["state"]["identity"] = host["identity"].clone();
    host["incarnation"] = serde_json::json!(host["incarnation"].as_u64().unwrap() + 1);
    helm.push(CollectionChanges {
        collection: hosts.collection,
        meta: hosts.meta,
        upsert: hosts.entries,
        remove: Vec::new(),
    });
    settle(cx);
    cx.update(|_, cx| {
        let store = crate::session::current_store(cx).unwrap();
        let host = store.read(cx).collections().get::<HostView>("1").unwrap();
        assert_eq!(host.identity.as_deref(), Some("replacement-installation"));
    });
}

/// The real main view over the fake helm with one host, session `a` and the preferences, and the launcher opened on
/// `draft`, checked once settled.
pub(crate) fn launcher_on(
    cx: &mut TestAppContext,
    draft: LaunchDraft,
) -> (FakeHelm, &mut VisualTestContext) {
    launcher_with_hosts(cx, draft, hosts())
}

/// [`launcher_on`] with the hosts collection `hosts`.
pub(super) fn launcher_with_hosts(
    cx: &mut TestAppContext,
    draft: LaunchDraft,
    hosts: CollectionState,
) -> (FakeHelm, &mut VisualTestContext) {
    launcher_over(
        cx,
        draft,
        vec![
            listing(&["a"], &[session("a")]),
            hosts,
            preferences(&[], None),
        ],
    )
}

/// The real main view over the fake helm's first snapshot `state`, with the launcher opened on `draft`, checked once
/// settled: the window every launcher test opens, over whichever fleet it needs.
pub(super) fn launcher_over(
    cx: &mut TestAppContext,
    draft: LaunchDraft,
    state: Vec<CollectionState>,
) -> (FakeHelm, &mut VisualTestContext) {
    let (mut helm, _connection) = started(cx);
    helm.connect(state);
    cx.run_until_parked();
    let (_, window) = test_support::open_view(cx, MainView::new);
    window.update(|window, cx| {
        let mark = Mark::take(cx);
        assert!(
            open(draft, &mark, window, cx).is_some(),
            "the launcher opened"
        );
    });
    settle(window);
    (helm, window)
}

/// Run `read` on the open launcher.
pub(crate) fn read<T>(
    cx: &mut VisualTestContext,
    read: impl FnOnce(&Launcher, &gpui::Window, &gpui::App) -> T,
) -> T {
    cx.update(|window, cx| {
        let launcher = layers::last_opened::<Launcher>(cx).expect("a launcher is open");
        read(launcher.read(cx), window, cx)
    })
}

/// Whether the open launcher's Command tab field holds focus, for tests outside this module. The text inputs share one
/// focus id, so `focused_id` cannot tell it from the others.
pub(super) fn command_focused(cx: &mut VisualTestContext) -> bool {
    read(cx, |launcher, window, cx| {
        launcher
            .command
            .focus_handle(cx)
            .contains_focused(window, cx)
    })
}

/// Whether the open launcher's search box holds focus, for tests outside this module, which cannot reach the box.
pub(crate) fn search_focused(cx: &mut VisualTestContext) -> bool {
    read(cx, |launcher, window, cx| {
        launcher.search.focus_handle(cx).is_focused(window)
    })
}

/// What the open launcher's search box holds, for tests outside this module.
pub(crate) fn search_text(cx: &mut VisualTestContext) -> String {
    read(cx, |launcher, _, cx| launcher.search.text(cx).to_string())
}

/// The draft of the launcher the window shows now, found as the dispatcher finds it (`entry::open_launcher`) rather
/// than through the test global [`draft`] reads, which names the launcher shown last whether or not it still shows.
pub(crate) fn shown_draft(cx: &mut VisualTestContext) -> LaunchDraft {
    cx.update(|window, cx| {
        super::entry::open_launcher(window, cx)
            .expect("a launcher is shown")
            .read(cx)
            .draft
            .clone()
    })
}

/// Whether the shown launcher's Name field holds focus, and whether it has text selected, found as [`shown_draft`]
/// finds the launcher, so it works for a launcher a quick launch revealed.
pub(crate) fn shown_name_focus_and_selection(cx: &mut VisualTestContext) -> (bool, bool) {
    cx.update(|window, cx| {
        let launcher = super::entry::open_launcher(window, cx).expect("a launcher is shown");
        let name = &launcher.read(cx).name;
        (
            name.focus_handle(cx).is_focused(window),
            !name.selection_empty(cx),
        )
    })
}

/// Whether the shown launcher's search box holds focus, and the text it holds, found as [`shown_draft`] finds the
/// launcher, so it fails when none shows; [`search_focused`] and [`search_text`] would answer from the launcher shown
/// last.
pub(crate) fn shown_search_focus_and_text(cx: &mut VisualTestContext) -> (bool, String) {
    cx.update(|window, cx| {
        let launcher = super::entry::open_launcher(window, cx).expect("a launcher is shown");
        let search = &launcher.read(cx).search;
        (
            search.focus_handle(cx).is_focused(window),
            search.text(cx).to_string(),
        )
    })
}

/// The open launcher's draft.
pub(crate) fn draft(cx: &mut VisualTestContext) -> LaunchDraft {
    read(cx, |launcher, _, _| launcher.draft.clone())
}

/// Whether the launcher is still open: its view lives as long as its layer does, until a press launches it; a launcher
/// whose create is out lives on hidden (`launch_tests` checks the layer instead).
fn is_open(cx: &mut VisualTestContext) -> bool {
    cx.update(|_, cx| layers::last_opened::<Launcher>(cx).is_some())
}

/// The text fields a test clicks into.
#[derive(Clone, Copy)]
pub(crate) enum Field {
    Folder,
    Conversation,
    Wrapper,
    Prompt,
    /// The Custom permission flags.
    Flags,
    /// The model field.
    Model,
}

/// Whether `field` holds focus.
pub(crate) fn focused(cx: &mut VisualTestContext, field: Field) -> bool {
    read(cx, |launcher, window, cx| {
        let state = match field {
            Field::Folder => &launcher.folder,
            Field::Conversation => &launcher.conversation,
            Field::Wrapper => &launcher.wrapper,
            Field::Prompt => &launcher.prompt,
            Field::Flags => &launcher.flags,
            Field::Model => &launcher.model_input,
        };
        state.focus_handle(cx).is_focused(window)
    })
}

/// Deliver a real inactive frame before returning. Moving focus to Name without clicking
/// exercises the case where neither a press outside nor a second blur closes the old list.
pub(super) fn switch_apps(cx: &mut VisualTestContext, return_to_name: bool) {
    cx.deactivate_window();
    settle(cx);
    cx.update(|window, cx| {
        assert!(!window.is_window_active());
        if return_to_name {
            let launcher = layers::last_opened::<Launcher>(cx).expect("launcher open");
            let name = launcher.read(cx).name.focus_handle(cx);
            let now = Mark::take(cx);
            crate::focus::focus_in_layer(&name, &now, window, cx);
        }
        window.activate_window();
    });
    settle(cx);
    assert!(cx.update(|window, _| window.is_window_active()));
    if return_to_name {
        assert!(read(cx, |launcher, window, cx| launcher
            .name
            .focus_handle(cx)
            .is_focused(window)));
    }
}

/// An app switch must preserve the host being browsed without committing it.
/// Moving to Name on return must dismiss the menu without changing hosts.
#[gpui::test]
fn switching_apps_preserves_the_host_choice_only_on_return_to_host(cx: &mut TestAppContext) {
    let cx = host_picker_on(cx, "~");
    test_support::click(cx, "launcher-host");
    assert!(host_focused(cx));
    keys(cx, "home down");
    let row = "launcher-host-option-2";
    assert_eq!(selected_state(cx, row), Some(true));
    switch_apps(cx, false);
    assert!(host_focused(cx));
    assert_eq!(selected_state(cx, row), Some(true));
    assert_eq!(draft(cx).host, Some(1));
    switch_apps(cx, true);
    assert!(!has_node(cx, "launcher-host-list"));
    assert_eq!(draft(cx).host, Some(1));
}

/// Whether the folder field holds focus.
fn folder_focused(cx: &mut VisualTestContext) -> bool {
    focused(cx, Field::Folder)
}

/// Whether an element was drawn under `id` in a fresh frame.
pub(super) fn has_node(cx: &mut VisualTestContext, id: &str) -> bool {
    test_support::frame(cx)
        .into_iter()
        .any(|node| node.element_id.as_deref() == Some(id))
}

/// Before asking for lasting consent, explain why Restart needs tracking. Cancel has initial focus.
/// A one-off launch leaves consent off. The primary answer needs a successful write before sending
/// a create, even when the normal Launch button is pressed during it.
#[gpui::test]
fn hook_setup_launch_waits_for_consent_and_keeps_the_one_off_answer(cx: &mut TestAppContext) {
    use farhelm_helm_client::Method;
    use serde_json::json;

    let draft = LaunchDraft::new(Some(1), "~".into(), None);
    let (mut helm, cx) = launcher_on(cx, draft);
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());

    test_support::click(cx, "launcher-harness-Grok Build 2.x");
    settle(cx);
    let reads = helm.commands();
    let [read] = reads.as_slice() else {
        panic!("one setup read: {reads:?}")
    };
    assert_eq!(read.method, Method::Get);
    assert_eq!(read.path, "/api/agent-hook-setup/grok");
    assert!(!has_node(cx, "hook-setup-consent"));
    helm.reply(read.id, 200, Some(json!({ "enabled": false })));
    settle(cx);
    let consent = name_of(cx, "hook-setup-consent").expect("the first pick asks for consent");
    assert!(
        consent.starts_with(
            "Without conversation tracking, Restart isn't available because Farhelm doesn't know \
             which Grok Build 2.x conversation to resume."
        ),
        "{consent}"
    );
    assert!(
        consent.contains("they stay installed afterward"),
        "{consent}"
    );
    assert!(consent.contains("Outside Farhelm"), "{consent}");
    assert!(consent.contains("every host"), "{consent}");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert_eq!(
        name_of(cx, "prompt-confirm").as_deref(),
        Some("Set up and launch")
    );
    assert_eq!(
        name_of(cx, "prompt-alternative-1").as_deref(),
        Some("Launch without")
    );

    test_support::click(cx, "prompt-confirm");
    settle(cx);
    let writes = helm.commands();
    let [write] = writes.as_slice() else {
        panic!("save before create: {writes:?}")
    };
    assert_eq!(write.method, Method::Put);
    assert_eq!(write.path, read.path);
    assert_eq!(write.body, Some(json!({ "enabled": true })));
    test_support::click(cx, "launcher-launch");
    assert!(helm.commands().is_empty());

    helm.reply(write.id, 503, Some(json!("fixture refused hook setup")));
    settle(cx);
    assert!(
        has_node(cx, "hook-setup-consent"),
        "a refusal keeps the decision open"
    );
    assert!(helm.commands().is_empty(), "a failed write starts nothing");
    test_support::click(cx, "prompt-alternative-1");
    settle(cx);
    let commands = helm.commands();
    let [create] = commands.as_slice() else {
        panic!("the one-off answer sends only a create: {commands:?}")
    };
    assert_eq!(create.method, Method::Post);
    assert_eq!(create.path, "/api/sessions");
    assert_eq!(
        create.body.as_ref().unwrap()["launch"]["harness"],
        "grok-build"
    );
}

/// An unanswered setup offer belongs to the retained agent choice, whether its read is pending or its question is
/// visible. Leaving for Command must retire an old read, while returning to Agent checks the current setting again.
#[gpui::test]
fn an_unanswered_hook_offer_survives_tab_round_trips(cx: &mut TestAppContext) {
    use farhelm_helm_client::Method;
    use serde_json::json;

    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    let hook_read = |helm: &mut FakeHelm| {
        let reads = helm.commands();
        let [read] = reads.as_slice() else {
            panic!("one setup read: {reads:?}")
        };
        assert_eq!(read.method, Method::Get);
        assert_eq!(read.path, "/api/agent-hook-setup/grok");
        read.id
    };
    test_support::click(cx, "launcher-harness-Grok Build 2.x");
    let initial = hook_read(&mut helm);
    test_support::click(cx, "launcher-tabs-Command");
    test_support::click(cx, "launcher-command-agent");
    test_support::click(cx, "launcher-command-agent-option-Grok Build 2.x");
    let declared = hook_read(&mut helm);
    test_support::click(cx, "launcher-tabs-Agent");
    let restored = hook_read(&mut helm);
    for stale in [initial, declared] {
        helm.reply(stale, 200, Some(json!({ "enabled": false })));
    }
    settle(cx);
    assert!(!has_node(cx, "hook-setup-consent"), "old replies retired");
    helm.reply(restored, 200, Some(json!({ "enabled": false })));
    settle(cx);
    assert!(has_node(cx, "hook-setup-consent"));

    // Search can also leave a tab with a visible offer. The declared Command agent keeps its unanswered offer.
    test_support::click(cx, "launcher-tabs-Command");
    let declared = hook_read(&mut helm);
    helm.reply(declared, 200, Some(json!({ "enabled": false })));
    settle(cx);
    assert!(has_node(cx, "hook-setup-consent"));
    test_support::click(cx, "launcher-search-row");
    assert!(search_focused(cx));
    cx.simulate_input("harness:claude");
    settle(cx);
    keys(cx, "enter");
    assert_eq!(draft(cx).tab, Tab::Agent);
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Claude));
    assert!(!has_node(cx, "hook-setup-consent"));
    test_support::click(cx, "launcher-tabs-Command");
    let restored = hook_read(&mut helm);
    helm.reply(restored, 200, Some(json!({ "enabled": false })));
    settle(cx);
    assert!(has_node(cx, "hook-setup-consent"), "Command offer restored");
}

/// Picking another agent's model is an explicit agent choice. The full Model picker offers the same hook setup
/// decision as picking Antigravity directly.
#[gpui::test]
fn choosing_an_antigravity_model_offers_hook_setup(cx: &mut TestAppContext) {
    use farhelm_helm_client::Method;
    use serde_json::json;

    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    answer_catalog(
        &mut helm,
        cx,
        Some(json!([
            { "id": "test-model", "harness": "antigravity", "efforts": [] }
        ])),
    );
    test_support::click(cx, "launcher-harness-Claude");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Claude));
    click_in_body(cx, "launcher-model");
    test_support::click(cx, "launcher-model-show-all");
    test_support::click(cx, "launcher-model-option-Antigravity-test-model");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Antigravity));
    assert_eq!(draft(cx).agent.model.as_deref(), Some("test-model"));
    let reads = helm.commands();
    let [read] = reads.as_slice() else {
        panic!("one setup read: {reads:?}")
    };
    assert_eq!(read.method, Method::Get);
    assert_eq!(read.path, "/api/agent-hook-setup/antigravity");
    helm.reply(read.id, 200, Some(json!({ "enabled": false })));
    settle(cx);
    assert!(has_node(cx, "hook-setup-consent"));
}

/// Clone leaves the original intact. Its setup answers should promise a launch just as New's do.
#[gpui::test]
fn cloning_keeps_the_launch_answers_for_hook_setup(cx: &mut TestAppContext) {
    let source = super::draft_tests::session(codex(None, None, None));
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::clone_of(&source, Some(1)));
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    test_support::click(cx, GROK);
    answer_grok_setup(&mut helm, cx, false);
    assert_eq!(
        name_of(cx, "prompt-confirm").as_deref(),
        Some("Set up and launch")
    );
    assert_eq!(
        name_of(cx, "prompt-alternative-1").as_deref(),
        Some("Launch without")
    );
}

/// The desktop may be on another machine. Setup names the selected host, copies only the
/// requested command and leaves the same draft ready to retry without asking the helm to install anything.
#[gpui::test]
fn claude_setup_keeps_the_launch_draft(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "/project".into(), None));
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    assert!(!has_node(cx, "launcher-claude-setup"));
    test_support::click(cx, "launcher-harness-Claude (Farhelm)");
    settle(cx);
    click_in_body(cx, "launcher-name");
    cx.simulate_input("SDK check");
    focus_prompt(cx);
    cx.simulate_input("Explain the project");
    settle(cx);
    let before = draft(cx);
    assert_eq!(before.name.value(), "SDK check");
    assert_eq!(prompt_text(cx), "Explain the project");
    assert_eq!(before.agent.harness, Some(LaunchHarness::ClaudeDirect));
    click_in_body(cx, "launcher-claude-setup");
    settle(cx);
    let steps = name_of(cx, "launcher-claude-setup-target").unwrap();
    assert!(
        ["host1", "Linux x86-64", "Apple silicon Mac"]
            .iter()
            .all(|words| steps.contains(words)),
        "{steps}"
    );
    for (button, expected) in [
        ("launcher-node-install-copy", "nvm install --lts"),
        (
            "launcher-node-check-copy",
            "node --version && npm --version",
        ),
        (
            "launcher-claude-install-copy",
            "curl -fsSL https://claude.ai/install.sh | bash",
        ),
        (
            "launcher-sdk-install-copy",
            "npm install -g @anthropic-ai/claude-agent-sdk",
        ),
    ] {
        click_in_body(cx, button);
        assert_eq!(
            cx.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some(expected)
        );
    }
    click_in_body(cx, "launcher-claude-setup");
    settle(cx);
    assert!(!has_node(cx, "launcher-claude-setup-target"));
    assert_eq!(draft(cx), before);
    assert_eq!(prompt_text(cx), "Explain the project");
    assert!(helm.commands().is_empty());
    test_support::click(cx, "launcher-launch");
    settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert!(helm.commands().is_empty(), "setup cannot grant consent");
}

/// The preference push can beat the save reply. Neither that push nor a
/// second click may start a session while the write is outstanding. If the
/// host then refuses launch, retrying after setup must reuse that consent.
#[gpui::test]
fn claude_consent_continues_the_original_launch_once(cx: &mut TestAppContext) {
    claude_first_use(cx, FirstUse::DuplicateClick);
}

/// The preference is global. The user's launch request, on the other hand,
/// doesn't carry over to a replacement installation under the same host id.
#[gpui::test]
fn claude_consent_does_not_follow_a_replaced_host(cx: &mut TestAppContext) {
    claude_first_use(cx, FirstUse::ReplaceHost);
}

/// Escape during the save can't cancel the write, but it counts as moving
/// on. Only someone who waited for the save and launch gets switched to b.
/// A folder check completing behind the dialog must still bind the launch.
#[gpui::test]
fn claude_consent_counts_input_during_the_save(cx: &mut TestAppContext) {
    for case in [FirstUse::Wait, FirstUse::Escape] {
        let mut app = cx.new_app();
        claude_first_use(&mut app, case);
    }
}

/// A symlink can move while the disclosure is open. Refusal must
/// refresh the target without making the user edit the alias to retry.
/// A fast retry, a missing folder and an inconclusive lookup must
/// all preserve the last destination the user saw.
#[gpui::test]
fn claude_retry_checks_the_same_alias_again(cx: &mut TestAppContext) {
    claude_first_use(cx, FirstUse::MovedFolder);
}

/// The same installation can resolve an alias differently after a reconnect.
/// A held click must not open consent for that unseen destination, even
/// before the next lookup. A fresh click still works during the debounce.
#[gpui::test]
fn claude_reconnect_retires_a_press_on_the_resolved_folder(cx: &mut TestAppContext) {
    claude_first_use(cx, FirstUse::Reconnect);
}

/// How the user, host or destination changes during the first launch.
#[derive(Clone, Copy, PartialEq)]
enum FirstUse {
    Wait,
    Escape,
    DuplicateClick,
    MovedFolder,
    Reconnect,
    ReplaceHost,
}

/// Exercise the same dialog as Settings, this time with a launch waiting on it.
fn claude_first_use(cx: &mut TestAppContext, case: FirstUse) {
    use serde_json::json;
    let initial = LaunchDraft::new(Some(1), "/project".into(), None);
    let (mut helm, cx) = launcher_on(cx, initial);
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    test_support::click(cx, "launcher-harness-Claude (Farhelm)");
    settle(cx);
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::ClaudeDirect));
    assert!(helm.commands().is_empty());
    // A folder check can finish before the first-use question or still
    // be outstanding. In either case the request keeps what was shown.
    let folder_answer = |helm: &mut FakeHelm, cx: &mut VisualTestContext, path: &str| {
        test_support::advance(cx, std::time::Duration::from_millis(160));
        let checks = helm.commands();
        let [check] = checks.as_slice() else {
            panic!("expected folder check: {checks:?}")
        };
        assert_eq!(check.path, "/api/browse-directory");
        assert_eq!(check.body.as_ref().unwrap()["cwd"], "/project");
        helm.reply(
            check.id,
            200,
            Some(json!({"cwd":path, "parent":null, "children":[], "truncated":false})),
        );
        settle(cx);
    };
    if matches!(
        case,
        FirstUse::Wait | FirstUse::MovedFolder | FirstUse::Reconnect
    ) {
        folder_answer(&mut helm, cx, "/resolved");
        assert!(
            name_of(cx, "launcher-claude-trust")
                .unwrap()
                .contains("/resolved")
        );
    }
    if case == FirstUse::Reconnect {
        test_support::show_next_frame(cx);
        let at = test_support::center(cx, "launcher-launch");
        cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
        cx.simulate_mouse_down(at, gpui::MouseButton::Left, gpui::Modifiers::none());
        let mut hosts = hosts();
        let host = &mut hosts.entries[0].value;
        host["incarnation"] = json!(host["incarnation"].as_u64().unwrap() + 1);
        helm.push(CollectionChanges {
            collection: hosts.collection,
            meta: hosts.meta,
            upsert: hosts.entries,
            remove: Vec::new(),
        });
        settle(cx);
        // Reconnecting refreshes launch history on its own. Answer that
        // read while the button is still down so the assertion below
        // measures only what releasing it sends.
        let (creates, reads) = super::launch_tests::creates_answering_with(
            &mut helm,
            cx,
            &json!([]),
            &json!({"launches": [], "folders": [], "checkout_config_revision": 1}),
        );
        assert_eq!(reads, 1);
        assert!(creates.is_empty());
        test_support::show_next_frame(cx);
        assert_eq!(test_support::center(cx, "launcher-launch"), at);
        cx.simulate_mouse_up(at, gpui::MouseButton::Left, gpui::Modifiers::none());
        settle(cx);
        assert!(!has_node(cx, "prompt-cancel"));
        assert!(helm.commands().is_empty());
        test_support::click(cx, "launcher-launch");
        settle(cx);
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
        return;
    }
    test_support::click(cx, "launcher-launch");
    settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    test_support::click(cx, "prompt-cancel");
    settle(cx);
    assert!(helm.commands().is_empty());
    test_support::click(cx, "launcher-launch");
    settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    // Both replies use the ordered lane. Let the check finish behind
    // the disclosure before its acceptance queues the preference write.
    if case == FirstUse::Escape {
        folder_answer(&mut helm, cx, "/resolved");
    }
    test_support::click(cx, "prompt-confirm");
    settle(cx);
    let writes = helm.commands();
    let [write] = writes.as_slice() else {
        panic!("expected one save: {writes:?}")
    };
    assert_eq!(write.path, "/api/preferences");
    assert_eq!(write.body, Some(json!({"allow_claude_direct": true})));
    let before = super::launch_tests::selected(cx);
    assert_ne!(before.as_deref(), Some("b"));
    match case {
        FirstUse::DuplicateClick => test_support::click(cx, "prompt-confirm"),
        FirstUse::Escape => keys(cx, "escape"),
        FirstUse::Reconnect => unreachable!("the reconnect case ends at the fresh press"),
        FirstUse::Wait | FirstUse::ReplaceHost | FirstUse::MovedFolder => {}
    }
    settle(cx);
    assert!(has_node(cx, "prompt-confirm"));
    let mut prefs = preferences(&[], None);
    prefs.entries[0].value["allow_claude_direct"] = json!(true);
    helm.push(CollectionChanges {
        collection: prefs.collection,
        meta: prefs.meta,
        upsert: prefs.entries,
        remove: vec![],
    });
    settle(cx);
    assert!(helm.commands().is_empty());
    let replace_host = case == FirstUse::ReplaceHost;
    if replace_host {
        retarget_history_host(&mut helm, cx);
    }
    helm.reply(write.id, 204, None);
    settle(cx);
    let creates = super::launch_tests::creates(&mut helm, cx);
    assert_eq!(creates.len(), usize::from(!replace_host));
    if matches!(
        case,
        FirstUse::Wait | FirstUse::Escape | FirstUse::MovedFolder
    ) {
        let body = creates[0].body.as_ref().unwrap();
        assert_eq!(body["cwd"], "/project");
        assert_eq!(body["expected_cwd"], "/resolved");
    }
    assert_eq!(test_support::any_open(cx), replace_host);
    if matches!(case, FirstUse::Wait | FirstUse::Escape) {
        super::launch_tests::created(&mut helm, cx, creates[0].id, "b");
        let expected = if case == FirstUse::Wait {
            Some("b".into())
        } else {
            before
        };
        assert_eq!(super::launch_tests::selected(cx), expected);
    } else if case == FirstUse::MovedFolder {
        helm.reply(creates[0].id, 409, Some(json!("The folder changed.")));
        settle(cx);
        assert!(test_support::any_open(cx));
        assert!(
            name_of(cx, "launcher-claude-trust")
                .unwrap()
                .contains("/resolved")
        );
        // Retry before the host has had a chance to answer. The
        // previous refusal still applies if the alias has moved.
        test_support::click(cx, "launcher-launch");
        settle(cx);
        let early = super::launch_tests::creates(&mut helm, cx);
        assert_eq!(early.len(), 1);
        assert_eq!(early[0].body.as_ref().unwrap()["expected_cwd"], "/resolved");
        helm.reply(early[0].id, 409, Some(json!("The folder changed.")));
        settle(cx);
        for words in ["working directory does not exist: /project", "busy"] {
            test_support::advance(cx, std::time::Duration::from_millis(160));
            let checks = helm.commands();
            assert_eq!(checks.len(), 1);
            assert_eq!(checks[0].path, "/api/browse-directory");
            helm.reply(checks[0].id, 400, Some(json!(words)));
            settle(cx);
            assert_eq!(has_node(cx, "launcher-folder-problem"), words != "busy");
            assert!(
                name_of(cx, "launcher-claude-trust")
                    .unwrap()
                    .contains("/resolved")
            );
            test_support::click(cx, "launcher-launch");
            settle(cx);
            let retry = super::launch_tests::creates(&mut helm, cx);
            assert_eq!(retry.len(), 1);
            assert_eq!(retry[0].body.as_ref().unwrap()["expected_cwd"], "/resolved");
            helm.reply(retry[0].id, 409, Some(json!("The folder changed.")));
            settle(cx);
        }
        // A press begun on the old preview can't launch in the new
        // folder even when the button stays under the pointer.
        test_support::show_next_frame(cx);
        assert!(
            name_of(cx, "launcher-claude-trust")
                .unwrap()
                .contains("/resolved")
        );
        let at = test_support::center(cx, "launcher-launch");
        cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
        cx.simulate_mouse_down(at, gpui::MouseButton::Left, gpui::Modifiers::none());
        folder_answer(&mut helm, cx, "/moved");
        test_support::show_next_frame(cx);
        assert_eq!(test_support::center(cx, "launcher-launch"), at);
        cx.simulate_mouse_up(at, gpui::MouseButton::Left, gpui::Modifiers::none());
        settle(cx);
        assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
        assert!(
            name_of(cx, "launcher-claude-trust")
                .unwrap()
                .contains("/moved")
        );
        test_support::click(cx, "launcher-launch");
        settle(cx);
        let retry = super::launch_tests::creates(&mut helm, cx);
        assert_eq!(retry.len(), 1);
        let body = retry[0].body.as_ref().unwrap();
        assert_eq!(body["cwd"], "/project");
        assert_eq!(body["expected_cwd"], "/moved");
    } else if case == FirstUse::DuplicateClick {
        // Setup runs outside Farhelm. A missing SDK can be fixed without
        // changing anything in the launch request.
        helm.reply(creates[0].id, 409, Some(json!("Claude Agent SDK missing")));
        settle(cx);
        // The second click didn't answer anything. Leave the draft behind
        // its notice until the user asks to see it again.
        assert!(!test_support::any_open(cx));
        test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
        settle(cx);
        assert!(test_support::any_open(cx));
        click_in_body(cx, "launcher-claude-setup");
        settle(cx);
        assert!(has_node(cx, "launcher-claude-setup-target"));
        assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
        test_support::click(cx, "launcher-launch");
        settle(cx);
        let retry = super::launch_tests::creates(&mut helm, cx);
        assert_eq!(retry.len(), 1);
        assert_eq!(retry[0].body, creates[0].body);
    }
}

/// Installing hooks from the first-run question uses the same settings route as the switch. A successful save
/// resumes the draft once, through the normal launch path.
#[gpui::test]
fn hook_setup_success_continues_the_launch_once(cx: &mut TestAppContext) {
    use serde_json::json;

    let draft = LaunchDraft::new(Some(1), "~".into(), None);
    let (mut helm, cx) = launcher_on(cx, draft);
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    test_support::click(cx, "launcher-harness-Grok Build 2.x");
    settle(cx);
    let reads = helm.commands();
    let [read] = reads.as_slice() else {
        panic!("one setup read: {reads:?}")
    };
    assert_eq!(read.path, "/api/agent-hook-setup/grok");
    helm.reply(read.id, 200, Some(json!({ "enabled": false })));
    settle(cx);
    assert_eq!(
        name_of(cx, "prompt-confirm").as_deref(),
        Some("Set up and launch")
    );
    test_support::click(cx, "prompt-confirm");
    settle(cx);
    let writes = helm.commands();
    let [write] = writes.as_slice() else {
        panic!("one setup write: {writes:?}")
    };
    assert_eq!(write.path, read.path);
    assert_eq!(write.body, Some(json!({ "enabled": true })));
    helm.reply(write.id, 204, None);
    settle(cx);
    let creates = super::launch_tests::creates(&mut helm, cx);
    assert_eq!(creates.len(), 1);
    assert!(
        !crate::test_support::any_open(cx),
        "the launcher hides for its create"
    );
}

/// Save as template checked only the YOLO answer's save, so a click just after "Set up and launch" opened its panel,
/// which then refused the launch the user had confirmed (R-JGR7C). Specified: with the hook setup save out, Save as
/// template clicked on the frame before it is drawn busy opens no panel, and the save's success starts the launch.
#[gpui::test]
fn save_as_template_does_nothing_while_hook_setup_is_saving(cx: &mut TestAppContext) {
    use serde_json::json;

    let draft = LaunchDraft::new(Some(1), "~".into(), None);
    let (mut helm, cx) = launcher_on(cx, draft);
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    test_support::click(cx, "launcher-harness-Grok Build 2.x");
    settle(cx);
    let reads = helm.commands();
    let [read] = reads.as_slice() else {
        panic!("one setup read: {reads:?}")
    };
    helm.reply(read.id, 200, Some(json!({ "enabled": false })));
    settle(cx);
    test_support::show_next_frame(cx);
    let answer = test_support::center(cx, "prompt-confirm");
    let save = test_support::center(cx, "launcher-save-template");
    cx.update(|window, cx| {
        test_support::click_before_redraw(answer, window, cx);
        test_support::click_before_redraw(save, window, cx);
    });
    settle(cx);
    let writes = helm.commands();
    let [write] = writes.as_slice() else {
        panic!("one setup write: {writes:?}")
    };
    assert_eq!(
        write.method,
        farhelm_helm_client::Method::Put,
        "the premise: the setup save is out"
    );
    assert!(
        cx.debug_bounds("save-template-panel").is_none(),
        "the panel stays closed"
    );
    helm.reply(write.id, 204, None);
    settle(cx);
    assert_eq!(super::launch_tests::creates(&mut helm, cx).len(), 1);
}

/// New on Grok Build 2.x in `/tmp`, with the setup question on screen. Nothing the launcher sent is left unanswered but
/// what the caller's answer sends.
fn grok_setup_question(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "/tmp".into(), None));
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    test_support::click(cx, "launcher-harness-Grok Build 2.x");
    answer_grok_setup(&mut helm, cx, false);
    assert_eq!(
        name_of(cx, "prompt-alternative-1").as_deref(),
        Some("Launch without"),
        "the premise: the question is open"
    );
    test_support::show_next_frame(cx);
    (helm, cx)
}

/// Answer the one read of Grok Build 2.x's setup setting.
fn answer_grok_setup(helm: &mut FakeHelm, cx: &mut VisualTestContext, enabled: bool) {
    cx.run_until_parked();
    let reads = helm.commands();
    let [read] = reads.as_slice() else {
        panic!("one setup read: {reads:?}")
    };
    assert_eq!(read.path, "/api/agent-hook-setup/grok");
    helm.reply(
        read.id,
        200,
        Some(serde_json::json!({ "enabled": enabled })),
    );
    settle(cx);
}

/// Press "Set up and launch" and return the setting's write, unanswered.
fn save_grok_setup(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> u64 {
    test_support::click(cx, "prompt-confirm");
    cx.run_until_parked();
    let writes = helm.commands();
    let [write] = writes.as_slice() else {
        panic!("one setup write: {writes:?}")
    };
    assert_eq!(write.path, "/api/agent-hook-setup/grok");
    write.id
}

/// The line that says the setting was saved, for a launch that did not go out with it.
const SETUP_SAVED: &str = "Conversation tracking setup saved. Press Launch when you're ready.";

/// Both choices save a lasting preference. Even the old frame's controls must leave the question and draft
/// intact, or an edit could silently discard the confirmed launch or hide a failed save.
#[gpui::test]
fn either_hook_setup_save_holds_the_launcher_from_the_press(cx: &mut TestAppContext) {
    for answer in ["prompt-confirm", "prompt-alternative-0"] {
        let mut app = cx.new_app();
        let (mut helm, cx) = grok_setup_question(&mut app);
        let original = shown_draft(cx);
        click_in_body(cx, "launcher-name");
        test_support::show_next_frame(cx);
        assert!(shown_name_focus_and_selection(cx).0);
        let name = read(cx, |launcher, _, _| launcher.name.clone());
        assert!(cx.update(|_, cx| name.text(cx).is_empty()));
        let at = test_support::center(cx, answer);
        let tab = test_support::center(cx, "launcher-tabs-Command");
        let close = test_support::center(cx, "launcher-close");
        cx.update(|window, cx| {
            test_support::click_before_redraw(at, window, cx);
            // The last frame's Name handler can still receive an input method commit without a key.
            // Inspect the editor here, before a redraw could restore the original text from the draft.
            assert!(window.driver_insert_text("日本語", cx));
            assert!(name.text(cx).is_empty());
            test_support::click_before_redraw(tab, window, cx);
            test_support::click_before_redraw(close, window, cx);
        });
        settle(cx);
        let [write] = &helm.commands()[..] else {
            panic!("expected only the setting write for {answer}");
        };
        assert_eq!(write.method, farhelm_helm_client::Method::Put);
        assert_eq!(shown_draft(cx), original);
        assert!(has_node(cx, "hook-setup-consent"));

        test_support::click(cx, "launcher-search-row");
        assert_eq!(shown_search_focus_and_text(cx), (true, String::new()));
        keys(cx, "x");
        assert_eq!(shown_search_focus_and_text(cx), (true, String::new()));
        keys(cx, "enter escape");
        for control in [
            "launcher-tabs-Command",
            "launcher-reset",
            "launcher-launch",
            "launcher-cancel",
            "launcher-close",
            "prompt-alternative-1",
            "prompt-cancel",
        ] {
            test_support::click(cx, control);
            assert_eq!(shown_draft(cx), original, "{control} during {answer}");
            assert!(
                has_node(cx, "hook-setup-consent"),
                "{control} during {answer}"
            );
        }
        assert!(helm.commands().is_empty());

        // Both Escape and Enter on Cancel work as soon as the write settles, even before the next frame.
        super::replace_with_tests::tab_to_chip(cx, "prompt-cancel");
        helm.reply(write.id, 503, Some(serde_json::json!("save refused")));
        settle(cx);
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
        cx.simulate_keystrokes(if answer == "prompt-confirm" {
            "escape"
        } else {
            "enter"
        });
        settle(cx);
        assert!(!has_node(cx, "hook-setup-consent"));
        assert_eq!(shown_draft(cx), original);
        assert!(helm.commands().is_empty());
    }
}

/// A failed write has to be visible before another answer can replace it. Exercise a keyboard retry on the
/// same focused button. Only enabling setup authorizes a create, even on the second attempt.
#[gpui::test]
fn either_hook_setup_save_can_retry_only_after_showing_its_error(cx: &mut TestAppContext) {
    use serde_json::json;
    for (answer, path, body) in [
        (
            "prompt-confirm",
            "/api/agent-hook-setup/grok",
            json!({"enabled": true}),
        ),
        (
            "prompt-alternative-0",
            "/api/preferences",
            json!({"grok_hook_hint_dismissed": true}),
        ),
    ] {
        let mut app = cx.new_app();
        let (mut helm, cx) = grok_setup_question(&mut app);
        let original = shown_draft(cx);
        super::replace_with_tests::tab_to_chip(cx, answer);
        keys(cx, "enter");
        settle(cx);
        let [write] = &helm.commands()[..] else {
            panic!("expected one write for {answer}");
        };
        assert_eq!(write.method, farhelm_helm_client::Method::Put);
        assert_eq!(write.path, path);
        assert_eq!(write.body.as_ref(), Some(&body));
        assert_eq!(focused_id(cx).as_deref(), Some(answer));
        keys(cx, "enter escape");
        assert_eq!(focused_id(cx).as_deref(), Some(answer));
        assert!(helm.commands().is_empty());

        helm.reply(write.id, 503, Some(json!("fixture refused this setting")));
        settle(cx);
        assert_eq!(focused_id(cx).as_deref(), Some(answer));
        // A draw is not a presentation. Raw input reaches the drawn controls before show_next_frame.
        cx.simulate_keystrokes("enter");
        let tab = test_support::center(cx, "launcher-tabs-Command");
        cx.simulate_click(tab, Modifiers::none());
        settle(cx);
        assert_eq!(shown_draft(cx), original);
        assert!(helm.commands().is_empty());
        test_support::show_next_frame(cx);
        assert!(has_node(cx, "hook-setup-consent"));
        let error = name_of(cx, "hook-setup-save-error").expect("the inline save error");
        assert!(error.contains("fixture refused this setting"), "{error}");
        assert_eq!(shown_refusal(cx), None, "no launch was refused");
        assert!(helm.commands().is_empty(), "no automatic retry");

        super::replace_with_tests::tab_to_chip(cx, answer);
        keys(cx, "enter");
        settle(cx);
        let [retry] = &helm.commands()[..] else {
            panic!("expected one retry for {answer}");
        };
        assert_eq!(retry.method, write.method);
        assert_eq!(retry.path, path);
        assert_eq!(retry.body, write.body);
        if path == "/api/preferences" {
            let mut prefs = preferences(&[], None);
            prefs.entries[0].value["grok_hook_hint_dismissed"] = json!(true);
            helm.push(CollectionChanges {
                collection: prefs.collection,
                meta: prefs.meta,
                upsert: prefs.entries,
                remove: vec![],
            });
            settle(cx);
            assert!(
                has_node(cx, "hook-setup-consent"),
                "the push is not the reply"
            );
        }
        helm.reply(retry.id, 204, None);
        settle(cx);
        assert!(!has_node(cx, "hook-setup-consent"));
        if path == "/api/preferences" {
            assert!(helm.commands().is_empty(), "dismissal alone never launches");
            assert_eq!(shown_draft(cx), original);
            test_support::click(cx, "launcher-tabs-Command");
            assert_eq!(shown_draft(cx).tab, Tab::Command);
        } else {
            let [create] = &helm.commands()[..] else {
                panic!("expected one launch after enabling setup");
            };
            assert_eq!(create.path, "/api/sessions");
            assert_eq!(create.body.as_ref().unwrap()["cwd"], "/tmp");
        }
    }
}

/// A refusal before the command even starts needs the same presentation hold as a helm error. Otherwise the
/// very next edit can hide it. Release the preferences key before presenting the refusal to isolate the hold.
#[gpui::test]
fn a_hook_setup_save_that_cannot_start_keeps_its_reason(cx: &mut TestAppContext) {
    let (mut helm, cx) = grok_setup_question(cx);
    cx.update(|_, cx| {
        let operations = crate::session::current_operations(cx).unwrap();
        let command =
            crate::settings::hook_setup_command(crate::hook_setup::HookAgent::Antigravity, true)
                .unwrap();
        operations
            .update(cx, |operations, cx| {
                operations.start(
                    &crate::operations::OpKey::preferences(),
                    command,
                    cx,
                    |_, _| {},
                )
            })
            .unwrap();
    });
    settle(cx);
    let [other] = &helm.commands()[..] else {
        panic!("another setting must hold the preferences key");
    };
    assert_eq!(other.path, "/api/agent-hook-setup/antigravity");
    test_support::click(cx, "prompt-confirm");
    assert!(helm.commands().is_empty());
    helm.reply(other.id, 204, None);
    settle(cx);
    let tab = test_support::center(cx, "launcher-tabs-Command");
    cx.simulate_click(tab, Modifiers::none());
    test_support::show_next_frame(cx);
    assert_eq!(shown_draft(cx).tab, Tab::Agent);
    assert!(has_node(cx, "hook-setup-consent"));
    assert_eq!(
        name_of(cx, "prompt-reason"),
        Some(format!(
            "Not saved: {}",
            crate::operations::NotStarted::BUSY_REASON
        ))
    );
    assert_eq!(shown_refusal(cx), None);
    test_support::click(cx, "launcher-tabs-Command");
    assert_eq!(shown_draft(cx).tab, Tab::Command);
    assert!(helm.commands().is_empty());
}

/// A busy launcher still observes a lost host. Saving successfully cannot launch on a dead connection, nor
/// may reconnecting later spend the old answer.
#[gpui::test]
fn hook_setup_success_does_not_launch_after_a_disconnect(cx: &mut TestAppContext) {
    let (mut helm, cx) = grok_setup_question(cx);
    let write = save_grok_setup(&mut helm, cx);
    let connected = change_host(
        cx,
        HostStateView::Unreachable {
            cause: "transport-failure".into(),
            last_error: "the connection closed".into(),
        },
    );
    assert!(matches!(connected, HostStateView::Connected { .. }));
    helm.reply(write, 204, None);
    settle(cx);
    assert!(has_node(cx, "launcher-hook-setup-saved"));
    assert!(!has_node(cx, "hook-setup-consent"));
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    change_host(cx, connected);
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    test_support::click(cx, "launcher-launch");
    assert_eq!(super::launch_tests::creates(&mut helm, cx).len(), 1);
}

/// The setup question closes when it is answered, so an answer that could not launch used to look ignored. Specified:
/// "Launch without" sends nothing and shows the reason Launch itself gives, on the Command tab with an empty command and
/// on the Agent tab with a wrapper prefix that cannot be read.
#[gpui::test]
fn launch_without_says_what_launch_would(cx: &mut TestAppContext) {
    for command in [true, false] {
        let mut app = cx.new_app();
        let (mut helm, cx) = launcher_on(&mut app, LaunchDraft::new(Some(1), "/tmp".into(), None));
        assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
        if command {
            test_support::click(cx, "launcher-tabs-Command");
            test_support::click(cx, "launcher-command-agent");
            test_support::click(cx, "launcher-command-agent-option-Grok Build 2.x");
        } else {
            test_support::click(cx, "launcher-harness-Grok Build 2.x");
        }
        answer_grok_setup(&mut helm, cx, false);
        if !command {
            cx.update(|_, cx| {
                let launcher = layers::last_opened::<Launcher>(cx).expect("a launcher is open");
                launcher.update(cx, |launcher, cx| {
                    launcher.draft.edit_wrapper("env 'open".into());
                    cx.notify();
                });
            });
            settle(cx);
        }
        assert_eq!(shown_refusal(cx), None, "the premise: nothing pressed yet");
        test_support::click(cx, "prompt-alternative-1");
        let reason = shown_refusal(cx).expect("the answer says why it did not launch");
        assert!(reason.starts_with("Not launched. "), "{reason}");
        assert!(helm.commands().is_empty(), "nothing was launched");
        assert!(!has_node(cx, "hook-setup-consent"));
        test_support::click(cx, "launcher-launch");
        assert_eq!(
            shown_refusal(cx),
            Some(reason),
            "the reason is Launch's own"
        );
        assert!(helm.commands().is_empty());
    }
}

/// An answer launches only what the user saw beside it (R-5BEXS). Specified: the folder changes in the instant before
/// "Launch without" is clicked, with no frame between; nothing is sent, the launcher says that the setup changed, and the
/// next press of Launch sends one create into the new folder.
#[gpui::test]
fn launch_without_says_that_the_setup_changed(cx: &mut TestAppContext) {
    let (mut helm, cx) = grok_setup_question(cx);
    let at = test_support::center(cx, "prompt-alternative-1");
    cx.update(|window, cx| {
        let launcher = layers::last_opened::<Launcher>(cx).expect("a launcher is open");
        launcher.update(cx, |launcher, cx| {
            launcher.draft.edit_folder("/srv/other".into());
            cx.notify();
        });
        test_support::click_before_redraw(at, window, cx);
    });
    settle(cx);
    assert!(helm.commands().is_empty(), "nothing was launched");
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some(
            "Not launched. The session's setup changed before it could launch. Review it and press Launch again."
        )
    );
    test_support::click(cx, "launcher-launch");
    let creates = super::launch_tests::creates(&mut helm, cx);
    let [create] = creates.as_slice() else {
        panic!("the next press sends one create: {creates:?}")
    };
    assert_eq!(create.body.as_ref().unwrap()["cwd"], "/srv/other");
}

/// New on host1's `/tmp`, with [`acme_agent`] listed among the agents.
fn launcher_with_custom_agent(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let agent = acme_agent();
    launcher_over(
        cx,
        LaunchDraft::new(Some(1), "/tmp".into(), None),
        vec![
            listing(&["a"], &[session("a")]),
            hosts(),
            preferences(&[], None),
            CollectionState {
                collection: Collection::CustomAgents,
                meta: meta(&[&agent.id]),
                entries: vec![KeyedEntry {
                    key: agent.id.clone(),
                    value: serde_json::to_value(&agent).unwrap(),
                }],
            },
        ],
    )
}

/// The custom agents are listed beside the question, so an answer covers the list the user saw with it. Specified: the
/// registered agent goes away in the instant before "Launch without" is clicked, with no frame between, or while "Set up
/// and launch" saves. Nothing is launched and the launcher says that the list changed, after a save also that the setting
/// was saved. The next press of Launch launches once.
#[gpui::test]
fn a_changed_list_of_custom_agents_stops_a_setup_answer(cx: &mut TestAppContext) {
    use farhelm_proto::custom_agents::CustomAgent;

    for save in [false, true] {
        let mut app = cx.new_app();
        let agent = acme_agent();
        let (mut helm, cx) = launcher_with_custom_agent(&mut app);
        assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
        test_support::click(cx, "launcher-harness-Grok Build 2.x");
        answer_grok_setup(&mut helm, cx, false);
        test_support::show_next_frame(cx);
        if save {
            let write = save_grok_setup(&mut helm, cx);
            cx.update(|_, cx| {
                test_support::withdraw_presented_choice::<CustomAgent>(&agent.id, cx);
            });
            settle(cx);
            helm.reply(write, 204, None);
        } else {
            let at = test_support::center(cx, "prompt-alternative-1");
            cx.update(|window, cx| {
                test_support::withdraw_presented_choice::<CustomAgent>(&agent.id, cx);
                test_support::click_before_redraw(at, window, cx);
            });
        }
        settle(cx);
        assert!(
            super::launch_tests::creates(&mut helm, cx).is_empty(),
            "nothing was launched"
        );
        assert_eq!(
            shown_refusal(cx).as_deref(),
            Some(
                "Not launched. The list of custom agents changed. Review your agent choice and press Launch again."
            )
        );
        assert_eq!(
            name_of(cx, "launcher-hook-setup-saved").as_deref(),
            save.then_some(SETUP_SAVED)
        );
        test_support::click(cx, "launcher-launch");
        assert_eq!(super::launch_tests::creates(&mut helm, cx).len(), 1);
    }
}

/// An answer is held to the list of custom agents the user saw, not to every change since (R-5BEXS). Why: a list that is
/// again the one shown gives no reason to refuse the launch. Specified: "Set up and launch" pressed by key, the
/// registered agent removed and added back while the setting saves, and the save done before that last frame is shown:
/// one create goes out.
#[gpui::test]
fn a_list_of_custom_agents_that_changed_back_does_not_stop_a_setup_answer(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_with_custom_agent(cx);
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    test_support::click(cx, "launcher-harness-Grok Build 2.x");
    answer_grok_setup(&mut helm, cx, false);
    keys(cx, "tab tab tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("prompt-confirm"),
        "the premise: focus is on Set up and launch"
    );
    keys(cx, "enter");
    cx.run_until_parked();
    let writes = helm.commands();
    let [write] = writes.as_slice() else {
        panic!("one setup write: {writes:?}")
    };
    assert_eq!(write.path, "/api/agent-hook-setup/grok");

    let agent = acme_agent();
    let chip = "launcher-custom-acme-code";
    assert!(has_node(cx, chip), "the premise: the agent is listed");
    for listed in [false, true] {
        let entry = KeyedEntry {
            key: agent.id.clone(),
            value: serde_json::to_value(&agent).unwrap(),
        };
        helm.push(CollectionChanges {
            collection: Collection::CustomAgents,
            meta: if listed {
                meta(&[&agent.id])
            } else {
                meta(&[])
            },
            upsert: listed.then_some(entry).into_iter().collect(),
            remove: (!listed).then(|| agent.id.clone()).into_iter().collect(),
        });
        settle(cx);
        assert_eq!(has_node(cx, chip), listed, "the premise: the list followed");
    }
    helm.reply(write.id, 204, None);
    settle(cx);
    assert_eq!(super::launch_tests::creates(&mut helm, cx).len(), 1);
}

/// While the host's YOLO setting is being saved nothing may launch (R-JGR7C), and the answers have to say so. The save is
/// staged by its count, because the app sends it and the read that opens this question in order, so a real one has always
/// ended by then. Specified: "Launch without" sends nothing and gives that reason; "Set up and launch" gives it beside the
/// line that the setting was saved.
#[gpui::test]
fn a_setup_answer_waits_for_a_yolo_save_and_says_so(cx: &mut TestAppContext) {
    const REASON: &str = "Not launched. Farhelm was still saving the host's YOLO setting. Press Launch again once it finishes.";
    let hold = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let launcher = layers::last_opened::<Launcher>(cx).expect("a launcher is open");
            launcher.update(cx, |launcher, cx| {
                launcher.yolo_writes_in_flight = 1;
                cx.notify();
            });
        });
        settle(cx);
    };
    for save in [false, true] {
        let mut app = cx.new_app();
        let (mut helm, cx) = grok_setup_question(&mut app);
        if save {
            let write = save_grok_setup(&mut helm, cx);
            hold(cx);
            helm.reply(write, 204, None);
            settle(cx);
        } else {
            hold(cx);
            test_support::click(cx, "prompt-alternative-1");
        }
        assert!(helm.commands().is_empty(), "nothing was launched");
        assert_eq!(shown_refusal(cx).as_deref(), Some(REASON));
        assert_eq!(
            name_of(cx, "launcher-hook-setup-saved").as_deref(),
            save.then_some(SETUP_SAVED)
        );
    }
}

// ---- Launch pressed while the setup setting is read ----

/// The agent button of Grok Build 2.x, whose choice makes the launcher read whether hook setup is on.
pub(crate) const GROK: &str = "launcher-harness-Grok Build 2.x";

/// New in `/tmp` with every read of its opening answered, so that what the helm gets next comes from the test's keys.
fn new_in_tmp(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "/tmp".into(), None));
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    (helm, cx)
}

/// Move focus to Grok Build 2.x's button and press Enter there. Returns the setting's read, unanswered, which has to be
/// all that was sent: a create beside it would have launched before the user could be asked.
pub(crate) fn enter_on_grok(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> u64 {
    super::replace_with_tests::tab_to_chip(cx, GROK);
    keys(cx, "enter");
    grok_read(helm, cx)
}

/// The one unanswered command, which has to be the read of Grok Build 2.x's setup setting.
pub(crate) fn grok_read(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> u64 {
    cx.run_until_parked();
    let sent = helm.commands();
    let [read] = sent.as_slice() else {
        panic!("one setup read: {sent:?}")
    };
    assert_eq!(read.path, "/api/agent-hook-setup/grok");
    read.id
}

/// Answer the setting's read: whether setup is on, or `None` for a read that fails.
pub(crate) fn answer_read(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    read: u64,
    enabled: Option<bool>,
) {
    match enabled {
        Some(enabled) => helm.reply(read, 200, Some(serde_json::json!({ "enabled": enabled }))),
        None => helm.reply(
            read,
            503,
            Some(serde_json::json!("settings unavailable in this test")),
        ),
    }
    settle(cx);
}

/// The plain line that says an edit canceled a launch.
fn canceled(cx: &mut VisualTestContext) -> Option<String> {
    name_of(cx, "launcher-canceled")
}

/// Enter on an agent button chooses the agent and launches (R-YPHS5), also for an agent whose setup setting has to be
/// read first. Why: the press used to be dropped while that read was out, so Enter on Grok Build 2.x or Antigravity
/// chose the agent and then did nothing, without a word. Specified: nothing is launched before the answer; one session
/// starts when setup is on or the read fails; the same holds when Grok was already chosen, when Launch is clicked, when
/// Enter is pressed twice, and for the repeats of a held Enter.
#[gpui::test]
fn enter_on_an_agent_button_launches_once_the_setup_setting_is_read(cx: &mut TestAppContext) {
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Press {
        Enter,
        AlreadyChosen,
        Click,
        Twice,
        Held,
    }
    for press in [
        Press::Enter,
        Press::AlreadyChosen,
        Press::Click,
        Press::Twice,
        Press::Held,
    ] {
        for enabled in [Some(true), None] {
            let mut app = cx.new_app();
            let (mut helm, cx) = new_in_tmp(&mut app);
            let read = match press {
                Press::Click => {
                    test_support::click(cx, GROK);
                    let read = grok_read(&mut helm, cx);
                    test_support::click(cx, "launcher-launch");
                    read
                }
                Press::AlreadyChosen => {
                    test_support::click(cx, GROK);
                    answer_grok_setup(&mut helm, cx, true);
                    enter_on_grok(&mut helm, cx)
                }
                Press::Enter | Press::Twice | Press::Held => enter_on_grok(&mut helm, cx),
            };
            match press {
                Press::Twice => keys(cx, "enter"),
                Press::Held => {
                    for _ in 0..3 {
                        cx.update(|window, cx| {
                            window.dispatch_event(
                                gpui::PlatformInput::KeyDown(gpui::KeyDownEvent {
                                    keystroke: gpui::Keystroke::parse("enter").unwrap(),
                                    is_held: true,
                                    native_key: None,
                                    prefer_character_input: false,
                                }),
                                cx,
                            );
                        });
                        settle(cx);
                    }
                }
                _ => {}
            }
            assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::GrokBuild));
            assert!(
                super::launch_tests::sent_to(&mut helm, cx, "/api/agent-hook-setup/grok")
                    .is_empty(),
                "{press:?}: neither a second read nor a launch before the answer"
            );
            assert_eq!(canceled(cx), None);
            answer_read(&mut helm, cx, read, enabled);
            let creates = super::launch_tests::creates(&mut helm, cx);
            let [create] = creates.as_slice() else {
                panic!("{press:?}, {enabled:?}: one create, not {creates:?}");
            };
            assert_eq!(
                create.body.as_ref().unwrap()["launch"]["harness"],
                "grok-build"
            );
        }
    }
}

/// The offer decides about a launch pressed before it opened. Why: launching beside the open question would start
/// without the setup the user is just being asked about. Specified, with setup off, for Enter and for a click on Launch:
/// nothing is launched, and the question opens with focus on Cancel, since it answers that press; after another key it
/// opens and leaves focus alone (R-DJG9G).
#[gpui::test]
fn a_press_while_the_setup_setting_is_read_gives_way_to_the_offer(cx: &mut TestAppContext) {
    for click in [false, true] {
        for moved_on in [false, true] {
            let mut app = cx.new_app();
            let (mut helm, cx) = new_in_tmp(&mut app);
            let read = if click {
                test_support::click(cx, GROK);
                let read = grok_read(&mut helm, cx);
                test_support::click(cx, "launcher-launch");
                read
            } else {
                enter_on_grok(&mut helm, cx)
            };
            if moved_on {
                keys(cx, "tab");
            }
            let before = focused_id(cx);
            answer_read(&mut helm, cx, read, Some(false));
            assert_eq!(
                name_of(cx, "prompt-alternative-1").as_deref(),
                Some("Launch without"),
                "the question opened"
            );
            if moved_on {
                assert_eq!(focused_id(cx), before);
            } else {
                assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
            }
            assert!(helm.commands().is_empty(), "nothing was launched");
        }
    }
}

/// An edit cancels the launch, or an earlier key would start something the user has just changed. Specified: a changed
/// name after Enter on Grok Build 2.x shows the canceled line at once, and the answer launches nothing. Enter on another
/// agent instead launches that agent once and leaves no such line, since the edit is itself a press of Launch.
#[gpui::test]
fn an_edit_while_the_setup_setting_is_read_cancels_the_launch(cx: &mut TestAppContext) {
    let mut app = cx.new_app();
    {
        let (mut helm, cx) = new_in_tmp(&mut app);
        let read = enter_on_grok(&mut helm, cx);
        click_in_body(cx, "launcher-name");
        assert_eq!(canceled(cx), None, "a click changes nothing yet");
        keys(cx, "n");
        assert_eq!(canceled(cx).as_deref(), Some(super::view::LAUNCH_CANCELED));
        answer_read(&mut helm, cx, read, Some(true));
        assert!(helm.commands().is_empty(), "nothing was launched");
        assert_eq!(canceled(cx).as_deref(), Some(super::view::LAUNCH_CANCELED));
        test_support::click(cx, "launcher-launch");
        assert_eq!(super::launch_tests::creates(&mut helm, cx).len(), 1);
    }

    let mut app = cx.new_app();
    let (mut helm, cx) = new_in_tmp(&mut app);
    let read = enter_on_grok(&mut helm, cx);
    super::replace_with_tests::tab_to_chip(cx, "launcher-harness-Antigravity");
    keys(cx, "enter");
    assert_eq!(canceled(cx), None, "the second Enter is a press of its own");
    answer_read(&mut helm, cx, read, Some(true));
    cx.run_until_parked();
    let sent = helm.commands();
    let [second] = sent.as_slice() else {
        panic!("only the second agent's read, not {sent:?}");
    };
    assert_eq!(second.path, "/api/agent-hook-setup/antigravity");
    answer_read(&mut helm, cx, second.id, Some(true));
    let creates = super::launch_tests::creates(&mut helm, cx);
    let [create] = creates.as_slice() else {
        panic!("one create, not {creates:?}");
    };
    assert_eq!(
        create.body.as_ref().unwrap()["launch"]["harness"],
        "antigravity"
    );
}

/// Show the chosen host as the helm would after its connection changed, and return the state it had.
fn change_host(cx: &mut VisualTestContext, state: HostStateView) -> HostStateView {
    use farhelm_helm_client::collections::decode_changes;
    use farhelm_proto::ui_channel::CollectionChanges;

    let before = cx.update(|_, cx| {
        let store = crate::session::current_store(cx).unwrap();
        let collections = store.read(cx).collections();
        let key = HostView::key(1);
        let mut host = collections.get::<HostView>(&key).unwrap().clone();
        let before = std::mem::replace(&mut host.state, state);
        let changes = decode_changes(CollectionChanges {
            collection: Collection::Hosts,
            meta: collections.meta(Collection::Hosts).unwrap().clone(),
            upsert: vec![KeyedEntry {
                key,
                value: serde_json::to_value(host).unwrap(),
            }],
            remove: Vec::new(),
        })
        .unwrap();
        store.update(cx, |store, cx| store.apply(&changes, cx));
        before
    });
    settle(cx);
    before
}

/// After "Not launched." nothing may start by itself. Specified: Enter on Grok Build 2.x is waiting when the host
/// disconnects, a second Enter is refused with the reason, and the host is back before the setting is read: nothing is
/// launched. A draft refused at the first press waits for nothing either.
#[gpui::test]
fn a_refused_press_drops_a_launch_waiting_for_the_setup_setting(cx: &mut TestAppContext) {
    for launchable_first in [true, false] {
        let mut app = cx.new_app();
        let (mut helm, cx) = new_in_tmp(&mut app);
        let lost = || HostStateView::Unreachable {
            cause: "transport-failure".into(),
            last_error: "the connection closed".into(),
        };
        let (read, connected) = if launchable_first {
            let read = enter_on_grok(&mut helm, cx);
            let connected = change_host(cx, lost());
            assert_eq!(shown_refusal(cx), None, "the premise: nothing refused yet");
            keys(cx, "enter");
            (read, connected)
        } else {
            let connected = change_host(cx, lost());
            (enter_on_grok(&mut helm, cx), connected)
        };
        let reason = shown_refusal(cx).expect("the press says why");
        assert!(reason.starts_with("Not launched. "), "{reason}");
        change_host(cx, connected);
        answer_read(&mut helm, cx, read, Some(true));
        assert!(
            super::launch_tests::creates(&mut helm, cx).is_empty(),
            "nothing was launched"
        );
        assert!(is_open(cx));
    }
}

/// The launch covers what the launcher showed at the press, and the launcher says so when that changed without the
/// user. Specified, for a list of custom agents that changed during the read, a host that disconnected, and a sleeping
/// host whose default folder moved: nothing is launched and the reason shows beside Launch. It also stays when the host
/// reconnects, since a reason that went away by itself would leave the user waiting for a session that never comes, and
/// its words are then still true.
#[gpui::test]
fn a_launch_that_waited_for_the_setup_setting_says_why_it_cannot_go_out(cx: &mut TestAppContext) {
    use farhelm_proto::custom_agents::CustomAgent;
    const CHANGED: &str = "Not launched. The session's setup changed before it could launch. Review it and press Launch again.";

    // The registered agent goes away.
    {
        let mut app = cx.new_app();
        let agent = acme_agent();
        let (mut helm, cx) = launcher_over(
            &mut app,
            LaunchDraft::new(Some(1), "/tmp".into(), None),
            vec![
                listing(&["a"], &[session("a")]),
                hosts(),
                preferences(&[], None),
                CollectionState {
                    collection: Collection::CustomAgents,
                    meta: meta(&[&agent.id]),
                    entries: vec![KeyedEntry {
                        key: agent.id.clone(),
                        value: serde_json::to_value(&agent).unwrap(),
                    }],
                },
            ],
        );
        assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
        let read = enter_on_grok(&mut helm, cx);
        cx.update(|_, cx| {
            test_support::withdraw_presented_choice::<CustomAgent>(&agent.id, cx);
        });
        settle(cx);
        answer_read(&mut helm, cx, read, Some(true));
        assert!(helm.commands().is_empty(), "nothing was launched");
        assert_eq!(
            shown_refusal(cx).as_deref(),
            Some(
                "Not launched. The list of custom agents changed. Review your agent choice and press Launch again."
            )
        );
    }

    // The host disconnects.
    {
        let mut app = cx.new_app();
        let (mut helm, cx) = new_in_tmp(&mut app);
        let read = enter_on_grok(&mut helm, cx);
        let connected = change_host(
            cx,
            HostStateView::Unreachable {
                cause: "transport-failure".into(),
                last_error: "the connection closed".into(),
            },
        );
        assert_eq!(shown_refusal(cx), None, "nothing is said before the answer");
        answer_read(&mut helm, cx, read, Some(true));
        let reason = format!("Not launched. {}", super::launch::HOST_LOST);
        assert_eq!(shown_refusal(cx).as_deref(), Some(reason.as_str()));
        change_host(cx, connected);
        assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
        assert_eq!(shown_refusal(cx), Some(reason), "after the reconnect");
    }

    // A sleeping host's default folder is the selected session's once that session is listed there.
    let mut app = cx.new_app();
    let hosts = fixture_hosts(&[0, 11]);
    let host: HostView = serde_json::from_value(hosts.entries[1].value.clone()).unwrap();
    assert!(matches!(host.state, HostStateView::Suspended { .. }));
    let mut sleeping = LaunchDraft::new(Some(1), "~".into(), None);
    sleeping.choose_host(host.id, "~".into());
    let (mut helm, cx) = launcher_with_hosts(&mut app, sleeping, hosts);
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    let read = enter_on_grok(&mut helm, cx);
    let mut listed = change(
        listing_meta(&["a"], 1, false),
        &[session("a").host(host.id).cwd("/srv/remote-work")],
        &[],
    );
    listed.upsert[0].value["host_identity"] = serde_json::json!(host.identity);
    helm.push(listed);
    settle(cx);
    assert_eq!(
        draft(cx).folder.value(),
        "/srv/remote-work",
        "the premise: the default folder moved"
    );
    answer_read(&mut helm, cx, read, Some(true));
    assert_eq!(shown_refusal(cx).as_deref(), Some(CHANGED));
    // The session listed there gets its tunnels read. A wake or a create would show beside that.
    let sent = helm.commands();
    assert!(
        sent.iter()
            .all(|command| command.path == "/api/sessions/a/tunnels"),
        "nothing was launched: {sent:?}"
    );
}

/// A press that Launch ignores is not kept to launch later. Specified: Enter on Grok Build 2.x while the host's YOLO
/// setting is being saved launches nothing, also once the save has ended and the setup setting is read (R-JGR7C).
#[gpui::test]
fn a_press_during_a_yolo_save_is_not_remembered(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_in_tmp(cx);
    let saving = |cx: &mut VisualTestContext, count| {
        cx.update(|_, cx| {
            let launcher = layers::last_opened::<Launcher>(cx).expect("a launcher is open");
            launcher.update(cx, |launcher, cx| {
                launcher.yolo_writes_in_flight = count;
                cx.notify();
            });
        });
        settle(cx);
    };
    saving(cx, 1);
    let read = enter_on_grok(&mut helm, cx);
    saving(cx, 0);
    answer_read(&mut helm, cx, read, Some(true));
    assert!(helm.commands().is_empty(), "nothing was launched");
    assert!(is_open(cx));
    assert_eq!(shown_refusal(cx), None);
}

/// Another key or click does not cancel the launch but counts as moving on, so the session must not take over what the
/// user is doing now (R-8E0C9). Switching to another app and back is no input to Farhelm. Specified: after Enter on Grok
/// Build 2.x and a click into the name field, or on the agent already chosen, which also goes through the launcher's edit
/// path, one session starts and the open one stays selected; after a switch to another app instead, the new session
/// opens.
#[gpui::test]
fn input_that_edits_nothing_still_launches_without_taking_focus(cx: &mut TestAppContext) {
    for clicked in [Some("launcher-name"), Some(GROK), None] {
        let mut app = cx.new_app();
        let (mut helm, cx) = new_in_tmp(&mut app);
        let before = super::launch_tests::selected(cx);
        let read = enter_on_grok(&mut helm, cx);
        if let Some(clicked) = clicked {
            click_in_body(cx, clicked);
            assert!(!has_node(cx, "launcher-canceled"), "{clicked}");
        } else {
            cx.deactivate_window();
            settle(cx);
            cx.update(|window, _| window.activate_window());
            settle(cx);
        }
        answer_read(&mut helm, cx, read, Some(true));
        let creates = super::launch_tests::creates(&mut helm, cx);
        let [create] = creates.as_slice() else {
            panic!("one create after {clicked:?}, not {creates:?}");
        };
        super::launch_tests::created(&mut helm, cx, create.id, "b");
        let expected = if clicked.is_some() {
            before
        } else {
            Some("b".into())
        };
        assert_eq!(super::launch_tests::selected(cx), expected, "{clicked:?}");
    }
}

/// Give the launcher a shortcut that can switch tabs without moving focus.
/// Both New's host and the replacement's host skip YOLO confirmation.
fn tab_switch_window(
    cx: &mut TestAppContext,
    fields: farhelm_proto::launcher::TemplateFields,
) -> (FakeHelm, &mut VisualTestContext) {
    let (mut helm, cx) = super::replace_with_tests::window_with_marked_template(
        cx,
        session("a").invocation("true"),
        fields,
    );
    let mut hosts = fixture_hosts(&[0, 8]);
    for host in &mut hosts.entries {
        host.value["yolo_without_asking"] = true.into();
    }
    helm.push(CollectionChanges {
        collection: hosts.collection,
        meta: hosts.meta,
        upsert: hosts.entries,
        remove: Vec::new(),
    });
    settle(cx);
    (helm, cx)
}

/// Leave focus behind on the tab the template hides. Only a fresh Enter after
/// that tab reappears may submit, even if GPUI redraws for an earlier key.
fn enter_on_inactive_tab(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    tab: &str,
    path: &str,
) -> serde_json::Value {
    use super::launch_tests::sent_to;

    assert!(read(cx, |launcher, _, cx| launcher
        .chosen_host(cx)
        .unwrap()
        .yolo_without_asking));
    super::replace_with_tests::tab_to_chip(cx, tab);
    assert_eq!(selected_state(cx, tab), Some(true));
    keys(cx, crate::actions::QUICK_LAUNCH_CHORD);
    assert_eq!(selected_state(cx, tab), Some(false));
    assert_eq!(focused_id(cx).as_deref(), Some(tab));
    assert!(sent_to(helm, cx, path).is_empty());

    keys(cx, "enter");
    assert!(sent_to(helm, cx, path).is_empty(), "switching tabs");
    assert_eq!(selected_state(cx, tab), Some(true));
    assert_eq!(focused_id(cx).as_deref(), Some(tab));
    // keys() would present the new tab before the rapid second press.
    test_support::press(cx, "enter", false);
    test_support::release(cx, "enter");
    assert!(sent_to(helm, cx, path).is_empty(), "before presentation");
    test_support::show_next_frame(cx);
    assert_eq!(focused_id(cx).as_deref(), Some(tab));
    test_support::press(cx, "enter", true);
    test_support::release(cx, "enter");
    assert!(sent_to(helm, cx, path).is_empty(), "held Enter");
    keys(cx, "enter");
    let sent = sent_to(helm, cx, path);
    assert_eq!(sent.len(), 1, "fresh Enter on {tab}: {sent:?}");
    sent.into_iter().next().unwrap().body.unwrap()
}

/// A command template can hide a YOLO agent while its tab keeps focus. Enter
/// must show that agent before another press can start it (R-YPHS5).
#[gpui::test]
fn enter_reveals_the_inactive_agent_tab_before_launch(cx: &mut TestAppContext) {
    use farhelm_proto::launcher::{LauncherKind, TemplateFields};

    let (mut helm, cx) = tab_switch_window(
        cx,
        TemplateFields {
            kind: Some(LauncherKind::Command),
            command: Some("true".into()),
            yolo: Some(false),
            ..Default::default()
        },
    );
    let mut start = LaunchDraft::new(Some(1), "~".into(), None);
    start.edit_folder("/src/app".into());
    start.choose_harness(LaunchHarness::OpenCode, None, None);
    cx.update(|window, cx| assert!(open(start, &Mark::take(cx), window, cx).is_some()));
    answer_catalog(&mut helm, cx, Some(serde_json::json!([])));
    assert_eq!(
        node_of(cx, "launcher-permissions-YOLO").unwrap().toggled,
        Some(gpui::Toggled::True)
    );
    let body = enter_on_inactive_tab(&mut helm, cx, "launcher-tabs-Agent", "/api/sessions");
    let selection: LaunchSelection = serde_json::from_value(body["launch"].clone()).unwrap();
    assert_eq!(selection.harness, LaunchHarness::OpenCode);
    assert_eq!(selection.permissions, Some(LaunchPermission::Yolo));
}

/// The reverse switch requires a fresh press even for a safe command. In
/// Replace with that press also authorizes deleting the running source.
#[gpui::test]
fn enter_reveals_the_inactive_command_tab_before_replace(cx: &mut TestAppContext) {
    use farhelm_proto::launcher::{LauncherKind, TemplateFields};

    let (mut helm, cx) = tab_switch_window(
        cx,
        TemplateFields {
            kind: Some(LauncherKind::Agent),
            agent: Some(LaunchHarness::Bash),
            ..Default::default()
        },
    );
    assert!(cx.update(|window, cx| super::entry::open_replace_with("a", window, cx)));
    answer_catalog(&mut helm, cx, None);
    test_support::click(cx, "launcher-tabs-Command");
    click_in_body(cx, "launcher-yolo-No");
    assert_eq!(draft(cx).command.command, "true");
    assert_eq!(draft(cx).command.yolo, Some(false));
    assert!(
        name_of(cx, "launcher-source-warning")
            .unwrap()
            .contains("replacing kills the agent")
    );
    let body = enter_on_inactive_tab(
        &mut helm,
        cx,
        "launcher-tabs-Command",
        "/api/sessions/a/replace",
    );
    assert_eq!(body["with"]["command"]["command"], "true");
    assert_eq!(body["with"]["command"]["yolo"], false);
    assert_eq!(body["only_if_nothing_alive"], false);
}

/// Enter on an already selected Agent tab launches even if a setup read started when the arrow key brought it back.
/// Specified: Grok Build 2.x chosen, the Command tab shown, then Left to the Agent tab and Enter there, with the answer
/// (setup on) arriving before the next frame: one session starts.
#[gpui::test]
fn enter_on_the_agent_tab_launches_the_agent_it_brings_back(cx: &mut TestAppContext) {
    const AGENT_TAB: &str = "launcher-tabs-Agent";
    let (mut helm, cx) = new_in_tmp(cx);
    test_support::click(cx, GROK);
    let first = grok_read(&mut helm, cx);
    test_support::click(cx, "launcher-tabs-Command");
    answer_read(&mut helm, cx, first, Some(true));
    super::replace_with_tests::tab_to_chip(cx, "launcher-tabs-Command");
    keys(cx, "left");
    assert_eq!(focused_id(cx).as_deref(), Some(AGENT_TAB), "the premise");
    let read = grok_read(&mut helm, cx);
    test_support::show_next_frame(cx);
    cx.simulate_keystrokes("enter");
    helm.reply(read, 200, Some(serde_json::json!({ "enabled": true })));
    let creates = super::launch_tests::creates(&mut helm, cx);
    let [create] = creates.as_slice() else {
        panic!("one create, not {creates:?}");
    };
    assert_eq!(
        create.body.as_ref().unwrap()["launch"]["harness"],
        "grok-build"
    );
}

/// Closing the launcher takes the press back. Specified: Cancel during the read, and the answer launches nothing.
#[gpui::test]
fn closing_the_launcher_drops_a_launch_waiting_for_the_setup_setting(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_in_tmp(cx);
    let read = enter_on_grok(&mut helm, cx);
    test_support::click(cx, "launcher-cancel");
    answer_read(&mut helm, cx, read, Some(true));
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    assert!(!test_support::any_open(cx), "the launcher stays closed");
}

/// The hook answer can authorize a suspended host's normal wake. Such a launch was available when answered even
/// though the launcher could not yet compile a request on a connected host.
#[gpui::test]
fn hook_setup_success_can_resume_the_shown_host(cx: &mut TestAppContext) {
    let hosts = fixture_hosts(&[0, 11]);
    let host: HostView = serde_json::from_value(hosts.entries[1].value.clone()).unwrap();
    assert!(matches!(host.state, HostStateView::Suspended { .. }));
    let mut draft = LaunchDraft::new(Some(host.id), "~".into(), None);
    draft.choose_host(host.id, "~".into());
    let (mut helm, cx) = launcher_with_hosts(cx, draft, hosts);
    super::wake_tests::assert_published_host(cx, &host);
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());

    test_support::click(cx, "launcher-harness-Grok Build 2.x");
    let commands = helm.commands();
    let [read] = &commands[..] else {
        panic!("one hook setting read expected, got {commands:?}");
    };
    assert_eq!(read.path, "/api/agent-hook-setup/grok");
    helm.reply(read.id, 200, Some(serde_json::json!({"enabled": false})));
    settle(cx);
    assert_eq!(
        name_of(cx, "prompt-confirm").as_deref(),
        Some("Set up and launch")
    );
    test_support::click(cx, "prompt-confirm");
    let commands = helm.commands();
    let [write] = &commands[..] else {
        panic!("one hook setting write expected, got {commands:?}");
    };
    assert_eq!(write.path, read.path);
    assert_eq!(write.body, Some(serde_json::json!({"enabled": true})));
    helm.reply(write.id, 204, None);
    settle(cx);
    let commands = helm.commands();
    let [resume] = &commands[..] else {
        panic!("one Resume after setup expected, got {commands:?}");
    };
    assert_eq!(resume.path, format!("/api/hosts/{}/resume", host.id));
    assert!(name_of(cx, "launch-wake").is_some());
}

/// The checked state an element under `id` reports in a fresh frame.
fn toggled(cx: &mut VisualTestContext, id: &str) -> Option<gpui::Toggled> {
    test_support::frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .and_then(|node| node.toggled)
}

/// What a screen reader gets for the element drawn under `id` in a fresh frame ([`test_support::spoken`]).
pub(super) fn name_of(cx: &mut VisualTestContext, id: &str) -> Option<String> {
    test_support::frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .and_then(|node| test_support::spoken(&node).map(str::to_owned))
}

/// The element id of the `index`th typed search result in a fresh frame, for the selector helpers that take one
/// ([`test_support::click`], [`test_support::center`]). Result ids name their choice, not their slot (R-SAMRN), so
/// tests that check the list's order ask by position here. The id is leaked because the debug-bounds helpers take
/// `&'static str`, and a test leaks only a handful. Panics when there is no such row, since every caller goes on to act
/// on it.
pub(crate) fn search_option(cx: &mut VisualTestContext, index: usize) -> &'static str {
    let nodes = test_support::frame(cx);
    let row = test_support::search_option(&nodes, index)
        .unwrap_or_else(|| panic!("search result {index} was not drawn"));
    let id = row
        .element_id
        .as_deref()
        .expect("a search result has an id")
        .to_owned();
    id.leak()
}

/// The element id of the `index`th recent setup in the side column in a fresh frame, leaked as [`search_option`]'s is.
/// Panics when there is no such row; [`recent_name`] asks whether there is one.
pub(crate) fn recent_row(cx: &mut VisualTestContext, index: usize) -> &'static str {
    let nodes = test_support::frame(cx);
    let row = test_support::recent_row(&nodes, index)
        .unwrap_or_else(|| panic!("recent setup {index} was not drawn"));
    let id = row
        .element_id
        .as_deref()
        .expect("a recent setup has an id")
        .to_owned();
    id.leak()
}

/// The accessible name of the `index`th recent setup in the side column in a fresh frame, or `None` when there is no
/// such row.
pub(crate) fn recent_name(cx: &mut VisualTestContext, index: usize) -> Option<String> {
    let nodes = test_support::frame(cx);
    test_support::recent_row(&nodes, index)
        .and_then(|node| node.label.as_deref().map(str::to_owned))
}

/// The selected state of the `index`th recent setup in the side column in a fresh frame, or `None` when there is no
/// such row.
pub(crate) fn recent_selected(cx: &mut VisualTestContext, index: usize) -> Option<bool> {
    let nodes = test_support::frame(cx);
    test_support::recent_row(&nodes, index).and_then(|node| node.selected)
}

/// Click the `index`th recent setup in the side column, which must be drawn.
pub(crate) fn click_recent(cx: &mut VisualTestContext, index: usize) {
    let row = recent_row(cx, index);
    test_support::click(cx, row);
}

/// The accessible name of the `index`th typed search result in a fresh frame, or `None` when there is no such row.
pub(crate) fn option_name(cx: &mut VisualTestContext, index: usize) -> Option<String> {
    let nodes = test_support::frame(cx);
    test_support::search_option(&nodes, index)
        .and_then(|node| node.label.as_deref().map(str::to_owned))
}

/// The selected state of the `index`th typed search result in a fresh frame, or `None` when there is no such row.
pub(crate) fn option_selected(cx: &mut VisualTestContext, index: usize) -> Option<bool> {
    let nodes = test_support::frame(cx);
    test_support::search_option(&nodes, index).and_then(|node| node.selected)
}

/// Whether the element under `selector` was drawn in the last frame.
fn drawn(cx: &mut VisualTestContext, selector: &'static str) -> bool {
    cx.debug_bounds(selector).is_some()
}

/// The text of the refusal shown beside the main action, if one is.
pub(super) fn shown_refusal(cx: &mut VisualTestContext) -> Option<String> {
    name_of(cx, "launcher-refusal")
}

/// A Codex launch carrying `model`, `effort` and `permissions`, with a stored resume command.
pub(super) fn codex(
    model: Option<&str>,
    effort: Option<LaunchEffort>,
    permissions: Option<LaunchPermission>,
) -> SessionLaunch {
    SessionLaunch::Agent {
        custom_reporting: None,
        selection: LaunchSelection {
            custom_agent: None,
            harness: LaunchHarness::Codex,
            model: model.map(str::to_owned),
            effort: effort.map(Into::into),
            permissions,
            permission_flags: None,
            guarded_reviewer: None,
            workspace_trust: None,
            wrapper_prefix: None,
            container: None,
        },
        start: vec!["codex".into(), "{farhelm_args}".into()],
        resume: Some(vec![
            "codex".into(),
            "{conversation}".into(),
            "{farhelm_args}".into(),
        ]),
    }
}

/// R-RCSSY and R-E3V4R: New opens a dialog on the Agent tab with no agent type, the search box first, then the
/// destination rows, and focus in the search box (the command field). The header names the mode.
#[gpui::test]
fn new_opens_on_the_agent_tab_with_focus_in_the_search_box(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    assert!(drawn(cx, "launcher"), "the launcher's dialog is drawn");
    assert!(drawn(cx, "launcher-folder-row") && drawn(cx, "launcher-name-row"));
    assert!(
        has_node(cx, "launcher-folder"),
        "the folder is an editable field"
    );
    assert!(drawn(cx, "launcher-tabs"));
    assert!(drawn(cx, "launcher-more-options"), "the Agent tab is shown");
    assert!(
        !drawn(cx, "launcher-wrapper-row"),
        "More options starts closed"
    );
    assert_eq!(
        name_of(cx, "launcher-more-options").as_deref(),
        Some("More options. Wrapper prefix. None set.")
    );
    assert!(
        !drawn(cx, "launcher-command-row"),
        "the Command tab's do not"
    );
    assert_eq!(draft(cx).tab, Tab::Agent);
    assert_eq!(name_of(cx, "launcher").as_deref(), Some("New session"));
    assert!(
        read(cx, |launcher, window, cx| launcher
            .search
            .focus_handle(cx)
            .is_focused(window)),
        "focus starts in the search box"
    );
    let search = test_support::bounds(cx, "launcher-search-row");
    let body = test_support::bounds(cx, "launcher-body");
    let close = test_support::bounds(cx, "launcher-close");
    assert!(
        search.bottom() <= body.top() && search.center().y == close.center().y,
        "the command field and Close sit on one line above the scrolling form"
    );
    assert!(drawn(cx, "launcher-command-hints"));
    assert!(has_node(cx, "launcher-empty-launch-hint"));
    // Both decorations share the field's well. Their pointer handling must leave typing with the editor.
    for adornment in ["launcher-command-mark", "launcher-empty-launch-hint"] {
        test_support::click(cx, adornment);
        assert!(
            search_focused(cx),
            "{adornment} sent focus to the text editor"
        );
    }
    keys(cx, "c l a u d e");
    assert_eq!(
        search_text(cx),
        "claude",
        "focus stayed in the command field"
    );
    assert!(!drawn(cx, "launcher-command-hints"));
    assert!(!has_node(cx, "launcher-empty-launch-hint"));
}

/// The action still names the launch target to assistive technology after removing the visible summary.
/// A Command draft includes its launch kind. The declared agent joins the name after a choice.
#[gpui::test]
fn the_launch_action_names_its_target_without_a_footer_summary(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    assert_eq!(
        name_of(cx, "launcher-launch").as_deref(),
        Some("Launch host1 · ~")
    );
    assert!(!has_node(cx, "launcher-summary-target"));
    assert!(!has_node(cx, "launcher-summary-choices"));
    test_support::click(cx, "launcher-tabs-Command");
    assert_eq!(
        name_of(cx, "launcher-launch").as_deref(),
        Some("Launch Command · host1 · ~")
    );
    click_in_body(cx, "launcher-command-agent");
    test_support::click(cx, "launcher-command-agent-option-Codex");
    assert_eq!(
        name_of(cx, "launcher-launch").as_deref(),
        Some("Launch Command · Codex · host1 · ~")
    );
}

/// The footer makes Launch primary and Reset choices quiet in both appearances, so they have distinct hierarchy.
#[gpui::test]
fn the_footer_keeps_launch_primary_and_reset_quiet(cx: &mut TestAppContext) {
    let mut draft = LaunchDraft::new(Some(1), "~".into(), None);
    draft.choose_harness(LaunchHarness::Codex, None, None);
    let (_helm, cx) = launcher_on(cx, draft);
    assert_eq!(
        launch_help(cx).as_deref(),
        Some("Start the session"),
        "the premise: Launch is available"
    );
    click_in_body(cx, "launcher-folder");
    assert!(
        folder_focused(cx),
        "the premise: neither footer button owns focus"
    );
    cx.simulate_mouse_move(point(px(0.), px(0.)), None, Modifiers::none());
    for appearance in [Preference::Light, Preference::Dark] {
        cx.update(|_, cx| theme::set_preference(appearance, cx));
        settle(cx);
        let (palette, pointer, quads) = cx.update(|window, cx| {
            (
                theme::palette(cx),
                window.mouse_position(),
                window.painted_quads(),
            )
        });
        assert_eq!(palette.dark, appearance == Preference::Dark);
        {
            // Buttons have no outline since the restyle, so Launch's place in the hierarchy comes from the accent
            // fill alone.
            let (id, fill) = ("launcher-launch", palette.accent_fill);
            let bounds = test_support::bounds(cx, id);
            assert!(!bounds.contains(&pointer), "the premise: {id} is unhovered");
            // The scene snaps the paint to device pixels. Match the button's own quad, since its parent may
            // already paint the same color behind the button.
            let painted_bounds = cx.update(|window, _| {
                Bounds::from_corners(
                    window.pixel_snap_point(bounds.origin),
                    window.pixel_snap_point(bounds.bottom_right()),
                )
                .scale(window.scale_factor())
            });
            assert!(
                quads.iter().any(|quad| {
                    quad.bounds == painted_bounds
                        && quad.content_mask.bounds.contains(&painted_bounds.center())
                        && quad.background == Background::from(theme::color(fill))
                }),
                "{appearance:?}: {id} paints its tier's resting fill"
            );
            // The button keeps a one-pixel edge so every tier has the same size, but draws it transparent. GPUI
            // paints a border as separate quads clipped to strips, all at the button's bounds, so no quad there may
            // carry a visible border color.
            assert!(
                !quads
                    .iter()
                    .any(|quad| quad.bounds == painted_bounds && quad.border_color.a > 0.),
                "{appearance:?}: {id} paints no outline"
            );
        }
        let reset = test_support::bounds(cx, "launcher-reset");
        let reset = cx.update(|window, _| {
            Bounds::from_corners(
                window.pixel_snap_point(reset.origin),
                window.pixel_snap_point(reset.bottom_right()),
            )
            .scale(window.scale_factor())
        });
        assert!(
            !quads.iter().any(|quad| {
                quad.bounds == reset
                    && quad.content_mask.bounds.contains(&reset.center())
                    && quad.background == Background::from(theme::color(palette.button_rest))
            }),
            "{appearance:?}: Reset does not take the neutral fill"
        );
    }
}

/// At the minimum window size the body can scroll while the pinned footer and header stay in view. Tab and
/// Shift+Tab wrap between Launch and the command field, and the footer's other actions keep their reading order.
#[gpui::test]
fn the_footer_actions_follow_reading_order_and_wrap_to_the_command_field(cx: &mut TestAppContext) {
    let mut launch = LaunchDraft::new(Some(1), "~".into(), None);
    let _ = launch.choose_harness(LaunchHarness::Codex, None, None);
    let (_helm, cx) = launcher_on(cx, launch);
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    settle(cx);
    assert_eq!(
        name_of(cx, "launcher-launch").as_deref(),
        Some("Launch Codex · host1 · ~"),
    );
    assert!(
        search_focused(cx),
        "search holds the keyboard with no results open"
    );
    let at_endpoint = |cx: &mut VisualTestContext, id| {
        let node = test_support::frame(cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .expect("the endpoint is drawn");
        assert!(node.flags.focused, "{id} has focus");
        assert_eq!(node.visible_bounds, node.bounds, "{id} is visible");
    };
    let start = test_support::bounds(cx, "launcher-search-box").top();
    let folder = test_support::bounds(cx, "launcher-folder-row").top();
    keys(cx, "shift-tab");
    at_endpoint(cx, "launcher-launch");
    super::browse_tests::scroll_body(cx, -4000.);
    assert!(
        test_support::bounds(cx, "launcher-folder-row").top() < folder,
        "the body scrolls independently of the pinned rows"
    );
    assert_eq!(test_support::bounds(cx, "launcher-search-box").top(), start);
    at_endpoint(cx, "launcher-launch");
    keys(cx, "tab");
    assert!(search_focused(cx));
    keys(cx, "tab");
    at_endpoint(cx, "launcher-close");
    super::browse_tests::scroll_body(cx, 4000.);
    assert_eq!(test_support::bounds(cx, "launcher-search-box").top(), start);
    keys(cx, "shift-tab");
    assert!(search_focused(cx));
    keys(cx, "shift-tab");
    at_endpoint(cx, "launcher-launch");
    for id in [
        "launcher-save-template",
        "launcher-reset",
        "launcher-cancel",
    ] {
        keys(cx, "shift-tab");
        assert_eq!(focused_id(cx).as_deref(), Some(id));
    }
}

/// Three Experimental badges can push the picker onto a third line at
/// minimum width. Don't waste a line if the next choice still fits.
/// The shells and their divider wrap as one choice. Measure actual labels
/// with the real text system because fallback fonts affect wrapping (R-VE9DD).
#[test]
fn the_harness_picker_wraps_only_when_needed_at_the_minimum_width() {
    with_real_text_system(|cx| {
        let (_, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
        cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
        settle(cx);
        let chips: Vec<_> = test_support::frame(cx)
            .into_iter()
            .filter(|node| {
                node.role == Some(Role::Button)
                    && node.element_id.as_ref().is_some_and(|id| {
                        id.starts_with("launcher-harness-") || id.starts_with("launcher-shells-")
                    })
            })
            .collect();
        assert_eq!(
            chips.len(),
            crate::launcher::words::HARNESS_PICKER_ORDER.len(),
            "the premise: every harness chip was drawn"
        );
        let row = test_support::bounds(cx, "launcher-harness-row");
        let mut choices: Vec<_> = chips
            .iter()
            .filter(|chip| {
                chip.element_id
                    .as_deref()
                    .is_some_and(|id| id.starts_with("launcher-harness-"))
            })
            .map(|chip| chip.bounds)
            .collect();
        choices.push(test_support::bounds(cx, "launcher-shells-row"));
        choices.sort_by(|a, b| {
            a.top()
                .as_f32()
                .total_cmp(&b.top().as_f32())
                .then_with(|| a.left().as_f32().total_cmp(&b.left().as_f32()))
        });
        let mut lines = 1;
        for pair in choices.windows(2) {
            if pair[0].top() == pair[1].top() {
                continue;
            }
            lines += 1;
            // RadioGroup leaves six pixels between chips. Allow one
            // pixel for rounding from layout to drawn bounds.
            assert!(
                row.right() - pair[0].right() < pair[1].size.width + px(7.),
                "the next choice would fit on the preceding line: {pair:?}"
            );
        }
        assert!(lines <= 3, "the picker occupies {lines} lines");
        assert_eq!(
            test_support::bounds(cx, "launcher-shells-Bash").top(),
            test_support::bounds(cx, "launcher-shells-Zsh").top(),
            "the shell chips stay together"
        );
    });
}

/// Recent setups are keyboard choices of the field, so Tab proceeds from the header into the form without stopping
/// on them even when all launch destinations are offered.
#[gpui::test]
fn tab_follows_the_launch_groups_when_all_placements_are_offered(cx: &mut TestAppContext) {
    use super::recents_view_tests::{chosen, history, launched};

    let mut start = LaunchDraft::new(Some(1), "/tmp".into(), None);
    let _ = start.choose_harness(LaunchHarness::Codex, None, None);
    let (mut helm, cx) = super::environment_launch_tests::window_with(
        cx,
        start,
        fixture_hosts(&[0]),
        super::environment_launch_tests::plain_preferences(),
    );
    let recent = history(vec![launched(
        "/tmp",
        &chosen(LaunchHarness::Codex, None, None, None),
    )]);
    let account = super::environment_tests::account(
        true,
        farhelm_proto::tensorlake::SshKeyStatus::NotCreated,
    );
    for command in helm.commands() {
        let body = if command.path == "/api/tensorlake" {
            Some(serde_json::to_value(&account).unwrap())
        } else if command.path.starts_with("/api/launch-history?") {
            Some(recent.clone())
        } else {
            None
        };
        helm.reply(command.id, 200, body);
    }
    settle(cx);
    assert!(recent_name(cx, 0).is_some());
    // Establish both placement offers before checking the focus order of the closed form.
    click_in_body(cx, "launcher-host");
    assert!(drawn(cx, "launcher-host-option-New sandbox"));
    assert!(drawn(cx, "launcher-host-option-New container"));
    keys(cx, "escape");
    test_support::click(cx, "launcher-search-row");
    assert!(search_focused(cx));
    for id in [
        "launcher-close",
        "launcher-destination-Folder",
        "launcher-destination-Managed checkout",
        "launcher-host",
        "launcher-folder",
        "launcher-browse",
        "launcher-name",
        "launcher-tabs-Agent",
        "launcher-harness-Codex",
    ] {
        keys(cx, "tab");
        let nodes = test_support::frame(cx);
        assert!(
            crate::session_list::host_rail::tests::within(&nodes, id)
                .iter()
                .any(|node| node.flags.focused),
            "Tab reached {id}"
        );
    }
}

/// An unavailable host still has a name in the action's accessible target.
#[gpui::test]
fn the_action_says_unavailable_host_for_a_host_it_cannot_name(cx: &mut TestAppContext) {
    for host in [Some(99), None] {
        let (_helm, cx) = launcher_on(cx, LaunchDraft::new(host, "~".into(), None));
        assert_eq!(
            name_of(cx, "launcher-launch").as_deref(),
            Some("Launch Unavailable host · ~"),
            "host {host:?}"
        );
    }
}

/// Clone keeps a mode-specific name and an empty command field so the user knows what Enter will start.
#[gpui::test]
fn the_clone_header_names_its_mode_and_keeps_focus(cx: &mut TestAppContext) {
    let source = super::draft_tests::session(codex(
        Some("gpt-5"),
        Some(LaunchEffort::High),
        Some(LaunchPermission::Yolo),
    ));
    let (_helm, cx) = launcher_on(cx, LaunchDraft::clone_of(&source, Some(1)));
    assert_eq!(name_of(cx, "launcher").as_deref(), Some("Clone session"));
    assert_eq!(
        name_of(cx, "launcher-launch").as_deref(),
        Some("Launch Codex · host1 · /src/project")
    );
    assert!(search_focused(cx));
    assert!(drawn(cx, "launcher-command-hints"));
}

/// A press of Launch on an incomplete draft says why beside it, "Not launched." first (R-ZVB57: "an incomplete attempt
/// says why beside Launch"); before the press the reason is Launch's hover help only, and an edit takes the line away
/// until the next press (launcher-enter.spec's "launcher ${attempt} explains an incomplete setup beside Launch"). Why:
/// Launch stays pressable while refused, so that a press can say why (`Button::refused`), and its hover help is how a
/// user learns the reason without trying, as the old `aria-disabled` button's tooltip was. The refused look follows the
/// same refusal and is not read here. New with no agent type gives the reason in Launch's help. A press
/// shows it beside Launch, a valid folder edit clears it and Enter there brings it back. Choosing Codex
/// then completes the draft and restores Launch's ordinary help.
#[gpui::test]
fn a_refused_press_says_why_beside_the_main_action(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    assert_eq!(
        launch_help(cx).as_deref(),
        Some("Choose an agent or shell before launching")
    );
    assert_eq!(shown_refusal(cx), None, "nothing is said before a press");
    test_support::click(cx, "launcher-launch");
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. Choose an agent or shell before launching")
    );
    click_in_body(cx, "launcher-folder");
    assert!(
        folder_focused(cx),
        "the premise: the click focused the folder field"
    );
    // Appending a letter to ~ would introduce a second refusal for a named home (R-S6C04).
    test_support::select_all_text(cx);
    cx.simulate_input("/src");
    settle(cx);
    assert_eq!(draft(cx).folder.value(), "/src");
    assert_eq!(shown_refusal(cx), None, "an edit takes the reason away");
    keys(cx, "enter");
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. Choose an agent or shell before launching"),
        "Enter in a single-line field presses the main action"
    );
    test_support::click(cx, "launcher-harness-Codex");
    assert_eq!(
        draft(cx).agent.harness,
        Some(LaunchHarness::Codex),
        "the premise: the click chose Codex"
    );
    assert_eq!(
        launch_help(cx).as_deref(),
        Some("Start the session"),
        "a complete draft gets Launch's own help back"
    );
}

/// Specified: pressing Launch on New with no agent draws the refusal beside Launch with the Alert role. Why: the
/// refusal must be exposed as an alert, not just ordinary text ("launcher refusals use warning colors in ${appearance}
/// appearance", `e2e/tests/composer-word-search.spec.ts` at `24bc0580`, its `role="alert"` assertion). A browser reads
/// out an alert by its role. GPUI does not, so the words are announced politely as well.
#[gpui::test]
fn the_refusal_beside_launch_is_an_alert(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    test_support::click(cx, "launcher-launch");
    let refusal = test_support::frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some("launcher-refusal"))
        .expect("the premise: the refusal is drawn");
    assert_eq!(refusal.role, Some(Role::Alert));
    let words = refusal.label.unwrap().to_string();
    assert_eq!(
        test_support::announced(cx, "launcher-refusal-words"),
        Some((words, Live::Polite))
    );
}

/// The hover help Launch shows once the pointer has rested on it for the hover delay, which for a draft Launch would
/// refuse is the refusal's reason. The pointer stays on Launch afterwards; a later click elsewhere moves it.
pub(crate) fn launch_help(cx: &mut VisualTestContext) -> Option<String> {
    let launch = test_support::center(cx, "launcher-launch");
    cx.simulate_mouse_move(launch, None, Modifiers::none());
    test_support::advance(cx, layers::HOVER_DELAY);
    cx.update(|window, cx| layers::shown_tooltip(window, cx))
        .map(|shown| shown.text.to_string())
}

/// In Restart with, the help of Reset choices names the field it clears as the label above does: a session file for
/// OMP, a session ID for Goose, a conversation ID for Claude (R-QD59H). A name no field on screen carries would leave
/// the user guessing what they are about to lose.
#[gpui::test]
fn reset_choices_help_names_the_field_it_clears(cx: &mut TestAppContext) {
    for (harness, label, name) in [
        (LaunchHarness::Omp, "Session file", "session file"),
        (LaunchHarness::Goose, "Session ID", "session ID"),
        (LaunchHarness::Claude, "Conversation ID", "conversation ID"),
    ] {
        let launch = super::draft_tests::agent_launch(super::draft_tests::selection(harness), true);
        let mut source = super::draft_tests::session(launch);
        source.restart_offer = RestartOffer::default();
        let restart = LaunchDraft::restart_with("missing", &source, Some(1)).unwrap();
        let (_helm, cx) = launcher_on(cx, restart);
        assert!(
            painted(cx, label),
            "{harness:?}: the premise: the field is on screen under this label"
        );
        let reset = test_support::center(cx, "launcher-reset");
        cx.simulate_mouse_move(reset, None, Modifiers::none());
        test_support::advance(cx, layers::HOVER_DELAY);
        let help = cx
            .update(|window, cx| layers::shown_tooltip(window, cx))
            .map(|shown| shown.text.to_string());
        assert_eq!(
            help,
            Some(format!(
                "Restore the session's current settings and clear the {name}."
            )),
            "{harness:?}"
        );
    }
}

/// Typing in a field is the draft's edit: the folder typed is the user's, so a host change would keep it.
#[gpui::test]
fn typing_in_the_folder_edits_the_draft(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "".into(), None));
    click_in_body(cx, "launcher-folder");
    assert!(
        folder_focused(cx),
        "the premise: the click focused the folder field"
    );
    keys(cx, "/ s r c");
    let draft = draft(cx);
    assert_eq!(draft.folder.value(), "/src");
    assert!(draft.folder.is_touched());
}

/// The tabs (R-RCSSY: "Agent and Command are two tabs, each showing only its own fields, and switching keeps each tab's
/// draft"): Right on the focused tab switches to Command with focus on it, its fields show, and the Agent tab's typed
/// wrapper prefix is still there, in the draft and in its field, when the user comes back with Home.
#[gpui::test]
fn the_tabs_switch_fields_and_keep_each_draft(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    click_in_body(cx, "launcher-more-options");
    click_in_body(cx, "launcher-wrapper");
    assert!(
        focused(cx, Field::Wrapper),
        "the premise: the click focused the wrapper prefix"
    );
    keys(cx, "n i c e");
    test_support::click(cx, "launcher-tabs-Agent");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("launcher-tabs-Agent"),
        "the premise: the click focused the Agent tab"
    );
    keys(cx, "right");
    assert_eq!(draft(cx).tab, Tab::Command);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("launcher-tabs-Command"),
        "focus went with the choice"
    );
    assert!(drawn(cx, "launcher-command-row") && !drawn(cx, "launcher-wrapper-row"));
    keys(cx, "home");
    assert_eq!(draft(cx).tab, Tab::Agent);
    assert_eq!(draft(cx).agent.wrapper, "nice");
    assert_eq!(
        read(cx, |launcher, _, cx| launcher.wrapper.text(cx).to_string()),
        "nice"
    );
}

/// Restart with starts on Cancel, hides the tabs (it holds the launch kind) and the initial prompt (it holds that too;
/// a Codex start offers one elsewhere). An untitled source keeps its folder and host in the explanation. A refused press says
/// "Restart error." first (R-VHSJ2 and R-Q8HQG).
#[gpui::test]
fn restart_with_starts_on_cancel_and_says_restart_error(cx: &mut TestAppContext) {
    let mut source = super::draft_tests::session(codex(None, None, None));
    source.restart_offer = RestartOffer::Resume;
    source.title.clear();
    let restart = LaunchDraft::restart_with("missing", &source, Some(1)).unwrap();
    let (_helm, cx) = launcher_on(cx, restart);
    assert_eq!(
        name_of(cx, "launcher").as_deref(),
        Some("Restart session · untitled session in /src/project on host1")
    );
    assert_eq!(
        name_of(cx, "launcher-mode-summary").as_deref(),
        Some("Resume the untitled session in /src/project on host1 with different settings")
    );
    assert!(!drawn(cx, "launcher-command-hints"));
    assert!(
        !drawn(cx, "launcher-tabs"),
        "Restart with holds the launch kind"
    );
    assert!(!drawn(cx, "launcher-prompt-row"), "and the initial prompt");
    assert!(
        !drawn(cx, "launcher-name-row"),
        "and the name, whose field is not drawn"
    );
    assert_eq!(
        name_of(cx, "launcher-folder-held").as_deref(),
        Some("/src/project"),
        "the held folder is shown as text"
    );
    assert!(
        !has_node(cx, "launcher-folder"),
        "and its field is not drawn"
    );
    let cancel_focused = read(cx, |launcher, window, _| {
        launcher.cancel_focus.is_focused(window)
    });
    assert!(cancel_focused, "Restart with starts on Cancel");
    test_support::click(cx, "launcher-launch");
    let refusal = shown_refusal(cx).unwrap_or_default();
    assert!(refusal.starts_with("Restart error. "), "{refusal}");
}

/// Reset choices puts the wrapper prefix back to New's (empty) and the field follows the draft.
#[gpui::test]
fn reset_choices_empties_the_wrapper_field(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    click_in_body(cx, "launcher-more-options");
    click_in_body(cx, "launcher-wrapper");
    assert!(
        focused(cx, Field::Wrapper),
        "the premise: the click focused the wrapper prefix"
    );
    keys(cx, "n i c e");
    assert_eq!(
        draft(cx).agent.wrapper,
        "nice",
        "the premise: the prefix was typed"
    );
    test_support::click(cx, "launcher-reset");
    assert_eq!(draft(cx).agent.wrapper, "");
    let shown = read(cx, |launcher, _, cx| launcher.wrapper.text(cx).to_string());
    assert_eq!(shown, "");
}

/// Switching registrations first empties the old field. Cancel is then harmless.
/// Retyping the same value for the new agent must protect that agent's draft.
#[gpui::test]
fn a_card_distinguishes_custom_agent_prefills(cx: &mut TestAppContext) {
    for model in [false, true] {
        let first = acme_agent();
        let second = farhelm_proto::custom_agents::CustomAgent {
            id: "beta-code".into(),
            display_name: "Beta Code".into(),
            command: "beta-code".into(),
            ..acme_agent()
        };
        let mut launch = LaunchDraft::new(Some(1), "~".into(), None);
        launch.choose_custom_agent(&first, None, None);
        let field = if model {
            launch.agent.model = Some("high".into());
            "launcher-custom-model"
        } else {
            launch.agent.custom_effort = "high".into();
            "launcher-custom-effort"
        };
        let (mut helm, cx) = launcher_over(
            cx,
            launch,
            vec![
                hosts(),
                preferences(&[], None),
                CollectionState {
                    collection: Collection::CustomAgents,
                    meta: meta(&[&first.id, &second.id]),
                    entries: [&first, &second]
                        .into_iter()
                        .map(|agent| KeyedEntry {
                            key: agent.id.clone(),
                            value: serde_json::to_value(agent).unwrap(),
                        })
                        .collect(),
                },
            ],
        );
        let card = crate::layers_tests::install_card(
            cx,
            std::rc::Rc::new(|_| Some(point(px(4.), px(4.)))),
        );
        click_in_body(cx, "launcher-custom-beta-code");
        assert_eq!(draft(cx).agent.custom_agent.as_deref(), Some("beta-code"));
        assert!(draft(cx).agent.custom_effort.is_empty() && draft(cx).agent.model.is_none());
        super::replace_with_tests::tab_to_chip(cx, "launcher-cancel");
        card.take_focus(cx);
        keys(cx, "escape");
        assert_eq!(focused_id(cx).as_deref(), Some("launcher-cancel"));
        click_in_body(cx, field);
        keys(cx, "h i g h");
        let before = draft(cx);
        if model {
            assert_eq!(before.agent.model.as_deref(), Some("high"));
        } else {
            assert_eq!(before.agent.custom_effort, "high");
        }
        let _ = helm.commands();
        for target in ["launcher-custom-acme-code", "launcher-cancel"] {
            super::replace_with_tests::tab_to_chip(cx, target);
            card.take_focus(cx);
            if target == "launcher-cancel" {
                card.disappear(cx);
            } else {
                keys(cx, "escape");
            }
            assert_eq!(focused_id(cx).as_deref(), Some("launcher-search-row"));
            keys(cx, "enter");
            assert_eq!(draft(cx), before);
            assert!(helm.commands().is_empty());
            assert_eq!(card.answers.get(), 0);
        }
    }
}

/// Returning to the query would let Enter launch. Returning to Cancel, Close, Reset or Clear
/// could lose the message or wrapper. Restart with starts on Cancel, safe only until an edit.
#[gpui::test]
fn a_card_keeps_the_launcher_draft(cx: &mut TestAppContext) {
    for restart in [false, true] {
        let mut source = super::draft_tests::session(codex(None, None, None));
        source.restart_offer = RestartOffer::Resume;
        let launch = if restart {
            LaunchDraft::restart_with("a", &source, Some(1)).unwrap()
        } else {
            LaunchDraft::clone_of(&source, Some(1))
        };
        let (mut helm, cx) = launcher_on(cx, launch);
        let card = crate::layers_tests::install_card(
            cx,
            std::rc::Rc::new(|_| Some(point(px(4.), px(4.)))),
        );
        let clear = if restart {
            assert_eq!(focused_id(cx).as_deref(), Some("launcher-cancel"));
            let cancel = test_support::focused_handle(cx);
            assert!(!cx.update(|window, cx| crate::focus::is_destructive(&cancel, window, cx)));
            click_in_body(cx, "launcher-more-options");
            click_in_body(cx, "launcher-wrapper");
            assert!(focused(cx, Field::Wrapper));
            keys(cx, "n i c e");
            assert_eq!(draft(cx).agent.wrapper, "nice");
            "launcher-reset"
        } else {
            click_in_body(cx, "launcher-more-options");
            click_in_body(cx, "launcher-wrapper");
            keys(cx, "n i c e");
            assert_eq!(draft(cx).agent.wrapper, "nice");
            focus_prompt(cx);
            keys(cx, "h i");
            assert_eq!(draft(cx).prompt, "hi");
            "launcher-clear-prompt"
        };
        let before = shown_draft(cx);
        // The opening reads are independent of the card. No press below should send anything.
        let _ = helm.commands();
        let switch = (!restart).then_some("launcher-harness-Claude");
        for target in switch
            .into_iter()
            .chain([clear, "launcher-close", "launcher-cancel"])
        {
            super::replace_with_tests::tab_to_chip(cx, target);
            card.take_focus(cx);
            if target == "launcher-cancel" {
                card.disappear(cx);
            } else {
                keys(cx, "escape");
            }
            assert_eq!(focused_id(cx).as_deref(), Some("launcher-search-row"));
            keys(cx, "enter");
            assert_eq!(shown_draft(cx), before);
            assert!(helm.commands().is_empty());
            assert_eq!(card.answers.get(), 0);
        }
        super::replace_with_tests::tab_to_chip(cx, "launcher-cancel");
        keys(cx, "enter");
        assert!(!test_support::any_open(cx));
    }
}

/// With no results or panel open, Cancel, the header Close and Escape each discard the launcher
/// draft (`CONTRACT/launcher-composer.md`;
/// the old Cancel: "close without starting anything"). Why this matters: a launcher that stayed open, or kept its draft
/// for the next New, would leave the user's way out broken.
#[gpui::test]
fn cancel_close_and_escape_close_the_launcher(cx: &mut TestAppContext) {
    for way in ["cancel", "close", "escape"] {
        let (_helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
        assert!(is_open(cx), "{way}: the premise: the launcher is open");
        match way {
            "cancel" => test_support::click(cx, "launcher-cancel"),
            "close" => test_support::click(cx, "launcher-close"),
            _ => keys(cx, "escape"),
        }
        settle(cx);
        assert!(!is_open(cx), "{way} closed the launcher");
    }
}

/// Clear initial prompt empties the prompt in the draft and its field, and goes away with it (the old launcher's
/// button under a non-empty prompt).
#[gpui::test]
fn clear_initial_prompt_empties_the_prompt(cx: &mut TestAppContext) {
    let source = super::draft_tests::session(codex(None, None, None));
    let (_helm, cx) = launcher_on(cx, LaunchDraft::clone_of(&source, Some(1)));
    assert!(
        !drawn(cx, "launcher-clear-prompt"),
        "nothing to clear while the prompt is empty"
    );
    click_in_body(cx, "launcher-prompt");
    assert!(
        focused(cx, Field::Prompt),
        "the premise: the click focused the prompt"
    );
    keys(cx, "h i");
    assert_eq!(
        draft(cx).prompt,
        "hi",
        "the premise: the prompt holds the typed text"
    );
    click_in_body(cx, "launcher-clear-prompt");
    assert_eq!(draft(cx).prompt, "");
    assert_eq!(
        read(cx, |launcher, _, cx| launcher.prompt.text(cx).to_string()),
        ""
    );
    assert!(!drawn(cx, "launcher-clear-prompt"));
}

/// The draft may arrive with a malformed wrapper. Reveal its error and keep the editor mounted through the
/// correction, so the user can keep typing. A valid prefix can be folded into its summary.
#[gpui::test]
fn a_wrapper_prefix_that_does_not_parse_is_said_at_once(cx: &mut TestAppContext) {
    let mut start = LaunchDraft::new(Some(1), "~".into(), None);
    start.edit_wrapper("nice '".into());
    let (_helm, cx) = launcher_on(cx, start);
    assert!(
        has_node(cx, "launcher-wrapper-error"),
        "the invalid prefix opened More options"
    );
    click_in_body(cx, "launcher-more-options");
    assert!(
        has_node(cx, "launcher-wrapper-error"),
        "the error cannot be folded away"
    );
    click_in_body(cx, "launcher-wrapper");
    assert!(
        focused(cx, Field::Wrapper),
        "the premise: the click focused the wrapper prefix"
    );
    keys(cx, "end backspace");
    assert!(
        !has_node(cx, "launcher-wrapper-error"),
        "a prefix that parses says nothing"
    );
    assert!(
        focused(cx, Field::Wrapper),
        "correcting the text kept the editor focused"
    );
    click_in_body(cx, "launcher-more-options");
    assert!(!drawn(cx, "launcher-wrapper-row"));
    assert_eq!(
        name_of(cx, "launcher-more-options").as_deref(),
        Some("More options. Wrapper prefix. Wrapper prefix: nice ."),
        "the folded row names the corrected prefix"
    );
}

/// A folded row must surface both launch values. Changing Destination can refuse the named start without editing
/// its selector, so it must reopen the disclosure and explain how to resolve that conflict.
#[gpui::test]
fn a_checkout_reveals_the_folded_conversation_it_refuses(cx: &mut TestAppContext) {
    let mut start = LaunchDraft::new(Some(1), "~".into(), None);
    start.choose_harness(LaunchHarness::Claude, None, None);
    start.edit_conversation("named-target".into());
    start.edit_wrapper("nice".into());
    let (_helm, cx) = launcher_on(cx, start);
    assert!(!drawn(cx, "launcher-conversation-row"));
    assert!(!drawn(cx, "launcher-wrapper-row"));
    assert_eq!(
        name_of(cx, "launcher-more-options").as_deref(),
        Some(
            "More options. Conversation ID · Wrapper prefix. Conversation ID: named-target. Wrapper prefix: nice."
        )
    );
    // The chips are drawn for the eye only, since the row's name already gives both values.
    for chip in [
        "launcher-more-options-conversation",
        "launcher-more-options-wrapper",
    ] {
        assert!(has_node(cx, chip), "{chip} is drawn");
        assert_eq!(name_of(cx, chip), None, "{chip} is not read a second time");
    }
    assert!(!has_node(cx, "launcher-more-options-none"));
    click_in_body(cx, "launcher-destination-Managed checkout");
    assert!(
        draft(cx).checkout.is_some(),
        "the destination switched to a checkout"
    );
    assert!(drawn(cx, "launcher-conversation-row"));
    assert_eq!(
        name_of(cx, "launcher-conversation-error").as_deref(),
        Some(super::request::CONVERSATION_IN_CHECKOUT)
    );
    click_in_body(cx, "launcher-more-options");
    assert!(
        drawn(cx, "launcher-conversation-row"),
        "the field remains refused"
    );
    click_in_body(cx, "launcher-destination-Folder");
    assert!(
        draft(cx).checkout.is_none(),
        "the destination switched back to a folder"
    );
    assert!(!has_node(cx, "launcher-conversation-error"));
    assert!(
        drawn(cx, "launcher-conversation-row"),
        "the user can still edit the selector"
    );
    click_in_body(cx, "launcher-more-options");
    assert!(!drawn(cx, "launcher-conversation-row"));
}

/// The ASCII refusal is hard to act on if the offending character is invisible. Each launcher must show it in the
/// editable selector, name the field in the error and accept the remaining text once the user deletes the spelling.
/// New covers OpenCode's session ID because OpenCode has no Restart.
#[gpui::test]
fn a_hidden_character_in_a_conversation_is_visible_and_removable(cx: &mut TestAppContext) {
    use super::draft_tests::{agent_launch, selection, session};

    let mut new = LaunchDraft::new(Some(1), "~".into(), None);
    new.choose_harness(LaunchHarness::Codex, None, None);
    let mut opencode = LaunchDraft::new(Some(1), "~".into(), None);
    opencode.choose_harness(LaunchHarness::OpenCode, None, None);
    let mut source = session(codex(None, None, None));
    source.restart_offer = RestartOffer::default();
    let file = session(agent_launch(selection(LaunchHarness::Pi), true));
    for (start, noun) in [
        (new, "Conversation ID"),
        (opencode, "Session ID"),
        (LaunchDraft::clone_of(&file, Some(1)), "Session file path"),
        (
            LaunchDraft::replace_with("a", &source, Some(1)),
            "Conversation ID",
        ),
        (
            LaunchDraft::restart_with("a", &source, Some(1)).unwrap(),
            "Conversation ID",
        ),
    ] {
        let mut app = cx.new_app();
        let required = start.requires_conversation();
        let (_helm, cx) = launcher_on(&mut app, start);
        if !required {
            click_in_body(cx, "launcher-more-options");
        }
        click_in_body(cx, "launcher-conversation");
        assert!(focused(cx, Field::Conversation));
        paste(cx, "a\u{200b}");
        let shown = |cx: &mut VisualTestContext| {
            read(cx, |launcher, _, cx| {
                launcher.conversation.text(cx).to_string()
            })
        };
        assert_eq!(shown(cx), "a<U+200B>");
        assert_eq!(draft(cx).conversation, "a\u{200b}");
        assert_eq!(
            name_of(cx, "launcher-conversation-error"),
            Some(format!(
                "{noun} may contain only printable ASCII characters, without spaces, quotes or backslashes"
            ))
        );
        assert!(focused(cx, Field::Conversation));
        keys(cx, "home right shift-end backspace");
        assert_eq!(shown(cx), "a");
        assert_eq!(draft(cx).active_conversation(), Some("a"));
        assert!(!has_node(cx, "launcher-conversation-error"));
    }
}

/// A name that looks nonempty in the field can be all whitespace after decoding. New must send the exact value
/// so the title check can refuse a tab or newline. A Unicode line separator is also spelled out but passes that check.
#[gpui::test]
fn spelled_out_whitespace_reaches_the_title_check(cx: &mut TestAppContext) {
    use super::launch_tests::creates;
    use farhelm_proto::text::check_session_title_printable;

    for (typed, raw) in [
        ("<U+0009>", "\t"),
        (" <U+000A> ", " \n "),
        ("<U+2028>", "\u{2028}"),
    ] {
        let mut app = cx.new_app();
        let mut start = LaunchDraft::new(Some(1), "~".into(), None);
        start.choose_harness(LaunchHarness::Codex, None, None);
        let (mut helm, cx) = launcher_on(&mut app, start);
        assert!(creates(&mut helm, cx).is_empty());
        click_in_body(cx, "launcher-name");
        assert!(shown_name_focus_and_selection(cx).0);
        cx.simulate_input(typed);
        settle(cx);
        assert_eq!(draft(cx).name.value(), raw);
        test_support::click(cx, "launcher-launch");
        let sent = creates(&mut helm, cx);
        let [create] = &sent[..] else {
            panic!("expected one create, got {sent:?}")
        };
        let title = create.body.as_ref().unwrap()["title"].as_str().unwrap();
        assert_eq!(title, raw);
        // The fake helm has no supervisor. Apply the supervisor's shared check to the actual request.
        if raw == "\u{2028}" {
            assert_eq!(check_session_title_printable(title), Ok(()));
        } else {
            let refusal = check_session_title_printable(title).unwrap_err();
            helm.reply(create.id, 400, Some(serde_json::json!(refusal)));
            settle(cx);
            assert_eq!(shown_refusal(cx), Some(format!("Not launched. {refusal}")));
        }
    }
}

/// The literal code would pass the ASCII check. Enter must validate the character the draft read back instead,
/// showing the same refusal as a paste of the character and sending no create (R-YQCPT).
#[gpui::test]
fn a_typed_conversation_spelling_is_refused_before_launch(cx: &mut TestAppContext) {
    let mut start = LaunchDraft::new(Some(1), "~".into(), None);
    start.choose_harness(LaunchHarness::Codex, None, None);
    let (mut helm, cx) = launcher_on(cx, start);
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    click_in_body(cx, "launcher-more-options");
    click_in_body(cx, "launcher-conversation");
    assert!(focused(cx, Field::Conversation));
    cx.simulate_input("<U+200B>");
    settle(cx);
    assert_eq!(draft(cx).conversation, "\u{200b}");
    assert!(focused(cx, Field::Conversation));
    keys(cx, "enter");
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some(
            "Not launched. Conversation ID may contain only printable ASCII characters, without spaces, quotes or backslashes"
        )
    );
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
}

/// A restart with no captured conversation always exposes its selector, even once there is a usable value to send.
#[gpui::test]
fn a_required_conversation_cannot_be_folded(cx: &mut TestAppContext) {
    let mut source = super::draft_tests::session(codex(None, None, None));
    source.restart_offer = RestartOffer::default();
    let mut restart = LaunchDraft::restart_with("missing", &source, Some(1)).unwrap();
    assert!(
        restart.requires_conversation(),
        "the source has no captured conversation"
    );
    restart.edit_conversation("have a space".into());
    let (_helm, cx) = launcher_on(cx, restart);
    assert!(drawn(cx, "launcher-conversation-row"));
    assert!(has_node(cx, "launcher-conversation-error"));
    click_in_body(cx, "launcher-conversation");
    assert!(
        focused(cx, Field::Conversation),
        "the click focused the required text input"
    );
    keys(cx, "end shift-home");
    cx.simulate_input("named-target");
    settle(cx);
    assert_eq!(draft(cx).conversation, "named-target");
    assert!(!has_node(cx, "launcher-conversation-error"));
    click_in_body(cx, "launcher-more-options");
    assert!(
        drawn(cx, "launcher-conversation-row"),
        "the valid selector is still required"
    );
}

// ---- The Agent tab's choices -----------------------------------------------------------------------------------------

/// Answer the launcher's catalog read with `rows` (`GET /api/launch-catalog`), or with a 500 when `rows` is `None`.
/// Answer the main view's other commands with plain success in the same pass. Answering them in send order also
/// preserves the order required for any ordered commands among them.
pub(super) fn answer_catalog(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    rows: Option<serde_json::Value>,
) {
    cx.run_until_parked();
    let mut read = false;
    for command in helm.commands() {
        if command.path.ends_with("launch-catalog") {
            read = true;
            match &rows {
                Some(rows) => helm.reply(command.id, 200, Some(rows.clone())),
                None => helm.reply(command.id, 500, None),
            }
        } else {
            helm.reply(command.id, 200, None);
        }
    }
    assert!(read, "the premise: the launcher read the catalog");
    settle(cx);
}

/// A catalog with one Codex model offering `efforts`.
fn codex_catalog(efforts: &[&str]) -> serde_json::Value {
    serde_json::json!([{ "id": "gpt-5", "harness": "codex", "efforts": efforts }])
}

/// Whether a fresh frame painted `words` anywhere.
fn painted(cx: &mut VisualTestContext, words: &str) -> bool {
    test_support::frame(cx)
        .into_iter()
        .any(|node| node.texts.iter().any(|text| text.text.contains(words)))
}

/// A harness chip chooses its agent type, which then offers its own effort and permissions (R-GGZXH: the Agent tab's
/// choices follow the agent type; the old launcher's harness row, effort and permission segments). Why this matters: an
/// effort or a permission the agent type does not offer would be refused at launch with no way to see why. Specified:
/// before any agent type, effort offers only Default and permissions Guarded and YOLO; after Codex, with a catalog
/// model offering low, medium and high, effort offers Default and those three, and permissions Guarded, YOLO and Custom
/// with the "About permission modes" help beside them.
#[gpui::test]
fn a_harness_chip_chooses_the_agent_and_its_offered_choices(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    answer_catalog(
        &mut helm,
        cx,
        Some(codex_catalog(&["low", "medium", "high"])),
    );
    assert!(has_node(cx, "launcher-effort-Default") && !has_node(cx, "launcher-effort-High"));
    assert!(
        has_node(cx, "launcher-permissions-Guarded") && has_node(cx, "launcher-permissions-YOLO")
    );
    assert_eq!(
        toggled(cx, "launcher-permissions-Guarded"),
        Some(gpui::Toggled::True),
        "before any agent type, New's default asks for Guarded and shows it chosen"
    );
    assert!(
        !has_node(cx, "launcher-permissions-Custom"),
        "Custom waits for an agent type that offers it"
    );

    test_support::click(cx, "launcher-harness-Codex");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Codex));
    for effort in ["Default", "Low", "Medium", "High"] {
        let id = format!("launcher-effort-{effort}");
        assert!(has_node(cx, &id), "effort {effort} is offered");
    }
    for permission in ["Guarded", "YOLO", "Custom"] {
        let id = format!("launcher-permissions-{permission}");
        assert!(has_node(cx, &id), "permission {permission} is offered");
    }
    assert!(has_node(cx, "launcher-permission-help"));
    test_support::click(cx, "launcher-effort-High");
    assert_eq!(draft(cx).agent.effort, Some(LaunchEffort::High));
}

/// The permission warning used to survive in the accessible description even when the short card
/// cut it off. Check the actual paragraphs and the final warning's painted extent in a tall window.
fn assert_guarded_help(cx: &mut VisualTestContext, id: &'static str) {
    let expected = crate::permission::words::permission_help(
        LaunchHarness::Codex,
        Some(LaunchPermission::Guarded),
    );
    let shown = cx
        .update(|window, cx| layers::shown_tooltip(window, cx))
        .unwrap();
    // Both controls say the same thing. Compare centers to catch a stale card even where the
    // help tracker sits inside the control's border and the selector includes it.
    assert_eq!(
        shown.target_bounds().unwrap().center(),
        test_support::center(cx, id),
        "{id}"
    );
    assert_eq!(shown.text.as_ref(), expected);
    let layers::Help::Paragraphs(parts) = shown.presentation() else {
        panic!("expected paragraph help");
    };
    assert!(
        parts
            .iter()
            .map(|part| part.accessible_name().to_string())
            .eq(expected.split("\n\n"))
    );
    shown.assert_end_beyond_short_help(&test_support::frame(cx));
}

/// Both controls must show the warning on hover and keyboard focus. The neighboring YOLO segment
/// has its own short explanation, and Enter on the question mark must still open the docs.
#[test]
fn guarded_permission_help_survives_hover_and_keyboard_focus() {
    with_real_text_system(|cx| {
        let mut start = LaunchDraft::new(Some(1), "~".into(), None);
        start.choose_harness(LaunchHarness::Codex, None, None);
        let (_helm, cx) = launcher_on(cx, start);
        cx.simulate_resize(gpui::size(px(1200.), px(1200.)));
        settle(cx);
        let guarded = "launcher-permissions-Guarded";
        let about = "launcher-permission-help";
        assert_eq!(toggled(cx, guarded), Some(gpui::Toggled::True));
        for id in [guarded, about] {
            super::recents_view_tests::recent_help(cx, id).unwrap();
            assert_guarded_help(cx, id);
        }
        super::recents_view_tests::recent_help(cx, "launcher-permissions-YOLO").unwrap();
        let short = cx
            .update(|window, cx| layers::shown_tooltip(window, cx))
            .unwrap();
        assert!(matches!(short.presentation(), layers::Help::Line(_)));
        assert_eq!(
            short.text.as_ref(),
            crate::permission::words::permission_tooltip(LaunchPermission::Yolo)
        );

        cx.simulate_mouse_move(point(px(0.), px(0.)), None, Modifiers::none());
        settle(cx);
        assert!(search_focused(cx));
        for id in [guarded, about] {
            for _ in 0..50 {
                keys(cx, "tab");
                if focused_id(cx).as_deref() == Some(id) {
                    break;
                }
            }
            assert_eq!(focused_id(cx).as_deref(), Some(id));
            test_support::advance(cx, layers::HOVER_DELAY);
            assert_guarded_help(cx, id);
        }
        assert!(cx.opened_url().is_none());
        keys(cx, "enter");
        assert_eq!(
            cx.opened_url().as_deref(),
            Some(super::words::PERMISSION_DOCS)
        );
    });
}

/// Search uses a pane or a floating list depending on width. Both must show the full warning
/// while the field keeps keyboard focus, even though the result itself never takes focus.
#[test]
fn guarded_permission_help_in_both_search_layouts() {
    for (width, wide) in [
        (px(1200.), true),
        (crate::bootstrap::MIN_WINDOW_SIZE.width, false),
    ] {
        with_real_text_system(|cx| {
            let mut start = LaunchDraft::new(Some(1), "~".into(), None);
            start.choose_harness(LaunchHarness::Codex, None, None);
            let (_helm, cx) = launcher_on(cx, start);
            cx.simulate_resize(gpui::size(width, px(1200.)));
            settle(cx);
            assert!(search_focused(cx));
            super::search_view_tests::type_in(cx, "perms:guarded");
            assert_eq!(option_name(cx, 0).as_deref(), Some("Permissions: Guarded"));
            assert_eq!(cx.debug_bounds("launcher-command-pane").is_some(), wide);
            let row = search_option(cx, 0);
            super::recents_view_tests::recent_help(cx, row).unwrap();
            assert_guarded_help(cx, row);
            assert!(search_focused(cx));
        });
    }
}

/// More than five effort choices, Default included, are a select instead of segments, as the old launcher switched to
/// a native select past five.
#[gpui::test]
fn many_efforts_are_a_select(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    answer_catalog(
        &mut helm,
        cx,
        Some(codex_catalog(&["low", "medium", "high", "xhigh", "max"])),
    );
    test_support::click(cx, "launcher-harness-Codex");
    assert!(
        has_node(cx, "launcher-effort"),
        "the effort control is drawn"
    );
    assert!(
        !has_node(cx, "launcher-effort-Default"),
        "and it is not segments"
    );
}

/// Enter on a harness chip chooses it and then presses Launch (R-YPHS5: "Enter on one applies that choice and then
/// launches"). Specified, with no host chosen so the press is refused and says why: Tab from the focused Codex chip
/// reaches Codex (Farhelm), and Enter there chooses the experimental agent and shows the refusal.
#[gpui::test]
fn enter_on_a_harness_chip_chooses_it_and_presses_launch(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_on(cx, LaunchDraft::new(None, "~".into(), None));
    test_support::click(cx, "launcher-harness-Codex");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("launcher-harness-Codex"),
        "the premise: the click focused the chip"
    );
    keys(cx, "tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("launcher-harness-Codex (Farhelm)")
    );
    assert_eq!(shown_refusal(cx), None, "nothing said before the press");
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::CodexDirect));
    assert!(has_node(cx, "launcher-experimental-note"));
    assert!(!has_node(cx, "launcher-permissions-Custom"));
    assert!(
        shown_refusal(cx).is_some(),
        "the press said why nothing launched"
    );
}

/// A saved registration whose ID and display name differ for launcher picker and Recent tests.
pub(crate) fn acme_agent() -> farhelm_proto::custom_agents::CustomAgent {
    farhelm_proto::custom_agents::CustomAgent {
        id: "acme-code".into(),
        display_name: "Acme Code".into(),
        command: "acme-code".into(),
        supports_resumption: false,
        supports_reporting: false,
    }
}

/// A saved setup can name a registration before its collection arrives. Keep the same ID on both tabs so changing
/// tabs cannot clear the choice or substitute bare Custom.
pub(crate) fn saved_custom_draft() -> LaunchDraft {
    let mut launch = LaunchDraft::new(Some(1), "/work/example".into(), None);
    let agent = acme_agent();
    launch.choose_custom_agent(&agent, None, None);
    launch.edit_command("acme-code --build".into());
    launch.choose_command_agent(Some(LaunchHarness::Custom));
    launch.command.custom_agent = Some(agent.id);
    launch
}

/// Before the first catalog read, both saved tabs keep their ID with a loading status.
#[gpui::test]
fn both_launcher_tabs_keep_missing_custom_choices_while_loading(cx: &mut TestAppContext) {
    assert_missing_custom_on_both_tabs(cx, None);
}

/// A failed read keeps the ID and explains the failure on both tabs.
#[gpui::test]
fn both_launcher_tabs_keep_missing_custom_choices_after_a_failed_read(cx: &mut TestAppContext) {
    assert_missing_custom_on_both_tabs(
        cx,
        Some(Availability::Unavailable {
            error: "The registration list could not be opened".into(),
        }),
    );
}

/// Only a successful list without the saved entry can establish that it was deleted.
#[gpui::test]
fn both_launcher_tabs_explain_confirmed_custom_deletion(cx: &mut TestAppContext) {
    assert_missing_custom_on_both_tabs(cx, Some(Availability::Available));
}

/// A host refusal explains what stopped Launch, and the catalog status still explains the saved choice.
#[gpui::test]
fn loading_custom_registration_stays_visible_beside_a_host_refusal(cx: &mut TestAppContext) {
    let mut saved = saved_custom_draft();
    saved.host = None;
    let (mut helm, cx) = launcher_on(cx, saved);
    assert_eq!(draft(cx).host, None);
    assert_eq!(
        name_of(cx, "launcher-custom-registration-status").as_deref(),
        Some("Loading custom agents…")
    );
    test_support::click(cx, "launcher-launch");
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. Choose a connected host before launching")
    );
    assert_eq!(
        name_of(cx, "launcher-custom-registration-status").as_deref(),
        Some("Loading custom agents…")
    );
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
}

/// In the loaded cases the snapshot installs the empty collection. Pushes can only update an installed collection.
pub(super) fn empty_custom_catalog(availability: Availability) -> CollectionState {
    let mut meta = meta(&[]);
    meta.availability = availability;
    CollectionState {
        collection: Collection::CustomAgents,
        meta,
        entries: Vec::new(),
    }
}

/// Witness the retained ID and the visible refusal in each tab, with no dispatch from an absent registration.
fn assert_missing_custom_on_both_tabs(cx: &mut TestAppContext, availability: Option<Availability>) {
    use farhelm_proto::custom_agents::CustomAgent;

    let mut collections = vec![hosts(), preferences(&[], None)];
    collections.extend(availability.clone().map(empty_custom_catalog));
    let (mut helm, cx) = launcher_over(cx, saved_custom_draft(), collections);
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    cx.update(|_, cx| {
        let store = crate::session::current_store(cx).unwrap();
        let collections = store.read(cx).collections();
        assert_eq!(
            collections
                .meta(Collection::CustomAgents)
                .map(|meta| &meta.availability),
            availability.as_ref()
        );
        assert!(collections.get::<CustomAgent>("acme-code").is_none());
    });
    for (tab, target) in [
        (Tab::Agent, "launcher-tabs-Agent"),
        (Tab::Command, "launcher-tabs-Command"),
    ] {
        test_support::click(cx, target);
        let saved = draft(cx);
        assert_eq!(saved.tab, tab);
        let choice = match tab {
            Tab::Agent => {
                assert_eq!(
                    name_of(cx, "launcher-custom-acme-code").as_deref(),
                    Some("acme-code")
                );
                saved.agent.custom_agent
            }
            Tab::Command => {
                assert!(
                    crate::session_list::host_rail::tests::texts_within(
                        &test_support::frame(cx),
                        "launcher-command-agent-row"
                    )
                    .iter()
                    .any(|line| line.text.contains("acme-code") && !line.visible_bounds.is_empty())
                );
                saved.command.custom_agent
            }
        };
        assert_eq!(choice.as_deref(), Some("acme-code"));
        let reason = match availability {
            None => "Loading custom agents…",
            Some(Availability::Unavailable { .. }) => "Couldn't load custom agents",
            Some(Availability::Available) if tab == Tab::Agent => {
                "This custom agent was deleted. Choose another agent to launch."
            }
            Some(Availability::Available) => {
                "This custom agent was deleted. Choose Custom to keep running this command."
            }
        };
        if availability != Some(Availability::Available) {
            assert!(
                name_of(cx, "launcher-custom-registration-status")
                    .is_some_and(|words| words.starts_with(reason))
            );
        }
        test_support::click(cx, "launcher-launch");
        if availability == Some(Availability::Available) {
            assert_eq!(shown_refusal(cx), Some(format!("Not launched. {reason}")));
            assert!(
                !test_support::drawn(cx, "launcher-refusal-fix"),
                "a new session is not stuck with the deleted agent, so nothing leads to Settings"
            );
        } else {
            assert!(
                name_of(cx, "launcher-custom-registration-status")
                    .is_some_and(|words| words.starts_with(reason))
            );
            assert_eq!(
                shown_refusal(cx),
                None,
                "the status already explains the refusal"
            );
        }
        assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    }
}

/// A registration saved before the built-in word was reserved keeps its own chip. Clicking it must
/// send a custom launch even though the CLI now uses that word to select the built-in agent.
#[gpui::test]
fn a_saved_grok_build_registration_launches_as_custom(cx: &mut TestAppContext) {
    let agent = farhelm_proto::custom_agents::CustomAgent {
        id: "grok-build".into(),
        ..acme_agent()
    };
    let (mut helm, cx) = launcher_over(
        cx,
        LaunchDraft::new(Some(1), "~".into(), None),
        vec![
            hosts(),
            preferences(&[], None),
            CollectionState {
                collection: Collection::CustomAgents,
                meta: meta(&[&agent.id]),
                entries: vec![KeyedEntry {
                    key: agent.id.clone(),
                    value: serde_json::to_value(&agent).unwrap(),
                }],
            },
        ],
    );
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    assert!(has_node(cx, "launcher-harness-Grok Build 2.x"));
    assert!(!has_node(cx, "launcher-harness-Grok (old)"));
    assert_eq!(
        name_of(cx, "launcher-custom-grok-build").as_deref(),
        Some("Acme Code")
    );
    click_in_body(cx, "launcher-custom-grok-build");
    assert_eq!(draft(cx).agent.custom_agent.as_deref(), Some("grok-build"));
    test_support::click(cx, "launcher-launch");
    let creates = super::launch_tests::creates(&mut helm, cx);
    let [create] = &creates[..] else {
        panic!("expected one custom launch, got {creates:?}");
    };
    let launch = &create.body.as_ref().unwrap()["launch"];
    assert_eq!(launch["harness"], "custom");
    assert_eq!(launch["custom_agent"], "grok-build");
}

/// A failed refresh leaves the last known entry usable, including the saved registration ID in the launch body.
#[gpui::test]
fn failed_custom_registration_refresh_keeps_entries_usable(cx: &mut TestAppContext) {
    use farhelm_proto::custom_agents::CustomAgent;
    use farhelm_proto::ui_channel::Availability;

    let agent = acme_agent();
    let mut state = meta(&[agent.id.as_str()]);
    let (mut helm, cx) = launcher_over(
        cx,
        saved_custom_draft(),
        vec![
            hosts(),
            preferences(&[], None),
            CollectionState {
                collection: Collection::CustomAgents,
                meta: state.clone(),
                entries: vec![KeyedEntry {
                    key: agent.id.clone(),
                    value: serde_json::to_value(&agent).unwrap(),
                }],
            },
        ],
    );
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    state.availability = Availability::Unavailable {
        error: "The registration refresh failed".into(),
    };
    helm.push(CollectionChanges {
        collection: Collection::CustomAgents,
        meta: state.clone(),
        upsert: Vec::new(),
        remove: Vec::new(),
    });
    settle(cx);
    cx.update(|_, cx| {
        let store = crate::session::current_store(cx).unwrap();
        let collections = store.read(cx).collections();
        assert_eq!(
            collections
                .meta(Collection::CustomAgents)
                .unwrap()
                .availability,
            state.availability
        );
        assert_eq!(collections.get::<CustomAgent>(&agent.id), Some(&agent));
    });
    assert_eq!(
        name_of(cx, "launcher-custom-acme-code").as_deref(),
        Some("Acme Code")
    );
    assert!(name_of(cx, "launcher-custom-registration-status").is_none());
    test_support::click(cx, "launcher-launch");
    let creates = super::launch_tests::creates(&mut helm, cx);
    let [create] = &creates[..] else {
        panic!("one create expected from the retained entry, got {creates:?}");
    };
    assert_eq!(
        create.body.as_ref().unwrap()["launch"]["custom_agent"],
        "acme-code"
    );
}

/// The Default search choice clears both the effort the user sees and the value a later launch will send.
/// Taking the result itself must leave focus in search without starting the agent.
#[gpui::test]
fn effort_default_search_clears_the_custom_input(cx: &mut TestAppContext) {
    let agent = acme_agent();
    let mut launch = LaunchDraft::new(Some(1), "/src/app".into(), None);
    launch.choose_custom_agent(&agent, None, None);
    launch.agent.custom_effort = "extra-deep".into();
    let (mut helm, cx) = launcher_over(
        cx,
        launch,
        vec![
            hosts(),
            preferences(&[], None),
            CollectionState {
                collection: Collection::CustomAgents,
                meta: meta(&[&agent.id]),
                entries: vec![KeyedEntry {
                    key: agent.id.clone(),
                    value: serde_json::to_value(agent).unwrap(),
                }],
            },
        ],
    );
    let shows_effort = |cx: &mut VisualTestContext, text: &str| {
        crate::session_list::host_rail::tests::texts_within(
            &test_support::frame(cx),
            "launcher-custom-effort-row",
        )
        .iter()
        .any(|line| line.text.as_ref() == text && !line.visible_bounds.is_empty())
    };
    assert!(search_focused(cx) && shows_effort(cx, "extra-deep"));
    super::search_view_tests::type_in(cx, "effort:default");
    assert_eq!(option_name(cx, 0).as_deref(), Some("Effort: Default"));
    keys(cx, "enter");
    assert!(shows_effort(cx, "Agent default"));
    assert!(search_focused(cx) && search_text(cx).is_empty());
    assert_eq!(draft(cx).agent.effort_value(), None);
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
}

/// Enter still belongs to the chip the user can see. If its registration disappears before the draw catches up,
/// continuing with the previous draft could start another agent or retire a session the user wanted to replace.
#[gpui::test]
fn enter_on_a_withdrawn_custom_agent_chip_cannot_launch(cx: &mut TestAppContext) {
    use farhelm_proto::custom_agents::CustomAgent;

    let agent = acme_agent();
    let mut launch = LaunchDraft::new(Some(1), "/src/app".into(), None);
    launch.choose_harness(LaunchHarness::Codex, None, None);
    let (mut helm, cx) = launcher_over(
        cx,
        launch,
        vec![
            hosts(),
            preferences(&[], None),
            CollectionState {
                collection: Collection::CustomAgents,
                meta: meta(&[agent.id.as_str()]),
                entries: vec![KeyedEntry {
                    key: agent.id.clone(),
                    value: serde_json::to_value(agent).unwrap(),
                }],
            },
        ],
    );
    test_support::click(cx, "launcher-harness-Codex");
    const CHIP: &str = "launcher-custom-acme-code";
    for _ in 0..LaunchHarness::BUILT_INS.len() {
        if focused_id(cx).as_deref() == Some(CHIP) {
            break;
        }
        keys(cx, "tab");
    }
    assert_eq!(focused_id(cx).as_deref(), Some(CHIP));
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Codex));
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());

    cx.update(|window, cx| {
        test_support::withdraw_presented_choice::<CustomAgent>("acme-code", cx);
        let drew_chip = |window: &gpui::Window| {
            window
                .driver_nodes()
                .iter()
                .any(|node| node.element_id.as_deref() == Some(CHIP))
        };
        assert!(
            drew_chip(window),
            "the offered chip was still drawn when the store changed"
        );
        window.refresh();
        window.dispatch_event(
            gpui::PlatformInput::KeyDown(gpui::KeyDownEvent {
                native_key: None,
                keystroke: gpui::Keystroke::parse("enter").unwrap(),
                is_held: false,
                prefer_character_input: false,
            }),
            cx,
        );
        assert!(!drew_chip(window), "the key used GPUI's new dispatch frame");
    });
    settle(cx);
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Codex));
    assert!(!has_node(cx, CHIP));
    // A fresh key works on a known focused chip once the new list is shown.
    test_support::show_next_frame(cx);
    test_support::click(cx, "launcher-harness-Codex");
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-harness-Codex"));
    keys(cx, "enter");
    assert_eq!(super::launch_tests::creates(&mut helm, cx).len(), 1);
}

/// A missing saved registration stays identifiable, and both invalid fields have their own status nodes so a
/// screen reader can follow each correction independently.
#[gpui::test]
fn missing_custom_agent_keeps_its_id_and_distinct_field_errors(cx: &mut TestAppContext) {
    let mut launch = LaunchDraft::new(Some(1), "~".into(), None);
    launch.choose_custom_agent(&acme_agent(), None, None);
    launch.agent.model = Some("Bad Model".into());
    launch.agent.custom_effort = "Bad Effort".into();
    let (mut helm, cx) = launcher_over(
        cx,
        launch,
        vec![
            hosts(),
            preferences(&[], None),
            CollectionState {
                collection: Collection::CustomAgents,
                meta: meta(&[]),
                entries: Vec::new(),
            },
        ],
    );
    cx.update(|_, cx| {
        let store = crate::session::current_store(cx).unwrap();
        assert!(
            store
                .read(cx)
                .collections()
                .meta(Collection::CustomAgents)
                .is_some()
        );
    });
    let chip = test_support::frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some("launcher-custom-acme-code"))
        .expect("the withdrawn selection remains drawn");
    assert_eq!(chip.label.as_deref(), Some("acme-code"));
    assert_eq!(chip.toggled, Some(gpui::Toggled::True));
    assert!(chip.focus.is_none() && !chip.flags.keys);
    assert!(has_node(cx, "launcher-custom-model-error"));
    assert!(has_node(cx, "launcher-custom-effort-error"));
    test_support::click(cx, "launcher-launch");
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
}

/// With no second question from the host, only the presentation guard can
/// keep an unseen permission increase from reaching the helm.
pub(super) fn permission_window(
    cx: &mut TestAppContext,
    mut start: LaunchDraft,
) -> (FakeHelm, &mut VisualTestContext) {
    start.edit_folder("/src/app".into());
    let mut hosts = hosts();
    hosts.entries[0].value["yolo_without_asking"] = true.into();
    let agent = acme_agent();
    launcher_over(
        cx,
        start,
        vec![
            listing(&["a"], &[session("a")]),
            hosts,
            preferences(&[], None),
            CollectionState {
                collection: Collection::CustomAgents,
                meta: meta(&[&agent.id]),
                entries: vec![KeyedEntry {
                    key: agent.id.clone(),
                    value: serde_json::to_value(&agent).unwrap(),
                }],
            },
        ],
    )
}

/// Check the words that are both spoken and painted. An offscreen or clipped
/// label would leave a keyboard user guessing about the second Enter.
fn assert_permission_label(cx: &mut VisualTestContext, expected: &str) {
    let id = "launcher-footer-permission";
    let label = node_of(cx, id).unwrap();
    assert_eq!(label.role, Some(Role::Label));
    assert!(label.focus.is_none());
    assert_eq!(name_of(cx, id).as_deref(), Some(expected));
    assert_eq!(label.bounds, label.visible_bounds);
    let lines = texts_under(cx, id);
    assert!(
        lines
            .iter()
            .any(|line| line.text.as_ref() == expected && painted_whole(line))
    );
}

/// In the smallest window the agent list can push Permissions below
/// the fold. A higher mode must appear beside the still-focused chip
/// before a second Enter can launch. Remembered YOLO must be visible
/// even before the first Enter, since that press launches immediately.
#[test]
fn yolo_stays_in_view_when_the_permission_row_is_below_the_fold() {
    for (chip, remembered) in [
        ("launcher-harness-OpenCode", None),
        ("launcher-custom-acme-code", None),
        ("launcher-harness-OpenCode", Some(LaunchPermission::Yolo)),
    ] {
        // Registration names determine how many rows the chips occupy.
        with_real_text_system(|app| check_below_fold(app, chip, remembered));
    }

    /// Keep the same crowded form for a first pick and a remembered mode so
    /// both launch paths have to rely on the footer alone.
    fn check_below_fold(
        app: &mut TestAppContext,
        chip: &str,
        remembered: Option<LaunchPermission>,
    ) {
        let mut hosts = hosts();
        hosts.entries[0].value["yolo_without_asking"] = true.into();
        let mut start = LaunchDraft::new(Some(1), "~".into(), remembered);
        start.edit_folder("/src/app".into());
        let entries: Vec<_> = std::iter::once(acme_agent())
            .chain((0..40).map(|i| farhelm_proto::custom_agents::CustomAgent {
                id: format!("extra-{i}"),
                display_name: format!("Additional registration {i}"),
                ..acme_agent()
            }))
            .map(|agent| KeyedEntry {
                key: agent.id.clone(),
                value: serde_json::to_value(agent).unwrap(),
            })
            .collect();
        let catalog = CollectionState {
            collection: Collection::CustomAgents,
            meta: meta(
                &entries
                    .iter()
                    .map(|entry| entry.key.as_str())
                    .collect::<Vec<_>>(),
            ),
            entries,
        };
        let (mut helm, cx) = launcher_over(
            app,
            start,
            vec![
                listing(&["a"], &[session("a")]),
                hosts,
                preferences(&[], None),
                catalog,
            ],
        );
        cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
        settle(cx);
        super::replace_with_tests::tab_to_chip(cx, chip);
        let below_fold = |cx: &mut VisualTestContext| {
            test_support::frame(cx);
            let row = test_support::bounds(cx, "launcher-permissions-row");
            assert!(row.top() >= test_support::bounds(cx, "launcher-body").bottom());
        };
        below_fold(cx);
        if remembered.is_none() {
            keys(cx, "enter");
            assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
            below_fold(cx);
        }
        let focused = node_of(cx, chip).unwrap();
        assert!(focused.flags.focused);
        assert_eq!(focused.visible_bounds, focused.bounds);
        assert_permission_label(cx, "Permissions: YOLO");
        keys(cx, "enter");
        assert_eq!(super::launch_tests::creates(&mut helm, cx).len(), 1);
    }
}

/// The label describes only the active agent. Custom flags count even
/// while the editor has focus, but a hidden draft cannot speak for Command.
#[test]
fn the_permission_label_tracks_the_active_agent() {
    with_real_text_system(|cx| {
        let mut start = LaunchDraft::new(Some(1), "~".into(), None);
        start.choose_harness(LaunchHarness::Codex, None, None);
        let (_helm, cx) = launcher_on(cx, start);
        click_in_body(cx, "launcher-permissions-YOLO");
        assert_permission_label(cx, "Permissions: YOLO");
        click_in_body(cx, "launcher-permissions-Custom");
        assert_permission_label(cx, "Permissions: Custom");
        test_support::click(cx, "launcher-tabs-Command");
        assert!(!has_node(cx, "launcher-footer-permission"));
        test_support::click(cx, "launcher-tabs-Agent");
        for shell in ["launcher-shells-Bash", "launcher-shells-Zsh"] {
            click_in_body(cx, shell);
            assert!(!has_node(cx, "launcher-footer-permission"));
        }
    });
}

/// Waking a host and granting YOLO are independent facts. Neither
/// label can replace the other in the dialog's single action slot.
#[test]
fn the_permission_label_shares_the_footer_with_host_status() {
    with_real_text_system(|cx| {
        let mut start = LaunchDraft::new(Some(12), "~".into(), None);
        start.choose_harness(LaunchHarness::OpenCode, None, None);
        let (_helm, cx) = launcher_with_hosts(cx, start, fixture_hosts(&[0, 11]));
        cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
        settle(cx);
        assert!(
            name_of(cx, "launcher-wake-phase").is_some_and(|phase| phase.contains("Suspended"))
        );
        assert_permission_label(cx, "Permissions: YOLO");
    });
}

/// Ordinary input helpers present the latest frame first. Dispatch directly
/// to catch a second action after the redraw but before presentation.
pub(super) fn check_rapid_launch(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    click: bool,
    expected: LaunchPermission,
) {
    if click {
        let at = test_support::center(cx, "launcher-launch");
        cx.simulate_click(at, Modifiers::none());
        settle(cx);
    } else {
        test_support::press(cx, "enter", false);
        test_support::release(cx, "enter");
    }
    assert!(super::launch_tests::creates(helm, cx).is_empty());
    if click {
        test_support::click(cx, "launcher-launch");
    } else {
        keys(cx, "enter");
    }
    let sent = super::launch_tests::creates(helm, cx);
    assert_eq!(sent.len(), 1);
    let selection: LaunchSelection =
        serde_json::from_value(sent[0].body.as_ref().unwrap()["launch"].clone()).unwrap();
    assert_eq!(selection.permissions, Some(expected));
}

/// Replace authorizes ending the running source as well as starting its
/// successor. That separate consent path must also wait for the new mode.
#[gpui::test]
fn replacing_a_session_waits_for_the_selected_agents_permissions(cx: &mut TestAppContext) {
    use super::launch_tests::sent_to;
    let (mut helm, cx) = tab_switch_window(cx, Default::default());
    assert!(cx.update(|window, cx| super::entry::open_replace_with("a", window, cx)));
    answer_catalog(&mut helm, cx, None);
    test_support::click(cx, "launcher-tabs-Agent");
    click_in_body(cx, "launcher-harness-Claude");
    click_in_body(cx, "launcher-permissions-Guarded");
    super::replace_with_tests::tab_to_chip(cx, "launcher-harness-OpenCode");
    keys(cx, "space");
    assert_eq!(draft(cx).agent.permissions, Some(LaunchPermission::Yolo));
    test_support::press(cx, "enter", false);
    test_support::release(cx, "enter");
    let path = "/api/sessions/a/replace";
    assert!(sent_to(&mut helm, cx, path).is_empty());
    keys(cx, "enter");
    assert_eq!(sent_to(&mut helm, cx, path).len(), 1);
}

/// Neither a built-in nor a registration may silently replace Guarded
/// with YOLO between a chip pick and the next key or footer click.
#[gpui::test]
fn agent_picks_wait_for_yolo_before_enter_or_launch(cx: &mut TestAppContext) {
    for chip in ["launcher-harness-OpenCode", "launcher-custom-acme-code"] {
        for click in [false, true] {
            let mut app = cx.new_app();
            let (mut helm, cx) =
                permission_window(&mut app, LaunchDraft::new(Some(1), "~".into(), None));
            super::replace_with_tests::tab_to_chip(cx, chip);
            if click {
                test_support::click(cx, chip);
            } else {
                keys(cx, "space");
            }
            assert_eq!(draft(cx).agent.permissions, Some(LaunchPermission::Yolo));
            check_rapid_launch(&mut helm, cx, click, LaunchPermission::Yolo);
        }
    }
}

/// Command can hide an already chosen YOLO agent. Switching tabs must
/// show that draft before either launch action can use it.
#[gpui::test]
fn revealing_the_agent_tab_waits_for_presentation(cx: &mut TestAppContext) {
    use farhelm_proto::launcher::{LauncherKind, TemplateFields};

    for click in [false, true] {
        let mut app = cx.new_app();
        let (mut helm, cx) = tab_switch_window(
            &mut app,
            TemplateFields {
                kind: Some(LauncherKind::Command),
                command: Some("true".into()),
                yolo: Some(false),
                ..Default::default()
            },
        );
        let mut start = LaunchDraft::new(Some(1), "~".into(), None);
        start.edit_folder("/src/app".into());
        start.choose_harness(LaunchHarness::OpenCode, None, None);
        cx.update(|window, cx| assert!(open(start, &Mark::take(cx), window, cx).is_some()));
        answer_catalog(&mut helm, cx, Some(serde_json::json!([])));
        // The strip is one Tab stop. Applying a template leaves keyboard
        // focus on Agent while changing the selected tab to Command.
        let tab = "launcher-tabs-Agent";
        super::replace_with_tests::tab_to_chip(cx, tab);
        keys(cx, crate::actions::QUICK_LAUNCH_CHORD);
        assert_eq!(draft(cx).tab, Tab::Command);
        assert_eq!(draft(cx).command.effective_yolo(), Some(false));
        assert_eq!(focused_id(cx).as_deref(), Some(tab));
        if click {
            test_support::click(cx, tab);
        } else {
            keys(cx, "space");
        }
        assert_eq!(draft(cx).tab, Tab::Agent);
        check_rapid_launch(&mut helm, cx, click, LaunchPermission::Yolo);
    }
}

/// Guarded grants more than Approve even though neither mode is YOLO.
#[gpui::test]
fn guarded_after_approve_waits_for_presentation(cx: &mut TestAppContext) {
    let mut start = LaunchDraft::new(Some(1), "~".into(), None);
    start.choose_harness(LaunchHarness::Goose, None, None);
    start.choose_permissions(Some(LaunchPermission::Approve));
    let (mut helm, cx) = permission_window(cx, start);
    super::replace_with_tests::tab_to_chip(cx, "launcher-harness-Claude");
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Claude));
    assert!(!has_node(cx, "launcher-footer-permission"));
    check_rapid_launch(&mut helm, cx, false, LaunchPermission::Guarded);
}

/// Choosing YOLO directly or retaining an already visible YOLO mode is
/// intentional. Neither choice should cost an extra Enter.
#[gpui::test]
fn enter_launches_explicit_or_already_visible_yolo(cx: &mut TestAppContext) {
    for explicit in [false, true] {
        let mut app = cx.new_app();
        let mut start = LaunchDraft::new(Some(1), "~".into(), None);
        let target = if explicit {
            start.choose_harness(LaunchHarness::Claude, None, None);
            "launcher-permissions-YOLO"
        } else {
            start.choose_permissions(Some(LaunchPermission::Yolo));
            "launcher-harness-OpenCode"
        };
        let (mut helm, cx) = permission_window(&mut app, start);
        super::replace_with_tests::tab_to_chip(cx, target);
        keys(cx, "enter");
        let sent = super::launch_tests::creates(&mut helm, cx);
        assert_eq!(sent.len(), 1);
        let selection: LaunchSelection =
            serde_json::from_value(sent[0].body.as_ref().unwrap()["launch"].clone()).unwrap();
        assert_eq!(selection.permissions, Some(LaunchPermission::Yolo));
    }
}

/// Exercise the real Enter handler with the host question disabled. The first
/// agent gets no escalation banner, but the displayed Guarded mode still counts.
fn check_agent_enter(
    cx: &mut TestAppContext,
    previous: Option<LaunchHarness>,
    target: &str,
    expected: LaunchHarness,
    permission: LaunchPermission,
) {
    let mut start = LaunchDraft::new(Some(1), "~".into(), None);
    start.edit_folder("/src/app".into());
    if let Some(agent) = previous {
        start.choose_harness(agent, None, None);
    }
    let mut hosts = hosts();
    hosts.entries[0].value["yolo_without_asking"] = true.into();
    let (mut helm, cx) = launcher_with_hosts(cx, start, hosts);
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    super::replace_with_tests::tab_to_chip(cx, target);
    assert!(read(cx, |launcher, _, cx| launcher
        .chosen_host(cx)
        .unwrap()
        .yolo_without_asking));
    assert_eq!(draft(cx).agent.harness, previous);
    assert_eq!(
        node_of(cx, "launcher-permissions-Guarded").unwrap().toggled,
        Some(gpui::Toggled::True)
    );
    keys(cx, "enter");
    if permission == LaunchPermission::Yolo {
        assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
        assert_eq!(draft(cx).agent.harness, Some(expected));
        assert_eq!(focused_id(cx).as_deref(), Some(target));
        assert_eq!(
            node_of(cx, "launcher-permissions-YOLO").unwrap().toggled,
            Some(gpui::Toggled::True)
        );
        assert_eq!(
            super::escalation_tests::banner(cx).is_some(),
            previous.is_some()
        );
        // GPUI can redraw for the next key before it presents the new mode.
        test_support::press(cx, "enter", false);
        test_support::release(cx, "enter");
        assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
        test_support::show_next_frame(cx);
        test_support::press(cx, "enter", true);
        test_support::release(cx, "enter");
        assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
        keys(cx, "enter");
    }
    let sent = super::launch_tests::creates(&mut helm, cx);
    assert_eq!(sent.len(), 1);
    let selection: LaunchSelection =
        serde_json::from_value(sent[0].body.as_ref().unwrap()["launch"].clone()).unwrap();
    assert_eq!(selection.harness, expected);
    assert_eq!(selection.permissions, Some(permission));
}

/// Switching agents must leave the escalation banner and Undo available before launch.
#[gpui::test]
fn enter_shows_the_higher_permission_before_launch(cx: &mut TestAppContext) {
    check_agent_enter(
        cx,
        Some(LaunchHarness::Claude),
        "launcher-harness-OpenCode",
        LaunchHarness::OpenCode,
        LaunchPermission::Yolo,
    );
}

/// The default Guarded is visible even though a first pick suppresses the banner.
#[gpui::test]
fn enter_on_the_first_agent_waits_for_yolo_without_a_banner(cx: &mut TestAppContext) {
    check_agent_enter(
        cx,
        None,
        "launcher-harness-OpenCode",
        LaunchHarness::OpenCode,
        LaunchPermission::Yolo,
    );
}

/// A change of agent alone must not cost a keyboard user a second Enter.
#[gpui::test]
fn enter_launches_another_guarded_agent_immediately(cx: &mut TestAppContext) {
    check_agent_enter(
        cx,
        Some(LaunchHarness::Claude),
        "launcher-harness-Codex",
        LaunchHarness::Codex,
        LaunchPermission::Guarded,
    );
}

/// Approve has no segment before the first agent choice. Its lower risk must
/// not make an ordinary Guarded launch take an extra Enter.
#[gpui::test]
fn a_hidden_remembered_mode_does_not_delay_guarded(cx: &mut TestAppContext) {
    let mut start = LaunchDraft::new(Some(1), "~".into(), Some(LaunchPermission::Approve));
    start.edit_folder("/src/app".into());
    let (mut helm, cx) = launcher_with_hosts(cx, start, hosts());
    super::replace_with_tests::tab_to_chip(cx, "launcher-harness-Codex");
    assert_eq!(draft(cx).agent.permissions, Some(LaunchPermission::Approve));
    assert!(node_of(cx, "launcher-permissions-Approve").is_none());
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    keys(cx, "enter");
    let sent = super::launch_tests::creates(&mut helm, cx);
    assert_eq!(sent.len(), 1);
    let selection: LaunchSelection =
        serde_json::from_value(sent[0].body.as_ref().unwrap()["launch"].clone()).unwrap();
    assert_eq!(selection.harness, LaunchHarness::Codex);
    assert_eq!(selection.permissions, Some(LaunchPermission::Guarded));
}

/// A shell hides the permission row. Show YOLO before launching, and keep the
/// earlier agent's conversation out of the fresh start across both presses.
#[gpui::test]
fn enter_after_a_shell_switch_starts_a_fresh_conversation(cx: &mut TestAppContext) {
    let mut start = LaunchDraft::new(Some(1), "~".into(), None);
    start.edit_folder("/src/app".into());
    start.choose_harness(LaunchHarness::Claude, None, None);
    let earlier = "bc8385c0-f860-4764-a51b-9f6c4d3e94f0";
    start.edit_conversation(earlier.into());
    let (mut helm, cx) = launcher_on(cx, start);
    assert_eq!(draft(cx).active_conversation(), Some(earlier));
    click_in_body(cx, "launcher-shells-Bash");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Bash));
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    keys(cx, "shift-tab");
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-harness-OpenCode"));
    keys(cx, "enter");
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::OpenCode));
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-harness-OpenCode"));
    keys(cx, "enter");
    let sent = super::launch_tests::creates(&mut helm, cx);
    let [created] = &sent[..] else {
        panic!("one fresh create, got {sent:?}")
    };
    let body = created.body.as_ref().expect("create has a body");
    let selection: LaunchSelection = serde_json::from_value(body["launch"].clone()).unwrap();
    assert_eq!(selection.harness, LaunchHarness::OpenCode);
    assert!(body["conversation"].is_null());
}

/// Choosing Custom opens its flags editor and moves focus into it, and the editor shows the words the flags parse to,
/// or why they do not. Enter on the Custom segment only chooses: a Custom choice has no flags yet, so launching from it
/// could only fail. Specified, on Codex: Enter on the focused Custom segment chooses Custom, says nothing beside Launch
/// and puts focus in the flags field; `--a 'b c'` there shows its two words, apart, and an unclosed quote shows the
/// error instead.
#[gpui::test]
fn custom_opens_its_flags_editor_and_enter_there_only_chooses(cx: &mut TestAppContext) {
    // No host, so a press would be refused and say so: the check that Enter on Custom pressed nothing means something.
    let (_helm, cx) = launcher_on(cx, LaunchDraft::new(None, "~".into(), None));
    test_support::click(cx, "launcher-harness-Codex");
    test_support::click(cx, "launcher-permissions-YOLO");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("launcher-permissions-YOLO"),
        "the premise: the click focused YOLO"
    );
    keys(cx, "tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("launcher-permissions-Custom")
    );
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.permissions, Some(LaunchPermission::Custom));
    assert_eq!(
        shown_refusal(cx),
        None,
        "Enter on Custom did not press Launch"
    );
    assert!(
        read(cx, |launcher, window, cx| launcher
            .flags
            .focus_handle(cx)
            .is_focused(window)),
        "choosing Custom moved focus into its flags field"
    );
    keys(cx, "- - a space ' b space c '");
    assert_eq!(draft(cx).agent.permission_flags, "--a 'b c'");
    assert_eq!(
        name_of(cx, "launcher-flag-words").as_deref(),
        Some("Permission arguments: --a, b c")
    );
    keys(cx, "space '");
    assert!(has_node(cx, "launcher-flags-error") && !has_node(cx, "launcher-flag-words"));
}

/// Even a hidden model row could make typing a literal ID choose its owner. Seed the catalog with
/// current and older models of a retired agent and check that only the supported agent reaches search.
#[gpui::test]
fn an_old_catalog_cannot_supply_retired_models(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    answer_catalog(
        &mut helm,
        cx,
        Some(serde_json::json!([
            {"id":"auto", "harness":"cursor", "efforts":[]},
            {"id":"composer-2.5", "harness":"cursor", "efforts":[], "latest":false},
            {"id":"current", "harness":"codex", "efforts":["high"]},
        ])),
    );
    assert!(search_focused(cx));
    super::search_view_tests::type_in(cx, "model:");
    let results = read(cx, |launcher, _, cx| launcher.search_results(cx));
    assert_eq!(results.rows.len(), 1);
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Codex));
    assert_eq!(draft(cx).agent.model.as_deref(), Some("current"));
}

/// A Clone keeps the old model and the YOLO meaning of an omitted permission visible without
/// offering Cursor's controls, with the saved model painted in its own direction isolate. Until the user chooses
/// another agent, pressing Launch sends nothing.
#[gpui::test]
fn a_saved_cursor_choice_shows_the_reason_and_can_be_changed(cx: &mut TestAppContext) {
    let source = super::draft_tests::session(super::draft_tests::agent_launch(
        LaunchSelection {
            harness: LaunchHarness::Cursor,
            model: Some("composer-2.5".into()),
            custom_agent: None,
            effort: None,
            permissions: None,
            permission_flags: None,
            guarded_reviewer: None,
            workspace_trust: None,
            wrapper_prefix: None,
            container: None,
        },
        false,
    ));
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::clone_of(&source, Some(1)));
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Cursor));
    let summary = name_of(cx, "launcher-retired-agent").unwrap();
    for word in ["Cursor", "composer-2.5", "YOLO", "no longer offered"] {
        assert!(summary.contains(word), "{summary}");
    }
    // The saved model is the host's text, so it is painted in a direction isolate of its own, apart from the "Model:"
    // label (R-V21EK); `recents_tests::a_saved_retired_agents_values_are_isolated` covers Custom flags and a
    // right-to-left ID.
    assert!(
        texts_under(cx, "launcher-retired-agent")
            .iter()
            .any(|text| crate::host_text::tests::paints_isolated(&text.text, "composer-2.5")),
        "the saved model is isolated: {:?}",
        painted_under(cx, "launcher-retired-agent")
    );
    assert!(!has_node(cx, "launcher-harness-Cursor"));
    click_in_body(cx, "launcher-more-options");
    assert!(drawn(cx, "launcher-wrapper-row"));
    for row in [
        "launcher-prompt-row",
        "launcher-conversation-row",
        "launcher-permissions-row",
        "launcher-model-row",
    ] {
        assert!(!drawn(cx, row), "{row}");
    }
    test_support::click(cx, "launcher-launch");
    assert!(shown_refusal(cx).unwrap().contains("Cursor"));
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    click_in_body(cx, "launcher-harness-Codex");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Codex));
    assert!(!has_node(cx, "launcher-retired-agent"));
    assert!(drawn(cx, "launcher-prompt-row"));
}

/// The declaration on a saved command must not appear to be None before the user chooses None.
/// The command remains theirs to edit, even when its executable happens to be cursor-agent.
#[gpui::test]
fn a_saved_cursor_command_shows_its_declaration_until_cleared(cx: &mut TestAppContext) {
    check_retired_command(cx, LaunchHarness::Cursor, "cursor-agent {farhelm_args}");
}

/// The built-in agent shares the old program name. Only the user can decide whether a saved command should
/// declare the new agent, and the old declaration must stay visible until then.
#[gpui::test]
fn a_saved_grok_command_shows_its_declaration_until_cleared(cx: &mut TestAppContext) {
    check_retired_command(cx, LaunchHarness::Grok, "grok --no-leader {farhelm_args}");
}

/// A declaration that can't be picked again still has to be clearable without rewriting the command.
fn check_retired_command(cx: &mut TestAppContext, retired: LaunchHarness, command: &str) {
    let label = retired.display_name();
    let source =
        super::draft_tests::session(SessionLaunch::Command(farhelm_proto::CommandLaunch {
            custom_agent: None,
            agent: Some(retired),
            command: command.into(),
            yolo: false,
            resume: None,
        }));
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::clone_of(&source, Some(1)));
    assert_eq!(draft(cx).command.agent, Some(retired));
    assert!(painted(cx, &format!("{label} · not offered")));
    test_support::click(cx, "launcher-launch");
    assert!(shown_refusal(cx).unwrap().contains(label));
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    test_support::click(cx, "launcher-command-agent");
    test_support::click(cx, "launcher-command-agent-option-none");
    assert_eq!(draft(cx).command.agent, None);
    assert_eq!(draft(cx).command.command, command);
    test_support::click(cx, "launcher-command-agent");
    assert!(has_node(cx, "launcher-command-agent-option-none"));
    assert!(!has_node(
        cx,
        &format!("launcher-command-agent-option-{label}")
    ));
}

/// A deliberate choice mustn't disappear silently. Switching from Codex with High effort to OpenCode
/// clears the effort, hides the effort row and explains what changed.
#[gpui::test]
fn a_switch_that_clears_a_choice_says_so(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    answer_catalog(
        &mut helm,
        cx,
        Some(codex_catalog(&["low", "medium", "high"])),
    );
    test_support::click(cx, "launcher-harness-Codex");
    test_support::click(cx, "launcher-effort-High");
    assert!(
        !has_node(cx, "launcher-choice-notice"),
        "the premise: nothing to say yet"
    );
    test_support::click(cx, "launcher-harness-OpenCode");
    assert_eq!(draft(cx).agent.effort, None);
    assert!(
        has_node(cx, "launcher-choice-notice"),
        "the cleared effort is said"
    );
    assert!(
        !drawn(cx, "launcher-effort-row"),
        "OpenCode offers no effort"
    );
}

/// A failed catalog read says so with the read's own words beside Retry, and Retry reads it again, the line going away
/// while the new read is out (the old launcher's "Model catalog unavailable"). Why this matters: without it a failed
/// read leaves the model choices silently empty, and the only way to try again was to reopen the launcher and lose the
/// draft.
#[gpui::test]
fn a_failed_catalog_read_says_so_and_retry_reads_it_again(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    answer_catalog(&mut helm, cx, None);
    let said = name_of(cx, "launcher-catalog-error").unwrap_or_default();
    assert!(said.starts_with("Couldn't load model list: "), "{said}");
    test_support::click(cx, "launcher-catalog-retry");
    assert!(
        !has_node(cx, "launcher-catalog-error"),
        "the line goes while the read is out"
    );
    answer_catalog(&mut helm, cx, Some(codex_catalog(&["high"])));
    assert!(
        !has_node(cx, "launcher-catalog-error"),
        "a good read says nothing"
    );
}

/// Each agent type offers exactly its own permission vocabulary and shows exactly one segment chosen, its omitted
/// default with nothing chosen by hand (the old specs `guarded-permissions`, `omp-composer`, `goose-pi-composer` and
/// `grok-composer`, their launcher cases). Why this matters: a mode an agent does not have would be refused at launch,
/// and a missing one could not be chosen. Specified, choosing each chip in turn in one launcher: the segments offered,
/// in order, the one shown chosen, and whether effort is offered at all.
#[gpui::test]
fn each_agent_type_offers_its_own_permission_vocabulary(cx: &mut TestAppContext) {
    let all = [
        "Agent's own setting",
        "Guarded",
        "YOLO",
        "Custom",
        "Approve",
        "Smart approve",
        "Chat",
    ];
    let cases: [(&'static str, &[&str], &str, bool); 9] = [
        (
            "launcher-harness-Codex",
            &["Guarded", "YOLO", "Custom"],
            "Guarded",
            true,
        ),
        (
            "launcher-harness-Claude",
            &["Guarded", "YOLO", "Custom"],
            "Guarded",
            true,
        ),
        (
            "launcher-harness-Antigravity",
            &["Guarded", "YOLO", "Custom"],
            "Guarded",
            true,
        ),
        (
            "launcher-harness-Muse",
            &["Guarded", "YOLO", "Custom"],
            "Guarded",
            true,
        ),
        (
            "launcher-harness-Grok Build 2.x",
            &["Guarded", "YOLO", "Custom"],
            "Guarded",
            false,
        ),
        (
            "launcher-harness-Goose",
            &["YOLO", "Approve", "Smart approve", "Chat"],
            "YOLO",
            true,
        ),
        ("launcher-harness-Pi", &["YOLO"], "YOLO", true),
        (
            "launcher-harness-OMP",
            &["Guarded", "YOLO", "Custom", "Approve"],
            "Guarded",
            true,
        ),
        ("launcher-harness-OpenCode", &["YOLO"], "YOLO", false),
    ];
    let (_helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    for (chip, offered, shown, effort) in cases {
        test_support::click(cx, chip);
        assert!(
            !draft(cx).agent.permissions_explicit,
            "{chip}: the premise: no permission chosen by hand, so the chosen segment is the draft's default"
        );
        let nodes = test_support::frame(cx);
        let segment = |label: &str| {
            let id = format!("launcher-permissions-{label}");
            nodes
                .iter()
                .find(|node| node.element_id.as_deref() == Some(id.as_str()))
                .cloned()
        };
        let drawn_now: Vec<&str> = all
            .iter()
            .copied()
            .filter(|label| segment(label).is_some())
            .collect();
        assert_eq!(drawn_now, offered, "{chip}: the permissions offered");
        let chosen: Vec<&str> = drawn_now
            .iter()
            .copied()
            .filter(|label| {
                segment(label).and_then(|node| node.toggled) == Some(gpui::Toggled::True)
            })
            .collect();
        assert_eq!(chosen, [shown], "{chip}: exactly {shown} shows as chosen");
        assert_eq!(
            drawn(cx, "launcher-effort-row"),
            effort,
            "{chip}: effort offered"
        );
        // Grok alone has no model choice, so its composer hides the model field (the old grok-composer spec).
        let model = chip != "launcher-harness-Grok Build 2.x";
        assert_eq!(
            drawn(cx, "launcher-model-row"),
            model,
            "{chip}: model field drawn"
        );
    }
}

/// Effort stays segments up to five options, Default included, and becomes a select past that, as the old launcher's
/// `efforts.len() + 1 > 5`. Specified at the boundary: four offered efforts are five segments.
#[gpui::test]
fn five_effort_options_are_still_segments(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    answer_catalog(
        &mut helm,
        cx,
        Some(codex_catalog(&["low", "medium", "high", "xhigh"])),
    );
    test_support::click(cx, "launcher-harness-Codex");
    for effort in ["Default", "Low", "Medium", "High", "xhigh"] {
        let id = format!("launcher-effort-{effort}");
        assert!(has_node(cx, &id), "effort {effort} is a segment");
    }
}

/// A saved-choice refusal belongs to exactly one control. Check the warning as a screen reader
/// gets it, including that a hidden control leaves no status behind.
fn assert_choice_warning(cx: &mut VisualTestContext, expected: Option<(&str, &str)>) {
    for id in [
        "launcher-model-error",
        "launcher-effort-error",
        "launcher-permissions-error",
    ] {
        let warning = node_of(cx, id);
        if let Some((_, words)) = expected.filter(|(field, _)| *field == id) {
            let warning = warning.unwrap_or_else(|| panic!("missing {id}"));
            assert_eq!(warning.role, Some(Role::Status));
            assert_eq!(test_support::spoken(&warning), Some(words));
        } else {
            assert!(warning.is_none(), "unexpected {id}");
        }
    }
}

/// A cloned model can turn out to be another agent's when the list arrives. Give the same
/// sole-owner advice under Model and at Launch. A refusal of fresh typing takes precedence.
#[gpui::test]
fn a_saved_model_names_its_owner_until_a_typed_error_takes_over(cx: &mut TestAppContext) {
    let source = super::draft_tests::session(codex(Some("sonnet"), None, None));
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::clone_of(&source, Some(1)));
    assert_eq!(draft(cx).agent.model.as_deref(), Some("sonnet"));
    assert_choice_warning(cx, None);
    answer_catalog(&mut helm, cx, Some(model_catalog()));
    let reason = "Codex doesn't offer sonnet. Switch to Claude to use it.";
    assert_choice_warning(cx, Some(("launcher-model-error", reason)));
    test_support::click(cx, "launcher-launch");
    assert_eq!(shown_refusal(cx), Some(format!("Not launched. {reason}")));
    click_in_body(cx, "launcher-model");
    assert!(focused(cx, Field::Model));
    keys(cx, "- x enter");
    let reason = LaunchHarness::Codex
        .validate_builtin_model_id("-x")
        .unwrap_err();
    assert_choice_warning(cx, Some(("launcher-model-error", &reason)));
}

/// Restart holds the agent. A saved model owned elsewhere needs a way out
/// that works without changing the agent in this dialog.
#[gpui::test]
fn a_saved_foreign_model_explains_how_to_switch_on_restart(cx: &mut TestAppContext) {
    let mut source = super::draft_tests::session(codex(Some("sonnet"), None, None));
    source.restart_offer = RestartOffer::Resume;
    let (mut helm, cx) = launcher_on(
        cx,
        LaunchDraft::restart_with("missing", &source, Some(1)).unwrap(),
    );
    answer_catalog(&mut helm, cx, Some(model_catalog()));
    let reason = "Codex doesn't offer sonnet. Switch to Claude to use it. Use Replace with… to switch, or choose another model here.";
    assert_choice_warning(cx, Some(("launcher-model-error", reason)));
    test_support::click(cx, "launcher-launch");
    assert_eq!(shown_refusal(cx), Some(format!("Restart error. {reason}")));
}

/// OpenCode has no Effort control, and a pending catalog can't change that. Reset choices
/// works in Clone but would restore the same effort in Restart with. Supply a stored resume
/// command explicitly to exercise that case even though ordinary OpenCode launches omit it.
#[gpui::test]
fn hidden_effort_advice_follows_the_launch_mode(cx: &mut TestAppContext) {
    let mut selection = super::draft_tests::selection(LaunchHarness::OpenCode);
    selection.effort = Some(LaunchEffort::High.into());
    let mut source = super::draft_tests::session(super::draft_tests::agent_launch(selection, true));
    source.restart_offer = RestartOffer::Resume;
    for (opening, refusal) in [
        (
            LaunchDraft::clone_of(&source, Some(1)),
            "Not launched. OpenCode doesn't offer High effort. Choose another agent or press Reset choices before launching.",
        ),
        (
            LaunchDraft::restart_with("missing", &source, Some(1)).unwrap(),
            "Restart error. OpenCode doesn't offer High effort. Use Replace with… to start a fresh session instead.",
        ),
    ] {
        let (_helm, cx) = launcher_on(cx, opening);
        assert_eq!(draft(cx).agent.effort, Some(LaunchEffort::High));
        assert!(!has_node(cx, "launcher-effort"));
        assert_choice_warning(cx, None);
        test_support::click(cx, "launcher-launch");
        assert_eq!(shown_refusal(cx).as_deref(), Some(refusal));
    }
}

/// A carried model on an agent without either choice has no control to mark. The refusal
/// names Reset choices, which is available even with both fields hidden.
#[gpui::test]
fn hidden_model_advice_does_not_point_to_a_missing_field(cx: &mut TestAppContext) {
    let mut selection = super::draft_tests::selection(LaunchHarness::GrokBuild);
    selection.model = Some("saved".into());
    let source = super::draft_tests::session(super::draft_tests::agent_launch(selection, false));
    let (_helm, cx) = launcher_on(cx, LaunchDraft::clone_of(&source, Some(1)));
    assert_eq!(draft(cx).agent.model.as_deref(), Some("saved"));
    assert!(!has_node(cx, "launcher-model"));
    assert_choice_warning(cx, None);
    test_support::click(cx, "launcher-launch");
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some(
            "Not launched. Grok Build 2.x doesn't take a model or effort. Choose another agent or press Reset choices before launching."
        )
    );
    test_support::click(cx, "launcher-reset");
    assert_eq!(draft(cx).agent.model, None);
}

/// Only Restart with sends the draft's permission verbatim. Inject a choice that its
/// normal baseline would normalize to YOLO, to cover the refusal if one survives.
#[gpui::test]
fn unsupported_permission_marks_only_permissions(cx: &mut TestAppContext) {
    let mut source = super::draft_tests::session(codex(None, None, None));
    source.restart_offer = RestartOffer::Resume;
    let mut restart = LaunchDraft::restart_with("missing", &source, Some(1)).unwrap();
    restart.agent.permissions = Some(LaunchPermission::Chat);
    let (_helm, cx) = launcher_on(cx, restart);
    assert_eq!(draft(cx).agent.permissions, Some(LaunchPermission::Chat));
    let reason =
        "Codex doesn't offer Chat permissions. Choose another permission mode before launching.";
    assert_choice_warning(cx, Some(("launcher-permissions-error", reason)));
    test_support::click(cx, "launcher-launch");
    assert_eq!(shown_refusal(cx), Some(format!("Restart error. {reason}")));
}

/// An effort the launch already carries stays offered, in its place, when the model does not offer it (old
/// `displayed_efforts`), so a Clone of an older launch shows what it carries; but it refuses the press, and once the
/// user picks another effort it is no longer offered, since a Clone has no stored launch to go back to, unlike Restart
/// with ([`restart_with_keeps_its_stored_effort_offered`]). Ported from launcher-enter.spec's "launcher effort dropdown
/// preserves an unsupported inherited choice until a native edit". Why: showing Max chosen while quietly sending another
/// effort would launch something other than what the launcher shows. Specified: a Clone of a Codex launch with Max,
/// against a catalog whose Codex model offers only low, medium and high, offers Max after High, chosen.
/// Both Effort and Launch name Max. Picking High clears the warning, removes Max and sends High on Launch.
#[gpui::test]
fn a_carried_effort_the_model_does_not_offer_stays_offered(cx: &mut TestAppContext) {
    let source = super::draft_tests::session(codex(None, Some(LaunchEffort::Max), None));
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::clone_of(&source, Some(1)));
    answer_catalog(
        &mut helm,
        cx,
        Some(codex_catalog(&["low", "medium", "high"])),
    );
    assert_eq!(
        toggled(cx, "launcher-effort-Max"),
        Some(gpui::Toggled::True)
    );
    let order: Vec<String> = test_support::frame(cx)
        .into_iter()
        .filter_map(|node| node.element_id.map(|id| id.to_string()))
        .filter(|id| {
            id.starts_with("launcher-effort-") && !id.ends_with("-row") && !id.ends_with("-error")
        })
        .collect();
    assert_eq!(
        order,
        [
            "launcher-effort-Default",
            "launcher-effort-Low",
            "launcher-effort-Medium",
            "launcher-effort-High",
            "launcher-effort-Max"
        ]
    );
    let reason = "Codex doesn't offer Max effort. Choose another effort before launching.";
    assert_choice_warning(cx, Some(("launcher-effort-error", reason)));
    test_support::click(cx, "launcher-launch");
    assert_eq!(shown_refusal(cx), Some(format!("Not launched. {reason}")));
    assert!(
        super::launch_tests::creates(&mut helm, cx).is_empty(),
        "the refused press sent nothing"
    );
    test_support::click(cx, "launcher-effort-High");
    assert_eq!(draft(cx).agent.effort, Some(LaunchEffort::High));
    assert_choice_warning(cx, None);
    assert!(
        !has_node(cx, "launcher-effort-Max"),
        "with no stored launch to keep it for, Max is no longer offered"
    );
    let create = super::launch_tests::press(&mut helm, cx, "/api/sessions");
    let body = create.body.expect("a create carries a body");
    assert_eq!(body["launch"]["effort"], serde_json::json!("high"));
}

/// The old launcher kept a flat 24 pixels above and below itself in windows at least 1000 pixels wide, where other
/// dialogs keep 5% of the window's height (`app.css` at the reference commit, line 6629: "Leave room for populated
/// launch rows rather than spending five percent of a desktop window above and below the dialog"). Specified: a Clone
/// of a Codex launch, which fills the window's height, is 48 pixels shorter than a 1000 by 600 window, and 60 pixels
/// shorter (5% of the height each side) than a 999 by 600 one. That other dialogs keep 5% in a wide window is
/// `settings::tests::the_frame_keeps_one_size_across_sections_capped_by_the_window`'s 1000 by 600 case.
#[gpui::test]
fn the_launcher_keeps_a_flat_margin_in_a_wide_window(cx: &mut TestAppContext) {
    let source = super::draft_tests::session(codex(None, Some(LaunchEffort::High), None));
    let (_helm, cx) = launcher_on(cx, LaunchDraft::clone_of(&source, Some(1)));
    cx.simulate_resize(gpui::size(gpui::px(1000.), gpui::px(600.)));
    settle(cx);
    assert_eq!(
        test_support::bounds(cx, "launcher").size.height,
        gpui::px(600. - 2. * 24.)
    );
    cx.simulate_resize(gpui::size(gpui::px(999.), gpui::px(600.)));
    settle(cx);
    assert_eq!(
        test_support::bounds(cx, "launcher").size.height,
        gpui::px(600. - 2. * 30.)
    );
}

/// Open a Clone of a Codex launch with High effort, fail its catalog read when `fail`, and check that it shows High
/// chosen and that Launch sends its create with the catalog unanswered or failed.
fn clone_launches_without_the_catalog(cx: &mut TestAppContext, fail: bool) {
    let source = super::draft_tests::session(codex(None, Some(LaunchEffort::High), None));
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::clone_of(&source, Some(1)));
    if fail {
        answer_catalog(&mut helm, cx, None);
        assert!(
            has_node(cx, "launcher-catalog-error"),
            "the premise: the read failed"
        );
    } else {
        assert!(
            helm.commands()
                .iter()
                .any(|command| command.path.ends_with("launch-catalog")),
            "the premise: the catalog read went out, and this test leaves it unanswered"
        );
    }
    assert_eq!(
        toggled(cx, "launcher-effort-High"),
        Some(gpui::Toggled::True),
        "the copied effort shows"
    );
    test_support::click(cx, "launcher-launch");
    cx.run_until_parked();
    let creates = helm
        .commands()
        .into_iter()
        .filter(|command| command.path == "/api/sessions")
        .count();
    assert_eq!(creates, 1, "Launch sent the create");
}

/// A Clone's copied choices need no catalog to launch (the old `clone.spec.ts` case "a clone with an effort can launch
/// while the catalog is still loading"): the catalog only offers choices, and the helm validates the launch again, so
/// a slow read must not hold back a copy the user can already see in full. Specified: a Clone of a Codex launch with
/// High effort shows High chosen and sends its create on Launch while the catalog read is still out.
#[gpui::test]
fn a_clone_launches_while_the_catalog_read_is_out(cx: &mut TestAppContext) {
    clone_launches_without_the_catalog(cx, false);
}

/// The failed-read twin of [`a_clone_launches_while_the_catalog_read_is_out`] (the old case "a failed catalog read
/// shows a retry and leaves the clone launchable"; the Retry line itself is
/// [`a_failed_catalog_read_says_so_and_retry_reads_it_again`]). Specified: with the catalog read failed, the Clone still
/// shows High chosen and sends its create on Launch.
#[gpui::test]
fn a_clone_launches_after_a_failed_catalog_read(cx: &mut TestAppContext) {
    clone_launches_without_the_catalog(cx, true);
}

/// Restart with's stored effort stays offered beside the ones the model offers, even after the user picks another, so
/// going back to the session's own effort is one click (old `displayed_efforts`'s baseline). Specified: Restart with a
/// Codex session stored with Max, against a catalog whose model offers low, medium and high: after choosing Default,
/// Max is still a segment.
#[gpui::test]
fn restart_with_keeps_its_stored_effort_offered(cx: &mut TestAppContext) {
    let mut source = super::draft_tests::session(codex(None, Some(LaunchEffort::Max), None));
    source.restart_offer = RestartOffer::Resume;
    let restart = LaunchDraft::restart_with("missing", &source, Some(1)).unwrap();
    let (mut helm, cx) = launcher_on(cx, restart);
    answer_catalog(
        &mut helm,
        cx,
        Some(codex_catalog(&["low", "medium", "high"])),
    );
    test_support::click(cx, "launcher-effort-Default");
    assert_eq!(
        draft(cx).agent.effort,
        None,
        "the premise: Default is chosen"
    );
    assert!(
        has_node(cx, "launcher-effort-Max"),
        "the stored Max is still offered"
    );
}

// ---- The model field -----------------------------------------------------------------------------------------------

/// A catalog with two Codex models and one Claude model.
pub(super) fn model_catalog() -> serde_json::Value {
    serde_json::json!([
        { "id": "gpt-5", "harness": "codex", "efforts": ["high"] },
        { "id": "gpt-5-mini", "harness": "codex", "efforts": ["high"] },
        { "id": "sonnet", "harness": "claude", "efforts": ["high"] }
    ])
}

/// The launcher on New on `host` with Codex chosen, the model catalog answered and the model field focused by a click,
/// its list open.
fn model_field_open(
    cx: &mut TestAppContext,
    host: Option<i64>,
) -> (FakeHelm, &mut VisualTestContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(host, "~".into(), None));
    answer_catalog(&mut helm, cx, Some(model_catalog()));
    test_support::click(cx, "launcher-harness-Codex");
    click_in_body(cx, "launcher-model");
    assert!(
        read(cx, |launcher, window, cx| launcher
            .model_input
            .focus_handle(cx)
            .is_focused(window)),
        "the premise: the click focused the model field"
    );
    assert!(
        has_node(cx, "launcher-model-list"),
        "the premise: focusing the field opened its list"
    );
    (helm, cx)
}

/// The text the model field shows.
pub(crate) fn model_text(cx: &mut VisualTestContext) -> String {
    read(cx, |launcher, _, cx| {
        launcher.model_input.text(cx).to_string()
    })
}

/// The words painted in the model field: its text, or its placeholder while it is empty.
pub(crate) fn field_words(cx: &mut VisualTestContext) -> Vec<String> {
    let nodes = crate::test_support::frame(cx);
    let at = nodes
        .iter()
        .position(|node| node.element_id.as_deref() == Some("launcher-model"))
        .expect("the model field is drawn");
    let field = nodes[at].bounds;
    // Nodes come in the order they are drawn, so those before the field are the page behind the dialog.
    nodes[at..]
        .iter()
        .filter(|node| field.contains(&node.bounds.center()))
        .flat_map(|node| crate::session_list::tests::painted(std::slice::from_ref(node)))
        .collect()
}

/// Focusing the model field empties it and opens its list under it: the default, the chosen agent type's catalog
/// models and the show-all row, filtered by what is typed; Down moves the highlight and Enter picks it, closing the
/// list with the model chosen and shown (the old launcher's model combobox). Why this matters: the model is how the
/// user picks what the agent runs on, and Enter must apply only the row the user moved to.
#[gpui::test]
fn the_model_list_filters_and_enter_picks_the_highlighted_row(cx: &mut TestAppContext) {
    let (mut helm, cx) = model_field_open(cx, Some(1));
    assert_eq!(model_text(cx), "", "the field empties for typing");
    for id in [
        "launcher-model-default",
        "launcher-model-option-Codex-gpt-5",
        "launcher-model-show-all",
    ] {
        assert!(has_node(cx, id), "{id} is listed");
    }
    assert!(
        !has_node(cx, "launcher-model-option-Claude-sonnet"),
        "another agent's models wait for show-all"
    );
    keys(cx, "m i n i");
    assert!(
        !has_node(cx, "launcher-model-option-Codex-gpt-5"),
        "typing filters the rows"
    );
    keys(cx, "down down enter");
    assert_eq!(draft(cx).agent.model.as_deref(), Some("gpt-5-mini"));
    assert!(
        !has_node(cx, "launcher-model-list"),
        "picking closes the list"
    );
    assert_eq!(model_text(cx), "gpt-5-mini");
    assert!(
        focused(cx, Field::Model),
        "the closed field still has focus"
    );
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.model.as_deref(), Some("gpt-5-mini"));
    assert_eq!(
        model_text(cx),
        "gpt-5-mini",
        "Enter cannot apply the old filter"
    );
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
}

/// Enter on typed text with no row moved to applies what the text means: a custom id under the chosen agent type is
/// kept exactly; another agent type's model is said, not applied, since typing never switches the agent (R-58YZZ).
/// Enter in New only chooses: it presses nothing, which the launcher, having no host, would otherwise answer with its
/// refusal.
#[gpui::test]
fn enter_on_typed_text_applies_a_custom_id_or_says_who_owns_it(cx: &mut TestAppContext) {
    let (_helm, cx) = model_field_open(cx, None);
    keys(cx, "s o n n e t enter");
    assert_eq!(
        draft(cx).agent.harness,
        Some(LaunchHarness::Codex),
        "typing did not switch the agent"
    );
    assert_eq!(
        draft(cx).agent.model,
        None,
        "nor apply the other agent's model"
    );
    assert_eq!(
        name_of(cx, "launcher-model-error").as_deref(),
        Some("Codex doesn't offer sonnet. Switch to Claude to use it.")
    );
    keys(
        cx,
        "backspace backspace backspace backspace backspace backspace m y - m o d e l enter",
    );
    assert_eq!(
        draft(cx).agent.model.as_deref(),
        Some("my-model"),
        "a custom id is kept as typed"
    );
    assert!(!has_node(cx, "launcher-model-error"));
    assert_eq!(shown_refusal(cx), None, "Enter in New presses nothing");
}

/// Escape closes the list, not the launcher, and the field shows the chosen model again in place of what was typed;
/// the launcher's own Escape comes after (the layer manager closes the topmost layer first). Specified with a model
/// already chosen, so the restored text is the choice, not the field's starting text.
#[gpui::test]
fn escape_closes_the_model_list_first(cx: &mut TestAppContext) {
    let (_helm, cx) = model_field_open(cx, Some(1));
    keys(cx, "down down enter");
    assert_eq!(
        draft(cx).agent.model.as_deref(),
        Some("gpt-5"),
        "the premise: gpt-5 is chosen"
    );
    // The field kept focus after the pick, so typing opens the list again; a click or an arrow would too (R-CE2QH).
    keys(cx, "x y z");
    assert!(
        has_node(cx, "launcher-model-list"),
        "the premise: typing opened the list again"
    );
    keys(cx, "escape");
    assert!(!has_node(cx, "launcher-model-list"), "the list closed");
    assert!(is_open(cx), "the launcher did not");
    assert_eq!(
        model_text(cx),
        "gpt-5",
        "the field shows the chosen model again"
    );
}

/// Tab out of the field closes its list, which would otherwise float over the next control, and with nothing typed
/// puts the chosen model back in the field, even with a row highlighted (`typed_model_tests` has what happens to typed
/// text).
#[gpui::test]
fn leaving_the_model_field_closes_its_list(cx: &mut TestAppContext) {
    let (_helm, cx) = model_field_open(cx, Some(1));
    keys(cx, "down down tab");
    assert!(
        !read(cx, |launcher, window, cx| launcher
            .model_input
            .focus_handle(cx)
            .is_focused(window)),
        "the premise: Tab left the field"
    );
    assert!(!has_node(cx, "launcher-model-list"), "the list closed");
    assert_eq!(model_text(cx), "Agent default");
    assert_eq!(draft(cx).agent.model, None, "browsing chose nothing");
}

// ---- Stored values shown escaped ----------------------------------------------------------------------------------

/// Click the control itself after scrolling it clear of the pinned footer. Field rows also cover their labels and
/// notes, so their center is no longer a reliable target for focusing the input.
pub(crate) fn click_in_body(cx: &mut VisualTestContext, selector: &'static str) {
    let target = target_in_body(cx, selector);
    cx.simulate_click(target, gpui::Modifiers::none());
    test_support::check(cx);
}

/// Click before the first character after Escape. A center click on a short query would
/// leave the caret at the end even if reopening the list swallowed the click.
pub(super) fn reopen_at_start(
    cx: &mut VisualTestContext,
    selector: &'static str,
    list: &'static str,
) {
    keys(cx, "end escape");
    assert!(cx.debug_bounds(list).is_none());
    let field = bounds_in_body(cx, selector);
    // Kit's padding only focuses the field. Aim just inside the first glyph so
    // the editor itself handles the press and moves the caret.
    let text_start = field.left() + gpui_component::Size::default().input_px();
    let target = gpui::point(text_start + gpui::px(2.), field.center().y);
    cx.simulate_click(target, gpui::Modifiers::none());
    test_support::check(cx);
}

/// Scroll first so a test that splits a click across frames can use the same point for both events.
/// Recomputing the point on release would hide a control moving out from under the pointer.
pub(super) fn target_in_body(
    cx: &mut VisualTestContext,
    selector: &'static str,
) -> gpui::Point<gpui::Pixels> {
    bounds_in_body(cx, selector).center()
}

/// Text inputs expose their bounds through the frame's driver record. Use the same
/// scrolled field for clicks at the center and clicks near the first character.
fn bounds_in_body(
    cx: &mut VisualTestContext,
    selector: &'static str,
) -> gpui::Bounds<gpui::Pixels> {
    let bounds = |cx: &mut VisualTestContext| {
        test_support::frame(cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(selector))
            .map_or_else(|| test_support::bounds(cx, selector), |node| node.bounds)
    };
    let body = test_support::bounds(cx, "launcher-body");
    let target = bounds(cx).center();
    if !body.contains(&target) {
        super::browse_tests::scroll_body(cx, f32::from(body.center().y - target.y));
    }
    let body = test_support::bounds(cx, "launcher-body");
    let field = bounds(cx);
    assert!(
        body.contains(&field.center()),
        "the premise: {selector} is visible in the launcher body"
    );
    field
}

/// The contract every field shown escaped keeps (`view::stored`): the field in row `field` shows `shown`; a click and
/// a typed key there change nothing, since editing the escape text would turn it into new launch words; `clear`
/// empties the field, and the field then takes typing. `input` picks the field off the launcher; the click is checked
/// to have focused it, so a key that went elsewhere cannot pass for a refused one.
pub(super) fn escaped_until_cleared(
    cx: &mut VisualTestContext,
    field: &'static str,
    clear: &'static str,
    shown: &str,
    input: fn(&Launcher) -> &TextInputState,
) {
    let field_text = |cx: &mut VisualTestContext| {
        read(cx, |launcher, _, cx| input(launcher).text(cx).to_string())
    };
    assert_eq!(field_text(cx), shown, "{field} shows the escaped spelling");
    click_in_body(cx, field);
    assert!(
        read(cx, |launcher, window, cx| input(launcher)
            .focus_handle(cx)
            .is_focused(window)),
        "the premise: the click focused {field}"
    );
    keys(cx, "x");
    assert_eq!(field_text(cx), shown, "{field} is read-only");
    click_in_body(cx, clear);
    assert_eq!(field_text(cx), "", "{clear} emptied it");
    click_in_body(cx, field);
    keys(cx, "x");
    assert_eq!(field_text(cx), "x", "{field} takes typing again");
}

/// A stored wrapper prefix may have come from another host, so Restart with must show its direction-changing bytes
/// without letting the escape text become new launch words (restart-with.spec's "restart with shows an unsafe stored
/// wrapper prefix without editing its escape text"). Specified: Restart with of a Codex launch whose prefix is
/// `wrapper<U+202E> --` shows it so, read-only, until Clear wrapper prefix empties it, in the field and the draft; an
/// invisible character typed afterwards is shown escaped at once and remains editable.
#[gpui::test]
fn restart_with_shows_an_unsafe_stored_wrapper_prefix_escaped(cx: &mut TestAppContext) {
    let mut launch = codex(None, None, None);
    if let SessionLaunch::Agent { selection, .. } = &mut launch {
        selection.wrapper_prefix = Some(vec!["wrapper\u{202e}".into(), "--".into()]);
    }
    let mut source = super::draft_tests::session(launch);
    source.restart_offer = RestartOffer::Resume;
    let restart = LaunchDraft::restart_with("missing", &source, Some(1)).unwrap();
    let (_helm, cx) = launcher_on(cx, restart);
    assert_eq!(
        draft(cx).agent.wrapper,
        "wrapper\u{202e} --",
        "the premise: the draft holds the raw words"
    );
    assert!(
        name_of(cx, "launcher-more-options")
            .unwrap()
            .contains("wrapper<U+202E> --")
    );
    click_in_body(cx, "launcher-more-options");
    escaped_until_cleared(
        cx,
        "launcher-wrapper",
        "launcher-clear-wrapper",
        "wrapper<U+202E> --",
        |launcher| &launcher.wrapper,
    );
    assert_eq!(draft(cx).agent.wrapper, "x");
    cx.simulate_input("\u{202e}");
    settle(cx);
    assert_eq!(
        read(cx, |launcher, _, cx| launcher.wrapper.text(cx).to_string()),
        "x<U+202E>",
        "a typed invisible character is shown escaped"
    );
    assert_eq!(draft(cx).agent.wrapper, "x\u{202e}");
    keys(cx, "y");
    assert_eq!(
        read(cx, |launcher, _, cx| launcher.wrapper.text(cx).to_string()),
        "x<U+202E>y",
        "the caret follows the code and typing continues"
    );
    assert_eq!(draft(cx).agent.wrapper, "x\u{202e}y");
    assert!(!has_node(cx, "launcher-clear-wrapper"));
    test_support::click(cx, "launcher-reset");
    assert_eq!(draft(cx).agent.wrapper, "wrapper\u{202e} --");
    assert!(has_node(cx, "launcher-clear-wrapper"));
}

/// A remembered prefix is a loaded value on every agent switch (launcher-tabs.spec's "agent switch loads that
/// agent's remembered wrapper prefix"). Codex's plain words stay editable. Claude's direction override shows
/// as `env CLAUDE_PROFILE=work<U+202E>` read-only until cleared. Switching back restores Codex's words.
#[gpui::test]
fn an_agent_switch_shows_an_unsafe_remembered_prefix_escaped(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    let remembered =
        crate::session_list::tests::preferences_state(farhelm_proto::ui_channel::Preferences {
            welcome_seen: Some(true),
            remembered_wrapper_prefixes: [
                (
                    LaunchHarness::Codex,
                    vec![
                        "with-endpoint".into(),
                        "--profile".into(),
                        "'codex profile'".into(),
                        "--".into(),
                    ],
                ),
                (
                    LaunchHarness::Claude,
                    vec!["env".into(), "CLAUDE_PROFILE=work\u{202e}".into()],
                ),
            ]
            .into(),
            ..Default::default()
        });
    helm.push(farhelm_proto::ui_channel::CollectionChanges {
        collection: remembered.collection,
        meta: remembered.meta,
        upsert: remembered.entries,
        remove: Vec::new(),
    });
    settle(cx);
    let wrapper = |cx: &mut VisualTestContext| {
        read(cx, |launcher, _, cx| launcher.wrapper.text(cx).to_string())
    };
    click_in_body(cx, "launcher-harness-Codex");
    assert_eq!(wrapper(cx), "with-endpoint --profile 'codex profile' --");
    click_in_body(cx, "launcher-harness-Claude");
    click_in_body(cx, "launcher-more-options");
    escaped_until_cleared(
        cx,
        "launcher-wrapper",
        "launcher-clear-wrapper",
        "env CLAUDE_PROFILE=work<U+202E>",
        |launcher| &launcher.wrapper,
    );
    click_in_body(cx, "launcher-harness-Codex");
    assert_eq!(wrapper(cx), "with-endpoint --profile 'codex profile' --");
}

/// Clicking a custom agent's chip loads the prefix the helm remembers for that registration, from the pushed
/// preferences, and clicking another custom agent's chip replaces it with that agent's own (here none). Specified: with
/// a prefix remembered only for `acme-code`, its chip shows that prefix in the wrapper field; `beta-code`'s chip empties
/// the field; `acme-code`'s chip loads its prefix again.
///
/// Why: the bug this guards lived in this wiring. Every custom agent once read one shared remembered prefix, and a
/// switch between two custom agents left the field alone, so one agent's wrapper ran in front of another.
#[gpui::test]
fn each_custom_agents_chip_loads_its_own_remembered_wrapper(cx: &mut TestAppContext) {
    let acme = acme_agent();
    let beta = farhelm_proto::custom_agents::CustomAgent {
        id: "beta-code".into(),
        display_name: "Beta Code".into(),
        command: "beta-code".into(),
        ..acme_agent()
    };
    let remembered =
        crate::session_list::tests::preferences_state(farhelm_proto::ui_channel::Preferences {
            welcome_seen: Some(true),
            remembered_custom_wrapper_prefixes: [(
                acme.id.clone(),
                vec!["env".into(), "ACME_TOKEN_FILE=~/acme".into(), "--".into()],
            )]
            .into(),
            ..Default::default()
        });
    let (_helm, cx) = launcher_over(
        cx,
        LaunchDraft::new(Some(1), "~".into(), None),
        vec![
            hosts(),
            remembered,
            CollectionState {
                collection: Collection::CustomAgents,
                meta: meta(&[&acme.id, &beta.id]),
                entries: [&acme, &beta]
                    .into_iter()
                    .map(|agent| KeyedEntry {
                        key: agent.id.clone(),
                        value: serde_json::to_value(agent).unwrap(),
                    })
                    .collect(),
            },
        ],
    );
    let wrapper = |cx: &mut VisualTestContext| {
        read(cx, |launcher, _, cx| launcher.wrapper.text(cx).to_string())
    };
    assert_eq!(
        wrapper(cx),
        "",
        "premise: nothing is loaded before an agent is picked"
    );
    click_in_body(cx, "launcher-custom-acme-code");
    assert_eq!(draft(cx).agent.custom_agent.as_deref(), Some("acme-code"));
    assert_eq!(wrapper(cx), "env ACME_TOKEN_FILE=~/acme --");
    click_in_body(cx, "launcher-custom-beta-code");
    assert_eq!(draft(cx).agent.custom_agent.as_deref(), Some("beta-code"));
    assert_eq!(
        wrapper(cx),
        "",
        "beta-code remembers no prefix, so acme-code's is gone"
    );
    click_in_body(cx, "launcher-custom-acme-code");
    assert_eq!(wrapper(cx), "env ACME_TOKEN_FILE=~/acme --");
}

/// The Agent tab's other launch text is spelled out as the old launcher showed it (`view::shown_text`): a model a draft
/// carries in the closed model field, Custom flags in an editable escaped spelling, and the initial prompt read-only
/// behind Clear initial prompt. Why: such text comes from a source session or a template, and shown raw it could hide
/// or reverse what it says. Specified: a Codex draft with model `gpt<U+202E>x`, Custom flags `--a<U+200B>` and the
/// prompt `do<U+202E>it` shows those spellings while the draft keeps the raw bytes; the flags field takes typing after
/// the spelling, and the draft keeps the invisible character across that edit. The prompt says why it is read-only and
/// refuses typing until Clear initial prompt empties it.
#[gpui::test]
fn agent_launch_text_holding_invisible_characters_shows_escaped(cx: &mut TestAppContext) {
    let mut start = LaunchDraft::new(Some(1), "~".into(), None);
    let _ = start.choose_harness(LaunchHarness::Codex, None, None);
    start.agent.model = Some("gpt\u{202e}x".into());
    start.agent.permissions = Some(LaunchPermission::Custom);
    start.agent.permission_flags = "--a\u{200b}".into();
    start.prompt = "do\u{202e}it".into();
    let (_helm, cx) = launcher_on(cx, start);
    assert_eq!(model_text(cx), "gpt<U+202E>x");
    assert_eq!(
        draft(cx).agent.model.as_deref(),
        Some("gpt\u{202e}x"),
        "the draft keeps the raw id"
    );

    assert_eq!(
        draft(cx).agent.permission_flags,
        "--a\u{200b}",
        "untouched flags keep their raw bytes"
    );
    assert_eq!(draft(cx).prompt, "do\u{202e}it", "and so does the prompt");
    assert!(
        has_node(
            cx,
            "Invisible formatting is shown escaped. Clear the message to replace it."
        ),
        "the old line says why the prompt is read-only"
    );
    escaped_until_cleared(
        cx,
        "launcher-prompt",
        "launcher-clear-prompt",
        "do<U+202E>it",
        |launcher| &launcher.prompt,
    );

    let flags = |cx: &mut VisualTestContext| {
        read(cx, |launcher, _, cx| launcher.flags.text(cx).to_string())
    };
    assert_eq!(flags(cx), "--a<U+200B>");
    assert!(
        !has_node(
            cx,
            "Invisible formatting is shown escaped. Clear the message to replace it."
        ),
        "the line goes with the read-only prompt"
    );
    click_in_body(cx, "launcher-flags");
    assert!(
        read(cx, |launcher, window, cx| launcher
            .flags
            .focus_handle(cx)
            .is_focused(window)),
        "the premise: the click focused the flags field"
    );
    keys(cx, "end x");
    assert_eq!(flags(cx), "--a<U+200B>x", "the spelling is editable");
    assert_eq!(
        draft(cx).agent.permission_flags,
        "--a\u{200b}x",
        "an edit keeps the original character in the draft"
    );
}

/// Paste `text` into the focused field, as this app's own copy.
pub(crate) fn paste(cx: &mut VisualTestContext, text: &str) {
    cx.update(|window, cx| {
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.into()));
        window.dispatch_action(EditCommand::Paste.action(), cx);
    });
    settle(cx);
}

/// What the prompt's box shows, codes included.
fn prompt_text(cx: &mut VisualTestContext) -> String {
    read(cx, |launcher, _, cx| launcher.prompt.text(cx).to_string())
}

/// The line that says why the prompt is read-only.
const PROMPT_LOCKED: &str =
    "Invisible formatting is shown escaped. Clear the message to replace it.";

/// Click into the prompt and check that it took focus, so that typing that went elsewhere cannot pass for refused.
pub(super) fn focus_prompt(cx: &mut VisualTestContext) {
    click_in_body(cx, "launcher-prompt");
    assert!(
        focused(cx, Field::Prompt),
        "the premise: the click focused the prompt"
    );
}

/// Why this matters: a first message used to become read-only under the user's hands when a paste brought a Windows
/// line ending or a joined emoji, and the only way on was to clear it (R-C4JRZ).
///
/// Specified: "say " typed and `one\r\ntwo` pasted give a message with a plain line break and no codes. A pasted
/// 👩‍💻 then shows its joiner as `<U+200D>`, the message stays editable, and "!" typed next lands behind the emoji.
/// Launch sends the message with the raw joiner.
#[gpui::test]
fn a_message_the_user_pasted_into_stays_editable_and_launches_raw(cx: &mut TestAppContext) {
    let mut start = LaunchDraft::new(Some(1), "~".into(), None);
    let _ = start.choose_harness(LaunchHarness::Codex, None, None);
    let (mut helm, cx) = launcher_on(cx, start);
    focus_prompt(cx);
    cx.simulate_input("say ");
    paste(cx, "one\r\ntwo");
    assert_eq!(prompt_text(cx), "say one\ntwo", "a plain line break");

    paste(cx, "\u{1F469}\u{200D}\u{1F4BB}");
    assert_eq!(
        prompt_text(cx),
        "say one\ntwo\u{1F469}<U+200D>\u{1F4BB}",
        "the joiner shows as a code at once"
    );
    assert!(!has_node(cx, PROMPT_LOCKED), "and locks nothing");
    cx.simulate_input("!");
    settle(cx);
    assert_eq!(
        prompt_text(cx),
        "say one\ntwo\u{1F469}<U+200D>\u{1F4BB}!",
        "the caret stayed behind the paste"
    );

    let raw = "say one\ntwo\u{1F469}\u{200D}\u{1F4BB}!";
    assert_eq!(draft(cx).prompt, raw);
    let sent = super::launch_tests::press(&mut helm, cx, "/api/sessions");
    assert_eq!(sent.body.expect("a create has a body")["prompt"], raw);
}

/// Why this matters: a code in an editable message stands for its character, also one that the user pasted as text or
/// that stood in the loaded message as text (R-YQCPT, the maintainer's answer to `typed-code-in-message`). The first
/// edit is the one that could miss it, because the message is not yet an edited one when that edit is read.
///
/// Specified: `<U+200B>` pasted into an empty message is the zero-width space in the draft and stays shown as the
/// code. A loaded message with the text `see <U+200B>` keeps that text until "x" is typed behind it, and then holds
/// the character.
#[gpui::test]
fn a_code_in_an_edited_message_is_read_as_its_character(cx: &mut TestAppContext) {
    for (loaded, pasted, raw, shown) in [
        ("", "<U+200B>", "\u{200B}", "<U+200B>"),
        ("see <U+200B>", "x", "see \u{200B}x", "see <U+200B>x"),
    ] {
        let mut start = LaunchDraft::new(Some(1), "~".into(), None);
        let _ = start.choose_harness(LaunchHarness::Codex, None, None);
        start.prompt = loaded.into();
        let (_helm, cx) = launcher_on(cx, start);
        focus_prompt(cx);
        keys(cx, "end");
        assert_eq!(draft(cx).prompt, loaded, "no edit, no reading back");
        paste(cx, pasted);
        assert_eq!(draft(cx).prompt, raw);
        assert_eq!(prompt_text(cx), shown);
        assert!(!has_node(cx, PROMPT_LOCKED), "{shown:?} is editable");
    }
}

/// Why this matters: a template's message was not written here, so its hidden characters stay locked until the user
/// clears it (R-C4JRZ). An earlier edit of the message must not carry over and unlock what the template put there.
///
/// Specified: `first`, whose message holds a direction override, applied to an untouched message gives a read-only one
/// that shows the code. With that cleared and "mine" typed, `second` replaces it with its own message, which is
/// read-only again, and typing changes nothing.
#[gpui::test]
fn a_templates_message_with_a_hidden_character_is_locked_also_over_an_edited_one(
    cx: &mut TestAppContext,
) {
    let entry = |name: &str, prompt: &str| KeyedEntry {
        key: name.into(),
        value: serde_json::json!({"name": name, "fields": {"agent": "codex", "prompt": prompt}}),
    };
    let templates = CollectionState {
        collection: Collection::Templates,
        meta: meta(&["first", "second"]),
        entries: vec![
            entry("first", "do\u{202E}it"),
            entry("second", "go\u{200B}on"),
        ],
    };
    let start = LaunchDraft::new(Some(1), "~".into(), None);
    let (mut helm, cx) =
        super::search_view_tests::launcher_with_these_templates(cx, templates, start);
    answer_catalog(&mut helm, cx, Some(serde_json::json!([])));

    test_support::click(cx, "launcher-template-first");
    settle(cx);
    assert_eq!(draft(cx).prompt, "do\u{202E}it", "the premise: it applied");
    assert!(has_node(cx, PROMPT_LOCKED), "a loaded message is locked");
    escaped_until_cleared(
        cx,
        "launcher-prompt",
        "launcher-clear-prompt",
        "do<U+202E>it",
        |launcher| &launcher.prompt,
    );

    cx.simulate_input("mine");
    settle(cx);
    assert_eq!(draft(cx).prompt, "xmine", "the premise: an edited message");
    test_support::click(cx, "launcher-template-second");
    settle(cx);
    assert_eq!(draft(cx).prompt, "go\u{200B}on", "the premise: it applied");
    assert!(has_node(cx, PROMPT_LOCKED), "the edit does not carry over");
    focus_prompt(cx);
    keys(cx, "x");
    assert_eq!(prompt_text(cx), "go<U+200B>on");
    assert_eq!(draft(cx).prompt, "go\u{200B}on", "typing changed nothing");
}

/// Give the prompt and prefix exactly the same bytes by hand, with More options already open. Check the
/// controls as well as the draft so an immediate lock can't pass for an edit that stayed editable.
pub(super) fn paste_hidden_pair(cx: &mut VisualTestContext) {
    focus_prompt(cx);
    paste(cx, "go\u{200b}");
    click_in_body(cx, "launcher-wrapper");
    assert!(focused(cx, Field::Wrapper));
    paste(cx, "go\u{200b}");
    assert_hidden_pair(cx, false, false);
}

/// With the same raw values on both sides of an action, only the visible locks distinguish which field it
/// replaced. Check each field independently so an omitted value can't accidentally follow the other one.
pub(super) fn assert_hidden_pair(
    cx: &mut VisualTestContext,
    prompt_locked: bool,
    wrapper_locked: bool,
) {
    assert_eq!(draft(cx).prompt, "go\u{200b}");
    assert_eq!(draft(cx).agent.wrapper, "go\u{200b}");
    assert_eq!(prompt_text(cx), "go<U+200B>");
    assert_eq!(
        read(cx, |launcher, _, cx| launcher.wrapper.text(cx).to_string()),
        "go<U+200B>"
    );
    assert_eq!(has_node(cx, PROMPT_LOCKED), prompt_locked);
    assert_eq!(has_node(cx, "launcher-clear-wrapper"), wrapper_locked);
}

/// R-C4JRZ and R-YQCPT distinguish a supplied field from an omitted one even when the template leaves
/// every byte the same. Reselecting the agent keeps the prefix. A switch loads the other agent's remembered
/// prefix even when the template omits it. Neither the earlier hand edits nor Clear unlock a later load.
#[gpui::test]
fn identical_template_text_locks_only_the_values_the_template_replaces(cx: &mut TestAppContext) {
    use serde_json::json;
    let templates = CollectionState {
        collection: Collection::Templates,
        meta: meta(&["same", "switch", "message", "both"]),
        entries: [
            ("same", json!({"agent":"codex", "name":"same"})),
            ("switch", json!({"agent":"claude"})),
            ("message", json!({"prompt":"go\u{200b}"})),
            (
                "both",
                json!({"prompt":"go\u{200b}", "wrapper_prefix":["go\u{200b}"]}),
            ),
        ]
        .into_iter()
        .map(|(key, fields)| KeyedEntry {
            key: key.into(),
            value: json!({"name":key, "fields":fields}),
        })
        .collect(),
    };
    let mut start = LaunchDraft::new(Some(1), "~".into(), None);
    start.choose_harness(LaunchHarness::Codex, None, None);
    let (mut helm, cx) =
        super::search_view_tests::launcher_with_these_templates(cx, templates, start);
    answer_catalog(&mut helm, cx, Some(json!([])));
    let remembered =
        crate::session_list::tests::preferences_state(farhelm_proto::ui_channel::Preferences {
            welcome_seen: Some(true),
            remembered_wrapper_prefixes: [(LaunchHarness::Claude, vec!["go\u{200b}".into()])]
                .into(),
            ..Default::default()
        });
    helm.push(CollectionChanges {
        collection: remembered.collection,
        meta: remembered.meta,
        upsert: remembered.entries,
        remove: Vec::new(),
    });
    settle(cx);
    click_in_body(cx, "launcher-more-options");
    paste_hidden_pair(cx);
    test_support::click(cx, "launcher-template-same");
    settle(cx);
    assert_eq!(draft(cx).name.value(), "same");
    assert_hidden_pair(cx, false, false);
    test_support::click(cx, "launcher-template-switch");
    settle(cx);
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Claude));
    assert_hidden_pair(cx, false, true);
    click_in_body(cx, "launcher-clear-wrapper");
    click_in_body(cx, "launcher-wrapper");
    assert!(focused(cx, Field::Wrapper));
    paste(cx, "go\u{200b}");
    assert_hidden_pair(cx, false, false);
    test_support::click(cx, "launcher-template-message");
    settle(cx);
    assert_hidden_pair(cx, true, false);
    test_support::click(cx, "launcher-template-both");
    settle(cx);
    assert_hidden_pair(cx, true, true);
    click_in_body(cx, "launcher-clear-prompt");
    click_in_body(cx, "launcher-clear-wrapper");
    assert_eq!(draft(cx).prompt, "");
    assert_eq!(draft(cx).agent.wrapper, "");
    test_support::click(cx, "launcher-template-both");
    settle(cx);
    assert_hidden_pair(cx, true, true);
}

/// Undo back to a literal code leaves an untouched value with a Redo. An unrelated template must leave that
/// Redo usable. A template supplying the same code starts a fresh editing history (R-YQCPT).
#[gpui::test]
fn only_an_actual_reload_retires_redo_at_the_loaded_prompt(cx: &mut TestAppContext) {
    use serde_json::json;
    let templates = CollectionState {
        collection: Collection::Templates,
        meta: meta(&["omit", "reload"]),
        entries: vec![
            KeyedEntry {
                key: "omit".into(),
                value: json!({"name":"omit", "fields":{"name":"first"}}),
            },
            KeyedEntry {
                key: "reload".into(),
                value: json!({"name":"reload", "fields":{"name":"second", "prompt":"<U+200B>"}}),
            },
        ],
    };
    let mut start = LaunchDraft::new(Some(1), "~".into(), None);
    start.choose_harness(LaunchHarness::Codex, None, None);
    start.edit_prompt("<U+200B>".into());
    let (mut helm, cx) =
        super::search_view_tests::launcher_with_these_templates(cx, templates, start);
    answer_catalog(&mut helm, cx, Some(json!([])));
    focus_prompt(cx);
    keys(cx, "end");
    assert_eq!(draft(cx).prompt, "<U+200B>");
    paste(cx, "!");
    assert_eq!(draft(cx).prompt, "\u{200b}!");
    for (row, name, expected) in [
        ("launcher-template-omit", "first", "\u{200b}!"),
        ("launcher-template-reload", "second", "<U+200B>"),
    ] {
        assert!(focused(cx, Field::Prompt));
        cx.update(|window, cx| window.dispatch_action(EditCommand::Undo.action(), cx));
        settle(cx);
        assert_eq!(draft(cx).prompt, "<U+200B>");
        test_support::click(cx, row);
        settle(cx);
        assert_eq!(draft(cx).name.value(), name);
        focus_prompt(cx);
        cx.update(|window, cx| window.dispatch_action(EditCommand::Redo.action(), cx));
        settle(cx);
        assert_eq!(draft(cx).prompt, expected);
    }
}

/// A recent setup supplies its own wrapper even on the same agent. Prompts never come from history
/// (R-WZ9QD), so a prompt pasted before the pick remains editable.
#[gpui::test]
fn a_recent_setup_reloads_only_the_prefix(cx: &mut TestAppContext) {
    use super::recents_view_tests::{chosen, history, launched, new_in_tmp};
    let mut selection = chosen(LaunchHarness::Codex, None, None, None);
    selection.wrapper_prefix = Some(vec!["go\u{200b}".into()]);
    let (_helm, cx) = new_in_tmp(cx, &history(vec![launched("/tmp", &selection)]));
    click_in_body(cx, "launcher-harness-Codex");
    click_in_body(cx, "launcher-more-options");
    paste_hidden_pair(cx);
    assert!(recent_name(cx, 0).is_some());
    click_recent(cx, 0);
    assert_hidden_pair(cx, false, true);
}

/// Commands and resume commands use editable spellings. Keep the characters across edits because the spelling's
/// angle brackets would otherwise reach Bash as redirection. A newly typed hidden character also appears spelled out.
#[gpui::test]
fn copied_command_text_holding_invisible_characters_shows_escaped_and_editable(
    cx: &mut TestAppContext,
) {
    let mut start = LaunchDraft::new(Some(1), "~".into(), None);
    start.choose_tab(Tab::Command);
    start.edit_command("run\u{200b} {farhelm_args}".into());
    start.choose_command_agent(Some(LaunchHarness::Codex));
    start.choose_command_resume(true);
    start.edit_command_resume("run\u{202e} {conversation}".into());
    let (_helm, cx) = launcher_on(cx, start);
    let text = |cx: &mut VisualTestContext| {
        read(cx, |launcher, _, cx| {
            (
                launcher.command.text(cx).to_string(),
                launcher.resume.text(cx).to_string(),
            )
        })
    };
    assert_eq!(
        text(cx),
        (
            "run<U+200B> {farhelm_args}".to_owned(),
            "run<U+202E> {conversation}".to_owned()
        )
    );
    assert!(
        !has_node(cx, "launcher-clear-command") && !has_node(cx, "launcher-clear-resume"),
        "editable, so no Clear"
    );
    assert_eq!(draft(cx).command.command, "run\u{200b} {farhelm_args}");
    click_in_body(cx, "launcher-command");
    assert!(
        read(cx, |launcher, window, cx| launcher
            .command
            .focus_handle(cx)
            .is_focused(window)),
        "the premise: the click focused the command field"
    );
    keys(cx, "end x");
    assert_eq!(draft(cx).command.command, "run\u{200b} {farhelm_args}x");
    keys(cx, "backspace");
    assert_eq!(draft(cx).command.command, "run\u{200b} {farhelm_args}");
    cx.simulate_input("\u{200b}");
    settle(cx);
    assert_eq!(
        draft(cx).command.command,
        "run\u{200b} {farhelm_args}\u{200b}"
    );
    assert_eq!(
        text(cx).0,
        "run<U+200B> {farhelm_args}<U+200B>",
        "a newly entered invisible character is spelled out too"
    );

    click_in_body(cx, "launcher-resume-command");
    assert!(read(cx, |launcher, window, cx| launcher
        .resume
        .focus_handle(cx)
        .is_focused(window)));
    keys(cx, "end x");
    assert_eq!(draft(cx).command.resume, "run\u{202e} {conversation}x");
    keys(cx, "backspace");
    assert_eq!(text(cx).1, "run<U+202E> {conversation}");
    assert_eq!(draft(cx).command.resume, "run\u{202e} {conversation}");
}

/// In Restart with, which holds the agent type, the list offers no other agents' models, and Enter in the field only
/// chooses, open or closed: Restart is a separate press. Why: the old launcher's "choosing a model must not submit the
/// launcher" (restart-with.spec's "restart with model Enter chooses before a separate restart action"), and a restart
/// stops a running agent, so a key that only meant "this model" must not do it. Specified: no show-all row; a typed
/// custom id and Enter choose it and show no Restart error; Enter again in the closed field still presses nothing; an
/// id another agent type owns, typed and entered, applies nothing and presses nothing; the separate press of Restart
/// then refuses, since that typed model was not applied.
#[gpui::test]
fn restart_with_model_enter_chooses_without_restarting(cx: &mut TestAppContext) {
    let mut source = super::draft_tests::session(codex(None, None, None));
    source.restart_offer = RestartOffer::Resume;
    let restart = LaunchDraft::restart_with("missing", &source, Some(1)).unwrap();
    let (mut helm, cx) = launcher_on(cx, restart);
    answer_catalog(&mut helm, cx, Some(model_catalog()));
    click_in_body(cx, "launcher-model");
    assert!(
        has_node(cx, "launcher-model-list"),
        "the premise: the list is open"
    );
    assert!(
        !has_node(cx, "launcher-model-show-all"),
        "no other agents' models in Restart with"
    );
    keys(cx, "m y - m o d e l enter");
    assert_eq!(draft(cx).agent.model.as_deref(), Some("my-model"));
    assert_eq!(shown_refusal(cx), None, "Enter chose and pressed nothing");
    assert!(
        !has_node(cx, "launcher-model-list"),
        "the premise: Enter closed the list"
    );
    keys(cx, "enter");
    assert_eq!(
        shown_refusal(cx),
        None,
        "nor does Enter in the closed field"
    );
    // Coming back selects the custom ID. Typing replaces it with a model another agent owns,
    // so Enter must refuse it and a later Restart mustn't quietly use the old ID.
    keys(cx, "tab");
    click_in_body(cx, "launcher-model");
    assert_eq!(model_text(cx), "my-model");
    keys(cx, "s o n n e t enter");
    assert_eq!(model_text(cx), "sonnet");
    assert_eq!(
        shown_refusal(cx),
        None,
        "the premise: Enter pressed nothing"
    );
    test_support::click(cx, "launcher-launch");
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Restart error. Choose a model before restarting"),
        "the separate press reached Restart"
    );
}

/// Show-all lists every agent type's models, each with its agent's name; clicking another agent's model switches to
/// that agent on purpose (R-98DHP: "choosing another harness's model from the full model list switches the harness on
/// purpose").
#[gpui::test]
fn show_all_lists_every_agents_models_and_picking_one_switches_the_agent(cx: &mut TestAppContext) {
    let (_helm, cx) = model_field_open(cx, Some(1));
    test_support::click(cx, "launcher-model-show-all");
    assert!(
        has_node(cx, "launcher-model-option-Claude-sonnet"),
        "the other agent's model is listed"
    );
    assert_eq!(
        name_of(cx, "launcher-model-option-Claude-sonnet").as_deref(),
        Some("sonnet · Claude")
    );
    test_support::click(cx, "launcher-model-option-Claude-sonnet");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Claude));
    assert_eq!(draft(cx).agent.model.as_deref(), Some("sonnet"));
}

/// Section labels sit between the current and older rows without adding a keyboard stop. Model-first selection
/// must be able to reach a retained ID past the heading and still pick the agent that offers it.
#[gpui::test]
fn the_model_list_heading_keeps_older_rows_keyboard_selectable(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    answer_catalog(
        &mut helm,
        cx,
        Some(serde_json::json!([
            {"id":"classic", "family":"runner", "latest":false, "harness":"codex", "efforts":["low"]},
            {"id":"current", "family":"runner", "latest":true, "harness":"codex", "efforts":["high"]},
        ])),
    );
    assert_eq!(draft(cx).agent.harness, None);
    click_in_body(cx, "launcher-model");
    assert!(has_node(cx, "launcher-model-list"));
    assert!(read(cx, |launcher, window, cx| launcher
        .model_input
        .focus_handle(cx)
        .is_focused(window)));
    assert_eq!(
        name_of(cx, "launcher-model-older").as_deref(),
        Some("Older models")
    );
    let top = |cx: &mut VisualTestContext, id| test_support::bounds(cx, id).origin.y;
    let heading = top(cx, "launcher-model-older");
    assert!(top(cx, "launcher-model-option-Codex-current") < heading);
    assert!(heading < top(cx, "launcher-model-option-Codex-classic"));

    keys(cx, "c l a s s");
    assert_eq!(
        name_of(cx, "launcher-model-older").as_deref(),
        Some("Older models")
    );
    assert!(!has_node(cx, "launcher-model-option-Codex-current"));
    assert!(has_node(cx, "launcher-model-option-Codex-classic"));
    keys(cx, "backspace backspace backspace backspace backspace");
    keys(cx, "down down down enter");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Codex));
    assert_eq!(draft(cx).agent.model.as_deref(), Some("classic"));
}

/// A model picked before an agent chooses its owner, so model-first composition remains reviewable and needs no
/// separate agent press (sidebar.spec's arbitrary model-first case).
#[gpui::test]
fn a_catalog_model_picked_first_chooses_its_agent(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    answer_catalog(&mut helm, cx, Some(model_catalog()));
    assert_eq!(
        draft(cx).agent.harness,
        None,
        "the premise: no agent chosen"
    );
    click_in_body(cx, "launcher-model");
    assert!(
        !has_node(cx, "launcher-model-show-all"),
        "all owners are already offered"
    );
    test_support::click(cx, "launcher-model-option-Codex-gpt-5");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Codex));
    assert_eq!(draft(cx).agent.model.as_deref(), Some("gpt-5"));
    assert_eq!(model_text(cx), "gpt-5");
}

/// An exact family word supplies a highlight only when the owning harness is settled. Enter puts a concrete model
/// in the draft. A prefix still offers rows without highlighting one.
#[gpui::test]
fn a_family_word_highlights_and_applies_only_the_current_model(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    answer_catalog(
        &mut helm,
        cx,
        Some(serde_json::json!([
            {"id":"gpt-6.1-sol", "family":"sol", "latest":false, "harness":"codex", "efforts":["high"]},
            {"id":"openai/gpt-6.2-sol", "family":"sol", "harness":"pi", "efforts":["high"]},
            {"id":"gpt-6.2-sol", "family":"sol", "harness":"codex", "efforts":["high"]},
            {"id":"claude-fable-5", "family":"fable", "latest":false, "harness":"claude", "efforts":["high"]},
            {"id":"claude-fable-5-2", "family":"fable", "harness":"claude", "efforts":["high"]}
        ])),
    );
    assert_eq!(draft(cx).agent.harness, None);
    click_in_body(cx, "launcher-model");
    assert!(has_node(cx, "launcher-model-list"));
    let latest = "launcher-model-option-Codex-gpt-6.2-sol";
    keys(cx, "s o");
    assert_eq!(model_text(cx), "so");
    assert_eq!(selected_state(cx, latest), Some(false));
    keys(cx, "l enter");
    assert_eq!(draft(cx).agent.model, None);
    assert_eq!(
        name_of(cx, "launcher-model-error").as_deref(),
        Some("Choose an agent for this model family")
    );

    keys(cx, "backspace backspace backspace f a b l e enter");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Claude));
    assert_eq!(draft(cx).agent.model.as_deref(), Some("claude-fable-5-2"));

    test_support::click(cx, "launcher-harness-Codex");
    click_in_body(cx, "launcher-model");
    keys(cx, "s o l");
    assert_eq!(selected_state(cx, latest), Some(true));
    assert_eq!(
        selected_state(cx, "launcher-model-option-Codex-gpt-6.1-sol"),
        Some(false)
    );
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Codex));
    assert_eq!(draft(cx).agent.model.as_deref(), Some("gpt-6.2-sol"));
}

/// Antigravity (Farhelm) offers Antigravity's Gemini models as its own (R-98DHP, R-0WA5C, R-CE2QH). Specified: with it
/// chosen, the model list shows the Gemini rows and no other agent's; the family word `neon` highlights the current
/// Gemini model, and Enter applies it without switching the agent type; the picked model survives switching to
/// Antigravity and back (R-TZYXB). Why this matters: the catalog's rows name only their one owner, Antigravity (TUI),
/// so a list that compared rows against the chosen type itself would offer Antigravity (Farhelm) no models, refuse
/// `neon` as another agent's model, or switch the agent type on a pick.
#[gpui::test]
fn antigravity_acp_offers_antigravitys_models_as_its_own(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    answer_catalog(
        &mut helm,
        cx,
        Some(serde_json::json!([
            {"id":"gemini-4-neon", "family":"neon", "harness":"antigravity", "efforts":["low", "high"]},
            {"id":"gemini-4-carbon", "family":"carbon", "harness":"antigravity", "efforts":["low", "high"]},
            {"id":"gpt-5", "harness":"codex", "efforts":["high"]}
        ])),
    );
    test_support::click(cx, "launcher-harness-Antigravity (Farhelm)");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::AntigravityAcp));
    click_in_body(cx, "launcher-model");
    assert!(
        has_node(cx, "launcher-model-list"),
        "the premise: the list is open"
    );
    let neon = "launcher-model-option-Antigravity (Farhelm)-gemini-4-neon";
    assert!(has_node(cx, neon), "the Gemini rows are listed");
    assert!(has_node(
        cx,
        "launcher-model-option-Antigravity (Farhelm)-gemini-4-carbon"
    ));
    assert!(
        !has_node(cx, "launcher-model-option-Codex-gpt-5"),
        "another agent's models wait for show-all"
    );
    keys(cx, "n e o n");
    assert_eq!(selected_state(cx, neon), Some(true), "neon is highlighted");
    keys(cx, "enter");
    assert_eq!(name_of(cx, "launcher-model-error"), None);
    assert_eq!(
        draft(cx).agent.harness,
        Some(LaunchHarness::AntigravityAcp),
        "the pick kept the agent type"
    );
    assert_eq!(draft(cx).agent.model.as_deref(), Some("gemini-4-neon"));

    test_support::click(cx, "launcher-harness-Antigravity");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Antigravity));
    assert_eq!(draft(cx).agent.model.as_deref(), Some("gemini-4-neon"));
    test_support::click(cx, "launcher-harness-Antigravity (Farhelm)");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::AntigravityAcp));
    assert_eq!(draft(cx).agent.model.as_deref(), Some("gemini-4-neon"));
}

/// Typing either spelling leaves the chosen agent alone. A named owner gives the user a specific next choice,
/// while a model offered by several agents keeps the refusal short. Under Pi the same Grok word picks 4.6.
#[gpui::test]
fn the_model_field_explains_wrong_agent_choices_and_applies_grok_under_pi(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    answer_catalog(
        &mut helm,
        cx,
        Some(serde_json::json!([
            {"id":"claude-fable-5-2", "family":"fable", "harness":"claude", "efforts":["high"]},
            {"id":"x-ai/grok-4.5", "family":"grok", "latest":false, "harness":"pi", "efforts":["high"]},
            {"id":"x-ai/grok-4.6", "family":"grok", "harness":"pi", "efforts":["high"]},
            {"id":"x-ai/grok-4.6", "family":"grok", "harness":"goose", "efforts":["high"]}
        ])),
    );
    test_support::click(cx, "launcher-harness-Codex");
    click_in_body(cx, "launcher-model");
    assert!(has_node(cx, "launcher-model-list"));
    for (query, instruction) in [
        ("fable", "Switch to Claude to use it."),
        ("claude-fable-5-2", "Switch to Claude to use it."),
        ("grok", "Switch to an agent that offers it."),
        ("x-ai/grok-4.6", "Switch to an agent that offers it."),
    ] {
        test_support::select_all_text(cx);
        cx.simulate_input(query);
        settle(cx);
        assert_eq!(model_text(cx), query);
        keys(cx, "enter");
        let expected = format!("Codex doesn't offer {query}. {instruction}");
        assert_eq!(
            name_of(cx, "launcher-model-error").as_deref(),
            Some(expected.as_str())
        );
        assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Codex));
        assert_eq!(draft(cx).agent.model, None);
    }

    test_support::click(cx, "launcher-harness-Pi");
    click_in_body(cx, "launcher-model");
    keys(cx, "g r o k");
    assert_eq!(model_text(cx), "grok");
    assert_eq!(
        selected_state(cx, "launcher-model-option-Pi-x-ai/grok-4.6"),
        Some(true)
    );
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Pi));
    assert_eq!(draft(cx).agent.model.as_deref(), Some("x-ai/grok-4.6"));
}

/// Claude accepts custom IDs, so an early Enter could silently store the literal word instead of the current model.
/// Both opus and sonnet must wait for the catalog. Once it arrives, Enter commits the highlighted ID.
#[gpui::test]
fn claude_family_words_wait_for_their_full_ids(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    test_support::click(cx, "launcher-harness-Claude");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Claude));
    click_in_body(cx, "launcher-model");
    for word in ["opus", "sonnet"] {
        assert!(read(cx, |launcher, window, cx| launcher
            .model_input
            .focus_handle(cx)
            .is_focused(window)));
        test_support::select_all_text(cx);
        cx.simulate_input(word);
        settle(cx);
        assert_eq!(model_text(cx), word);
        assert_eq!(
            name_of(cx, "launcher-model-hint").as_deref(),
            Some("Loading models…")
        );
        keys(cx, "enter");
        assert_eq!(model_text(cx), word);
        assert_eq!(draft(cx).agent.model, None);
    }
    answer_catalog(
        &mut helm,
        cx,
        Some(serde_json::json!([
            {"id":"claude-opus-5-6", "family":"opus", "harness":"claude", "efforts":["high"]},
            {"id":"claude-sonnet-5-6", "family":"sonnet", "harness":"claude", "efforts":["high"]}
        ])),
    );
    assert_eq!(draft(cx).agent.model, None);
    assert_eq!(
        selected_state(cx, "launcher-model-option-Claude-claude-sonnet-5-6"),
        Some(true)
    );
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.model.as_deref(), Some("claude-sonnet-5-6"));

    click_in_body(cx, "launcher-model");
    assert!(read(cx, |launcher, window, cx| launcher
        .model_input
        .focus_handle(cx)
        .is_focused(window)));
    test_support::select_all_text(cx);
    keys(cx, "o p u s");
    assert_eq!(
        selected_state(cx, "launcher-model-option-Claude-claude-opus-5-6"),
        Some(true)
    );
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.model.as_deref(), Some("claude-opus-5-6"));
}

/// An Enter before the catalog returns leaves the family word in the field. Its late reply offers the real ID
/// without committing a choice the user has not yet made. A row chosen with the arrows still acts while waiting.
#[gpui::test]
fn a_family_word_waits_for_the_release_catalog(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    test_support::click(cx, "launcher-harness-Codex");
    click_in_body(cx, "launcher-model");
    assert!(has_node(cx, "launcher-model-list"));
    keys(cx, "s o l");
    assert_eq!(
        name_of(cx, "launcher-model-hint").as_deref(),
        Some("Loading models…")
    );
    keys(cx, "enter");
    assert_eq!(model_text(cx), "sol");
    assert_eq!(draft(cx).agent.model, None);
    keys(cx, "up");
    assert_eq!(selected_state(cx, "launcher-model-show-all"), Some(true));
    keys(cx, "enter");
    assert_eq!(
        name_of(cx, "launcher-model-show-all").as_deref(),
        Some("Show only this agent's models")
    );
    answer_catalog(
        &mut helm,
        cx,
        Some(serde_json::json!([
            {"id":"gpt-6.2-sol", "family":"sol", "harness":"codex", "efforts":["high"]}
        ])),
    );
    assert_eq!(draft(cx).agent.model, None);
    assert_eq!(
        selected_state(cx, "launcher-model-option-Codex-gpt-6.2-sol"),
        Some(true)
    );
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.model.as_deref(), Some("gpt-6.2-sol"));
}

/// A row moved to with the arrows stays highlighted as the catalog's late reply inserts models ahead of it, and Enter
/// acts on it. Why this matters: the highlight was an index into the rows, so when the reply inserted models before
/// Show all, the same index named the first new model; the list then drew that model as selected, and Enter applied it
/// (closing the list, and switching the agent from the full list) instead of toggling Show all (R-95K17: Enter acts on
/// the arrow-highlighted row; R-0S9JG, R-ZQ9X6, R-98DHP).
///
/// Specified, with Codex chosen and the catalog not yet answered: opening the model field lists Agent default and
/// Show all, and Up highlights Show all. When the catalog answers with a Codex model, Show all is still the selected
/// row and the new model is not; Enter then switches the list to every agent's models, choosing no model and leaving
/// the list open.
#[gpui::test]
fn show_all_keeps_its_highlight_when_the_catalog_answers(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    test_support::click(cx, "launcher-harness-Codex");
    click_in_body(cx, "launcher-model");
    assert!(has_node(cx, "launcher-model-list"));
    assert!(
        !has_node(cx, "launcher-model-option-Codex-gpt-6.2-sol"),
        "the premise: the catalog has not answered"
    );
    keys(cx, "up");
    assert_eq!(selected_state(cx, "launcher-model-show-all"), Some(true));
    answer_catalog(
        &mut helm,
        cx,
        Some(serde_json::json!([
            {"id":"gpt-6.2-sol", "family":"sol", "harness":"codex", "efforts":["high"]}
        ])),
    );
    assert_eq!(
        selected_state(cx, "launcher-model-option-Codex-gpt-6.2-sol"),
        Some(false),
        "the premise: the reply inserted a model ahead of Show all"
    );
    assert_eq!(selected_state(cx, "launcher-model-show-all"), Some(true));
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.model, None);
    assert!(has_node(cx, "launcher-model-list"));
    assert_eq!(
        name_of(cx, "launcher-model-show-all").as_deref(),
        Some("Show only this agent's models")
    );
}

/// Enter on a highlighted model that has since left the list applies nothing and says the choice is gone. Why this
/// matters: once the row is gone the list draws nothing highlighted, and applying the typed text or whichever row took
/// its place would act on something the user never chose; a silent Enter would leave them guessing why nothing happened
/// (R-0S9JG, R-QH32R, R-WHFSN).
///
/// Specified, with Codex chosen and its catalog answered: the user arrows onto a Codex model, then the agent changes to
/// Claude while the list stays open, so the model's row leaves it. Enter chooses no model, keeps Claude and the list
/// open, and shows "That choice is no longer available; choose a current result" under the field. The agent change is
/// made on the launcher directly: it stands for any change under the open list (a template shortcut, say), and what is
/// tested is the Enter that follows.
#[gpui::test]
fn enter_on_a_highlighted_model_that_left_the_list_says_so(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    test_support::click(cx, "launcher-harness-Codex");
    click_in_body(cx, "launcher-model");
    answer_catalog(
        &mut helm,
        cx,
        Some(serde_json::json!([
            {"id":"gpt-6.2-sol", "family":"sol", "harness":"codex", "efforts":["high"]}
        ])),
    );
    let row = "launcher-model-option-Codex-gpt-6.2-sol";
    for _ in 0..4 {
        if selected_state(cx, row) == Some(true) {
            break;
        }
        keys(cx, "down");
    }
    assert_eq!(
        selected_state(cx, row),
        Some(true),
        "the premise: the arrows reached the Codex model"
    );

    cx.update(|_, cx| {
        let launcher = layers::last_opened::<Launcher>(cx).expect("a launcher is open");
        launcher.update(cx, |launcher, cx| {
            launcher.draft.agent.harness = Some(LaunchHarness::Claude);
            cx.notify();
        });
    });
    settle(cx);
    assert!(
        has_node(cx, "launcher-model-list") && !has_node(cx, row),
        "the premise: the list is open and the highlighted model has left it"
    );
    keys(cx, "enter");
    let after = draft(cx);
    assert_eq!(after.agent.model, None, "no model was chosen");
    assert_eq!(after.agent.harness, Some(LaunchHarness::Claude));
    assert!(has_node(cx, "launcher-model-list"), "the list stays open");
    assert_eq!(
        name_of(cx, "launcher-model-error").as_deref(),
        Some("That option is no longer available. Pick another from the list.")
    );
}

/// Prompt and named-start controls follow the selected agent's capabilities, including the capture warning needed to
/// explain why Restart cannot find some named starts later. Command mode exposes neither control (named-conversations
/// specs' capability and reporting cases).
#[gpui::test]
fn prompt_and_conversation_rows_follow_the_agents_capabilities(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    assert!(!drawn(cx, "launcher-prompt-row"));
    assert!(!drawn(cx, "launcher-conversation-row"));
    click_in_body(cx, "launcher-more-options");
    assert!(drawn(cx, "launcher-wrapper-row"));
    assert!(!drawn(cx, "launcher-conversation-row"));
    let warns = |cx: &mut VisualTestContext| {
        crate::session_list::tests::painted(&test_support::frame(cx))
            .iter()
            .any(|text| text.contains("Farhelm won't be able to track"))
    };
    // Claude in the pane accepts a first prompt but can resume only its own capture.
    test_support::click(cx, "launcher-harness-Claude (Farhelm)");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::ClaudeDirect));
    assert!(drawn(cx, "launcher-prompt-row"));
    assert!(drawn(cx, "launcher-wrapper-row"));
    assert!(!drawn(cx, "launcher-conversation-row"));

    // OpenCode goes last so the Command switch has both fields and the warning to hide.
    for (button, agent, prompt, warns_on_named_start) in [
        (
            "launcher-harness-Claude",
            LaunchHarness::Claude,
            true,
            false,
        ),
        ("launcher-harness-Codex", LaunchHarness::Codex, true, false),
        (
            "launcher-harness-Grok Build 2.x",
            LaunchHarness::GrokBuild,
            true,
            false,
        ),
        ("launcher-harness-Muse", LaunchHarness::Muse, true, false),
        ("launcher-harness-OMP", LaunchHarness::Omp, true, false),
        // Goose can report after named start through the reporter saved with the conversation.
        ("launcher-harness-Goose", LaunchHarness::Goose, false, false),
        ("launcher-harness-Pi", LaunchHarness::Pi, false, false),
        (
            "launcher-harness-OpenCode",
            LaunchHarness::OpenCode,
            true,
            true,
        ),
    ] {
        test_support::click(cx, button);
        assert_eq!(draft(cx).agent.harness, Some(agent), "{button}");
        assert_eq!(drawn(cx, "launcher-prompt-row"), prompt, "{button}");
        assert!(drawn(cx, "launcher-conversation-row"), "{button}");
        assert_eq!(warns(cx), warns_on_named_start, "{button}");
    }
    test_support::click(cx, "launcher-tabs-Command");
    assert_eq!(
        draft(cx).tab,
        Tab::Command,
        "the premise: Command is active"
    );
    assert!(!drawn(cx, "launcher-prompt-row"));
    assert!(!drawn(cx, "launcher-conversation-row"));
    assert!(!drawn(cx, "launcher-more-options"));
    assert!(!warns(cx));
}

/// With no agent type chosen, a typed id no single agent type owns needs one first, and says so.
#[gpui::test]
fn a_custom_id_with_no_agent_says_to_choose_one(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    answer_catalog(&mut helm, cx, Some(model_catalog()));
    click_in_body(cx, "launcher-model");
    assert!(
        read(cx, |launcher, window, cx| launcher
            .model_input
            .focus_handle(cx)
            .is_focused(window)),
        "the premise: the click focused the model field"
    );
    keys(cx, "x y z enter");
    assert_eq!(
        name_of(cx, "launcher-model-error").as_deref(),
        Some("Choose an agent before entering a custom model ID.")
    );
    assert_eq!(draft(cx).agent.model, None);
}

/// The error under the model field lasts until it is dealt with: a completed pick or Escape clears it, but leaving the
/// field and coming back keeps it with the text it explains, so the user can go and choose the agent it names or
/// correct the text (R-BFTM7). Specified: a typed Claude model under Codex shows the error; Tab away and a click back
/// keep both; Escape clears them; shown again, a pick of the default row clears it.
#[gpui::test]
fn the_model_error_lasts_until_a_pick_or_escape(cx: &mut TestAppContext) {
    let (_helm, cx) = model_field_open(cx, Some(1));
    keys(cx, "s o n n e t enter");
    assert!(
        has_node(cx, "launcher-model-error"),
        "the premise: the error shows"
    );
    keys(cx, "tab");
    assert!(
        has_node(cx, "launcher-model-error"),
        "leaving the field keeps it"
    );
    click_in_body(cx, "launcher-model");
    assert!(
        has_node(cx, "launcher-model-error"),
        "coming back keeps it too"
    );
    assert_eq!(model_text(cx), "sonnet", "with the text it is about");
    keys(cx, "escape");
    assert!(!has_node(cx, "launcher-model-error"), "Escape clears it");
    keys(cx, "s o n n e t enter");
    assert!(
        has_node(cx, "launcher-model-error"),
        "the premise: the error shows once more"
    );
    keys(cx, "down enter");
    assert_eq!(draft(cx).agent.model, None, "the default row was picked");
    assert!(
        !has_node(cx, "launcher-model-error"),
        "a completed pick clears it"
    );
}

/// The model list stops at 260 pixels and scrolls, as the old one did; a full catalog lists dozens of models, and a
/// list taller than the window would hide its lower rows and float over the field being typed in.
/// A populated list needs enough height to show a row before its cap matters.
#[gpui::test]
fn the_model_list_stops_at_260_pixels(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    let rows: Vec<serde_json::Value> = (0..30)
        .map(|index| serde_json::json!({ "id": format!("model-{index}"), "harness": "codex", "efforts": [] }))
        .collect();
    answer_catalog(&mut helm, cx, Some(serde_json::Value::Array(rows)));
    test_support::click(cx, "launcher-harness-Codex");
    assert_eq!(
        name_of(cx, "launcher-model-hint").as_deref(),
        Some("30 for Codex"),
        "the test needs a populated model catalog"
    );
    click_in_body(cx, "launcher-model");
    let list = test_support::bounds(cx, "launcher-model-list");
    let first = test_support::bounds(cx, "launcher-model-default");
    assert!(
        first.size.height > gpui::px(0.) && list.size.height >= first.size.height,
        "the model list has room to show its first row: list {list:?}, row {first:?}"
    );
    assert!(
        list.size.height <= gpui::px(262.),
        "the list is capped: {list:?}"
    );
}

// ---- The host picker -------------------------------------------------------------------------------------------------

/// The launcher on New on host1, with host1, host2, host3 and host11 registered, and folder `folder`.
fn host_picker_on<'a>(cx: &'a mut TestAppContext, folder: &str) -> &'a mut VisualTestContext {
    let (_helm, cx) = launcher_with_hosts(
        cx,
        LaunchDraft::new(Some(1), folder.into(), None),
        fixture_hosts(&[0, 1, 2, 10]),
    );
    cx
}

/// The registry can lose a manually picked host while New is open. Keep the draft on that id and refuse Launch,
/// so a registry push cannot silently redirect the create to the local host.
#[gpui::test]
fn launch_refuses_after_the_chosen_host_disappears(cx: &mut TestAppContext) {
    let mut draft = super::launch_tests::command_draft();
    draft.edit_folder("/tmp".into());
    let (mut helm, cx) = launcher_with_hosts(cx, draft, fixture_hosts(&[0, 8]));
    test_support::click(cx, "launcher-host");
    test_support::click(cx, "launcher-host-option-9");
    assert_eq!(read(cx, |launcher, _, _| launcher.draft.host), Some(9));
    assert!(name_of(cx, "launcher-host").is_some_and(|name| name.contains("host9")));
    assert_eq!(launch_help(cx).as_deref(), Some("Start the session"));
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());

    helm.push(farhelm_proto::ui_channel::CollectionChanges {
        collection: Collection::Hosts,
        meta: meta(&["1"]),
        upsert: Vec::new(),
        remove: vec!["9".into()],
    });
    settle(cx);
    assert_eq!(read(cx, |launcher, _, _| launcher.draft.host), Some(9));
    assert_eq!(name_of(cx, "launcher-host").as_deref(), Some("Host"));
    assert_eq!(
        name_of(cx, "launcher-launch").as_deref(),
        Some("Launch Command · Unavailable host · /tmp"),
    );
    test_support::click(cx, "launcher-launch");
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. Choose a connected host before launching")
    );
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
}

/// Whether the host button holds focus.
fn host_focused(cx: &mut VisualTestContext) -> bool {
    read(cx, |launcher, window, _| {
        launcher.host_focus.is_focused(window)
    })
}

/// The Host row names the chosen host, and its list shows every host in the registry's order but those a disposable
/// environment owns, each with its phase while not connected, so an unavailable host is seen as one; a click picks a
/// host and closes the list, re-seeding a folder the user has not typed (R-QNDMB). Why this
/// matters: the host is where the session runs, and a list that hid unavailable hosts or offered an environment's own
/// host would send the user somewhere they did not mean.
#[gpui::test]
fn the_host_list_offers_every_host_with_its_phase_and_a_click_picks_one(cx: &mut TestAppContext) {
    let cx = host_picker_on(cx, "/seeded");
    assert_eq!(name_of(cx, "launcher-host").as_deref(), Some("Host: host1"));
    test_support::click(cx, "launcher-host");
    assert!(
        has_node(cx, "launcher-host-list"),
        "the click opened the list"
    );
    assert_eq!(
        name_of(cx, "launcher-host-option-2").as_deref(),
        Some("host2 (Connecting)")
    );
    assert_eq!(
        name_of(cx, "launcher-host-option-3").as_deref(),
        Some("host3 (Unreachable, retrying)")
    );
    assert!(
        !has_node(cx, "launcher-host-option-11"),
        "an environment's host is not offered"
    );
    test_support::click(cx, "launcher-host-option-3");
    assert_eq!(draft(cx).host, Some(3));
    assert!(
        !has_node(cx, "launcher-host-list"),
        "picking closed the list"
    );
    assert_eq!(
        draft(cx).folder.value(),
        "~",
        "the untouched folder was re-seeded"
    );
    assert_eq!(
        name_of(cx, "launcher-host").as_deref(),
        Some("Host: host3 (Unreachable, retrying)")
    );
}

/// The address arranges Host, Folder and Browse within one border, while the menu can widen for longer host names.
#[gpui::test]
fn the_address_joins_host_folder_and_browse_and_the_menu_can_widen(cx: &mut TestAppContext) {
    let cx = host_picker_on(cx, "/seeded");
    let (button, browse, address, folder) = (
        test_support::bounds(cx, "launcher-host"),
        test_support::bounds(cx, "launcher-browse"),
        test_support::bounds(cx, "launcher-address"),
        test_support::bounds(cx, "launcher-folder-row"),
    );
    assert!(
        button.right() <= folder.left() && folder.right() <= browse.left(),
        "the order is Host, Folder, Browse"
    );
    assert_eq!(address.size.height, gpui::px(34.), "the outer border");
    assert_eq!(button.top(), browse.top(), "both buttons align");
    assert!(
        browse.right() <= address.right(),
        "Browse stays inside its border"
    );
    assert_eq!(
        name_of(cx, "launcher-host").as_deref(),
        Some("Host: host1"),
        "the premise: the button names the chosen host before the click"
    );
    test_support::click(cx, "launcher-host");
    // Read from the drawn frame, as `has_node` reads the list; `test_support::bounds` found no debug bounds for it.
    let list = test_support::frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some("launcher-host-list"))
        .map(|node| node.bounds)
        .expect("the click opened the list");
    assert!(
        list.size.width > button.size.width,
        "the list widens for host3 (Unreachable, retrying): {list:?} against {button:?}"
    );
}

/// Take a row from the real picker. Assert it opened so a missing or off-screen row fails at its own premise.
pub(super) fn pick_host_menu_row(cx: &mut VisualTestContext, id: &'static str) {
    click_in_body(cx, "launcher-host");
    assert!(has_node(cx, "launcher-host-list"), "the Host menu opened");
    assert!(has_node(cx, id), "the Host menu offers {id}");
    let bounds = test_support::bounds(cx, id);
    let menu = test_support::frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some("launcher-host-list"))
        .expect("the Host menu is drawn")
        .bounds;
    assert!(
        menu.contains(&bounds.center()),
        "the center of {id} is visible in the menu: {bounds:?} within {menu:?}"
    );
    test_support::click(cx, id);
    assert!(
        !has_node(cx, "launcher-host-list"),
        "the pick closed the Host menu"
    );
}

/// R-VB8K5: Save as template checks the host "only after a hand pick", and the old picker counted
/// re-picking the host already shown as one. A picker that skipped the shown host would leave New's prefilled host
/// unchecked however the user confirmed it. Specified: picking host1, already chosen, marks the host the user's own
/// choice and leaves the folder as it was.
#[gpui::test]
fn re_picking_the_shown_host_counts_as_a_hand_pick(cx: &mut TestAppContext) {
    let cx = host_picker_on(cx, "/seeded");
    assert!(
        !draft(cx).host_chosen,
        "the premise: New's host is a prefill"
    );
    click_in_body(cx, "launcher-folder");
    keys(cx, "shift-tab");
    assert!(host_focused(cx), "the premise: the host button has focus");
    // Down opens the list at the chosen host1, and Enter picks the highlighted row.
    keys(cx, "down");
    assert!(
        has_node(cx, "launcher-host-list"),
        "the premise: the list is open"
    );
    keys(cx, "enter");
    assert!(!has_node(cx, "launcher-host-list"), "Enter picked a host");
    assert_eq!(draft(cx).host, Some(1));
    assert!(draft(cx).host_chosen);
    assert_eq!(draft(cx).folder.value(), "/seeded");
}

/// The keyboard: with the button focused, Down opens the list at the chosen host and moves on, Enter picks the
/// highlighted host and closes the list; a typed folder survives the host change. Enter on the closed button presses
/// the main action, under the choice controls' Enter rule (R-YPHS5: "Enter on the closed host picker ... launches with
/// the values shown").
#[gpui::test]
fn the_host_picker_browses_with_arrows_and_enter(cx: &mut TestAppContext) {
    let cx = host_picker_on(cx, "~");
    click_in_body(cx, "launcher-folder");
    keys(cx, "x");
    keys(cx, "shift-tab");
    assert!(
        host_focused(cx),
        "the premise: Shift+Tab from the folder reached the host button"
    );
    keys(cx, "down");
    assert!(has_node(cx, "launcher-host-list"), "Down opened the list");
    keys(cx, "down enter");
    assert_eq!(
        draft(cx).host,
        Some(2),
        "Enter picked the highlighted host2"
    );
    assert!(!has_node(cx, "launcher-host-list"));
    assert_eq!(
        draft(cx).folder.value(),
        "~x",
        "a typed folder survives the host change"
    );
    assert_eq!(shown_refusal(cx), None, "the premise: nothing said yet");
    keys(cx, "enter");
    assert!(
        shown_refusal(cx).is_some(),
        "Enter on the closed button pressed the main action"
    );
}

/// Typeahead: letters typed within a second build a name prefix, and the highlight jumps to the first host it starts;
/// Escape closes the list without a choice and leaves the launcher open (the old picker's typeahead and cancel).
#[gpui::test]
fn typeahead_finds_a_host_and_escape_cancels(cx: &mut TestAppContext) {
    let cx = host_picker_on(cx, "~");
    click_in_body(cx, "launcher-folder");
    keys(cx, "shift-tab");
    assert!(host_focused(cx), "the premise: the host button has focus");
    keys(cx, "h o s t 3");
    assert!(has_node(cx, "launcher-host-list"), "typing opened the list");
    assert_eq!(
        selected_state(cx, "launcher-host-option-3"),
        Some(true),
        "host3 is highlighted"
    );
    keys(cx, "escape");
    assert!(
        !has_node(cx, "launcher-host-list"),
        "Escape closed the list"
    );
    assert!(is_open(cx), "but not the launcher");
    assert_eq!(draft(cx).host, Some(1), "and chose nothing");
}

/// The two host names compete for the same first key. Start on a third host to distinguish
/// the first match from leaving the chosen host highlighted. Both matches are unavailable.
/// Put them at opposite ends of a scrolling list so the highlighted row can leave the screen.
fn first_host_match<'a>(
    cx: &'a mut TestAppContext,
    first: &str,
    second: &str,
) -> &'a mut VisualTestContext {
    let mut hosts = fixture_hosts(&[0, 1, 3, 4, 5, 6, 7, 8, 9, 2]);
    hosts.entries[1].value["name"] = first.into();
    hosts.entries[9].value["name"] = second.into();
    let (_helm, cx) = launcher_with_hosts(cx, LaunchDraft::new(Some(1), "~".into(), None), hosts);
    click_in_body(cx, "launcher-folder");
    keys(cx, "shift-tab");
    assert!(host_focused(cx));
    keys(cx, "a");
    assert!(host_focused(cx));
    assert_eq!(selected_state(cx, "launcher-host-option-2"), Some(true));
    cx
}

/// Leave the first match highlighted but offscreen. The field keeps focus, so its bounds
/// alone cannot distinguish a visible match from one the wheel has hidden.
fn scroll_first_host_match_away(cx: &mut VisualTestContext) {
    test_support::show_next_frame(cx);
    let menu = test_support::frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some("launcher-host-list"))
        .unwrap()
        .bounds;
    let row = |cx: &mut VisualTestContext| test_support::bounds(cx, "launcher-host-option-2");
    assert!(menu.contains(&row(cx).center()));
    cx.simulate_event(gpui::ScrollEvent {
        position: menu.center(),
        delta: gpui::ScrollDelta::Pixels(gpui::point(gpui::px(0.), gpui::px(-2000.))),
        ..Default::default()
    });
    test_support::show_next_frame(cx);
    assert!(row(cx).bottom() <= menu.top(), "the first match is hidden");
    assert!(host_focused(cx));
    assert_eq!(selected_state(cx, "launcher-host-option-2"), Some(true));
}

/// Cycling on every repeat would skip the host whose name actually starts with both letters.
/// If the user scrolled away, reveal that same match again before they choose it.
#[gpui::test]
fn host_typeahead_prefers_a_doubled_prefix(cx: &mut TestAppContext) {
    let cx = first_host_match(cx, "aardvark", "alpha");
    scroll_first_host_match_away(cx);
    keys(cx, "a");
    assert!(host_focused(cx));
    assert!(
        test_support::bounds(cx, "launcher-host-list")
            .contains(&test_support::center(cx, "launcher-host-option-2"))
    );
    assert_eq!(selected_state(cx, "launcher-host-option-2"), Some(true));
    assert_eq!(draft(cx).host, Some(1));
    keys(cx, "space");
    assert_eq!(draft(cx).host, Some(2));
}

/// The second letter keeps aardvark selected. Scrolling to alpha mustn't let the
/// button choose the hidden host with either key, or treat Enter as Launch.
#[gpui::test]
fn a_typed_host_scrolled_away_cannot_be_chosen(cx: &mut TestAppContext) {
    let cx = first_host_match(cx, "aardvark", "alpha");
    keys(cx, "a");
    scroll_first_host_match_away(cx);
    for key in ["space", "enter"] {
        keys(cx, key);
        assert_eq!(draft(cx).host, Some(1));
        assert!(has_node(cx, "launcher-host-list"));
        assert!(host_focused(cx));
    }
}

/// An arrow can land on the same host as a typed prefix. Only Enter gets the
/// exception in R-P2EH0, even though focus never left the button.
#[gpui::test]
fn enter_accepts_an_arrow_selection_scrolled_away_in_the_host_list(cx: &mut TestAppContext) {
    let cx = first_host_match(cx, "aardvark", "alpha");
    keys(cx, "down up");
    scroll_first_host_match_away(cx);
    keys(cx, "space");
    assert_eq!(draft(cx).host, Some(1));
    assert!(has_node(cx, "launcher-host-list"));
    keys(cx, "enter");
    assert_eq!(draft(cx).host, Some(2));
}

/// A fresh match will reveal the row again. Space in the same burst must act on
/// that match even if GPUI still has the old offscreen bounds (R-G9FHQ).
#[gpui::test]
fn space_can_choose_a_host_before_the_second_match_is_drawn(cx: &mut TestAppContext) {
    let cx = first_host_match(cx, "aardvark", "alpha");
    scroll_first_host_match_away(cx);
    cx.update(|window, cx| {
        for key in ["a", "space"] {
            assert!(window.dispatch_keystroke(gpui::Keystroke::parse(key).unwrap(), cx));
        }
    });
    settle(cx);
    assert_eq!(draft(cx).host, Some(2));
}

/// Without a doubled prefix the second press must reach the next match, even when that host
/// is unreachable. An auto-repeat in between must leave the highlight alone.
#[gpui::test]
fn host_typeahead_cycles_when_no_name_starts_with_both_letters(cx: &mut TestAppContext) {
    let cx = first_host_match(cx, "alpha", "atlas");
    test_support::press(cx, "a->a", true);
    assert_eq!(selected_state(cx, "launcher-host-option-2"), Some(true));
    keys(cx, "a");
    assert_eq!(selected_state(cx, "launcher-host-option-3"), Some(true));
    assert_eq!(draft(cx).host, Some(1));
}

/// Restart with keeps the source's host, so the row shows it as text and draws no picker (R-2YBBH: the held host stays
/// visible).
#[gpui::test]
fn restart_with_shows_its_held_host_as_text(cx: &mut TestAppContext) {
    let mut source = super::draft_tests::session(codex(None, None, None));
    source.restart_offer = RestartOffer::Resume;
    let restart = LaunchDraft::restart_with("missing", &source, Some(1)).unwrap();
    let (_helm, cx) = launcher_on(cx, restart);
    assert!(!has_node(cx, "launcher-host"), "no picker");
    assert_eq!(name_of(cx, "launcher-host-name").as_deref(), Some("host1"));
}

/// The selected state the element under `id` reports in a fresh frame (`None` when selection does not apply to it).
pub(super) fn selected_state(cx: &mut VisualTestContext, id: &str) -> Option<bool> {
    test_support::frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .and_then(|node| node.selected)
}

/// Cancel and the host button are reached with Tab like every other control: the launcher owns their focus handles (it
/// starts Restart with on Cancel and watches the host button's focus), and a handle that was not a tab stop would leave
/// a keyboard user unable to reach them. Specified: Tab from the launch kind's tabs eventually reaches Cancel, and
/// Shift+Tab from the folder segment reaches the host picker at the start of the address.
#[gpui::test]
fn cancel_and_the_host_button_are_tab_stops(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    click_in_body(cx, "launcher-folder");
    assert!(
        folder_focused(cx),
        "the premise: the click focused the folder"
    );
    keys(cx, "shift-tab");
    assert!(
        host_focused(cx),
        "Shift+Tab from the folder reached the host button"
    );
    let mut reached = false;
    for _ in 0..30 {
        keys(cx, "tab");
        if read(cx, |launcher, window, _| {
            launcher.cancel_focus.is_focused(window)
        }) {
            reached = true;
            break;
        }
    }
    assert!(reached, "Tab reached Cancel");
}

/// A typed prefix that matches no host leaves the highlight on the chosen host, so Enter then picks it again and
/// changes nothing (the old spec "host picker unmatched typeahead preserves a remote launch default": an unmatched
/// prefix must not revive an older highlight and redirect Enter to it).
#[gpui::test]
fn unmatched_typeahead_keeps_the_chosen_host(cx: &mut TestAppContext) {
    let cx = host_picker_on(cx, "~");
    test_support::click(cx, "launcher-host");
    keys(cx, "down down");
    keys(cx, "escape");
    assert_eq!(
        draft(cx).host,
        Some(1),
        "the premise: browsing chose nothing"
    );
    keys(cx, "z q");
    assert!(has_node(cx, "launcher-host-list"), "typing opened the list");
    assert_eq!(
        selected_state(cx, "launcher-host-option-1"),
        Some(true),
        "the chosen host stays highlighted"
    );
    keys(cx, "enter");
    assert_eq!(draft(cx).host, Some(1));
}

/// On macOS a click does not focus a button, but the host list is driven by the button's keys and closes when the
/// button loses focus, so opening it by a click moves focus to the button (the old spec "host picker opened without
/// click focus still owns the keyboard and closes outside"). Specified under the macOS click rule, from the folder
/// field: a click on the host button opens the list and focuses the button, Down and Enter then pick host2, and Tab
/// away from a reopened list closes it.
#[gpui::test]
fn a_click_opened_host_list_owns_the_keyboard_on_macos(cx: &mut TestAppContext) {
    let cx = host_picker_on(cx, "~");
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    click_in_body(cx, "launcher-folder");
    assert!(
        folder_focused(cx),
        "the premise: the folder field has focus"
    );
    test_support::click(cx, "launcher-host");
    assert!(
        has_node(cx, "launcher-host-list"),
        "the click opened the list"
    );
    assert!(
        host_focused(cx),
        "and moved focus to the button, though a Mac click focuses no button"
    );
    keys(cx, "down enter");
    assert_eq!(draft(cx).host, Some(2), "the button's keys drove the list");
    test_support::click(cx, "launcher-host");
    assert!(
        has_node(cx, "launcher-host-list"),
        "the premise: the list is open again"
    );
    keys(cx, "tab");
    assert!(
        !has_node(cx, "launcher-host-list"),
        "leaving the button closed the list"
    );
}

/// The same promise from where New starts: on macOS a click on the host button straight from the search box (New's
/// starting focus) opens the list and moves focus to the button. Why: a test Mac run of the shared tests on 2026-11-16
/// failed at this click from the search box while `a_click_opened_host_list_owns_the_keyboard_on_macos`, which focuses
/// the folder field first, passed (it did not reproduce on a later main), and the shared harness now runs those tests
/// under Linux's click rule, so only this test keeps the Mac path from the search box checked. Specified under the
/// macOS click rule, with focus on the search box: a click on the host button opens the list and focuses the button,
/// and Down and Enter then pick host2.
#[gpui::test]
fn a_mac_click_on_the_host_button_from_the_search_box_opens_the_list_and_focuses_the_button(
    cx: &mut TestAppContext,
) {
    let cx = host_picker_on(cx, "~");
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    assert!(
        read(cx, |launcher, window, cx| launcher
            .search
            .focus_handle(cx)
            .is_focused(window)),
        "the premise: New starts on the search box"
    );
    assert_eq!(
        name_of(cx, "launcher-host").as_deref(),
        Some("Host: host1"),
        "the premise: the button is drawn with the chosen host"
    );
    test_support::click(cx, "launcher-host");
    assert!(
        has_node(cx, "launcher-host-list"),
        "the click opened the list"
    );
    assert!(
        host_focused(cx),
        "and moved focus to the button, though a Mac click focuses no button"
    );
    keys(cx, "down enter");
    assert_eq!(draft(cx).host, Some(2), "the button's keys drove the list");
}

/// A press in the launcher's empty padding dismisses the host list. The padding keeps the current focus, so the test
/// isolates dismissal by an outside press from closing the list when its button loses focus.
#[gpui::test]
fn a_press_outside_closes_the_host_list_without_picking(cx: &mut TestAppContext) {
    let cx = host_picker_on(cx, "~");
    click_in_body(cx, "launcher-folder");
    keys(cx, "shift-tab");
    assert!(
        host_focused(cx),
        "the premise: the host button owns the keys"
    );
    keys(cx, "h o s t 3");
    assert_eq!(selected_state(cx, "launcher-host-option-3"), Some(true));
    assert_eq!(
        draft(cx).host,
        Some(1),
        "the premise: browsing has picked nothing"
    );

    let list = test_support::frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some("launcher-host-list"))
        .expect("the premise: the host list is open");
    let panel = test_support::bounds(cx, "launcher");
    let padding = gpui::point(panel.left() + gpui::px(4.), panel.top() + gpui::px(4.));
    assert!(
        !list.bounds.contains(&padding),
        "the press must miss the list"
    );
    assert!(
        !test_support::bounds(cx, "launcher-host").contains(&padding),
        "the press must miss the toggle"
    );
    cx.simulate_mouse_move(padding, None, gpui::Modifiers::none());
    cx.simulate_mouse_down(padding, gpui::MouseButton::Left, gpui::Modifiers::none());
    settle(cx);
    assert!(
        !has_node(cx, "launcher-host-list"),
        "the press closed the list"
    );
    assert!(host_focused(cx), "the press in empty space kept focus");
    assert_eq!(
        draft(cx).host,
        Some(1),
        "the highlighted host was not picked"
    );
    cx.simulate_mouse_up(padding, gpui::MouseButton::Left, gpui::Modifiers::none());
    settle(cx);
}

/// While the chosen host is not in the registry the helm pushed (before hosts arrive, or with none registered, which
/// the button cannot tell apart), the button shows nothing and is named just "Host" (R-BN12N: the host picker is empty
/// before hosts arrive), rather than naming a host that is not there. Specified with an empty hosts collection.
#[gpui::test]
fn the_host_button_is_empty_before_hosts_arrive(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_with_hosts(
        cx,
        LaunchDraft::new(Some(1), "~".into(), None),
        fixture_hosts(&[]),
    );
    assert_eq!(name_of(cx, "launcher-host").as_deref(), Some("Host"));
    assert!(
        !has_node(cx, "launcher-host-name"),
        "no host words are drawn"
    );
}

/// An empty menu can stay open through host discovery. Enter chooses its first real highlight even when another
/// live update changes the row order before the user takes it.
#[gpui::test]
fn an_open_host_menu_gets_its_first_highlight_when_hosts_arrive(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_with_hosts(
        cx,
        LaunchDraft::new(Some(2), "~".into(), None),
        fixture_hosts(&[]),
    );
    click_in_body(cx, "launcher-host");
    assert!(
        has_node(cx, "launcher-host-loading"),
        "opened before hosts arrived"
    );
    let first = fixture_hosts(&[0]);
    helm.push(farhelm_proto::ui_channel::CollectionChanges {
        collection: Collection::Hosts,
        meta: first.meta,
        upsert: first.entries,
        remove: Vec::new(),
    });
    settle(cx);
    assert_eq!(selected_state(cx, "launcher-host-option-1"), Some(true));
    let added = fixture_hosts(&[1]);
    helm.push(farhelm_proto::ui_channel::CollectionChanges {
        collection: Collection::Hosts,
        meta: meta(&["2", "1"]),
        upsert: added.entries,
        remove: Vec::new(),
    });
    settle(cx);
    assert_eq!(selected_state(cx, "launcher-host-option-2"), Some(false));
    assert_eq!(selected_state(cx, "launcher-host-option-1"), Some(true));
    assert!(
        test_support::bounds(cx, "launcher-host-option-2").origin.y
            < test_support::bounds(cx, "launcher-host-option-1").origin.y
    );
    assert_eq!(draft(cx).host, Some(2), "browsing has kept the old host");
    keys(cx, "enter");
    assert!(
        draft(cx).host_chosen,
        "Enter explicitly picked the highlighted host"
    );
    assert_eq!(draft(cx).host, Some(1));
    assert!(!has_node(cx, "launcher-host-list"));
}

/// End includes the new-environment choices. Home and Up reach and stay on the first host, and Space takes the
/// highlighted host without involving the group headings.
#[gpui::test]
fn home_end_up_and_space_in_the_host_list(cx: &mut TestAppContext) {
    let cx = host_picker_on(cx, "~");
    test_support::click(cx, "launcher-host");
    assert!(host_focused(cx), "the premise: the button has focus");
    keys(cx, "end");
    assert_eq!(
        selected_state(cx, "launcher-host-option-New sandbox"),
        Some(true),
        "End: the last environment on offer"
    );
    keys(cx, "home");
    assert_eq!(
        selected_state(cx, "launcher-host-option-1"),
        Some(true),
        "Home: the first host"
    );
    keys(cx, "up");
    assert_eq!(
        selected_state(cx, "launcher-host-option-1"),
        Some(true),
        "Up stops at the first host"
    );
    keys(cx, "down space");
    assert_eq!(
        draft(cx).host,
        Some(2),
        "Space picked the highlighted host2"
    );
    assert!(!has_node(cx, "launcher-host-list"));
}

// ---- The Command tab's declared agent type -----------------------------------------------------------------------------

/// Custom supplies Yes without overwriting an explicit No. Both the question and its
/// disabled answer need to explain the lock until the user changes the declaration.
#[gpui::test]
fn a_custom_command_explains_the_yolo_lock_and_keeps_the_users_answer(cx: &mut TestAppContext) {
    use gpui::Toggled;

    let reason = "Custom agents always count as YOLO.";
    let no = "launcher-yolo-No";
    let yes = "launcher-yolo-Yes (YOLO)";
    let (_helm, cx) = launcher_on(cx, super::launch_tests::command_draft());
    cx.simulate_accessibility_activation();
    test_support::redraw(cx);
    let description = |cx: &mut VisualTestContext, id: &str| {
        test_support::accessibility_tree(cx)
            .into_iter()
            .find(|node| node["element_id"] == id)
            .unwrap_or_else(|| panic!("missing {id}"))["aria"]["description"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let question = description(cx, "launcher-yolo");
    let answer = description(cx, no);
    let affirmative = description(cx, yes);
    assert!(affirmative.contains("skips approval prompts"));
    assert!(question.contains("trusts your answer"));
    assert!(answer.contains("keeps safety checks"));
    for (choice, agent) in [("c o d", Some(LaunchHarness::Codex)), ("n", None)] {
        assert_eq!(toggled(cx, no), Some(Toggled::True));
        click_in_body(cx, "launcher-command-agent");
        keys(cx, "c u s");
        keys(cx, "enter");
        assert_eq!(draft(cx).command.agent, Some(LaunchHarness::Custom));
        assert_eq!(toggled(cx, yes), Some(Toggled::True));
        assert_eq!(test_support::label(cx, reason).as_deref(), Some(reason));
        assert_eq!(description(cx, "launcher-yolo"), reason);
        assert_eq!(description(cx, no), reason);
        assert_eq!(description(cx, yes), reason);
        assert!(
            test_support::frame(cx)
                .iter()
                .any(|node| { node.element_id.as_deref() == Some(no) && node.disabled })
        );
        click_in_body(cx, no);
        assert_eq!(toggled(cx, yes), Some(Toggled::True));
        assert_eq!(draft(cx).command.yolo, Some(false));

        click_in_body(cx, "launcher-command-agent");
        keys(cx, choice);
        keys(cx, "enter");
        assert_eq!(draft(cx).command.agent, agent);
        assert!(!has_node(cx, reason));
        assert_eq!(description(cx, "launcher-yolo"), question);
        assert_eq!(description(cx, no), answer);
        assert_eq!(description(cx, yes), affirmative);
        assert_eq!(toggled(cx, no), Some(Toggled::True));
        assert!(
            test_support::frame(cx)
                .iter()
                .any(|node| { node.element_id.as_deref() == Some(no) && !node.disabled })
        );
    }
}

/// The Command tab's agent type says which agent the command runs, so Farhelm can track and resume it (R-FZ2CQ: the
/// optional declared agent type); declaring one offers the `{farhelm_args}` hint and Resume, and None takes them away
/// again. With None selected, the visible note must explain why Resume is missing. Leaving it on screen after
/// a declaration would contradict the Resume control beside it.
#[gpui::test]
fn declaring_the_commands_agent_type_offers_resume(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    test_support::click(cx, "launcher-tabs-Command");
    assert!(
        drawn(cx, "launcher-command-agent-row"),
        "the agent type is offered"
    );
    assert!(
        !drawn(cx, "launcher-resume"),
        "the premise: no Resume without an agent type"
    );
    let note = "With no agent type, Farhelm won't track";
    assert!(painted(cx, note));
    test_support::click(cx, "launcher-command-agent");
    test_support::click(cx, "launcher-command-agent-option-Codex");
    assert_eq!(draft(cx).command.agent, Some(LaunchHarness::Codex));
    assert!(
        drawn(cx, "launcher-resume"),
        "Resume is offered for a declared agent"
    );
    assert!(!painted(cx, note));
    assert!(
        painted(cx, "Put {farhelm_args}"),
        "and the farhelm_args hint"
    );
    test_support::click(cx, "launcher-command-agent");
    test_support::click(cx, "launcher-command-agent-option-none");
    assert_eq!(draft(cx).command.agent, None);
    assert!(!drawn(cx, "launcher-resume"), "and goes with None");
    assert!(painted(cx, note));
}

/// A wrapper needn't name the agent or its flags. Show Claude's tracking caveat alongside the placeholder help
/// based on the declared agent alone, and drop just the caveat when the same command declares Codex instead.
#[gpui::test]
fn the_settings_hint_follows_the_declared_agent(cx: &mut TestAppContext) {
    let mut launch = super::launch_tests::command_draft();
    launch.edit_command("run {farhelm_args}".into());
    launch.choose_command_agent(Some(LaunchHarness::Claude));
    let (_helm, cx) = launcher_on(cx, launch);
    assert_eq!(draft(cx).command.agent, Some(LaunchHarness::Claude));
    let hint = crate::harness::command_hint(LaunchHarness::Claude).unwrap();
    assert_eq!(test_support::label(cx, hint).as_deref(), Some(hint));
    assert!(painted(cx, "Put {farhelm_args}"));
    assert!(painted(cx, "--settings"));

    test_support::click(cx, "launcher-command-agent");
    test_support::click(cx, "launcher-command-agent-option-Codex");
    assert_eq!(draft(cx).command.agent, Some(LaunchHarness::Codex));
    assert!(painted(cx, "Put {farhelm_args}"));
    assert!(!painted(cx, "--settings"));
}

/// The Command tab's agent type lists exactly the built-in types a command may declare: every other agent, and
/// neither the shells nor a directly integrated agent such as Antigravity (Farhelm) (R-NTGC2). Why this matters:
/// create refuses an undeclarable type, so offering one in the list would only lead to a refusal after Launch.
#[gpui::test]
fn the_commands_agent_type_offers_only_declarable_types(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    test_support::click(cx, "launcher-tabs-Command");
    test_support::click(cx, "launcher-command-agent");
    assert!(
        has_node(cx, "launcher-command-agent-option-none"),
        "the premise: the list is open"
    );
    assert!(
        LaunchHarness::BUILT_INS
            .iter()
            .any(|harness| !harness.is_shell() && !harness.declarable_by_command()),
        "the premise: some agent type is not declarable"
    );
    for &harness in LaunchHarness::BUILT_INS {
        let option = format!(
            "launcher-command-agent-option-{}",
            super::draft::harness_label(harness)
        );
        assert_eq!(
            has_node(cx, &option),
            harness.declarable_by_command(),
            "{harness:?}"
        );
    }
}

/// Enter on the closed agent type select or on the Resume checkbox presses Launch with the values shown, changing
/// neither (the old spec "launcher value-control Enter keeps the shown choices"; R-YPHS5: Enter on the closed pickers
/// and checkboxes "launches with the values shown"). Specified with no host chosen, so each press is refused and says
/// so: Enter on the select after choosing Codex shows the refusal and keeps Codex; after an edit takes the refusal
/// away, Enter on the focused Resume checkbox shows it again and leaves Resume as it was.
#[gpui::test]
fn enter_on_the_commands_agent_type_and_resume_presses_launch(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_on(cx, LaunchDraft::new(None, "~".into(), None));
    test_support::click(cx, "launcher-tabs-Command");
    test_support::click(cx, "launcher-command-agent");
    test_support::click(cx, "launcher-command-agent-option-Codex");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("launcher-command-agent"),
        "the premise: the closed select holds focus"
    );
    assert_eq!(shown_refusal(cx), None, "the premise: nothing said yet");
    keys(cx, "enter");
    assert!(
        shown_refusal(cx).is_some(),
        "Enter on the select pressed Launch"
    );
    assert_eq!(
        draft(cx).command.agent,
        Some(LaunchHarness::Codex),
        "and kept the shown agent"
    );
    // Two clicks leave Resume as it was but count as edits, which take the refusal away.
    test_support::click(cx, "launcher-resume");
    test_support::click(cx, "launcher-resume");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("launcher-resume"),
        "the premise: Resume holds focus"
    );
    assert_eq!(
        shown_refusal(cx),
        None,
        "the premise: the edits took the refusal away"
    );
    let resume = draft(cx).command.resume_on;
    keys(cx, "enter");
    assert!(
        shown_refusal(cx).is_some(),
        "Enter on Resume pressed Launch"
    );
    assert_eq!(
        draft(cx).command.resume_on,
        resume,
        "and left Resume as it was"
    );
}

/// Whether the quick-launch sequence's pill in its launcher form ("Apply sequence:") is drawn: the sign a sequence was
/// armed from the launcher.
fn sequence_armed(cx: &mut VisualTestContext) -> bool {
    crate::session_list::tests::painted(&test_support::frame(cx))
        .iter()
        .any(|line| line.contains("Apply sequence:"))
}

/// R-NJ651: "in the launcher's own text fields the prefix starts a sequence only when no text is selected"; with a
/// selection it keeps Cut, while every other text field keeps the chord
/// (`templates::armed_tests::a_text_field_keeps_the_prefix`). The user composes a launch in these fields, so a prefix a
/// field swallowed would leave sequences out of reach there. Specified: with New open on `~`, `abc` typed in the search
/// box, where focus starts, and nothing selected there, the prefix arms the launcher's form of the sequence and leaves
/// the query `abc`; Escape ends it. With focus moved to the folder field, the prefix arms the sequence again and leaves
/// the folder `~`, focus still in the field; Escape ends it; Select All selects the whole folder, and then the prefix
/// arms nothing, and leaves `~` on Linux (GPUI Kit binds that chord to nothing) or cuts it on a Mac (Cmd+X is Cut
/// there).
#[gpui::test]
fn the_prefix_in_a_launcher_field_begins_a_sequence_only_with_nothing_selected(
    cx: &mut TestAppContext,
) {
    let (_helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    cx.simulate_input("abc");
    settle(cx);
    let query = |cx: &mut VisualTestContext| {
        read(cx, |launcher, _, cx| launcher.search.text(cx).to_string())
    };
    assert_eq!(
        query(cx),
        "abc",
        "the premise: the search box, where focus starts, holds the query"
    );
    assert!(
        read(cx, |launcher, _, cx| launcher.search.selection_empty(cx)),
        "the premise: nothing is selected in it"
    );
    keys(cx, crate::actions::SEQUENCE_PREFIX_CHORD);
    assert!(
        sequence_armed(cx),
        "the prefix in the search box armed a sequence"
    );
    assert_eq!(query(cx), "abc", "and left the query");
    keys(cx, "escape");
    assert!(!sequence_armed(cx), "the premise: Escape ended it");

    click_in_body(cx, "launcher-folder");
    assert!(
        focused(cx, Field::Folder),
        "the premise: the folder field holds focus"
    );
    keys(cx, crate::actions::SEQUENCE_PREFIX_CHORD);
    assert!(sequence_armed(cx), "the prefix armed a sequence");
    assert_eq!(
        draft(cx).folder.value(),
        "~",
        "the field's text is unchanged"
    );
    assert!(focused(cx, Field::Folder), "focus stayed in the field");
    keys(cx, "escape");
    assert!(!sequence_armed(cx), "the premise: Escape ended it");

    crate::test_support::select_all_text(cx);
    assert!(
        read(cx, |launcher, _, cx| !launcher.folder.selection_empty(cx)),
        "the premise: Select All selected the folder"
    );
    keys(cx, crate::actions::SEQUENCE_PREFIX_CHORD);
    assert!(
        !sequence_armed(cx),
        "with a selection the prefix armed nothing"
    );
    let kept = if cfg!(target_os = "macos") { "" } else { "~" };
    assert_eq!(
        draft(cx).folder.value(),
        kept,
        "and the field kept its chord"
    );
}

/// A dead key's accent must not stay in a launcher field once the sequence begun there has taken the letter that
/// finishes it. On Linux the system marks the accent in the focused field, then sends the finished letter as an
/// ordinary key, which the sequence takes. The field kept the accent, and it became part of the query or folder once
/// focus moved on. Specified, with `abc` in the search box and a sequence armed there: after a dead acute the field
/// holds `abc` and no composition, the letter `á` goes to the sequence, and Escape leaves `abc`, where typing carries
/// on. A Mac's input method finishes the accent in the field, so this is Linux's alone.
#[cfg(target_os = "linux")]
#[gpui::test]
fn a_dead_key_in_a_sequence_leaves_no_accent_in_a_launcher_field(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    cx.simulate_input("abc");
    settle(cx);
    let search = read(cx, |launcher, _, _| launcher.search.clone());
    keys(cx, crate::actions::SEQUENCE_PREFIX_CHORD);
    assert!(
        sequence_armed(cx),
        "the premise: the prefix armed a sequence"
    );

    cx.update(|window, cx| search.compose_for_test(Some("´"), window, cx));
    assert!(
        cx.update(|window, cx| search.is_composing(window, cx)),
        "the premise: the accent is marked in the search box"
    );
    // Raw events: `keys` would give the dead key typed text, and it types nothing on a real keyboard.
    let press = |key: &str, key_char: Option<&str>| gpui::KeyDownEvent {
        native_key: None,
        keystroke: gpui::Keystroke {
            key: key.into(),
            key_char: key_char.map(Into::into),
            ..Default::default()
        },
        is_held: false,
        prefer_character_input: false,
    };
    cx.simulate_event(press("dead_acute", None));
    settle(cx);
    assert!(
        !cx.update(|_, cx| search.holds_marked_text(cx)),
        "the field is no longer composing"
    );
    assert_eq!(cx.update(|_, cx| search.text(cx).to_string()), "abc");

    cx.simulate_event(press("a", Some("á")));
    settle(cx);
    assert!(
        crate::session_list::tests::painted(&test_support::frame(cx))
            .iter()
            .any(|line| line.contains('á')),
        "the sequence took the letter"
    );
    keys(cx, "escape");
    assert!(!sequence_armed(cx), "Escape ended the sequence");
    cx.simulate_input("d");
    settle(cx);
    assert_eq!(cx.update(|_, cx| search.text(cx).to_string()), "abcd");
}

// ---- Font roles, with the real text system ---------------------------------------------------------------------------

/// Run `test` on a test app whose text system is the real one, knowing only the bundled fonts, with the checks and the
/// teardown `#[gpui::test]` and `gpui::run_test` give the app they make: the entity leak check once the tasks are
/// drained, and the scheduler's end-of-test check. The launcher's font tests and the direct-agent prompt's wrapping
/// test need real glyph widths along with the test app's simulated typing and per-step checks.
pub(crate) fn with_real_text_system(test: impl FnOnce(&mut TestAppContext)) {
    with_text_system(
        std::sync::Arc::new(gpui_wgpu::CosmicTextSystem::new_without_system_fonts(
            crate::assets::UI_FONT,
        )),
        test,
    );
}

/// [`with_real_text_system`] on a text system of the caller's, such as the real one with something watching it.
pub(crate) fn with_text_system(
    text_system: std::sync::Arc<dyn gpui::PlatformTextSystem>,
    test: impl FnOnce(&mut TestAppContext),
) {
    let dispatcher = gpui::TestDispatcher::new(0);
    let scheduler = dispatcher.scheduler().clone();
    let mut cx = TestAppContext::build_with_text_system(dispatcher.clone(), None, text_system);
    // Held until the tasks are drained, as the macro holds it: dropping it runs the leak detector.
    let entity_refcounts = cx.app.borrow().ref_counts_drop_handle();
    test(&mut cx);
    cx.run_until_parked();
    cx.update(|cx| {
        cx.background_executor().forbid_parking();
        cx.quit();
    });
    cx.run_until_parked();
    drop(cx);
    dispatcher.drain_tasks();
    drop(dispatcher);
    drop(entity_refcounts);
    scheduler.end_test();
}

/// Shape `text` at the specified size so the measurement can distinguish the two bundled faces.
fn face_width(cx: &mut VisualTestContext, text: &str, size: gpui::Pixels, mono: bool) -> f32 {
    let family = if mono {
        crate::assets::TERMINAL_FONT
    } else {
        crate::assets::UI_FONT
    };
    let run = gpui::TextStyle {
        font_family: family.into(),
        ..gpui::TextStyle::default()
    }
    .to_run(text.len());
    cx.update(|window, _| {
        let line = window
            .text_system()
            .shape_line(text.to_owned().into(), size, &[run], None);
        f32::from(line.width)
    })
}

/// The old `interface-fonts.spec.ts` case "interface and technical values load their own bundled font roles", its
/// launcher half: the old launcher drew the Folder and Agent command fields in the monospace face, as technical
/// values, the search box in the interface face, and its "Use this path" and "Browse this path" rows with their words
/// in the interface face and the path in the monospace face. Only the real text system can tell the faces apart. The
/// draft is on the Command tab, which shows the Folder field and the search box as the Agent tab does, so one launcher
/// shows every field. Specified, with the real text system, on New's Command tab with the folder `/iiiiiiii` and the
/// agent command `iiiiiiii`, and `/iiiiiiii` typed into the search box, where focus starts: the Folder field, the Agent
/// command field, the search box and the two rows each paint one line holding their text (a row's sentence isolates
/// aside), as wide as its parts drawn in their faces at each control's text size, within half a pixel. Field values use the
/// monospace face, the query in the interface face, and each row's words in the interface face followed by the path in
/// the monospace face. The premise, per case: every other choice of face for the line's parts draws it at least a pixel
/// wider or narrower.
#[test]
fn the_launchers_paths_and_command_are_monospace_beside_words_in_the_interface_face() {
    const PATH: &str = "/iiiiiiii";
    const COMMAND: &str = "iiiiiiii";
    with_real_text_system(|cx| {
        let mut start = LaunchDraft::new(Some(1), PATH.into(), None);
        start.choose_tab(Tab::Command);
        start.edit_command(COMMAND.into());
        let (_helm, cx) = launcher_on(cx, start);
        assert!(
            search_focused(cx),
            "the premise: focus starts in the search box"
        );
        cx.simulate_input(PATH);
        settle(cx);
        let nodes = test_support::frame(cx);
        // A search row is found by its accessible name, its words and the path, since its id is its place in the list.
        let row = |words: &str| -> String {
            let label = format!("{words}{PATH}");
            nodes
                .iter()
                .find(|node| node.label.as_deref() == Some(label.as_str()))
                .and_then(|node| node.element_id.as_deref())
                .unwrap_or_else(|| panic!("a search row named {label:?} was drawn"))
                .to_owned()
        };
        // Each case: what is measured, the id it is drawn under, and its parts, each with whether it is monospace.
        type Case = (&'static str, String, &'static [(&'static str, bool)]);
        let cases: [Case; 5] = [
            (
                "the Folder field",
                "launcher-folder".into(),
                &[(PATH, true)],
            ),
            (
                "the Agent command field",
                "launcher-command".into(),
                &[(COMMAND, true)],
            ),
            ("the search box", "launcher-search".into(), &[(PATH, false)]),
            (
                "the Use this path row",
                row("Use this path: "),
                &[("Use this path: ", false), (PATH, true)],
            ),
            (
                "the Browse this path row",
                row("Browse this path: "),
                &[("Browse this path: ", false), (PATH, true)],
            ),
        ];
        // A line's text as the user sees it: a sentence draws a host value inside Unicode isolates (`host_text`),
        // which draw as nothing.
        let shown = |line: &gpui::DriverText| -> String {
            line.text
                .chars()
                .filter(|c| !('\u{2066}'..='\u{2069}').contains(c))
                .collect()
        };
        for (case, id, parts) in cases {
            let size = if id == "launcher-search" {
                px(14.5)
            } else {
                crate::theme::metrics::TEXT_MD
            };
            let text: String = parts.iter().map(|(part, _)| *part).collect();
            let lines = crate::session_list::host_rail::tests::texts_within(&nodes, &id);
            let matching: Vec<_> = lines.iter().filter(|&line| shown(line) == text).collect();
            let [line] = &matching[..] else {
                let painted: Vec<_> = lines.iter().map(|line| &line.text).collect();
                panic!("{case} paints {text:?} on one line; it painted {painted:?}");
            };
            // The line's width for every choice of face for its parts, the specified choice first: bit `n` of `flips`
            // puts part `n` in the other face.
            let mut choices = Vec::new();
            for flips in 0..1u32 << parts.len() {
                let mut total = 0.;
                for (n, (part, mono)) in parts.iter().enumerate() {
                    total += face_width(cx, part, size, *mono != ((flips >> n) & 1 == 1));
                }
                choices.push(total);
            }
            let (specified, others) = (choices[0], &choices[1..]);
            assert!(
                others.iter().all(|other| (other - specified).abs() >= 1.),
                "premise: other faces draw {case} apart from {specified}: {others:?}"
            );
            let drawn = f32::from(line.bounds.size.width);
            assert!(
                (drawn - specified).abs() < 0.5,
                "{case} is {drawn} wide; its specified faces draw it {specified}, the others {others:?}"
            );
        }
    });
}

/// The node a fresh frame drew as `id`, for checks of where it sits and what it reports.
pub(super) fn node_of(cx: &mut VisualTestContext, id: &str) -> Option<gpui::DriverNode> {
    test_support::frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(id))
}

/// Every string a fresh frame painted under the element drawn as `id` (itself included), in paint order. A badge drawn
/// beside an element's words shows up here as its own text.
pub(super) fn painted_under(cx: &mut VisualTestContext, id: &str) -> Vec<String> {
    texts_under(cx, id)
        .into_iter()
        .map(|text| text.text.to_string())
        .collect()
}

/// Whether the element drawn as `id` paints the Experimental badge's word whole: the exact word, so not cut to an
/// ellipsis, and not clipped ([`painted_whole`]).
pub(super) fn shows_badge(cx: &mut VisualTestContext, id: &str) -> bool {
    texts_under(cx, id)
        .iter()
        .any(|text| text.text.as_ref() == super::words::EXPERIMENTAL_BADGE && painted_whole(text))
}

/// Whether the element drawn as `id` paints a text line holding `words` whole. A badge must never stand beside an
/// agent name the row cut away, so the badge tests also check the name this way. A line cut to an ellipsis no longer
/// holds the words it lost, and a clipped one fails [`painted_whole`].
pub(crate) fn paints_words_whole(cx: &mut VisualTestContext, id: &str, words: &str) -> bool {
    texts_under(cx, id)
        .iter()
        .any(|text| text.text.contains(words) && painted_whole(text))
}

/// Whether a painted text line shows all of itself: its visible bounds as large as its bounds, so no row too narrow
/// for it clipped it. A line clipped away entirely would still be in the driver's list, which is why the bounds are
/// compared. The two sizes come out of separate float sums (79.19999 against 79.20001 was observed), so they are
/// compared to half a pixel.
fn painted_whole(text: &gpui::DriverText) -> bool {
    let whole =
        |visible: gpui::Pixels, drawn: gpui::Pixels| visible.as_f32() >= drawn.as_f32() - 0.5;
    whole(text.visible_bounds.size.width, text.bounds.size.width)
        && whole(text.visible_bounds.size.height, text.bounds.size.height)
}

/// Every text line a fresh frame painted under the element drawn as `id` (itself included), in paint order.
pub(super) fn texts_under(cx: &mut VisualTestContext, id: &str) -> Vec<gpui::DriverText> {
    let nodes = test_support::frame(cx);
    let Some(root) = nodes
        .iter()
        .position(|node| node.element_id.as_deref() == Some(id))
    else {
        return Vec::new();
    };
    let under = |mut index: usize| loop {
        if index == root {
            return true;
        }
        match nodes[index].parent {
            Some(parent) => index = parent,
            None => return false,
        }
    };
    (0..nodes.len())
        .filter(|&index| under(index))
        .flat_map(|index| nodes[index].texts.iter().cloned())
        .collect()
}

/// An experimental integration is marked where it is chosen (R-X7A0R, R-QXVGM): its chip carries the amber
/// Experimental badge from the start, and choosing it puts the amber callout right under the agent choices, before the
/// model and prompt, rather than as a quiet line under the prompt that a user had already scrolled past. Why this
/// matters: the TODO this answers is that nothing in the launcher made Antigravity (Farhelm)'s experimental state
/// obvious when choosing it; a badge or callout that dropped out, moved below the prompt, or turned into an alert or a
/// Tab stop would undo that or break R-E3V4R's Tab path.
///
/// Specified, on New: the Antigravity (Farhelm) chip is named "Antigravity (Farhelm) · Experimental" and paints the
/// badge's word, while the Antigravity chip is named and painted plainly; no callout is drawn before an agent is
/// chosen. After a click on the Antigravity (Farhelm) chip, `launcher-experimental-note` is drawn as a note (never an
/// alert), named by the callout's words, which name no agent; it is not focusable; it sits below the chip and above the
/// model field and the prompt row. The note beside the prompt's label says that the prompt is sent once as the first
/// message to Antigravity (Farhelm), on screen and in its accessible name (R-W7G0Z), without putting "'s" after a name
/// that ends with a parenthesis. Choosing Antigravity takes the callout away, and the Antigravity (Farhelm) chip's
/// hover help ends with the sentence that explains its badge.
#[gpui::test]
fn an_experimental_agent_is_badged_and_warned_right_under_the_agent_choices(
    cx: &mut TestAppContext,
) {
    let note = super::words::EXPERIMENTAL_NOTE;
    let acp = "launcher-harness-Antigravity (Farhelm)";
    let (mut helm, cx) = launcher_on(cx, LaunchDraft::new(Some(1), "~".into(), None));
    answer_catalog(
        &mut helm,
        cx,
        Some(serde_json::json!([
            {"id":"gemini-4-neon", "family":"neon", "harness":"antigravity", "efforts":["low", "high"]},
        ])),
    );
    assert_eq!(
        name_of(cx, acp).as_deref(),
        Some("Antigravity (Farhelm) · Experimental")
    );
    assert!(
        shows_badge(cx, acp),
        "the chip paints its badge: {:?}",
        painted_under(cx, acp)
    );
    assert_eq!(
        name_of(cx, "launcher-harness-Antigravity").as_deref(),
        Some("Antigravity")
    );
    assert!(
        !painted_under(cx, "launcher-harness-Antigravity")
            .iter()
            .any(|text| text.contains("Experimental")),
        "the terminal-mode chip carries no badge"
    );
    assert!(
        !has_node(cx, "launcher-experimental-note"),
        "no callout before an experimental agent is chosen"
    );

    test_support::click(cx, acp);
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::AntigravityAcp));
    let callout = node_of(cx, "launcher-experimental-note").expect("the callout is drawn");
    assert_eq!(callout.role, Some(Role::Note), "a note, not an alert");
    assert_eq!(callout.label.as_deref(), Some(note));
    assert!(
        !note.contains("Antigravity"),
        "the words name no agent (R-48XTJ)"
    );
    assert!(!callout.flags.focusable, "the callout takes no Tab stop");
    let chip = node_of(cx, acp).expect("the chip is drawn").bounds;
    let model = node_of(cx, "launcher-model")
        .expect("the model field is drawn")
        .bounds;
    let prompt = node_of(cx, "launcher-prompt-row")
        .expect("the prompt row is drawn")
        .bounds;
    assert!(
        callout.bounds.top() >= chip.bottom(),
        "the callout is below the chips: {callout:?} {chip:?}",
        callout = callout.bounds
    );
    assert!(
        callout.bounds.bottom() <= model.top() && callout.bounds.bottom() <= prompt.top(),
        "the callout is above the model and the prompt: {:?} {model:?} {prompt:?}",
        callout.bounds
    );
    // The note's element id is its own words, so finding the node by them also proves which words it carries.
    let prompt_note = "sent once as the first message to Antigravity (Farhelm)";
    assert_eq!(name_of(cx, prompt_note).as_deref(), Some(prompt_note));
    assert!(
        painted_under(cx, prompt_note)
            .iter()
            .any(|text| text.contains(prompt_note)),
        "the note is painted: {:?}",
        painted_under(cx, prompt_note)
    );

    test_support::click(cx, "launcher-harness-Antigravity");
    assert!(
        !has_node(cx, "launcher-experimental-note"),
        "a terminal-mode agent draws no callout"
    );
    assert_eq!(
        super::recents_view_tests::recent_help(cx, acp),
        Some(format!(
            "Use Antigravity (Farhelm) for the session. {}",
            super::words::EXPERIMENTAL_HINT
        )),
        "the chip's hover help explains the badge (R-4J7VJ)"
    );
}

/// With an experimental integration chosen and the model list showing every agent's models, each row names its agent
/// as the chosen experimental one, so it carries the amber badge after that name, says so in its accessible name and
/// explains it on hover (R-X7A0R, R-4J7VJ). Why this matters: the model list is the one launcher list that spells the
/// experimental agent's name on rows of its own, and a row there without the badge would contradict the chip right
/// above it.
///
/// Specified: with Antigravity (Farhelm) chosen and a catalog offering the Antigravity model `gemini-4-neon`, opening
/// the model list and choosing "Show every harness's models" draws the row
/// `launcher-model-option-Antigravity (Farhelm)-gemini-4-neon`, named "gemini-4-neon · Antigravity (Farhelm) ·
/// Experimental" (the agent's name, which ends with a parenthesis, is not put inside another pair), painting the whole
/// badge, and with hover help that ends with the sentence explaining it.
#[gpui::test]
fn an_experimental_agents_model_list_rows_are_badged(cx: &mut TestAppContext) {
    let mut launch = LaunchDraft::new(Some(1), "~".into(), None);
    launch.choose_harness(LaunchHarness::AntigravityAcp, None, None);
    let (mut helm, cx) = launcher_on(cx, launch);
    answer_catalog(
        &mut helm,
        cx,
        Some(serde_json::json!([
            {"id": "gemini-4-neon", "family": "neon", "harness": "antigravity", "efforts": ["low", "high"]},
        ])),
    );
    click_in_body(cx, "launcher-model");
    test_support::click(cx, "launcher-model-show-all");
    let row = "launcher-model-option-Antigravity (Farhelm)-gemini-4-neon";
    assert_eq!(
        name_of(cx, row).as_deref(),
        Some("gemini-4-neon · Antigravity (Farhelm) · Experimental"),
        "the row names its agent and the badge"
    );
    assert!(
        shows_badge(cx, row),
        "the row paints its whole badge: {:?}",
        painted_under(cx, row)
    );
    let help = super::recents_view_tests::recent_help(cx, row);
    assert!(
        help.as_deref()
            .is_some_and(|help| help.ends_with(super::words::EXPERIMENTAL_HINT)),
        "the row's hover help explains the badge: {help:?}"
    );
}

/// Why this matters: the messages below the footer sit in a region of bounded height, so a long failure ends out of
/// view. Without a control in it nothing took focus there, and only a pointer could show the rest of the reason
/// (R-A06TZ).
///
/// Specified, in the smallest window: a launch refused with a reason of 1,024 characters brings the launcher back with
/// the end of the reason cut off. Tab from Launch, the last footer action, reaches a region named "Launch messages"
/// (R-E3V4R); End brings the end of the reason into view, and Home its beginning.
#[gpui::test]
fn a_long_launch_failure_can_be_read_from_the_keyboard(cx: &mut TestAppContext) {
    let (mut helm, cx, create) =
        super::launch_tests::launched_with(cx, super::launch_tests::command_draft());
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    let reason: String = "The folder could not be prepared. "
        .chars()
        .cycle()
        .take(1024)
        .collect();
    helm.reply(create.id, 409, Some(serde_json::json!(reason)));
    settle(cx);
    let shown = |cx: &mut VisualTestContext| {
        let nodes = test_support::frame(cx);
        let node = nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some("launcher-refusal"))
            .expect("the refusal is drawn");
        (
            node.visible_bounds.top() <= node.bounds.top(),
            node.visible_bounds.bottom() >= node.bounds.bottom(),
        )
    };
    assert_eq!(shown(cx), (true, false), "the premise: its end is cut off");

    for _ in 0..60 {
        if focused_id(cx).as_deref() == Some("launcher-launch") {
            break;
        }
        keys(cx, "tab");
    }
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("launcher-launch"),
        "the premise: Tab reaches Launch"
    );
    keys(cx, "tab");
    let stop = test_support::frame(cx)
        .into_iter()
        .find(|node| node.flags.focused)
        .map(|node| (node.role, node.label));
    assert_eq!(
        stop,
        Some((Some(Role::Region), Some("Launch messages".into())))
    );
    keys(cx, "end");
    assert_eq!(shown(cx), (false, true), "End shows the end");
    keys(cx, "home");
    assert_eq!(shown(cx), (true, false), "Home shows the beginning");
}

/// Every one of these fields used to risk losing its edit history when the launcher wrote the escaped
/// spelling back into the input. Replace a selection after typing, undo both edits, then redo them and
/// check what would actually reach the host. Only the conversation selector rejects the hidden character.
#[gpui::test]
fn a_spelled_paste_is_one_edit_in_each_launcher_field(cx: &mut TestAppContext) {
    struct Case {
        id: &'static str,
        field: fn(&Launcher) -> &TextInputState,
        sent: &'static str,
    }
    for Case { id, field, sent } in [
        Case {
            id: "launcher-command",
            field: |l| &l.command,
            sent: "/command/command",
        },
        Case {
            id: "launcher-resume-command",
            field: |l| &l.resume,
            sent: "/command/resume",
        },
        Case {
            id: "launcher-flags",
            field: |l| &l.flags,
            sent: "/launch/permission_flags/0",
        },
        Case {
            id: "launcher-folder",
            field: |l| &l.folder,
            sent: "/cwd",
        },
        Case {
            id: "launcher-name",
            field: |l| &l.name,
            sent: "/title",
        },
        Case {
            id: "launcher-conversation",
            field: |l| &l.conversation,
            sent: "",
        },
        Case {
            id: "launcher-prompt",
            field: |l| &l.prompt,
            sent: "/prompt",
        },
        Case {
            id: "launcher-wrapper",
            field: |l| &l.wrapper,
            sent: "/launch/wrapper_prefix/0",
        },
    ] {
        let mut app = cx.new_app();
        let mut start = LaunchDraft::new(Some(1), "/src".into(), None);
        if sent.starts_with("/command/") {
            start.choose_tab(Tab::Command);
            start.choose_command_agent(Some(LaunchHarness::Codex));
            start.choose_command_yolo(false);
            start.edit_command("run {farhelm_args} a".into());
            start.choose_command_resume(true);
            start.edit_command_resume("run {conversation} {farhelm_args} a".into());
        } else {
            start.choose_harness(LaunchHarness::Codex, None, None);
            if id == "launcher-flags" {
                start.agent.permissions = Some(LaunchPermission::Custom);
                start.agent.permission_flags = "--flag".into();
            }
        }
        let (mut helm, cx) = launcher_on(&mut app, start);
        if matches!(id, "launcher-wrapper" | "launcher-conversation") {
            click_in_body(cx, "launcher-more-options");
        }
        click_in_body(cx, id);
        let shown = |cx: &mut VisualTestContext| {
            read(cx, |l, window, cx| {
                let input = field(l);
                assert!(input.focus_handle(cx).is_focused(window), "{id}");
                input.text(cx).to_string()
            })
        };
        let before = shown(cx);
        keys(cx, "end");
        cx.simulate_input("ax");
        settle(cx);
        keys(cx, "shift-left");
        let typed = format!("{before}ax");
        assert_eq!(shown(cx), typed, "{id}");
        assert_eq!(
            read(cx, |l, _, cx| field(l).selected_range(cx)),
            typed.len() - 1..typed.len(),
            "{id}"
        );

        paste(cx, "\u{200b}");
        let after = format!("{before}a<U+200B>");
        assert_eq!(shown(cx), after, "{id}");
        for (action, expected) in [
            (EditCommand::Undo, &typed),
            (EditCommand::Undo, &before),
            (EditCommand::Redo, &typed),
            (EditCommand::Redo, &after),
        ] {
            cx.update(|window, cx| window.dispatch_action(action.action(), cx));
            settle(cx);
            assert_eq!(shown(cx), *expected, "{id}");
        }
        let raw = format!("{before}a\u{200b}");
        if id == "launcher-conversation" {
            assert_eq!(draft(cx).conversation, raw);
            keys(cx, "enter");
            assert!(shown_refusal(cx).unwrap().contains("printable ASCII"));
            assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
        } else {
            let request = super::launch_tests::press(&mut helm, cx, "/api/sessions");
            let body = request.body.unwrap();
            assert_eq!(
                body.pointer(sent).and_then(|v| v.as_str()),
                Some(raw.as_str()),
                "{id}: {body}"
            );
        }
    }
}
