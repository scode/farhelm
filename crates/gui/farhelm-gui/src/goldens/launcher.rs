//! The real session launcher over a fake helm. Its drawing and focus come from the regular New entry point.

use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::launcher::{LaunchTemplate, TemplateFields};
use farhelm_proto::tensorlake::SshKeyStatus;
use farhelm_proto::ui_channel::{
    Availability, Collection, CollectionChanges, CollectionState, ContainerCheckView, HelmMarker,
    HostView, KeyedEntry, Preferences,
};
use farhelm_proto::{
    LaunchEffort, LaunchHarness, LaunchPermission, LaunchTarget, Place, RecipePlaceView,
};
use gpui::{
    App, AppContext as _, Entity, IntoElement as _, ParentElement as _, Styled as _, Window, div,
    point, px,
};
use serde_json::json;

use super::{SceneState, fleet, session_list_scene_preferring};
use crate::host_text::tests::painted_words;
use crate::launcher::draft::{DestinationKind, Tab};
use crate::launcher::entry;
use crate::launcher::environment_tests::{account, built_json, ready_key, recipe_json};
use crate::launcher::view_tests::fixture_hosts;
use crate::session_list::SessionList;
use crate::session_list::host_rail::tests::texts_within;
use crate::session_list::tests::{listing, preferences_state, session, within};
use crate::session_pane::header::CaretMenu;
use crate::test_support::{
    click_before_redraw, meta, recent_row, search_option, withdraw_presented_choice,
};

/// Show the temporary capsule with the launcher hidden and the fake's Resume still outstanding.
pub(super) fn launcher_wake_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    suspended_launcher_setup(state, window, cx, listing(&[], &[]), open_wake_launcher);
    state
        .after_capture
        .set(Some(super::session_list::disconnect_pending_launch));
}

/// Show a complete managed checkout on a suspended host before the press, while its allocation is still promised.
pub(super) fn launcher_waking_checkout_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    suspended_launcher_setup(state, window, cx, listing(&[], &[]), open_waking_checkout);
}

/// Show the immediate refusal a suspended-host shortcut returns for a deleted registration.
pub(super) fn launcher_deleted_quick_launch_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    suspended_launcher_setup(
        state,
        window,
        cx,
        listing(&[], &[]),
        prepare_deleted_shortcut,
    );
}

/// Show why the same suspended sandbox cannot allocate a checkout when its identity is missing.
pub(super) fn unverified_checkout_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    let hosts = crate::launcher::checkout_tests::unverified_checkout_hosts();
    setup_sandbox(
        state,
        window,
        cx,
        listing(&[], &[]),
        hosts,
        open_waking_checkout,
    );
}

/// Show a failed preview from the sandbox's fresh connection in the restored launcher.
pub(super) fn failed_checkout_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    state.keep.borrow_mut().push(Box::new(FailCheckoutPreview));
    suspended_launcher_setup(state, window, cx, listing(&[], &[]), open_waking_checkout);
}

/// The failure scene continues past the shared suspended-checkout form and actually presses Launch.
struct FailCheckoutPreview;

/// Capture Restart with after the registered sandbox refuses the launcher’s Resume request.
pub(super) fn launcher_restart_wake_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    let mut rows = listing(&["a"], &[session("a").host(12).cwd("/home/user/src/api")]);
    rows.entries[0].value["host_identity"] = json!("identity12");
    suspended_launcher_setup(state, window, cx, rows, open_restart);
}

/// The same pinned installation and registry for every launcher scene targeting the suspended sandbox.
fn suspended_launcher_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
    rows: CollectionState,
    open: super::AfterDrawn,
) {
    setup_sandbox(state, window, cx, rows, fixture_hosts(&[0, 11]), open);
}

/// Reuse the window and fake setup when only the recorded sandbox identity differs.
fn setup_sandbox(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
    rows: CollectionState,
    hosts: CollectionState,
    open: super::AfterDrawn,
) {
    use crate::session_list::tests::preferences;
    window.set_driver_enabled(true);
    crate::ticker::set_reduced_motion(true, cx);
    let (mut helm, handle, events) = FakeHelm::new();
    let connection = crate::session::start(handle, events, None, cx);
    helm.connect(vec![
        rows,
        preferences(&[], None),
        hosts,
        CollectionState {
            collection: Collection::CustomAgents,
            meta: meta(&[]),
            entries: Vec::new(),
        },
    ]);
    state.lists.borrow_mut().push(cx.new(SessionList::new));
    let mut keep = state.keep.borrow_mut();
    keep.push(Box::new(helm));
    keep.push(Box::new(connection));
    state.after.set(Some(open));
}

/// Refuse the real Resume, then wait for the launcher to announce its failure beside Restart.
fn refuse_wake(_: &Entity<SessionList>, state: &SceneState, window: &mut Window, _: &mut App) {
    let mut keep = state.keep.borrow_mut();
    let helm = keep
        .iter_mut()
        .find_map(|item| item.downcast_mut::<FakeHelm>())
        .unwrap();
    for command in helm.commands() {
        assert!(!command.path.ends_with("/restart"));
        let wake = command.path == "/api/hosts/12/resume";
        helm.reply(
            command.id,
            if wake { 409 } else { 200 },
            wake.then(|| json!("Sandbox is unavailable")),
        );
    }
    let nodes = window.driver_nodes();
    if !nodes
        .iter()
        .any(|node| node.element_id.as_deref() == Some("launcher-refusal"))
    {
        state.after.set(Some(refuse_wake));
        return;
    }
    let alert = within(nodes, "launcher-notices")
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some("launcher-refusal"))
        .unwrap();
    assert_eq!(alert.role, Some(gpui::Role::Alert));
    assert_eq!(
        alert.label.as_deref(),
        Some("Restart error. Resuming the host failed: Sandbox is unavailable")
    );
    let lines = texts_within(nodes, "launcher-wake-refusal");
    assert!(!lines.is_empty() && lines.iter().all(|line| line.visible_bounds == line.bounds));
}

/// The reason the late-failure scene's helm publishes for the container's failed start.
const LATE_WAKE_FAILURE: &str = "Podman could not inspect the container: ssh timed out";

/// Capture the launcher back with its draft after a stopped container's start failed past the helm's reply bound, the
/// one wake failure that reaches the launcher only through the helm's tagged outcome. A container rather than the
/// sandbox, so the picture pins the container's start wording too.
pub(super) fn launcher_late_wake_failure_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    let mut hosts = fixture_hosts(&[0, 11]);
    hosts.entries[1].value =
        serde_json::to_value(crate::launcher::wake_tests::stopped_container(None)).unwrap();
    setup_sandbox(
        state,
        window,
        cx,
        listing(&[], &[]),
        hosts,
        open_stopped_wake_launcher,
    );
}

/// Open New on the stopped container once the fake has published it, then press Launch to start its wake.
fn open_stopped_wake_launcher(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    use farhelm_proto::ui_channel::{HostStateView, HostView};
    let Some(store) = crate::session::current_store(cx) else {
        state.after.set(Some(open_stopped_wake_launcher));
        return;
    };
    let host = store
        .read(cx)
        .collections()
        .get::<HostView>(&HostView::key(12))
        .expect("the fixture lists its stopped container");
    assert!(matches!(host.state, HostStateView::Stopped { .. }));
    let mut draft = crate::launcher::launch_tests::command_draft();
    draft.choose_host(12, "~".into());
    draft.edit_folder("/home/user/work".into());
    let mark = crate::focus::Mark::take(cx);
    assert!(crate::launcher::view::open(draft, &mark, window, cx).is_some());
    state.after.set(Some(press_stopped_wake));
}

/// A driver node exists as soon as the form is drawn. Present the host phase before
/// mouse-down, as a real user must see it before a press can wake the host (R-MQ2SJ).
fn click_shown_wake(window: &mut Window, cx: &mut App) -> bool {
    window.simulate_next_frame(cx);
    click_control(window, cx, "launcher-launch")
}

/// Press Launch once the form offers it, as [`press_wake_launcher`] does, then go on to fail the wake.
fn press_stopped_wake(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    if click_shown_wake(window, cx) {
        assert!(crate::launcher::launch::waking(cx));
        state.after.set(Some(fail_wake_late));
    } else {
        state.after.set(Some(press_stopped_wake));
    }
}

/// Answer the container's start with the helm's 504 (it carries on), leave the host Stopped with no Starting hold,
/// and publish the start's failure under the wake's own request tag; then wait for the launcher's alert.
fn fail_wake_late(_: &Entity<SessionList>, state: &SceneState, window: &mut Window, _: &mut App) {
    use crate::launcher::wake_tests::{push_host, stopped_container};
    use farhelm_proto::ui_channel::{WakeOutcome, WakeResult};
    let mut keep = state.keep.borrow_mut();
    let helm = keep
        .iter_mut()
        .find_map(|item| item.downcast_mut::<FakeHelm>())
        .unwrap();
    for command in helm.commands() {
        assert_ne!(
            command.path, "/api/sessions",
            "a failed wake sends no create"
        );
        if command.path != "/api/hosts/12/resume" {
            helm.reply(command.id, 200, None);
            continue;
        }
        let request = command.body.as_ref().expect("a tagged Resume")["request"]
            .as_str()
            .expect("the launcher's request tag")
            .to_owned();
        helm.reply(command.id, 504, Some(json!("The resume carries on")));
        let mut host = stopped_container(None);
        host.wake_outcome = Some(WakeOutcome {
            request,
            outcome: WakeResult::Failed {
                reason: LATE_WAKE_FAILURE.into(),
            },
        });
        let stopped = host.state.clone();
        push_host(helm, &mut host, stopped);
    }
    let nodes = window.driver_nodes();
    if !nodes
        .iter()
        .any(|node| node.element_id.as_deref() == Some("launcher-refusal"))
    {
        state.after.set(Some(fail_wake_late));
        return;
    }
    let alert = within(nodes, "launcher-notices")
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some("launcher-refusal"))
        .unwrap();
    assert_eq!(alert.role, Some(gpui::Role::Alert));
    assert_eq!(
        alert.label.as_deref(),
        Some(format!("Not launched. Starting the host failed: {LATE_WAKE_FAILURE}").as_str())
    );
    let lines = texts_within(nodes, "launcher-wake-refusal");
    assert!(!lines.is_empty() && lines.iter().all(|line| line.visible_bounds == line.bounds));
}

/// Click only after the Restart button's source consent has been presented.
fn open_restart(_: &Entity<SessionList>, state: &SceneState, window: &mut Window, cx: &mut App) {
    use farhelm_proto::ui_channel::SessionRow;
    let Some(store) = crate::session::current_store(cx) else {
        state.after.set(Some(open_restart));
        return;
    };
    let row = store
        .read(cx)
        .collections()
        .get::<SessionRow>("a")
        .expect("the Restart fixture lists its source");
    let mut draft =
        crate::launcher::draft::LaunchDraft::restart_with("a", &row.info, Some(row.host)).unwrap();
    draft.choose_permissions(Some(LaunchPermission::Guarded));
    assert!(
        crate::launcher::view::open(draft, &crate::focus::Mark::take(cx), window, cx).is_some()
    );
    state.after.set(Some(|_, state, window, cx| {
        window.simulate_next_frame(cx);
        assert!(click_control(window, cx, "launcher-launch"));
        assert!(crate::launcher::launch::wake_owns_source("a", cx));
        state.after.set(Some(refuse_wake));
    }));
}

/// Use the same visible launcher press that hides the form and starts Resume.
fn open_wake_launcher(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(mut draft) = suspended_launch_draft(cx) else {
        state.after.set(Some(open_wake_launcher));
        return;
    };
    draft.edit_folder("/home/user/work".into());
    let mark = crate::focus::Mark::take(cx);
    assert!(crate::launcher::view::open(draft, &mark, window, cx).is_some());
    state.after.set(Some(press_wake_launcher));
}

/// Wait for the registry before drawing the allocation notice. No preview is issued while this host is suspended.
fn open_waking_checkout(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(mut draft) = suspended_launch_draft(cx) else {
        state.after.set(Some(open_waking_checkout));
        return;
    };
    draft.choose_repository(farhelm_proto::GithubRepo {
        owner: "acme".into(),
        name: "bar".into(),
    });
    let mark = crate::focus::Mark::take(cx);
    assert!(crate::launcher::view::open(draft, &mark, window, cx).is_some());
    if state
        .keep
        .borrow()
        .iter()
        .any(|scene| scene.is::<FailCheckoutPreview>())
    {
        state.after.set(Some(|_, state, window, cx| {
            assert!(click_shown_wake(window, cx));
            assert!(crate::launcher::launch::waking(cx));
            state.after.set(Some(fail_checkout_preview));
        }));
    }
}

/// A successful Resume leads to a refused preview. No create may escape while the launcher comes back.
fn fail_checkout_preview(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    _: &mut App,
) {
    use crate::hosts::tests::connected_with;
    use crate::launcher::wake_tests::push_host;
    use farhelm_proto::ui_channel::HostView;
    let mut keep = state.keep.borrow_mut();
    let helm = keep
        .iter_mut()
        .find_map(|item| item.downcast_mut::<FakeHelm>())
        .unwrap();
    const WHY: &str = "The checkout folder is unavailable";
    let mut host: HostView =
        serde_json::from_value(fixture_hosts(&[11]).entries.remove(0).value).unwrap();
    let fresh = host.incarnation + 1;
    for command in helm.commands() {
        match command.path.as_str() {
            "/api/hosts/12/resume" => {
                helm.reply(command.id, 200, None);
                let identity = host.identity.as_deref().expect("verified fixture host");
                let connection = connected_with("0.40.0", identity, 1);
                push_host(helm, &mut host, connection);
            }
            "/api/github-checkout-preview" => {
                let body = command.body.expect("checkout preview request");
                assert_eq!(body["host"], host.id);
                assert_eq!(body["expected_incarnation"], fresh);
                helm.reply(command.id, 409, Some(json!(WHY)));
            }
            "/api/sessions" => panic!("failed preview cannot send create"),
            _ => helm.reply(command.id, 200, None),
        }
    }
    let nodes = window.driver_nodes();
    let Some(alert) = nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some("launcher-refusal"))
    else {
        state.after.set(Some(fail_checkout_preview));
        return;
    };
    assert_eq!(alert.role, Some(gpui::Role::Alert));
    assert_eq!(
        alert.label.as_deref(),
        Some(format!("Not launched. {WHY}").as_str())
    );
    let lines = texts_within(nodes, "launcher-checkout-dropped");
    assert!(!lines.is_empty() && lines.iter().all(|line| line.visible_bounds == line.bounds));
}

/// A complete existing-host command draft, once the fake has published the chosen host's suspension.
fn suspended_launch_draft(cx: &App) -> Option<crate::launcher::draft::LaunchDraft> {
    use farhelm_proto::ui_channel::{HostStateView, HostView};
    let store = crate::session::current_store(cx)?;
    let host = store
        .read(cx)
        .collections()
        .get::<HostView>(&HostView::key(12))
        .expect("the fixture lists its suspended host");
    assert!(matches!(host.state, HostStateView::Suspended { .. }));
    let mut draft = crate::launcher::launch_tests::command_draft();
    draft.choose_host(12, "~".into());
    Some(draft)
}

/// The capture waits for the actual launch button and then for the wake it opens.
fn press_wake_launcher(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    if click_shown_wake(window, cx) {
        assert!(crate::launcher::launch::waking(cx));
    } else {
        state.after.set(Some(press_wake_launcher));
    }
}

/// Begin the normal hidden preparation with a saved registration absent from the live catalog.
fn prepare_deleted_shortcut(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(mut draft) = suspended_launch_draft(cx) else {
        state.after.set(Some(prepare_deleted_shortcut));
        return;
    };
    draft.edit_folder("/home/user/work".into());
    assert!(crate::launcher::view::prepare_unseen(
        draft,
        crate::focus::Mark::take(cx),
        |draft, catalog, _| {
            draft.choose_custom_agent(&super::custom_agent(), catalog, None);
            crate::launcher::view::Prepared::Launch { notice: None }
        },
        window,
        cx,
    ));
    state.after.set(Some(wait_for_deleted_shortcut_refusal));
}

/// A refusal is ready only when New paints the reason. The fake must never receive a Resume or create.
fn wait_for_deleted_shortcut_refusal(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    _: &mut App,
) {
    let mut keep = state.keep.borrow_mut();
    let helm = keep
        .iter_mut()
        .find_map(|kept| kept.downcast_mut::<FakeHelm>())
        .expect("the suspended launch keeps its fake helm");
    for command in helm.commands() {
        assert!(!matches!(
            command.path.as_str(),
            "/api/hosts/12/resume" | "/api/sessions"
        ));
        let body = (command.path == "/api/launch-catalog").then(|| json!([]));
        helm.reply(command.id, 200, body);
    }
    if !window.driver_nodes().iter().any(|node| {
        node.element_id.as_deref() == Some("launcher-refusal")
            && node.label.as_deref()
                == Some(
                    "Not launched. This custom agent was deleted. Choose another agent to launch.",
                )
            && !node.visible_bounds.is_empty()
    }) {
        state.after.set(Some(wait_for_deleted_shortcut_refusal));
    }
}

/// Which launcher interaction must settle before capture.
#[derive(Clone, Copy, PartialEq, Eq)]
enum LauncherScene {
    Form,
    ManagedCheckout,
    RepositoryHistoryFailure,
    HostMenu,
    /// New container on a ready host. With `warns`, sessions there may end at logout, and the launcher says so.
    Container {
        warns: bool,
    },
    ContainerCheckoutRefusal,
    SandboxCheckout,
    SandboxBuilds,
    /// New sandbox before any Tensorlake setup: no API key, no SSH key, and a recipe with no snapshot.
    SandboxSetup,
    /// New sandbox refused after a press of Launch, over the one thing still missing: Farhelm's SSH key.
    SandboxRefusal,
    RememberedWrapper,
    CustomAgent,
    CustomEscalation,
    CustomEffortDefault,
    UnavailableCustomAgent,
    CustomRegistration(Tab, CustomListState),
    RenamedCustomSearch,
    IncompleteCustomQuickLaunch,
    CustomRecents,
    NarrowCustomRecents,
    RecentFlags {
        narrow: bool,
    },
    ShellWrapper,
    ShellWrapperNote,
    StaleChoice,
    Results,
    IncompleteTemplate,
    RecentFill,
    TemplateSaveAfterUndo,
    Restart,
    HeldHostHelp,
    ShellHelp,
    Replace,
    ReplaceYolo,
    Narrow,
    Yolo,
    YoloSavePanelRefusal,
    YoloSettingSaved,
    CustomYolo,
    HookSetup,
    /// Show the host and the commands together so a clipped instruction is visible in review.
    ClaudeSetup,
    /// Antigravity (Farhelm) chosen in New, with a recent setup of it in the wide pane, or (narrow) its search result.
    Experimental {
        narrow: bool,
    },
}

/// A saved ID can be missing for three distinct reasons. The screenshot uses the same draft in every state.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum CustomListState {
    Loading,
    Unavailable,
    Deleted,
}

impl CustomListState {
    fn availability(self) -> Option<Availability> {
        match self {
            Self::Loading => None,
            Self::Unavailable => Some(Availability::Unavailable {
                error: "The registration list could not be opened".into(),
            }),
            Self::Deleted => Some(Availability::Available),
        }
    }
}

/// The held address wraps this name over several lines. The tooltip shows it in one piece, suffix included.
const HELD_HOST_NAME: &str =
    "Integration build host for the production migration and release checks";

impl LauncherScene {
    /// Both layouts draw the same saved setup from a catalog that can name its registration.
    fn custom_recents(self) -> bool {
        matches!(self, Self::CustomRecents | Self::NarrowCustomRecents)
    }

    /// Whether the draft launches in a new sandbox. The recipe is built and the account ready to use it, except in
    /// [`Self::SandboxSetup`], and in [`Self::SandboxRefusal`], whose account has no SSH key.
    fn new_sandbox(self) -> bool {
        matches!(
            self,
            Self::SandboxCheckout | Self::SandboxBuilds | Self::SandboxSetup | Self::SandboxRefusal
        )
    }
}

/// A saved mark can outlive its registration choice. Its shortcut opens New with the partial template applied.
pub(super) fn launcher_incomplete_custom_quick_launch_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    setup(
        state,
        LauncherScene::IncompleteCustomQuickLaunch,
        window,
        cx,
    );
}

/// Show New with a chosen agent, so the screenshot covers the model, effort and permission controls and the prompt.
pub(super) fn launcher_new_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    setup(state, LauncherScene::Form, window, cx);
}

/// Use the same accepted destination in both widths so the capture differs only by the responsive layout.
pub(super) fn launcher_managed_checkout_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    setup(state, LauncherScene::ManagedCheckout, window, cx);
}

/// Show a failed history read in the command pane where a user can still type a repository.
pub(super) fn launcher_repository_history_failure_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    setup(state, LauncherScene::RepositoryHistoryFailure, window, cx);
}

/// Open the host menu once both new-environment offers can be drawn from the fixture.
pub(super) fn launcher_host_menu_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    setup(state, LauncherScene::HostMenu, window, cx);
}

/// Take New container through the host menu. Capture after the selected recipe's build status reaches the view.
pub(super) fn launcher_container_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    setup(state, LauncherScene::Container { warns: false }, window, cx);
}

/// [`launcher_container_setup`] on a host whose account does not linger: the warning, its button and the
/// administrator's command under the build status, with Launch available.
pub(super) fn launcher_container_lingering_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    setup(state, LauncherScene::Container { warns: true }, window, cx);
}

/// Keep the invalid name and selected container checkout available to correct after the helm's refusal.
pub(super) fn launcher_container_checkout_refusal_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    setup(state, LauncherScene::ContainerCheckoutRefusal, window, cx);
}

/// Show the shared Folder invitation alongside the sandbox recipe and empty Repository field.
pub(super) fn launcher_sandbox_checkout_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    setup(state, LauncherScene::SandboxCheckout, window, cx);
}

/// The launch pill: an ordinary launch on one line, then a sandbox's preparation with its reason and current message, at
/// the pill's full width and as a narrow window squeezes it.
pub(super) fn launch_progress(_: &SceneState, _: &mut Window, cx: &mut App) -> gpui::AnyElement {
    use crate::host_text::{HostSentence, HostText};
    use crate::launcher::pill::Report;
    let palette = crate::theme::palette(cx);
    let preparing = || Report {
        words: HostSentence::new("scene-step").text("Preparing Development for sessions…"),
        explanation: Some(HostText::from_host(
            "Farhelm prepares a snapshot on first use, after a rebuild or Farhelm update, or when the prepared \
             snapshot is more than 24 hours old.",
        )),
        message: Some(HostText::from_host(
            "Preparing snapshot: installing Farhelm (step 2 of 4)",
        )),
        seconds: 34,
    };
    let launching = Report {
        words: HostSentence::new("scene-launching").text("Launching “Fix login” on build-box…"),
        explanation: None,
        message: None,
        seconds: 3,
    };
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(16.))
        .child(launching.draw(0, palette))
        .child(preparing().draw(0, palette))
        .child(div().flex().w(px(300.)).child(preparing().draw(0, palette)))
        .into_any_element()
}

/// Show New sandbox's snapshot builds beside the draft's own recipe: one not started, one running and one that failed,
/// with a reason long enough to wrap.
pub(super) fn launcher_sandbox_builds_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    setup(state, LauncherScene::SandboxBuilds, window, cx);
}

/// Show New sandbox chosen before Tensorlake is set up: the line that says what is missing, and its way to Settings,
/// above the recipe's own build.
pub(super) fn launcher_sandbox_setup_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    setup(state, LauncherScene::SandboxSetup, window, cx);
}

/// Show the refusal below the footer after a press of Launch, with the button to the setting it names (R-9BKQW). The
/// setup line above the recipes gives the same reason, so the picture also shows the two together.
pub(super) fn launcher_sandbox_refusal_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    setup(state, LauncherScene::SandboxRefusal, window, cx);
}

/// Show a wrapper brought in by the actual harness choice, without opening More options to see it.
pub(super) fn launcher_more_options_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    setup(state, LauncherScene::RememberedWrapper, window, cx);
}

/// Draw the registered chips and literal model and effort inputs without requiring a vendor or a launch.
pub(super) fn launcher_custom_agent_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    setup(state, LauncherScene::CustomAgent, window, cx);
}

/// Draw the static reduced-motion outline on the fixed YOLO pill after a real registration pick.
pub(super) fn launcher_custom_escalation_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    crate::ticker::set_reduced_motion(true, cx);
    setup(state, LauncherScene::CustomEscalation, window, cx);
}

/// A Default result clears the literal effort while the registered agent and its model stay selected.
pub(super) fn launcher_custom_effort_default_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    setup(state, LauncherScene::CustomEffortDefault, window, cx);
}

/// A saved draft can keep a registration and its repairable field values after that registration disappears.
pub(super) fn launcher_unavailable_custom_agent_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    setup(state, LauncherScene::UnavailableCustomAgent, window, cx);
}

/// Show the same saved registration on either tab with the selected list result, including no read yet.
pub(super) fn launcher_custom_registration_setup(
    state: &SceneState,
    tab: Tab,
    read: CustomListState,
    window: &mut Window,
    cx: &mut App,
) {
    setup(
        state,
        LauncherScene::CustomRegistration(tab, read),
        window,
        cx,
    );
}

/// The explicit highlight survives a registry push with a new display name for the same ID.
pub(super) fn launcher_renamed_custom_search_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    setup(state, LauncherScene::RenamedCustomSearch, window, cx);
}

/// Show a saved custom agent by the same name as its launcher chip.
pub(super) fn launcher_custom_recents_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    setup(state, LauncherScene::CustomRecents, window, cx);
}

/// A registration's saved ID finds the same Recent setup on a window with no side pane.
pub(super) fn launcher_narrow_custom_recents_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    setup(state, LauncherScene::NarrowCustomRecents, window, cx);
}

/// The same two stored sets of flags need a readable tail in the pane and in the narrow results popover.
pub(super) fn launcher_recent_flags_setup(
    state: &SceneState,
    narrow: bool,
    window: &mut Window,
    cx: &mut App,
) {
    setup(state, LauncherScene::RecentFlags { narrow }, window, cx);
}

/// Open a Bash launch with the wrapper row expanded and its help visible.
pub(super) fn launcher_shell_wrapper_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    setup(state, LauncherScene::ShellWrapper, window, cx);
}

/// The ordinary field label is readable before its tooltip opens above the input.
pub(super) fn launcher_shell_wrapper_note_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    setup(state, LauncherScene::ShellWrapperNote, window, cx);
}

/// Capture a typed query against the open host catalog and file history, with a source already applied to the form.
pub(super) fn launcher_results_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    setup(state, LauncherScene::Results, window, cx);
}

/// A partial shortcut opens New and points back to the form above the banner.
pub(super) fn launcher_incomplete_template_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    setup(state, LauncherScene::IncompleteTemplate, window, cx);
}

/// The typed recent in New fills the draft. Its permission stays visible on the selected row. (It was drawn in Replace
/// with until Replace with started holding the source's folder, where every recent setup is refused.)
pub(super) fn launcher_recent_fill_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    setup(state, LauncherScene::RecentFill, window, cx);
}

/// Restart keeps the recorded agent and destination fixed. Its command pane shows why their rows cannot apply.
pub(super) fn launcher_restart_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    setup(state, LauncherScene::Restart, window, cx);
}

/// A held host's full name must stay legible in help, in one piece, though its address segment wraps it.
pub(super) fn launcher_held_host_help_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    setup(state, LauncherScene::HeldHostHelp, window, cx);
}

/// The shell chip's help identifies it as a shell at the point where the user chooses it.
pub(super) fn launcher_shell_help_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    setup(state, LauncherScene::ShellHelp, window, cx);
}

/// Show the restored source while Save as template holds the recovered draft.
pub(super) fn launcher_template_save_after_undo_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    setup(state, LauncherScene::TemplateSaveAfterUndo, window, cx);
}

/// Show an open Restart with editor after the registration lost resumption and More options was folded.
pub(super) fn launcher_custom_restart_blocked_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    window.set_driver_enabled(true);
    setup_custom_restart(state, false, cx);
}

/// The Restart menu explains the unavailable variant where the user normally opens the launcher.
pub(super) fn launcher_custom_restart_menu_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    window.set_driver_enabled(true);
    setup_custom_restart(state, true, cx);
    let menu = cx.new(|cx| CaretMenu::restart_for_golden("a", cx));
    state.keep.borrow_mut().push(Box::new(menu));
}

/// Draw the production menu itself, including the disabled option and its description.
pub(super) fn launcher_custom_restart_menu(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) -> gpui::AnyElement {
    super::defer_after(state, window, cx);
    let keep = state.keep.borrow();
    keep.iter()
        .find_map(|kept| kept.downcast_ref::<Entity<CaretMenu>>())
        .map_or_else(
            || div().into_any_element(),
            |menu| menu.clone().into_any_element(),
        )
}

/// Keep the source warning and held host visible beside the same form and command pane used by New.
pub(super) fn launcher_replace_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    setup(state, LauncherScene::Replace, window, cx);
}

/// An experimental integration chosen in New, marked the way R-X7A0R asks: the Experimental badge on its chip and on
/// its recent setup in the wide pane, or on its search result in the narrow popover, and the amber warning callout right
/// under the agent choices. The setup or result is highlighted from the keyboard, so that the pictures hold its badge
/// in inverse, as on the chosen chip: amber cannot be read on their accent fill. No other scene chooses such an agent,
/// so without these nothing pins how the callout and the badges on those rows look.
pub(super) fn launcher_experimental_setup(
    state: &SceneState,
    narrow: bool,
    window: &mut Window,
    cx: &mut App,
) {
    setup(state, LauncherScene::Experimental { narrow }, window, cx);
}

/// Open a template query at the minimum width so the screenshot proves the popover fallback is reachable.
pub(super) fn launcher_narrow_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    setup(state, LauncherScene::Narrow, window, cx);
}

/// Show the warning at the narrow width, where the old results popover would otherwise cover it.
pub(super) fn launcher_stale_choice_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    setup(state, LauncherScene::StaleChoice, window, cx);
}

/// At the minimum size the question scrolls down to its answers. The warning about the
/// terminal tab must still be visible above them.
pub(super) fn launcher_replace_yolo_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    setup(state, LauncherScene::ReplaceYolo, window, cx);
}

/// Ask the ordinary inline YOLO question, leaving the real launcher actions and both panes drawn around it.
pub(super) fn launcher_yolo_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    setup(state, LauncherScene::Yolo, window, cx);
}

/// Saving a template blocks an old permanent answer before it changes the host.
pub(super) fn launcher_yolo_save_panel_refusal_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    setup(state, LauncherScene::YoloSavePanelRefusal, window, cx);
}

/// A reconnect can cancel the launch after the separately requested host setting succeeded.
pub(super) fn launcher_yolo_setting_saved_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    setup(state, LauncherScene::YoloSettingSaved, window, cx);
}

/// The host confirmation for a registered agent whose launch always counts as YOLO.
pub(super) fn launcher_custom_yolo_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    setup(state, LauncherScene::CustomYolo, window, cx);
}

/// Show the first-pick consent question with an off switch and no suppressed hint.
pub(super) fn launcher_hook_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    setup(state, LauncherScene::HookSetup, window, cx);
}

fn setup(state: &SceneState, scene: LauncherScene, window: &mut Window, cx: &mut App) {
    state.keep.borrow_mut().push(Box::new(scene));
    window.set_driver_enabled(true);
    let mut rows = fleet();
    if scene == LauncherScene::ReplaceYolo {
        // Start with YOLO selected. At this height its chip can be below the fold.
        rows[0] = session("a")
            .host(1)
            .title("Review the launch workflow")
            .cwd("/home/user/src/api")
            .status(json!({"state": "exited", "exit_code": 0}))
            .tabs(1)
            .launch(json!({
                "kind": "agent", "selection": { "harness": "claude", "permissions": "yolo" },
                "start": ["claude", "{farhelm_args}"], "resume": null
            }));
    }
    if matches!(scene, LauncherScene::Restart | LauncherScene::HeldHostHelp) {
        // The stored resume command makes Restart with available even before a conversation has been captured.
        let host_name = if scene == LauncherScene::HeldHostHelp {
            HELD_HOST_NAME
        } else {
            "Local (this machine)"
        };
        rows[0] = session("a")
            .host(1)
            .host_name(host_name)
            .title("Review the launch workflow")
            .cwd("/home/user/src/api")
            .launch(json!({
                "kind": "agent", "selection": { "harness": "claude", "permissions": "guarded" },
                "start": ["claude", "{farhelm_args}"],
                "resume": ["claude", "--resume", "{conversation}", "{farhelm_args}"]
            }));
    }
    let mut preferences = Preferences {
        welcome_seen: Some(true),
        visit_history: vec!["a".into()],
        template_shortcuts: [
            ("1".into(), "Review a PR".into()),
            ("2".into(), "Bench run".into()),
        ]
        .into(),
        quick_launch_template: Some("Review a PR".into()),
        ..Preferences::default()
    };
    if scene == LauncherScene::RememberedWrapper {
        preferences.remembered_wrapper_prefixes.insert(
            LaunchHarness::Claude,
            ["with-endpoint", "--profile", "work", "--"]
                .map(str::to_owned)
                .to_vec(),
        );
    }
    let mut extra = vec![launcher_templates(scene)];
    if scene == LauncherScene::IncompleteCustomQuickLaunch {
        let name = "custom-work";
        preferences.quick_launch_template = Some(name.into());
        extra[0] = CollectionState {
            collection: Collection::Templates,
            meta: meta(&[name]),
            entries: vec![KeyedEntry {
                key: name.into(),
                value: json!({"name": name, "fields": {"agent": "custom", "custom_agent": null}}),
            }],
        };
    }
    if matches!(
        scene,
        LauncherScene::CustomAgent
            | LauncherScene::CustomEscalation
            | LauncherScene::CustomYolo
            | LauncherScene::CustomEffortDefault
            | LauncherScene::RenamedCustomSearch
            | LauncherScene::IncompleteCustomQuickLaunch
    ) || scene.custom_recents()
    {
        let mut catalog = super::custom_agent_state();
        if scene == LauncherScene::CustomAgent {
            catalog.entries[0].value["display_name"] = json!(
                "Acme Code for build and test automation across the engineering organization with extended context and local project tools"
            );
        }
        extra.push(catalog);
    } else if scene == LauncherScene::UnavailableCustomAgent {
        extra.push(CollectionState {
            collection: Collection::CustomAgents,
            meta: meta(&[]),
            entries: Vec::new(),
        });
    }
    if let LauncherScene::CustomRegistration(_, read) = scene
        && let Some(availability) = read.availability()
    {
        let mut meta = meta(&[]);
        meta.availability = availability;
        extra.push(CollectionState {
            collection: Collection::CustomAgents,
            meta,
            entries: Vec::new(),
        });
    }
    if matches!(
        scene,
        LauncherScene::HostMenu
            | LauncherScene::Container { .. }
            | LauncherScene::ContainerCheckoutRefusal
            | LauncherScene::SandboxCheckout
            | LauncherScene::SandboxBuilds
            | LauncherScene::SandboxSetup
            | LauncherScene::SandboxRefusal
    ) {
        // A sandbox needs a built snapshot for its recipe to be available. The host-menu fixtures also
        // use the catalog when picking New container.
        let unbuilt = |name| recipe_json(name, json!({ "kind": "tensorlake_ubuntu" }));
        let recipe = if scene.new_sandbox() {
            let mut places =
                crate::launcher::environment_tests::sandbox_place("Development", 2, false);
            if scene == LauncherScene::SandboxBuilds {
                places.entries.extend(unbuilt_recipes());
                let keys: Vec<&str> = places.entries.iter().map(|row| row.key.as_str()).collect();
                places.meta = meta(&keys);
            }
            if scene == LauncherScene::SandboxSetup {
                places.entries = vec![crate::launcher::recipe_build_tests::unbuilt_place(
                    "Development",
                    farhelm_proto::recipes::BuildView::Idle,
                )];
                extra.push(places);
                unbuilt("Development")
            } else {
                extra.push(places);
                built_json("Development")
            }
        } else {
            unbuilt("Development")
        };
        let mut recipes = vec![("Development", recipe)];
        if scene == LauncherScene::SandboxBuilds {
            recipes.extend(UNBUILT_RECIPES.map(|name| (name, unbuilt(name))));
        }
        let names: Vec<&str> = recipes.iter().map(|(name, _)| *name).collect();
        extra.push(CollectionState {
            collection: Collection::Recipes,
            meta: meta(&names),
            entries: recipes
                .into_iter()
                .map(|(name, value)| KeyedEntry {
                    key: name.into(),
                    value,
                })
                .collect(),
        });
    }
    if let LauncherScene::Container { warns } = scene {
        extra.extend(ready_container_place(warns));
    } else if scene == LauncherScene::ContainerCheckoutRefusal {
        // The shared fleet's local host is still being checked, and an active host check takes over the note. Finish it
        // but send no recipe places, so the note under Container host stays on the first build-status check.
        extra.push(checked_container_host(false));
    }
    session_list_scene_preferring(state, &rows, preferences_state(preferences), extra, cx);
    state.after.set(Some(open_new_with_claude));
}

/// The Recipe field's value for the new sandbox scenes' built recipe, once the account has been read and refuses
/// nothing.
const BUILT_RECIPE: &str = "Development · 2 CPUs · 4 GB memory";

/// The recipes [`LauncherScene::SandboxBuilds`] offers to build, in the catalog's order.
const UNBUILT_RECIPES: [&str; 3] = ["data-tools", "mobile", "website"];

/// The account's rows of [`UNBUILT_RECIPES`]: a build not started, one at its fifth step and one that failed.
fn unbuilt_recipes() -> [KeyedEntry; 3] {
    use farhelm_proto::recipes::{BuildStep, BuildView};
    let [idle, building, failed] = UNBUILT_RECIPES;
    let row = crate::launcher::recipe_build_tests::unbuilt_place;
    [
        row(idle, BuildView::Idle),
        row(
            building,
            BuildView::Building {
                step: BuildStep::Packages,
                started_at: 1_800_000_000,
            },
        ),
        row(
            failed,
            BuildView::Failed {
                step: BuildStep::Packages,
                message: "E: Unable to locate package chromium-browser-stable-with-codecs. Check the package's name \
                          and that the recipe's Ubuntu release still carries it."
                    .into(),
                at: 1_800_000_000,
            },
        ),
    ]
}

/// The fleet's local host, which the container scenes select.
const CONTAINER_HOST: i64 = 1;

/// The scene fleet with its local host's Podman check finished and passed. The shared fleet leaves that check running,
/// and the launcher then says it is checking the host instead of how the recipe stands there. With `warns`, the check
/// also found that the host's account does not linger.
fn checked_container_host(warns: bool) -> CollectionState {
    let mut registry = super::scene_host_registry();
    let local = registry
        .entries
        .iter_mut()
        .find(|entry| entry.key == HostView::key(CONTAINER_HOST))
        .expect("the scene fleet includes the default container host");
    local.value["container_check"] = json!(ContainerCheckView {
        checked_at: Some(1_800_000_000),
        refreshing: false,
        usable: true,
        reason: None,
        lingering_command: warns.then(|| "sudo loginctl enable-linger dev".into()),
        check_id: Some(1),
        lingering_target: warns.then(|| "shown".into()),
        lingering_unverified: false,
        duplicate_identity: None,
    });
    registry
}

/// The fleet's current local host has passed its Podman check and already built Development. Push both records
/// together because the host's own readiness takes precedence over the recipe's state in the launcher note. With
/// `warns`, the check also found that the host's account does not linger.
fn ready_container_place(warns: bool) -> [CollectionState; 2] {
    let registry = checked_container_host(warns);
    let build = RecipePlaceView {
        creation: vec![crate::launcher::environment_tests::container_proposal(
            "Development",
            CONTAINER_HOST,
            true,
        )],
        details: farhelm_proto::RecipePlaceDetails::Podman {
            changed_since_built: false,
            claude_version: None,
            codex_version: None,
        },
        recipe: "Development".into(),
        place: Place::PodmanHost(CONTAINER_HOST),
        ready: true,
        building: false,
        reason: None,
        unavailable_reason: None,
        duplicate_identity: None,
        built_at: None,
        prepared_at: None,
        step: None,
        cleanup_pending: false,
    };
    let key = RecipePlaceView::key(&build.recipe, build.place);
    let places = CollectionState {
        collection: Collection::RecipePlaces,
        meta: meta(&[key.as_str()]),
        entries: vec![KeyedEntry {
            key,
            value: json!(build),
        }],
    };
    [registry, places]
}

/// Both scenes have a stored resume command, no captured conversation, and a registration without resumption.
fn setup_custom_restart(state: &SceneState, menu: bool, cx: &mut App) {
    let row = session("a").host(1).host_name("Local (this machine)").title("Review the launch workflow").agent_kind("custom").launch(json!({
        "kind": "agent", "selection": {"harness": "custom", "custom_agent": "acme-code"},
        "start": ["acme-code", "{farhelm_args}"], "resume": ["acme-code", "{conversation}", "{farhelm_args}"],
    }));
    let mut listing = crate::session_list::tests::listing(&["a"], &[row]);
    listing.entries[0].value["restart_offer"] = json!("not_captured");
    let mut custom = super::custom_agent_state();
    custom.entries[0].value["supports_resumption"] = json!(false);
    let preferences = crate::session_list::tests::preferences(&["a"], Some("a"));
    super::session_list_scene_with_listing(state, listing, preferences, vec![custom], cx);
    state.after.set(Some(if menu {
        wait_for_disabled_restart_menu
    } else {
        open_custom_restart
    }));
}

/// Seed the open editor's post-change state. The menu blocks fresh entry, and the runtime test drives the catalog push.
fn open_custom_restart(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    let draft = crate::session::current_store(cx).and_then(|store| {
        let row = store
            .read(cx)
            .collections()
            .get::<farhelm_proto::ui_channel::SessionRow>("a")?;
        crate::launcher::draft::LaunchDraft::restart_with("a", &row.info, Some(row.host))
    });
    if let Some(draft) = draft {
        assert!(entry::open_with(draft, None, window, cx));
    } else {
        state.after.set(Some(open_custom_restart));
    }
}

/// The frame must expose the disabled option itself, within the shared bounded staging budget.
fn wait_for_disabled_restart_menu(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    _: &mut App,
) {
    let id = "session-header-restart-options-with";
    let nodes = window.driver_nodes();
    if !nodes.iter().any(|node| {
        node.element_id.as_deref() == Some(id)
            && !node.flags.click
            && !node.visible_bounds.is_empty()
    }) || !texts_within(nodes, id).iter().any(|text| {
        text.text.contains("This custom agent no longer") && !text.visible_bounds.is_empty()
    }) {
        state.after.set(Some(wait_for_disabled_restart_menu));
    }
}

/// The empty pane shows saved rows and their real marks and shortcut bindings before a query is entered.
fn launcher_templates(scene: LauncherScene) -> CollectionState {
    let undo = scene == LauncherScene::TemplateSaveAfterUndo;
    let names = ["Review a PR", "Bench run", "Scratch shell"];
    let mut fields = [
        TemplateFields {
            agent: Some(LaunchHarness::Claude),
            effort: Some(Some(LaunchEffort::High.into())),
            permissions: undo.then_some(Some(LaunchPermission::Guarded)),
            ..Default::default()
        },
        TemplateFields {
            agent: Some(if undo {
                LaunchHarness::OpenCode
            } else {
                LaunchHarness::Codex
            }),
            permissions: (!undo).then_some(Some(LaunchPermission::Yolo)),
            ..Default::default()
        },
        TemplateFields {
            agent: Some(LaunchHarness::Bash),
            ..Default::default()
        },
    ];
    if scene == LauncherScene::IncompleteTemplate {
        fields[0] = TemplateFields {
            name: Some("Review the API".into()),
            ..Default::default()
        };
    }
    CollectionState {
        collection: Collection::Templates,
        meta: meta(&names),
        entries: names
            .into_iter()
            .zip(fields)
            .map(|(name, fields)| KeyedEntry {
                key: name.into(),
                value: serde_json::to_value(LaunchTemplate {
                    name: name.into(),
                    fields,
                })
                .expect("the launcher fixture serializes a stored template"),
            })
            .collect(),
    }
}

fn launcher_scene(state: &SceneState) -> LauncherScene {
    state
        .keep
        .borrow()
        .iter()
        .find_map(|item| item.downcast_ref::<LauncherScene>().copied())
        .expect("launcher scene setup named the interaction")
}

/// Open through the same entry points used by New, Restart with and Replace with, after the fleet snapshot arrives.
fn open_new_with_claude(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(mut draft) = entry::new_prefill(cx) else {
        state.after.set(Some(open_new_with_claude));
        return;
    };
    let scene = launcher_scene(state);
    if scene == LauncherScene::IncompleteTemplate {
        use crate::templates::dispatch::{Origin, Reference, dispatch};
        dispatch(Origin::NumberKey, &[Reference::Key("1".into())], window, cx);
        state.after.set(Some(answer_new_reads));
        return;
    }
    if scene == LauncherScene::IncompleteCustomQuickLaunch {
        use crate::templates::dispatch::{Origin, Reference, dispatch};
        dispatch(Origin::Mark, &[Reference::Mark], window, cx);
        state.after.set(Some(answer_new_reads));
        return;
    }
    if matches!(
        scene,
        LauncherScene::Restart
            | LauncherScene::HeldHostHelp
            | LauncherScene::Replace
            | LauncherScene::ReplaceYolo
    ) {
        let open = if matches!(scene, LauncherScene::Restart | LauncherScene::HeldHostHelp) {
            entry::open_restart_with
        } else {
            entry::open_replace_with
        };
        assert!(
            open("a", window, cx),
            "the source supports its launcher mode"
        );
        state.after.set(Some(answer_new_reads));
        return;
    }
    let remembered = scene == LauncherScene::RememberedWrapper;
    draft.edit_folder("/home/user/src/api".into());
    if let LauncherScene::CustomRegistration(tab, _) = scene {
        draft = crate::launcher::view_tests::saved_custom_draft();
        draft.choose_tab(tab);
    } else if matches!(scene, LauncherScene::RecentFlags { .. }) {
        draft.edit_folder("/tmp".into());
    } else if matches!(
        scene,
        LauncherScene::CustomAgent
            | LauncherScene::CustomYolo
            | LauncherScene::CustomEffortDefault
            | LauncherScene::UnavailableCustomAgent
    ) {
        let fixture = super::custom_agent();
        draft.choose_custom_agent(&fixture, None, None);
        if scene == LauncherScene::UnavailableCustomAgent {
            draft.agent.model = Some("Bad Model".into());
            draft.agent.custom_effort = "Bad Effort".into();
        } else {
            draft.agent.model = Some("fast-v2".into());
            draft.agent.custom_effort = "deep_work".into();
            if scene == LauncherScene::CustomEffortDefault {
                draft.choose_effort(None);
            }
        }
    } else if matches!(
        scene,
        LauncherScene::ShellWrapper | LauncherScene::ShellWrapperNote
    ) {
        draft.choose_harness(LaunchHarness::Bash, None, None);
    } else if scene == LauncherScene::ClaudeSetup {
        draft.choose_harness(LaunchHarness::ClaudeDirect, None, None);
    } else if matches!(scene, LauncherScene::Experimental { .. }) {
        draft.choose_harness(LaunchHarness::AntigravityAcp, None, None);
    } else if !remembered && !scene.custom_recents() {
        draft.choose_harness(LaunchHarness::Claude, None, None);
    }
    if scene == LauncherScene::CustomEscalation {
        draft.choose_permissions(Some(LaunchPermission::Guarded));
    }
    if scene == LauncherScene::ManagedCheckout {
        draft.choose_host(1, "~".into());
        draft.choose_repository(farhelm_proto::parse_github_repo("acme/widget").unwrap());
        draft.edit_name("widget-3".into());
    } else if scene == LauncherScene::ContainerCheckoutRefusal {
        draft.seed_target(LaunchTarget::Environment {
            recipe: "Development".into(),
            place: Place::PodmanHost(1),
        });
        draft.choose_repository(farhelm_proto::parse_github_repo("acme/widget").unwrap());
        draft.edit_name("!!!".into());
    } else if scene.new_sandbox() {
        // The interaction test takes this same destination through the live host menu.
        draft.choose_placement(Some(LaunchTarget::Environment {
            recipe: "Development".into(),
            place: Place::TensorlakeAccount,
        }));
        if scene == LauncherScene::SandboxCheckout {
            draft.choose_destination(DestinationKind::Checkout);
        }
    }
    assert!(
        entry::open_with(draft, None, window, cx),
        "New opens once the helm is connected"
    );
    if scene == LauncherScene::ManagedCheckout {
        // The ready checkout scene starts with the configuration revision the launcher would have learned
        // from history before the user selected a repository. Preview and the fixture's later read agree.
        let launcher =
            entry::open_launcher(window, cx).expect("the managed checkout launcher is open");
        launcher.update(cx, |launcher, cx| {
            launcher.observe_checkout_config_revision(CHECKOUT_REVISION, cx);
        });
    }
    state.after.set(Some(match scene {
        LauncherScene::RememberedWrapper => pick_claude,
        LauncherScene::CustomAgent => open_shell_wrapper,
        LauncherScene::CustomEscalation => pick_custom_for_escalation,
        LauncherScene::CustomYolo => press_launch_for_yolo,
        LauncherScene::ShellWrapper | LauncherScene::ShellWrapperNote => open_shell_wrapper,
        _ => answer_new_reads,
    }));
}

/// The next draw must expose the banner from the ordinary chip action before the capture can settle.
fn pick_custom_for_escalation(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    if click_control(window, cx, "launcher-custom-acme-code") {
        state.after.set(Some(expect_custom_escalation));
    } else {
        state.after.set(Some(pick_custom_for_escalation));
    }
}

/// Wait for the banner witness within the golden harness's bounded staging frames.
fn expect_custom_escalation(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    _: &mut App,
) {
    if !window
        .driver_nodes()
        .iter()
        .any(|node| node.element_id.as_deref() == Some("launcher-escalation-undo"))
    {
        state.after.set(Some(expect_custom_escalation));
    }
}

/// The wrapper's text and hover help belong to the rendered field, so open More options before resting the pointer.
fn open_shell_wrapper(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    // An extra row of agent chips can put the button behind the pinned
    // footer. A layout position alone doesn't mean the click will reach it.
    if !reveal_launcher_row("launcher-more-options", window, cx)
        || !click_control(window, cx, "launcher-more-options")
    {
        state.after.set(Some(open_shell_wrapper));
    } else if launcher_scene(state) == LauncherScene::ShellWrapper {
        state.hover.set(Some("launcher-wrapper"));
    } else if launcher_scene(state) == LauncherScene::CustomAgent {
        state.after.set(Some(reveal_custom_wrapper));
    }
}

/// Exercise the same disclosure at both widths, including the pinned footer over the scrolling body.
pub(super) fn launcher_claude_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    setup(state, LauncherScene::ClaudeSetup, window, cx);
}

/// After the click, wait for the retry instructions to clear the footer. Another click would hide the steps.
fn reveal_claude_commands(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    if !reveal_launcher_row("launcher-claude-retry", window, cx) {
        state.after.set(Some(reveal_claude_commands));
    }
}

/// Scroll only far enough to clear the footer so earlier choices stay in
/// the picture. After a scroll the caller must wait for fresh hit targets.
fn reveal_launcher_row(id: &str, window: &mut Window, cx: &mut App) -> bool {
    let nodes = window.driver_nodes();
    let node = |id: &str| nodes.iter().find(|n| n.element_id.as_deref() == Some(id));
    let (Some(body), Some(row)) = (node("launcher-body"), node(id)) else {
        return false;
    };
    let body = body.visible_bounds;
    let beyond = row.bounds.bottom() - body.bottom();
    if beyond <= px(1.) {
        return true;
    }
    window.dispatch_event(
        gpui::PlatformInput::Scroll(gpui::ScrollEvent {
            position: point(body.left() + px(8.), body.center().y),
            delta: gpui::ScrollDelta::Pixels(point(px(0.), -beyond - px(12.))),
            ..Default::default()
        }),
        cx,
    );
    false
}

/// Keep the long catalog name legible above the expanded wrapper and named start.
fn reveal_custom_wrapper(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    if !reveal_launcher_row("launcher-wrapper-row", window, cx) {
        state.after.set(Some(reveal_custom_wrapper));
        return;
    }
    let nodes = window.driver_nodes();
    let body = nodes
        .iter()
        .find(|n| n.element_id.as_deref() == Some("launcher-body"))
        .unwrap()
        .visible_bounds;
    let name = texts_within(nodes, "launcher-custom-name-acme-code");
    assert!(
        name.iter()
            .any(|line| line.text.ends_with('…') && line.bounds.right() <= body.right()),
        "the catalog name must fit inside the launcher with an ellipsis: {name:?}"
    );
}

/// Pick Claude through the same control a user would press, so the summary depends on the helm's saved preference.
fn pick_claude(_: &Entity<SessionList>, state: &SceneState, window: &mut Window, cx: &mut App) {
    if click_control(window, cx, "launcher-harness-Claude") {
        state.after.set(Some(answer_new_reads));
    } else {
        state.after.set(Some(pick_claude));
    }
}

/// The ordinary local host's preview for the exact typed name. Both window widths show this same checkout.
const CHECKOUT_PATH: &str = "/home/user/src/checkouts/widget-3";
const CHECKOUT_REVISION: i64 = 3;

/// Reply in send order and wait for the model count from that catalog in the drawn form. A stable empty frame or a
/// frame drawn before the catalog reply cannot stand in for the launcher this scene means to show.
fn answer_new_reads(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    let scene = launcher_scene(state);
    let environment = matches!(
        scene,
        LauncherScene::HostMenu | LauncherScene::Container { .. }
    );
    let mut keep = state.keep.borrow_mut();
    let helm = keep
        .iter_mut()
        .find_map(|kept| kept.downcast_mut::<FakeHelm>())
        .expect("the New scene keeps its fake helm");
    let commands = helm.commands();
    let checkout_awaits_replies = scene == LauncherScene::ManagedCheckout && !commands.is_empty();
    let mut checkout_refused = false;
    for command in commands {
        if matches!(scene, LauncherScene::CustomRegistration(..)) {
            assert_ne!(
                command.path, "/api/sessions",
                "the absent registration blocks launch"
            );
        }
        if scene == LauncherScene::IncompleteCustomQuickLaunch {
            assert_ne!(
                command.path, "/api/sessions",
                "the incomplete shortcut opens New"
            );
        }
        if scene == LauncherScene::ContainerCheckoutRefusal
            && command.path == "/api/environment-sessions"
        {
            assert!(!checkout_refused, "one press sends one environment create");
            let body = command.body.expect("the launch names its checkout");
            assert_eq!(body["request"]["github_checkout"]["title"], json!("!!!"));
            let reason = farhelm_proto::github_checkout::NameError::EmptySlug.to_string();
            helm.reply(command.id, 400, Some(json!(reason)));
            checkout_refused = true;
            continue;
        }
        let body = if command.path == "/api/launch-catalog" {
            Some(
                json!([{ "id": "sonnet", "harness": "claude", "efforts": ["low", "medium", "high"] }]),
            )
        } else if command.path == "/api/tensorlake" && scene == LauncherScene::SandboxSetup {
            Some(json!(account(false, SshKeyStatus::NotCreated)))
        } else if command.path == "/api/tensorlake" && scene == LauncherScene::SandboxRefusal {
            Some(json!(account(true, SshKeyStatus::NotCreated)))
        } else if command.path == "/api/tensorlake" && scene.new_sandbox() {
            Some(json!(account(
                true,
                ready_key("tl sbx ssh keys add --name fixture 'ssh-ed25519 AAAA fixture'")
            )))
        } else if command.path == "/api/tensorlake" && environment {
            Some(json!(account(true, SshKeyStatus::NotCreated)))
        } else if command.path.starts_with("/api/launch-history") {
            Some(if matches!(scene, LauncherScene::RecentFlags { .. }) {
                crate::launcher::custom_flag_setups()
            } else if scene.custom_recents() {
                custom_recents_history()
            } else if matches!(scene, LauncherScene::Experimental { .. }) {
                experimental_history()
            } else {
                launcher_history(scene)
            })
        } else if scene == LauncherScene::ManagedCheckout
            && command.path == "/api/github-checkout-preview"
        {
            assert_eq!(
                command.body,
                Some(
                    json!({"host": 1, "expected_incarnation": 4, "repo": "acme/widget", "title": "widget-3"})
                )
            );
            Some(json!({
                "canonical_root": "/home/user/src/checkouts", "basename": "widget-3", "cwd": CHECKOUT_PATH,
                "config_revision": CHECKOUT_REVISION, "host": "1", "incarnation": 4, "installation_identity": "identity1"
            }))
        } else if command.path == "/api/github-repositories" {
            assert_eq!(command.method, farhelm_helm_client::Method::Get);
            assert_eq!(command.body, None);
            if scene == LauncherScene::RepositoryHistoryFailure {
                helm.reply(
                    command.id,
                    504,
                    Some(json!("Repository history is unavailable")),
                );
                continue;
            }
            Some(json!([{"owner": "acme", "name": "widget"}]))
        } else {
            None
        };
        helm.reply(command.id, 200, body);
    }
    if let LauncherScene::CustomRegistration(tab, read) = scene {
        drop(keep);
        let store = crate::session::current_store(cx).expect("the scene has a store");
        let collections = store.read(cx).collections();
        assert_eq!(
            collections
                .meta(Collection::CustomAgents)
                .map(|meta| &meta.availability),
            read.availability().as_ref()
        );
        assert!(
            collections
                .get::<farhelm_proto::custom_agents::CustomAgent>("acme-code")
                .is_none()
        );
        let nodes = window.driver_nodes();
        let visible = |id| {
            nodes.iter().any(|node| {
                node.element_id.as_deref() == Some(id) && !node.visible_bounds.is_empty()
            })
        };
        let choice = match tab {
            Tab::Agent => "launcher-custom-acme-code",
            Tab::Command => "launcher-command-agent-row",
        };
        if !visible(choice) {
            state.after.set(Some(answer_new_reads));
        } else if read == CustomListState::Deleted {
            // Retry only passive readiness checks. Another click schedules another draw, which can keep
            // the headless event queue busy inside its idle drain, before settle counts the next frame.
            // The automatic folder's action is ready only after presentation, which headless draws do not deliver.
            window.simulate_next_frame(cx);
            assert!(click_control(window, cx, "launcher-launch"));
            state.after.set(Some(expect_custom_registration_deleted));
        } else if !visible("launcher-custom-registration-status") {
            state.after.set(Some(answer_new_reads));
        }
        return;
    }
    if checkout_refused {
        // Finishing the drained batch keeps any later reads answerable.
        state.after.set(Some(wait_for_container_checkout_refusal));
        return;
    }
    if checkout_awaits_replies {
        // A history reply can make the already drawn preview stale. Let every reply reach the launcher and draw
        // the results before treating the visible path as evidence that the checkout is ready.
        state.after.set(Some(answer_new_reads));
        return;
    }
    if scene == LauncherScene::IncompleteTemplate {
        if !window.driver_nodes().iter().any(|node| {
            node.element_id.as_deref() == Some("launcher-banner") && !node.visible_bounds.is_empty()
        }) {
            state.after.set(Some(answer_new_reads));
        }
        return;
    }
    if scene == LauncherScene::IncompleteCustomQuickLaunch {
        // The fields above the notice show that the shortcut applied Custom and left the registration for the user.
        let nodes = window.driver_nodes();
        let visible = |id| {
            nodes.iter().find(|node| {
                node.element_id.as_deref() == Some(id) && !node.visible_bounds.is_empty()
            })
        };
        let banner = visible("launcher-banner").and_then(|node| node.label.as_deref());
        if banner
            != Some(
                "custom-work needs a few more settings before it can launch. Fill them in above.",
            )
            || visible("launcher-custom-model-row").is_none()
            || !visible("launcher-custom-acme-code")
                .is_some_and(|chip| chip.toggled == Some(gpui::Toggled::False))
        {
            state.after.set(Some(answer_new_reads));
        }
        return;
    }
    if scene == LauncherScene::UnavailableCustomAgent {
        // This draft has literal custom fields. Its registry and inline errors, rather than a built-in model hint,
        // establish that the unavailable selection has reached the screen.
        if ![
            "launcher-custom-acme-code",
            "launcher-custom-model-error",
            "launcher-custom-effort-error",
        ]
        .iter()
        .all(|id| {
            window.driver_nodes().iter().any(|node| {
                node.element_id.as_deref() == Some(*id) && !node.visible_bounds.is_empty()
            })
        }) {
            state.after.set(Some(answer_new_reads));
        }
        return;
    }
    if scene == LauncherScene::CustomEffortDefault {
        let nodes = window.driver_nodes();
        let row = "launcher-custom-effort-row";
        if !nodes
            .iter()
            .any(|node| node.element_id.as_deref() == Some(row))
            || !texts_within(nodes, row).iter().any(|line| {
                line.text.as_ref() == "Agent default" && !line.visible_bounds.is_empty()
            })
        {
            state.after.set(Some(answer_new_reads));
        }
        return;
    }
    if scene == LauncherScene::RenamedCustomSearch {
        state.after.set(Some(type_launcher_query));
        return;
    }
    if scene.custom_recents() {
        show_custom_recents(state, scene, window, cx);
        return;
    }
    if scene == LauncherScene::ClaudeSetup {
        drop(keep);
        if reveal_launcher_row("launcher-claude-setup", window, cx)
            && click_control(window, cx, "launcher-claude-setup")
        {
            state.after.set(Some(reveal_claude_commands));
        } else {
            state.after.set(Some(answer_new_reads));
        }
        return;
    }
    if let LauncherScene::Experimental { narrow } = scene {
        show_experimental(state, narrow, window, cx);
        return;
    }
    if let LauncherScene::RecentFlags { narrow } = scene {
        state.after.set(Some(if narrow {
            type_launcher_query
        } else {
            highlight_recent_flags
        }));
        return;
    }
    let catalog_drawn = window.driver_nodes().iter().any(|node| {
        node.element_id.as_deref() == Some("launcher-model-hint")
            && node.label.as_deref() == Some("1 for Claude")
    });
    if scene == LauncherScene::ManagedCheckout {
        let nodes = window.driver_nodes();
        let preview_drawn = nodes.iter().any(|node| {
            node.element_id.as_deref() == Some("launcher-preview-path")
                && node.label.as_deref() == Some(CHECKOUT_PATH)
                && !node.visible_bounds.is_empty()
        });
        if !catalog_drawn || !preview_drawn {
            state.after.set(Some(answer_new_reads));
        } else {
            // Kit only exposes the editable value when accessibility is enabled. Check the painted text underneath
            // each input's wrapper so the screenshot itself proves the exact values are visible.
            for (id, expected) in [
                ("launcher-name", "widget-3"),
                ("launcher-repository", "acme/widget"),
            ] {
                let lines = texts_within(nodes, id);
                assert!(
                    lines
                        .iter()
                        .any(|line| line.text.as_ref() == expected
                            && !line.visible_bounds.is_empty()),
                    "{id} shows {expected:?}; recorded lines: {lines:?}"
                );
            }
        }
        return;
    }
    let catalog_template = window
        .driver_nodes()
        .iter()
        .any(|node| node.element_id.as_deref() == Some("launcher-template-Review a PR"));
    let nodes = window.driver_nodes();
    let recent = recent_row(nodes, 0);
    // Query scenes can return here with the results pane already replacing the template list.
    let shows_templates = !matches!(
        scene,
        LauncherScene::Narrow
            | LauncherScene::ReplaceYolo
            | LauncherScene::StaleChoice
            | LauncherScene::RepositoryHistoryFailure
    );
    if !catalog_drawn || (shows_templates && !catalog_template) {
        state.after.set(Some(answer_new_reads));
    } else if scene == LauncherScene::ReplaceYolo {
        // Replace confirms the delete. Present the frame that carries the source warning first.
        window.simulate_next_frame(cx);
        state.after.set(Some(press_launch_for_yolo));
    } else if scene == LauncherScene::ContainerCheckoutRefusal {
        assert!(
            !nodes
                .iter()
                .any(|node| node.element_id.as_deref() == Some("launcher-refusal"))
        );
        assert!(click_control(window, cx, "launcher-launch"));
        state.after.set(Some(answer_new_reads));
    } else if scene.new_sandbox() {
        // Wait for the account, which moves the layout below it: a ready one takes the loading reason off the Recipe
        // field's value, and one still to set up brings the setup line.
        let account_drawn = nodes.iter().any(|node| {
            if matches!(
                scene,
                LauncherScene::SandboxSetup | LauncherScene::SandboxRefusal
            ) {
                node.element_id.as_deref() == Some("launcher-setup-words")
            } else {
                node.element_id.as_deref() == Some("launcher-recipe")
                    && node.value.as_deref() == Some(BUILT_RECIPE)
            }
        });
        if account_drawn {
            if scene == LauncherScene::SandboxSetup {
                assert!(
                    nodes.iter().any(|node| {
                        node.element_id.as_deref() == Some("launcher-open-setup")
                            && !node.visible_bounds.is_empty()
                    }),
                    "the way to Settings is in view"
                );
            } else if scene == LauncherScene::SandboxRefusal {
                assert!(click_control(window, cx, "launcher-launch"));
                state.after.set(Some(wait_for_sandbox_refusal));
            } else if scene == LauncherScene::SandboxCheckout {
                assert_unselected_sandbox_checkout(window);
            } else {
                for name in UNBUILT_RECIPES {
                    let id = format!("launcher-recipe-build-{name}");
                    assert!(
                        nodes.iter().any(|node| {
                            node.element_id.as_deref() == Some(id.as_str())
                                && !node.visible_bounds.is_empty()
                        }),
                        "{name} offers its build in view"
                    );
                }
            }
        } else {
            state.after.set(Some(answer_new_reads));
        }
    } else if environment {
        state.after.set(Some(open_host_menu));
    } else if scene == LauncherScene::RememberedWrapper {
        assert!(
            nodes.iter().any(|node| {
                node.element_id.as_deref() == Some("launcher-more-options-wrapper")
                    && !node.visible_bounds.is_empty()
            }),
            "the folded row shows the remembered wrapper"
        );
        // The chip has no name of its own, since the row's name already says it. The row's name is where the value is.
        let row = nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some("launcher-more-options"))
            .and_then(|node| node.label.as_deref())
            .expect("the folded row is drawn with a name");
        assert!(
            row.contains(": with-endpoint --profile work --."),
            "the folded row names the remembered wrapper: {row}"
        );
        assert!(
            !nodes
                .iter()
                .any(|node| node.element_id.as_deref() == Some("launcher-wrapper"))
        );
        // The chip was used to bring in the saved preference. The scene shows the editor ready for the next word.
        let launcher =
            entry::open_launcher(window, cx).expect("the wrapper is in the open launcher");
        // Through the focus coordinator, as every focus move the app makes is: the launcher is the open dialog.
        let field = launcher.read(cx).search_for_golden().focus_handle(cx);
        crate::focus::focus_in_layer(&field, &crate::focus::Mark::take(cx), window, cx);
    } else if matches!(
        scene,
        LauncherScene::Yolo | LauncherScene::YoloSavePanelRefusal | LauncherScene::YoloSettingSaved
    ) {
        state.after.set(Some(choose_yolo));
    } else if scene == LauncherScene::HookSetup {
        state.after.set(Some(pick_grok));
    } else if scene == LauncherScene::TemplateSaveAfterUndo {
        assert!(click_control(window, cx, "launcher-template-Review a PR"));
        state.after.set(Some(escalate_template));
    } else if matches!(
        scene,
        LauncherScene::Narrow
            | LauncherScene::StaleChoice
            | LauncherScene::RepositoryHistoryFailure
    ) {
        state.after.set(Some(type_launcher_query));
    } else {
        let Some(recent) = recent else {
            state.after.set(Some(answer_new_reads));
            return;
        };
        if scene == LauncherScene::Results {
            state.after.set(Some(apply_fixture_setup));
        } else if scene == LauncherScene::RecentFill {
            state.after.set(Some(type_launcher_query));
        } else if matches!(scene, LauncherScene::Restart | LauncherScene::HeldHostHelp) {
            assert!(
                !recent.flags.click,
                "a held recent row stays in the pane and cannot apply"
            );
            assert!(
                nodes.iter().any(|node| node.element_id.as_deref()
                    == Some("launcher-held-harness")
                    && node.label.as_deref() == Some("Agent: Claude")),
                "Restart names the fixed harness without an editable harness control"
            );
            if scene == LauncherScene::HeldHostHelp {
                assert!(nodes.iter().any(|node| {
                    node.element_id.as_deref() == Some("launcher-host-name")
                        && node.label.as_deref() == Some(HELD_HOST_NAME)
                }));
                hover_launcher_help(state, "launcher-host-held", window, cx);
            }
        } else if scene == LauncherScene::ShellHelp {
            hover_launcher_help(state, "launcher-shells-Bash", window, cx);
        }
    }
}

/// Verify the refusal after the one simulated press. Both tabs preserve the selection, with different recovery
/// instructions because the Command tab can keep running the command without its deleted registration.
fn expect_custom_registration_deleted(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    _: &mut App,
) {
    let LauncherScene::CustomRegistration(tab, CustomListState::Deleted) = launcher_scene(state)
    else {
        unreachable!("only the deletion scenes press Launch");
    };
    let mut keep = state.keep.borrow_mut();
    let helm = keep
        .iter_mut()
        .find_map(|kept| kept.downcast_mut::<FakeHelm>())
        .expect("the deletion scene keeps its fake helm");
    assert!(
        helm.commands()
            .iter()
            .all(|command| command.path != "/api/sessions"),
        "a deleted registration must block launch"
    );
    let expected = match tab {
        Tab::Agent => {
            "Not launched. This custom agent was deleted. Choose another agent to launch."
        }
        Tab::Command => {
            "Not launched. This custom agent was deleted. Choose Custom to keep running this command."
        }
    };
    let refusal = window.driver_nodes().iter().find(|node| {
        node.element_id.as_deref() == Some("launcher-refusal") && !node.visible_bounds.is_empty()
    });
    assert_eq!(
        refusal.and_then(|node| node.label.as_deref()),
        Some(expected),
        "the first press on the drawn button should show the deletion refusal"
    );
}

/// Capture only once the pressed Launch has drawn its refusal, and only with that refusal's button in view.
fn wait_for_sandbox_refusal(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    _: &mut App,
) {
    let nodes = window.driver_nodes();
    let visible = |id| {
        nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some(id) && !node.visible_bounds.is_empty())
    };
    let Some(alert) = visible("launcher-refusal") else {
        state.after.set(Some(wait_for_sandbox_refusal));
        return;
    };
    assert_eq!(
        alert.label.as_deref(),
        Some("Not launched. Create Farhelm's SSH key in Settings → Tensorlake")
    );
    assert!(
        visible("launcher-refusal-fix").is_some(),
        "the refusal's button is in view"
    );
}

/// The restored checkout must keep the host and repository close enough to
/// edit together. A fixed width basis used as a height once pushed them apart.
fn wait_for_container_checkout_refusal(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    _: &mut App,
) {
    let nodes = window.driver_nodes();
    let find = |id| {
        nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some(id))
    };
    let Some(alert) = find("launcher-refusal").filter(|alert| !alert.visible_bounds.is_empty())
    else {
        state.after.set(Some(wait_for_container_checkout_refusal));
        return;
    };
    let reason = farhelm_proto::github_checkout::NameError::EmptySlug;
    assert_eq!(
        alert.label.as_deref(),
        Some(format!("Not launched. {reason}").as_str())
    );
    let host = find("launcher-container-host-row").expect("the container host is still shown");
    let repo = find("launcher-repository-row").expect("the managed checkout is still shown");
    assert!(!host.visible_bounds.is_empty() && !repo.visible_bounds.is_empty());
    let gap = repo.bounds.top() - host.bounds.bottom();
    assert!(
        gap >= px(0.) && gap <= px(72.),
        "the place note and row gap fit within 72 px, got {gap:?}"
    );
}

/// Start the permission-changing fill only after the previous template named itself on the form.
fn escalate_template(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    assert!(template_source_shown(
        window,
        "From a template: Review a PR"
    ));
    assert!(click_control(window, cx, "launcher-template-Bench run"));
    state.after.set(Some(undo_template));
}

/// Undo is offered by the actual banner, and the switched template must have taken over the source first.
fn undo_template(_: &Entity<SessionList>, state: &SceneState, window: &mut Window, cx: &mut App) {
    assert!(template_source_shown(window, "From a template: Bench run"));
    assert!(click_control(window, cx, "launcher-escalation-undo"));
    state.after.set(Some(save_restored_template));
}

/// Open Save as template on the restored form, then try to take a different template behind it.
fn save_restored_template(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    assert!(template_source_shown(
        window,
        "From a template: Review a PR"
    ));
    assert!(click_control(window, cx, "launcher-save-template"));
    state.after.set(Some(pick_behind_template_save));
}

fn pick_behind_template_save(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    assert!(window.driver_nodes().iter().any(|node| {
        node.element_id.as_deref() == Some("save-template-name") && !node.visible_bounds.is_empty()
    }));
    assert!(click_control(window, cx, "launcher-template-Bench run"));
    state.after.set(Some(|_, _, window, _| {
        assert!(template_source_shown(
            window,
            "From a template: Review a PR"
        ));
    }));
}

/// Check the rendered source itself so a capture of the form on the wrong template cannot pass.
fn template_source_shown(window: &Window, label: &str) -> bool {
    window.driver_nodes().iter().any(|node| {
        node.element_id.as_deref() == Some("launcher-provenance-label")
            && node.label.as_deref() == Some(label)
            && !node.visible_bounds.is_empty()
    })
}

/// Dispatch the hover before arming the next draw. Its deferred update must replace the warming tooltip first.
fn hover_launcher_help(state: &SceneState, id: &str, window: &mut Window, cx: &mut App) {
    let bounds = window
        .driver_nodes()
        .iter()
        .find(|node| node.element_id.as_deref() == Some(id) && !node.visible_bounds.is_empty())
        .unwrap_or_else(|| panic!("{id} is visible before the hover"))
        .visible_bounds;
    let at = point(bounds.right() - bounds.size.width / 8., bounds.center().y);
    super::rest_pointer_at(state, at, window, cx);
    state.after.set(Some(check_launcher_help));
    window.refresh();
}

/// Capture only after the addressed control has replaced the fixture's warming tooltip.
fn check_launcher_help(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    let expected = if launcher_scene(state) == LauncherScene::HeldHostHelp {
        HELD_HOST_NAME
    } else {
        "Use Bash as the session shell"
    };
    let shown = crate::layers::shown_tooltip(window, cx).expect("the launcher tooltip is showing");
    assert_eq!(shown.text.as_ref(), expected);
}

/// Pick Grok Build 2.x after the catalog, then wait for the question from the setting's off reply.
fn pick_grok(_: &Entity<SessionList>, state: &SceneState, window: &mut Window, cx: &mut App) {
    state.after.set(Some(
        if click_control(window, cx, "launcher-harness-Grok Build 2.x") {
            answer_hook_setup
        } else {
            pick_grok
        },
    ));
}

fn answer_hook_setup(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    _: &mut App,
) {
    let mut keep = state.keep.borrow_mut();
    let helm = keep
        .iter_mut()
        .find_map(|kept| kept.downcast_mut::<FakeHelm>())
        .expect("the launcher scene keeps its fake helm");
    for command in helm.commands() {
        let answer =
            (command.path == "/api/agent-hook-setup/grok").then(|| json!({ "enabled": false }));
        helm.reply(command.id, 200, answer);
    }
    if !window
        .driver_nodes()
        .iter()
        .any(|node| node.element_id.as_deref() == Some("hook-setup-consent"))
    {
        state.after.set(Some(answer_hook_setup));
    }
}

/// Seed the actual launch-history response so the view has to match setups and folders against the real draft.
fn launcher_history(scene: LauncherScene) -> serde_json::Value {
    let yolo_folder = if scene == LauncherScene::RecentFill {
        "/home/user/src/permission-check"
    } else {
        "/home/user/src/api"
    };
    let entry = |cwd: &str, selection| {
        json!({
            "host": 1, "cwd": cwd, "canonical_cwd": cwd, "github_repo": null,
            "selection": selection, "created_at": 1, "creation_seq": null,
        })
    };
    json!({
        "launches": [
            entry("/home/user/src/api", json!({"harness": "claude", "permissions": "guarded"})),
            entry(yolo_folder, json!({"harness": "claude", "permissions": "yolo"})),
            entry("/home/user/src/api", json!({
                "harness": "claude", "permissions": "guarded", "effort": "high",
            })),
            entry("/home/user/src/build-tools", json!({
                "harness": "claude", "permissions": "guarded", "effort": "high", "model": "sonnet",
                "wrapper_prefix": ["with-endpoint", "--profile", "work", "--"]
            })),
        ],
        "folders": [{"host": 1, "display_cwd": "/home/user/src/build-tools", "canonical_cwd": "/home/user/src/build-tools",
                     "canonical_proven": true, "created_at": 1, "creation_seq": null}],
        "checkout_config_revision": if scene == LauncherScene::ManagedCheckout { CHECKOUT_REVISION } else { 1 },
    })
}

/// A setup saves the registration's ID; the current name comes from the separate catalog.
fn custom_recents_history() -> serde_json::Value {
    json!({
        "launches": [{
            "host": 1, "cwd": "/home/user/src/api", "canonical_cwd": "/home/user/src/api",
            "github_repo": null, "created_at": 1, "creation_seq": null,
            "selection": {"harness": "custom", "custom_agent": super::custom_agent().id},
        }],
        "folders": [], "checkout_config_revision": 1,
    })
}

/// One earlier Antigravity (Farhelm) setup in the scene's folder, which the wide pane lists as the draft's matching
/// recent setup, and one Claude setup the chosen agent filters out.
fn experimental_history() -> serde_json::Value {
    let entry = |selection| {
        json!({
            "host": 1, "cwd": "/home/user/src/api", "canonical_cwd": "/home/user/src/api", "github_repo": null,
            "selection": selection, "created_at": 1, "creation_seq": null,
        })
    };
    json!({
        "launches": [
            entry(json!({"harness": "antigravity-acp", "permissions": "guarded"})),
            entry(json!({"harness": "claude", "permissions": "guarded"})),
        ],
        "folders": [], "checkout_config_revision": 1,
    })
}

/// The row the experimental scenes picture, once it is drawn. The wide pane lists the recent setup first. The narrow
/// popover's result is known by its name, since its place follows the search order.
fn experimental_row(nodes: &[gpui::DriverNode], narrow: bool) -> Option<&gpui::DriverNode> {
    if !narrow {
        return recent_row(nodes, 0);
    }
    nodes.iter().find(|node| {
        node.element_id
            .as_deref()
            .is_some_and(|id| id.starts_with("launcher-search-option-"))
            && node.label.as_deref() == Some("Agent: Antigravity (Farhelm) · Experimental")
    })
}

/// Wait until the callout and the row's badge both paint, then go on to highlight the row. The narrow scene types
/// `antigravity` first, so the popover lists the agent type's result.
fn show_experimental(state: &SceneState, narrow: bool, window: &mut Window, cx: &mut App) {
    if narrow {
        let launcher =
            entry::open_launcher(window, cx).expect("the launcher is ready for the agent query");
        let field = launcher.read(cx).search_for_golden();
        if field.focus_handle(cx).is_focused(window) && field.text(cx).as_ref() != "antigravity" {
            field.edit_for_golden("antigravity", window, cx);
        }
    }
    let nodes = window.driver_nodes();
    let row = experimental_row(nodes, narrow).and_then(|node| node.element_id.as_deref());
    let badged = row.is_some_and(|row| {
        texts_within(nodes, row)
            .iter()
            .any(|line| line.text.as_ref() == EXPERIMENTAL_WORD && !line.visible_bounds.is_empty())
    });
    let warned = nodes.iter().any(|node| {
        node.element_id.as_deref() == Some("launcher-experimental-note")
            && !node.visible_bounds.is_empty()
    });
    state.after.set(Some(if badged && warned {
        highlight_experimental
    } else {
        answer_new_reads
    }));
}

/// Move the highlight onto the badged row. This is a stage of its own because it must run once: a key press on every
/// redraw would keep moving the highlight, and the scene would never settle.
fn highlight_experimental(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    let launcher = entry::open_launcher(window, cx).expect("the scene keeps its launcher open");
    assert!(
        launcher
            .read(cx)
            .search_for_golden()
            .focus_handle(cx)
            .is_focused(window),
        "the premise: Down goes to the command field"
    );
    press_down(window, cx);
    state.after.set(Some(expect_experimental));
}

/// Refuse a capture whose badged row is not the highlighted one, which would picture the amber badge again.
fn expect_experimental(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    _: &mut App,
) {
    let narrow = launcher_scene(state) == (LauncherScene::Experimental { narrow: true });
    let row = experimental_row(window.driver_nodes(), narrow);
    assert!(
        row.is_some_and(|node| node.selected == Some(true)),
        "one Down highlights the experimental row"
    );
}

/// The badge's word, as the launcher draws it.
const EXPERIMENTAL_WORD: &str = "Experimental";

/// Wait for the saved agent name to paint. The narrow popup gets the same entry by querying its ID.
fn show_custom_recents(
    state: &SceneState,
    scene: LauncherScene,
    window: &mut Window,
    cx: &mut App,
) {
    let narrow = scene == LauncherScene::NarrowCustomRecents;
    if narrow {
        let launcher =
            entry::open_launcher(window, cx).expect("the launcher is ready for the ID query");
        let field = launcher.read(cx).search_for_golden();
        if field.focus_handle(cx).is_focused(window)
            && field.text(cx).as_ref() != "recent:acme-code"
        {
            field.edit_for_golden("recent:acme-code", window, cx);
        }
    }
    let nodes = window.driver_nodes();
    // A row's id names its setup, not its slot, so the first one is found by position.
    let row = if narrow {
        search_option(nodes, 0)
    } else {
        recent_row(nodes, 0)
    }
    .and_then(|node| node.element_id.as_deref().map(str::to_owned));
    if !row.is_some_and(|row| {
        texts_within(nodes, &row)
            .iter()
            .any(|line| line.text.contains("Acme Code") && !line.visible_bounds.is_empty())
    }) {
        state.after.set(Some(answer_new_reads));
    }
}

/// Apply a recent setup with the pointer so its source pill and the editor's restored focus are both real.
fn apply_fixture_setup(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    let row = recent_row(window.driver_nodes(), 0)
        .and_then(|node| node.element_id.as_deref().map(str::to_owned))
        .expect("the fixture's recent setup is drawn");
    assert!(click_control(window, cx, &row));
    state.after.set(Some(type_launcher_query));
}

/// Let the real text input's change event open the results. No fixture draws a substitute list.
fn type_launcher_query(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    let launcher = entry::open_launcher(window, cx).expect("the launcher is open for typing");
    let field = launcher.read(cx).search_for_golden();
    assert!(
        field.focus_handle(cx).is_focused(window),
        "the command editor is ready for the query"
    );
    let (query, stage): (&str, super::AfterDrawn) = match launcher_scene(state) {
        LauncherScene::Narrow => ("tl:", wait_for_launcher_results),
        LauncherScene::RepositoryHistoryFailure => {
            ("gh:acme/", wait_for_repository_history_failure)
        }
        LauncherScene::RenamedCustomSearch => ("acme-code", rename_highlighted_custom_agent),
        LauncherScene::StaleChoice => ("tl:Bench", click_withdrawn_template),
        LauncherScene::RecentFill => ("recent:permission-check", wait_for_recent_fill),
        LauncherScene::RecentFlags { narrow: true } => ("recent:codex", highlight_recent_flags),
        _ => ("build", wait_for_launcher_results),
    };
    if field.text(cx).as_ref() != query {
        field.edit_for_golden(query, window, cx);
    }
    state.after.set(Some(stage));
}

/// Capture only once the read's failure is visible, since the same empty list also has a loading state.
fn wait_for_repository_history_failure(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    _: &mut App,
) {
    if !window.driver_nodes().iter().any(|node| {
        node.element_id.as_deref() == Some("launcher-search-message")
            && node.label.as_deref()
                == Some("Couldn't load recent repositories. Type owner/repo directly.")
            && !node.visible_bounds.is_empty()
    }) {
        state.after.set(Some(wait_for_repository_history_failure));
    }
}

/// Wait for both candidate rows, then move the highlight once. Keep the key outside the readiness retry so it
/// cannot keep the headless queue drawing while a fixture is missing its intended selection.
fn highlight_recent_flags(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    let LauncherScene::RecentFlags { narrow } = launcher_scene(state) else {
        unreachable!("only the saved flags scenes highlight these rows");
    };
    for (index, policy) in ["review-only", "ask-every-time"].into_iter().enumerate() {
        let nodes = window.driver_nodes();
        // A row's id names its setup in either list, so the rows are read by position.
        let row = if narrow {
            search_option(nodes, index)
        } else {
            recent_row(nodes, index)
        };
        let Some(row) = row.filter(|node| !node.visible_bounds.is_empty()) else {
            state.after.set(Some(highlight_recent_flags));
            return;
        };
        assert!(
            row.label
                .as_deref()
                .is_some_and(|label| label.contains(policy))
        );
    }
    let launcher = entry::open_launcher(window, cx).expect("Recent belongs to the launcher");
    assert!(
        launcher
            .read(cx)
            .search_for_golden()
            .focus_handle(cx)
            .is_focused(window)
    );
    press_down(window, cx);
    state.after.set(Some(expect_recent_flags));
}

/// Inspect the painted bounds of the wrapped flag text. A clipped last line still has the full accessible label.
fn expect_recent_flags(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    let narrow = launcher_scene(state) == (LauncherScene::RecentFlags { narrow: true });
    let nodes = window.driver_nodes();
    let (row, last) = if narrow {
        (search_option(nodes, 1), "--policy=ask-every-time")
    } else {
        (recent_row(nodes, 0), "--policy=review-only")
    };
    assert!(row.is_some_and(|node| node.selected == Some(true)));
    let blocks = texts_within(nodes, "launcher-recent-permission-flags");
    let flags = blocks
        .iter()
        .find(|block| block.text.contains(last))
        .expect("the highlighted setup supplies its last argument");
    assert!(
        flags.bounds.size.height > crate::theme::metrics::TEXT_SM * 2.,
        "the long flag list wraps: {flags:?}"
    );
    assert_eq!(
        flags.visible_bounds, flags.bounds,
        "the flag tail remains in view"
    );
    let launcher = entry::open_launcher(window, cx).expect("Recent belongs to the launcher");
    assert!(
        launcher
            .read(cx)
            .search_for_golden()
            .focus_handle(cx)
            .is_focused(window)
    );
}

/// Drive the command editor's real Down binding without moving focus or simulating a pick.
fn press_down(window: &mut Window, cx: &mut App) {
    window.dispatch_event(
        gpui::PlatformInput::KeyDown(gpui::KeyDownEvent {
            native_key: None,
            keystroke: gpui::Keystroke::parse("down").expect("valid key"),
            is_held: false,
            prefer_character_input: false,
        }),
        cx,
    );
}

/// Set an explicit choice before the rename, since the query's default would highlight a sole result anyway.
fn rename_highlighted_custom_agent(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(row) = search_option(window.driver_nodes(), 0) else {
        state.after.set(Some(rename_highlighted_custom_agent));
        return;
    };
    assert!(
        row.label
            .as_deref()
            .is_some_and(|label| label.starts_with("Acme Code"))
    );
    let launcher = entry::open_launcher(window, cx).expect("the search result belongs to New");
    assert!(!launcher.read(cx).has_explicit_search_choice());
    press_down(window, cx);
    assert!(launcher.read(cx).has_explicit_search_choice());
    let mut agent = super::custom_agent();
    agent.display_name = "New Acme".into();
    let mut keep = state.keep.borrow_mut();
    let helm = keep
        .iter_mut()
        .find_map(|kept| kept.downcast_mut::<FakeHelm>())
        .expect("the launcher keeps its fake helm");
    helm.push(CollectionChanges {
        collection: Collection::CustomAgents,
        meta: meta(&[&agent.id]),
        upsert: vec![KeyedEntry {
            key: agent.id.clone(),
            value: serde_json::to_value(agent).expect("the renamed fixture serializes"),
        }],
        remove: Vec::new(),
    });
    state.after.set(Some(wait_for_renamed_custom_agent));
}

/// Capture after the new name arrives, with the existing highlight still attached to that result.
fn wait_for_renamed_custom_agent(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    _: &mut App,
) {
    if !search_option(window.driver_nodes(), 0).is_some_and(|node| {
        node.label
            .as_deref()
            .is_some_and(|label| label.starts_with("New Acme"))
            && node.selected == Some(true)
            && !node.visible_bounds.is_empty()
    }) {
        state.after.set(Some(wait_for_renamed_custom_agent));
    }
}

/// Dispatch the click against the template's last frame after its removal has reached the store.
fn click_withdrawn_template(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(row) = search_option(window.driver_nodes(), 0)
        .filter(|node| {
            node.label.as_deref() == Some("Template: Bench run") && !node.visible_bounds.is_empty()
        })
        .and_then(|node| node.element_id.clone())
    else {
        state.after.set(Some(click_withdrawn_template));
        return;
    };
    withdraw_presented_choice::<LaunchTemplate>("Bench run", cx);
    assert!(click_control(window, cx, &row));
    state.after.set(Some(wait_for_stale_choice_warning));
}

/// Capture after both the refusal and the retained query have painted, with the form uncovered.
fn wait_for_stale_choice_warning(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    _: &mut App,
) {
    let nodes = window.driver_nodes();
    let visible_warning = nodes.iter().any(|node| {
        node.element_id.as_deref() == Some("launcher-search-refusal")
            && node.label.as_deref()
                == Some("That option is no longer available. Pick another from the list.")
            && !node.visible_bounds.is_empty()
    });
    if !visible_warning {
        state.after.set(Some(wait_for_stale_choice_warning));
        return;
    }
    assert!(!nodes.iter().any(|node| {
        matches!(
            node.element_id.as_deref(),
            Some("launcher-command-pane" | "launcher-search-results")
        )
    }));
    assert!(
        texts_within(nodes, "launcher-search-row")
            .iter()
            .any(|line| line.text.as_ref() == "tl:Bench" && !line.visible_bounds.is_empty()),
        "the original query remains visible"
    );
}

/// The frame must include the actual results and the pane only when there is room for both columns.
fn wait_for_launcher_results(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    _: &mut App,
) {
    let shown = |id: &str| {
        window
            .driver_nodes()
            .iter()
            .any(|node| node.element_id.as_deref() == Some(id))
    };
    if search_option(window.driver_nodes(), 0).is_none() {
        state.after.set(Some(wait_for_launcher_results));
    } else {
        let wide = launcher_scene(state) != LauncherScene::Narrow;
        assert_eq!(shown("launcher-command-pane"), wide);
        if wide {
            assert!(
                shown("launcher-provenance-label"),
                "the recent setup filled the form"
            );
            assert!(
                shown("launcher-search-group-Folders")
                    && shown("launcher-search-group-Recent setups"),
                "the typed scene includes both folder and recent history"
            );
        }
    }
}

/// Only a selected YOLO setup with its fill action in view proves this scene's wording and contrast.
fn wait_for_recent_fill(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    _: &mut App,
) {
    let nodes = window.driver_nodes();
    if let Some(cap) = nodes.iter().find(|node| {
        node.element_id.as_deref() == Some("launcher-recent-enter")
            && !node.visible_bounds.is_empty()
    }) {
        assert_eq!(cap.label.as_deref(), Some("⏎ Fill"));
        let row = search_option(nodes, 0)
            .and_then(|node| node.element_id.clone())
            .expect("the filled setup is the first result");
        assert!(
            texts_within(nodes, &row)
                .iter()
                .any(|line| { line.text.as_ref() == "YOLO" && !line.visible_bounds.is_empty() })
        );
    } else {
        state.after.set(Some(wait_for_recent_fill));
    }
}

/// Set YOLO as an ordinary form edit, then use the main action after the next frame knows the selection.
fn choose_yolo(_: &Entity<SessionList>, state: &SceneState, window: &mut Window, cx: &mut App) {
    assert!(click_control(window, cx, "launcher-permissions-YOLO"));
    state.after.set(Some(press_launch_for_yolo));
}

fn press_launch_for_yolo(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    assert!(click_control(window, cx, "launcher-launch"));
    state.after.set(Some(answer_yolo_launch));
}

/// The launcher hides while the create or replacement is pending. The fake must give the refusal the real helm sends to
/// bring it back with its confirmation, and to let the operation release its handle to the launcher.
fn answer_yolo_launch(_: &Entity<SessionList>, state: &SceneState, _: &mut Window, _: &mut App) {
    let scene = launcher_scene(state);
    let mut keep = state.keep.borrow_mut();
    let helm = keep
        .iter_mut()
        .find_map(|kept| kept.downcast_mut::<FakeHelm>())
        .expect("the YOLO scene keeps its fake helm");
    let mut answered = false;
    let replace = scene == LauncherScene::ReplaceYolo;
    let launch_path = if replace {
        "/api/sessions/a/replace"
    } else {
        "/api/sessions"
    };
    for command in helm.commands() {
        if command.path == launch_path {
            let body = command.body.expect("the create sent its launch choices");
            if replace {
                assert_eq!(body["with"]["launch"]["permissions"], json!("yolo"));
            } else if scene == LauncherScene::CustomYolo {
                assert_eq!(body["launch"]["custom_agent"], json!("acme-code"));
            } else {
                assert_eq!(body["launch"]["permissions"], json!("yolo"));
            }
            assert_eq!(body["confirm_yolo"], json!(false));
            helm.reply_marked(
                command.id,
                409,
                vec![HelmMarker::YoloConfirmation],
                Some(json!("YOLO launches on this host need confirmation")),
            );
            answered = true;
        } else {
            helm.reply(command.id, 200, None);
        }
    }
    state.after.set(Some(if answered {
        wait_for_yolo_question
    } else {
        answer_yolo_launch
    }));
}

/// Require the real answers in the pinned question before capturing the launcher.
fn wait_for_yolo_question(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    let nodes = window.driver_nodes();
    let shown = |id| {
        nodes
            .iter()
            .any(|node| node.element_id.as_deref() == Some(id))
    };
    let companion = if launcher_scene(state) == LauncherScene::ReplaceYolo {
        "launcher-source-warning"
    } else {
        "launcher-command-pane"
    };
    if !shown("prompt-confirm") || !shown(companion) {
        state.after.set(Some(wait_for_yolo_question));
    } else if launcher_scene(state) == LauncherScene::YoloSavePanelRefusal {
        assert!(click_control(window, cx, "launcher-save-template"));
        state.after.set(Some(answer_permanent_with_save_panel));
    } else if launcher_scene(state) == LauncherScene::YoloSettingSaved {
        window.simulate_next_frame(cx);
        assert!(click_control(window, cx, "prompt-alternative-1"));
        state.after.set(Some(reply_to_permanent_after_reconnect));
    }
}

/// Answer only after Save as template is present and the question has recorded its current launchability.
fn answer_permanent_with_save_panel(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    if !window.driver_nodes().iter().any(|node| {
        node.element_id.as_deref() == Some("save-template-panel") && !node.visible_bounds.is_empty()
    }) {
        state.after.set(Some(answer_permanent_with_save_panel));
        return;
    }
    window.simulate_next_frame(cx);
    assert!(click_control(window, cx, "prompt-alternative-1"));
    state.after.set(Some(wait_for_stale_permanent_refusal));
}

/// Reconnect the same installation after the host write dispatches. Its setting can be saved even though the
/// launch request's recorded connection is stale.
fn reply_to_permanent_after_reconnect(
    _: &Entity<SessionList>,
    state: &SceneState,
    _: &mut Window,
    cx: &mut App,
) {
    let mut keep = state.keep.borrow_mut();
    let helm = keep
        .iter_mut()
        .find_map(|item| item.downcast_mut::<FakeHelm>())
        .expect("the launcher scene keeps its fake helm");
    let mut answered = false;
    for command in helm.commands() {
        assert_ne!(command.path, "/api/sessions");
        if command.path == "/api/hosts/1/yolo-without-asking" {
            let store = crate::session::current_store(cx).expect("the launcher has a store");
            let collections = store.read(cx).collections();
            let mut host = collections
                .get::<HostView>("1")
                .expect("host 1 is present")
                .clone();
            assert!(host.identity.is_some(), "the installation stays verified");
            host.incarnation += 1;
            let changes = farhelm_helm_client::collections::decode_changes(CollectionChanges {
                collection: Collection::Hosts,
                meta: collections
                    .meta(Collection::Hosts)
                    .expect("host order")
                    .clone(),
                upsert: vec![KeyedEntry {
                    key: "1".into(),
                    value: serde_json::to_value(host).unwrap(),
                }],
                remove: Vec::new(),
            })
            .expect("the fixture publishes a new incarnation");
            store.update(cx, |store, cx| store.apply(&changes, cx));
            helm.reply(command.id, 200, Some(json!({})));
            answered = true;
        } else {
            helm.reply(command.id, 200, None);
        }
    }
    state.after.set(Some(if answered {
        wait_for_stale_permanent_refusal
    } else {
        reply_to_permanent_after_reconnect
    }));
}

/// A closed prompt and a visible notice establish the frame's outcome in both permanent-answer scenes.
fn wait_for_stale_permanent_refusal(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    let save_panel = launcher_scene(state) == LauncherScene::YoloSavePanelRefusal;
    let (id, words) = if save_panel {
        (
            "launcher-refusal",
            "Finish or cancel saving the template before launching.",
        )
    } else {
        (
            "launcher-yolo-setting-saved",
            "will now start YOLO sessions without asking. Your session settings changed while \
             saving, so review them before launching.",
        )
    };
    let nodes = window.driver_nodes();
    if !nodes.iter().any(|node| {
        node.element_id.as_deref() == Some(id)
            && node
                .label
                .as_deref()
                .is_some_and(|label| label.ends_with(words))
            && !node.visible_bounds.is_empty()
    }) {
        state.after.set(Some(wait_for_stale_permanent_refusal));
        return;
    }
    assert!(
        !nodes
            .iter()
            .any(|node| node.element_id.as_deref() == Some("prompt-confirm"))
    );
    if save_panel {
        let body = nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some("launcher-body"))
            .expect("the Save panel is in the scrollable launcher form");
        let panel = nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some("save-template-panel"))
            .expect("the refusal leaves Save as template open");
        let beyond = panel.bounds.bottom() + px(12.) - body.visible_bounds.bottom();
        if beyond > px(1.) {
            let body = body.visible_bounds;
            window.dispatch_event(
                gpui::PlatformInput::Scroll(gpui::ScrollEvent {
                    position: point(body.left() + px(8.), body.center().y),
                    delta: gpui::ScrollDelta::Pixels(point(px(0.), -beyond)),
                    ..Default::default()
                }),
                cx,
            );
            state.after.set(Some(wait_for_stale_permanent_refusal));
            return;
        }
        // Keep the way out of the refusal in the captured frame with the explanation.
        for action in ["save-template-save", "save-template-cancel"] {
            let button = nodes
                .iter()
                .find(|node| node.element_id.as_deref() == Some(action))
                .expect(action);
            assert_eq!(button.visible_bounds, button.bounds, "{action} is clipped");
            assert!(!button.visible_bounds.is_empty(), "{action} is hidden");
        }
    }
}

/// Use the drawn Host control's bounds so the golden exercises the menu's regular anchor and focus.
fn open_host_menu(_: &Entity<SessionList>, state: &SceneState, window: &mut Window, cx: &mut App) {
    if click_control(window, cx, "launcher-host") {
        state.after.set(Some(wait_for_environment_rows));
    } else {
        state.after.set(Some(open_host_menu));
    }
}

/// Both environment options must actually be in the rendered menu before either scenario advances.
fn wait_for_environment_rows(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    let sandbox_shown = window
        .driver_nodes()
        .iter()
        .any(|node| node.element_id.as_deref() == Some("launcher-host-option-New sandbox"));
    let container_shown = window
        .driver_nodes()
        .iter()
        .any(|node| node.element_id.as_deref() == Some("launcher-host-option-New container"));
    if !sandbox_shown || !container_shown {
        state.after.set(Some(wait_for_environment_rows));
    } else if matches!(launcher_scene(state), LauncherScene::Container { .. }) {
        assert!(click_control(
            window,
            cx,
            "launcher-host-option-New container"
        ));
        state.after.set(Some(wait_for_container));
    }
}

const CONTAINER_READY_NOTE: &str = "Ready on Local (this machine)";

/// A visible Recipe field can still accompany an unsettled check. Require the whole ready sentence to be painted
/// before capturing either appearance, since the status node can carry a label while its text is clipped.
fn wait_for_container(
    _: &Entity<SessionList>,
    state: &SceneState,
    window: &mut Window,
    _: &mut App,
) {
    let nodes = window.driver_nodes();
    let ready_status = nodes.iter().any(|node| {
        node.element_id.as_deref() == Some("launcher-place-note")
            && node.label.as_deref() == Some(CONTAINER_READY_NOTE)
            && !node.visible_bounds.is_empty()
    });
    let ready_shown = ready_status
        && texts_within(nodes, "launcher-place-note")
            .iter()
            .any(|line| {
                // HostSentence isolates host text for display. The isolates do not change the words being checked.
                line.text.replace(['\u{2066}', '\u{2069}'], "") == CONTAINER_READY_NOTE
                    && !line.visible_bounds.is_empty()
                    && line.visible_bounds == line.bounds
            });
    if ready_shown {
        let recipe = nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some("launcher-recipe"))
            .expect("the ready note belongs to a drawn Recipe field");
        assert_eq!(
            recipe.value.as_deref(),
            Some("Development"),
            "the fixture recipe was available when New container was picked"
        );
        assert!(nodes.iter().any(|node| {
            node.element_id.as_deref() == Some("launcher-environment-notice")
                && node.label.as_deref()
                    == Some("Deleting the last session removes this container and its files.")
                && !node.visible_bounds.is_empty()
        }));
    } else {
        state.after.set(Some(wait_for_container));
    }
}

/// On staging exhaustion, show whether the chosen host and recipe reached their ready status and whether its
/// painted text was clipped. The same staging budget still governs the menu and launcher interactions.
pub(super) fn container_staging_status(state: &SceneState, window: &Window) -> Option<String> {
    if !state.keep.borrow().iter().any(|item| {
        matches!(
            item.downcast_ref::<LauncherScene>(),
            Some(LauncherScene::Container { .. })
        )
    }) {
        return None;
    }
    let nodes = window.driver_nodes();
    let find = |id| {
        nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some(id))
    };
    let host = find("launcher-container-host").and_then(|node| node.value.as_deref());
    let recipe = find("launcher-recipe").and_then(|node| node.value.as_deref());
    let status = find("launcher-place-note").and_then(|node| node.label.as_deref());
    let painted = find("launcher-place-note").map(|_| texts_within(nodes, "launcher-place-note"));
    Some(format!(
        "expected to paint {CONTAINER_READY_NOTE:?} with the Development recipe. Host {host:?}, recipe {recipe:?}, status {status:?}, painted lines {painted:?}"
    ))
}

/// The capture must contain the recipe and the whole Folder invitation in the same frame. The driver's text bounds
/// catch a status line that exists in the layout but is clipped below the scrolling form.
fn assert_unselected_sandbox_checkout(window: &Window) {
    let nodes = window.driver_nodes();
    assert!(
        nodes.iter().any(|node| {
            node.element_id.as_deref() == Some("launcher-repository-row")
                && !node.visible_bounds.is_empty()
        }),
        "the Repository field is visible with Managed checkout selected"
    );
    let recipe = nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some("launcher-recipe"))
        .expect("a new sandbox has a Recipe field");
    assert_eq!(recipe.value.as_deref(), Some(BUILT_RECIPE));
    let recipe_lines = texts_within(nodes, "launcher-recipe");
    assert!(
        recipe_lines.iter().any(|line| {
            painted_words(&line.text).starts_with("Development") && !line.visible_bounds.is_empty()
        }),
        "Managed checkout shows the Development sandbox recipe. Painted lines: {recipe_lines:?}"
    );
    let lines = texts_within(nodes, "launcher-preview");
    assert!(
        lines.iter().any(|line| {
            line.text.as_ref() == "Select a repository"
                && !line.visible_bounds.is_empty()
                && line.visible_bounds == line.bounds
        }),
        "the Folder status shows the whole repository invitation. Painted lines: {lines:?}"
    );
}

fn click_control(window: &mut Window, cx: &mut App, id: &str) -> bool {
    let Some(center) = window
        .driver_nodes()
        .iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .map(|node| node.bounds.center())
    else {
        return false;
    };
    click_before_redraw(center, window, cx);
    // Park the pointer away from the form so its delayed hover help does not cover the controls being captured.
    window.dispatch_event(
        gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
            position: point(px(1.), px(1.)),
            modifiers: gpui::Modifiers::default(),
            pressed_button: None,
        }),
        cx,
    );
    true
}
