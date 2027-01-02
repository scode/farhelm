//! Tests of environment sessions in the list (`environment.rs`): a sandbox's and a container's row marks, words and
//! hover help, the Suspended badge and its absence on a stopped container, the row menu's Suspend, Resume and Stop and
//! suspend with their preconditions, questions and the exact requests they send, the fresh per-host activity read before
//! a Suspend, the verb captured at the click, the 504 at the helm's bound shown as still pending, and refusals; and a
//! session whose environment is being deleted, with its phase in place of the stale cause and every menu command
//! refused until the host leaves that phase. The open session's header and suspended card are
//! `session_pane/environment_tests.rs`'s, and bulk admission's refusal of a session being deleted is `bulk_tests.rs`'s.
//!
//! The lifecycle tests run in the real main view over the helm client's fake, as the list's other tests do, and read
//! what the window sent from the fake and what it drew from GPUI's driver record. An environment session is seeded as
//! the helm lists one: an ordinary session on host 2, which the registry lists as session-owned with an environment
//! described for it ([`environment_host`]); its phase is the host's pushed state. No running app can show one (the
//! end-to-end harness seeds no sandbox or container), so these and the pane's tests are the evidence.

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::LifecycleDirection;
use farhelm_proto::ui_channel::{
    Collection, CollectionChanges, CollectionState, HelmMarker, HostStateView, HostView,
    KeyedEntry, RefreshView, SessionRow,
};
use farhelm_proto::{EnvironmentHostView, LaunchTarget, Place, SessionStatus, SessionStopRequest};
use gpui::{Role, TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use super::environment::{host_sentence, host_sentence_with_exact, needs_confirmation};
use super::host_rail::tests::{filtered, hover_help, texts_within};
use super::lifecycle_tests::node_bounds;
use super::menu_tests::{any_layer, drawn, ended, label_of, push, snapshot};
use super::tests::{
    Fixture, change, choose_menu_item as choose, launcher_drawn, open_main, painted_frame as texts,
    session,
};
use crate::environment_ui::{ProviderUi, target_label};
use crate::host_text::HostSentence;
use crate::launcher::{draft::Tab, folder_default_tests::edit_draft};
use crate::local_time::Zone;
use crate::operations::{OpKey, Work};
use crate::terminal::set::ADD_ID;
use crate::test_support::{self, focused_id, frame, meta};

// ---- Fixtures ------------------------------------------------------------------------------------------------------

/// The two providers, as the fixtures seed their hosts.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Provider {
    /// A Tensorlake sandbox of the `dev` recipe.
    Sandbox,
    /// A Podman container of the `dev` recipe on the place host the helm names "Build machine".
    Container,
}

/// A connected host, as the helm pushes one.
pub(crate) fn connected() -> HostStateView {
    HostStateView::Connected {
        identity: Some("id-env".into()),
        build_version: "0.40.0".into(),
        old_version: false,
        newer_version: false,
        refresh: RefreshView::Ok { sessions: 1 },
    }
}

/// A structured Bash launch, so the session's actions name its shell even if its main process has ended.
pub(crate) fn bash_session(key: &'static str) -> Fixture {
    session(key).launch(json!({
        "kind": "agent",
        "selection": {"harness": "bash", "permissions": null},
        "start": ["bash", "{farhelm_args}"],
        "resume": null,
    }))
}

/// A host suspended outside Farhelm, noticed at `observed` (unix ms).
pub(crate) fn suspended_at(observed: i64) -> HostStateView {
    HostStateView::Suspended {
        observed_at: observed,
        suspended_by_farhelm_at: None,
        suspend_cause: farhelm_proto::SuspendCause::Unknown,
        resume_failed: None,
    }
}

/// A host whose provider is changing it, in `direction`.
pub(crate) fn changing(direction: LifecycleDirection) -> HostStateView {
    HostStateView::EnvironmentChanging {
        starting: false,
        direction,
        requested_at: Some(0),
        observed_at: None,
    }
}

/// An ownership refusal stays visible when Retry finds the machine suspending.
/// With no observation the refusal alone still allows Suspend on a remote machine.
pub(crate) fn owned_elsewhere(suspending_observed_at: Option<i64>) -> HostStateView {
    HostStateView::OwnedElsewhere {
        host_identity: "id-env".into(),
        owner: farhelm_proto::HelmOwnerRefusal {
            tag: "cd34".into(),
            owner_revision: "owner-1".into(),
            connected: true,
            last_connected_at: 42,
        },
        suspending_observed_at,
    }
}

/// A host being deleted, as the helm pushes one: its environment's destruction under way (`failure` `None`), or failed
/// with the provider's words `failure` and waiting for Retry in Hosts.
pub(crate) fn deleting(failure: Option<&str>) -> HostStateView {
    HostStateView::Deleting {
        failure: failure.map(str::to_owned),
    }
}

/// Host 2, the fixtures' `buildbox`, as the session-owned environment `provider` made for its session, in `state`:
/// the shape the helm lists a new environment session's host in.
pub(crate) fn environment_host(provider: Provider, state: HostStateView) -> HostView {
    let (kind, place, place_name) = match provider {
        Provider::Sandbox => ("tensorlake", Place::TensorlakeAccount, None),
        Provider::Container => ("podman", Place::PodmanHost(1), Some("Build machine".into())),
    };
    let mut host = crate::hosts::tests::host(2, kind, state);
    host.is_session_owned = true;
    host.environment = Some(EnvironmentHostView {
        name: "owned-environment".into(),
        place_name,
        target: LaunchTarget::Environment {
            recipe: "dev".into(),
            place,
        },
        tunnels: None,
        setup_unfinished: false,
        confirmed_missing: false,
        running_state: crate::hosts::tests::running_state(&host.state),
        size: None,
    });
    host
}

/// The registry holding the local host and `host`.
pub(crate) fn registry(host: &HostView) -> CollectionState {
    let local = crate::hosts::tests::host(1, "local", connected());
    CollectionState {
        collection: Collection::Hosts,
        meta: meta(&[HostView::key(1).as_str(), HostView::key(2).as_str()]),
        entries: [local, host.clone()]
            .into_iter()
            .map(|view| KeyedEntry {
                key: HostView::key(view.id),
                value: serde_json::to_value(view).unwrap(),
            })
            .collect(),
    }
}

/// Push `host` as changed in the registry, as the helm pushes a new phase.
pub(crate) fn push_host(fake: &mut FakeHelm, host: &HostView, cx: &mut VisualTestContext) {
    fake.push(CollectionChanges {
        collection: Collection::Hosts,
        meta: meta(&[HostView::key(1).as_str(), HostView::key(2).as_str()]),
        upsert: vec![KeyedEntry {
            key: HostView::key(host.id),
            value: serde_json::to_value(host).unwrap(),
        }],
        remove: Vec::new(),
    });
    test_support::settle(cx);
}

/// Deliver the click inside the update that restores connectivity. Letting
/// the event loop run in between would only exercise the already updated dialog.
pub(super) fn reconnect_before_answer(provider: Provider, cx: &mut VisualTestContext) {
    test_support::show_next_frame(cx);
    let position = test_support::center(cx, "prompt-confirm");
    let hosts = registry(&environment_host(provider, connected()));
    let changes = farhelm_helm_client::collections::decode_changes(CollectionChanges {
        collection: hosts.collection,
        meta: hosts.meta,
        upsert: hosts.entries,
        remove: Vec::new(),
    })
    .unwrap();
    cx.update(|window, cx| {
        let store = crate::session::current_store(cx).unwrap();
        store.update(cx, |store, cx| store.apply(&changes, cx));
        test_support::click_before_redraw(position, window, cx);
    });
    test_support::settle(cx);
}

/// The real main view over `rows` (each with its tab count; the first one open), Skip session confirmations as `skip`
/// says, and the registry with `host`.
pub(crate) fn open<'a>(
    cx: &'a mut TestAppContext,
    rows: &[(Fixture, usize)],
    skip: bool,
    host: &HostView,
) -> (FakeHelm, &'a mut VisualTestContext) {
    let mut snapshot = snapshot(rows, skip);
    snapshot.push(registry(host));
    open_main(cx, snapshot)
}

/// Whether `path` is one of the requests these tests are about or must see if it is sent: the activity read, a Suspend,
/// a Resume, a Stop, a Stop and suspend, and the Restart and Replace a frozen environment withholds.
fn is_environment(path: &str) -> bool {
    path.starts_with("/api/sessions?host=")
        || [
            "/suspend",
            "/resume",
            "/stop",
            "/stop-and-suspend",
            "/restart",
            "/replace",
        ]
        .iter()
        .any(|end| path.ends_with(end))
}

/// The environment requests the window sent since the last call, as (id, method, path, body), left unanswered. A
/// host activity check must be able to answer behind an outstanding ordered command. Other commands (a preference
/// write, a seen mark) are answered with success at once.
pub(crate) fn pending(fake: &mut FakeHelm) -> Vec<(u64, Method, String, Value)> {
    let mut found = Vec::new();
    for command in fake.commands() {
        if is_environment(&command.path) {
            if command.method == Method::Get && command.path.starts_with("/api/sessions?host=") {
                assert_eq!(command.lane, farhelm_helm_client::Lane::Unordered);
            }
            found.push((
                command.id,
                command.method,
                command.path,
                command.body.unwrap_or_default(),
            ));
        } else {
            fake.reply(command.id, 200, None);
        }
    }
    found
}

/// The one environment request sent since the last call, which must be `method` on `path`; its id and body.
pub(crate) fn one(fake: &mut FakeHelm, method: Method, path: &str) -> (u64, Value) {
    let sent = pending(fake);
    assert_eq!(
        sent.iter()
            .map(|(_, method, path, _)| (*method, path.as_str()))
            .collect::<Vec<_>>(),
        [(method, path)],
        "exactly one request"
    );
    let (id, _, _, body) = sent.into_iter().next().unwrap();
    (id, body)
}

/// A `GET /api/sessions` answer listing `rows`, cut by the listing cap when `truncated` says so.
pub(crate) fn listing(rows: &[Fixture], truncated: bool) -> Value {
    json!({
        "sessions": rows.iter().map(|row| row.entry().value).collect::<Vec<_>>(),
        "total": rows.len(),
        "truncated": truncated,
    })
}

/// `key` idle, its agent waiting for nothing: a status that lets a Suspend go ahead unasked.
pub(crate) fn idle(key: &'static str) -> Fixture {
    session(key).status(json!({"state": "idle"}))
}

/// The ids of the menu items drawn in a fresh frame, top to bottom.
fn menu_items(cx: &mut VisualTestContext) -> Vec<String> {
    let mut items: Vec<_> = frame(cx)
        .into_iter()
        .filter(|node| node.role == Some(Role::MenuItem))
        .filter_map(|node| Some((node.bounds.origin.y, node.element_id?.to_string())))
        .collect();
    items.sort_by(|a, b| f32::from(a.0).total_cmp(&f32::from(b.0)));
    items.into_iter().map(|(_, id)| id).collect()
}

// ---- Marks and words -----------------------------------------------------------------------------------------------

/// Metadata names the recipe. A confirmation also needs the current alias,
/// even if the session listing still has the old resource name.
#[test]
fn only_a_confirmation_adds_the_current_environment_name() {
    let row = session("a").host_name("owned-environment").row();
    for (provider, label) in [
        (Provider::Sandbox, "dev sandbox"),
        (Provider::Container, "dev container on Build machine"),
    ] {
        let mut host = environment_host(provider, connected());
        host.alias = Some("Builder".into());
        host.name = "Builder".into();
        let store = super::tests::collections(vec![registry(&host)]);
        let metadata = host_sentence("metadata", &row, Some(&store)).unwrap();
        assert_eq!(metadata.accessible_name().as_ref(), label);
        let target = host_sentence_with_exact("target", &row, &store, "Unknown host");
        assert_eq!(
            target.accessible_name().as_ref(),
            format!("{label} (Builder)")
        );
    }
}

/// A retired launch must never pick up the recipe label from its host.
/// Giving it a host that would qualify tests the launch check independently.
#[test]
fn retired_launches_keep_the_rows_host_name() {
    let host = environment_host(Provider::Container, connected());
    let store = super::tests::collections(vec![registry(&host)]);
    let row = super::retired_tests::retired("a")
        .host_name("original")
        .row();
    assert!(super::retired::is(&row));
    assert!(super::environment::Environment::of_host(&host).is_some());
    assert_eq!(row.host, host.id);
    let metadata = host_sentence("metadata", &row, Some(&store)).unwrap();
    let target = host_sentence_with_exact("target", &row, &store, "Unknown host");
    for line in [metadata, target] {
        assert_eq!(line.accessible_name().as_ref(), "original");
    }
}

/// Sessions can arrive before the registry. Keep the row name until
/// then, leaving each surface to supply its own words when even that is missing.
#[test]
fn missing_registry_preserves_the_row_name_or_the_callers_fallback() {
    let row = session("a").host_name("original").row();
    let store = super::tests::collections(vec![]);
    let metadata = host_sentence("metadata", &row, None).unwrap();
    let target = host_sentence_with_exact("target", &row, &store, "Unknown host");
    for line in [metadata, target] {
        assert_eq!(line.accessible_name().as_ref(), "original");
    }
    let unnamed = session("a").host_name("").row();
    assert!(host_sentence("metadata", &unnamed, None).is_none());
    let fallback = host_sentence_with_exact("target", &unnamed, &store, "Unknown host");
    assert_eq!(fallback.accessible_name().as_ref(), "Unknown host");
}

/// R-9V9W1 and R-G5AX6 name a sandbox session's host "<recipe> sandbox" and a container's "<recipe> container on
/// <host>", each with its own mark in the session's metadata, and every mark that carries meaning has hover text.
/// Reading the provider from the host's kind string, or naming the registry's internal name, would label the row
/// wrongly. Specified: a sandbox session's locality mark is named "Sandbox", draws the cube, and helps with "Sandbox:
/// runs in its own disposable Tensorlake sandbox", and its last line reads "dev sandbox"; a container session's is
/// named "Container", draws the box, helps with "Container: runs in its own disposable container on one of your hosts",
/// and reads "dev container on Build machine"; the menu's header ends with " · dev sandbox".
#[gpui::test]
fn an_environment_rows_mark_and_host_name_are_its_providers(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], false, &host);
    pending(&mut fake);
    assert_eq!(
        label_of(cx, "session-row-a-host").as_deref(),
        Some("Sandbox")
    );
    assert!(
        drawn(cx, "session-row-a-host:icons/environment-sandbox.svg"),
        "the cube is drawn"
    );
    assert_eq!(
        hover_help(cx, "session-row-a-host").as_deref(),
        Some("Runs in its own Tensorlake sandbox")
    );
    assert!(texts(cx).iter().any(|text| text == "dev sandbox"));
    test_support::click(cx, "session-menu-a");
    assert!(
        label_of(cx, "session-menu-summary-a")
            .is_some_and(|summary| summary.ends_with(" · dev sandbox")),
        "{:?}",
        label_of(cx, "session-menu-summary-a")
    );
    test_support::keys(cx, "escape");

    let container = environment_host(Provider::Container, connected());
    push_host(&mut fake, &container, cx);
    assert_eq!(
        label_of(cx, "session-row-a-host").as_deref(),
        Some("Container")
    );
    assert!(drawn(
        cx,
        "session-row-a-host:icons/environment-container.svg"
    ));
    assert_eq!(
        hover_help(cx, "session-row-a-host").as_deref(),
        Some("Runs in its own container on one of your Linux hosts")
    );
    assert!(
        texts(cx)
            .iter()
            .any(|text| text == "dev container on Build machine")
    );
}

/// R-9V9W1 and R-G5AX6 name a sandbox or container session's host by its label, and the waiting line (R-4WWSV) and
/// Rename (R-HT9A2, R-Q7T27) have to use the same name: they used the sandbox's generated resource name, so a user
/// waiting on "dev sandbox" read that Farhelm was replacing a session on a host they had never heard of. A host without
/// any name must not leave a gap in the words. Specified: with a's Replace unanswered for two seconds, a's row says
/// "Replacing in dev sandbox…", and for a container "Replacing in dev container on Build machine…"; Rename's context
/// line names the host the same way, before a's directory. Once the host is an ordinary one, both show the name that
/// the helm sent, the wait with "on", and for b, whose host has no name, Rename shows the directory alone and a wait
/// says "on this host".
#[gpui::test]
fn a_wait_and_rename_name_an_environment_as_its_row_does(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let rows = [
        (session("a").host_name("owned-environment"), 0),
        (session("b").host(1).host_name(""), 0),
    ];
    let (mut fake, cx) = open(cx, &rows, false, &host);
    // Rename from `menu` shows `place`, all of it or, where the line has no room, at least the whole of the host's name.
    let assert_context = |cx: &mut VisualTestContext, menu, name: &str, place: &str| {
        choose(cx, menu, "session-menu-rename");
        let drawn = texts_within(&frame(cx), "rename-session-context");
        assert!(
            drawn.iter().any(|text| {
                let start = text.text.trim_end_matches('…');
                !start.is_empty() && start.starts_with(name) && place.starts_with(start)
            }),
            "{place}: {drawn:?}"
        );
        test_support::keys(cx, "escape");
    };
    let mut ordinary = crate::hosts::tests::host(2, "ssh", connected());
    ordinary.name = "owned-environment".into();
    let cases = [
        (host, "in", "dev sandbox"),
        (
            environment_host(Provider::Container, connected()),
            "in",
            "dev container on Build machine",
        ),
        (ordinary, "on", "owned-environment"),
    ];
    for (host, _, name) in &cases {
        push_host(&mut fake, host, cx);
        assert_context(cx, "session-menu-a", name, &format!("{name}:~/src/a"));
    }
    assert_context(cx, "session-menu-b", "", "~/src/b");

    pending(&mut fake);
    for (menu, key) in [("session-menu-a", "a"), ("session-menu-b", "b")] {
        choose(cx, menu, "session-menu-replace");
        test_support::click(cx, "prompt-confirm");
        assert_eq!(
            pending(&mut fake).len(),
            1,
            "the premise: {key}'s Replace waits"
        );
    }
    test_support::advance(cx, super::outcome::PROGRESS_SHOWS_AFTER);
    for (host, place, name) in &cases {
        push_host(&mut fake, host, cx);
        assert_eq!(
            label_of(cx, "session-replace-progress-label-a"),
            Some(format!("Replacing {place} {name}…"))
        );
    }
    assert_eq!(
        label_of(cx, "session-replace-progress-label-b").as_deref(),
        Some("Replacing on this host…")
    );
}

/// R-14BD4: "Suspended sandbox rows have grey titles and a pause-marked Suspended badge", but (R-0H0EZ) a stopped
/// container "is a container state of its own and is never labelled Suspended". A badge on a stopped container would
/// promise that Resume continues its processes, which a start does not. Specified: a session on a suspended sandbox
/// draws the badge named "Suspended" with its help "Suspended: this session's environment is frozen; Resume continues
/// its processes" in place of the stale cause; once the host is a stopped container, no badge is drawn and the cause
/// reads "Host stopped".
#[gpui::test]
fn a_suspended_row_has_its_badge_and_a_stopped_container_never_does(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, suspended_at(0));
    let (mut fake, cx) = open(cx, &[(session("a").stale(), 0)], false, &host);
    pending(&mut fake);
    assert_eq!(
        label_of(cx, "session-row-a-suspended").as_deref(),
        Some("Suspended")
    );
    assert_eq!(
        hover_help(cx, "session-row-a-suspended").as_deref(),
        Some(
            "Suspended — processes are paused and will pick up where they left off when you resume"
        )
    );
    assert!(
        !drawn(cx, "session-row-a-cause"),
        "the badge replaces the cause"
    );

    let stopped = environment_host(
        Provider::Container,
        HostStateView::Stopped { start_failed: None },
    );
    push_host(&mut fake, &stopped, cx);
    assert!(
        !drawn(cx, "session-row-a-suspended"),
        "a stopped container is not suspended"
    );
    assert_eq!(
        label_of(cx, "session-row-a-cause").as_deref(),
        Some("Host stopped")
    );
}

// ---- The menu ------------------------------------------------------------------------------------------------------

/// A sandbox has one Stop command. Keep it visible but disabled alongside Resume so choosing a
/// frozen session never offers plain Stop or sends work to a suspended supervisor.
#[gpui::test]
fn the_menu_offers_the_environment_commands_by_phase(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], false, &host);
    pending(&mut fake);
    test_support::click(cx, "session-menu-a");
    assert_eq!(
        menu_items(cx),
        [
            "session-menu-rename",
            "session-menu-seen",
            "session-menu-pin",
            "session-menu-group",
            "session-menu-mute",
            "session-menu-suspend",
            "session-menu-stop-and-suspend",
            "session-menu-clone",
            "session-menu-replace-with",
            "session-menu-replace",
            "session-menu-delete",
        ]
    );
    test_support::keys(cx, "escape");

    push_host(
        &mut fake,
        &environment_host(Provider::Sandbox, suspended_at(0)),
        cx,
    );
    test_support::click(cx, "session-menu-a");
    assert_eq!(
        menu_items(cx),
        [
            "session-menu-rename",
            "session-menu-seen",
            "session-menu-pin",
            "session-menu-group",
            "session-menu-mute",
            "session-menu-resume",
            "session-menu-stop-and-suspend",
            "session-menu-clone",
            "session-menu-replace-with",
            "session-menu-replace",
            "session-menu-delete",
        ]
    );
    for item in ["session-menu-replace", "session-menu-stop-and-suspend"] {
        test_support::click(cx, item);
        assert!(
            drawn(cx, "session-menu"),
            "{item} is unavailable while frozen"
        );
    }
    assert!(pending(&mut fake).is_empty(), "nothing was sent");
    // Replace with stays available on a suspended sandbox that offers Resume: the launcher it opens resumes the host
    // before sending anything, so choosing it closes the menu.
    test_support::click(cx, "session-menu-replace-with");
    assert!(
        !drawn(cx, "session-menu"),
        "Replace with acts while the environment offers Resume"
    );
}

/// Lookup failure and a missing provider must never look like an ordinary host. In the other
/// direction, merely running on a Tensorlake host doesn't imply session ownership.
#[test]
fn plain_stop_needs_a_resolved_host_and_ownership() {
    use super::environment::{StopDisposition, stop_disposition};
    use super::tests::collections;
    let mut standalone = environment_host(Provider::Sandbox, connected());
    standalone.is_session_owned = false;
    let known = collections(vec![registry(&standalone)]);
    assert!(matches!(
        stop_disposition(2, &known),
        StopDisposition::Plain
    ));
    assert!(matches!(
        stop_disposition(3, &known),
        StopDisposition::Unresolved(_)
    ));
    let mut failed = registry(&standalone);
    failed.meta.availability = farhelm_proto::ui_channel::Availability::Unavailable {
        error: "down".into(),
    };
    assert!(matches!(
        stop_disposition(2, &collections(vec![failed])),
        StopDisposition::Unresolved(_)
    ));
    let mut owned = environment_host(Provider::Sandbox, connected());
    owned.environment = None;
    assert!(matches!(
        stop_disposition(2, &collections(vec![registry(&owned)])),
        StopDisposition::Unresolved(_)
    ));
}

/// A missing registry might be hiding a billed host. Both single-session controls must explain the
/// hold even with confirmations skipped, when a mistaken click would otherwise send immediately.
#[gpui::test]
fn plain_stop_waits_for_the_host_registry(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0)], true));
    pending(&mut fake);
    for control in ["session-header-stop", "session-menu-stop"] {
        if control == "session-menu-stop" {
            test_support::click(cx, "session-menu-a");
        }
        assert_eq!(
            hover_help(cx, control).as_deref(),
            Some(crate::environment_ui::STOP_UNRESOLVED)
        );
        test_support::click(cx, control);
        assert!(pending(&mut fake).is_empty(), "{control}");
    }
}

/// The retained entry still identifies the machine to suspend, but cannot authorize plain Stop.
/// Even a fresh idle listing needs consent when the host registry could not refresh.
#[gpui::test]
fn a_failed_host_lookup_blocks_stop_but_recovery_still_checks_activity(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(idle("a"), 0)], true, &host);
    pending(&mut fake);
    let id = send_stop_and_suspend(&mut fake, cx);
    fake.reply_marked(
        id,
        409,
        vec![HelmMarker::StopAndSuspendCleanupIncomplete],
        Some(json!("Cleanup incomplete.")),
    );
    test_support::settle(cx);
    assert!(drawn(cx, "session-header-recover-suspend-a"));
    super::environment_delete_tests::push_failed_hosts_read(&mut fake, cx);
    assert_eq!(
        label_of(cx, "session-header-environment").as_deref(),
        Some("Suspend")
    );
    for control in ["session-header-stop", "session-menu-stop"] {
        if control == "session-menu-stop" {
            test_support::click(cx, "session-menu-a");
            let items = menu_items(cx);
            assert!(items.iter().any(|item| item == "session-menu-suspend"));
            assert!(
                !items
                    .iter()
                    .any(|item| item == "session-menu-stop-and-suspend")
            );
        }
        assert_eq!(label_of(cx, control).as_deref(), Some("Stop"));
        assert_eq!(
            hover_help(cx, control).as_deref(),
            Some(crate::environment_ui::STOP_UNRESOLVED)
        );
        test_support::click(cx, control);
        assert!(pending(&mut fake).is_empty(), "{control}");
    }
    test_support::keys(cx, "escape");
    test_support::click(cx, "session-header-recover-suspend-a");
    let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
    fake.reply(read, 200, Some(listing(&[idle("a")], false)));
    test_support::settle(cx);
    assert_eq!(label_of(cx, "prompt").as_deref(), Some("Suspend sandbox?"));
    assert!(pending(&mut fake).is_empty());
    test_support::click(cx, "prompt-confirm");
    one(&mut fake, Method::Post, "/api/hosts/2/suspend");
}

/// A question can outlive the provider metadata that made plain Stop available. Answering the
/// question after the binding disappears must leave an explanation instead of sending the request. This question stands
/// beside its row, so it closes and the row, still in view, shows the explanation.
#[gpui::test]
fn plain_stop_rechecks_the_host_after_confirmation(cx: &mut TestAppContext) {
    let mut host = environment_host(Provider::Container, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 1)], false, &host);
    pending(&mut fake);
    choose(cx, "session-menu-a", "session-menu-stop");
    assert!(drawn(cx, "prompt-confirm"));
    host.environment = None;
    push_host(&mut fake, &host, cx);
    test_support::click(cx, "prompt-confirm");
    assert!(pending(&mut fake).is_empty());
    assert!(!drawn(cx, "prompt"), "the question beside the row closed");
    assert!(
        label_of(cx, "session-outcome-a")
            .unwrap()
            .contains(crate::environment_ui::STOP_UNRESOLVED)
    );
}

/// A failed registry read can prevent a confirmed Stop, but says nothing about an earlier
/// Delete. Keep the neutral warning alongside the reason Stop never started.
#[gpui::test]
fn an_unsent_plain_stop_keeps_the_slow_delete_notice(cx: &mut TestAppContext) {
    use super::environment_delete_tests::{SLOW_DELETE, push_failed_hosts_read, slow_delete};
    use crate::environment_ui::STOP_UNRESOLVED;
    use crate::operations::Tone;

    let host = environment_host(Provider::Container, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 1)], false, &host);
    slow_delete(&mut fake, cx);
    choose(cx, "session-menu-a", "session-menu-stop");
    assert!(drawn(cx, "prompt-confirm"));
    push_failed_hosts_read(&mut fake, cx);
    test_support::click(cx, "prompt-confirm");
    assert!(pending(&mut fake).is_empty());
    assert!(!drawn(cx, "prompt"));
    let line = cx
        .update(|_, cx| super::outcome::current_line("a", cx))
        .unwrap();
    assert_eq!(line.work, Work::EnvironmentDelete);
    assert_eq!(line.tone, Tone::Notice { host: 2 });
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        Some(format!("{SLOW_DELETE} · Stop: {STOP_UNRESOLVED}"))
    );
}

/// The sessions listed above `z` in [`centered_stop`]: enough that `z` starts below the list's view.
const ABOVE: usize = 60;

/// The keys of the [`ABOVE`] sessions listed above `z`; the first is the open one.
fn above() -> Vec<&'static str> {
    (0..ABOVE)
        // A fixture's key is `&'static str`; the test leaks a few.
        .map(|index| &*Box::leak(format!("s{index:02}").into_boxed_str()))
        .collect()
}

/// Ask Stop of `z`, an ended session on `host` with one terminal tab whose row is below the list's view, so that the
/// question is centered in the window. The list's own Stop is called, as the row menu calls it: with the row out of view there
/// is no menu button to press.
fn centered_stop<'a>(
    cx: &'a mut TestAppContext,
    host: &HostView,
) -> (FakeHelm, &'a mut VisualTestContext) {
    let mut rows: Vec<_> = above().into_iter().map(|key| (session(key), 0)).collect();
    rows.push((ended("z"), 1));
    let (mut fake, cx) = open(cx, &rows, false, host);
    pending(&mut fake);
    cx.update(|window, cx| {
        let list = super::window_list(window, cx).expect("the main view's list");
        assert!(
            !list.read(cx).row_in_view("z"),
            "the premise: z is out of view"
        );
        let target = super::menu::actionable("z", cx).expect("z is listed");
        let mark = crate::focus::Mark::take(cx);
        list.update(cx, |list, cx| list.stop(&target, &mark, window, cx));
    });
    test_support::settle(cx);
    assert!(drawn(cx, "prompt-confirm"), "the premise: the Stop asks");
    (fake, cx)
}

/// Push a filter that leaves only `z` out, and check that the window holds no row for it while its question is still open.
fn hide_z(fake: &mut FakeHelm, cx: &mut VisualTestContext) {
    let shown = above();
    fake.push(change(
        filtered(&shown, ABOVE as u64 + 1, ABOVE as u64),
        &[],
        &["z"],
    ));
    test_support::settle(cx);
    assert!(
        drawn(cx, "prompt-confirm"),
        "the premise: a filter proves nothing gone, so the question stays"
    );
    let held = cx.update(|_, cx| {
        let store = crate::session::current_store(cx).expect("a UI session");
        store
            .read(cx)
            .collections()
            .get::<SessionRow>("z")
            .is_some()
    });
    assert!(!held, "the premise: z's row left the store with the filter");
}

/// Why this matters: Confirm used to look for the session's row, so when a filter hid it while the question was open,
/// the question closed as if the Stop had been sent, and the agent ran on (R-M9ES0, R-0GZCQ).
///
/// Specified: z's row shows its agent ended and lists one terminal tab, and its Stop question is centered in the window.
/// A filter then leaves z out of the listing. Confirm stop sends exactly one Stop, for z, that closes its tabs but
/// refuses an agent that is alive again, as the row the question was drawn from asks, and closes the question without
/// waiting for the reply.
#[gpui::test]
fn a_centered_stop_is_sent_after_a_filter_hid_its_row(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Container, connected());
    let (mut fake, cx) = centered_stop(cx, &host);
    hide_z(&mut fake, cx);
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    let (_, body) = one(&mut fake, Method::Post, "/api/sessions/z/stop");
    assert_eq!(
        serde_json::from_value::<SessionStopRequest>(body).unwrap(),
        SessionStopRequest {
            expected_agent_instance: None,
            refuse_if_tabs_open: false,
            refuse_if_agent_running: true,
            refuse_if_working: true,
            failed_run: None,
        }
    );
    assert!(!drawn(cx, "prompt"), "the question closed with the request");
}

/// Why this matters: the centered question's row can be out of sight, so a note there alone would leave a refused Stop
/// looking sent (R-GYPW2, R-X70QV). A Stop must also never turn into a Stop and suspend nobody asked for.
///
/// Specified: with z's Stop question centered and z filtered out, Confirm stop sends nothing and the question stays up
/// with the reason, each time: after z's host lost its environment details, after it became one that needs Stop and
/// suspend, and, once the host permits a plain Stop again, while another request for z is in flight. Cancel then closes
/// the question. When the filter is cleared, z's row shows the last reason too.
#[gpui::test]
fn a_centered_stop_that_cannot_be_sent_stays_up_and_says_why(cx: &mut TestAppContext) {
    let allowed = environment_host(Provider::Container, connected());
    let (mut fake, cx) = centered_stop(cx, &allowed);
    hide_z(&mut fake, cx);
    let refused = |cx: &mut VisualTestContext, fake: &mut FakeHelm, reason: &str| {
        test_support::click(cx, "prompt-confirm");
        test_support::settle(cx);
        assert!(pending(fake).is_empty(), "nothing is sent: {reason}");
        let shown: String = texts_within(&frame(cx), "prompt")
            .into_iter()
            .map(|text| text.text.to_string())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(shown.contains(reason), "{reason:?} in {shown:?}");
    };

    let mut unresolved = allowed.clone();
    unresolved.environment = None;
    push_host(&mut fake, &unresolved, cx);
    refused(
        cx,
        &mut fake,
        "This session wasn't stopped, because Farhelm can't tell whether it runs in a billed sandbox. Close this dialog \
         and check Hosts.",
    );

    push_host(
        &mut fake,
        &environment_host(Provider::Sandbox, connected()),
        cx,
    );
    refused(
        cx,
        &mut fake,
        "This session wasn't stopped. Close this dialog and use Stop and suspend instead.",
    );

    push_host(&mut fake, &allowed, cx);
    cx.update(|_, cx| {
        let operations = crate::session::current_operations(cx).unwrap();
        operations.update(cx, |operations, cx| {
            operations
                .hold(&OpKey::session("z"), Work::TabOpen, cx)
                .unwrap()
        });
    });
    refused(
        cx,
        &mut fake,
        "Not stopped: another operation was in progress. Try again.",
    );

    test_support::click(cx, "prompt-cancel");
    assert!(!drawn(cx, "prompt"));
    assert!(pending(&mut fake).is_empty());
    // Listed first, z is in view.
    let mut order = vec!["z"];
    order.extend(above());
    push(&mut fake, &order, &[(ended("z"), 1)], cx);
    assert_eq!(
        label_of(cx, "session-outcome-z").as_deref(),
        Some("Stop: not started, another operation was in progress. Try again.")
    );
}

/// Take the session key only once the question has opened. Release it before presenting the refusal so that
/// the caller can test whether Cancel and Escape work immediately and a second press on the same answer waits.
pub(crate) fn refuse_centered_answer(
    fake: &mut FakeHelm,
    cx: &mut VisualTestContext,
    key: &str,
    answer: &'static str,
    action: &str,
) {
    let layer = cx
        .update(|window, cx| crate::layers::top_layer(window, cx))
        .unwrap();
    assert!(drawn(cx, answer));
    cx.update(|_, cx| super::bulk::hold(key, Work::Rename, cx).unwrap());
    test_support::click(cx, answer);
    test_support::settle(cx);
    assert!(pending(fake).is_empty(), "{action} while busy");
    assert_eq!(
        cx.update(|window, cx| crate::layers::top_layer(window, cx)),
        Some(layer)
    );
    let lead = match action {
        "Stop" => "Not stopped:".to_owned(),
        _ => format!("{action} didn't start because"),
    };
    assert_eq!(
        label_of(cx, "prompt-reason"),
        Some(format!(
            "{lead} another operation was in progress. Try again."
        ))
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    cx.update(|_, cx| super::bulk::release(key, cx));
    test_support::settle(cx);
    assert_eq!(cx.update(|_, cx| super::outcome::in_flight(key, cx)), None);
    let line = cx
        .update(|_, cx| super::outcome::current_line(key, cx))
        .unwrap();
    let reason = line
        .bulk_skip
        .as_deref()
        .unwrap_or_else(|| line.message.raw());
    assert!(
        reason.ends_with("not started, another operation was in progress. Try again."),
        "{action}: {reason}"
    );
}

/// Once sent, even a refusal belongs to the session. Retrying from the same confirmation could repeat work
/// the helm already did. Check the exact request while the fake is still withholding its answer.
pub(crate) fn retry_centered_answer(
    fake: &mut FakeHelm,
    cx: &mut VisualTestContext,
    key: &str,
    answer: &'static str,
    path: &str,
    expected: Value,
) {
    // Unlike click(), raw input reaches the question before the refusal goes on screen. The session key is
    // already free, so only the question itself can stop this click.
    let at = test_support::center(cx, answer);
    cx.simulate_click(at, gpui::Modifiers::none());
    test_support::settle(cx);
    assert!(
        pending(fake).is_empty(),
        "{path} before the refusal was shown"
    );
    assert!(drawn(cx, "prompt-refusal"));
    test_support::show_next_frame(cx);
    assert!(
        pending(fake).is_empty(),
        "{path} replayed without a fresh press"
    );
    test_support::click(cx, answer);
    test_support::settle(cx);
    let (id, body) = one(fake, Method::Post, path);
    assert_eq!(body, expected);
    assert!(!drawn(cx, "prompt"));
    fake.reply(id, 409, Some(json!("Refused by the host.")));
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"));
    assert!(pending(fake).is_empty());
    let line = cx
        .update(|_, cx| super::outcome::current_line(key, cx))
        .unwrap();
    assert_eq!(line.message.raw(), "Refused by the host.");
}

/// A menu's activity read can outlive its row. Both delayed questions and both answers in an immediate container
/// Stop question must explain a local refusal in place. A fresh press sends just the original request, including
/// the guard against stopping an agent that came back while the question was open.
#[gpui::test]
fn centered_session_answers_retry_only_after_showing_the_refusal(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Container, connected());
    let guard = json!({"refuse_if_tabs_open": false, "refuse_if_agent_running": true, "refuse_if_working": true});
    for (answer, action, path) in [
        ("prompt-confirm", "Stop", "/api/sessions/z/stop"),
        (
            "prompt-alternative-0",
            "Stop and suspend",
            "/api/sessions/z/stop-and-suspend",
        ),
    ] {
        let mut app = cx.new_app();
        let (mut fake, cx) = centered_stop(&mut app, &host);
        hide_z(&mut fake, cx);
        refuse_centered_answer(&mut fake, cx, "z", answer, action);
        retry_centered_answer(&mut fake, cx, "z", answer, path, guard.clone());
    }

    const KEY: &str = "11111111-1111-4111-8111-111111111111:fh-0123abcd";
    for (item, action, path, expected) in [
        (
            "session-menu-suspend",
            "Suspend",
            "/api/hosts/2/suspend",
            Value::Null,
        ),
        (
            "session-menu-stop-and-suspend",
            "Stop and suspend",
            "/api/sessions/11111111-1111-4111-8111-111111111111%3Afh-0123abcd/stop-and-suspend",
            guard,
        ),
    ] {
        let mut app = cx.new_app();
        let (mut fake, cx) = open(
            &mut app,
            &[(session("a"), 0), (ended(KEY), 1)],
            false,
            &host,
        );
        pending(&mut fake);
        choose(
            cx,
            "session-menu-11111111-1111-4111-8111-111111111111:fh-0123abcd",
            item,
        );
        let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
        fake.push(change(filtered(&["a"], 2, 1), &[], &[KEY]));
        test_support::settle(cx);
        assert!(!cx.update(|_, cx| {
            crate::session::current_store(cx)
                .unwrap()
                .read(cx)
                .collections()
                .get::<SessionRow>(KEY)
                .is_some()
        }));
        fake.reply(
            read,
            200,
            Some(listing(&[session("a"), session(KEY)], false)),
        );
        test_support::settle(cx);
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
        // A deletion starting after the read must disable the answer even without the row.
        push_host(
            &mut fake,
            &environment_host(Provider::Container, deleting(None)),
            cx,
        );
        assert_eq!(
            hover_help(cx, "prompt-confirm").as_deref(),
            Some("This session's container is being deleted, so its actions are unavailable")
        );
        test_support::click(cx, "prompt-confirm");
        test_support::settle(cx);
        assert!(pending(&mut fake).is_empty());
        push_host(&mut fake, &host, cx);
        refuse_centered_answer(&mut fake, cx, KEY, "prompt-confirm", action);
        retry_centered_answer(&mut fake, cx, KEY, "prompt-confirm", path, expected);
    }
}

/// An invalid session route fails before dispatch. Both Stop choices must explain that failure on
/// the session as well as in the question, even though the operation store never started a request.
#[gpui::test]
fn invalid_stop_routes_leave_a_reason(cx: &mut TestAppContext) {
    let (mut fake, cx) = centered_stop(cx, &environment_host(Provider::Container, connected()));
    for suspend in [false, true] {
        let reason = cx
            .update(|_, cx| {
                if suspend {
                    super::environment::stop_and_suspend("", 2, Default::default(), cx)
                } else {
                    super::stop::send(
                        &super::stop::Frozen {
                            key: String::new(),
                            host: 2,
                            guard: Default::default(),
                        },
                        cx,
                    )
                }
            })
            .unwrap_err();
        assert!(reason.contains("couldn't send"), "{reason}");
        let line = cx
            .update(|_, cx| super::outcome::current_line("", cx))
            .unwrap();
        // Operations stores the combined action's prefix in the message. The view adds it for plain Stop.
        let expected = if suspend {
            "Stop and suspend: Farhelm couldn't send the request."
        } else {
            "Farhelm couldn't send the request."
        };
        assert_eq!(line.message.raw(), expected);
        assert!(pending(&mut fake).is_empty());
    }
}

/// The question borrows the reason that the session's unavailable buttons give as hover help, which has no final period
/// for a deletion under way and has one for a failed deletion. In a dialog both must read as sentences.
///
/// Filter z out of the store before the host changes. A free key must still refuse Stop, and a busy key must not
/// obscure the deletion or the remedy. The session keeps the same reason even though it has no row to draw it on.
#[gpui::test]
fn a_centered_stop_of_a_deleting_environment_gives_its_reason_as_a_sentence(
    cx: &mut TestAppContext,
) {
    for (failure, reason) in [
        (
            None,
            "This session's container is being deleted, so its actions are unavailable.",
        ),
        (
            Some("podman rm failed"),
            "Deleting this session's container failed, so its actions are unavailable. Open Hosts to retry deleting it.",
        ),
    ] {
        for (filtered_out, busy) in [(false, true), (true, false), (true, true)] {
            let mut app = cx.new_app();
            let (mut fake, cx) = centered_stop(
                &mut app,
                &environment_host(Provider::Container, connected()),
            );
            if filtered_out {
                hide_z(&mut fake, cx);
            }
            push_host(
                &mut fake,
                &environment_host(Provider::Container, deleting(failure)),
                cx,
            );
            if busy {
                cx.update(|_, cx| super::bulk::hold("z", Work::TabOpen, cx).unwrap());
            }
            assert_eq!(
                cx.update(|_, cx| super::outcome::in_flight("z", cx)),
                busy.then_some(Work::TabOpen)
            );
            let help = if failure.is_some() {
                reason
            } else {
                reason.trim_end_matches('.')
            };
            assert_eq!(
                hover_help(cx, "prompt-alternative-0").as_deref(),
                Some(help)
            );
            test_support::click(cx, "prompt-alternative-0");
            test_support::settle(cx);
            assert!(pending(&mut fake).is_empty());
            test_support::click(cx, "prompt-confirm");
            test_support::settle(cx);
            assert!(pending(&mut fake).is_empty());
            let shown: Vec<_> = texts_within(&frame(cx), "prompt")
                .into_iter()
                .map(|text| text.text.to_string())
                .collect();
            assert!(
                shown.iter().any(|text| text == reason),
                "{reason:?} in {shown:?}"
            );
            let line = cx
                .update(|_, cx| super::outcome::current_line("z", cx))
                .unwrap();
            assert_eq!(line.work, Work::Stop);
            assert_eq!(
                line.message.raw().trim_end_matches('.'),
                reason.trim_end_matches('.')
            );
        }
    }
}

/// The focus coordinator's reveal (its module docs, after R-4XB1H): the control focus lands on is scrolled into view.
/// An environment session's two extra commands make its menu's commands taller than the menu's cap in the smallest
/// window, and Up on the closed button opens the menu on its last command, Delete, which the layer manager focuses
/// before the menu has a position to scroll to. Specified: in a window of the app's least size, where the menu opened
/// on Rename leaves Delete below its bottom, a container session's menu opened with Up from its focused button focuses
/// Delete, drawn wholly inside the menu, with Rename scrolled out above the menu's top.
#[gpui::test]
fn up_opens_an_environment_menu_scrolled_to_its_delete(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Container, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], false, &host);
    pending(&mut fake);
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    test_support::settle(cx);
    // Opened once on Rename, to check the premise, and closed, so focus is on the button, where Up opens the menu.
    test_support::click(cx, "session-menu-a");
    let menu = test_support::bounds(cx, "session-menu");
    let delete = node_bounds(cx, "session-menu-delete");
    assert!(
        delete.bottom() > menu.bottom(),
        "the premise: the commands do not fit, so Delete starts below the menu's bottom: {delete:?} in {menu:?}"
    );
    test_support::keys(cx, "escape");
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-a"));

    test_support::keys(cx, "up");
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-delete"));
    let menu = test_support::bounds(cx, "session-menu");
    let rename = node_bounds(cx, "session-menu-rename");
    assert!(
        rename.top() < menu.top(),
        "the menu scrolled to Delete: {rename:?} in {menu:?}"
    );
    let delete = node_bounds(cx, "session-menu-delete");
    assert!(
        menu.top() <= delete.top() && delete.bottom() <= menu.bottom(),
        "Delete is in view: {delete:?} in {menu:?}"
    );
}

/// The old menu's Clone said where the new session goes, and a Clone of an environment session opens the launcher on
/// a fresh environment, not the source's. Specified: Clone's description reads "New session in a new environment, keep
/// this one" in the menu of a session on a sandbox, and again once its host is a container, and "New session, keep this
/// one" in the menu of a session on the local host.
#[gpui::test]
fn clone_describes_a_new_environment_for_an_environment_session(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let rows = [(session("a"), 0), (session("b").host(1), 0)];
    let (mut fake, cx) = open(cx, &rows, false, &host);
    pending(&mut fake);
    let describes = |button: &'static str, cx: &mut VisualTestContext| {
        test_support::click(cx, button);
        let texts = texts_within(&frame(cx), "session-menu-clone");
        test_support::keys(cx, "escape");
        texts
            .into_iter()
            .map(|text| text.text.to_string())
            .collect::<Vec<_>>()
    };
    let environment = "New session in a new environment, keep this one".to_owned();
    assert_eq!(
        label_of(cx, "session-row-a-host").as_deref(),
        Some("Sandbox"),
        "the premise"
    );
    assert!(describes("session-menu-a", cx).contains(&environment));
    push_host(
        &mut fake,
        &environment_host(Provider::Container, connected()),
        cx,
    );
    assert_eq!(
        label_of(cx, "session-row-a-host").as_deref(),
        Some("Container"),
        "the premise"
    );
    assert!(describes("session-menu-a", cx).contains(&environment));
    assert!(describes("session-menu-b", cx).contains(&"New session, keep this one".to_owned()));
}

/// A container host reboot ends paused processes. The warning must reach both a reader who never hovers and
/// one who hears only the menu's longer help. A sandbox has a different guarantee.
#[gpui::test]
fn suspend_warns_about_reboots_only_for_containers(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Container, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], false, &host);
    pending(&mut fake);
    test_support::click(cx, "session-menu-a");
    assert!(texts_within(&frame(cx), "session-menu-suspend").iter().any(
        |line| line.text == "Pause processes until Resume. A container host reboot stops them."
    ));
    let spoken = test_support::spoken_description(cx, "Suspend").unwrap();
    assert!(spoken.contains("container host reboots"), "{spoken}");
    assert!(spoken.contains("continue on Resume"), "{spoken}");
    test_support::keys(cx, "escape");
    push_host(
        &mut fake,
        &environment_host(Provider::Sandbox, connected()),
        cx,
    );
    test_support::click(cx, "session-menu-a");
    assert!(
        texts_within(&frame(cx), "session-menu-suspend")
            .iter()
            .any(|line| line.text == "Freeze every process; everything continues on Resume")
    );
}

/// Both the hover card and the spoken description must include these risks even when Stop asks nothing.
pub(super) const STOP_WARNINGS: &str = "This action can stop background jobs even after the agent or shell exits.\n\n\
    If a tmux server first started in a session or one of its tabs, stopping that session \
    can end the server and work you started in it from another login.";

/// Why this matters: most commands' help says their visible line over again, so a screen reader gets the help alone
/// (`MenuItem::help_covers_line`). An item marked that way whose line holds something of its own takes it from a screen
/// reader user without any sign on screen.
///
/// Specified: on a sandbox Clone is described by its line, which says that the clone gets a new environment, and then
/// its help; on the local host by the help alone. On a stopped container Resume says "Start this container again"
/// once, before explaining what happens to its sessions. While the container is being
/// deleted, Stop and suspend gives the reason once, in full. When available, both kinds of Stop read out
/// the background-job and shared tmux server warnings that the visible line omits.
#[gpui::test]
fn a_screen_reader_hears_what_only_a_commands_line_says(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let rows = [(session("a"), 0), (session("b").host(1), 0)];
    let (mut fake, cx) = open(cx, &rows, false, &host);
    pending(&mut fake);
    let spoken = |button: &'static str, item: &str, cx: &mut VisualTestContext| {
        test_support::click(cx, button);
        let spoken = test_support::spoken_description(cx, item).expect("the command is described");
        test_support::keys(cx, "escape");
        spoken
    };
    let help = "Open the session launcher with these settings (keeps this session running)";
    assert_eq!(
        spoken("session-menu-a", "Clone", cx),
        format!("New session in a new environment, keep this one. {help}")
    );
    assert_eq!(spoken("session-menu-b", "Clone", cx), help);
    for (button, action) in [
        ("session-menu-a", "Stop and suspend"),
        ("session-menu-b", "Stop"),
    ] {
        let description = spoken(button, action, cx);
        assert!(description.ends_with(STOP_WARNINGS), "{description}");
    }

    let stopped = HostStateView::Stopped { start_failed: None };
    push_host(
        &mut fake,
        &environment_host(Provider::Container, stopped),
        cx,
    );
    let resume = spoken("session-menu-a", "Resume", cx);
    assert!(
        resume.starts_with("Start this container again. Previously running sessions "),
        "{resume}"
    );
    push_host(
        &mut fake,
        &environment_host(Provider::Container, deleting(None)),
        cx,
    );
    assert_eq!(
        spoken("session-menu-a", "Stop and suspend", cx),
        "This session's container is being deleted, so its actions are unavailable"
    );
}

// ---- Suspend's activity read ----------------------------------------------------------------------------------------

/// R-0QQ0X: Suspend asks first unless the host reads connected after the activity read and a complete, fresh listing
/// shows no session working or of unknown status. The pushed list is filtered by the window's query and may be cut, so
/// a Suspend authorized from it could freeze an agent the list never showed. Specified: with the pushed list showing
/// only idle a, Suspend from a's menu first sends `GET /api/sessions?host=2` and nothing else; a complete answer
/// listing idle a sends `POST /api/hosts/2/suspend` with no body and asks nothing; the same Suspend answered with a
/// listing that also holds a running b, and then with an idle but truncated listing, asks "Suspend sandbox?" each time,
/// sending nothing before the answer.
#[gpui::test]
fn suspend_reads_its_hosts_own_listing_before_going_ahead(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(idle("a"), 0)], false, &host);
    pending(&mut fake);

    choose(cx, "session-menu-a", "session-menu-suspend");
    let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
    fake.reply(read, 200, Some(listing(&[idle("a")], false)));
    test_support::settle(cx);
    assert!(!any_layer(cx), "a complete, idle listing asks nothing");
    let (suspend, body) = one(&mut fake, Method::Post, "/api/hosts/2/suspend");
    assert_eq!(body, Value::Null, "Suspend carries no body");
    fake.reply(suspend, 200, Some(json!({})));
    test_support::settle(cx);

    for (answer, why) in [
        (
            listing(&[idle("a"), session("b")], false),
            "a running session the pushed list never showed",
        ),
        (listing(&[idle("a")], true), "a listing the cap cut"),
    ] {
        choose(cx, "session-menu-a", "session-menu-suspend");
        let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
        fake.reply(read, 200, Some(answer));
        test_support::settle(cx);
        assert_eq!(
            label_of(cx, "prompt").as_deref(),
            Some("Suspend sandbox?"),
            "{why}"
        );
        assert!(
            pending(&mut fake).is_empty(),
            "nothing before the answer ({why})"
        );
        test_support::click(cx, "prompt-cancel");
        assert!(
            pending(&mut fake).is_empty(),
            "Cancel sends nothing ({why})"
        );
    }

    // A connected host can still be serving its previous list after a failed refresh.
    choose(cx, "session-menu-a", "session-menu-suspend");
    let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
    let mut phase = connected();
    if let HostStateView::Connected { refresh, .. } = &mut phase {
        *refresh = RefreshView::Failed {
            error: "reading activity failed".into(),
        };
    }
    push_host(&mut fake, &environment_host(Provider::Sandbox, phase), cx);
    fake.reply(read, 200, Some(listing(&[idle("a")], false)));
    test_support::settle(cx);
    assert_eq!(label_of(cx, "prompt").as_deref(), Some("Suspend sandbox?"));
    assert!(
        pending(&mut fake).is_empty(),
        "a cached idle listing needs consent"
    );
}

/// Why this matters: the activity read's reply opens these questions whenever it lands, so an Enter or a click already
/// on its way could freeze the environment, or stop the agent and close its tabs, before the user saw a question
/// (R-MSEN9, R-DJG9G).
///
/// Specified: the row menu's Suspend and the header's Stop and suspend of a running sandbox session with a tab each
/// open with focus on Cancel. Until a frame showing the question is presented, Enter there cancels and sends nothing,
/// while Tab then Enter, and a click, on the danger answer leave the question open and send nothing. Once it is
/// presented, Enter on that answer sends the request. The raw events matter: the `click` and `keys` helpers present a
/// frame first.
#[gpui::test]
fn an_unpresented_suspend_question_takes_only_cancel(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 1)], false, &host);
    pending(&mut fake);
    for (stop, request) in [
        (false, "/api/hosts/2/suspend"),
        (true, "/api/sessions/a/stop-and-suspend"),
    ] {
        for cancel in [true, false] {
            if stop {
                test_support::click(cx, "session-header-stop");
            } else {
                choose(cx, "session-menu-a", "session-menu-suspend");
            }
            let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
            fake.reply(read, 200, Some(listing(&[session("a")], false)));
            test_support::settle(cx);
            assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
            if cancel {
                cx.simulate_keystrokes("enter");
                assert!(!any_layer(cx), "Cancel needs no presented frame");
                assert!(pending(&mut fake).is_empty());
                continue;
            }
            cx.simulate_keystrokes("tab");
            assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
            cx.simulate_keystrokes("enter");
            assert!(pending(&mut fake).is_empty(), "unseen Enter: {request}");
            assert!(drawn(cx, "prompt-confirm"), "still asking: {request}");
            let confirm = test_support::center(cx, "prompt-confirm");
            cx.simulate_click(confirm, gpui::Modifiers::none());
            assert!(pending(&mut fake).is_empty(), "unseen click: {request}");
            test_support::keys(cx, "enter");
            let (sent, _) = one(&mut fake, Method::Post, request);
            fake.reply(sent, 200, Some(json!({})));
            test_support::settle(cx);
        }
    }
}

/// The usual Stop answers describe the tabs after shell exit. The extra answer also names the environment-wide
/// suspend, and its note explains that only the processes still running can resume.
#[gpui::test]
fn a_tab_only_stop_question_helps_with_the_remaining_tabs(cx: &mut TestAppContext) {
    let ended = bash_session("a").status(json!({"state": "exited", "exit_code": 0}));
    let host = environment_host(Provider::Container, connected());
    let (_fake, cx) = open(cx, &[(ended, 1)], false, &host);
    choose(cx, "session-menu-a", "session-menu-stop");
    assert!(
        texts(cx)
            .iter()
            .any(|text| text.starts_with("Close 1 terminal tab?")
                && text.ends_with("The closed tab stays closed."))
    );
    assert_eq!(
        hover_help(cx, "prompt-confirm").as_deref(),
        Some("Close this session's terminal tab")
    );
    assert_eq!(
        hover_help(cx, "prompt-cancel").as_deref(),
        Some("Leave the terminal tab open")
    );
    assert_eq!(
        hover_help(cx, "prompt-alternative-0").as_deref(),
        Some("Close this session's terminal tab, then suspend the whole container")
    );
}

/// Retry can discover a suspension during the session's activity check. A
/// refusal alone permits Suspend, but the new observation must veto the old
/// click and hold subsequent commands until the host reports a new state.
#[gpui::test]
fn a_suspension_behind_an_ownership_refusal_holds_session_commands(cx: &mut TestAppContext) {
    use super::environment;
    let host = environment_host(Provider::Sandbox, owned_elsewhere(None));
    let (mut fake, cx) = open(cx, &[(idle("a"), 0)], false, &host);
    pending(&mut fake);
    choose(cx, "session-menu-a", "session-menu-suspend");
    let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
    let changing = environment_host(Provider::Sandbox, owned_elsewhere(Some(1)));
    push_host(&mut fake, &changing, cx);
    fake.reply(read, 200, Some(listing(&[idle("a")], false)));
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"));
    cx.update(|_, cx| {
        let env = environment::of_key("a", cx).unwrap();
        assert!(env.frozen());
        assert!(env.changing());
        assert!(environment::held("a", cx));
        assert_eq!(
            environment::lifecycle_refusal(2, cx),
            Some("This sandbox is already suspending. Check its status in Hosts.")
        );
        assert!(!env.resumable());
        environment::resume("a", 2, cx);
    });
    test_support::settle(cx);
    assert!(pending(&mut fake).is_empty());
    push_host(&mut fake, &host, cx);
    cx.update(|_, cx| assert!(!environment::held("a", cx)));
}

/// Both operations use the Resume endpoint, but a stopped container has no
/// processes to continue. A disabled confirmation should explain which one
/// is holding it, even if the host changes while the question is open.
#[gpui::test]
fn a_container_refusal_distinguishes_start_from_resume(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Container, changing(LifecycleDirection::Resuming));
    let (mut fake, cx) = open(cx, &[(idle("a"), 0)], false, &host);
    let reason = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| super::environment::lifecycle_refusal(2, cx))
    };
    assert_eq!(
        reason(cx),
        Some("This container is already resuming. Check its status in Hosts.")
    );
    let starting = environment_host(
        Provider::Container,
        HostStateView::EnvironmentChanging {
            direction: LifecycleDirection::Resuming,
            starting: true,
            requested_at: Some(1),
            observed_at: None,
        },
    );
    push_host(&mut fake, &starting, cx);
    assert_eq!(
        reason(cx),
        Some("This container is already starting. Check its status in Hosts.")
    );
}

/// Consent names an operation, not a toggle against the latest phase: another viewer may suspend the environment while
/// this window reads its activity, and answering Suspend must never turn into Resume (the old
/// `captured_suspend_and_resume_keep_their_endpoint_after_a_phase_change`). Specified: Suspend is chosen while the
/// sandbox is connected; before the read answers, the host is pushed suspended; the read's answer then asks (the host
/// no longer reads connected), with the question's line "Suspend the whole sandbox? Every process in it freezes,
/// including any other sessions, and continues on Resume. Freeze the sandbox; its processes continue on Resume. Only
/// snapshot storage bills while suspended.", and its Suspend sends `POST /api/hosts/2/suspend`, never `/resume`.
#[gpui::test]
fn a_suspend_answered_after_the_phase_changed_still_suspends(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(idle("a"), 0)], false, &host);
    pending(&mut fake);
    choose(cx, "session-menu-a", "session-menu-suspend");
    let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
    push_host(
        &mut fake,
        &environment_host(Provider::Sandbox, suspended_at(0)),
        cx,
    );
    fake.reply(read, 200, Some(listing(&[idle("a")], false)));
    test_support::settle(cx);
    assert_eq!(label_of(cx, "prompt").as_deref(), Some("Suspend sandbox?"));
    assert!(texts(cx).iter().any(|text| text
        == "Suspend the whole sandbox? Every process in it freezes, including any other sessions, and continues on \
            Resume. Freeze the sandbox; its processes continue on Resume. Only snapshot storage bills while \
            suspended."));
    test_support::click(cx, "prompt-confirm");
    one(&mut fake, Method::Post, "/api/hosts/2/suspend");
}

/// R-0762X: "Suspend and Resume are not host-registry changes", so a launch on another host proceeds while one is
/// pending (the old `tensorlake-sandbox-sessions.spec.ts`, "a held sandbox Suspend and a launch on another host proceed
/// side by side"). A provider can take a while to freeze a sandbox, and a Suspend counted as a launch-excluding change
/// would block New or Launch for all of it. A typed folder lets this draft proceed without waiting for the ordinary
/// folder default. The test observes the create while the Suspend reply is still held.
#[gpui::test]
fn a_suspend_in_flight_leaves_new_available(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(
        cx,
        &[(session("b").host(1), 0), (idle("a"), 0)],
        false,
        &host,
    );
    assert_eq!(super::tests::selected(cx).as_deref(), Some("b"));
    pending(&mut fake);
    choose(cx, "session-menu-a", "session-menu-suspend");
    let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
    fake.reply(read, 200, Some(listing(&[idle("a")], false)));
    test_support::settle(cx);
    one(&mut fake, Method::Post, "/api/hosts/2/suspend");
    let suspending = cx.update(|_, cx| {
        crate::session::current_operations(cx).is_some_and(|operations| {
            operations
                .read(cx)
                .any_in_flight(|work| matches!(work, crate::operations::Work::Suspend))
        })
    });
    assert!(suspending, "the premise: the Suspend is in flight");

    assert!(
        cx.update(|_, cx| crate::launcher::entry::new_available(cx)),
        "a pending Suspend holds no launch back"
    );
    assert!(
        !cx.update(|_, cx| crate::hosts::host_change_in_flight(cx)),
        "nothing Launch refuses on is in flight"
    );
    test_support::click(cx, super::NEW_ID);
    assert!(launcher_drawn(cx), "New opened the launcher");
    let draft = crate::launcher::view_tests::shown_draft(cx);
    assert_eq!(
        draft.host,
        Some(1),
        "New is on a different host from the Suspend"
    );
    assert_eq!(draft.target, None, "New is on the existing host");

    edit_draft(cx, |draft| {
        draft.choose_tab(Tab::Command);
        draft.edit_folder("/tmp".into());
        draft.edit_command("true".into());
        draft.choose_command_yolo(false);
    });
    let draft = crate::launcher::view_tests::shown_draft(cx);
    assert_eq!(draft.command.command, "true");
    assert_eq!(
        draft.command.yolo,
        Some(false),
        "the command is ready to launch"
    );
    assert_eq!(draft.folder.value(), "/tmp");
    test_support::click(cx, "launcher-launch");
    cx.run_until_parked();
    let sent = fake.commands();
    let creates: Vec<_> = sent
        .iter()
        .filter(|command| command.method == Method::Post && command.path == "/api/sessions")
        .collect();
    let [create] = creates.as_slice() else {
        panic!("expected one create with Suspend still held: {sent:?}");
    };
    let body = create.body.as_ref().expect("the create carries its draft");
    assert_eq!(
        body["host"], 1,
        "the create runs on the connected local host"
    );
    assert_eq!(body["cwd"], "/tmp");
}

// ---- Stop and suspend ----------------------------------------------------------------------------------------------

/// A working program is safe to discount only for the session Stop will end, and only with a fresh
/// status. Skipping tab confirmation cannot authorize freezing a host whose activity is uncertain.
#[gpui::test]
fn stop_and_suspend_still_asks_about_uncertain_activity(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], true, &host);
    pending(&mut fake);
    for answer in [
        listing(&[session("a").stale()], false),
        listing(&[session("a").status(json!({"state":"unknown"}))], false),
        listing(&[session("a")], true),
        listing(&[session("a"), idle("b").stale()], false),
    ] {
        choose(cx, "session-menu-a", "session-menu-stop-and-suspend");
        let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
        fake.reply(read, 200, Some(answer));
        test_support::settle(cx);
        assert_eq!(
            label_of(cx, "prompt").as_deref(),
            Some("Stop and suspend sandbox?")
        );
        assert!(pending(&mut fake).is_empty());
        test_support::click(cx, "prompt-cancel");
    }
}

/// When the shell has exited, the row's Stop and suspend describes closing its tabs and freezing the environment.
/// The confirmation keeps the ended-program guard even though it never asks to stop the shell.
#[gpui::test]
fn stop_and_suspend_from_the_menu_describes_only_the_remaining_tabs(cx: &mut TestAppContext) {
    let ended = bash_session("a").status(json!({"state": "exited", "exit_code": 0}));
    let host = environment_host(Provider::Container, connected());
    let (mut fake, cx) = open(cx, &[(ended.clone(), 1)], false, &host);
    pending(&mut fake);
    test_support::click(cx, "session-menu-a");
    let action = "session-menu-stop-and-suspend";
    assert!(
        texts(cx).iter().any(|text| text
            == "Close this session's terminal tab, then suspend the whole container. Other sessions freeze until Resume.")
    );
    let help = "Close this session's terminal tab, then suspend the whole container";
    assert_eq!(
        hover_help(cx, action).as_deref(),
        Some(format!("{help}. Other sessions freeze until Resume.\n\n{STOP_WARNINGS}").as_str())
    );
    test_support::click(cx, action);
    let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
    fake.reply(read, 200, Some(listing(&[ended], false)));
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "prompt").as_deref(),
        Some("Stop and suspend container?")
    );
    assert!(texts(cx).iter().any(|text| {
        text.starts_with("Close 1 terminal tab, then suspend the whole container?")
            && text.contains("The closed tab stays closed.")
    }));
    assert_eq!(hover_help(cx, "prompt-confirm").as_deref(), Some(help));
    assert_eq!(
        hover_help(cx, "prompt-cancel").as_deref(),
        Some("Leave the terminal tab open and keep the container running")
    );
    assert!(pending(&mut fake).is_empty(), "nothing before an answer");
    test_support::click(cx, "prompt-confirm");
    let (_, body) = one(&mut fake, Method::Post, "/api/sessions/a/stop-and-suspend");
    assert_eq!(
        body,
        json!({"refuse_if_tabs_open": false, "refuse_if_agent_running": true, "refuse_if_working": true})
    );
}

/// R-T55JR: a destructive question names what it will stop and omits terminal tabs the session does not have. A
/// running session in its own environment with no open tabs used to be told, in every Stop and suspend wording, that
/// its tabs would close, although plain Stop's question words that case "Stop the shell?" (the trailing review's "Stop
/// and suspend promises closing absent tabs"). For a running shell with no tabs, the action description, the
/// question and its answers promise to stop the shell without promising to close any tabs. The confirmed request
/// still guards against a tab opening meanwhile (`refuse_if_tabs_open: true`). With one open tab the same row's words
/// still name the tabs. The selected shell alone needs confirmation.
#[gpui::test]
fn stop_and_suspend_of_a_running_session_without_tabs_mentions_no_tabs(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(bash_session("a"), 0)], false, &host);
    pending(&mut fake);
    test_support::click(cx, "session-menu-a");
    let action = "session-menu-stop-and-suspend";
    assert!(
        texts(cx)
            .iter()
            .any(|text| text == "Stop this session's shell, then suspend the whole sandbox. Other sessions freeze until Resume."),
        "the menu description names the shell and no tabs"
    );
    let help = "Stop this session's shell, then suspend the whole sandbox";
    assert_eq!(
        hover_help(cx, action).as_deref(),
        Some(format!("{help}. Other sessions freeze until Resume.\n\n{STOP_WARNINGS}").as_str())
    );
    test_support::click(cx, action);
    let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
    fake.reply(read, 200, Some(listing(&[bash_session("a")], false)));
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "prompt").as_deref(),
        Some("Stop and suspend sandbox?")
    );
    assert!(
        texts(cx).iter().any(|text| text.starts_with(
            "Stop this session's shell, then suspend the whole sandbox? Every other process freezes and continues \
             on Resume. The stopped shell does not continue."
        )),
        "the question names no tabs"
    );
    assert!(
        !texts(cx).iter().any(|text| text.contains("terminal tab")),
        "no shown text mentions a terminal tab: {:?}",
        texts(cx)
    );
    assert_eq!(hover_help(cx, "prompt-confirm").as_deref(), Some(help));
    assert_eq!(
        hover_help(cx, "prompt-cancel").as_deref(),
        Some("Keep the shell and sandbox running")
    );
    test_support::click(cx, "prompt-confirm");
    let (_, body) = one(&mut fake, Method::Post, "/api/sessions/a/stop-and-suspend");
    assert_eq!(
        body,
        json!({"refuse_if_tabs_open": true, "refuse_if_agent_running": false, "refuse_if_working": false}),
        "the request still refuses if a tab opened after the click"
    );
}

/// The counterpart of `stop_and_suspend_of_a_running_session_without_tabs_mentions_no_tabs`: a running session with an
/// open tab still hears that its tabs close, in the menu and in the question, so dropping tab wording stays limited to
/// rows that list none.
#[gpui::test]
fn stop_and_suspend_of_a_running_session_with_a_tab_names_its_tabs(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(bash_session("a"), 1)], false, &host);
    pending(&mut fake);
    test_support::click(cx, "session-menu-a");
    let action = "session-menu-stop-and-suspend";
    assert!(
        texts(cx).iter().any(|text| text
            == "Stop this session's shell and close its terminal tab, then suspend the whole sandbox. Other sessions freeze until Resume.")
    );
    let help =
        "Stop this session's shell and close its terminal tab, then suspend the whole sandbox";
    assert_eq!(
        hover_help(cx, action).as_deref(),
        Some(format!("{help}. Other sessions freeze until Resume.\n\n{STOP_WARNINGS}").as_str())
    );
    test_support::click(cx, action);
    let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
    fake.reply(read, 200, Some(listing(&[bash_session("a")], false)));
    test_support::settle(cx);
    assert!(texts(cx).iter().any(|text| text.starts_with(
        "Stop this session's shell and close 1 terminal tab, then suspend the whole sandbox? Every other process \
         freezes and continues on Resume. The stopped shell and closed tab do not continue."
    )));
    assert_eq!(
        hover_help(cx, "prompt-cancel").as_deref(),
        Some("Keep the shell, its terminal tab, and sandbox running")
    );
    assert!(pending(&mut fake).is_empty(), "nothing before an answer");
}

/// Stop and suspend uses the shown ended agent and tab count if a listing arrives before its click. The activity
/// read can ask a broader question, but a quiet environment sends exactly the guarded Stop and suspend.
#[gpui::test]
fn stop_and_suspend_keeps_its_verb_and_guards_across_a_push(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Container, connected());
    let (mut fake, cx) = open(cx, &[(super::menu_tests::ended("a"), 0)], true, &host);
    pending(&mut fake);
    test_support::click(cx, "session-menu-a");
    assert_eq!(
        hover_help(cx, "session-menu-stop-and-suspend").as_deref(),
        Some(format!(
            "Finish stopping this session, then suspend the whole container. Other sessions freeze until Resume.\n\n{STOP_WARNINGS}"
        ).as_str()),
        "the ended row lists no tabs"
    );
    test_support::show_next_frame(cx);
    let at = test_support::center(cx, "session-menu-stop-and-suspend");
    let idle = session("a").status(json!({"state": "idle"}));
    let mut change = super::tests::change(super::tests::listing_meta(&["a"], 1, false), &[], &[]);
    change.upsert.push(super::menu_tests::entry(&idle, 1));
    let change = farhelm_helm_client::collections::decode_changes(change).unwrap();
    cx.update(|window, cx| {
        let store = crate::session::current_store(cx).unwrap();
        let shown = store.read(cx).collections().get::<SessionRow>("a").unwrap();
        assert!(shown.info.status.has_ended() && shown.info.tabs.is_empty());
        store.update(cx, |store, cx| store.apply(&change, cx));
        let row = store.read(cx).collections().get::<SessionRow>("a").unwrap();
        assert!(!row.info.status.has_ended() && row.info.tabs.len() == 1);
        test_support::click_before_redraw(at, window, cx);
    });
    let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
    fake.reply(read, 200, Some(listing(&[idle], false)));
    test_support::settle(cx);
    let (_, body) = one(&mut fake, Method::Post, "/api/sessions/a/stop-and-suspend");
    assert_eq!(
        body,
        json!({"refuse_if_tabs_open": true, "refuse_if_agent_running": true, "refuse_if_working": false})
    );
}

/// R-JNWNQ and R-HXPNJ. With confirmations skipped and a running shell listed with no tabs, another working
/// session in the host's fresh listing still requires a question. It names the shell, mentions no terminal tabs
/// (R-T55JR: the row the click saw had none), and says the other processes freeze. A push meanwhile giving it a tab
/// and an ended shell changes nothing. The answer sends exactly `POST
/// /api/sessions/a/stop-and-suspend` with `{refuse_if_tabs_open: true, refuse_if_agent_running: false}` and no separate
/// Suspend; the helm's 409 shows on a's row as "Stop: <its words>", and the same line below the open session's header.
#[gpui::test]
fn stop_and_suspend_asks_after_its_read_and_sends_the_clicked_guards(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(bash_session("a"), 0)], true, &host);
    pending(&mut fake);
    choose(cx, "session-menu-a", "session-menu-stop-and-suspend");
    let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
    super::menu_tests::push(
        &mut fake,
        &["a"],
        &[(
            bash_session("a").status(json!({"state": "exited", "exit_code": 0})),
            1,
        )],
        cx,
    );
    fake.reply(
        read,
        200,
        Some(listing(&[bash_session("a"), bash_session("b")], false)),
    );
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "prompt").as_deref(),
        Some("Stop and suspend sandbox?")
    );
    assert!(texts(cx).iter().any(|text| text.starts_with(
        "Stop this session's shell, then suspend the whole sandbox? Every other process freezes and continues on \
         Resume. The stopped shell does not continue."
    )), "the question names the shell and the processes that can resume, and no tabs the click did not see");
    assert!(pending(&mut fake).is_empty(), "nothing before the answer");
    test_support::click(cx, "prompt-confirm");
    let (id, body) = one(&mut fake, Method::Post, "/api/sessions/a/stop-and-suspend");
    assert_eq!(
        body,
        json!({"refuse_if_tabs_open": true, "refuse_if_agent_running": false, "refuse_if_working": false})
    );
    fake.reply(id, 409, Some(json!("this session has terminal tabs open")));
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some("Stop: this session has terminal tabs open")
    );
    assert_eq!(
        label_of(cx, "session-header-outcome-a").as_deref(),
        Some("Stop: this session has terminal tabs open"),
        "the open session's header shows the same refusal"
    );
}

/// A later activity read decides whether to ask before suspension. It cannot authorize stopping a run that
/// started after the Stop and suspend click, even if both runs failed the same way.
#[gpui::test]
fn stop_and_suspend_keeps_the_failed_run_across_the_activity_read(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let run = "ab".repeat(16);
    let (mut fake, cx) = open(cx, &[(session("a").failed_direct(&run), 0)], true, &host);
    pending(&mut fake);
    choose(cx, "session-menu-a", "session-menu-stop-and-suspend");
    let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
    let next = session("a").failed_direct(&"cd".repeat(16));
    super::menu_tests::push(&mut fake, &["a"], &[(next.clone(), 0)], cx);
    fake.reply(read, 200, Some(listing(&[next], false)));
    test_support::settle(cx);
    let (_, body) = one(&mut fake, Method::Post, "/api/sessions/a/stop-and-suspend");
    assert_eq!(
        body,
        json!({"refuse_if_tabs_open": true, "refuse_if_agent_running": false, "refuse_if_working": false, "failed_run": run})
    );
}

/// The helm's wording is deliberately noncommittal about whether the work still runs. Keep the fixture long enough to
/// exercise line wrapping in the sidebar and the menu as well as the selected session.
pub(crate) const STOP_AND_SUSPEND_NOTICE: &str = "Stop and suspend did not finish within 20 seconds and may or may not still be running. \
     The environment suspends only if Stop finishes cleanly. Check the session list for the result.";

/// Send Stop and suspend for session a on host 2 to isolate reply handling. Separate tests drive the buttons
/// and questions that lead to this request.
pub(crate) fn send_stop_and_suspend(fake: &mut FakeHelm, cx: &mut VisualTestContext) -> u64 {
    cx.update(|_, cx| {
        super::environment::stop_and_suspend("a", 2, Default::default(), cx).unwrap();
    });
    test_support::settle(cx);
    one(fake, Method::Post, "/api/sessions/a/stop-and-suspend").0
}

/// Pin the stored outcome separately from what's drawn. A hidden notice could otherwise reappear on Resume.
fn stop_and_suspend_line(cx: &mut VisualTestContext) -> Option<crate::operations::Failure> {
    cx.update(|_, cx| super::outcome::current_line("a", cx))
}

/// The same status can mean a timed-out Suspend or the helm's reply bound. Only the former, and a
/// Stop that left cleanup unfinished, offer recovery. Each button checks activity anew, including
/// the clicked session, and sends Suspend alone even with session confirmations skipped. The question it opens is
/// centered, unlike the menu's and header's, and also starts on Cancel and ignores a click before it is presented.
#[gpui::test]
fn both_post_stop_markers_offer_only_checked_suspend(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], true, &host);
    pending(&mut fake);
    for (marker, status, control) in [
        (
            HelmMarker::StopAndSuspendSuspendFailed,
            504,
            "session-recover-suspend-a",
        ),
        (
            HelmMarker::StopAndSuspendCleanupIncomplete,
            409,
            "session-header-recover-suspend-a",
        ),
    ] {
        let id = send_stop_and_suspend(&mut fake, cx);
        fake.reply_marked(
            id,
            status,
            vec![marker],
            Some(json!("The sandbox may still bill.")),
        );
        test_support::settle(cx);
        assert_eq!(
            stop_and_suspend_line(cx).unwrap().tone,
            crate::operations::Tone::RecoverSuspend { host: 2 }
        );
        for surface in ["session", "session-header"] {
            assert_eq!(
                label_of(cx, &format!("{surface}-outcome-a")).as_deref(),
                Some("The sandbox may still bill.")
            );
            assert_eq!(
                label_of(cx, &format!("{surface}-recover-suspend-a")).as_deref(),
                Some("Suspend")
            );
        }
        test_support::click(cx, control);
        let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
        fake.reply(read, 200, Some(listing(&[session("a")], false)));
        test_support::settle(cx);
        assert_eq!(label_of(cx, "prompt").as_deref(), Some("Suspend sandbox?"));
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
        let confirm = test_support::center(cx, "prompt-confirm");
        cx.simulate_click(confirm, gpui::Modifiers::none());
        assert!(pending(&mut fake).is_empty());
        test_support::click(cx, "prompt-confirm");
        let (id, _) = one(&mut fake, Method::Post, "/api/hosts/2/suspend");
        assert!(stop_and_suspend_line(cx).is_none());
        fake.reply(id, 200, None);
        test_support::settle(cx);
    }
}

/// A refused recovery must keep the original warning and remedy. The next press in the same question can suspend
/// the host but must never repeat Stop. A complete removal or a channel reset still retires the question.
#[gpui::test]
fn a_refused_recovery_keeps_the_suspend_offer(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    for end in ["remove", "reset", "retry"] {
        let mut app = cx.new_app();
        let (mut fake, cx) = open(&mut app, &[(session("a"), 0)], false, &host);
        pending(&mut fake);
        let id = send_stop_and_suspend(&mut fake, cx);
        fake.reply_marked(
            id,
            409,
            vec![HelmMarker::StopAndSuspendCleanupIncomplete],
            Some(json!("Cleanup incomplete.")),
        );
        test_support::settle(cx);
        test_support::click(cx, "session-recover-suspend-a");
        let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
        fake.reply(read, 200, Some(listing(&[session("a")], false)));
        test_support::settle(cx);
        assert_eq!(label_of(cx, "prompt").as_deref(), Some("Suspend sandbox?"));
        refuse_centered_answer(&mut fake, cx, "a", "prompt-confirm", "Suspend");
        assert_eq!(
            label_of(cx, "session-outcome-a").as_deref(),
            Some(
                "Cleanup incomplete. · Suspend: not started, another operation was in progress. Try again."
            )
        );
        assert!(drawn(cx, "session-recover-suspend-a"));
        match end {
            "remove" => fake.push(change(
                super::tests::listing_meta(&[], 0, false),
                &[],
                &["a"],
            )),
            "reset" => fake.break_channel(),
            "retry" => retry_centered_answer(
                &mut fake,
                cx,
                "a",
                "prompt-confirm",
                "/api/hosts/2/suspend",
                Value::Null,
            ),
            _ => unreachable!(),
        }
        test_support::settle(cx);
        assert!(!drawn(cx, "prompt"), "{end}");
    }
}

/// A host change started elsewhere can hold recovery even with no session request outstanding.
/// The help names that phase so the user knows what they are waiting for.
#[gpui::test]
fn suspend_recovery_explains_a_host_transition(cx: &mut TestAppContext) {
    let mut host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], false, &host);
    pending(&mut fake);
    let id = send_stop_and_suspend(&mut fake, cx);
    fake.reply_marked(
        id,
        409,
        vec![HelmMarker::StopAndSuspendCleanupIncomplete],
        Some(json!("Cleanup incomplete.")),
    );
    test_support::settle(cx);
    assert!(drawn(cx, "session-recover-suspend-a"));
    host.state = changing(LifecycleDirection::Suspending);
    push_host(&mut fake, &host, cx);
    for button in [
        "session-recover-suspend-a",
        "session-header-recover-suspend-a",
    ] {
        assert_eq!(hover_help(cx, button).as_deref(), Some("Suspending…"));
        test_support::click(cx, button);
    }
    assert!(pending(&mut fake).is_empty());
}

/// Why this matters: the question looks at its host, not at the session's own work, so a drag released while it is open
/// can leave the session busy when it is confirmed. The question then closed as if the sandbox were suspended
/// (R-08Z5Q).
///
/// With other work on the session at the answer, the anchored question closes, Confirm sends nothing and the
/// row says Suspend was not started.
#[gpui::test]
fn a_suspend_confirmed_on_a_busy_session_says_it_was_not_started(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], false, &host);
    pending(&mut fake);
    choose(cx, "session-menu-a", "session-menu-suspend");
    let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
    fake.reply(read, 200, Some(listing(&[session("a")], false)));
    test_support::settle(cx);
    assert!(drawn(cx, "prompt"), "the premise: Suspend asks");
    cx.update(|_, cx| super::bulk::hold("a", crate::operations::Work::Rename, cx))
        .expect("the premise: a was free");
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    assert!(!any_layer(cx), "the question closed");
    assert!(pending(&mut fake).is_empty(), "nothing was sent");
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some("Suspend: not started, another operation was in progress. Try again.")
    );
}

/// A launch on the same host must not be frozen by the new recovery control. Both entry points
/// explain the wait and refuse even the activity read while the create is outstanding.
#[gpui::test]
fn a_pending_launch_holds_suspend_recovery(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], true, &host);
    pending(&mut fake);
    let id = send_stop_and_suspend(&mut fake, cx);
    fake.reply_marked(
        id,
        409,
        vec![HelmMarker::StopAndSuspendCleanupIncomplete],
        Some(json!("Cleanup incomplete.")),
    );
    test_support::settle(cx);
    assert!(drawn(cx, "session-recover-suspend-a"));
    let create = crate::launcher::launch_tests::launch_to(&mut fake, cx, host.id);
    assert_eq!(create.body.unwrap()["host"], host.id);
    for button in [
        "session-recover-suspend-a",
        "session-header-recover-suspend-a",
    ] {
        assert_eq!(
            hover_help(cx, button).as_deref(),
            Some("A session is still starting on this host. Try again once it finishes.")
        );
        test_support::click(cx, button);
    }
    let commands = fake.commands();
    assert!(
        commands
            .iter()
            .all(|command| !is_environment(&command.path))
    );
    fake.reply(create.id, 409, Some(json!("The host refused the launch")));
    for command in commands {
        fake.reply(command.id, 200, None);
    }
}

/// Why this matters: Suspend waits for this window's own launch to the same host (R-ETMN8). The question disables its
/// answer while such a launch runs, and the send checks once more. That last check used to drop the answered action
/// without a word (R-08Z5Q). No press can reach it in a test, since the question refuses even a stale click, so this
/// sends the answer itself.
///
/// With a launch to the sandbox under way, an answered Stop and suspend sends nothing. Both the caller and the
/// row get the explanation that a session is still starting there.
#[gpui::test]
fn an_answered_stop_and_suspend_that_meets_a_launch_says_why_it_waits(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], false, &host);
    pending(&mut fake);
    crate::launcher::launch_tests::launch_to(&mut fake, cx, host.id);
    let reason = cx.update(|_, cx| {
        super::environment::stop_and_suspend("a", 2, SessionStopRequest::default(), cx)
            .expect_err("the launch still holds the host")
    });
    assert!(
        reason.contains("A session is still starting on this host."),
        "{reason}"
    );
    test_support::settle(cx);
    assert!(
        fake.commands()
            .iter()
            .all(|command| !is_environment(&command.path))
    );
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some(
            "Stop and suspend: A session is still starting on this host. Try again once it finishes."
        )
    );
}

/// Why this matters: a question never opens over what the user turned to (R-V4P1S), but dropping the press without a
/// word left them thinking the sandbox was suspended (R-97RYH).
///
/// Specified for Suspend and Stop and suspend from the row's menu, with a key press while the check runs: the answer
/// opens nothing and sends nothing, and the row asks for the same action again. A rename in flight then doesn't keep
/// the line away.
#[gpui::test]
fn a_menus_suspend_that_could_not_ask_says_so(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 1)], false, &host);
    pending(&mut fake);
    for (item, line) in [
        (
            "session-menu-suspend",
            "Suspend: Session check finished in the background. Choose Suspend again to confirm.",
        ),
        (
            "session-menu-stop-and-suspend",
            "Stop and suspend: Session check finished in the background. Choose Stop and suspend again to confirm.",
        ),
    ] {
        choose(cx, "session-menu-a", item);
        let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
        test_support::keys(cx, "shift-tab");
        cx.update(|_, cx| super::bulk::hold("a", crate::operations::Work::Rename, cx))
            .expect("the premise: a's key is free during the check");
        fake.reply(read, 200, Some(listing(&[session("a")], false)));
        test_support::settle(cx);
        assert!(!any_layer(cx), "{item}: no question");
        assert!(pending(&mut fake).is_empty(), "{item}: nothing was sent");
        assert_eq!(label_of(cx, "session-outcome-a").as_deref(), Some(line));
        cx.update(|_, cx| super::bulk::release("a", cx));
        test_support::settle(cx);
        assert_eq!(label_of(cx, "session-outcome-a").as_deref(), Some(line));
    }
}

/// Why this matters: "choose Suspend again" is advice nobody can follow once the container is being deleted, another
/// window has suspended it, or it has stopped.
///
/// Specified, with a key press while the check runs, so that no question can open: if the container started being
/// deleted meanwhile, the row gives that reason. If it was suspended or stopped meanwhile, the row says nothing.
#[gpui::test]
fn a_suspend_that_could_not_ask_gives_no_advice_that_cannot_work(cx: &mut TestAppContext) {
    let mut host = environment_host(Provider::Container, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], false, &host);
    pending(&mut fake);
    let stopped = HostStateView::Stopped { start_failed: None };
    for (state, says_deleting) in [
        (deleting(None), true),
        (suspended_at(0), false),
        (stopped, false),
    ] {
        host.state = connected();
        push_host(&mut fake, &host, cx);
        choose(cx, "session-menu-a", "session-menu-suspend");
        let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
        test_support::keys(cx, "shift-tab");
        cx.update(|_, cx| {
            let operations = crate::session::current_operations(cx).unwrap();
            operations.update(cx, |operations, cx| {
                operations.forget(&crate::operations::OpKey::session("a"), cx)
            });
        });
        host.state = state;
        push_host(&mut fake, &host, cx);
        fake.reply(read, 200, Some(listing(&[session("a")], false)));
        test_support::settle(cx);
        assert!(!any_layer(cx), "no question");
        assert!(pending(&mut fake).is_empty(), "nothing was sent");
        let reason = cx.update(|_, cx| super::environment::deleting_reason("a", cx));
        assert_eq!(reason.is_some(), says_deleting, "the premise");
        assert_eq!(
            label_of(cx, "session-outcome-a"),
            reason.map(|reason| format!("Suspend: {reason}"))
        );
    }
}

/// Why this matters: a launch that starts during the check rules the Suspend out (R-ETMN8), and "choose it again" would
/// be the wrong advice while it runs.
///
/// Specified: with a launch to the sandbox started while the check runs, the answer opens nothing and sends no Suspend,
/// and the row says a session is still starting there.
#[gpui::test]
fn a_suspend_whose_check_met_a_launch_says_so(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], false, &host);
    pending(&mut fake);
    choose(cx, "session-menu-a", "session-menu-suspend");
    let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
    crate::launcher::launch_tests::launch_to(&mut fake, cx, host.id);
    fake.reply(read, 200, Some(listing(&[session("a")], false)));
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"));
    assert!(
        fake.commands()
            .iter()
            .all(|command| !is_environment(&command.path))
    );
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some("Suspend: A session is still starting on this host. Try again once it finishes.")
    );
}

/// Why this matters: the line left after a Stop is the only place that says the sandbox may still bill, and its button
/// is the way to finish. Saying that the button's question didn't open must not replace either (R-CCZG5).
///
/// Specified: moving on while the recovery button's check runs opens nothing and sends nothing. The line keeps the
/// helm's words, followed by the request to choose Suspend again, and keeps its button.
#[gpui::test]
fn a_recovery_suspend_that_could_not_ask_keeps_its_line_and_button(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], false, &host);
    pending(&mut fake);
    let id = send_stop_and_suspend(&mut fake, cx);
    fake.reply_marked(
        id,
        409,
        vec![HelmMarker::StopAndSuspendCleanupIncomplete],
        Some(json!("The sandbox may still bill.")),
    );
    test_support::settle(cx);
    test_support::click(cx, "session-recover-suspend-a");
    let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
    test_support::keys(cx, "shift-tab");
    fake.reply(read, 200, Some(listing(&[session("a")], false)));
    test_support::settle(cx);
    assert!(!any_layer(cx), "no question");
    assert!(pending(&mut fake).is_empty(), "nothing was sent");
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some(
            "The sandbox may still bill. · Suspend: Session check finished in the background. Choose Suspend again \
             to confirm."
        )
    );
    assert_eq!(
        label_of(cx, "session-recover-suspend-a").as_deref(),
        Some("Suspend")
    );
}

/// Recovery becomes obsolete even if the session is outside the current query. A later Resume
/// must never revive the failure after the host settled.
#[gpui::test]
fn suspension_retires_filtered_sessions_recovery(cx: &mut TestAppContext) {
    let mut host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], false, &host);
    pending(&mut fake);
    let id = send_stop_and_suspend(&mut fake, cx);
    fake.reply_marked(
        id,
        409,
        vec![HelmMarker::StopAndSuspendCleanupIncomplete],
        Some(json!("Cleanup incomplete.")),
    );
    test_support::settle(cx);
    assert!(drawn(cx, "session-recover-suspend-a"));
    fake.push(super::tests::change(
        super::tests::listing_meta(&[], 1, false),
        &[],
        &["a"],
    ));
    test_support::settle(cx);
    assert!(!drawn(cx, "session-row-a"));
    assert!(stop_and_suspend_line(cx).is_some());
    host.state = suspended_at(0);
    push_host(&mut fake, &host, cx);
    assert!(stop_and_suspend_line(cx).is_none());
}

/// A deadline arriving while the host is still connected must explain the unknown outcome on each surface. The
/// host's pushed suspension retires the record, including when the user subsequently resumes from Hosts.
#[gpui::test]
fn a_marked_stop_and_suspend_timeout_shows_until_the_host_suspends(cx: &mut TestAppContext) {
    let mut host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(bash_session("a"), 0)], true, &host);
    pending(&mut fake);
    let id = send_stop_and_suspend(&mut fake, cx);
    cx.update(|_, cx| {
        let environment = super::environment::of_key("a", cx).expect("the session has its host");
        assert!(matches!(
            environment.host.state,
            HostStateView::Connected { .. }
        ));
    });
    fake.reply_marked(
        id,
        504,
        vec![HelmMarker::StopAndSuspendReplyBound],
        Some(json!(STOP_AND_SUSPEND_NOTICE)),
    );
    test_support::settle(cx);
    assert_eq!(
        stop_and_suspend_line(cx).unwrap().tone,
        crate::operations::Tone::Notice { host: 2 }
    );
    assert!(!drawn(cx, "session-recover-suspend-a"));
    assert!(!drawn(cx, "session-header-recover-suspend-a"));
    for id in ["session-outcome-a", "session-header-outcome-a"] {
        assert_eq!(label_of(cx, id).as_deref(), Some(STOP_AND_SUSPEND_NOTICE));
    }
    test_support::click(cx, "session-menu-a");
    assert_eq!(
        label_of(cx, "session-menu-outcome-a").as_deref(),
        Some(STOP_AND_SUSPEND_NOTICE)
    );
    test_support::keys(cx, "escape");
    host.state = suspended_at(0);
    push_host(&mut fake, &host, cx);
    assert!(
        stop_and_suspend_line(cx).is_none(),
        "suspension clears the record"
    );

    test_support::click(cx, "hosts-panel-toggle");
    test_support::click(cx, "host-resume-2");
    let (id, _) = one(&mut fake, Method::Post, "/api/hosts/2/resume");
    fake.reply(id, 200, None);
    host.state = connected();
    push_host(&mut fake, &host, cx);
    assert!(
        stop_and_suspend_line(cx).is_none(),
        "a host action cannot reveal an old notice"
    );
}

/// The host push can beat the deadline reply. A notice is already obsolete in either settling phase, so none may
/// survive on a settled host. This pins that outcome, not the mechanism: the reply's own check and the session list's
/// clearing of settled notices each prevent it, so the test passes with either alone.
#[gpui::test]
fn a_marked_reply_does_not_create_a_notice_on_a_settled_host(cx: &mut TestAppContext) {
    let mut host = environment_host(Provider::Container, connected());
    let (mut fake, cx) = open(cx, &[(bash_session("a"), 0)], true, &host);
    pending(&mut fake);
    for phase in [suspended_at(0), deleting(None)] {
        host.state = connected();
        push_host(&mut fake, &host, cx);
        let id = send_stop_and_suspend(&mut fake, cx);
        host.state = phase;
        push_host(&mut fake, &host, cx);
        fake.reply_marked(
            id,
            504,
            vec![HelmMarker::StopAndSuspendReplyBound],
            Some(json!(STOP_AND_SUSPEND_NOTICE)),
        );
        test_support::settle(cx);
        assert!(stop_and_suspend_line(cx).is_none(), "{:?}", host.state);
    }
}

/// The deletion push clears the stored line even while the host is still listed. Starting a new session action
/// clears it earlier, at admission, so an unanswered request cannot leave the old outcome on screen.
#[gpui::test]
fn deletion_and_the_next_session_action_clear_stop_and_suspend_notices(cx: &mut TestAppContext) {
    let mut host = environment_host(Provider::Container, connected());
    let (mut fake, cx) = open(cx, &[(bash_session("a"), 0)], true, &host);
    pending(&mut fake);
    let id = send_stop_and_suspend(&mut fake, cx);
    fake.reply_marked(
        id,
        504,
        vec![HelmMarker::StopAndSuspendReplyBound],
        Some(json!(STOP_AND_SUSPEND_NOTICE)),
    );
    test_support::settle(cx);
    assert!(
        stop_and_suspend_line(cx).is_some(),
        "premise: the first notice is stored"
    );

    let id = send_stop_and_suspend(&mut fake, cx);
    assert!(
        stop_and_suspend_line(cx).is_none(),
        "a new action has its own outcome"
    );
    fake.reply_marked(
        id,
        504,
        vec![HelmMarker::StopAndSuspendReplyBound],
        Some(json!(STOP_AND_SUSPEND_NOTICE)),
    );
    test_support::settle(cx);
    assert!(
        stop_and_suspend_line(cx).is_some(),
        "premise: the new notice is stored"
    );
    host.state = deleting(None);
    push_host(&mut fake, &host, cx);
    assert!(
        stop_and_suspend_line(cx).is_none(),
        "deleting clears the record"
    );
}

/// A supervisor timeout also answers 504. Its words cannot make it a notice, even if they resemble the helm's copy.
#[gpui::test]
fn an_unmarked_stop_and_suspend_timeout_is_a_stop_failure(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(bash_session("a"), 0)], true, &host);
    pending(&mut fake);
    let id = send_stop_and_suspend(&mut fake, cx);
    fake.reply(id, 504, Some(json!(STOP_AND_SUSPEND_NOTICE)));
    test_support::settle(cx);
    assert_eq!(
        stop_and_suspend_line(cx).unwrap().tone,
        crate::operations::Tone::Danger
    );
    let expected = format!("Stop: {STOP_AND_SUSPEND_NOTICE}");
    assert!(!drawn(cx, "session-recover-suspend-a"));
    assert!(!drawn(cx, "session-header-recover-suspend-a"));
    for id in ["session-outcome-a", "session-header-outcome-a"] {
        assert_eq!(label_of(cx, id).as_deref(), Some(expected.as_str()));
    }
    test_support::click(cx, "session-menu-a");
    assert_eq!(
        label_of(cx, "session-menu-outcome-a").as_deref(),
        Some(expected.as_str())
    );
}

/// A container keeps plain Stop. Its tab question offers the alternative that also suspends
/// the machine, with the same guards as plain Stop.
#[gpui::test]
fn an_environment_sessions_stop_question_offers_stop_and_suspend(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Container, connected());
    let (mut fake, cx) = open(cx, &[(bash_session("a"), 1)], false, &host);
    pending(&mut fake);
    choose(cx, "session-menu-a", "session-menu-stop");
    assert!(texts(cx).iter().any(|text| text
        == "Stop the shell and close 1 terminal tab? The container keeps running until you suspend or delete it. \
            Suspending freezes its processes; its memory stays in use on its host. Stop and suspend pauses the remaining processes until you resume. The stopped shell and \
            closed tab do not continue."));
    assert_eq!(
        label_of(cx, "prompt-alternative-0").as_deref(),
        Some("Stop and suspend")
    );
    test_support::click(cx, "prompt-alternative-0");
    let (_, body) = one(&mut fake, Method::Post, "/api/sessions/a/stop-and-suspend");
    assert_eq!(
        body,
        json!({"refuse_if_tabs_open": false, "refuse_if_agent_running": false, "refuse_if_working": false})
    );
}

/// A launch can target the same machine that runs a session about to stop. Keep ordinary Stop available while
/// withholding the extra answer that would freeze the launch's host.
#[gpui::test]
fn a_launch_holds_its_hosts_stop_and_suspend_answer(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Container, connected());
    let (mut fake, cx) = open(cx, &[(bash_session("a"), 1)], false, &host);
    pending(&mut fake);
    let create = crate::launcher::launch_tests::launch_to(&mut fake, cx, host.id);
    assert_eq!(
        create.body.unwrap()["host"],
        host.id,
        "the create targets this session's host"
    );
    choose(cx, "session-menu-a", "session-menu-stop");
    assert_eq!(
        hover_help(cx, "prompt-alternative-0").as_deref(),
        Some("A session is still starting on this host. Try again once it finishes.")
    );
    assert_eq!(
        label_of(cx, "prompt-alternative-0").as_deref(),
        Some(
            "Stop and suspend: a session is still starting on this host. Try again once it finishes."
        ),
        "a screen reader hears the reason"
    );
    test_support::click(cx, "prompt-alternative-0");
    assert_eq!(
        label_of(cx, "prompt-confirm").as_deref(),
        Some("Confirm stop")
    );
    // The create is still first in the fake's reply queue. Set aside any unrelated requests until it answers.
    let before_stop = fake.commands();
    assert!(
        before_stop
            .iter()
            .all(|command| !is_environment(&command.path)),
        "the disabled answer sent nothing"
    );
    test_support::click(cx, "prompt-confirm");
    let after_stop = fake.commands();
    assert_eq!(
        after_stop
            .iter()
            .filter(|command| is_environment(&command.path))
            .map(|command| (command.method, command.path.as_str()))
            .collect::<Vec<_>>(),
        [(Method::Post, "/api/sessions/a/stop")],
    );
    fake.reply(create.id, 409, Some(json!("The host refused the launch")));
    for command in before_stop.into_iter().chain(after_stop) {
        fake.reply(command.id, 200, None);
    }
    test_support::settle(cx);
}

// ---- Pending and refused --------------------------------------------------------------------------------------------

/// The helm answers Resume within 20 seconds and a Tensorlake Resume routinely takes longer, so the 504 that says it
/// carries on is routine: shown as a failure, it would tell the user to try again while the resume is under way.
/// Specified: Resume from a suspended sandbox's menu sends `POST /api/hosts/2/resume` at once, reading nothing; the row
/// shows "Resuming…"; the helm's 504 leaves no line on the row, and with the host pushed resuming the row still says
/// "Resuming…"; once the host is connected it says nothing more; a later Resume refused with a 409 shows on the row as
/// "Resume: <its words>".
#[gpui::test]
fn a_resume_past_the_bound_stays_pending_and_a_refusal_shows(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, suspended_at(0));
    let (mut fake, cx) = open(cx, &[(session("a").stale(), 0)], false, &host);
    pending(&mut fake);
    choose(cx, "session-menu-a", "session-menu-resume");
    let (resume, _) = one(&mut fake, Method::Post, "/api/hosts/2/resume");
    assert_eq!(
        label_of(cx, "session-environment-progress-a").as_deref(),
        Some("Resuming…")
    );
    fake.reply(
        resume,
        504,
        Some(json!(
            "resuming the host did not finish within 20 seconds; it carries on"
        )),
    );
    test_support::settle(cx);
    assert!(!drawn(cx, "session-outcome-a"), "the 504 is not a failure");
    push_host(
        &mut fake,
        &environment_host(Provider::Sandbox, changing(LifecycleDirection::Resuming)),
        cx,
    );
    assert_eq!(
        label_of(cx, "session-environment-progress-a").as_deref(),
        Some("Resuming…")
    );
    cx.update(|_, cx| {
        assert_eq!(
            super::environment::lifecycle_refusal(2, cx),
            Some("This sandbox is already resuming. Check its status in Hosts.")
        )
    });
    push_host(
        &mut fake,
        &environment_host(Provider::Sandbox, connected()),
        cx,
    );
    assert!(!drawn(cx, "session-environment-progress-a"));

    push_host(
        &mut fake,
        &environment_host(Provider::Sandbox, suspended_at(0)),
        cx,
    );
    choose(cx, "session-menu-a", "session-menu-resume");
    let (resume, _) = one(&mut fake, Method::Post, "/api/hosts/2/resume");
    fake.reply(resume, 409, Some(json!("Tensorlake refused the resume")));
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some("Resume: Tensorlake refused the resume")
    );
}

/// A container's Suspend must leave its sessions as busy as a sandbox's after a 504 at the reply bound. While the
/// host is changing (R-43KJ4), showing the session as idle would invite Delete or another Suspend.
/// Suspend of idle a on a connected
/// container reads the host's activity (complete and idle, so it asks nothing) and sends `POST /api/hosts/2/suspend`;
/// the helm's 504 leaves no line on the row; with the host pushed suspending the row says "Suspending…" and the menu's
/// Delete ignores a click, as do New terminal and its shortcut (R-DEXZZ), whose tab would land in a freezing container;
/// once the host is pushed suspended the row shows its Suspended badge and no pending mark.
#[gpui::test]
fn a_container_suspend_past_the_bound_stays_pending_and_held(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Container, connected());
    let (mut fake, cx) = open(cx, &[(idle("a"), 0)], false, &host);
    pending(&mut fake);
    choose(cx, "session-menu-a", "session-menu-suspend");
    let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
    fake.reply(read, 200, Some(listing(&[idle("a")], false)));
    test_support::settle(cx);
    let (suspend, _) = one(&mut fake, Method::Post, "/api/hosts/2/suspend");
    fake.reply(
        suspend,
        504,
        Some(json!(
            "suspending the host did not finish within 20 seconds; it carries on"
        )),
    );
    test_support::settle(cx);
    assert!(!drawn(cx, "session-outcome-a"), "the 504 is not a failure");
    push_host(
        &mut fake,
        &environment_host(
            Provider::Container,
            changing(LifecycleDirection::Suspending),
        ),
        cx,
    );
    assert_eq!(
        label_of(cx, "session-environment-progress-a").as_deref(),
        Some("Suspending…")
    );
    choose(cx, "session-menu-a", "session-menu-delete");
    assert!(
        drawn(cx, "session-menu"),
        "Delete is held while the pause runs"
    );
    test_support::keys(cx, "escape");
    test_support::click(cx, ADD_ID);
    test_support::keys(cx, crate::actions::NEW_TERMINAL_TAB_CHORD);
    assert!(fake.commands().is_empty(), "New terminal is held too");
    push_host(
        &mut fake,
        &environment_host(Provider::Container, suspended_at(0)),
        cx,
    );
    assert!(!drawn(cx, "session-environment-progress-a"));
    assert_eq!(
        label_of(cx, "session-row-a-suspended").as_deref(),
        Some("Suspended")
    );
}

// ---- Being deleted ---------------------------------------------------------------------------------------------------

/// The words a sandbox session gives for every action being unavailable while its sandbox is being deleted.
const SANDBOX_DELETING: &str =
    "This session's sandbox is being deleted, so its actions are unavailable";

/// R-4S0RT: while the helm destroys an environment, "its sessions show as being deleted with their
/// actions unavailable". The generic stale cause ("Host being deleted") says nothing about the actions, so the old row
/// put the host's phase in its place with why as its help. Specified: a stale session on a sandbox being deleted draws,
/// in place of its cause, a mark named "Deleting…" helped by "This session's sandbox is being deleted, so its actions
/// are unavailable"; with the host a container whose deletion failed, the mark is named "Delete failed" and helped by
/// "Deleting this session's container failed, so its actions are unavailable. Open Hosts to retry deleting it.";
/// with the host connected again, no mark is drawn and the cause ("Refreshing session") is back.
#[gpui::test]
fn a_row_being_deleted_shows_the_phase_in_place_of_its_cause(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, deleting(None));
    let (mut fake, cx) = open(cx, &[(session("a").stale(), 0)], false, &host);
    pending(&mut fake);
    assert_eq!(
        label_of(cx, "session-row-a-deleting").as_deref(),
        Some("Deleting…")
    );
    assert_eq!(
        hover_help(cx, "session-row-a-deleting").as_deref(),
        Some(SANDBOX_DELETING)
    );
    assert!(
        !drawn(cx, "session-row-a-cause"),
        "the phase replaces the cause"
    );

    let failed = environment_host(Provider::Container, deleting(Some("podman rm failed")));
    push_host(&mut fake, &failed, cx);
    // The pointer leaves the mark first: help already showing stays as it was shown until the pointer moves on.
    hover_help(cx, "session-row-a-host");
    assert_eq!(
        label_of(cx, "session-row-a-deleting").as_deref(),
        Some("Delete failed")
    );
    assert_eq!(
        hover_help(cx, "session-row-a-deleting").as_deref(),
        Some(
            "Deleting this session's container failed, so its actions are unavailable. Open Hosts to retry deleting \
             it."
        )
    );

    push_host(
        &mut fake,
        &environment_host(Provider::Container, connected()),
        cx,
    );
    assert!(!drawn(cx, "session-row-a-deleting"));
    assert_eq!(
        label_of(cx, "session-row-a-cause").as_deref(),
        Some("Refreshing session")
    );
}

/// A Suspend activity check holds its session before the host starts changing. If deletion overtakes
/// that check, the row must give the deletion's own advice even while the read is still outstanding.
#[gpui::test]
fn metadata_explains_the_activity_check_then_deletion(
    ordinary: &mut TestAppContext,
    quiet: &mut TestAppContext,
) {
    use super::menu_tests::{assert_metadata_hold, hold_rows};
    for (cx, muted) in [(ordinary, false), (quiet, true)] {
        let mut host = environment_host(Provider::Sandbox, connected());
        let (mut fake, cx) = open(cx, &hold_rows(muted), false, &host);
        pending(&mut fake);
        choose(cx, "session-menu-a", "session-menu-suspend");
        one(&mut fake, Method::Get, "/api/sessions?host=2");
        let wait = super::availability::Blocker::Busy.reason();
        assert!(cx.update(|_, cx| super::environment::reading("a", cx)));
        assert_metadata_hold(cx, muted, wait, wait);
        host.state = deleting(None);
        push_host(&mut fake, &host, cx);
        assert!(cx.update(|_, cx| super::environment::reading("a", cx)));
        assert_metadata_hold(cx, muted, "Deleting…", SANDBOX_DELETING);
        host.state = deleting(Some("removal failed"));
        push_host(&mut fake, &host, cx);
        assert_metadata_hold(
            cx,
            muted,
            "Delete failed",
            "Deleting this session's sandbox failed, so its actions are unavailable. Open Hosts to retry deleting it.",
        );
    }
}

/// R-4S0RT: the held status dot is the only advice a compact row gives, and after a failed deletion no action is
/// running, so "wait for the current action" would leave the user waiting for nothing. Specified: with idle a on a
/// container whose deletion failed, its dot is named and helped by the status and the deletion's own sentence, which
/// points to Hosts; with the host connected and a's own Stop and suspend unanswered, it gives the ordinary wait.
#[gpui::test]
fn a_held_dot_gives_the_failed_deletion_or_the_wait_as_its_reason(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Container, deleting(Some("podman rm failed")));
    let (mut fake, cx) = open(cx, &[(idle("a"), 0)], true, &host);
    pending(&mut fake);
    let failed = "Idle — Deleting this session's container failed, so its actions are unavailable. Open Hosts to retry \
                  deleting it.";
    assert_eq!(label_of(cx, "session-seen-a").as_deref(), Some(failed));
    assert_eq!(hover_help(cx, "session-seen-a").as_deref(), Some(failed));

    push_host(
        &mut fake,
        &environment_host(Provider::Container, connected()),
        cx,
    );
    send_stop_and_suspend(&mut fake, cx);
    assert_eq!(
        label_of(cx, "session-seen-a").as_deref(),
        Some("Idle — Wait for the current action on this session to finish.")
    );
}

/// R-4S0RT: a session whose environment is being deleted has its actions unavailable, Delete and
/// Clone included. The helm is destroying the environment, so a Delete would be a doomed request and a Clone would copy
/// a session on its way out; the old menu disabled every command and said why in Clone's and Delete's descriptions.
/// Specified: with idle a on a sandbox being deleted, the menu lists Rename, Mark unread, Pin to top, Mute, Suspend, Stop and
/// suspend, Clone, Replace with…, Replace and Delete, and a click on each leaves the menu open and opens nothing
/// (no question, no launcher); Clone's and Delete's descriptions both read "This session's sandbox is being deleted, so
/// its actions are unavailable"; nothing at all is sent; once the host is connected, the menu's Delete asks again.
#[gpui::test]
fn every_menu_command_is_refused_while_the_environment_is_being_deleted(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, deleting(None));
    let (mut fake, cx) = open(cx, &[(idle("a"), 0)], false, &host);
    pending(&mut fake);
    test_support::click(cx, "session-menu-a");
    let items = [
        "session-menu-rename",
        "session-menu-seen",
        "session-menu-pin",
        "session-menu-group",
        "session-menu-mute",
        "session-menu-suspend",
        "session-menu-stop-and-suspend",
        "session-menu-clone",
        "session-menu-replace-with",
        "session-menu-replace",
        "session-menu-delete",
    ];
    assert_eq!(menu_items(cx), items, "the premise: the menu is open");
    // Check each item in place because other disabled actions can show the same explanation.
    let nodes = frame(cx);
    for item in ["session-menu-clone", "session-menu-delete"] {
        assert!(
            texts_within(&nodes, item)
                .iter()
                .any(|text| text.text.as_ref() == SANDBOX_DELETING),
            "{item} explains why it is disabled"
        );
    }
    for item in items {
        test_support::click(cx, item);
        assert!(drawn(cx, "session-menu"), "{item} does nothing");
        assert!(!drawn(cx, "prompt"), "{item} asks nothing");
        assert!(
            !drawn(cx, "session-menu-mute-hour"),
            "the disabled Mute cannot open its child"
        );
        assert!(
            !super::tests::launcher_drawn(cx),
            "{item} opens no launcher"
        );
    }
    let sent: Vec<_> = fake
        .commands()
        .into_iter()
        .map(|command| (command.method, command.path))
        .collect();
    assert_eq!(sent, [], "nothing was sent");
    test_support::keys(cx, "escape");

    push_host(
        &mut fake,
        &environment_host(Provider::Sandbox, connected()),
        cx,
    );
    choose(cx, "session-menu-a", "session-menu-delete");
    assert!(drawn(cx, "prompt"), "Delete asks again");
}

// ---- The rules, without a window -------------------------------------------------------------------------------------

/// Stop and suspend exempts known work only on a target it can stop.
/// A gap in child observations still asks, even when the root waits.
#[test]
fn only_conclusive_fresh_statuses_let_suspend_go_ahead() {
    let mut row = session("a").row();
    for status in [SessionStatus::Unknown, SessionStatus::Running] {
        row.info.status = status.clone();
        assert!(needs_confirmation(&row, false), "{status:?}");
        assert_eq!(
            needs_confirmation(&row, true),
            status == SessionStatus::Unknown
        );
    }
    for status in [
        SessionStatus::Waiting,
        SessionStatus::Idle,
        SessionStatus::Exited { exit_code: Some(0) },
        SessionStatus::Error {
            detail: "x".into(),
            failed_run: None,
            agent_ended: false,
        },
        SessionStatus::Interrupted,
    ] {
        row.info.status = status.clone();
        row.stale = false;
        assert!(!needs_confirmation(&row, false), "{status:?}");
        row.stale = true;
        assert!(needs_confirmation(&row, true), "stale {status:?}");
    }
    row.stale = false;
    row.info.status = SessionStatus::Waiting;
    row.info.has_background_work = true;
    assert!(needs_confirmation(&row, false));
    assert!(!needs_confirmation(&row, true));
    row.info.background_work_unknown = true;
    assert!(needs_confirmation(&row, true));
}

/// The same suspension reaches Hosts and the session card. Only the recorded completion establishes a cause.
/// A legacy timestamp still dates the suspension, whereas a provider observation dates only its discovery.
/// Keep Resume failures first and mention only the disconnected timeout applicable to this host.
/// A missing container host must read as unavailable wherever the session is named.
#[test]
fn the_suspended_detail_and_the_names_are_the_providers() {
    use farhelm_proto::SuspendCause;
    for (kind, owned, failure, fallback) in [
        (
            "tensorlake",
            true,
            "Tensorlake could not resume the sandbox: quota. ",
            " Tensorlake suspends this sandbox after 30 minutes without a Farhelm connection.",
        ),
        (
            "tensorlake",
            false,
            "Tensorlake could not resume the sandbox: quota. ",
            " On Usage Credits, Tensorlake suspends this sandbox after 24 hours without a Farhelm connection.",
        ),
        ("podman", true, "Resume failed: quota. ", ""),
    ] {
        let detail = |suspended_by_farhelm_at, suspend_cause| {
            let mut host = crate::hosts::tests::host(
                2,
                kind,
                HostStateView::Suspended {
                    observed_at: 120_000,
                    suspended_by_farhelm_at,
                    suspend_cause,
                    resume_failed: Some("quota".into()),
                },
            );
            host.is_session_owned = owned;
            crate::hosts::identity::phase::host_evidence(
                HostSentence::new("detail"),
                &host,
                &|_| None,
                Zone::UTC,
            )
            .accessible_name()
            .to_string()
        };
        for (cause, message) in [
            (
                SuspendCause::User,
                "You suspended it at 1970-01-01 00:01:00.",
            ),
            (
                SuspendCause::StopAndSuspend,
                "You suspended it with Stop and suspend at 1970-01-01 00:01:00.",
            ),
            (
                SuspendCause::Idle,
                "Farhelm suspended it automatically at 1970-01-01 00:01:00 because it was idle.",
            ),
            (
                SuspendCause::Unknown,
                "Suspended at 1970-01-01 00:01:00. Farhelm has no record of the reason.",
            ),
        ] {
            assert_eq!(detail(Some(60_000), cause), format!("{failure}{message}"));
        }
        assert_eq!(
            detail(None, SuspendCause::Unknown),
            format!("{failure}Farhelm noticed the suspension at 1970-01-01 00:02:00.{fallback}")
        );
    }

    let sandbox = LaunchTarget::Environment {
        recipe: "dev".into(),
        place: Place::TensorlakeAccount,
    };
    let container = LaunchTarget::Environment {
        recipe: "dev".into(),
        place: Place::PodmanHost(7),
    };
    assert_eq!(target_label(&sandbox, None), "dev sandbox");
    assert_eq!(
        target_label(&container, Some("Build machine")),
        "dev container on Build machine"
    );
    assert_eq!(
        target_label(&container, None),
        "dev container on an unavailable host"
    );
}

/// Both timers default to 30 minutes. The host picker must explain which one Settings can change
/// even when the user has disabled the creation question.
#[test]
fn sandbox_launch_help_distinguishes_the_two_idle_timeouts() {
    let help = ProviderUi(farhelm_proto::ProviderKind::Tensorlake).launch_help();
    assert!(help.contains("Settings → Hosts") && help.contains("30 minutes by default"));
    assert!(help.contains("30 minutes without a Farhelm connection"));
}

// ---- Single-session actions across surfaces --------------------------------------------------------------------------

/// Check the handlers GPUI actually drew. A click that sends nothing could also be an enabled
/// button whose dispatch guard caught the mistake. A missing button would pass that check too.
fn assert_clicks(cx: &mut VisualTestContext, expected: bool, controls: &[&str]) {
    let nodes = frame(cx);
    for &id in controls {
        let node = nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .unwrap_or_else(|| panic!("{id} was not drawn"));
        assert_eq!(node.flags.click, expected, "{id}");
    }
}

/// A connection can drop after the last draw. Even with confirmations skipped, neither
/// control may send the Stop that was available when the user saw it.
#[gpui::test]
fn stop_rechecks_the_session_before_redraw(cx: &mut TestAppContext) {
    let ordinary = crate::hosts::tests::host(2, "ssh", connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], true, &ordinary);
    pending(&mut fake);
    for control in ["session-header-stop", "session-menu-stop"] {
        if control == "session-menu-stop" {
            super::menu_tests::push(&mut fake, &["a"], &[(session("a"), 0)], cx);
            test_support::click(cx, "session-menu-a");
        }
        assert_clicks(cx, true, &[control]);
        test_support::show_next_frame(cx);
        let at = test_support::center(cx, control);
        let change = super::tests::change(
            super::tests::listing_meta(&["a"], 1, false),
            &[session("a").stale()],
            &[],
        );
        let change = farhelm_helm_client::collections::decode_changes(change).unwrap();
        cx.update(|window, cx| {
            let store = crate::session::current_store(cx).unwrap();
            store.update(cx, |store, cx| store.apply(&change, cx));
            test_support::click_before_redraw(at, window, cx);
        });
        test_support::settle(cx);
        assert!(pending(&mut fake).is_empty(), "{control}");
        assert!(!drawn(cx, "prompt"));
    }
}

/// A stale row used to leave Stop enabled in the menu. Exercise both stop policies while the
/// registry still says connected, so only the session listing can tell the controls to wait.
/// Even with confirmations skipped neither click may send a Stop or start an activity read.
/// The provider can still suspend the sandbox, and Delete keeps its own path. If the provider confirms absence,
/// both Stops should explain why waiting cannot help until that evidence changes.
#[gpui::test]
fn offline_stop_parity(cx: &mut TestAppContext) {
    let ordinary = crate::hosts::tests::host(2, "ssh", connected());
    let (mut fake, cx) = open(cx, &[(session("a").stale(), 0)], true, &ordinary);
    pending(&mut fake);
    for (host, stop, label) in [
        (ordinary, "session-menu-stop", "Stop"),
        (
            environment_host(Provider::Sandbox, connected()),
            "session-menu-stop-and-suspend",
            "Stop and suspend",
        ),
    ] {
        push_host(&mut fake, &host, cx);
        assert_eq!(label_of(cx, "session-header-stop").as_deref(), Some(label));
        assert_clicks(
            cx,
            true,
            &["session-header-delete", "session-header-replace"],
        );
        if host.is_session_owned {
            assert_clicks(cx, true, &["session-header-environment"]);
        }
        for control in ["session-header-stop", stop] {
            if control == stop {
                test_support::click(cx, "session-menu-a");
                assert_clicks(cx, true, &["session-menu-delete", "session-menu-replace"]);
                if host.is_session_owned {
                    assert_clicks(cx, true, &["session-menu-suspend"]);
                }
            }
            assert_clicks(cx, false, &[control]);
            assert_eq!(
                hover_help(cx, control).as_deref(),
                Some("Wait for this session to reconnect to its host"),
                "{control}"
            );
            test_support::click(cx, control);
            assert!(pending(&mut fake).is_empty(), "{control}");
            assert!(!drawn(cx, "prompt"));
        }
        assert!(drawn(cx, "session-menu"));
        test_support::keys(cx, "escape");
    }

    // The registry can withdraw its evidence without advancing the retry
    // ladder or refreshing the session listing. Both surfaces must redraw.
    for (provider, owned, stop, missing) in [
        (
            Provider::Sandbox,
            false,
            "session-menu-stop",
            "This sandbox no longer exists",
        ),
        (
            Provider::Sandbox,
            true,
            "session-menu-stop-and-suspend",
            "This sandbox no longer exists",
        ),
        (
            Provider::Container,
            true,
            "session-menu-stop",
            "This container no longer exists",
        ),
    ] {
        let mut host = environment_host(provider, crate::hosts::tests::connecting(2, None));
        host.is_session_owned = owned;
        for confirmed in [true, false] {
            host.environment.as_mut().unwrap().confirmed_missing = confirmed;
            push_host(&mut fake, &host, cx);
            let reason = if confirmed {
                missing
            } else {
                "Wait for this session to reconnect to its host"
            };
            for control in ["session-header-stop", stop] {
                if control == stop {
                    test_support::click(cx, "session-menu-a");
                }
                assert_clicks(cx, false, &[control]);
                assert_eq!(
                    hover_help(cx, control).as_deref(),
                    Some(reason),
                    "{provider:?}, {owned}, {control}"
                );
                test_support::click(cx, control);
                assert!(pending(&mut fake).is_empty(), "{control}");
            }
            test_support::keys(cx, "escape");
        }
    }
}

/// Suspension reaches the registry and the listing separately. Even before the stale row
/// replaces the recovery card, plain Restart and Replace must wait everywhere. The launcher
/// can wake the sandbox, so both edited choices stay available. Once the stale row arrives,
/// Resume on the unavailable card must hold the same actions as Resume from the toolbar,
/// including the Delete shortcut.
#[gpui::test]
fn session_action_parity(cx: &mut TestAppContext) {
    use crate::actions::DELETE_SESSION_CHORD;

    let interrupted = session("a").status(json!({"state": "interrupted"}));
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(interrupted.clone(), 0)], false, &host);
    pending(&mut fake);
    let plain = [
        "session-header-restart",
        "session-header-replace",
        "session-card-restart",
        "session-card-replace",
    ];
    assert_clicks(cx, true, &plain);
    push_host(
        &mut fake,
        &environment_host(Provider::Sandbox, suspended_at(0)),
        cx,
    );
    assert_clicks(cx, false, &plain);
    for (caret, ordinary, edited) in [
        (
            "session-header-restart-options",
            "session-header-restart-options-plain",
            "session-header-restart-options-with",
        ),
        (
            "session-header-replace-options",
            "session-header-replace-options-plain",
            "session-header-replace-options-with",
        ),
    ] {
        test_support::click(cx, caret);
        assert_clicks(cx, false, &[ordinary]);
        assert_clicks(cx, true, &[edited]);
        test_support::keys(cx, "escape");
    }
    test_support::click(cx, "session-menu-a");
    assert_clicks(cx, false, &["session-menu-replace"]);
    assert_clicks(
        cx,
        true,
        &["session-menu-replace-with", "session-menu-clone"],
    );
    test_support::keys(cx, "escape");

    super::menu_tests::push(&mut fake, &["a"], &[(interrupted.stale(), 0)], cx);
    assert!(!drawn(cx, "session-interrupted-card"));
    for (available, label) in [(true, "Resume"), (false, "Resuming…")] {
        assert_eq!(
            label_of(cx, "session-header-environment").as_deref(),
            Some(label)
        );
        assert_clicks(
            cx,
            available,
            &[
                "session-unavailable-resume",
                "session-header-environment",
                "session-header-delete",
                "session-header-clone",
            ],
        );
        test_support::click(cx, "session-menu-a");
        assert_clicks(
            cx,
            available,
            &[
                "session-menu-resume",
                "session-menu-delete",
                "session-menu-clone",
            ],
        );
        test_support::keys(cx, "escape");
        assert!(!any_layer(cx));
        assert!(
            focused_id(cx).is_some(),
            "the shortcut has a focused target"
        );
        test_support::keys(cx, DELETE_SESSION_CHORD);
        assert_eq!(drawn(cx, "prompt"), available);
        if available {
            test_support::click(cx, "prompt-cancel");
            test_support::click(cx, "session-unavailable-resume");
            one(&mut fake, Method::Post, "/api/hosts/2/resume");
        }
    }
    assert!(
        fake.commands()
            .iter()
            .all(|command| command.method != Method::Delete)
    );
}

/// Resume host has no session-owned environment to check. Withdraw the standalone host
/// after presentation and before the click reaches the card's old handler. The live lookup
/// must refuse the click even though the displayed offer was valid.
#[gpui::test]
fn resume_host_rechecks_the_registry_before_redraw(cx: &mut TestAppContext) {
    let host = crate::hosts::tests::host(2, "tensorlake", suspended_at(0));
    let (mut fake, cx) = open(cx, &[(session("a").stale(), 0)], false, &host);
    pending(&mut fake);
    let resume = "session-unavailable-resume";
    assert_eq!(label_of(cx, resume).as_deref(), Some("Resume host"));
    assert_clicks(cx, true, &[resume]);
    test_support::show_next_frame(cx);
    let center = test_support::center(cx, resume);
    cx.update(|window, cx| {
        test_support::withdraw_presented_choice::<HostView>("2", cx);
        test_support::click_before_redraw(center, window, cx);
    });
    test_support::settle(cx);
    assert!(pending(&mut fake).is_empty());
    assert!(!drawn(cx, resume));

    push_host(&mut fake, &host, cx);
    test_support::click(cx, resume);
    one(&mut fake, Method::Post, "/api/hosts/2/resume");
}
