//! Tests of the Hosts panel as it draws: the heading's count and add button, a row's name, mark and phase for every
//! host, the rows as the list's items, the Details switch and the rows that open by themselves, the local host with no
//! supervisor, the read states of the host list, host text drawn escaped, and (with the real text system) a long name
//! giving way before the phase words.
//!
//! The panel runs over the helm client's fake, connected with pushed hosts and host progress built here, and the
//! tests read what it drew from GPUI's driver record of the frame, by element id (`host-row-<id>`,
//! `host-status-<id>`, `host-detail-<id>-<n>`, `host-details-toggle`). The fixtures at the top are shared with the
//! module's other tests and the screenshot goldens.

use std::sync::Arc;

use farhelm_helm_client::fake::FakeHelm;
use farhelm_helm_client::{ApiPath, Method};
use farhelm_proto::host_appearance::{HostColor, HostIcon};
use farhelm_proto::http::LOCAL_SUPERVISOR_NOT_RUNNING;
use farhelm_proto::provisioning::{ProvisioningOperation, ProvisioningView, RunStatus, StepStatus};
use farhelm_proto::ui_channel::{
    Availability, Collection, CollectionChanges, CollectionMeta, CollectionState, ConnectionStage,
    HostStateView, HostView, KeyedEntry, RefreshView,
};
use gpui::{
    AppContext as _, Context, DriverNode, Entity, HeadlessAppContext, IntoElement,
    ParentElement as _, Render, Role, Styled as _, TestAppContext, Toggled, VisualTestContext,
    Window, div, px, size,
};
use gpui_component::Root;

use super::HostsPanel;
use crate::host_text::tests::SPOOFING_CORPUS;
use crate::operations::{Command, OpKey, Work};
use crate::test_support::{self, frame, meta, started};
use crate::{assets, bootstrap, root, session};

// ---- Fixtures ------------------------------------------------------------------------------------------------------

/// Default for a fixture with a created machine and no separate provider observation.
/// Tests with more evidence (e.g. Running despite a failed dial) set the field themselves.
pub(crate) fn running_state(state: &HostStateView) -> farhelm_proto::EnvironmentRunningState {
    use farhelm_proto::EnvironmentRunningState;
    match state {
        HostStateView::Connected { .. } => EnvironmentRunningState::Running,
        HostStateView::Stopped { .. } | HostStateView::Suspended { .. } => {
            EnvironmentRunningState::NotRunning
        }
        _ => EnvironmentRunningState::Uncertain,
    }
}

/// A host as the helm pushes it: registry id `id`, the wire kind `kind`, in `state`. A local host is the registry's
/// own "this machine" with the red laptop; any other is unaliased at `dev@build-box.invalid` (a fixture name that
/// cannot resolve) with the default cloud.
pub(crate) fn host(id: i64, kind: &str, state: HostStateView) -> HostView {
    let local = kind == "local";
    let destination = (!local).then(|| "dev@build-box.invalid".to_owned());
    HostView {
        id,
        tailscale: false,
        entry_uuid: String::new(),
        kind: kind.to_owned(),
        is_session_owned: false,
        environment: None,
        container_check: None,
        name: destination
            .clone()
            .unwrap_or_else(|| "this machine".to_owned()),
        destination,
        alias: None,
        identity: None,
        remote_farhelm: None,
        remote_state_dir: None,
        yolo_without_asking: false,
        commands_without_asking: false,
        own_sessions_without_asking: false,
        links_without_asking: false,
        local_links_without_asking: false,
        icon: if local {
            HostIcon::Laptop
        } else {
            HostIcon::Cloud
        },
        color: if local {
            HostColor::Red
        } else {
            HostColor::Default
        },
        state,
        retry_probe: None,
        connection_failure: None,
        incarnation: 1,
        trash_epoch: 0,
        wake_outcome: None,
        removal_outcome: None,
        // As the helm sends them: an ordinary SSH host always carries its own credential choices (all None until
        // chosen), every other kind none.
        credentials: (kind == "ssh").then(farhelm_proto::ui_channel::HostCredentialsView::default),
        outbound_tunnels: (kind == "ssh").then(Vec::new),
        tunnels: None,
        credential_warning: None,
        provisioning_warning: None,
    }
}

/// `host` under the alias `alias` at `destination`: the helm then names it by the alias.
pub(crate) fn aliased(mut host: HostView, alias: &str, destination: &str) -> HostView {
    host.alias = Some(alias.to_owned());
    host.name = alias.to_owned();
    host.destination = Some(destination.to_owned());
    host
}

/// Connected sandbox host `id`, called `name`, made from `recipe` in the Tensorlake account; `session_owned` for one a
/// session launch created.
pub(crate) fn made_from(id: i64, name: &str, recipe: &str, session_owned: bool) -> HostView {
    let mut view = aliased(
        host(id, "tensorlake", connected()),
        name,
        "root@sandbox.invalid",
    );
    view.is_session_owned = session_owned;
    view.environment = Some(farhelm_proto::EnvironmentHostView {
        name: format!("farhelm-host-{id}"),
        place_name: None,
        target: farhelm_proto::LaunchTarget::Environment {
            recipe: recipe.into(),
            place: farhelm_proto::Place::TensorlakeAccount,
        },
        setup_unfinished: false,
        confirmed_missing: false,
        running_state: running_state(&view.state),
        size: None,
        tunnels: None,
    });
    view
}

/// A connected host at this fixture's build, `0.16.0`, as current as the helm, with identity `id-1` and three sessions.
pub(crate) fn connected() -> HostStateView {
    connected_with("0.16.0", "id-1", 3)
}

/// A connected, current host at `build` with `identity` and `sessions` sessions.
pub(crate) fn connected_with(build: &str, identity: &str, sessions: usize) -> HostStateView {
    HostStateView::Connected {
        identity: Some(identity.to_owned()),
        build_version: build.to_owned(),
        old_version: false,
        newer_version: false,
        refresh: RefreshView::Ok { sessions },
    }
}

/// A host on connection attempt `attempt`, waiting for its next try, after `error` if the last one failed.
pub(crate) fn connecting(attempt: u32, error: Option<&str>) -> HostStateView {
    HostStateView::Connecting {
        attempt,
        stage: ConnectionStage::WaitingToConnect,
        last_error: error.map(str::to_owned),
    }
}

/// A local dial failure as the helm sends it, with the socket and operating system error on one unquoted
/// line. Keep the nested causes here so a test catches the whole chain leaking into the card (R-PJQMQ).
pub(crate) const LOCAL_DIAL_FAILURE: &str = "connecting to the local supervisor: no supervisor is running on this \
     machine: supervisor does not appear to be running (socket /srv/state/supervisor.sock is not accepting \
     connections): Connection refused (os error 111)";

/// The helm's own machine with no supervisor running, the helm's dial failure reading `error`.
pub(crate) fn local_down(error: &str) -> HostStateView {
    HostStateView::Unreachable {
        cause: LOCAL_SUPERVISOR_NOT_RUNNING.to_owned(),
        last_error: error.to_owned(),
    }
}

/// A host refused at the handshake: it speaks protocol `peer` with build `9.0.0`, the helm speaks `ours` with build
/// `0.16.0`, and the helm's remedy is "update the host".
pub(crate) fn skew(peer: u32, ours: u32) -> HostStateView {
    HostStateView::VersionSkew {
        peer_protocol: peer,
        peer_build: "9.0.0".into(),
        our_protocol: ours,
        our_build: "0.16.0".into(),
        remediation: "update the host".into(),
        other_manager: None,
    }
}

/// [`skew`] on a host that another Farhelm, `ab12`, manages.
pub(crate) fn skew_managed_elsewhere(peer: u32, ours: u32) -> HostStateView {
    let mut state = skew(peer, ours);
    let HostStateView::VersionSkew { other_manager, .. } = &mut state else {
        unreachable!("skew builds a version skew");
    };
    *other_manager = Some("ab12".into());
    state
}

/// SSH reached this host and found no supervisor. The helm leaves the Update advice to the app.
pub(crate) fn remote_down() -> HostStateView {
    HostStateView::Unreachable {
        cause: farhelm_proto::http::REMOTE_SUPERVISOR_STOPPED.into(),
        last_error: "Farhelm is not running on the remote host".into(),
    }
}

/// Host `host_id`'s retained run of `operation`, in `status`.
pub(crate) fn run(
    host_id: i64,
    operation: ProvisioningOperation,
    status: RunStatus,
) -> ProvisioningView {
    ProvisioningView {
        host_id,
        run_id: Some(format!("run-{host_id}")),
        operation: Some(operation),
        status,
        steps: Vec::new(),
        message: None,
        outcome_unknown: false,
        duplicate_identity: None,
    }
}

/// The collection `kind` holding `entries` in that order, each filed under the registry id `id` gives it (hosts and
/// host progress are both keyed by a host's id).
fn collection<T: serde::Serialize>(
    kind: Collection,
    entries: &[T],
    id: impl Fn(&T) -> i64,
) -> CollectionState {
    let keys: Vec<String> = entries
        .iter()
        .map(|entry| HostView::key(id(entry)))
        .collect();
    let order: Vec<&str> = keys.iter().map(String::as_str).collect();
    CollectionState {
        collection: kind,
        meta: meta(&order),
        entries: entries
            .iter()
            .zip(&keys)
            .map(|(entry, key)| KeyedEntry {
                key: key.clone(),
                value: serde_json::to_value(entry).unwrap(),
            })
            .collect(),
    }
}

/// The hosts collection holding `listed`, in that (registry) order.
pub(crate) fn hosts(listed: &[HostView]) -> CollectionState {
    collection(Collection::Hosts, listed, |host| host.id)
}

/// Keep the refusal on host 2 frozen while the other entries change. The former holder
/// will adopt an ID that literally contains the display spelling of the space in this ID.
pub(crate) fn duplicate_hosts() -> [HostView; 2] {
    let refused = host(
        2,
        "ssh",
        HostStateView::Duplicate {
            twin: 3,
            identity: "id 9".into(),
        },
    );
    let mut other = aliased(
        host(3, "ssh", connecting(1, None)),
        "gpu-1",
        "dev@gpu.invalid",
    );
    other.identity = Some("id 9".into());
    [refused, other]
}

/// Exercise the same changes in Hosts and both cards. Only the host list changes, so an
/// open view following just the refused entry or the run would keep giving stale advice.
/// The session card replaces all connection detail with the refresh failure on the last push.
pub(crate) fn check_duplicate_changes(
    fake: &mut FakeHelm,
    cx: &mut VisualTestContext,
    read: impl Fn(&mut VisualTestContext) -> String,
) {
    let confirmed = read(cx);
    assert!(
        confirmed.contains("id<U+0020>9")
            && confirmed.contains("gpu-1")
            && confirmed.contains("remove whichever entry"),
        "{confirmed}"
    );
    let [_, mut former] = duplicate_hosts();
    former.identity = Some("id<U+0020>9".into());
    let mut current = host(4, "tensorlake", connecting(1, None));
    current.name = "sandbox-2".into();
    current.identity = Some("id 9".into());
    let mut push = |order: &[&str], changed: &[HostView], remove: Vec<String>| {
        fake.push(CollectionChanges {
            collection: Collection::Hosts,
            meta: meta(order),
            upsert: hosts(changed).entries,
            remove,
        });
        test_support::settle(cx);
        read(cx)
    };
    let unconfirmed = push(&["2", "3"], &[former], vec![]);
    assert!(
        unconfirmed.contains("when Farhelm tried to connect")
            && unconfirmed.contains("Retry")
            && !unconfirmed.contains("remove")
            && !unconfirmed.contains("gpu-1"),
        "{unconfirmed}"
    );
    let replaced = push(&["2", "3", "4"], &[current], vec![]);
    assert!(
        replaced.contains("sandbox-2")
            && replaced.contains("remove this entry")
            && !replaced.contains("gpu-1"),
        "{replaced}"
    );
    assert_eq!(push(&["2", "3"], &[], vec!["4".into()]), unconfirmed);

    // A metadata-only failure leaves the matching entry visible without confirming its claim.
    let [_, other] = duplicate_hosts();
    assert_eq!(push(&["2", "3"], &[other], vec![]), confirmed);
    fake.push(CollectionChanges {
        collection: Collection::Hosts,
        meta: CollectionMeta {
            availability: Availability::Unavailable {
                error: "registry locked".into(),
            },
            ..meta(&["2", "3"])
        },
        upsert: vec![],
        remove: vec![],
    });
    test_support::settle(cx);
}

/// The host progress collection holding `runs`, each under its host's id.
pub(crate) fn progress(runs: &[ProvisioningView]) -> CollectionState {
    collection(Collection::HostProgress, runs, |run| run.host_id)
}

/// The reference screens' three hosts (`hosts-panel`): the local host and two aliased remotes, all connected and
/// current, with fixture identities and session counts.
pub(crate) fn reference_hosts() -> Vec<HostView> {
    let mut local = host(
        1,
        "local",
        connected_with(
            "0.0.0-unreleased",
            "7a6052f7-5897-4a34-b2c7-f0c9e9ea6c89",
            3,
        ),
    );
    local.icon = HostIcon::Laptop;
    vec![
        local,
        aliased(
            host(
                2,
                "ssh",
                connected_with(
                    "0.0.0-unreleased",
                    "c1182bd3-a604-4d1e-855d-ccbf6c992b0b",
                    1,
                ),
            ),
            "build-box",
            "dev@build-box",
        ),
        aliased(
            host(
                3,
                "ssh",
                connected_with(
                    "0.0.0-unreleased",
                    "df06c6e5-a058-4377-93bb-541c9e68e940",
                    1,
                ),
            ),
            "gpu-1",
            "dev@gpu-1",
        ),
    ]
}

// ---- The harness ---------------------------------------------------------------------------------------------------

/// Both probes can create Farhelm's key even if the user cancels the creation question or skips
/// it altogether. Registration still needs the user.
pub(super) fn assert_key_disclosure(words: &str) {
    for phrase in [
        "Farhelm may create",
        "missing",
        "SSH key",
        "even if you cancel",
        "register",
    ] {
        assert!(words.contains(phrase), "{phrase:?} missing from {words:?}");
    }
}

/// A root view holding one panel, wired as every root view is, filling the window as the sidebar's column would. With a
/// column's width it also has the sidebar's help edge, without which no help can show beside the panel.
struct Harness {
    panel: Entity<HostsPanel>,
    root: root::Attachment,
    /// The panel's width, as the sidebar's column gives it, or `None` to fill the window.
    column: Option<gpui::Pixels>,
}

impl Render for Harness {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let panel = match self.column {
            Some(width) => div()
                .relative()
                .w(width)
                .h_full()
                .child(self.panel.clone())
                .child(crate::layers::beside_edge(
                    "test-hosts-help-edge",
                    window,
                    cx,
                )),
            None => div().size_full().child(self.panel.clone()),
        };
        root::wrap(panel, &self.root, window, cx)
    }
}

/// The panel over the fake helm, connected with `snapshot`, in an active window, checked once settled. Shared with the
/// host menu's and the host settings dialog's tests, which open both from a row.
pub(crate) fn open_panel(
    cx: &mut TestAppContext,
    snapshot: Vec<CollectionState>,
) -> (FakeHelm, Entity<HostsPanel>, &mut VisualTestContext) {
    open_panel_with(cx, snapshot, None)
}

/// [`open_panel`] in a column of the sidebar's width (less the rail's), as the app draws it, so a row's menu opens beside
/// the panel with room to spare instead of being pushed back over the panel's right edge by the window's.
pub(crate) fn open_panel_in_column(
    cx: &mut TestAppContext,
    snapshot: Vec<CollectionState>,
) -> (FakeHelm, Entity<HostsPanel>, &mut VisualTestContext) {
    open_panel_with(
        cx,
        snapshot,
        Some(crate::theme::metrics::SIDEBAR_WIDTH - px(56.)),
    )
}

/// [`open_panel`] with the panel `column` wide, or filling the window.
fn open_panel_with(
    cx: &mut TestAppContext,
    snapshot: Vec<CollectionState>,
    column: Option<gpui::Pixels>,
) -> (FakeHelm, Entity<HostsPanel>, &mut VisualTestContext) {
    let (mut fake, _connection) = started(cx);
    fake.connect(snapshot);
    cx.run_until_parked();
    let (harness, window) = test_support::open_view(cx, |window, cx| Harness {
        panel: cx.new(HostsPanel::new),
        root: root::attach(window, cx),
        column,
    });
    let panel = window.update(|_, cx| harness.read(cx).panel.clone());
    (fake, panel, window)
}

/// The real main view over the reference hosts and `more` collections, with Sessions showing, one session `a` open and
/// the Welcome card seen, `preferences` saying anything else; in a 1200 by 700 window with every command sent at startup
/// answered. For what needs the rail, the notices and Hosts open or closed, which the panel by itself doesn't have.
pub(crate) fn main_view(
    cx: &mut TestAppContext,
    preferences: farhelm_proto::ui_channel::Preferences,
    more: Vec<CollectionState>,
) -> (FakeHelm, &mut VisualTestContext) {
    use crate::session_list::host_rail::tests::answer_everything;
    use crate::session_list::tests::{listing, open_main, preferences_state, session};
    let mut snapshot = vec![
        listing(&["a"], &[session("a")]),
        preferences_state(farhelm_proto::ui_channel::Preferences {
            visit_history: vec!["a".to_owned()],
            welcome_seen: Some(true),
            ..preferences
        }),
        hosts(&reference_hosts()),
    ];
    snapshot.extend(more);
    let (mut fake, cx) = open_main(cx, snapshot);
    cx.simulate_resize(size(px(1200.), px(700.)));
    answer_everything(&mut fake);
    test_support::settle(cx);
    (fake, cx)
}

/// Answer the one command the window sent to `path` since the last look with `status` and `body`, and any other it
/// sent meanwhile (the list's own bookkeeping) as done; fails if none went to `path`. It checks nothing about those
/// others, so a stray request among them goes unnoticed: a test that must show something was not sent looks itself.
pub(crate) fn answer(
    fake: &mut FakeHelm,
    path: &str,
    status: u16,
    body: Option<serde_json::Value>,
) {
    let mut found = false;
    for command in fake.commands() {
        if command.path == path && !found {
            fake.reply(command.id, status, body.clone());
            found = true;
        } else {
            fake.reply(command.id, 200, None);
        }
    }
    assert!(found, "a command went to {path}");
}

/// What the window's notices are now, oldest first.
pub(crate) fn posted(cx: &mut VisualTestContext) -> Vec<crate::notices::Notice> {
    cx.update(|_, cx| crate::notices::posted(cx))
}

/// Whether the main view shows Hosts in place of Sessions.
pub(crate) fn hosts_panel_shown(cx: &mut VisualTestContext) -> bool {
    frame(cx)
        .iter()
        .any(|node| node.element_id.as_deref() == Some("hosts-panel"))
}

/// Press Shift+Tab until the control drawn as `id` has focus; fails if it never does. Backwards, because a live terminal
/// keeps Tab for its program, so a walk that enters one never leaves it: from the rail or the sidebar this one goes up
/// to the banners. Bounded well above the main view's number of stops.
pub(crate) fn walk_back_to(cx: &mut VisualTestContext, id: &str) {
    for _ in 0..60 {
        if test_support::focused_id(cx).as_deref() == Some(id) {
            return;
        }
        test_support::keys(cx, "shift-tab");
    }
    panic!("Shift+Tab never reached {id}");
}

/// Start `work` under `key` in the current operation store, as the launcher, a session's Restart, Replace or Stop, or a
/// preference save would, and return the id of the one command it sent, which the fake helm leaves unanswered until the
/// test replies: the work stays in flight until then. Shared by the hosts module's tests of refusals during a launch.
pub(crate) fn start_work(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    work: Work,
    key: OpKey,
) -> u64 {
    cx.update(|_, cx| {
        let operations = session::current_operations(cx).expect("a UI session");
        let command = Command::new(
            work,
            Method::Post,
            ApiPath::api(&["sessions"]).expect("a valid path"),
            Some(serde_json::json!({})),
            "POST /api/sessions",
        );
        operations.update(cx, |operations, cx| {
            operations
                .start(&key, command, cx, |_, _| {})
                .expect("the work started");
        });
    });
    test_support::settle(cx);
    let sent = helm.commands();
    assert_eq!(
        sent.len(),
        1,
        "the premise: {work:?} is in flight on the wire"
    );
    sent[0].id
}

/// Whether no key in the current operation store has work in flight: a step's premise that the work an earlier step
/// started has settled.
pub(crate) fn nothing_in_flight(cx: &mut VisualTestContext) -> bool {
    cx.update(|_, cx| {
        session::current_operations(cx)
            .is_some_and(|operations| !operations.read(cx).any_in_flight(|_| true))
    })
}

/// The node drawn under `id`, if any.
fn node<'a>(nodes: &'a [DriverNode], id: &str) -> Option<&'a DriverNode> {
    nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some(id))
}

/// What a screen reader gets for the node drawn under `id` ([`crate::test_support::spoken`]); fails if that is nothing.
fn label(nodes: &[DriverNode], id: &str) -> String {
    match node(nodes, id).and_then(crate::test_support::spoken) {
        Some(label) => label.to_owned(),
        None => panic!("{id} was not drawn with text a screen reader reads"),
    }
}

/// The numbered details in reading order, empty while the row is closed.
/// Separately keyed lines such as credential Retry advice aren't part of this sequence.
pub(crate) fn details(nodes: &[DriverNode], host: i64) -> Vec<String> {
    (0..)
        .map_while(|n| node(nodes, &format!("host-detail-{host}-{n}")))
        .map(|node| {
            crate::test_support::spoken(node)
                .unwrap_or_default()
                .to_owned()
        })
        .collect()
}

/// Whether the Details switch is on, as assistive technology hears it; fails if it is not drawn with a state. Shared
/// with the other hosts test modules.
pub(crate) fn details_switch(nodes: &[DriverNode]) -> bool {
    match node(nodes, "host-details-toggle").and_then(|node| node.toggled) {
        Some(state) => state == Toggled::True,
        None => panic!("the Details switch was not drawn with a state"),
    }
}

// ---- The heading and the rows --------------------------------------------------------------------------------------

/// Why this matters: the heading's count is how the panel says how many hosts the helm manages, and the old markup kept
/// the number first so a screen reader reads "3 hosts" while the screen shows "Hosts 3"; before the list is read there
/// is no number to give. Specified: the count names "3 hosts" over three hosts (session-owned ones count, as they are
/// listed) and "1 host" over one; with no hosts collection yet it is "Hosts" and the panel says it is loading; the
/// panel is the region named "Host management".
#[gpui::test]
fn the_heading_counts_the_hosts_the_helm_lists(cx: &mut TestAppContext) {
    let mut owned = host(4, "podman", connected());
    owned.is_session_owned = true;
    let mut listed = reference_hosts();
    listed.truncate(2);
    listed.push(owned);
    let (mut fake, _, cx) = open_panel(cx, vec![hosts(&listed)]);
    let nodes = frame(cx);
    assert_eq!(label(&nodes, "host-count"), "3 hosts");
    assert_eq!(
        node(&nodes, "hosts-panel").and_then(|node| node.role),
        Some(Role::Region)
    );
    assert_eq!(label(&nodes, "hosts-panel"), "Host management");
    assert!(
        node(&nodes, "host-row-4").is_some(),
        "the session-owned host has its row"
    );

    fake.push(CollectionChanges {
        collection: Collection::Hosts,
        meta: meta(&["1"]),
        upsert: Vec::new(),
        remove: vec!["2".into(), "4".into()],
    });
    test_support::settle(cx);
    assert_eq!(label(&frame(cx), "host-count"), "1 host");
}

/// Why this matters: before the first snapshot the panel knows no hosts and must not claim a count or invent rows.
/// Specified: with no hosts collection, the count reads "Hosts" and the panel says "Loading hosts…" with no rows.
#[gpui::test]
fn a_host_list_not_read_yet_says_it_is_loading(cx: &mut TestAppContext) {
    let (_fake, _, cx) = open_panel(cx, Vec::new());
    let nodes = frame(cx);
    assert_eq!(label(&nodes, "host-count"), "Hosts");
    assert_eq!(label(&nodes, "hosts-status"), "Loading hosts…");
    assert!(!nodes.iter().any(|node| {
        node.element_id
            .as_deref()
            .is_some_and(|id| id.starts_with("host-row-"))
    }));
}

/// Why this matters: a failed read is no evidence that a host went (R-7M61P: a failed registry refresh retains the
/// hosts, a failed first read invents none), and the user must be told that what they see may be stale. Specified: a
/// refresh that fails over listed hosts keeps every row and the count in the heading, under "Showing the last known
/// host list. Refresh failed: <error>". A failed first read lists no rows and says "Couldn't load the hosts list:
/// <error>", and the heading reads "Hosts" without a number: "0 hosts" would claim there are none, which nobody has
/// found out.
#[gpui::test]
fn a_failed_read_keeps_the_rows_it_had_and_says_so(cx: &mut TestAppContext) {
    let (mut fake, _, cx) = open_panel(cx, vec![hosts(&reference_hosts())]);
    let failed = |order: &[&str]| CollectionMeta {
        availability: Availability::Unavailable {
            error: "registry locked".into(),
        },
        ..meta(order)
    };
    fake.push(CollectionChanges {
        collection: Collection::Hosts,
        meta: failed(&["1", "2", "3"]),
        upsert: Vec::new(),
        remove: Vec::new(),
    });
    test_support::settle(cx);
    let nodes = frame(cx);
    assert_eq!(
        label(&nodes, "hosts-load-error"),
        "Showing the last known host list. Refresh failed: registry locked"
    );
    assert_eq!(label(&nodes, "host-count"), "3 hosts");
    for id in 1..=3 {
        assert!(
            node(&nodes, &format!("host-row-{id}")).is_some(),
            "row {id} stays"
        );
    }

    fake.push(CollectionChanges {
        collection: Collection::Hosts,
        meta: failed(&[]),
        upsert: Vec::new(),
        remove: vec!["1".into(), "2".into(), "3".into()],
    });
    test_support::settle(cx);
    let nodes = frame(cx);
    assert_eq!(
        label(&nodes, "hosts-load-error"),
        "Couldn't load the hosts list: registry locked"
    );
    assert_eq!(label(&nodes, "host-count"), "Hosts");
    assert!(node(&nodes, "host-row-1").is_none());
}

/// Why this matters: the row names a host the way the user knows it (the alias, or "Local (this machine)" for the
/// helm's own machine under the registry's name), with its identity mark saying where it is, and its phase words are
/// its status at a glance. The words for every phase are pinned by `identity/phase/tests.rs`; this proves the row draws
/// them. Specified: the local host, an aliased remote with an old build and a connecting unaliased remote are each
/// named by their shown name, their marks by "Local" or "Remote", and their statuses by their phase words.
#[gpui::test]
fn every_row_shows_its_name_mark_and_phase_words(cx: &mut TestAppContext) {
    let mut old = connected();
    if let HostStateView::Connected { old_version, .. } = &mut old {
        *old_version = true;
    }
    let listed = vec![
        host(1, "local", connected()),
        aliased(host(2, "ssh", old), "build-box", "dev@build-box.invalid"),
        host(3, "ssh", connecting(2, Some("refused"))),
    ];
    let (_fake, _, cx) = open_panel(cx, vec![hosts(&listed)]);
    let nodes = frame(cx);
    let row = |id: i64| {
        [
            label(&nodes, &format!("host-row-{id}")),
            label(&nodes, &format!("host-mark-{id}")),
            label(&nodes, &format!("host-status-{id}")),
        ]
    };
    assert_eq!(row(1), ["Local (this machine)", "Local", "Connected"]);
    assert_eq!(row(2), ["build-box", "Remote", "Old version"]);
    assert_eq!(row(3), ["dev@build-box.invalid", "Remote", "Connecting"]);
}

/// Why this matters: assistive technology reads the rows as the items of the list "Hosts", as the old markup's `ul`
/// and `li` made them; a row drawn outside the list, or without the item role, reads as loose text and controls. The
/// test bridge's snapshot builds its tree from the same parents. Specified: every row is drawn with the list-item role
/// and named by its host's shown name, inside the element with the list role named "Hosts".
#[gpui::test]
fn every_row_is_an_item_of_the_hosts_list(cx: &mut TestAppContext) {
    let (_fake, _, cx) = open_panel(cx, vec![hosts(&reference_hosts())]);
    let nodes = frame(cx);
    let list = nodes
        .iter()
        .position(|node| node.element_id.as_deref() == Some("host-list"))
        .expect("the list was drawn");
    assert_eq!(
        (nodes[list].role, nodes[list].label.as_deref()),
        (Some(Role::List), Some("Hosts"))
    );
    let inside = |mut at: usize| loop {
        match nodes[at].parent {
            Some(parent) if parent == list => return true,
            Some(parent) => at = parent,
            None => return false,
        }
    };
    for (id, name) in [(1, "Local (this machine)"), (2, "build-box"), (3, "gpu-1")] {
        let row = nodes
            .iter()
            .position(|node| node.element_id.as_deref() == Some(&format!("host-row-{id}")))
            .unwrap_or_else(|| panic!("row {id} was drawn"));
        assert_eq!(
            (nodes[row].role, nodes[row].label.as_deref()),
            (Some(Role::ListItem), Some(name))
        );
        assert!(inside(row), "row {id} is drawn inside the list");
    }
}

/// Why this matters: the heading's add button is the panel's own way to add a host, beside the host rail's Add host,
/// and closing the dialog it opens must return focus to where it was before it opened on every platform (R-DK175):
/// to the button where the click focused it, and not to it on macOS, where the click leaves the button unfocused.
/// Specified: the heading draws a button named "Add host"; under macOS's click rule a click on it opens the Add host
/// dialog, and Escape closes it with focus where it was before the click; under Linux's rule Escape leaves focus on
/// the button.
#[gpui::test]
fn the_headings_add_button_opens_add_host_and_escape_returns_focus_where_it_was(
    cx: &mut TestAppContext,
) {
    let (_fake, _, cx) = open_panel(cx, vec![hosts(&reference_hosts())]);
    let nodes = frame(cx);
    assert_eq!(
        node(&nodes, "hosts-add").map(|node| (node.role, node.label.as_deref())),
        Some((Some(Role::Button), Some("Add host")))
    );
    let before = test_support::focused_id(cx);
    assert_ne!(before.as_deref(), Some("hosts-add"), "the premise");
    for (click_focuses, expected) in [(false, before), (true, Some("hosts-add".to_string()))] {
        cx.update(|_, cx| crate::focus::set_click_focuses_controls(click_focuses, cx));
        test_support::click(cx, "hosts-add");
        assert!(
            node(&frame(cx), "add-host").is_some(),
            "the Add host dialog opened"
        );
        test_support::keys(cx, "escape");
        assert!(node(&frame(cx), "add-host").is_none(), "Escape closed it");
        assert_eq!(
            test_support::focused_id(cx),
            expected,
            "click focuses: {click_focuses}"
        );
    }
}

// ---- Disclosure ----------------------------------------------------------------------------------------------------

/// A retained row can still show the ID that caused the refusal. It can't tell the
/// user which other entry to remove when a refresh failed.
#[gpui::test]
fn duplicate_details_follow_the_current_host_list(cx: &mut TestAppContext) {
    let (mut fake, _, cx) = open_panel(cx, vec![hosts(&duplicate_hosts())]);
    test_support::click(cx, "host-details-toggle");
    check_duplicate_changes(&mut fake, cx, |cx| details(&frame(cx), 2).join(" "));
    assert_eq!(
        details(&frame(cx), 2),
        [
            "Another entry had this Farhelm ID (id<U+0020>9) when Farhelm tried to connect.",
            "Choose Retry from this host's menu in Hosts to check again.",
        ]
    );
}

/// Why this matters: Details is how the user sees the evidence and remedies behind every phase (R-NBDPZ: it "reveals
/// the version, identity, session count, remedies, diagnostics ... under every row"), it starts off and is never saved,
/// and the sidebar keeps one panel so the choice survives a swap to Sessions and back. Specified: with the switch off no
/// row shows details; one click turns it on for every row (the aliased host's destination first, then its version,
/// identity and sessions); drawing the same panel again keeps it on; another click closes every row.
#[gpui::test]
fn details_open_and_close_every_row(cx: &mut TestAppContext) {
    let (_fake, _, cx) = open_panel(cx, vec![hosts(&reference_hosts())]);
    let nodes = frame(cx);
    assert!(!details_switch(&nodes), "the premise: Details starts off");
    for id in 1..=3 {
        assert_eq!(
            details(&nodes, id),
            Vec::<String>::new(),
            "row {id} is closed"
        );
    }

    test_support::click(cx, "host-details-toggle");
    let nodes = frame(cx);
    assert!(details_switch(&nodes));
    assert_eq!(
        details(&nodes, 1),
        ["Farhelm 0.0.0-unreleased · ID 7a6052f7-5897-4a34-b2c7-f0c9e9ea6c89 · 3 sessions"]
    );
    assert_eq!(
        details(&nodes, 2),
        [
            "Destination: dev@build-box",
            "Farhelm 0.0.0-unreleased · ID c1182bd3-a604-4d1e-855d-ccbf6c992b0b · 1 session",
        ]
    );
    assert_eq!(details(&nodes, 3).len(), 2);
    test_support::redraw(cx);
    assert!(details_switch(&frame(cx)), "a redraw keeps the choice");

    test_support::click(cx, "host-details-toggle");
    let nodes = frame(cx);
    assert!(!details_switch(&nodes));
    for id in 1..=3 {
        assert_eq!(
            details(&nodes, id),
            Vec::<String>::new(),
            "row {id} closed again"
        );
    }
}

/// Why this matters: a failure must show its evidence without the user having to find the switch (the goal: a row
/// "opens itself on a failure and shows remedies and diagnostics"), but only that row, and the global switch stays the
/// user's. Specified: with Details off, a host whose last run failed opens with its details, a host whose Update is
/// still running stays closed (R-0JGEP: "A running update never opens its host row by itself"), and the switch stays
/// off; once a later run of the failed host completes, its row closes.
#[gpui::test]
fn a_failed_run_opens_only_its_own_row(cx: &mut TestAppContext) {
    let listed = reference_hosts();
    let (mut fake, _, cx) = open_panel(
        cx,
        vec![
            hosts(&listed),
            progress(&[
                run(2, ProvisioningOperation::Update, RunStatus::Failed),
                run(3, ProvisioningOperation::Update, RunStatus::Running),
            ]),
        ],
    );
    let nodes = frame(cx);
    assert!(!details_switch(&nodes), "nothing turned the switch on");
    assert_eq!(details(&nodes, 1), Vec::<String>::new());
    assert_eq!(details(&nodes, 2).len(), 2, "the failed host's row is open");
    assert_eq!(
        details(&nodes, 3),
        Vec::<String>::new(),
        "a running Update stays folded"
    );

    fake.push(CollectionChanges {
        collection: Collection::HostProgress,
        meta: meta(&["2", "3"]),
        upsert: vec![KeyedEntry {
            key: "2".into(),
            value: serde_json::to_value(run(
                2,
                ProvisioningOperation::Update,
                RunStatus::Completed,
            ))
            .unwrap(),
        }],
        remove: Vec::new(),
    });
    test_support::settle(cx);
    assert_eq!(
        details(&frame(cx), 2),
        Vec::<String>::new(),
        "success closes it"
    );
}

/// Why this matters: when the helm refuses work on a host (a save of its settings, an Update's plan), the refusal is
/// shown where the host is, with the row open so its remedies are beside it, and it stays until the next work on the
/// host replaces it. Specified: before the refusal the row is closed; after the helm refuses work under the host's key,
/// the row shows both lines of the helm's refusal escaped and opens its details. The other rows stay closed.
#[gpui::test]
fn a_refusal_shows_under_its_row_and_opens_it(cx: &mut TestAppContext) {
    let (mut fake, _, cx) = open_panel(cx, vec![hosts(&reference_hosts())]);
    assert_eq!(
        details(&frame(cx), 2),
        Vec::<String>::new(),
        "the premise: closed"
    );
    cx.update(|_, cx| {
        let operations = session::current_operations(cx).expect("a UI session");
        let command = Command::new(
            Work::Save,
            Method::Patch,
            ApiPath::api(&["hosts", "2"]).unwrap(),
            Some(serde_json::json!({ "alias": "x" })),
            "PATCH /api/hosts/[host]",
        );
        operations.update(cx, |operations, cx| {
            operations
                .start(&OpKey::host("2"), command, cx, |_, _| {})
                .unwrap();
        });
    });
    test_support::settle(cx);
    let sent = fake.commands();
    assert_eq!(sent.len(), 1, "the premise: the save went out");
    fake.reply(
        sent[0].id,
        409,
        Some(serde_json::json!("alias\u{202E} taken\nchoose another")),
    );
    test_support::settle(cx);
    let nodes = frame(cx);
    assert_diagnostic(
        &nodes,
        "host-error-2",
        "alias<U+202E> taken\nchoose another",
    );
    assert_eq!(details(&nodes, 2).len(), 2, "the refused host's row opened");
    assert_eq!(details(&nodes, 1), Vec::<String>::new());
    assert!(node(&nodes, "host-error-1").is_none());
}

/// The name and the painted output must agree even when the message contains line feeds.
/// Check the isolated parts in the driver record too, since the name itself omits those delimiters.
pub(super) fn assert_diagnostic(nodes: &[DriverNode], id: &str, expected: &str) {
    assert_eq!(label(nodes, id), expected);
    let painted = crate::session_list::tests::texts_within(nodes, id);
    for part in expected.split('\n') {
        assert!(
            painted
                .iter()
                .any(|text| crate::host_text::tests::paints_isolated(&text.text, part)),
            "{id}: {painted:?}"
        );
    }
}

// ---- Setup progress ------------------------------------------------------------------------------------------------

/// Host 3's setup `run-3` in `status`, with three steps in `steps`' statuses: "Create directories", "Install the
/// farhelm binary" and "Connect to the supervisor".
fn setup_run(status: RunStatus, steps: [StepStatus; 3]) -> ProvisioningView {
    let mut view = run(3, ProvisioningOperation::Add, status);
    view.steps = [
        "Create directories",
        "Install the farhelm binary",
        "Connect to the supervisor",
    ]
    .into_iter()
    .zip(steps)
    .map(|(name, status)| crate::hosts::progress::tests::step(name, status))
    .collect();
    view
}

/// Push `view` as host 3's progress, replacing whatever was there, and settle.
fn push_run(fake: &mut FakeHelm, view: &ProvisioningView, cx: &mut VisualTestContext) {
    push(fake, progress(std::slice::from_ref(view)), cx);
}

/// Push `state` as the helm pushes a change: every entry it holds upserted, in its order, nothing removed; then settle.
fn push(fake: &mut FakeHelm, state: CollectionState, cx: &mut VisualTestContext) {
    fake.push(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: state.entries,
        remove: Vec::new(),
    });
    test_support::settle(cx);
}

/// Every line of text the window painted, joined with single spaces.
fn painted(nodes: &[DriverNode]) -> String {
    let lines: Vec<String> = nodes
        .iter()
        .flat_map(|node| node.texts.iter().map(|line| line.text.to_string()))
        .collect();
    lines.join(" ")
}

/// Why this matters: R-ZCG2R: "the running row expands once to show the helm's steps", "the user may fold it", a folded
/// run's "inline status still says setting up or uninstalling and shows the step count, the current step and the
/// elapsed time", and "success folds the row". The drive of the first Add host port found a new host's row showing no
/// progress at all. Specified: with Details off, a running setup opens its row with "Setup provisioning Running", each
/// step named with its result word, and Collapse; the inline status in place of the phase words reads 1 of 3 steps done
/// with the running step named; Collapse closes the row and leaves the status; the same run pushed again stays folded;
/// its success takes the status and the steps away and the row stays closed, back to its phase words.
#[gpui::test]
fn a_running_setup_opens_its_row_once_and_collapse_folds_it(cx: &mut TestAppContext) {
    let running = setup_run(
        RunStatus::Running,
        [
            StepStatus::Completed,
            StepStatus::Running,
            StepStatus::Pending,
        ],
    );
    let (mut fake, _, cx) = open_panel(
        cx,
        vec![
            hosts(&reference_hosts()),
            progress(std::slice::from_ref(&running)),
        ],
    );
    let nodes = frame(cx);
    assert!(!details_switch(&nodes), "the premise: Details is off");
    assert_eq!(label(&nodes, "host-run-title-3"), "Host setup Running");
    let steps: Vec<String> = (0..3)
        .map(|n| label(&nodes, &format!("host-step-3-{n}")))
        .collect();
    assert_eq!(
        steps,
        [
            "Create directories: Completed",
            "Install the farhelm binary: Running",
            "Connect to the supervisor: Pending",
        ]
    );
    assert_eq!(
        label(&nodes, "host-status-3"),
        "Setting up: 1 of 3 steps done, now Install the farhelm binary"
    );
    assert!(
        node(&nodes, "host-run-fold-3").is_some(),
        "Collapse is offered"
    );
    assert!(
        node(&nodes, "host-run-2").is_none(),
        "no other row shows a run"
    );

    test_support::click(cx, "host-run-fold-3");
    let nodes = frame(cx);
    assert!(node(&nodes, "host-run-3").is_none(), "folded");
    assert_eq!(details(&nodes, 3), Vec::<String>::new(), "the row closed");
    assert!(
        label(&nodes, "host-status-3").starts_with("Setting up: 1 of 3"),
        "the inline status stays"
    );
    let mut later = running.clone();
    later.steps[1].status = StepStatus::Completed;
    later.steps[2].status = StepStatus::Running;
    push_run(&mut fake, &later, cx);
    assert!(
        node(&frame(cx), "host-run-3").is_none(),
        "the run's progress keeps its fold"
    );

    push_run(
        &mut fake,
        &setup_run(
            RunStatus::Completed,
            [
                StepStatus::Completed,
                StepStatus::Completed,
                StepStatus::Completed,
            ],
        ),
        cx,
    );
    let nodes = frame(cx);
    assert_eq!(
        label(&nodes, "host-status-3"),
        "Connected",
        "the phase words are back"
    );
    assert!(node(&nodes, "host-run-3").is_none());
    assert_eq!(
        details(&nodes, 3),
        Vec::<String>::new(),
        "success leaves it folded"
    );
}

/// Uninstall can discover the conflict after confirmation. Copy must show
/// the ID from that run exactly once, even if Hosts now looks healthy.
#[gpui::test]
fn duplicate_uninstall_progress_copies_the_reported_id(cx: &mut TestAppContext) {
    use farhelm_proto::ui_channel::{DuplicateIdentityRefusal, DuplicateIdentitySurface};
    let mut run = run(3, ProvisioningOperation::Uninstall, RunStatus::Failed);
    run.message = Some("fallback prod<U+0020>1".into());
    run.duplicate_identity = Some(DuplicateIdentityRefusal {
        identity: "prod 1".into(),
        holder_name: Some("builder".into()),
        surface: DuplicateIdentitySurface::Uninstall,
    });
    let (_fake, _, cx) = open_panel(cx, vec![hosts(&reference_hosts()), progress(&[run])]);
    test_support::click(cx, "host-copy-run-3");
    let copied = cx
        .read_from_clipboard()
        .and_then(|item| item.text())
        .unwrap();
    assert!(
        copied.contains("prod<U+0020>1") && copied.contains("builder"),
        "{copied}"
    );
    assert!(copied.ends_with(crate::host_text::REMOVE_INSTEAD));
    let nodes = frame(cx);
    assert_eq!(label(&nodes, "host-run-message-3"), copied);
    let painted = crate::session_list::tests::texts_within(&nodes, "host-run-message-3");
    assert!(
        painted
            .iter()
            .any(|text| crate::host_text::tests::paints_isolated(&text.text, "prod<U+0020>1"))
    );
}

/// A refusal before installation has no failed step. Copy must still
/// preserve the lines the user sees, including escaped controls.
#[gpui::test]
fn a_preflight_failure_copies_the_run_error(cx: &mut TestAppContext) {
    let mut run = setup_run(
        RunStatus::Failed,
        [
            StepStatus::Pending,
            StepStatus::Pending,
            StepStatus::Pending,
        ],
    );
    run.message = Some("Check failed\ntry again".into());
    let (_fake, _, cx) = open_panel(cx, vec![hosts(&reference_hosts()), progress(&[run])]);
    let nodes = frame(cx);
    assert!(node(&nodes, "host-step-3-0-message").is_none());
    assert_diagnostic(&nodes, "host-run-message-3", "Check failed\ntry again");
    test_support::click(cx, "host-copy-run-3");
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("Check failed\ntry again")
    );
}

/// A prepared sandbox can repeat the step error on the run. Even then
/// the panel shows the error once and keeps the step's Copy action.
#[gpui::test]
fn a_repeated_run_error_leaves_only_the_step(cx: &mut TestAppContext) {
    let mut run = setup_run(
        RunStatus::Failed,
        [StepStatus::Failed, StepStatus::Pending, StepStatus::Pending],
    );
    run.message = Some("No space".into());
    run.steps[0].message = run.message.clone();
    let (_fake, _, cx) = open_panel(cx, vec![hosts(&reference_hosts()), progress(&[run])]);
    let nodes = frame(cx);
    assert_eq!(label(&nodes, "host-step-3-0-message"), "No space");
    assert!(node(&nodes, "host-run-message-3").is_none());
    assert!(node(&nodes, "host-copy-run-3").is_some());
}

/// Discovery skips the planned installation. Without the run's explanation
/// the user would see a completed setup with no work done.
#[gpui::test]
fn discovery_explains_why_setup_was_skipped(cx: &mut TestAppContext) {
    let mut run = setup_run(RunStatus::Completed, [const { StepStatus::Skipped }; 3]);
    let reason = "Farhelm reconnected to the running supervisor (build 1.0) without reinstalling.";
    run.message = Some(reason.into());
    let (_fake, _, cx) = open_panel(cx, vec![hosts(&reference_hosts()), progress(&[run])]);
    test_support::click(cx, "host-details-toggle");
    assert_eq!(label(&frame(cx), "host-run-message-3"), reason);
}

/// Joined advice must not double the step warnings. With saved advice
/// the host owns both messages even after dismissal. Without it the steps do.
#[gpui::test]
fn two_setup_warnings_each_appear_once(cx: &mut TestAppContext) {
    let mut run = setup_run(
        RunStatus::Completed,
        [
            StepStatus::Degraded,
            StepStatus::Degraded,
            StepStatus::Completed,
        ],
    );
    let warnings = vec![
        "Enable lingering".to_owned(),
        "Check permissions".to_owned(),
    ];
    run.message = Some(warnings.join("; "));
    for (step, text) in run.steps.iter_mut().zip(&warnings) {
        step.message = Some(text.clone());
    }
    let mut row = host(3, "ssh", connected());
    let (mut fake, _, cx) = open_panel(
        cx,
        vec![hosts(std::slice::from_ref(&row)), progress(&[run])],
    );
    test_support::click(cx, "host-details-toggle");
    for dismissed in [None, Some(false), Some(true)] {
        if let Some(dismissed) = dismissed {
            row.provisioning_warning = Some(farhelm_proto::provisioning::ProvisioningWarning {
                operation: ProvisioningOperation::Add,
                warnings: warnings.clone(),
                dismissed,
            });
            push(&mut fake, hosts(std::slice::from_ref(&row)), cx);
        }
        let nodes = frame(cx);
        assert!(node(&nodes, "host-run-message-3").is_none());
        for text in &warnings {
            assert_eq!(
                painted(&nodes).matches(text.as_str()).count(),
                1,
                "{text}, dismissed={dismissed:?}"
            );
        }
    }
}

/// Why this matters: R-ZCG2R: "Failure opens the row for its reason", whatever the user folded, and
/// the drive of the first Add host port found a failed setup's reason ("disk full") shown nowhere. Specified: a running
/// setup the user folded, once pushed failed with its step's reason and the run's message, opens its row with
/// "Host setup Failed" and no Collapse. Copy preserves line breaks, even blank lines, without
/// letting host control characters change the direction of the next line.
#[gpui::test]
fn a_failed_setup_opens_its_row_with_the_step_and_the_reason(cx: &mut TestAppContext) {
    let running = setup_run(
        RunStatus::Running,
        [
            StepStatus::Completed,
            StepStatus::Running,
            StepStatus::Pending,
        ],
    );
    let (mut fake, _, cx) = open_panel(
        cx,
        vec![
            hosts(&reference_hosts()),
            progress(std::slice::from_ref(&running)),
        ],
    );
    test_support::click(cx, "host-run-fold-3");
    assert!(
        node(&frame(cx), "host-run-3").is_none(),
        "the premise: folded"
    );

    let mut failed = setup_run(
        RunStatus::Failed,
        [
            StepStatus::Completed,
            StepStatus::Failed,
            StepStatus::Pending,
        ],
    );
    failed.steps[1].message = Some("disk full\n\nremove \"old\"\u{202e}".into());
    failed.message = Some(
        "Install the farhelm binary failed. Choose Re-run in this host's menu to try again.".into(),
    );
    push_run(&mut fake, &failed, cx);
    let nodes = frame(cx);
    assert_eq!(label(&nodes, "host-run-title-3"), "Host setup Failed");
    assert_eq!(
        label(&nodes, "host-step-3-1"),
        "Install the farhelm binary: Failed"
    );
    assert_diagnostic(
        &nodes,
        "host-step-3-1-message",
        "disk full\n\nremove \"old\"<U+202E>",
    );
    assert_eq!(
        label(&nodes, "host-run-message-3"),
        "Install the farhelm binary failed. Choose Re-run in this host's menu to try again."
    );
    assert!(
        node(&nodes, "host-run-fold-3").is_none(),
        "a failure cannot be folded"
    );
    test_support::click(cx, "host-copy-run-3");
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some(label(&nodes, "host-step-3-1-message").as_str())
    );
    assert_eq!(label(&nodes, "host-status-3"), "Connected");
    assert!(!details(&nodes, 3).is_empty(), "the row's details show too");
}

/// Preparing a snapshot can take long enough to wonder whether every new host will take this long.
/// Keep the helm's explanation of when preparation recurs above the running step's message and
/// visible even when the user folds the row (R-B2292).
/// The Hosts row leaves the other steps' explanations out; the progress hover card shows them (R-38S1R).
#[gpui::test]
fn the_step_list_explains_snapshot_preparation_and_no_other_step(cx: &mut TestAppContext) {
    const PREPARATION: &str = "Farhelm prepares a snapshot on first use, after a rebuild or Farhelm update, or when the prepared snapshot is more than 24 hours old.";
    const LEFT_OUT: &str = "Creates ~/.local/share/farhelm and keeps what is there.";
    let step = crate::hosts::progress::tests::step;
    let mut running = run(3, ProvisioningOperation::Add, RunStatus::Running);
    let mut done = step("Create directories", StepStatus::Completed);
    done.explanation = Some(LEFT_OUT.into());
    let mut preparing = step("Prepare snapshot", StepStatus::Running);
    assert_eq!(
        preparing.step, "prepare-snapshot",
        "the premise: the helm's id"
    );
    preparing.explanation = Some(PREPARATION.into());
    preparing.message = Some("Building the recipe's snapshot".into());
    running.steps = vec![done, preparing];
    let (_fake, _, cx) = open_panel(cx, vec![hosts(&reference_hosts()), progress(&[running])]);
    let nodes = frame(cx);
    assert_eq!(label(&nodes, "host-step-3-1-explanation"), PREPARATION);
    assert_eq!(
        label(&nodes, "host-step-3-1-message"),
        "Building the recipe's snapshot"
    );
    // Both lines are drawn (the labels above), so their tops compare; by the driver's nodes, since a host sentence has
    // an id but no debug selector.
    let top = |id: &str| node(&nodes, id).map(|node| node.bounds.top());
    assert!(
        top("host-step-3-1-explanation") < top("host-step-3-1-message"),
        "explanation first"
    );
    assert!(node(&nodes, "host-step-3-0-explanation").is_none());
    assert!(
        !painted(&nodes).contains(LEFT_OUT),
        "the other step's explanation stays out of the row"
    );
    test_support::click(cx, "host-run-fold-3");
    let folded = frame(cx);
    assert!(
        node(&folded, "host-run-3").is_none(),
        "the step list is folded"
    );
    assert_eq!(
        label(&folded, "host-3-folded-prepare-explanation"),
        PREPARATION
    );
    assert!(!painted(&folded).contains(LEFT_OUT));
}

/// Why this matters: the helm registers a host when it accepts its setup, before the setup runs, so the new host's row
/// must appear with the run's steps as they go, and its menu must hold what would change the host under the run
/// (`provisioning.spec.ts`, "accepted ADD registers before execution and releases the page lock while running"; the
/// rail's half is the rail's, and what the menu offers once the run ends is `offers/tests.rs`'
/// `a_running_run_holds_the_host_until_it_ends`). Specified: a pushed new host 4 with a running setup run gets a row
/// showing "Setup provisioning Running", whose menu offers no Update and no Re-run, and whose Settings does nothing
/// when clicked (no dialog, nothing sent, the menu staying).
#[gpui::test]
fn an_accepted_setups_host_appears_with_its_run_and_its_menu_waits_for_it(cx: &mut TestAppContext) {
    let (mut fake, _, cx) = open_panel(cx, vec![hosts(&reference_hosts()), progress(&[])]);
    // Room for the fourth row with its steps open, and for its menu beside it.
    cx.simulate_resize(size(px(1600.), px(1000.)));
    test_support::settle(cx);
    let mut listed = reference_hosts();
    listed.push(aliased(
        host(4, "ssh", connecting(1, None)),
        "new-box",
        "dev@new-box",
    ));
    let mut setup = setup_run(
        RunStatus::Running,
        [
            StepStatus::Completed,
            StepStatus::Running,
            StepStatus::Pending,
        ],
    );
    setup.host_id = 4;
    setup.run_id = Some("run-4".into());
    push(&mut fake, hosts(&listed), cx);
    push(&mut fake, progress(std::slice::from_ref(&setup)), cx);
    assert_eq!(label(&frame(cx), "host-row-4"), "new-box");
    assert_eq!(label(&frame(cx), "host-run-title-4"), "Host setup Running");
    test_support::click(cx, "host-menu-toggle-4");
    let nodes = frame(cx);
    assert!(node(&nodes, "host-menu-update").is_none());
    assert!(node(&nodes, "host-menu-rerun").is_none());
    test_support::click(cx, "host-menu-settings");
    assert!(
        node(&frame(cx), "host-settings").is_none() && fake.commands().is_empty(),
        "Settings waits for the run"
    );
    assert!(test_support::any_open(cx), "the menu stayed");
}

/// The text the window painted in its last drawn frame, without drawing another: so only a redraw the app asked for by
/// itself can have changed it. Call [`frame`] once first, which turns the window's driver record on.
fn last_painted(cx: &mut VisualTestContext) -> String {
    painted(&cx.update(|window, _| window.driver_nodes().to_vec()))
}

/// How often the Hosts panel rendered since the render counter was last reset.
fn panel_renders(cx: &mut VisualTestContext) -> usize {
    cx.update(|_, cx| crate::render_count::count("hosts-panel", cx))
}

/// Why this matters: the elapsed time is measured by the client (R-0JGEP: "client-measured elapsed time"), and it must
/// keep counting on its own while nothing else changes, in an inactive window (often still on screen) and under
/// reduced motion too, where no pulse redraws the panel. The ticker's one-second clock, which the panel holds while a
/// run's time shows, is the only thing that redraws it then, so this reads what the window last drew rather than
/// drawing a frame of its own. Specified: in an inactive window under reduced motion, a setup running when the panel
/// first sees it reads "0:00"; after 7 seconds on the executor's clock, with nothing pushed, the panel has redrawn by
/// itself and reads "0:07", and after 63 more, "1:10"; once the run completes, the panel lets go of the clock, and 5
/// more seconds redraw it not once.
#[gpui::test]
fn the_elapsed_time_counts_from_when_the_panel_first_saw_the_run(cx: &mut TestAppContext) {
    let running = setup_run(
        RunStatus::Running,
        [
            StepStatus::Running,
            StepStatus::Pending,
            StepStatus::Pending,
        ],
    );
    let (mut fake, _, cx) = open_panel(
        cx,
        vec![
            hosts(&reference_hosts()),
            progress(std::slice::from_ref(&running)),
        ],
    );
    cx.update(|_, cx| crate::ticker::set_reduced_motion(true, cx));
    cx.deactivate_window();
    assert!(
        !cx.update(|window, cx| crate::ticker::is_active(window, cx)),
        "the premise: the window counts as inactive"
    );
    let first = painted(&frame(cx));
    assert!(first.contains("0:00"), "0:00 is painted: {first}");
    for (wait, clock) in [(7, "0:07"), (63, "1:10")] {
        cx.update(|_, cx| crate::render_count::reset(cx));
        test_support::advance(cx, std::time::Duration::from_secs(wait));
        assert!(panel_renders(cx) > 0, "the panel redrew by itself");
        let text = last_painted(cx);
        assert!(text.contains(clock), "{clock} is painted: {text}");
    }

    push_run(
        &mut fake,
        &setup_run(
            RunStatus::Completed,
            [
                StepStatus::Completed,
                StepStatus::Completed,
                StepStatus::Completed,
            ],
        ),
        cx,
    );
    cx.update(|_, cx| crate::render_count::reset(cx));
    test_support::advance(cx, std::time::Duration::from_secs(5));
    assert_eq!(panel_renders(cx), 0, "no clock is left to keep");
}

/// Why this matters: an Update's inline status shows its elapsed time just as a setup's does, so the panel must hold
/// the one-second clock for an Update's run too; and since the sidebar keeps its one panel for the window's life, the
/// panel must let go of that clock when the sidebar hides it through its `hidden` hook, or the clock's loop would keep
/// waking every second for a panel nobody sees. (That the sidebar calls the hook on every way out of Hosts is pinned by
/// the pulse tests below.) Specified: under reduced motion, so that no pulse redraws the panel, with host 3's Update
/// running and its status read out as an Update's, one second on the executor's clock redraws the panel by itself to
/// read "0:01"; once `hidden` is called, 3 more seconds redraw it not once.
#[gpui::test]
fn an_updates_clock_counts_until_the_panel_is_hidden(cx: &mut TestAppContext) {
    let mut updating = run(3, ProvisioningOperation::Update, RunStatus::Running);
    updating.steps = vec![
        crate::hosts::progress::tests::step("Install the farhelm binary", StepStatus::Running),
        crate::hosts::progress::tests::step("Restart the supervisor", StepStatus::Pending),
    ];
    let (_fake, panel, cx) = open_panel(
        cx,
        vec![
            hosts(&reference_hosts()),
            progress(std::slice::from_ref(&updating)),
        ],
    );
    cx.update(|_, cx| crate::ticker::set_reduced_motion(true, cx));
    let nodes = frame(cx);
    assert!(
        label(&nodes, "host-status-3").starts_with("Updating: 0 of 2 steps done"),
        "the premise: the row shows the Update's run"
    );

    cx.update(|_, cx| crate::render_count::reset(cx));
    test_support::advance(cx, std::time::Duration::from_secs(1));
    assert!(
        panel_renders(cx) > 0,
        "the clock redrew the panel by itself"
    );
    let text = last_painted(cx);
    assert!(text.contains("0:01"), "0:01 is painted: {text}");

    panel.update(cx, |panel, cx| panel.hidden(cx));
    cx.update(|_, cx| crate::render_count::reset(cx));
    test_support::advance(cx, std::time::Duration::from_secs(3));
    assert_eq!(
        panel_renders(cx),
        0,
        "a hidden panel holds no clock to redraw it"
    );
}

/// The main window over a fleet with no sessions, `reference_hosts` and `runs` as the host progress, Sessions showing:
/// the sidebar as the app draws it, with its one Hosts panel made but not drawn.
fn main_with_runs<'a>(
    cx: &'a mut TestAppContext,
    runs: &[ProvisioningView],
) -> (FakeHelm, &'a mut VisualTestContext) {
    crate::session_list::tests::open_main(cx, main_snapshot(runs))
}

/// [`main_with_runs`]'s snapshot.
fn main_snapshot(runs: &[ProvisioningView]) -> Vec<CollectionState> {
    vec![
        crate::session_list::tests::listing(&[], &[]),
        crate::session_list::tests::preferences(&[], None),
        hosts(&reference_hosts()),
        progress(runs),
    ]
}

/// Why this matters: the panel keeps a run's first sight from the moment the run is pushed, whether or not Hosts shows
/// (that is what its store subscription is for), because R-0JGEP's elapsed time counts the run, not how long the panel
/// has been open; and what it keeps belongs to one UI session, so a reset starts it over, as the old app's reload did.
/// Specified: with Sessions showing, a setup pushed running and 5 seconds later Hosts pressed shows the row open with
/// "0:05"; after Collapse and a reset that brings the same run back, the row is open again and reads "0:00".
#[gpui::test]
fn a_run_keeps_its_clock_while_hosts_is_closed_and_a_reset_starts_it_over(cx: &mut TestAppContext) {
    let (mut fake, cx) = main_with_runs(cx, &[]);
    assert!(
        node(&frame(cx), "hosts-panel").is_none(),
        "the premise: Sessions shows"
    );
    let running = setup_run(
        RunStatus::Running,
        [
            StepStatus::Running,
            StepStatus::Pending,
            StepStatus::Pending,
        ],
    );
    push_run(&mut fake, &running, cx);
    test_support::advance(cx, std::time::Duration::from_secs(5));
    test_support::click(cx, "hosts-panel-toggle");
    let nodes = frame(cx);
    assert!(
        node(&nodes, "host-run-3").is_some(),
        "the row opened for the run"
    );
    let text = painted(&nodes);
    assert!(
        text.contains("0:05"),
        "the clock counted while Hosts was closed: {text}"
    );

    test_support::click(cx, "host-run-fold-3");
    assert!(
        node(&frame(cx), "host-run-3").is_none(),
        "the premise: folded"
    );
    fake.break_channel();
    test_support::settle(cx);
    fake.connect(main_snapshot(std::slice::from_ref(&running)));
    test_support::settle(cx);
    // Whether Hosts still shows after a reset is the sidebar's own per-session state; this is about the panel.
    if node(&frame(cx), "hosts-panel").is_none() {
        test_support::click(cx, "hosts-panel-toggle");
    }
    let nodes = frame(cx);
    assert!(
        node(&nodes, "host-run-3").is_some(),
        "the fold went with the old UI session"
    );
    let text = painted(&nodes);
    assert!(text.contains("0:00"), "the clock started over: {text}");
}

/// The ticker's count of delivered ticks.
fn ticks(cx: &mut VisualTestContext) -> u64 {
    cx.update(|_, cx| crate::ticker::ticks(cx))
}

/// The main window with a setup running on `gpu-1` and Hosts shown, after checking the premise every variant below
/// needs: the setup's pulse makes the ticker tick.
fn pulsing_hosts(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let running = setup_run(
        RunStatus::Running,
        [
            StepStatus::Running,
            StepStatus::Pending,
            StepStatus::Pending,
        ],
    );
    let (fake, cx) = main_with_runs(cx, std::slice::from_ref(&running));
    test_support::click(cx, "hosts-panel-toggle");
    let before = ticks(cx);
    test_support::advance(cx, std::time::Duration::from_millis(500));
    assert!(
        ticks(cx) > before,
        "the premise: the pulse ticks while Hosts shows"
    );
    (fake, cx)
}

/// Check that Sessions shows and that half a second on the executor's clock delivers no tick.
fn no_ticks_with_sessions_shown(cx: &mut VisualTestContext) {
    assert!(
        node(&frame(cx), "hosts-panel").is_none(),
        "the premise: Sessions shows"
    );
    let hidden = ticks(cx);
    test_support::advance(cx, std::time::Duration::from_millis(500));
    assert_eq!(ticks(cx), hidden, "nothing ticks for a panel nobody sees");
}

/// Why this matters: the ticker's rule is that no view holds the running pulse while it draws no pulsing mark, because
/// a held pulse keeps the tick loop waking ten times a second; the sidebar keeps its one Hosts panel for the window's
/// life and only stops drawing it when Sessions shows, so the panel must be told where the sidebar hides it.
/// Specified: with a setup running and Hosts showing, the ticker ticks; once Hosts is pressed again and Sessions shows,
/// half a second on the executor's clock delivers no tick.
#[gpui::test]
fn hiding_hosts_stops_the_setup_pulse(cx: &mut TestAppContext) {
    let (_fake, cx) = pulsing_hosts(cx);
    test_support::click(cx, "hosts-panel-toggle");
    no_ticks_with_sessions_shown(cx);
}

/// Why this matters: Hosts also gives way to Sessions without its own control being pressed: a host choice on the rail
/// returns to Sessions (R-84SW3: "All or a host avatar returns to Sessions"), and so does a reset, which starts the
/// sidebar's state over. Either must let go of the pulse too, the first through the sidebar's other hiding path and the
/// second through the panel's own following of the UI session. Specified: with a setup running and Hosts showing, a
/// click on the rail's All shows Sessions and no tick follows; then, with Hosts shown again, a reset that brings the
/// same run back leaves Sessions showing and no tick follows either.
#[gpui::test]
fn a_host_choice_and_a_reset_stop_the_setup_pulse_too(cx: &mut TestAppContext) {
    let (mut fake, cx) = pulsing_hosts(cx);
    test_support::click(cx, "host-rail-all");
    no_ticks_with_sessions_shown(cx);

    test_support::click(cx, "hosts-panel-toggle");
    let before = ticks(cx);
    test_support::advance(cx, std::time::Duration::from_millis(500));
    assert!(
        ticks(cx) > before,
        "the premise: it ticks again with Hosts shown"
    );
    let running = setup_run(
        RunStatus::Running,
        [
            StepStatus::Running,
            StepStatus::Pending,
            StepStatus::Pending,
        ],
    );
    fake.break_channel();
    test_support::settle(cx);
    fake.connect(main_snapshot(std::slice::from_ref(&running)));
    test_support::settle(cx);
    no_ticks_with_sessions_shown(cx);
}

/// A first setup can race the connection attempts. Show Update in the open row
/// only when the user can find it in the menu. Keep the diagnosis in both cases.
#[gpui::test]
fn a_stopped_remote_host_points_to_update_only_while_offered(cx: &mut TestAppContext) {
    let down = host(3, "ssh", remote_down());
    let (mut fake, _, cx) = open_panel(cx, vec![hosts(&[down]), progress(&[])]);
    test_support::click(cx, "host-details-toggle");
    test_support::settle(cx);
    let nodes = frame(cx);
    assert_eq!(label(&nodes, "host-status-3"), "Farhelm not running");
    let evidence = "Farhelm is not running on the remote host";
    assert_eq!(
        details(&nodes, 3),
        [
            evidence,
            "Choose Update from this host's menu in Hosts to start it."
        ]
    );

    let running = setup_run(
        RunStatus::Running,
        [
            StepStatus::Running,
            StepStatus::Pending,
            StepStatus::Pending,
        ],
    );
    push_run(&mut fake, &running, cx);
    let nodes = frame(cx);
    assert_eq!(label(&nodes, "host-run-title-3"), "Host setup Running");
    assert_eq!(details(&nodes, 3), [evidence]);
}

/// The copyable error has more than the one-line diagnosis. Keep the remedy beside it, then show the current
/// attempt without repeating the old diagnosis as part of the progress.
#[gpui::test]
fn details_show_the_last_failure_once_through_retries(cx: &mut TestAppContext) {
    let mut down = host(3, "ssh", remote_down());
    let error = "Farhelm is not running on the remote host";
    let detail = format!("{error}\nConnecting to the host · SSH started: yes");
    down.connection_failure = Some(farhelm_proto::ui_channel::ConnectionFailure {
        detail: detail.clone(),
        sign_in: None,
        sign_in_outcome: None,
        loss_incarnation: None,
    });
    let (mut fake, _, cx) = open_panel(cx, vec![hosts(std::slice::from_ref(&down)), progress(&[])]);
    test_support::click(cx, "host-details-toggle");
    test_support::settle(cx);
    let nodes = frame(cx);
    assert!(details_switch(&nodes));
    assert_eq!(label(&nodes, "host-failure-3"), detail);
    assert_eq!(
        details(&nodes, 3),
        ["Choose Update from this host's menu in Hosts to start it."]
    );

    down.state = connecting(2, Some(error));
    push(&mut fake, hosts(std::slice::from_ref(&down)), cx);
    let nodes = frame(cx);
    assert_eq!(label(&nodes, "host-failure-3"), detail);
    assert_eq!(
        details(&nodes, 3),
        ["Attempt 2: waiting for the next connection attempt…"]
    );
}

// ---- The local host ------------------------------------------------------------------------------------------------

/// The local row opens itself because waiting won't start the supervisor (R-8E43S). Even with Details off,
/// show the instruction and the plain cause until the supervisor connects. Leave the socket error folded.
#[gpui::test]
fn the_local_host_without_a_supervisor_opens_its_row_to_say_what_to_do(cx: &mut TestAppContext) {
    let down = host(1, "local", local_down(LOCAL_DIAL_FAILURE));
    let (mut fake, _, cx) = open_panel(cx, vec![hosts(std::slice::from_ref(&down))]);
    let nodes = frame(cx);
    assert!(!details_switch(&nodes), "the premise: Details is off");
    assert_eq!(label(&nodes, "host-row-1"), "Local (this machine)");
    assert_eq!(label(&nodes, "host-status-1"), "Farhelm not running");
    assert_eq!(
        label(&nodes, "host-missing-1"),
        "Quit and reopen Farhelm to start the local supervisor."
    );
    assert_eq!(
        details(&nodes, 1),
        ["No supervisor is running on this machine."]
    );
    assert!(node(&nodes, "host-failure-1").is_none());

    let up = host(1, "local", connected());
    fake.push(CollectionChanges {
        collection: Collection::Hosts,
        meta: meta(&["1"]),
        upsert: hosts(std::slice::from_ref(&up)).entries,
        remove: Vec::new(),
    });
    test_support::settle(cx);
    assert!(node(&frame(cx), "host-missing-1").is_none());
    assert_eq!(
        details(&frame(cx), 1),
        Vec::<String>::new(),
        "a running supervisor closes it"
    );
}

/// The long socket error used to push the one useful instruction out of view. With Details on, check
/// the drawn order and that Copy still includes the socket error and failed step together (R-PJQMQ).
#[test]
fn the_local_reopen_instruction_precedes_the_copyable_connection_failure() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut down = host(1, "local", local_down(LOCAL_DIAL_FAILURE));
        let detail =
            format!("{LOCAL_DIAL_FAILURE}\nConnecting to the supervisor · SSH started: no");
        down.connection_failure = Some(farhelm_proto::ui_channel::ConnectionFailure {
            detail: detail.clone(),
            sign_in: None,
            sign_in_outcome: None,
            loss_incarnation: None,
        });
        let (_fake, _, cx) = open_panel_in_column(cx, vec![hosts(&[down])]);
        let before = frame(cx);
        assert!(!details_switch(&before));
        assert!(node(&before, "host-failure-1").is_none());
        test_support::click(cx, "host-details-toggle");
        let nodes = frame(cx);
        assert!(details_switch(&nodes));
        assert_eq!(
            label(&nodes, "host-missing-1"),
            "Quit and reopen Farhelm to start the local supervisor."
        );
        assert_eq!(label(&nodes, "host-failure-1"), detail);
        assert_eq!(
            details(&nodes, 1),
            ["No supervisor is running on this machine."]
        );
        let bounds = |id| node(&nodes, id).unwrap().bounds;
        let heading = painted_as(&nodes, "Last connection error").bounds;
        assert!(bounds("host-missing-1").bottom() <= heading.top());
        assert!(heading.bottom() <= bounds("host-failure-1").top());
        assert!(bounds("host-failure-1").bottom() <= bounds("host-detail-1-0").top());
        test_support::click(cx, "host-copy-failure-1");
        assert_eq!(
            cx.read_from_clipboard().and_then(|item| item.text()),
            Some(detail)
        );
    });
}

// ---- Host text -----------------------------------------------------------------------------------------------------

/// Why this matters: a host's name, its builds and its errors come from the host or the helm, and a hidden or
/// direction-changing character in one must show as itself everywhere it is drawn and named (R-07RYQ), or
/// a name could pose as another host and an error could reorder the words around it. Specified: for every string of
/// the spoofing corpus as a host's alias and as its connection error, only the error keeps line feeds.
/// Both spell out all other controls.
#[gpui::test]
fn host_text_is_drawn_escaped(cx: &mut TestAppContext) {
    let listed: Vec<HostView> = SPOOFING_CORPUS
        .iter()
        .enumerate()
        .map(|(n, (raw, _))| {
            let id = n as i64 + 10;
            let mut row = host(id, "ssh", connecting(1, Some(raw)));
            row.alias = Some((*raw).to_owned());
            row.name = (*raw).to_owned();
            row
        })
        .collect();
    let (_fake, panel, cx) = open_panel(cx, vec![hosts(&listed)]);
    cx.update(|_, cx| panel.update(cx, |panel, cx| panel.show_details(true, cx)));
    let nodes = frame(cx);
    for (n, (raw, shown)) in SPOOFING_CORPUS.iter().enumerate() {
        let id = n as i64 + 10;
        assert_eq!(label(&nodes, &format!("host-row-{id}")), *shown, "{raw:?}");
        let lines = details(&nodes, id);
        let evidence = lines
            .iter()
            .find(|line| line.starts_with("Attempt 1"))
            .unwrap_or_else(|| panic!("{raw:?}: no evidence line in {lines:?}"));
        let shown = shown.replace("<U+000A>", "\n");
        assert!(
            evidence.ends_with(&format!("(last error: {shown})")),
            "{raw:?}: {evidence:?}"
        );
        if *raw != shown {
            assert!(!evidence.contains(raw), "{raw:?} drawn raw");
        }
    }
}

// ---- Revealing a host ----------------------------------------------------------------------------------------------

/// Why this matters: the attention list's Details opens Hosts "with that host's row in view and its menu button
/// focused" (R-QSNZS), which only the panel can do, since it alone draws the row; and a reveal that
/// outlives its row must not land on a later host that reuses the id. Specified: in a short window over thirty hosts,
/// revealing the last one focuses its menu toggle and scrolls it into the panel's visible part, with the Details switch
/// still off and no menu open; revealing a host the registry does not list changes nothing, and nothing happens either
/// when a host with that id is then added.
#[gpui::test]
fn reveal_focuses_a_far_rows_toggle_and_scrolls_it_into_view(cx: &mut TestAppContext) {
    let mut listed: Vec<HostView> = (10..40).map(|id| host(id, "ssh", connected())).collect();
    let (mut fake, panel, cx) = open_panel_in_column(cx, vec![hosts(&listed)]);
    cx.simulate_resize(size(px(800.), px(400.)));
    test_support::settle(cx);
    let in_view = |cx: &mut VisualTestContext| {
        let shown = test_support::bounds(cx, "hosts-panel");
        let toggle = test_support::bounds(cx, "host-menu-toggle-39");
        toggle.top() >= shown.top() && toggle.bottom() <= shown.bottom()
    };
    assert!(!in_view(cx), "the premise: the last row is below the fold");
    let reveal = |host: i64, cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            let mark = crate::focus::Mark::take(cx);
            panel.update(cx, |panel, cx| panel.reveal(host, &mark, window, cx));
        });
        test_support::settle(cx);
    };

    reveal(39, cx);
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("host-menu-toggle-39")
    );
    assert!(in_view(cx));
    assert!(!details_switch(&frame(cx)));
    assert!(!test_support::any_open(cx));

    reveal(99, cx);
    listed.push(host(99, "ssh", connected()));
    let state = hosts(&listed);
    fake.push(CollectionChanges {
        collection: Collection::Hosts,
        meta: state.meta,
        upsert: state.entries,
        remove: Vec::new(),
    });
    test_support::settle(cx);
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("host-menu-toggle-39"),
        "the reveal of a host without a row was dropped"
    );
}

/// A completed run has the same advice on its step and in its summary.
/// Hosts should show it once, including after a restart when only the
/// stored copy remains. Connection recovery must not fold that advice.
/// Dismiss sends the original command and leaves it in place on a refusal,
/// announcing the refusal even if the user has since closed Hosts.
#[gpui::test]
fn a_setup_warning_is_shown_once_and_stays_through_reconnect(cx: &mut TestAppContext) {
    use crate::session_list::tests::{listing, open_main, preferences};
    use crate::test_support::{click, drawn, settle};

    let mut row = host(3, "ssh", connected());
    let command = "Enable lingering for dev\u{202e}";
    row.provisioning_warning = Some(farhelm_proto::provisioning::ProvisioningWarning {
        operation: ProvisioningOperation::Add,
        warnings: vec![command.into()],
        dismissed: false,
    });
    let mut completed = setup_run(
        RunStatus::Completed,
        [
            StepStatus::Completed,
            StepStatus::Degraded,
            StepStatus::Completed,
        ],
    );
    completed.steps[1].message = Some(command.into());
    completed.message = Some(command.into());
    let snapshot = |row: &HostView, runs: &[ProvisioningView]| {
        vec![
            listing(&[], &[]),
            preferences(&[], None),
            hosts(std::slice::from_ref(row)),
            progress(runs),
        ]
    };
    let (mut fake, cx) = open_main(cx, snapshot(&row, &[completed]));
    cx.simulate_resize(size(px(1100.), px(850.)));
    settle(cx);
    assert!(drawn(cx, "host-attention-details-3"));
    click(cx, "hosts-panel-toggle");
    assert!(drawn(cx, "host-rail-warning-3"));
    assert!(!drawn(cx, "host-attention-details-3"));
    assert!(label(&frame(cx), "host-warning-open-3").contains("Set up with a warning"));
    click(cx, "host-warning-open-3");
    settle(cx);
    let check = |cx: &mut VisualTestContext| {
        let nodes = frame(cx);
        assert_eq!(
            label(&nodes, "host-warning-3"),
            "Set up with a warning\nEnable lingering for dev<U+202E>"
        );
        assert_eq!(painted(&nodes).matches("Enable lingering").count(), 1);
        assert!(node(&nodes, "host-warning-dismiss-3").is_some());
    };
    check(cx);
    assert!(!details_switch(&frame(cx)));
    row.incarnation += 1;
    push(&mut fake, hosts(std::slice::from_ref(&row)), cx);
    check(cx);
    click(cx, "host-details-toggle");
    let nodes = frame(cx);
    assert!(node(&nodes, "host-run-3").is_some());
    assert!(node(&nodes, "host-step-3-1-message").is_none());
    assert!(node(&nodes, "host-run-message-3").is_none());
    check(cx);
    click(cx, "host-details-toggle");
    check(cx);
    click(cx, "hosts-panel-toggle");
    assert!(drawn(cx, "host-attention-details-3"));
    fake.break_channel();
    settle(cx);
    fake.connect(snapshot(&row, &[]));
    settle(cx);
    // The notice about the broken connection stays until dismissed.
    assert_eq!(posted(cx), vec![crate::notices::Notice::ConnectionLost]);
    click(cx, "host-attention-details-3");
    settle(cx);
    assert!(!details_switch(&frame(cx)));
    check(cx);

    // The wire carries what the helm wrote, even when it needed escaping.
    click(cx, "host-warning-dismiss-3");
    settle(cx);
    let request = fake
        .commands()
        .into_iter()
        .find(|request| request.path == "/api/hosts/3/dismiss-warning")
        .unwrap();
    assert_eq!(
        request.body,
        Some(serde_json::json!({"warnings": [command]}))
    );
    assert!(!Work::DismissHostWarning.creates_a_session());
    assert!(!Work::DismissHostWarning.changes_host_registry());
    cx.update(|_, cx| {
        let operations = session::current_operations(cx).unwrap();
        assert_eq!(operations.read(cx).in_flight(&OpKey::host("3")), None);
        assert_eq!(
            operations
                .read(cx)
                .in_flight(&OpKey::dismiss_host_warning("3")),
            Some(Work::DismissHostWarning)
        );
    });
    check(cx);
    click(cx, "hosts-panel-toggle");
    assert!(!hosts_panel_shown(cx));
    fake.reply(
        request.id,
        409,
        Some(serde_json::json!("Review the new warning")),
    );
    settle(cx);
    let notices = posted(cx);
    assert!(
        matches!(
            notices.as_slice(),
            [crate::notices::Notice::ConnectionLost, crate::notices::Notice::HostCommand(command)] if command.host() == 3
        ),
        "{notices:?}"
    );
    click(cx, "host-attention-details-3");
    settle(cx);
    check(cx);
    assert!(label(&frame(cx), "host-dismiss-error-3").contains("Review the new warning"));
    click(cx, "host-warning-dismiss-3");
    settle(cx);
    row.provisioning_warning.as_mut().unwrap().dismissed = true;
    push(&mut fake, hosts(&[row]), cx);
    answer(&mut fake, "/api/hosts/3/dismiss-warning", 204, None);
    settle(cx);
    assert!(!drawn(cx, "host-rail-warning-3"));
    assert!(!drawn(cx, "host-warning-open-3"));
    assert!(node(&frame(cx), "host-warning-3").is_none());
    click(cx, "host-details-toggle");
    assert_eq!(
        label(&frame(cx), "host-warning-3"),
        "Dismissed warning\nEnable lingering for dev<U+202E>"
    );
    assert!(!drawn(cx, "host-warning-dismiss-3"));
}

/// Start each Dismiss test at the same presented warning. No retained
/// run or connection failure is needed to reach its button.
fn open_warning(cx: &mut TestAppContext) -> (FakeHelm, HostView, &mut VisualTestContext) {
    use crate::session_list::tests::{listing, open_main, preferences};
    use crate::test_support::{click, drawn, settle};

    let mut row = host(3, "ssh", connected());
    row.provisioning_warning = Some(farhelm_proto::provisioning::ProvisioningWarning {
        operation: ProvisioningOperation::Update,
        warnings: vec!["Enable lingering".into()],
        dismissed: false,
    });
    let (fake, cx) = open_main(
        cx,
        vec![
            listing(&[], &[]),
            preferences(&[], None),
            hosts(std::slice::from_ref(&row)),
            progress(&[]),
        ],
    );
    cx.simulate_resize(size(px(1100.), px(850.)));
    settle(cx);
    assert!(drawn(cx, "host-attention-details-3"));
    click(cx, "host-attention-details-3");
    test_support::show_next_frame(cx);
    assert!(drawn(cx, "host-warning-dismiss-3"));
    (fake, row, cx)
}

/// A new Update can change the command without moving Dismiss. Releasing
/// over the new list sends nothing, even if the replacement is already
/// on screen. A fresh click dismisses exactly the advice now shown.
#[gpui::test]
fn a_held_dismiss_does_not_hide_a_replacement(cx: &mut TestAppContext) {
    use crate::test_support::{center, click, nudge_held_pointer, settle, show_next_frame};

    const DISMISS: &str = "host-warning-dismiss-3";
    let (mut fake, mut row, cx) = open_warning(cx);
    let at = center(cx, DISMISS);
    cx.simulate_mouse_down(at, gpui::MouseButton::Left, gpui::Modifiers::none());
    row.provisioning_warning.as_mut().unwrap().warnings = vec!["Changed command".into()];
    push(&mut fake, hosts(&[row]), cx);
    show_next_frame(cx);
    assert_eq!(
        label(&frame(cx), "host-warning-3"),
        "Updated with a warning\nChanged command"
    );
    assert_eq!(center(cx, DISMISS), at);
    let at = nudge_held_pointer(cx, at);
    cx.simulate_mouse_up(at, gpui::MouseButton::Left, gpui::Modifiers::none());
    settle(cx);
    let path = "/api/hosts/3/dismiss-warning";
    assert!(fake.commands().iter().all(|command| command.path != path));
    click(cx, DISMISS);
    settle(cx);
    let request = fake
        .commands()
        .into_iter()
        .find(|command| command.path == path)
        .unwrap();
    assert_eq!(
        request.body,
        Some(serde_json::json!({"warnings":["Changed command"]}))
    );
}

/// A reorder can move a different host's Dismiss under the pointer
/// without changing either warning. Both labels must follow their host,
/// and the button that moved must wait for presentation.
#[gpui::test]
fn a_moved_dismiss_button_waits_for_presentation(cx: &mut TestAppContext) {
    use crate::test_support::{bounds, center, click, settle, show_next_frame};

    let mut rows = [host(2, "ssh", connected()), host(3, "ssh", connected())];
    for row in &mut rows {
        row.provisioning_warning = Some(farhelm_proto::provisioning::ProvisioningWarning {
            operation: ProvisioningOperation::Add,
            warnings: vec![format!("Advice for {}", row.id), "Also\u{202e}".into()],
            dismissed: false,
        });
    }
    let (mut fake, _, cx) = open_panel(cx, vec![hosts(&rows)]);
    cx.simulate_resize(size(px(1100.), px(850.)));
    click(cx, "host-details-toggle");
    show_next_frame(cx);
    let at = center(cx, "host-warning-dismiss-2");
    assert!(!bounds(cx, "host-warning-dismiss-3").contains(&at));
    rows.reverse();
    push(&mut fake, hosts(&rows), cx);
    assert!(bounds(cx, "host-warning-dismiss-3").contains(&at));
    for row in &rows {
        assert_eq!(
            label(&frame(cx), &format!("host-warning-{}", row.id)),
            format!("Set up with a warning\nAdvice for {}\nAlso<U+202E>", row.id)
        );
    }
    // A normal click helper would present the new order first.
    cx.simulate_click(at, gpui::Modifiers::none());
    settle(cx);
    assert!(
        fake.commands()
            .iter()
            .all(|command| !command.path.ends_with("/dismiss-warning"))
    );
    show_next_frame(cx);
    cx.simulate_click(at, gpui::Modifiers::none());
    settle(cx);
    assert!(
        fake.commands()
            .iter()
            .any(|command| command.path == "/api/hosts/3/dismiss-warning")
    );
}

/// Leave Dismiss unanswered while closing Hosts so the reply has to
/// post a notice. A clean Update can clear the warning on either side
/// of that reply.
fn dismissal_in_flight(cx: &mut TestAppContext) -> (FakeHelm, HostView, &mut VisualTestContext) {
    use crate::test_support::{click, settle};

    let (fake, row, cx) = open_warning(cx);
    click(cx, "host-warning-dismiss-3");
    settle(cx);
    click(cx, "hosts-panel-toggle");
    assert!(!hosts_panel_shown(cx));
    (fake, row, cx)
}

/// A reconnect leaves the same Dismiss to retry. A clean Update takes
/// both the refusal and its notice away even while Hosts stays closed.
/// A later run with identical advice must not resurrect the refusal.
#[gpui::test]
fn the_dismissal_notice_goes_with_the_warning(cx: &mut TestAppContext) {
    use crate::test_support::{click, drawn, settle};

    let (mut fake, mut row, cx) = dismissal_in_flight(cx);
    answer(
        &mut fake,
        "/api/hosts/3/dismiss-warning",
        500,
        Some(serde_json::json!("Could not save")),
    );
    settle(cx);
    assert!(matches!(
        posted(cx).as_slice(),
        [crate::notices::Notice::HostCommand(_)]
    ));
    row.incarnation += 1;
    push(&mut fake, hosts(std::slice::from_ref(&row)), cx);
    assert!(matches!(
        posted(cx).as_slice(),
        [crate::notices::Notice::HostCommand(_)]
    ));
    let warning = row.provisioning_warning.take();
    push(&mut fake, hosts(std::slice::from_ref(&row)), cx);
    assert!(posted(cx).is_empty());
    click(cx, "hosts-panel-toggle");
    settle(cx);
    assert!(hosts_panel_shown(cx));
    assert!(node(&frame(cx), "host-dismiss-error-3").is_none());
    row.provisioning_warning = warning;
    push(&mut fake, hosts(&[row]), cx);
    assert!(drawn(cx, "host-warning-open-3"));
    assert!(node(&frame(cx), "host-dismiss-error-3").is_none());
}

/// A clean Update can win the race with Dismiss. The refusal must
/// still reach the user, but with no button left to retry, leaving
/// Hosts after reading it should clear it.
#[gpui::test]
fn a_late_dismissal_refusal_stays_for_one_visit(cx: &mut TestAppContext) {
    use crate::test_support::{click, settle};

    let (mut fake, mut row, cx) = dismissal_in_flight(cx);
    row.provisioning_warning = None;
    push(&mut fake, hosts(&[row]), cx);
    answer(
        &mut fake,
        "/api/hosts/3/dismiss-warning",
        409,
        Some(serde_json::json!("Review the host")),
    );
    settle(cx);
    assert!(matches!(
        posted(cx).as_slice(),
        [crate::notices::Notice::HostCommand(_)]
    ));
    click(cx, "hosts-panel-toggle");
    settle(cx);
    assert!(label(&frame(cx), "host-dismiss-error-3").contains("Review the host"));
    click(cx, "hosts-panel-toggle");
    assert!(!hosts_panel_shown(cx));
    click(cx, "hosts-panel-toggle");
    settle(cx);
    assert!(hosts_panel_shown(cx));
    assert!(node(&frame(cx), "host-dismiss-error-3").is_none());
}

/// The amber indicator promises a setup warning. A simultaneous SSH
/// failure stays private until the user asks for connection details.
#[gpui::test]
fn a_warning_press_leaves_connection_diagnostics_closed(cx: &mut TestAppContext) {
    let mut row = host(3, "ssh", connecting(2, None));
    row.connection_failure = Some(tailscale_failure());
    row.provisioning_warning = Some(farhelm_proto::provisioning::ProvisioningWarning {
        operation: ProvisioningOperation::Add,
        warnings: vec!["Check the service".into()],
        dismissed: false,
    });
    let (_fake, _, cx) = open_panel(cx, vec![hosts(&[row]), progress(&[])]);
    test_support::click(cx, "host-warning-open-3");
    let nodes = frame(cx);
    assert!(node(&nodes, "host-warning-3").is_some());
    assert!(node(&nodes, "host-failure-3").is_none());
    assert!(details(&nodes, 3).is_empty());
}

/// An attention press can reveal diagnostics during Update without opening
/// its steps. Switching Details twice must leave only the warning exposed.
#[gpui::test]
fn attention_details_leave_update_folded(cx: &mut TestAppContext) {
    let mut row = host(3, "ssh", connecting(2, None));
    row.connection_failure = Some(tailscale_failure());
    row.provisioning_warning = Some(farhelm_proto::provisioning::ProvisioningWarning {
        operation: ProvisioningOperation::Add,
        warnings: vec!["Check the service".into()],
        dismissed: false,
    });
    let update = run(3, ProvisioningOperation::Update, RunStatus::Running);
    let (_fake, panel, cx) = open_panel(cx, vec![hosts(&[row]), progress(&[update])]);
    assert!(details(&frame(cx), 3).is_empty());
    cx.update(|_, cx| {
        let mark = crate::focus::Mark::take(cx);
        panel.update(cx, |panel, cx| panel.reveal_row(3, &mark, true, cx));
    });
    test_support::settle(cx);
    let nodes = frame(cx);
    assert!(!details(&nodes, 3).is_empty());
    assert!(node(&nodes, "host-run-3").is_none());
    assert!(node(&nodes, "host-failure-3").is_some());
    assert!(!details_switch(&nodes));
    test_support::click(cx, "host-details-toggle");
    assert!(node(&frame(cx), "host-run-3").is_some());
    test_support::click(cx, "host-details-toggle");
    let nodes = frame(cx);
    assert!(details(&nodes, 3).is_empty());
    assert!(node(&nodes, "host-failure-3").is_none());
    assert!(node(&nodes, "host-warning-dismiss-3").is_some());
}

/// A provisioning fold controls the steps alone. Opening a connection failure must work even under a
/// folded run, and changing the global switch supersedes that one-host choice.
#[gpui::test]
fn revealing_a_failure_keeps_the_setup_folded(cx: &mut TestAppContext) {
    let mut row = host(3, "ssh", connecting(2, None));
    row.connection_failure = Some(farhelm_proto::ui_channel::ConnectionFailure {
        detail: "ssh: connection closed".into(),
        sign_in: None,
        sign_in_outcome: None,
        loss_incarnation: None,
    });
    let running = setup_run(
        RunStatus::Running,
        [
            StepStatus::Completed,
            StepStatus::Running,
            StepStatus::Pending,
        ],
    );
    let (_fake, panel, cx) = open_panel(cx, vec![hosts(&[row]), progress(&[running])]);
    test_support::click(cx, "host-run-fold-3");
    let nodes = frame(cx);
    assert!(node(&nodes, "host-run-3").is_none());
    assert!(node(&nodes, "host-failure-3").is_none());
    cx.update(|window, cx| {
        let mark = crate::focus::Mark::take(cx);
        panel.update(cx, |panel, cx| panel.reveal(3, &mark, window, cx));
    });
    test_support::settle(cx);
    let nodes = frame(cx);
    assert_eq!(label(&nodes, "host-failure-3"), "ssh: connection closed");
    assert_eq!(
        crate::session_list::host_rail::tests::hover_help(cx, "host-copy-failure-3").as_deref(),
        Some("Copy the last connection error for dev@build-box.invalid")
    );
    assert!(node(&nodes, "host-run-3").is_none());
    assert!(!details_switch(&nodes));
    test_support::click(cx, "host-details-toggle");
    assert!(node(&frame(cx), "host-failure-3").is_some());
    test_support::click(cx, "host-details-toggle");
    assert!(node(&frame(cx), "host-failure-3").is_none());
}

/// A restarted helm knows to wait for Sign in, but has lost the command evidence. The row still
/// explains the wait in one click without guessing which interaction failed. The user's disclosure
/// survives the next attempt, which initially has no evidence, but not a UI reset to the same helm.
#[gpui::test]
fn attention_explains_a_restored_sign_in_wait(cx: &mut TestAppContext) {
    let (mut fake, cx) = main_with_runs(cx, &[]);
    let mut listed = reference_hosts();
    listed[1].state = HostStateView::SignInNeeded;
    push(&mut fake, hosts(&listed), cx);
    assert!(test_support::drawn(cx, "host-attention-open-2"));
    test_support::click(cx, "host-attention-open-2");
    test_support::settle(cx);
    let nodes = frame(cx);
    let shown = details(&nodes, 2);
    assert!(
        shown.len() > 1
            && shown
                .iter()
                .any(|line| line == "SSH sign-in did not finish."),
        "{shown:?}"
    );
    assert!(!details_switch(&nodes));
    assert!(node(&nodes, "host-copy-failure-2").is_none());
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("host-menu-toggle-2")
    );

    listed[1].state = HostStateView::Connecting {
        attempt: 1,
        stage: ConnectionStage::WaitingForSignIn,
        last_error: None,
    };
    push(&mut fake, hosts(&listed), cx);
    assert!(node(&frame(cx), "host-copy-failure-2").is_none());
    listed[1].state = HostStateView::SignInNeeded;
    listed[1].connection_failure = Some(farhelm_proto::ui_channel::ConnectionFailure {
        detail: "SSH sign-in · Exit status: 255".into(),
        sign_in: None,
        sign_in_outcome: None,
        loss_incarnation: None,
    });
    push(&mut fake, hosts(&listed), cx);
    let nodes = frame(cx);
    assert_eq!(
        label(&nodes, "host-failure-2"),
        "SSH sign-in · Exit status: 255"
    );
    assert!(node(&nodes, "host-copy-failure-2").is_some());
    assert!(!details_switch(&nodes));

    fake.break_channel();
    test_support::settle(cx);
    fake.connect(vec![
        crate::session_list::tests::listing(&[], &[]),
        crate::session_list::tests::preferences(&[], None),
        hosts(&listed),
        progress(&[]),
    ]);
    test_support::settle(cx);
    test_support::click(cx, "hosts-panel-toggle");
    let nodes = frame(cx);
    assert!(node(&nodes, "host-menu-toggle-2").is_some());
    assert!(node(&nodes, "host-copy-failure-2").is_none());
    assert!(node(&nodes, "host-failure-2").is_none());
}

/// Use the same diagnostic for Hosts' golden and its Copy test. The helm checks this fixture against
/// what it pushes during a retry when Tailscale exits successfully with a GUI error on stdout.
pub(crate) fn tailscale_failure() -> farhelm_proto::ui_channel::ConnectionFailure {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../farhelm-helm/src/connection_failure.json"
    )))
    .unwrap()
}

/// A failed command can still have exit status zero. Follow both attention controls through
/// to the clipboard. Each click must bring the focused toggle and the whole diagnostic into view
/// without further input, and a retry must leave the original error available to copy, line breaks included.
#[test]
fn attention_reveals_and_copies_only_the_chosen_hosts_connection_failure() {
    use crate::session_list::tests::{listing, open_main, preferences};
    use farhelm_proto::ui_channel::ConnectionFailure;

    // Hosts retains its scroll offset across visits. Begin each route in a fresh window and check
    // where a manual opening places the target before asking the attention list to reveal it.
    for (action, click_focuses) in ["host-attention-details-40", "host-attention-open-40"]
        .into_iter()
        .flat_map(|action| [(action, false), (action, true)])
    {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let failure = tailscale_failure();
            assert!(failure.detail.contains('\n'));
            let failed = |id| {
                let mut row = host(
                    id,
                    "ssh",
                    HostStateView::Unreachable {
                        cause: "transport-failure".into(),
                        last_error: "Tailscale status failed".into(),
                    },
                );
                row.tailscale = true;
                row.connection_failure = Some(failure.clone());
                row
            };
            let mut listed: Vec<_> = (10..40).map(|id| host(id, "ssh", connected())).collect();
            let target = listed.len();
            listed.extend([failed(40), failed(41)]);
            let (mut fake, cx) = open_main(
                cx,
                vec![
                    listing(&[], &[]),
                    preferences(&[], None),
                    hosts(&listed),
                    progress(&[]),
                ],
            );
            cx.simulate_resize(size(px(950.), px(600.)));
            test_support::settle(cx);

            test_support::click(cx, "hosts-panel-toggle");
            test_support::settle(cx);
            assert!(
                test_support::bounds(cx, "host-menu-toggle-40").top()
                    >= test_support::bounds(cx, "host-list").bottom()
            );
            test_support::click(cx, "hosts-panel-toggle");
            test_support::settle(cx);
            // A Mac click leaves focus on the Hosts button. Losing focus on a disappearing
            // attention button can otherwise supply an extra draw and hide a stalled reveal.
            cx.update(|_, cx| crate::focus::set_click_focuses_controls(click_focuses, cx));
            assert_eq!(
                test_support::focused_id(cx).as_deref(),
                Some("hosts-panel-toggle")
            );
            // Start recording before the click. Calling frame or focused_id afterwards would
            // supply a redraw the app might never request while the user waits.
            let before = frame(cx);
            let button = node(&before, action).unwrap();
            assert!(button.visible_bounds.contains(&button.bounds.center()));
            test_support::click(cx, action);
            test_support::settle(cx);
            let nodes = cx.update(|window, _| window.driver_nodes().to_vec());
            let panel = node(&nodes, "host-list").unwrap().visible_bounds;
            let toggle = node(&nodes, "host-menu-toggle-40").unwrap();
            for target in [toggle, node(&nodes, "host-failure-40").unwrap()] {
                let bounds = target.bounds;
                assert!(
                    bounds.top() >= panel.top() && bounds.bottom() <= panel.bottom(),
                    "{action} (click focuses: {click_focuses}) left {:?} at {bounds:?} outside {panel:?}",
                    target.element_id
                );
            }
            assert!(
                toggle.flags.focused,
                "{action} (click focuses: {click_focuses})"
            );
            assert!(!details_switch(&nodes));
            assert!(node(&nodes, "host-failure-41").is_none());
            let shown = label(&nodes, "host-failure-40");
            assert!(details(&nodes, 40).is_empty());
            assert_eq!(shown, failure.detail);
            assert!(painted(&nodes).contains("Tailscale GUI"));
            for part in [
                "Reading Tailscale status",
                "tailscale status --json",
                "Exit status: 0",
                "The Tailscale GUI failed to start: Cannot run Tailscale GUI. Another instance is already running.",
            ] {
                assert!(shown.contains(part), "missing {part}");
            }
            listed[target].state = connecting(2, None);
            push(&mut fake, hosts(&listed), cx);
            assert_eq!(label(&frame(cx), "host-failure-40"), shown);
            let writes = cx.update(|_, cx| crate::components::clipboard_writes(cx));
            test_support::click(cx, "host-copy-failure-40");
            assert_eq!(
                cx.read_from_clipboard().and_then(|item| item.text()),
                Some(shown)
            );
            assert_eq!(
                cx.update(|_, cx| crate::components::clipboard_writes(cx)),
                writes + 1
            );

            listed[target].state = HostStateView::SignInNeeded;
            listed[target].connection_failure = Some(ConnectionFailure {
                detail: "ssh: closed\u{202e}".into(),
                sign_in: None,
                sign_in_outcome: None,
                loss_incarnation: None,
            });
            push(&mut fake, hosts(&listed), cx);
            assert_eq!(label(&frame(cx), "host-failure-40"), "ssh: closed<U+202E>");
            listed[target].state = connected();
            listed[target].connection_failure = None;
            push(&mut fake, hosts(&listed), cx);
            assert!(node(&frame(cx), "host-failure-40").is_none());
            listed[target] = failed(40);
            push(&mut fake, hosts(&listed), cx);
            assert!(node(&frame(cx), "host-failure-40").is_none());
        });
    }
}

/// Two Connecting pushes can straddle a hello followed by Retry or a hello
/// followed by another drop. Only the first still carries the loss we opened.
/// Even if we missed the hello, its new incarnation ends the retry choice.
#[test]
fn attention_follows_only_the_same_loss_across_an_unseen_hello() {
    let reason = "The connection to the host closed";
    let mut row = host(2, "ssh", connecting(0, Some(reason)));
    row.incarnation = 2;
    let mut failure = farhelm_proto::ui_channel::ConnectionFailure {
        detail: format!("Maintaining the host connection\n{reason}"),
        sign_in: None,
        sign_in_outcome: None,
        loss_incarnation: Some(1),
    };
    row.connection_failure = Some(failure.clone());
    let choice = super::FailureChoice::open(&row).unwrap();
    row.incarnation = 4;
    row.state = connecting(0, None);
    let retained = choice.follow(&row).expect("the same loss survived Retry");
    row.connection_failure = Some(tailscale_failure());
    assert!(choice.follow(&row).is_none());
    assert!(retained.follow(&row).is_none());
    row.state = connecting(0, Some(reason));
    failure.loss_incarnation = Some(3);
    row.connection_failure = Some(failure);
    assert!(choice.follow(&row).is_none());
}

/// A setup warning gives the reconnecting host an attention row even
/// before it has exhausted its retries.
fn reconnecting_with_warning() -> Vec<HostView> {
    use farhelm_proto::ui_channel::ConnectionFailure;
    let mut listed = reference_hosts();
    let row = &mut listed[1];
    let reason = "The connection to the host closed";
    row.state = connecting(0, Some(reason));
    row.connection_failure = Some(ConnectionFailure {
        detail: format!("Maintaining the host connection\n{reason}"),
        sign_in: None,
        sign_in_outcome: None,
        loss_incarnation: Some(row.incarnation),
    });
    row.incarnation += 1;
    row.provisioning_warning = Some(farhelm_proto::provisioning::ProvisioningWarning {
        operation: ProvisioningOperation::Add,
        warnings: vec!["Check the service".into()],
        dismissed: false,
    });
    listed
}

/// Before a successful hello the retry's failure replaces the loss in
/// place. Both the visible words and Copy must follow that replacement
/// and disappear if we miss a hello and see those same words again.
#[gpui::test]
fn attention_copies_the_retry_failure_that_replaced_a_loss(cx: &mut TestAppContext) {
    let (mut fake, cx) = main_with_runs(cx, &[]);
    let mut listed = reconnecting_with_warning();
    push(&mut fake, hosts(&listed), cx);
    assert!(test_support::drawn(cx, "host-attention-details-2"));
    test_support::click(cx, "host-attention-details-2");
    test_support::settle(cx);
    assert!(!details_switch(&frame(cx)));
    assert_eq!(
        label(&frame(cx), "host-failure-2"),
        "Maintaining the host connection\nThe connection to the host closed"
    );

    listed[1].state = connecting(1, Some("SSH failed"));
    listed[1].connection_failure = Some(farhelm_proto::ui_channel::ConnectionFailure {
        detail: "ssh: closed\u{202e}".into(),
        sign_in: None,
        sign_in_outcome: None,
        loss_incarnation: None,
    });
    push(&mut fake, hosts(&listed), cx);
    let shown = label(&frame(cx), "host-failure-2");
    assert_eq!(shown, "ssh: closed<U+202E>");
    test_support::click(cx, "host-copy-failure-2");
    assert_eq!(
        cx.read_from_clipboard().and_then(|item| item.text()),
        Some(shown)
    );

    listed[1].incarnation += 2;
    push(&mut fake, hosts(&listed), cx);
    let nodes = frame(cx);
    assert!(node(&nodes, "host-warning-2").is_some());
    assert!(node(&nodes, "host-failure-2").is_none());
    assert!(node(&nodes, "host-copy-failure-2").is_none());
}

/// Opening the loss before or after hello must keep it copyable through
/// a failed list, without opening the next SSH failure just because the
/// warning is still on screen.
#[gpui::test]
fn attention_keeps_only_the_retained_loss_open_across_reconnect(cx: &mut TestAppContext) {
    use farhelm_proto::ui_channel::ConnectionFailure;
    let (mut fake, cx) = main_with_runs(cx, &[]);
    let mut listed = reconnecting_with_warning();
    let loss = "Maintaining the host connection\nThe connection to the host closed";
    push(&mut fake, hosts(&listed), cx);
    assert!(test_support::drawn(cx, "host-attention-details-2"));
    test_support::click(cx, "host-attention-details-2");
    test_support::settle(cx);
    let check_loss = |cx: &mut VisualTestContext| {
        let nodes = frame(cx);
        assert!(!details_switch(&nodes));
        assert!(node(&nodes, "host-warning-2").is_some());
        assert_eq!(label(&nodes, "host-failure-2"), loss);
        assert!(node(&nodes, "host-copy-failure-2").is_some());
    };
    check_loss(cx);
    listed[1].incarnation += 1;
    listed[1].state = connected();
    let HostStateView::Connected { refresh, .. } = &mut listed[1].state else {
        unreachable!()
    };
    *refresh = RefreshView::Pending;
    push(&mut fake, hosts(&listed), cx);
    check_loss(cx);

    // Retry can disconnect again before the first list succeeds. A replacement
    // failure must end this choice even without an intervening clear.
    let pending = listed[1].clone();
    listed[1].incarnation += 1;
    listed[1].state = connecting(0, None);
    push(&mut fake, hosts(&listed), cx);
    check_loss(cx);
    let ssh = ConnectionFailure {
        detail: "Another SSH exchange".into(),
        sign_in: None,
        sign_in_outcome: None,
        loss_incarnation: None,
    };
    listed[1].state = HostStateView::SignInNeeded;
    listed[1].connection_failure = Some(ssh.clone());
    push(&mut fake, hosts(&listed), cx);
    assert!(node(&frame(cx), "host-copy-failure-2").is_none());

    // Start another visit while the first list is pending. An unrelated push
    // must not end the disclosure just because the host now reads Connected.
    listed[1] = pending;
    listed[1].incarnation += 4;
    listed[1]
        .connection_failure
        .as_mut()
        .unwrap()
        .loss_incarnation = Some(listed[1].incarnation - 2);
    push(&mut fake, hosts(&listed), cx);
    assert!(node(&frame(cx), "host-failure-2").is_none());
    test_support::click(cx, "hosts-panel-toggle");
    test_support::settle(cx);
    assert!(test_support::drawn(cx, "host-attention-details-2"));
    test_support::click(cx, "host-attention-details-2");
    test_support::settle(cx);
    listed[0].state = connecting(1, None);
    push(&mut fake, hosts(&listed), cx);
    check_loss(cx);
    let HostStateView::Connected { refresh, .. } = &mut listed[1].state else {
        unreachable!()
    };
    *refresh = RefreshView::Failed {
        error: "list refused".into(),
    };
    push(&mut fake, hosts(&listed), cx);
    check_loss(cx);
    test_support::click(cx, "host-copy-failure-2");
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some(loss)
    );

    listed[1].state = connected();
    listed[1].connection_failure = None;
    push(&mut fake, hosts(&listed), cx);
    assert!(node(&frame(cx), "host-copy-failure-2").is_none());
    listed[1].incarnation += 1;
    listed[1].state = HostStateView::SignInNeeded;
    listed[1].connection_failure = Some(ssh);
    push(&mut fake, hosts(&listed), cx);
    let nodes = frame(cx);
    assert!(node(&nodes, "host-warning-2").is_some());
    assert!(node(&nodes, "host-failure-2").is_none());
    assert!(node(&nodes, "host-copy-failure-2").is_none());
}

/// A host refused for its newer protocol says why on hover, quoting the version it reported. That version is whatever the
/// host sent, so it must keep an isolate of its own (R-V21EK), or right-to-left letters in it would reorder the words
/// around it. Specified over the drawn row: the hover of a too-new host's phase holds the words in order and paints the
/// host's version and the helm's each in an isolate of its own.
#[gpui::test]
fn a_too_new_hosts_row_keeps_the_reported_version_isolated(cx: &mut TestAppContext) {
    let version = "9.0.0-גרסה";
    let mut state = skew(3, 2);
    if let HostStateView::VersionSkew { peer_build, .. } = &mut state {
        *peer_build = version.into();
    }
    let (_fake, _, cx) = open_panel(cx, vec![hosts(&[host(2, "ssh", state)])]);
    assert_eq!(
        crate::session_list::host_rail::tests::hover_help(cx, "host-status-2"),
        Some(format!(
            "This host runs Farhelm {version} (protocol 3), which is newer than your helm (0.16.0, protocol 2). \
             Update Farhelm on this machine."
        ))
    );
    let lines = crate::session_list::tests::texts_within(&frame(cx), "host-status-help-2");
    for value in [version, "0.16.0"] {
        assert!(
            lines
                .iter()
                .any(|line| crate::host_text::tests::paints_isolated(&line.text, value)),
            "{value} has no isolate of its own"
        );
    }
}

// ---- Layout, with the real text system -----------------------------------------------------------------------------

/// Why this matters: a host's name is unbounded user data, and the old row let the name give way first (its 4em floor
/// and ellipsis) so the phase words and the toggle's place never left the sidebar (`.host-row-main`'s `nowrap`, a
/// fixed bug of the old app). Only the real text system measures that ([`laid_out`]). Specified: in the sidebar
/// column's 340 pixels, a host with a very long alias keeps its whole phase words inside the panel, its name cut short
/// with "…" and ending before the words begin.
#[test]
fn a_long_name_gives_way_before_the_phase_words() {
    let long = aliased(
        host(2, "ssh", connecting(1, None)),
        "a build machine with a deliberately long alias that cannot fit",
        "dev@build-box.invalid",
    );
    let nodes = laid_out(&[long], 340., |_| {});
    let status = node(&nodes, "host-status-2").expect("the status was drawn");
    assert!(
        status.bounds.right() <= px(340.),
        "the status stays inside the panel: {:?}",
        status.bounds
    );
    let texts: Vec<_> = nodes.iter().flat_map(|node| node.texts.iter()).collect();
    let words = texts
        .iter()
        .find(|text| text.text.as_ref() == "Connecting")
        .expect("the phase words are painted whole");
    let name = texts
        .iter()
        .find(|text| text.text.starts_with("a build machine"))
        .expect("the name is painted");
    assert!(name.text.ends_with('…'), "cut short: {:?}", name.text);
    assert!(
        name.bounds.right() <= words.bounds.left(),
        "the name ends before the words: {:?} {:?}",
        name.bounds,
        words.bounds
    );
}

/// The Hosts panel over `listed`, `width` pixels wide, laid out once with the bundled fonts in a headless app, after
/// `before` has run against the app with the hosts in its store: the frame's driver record. The ordinary test windows
/// measure every glyph alike, so whether a row's words fit beside its controls is only decided here.
fn laid_out(
    listed: &[HostView],
    width: f32,
    before: impl FnOnce(&mut gpui::App),
) -> Vec<DriverNode> {
    let text_system = Arc::new(gpui_wgpu::CosmicTextSystem::new_without_system_fonts(
        assets::UI_FONT,
    ));
    let mut cx = HeadlessAppContext::with_asset_source(text_system, Arc::new(assets::Assets));
    cx.update(bootstrap::install).unwrap();
    let (mut fake, handle, events) = FakeHelm::new();
    let _connection = cx.update(|cx| session::start(handle, events, None, cx));
    fake.connect(vec![hosts(listed)]);
    cx.run_until_parked();
    cx.update(before);
    cx.run_until_parked();
    let window = cx
        .open_window(size(px(width), px(400.)), |window, cx| {
            let panel = cx.new(HostsPanel::new);
            let harness = cx.new(|cx| Harness {
                panel,
                root: root::attach(window, cx),
                column: None,
            });
            cx.new(|cx| Root::new(harness, window, cx))
        })
        .unwrap();
    cx.update_window(window.into(), |_, window, cx| {
        window.set_driver_enabled(true);
        window.draw(cx).clear(cx);
        window.driver_nodes().to_vec()
    })
    .unwrap()
}

/// Whether `a` and `b` share a horizontal band, as boxes on one line do: a box wrapped onto a line of its own has no
/// vertical overlap with the ones it left. The boxes need not coincide, since the row centers controls of different
/// heights.
fn on_one_line(a: gpui::Bounds<gpui::Pixels>, b: gpui::Bounds<gpui::Pixels>) -> bool {
    a.top() < b.bottom() && b.top() < a.bottom()
}

/// The first text painted in `nodes` that is `whole`, or a beginning of it cut short with "…", as text that does not
/// fit is drawn; fails, listing every painted text, if none is.
fn painted_as<'a>(nodes: &'a [DriverNode], whole: &str) -> &'a gpui::DriverText {
    let texts = move || nodes.iter().flat_map(|node| node.texts.iter());
    let cut_from_whole = |text: &str| {
        text.strip_suffix('…')
            .is_some_and(|kept| !kept.is_empty() && whole.starts_with(kept.trim_end()))
    };
    match texts().find(|text| text.text.as_ref() == whole || cut_from_whole(&text.text)) {
        Some(text) => text,
        None => {
            let painted: Vec<&str> = texts().map(|text| text.text.as_ref()).collect();
            panic!("{whole:?} is painted, whole or cut short: {painted:?}")
        }
    }
}

/// Host 2's menu toggle in `nodes`, checked to lie inside the panel, `width` wide, on one line with each of `beside`
/// (the header's other parts).
fn toggle_on_the_line(
    nodes: &[DriverNode],
    width: f32,
    beside: &[gpui::Bounds<gpui::Pixels>],
) -> gpui::Bounds<gpui::Pixels> {
    let toggle = node(nodes, "host-menu-toggle-2")
        .expect("the toggle is drawn")
        .bounds;
    assert!(
        toggle.left() >= px(0.) && toggle.right() <= px(width),
        "the toggle lies inside the panel: {toggle:?} in {width}"
    );
    for part in beside {
        assert!(
            on_one_line(toggle, *part),
            "the toggle shares the header's line: {toggle:?}, {part:?}"
        );
    }
    toggle
}

/// Why this matters: the toggle is the row's only way to its host's actions, and the longest phase words the panel
/// draws, "Unreachable, retrying", are long enough to push it off the header's line in a narrow sidebar, where a
/// wrapped toggle would sit apart from its row or outside the sidebar (the old `terminal-multihost.spec.ts`,
/// "host-menu-survives-the-longest-phase-word", and `ui-plan-regressions.spec.ts`, "an unreachable host keeps its menu
/// inside the minimum sidebar"). The words and the host's name may be cut short there, as the old `.host-status-label`
/// and `.host-name` were (`overflow: hidden` with an ellipsis, the name keeping a 4em floor), and the status keeps the
/// words whole as its name. Specified: in the panel's column at the sidebar's narrowest (the stored width's floor, 296
/// pixels, less the rail's 56), an unreachable `build-box`'s status is named "Unreachable, retrying"; the words and the
/// name are each painted whole or cut short with "…"; and its menu toggle lies inside the panel on the same line as
/// its name and its words.
#[test]
fn an_unreachable_hosts_toggle_stays_on_its_line_in_the_narrowest_sidebar() {
    let width = *farhelm_proto::ui_channel::SIDEBAR_WIDTH_RANGE.start() as f32 - 56.;
    let unreachable = HostStateView::Unreachable {
        cause: "transport-failure".to_owned(),
        last_error: "timed out".to_owned(),
    };
    let listed = [aliased(
        host(2, "ssh", unreachable),
        "build-box",
        "dev@build-box.invalid",
    )];
    let nodes = laid_out(&listed, width, |_| {});
    let status = node(&nodes, "host-status-2").expect("the status is drawn");
    assert_eq!(
        status.label.as_deref(),
        Some("Unreachable, retrying"),
        "the premise: the longest phase words are the status's name"
    );
    let words = painted_as(&nodes, "Unreachable, retrying").bounds;
    let name = painted_as(&nodes, "build-box").bounds;
    toggle_on_the_line(&nodes, width, &[name, words]);
}

/// Why this matters: the inline `↑ Update` sits on a row's header line between the name and the menu toggle, and its
/// progress takes the button's place once pressed; a long name must give way to both rather than wrap either one, or
/// the toggle would move away from its row (the old `terminal-multihost.spec.ts`, "host-inline-update: ${activation}
/// starts progress and keeps the header on one line", whose host had a very long name). Specified: in the panel's
/// column at the sidebar's default width, an older host under a long alias paints its name cut short with "…" and
/// draws its Update button inside the panel, on one line with the name and the menu toggle; with the Update's plan
/// request in flight it paints "Updating…" inside the panel, the name still cut short and on the toggle's line.
#[test]
fn the_inline_update_and_its_progress_keep_the_header_on_one_line() {
    const ALIAS: &str = "a build machine with a deliberately long alias that cannot fit";
    let width = f32::from(crate::theme::metrics::SIDEBAR_WIDTH) - 56.;
    let old = HostStateView::Connected {
        identity: Some("id-old".into()),
        build_version: "0.15.0".into(),
        old_version: true,
        newer_version: false,
        refresh: RefreshView::Ok { sessions: 1 },
    };
    let listed = [aliased(host(2, "ssh", old), ALIAS, "dev@build-box.invalid")];
    let cut_name = |nodes: &[DriverNode]| {
        let name = painted_as(nodes, ALIAS);
        assert!(
            name.text.ends_with('…'),
            "the name gives way: {:?}",
            name.text
        );
        name.bounds
    };

    let nodes = laid_out(&listed, width, |_| {});
    let button = node(&nodes, "host-update-2")
        .expect("the premise: the inline Update is drawn")
        .bounds;
    assert!(
        button.right() <= px(width),
        "the button lies inside: {button:?}"
    );
    toggle_on_the_line(&nodes, width, &[cut_name(&nodes), button]);

    // The plan request in flight on the host's key, set up directly because this headless app takes no clicks; that
    // the button's press starts this very work is `hosts::update`'s
    // `the_inline_update_shows_on_an_older_remote_host_and_starts_the_update`.
    let nodes = laid_out(&listed, width, |cx| {
        let Some(operations) = session::current_operations(cx) else {
            panic!("the premise: a UI session");
        };
        let path = ApiPath::api(&["hosts", "2", "update"]).unwrap();
        let command = Command::new(
            Work::UpdateHost,
            Method::Post,
            path,
            None,
            "POST /api/hosts/2/update",
        );
        operations.update(cx, |operations, cx| {
            operations
                .start(&OpKey::host("2"), command, cx, |_, _| {})
                .unwrap();
        });
    });
    assert!(
        node(&nodes, "host-update-2").is_none(),
        "the premise: progress replaced the button"
    );
    toggle_on_the_line(&nodes, width, &[cut_name(&nodes)]);
    let progress = painted_as(&nodes, "Updating…");
    assert_eq!(
        progress.text.as_ref(),
        "Updating…",
        "the progress is painted whole"
    );
    let progress = progress.bounds;
    assert!(
        progress.right() <= px(width),
        "the progress lies inside: {progress:?}"
    );
}
