//! Tests of a host's actions menu as the Hosts panel opens it: what it offers on a remote host and on the helm's own
//! machine, what its greyed Update does (nothing) and what that Update does in the installed desktop app (asks the
//! app's updater to check), the header of a host that reports no build, Settings and Remove
//! waiting for the host's own work, which hosts offer Remove, where focus goes, also when Down or Up on the closed
//! toggle opens the menu, an open menu following its row through what the helm pushes until its host goes, an open
//! menu closing when its commands change and for no other change, and which commands wait for a session launch.
//!
//! The panel runs over the helm client's fake, most tests with the reference screens' three hosts (the local host as
//! 1, `build-box` as 2, `gpu-1` as 3), and the menu is opened by clicking a row's toggle. Every step ends in one of
//! the shared harness's step helpers, so the focus and layer invariants are checked after each.
//!
//! The last section runs the real main view instead ([`main_view`]), for what the menu does beside the session list
//! and the host rail: Add host and the rail's Settings gear opened over an open menu, and the dialogs an avatar's
//! menu opens.

use farhelm_helm_client::collections::decode_changes;
use farhelm_helm_client::fake::FakeHelm;
use farhelm_helm_client::{ApiPath, Method};
use farhelm_input_mapping::Platform;
use farhelm_proto::provisioning::{
    PlanStepPath, ProvisioningOperation, ProvisioningView, RunStatus, StepStatus,
};
use farhelm_proto::ui_channel::{
    Availability, Collection, CollectionChanges, HostStateView, HostView,
};
use gpui::{App, DriverNode, Role, TestAppContext, VisualTestContext, Window, px, size};

use super::{HostKind, settings_words};
use crate::actions::THIS_PLATFORM;
use crate::hosts::progress::tests::step;
use crate::hosts::tests::{
    aliased, answer, connected, connected_with, connecting, host, hosts, local_down, open_panel,
    open_panel_in_column, progress, reference_hosts, run, start_work,
};
use crate::layers;
use crate::operations::{Command, OpKey, Work};
use crate::session;
use crate::session_list::host_rail::tests::hover_help;
use crate::session_list::menu::LAUNCH_PENDING;
use crate::test_support::{self, any_open, bounds, center, click, focused_id, frame, keys};

/// Both the menu and hover help must agree with the controls the
/// dialog can offer, even when this build doesn't recognize a new kind.
#[test]
fn settings_advertises_connection_only_for_ssh_and_appearance_only_for_known_hosts() {
    for kind in [
        HostKind::Local,
        HostKind::Ssh,
        HostKind::Tensorlake,
        HostKind::Podman,
        HostKind::Unrecognized,
    ] {
        let (description, help) = settings_words(kind);
        for words in [description, help] {
            assert_eq!(
                words.to_lowercase().contains("connection"),
                kind.edits_destination(),
                "{words}"
            );
            assert_eq!(
                words.contains("appearance"),
                kind.supports_appearance(),
                "{words}"
            );
        }
    }
}

/// The greyed Update's line on this build's platform, written out rather than read from
/// [`crate::hosts::offers::Update::description`], so a menu that drew another platform's words fails on whichever
/// platform runs the test.
fn greyed_reason() -> &'static str {
    match THIS_PLATFORM {
        Platform::Mac => "Run the installer again to update this machine",
        Platform::Linux => "Install a newer Farhelm on this machine to update it",
    }
}

/// The panel over the reference hosts in a window as large as the reference screens', with nothing open.
fn open_hosts(
    cx: &mut TestAppContext,
) -> (farhelm_helm_client::fake::FakeHelm, &mut VisualTestContext) {
    let (helm, _, cx) = open_panel(cx, vec![hosts(&reference_hosts())]);
    cx.simulate_resize(size(px(1600.), px(1000.)));
    test_support::settle(cx);
    (helm, cx)
}

/// The node drawn under `id`, if any.
fn node(nodes: &[DriverNode], id: &str) -> Option<DriverNode> {
    nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .cloned()
}

/// What a screen reader gets for what was drawn under `id` ([`crate::test_support::spoken`]); fails if that is nothing.
fn label(nodes: &[DriverNode], id: &str) -> String {
    match node(nodes, id).and_then(|node| crate::test_support::spoken(&node).map(str::to_owned)) {
        Some(label) => label,
        None => panic!("{id} was not drawn with text a screen reader reads"),
    }
}

/// Every line of text the window painted, joined with single spaces.
fn painted(nodes: &[DriverNode]) -> String {
    let lines: Vec<String> = nodes
        .iter()
        .flat_map(|node| node.texts.iter().map(|line| line.text.to_string()))
        .collect();
    lines
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Why this matters: the menu is how a user reaches a host's settings, updates it and removes it, and what it lists
/// must be what the offers rule says for that host, so a remote host shows no command this build cannot carry out yet.
/// Its header names the host and where it is, and focus starts on its first command, Retry, as the old menu's did.
/// Specified: a click on `build-box`'s toggle opens the menu beside it, named "Host actions for build-box", its header
/// reading "dev@build-box · Farhelm 0.0.0-unreleased", offering Retry, which holds focus, Update, then Settings, then
/// Uninstall ("Remove Farhelm but keep its data on the host") and Remove ("Forget this host"); Escape closes it with
/// focus on the toggle. (That Update and Remove act is `hosts::update`'s and
/// `hosts::remove`'s tests'.)
#[gpui::test]
fn a_remote_hosts_toggle_opens_a_menu_starting_on_retry(cx: &mut TestAppContext) {
    let (_helm, cx) = open_hosts(cx);
    assert_eq!(
        label(&frame(cx), "host-menu-toggle-2"),
        "Host actions for build-box"
    );
    click(cx, "host-menu-toggle-2");
    let nodes = frame(cx);
    assert!(node(&nodes, "host-menu").is_some(), "the menu opened");
    assert_eq!(
        label(&nodes, "host-menu-items"),
        "Host actions for build-box"
    );
    assert_eq!(
        label(&nodes, "host-menu-summary-2"),
        "dev@build-box · Farhelm 0.0.0-unreleased"
    );
    let settings = node(&nodes, "host-menu-settings").expect("Settings is offered");
    assert_eq!(
        (settings.role, settings.label.map(|label| label.to_string())),
        (Some(Role::MenuItem), Some("Settings".to_owned()))
    );
    let remove = node(&nodes, "host-menu-remove").expect("Remove is offered");
    assert_eq!(
        (remove.role, remove.label.map(|label| label.to_string())),
        (Some(Role::MenuItem), Some("Remove".to_owned()))
    );
    assert!(painted(&nodes).contains("Forget this host"));
    let uninstall = node(&nodes, "host-menu-uninstall").expect("Uninstall is offered");
    assert_eq!(
        (
            uninstall.role,
            uninstall.label.map(|label| label.to_string())
        ),
        (Some(Role::MenuItem), Some("Uninstall".to_owned()))
    );
    assert!(painted(&nodes).contains("Remove Farhelm but keep its data on the host"));
    assert!(
        bounds(cx, "host-menu-uninstall").origin.y > bounds(cx, "host-menu-settings").origin.y
            && bounds(cx, "host-menu-remove").origin.y > bounds(cx, "host-menu-uninstall").origin.y,
        "Uninstall and then Remove come after Settings"
    );
    let update = node(&nodes, "host-menu-update").expect("Update is offered");
    assert_eq!(
        (update.role, update.label.map(|label| label.to_string())),
        (Some(Role::MenuItem), Some("Update".to_owned()))
    );
    assert!(
        bounds(cx, "host-menu-update").origin.y < bounds(cx, "host-menu-settings").origin.y,
        "Update comes before Settings"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-retry"));

    keys(cx, "escape");
    assert!(!any_open(cx), "Escape closed it");
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-toggle-2"));
}

/// The host menu used to ignore both keys. On a remote host, End should reach Remove in one press
/// without activating it, and Home should take the highlight back to Retry (R-D7J94).
#[gpui::test]
fn home_and_end_jump_between_retry_and_remove(cx: &mut TestAppContext) {
    let (_helm, cx) = open_hosts(cx);
    click(cx, "host-menu-toggle-2");
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-retry"));
    keys(cx, "end");
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-remove"));
    keys(cx, "home");
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-retry"));
}

/// Why this matters: the toggle is a disclosure control, so a second press on it while its menu is open must close the
/// menu, as the old toggle's did, rather than leave it open or close and reopen it in one click. The panel sits in a
/// sidebar-wide column, as in the app: filling a wide window, it would put the toggle at the window's edge, where the
/// menu, kept inside the window, covers it and takes the second press. Specified: a click on `build-box`'s toggle opens
/// its menu, beside and clear of the toggle; a second click on the toggle closes it.
#[gpui::test]
fn a_second_press_on_the_toggle_closes_its_menu(cx: &mut TestAppContext) {
    let (_helm, _, cx) = open_panel_in_column(cx, vec![hosts(&reference_hosts())]);
    cx.simulate_resize(size(px(1600.), px(1000.)));
    test_support::settle(cx);
    click(cx, "host-menu-toggle-2");
    assert!(any_open(cx), "the premise: the first press opened the menu");
    let (toggle, menu) = (center(cx, "host-menu-toggle-2"), bounds(cx, "host-menu"));
    assert!(
        !menu.contains(&toggle),
        "the premise: the menu {menu:?} leaves the toggle's center {toggle:?} clear"
    );
    click(cx, "host-menu-toggle-2");
    assert!(!any_open(cx), "the second press closed it");
}

/// Why this matters: R-DK175: closing something the user opened returns focus to where it was before it opened, on
/// every platform, including those where clicking the button that opened it did not move focus to the button. On macOS
/// a click leaves the toggle unfocused, so the menu, which names the toggle, must not hand focus to it. Specified:
/// under macOS's click rule, with focus away from `build-box`'s toggle, a click on the toggle opens its menu and Escape
/// closes it with focus back where it was before the click.
#[gpui::test]
fn escape_on_the_menu_returns_focus_where_it_was_under_the_macos_click_rule(
    cx: &mut TestAppContext,
) {
    let (_helm, _, cx) = open_panel_in_column(cx, vec![hosts(&reference_hosts())]);
    cx.simulate_resize(size(px(1600.), px(1000.)));
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    test_support::settle(cx);
    assert_ne!(
        focused_id(cx).as_deref(),
        Some("host-menu-toggle-2"),
        "the premise: the toggle is unfocused before the click"
    );
    let before = focused_id(cx);
    click(cx, "host-menu-toggle-2");
    assert!(any_open(cx), "the premise: the menu opened");
    keys(cx, "escape");
    assert!(!any_open(cx));
    assert_eq!(focused_id(cx), before);
}

/// Why this matters: the helm refuses to update its own machine, which is updated by running the installer again, so
/// the local row's Update is shown greyed with that reason and must never send anything (`provisioning.spec.ts`, "the
/// local row's update is greyed out, points at the installer, and sends nothing"). Focus must not start on it: a greyed
/// command draws no highlight, so a menu opening there showed no mark of where Enter would go (the old menu opened on
/// Retry, ahead of it, as this one does). Specified: the local host's menu reads "Local host · Farhelm ..." and offers
/// Retry, Update, then Settings, and neither Remove nor Uninstall; focus starts on Retry, and Down reaches the greyed
/// Update, as the old menu's arrows reached it; its line gives this platform's way to update the machine, "Run the
/// installer again to update this machine" on macOS and "Install a newer Farhelm on this machine to update it" on
/// Linux; clicking it and pressing Enter on it send nothing and leave the menu open.
#[gpui::test]
fn the_local_hosts_greyed_update_says_why_and_sends_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx);
    click(cx, "host-menu-toggle-1");
    let nodes = frame(cx);
    assert_eq!(
        label(&nodes, "host-menu-summary-1"),
        "Local host · Farhelm 0.0.0-unreleased"
    );
    assert!(node(&nodes, "host-menu-update").is_some());
    assert!(node(&nodes, "host-menu-settings").is_some());
    assert!(
        node(&nodes, "host-menu-remove").is_none(),
        "the helm's own machine is never removed"
    );
    assert!(
        node(&nodes, "host-menu-uninstall").is_none(),
        "nor uninstalled from the panel: `farhelm uninstall` there does it"
    );
    assert!(painted(&nodes).contains(greyed_reason()));
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-retry"));
    keys(cx, "down");
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-update"));

    click(cx, "host-menu-update");
    keys(cx, "enter");
    assert!(helm.commands().is_empty(), "the greyed Update sent nothing");
    assert!(any_open(cx), "and the menu stayed open");
}

/// Why this matters: in the installed desktop app the local row's Update is the app's own update check (R-TSR6T:
/// "in the installed desktop app the local row always offers Update, and choosing it checks for a newer release and
/// installs it"), one of the on-demand routes R-A2W40 lists beside the version readout and the ? menu. It
/// must reach the updater and never the helm, which refuses to update its own machine. Specified: with a fake updater
/// kept as the app's, the local host's menu shows "Check for a newer Farhelm and install it" in place of the installer
/// line, and Down from Retry, where focus starts, reaches Update; Enter on it asks the updater for one check, sends
/// the helm nothing, and closes the menu with focus back on its toggle.
#[gpui::test]
fn in_the_desktop_app_the_local_hosts_update_asks_the_updater_to_check(cx: &mut TestAppContext) {
    use crate::desktop::updates::fake::{Feed, Seen, fake_host};
    let (mut helm, cx) = open_hosts(cx);
    let (feed, seen) = (
        std::rc::Rc::new(Feed::default()),
        std::rc::Rc::new(Seen::default()),
    );
    cx.update(|_, cx| crate::desktop::updates::keep(Some(fake_host(&feed, &seen, false)), cx));
    click(cx, "host-menu-toggle-1");
    let nodes = frame(cx);
    assert!(node(&nodes, "host-menu-update").is_some());
    let text = painted(&nodes);
    assert!(text.contains("Check for a newer Farhelm and install it"));
    assert!(!text.contains(greyed_reason()));
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-retry"));
    keys(cx, "down");
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-update"));

    keys(cx, "enter");
    assert_eq!(seen.checks.get(), 1, "the updater was asked to check once");
    assert!(helm.commands().is_empty(), "the helm was sent nothing");
    assert!(!any_open(cx), "the menu closed");
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-toggle-1"));
}

/// The title follows the alias. The summary still needs to identify the exact resource the menu acts on.
/// A real container destination catches a menu that would expose the helm's internal transport coordinate.
#[gpui::test]
fn an_environment_menu_names_the_resource_below_the_alias(cx: &mut TestAppContext) {
    use crate::hosts::identity::tests::listed_environment;
    use crate::session_list::environment_tests::Provider;

    let mut container = listed_environment(Provider::Container);
    assert_eq!(
        container.destination.as_deref(),
        Some("podman:farhelm-sess-dev-a12f")
    );
    container.name = "Builder".into();
    container.alias = Some(container.name.clone());
    let (_helm, _, cx) =
        open_panel_in_column(cx, vec![hosts(&[host(1, "local", connected()), container])]);
    cx.simulate_resize(size(px(1600.), px(1000.)));
    test_support::settle(cx);
    click(cx, "host-menu-toggle-2");
    let nodes = frame(cx);
    assert_eq!(label(&nodes, "host-menu-items"), "Host actions for Builder");
    assert_eq!(
        label(&nodes, "host-menu-summary-2"),
        "farhelm-sess-dev-a12f · Farhelm 0.16.0"
    );
}

/// Why this matters: the header's second line says which Farhelm a host runs, and only a build the host reports is one.
/// The helm also pushes where Farhelm is installed on the host, a path, which the old header showed in the build's
/// place when the host reported none, so it read as a version. Specified: a host on its second connection attempt, with
/// an install path recorded, has its header read "dev@build-box.invalid · Not connected".
#[gpui::test]
fn a_host_that_reports_no_build_reads_not_connected(cx: &mut TestAppContext) {
    let mut down = host(2, "ssh", connecting(2, Some("connection refused")));
    down.remote_farhelm = Some("~/.local/bin/farhelm".to_owned());
    let (_helm, _, cx) = open_panel(cx, vec![hosts(&[host(1, "local", connected()), down])]);
    cx.simulate_resize(size(px(1600.), px(1000.)));
    test_support::settle(cx);
    click(cx, "host-menu-toggle-2");
    assert_eq!(
        label(&frame(cx), "host-menu-summary-2"),
        "dev@build-box.invalid · Not connected"
    );
}

/// Why this matters: a host's settings must not change under its own work in flight (an Update's plan, a save), as the
/// old menu held Settings unavailable then (`provisioning.spec.ts`, "Update planning keeps only its own Settings
/// unavailable"), and the old menu held Remove unavailable while the host was busy too; another host's work must not
/// hold them. Specified: while a save is in flight on `build-box`, its menu opens on Retry, and its Remove and Settings
/// each do nothing when clicked (no question, no dialog, nothing sent), the menu staying; `gpu-1`'s Settings opens its
/// dialog meanwhile; once the save is answered, `build-box`'s Settings opens its dialog.
#[gpui::test]
fn settings_waits_for_the_hosts_own_work_in_flight(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx);
    cx.update(|_, cx| {
        let operations = session::current_operations(cx).expect("a UI session");
        let command = Command::new(
            Work::Save,
            Method::Post,
            ApiPath::api(&["hosts", "2", "alias"]).unwrap(),
            Some(serde_json::json!({ "alias": "x" })),
            "POST /api/hosts/[host]/alias",
        );
        operations.update(cx, |operations, cx| {
            operations
                .start(&OpKey::host("2"), command, cx, |_, _| {})
                .unwrap();
        });
    });
    test_support::settle(cx);
    let sent = helm.commands();
    assert_eq!(sent.len(), 1, "the premise: work on build-box is in flight");

    click(cx, "host-menu-toggle-2");
    // Every item is unavailable while the host is busy, so the menu falls back to the first one it draws.
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-retry"));
    click(cx, "host-menu-remove");
    assert!(node(&frame(cx), "prompt").is_none(), "no question");
    assert!(helm.commands().is_empty(), "nothing sent");
    click(cx, "host-menu-settings");
    assert!(node(&frame(cx), "host-settings").is_none(), "no dialog");
    assert!(node(&frame(cx), "host-menu").is_some(), "the menu stayed");
    keys(cx, "escape");

    click(cx, "host-menu-toggle-3");
    click(cx, "host-menu-settings");
    assert!(
        node(&frame(cx), "host-settings").is_some(),
        "gpu-1's opened"
    );
    keys(cx, "escape");

    helm.reply(sent[0].id, 200, None);
    test_support::settle(cx);
    click(cx, "host-menu-toggle-2");
    click(cx, "host-menu-settings");
    assert!(
        node(&frame(cx), "host-settings").is_some(),
        "build-box's opened"
    );
}

/// Why this matters: removing a Tensorlake sandbox's host deletes the sandbox, its files and its sessions (R-8ZHNE:
/// the panel calls that Delete sandbox, and it always asks), so the menu must not offer the ordinary Remove
/// beside or instead of it, whose question promises the host keeps running. Specified: a connected Tensorlake host's
/// menu offers Settings and Delete sandbox, and neither Remove nor Uninstall.
#[gpui::test]
fn a_sandbox_hosts_menu_offers_delete_sandbox_and_no_remove(cx: &mut TestAppContext) {
    let mut listed = reference_hosts();
    listed.push(host(4, "tensorlake", connected()));
    let (_helm, _, cx) = open_panel_in_column(cx, vec![hosts(&listed)]);
    cx.simulate_resize(size(px(1600.), px(1000.)));
    test_support::settle(cx);
    click(cx, "host-menu-toggle-4");
    let nodes = frame(cx);
    assert!(
        node(&nodes, "host-menu-settings").is_some(),
        "the premise: its menu opened"
    );
    assert!(node(&nodes, "host-menu-delete").is_some());
    assert!(node(&nodes, "host-menu-remove").is_none());
    assert!(
        node(&nodes, "host-menu-uninstall").is_none(),
        "R-8ZHNE: the panel offers no Uninstall for these hosts"
    );
}

/// The warning has to fit even on SSH hosts. The menu and question should agree
/// on what will disappear, including container setups even with none in the snapshot.
#[test]
fn adopts_help_says_what_adopting_resets_on_this_kind_of_host() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let changed = || HostStateView::IdentityMismatch {
            recorded: "old-id".into(),
            reported: "new-id".into(),
        };
        let mut listed = reference_hosts();
        listed[0].state = changed();
        listed[1].state = changed();
        listed.push(host(4, "tensorlake", changed()));
        listed.push(host(5, "podman", changed()));
        listed.push(host(6, "future-kind", changed()));
        let (_helm, _, cx) = open_panel_in_column(cx, vec![hosts(&listed)]);
        cx.simulate_resize(size(px(1600.), px(1000.)));
        test_support::settle(cx);
        for (toggle, ssh, containers) in [
            ("host-menu-toggle-2", true, true),
            ("host-menu-toggle-1", false, true),
            ("host-menu-toggle-4", false, false),
            ("host-menu-toggle-5", false, false),
            ("host-menu-toggle-6", false, false),
        ] {
            click(cx, toggle);
            let adopt = bounds(cx, "host-menu-adopt");
            cx.simulate_mouse_move(adopt.center(), None, gpui::Modifiers::none());
            test_support::advance(cx, layers::HOVER_DELAY);
            let shown = cx
                .update(|window, cx| layers::shown_tooltip(window, cx))
                .expect("Adopt's help shows over the open menu");
            let help = shown.text.as_ref();
            assert!(
                help.contains("session list") && help.contains("five permissions"),
                "{help}"
            );
            assert_eq!(help.contains("credential choices"), ssh, "{toggle}");
            assert_eq!(help.contains("outbound tunnels"), ssh, "{toggle}");
            assert_eq!(
                help.contains("recent container setups"),
                containers,
                "{toggle}"
            );
            assert_eq!(
                help.contains("disables container templates"),
                containers,
                "{toggle}"
            );
            // The accessible description survives clipping. Check the painted paragraphs too.
            for paragraph in help.split("\n\n") {
                let painted = frame(cx)
                    .into_iter()
                    .flat_map(|node| node.texts)
                    .find(|text| text.text.as_ref() == paragraph)
                    .expect("painted Adopt warning");
                assert_eq!(
                    painted.visible_bounds.size.height, painted.bounds.size.height,
                    "{toggle}"
                );
            }
            keys(cx, "escape");
            assert!(!any_open(cx), "the menu closed before the next one opens");
        }
    });
}

/// Why this matters: a sighted user reads in the hover help why Suspend waits and what Adopt resets. The menu shows
/// neither, so a screen reader user heard "Suspend" with no reason, and could accept a new identity from the menu
/// without being told there that it clears the host's saved credentials (R-R6TZG).
///
/// Specified: on an SSH host whose identity changed, Adopt is described by the identity it accepts, as shown, and by
/// what its help says it resets. Settings, whose help says what its line does more fully, is described by the help
/// alone. While a launch to a sandbox is still going, its Suspend is described by the reason it is unavailable.
#[gpui::test]
fn a_menus_help_reaches_a_screen_reader(cx: &mut TestAppContext) {
    let (mut helm, cx) = crate::hosts::environment_tests::panel(cx, connected(), Vec::new());
    let mut listed = reference_hosts();
    listed[1].state = HostStateView::IdentityMismatch {
        recorded: "old-id".into(),
        reported: "new-id".into(),
    };
    listed.push(crate::hosts::environment_tests::sandbox(connected()));
    helm.push(CollectionChanges {
        collection: Collection::Hosts,
        meta: hosts(&listed).meta,
        upsert: hosts(&listed).entries,
        remove: Vec::new(),
    });
    test_support::settle(cx);
    click(cx, "host-menu-toggle-2");
    let adopt = test_support::spoken_description(cx, "Adopt").expect("Adopt is described");
    assert!(adopt.starts_with("Accept identity new-id. "), "{adopt}");
    assert!(
        adopt.contains("credential choices and outbound tunnels"),
        "{adopt}"
    );
    assert!(
        adopt.contains("recent container setups and disables container templates"),
        "{adopt}"
    );
    assert_eq!(
        test_support::spoken_description(cx, "Settings").as_deref(),
        Some(
            "Edit this host's connection, appearance, checkouts, permissions, credentials, and tunnels"
        )
    );
    keys(cx, "escape");

    // The launch comes last: while one is going, Adopt waits for it too, and its help says that instead (R-X9EF2).
    crate::launcher::launch_tests::launch_to(&mut helm, cx, 4);
    click(cx, "host-menu-toggle-4");
    assert_eq!(
        test_support::spoken_description(cx, "Suspend").as_deref(),
        Some("A session is still starting on this host. Try again once it finishes.")
    );
}

/// Why this matters: the old toggle opened its menu from the keyboard with Down on the first command and Up on the
/// last, as every menu toggle in the app does (`components::menu_keys`), so a keyboard user reaches a host's Remove or
/// Delete in one key rather than walking past every other command. The last command differs by host kind, which is
/// why both are checked. Specified: with focus on the closed toggle of `build-box` (a remote host), Down opens its
/// menu with focus on Retry, and after Escape, Up opens it with focus on Remove; on a connected Tensorlake host, Up
/// opens it on Delete sandbox. Escape returns focus to the toggle each time.
#[gpui::test]
fn down_and_up_on_a_closed_toggle_open_the_menu_on_its_first_or_last_command(
    cx: &mut TestAppContext,
) {
    let mut listed = reference_hosts();
    listed.push(host(4, "tensorlake", connected()));
    let (_helm, _, cx) = open_panel_in_column(cx, vec![hosts(&listed)]);
    cx.simulate_resize(size(px(1600.), px(1000.)));
    test_support::settle(cx);
    for (toggle, last) in [
        ("host-menu-toggle-2", "host-menu-remove"),
        ("host-menu-toggle-4", "host-menu-delete"),
    ] {
        // A click and Escape leave focus on the closed toggle on every platform, since Escape returns it there.
        click(cx, toggle);
        keys(cx, "escape");
        assert!(!any_open(cx), "the premise: the menu is closed");
        assert_eq!(focused_id(cx).as_deref(), Some(toggle), "the premise");

        keys(cx, "down");
        assert_eq!(
            focused_id(cx).as_deref(),
            Some("host-menu-retry"),
            "Down on {toggle}"
        );
        keys(cx, "escape");
        assert_eq!(focused_id(cx).as_deref(), Some(toggle));

        keys(cx, "up");
        assert!(any_open(cx), "Up on {toggle} opened the menu");
        assert_eq!(focused_id(cx).as_deref(), Some(last), "Up on {toggle}");
        keys(cx, "escape");
        assert_eq!(focused_id(cx).as_deref(), Some(toggle));
    }
}

// ---- The menu through changes underneath ---------------------------------------------------------------------------

/// The remote hosts of [`an_open_menu_follows_its_row_and_closes_when_its_host_goes`], by id: aliased `a`, `b` and
/// `c`, so no two share a destination.
const A: i64 = 2;
const B: i64 = 3;
const C: i64 = 4;

/// A build long enough that its details line wraps over several lines of the panel's column; every other remote host
/// reports `0.16.0`.
const LONG_BUILD: &str = "balanced-detail-sentinel visible detail words visible detail words visible \
                          detail words visible detail words visible detail words";

/// A step message, and a local dial failure, that wrap likewise.
const LONG_MESSAGE: &str = "/opt/fixture/retained-payload-directory/retained-payload-directory/retained-payload-\
                            directory/retained-payload-directory/farhelm already has the requested payload";

/// Host `id`'s toggle, as the step helpers name it.
fn toggle(id: i64) -> &'static str {
    [
        "host-menu-toggle-2",
        "host-menu-toggle-3",
        "host-menu-toggle-4",
    ][(id - A) as usize]
}

/// What the registry holds: the remote hosts' order, which of them reports [`LONG_BUILD`], and the local host's dial
/// failure while its supervisor is down; with the save [`Push::Save`] sent, for [`Push::Refuse`] to answer.
struct Registry {
    order: Vec<i64>,
    long: i64,
    local: Option<&'static str>,
    saved: Option<u64>,
}

impl Registry {
    /// The hosts as the helm pushes them: the local host first, then the remote hosts in order.
    fn listed(&self) -> Vec<HostView> {
        let local = match self.local {
            Some(failure) => {
                // Only Last connection error grows with the socket error.
                // The local supervisor's evidence line stays fixed (R-PJQMQ).
                let mut row = host(1, "local", local_down(failure));
                row.connection_failure = Some(farhelm_proto::ui_channel::ConnectionFailure {
                    detail: format!("{failure}\nConnecting to the supervisor · SSH started: no"),
                    sign_in: None,
                    sign_in_outcome: None,
                    loss_incarnation: None,
                });
                row
            }
            None => host(1, "local", connected()),
        };
        let remote = self.order.iter().map(|&id| {
            let build = if id == self.long {
                LONG_BUILD
            } else {
                "0.16.0"
            };
            let alias = ["a", "b", "c"][(id - A) as usize];
            let view = host(id, "ssh", connected_with(build, "id-1", 0));
            aliased(view, alias, &format!("dev@{alias}.invalid"))
        });
        std::iter::once(local).chain(remote).collect()
    }
}

/// What one case changes, before it opens the menu or while the menu is open.
enum Push {
    /// The registry with the remote hosts in this order.
    Order([i64; 3]),
    /// The registry with this host's build the long one.
    LongBuild(i64),
    /// The registry with the local host's supervisor down, its dial failure reading this.
    LocalFailure(&'static str),
    /// A registry read that failed: the rows stay, under a line that says so.
    ReadFails,
    /// This host's retained Update run.
    Run(ProvisioningView),
    /// A save under this host's key left in flight, as one sent from the launcher's YOLO question.
    Save(i64),
    /// The helm's refusal of that save, which shows under `b`'s row.
    Refuse,
    /// The registry without this host.
    Gone(i64),
}

/// An Update of host `id`, its upload step `upload` with `message`, its install step `install`, and the run done once
/// the install is.
fn update(
    id: i64,
    upload: StepStatus,
    install: StepStatus,
    message: Option<&str>,
) -> ProvisioningView {
    let status = match install {
        StepStatus::Completed => RunStatus::Completed,
        _ => RunStatus::Running,
    };
    let mut view = run(id, ProvisioningOperation::Update, status);
    let mut uploaded = step("Upload the farhelm binary", upload);
    uploaded.message = message.map(str::to_owned);
    view.steps = vec![
        step("Create directories", StepStatus::Completed),
        uploaded,
        step("Install the farhelm binary", install),
    ];
    view
}

/// Make `push` happen, settle, and check that the panel draws it: the rows in the registry's order, and the line the
/// change adds or grows, if any.
fn apply(push: Push, now: &mut Registry, helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    let (mut registry, mut failed, mut remove) = (true, false, Vec::new());
    // The line the change draws, by id, and words it must hold.
    let mut shows: Option<(String, String)> = None;
    match push {
        Push::Order(order) => now.order = order.to_vec(),
        Push::LongBuild(id) => {
            (now.long, shows) = (id, Some((format!("host-detail-{id}-1"), LONG_BUILD.into())))
        }
        Push::LocalFailure(failure) => {
            (now.local, shows) = (
                Some(failure),
                Some(("host-failure-1".into(), failure.into())),
            )
        }
        Push::ReadFails => {
            (failed, shows) = (true, Some(("hosts-load-error".into(), "locked".into())))
        }
        Push::Gone(id) => {
            now.order.retain(|&listed| listed != id);
            remove.push(HostView::key(id));
        }
        Push::Run(view) => {
            let (id, step) = (view.host_id, &view.steps[1]);
            // Without a message, the step's own name: the result words of the statuses these runs give it there,
            // Running and Completed, are their names (`progress.rs`, `look`).
            let drawn = match &step.message {
                Some(message) => (format!("host-step-{id}-1-message"), message.clone()),
                None => (format!("host-step-{id}-1"), format!("{:?}", step.status)),
            };
            helm.push(CollectionChanges {
                collection: Collection::HostProgress,
                // Both hosts that ever get a run here, as the helm orders every run it holds.
                meta: test_support::meta(&["3", "4"]),
                upsert: progress(&[view]).entries,
                remove: Vec::new(),
            });
            (registry, shows) = (false, Some(drawn));
        }
        Push::Save(id) => {
            now.saved = Some(start_work(
                helm,
                cx,
                Work::Save,
                OpKey::host(&HostView::key(id)),
            ));
            registry = false;
        }
        Push::Refuse => {
            let refusal = serde_json::json!("another host already has this alias");
            helm.reply(
                now.saved.take().expect("the premise: a save is out"),
                409,
                Some(refusal),
            );
            (registry, shows) = (
                false,
                Some((format!("host-error-{B}"), "has this alias".into())),
            );
        }
    }
    if registry {
        let mut state = hosts(&now.listed());
        if failed {
            state.meta.availability = Availability::Unavailable {
                error: "locked".into(),
            };
            state.entries.clear();
        }
        let (meta, upsert) = (state.meta, state.entries);
        helm.push(CollectionChanges {
            collection: Collection::Hosts,
            meta,
            upsert,
            remove,
        });
    }
    test_support::settle(cx);
    let nodes = frame(cx);
    let rows = nodes.iter().filter_map(|node| {
        node.element_id
            .as_deref()?
            .strip_prefix("host-row-")?
            .parse()
            .ok()
    });
    let drawn: Vec<i64> = std::iter::once(1)
        .chain(now.order.iter().copied())
        .collect();
    assert_eq!(
        rows.collect::<Vec<i64>>(),
        drawn,
        "the premise: the registry's rows"
    );
    if let Some((id, words)) = shows {
        assert!(
            label(&nodes, &id).contains(&words),
            "the premise: {id} draws the change"
        );
    }
}

/// Why this matters: R-ZQ9X6: "a focused row or a menu opened from its ⋯ button (or Shift+F10) moves with its session",
/// and nothing closes a menu it did not open; a host's menu likewise stays through changes to other hosts and goes when
/// its own host does (it also closes when its commands change, below). The old app closed
/// an open host menu whenever its toggle moved (`popover-host-movement.spec.ts` and
/// `popover-expanded-host-movement.spec.ts` at reference commit `24bc0580`, inverted by that rule); each of their host
/// menu cases is one case here. Run under Linux's click rule, where the click that opens a menu focuses its toggle, so
/// in the last case the menu's return target and what held focus before it opened go with the row together.
/// Specified: in a tall window, with Details on and the remote hosts a, b and c after the local host (c with the long
/// build), each case makes its premise, opens its host's menu with a click, and makes its change, which the panel
/// draws; the menu stays open on Retry with the same commands and moves exactly as far as its toggle, down where the
/// case says so and not at all otherwise. In the last case the registry stops listing the host, and its menu closes
/// with focus on something still drawn.
#[gpui::test]
fn an_open_menu_follows_its_row_and_closes_when_its_host_goes(cx: &mut TestAppContext) {
    use Push::*;
    use StepStatus::{Completed, Pending, Running, Skipped};
    use std::cmp::Ordering::{self, Equal, Greater};

    let mut now = Registry {
        order: vec![A, B, C],
        long: C,
        local: None,
        saved: None,
    };
    let (mut helm, _, cx) = open_panel_in_column(cx, vec![hosts(&now.listed()), progress(&[])]);
    cx.simulate_resize(size(px(1600.), px(1400.)));
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
    click(cx, "host-details-toggle");

    let running = |id| Run(update(id, Running, Pending, None));
    let grown = |id| Run(update(id, Skipped, Running, Some(LONG_MESSAGE)));
    let finished = || update(B, Skipped, Completed, Some("already current"));
    // Only what the row does not draw changes: the run's id, a step's id, its paths and its explanation.
    let mut renamed = finished();
    renamed.run_id = Some("run-3-again".into());
    renamed.steps[0].step = "create-directories-new-metadata".into();
    renamed.steps[0].paths = vec![PlanStepPath {
        full: "/opt/fixture/full".into(),
        short: "~/full".into(),
    }];
    renamed.steps[0].explanation = Some("drawn on the progress card alone".into());
    let (down, still) = (Some(Greater), Some(Equal));
    // (the case, what makes its premise, whose menu, the change while it is open, and `None` where the menu closes).
    // One case per line, so the table reads down its columns.
    type Case = (&'static str, Vec<Push>, i64, Push, Option<Ordering>);
    #[rustfmt::skip]
    let cases: Vec<Case> = vec![
        ("a reorder moves b down", vec![], B, Order([A, C, B]), down),
        ("a reorder below a", vec![], A, Order([A, B, C]), still),
        ("a permutation above c", vec![], C, Order([B, A, C]), still),
        ("b's detail above a grows, c's below shrinks", vec![], A, LongBuild(B), down),
        ("the details above c trade lengths", vec![], C, LongBuild(A), still),
        ("the details below b trade lengths", vec![], B, LongBuild(C), still),
        ("b's Update above a grows a step message", vec![running(B)], A, grown(B), down),
        ("c's Update below a moves on a step", vec![running(C)], A, Run(update(C, Completed, Running, None)), still),
        ("the local host's dial failure grows", vec![LocalFailure("refused")], A, LocalFailure(LONG_MESSAGE), down),
        ("b's Update grows after a failed registry read", vec![ReadFails, running(B)], A, grown(B), down),
        ("b's finished run changes only undrawn fields", vec![Run(finished())], A, Run(renamed), still),
        ("a late refusal of b's save shows under b", vec![Save(B)], A, Refuse, down),
        ("the registry stops listing c", vec![], C, Gone(C), None),
    ];
    let at = |nodes: &[DriverNode], id: &str| node(nodes, id).map(|node| node.bounds.top());
    let offered = |nodes: &[DriverNode]| {
        nodes
            .iter()
            .filter(|node| node.role == Some(Role::MenuItem))
            .filter_map(|node| node.element_id.clone())
            .collect::<Vec<_>>()
    };
    for (case, before, target, push, way) in cases {
        for premise in before {
            apply(premise, &mut now, &mut helm, cx);
        }
        click(cx, toggle(target));
        assert_eq!(
            focused_id(cx).as_deref(),
            Some("host-menu-retry"),
            "{case}: the premise"
        );
        let nodes = frame(cx);
        let (button, menu, commands) = (
            at(&nodes, toggle(target)),
            at(&nodes, "host-menu"),
            offered(&nodes),
        );

        apply(push, &mut now, &mut helm, cx);
        let nodes = frame(cx);
        let Some(way) = way else {
            assert!(!any_open(cx), "{case}: the menu closed");
            assert!(
                cx.update(|window, cx| window.focused(cx).is_some()),
                "{case}: focus stayed"
            );
            continue;
        };
        assert_eq!(
            focused_id(cx).as_deref(),
            Some("host-menu-retry"),
            "{case}: still open"
        );
        assert_eq!(offered(&nodes), commands, "{case}: the same commands");
        let moved = at(&nodes, toggle(target)).unwrap() - button.unwrap();
        let followed = at(&nodes, "host-menu").unwrap() - menu.unwrap();
        assert!(
            (followed - moved).abs() < px(1.),
            "{case}: {followed:?} for {moved:?}"
        );
        assert_eq!(
            moved.round().partial_cmp(&px(0.)),
            Some(way),
            "{case}: {moved:?}"
        );
        // Closed for the next case, which may click this toggle again.
        keys(cx, "escape");
    }
}

// ---- The menu when its commands change -----------------------------------------------------------------------------

/// Changing Retry's explanation can move other commands. A push alone must
/// close the menu without sending anything. Reopen to check the new action.
#[gpui::test]
fn credential_retry_changes_close_the_menu(cx: &mut TestAppContext) {
    let mut listed = reference_hosts();
    let (mut helm, _, cx) = open_panel_in_column(cx, vec![hosts(&listed)]);
    cx.simulate_resize(size(px(1600.), px(1000.)));
    test_support::settle(cx);
    assert!(matches!(listed[1].state, HostStateView::Connected { .. }));
    for (online, warned) in [(true, true), (true, false), (true, true), (false, true)] {
        click(cx, "host-menu-toggle-2");
        assert!(node(&frame(cx), "host-menu-retry").is_some());
        listed[1].credential_warning = warned.then(|| "vault refused".into());
        if !online {
            listed[1].state = connecting(1, None);
        }
        helm.push(hosts_changes(&listed));
        test_support::settle(cx);
        assert!(!any_open(cx));
        assert!(helm.commands().is_empty());
        click(cx, "host-menu-toggle-2");
        let (line, help) = if online && warned {
            (
                "Reconnect and retry credential delivery",
                "Reconnect to this host and try sending the credentials again",
            )
        } else {
            ("Try the connection again", "Reconnect to this host now")
        };
        assert!(painted(&frame(cx)).contains(line));
        assert_eq!(hover_help(cx, "host-menu-retry").as_deref(), Some(help));
        keys(cx, "escape");
    }
}

/// A delivery warning can outlive the connection. Retry on a failed deletion
/// still destroys the sandbox, so both the line and tooltip must say so.
#[gpui::test]
fn a_credential_warning_never_relabels_deletion(cx: &mut TestAppContext) {
    let mut view = crate::hosts::environment_tests::sandbox(HostStateView::Deleting {
        failure: Some("quota".into()),
    });
    view.credential_warning = Some("vault refused".into());
    let (_helm, _, cx) = open_panel_in_column(cx, vec![hosts(&[view])]);
    cx.simulate_resize(size(px(1600.), px(1000.)));
    test_support::settle(cx);
    click(cx, "host-menu-toggle-4");
    assert!(painted(&frame(cx)).contains("Finish the deletion"));
    assert_eq!(
        hover_help(cx, "host-menu-retry").as_deref(),
        Some("Try deleting this host again")
    );
}

/// The push that lists `listed`, whole, as the helm sends it when one of them changed.
fn hosts_changes(listed: &[HostView]) -> CollectionChanges {
    let state = hosts(listed);
    CollectionChanges {
        collection: Collection::Hosts,
        meta: state.meta,
        upsert: state.entries,
        remove: Vec::new(),
    }
}

/// Draw the frame that a change to the open menu's commands calls for, and check that its panel is still there and
/// empty: the frame a press can meet before the menu is gone. The new frame's listeners are in place from here on, and
/// the close waits for the end of the caller's update.
fn draw_emptied(window: &mut Window, cx: &mut App) {
    window.draw(cx).clear(cx);
    let nodes = window.driver_nodes().to_vec();
    assert!(node(&nodes, "host-menu").is_some(), "the panel is drawn");
    assert!(
        node(&nodes, "host-menu-items").is_none(),
        "and holds no commands"
    );
}

/// Push host `host`'s run as the helm does, with the store and the drawing left for the caller's next step.
fn run_changes(
    host: i64,
    operation: ProvisioningOperation,
    status: RunStatus,
) -> CollectionChanges {
    let state = progress(&[run(host, operation, status)]);
    CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: state.entries,
        remove: Vec::new(),
    }
}

/// A late connection check can add Adopt or Take over above Settings. Even though the menu has no captured target
/// for that command, the changed frame must take no press and the menu must close. Reopening captures the new offer.
#[gpui::test]
fn a_new_adopt_or_take_over_offer_closes_the_open_menu(cx: &mut TestAppContext) {
    let (mut helm, _, cx) = open_panel_in_column(cx, vec![hosts(&reference_hosts())]);
    cx.simulate_resize(size(px(1600.), px(1400.)));
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
    for (state, item) in [
        (
            HostStateView::IdentityMismatch {
                recorded: "old-id".into(),
                reported: "new-id".into(),
            },
            "host-menu-adopt",
        ),
        (
            crate::session_list::environment_tests::owned_elsewhere(None),
            "host-menu-take-over",
        ),
    ] {
        // A click beside the emptied panel could itself dismiss it. Check the close without a click too.
        for press_at_once in [false, true] {
            let mut listed = reference_hosts();
            helm.push(hosts_changes(&listed));
            test_support::settle(cx);
            click(cx, "host-menu-toggle-2");
            test_support::show_next_frame(cx);
            assert_eq!(focused_id(cx).as_deref(), Some("host-menu-retry"));
            assert!(
                node(&frame(cx), item).is_none(),
                "{item} was absent at open"
            );
            let press = center(cx, "host-menu-settings");

            listed[1].state = state.clone();
            let changes = decode_changes(hosts_changes(&listed)).unwrap();
            cx.update(|window, cx| {
                let store = session::current_store(cx).unwrap();
                store.update(cx, |store, cx| store.apply(&changes, cx));
                draw_emptied(window, cx);
                if press_at_once {
                    test_support::click_before_redraw(press, window, cx);
                }
            });
            test_support::settle(cx);
            assert!(
                !any_open(cx),
                "{item}: the menu closed without opening Settings"
            );
            assert!(helm.commands().is_empty(), "{item}: nothing was sent");
            assert_eq!(focused_id(cx).as_deref(), Some("host-menu-toggle-2"));
            click(cx, "host-menu-toggle-2");
            assert!(
                node(&frame(cx), item).is_some(),
                "{item} is offered on reopen"
            );
            keys(cx, "escape");
        }
    }
}

/// Why this matters: the menu redraws from the store while it is open, so a setup that ends as the user goes to press
/// Settings takes Re-run away above it, and Uninstall comes to rest under the pointer. So the menu closes instead
/// (R-2805S). A press on the frame that draws the change meets no command. The menu reopened at the end of the first
/// case shows that the hazard is real: Uninstall then covers the point where Settings was.
///
/// Specified: with `build-box`'s menu open on a failed setup, that setup completing (Re-run goes) closes the menu by
/// itself, with focus back on its toggle. The same, and running again (Re-run and Update go), hold with a press where
/// Settings and Remove were on the frame that first draws the change, which is a case of its own because a press
/// beside the emptied panel would close it too. That press, and one after the close, send nothing and open nothing.
#[gpui::test]
fn a_changed_run_closes_the_menu_before_uninstall_takes_settings_place(cx: &mut TestAppContext) {
    use ProvisioningOperation::Add;
    let failed = run_changes(2, Add, RunStatus::Failed);
    let (mut helm, _, cx) = open_panel_in_column(
        cx,
        vec![
            hosts(&reference_hosts()),
            progress(&[run(2, Add, RunStatus::Failed)]),
        ],
    );
    // Tall enough that the menu is not shifted up, which would keep its last commands in place.
    cx.simulate_resize(size(px(1600.), px(1400.)));
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
    for (status, press_at_once) in [
        (RunStatus::Completed, false),
        (RunStatus::Completed, true),
        (RunStatus::Running, true),
    ] {
        helm.push(failed.clone());
        test_support::settle(cx);
        click(cx, "host-menu-toggle-2");
        test_support::show_next_frame(cx);
        assert!(
            node(&frame(cx), "host-menu-rerun").is_some(),
            "{status:?}: the premise: the menu offers Re-run"
        );
        let presses = [
            center(cx, "host-menu-settings"),
            center(cx, "host-menu-remove"),
        ];

        let changes = decode_changes(run_changes(2, Add, status.clone())).unwrap();
        cx.update(|window, cx| {
            let store = session::current_store(cx).unwrap();
            store.update(cx, |store, cx| store.apply(&changes, cx));
            draw_emptied(window, cx);
            for press in presses.iter().filter(|_| press_at_once) {
                test_support::click_before_redraw(*press, window, cx);
            }
        });
        test_support::settle(cx);
        assert!(!any_open(cx), "{status:?}: the menu closed, nothing opened");
        assert_eq!(focused_id(cx).as_deref(), Some("host-menu-toggle-2"));
        for press in presses {
            cx.simulate_click(press, gpui::Modifiers::none());
            test_support::settle(cx);
        }
        assert!(!any_open(cx), "{status:?}: nothing opened after it");
        assert!(helm.commands().is_empty(), "{status:?}: nothing was sent");

        if status == RunStatus::Completed {
            click(cx, "host-menu-toggle-2");
            assert!(
                bounds(cx, "host-menu-uninstall").contains(&presses[0]),
                "the premise: Uninstall is drawn where Settings was"
            );
            keys(cx, "escape");
        }
    }
}

/// Why this matters: a host's state is pushed for many reasons, and a menu that closed on each of them could hardly be
/// used while a host reconnects. What the header says changes with the build and the connection, and it wraps, so a
/// header that followed the host would push every command down without any of them changing; it keeps the words it
/// opened with instead (R-2805S). A command that only turns unavailable moves nothing.
///
/// Specified: with the menu open and focus on Settings, `build-box` reporting a build long enough to wrap, and then
/// losing its connection, each leave the menu open with the header it had, every command where it was, and focus on
/// Settings. Starting a session greys Retry without changing its description or moving any command.
#[gpui::test]
fn a_new_build_a_lost_connection_or_a_greyed_command_leaves_the_menu_as_it_was(
    cx: &mut TestAppContext,
) {
    let listed = reference_hosts();
    let (mut helm, _, cx) = open_panel_in_column(cx, vec![hosts(&listed)]);
    cx.simulate_resize(size(px(1600.), px(1400.)));
    test_support::settle(cx);
    // Each command's id and place, and what the header says under the name.
    let drawn = |cx: &mut VisualTestContext, id: i64| {
        let nodes = frame(cx);
        let items: Vec<_> = nodes
            .iter()
            .filter(|node| node.role == Some(Role::MenuItem))
            .map(|node| (node.element_id.clone(), node.bounds))
            .collect();
        assert!(!items.is_empty(), "the menu is open");
        (items, label(&nodes, &format!("host-menu-summary-{id}")))
    };

    click(cx, "host-menu-toggle-2");
    cx.update(|window, cx| window.simulate_next_frame(cx));
    keys(cx, "down down");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("host-menu-settings"),
        "the premise"
    );
    let before = drawn(cx, 2);
    for state in [
        connected_with(LONG_BUILD, "id-1", 0),
        connecting(1, Some("refused")),
    ] {
        let mut now = listed.clone();
        let build_box = now.iter_mut().find(|host| host.id == 2).expect("build-box");
        build_box.state = state;
        helm.push(hosts_changes(&now));
        test_support::settle(cx);
        assert_eq!(drawn(cx, 2), before);
        assert_eq!(focused_id(cx).as_deref(), Some("host-menu-settings"));
    }
    keys(cx, "escape");
    click(cx, "host-menu-toggle-2");
    assert_ne!(
        drawn(cx, 2).1,
        before.1,
        "the premise: a menu opened now says something else"
    );
    let before = drawn(cx, 2);
    assert!(takes_clicks(cx, "host-menu-retry"));
    start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
    assert_eq!(drawn(cx, 2), before);
    assert!(!takes_clicks(cx, "host-menu-retry"));
    click(cx, "host-menu-retry");
    assert_eq!(drawn(cx, 2), before, "the greyed Retry did nothing");
}

/// A keyboard user can read the reason without hovering. Hover gives the same reason,
/// and a screen reader should say it just once per command.
fn assert_busy(cx: &mut VisualTestContext, commands: &[(&'static str, &str)], reason: &str) {
    let words = painted(&frame(cx));
    assert!(words.matches(reason).count() >= commands.len(), "{words}");
    for &(id, name) in commands {
        assert!(!takes_clicks(cx, id), "{id}");
        assert_eq!(
            test_support::spoken_description(cx, name).as_deref(),
            Some(reason),
            "{id}"
        );
        assert_eq!(hover_help(cx, id).as_deref(), Some(reason), "{id}");
    }
}

/// A suspended sandbox has no Update to disappear when a save starts. Even with exactly
/// the same commands, changing the descriptions can move a command under the pointer.
/// Both starting and finishing a save must close the open menu.
#[gpui::test]
fn starting_and_finishing_host_work_close_the_menu(cx: &mut TestAppContext) {
    let mut listed = reference_hosts();
    listed.push(host(
        4,
        "tensorlake",
        HostStateView::Suspended {
            observed_at: 0,
            suspended_by_farhelm_at: None,
            suspend_cause: farhelm_proto::SuspendCause::Unknown,
            resume_failed: None,
        },
    ));
    let (mut helm, _, cx) = open_panel_in_column(cx, vec![hosts(&listed)]);
    cx.simulate_resize(size(px(1600.), px(1400.)));
    test_support::settle(cx);
    click(cx, "host-menu-toggle-4");
    assert!(takes_clicks(cx, "host-menu-settings"));
    assert!(node(&frame(cx), "host-menu-update").is_none());
    let id = start_work(&mut helm, cx, Work::Save, OpKey::host("4"));
    assert!(!any_open(cx));
    click(cx, "host-menu-toggle-4");
    assert_busy(
        cx,
        &[
            ("host-menu-retry", "Retry"),
            ("host-menu-resume", "Resume"),
            ("host-menu-settings", "Settings"),
            ("host-menu-delete", "Delete sandbox"),
        ],
        crate::hosts::HOST_WORK_PENDING,
    );
    helm.reply(id, 200, None);
    test_support::settle(cx);
    assert!(!any_open(cx));
}

/// A run outlives the request that started it. Commands opened during the run
/// should say which work they're waiting for even with no request outstanding.
#[gpui::test]
fn busy_commands_name_the_running_operation(cx: &mut TestAppContext) {
    for (operation, reason) in [
        (ProvisioningOperation::Add, "Available when setup finishes"),
        (
            ProvisioningOperation::Update,
            "Available when the update finishes",
        ),
        (
            ProvisioningOperation::Uninstall,
            "Unavailable while uninstalling",
        ),
    ] {
        let mut app = cx.new_app();
        let running = run(2, operation, RunStatus::Running);
        let (_helm, _, cx) = open_panel_in_column(
            &mut app,
            vec![hosts(&reference_hosts()), progress(&[running])],
        );
        cx.simulate_resize(size(px(1600.), px(1400.)));
        test_support::settle(cx);
        click(cx, "host-menu-toggle-2");
        assert_busy(
            cx,
            &[
                ("host-menu-retry", "Retry"),
                ("host-menu-settings", "Settings"),
                ("host-menu-uninstall", "Uninstall"),
                ("host-menu-remove", "Remove"),
            ],
            reason,
        );
    }
}

/// Why this matters: the menu keeps the header it opened with, and an address the user saved can land while it is open,
/// because it may have waited for an install or update on the host (R-F39XV). The menu then still names the old one.
/// Update asks nothing before it installs, and Re-run asks nothing where the user turned the question off, so either
/// would change a machine the user was not shown (R-G9KB0). The menu closes on the press as it does for a command that
/// started, so without a word the user would wait for one that never did (R-0GZCQ).
///
/// Specified: with `build-box`'s menu open on a failed setup and the host then given another address, the menu stays
/// open with the address it had, and Update and Re-run each close it, send nothing and say in Hosts that they didn't
/// start and why. The menu opened again names the new address, and its Update is sent and takes the line away.
#[gpui::test]
fn update_and_rerun_start_nothing_once_the_host_is_at_another_address(cx: &mut TestAppContext) {
    let listed = reference_hosts();
    let mut moved = listed.clone();
    let build_box = moved.iter_mut().find(|host| host.id == 2);
    build_box.expect("build-box").destination = Some("dev@new-box".into());
    let failed = run(2, ProvisioningOperation::Add, RunStatus::Failed);
    let (mut helm, _, cx) = open_panel(cx, vec![hosts(&listed), progress(&[failed])]);
    cx.simulate_resize(size(px(1600.), px(1000.)));
    let named = |cx: &mut VisualTestContext| label(&frame(cx), "host-menu-summary-2");

    for (command, name) in [
        ("host-menu-update", "Update"),
        ("host-menu-rerun", "Re-run"),
    ] {
        helm.push(hosts_changes(&listed));
        test_support::settle(cx);
        click(cx, "host-menu-toggle-2");
        assert!(
            named(cx).contains("dev@build-box"),
            "{command}: the premise"
        );
        helm.push(hosts_changes(&moved));
        test_support::settle(cx);
        assert!(named(cx).contains("dev@build-box"), "{command}: unchanged");
        test_support::show_next_frame(cx);
        click(cx, command);
        assert!(!any_open(cx), "{command}: the menu closed");
        assert!(helm.commands().is_empty(), "{command}: nothing was sent");
        assert_eq!(
            label(&frame(cx), "hosts-address-changed"),
            format!(
                "{name} build-box: didn't start because its address changed while the menu was open. \
                 Open the menu again to use the new address."
            )
        );
    }

    click(cx, "host-menu-toggle-2");
    assert!(named(cx).contains("dev@new-box"));
    click(cx, "host-menu-update");
    let _ = test_support::one_command(&mut helm, Method::Post, "/api/hosts/2/update");
    assert!(
        node(&frame(cx), "hosts-address-changed").is_none(),
        "the Update that started took the line away"
    );
}

/// A reconnect can update the host at every attempt. A click or Enter delivered after such a
/// redraw but before presentation must still reach the shown command.
#[gpui::test]
fn connection_updates_keep_rerun_and_remove_actionable(cx: &mut TestAppContext) {
    for (item, key) in [("host-menu-rerun", "down"), ("host-menu-remove", "up")] {
        for keyboard in [false, true] {
            let mut app = cx.new_app();
            let mut listed = reference_hosts();
            let failed = run(2, ProvisioningOperation::Add, RunStatus::Failed);
            let (mut helm, _, cx) =
                open_panel_in_column(&mut app, vec![hosts(&listed), progress(&[failed])]);
            cx.simulate_resize(size(px(1600.), px(1000.)));
            click(cx, "host-menu-toggle-2");
            assert_eq!(focused_id(cx).as_deref(), Some("host-menu-retry"));
            keys(cx, key);
            assert_eq!(focused_id(cx).as_deref(), Some(item));
            test_support::show_next_frame(cx);
            let at = center(cx, item);
            let row = listed.iter_mut().find(|host| host.id == 2).unwrap();
            row.state = connecting(3, Some("refused"));
            row.connection_failure = Some(farhelm_proto::ui_channel::ConnectionFailure {
                detail: "connection refused".into(),
                sign_in: None,
                sign_in_outcome: None,
                loss_incarnation: None,
            });
            row.incarnation += 1;
            row.trash_epoch += 1;
            let changes = decode_changes(hosts_changes(&listed)).unwrap();
            cx.update(|window, cx| {
                let store = session::current_store(cx).unwrap();
                store.update(cx, |store, cx| store.apply(&changes, cx));
                window.draw(cx).clear(cx);
                assert_eq!(
                    node(window.driver_nodes(), item).unwrap().bounds.center(),
                    at
                );
                if keyboard {
                    window.dispatch_keystroke(gpui::Keystroke::parse("enter").unwrap(), cx);
                } else {
                    test_support::click_before_redraw(at, window, cx);
                }
            });
            test_support::settle(cx);
            if item == "host-menu-rerun" {
                let (_, body) =
                    test_support::one_command(&mut helm, Method::Post, "/api/hosts/probe");
                assert_eq!(body["target"]["destination"], "dev@build-box");
                assert_eq!(body["target"]["host"], 2);
            } else {
                assert_eq!(label(&frame(cx), "prompt"), "Remove host · build-box");
                assert!(helm.commands().is_empty());
            }
        }
    }
}

/// A new installation behind the same entry and a change of consent both invalidate the
/// press. Only Re-run takes the SSH route, and only Remove names the machine it destroys.
#[gpui::test]
fn a_changed_host_target_needs_a_new_frame(cx: &mut TestAppContext) {
    use super::{same_remove_target, same_rerun_target};
    use crate::hosts::offers::Rerun;
    use crate::session_list::environment_tests::{Provider, environment_host};
    let (mut helm, cx) = open_hosts(cx);
    let shown = reference_hosts().remove(1);
    assert_eq!(shown.id, 2);
    for (field, change) in [
        (
            "identity",
            (|h: &mut HostView| h.identity = Some("new".into())) as fn(&mut HostView),
        ),
        ("destination", |h| h.destination = Some("new".into())),
        ("name", |h| h.name = "renamed".into()),
        ("kind", |h| h.kind = "local".into()),
        ("tailscale", |h| h.tailscale = true),
        ("remote path", |h| h.remote_farhelm = Some("/other".into())),
        ("state directory", |h| {
            h.remote_state_dir = Some("/other".into())
        }),
        ("confirmation", |_| {}),
    ] {
        let mut next = shown.clone();
        change(&mut next);
        let asks = field != "confirmation";
        let mut rerun = crate::prompt::ActionFrame::default();
        let mut remove = crate::prompt::ActionFrame::default();
        cx.update(|window, _| {
            rerun.capture((shown.clone(), Rerun::Setup, true), true, window);
            remove.capture((shown.clone(), true), true, window);
        });
        test_support::show_next_frame(cx);
        cx.update(|window, _| {
            assert!(rerun.current().unwrap().shown().is_some());
            assert!(remove.current().unwrap().shown().is_some());
            let run = rerun.capture_with(
                (next.clone(), Rerun::Setup, asks),
                true,
                same_rerun_target,
                window,
            );
            assert!(run.shown().is_none(), "{field}");
            let forget = remove.capture_with((next, asks), true, same_remove_target, window);
            assert_eq!(
                forget.shown().is_some(),
                matches!(field, "tailscale" | "remote path" | "state directory"),
                "{field}"
            );
        });
    }
    // Even where the menu offers no ordinary Remove, its guard follows the question's fallback.
    let env = environment_host(Provider::Sandbox, connected());
    let mut next = env.clone();
    next.environment.as_mut().unwrap().name = "other".into();
    assert!(!same_remove_target(
        &(env.clone(), true),
        &(next.clone(), true)
    ));
    assert!(same_rerun_target(
        &(env, Rerun::Setup, true),
        &(next, Rerun::Setup, true)
    ));
    let mut fallback = shown;
    fallback.destination = None;
    let mut renamed = fallback.clone();
    renamed.name = "another".into();
    assert!(!same_remove_target(&(fallback, true), &(renamed, true)));
    assert!(helm.commands().is_empty());
}

// ---- During a session launch ----------------------------------------------------------------------------------------

/// The accessible name of the command `name` while a launch holds it back.
fn waiting(name: &str) -> String {
    format!("{name}: wait for the pending launch to finish")
}

/// Whether the item drawn under `id` takes a click.
fn takes_clicks(cx: &mut VisualTestContext, id: &str) -> bool {
    node(&frame(cx), id)
        .unwrap_or_else(|| panic!("{id} is drawn"))
        .flags
        .click
}

/// R-X9EF2, R-0762X: a host command that changes the registry, or drops a connection a launch may be using, waits for
/// every launch. The menu used to offer it all the same, and the refusal was a line at the top of Hosts, which a user in
/// the host rail's menu never sees. Greyed, it says why where the user is, in its help and, for a screen reader, in its
/// name.
///
/// Specified: with a launch in flight, each of Retry, Adopt, Take over, Re-run, Update, Uninstall, Remove and Delete is
/// greyed on the hosts that offer it, is named "<command>: wait for the pending launch to finish" and has
/// "Wait for the pending launch to finish" as its help; a click on it sends nothing and leaves the menu open. The menu
/// starts on Settings, which opens, whether a click opened it or Up on its toggle, which otherwise starts on the
/// destructive commands at the menu's end.
#[gpui::test]
fn commands_that_wait_for_a_launch_are_greyed_and_say_so(cx: &mut TestAppContext) {
    use farhelm_proto::ui_channel::HostStateView;
    let mut listed = reference_hosts();
    listed[2].state = HostStateView::IdentityMismatch {
        recorded: "id-recorded".into(),
        reported: "id-reported".into(),
    };
    listed.push(host(4, "tensorlake", connected()));
    listed.push(aliased(
        host(
            5,
            "ssh",
            HostStateView::OwnedElsewhere {
                suspending_observed_at: None,
                host_identity: "installation-1".into(),
                owner: farhelm_proto::HelmOwnerRefusal {
                    tag: "cd34".into(),
                    owner_revision: "owner-1".into(),
                    connected: true,
                    last_connected_at: 42,
                },
            },
        ),
        "owned",
        "dev@owned",
    ));
    let failed = run(2, ProvisioningOperation::Add, RunStatus::Failed);
    let (mut helm, _, cx) = open_panel_in_column(cx, vec![hosts(&listed), progress(&[failed])]);
    cx.simulate_resize(size(px(1600.), px(1400.)));
    test_support::settle(cx);
    start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());

    let mut seen = std::collections::BTreeSet::new();
    for (toggle, commands) in [
        (
            "host-menu-toggle-2",
            &[
                ("host-menu-retry", "Retry"),
                ("host-menu-rerun", "Re-run"),
                ("host-menu-update", "Update"),
                ("host-menu-uninstall", "Uninstall"),
                ("host-menu-remove", "Remove"),
            ][..],
        ),
        ("host-menu-toggle-3", &[("host-menu-adopt", "Adopt")][..]),
        (
            "host-menu-toggle-4",
            &[("host-menu-delete", "Delete sandbox")][..],
        ),
        (
            "host-menu-toggle-5",
            &[("host-menu-take-over", "Take over")][..],
        ),
    ] {
        click(cx, toggle);
        assert_eq!(
            focused_id(cx).as_deref(),
            Some("host-menu-settings"),
            "{toggle}: the menu starts on the command that waits for nothing"
        );
        for &(id, name) in commands {
            assert!(!takes_clicks(cx, id), "{id} is greyed");
            assert_eq!(label(&frame(cx), id), waiting(name));
            assert_eq!(hover_help(cx, id).as_deref(), Some(LAUNCH_PENDING), "{id}");
            let spoken = test_support::spoken_description(cx, &waiting(name)).unwrap_or_default();
            assert!(!spoken.contains(LAUNCH_PENDING), "{id} says it twice");
            click(cx, id);
            assert!(helm.commands().is_empty(), "{id} sent nothing");
            assert!(any_open(cx), "{id} left the menu open");
            seen.insert(id);
        }
        keys(cx, "escape");
        assert_eq!(focused_id(cx).as_deref(), Some(toggle), "the premise");
        keys(cx, "up");
        assert_eq!(
            focused_id(cx).as_deref(),
            Some("host-menu-settings"),
            "{toggle}: Up passes the greyed commands at the end"
        );
        keys(cx, "escape");
    }
    assert_eq!(seen.len(), 8, "every command that waits was checked");

    click(cx, "host-menu-toggle-2");
    click(cx, "host-menu-settings");
    assert!(
        node(&frame(cx), "host-settings-edit-destination").is_some(),
        "Settings opened during the launch"
    );
}

/// R-2805S: only a change of the commands closes a host's menu, and a launch that starts or ends changes none of them,
/// so it must leave an open menu alone. The menu has to follow the launch while it is open, or it would offer a command
/// that is refused, or keep one greyed that works again.
///
/// Specified: with `build-box`'s menu open, a launch that starts greys Update and one that ends brings it back, with
/// every command where it was. Update then sends its request.
#[gpui::test]
fn an_open_menu_follows_a_launch_that_starts_and_ends(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx);
    click(cx, "host-menu-toggle-2");
    let places = |cx: &mut VisualTestContext| -> Vec<_> {
        frame(cx)
            .iter()
            .filter(|node| node.role == Some(Role::MenuItem))
            .map(|node| (node.element_id.clone(), node.bounds))
            .collect()
    };
    let before = places(cx);
    assert!(takes_clicks(cx, "host-menu-update"), "the premise");

    let launch = start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
    assert_eq!(places(cx), before);
    assert_eq!(label(&frame(cx), "host-menu-update"), waiting("Update"));

    helm.reply(launch, 201, Some(serde_json::json!({})));
    test_support::settle(cx);
    assert_eq!(places(cx), before);
    assert_eq!(label(&frame(cx), "host-menu-update"), "Update");
    test_support::show_next_frame(cx);
    click(cx, "host-menu-update");
    let _ = test_support::one_command(&mut helm, Method::Post, "/api/hosts/2/update");
}

/// R-TSR6T, R-X9EF2: this machine is never updated from the menu, so a launch ending would not bring its Update back,
/// and blaming the launch would have the user wait for nothing.
///
/// Specified: with a launch in flight and this machine's own Update failed, its greyed Update and Re-run keep their
/// names and their help, while its Retry names the launch.
#[gpui::test]
fn commands_greyed_for_another_reason_do_not_blame_the_launch(cx: &mut TestAppContext) {
    let failed = run(1, ProvisioningOperation::Update, RunStatus::Failed);
    let (mut helm, _, cx) = open_panel(cx, vec![hosts(&reference_hosts()), progress(&[failed])]);
    cx.simulate_resize(size(px(1600.), px(1000.)));
    test_support::settle(cx);
    start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
    click(cx, "host-menu-toggle-1");
    assert_eq!(label(&frame(cx), "host-menu-retry"), waiting("Retry"));
    for (id, name) in [
        ("host-menu-update", "Update"),
        ("host-menu-rerun", "Re-run"),
    ] {
        assert!(!takes_clicks(cx, id), "the premise: {id} is greyed");
        assert_eq!(label(&frame(cx), id), name);
        let help = hover_help(cx, id).expect("a greyed command has help");
        assert_ne!(help, LAUNCH_PENDING, "{id}");
    }
}

/// R-TSR6T: in the installed desktop app, this machine's Update is the app's own check for a newer release. It touches no
/// host, so no launch holds it back.
///
/// Specified: with a launch in flight, this machine's menu starts on Update, which a screen reader hears as "Update", and
/// Enter asks the updater for one check.
#[gpui::test]
fn the_apps_own_update_check_waits_for_no_launch(cx: &mut TestAppContext) {
    use crate::desktop::updates::fake::{Feed, Seen, fake_host};
    let (mut helm, cx) = open_hosts(cx);
    let (feed, seen) = (
        std::rc::Rc::new(Feed::default()),
        std::rc::Rc::new(Seen::default()),
    );
    cx.update(|_, cx| crate::desktop::updates::keep(Some(fake_host(&feed, &seen, false)), cx));
    start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
    click(cx, "host-menu-toggle-1");
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-update"));
    assert_eq!(label(&frame(cx), "host-menu-update"), "Update");
    keys(cx, "enter");
    assert_eq!(seen.checks.get(), 1, "the updater was asked to check once");
    assert!(helm.commands().is_empty(), "the helm was sent nothing");
}

// ---- The menu in the real main view --------------------------------------------------------------------------------

/// The real main view ([`crate::hosts::tests::main_view`]) with `build-box` (2) holding a failed setup run, so it offers
/// Re-run. The tests here need what only the main view draws together: the Hosts panel or the session list, beside the
/// host rail and its foot.
fn main_view(
    cx: &mut TestAppContext,
) -> (farhelm_helm_client::fake::FakeHelm, &mut VisualTestContext) {
    let failed = progress(&[run(2, ProvisioningOperation::Add, RunStatus::Failed)]);
    crate::hosts::tests::main_view(cx, Default::default(), vec![failed])
}

/// A right press in the rail can leave the terminal as the return target on either platform. The menu must protect
/// it both when Re-run changes meaning and when the avatar disappears altogether.
#[gpui::test]
fn a_host_menu_guards_the_session_on_either_click_focus_rule(cx: &mut TestAppContext) {
    use crate::session_list::{menu_tests::snapshot, tests::session};
    let listed = reference_hosts();
    let mut state = snapshot(&[(session("a").host(1), 0)], false);
    state.extend([hosts(&listed), progress(&[])]);
    let mut main = test_support::open_main(cx, state);
    main.terminal_live();
    for focuses in [false, true] {
        main.cx
            .update(|_, cx| crate::focus::set_click_focuses_controls(focuses, cx));
        let all = hosts(&listed);
        main.helm.push(CollectionChanges {
            collection: Collection::Hosts,
            meta: all.meta,
            upsert: all.entries,
            remove: vec![],
        });
        main.helm.push(run_changes(
            2,
            ProvisioningOperation::Add,
            RunStatus::Failed,
        ));
        test_support::settle(main.cx);
        open_from_avatar(main.cx, "host-rail-host-2");
        assert!(node(&frame(main.cx), "host-menu-rerun").is_some());
        main.helm.push(run_changes(
            2,
            ProvisioningOperation::Update,
            RunStatus::Failed,
        ));
        test_support::settle(main.cx);
        main.assert_menu_guard();
        open_from_avatar(main.cx, "host-rail-host-2");
        let rest = hosts(&[listed[0].clone(), listed[2].clone()]);
        main.helm.push(CollectionChanges {
            collection: Collection::Hosts,
            meta: rest.meta,
            upsert: rest.entries,
            remove: vec![HostView::key(2)],
        });
        test_support::settle(main.cx);
        main.assert_menu_guard();
    }
}

/// Open a host's menu from its rail avatar, drawn under `avatar` (`host-rail-host-<id>`), with a right press, as a
/// secondary click delivers it, and check that it opened.
pub(in crate::hosts) fn open_from_avatar(cx: &mut VisualTestContext, avatar: &'static str) {
    let avatar = bounds(cx, avatar);
    cx.simulate_mouse_down(
        avatar.center(),
        gpui::MouseButton::Right,
        gpui::Modifiers::none(),
    );
    cx.simulate_mouse_up(
        avatar.center(),
        gpui::MouseButton::Right,
        gpui::Modifiers::none(),
    );
    test_support::settle(cx);
    assert!(
        node(&frame(cx), "host-menu").is_some(),
        "the premise: the avatar opened its host's menu"
    );
}

/// Whether the Hosts panel shows in the list's place; fails unless exactly one of the panel and the session list is
/// drawn, so `!hosts_shown` also says the list is.
fn hosts_shown(cx: &mut VisualTestContext) -> bool {
    let nodes = frame(cx);
    let panel = node(&nodes, "hosts-panel").is_some();
    assert_ne!(
        panel,
        node(&nodes, "session-list").is_some(),
        "exactly one of the panel and the list is drawn"
    );
    panel
}

/// Why this matters: the host menu is a popover with no veil, so the page around it stays live, and the gear on the
/// host rail's foot must still open Settings in one press while a row's menu is open; a menu left up under Settings, or
/// keeping focus from it, would leave the user with two layers to dismiss and focus outside the dialog they opened. The
/// old spec `settings.spec.ts`, "settings dismisses a row menu, isolates the page and returns focus on Escape", opened
/// Settings over an open Hosts row menu and pinned that the menu went, focus started on Settings' first switch, and
/// Escape returned it to the gear.
/// Specified: with Hosts shown and `build-box`'s row menu open from its toggle, focus on Retry, a click on the gear
/// closes the menu and opens Settings with focus on Skip session confirmations; Escape closes Settings with focus on
/// the gear and nothing open.
#[gpui::test]
fn the_gear_closes_an_open_host_menu_and_opens_settings_at_its_first_switch(
    cx: &mut TestAppContext,
) {
    let (_fake, cx) = main_view(cx);
    click(cx, "hosts-panel-toggle");
    click(cx, "host-menu-toggle-2");
    assert!(
        node(&frame(cx), "host-menu").is_some(),
        "the premise: the row's menu is open"
    );
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("host-menu-retry"),
        "the premise: focus is in the menu"
    );

    click(cx, "app-settings-toggle");
    let nodes = frame(cx);
    assert!(node(&nodes, "host-menu").is_none(), "the menu went");
    assert!(
        node(&nodes, "settings-sections").is_some(),
        "the gear opened Settings"
    );
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("settings-skip-session-confirmations"),
        "focus starts on Settings' first switch"
    );
    keys(cx, "escape");
    assert!(
        !any_open(cx),
        "Escape closed Settings and nothing is left open"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("app-settings-toggle"));
}

/// Why this matters: a row's menu is a popover with no veil, so the controls around it stay live, and Add host must
/// open in one press with a host's or a session's menu open, taking that menu away rather than leaving it up under the
/// dialog or pointing at a row the dialog covers (the old "add-host-form-closes-a-stray-host-menu" and
/// "add-host-form-closes-a-stray-session-menu"). Specified: with Hosts shown and `build-box`'s menu open, a click on
/// the heading's Add host closes the menu and opens Add host, and Escape returns focus to that button; back on
/// Sessions with session `a`'s menu open, a click on the rail's Add host does the same, Escape returning focus there.
#[gpui::test]
fn add_host_takes_an_open_host_or_session_menu_away(cx: &mut TestAppContext) {
    let (_fake, cx) = main_view(cx);
    click(cx, "hosts-panel-toggle");
    click(cx, "host-menu-toggle-2");
    assert!(
        node(&frame(cx), "host-menu").is_some(),
        "the premise: the host's menu is open"
    );
    click(cx, "hosts-add");
    let nodes = frame(cx);
    assert!(node(&nodes, "host-menu").is_none(), "the host's menu went");
    assert!(node(&nodes, "add-host").is_some(), "Add host opened");
    keys(cx, "escape");
    assert!(!any_open(cx));
    assert_eq!(focused_id(cx).as_deref(), Some("hosts-add"));

    click(cx, "hosts-panel-toggle");
    assert!(!hosts_shown(cx), "the premise: Sessions shows");
    click(cx, "session-menu-a");
    assert!(
        node(&frame(cx), "session-menu").is_some(),
        "the premise: the session's menu is open"
    );
    click(cx, "host-rail-add");
    let nodes = frame(cx);
    assert!(
        node(&nodes, "session-menu").is_none(),
        "the session's menu went"
    );
    assert!(node(&nodes, "add-host").is_some(), "Add host opened");
    keys(cx, "escape");
    assert!(!any_open(cx));
    assert_eq!(focused_id(cx).as_deref(), Some("host-rail-add"));
}

/// Why this matters: one Re-run can stand for a setup or for an Update, with the same name in the same place, and only
/// the line under it says which. A press aimed at the one must not start the other, so the menu closes when that line
/// changes (R-2805S). Specified: with `build-box`'s menu open on the Re-run of a failed setup, a failed Update taking
/// that run's place closes the menu, and a press on Re-run in the frame that draws the change sends nothing. The menu
/// opened again says it tries the update, and its Re-run sends that.
#[gpui::test]
fn a_rerun_that_would_run_something_else_closes_the_menu(cx: &mut TestAppContext) {
    let (mut helm, _, cx) = open_panel(
        cx,
        vec![
            hosts(&reference_hosts()),
            progress(&[run(2, ProvisioningOperation::Add, RunStatus::Failed)]),
        ],
    );
    cx.simulate_resize(size(px(1600.), px(1000.)));
    click(cx, "host-menu-toggle-2");
    test_support::show_next_frame(cx);
    assert!(painted(&frame(cx)).contains("Run this host's setup again"));
    let position = center(cx, "host-menu-rerun");
    let update = progress(&[run(2, ProvisioningOperation::Update, RunStatus::Failed)]);
    let changes = decode_changes(CollectionChanges {
        collection: update.collection,
        meta: update.meta,
        upsert: update.entries,
        remove: vec![],
    })
    .unwrap();
    cx.update(|window, cx| {
        let store = session::current_store(cx).unwrap();
        store.update(cx, |store, cx| store.apply(&changes, cx));
        draw_emptied(window, cx);
        test_support::click_before_redraw(position, window, cx);
    });
    test_support::settle(cx);
    assert!(helm.commands().is_empty());
    assert!(!any_open(cx), "the menu closed");
    click(cx, "host-menu-toggle-2");
    test_support::show_next_frame(cx);
    assert!(painted(&frame(cx)).contains("Try the failed update again"));
    click(cx, "host-menu-rerun");
    let _ = test_support::one_command(&mut helm, Method::Post, "/api/hosts/2/update");
}

/// Why this matters: the avatar's menu is how the rail reaches a host's actions while Sessions shows, and what they
/// open must not swap the list for the Hosts panel under the user, and closing it must bring focus back to where the
/// user was before the avatar's menu opened, never to a row toggle that is not drawn (the old "rail ${action} modal
/// stays visible over Sessions and returns to its avatar", for setup, uninstall and a refused update; the old return to
/// the avatar itself gave way to R-DK175, and the secondary click that opens the menu here focuses no button).
/// Specified, with Sessions shown: from `build-box`'s avatar, Re-run's probe answered with a plan opens the setup
/// question, and its Cancel; from `gpu-1`'s, Uninstall's plan opens the uninstall question, and its Cancel; and
/// Update's plan refused opens the host refusal dialog, and its Close: each leaves Sessions shown while open and after,
/// and returns focus to where it was before the secondary click. The same holds for Cancel on a removal asked from
/// `gpu-1`'s avatar, which sends nothing at the ask or at the Cancel (the old "rail removal returns to its avatar on
/// cancel and Hosts on success", its Cancel half; focus after a removal that went through is a recorded deviation).
#[gpui::test]
fn dialogs_from_an_avatars_menu_keep_sessions_and_return_focus_where_it_was(
    cx: &mut TestAppContext,
) {
    let (mut fake, cx) = main_view(cx);
    assert!(!hosts_shown(cx), "the premise: Sessions shows");
    let plan = |uninstall: bool| {
        let mut plan = serde_json::json!({
            "probe_id": "plan-1",
            "plan": { "state_dir": "/home/dev/.local/state/farhelm" },
            "confirmation": "Farhelm will change this host:\n",
            "steps": { "lead": "Farhelm will change this host:", "steps": [], "kept": null },
        });
        if !uninstall {
            plan["result"] = serde_json::json!("provisionable");
        }
        plan
    };
    let refused = serde_json::json!("this host cannot be updated from here");
    for (avatar, item) in [
        ("host-rail-host-2", "host-menu-rerun"),
        ("host-rail-host-3", "host-menu-uninstall"),
        ("host-rail-host-3", "host-menu-update"),
    ] {
        let (path, status, body, close) = match item {
            "host-menu-rerun" => ("/api/hosts/probe", 200, plan(false), "prompt-cancel"),
            "host-menu-uninstall" => ("/api/hosts/3/uninstall", 200, plan(true), "prompt-cancel"),
            "host-menu-update" => (
                "/api/hosts/3/update",
                409,
                refused.clone(),
                "host-refusal-done",
            ),
            other => unreachable!("no case for {other}"),
        };
        let before = focused_id(cx);
        open_from_avatar(cx, avatar);
        click(cx, item);
        answer(&mut fake, path, status, Some(body));
        test_support::settle(cx);
        assert!(any_open(cx), "{item}: its dialog opened");
        assert!(!hosts_shown(cx), "{item}: Sessions still shows");
        click(cx, close);
        assert!(!any_open(cx), "{item}: {close} closed it");
        assert!(!hosts_shown(cx), "{item}: Sessions still shows after");
        assert_eq!(
            focused_id(cx),
            before,
            "{item}: focus is back where it was before {avatar}'s menu opened"
        );
    }

    let before = focused_id(cx);
    open_from_avatar(cx, "host-rail-host-3");
    click(cx, "host-menu-remove");
    assert!(any_open(cx), "the premise: the removal question opened");
    assert!(!hosts_shown(cx), "Sessions still shows while it asks");
    click(cx, "prompt-cancel");
    let sent = fake.commands();
    assert!(
        sent.iter()
            .all(|command| command.path.split('?').next() != Some("/api/hosts/3")),
        "no removal was sent: {sent:?}"
    );
    assert!(
        !any_open(cx) && !hosts_shown(cx),
        "Cancel closed it over Sessions"
    );
    assert_eq!(focused_id(cx), before);
}
