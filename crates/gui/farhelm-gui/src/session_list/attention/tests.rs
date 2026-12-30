//! Tests of the Hosts attention list: which hosts get a row and in what order, each row's words and action, the
//! header's actions and what they send, Always update's failure line, dismissal, Details opening Hosts at the host,
//! the menus below the list, the list's bounded scroll, and the rows of sandbox and container hosts (their phases,
//! undelivered credentials and failed forwards). Environment hosts are seeded as the helm lists one, session-owned with
//! an environment described for it (`session_list::environment_tests::environment_host`); no running app can show
//! one, since the end-to-end harness seeds no sandbox or container.
//!
//! The classification and its words are pure functions and tested as such, over hosts built with the Hosts panel's
//! fixtures and the [`HostStatus`] the rail reads. The rest runs the real main view over the helm client's fake, as
//! the list's other tests do, and reads the frame from GPUI's driver record by element id: the list is
//! `host-attention-list`, a row `host-attention-row-<id>`, its open control `host-attention-open-<id>`, its buttons
//! `host-attention-details-<id>` and `host-attention-update-<id>`, its bar `host-attention-progress-<id>`. When a host
//! has an update, is busy or is warned is `hosts::status`'s rule and tested there; these tests check that the list
//! draws and acts on what that module reads.

use std::collections::HashSet;
use std::sync::Arc;

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::provisioning::ProvisioningOperation::Add;
use farhelm_proto::provisioning::{ProvisioningView, RunStatus, StepStatus};
use farhelm_proto::ui_channel::{
    Collection, CollectionChanges, HostStateView, HostView, Preferences, SshQuestion,
};
use farhelm_proto::{LifecycleDirection, TunnelState, TunnelView};
use gpui::{
    AppContext as _, HeadlessAppContext, Modifiers, TestAppContext, VisualTestContext, px, size,
};
use gpui_component::Root;
use serde_json::{Value, json};

use super::{Dismissal, Kind, Memory, REQUIRED, Shown, classify, problem_words};
use crate::host_text::HostText;
use crate::host_text::tests::{SPOOFING_CORPUS, paints_isolated};
use crate::hosts::identity::tests::listed_environment;
use crate::hosts::progress::tests::step;
use crate::hosts::status::{Activity, HostStatus, Live, Steps, Urgency, Warnings};
use crate::hosts::tests::{
    aliased, connected, host, hosts, progress, run, skew, skew_managed_elsewhere,
};
use crate::main_view::MainView;
use crate::session_list::environment_tests::{
    Provider, changing, deleting, environment_host, suspended_at,
};
use crate::session_list::host_rail::tests::{
    answer_everything, hover_help, label, node, old_build, pressed, texts_within, unreachable,
};
use crate::session_list::marking::{MENU_ID, MENU_TOGGLE_ID};
use crate::session_list::tests::{Fixture, listing, open_main, preferences_state, session};
use crate::test_support::{self, any_open, drawn, focused_id, frame, meta};
use crate::{assets, bootstrap};

// ---- Fixtures ------------------------------------------------------------------------------------------------------

/// The edge is already amber after a failed Update. Both an uninstall failure and an uncertain retry must still
/// draw attention once each, with the most definite result first in the row's words. When both results
/// arrive in one push they share one cue and neither replays on the next frame.
#[test]
fn an_uninstall_failure_cues_once_even_after_a_failed_update() {
    let mut memory = Memory::default();
    let host = remote(2, "build", connected());
    let mut status = idle();
    let cue = |memory: &mut Memory, status: &HostStatus| {
        memory.new_cues(
            &classify([(&host, status)], false),
            &[(&host, status.clone())],
            |_| None,
        )
    };
    status.warnings.setup_or_update = true;
    assert!(cue(&mut memory, &status).is_empty(), "baseline");
    status.warnings.uninstall_failed = true;
    assert_eq!(cue(&mut memory, &status), HashSet::from([2]));
    assert!(cue(&mut memory, &status).is_empty());
    status.warnings.uninstall_unknown = true;
    assert_eq!(cue(&mut memory, &status), HashSet::from([2]));
    assert!(cue(&mut memory, &status).is_empty());
    let rows = classify([(&host, &status)], false);
    assert_eq!(rows[0].kind, Kind::Problem);
    assert_eq!(
        rows[0].words,
        "Uninstall failed; Uninstall status unknown; Setup or update needs attention"
    );

    // A replacement uninstall can already have failed by the time the first run disappears.
    let mut together = Memory::default();
    let mut status = idle();
    assert!(cue(&mut together, &status).is_empty());
    status.warnings.uninstall_failed = true;
    status.warnings.uninstall_unknown = true;
    assert_eq!(cue(&mut together, &status), HashSet::from([2]));
    assert!(cue(&mut together, &status).is_empty());
}

/// A standing problem on initial connect is the baseline. Later changes of actionable reason get one cue,
/// and the short gap between questions in one connection cannot repeat the flight.
#[test]
fn cue_reasons_follow_one_sign_in_and_distinguish_retrying_from_identity_failure() {
    let mut memory = Memory::default();
    let reachable = remote(2, "build", connected());
    let retrying = remote(2, "build", unreachable());
    let needs_retry = remote(2, "build", HostStateView::SignInNeeded);
    let identity = remote(
        2,
        "build",
        HostStateView::IdentityUnverified {
            recorded: "old-key".into(),
        },
    );
    let quiet = idle();
    let waiting = HostStatus {
        sign_in: Some(crate::sign_in::Status::Waiting),
        ..idle()
    };
    let needed = HostStatus {
        sign_in: Some(crate::sign_in::Status::Needed),
        ..idle()
    };
    let warned = HostStatus {
        warnings: Warnings {
            setup_or_update: true,
            ..Default::default()
        },
        ..idle()
    };
    let code = crate::sign_in::tests::question("first", 2, "Code:", false);
    let another_code = SshQuestion {
        id: "second".into(),
        ..code.clone()
    };
    let retried = crate::sign_in::tests::question("retry", 2, "Code:", false);
    let cue = |memory: &mut Memory,
               host: &HostView,
               status: &HostStatus,
               question: Option<&SshQuestion>| {
        memory.new_cues(
            &classify([(host, status)], false),
            &[(host, status.clone())],
            |_| question,
        )
    };
    // Reconnect starts with a cue-eligible problem. The same row can cue on a later transition in the next check.
    let mut reconnect = Memory::default();
    assert!(cue(&mut reconnect, &identity, &quiet, None).is_empty());
    assert!(cue(&mut reconnect, &identity, &quiet, None).is_empty());
    assert!(cue(&mut memory, &retrying, &quiet, None).is_empty());
    assert_eq!(
        cue(&mut memory, &identity, &quiet, None),
        HashSet::from([2])
    );
    assert_eq!(
        cue(&mut memory, &identity, &warned, None),
        HashSet::from([2])
    );
    assert!(cue(&mut memory, &reachable, &warned, None).is_empty());
    assert_eq!(
        cue(&mut memory, &identity, &quiet, None),
        HashSet::from([2])
    );
    assert_eq!(
        cue(&mut memory, &identity, &waiting, Some(&code)),
        HashSet::from([2])
    );
    assert!(cue(&mut memory, &identity, &quiet, None).is_empty());
    assert!(cue(&mut memory, &identity, &waiting, Some(&another_code)).is_empty());
    assert_eq!(
        cue(&mut memory, &needs_retry, &needed, None),
        HashSet::from([2])
    );
    assert_eq!(
        cue(&mut memory, &retrying, &waiting, Some(&retried)),
        HashSet::from([2])
    );
}

/// A remote host `id` aliased `alias` at `ops@<alias>.example.invalid`, in `state`: its identity is "<alias>
/// (ops@<alias>.example.invalid)" and its short name the alias.
fn remote(id: i64, alias: &str, state: HostStateView) -> HostView {
    aliased(
        host(id, "ssh", state),
        alias,
        &format!("ops@{alias}.example.invalid"),
    )
}

/// A session-owned environment with the same synthetic destination as [`remote`].
/// Attention must use the alias alone, even if the destination looks like SSH.
/// The helm can put a private transport coordinate there (R-3YMM2).
fn environment(id: i64, alias: &str, provider: Provider, state: HostStateView) -> HostView {
    let mut view = aliased(
        environment_host(provider, state),
        alias,
        &format!("ops@{alias}.example.invalid"),
    );
    view.id = id;
    view
}

/// [`environment`] whose helm reports `credentials` as the reason its credentials were not delivered, when given, and
/// its recipe's forwards in `tunnels`, when given.
fn troubled(
    id: i64,
    state: HostStateView,
    credentials: Option<&str>,
    tunnels: Option<TunnelState>,
) -> HostView {
    let mut view = environment(id, "env", Provider::Container, state);
    // Asserted rather than skipped, so a fixture that stopped describing its environment cannot pass the "no words"
    // cases for the wrong reason.
    let environment = view
        .environment
        .as_mut()
        .expect("an environment host describes its environment");
    view.credential_warning = credentials.map(str::to_owned);
    environment.tunnels = tunnels.map(|state| TunnelView {
        tunnels: Vec::new(),
        state,
    });
    view
}

/// A stopped environment whose last start failed, as a container whose place could not start it is pushed.
fn stopped() -> HostStateView {
    HostStateView::Stopped {
        start_failed: Some("the place refused the start".into()),
    }
}

/// Forwards that failed outright.
fn tunnels_down() -> TunnelState {
    TunnelState::Failed {
        reason: "connection refused".into(),
    }
}

/// What the rail reads about a host with nothing going on: no update, no work, no warning.
fn idle() -> HostStatus {
    HostStatus {
        sign_in: None,
        update: None,
        live: None,
        warnings: Default::default(),
    }
}

/// [`idle`] with an update of `urgency`.
fn behind(urgency: Urgency) -> HostStatus {
    HostStatus {
        sign_in: None,
        update: Some(urgency),
        ..idle()
    }
}

/// A host's setup run with three steps, the first `done` of them completed and the next one running.
fn setup_run(id: i64, done: usize) -> ProvisioningView {
    let mut view = run(id, Add, RunStatus::Running);
    view.steps = ["Create directories", "Upload the farhelm binary", "Connect"]
        .into_iter()
        .enumerate()
        .map(|(n, name)| {
            let status = match n.cmp(&done) {
                std::cmp::Ordering::Less => StepStatus::Completed,
                std::cmp::Ordering::Equal => StepStatus::Running,
                std::cmp::Ordering::Greater => StepStatus::Pending,
            };
            step(name, status)
        })
        .collect();
    view
}

/// The main view over the fake helm with `listed` as the registry, `runs` retained,
/// the sessions `rows` (the first one open) and "Update remote hosts automatically" `auto`, in a window of the
/// reference screens' narrow size. Every command sent at startup is answered, so each test sees only its own steps'.
fn open<'a>(
    cx: &'a mut TestAppContext,
    listed: &[HostView],
    runs: &[ProvisioningView],
    rows: &[Fixture],
    auto: bool,
) -> (FakeHelm, &'a mut VisualTestContext) {
    let order: Vec<&str> = rows.iter().map(|row| row.key).collect();
    let (mut fake, cx) = open_main(
        cx,
        vec![
            listing(&order, rows),
            preferences_state(Preferences {
                welcome_seen: Some(true),
                auto_update_remote_hosts: Some(auto),
                visit_history: order.iter().take(1).map(|key| (*key).to_owned()).collect(),
                ..Preferences::default()
            }),
            hosts(listed),
            progress(runs),
        ],
    );
    cx.simulate_resize(size(px(900.), px(700.)));
    answer_everything(&mut fake);
    test_support::settle(cx);
    (fake, cx)
}

/// Push `listed` as the whole registry, replacing every host the snapshot named, and settle.
fn push_hosts(fake: &mut FakeHelm, listed: &[HostView], gone: &[i64], cx: &mut VisualTestContext) {
    let state = hosts(listed);
    fake.push(CollectionChanges {
        collection: Collection::Hosts,
        meta: state.meta,
        upsert: state.entries,
        remove: gone.iter().map(|id| HostView::key(*id)).collect(),
    });
    test_support::settle(cx);
}

/// Push `view` as its host's retained run, and settle.
fn push_run(fake: &mut FakeHelm, view: ProvisioningView, cx: &mut VisualTestContext) {
    let key = HostView::key(view.host_id);
    fake.push(CollectionChanges {
        collection: Collection::HostProgress,
        meta: meta(&[key.as_str()]),
        upsert: progress(&[view]).entries,
        remove: Vec::new(),
    });
    test_support::settle(cx);
}

/// Replace the saved update choice. `None` lets the default take effect on the next frame.
fn push_auto(fake: &mut FakeHelm, on: Option<bool>, cx: &mut VisualTestContext) {
    let state = preferences_state(Preferences {
        welcome_seen: Some(true),
        auto_update_remote_hosts: on,
        ..Preferences::default()
    });
    fake.push(CollectionChanges {
        collection: Collection::Preferences,
        meta: state.meta,
        upsert: state.entries,
        remove: Vec::new(),
    });
    test_support::settle(cx);
}

/// The hosts whose rows the frame drew, top to bottom, by id.
fn row_ids(cx: &mut VisualTestContext) -> Vec<i64> {
    let mut rows: Vec<(f32, i64)> = frame(cx)
        .iter()
        .filter_map(|node| {
            let id = node
                .element_id
                .as_deref()?
                .strip_prefix("host-attention-open-")?;
            Some((f32::from(node.bounds.origin.y), id.parse().ok()?))
        })
        .collect();
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    rows.into_iter().map(|(_, id)| id).collect()
}

/// Where the element drawn under `menu` sits relative to the one drawn under `opener`: what stays the same when a menu
/// reopens beside its moved opener.
fn offset(
    cx: &mut VisualTestContext,
    menu: &'static str,
    opener: &'static str,
) -> gpui::Point<gpui::Pixels> {
    test_support::bounds(cx, menu).origin - test_support::bounds(cx, opener).origin
}

/// Whether two offsets agree to within the pixel a menu's placement rounds to.
fn same_place(a: gpui::Point<gpui::Pixels>, b: gpui::Point<gpui::Pixels>) -> bool {
    f32::from(a.x - b.x).abs() <= 1. && f32::from(a.y - b.y).abs() <= 1.
}

/// The commands sent since the last call, as (method, path, body), leaving out the checkout trash reads the main view
/// sends for each host that connects (a pushed host does). They stay unanswered, so the work they carry stays in
/// flight.
fn sent(fake: &mut FakeHelm) -> Vec<(Method, String, Value)> {
    fake.commands()
        .into_iter()
        .filter(|command| command.path != "/api/checkout-trash/list")
        .map(|command| {
            (
                command.method,
                command.path,
                command.body.unwrap_or_default(),
            )
        })
        .collect()
}

/// An Update's plan request for host `id`, as `sent` reads it.
fn plan_request(id: i64) -> (Method, String, Value) {
    (Method::Post, format!("/api/hosts/{id}/update"), Value::Null)
}

/// The preference write that turns automatic updates on, as `sent` reads it.
fn auto_on_write() -> (Method, String, Value) {
    (
        Method::Put,
        "/api/preferences".to_owned(),
        json!({ "auto_update_remote_hosts": true }),
    )
}

// ---- Classification, as pure functions -------------------------------------------------------------------------------

/// Restoring the host's warning is quiet. A later Update failure still
/// cues once, and a protocol mismatch still offers the required Update
/// while keeping the warning on the row.
#[test]
fn a_persisted_warning_keeps_its_own_cue_and_yields_to_required_update() {
    let mut memory = Memory::default();
    let mut host = remote(2, "build", connected());
    let mut status = idle();
    status.warnings.persisted = Some("Updated with a warning");
    let rows = classify([(&host, &status)], false);
    assert_eq!(rows[0].words, "Updated with a warning");
    assert!(
        memory
            .new_cues(&rows, &[(&host, status.clone())], |_| None)
            .is_empty()
    );
    status.warnings.setup_or_update = true;
    let rows = classify([(&host, &status)], false);
    assert_eq!(
        rows[0].words,
        "Setup or update needs attention; Updated with a warning"
    );
    assert_eq!(
        memory.new_cues(&rows, &[(&host, status.clone())], |_| None),
        HashSet::from([2])
    );
    assert!(
        memory
            .new_cues(&rows, &[(&host, status.clone())], |_| None)
            .is_empty()
    );
    status.warnings.setup_or_update = false;
    host.state = skew(28, 29);
    status.update = Some(Urgency::Required);
    let rows = classify([(&host, &status)], false);
    assert_eq!(rows[0].kind, Kind::Update { required: true });
    assert_eq!(rows[0].warnings.persisted, Some("Updated with a warning"));
}

/// Why this matters: a host has one reason to be in the list, and R-2CZJV fixes which wins (live setup, update or
/// uninstall progress in preference to a problem, and a problem in preference to an available update) and R-8VXDR the
/// order (problems first, then working hosts, then updates, in rail order within each group), so a host whose Update
/// loses its connection stays one working row instead of jumping groups. Specified: over a registry listing an optional
/// update, a working host that is also unreachable and warned, a problem host with an update badge, a host with nothing
/// to say, a required update and a second problem, the rows are the two problems, then the working host, then the two
/// updates, each group in registry order; the working row is "Setting up" with its steps, the problem with an update is
/// a problem, and the idle host has no row.
#[test]
fn rows_group_problems_then_work_then_updates_in_registry_order() {
    let steps = Steps {
        done: 1,
        total: 3,
        current: Some(HostText::from_host("Upload")),
    };
    let listed = [
        (remote(2, "older", old_build()), behind(Urgency::Optional)),
        (
            remote(3, "busy", unreachable()),
            HostStatus {
                live: Some(Live {
                    activity: Activity::Setup,
                    steps: Some(steps.clone()),
                }),
                warnings: Warnings {
                    setup_or_update: true,
                    ..Default::default()
                },
                ..idle()
            },
        ),
        (
            remote(4, "warned", old_build()),
            HostStatus {
                warnings: Warnings {
                    setup_or_update: true,
                    ..Default::default()
                },
                ..behind(Urgency::Optional)
            },
        ),
        (remote(5, "fine", connected()), idle()),
        (remote(6, "skewed", skew(28, 29)), behind(Urgency::Required)),
        (remote(7, "down", unreachable()), idle()),
    ];
    let rows = classify(listed.iter().map(|(host, status)| (host, status)), false);
    let shape: Vec<(i64, Kind, &str)> = rows
        .iter()
        .map(|row| (row.host.id, row.kind, row.words.as_str()))
        .collect();
    assert_eq!(
        shape,
        [
            (4, Kind::Problem, "Setup or update needs attention"),
            (7, Kind::Problem, "Unreachable, retrying"),
            (3, Kind::Working, "Setting up"),
            (2, Kind::Update { required: false }, "Update available"),
            (6, Kind::Update { required: true }, "Update required"),
        ]
    );
    assert_eq!(rows[2].steps, Some(steps));
    assert!(
        rows[2].warnings.any(),
        "show the unresolved warning beside progress"
    );
}

/// Why this matters: the colored edge says that a host waits for a decision about whose it is or who signs in. A host
/// on another protocol version needs an update first, also when another Farhelm manages it, and that decision can only
/// come after it. An edge would send the user looking for a Take over that isn't there. Specified: with another Farhelm
/// managing it, a host on a newer protocol is a problem row and one on an older protocol a required Update row, neither
/// with a cue or a warning; a host another Farhelm owns on this very protocol keeps its cue.
#[test]
fn a_skewed_host_managed_elsewhere_has_its_ordinary_row_without_an_edge() {
    let owned = HostStateView::OwnedElsewhere {
        host_identity: "id-4".into(),
        suspending_observed_at: None,
        owner: farhelm_proto::HelmOwnerRefusal {
            tag: "ab12".into(),
            owner_revision: "owner-1".into(),
            connected: true,
            last_connected_at: 1,
        },
    };
    let listed = [
        (remote(2, "newer", skew_managed_elsewhere(30, 29)), idle()),
        (
            remote(3, "older", skew_managed_elsewhere(28, 29)),
            behind(Urgency::Required),
        ),
        (remote(4, "owned", owned), idle()),
    ];
    let rows = classify(listed.iter().map(|(host, status)| (host, status)), false);
    let shape: Vec<(i64, Kind, bool, bool)> = rows
        .iter()
        .map(|row| (row.host.id, row.kind, row.cue.is_some(), row.warnings.any()))
        .collect();
    assert_eq!(
        shape,
        [
            (2, Kind::Problem, false, false),
            (4, Kind::Problem, true, false),
            (3, Kind::Update { required: true }, false, false),
        ]
    );
}

/// Why this matters: a problem row's words are all the list says about what is wrong, and R-JPHQX and R-9Z36J name the
/// problems and the hosts that need no row ("Connecting, a connected current host, a usable connected host running a
/// newer build"); a lower protocol whose Update is on offer is an update row, not a problem, while one without an
/// Update is a problem, and a higher protocol is always one. Specified: the words for each phase that waits for
/// someone, both skews, the warning alone and after a phase's words, and no words for connecting, connected, newer and
/// an offered required update.
#[test]
fn each_problem_has_its_words_and_healthy_hosts_have_none() {
    let words = |state: HostStateView, status: HostStatus| {
        problem_words(&remote(2, "host", state), &status)
    };
    let cases = [
        (unreachable(), "Unreachable, retrying"),
        (
            HostStateView::IdentityMismatch {
                recorded: "a".into(),
                reported: "b".into(),
            },
            "Identity mismatch",
        ),
        (
            HostStateView::OwnedElsewhere {
                host_identity: "a".into(),
                owner: farhelm_proto::HelmOwnerRefusal {
                    tag: "cd34".into(),
                    owner_revision: "owner-2".into(),
                    connected: true,
                    last_connected_at: 42,
                },
                suspending_observed_at: None,
            },
            "Managed by another Farhelm",
        ),
        (
            HostStateView::IdentityUnverified {
                recorded: "a".into(),
            },
            "Identity unverified",
        ),
        (
            HostStateView::Duplicate {
                twin: 3,
                identity: "a".into(),
            },
            "Duplicate",
        ),
        (
            HostStateView::Retired {
                reason: "gone".into(),
            },
            "Disconnected",
        ),
        (skew(30, 29), "Host is on a newer version — update Farhelm"),
        (skew(28, 29), "Needs update"),
    ];
    for (state, expected) in cases {
        assert_eq!(words(state, idle()).as_deref(), Some(expected));
    }
    assert_eq!(words(skew(28, 29), behind(Urgency::Required)), None);
    let warned = HostStatus {
        warnings: Warnings {
            setup_or_update: true,
            ..Default::default()
        },
        ..idle()
    };
    assert_eq!(
        words(connected(), warned.clone()).as_deref(),
        Some("Setup or update needs attention")
    );
    assert_eq!(
        words(unreachable(), warned).as_deref(),
        Some("Unreachable, retrying; Setup or update needs attention")
    );
    let newer = HostStateView::Connected {
        identity: None,
        build_version: "9.0.0".into(),
        old_version: false,
        newer_version: true,
        refresh: farhelm_proto::ui_channel::RefreshView::Ok { sessions: 0 },
    };
    for healthy in [
        crate::hosts::tests::connecting(1, None),
        connected(),
        newer,
        old_build(),
    ] {
        assert_eq!(words(healthy, idle()), None);
    }
}

/// Why this matters: a sandbox or container host has no rail avatar to warn with, so this list is how a user finds a
/// stuck environment (the old `classify` and `problem_words`), while a routine suspension must not read as a fault and a
/// machine being destroyed is work under way rather than trouble. Specified: a stopped environment reads "Stopped", a
/// failed deletion "Delete failed" and a failed resume "Resume failed"; an environment suspended, suspending, resuming,
/// starting or being deleted without a failure has no problem words; in a registry of an optional update, an
/// environment being deleted that is also warned and a stopped one, the rows are the stopped one's problem, then a
/// working row "Deleting" with no steps, then the update.
#[test]
fn environment_phases_have_their_rows_and_routine_ones_none() {
    let env = |id, state| environment(id, "env", Provider::Sandbox, state);
    let failed_resume = HostStateView::Suspended {
        observed_at: 1,
        suspended_by_farhelm_at: Some(1),
        suspend_cause: farhelm_proto::SuspendCause::User,
        resume_failed: Some("the provider refused".into()),
    };
    let cases = [
        (stopped(), "Stopped"),
        (deleting(Some("quota exceeded")), "Delete failed"),
        (failed_resume, "Resume failed"),
    ];
    for (state, expected) in cases {
        assert_eq!(
            problem_words(&env(2, state.clone()), &idle()).as_deref(),
            Some(expected),
            "{state:?}"
        );
    }
    let starting = HostStateView::EnvironmentChanging {
        starting: true,
        direction: LifecycleDirection::Resuming,
        requested_at: Some(0),
        observed_at: None,
    };
    for routine in [
        suspended_at(1),
        changing(LifecycleDirection::Suspending),
        changing(LifecycleDirection::Resuming),
        starting,
        deleting(None),
    ] {
        assert_eq!(
            problem_words(&env(2, routine.clone()), &idle()),
            None,
            "{routine:?}"
        );
    }

    let listed = [
        (remote(2, "older", old_build()), behind(Urgency::Optional)),
        (
            env(3, deleting(None)),
            HostStatus {
                warnings: Warnings {
                    setup_or_update: true,
                    ..Default::default()
                },
                ..idle()
            },
        ),
        (env(4, stopped()), idle()),
        // An external suspension needs no action even before the provider confirms it.
        (
            env(
                5,
                HostStateView::EnvironmentChanging {
                    starting: false,
                    direction: LifecycleDirection::Suspending,
                    requested_at: None,
                    observed_at: Some(1),
                },
            ),
            idle(),
        ),
    ];
    let rows = classify(listed.iter().map(|(host, status)| (host, status)), false);
    let shape: Vec<(i64, Kind, &str)> = rows
        .iter()
        .map(|row| (row.host.id, row.kind, row.words.as_str()))
        .collect();
    assert_eq!(
        shape,
        [
            (4, Kind::Problem, "Stopped"),
            (3, Kind::Working, "Deleting"),
            (2, Kind::Update { required: false }, "Update available"),
        ]
    );
    assert_eq!(rows[1].steps, None, "a destruction has no steps to show");
}

/// Sign-in and live work can take the row even though the registry still reports a failed
/// deletion. Showing that failure under the winning verb would blame the wrong operation.
#[test]
fn delete_failures_belong_only_to_problem_rows() {
    let host = environment(2, "env", Provider::Sandbox, deleting(Some("access denied")));
    let waiting = crate::sign_in::Status::Waiting;
    let sign_in = HostStatus {
        sign_in: Some(waiting),
        ..idle()
    };
    let busy = HostStatus {
        live: Some(Live {
            activity: Activity::Update,
            steps: None,
        }),
        ..idle()
    };
    for (status, kind) in [(sign_in, Kind::SignIn(waiting)), (busy, Kind::Working)] {
        let rows = classify([(&host, &status)], false);
        assert_eq!(rows[0].kind, kind);
        assert_eq!(rows[0].delete_failure, None);
    }
}

/// Why this matters: an agent in an environment whose credentials were not delivered, or whose recipe's forwards failed,
/// may run without its keys or its inference endpoint while the connection looks fine, so the row says so beside
/// whatever else is wrong; forwarding health is only current while the host is connected (the old `tunnels::failed`).
/// Specified: a connected container with undelivered credentials reads "Credentials not delivered", with failed forwards
/// as well "Credentials not delivered; Tunnels failed", and warned too, those then "Setup or update needs attention";
/// forwards retrying after a failure count and forwards retrying with no failure yet do not; an unreachable container
/// keeps its own words first and drops "Tunnels failed", a suspended one with failed forwards has no words, a stopped
/// one reads "Stopped; Credentials not delivered"; and a connected one with failed forwards and an optional update is a
/// problem row, not an update row.
#[test]
fn credentials_and_tunnels_join_a_rows_words() {
    let words = |host: HostView, status: HostStatus| problem_words(&host, &status);
    let credentials = Some("could not install the agent settings");
    assert_eq!(
        words(troubled(2, connected(), credentials, None), idle()).as_deref(),
        Some("Credentials not delivered")
    );
    assert_eq!(
        words(
            troubled(2, connected(), credentials, Some(tunnels_down())),
            idle()
        )
        .as_deref(),
        Some("Credentials not delivered; Tunnels failed")
    );
    let warned = HostStatus {
        warnings: Warnings {
            setup_or_update: true,
            ..Default::default()
        },
        ..idle()
    };
    assert_eq!(
        words(
            troubled(2, connected(), credentials, Some(tunnels_down())),
            warned
        )
        .as_deref(),
        Some("Credentials not delivered; Tunnels failed; Setup or update needs attention")
    );
    let retrying = |reason: Option<&str>| TunnelState::Retrying {
        reason: reason.map(str::to_owned),
        delay_secs: 5,
    };
    assert_eq!(
        words(
            troubled(2, connected(), None, Some(retrying(Some("refused")))),
            idle()
        )
        .as_deref(),
        Some("Tunnels failed")
    );
    assert_eq!(
        words(troubled(2, connected(), None, Some(retrying(None))), idle()),
        None,
        "forwards still starting claim nothing"
    );
    assert_eq!(
        words(
            troubled(2, unreachable(), credentials, Some(tunnels_down())),
            idle()
        )
        .as_deref(),
        Some("Unreachable, retrying; Credentials not delivered")
    );
    assert_eq!(
        words(
            troubled(2, suspended_at(1), None, Some(tunnels_down())),
            idle()
        ),
        None
    );
    assert_eq!(
        words(troubled(2, stopped(), credentials, None), idle()).as_deref(),
        Some("Stopped; Credentials not delivered")
    );

    let listed = [(
        troubled(2, old_build(), None, Some(tunnels_down())),
        behind(Urgency::Optional),
    )];
    let rows = classify(listed.iter().map(|(host, status)| (host, status)), false);
    assert_eq!(rows.len(), 1);
    assert_eq!(
        (rows[0].kind, rows[0].words.as_str()),
        (Kind::Problem, "Tunnels failed")
    );
}

/// An SSH connection can be healthy while the service a session needs is unreachable. A failure gets
/// one problem row, even alongside a credential warning. A stale failure can't hide a required Update.
#[test]
fn an_ssh_hosts_failed_tunnels_are_a_problem_only_while_connected() {
    let failed = |id, state| {
        let mut ssh = remote(id, "build", state);
        ssh.tunnels = Some(TunnelView {
            tunnels: Vec::new(),
            state: tunnels_down(),
        });
        ssh
    };
    let mut both = failed(3, connected());
    both.credential_warning = Some("delivery failed".into());
    let listed = [
        (failed(2, connected()), idle()),
        (both, idle()),
        (failed(4, skew(28, 29)), behind(Urgency::Required)),
    ];
    let rows = classify(listed.iter().map(|(host, status)| (host, status)), false);
    let shape: Vec<_> = rows
        .iter()
        .map(|row| (row.host.id, row.kind, row.words.as_str()))
        .collect();
    assert_eq!(
        shape,
        [
            (2, Kind::Problem, "Tunnels failed"),
            (
                3,
                Kind::Problem,
                "Credentials not delivered; Tunnels failed"
            ),
            (4, Kind::Update { required: true }, "Update required"),
        ]
    );
}

/// Why this matters: an ordinary SSH host's own credential choices can fail to reach it too, and then its agents may
/// run without the endpoint or token the user chose while the connection looks fine; the attention list is where the
/// user finds such a host (R-JPHQX, R-EQYJ5), from the same warning its Hosts row and rail avatar read. The helm
/// reports it on the host itself ([`HostView::credential_warning`]), not on an environment view an SSH host lacks.
/// Specified: a connected SSH host whose helm reports a credential warning is a problem row reading "Credentials not
/// delivered"; an unreachable one reads "Unreachable, retrying; Credentials not delivered"; without the warning, a
/// connected SSH host has no row.
#[test]
fn an_ssh_hosts_undelivered_credentials_are_a_problem_row() {
    let warned = |state: HostStateView| {
        let mut view = remote(2, "build", state);
        view.credential_warning = Some("the supervisor refused the file".into());
        view
    };
    let listed = [(warned(connected()), idle())];
    let rows = classify(listed.iter().map(|(host, status)| (host, status)), false);
    assert_eq!(rows.len(), 1);
    assert_eq!(
        (rows[0].kind, rows[0].words.as_str()),
        (Kind::Problem, "Credentials not delivered")
    );
    assert_eq!(
        problem_words(&warned(unreachable()), &idle()).as_deref(),
        Some("Unreachable, retrying; Credentials not delivered")
    );
    assert_eq!(
        problem_words(&remote(2, "build", connected()), &idle()),
        None
    );
}

/// Why this matters: a host in protocol skew cannot reconnect until it is updated, so it cannot take its credentials
/// either. When undelivered credentials or a setup or Update warning made its row a problem, the row lost "Update
/// required", the line saying its sessions stay unreachable, and its Update, and the host dropped out of Update all
/// and Always update (R-2CZJV, R-JPHQX, R-X9NQB, R-KNYCP). Specified: a skewed SSH host with a required update and a
/// credential warning, whose problem words alone would be "Credentials not delivered", is a required Update row
/// reading "Update required"; warned too, it still is, with the warning kept on the row for its edge and accessible
/// status; so is a warned skewed host without a credential warning, and a skewed container whose environment reports
/// the credential warning; while an older build's optional update with a credential warning stays a problem row
/// ("Credentials not delivered"), problems still ranking ahead of optional updates.
#[test]
fn a_required_update_stays_an_update_row_beside_undelivered_credentials_or_a_warning() {
    let undelivered = |id: i64, state: HostStateView| {
        let mut view = remote(id, "build", state);
        view.credential_warning = Some("the supervisor refused the file".into());
        view
    };
    let warned = HostStatus {
        warnings: Warnings {
            setup_or_update: true,
            ..Default::default()
        },
        ..behind(Urgency::Required)
    };
    let listed = [
        (undelivered(2, skew(28, 29)), behind(Urgency::Required)),
        (undelivered(3, skew(28, 29)), warned.clone()),
        (remote(4, "warned", skew(28, 29)), warned),
        (
            troubled(5, skew(28, 29), Some("the vault refused"), None),
            behind(Urgency::Required),
        ),
        (undelivered(6, old_build()), behind(Urgency::Optional)),
    ];
    // The premise: each skewed host has a problem of the kind the required update outranks, so the rows below show
    // the precedence rather than a host with nothing else to say.
    for ((host, status), words) in listed.iter().zip([
        "Credentials not delivered",
        "Credentials not delivered; Setup or update needs attention",
        "Setup or update needs attention",
        "Credentials not delivered",
    ]) {
        assert_eq!(
            problem_words(host, status).as_deref(),
            Some(words),
            "the premise for host {}",
            host.id
        );
    }
    let rows = classify(listed.iter().map(|(host, status)| (host, status)), false);
    let shape: Vec<(i64, Kind, &str, bool)> = rows
        .iter()
        .map(|row| {
            (
                row.host.id,
                row.kind,
                row.words.as_str(),
                row.warnings.any(),
            )
        })
        .collect();
    let required = Kind::Update { required: true };
    assert_eq!(
        shape,
        [
            (6, Kind::Problem, "Credentials not delivered", false),
            (2, required, "Update required", false),
            (3, required, "Update required", true),
            (4, required, "Update required", true),
            (5, required, "Update required", false),
        ]
    );
}

/// Why this matters: R-Y6P3D: the close control dismisses only optional Update rows; required updates, problems and
/// working hosts cannot be dismissed, and R-M8TK3 keeps the reminders hidden "until a host outside the dismissed update
/// set gains an update". Specified: dismissed, an optional update has no row while a required one, a problem with an
/// update and a working host keep theirs; a dismissal of hosts 2 and 3 ends when host 4 gains an update but not when
/// the set shrinks or host 3's update returns.
#[test]
fn dismissal_hides_only_optional_updates_until_a_new_host_has_one() {
    let listed = [
        (remote(2, "older", old_build()), behind(Urgency::Optional)),
        (remote(3, "skewed", skew(28, 29)), behind(Urgency::Required)),
        (
            remote(4, "warned", old_build()),
            HostStatus {
                warnings: Warnings {
                    setup_or_update: true,
                    ..Default::default()
                },
                ..behind(Urgency::Optional)
            },
        ),
    ];
    let rows = classify(listed.iter().map(|(host, status)| (host, status)), true);
    let ids: Vec<i64> = rows.iter().map(|row| row.host.id).collect();
    assert_eq!(ids, [4, 3]);

    let dismissal = Dismissal::new(HashSet::from([2, 3]));
    assert!(!dismissal.ended_by(&HashSet::from([2, 3])));
    assert!(!dismissal.ended_by(&HashSet::from([3])));
    assert!(!dismissal.ended_by(&HashSet::new()));
    assert!(dismissal.ended_by(&HashSet::from([3, 4])));
}

/// Even a healthy host can make a problem row ambiguous. Expanding the name can move the menus below it,
/// so that change must reach the layout key even though the same single row still needs attention.
#[test]
fn a_colliding_host_changes_the_attention_name_and_layout_key() {
    let down = host(2, "ssh", unreachable());
    let quiet = remote(3, "build-box", connected());
    let status = idle();
    let alone = Shown {
        rows: classify([(&down, &status)], false),
        auto_updates_on: false,
        failed: false,
        launch_pending: false,
    };
    assert_eq!(alone.rows[0].name.accessible_name().as_ref(), "build-box");
    let both = Shown {
        rows: classify([(&down, &status), (&quiet, &status)], false),
        ..alone.clone()
    };
    assert_eq!(both.rows.len(), 1);
    assert_eq!(
        both.rows[0].name.accessible_name().as_ref(),
        "dev@build-box.invalid"
    );
    assert_ne!(alone.layout_key(), both.layout_key());
}

/// Why this matters: the menus below the list close when the list moves them (R-M37S7: a change in what the list draws
/// closes the session menus below it; a step or step-count progress tick does not), so what counts as a change decides
/// whether a progress tick closes a menu the user is in. Specified: a working row's steps, step count and current step
/// leave the key unchanged. Its verb, a row's kind or words, a deletion's reason, Always update showing and the
/// failure line showing each change it. Buttons waiting for a launch do not.
#[test]
fn the_layout_key_follows_copy_and_buttons_but_not_progress() {
    let listed = [
        (
            remote(2, "busy", connected()),
            HostStatus {
                live: Some(Live {
                    activity: Activity::Update,
                    steps: Some(Steps {
                        done: 0,
                        total: 3,
                        current: Some(HostText::from_host("Create directories")),
                    }),
                }),
                ..idle()
            },
        ),
        (remote(3, "older", old_build()), behind(Urgency::Optional)),
    ];
    let shown = Shown {
        rows: classify(listed.iter().map(|(host, status)| (host, status)), false),
        auto_updates_on: false,
        failed: false,
        launch_pending: false,
    };
    let key = shown.layout_key();

    let mut ticked = shown.clone();
    ticked.rows[0].steps = Some(Steps {
        done: 2,
        total: 3,
        current: Some(HostText::from_host("Connect")),
    });
    assert_eq!(ticked.layout_key(), key, "a progress tick moves nothing");

    let mut changed = shown.clone();
    changed.rows[0].words = "Uninstalling".into();
    assert_ne!(changed.layout_key(), key, "the verb is copy");
    let mut required = shown.clone();
    required.rows[1].kind = Kind::Update { required: true };
    assert_ne!(required.layout_key(), key, "a required update adds a line");
    let waiting = Shown {
        launch_pending: true,
        ..shown.clone()
    };
    assert_eq!(
        waiting.layout_key(),
        key,
        "waiting buttons keep their place"
    );
    let on = Shown {
        auto_updates_on: true,
        ..shown.clone()
    };
    assert_ne!(on.layout_key(), key, "Always update goes");
    let failed = Shown {
        failed: true,
        ..shown
    };
    assert_ne!(failed.layout_key(), key, "the failure line shows");

    // The reason alone can change how much space the row takes above an open menu.
    let deletion = |reason| {
        let host = environment(4, "env", Provider::Container, deleting(Some(reason)));
        Shown {
            rows: classify([(&host, &idle())], false),
            ..failed.clone()
        }
        .layout_key()
    };
    assert_ne!(deletion(""), deletion("access denied"));
    assert_ne!(deletion("access denied"), deletion("connection timed out"));
}

// ---- The list in the window -------------------------------------------------------------------------------------------

/// Why this matters: the list is how a host's trouble reaches a user who is looking at sessions (R-BTJAS: "When hosts
/// need attention, a compact host list sits ... above the list title"), and each row says what is wrong and offers what
/// fixes it; the old case "attention groups problems, work and updates". Specified: over the local host, a current
/// remote, a host on a newer build, an optional update, an unreachable host, a setup going on and a required update,
/// the list sits above the order title, says "4 hosts need attention", and draws the unreachable host, the setup, then
/// the two updates, each named "<identity>: <state>...; open Hosts for details"; the problem row offers Details only,
/// the working row no button and a bar, the update rows Update, and the required one says sessions stay unreachable, in
/// its name too.
#[gpui::test]
fn the_list_draws_one_row_per_host_with_its_words_and_action(cx: &mut TestAppContext) {
    let listed = [
        host(1, "local", connected()),
        remote(2, "fine", connected()),
        remote(3, "older", old_build()),
        remote(4, "down", unreachable()),
        remote(5, "busy", connected()),
        remote(6, "skewed", skew(28, 29)),
        remote(
            7,
            "newer",
            HostStateView::Connected {
                identity: None,
                build_version: "9.0.0".into(),
                old_version: false,
                newer_version: true,
                refresh: farhelm_proto::ui_channel::RefreshView::Ok { sessions: 0 },
            },
        ),
    ];
    let (_fake, cx) = open(cx, &listed, &[setup_run(5, 1)], &[session("a")], false);
    assert_eq!(row_ids(cx), [4, 5, 3, 6]);
    let nodes = frame(cx);
    assert_eq!(
        label(&nodes, "host-attention-heading"),
        "4 hosts need attention"
    );
    assert!(
        test_support::bounds(cx, "host-attention-list").bottom()
            <= test_support::bounds(cx, crate::session_list::order::TITLE_ID).top(),
        "the list is above the heading"
    );
    let name = |alias: &str, state: &str| {
        format!("{alias} (ops@{alias}.example.invalid): {state}; open Hosts for details")
    };
    assert_eq!(
        label(&nodes, "host-attention-open-4"),
        name("down", "Unreachable, retrying")
    );
    assert_eq!(
        label(&nodes, "host-attention-open-5"),
        name("busy", "Setting up · Upload the farhelm binary")
    );
    assert_eq!(
        label(&nodes, "host-attention-open-3"),
        name("older", "Update available")
    );
    assert_eq!(
        label(&nodes, "host-attention-open-6"),
        name(
            "skewed",
            "Update required — sessions stay unreachable until this host is updated"
        )
    );
    let present = |id: &str| node(&nodes, id).is_some();
    assert!(present("host-attention-details-4"));
    assert!(!present("host-attention-update-4"));
    assert!(present("host-attention-progress-5"));
    assert!(!present("host-attention-details-5") && !present("host-attention-update-5"));
    assert!(present("host-attention-update-3") && present("host-attention-update-6"));
    // The words may wrap onto a second line, which the record keeps as a line of its own.
    let required = |id: &str| {
        texts_within(&nodes, id).iter().any(|text| {
            REQUIRED.starts_with(text.text.as_ref()) && text.text.starts_with("Sessions stay")
        })
    };
    assert!(required("host-attention-row-6"));
    assert!(!required("host-attention-row-3"));
}

/// Why this matters: a required Update row is drawn in place of the problem row a skewed host's undelivered credentials
/// and failed Update would otherwise have, and its words no longer name the setup or Update warning, so the row must
/// keep its Update (R-X9NQB) and still give the warning to assistive technology, as its amber edge shows it (R-JPHQX,
/// R-R6TZG). Specified: a skewed host with undelivered credentials whose Update failed while Hosts was closed draws one
/// row, offering Update and no Details, saying its sessions stay unreachable, and named "<identity>: Update required —
/// sessions stay unreachable until this host is updated; Setup or update needs attention; open Hosts for details".
/// A subsequent uninstall failure joins that name without displacing the required Update. Opening the row
/// acknowledges the marks but still explains displaced and lost results for that visit.
#[gpui::test]
fn a_required_update_row_keeps_its_update_and_names_its_warning(cx: &mut TestAppContext) {
    use farhelm_proto::provisioning::ProvisioningOperation::{Uninstall, Update};
    let mut skewed = remote(6, "skewed", skew(28, 29));
    skewed.credential_warning = Some("the supervisor refused the file".into());
    let listed = [host(1, "local", connected()), skewed];
    let (mut fake, cx) = open(
        cx,
        &listed,
        &[run(6, Update, RunStatus::Failed)],
        &[session("a")],
        false,
    );
    assert!(
        cx.update(|_, cx| crate::hosts::status::warned(6, cx)),
        "the premise: the failed Update warns"
    );
    assert_eq!(row_ids(cx), [6]);
    let nodes = frame(cx);
    assert_eq!(
        label(&nodes, "host-attention-open-6"),
        "skewed (ops@skewed.example.invalid): Update required — sessions stay unreachable until this host is updated; \
         Setup or update needs attention; open Hosts for details"
    );
    assert!(node(&nodes, "host-attention-update-6").is_some());
    assert!(node(&nodes, "host-attention-details-6").is_none());
    assert!(
        texts_within(&nodes, "host-attention-row-6")
            .iter()
            .any(|text| {
                REQUIRED.starts_with(text.text.as_ref()) && text.text.starts_with("Sessions stay")
            }),
        "the row says its sessions stay unreachable"
    );

    // An uninstall can displace the Update's run without settling either the failure or the protocol skew.
    let mut uninstall = run(6, Uninstall, RunStatus::Failed);
    uninstall.run_id = Some("uninstall".into());
    push_run(&mut fake, uninstall, cx);
    let nodes = frame(cx);
    assert!(node(&nodes, "host-attention-update-6").is_some());
    assert!(
        label(&nodes, "host-attention-open-6")
            .contains("Uninstall failed; Setup or update needs attention")
    );

    test_support::click(cx, "host-attention-open-6");
    assert!(!drawn(cx, "host-rail-warning-6"));
    test_support::click(cx, "host-details-toggle");
    let nodes = frame(cx);
    assert_eq!(label(&nodes, "host-run-title-6"), "Host uninstall Failed");
    assert_eq!(
        label(&nodes, "host-run-warning-6"),
        "Setup or update needs attention"
    );
    test_support::click(cx, "hosts-panel-toggle");
    assert!(!drawn(cx, "host-rail-warning-6"));

    // Reverse the order. A successful retry during the visit still resolves its own warning.
    let mut failed = run(6, Uninstall, RunStatus::Failed);
    failed.run_id = Some("second-uninstall".into());
    push_run(&mut fake, failed, cx);
    let mut update = run(6, Update, RunStatus::Failed);
    update.run_id = Some("second-update".into());
    push_run(&mut fake, update, cx);
    assert!(drawn(cx, "host-rail-warning-6"));
    test_support::click(cx, "host-attention-open-6");
    let nodes = frame(cx);
    assert_eq!(label(&nodes, "host-run-title-6"), "Host update Failed");
    assert_eq!(label(&nodes, "host-run-warning-6"), "Uninstall failed");
    let mut retry = run(6, Update, RunStatus::Completed);
    retry.run_id = Some("retry".into());
    push_run(&mut fake, retry, cx);
    assert_eq!(label(&frame(cx), "host-run-warning-6"), "Uninstall failed");
    test_support::click(cx, "hosts-panel-toggle");

    // No progress entry remains to explain this one, even with Details on.
    let mut vanished = run(6, Uninstall, RunStatus::Running);
    vanished.run_id = Some("vanished".into());
    push_run(&mut fake, vanished, cx);
    assert!(label(&frame(cx), "host-attention-open-6").contains("Uninstalling"));
    fake.push(CollectionChanges {
        collection: Collection::HostProgress,
        meta: meta(&[]),
        upsert: Vec::new(),
        remove: vec![HostView::key(6)],
    });
    test_support::settle(cx);
    assert!(label(&frame(cx), "host-attention-open-6").contains("Uninstall status unknown"));
    test_support::click(cx, "host-attention-open-6");
    assert_eq!(
        label(&frame(cx), "host-run-warning-6"),
        "Uninstall status unknown"
    );
    assert!(node(&frame(cx), "host-run-title-6").is_none());
    test_support::click(cx, "hosts-panel-toggle");
    assert!(!drawn(cx, "host-rail-warning-6"));
    test_support::click(cx, "host-attention-open-6");
    let nodes = frame(cx);
    assert!(node(&nodes, "host-row-6").is_some());
    assert!(node(&nodes, "host-run-warning-6").is_none());
}

/// Why this matters: a sign-in row takes precedence over a failed Update and its edge is amber anyway, so its
/// name is where a screen reader hears of the failure (R-JPHQX, R-R6TZG). Specified: a host that needs a sign-in and
/// whose Update failed while Hosts was closed is named "<identity>: Sign-in needed; Setup or update needs attention;
/// open Hosts for details".
#[gpui::test]
fn a_sign_in_row_names_its_warning(cx: &mut TestAppContext) {
    use farhelm_proto::provisioning::ProvisioningOperation::Update;
    let listed = [
        host(1, "local", connected()),
        remote(6, "locked", HostStateView::SignInNeeded),
    ];
    let failed = run(6, Update, RunStatus::Failed);
    let (_fake, cx) = open(cx, &listed, &[failed], &[session("a")], false);
    assert_eq!(
        label(&frame(cx), "host-attention-open-6"),
        "locked (ops@locked.example.invalid): Sign-in needed; \
         Setup or update needs attention; open Hosts for details"
    );
}

/// Why this matters: R-6SPBZ: the list "is absent when nothing needs attention and while Hosts is open", and a failed
/// Always update save "does not keep an otherwise empty attention list visible". Specified: over current hosts, after a
/// failed preference save, no list is drawn; once a host is unreachable the list shows; opening Hosts hides it and
/// closing Hosts shows it again.
#[gpui::test]
fn the_list_is_absent_when_nothing_needs_attention_and_while_hosts_shows(cx: &mut TestAppContext) {
    let (mut fake, cx) = open(cx, &[remote(2, "fine", connected())], &[], &[], false);
    cx.update(|_, cx| crate::hosts::status::retry_auto_update(cx));
    test_support::settle(cx);
    let write = fake.commands();
    assert_eq!(write.len(), 1, "the premise: one preference write");
    fake.reply(write[0].id, 500, Some(json!("disk full")));
    test_support::settle(cx);
    assert!(
        cx.update(|_, cx| crate::hosts::status::auto_update_failed(cx)),
        "the premise: the save failed"
    );
    assert!(!drawn(cx, "host-attention-list"));

    push_hosts(&mut fake, &[remote(2, "fine", unreachable())], &[], cx);
    assert!(drawn(cx, "host-attention-list"));
    test_support::click(cx, "hosts-panel-toggle");
    assert!(drawn(cx, "hosts-panel"), "the premise: Hosts shows");
    assert!(!drawn(cx, "host-attention-list"));
    test_support::click(cx, "hosts-panel-toggle");
    assert!(drawn(cx, "host-attention-list"));
}

/// Why this matters: a working row stands for a run the sidebar is too narrow to show (R-7PNC1: "followed by the
/// current step's name when known", and the bar "filled as steps complete"), so its step and bar must follow the pushed
/// run. Specified: a setup three steps long, one done, names its running step and fills a third of its bar; pushed on
/// to two done, it names the next step and fills two thirds. A retry also names the unresolved setup warning.
#[gpui::test]
fn a_working_row_names_its_step_and_fills_its_bar(cx: &mut TestAppContext) {
    let (mut fake, cx) = open(
        cx,
        &[remote(5, "busy", connected())],
        &[setup_run(5, 1)],
        &[],
        false,
    );
    let filled = |cx: &mut VisualTestContext| {
        let bar = test_support::bounds(cx, "host-attention-progress-5");
        let fill = test_support::bounds(cx, "host-attention-progress-fill-5");
        f32::from(fill.size.width) / f32::from(bar.size.width)
    };
    assert!(
        (filled(cx) - 1. / 3.).abs() < 0.01,
        "a third: {}",
        filled(cx)
    );
    assert!(
        label(&frame(cx), "host-attention-open-5")
            .contains("Setting up · Upload the farhelm binary")
    );

    push_run(&mut fake, setup_run(5, 2), cx);
    assert!(
        (filled(cx) - 2. / 3.).abs() < 0.01,
        "two thirds: {}",
        filled(cx)
    );
    assert!(label(&frame(cx), "host-attention-open-5").contains("Setting up · Connect"));
    push_run(&mut fake, run(5, Add, RunStatus::Failed), cx);
    let mut retry = setup_run(5, 2);
    retry.run_id = Some("retry-5".into());
    push_run(&mut fake, retry, cx);
    assert!(
        cx.update(|_, cx| crate::hosts::status::warned(5, cx)),
        "the warning survives the start of a new run"
    );
    assert!(label(&frame(cx), "host-attention-open-5").ends_with(
        "Setting up · Connect; Setup or update needs attention; open Hosts for details"
    ));
}

/// Why this matters: a working row's hover is the host progress card (R-S21X7: "Hovering anywhere on a working row
/// opens the identity button's shared progress card ... Moving within that row keeps the card in place ... Before step
/// data arrives, the whole row shares the button's plain tooltip"), beside the sidebar. The tooltip's text is the same
/// sentence either way, so only the card's own element tells the two apart. Specified: while only the setup's request
/// is out, resting the pointer on the row's open control shows its plain help and no card; once the run is pushed,
/// resting it there again draws the card `host-card-5`, wholly right of the session list's column, and moving onto the
/// row's bar keeps it drawn.
#[gpui::test]
fn a_working_rows_hover_is_the_progress_card_once_its_run_shows(cx: &mut TestAppContext) {
    let (mut fake, cx) = open(
        cx,
        &[remote(5, "busy", connected())],
        &[],
        &[session("a")],
        false,
    );
    crate::hosts::tests::start_work(
        &mut fake,
        cx,
        crate::operations::Work::Setup,
        crate::operations::OpKey::host(&HostView::key(5)),
    );
    assert_eq!(
        row_ids(cx),
        [5],
        "the premise: a working row while the request is out"
    );
    let card = |cx: &mut VisualTestContext| node(&frame(cx), "host-card-5").map(|node| node.bounds);
    assert_eq!(
        hover_help(cx, "host-attention-open-5").as_deref(),
        Some("busy (ops@busy.example.invalid): Setting up; open Hosts for details")
    );
    assert_eq!(card(cx), None, "no card before the run's steps");

    push_run(&mut fake, setup_run(5, 1), cx);
    // Away and back, so the hover begins again under the row's new help.
    let away = test_support::center(cx, crate::session_list::order::TITLE_ID);
    cx.simulate_mouse_move(away, None, Modifiers::none());
    test_support::advance(cx, crate::layers::HOVER_DELAY);
    hover_help(cx, "host-attention-open-5");
    let column = node(&frame(cx), "session-list").map(|node| node.bounds);
    let shown = card(cx).expect("the card shows");
    assert!(
        column.is_some_and(|column| shown.left() >= column.right()),
        "{shown:?} beside {column:?}"
    );
    hover_help(cx, "host-attention-progress-5");
    assert!(card(cx).is_some(), "moving onto the bar keeps the card");
}

/// Why this matters: the list's actions must reach exactly the hosts it shows (R-KNYCP: Update all "sends that request
/// for exactly the displayed Update hosts", and "only when more than one displayed row offers Update"), never a problem
/// or busy host; the old cases "one listed update uses its own Update action" and "Update all includes required and
/// optional rows but no other attention". Specified: with one update row and a problem row there is no Update all, and
/// the row's Update sends that host's plan request alone; once an optional and a required update join while that host
/// is still busy with its request, Update all sends one plan request each for the two newcomers and nothing for the
/// busy or the problem host.
#[gpui::test]
fn update_and_update_all_send_exactly_the_displayed_hosts(cx: &mut TestAppContext) {
    let mut listed = vec![
        remote(3, "older", old_build()),
        remote(4, "down", unreachable()),
    ];
    let (mut fake, cx) = open(cx, &listed, &[], &[], true);
    assert!(!drawn(cx, "host-attention-update-all"));
    test_support::click(cx, "host-attention-update-3");
    test_support::settle(cx);
    assert_eq!(sent(&mut fake), [plan_request(3)]);

    listed.push(remote(6, "skewed", skew(28, 29)));
    listed.push(remote(7, "other", old_build()));
    push_hosts(&mut fake, &listed, &[], cx);
    assert_eq!(row_ids(cx), [4, 3, 6, 7], "the premise: host 3 is working");
    test_support::click(cx, "host-attention-update-all");
    test_support::settle(cx);
    assert_eq!(sent(&mut fake), [plan_request(6), plan_request(7)]);
}

/// Why this matters: Always update both updates the hosts shown and turns the preference on (R-4NQ49: "It requests the
/// same displayed hosts as Update all, then saves that preference once"), and is offered only while the preference is
/// off and a row offers Update; the old cases "Always update requests exactly N displayed hosts" and "is absent when
/// automatic updates are already enabled". Specified: with the preference off, one update row and a problem row, Always
/// update shows beside no Update all, and its press sends host 3's plan request, nothing for the problem host, and the
/// preference write once that plan is answered. With a new update row, it shows again until the stored opt-out is
/// cleared. The row's Update stays when the default takes effect.
#[gpui::test]
fn always_update_asks_for_the_displayed_hosts_and_the_preference(cx: &mut TestAppContext) {
    let mut listed = vec![
        remote(3, "older", old_build()),
        remote(4, "down", unreachable()),
    ];
    let (mut fake, cx) = open(cx, &listed, &[], &[], false);
    assert!(!drawn(cx, "host-attention-update-all"));
    sent(&mut fake);
    test_support::click(cx, "host-attention-always-update");
    test_support::settle(cx);
    let asked = fake.commands();
    let paths: Vec<&str> = asked.iter().map(|command| command.path.as_str()).collect();
    assert_eq!(paths, ["/api/hosts/3/update"]);
    fake.reply(asked[0].id, 409, Some(json!("host busy")));
    test_support::settle(cx);
    assert_eq!(sent(&mut fake), [auto_on_write()]);
    test_support::keys(cx, "escape");

    listed.push(remote(8, "another", old_build()));
    push_hosts(&mut fake, &listed, &[], cx);
    assert!(
        drawn(cx, "host-attention-always-update"),
        "the premise: offered again"
    );
    push_auto(&mut fake, None, cx);
    assert!(!drawn(cx, "host-attention-always-update"));
    assert!(drawn(cx, "host-attention-update-8"));
}

/// Why this matters: an Update is refused while a session launch is in flight, and the Hosts panel's line that would
/// say so is not drawn beside this list, so the list's own update actions must say why they wait instead of looking
/// ready and doing nothing (the area owner's decision, in the words the launcher's triggers use for a pending launch).
/// Specified: with a launch's create out, Update all, Always update and each row's Update are still focusable, each is
/// named "<label>: wait for the pending launch to finish" (a busy button reports that it is unavailable, but only its
/// name says why) and has "Wait for the pending launch to finish" as its hover help, and pressing each sends nothing.
/// The Sign in of a host that needs one does the same (R-9ZQ3Y). Two rows name their own hosts whether the buttons are
/// ready or waiting.
#[gpui::test]
fn update_actions_wait_visibly_while_a_launch_is_in_flight(cx: &mut TestAppContext) {
    let listed = [
        remote(3, "older", old_build()),
        remote(6, "other", old_build()),
        remote(4, "down", unreachable()),
        remote(5, "locked", HostStateView::SignInNeeded),
    ];
    let (mut fake, cx) = open(cx, &listed, &[], &[], false);
    let launch = crate::hosts::tests::start_work(
        &mut fake,
        cx,
        crate::operations::Work::Launch,
        crate::operations::OpKey::session("new"),
    );
    for (control, name) in [
        ("host-attention-update-all", "Update all"),
        ("host-attention-always-update", "Always update"),
        ("host-attention-update-3", "Update host older"),
        ("host-attention-update-6", "Update host other"),
        ("host-attention-sign-in-5", "Sign in"),
    ] {
        let flags = node(&frame(cx), control).map(|node| (node.flags.focusable, node.flags.click));
        assert_eq!(
            flags,
            Some((true, false)),
            "{control} stays keyboard-reachable and takes no click"
        );
        assert_eq!(
            label(&frame(cx), control),
            format!("{name}: wait for the pending launch to finish")
        );
        assert_eq!(
            hover_help(cx, control).as_deref(),
            Some(crate::session_list::menu::LAUNCH_PENDING),
            "{control}'s help"
        );
        test_support::click(cx, control);
        test_support::settle(cx);
    }
    assert_eq!(sent(&mut fake), [], "no press sent anything");

    fake.reply(launch, 200, None);
    test_support::settle(cx);
    let nodes = frame(cx);
    assert_eq!(
        label(&nodes, "host-attention-update-3"),
        "Update host older"
    );
    assert_eq!(
        label(&nodes, "host-attention-update-6"),
        "Update host other"
    );
    assert_eq!(label(&nodes, "host-attention-sign-in-5"), "Sign in");
    assert_ne!(
        hover_help(cx, "host-attention-update-3").as_deref(),
        Some(crate::session_list::menu::LAUNCH_PENDING)
    );
}

/// Why this matters: a failed opt-in must not vanish behind Hosts or a later redraw (R-Q69SB: the error "survives
/// opening and closing Hosts while attention remains", "with **Try again** saving only the preference"), and its line
/// appearing moves the sessions under the list, so it closes a session menu opened while the save was out; the old
/// cases "Always update retains a hidden save failure and recovers through Try again" and "save failure retires a
/// session menu measured while the save was pending". Specified: with b's row menu opened after Always update's press,
/// the refused save closes the menu and shows "Could not turn on automatic updates. Later updates will still wait for
/// you." with Try again, through opening and closing Hosts; Try again sends the preference write alone, and once the
/// preference reads on the line is gone.
#[gpui::test]
fn a_failed_always_update_shows_its_line_until_try_again_saves(cx: &mut TestAppContext) {
    let listed = [
        remote(3, "older", old_build()),
        remote(4, "down", unreachable()),
    ];
    let (mut fake, cx) = open(cx, &listed, &[], &[session("a"), session("b")], false);
    test_support::click(cx, "host-attention-always-update");
    test_support::settle(cx);
    let plan = fake.commands();
    assert_eq!(plan.len(), 1, "the premise: the save waits for the plan");
    // Host 3's Update goes on to its confirming request, so its row stays a working one and only the line moves b.
    fake.reply(plan[0].id, 200, Some(json!({ "probe_id": "u-3" })));
    test_support::settle(cx);
    let commands = fake.commands();
    let paths: Vec<&str> = commands.iter().map(|sent| sent.path.as_str()).collect();
    assert_eq!(
        paths,
        ["/api/hosts/3/update", "/api/preferences"],
        "the premise: the confirming request, which stays out, and the write"
    );
    test_support::click(cx, "session-menu-b");
    assert!(any_open(cx), "the premise: b's menu is open");

    fake.reply(commands[1].id, 500, Some(json!("disk full")));
    test_support::settle(cx);
    assert!(
        !any_open(cx),
        "the line moved the menu's row, which closed it"
    );
    let failure = node(&frame(cx), "host-attention-save-error").map(|node| node.label.clone());
    assert_eq!(
        failure.flatten().as_deref(),
        Some(crate::hosts::status::AUTO_UPDATE_FAILED)
    );
    test_support::click(cx, "hosts-panel-toggle");
    test_support::click(cx, "hosts-panel-toggle");
    assert!(drawn(cx, "host-attention-save-error"), "it survives Hosts");

    assert_eq!(sent(&mut fake), [], "nothing is saved again by itself");
    test_support::click(cx, "host-attention-try-again");
    test_support::settle(cx);
    assert_eq!(sent(&mut fake), [auto_on_write()]);
    push_auto(&mut fake, Some(true), cx);
    assert!(!drawn(cx, "host-attention-save-error"));
}

/// Why this matters: dismissing optional reminders must neither hide anything else nor last past a new update (R-M8TK3:
/// the dismissal leaves the rail badges and hides those reminders until a host outside the dismissed update set gains
/// an update, and "a reset after a lost connection shows optional reminders again"); the old case "optional dismissal
/// leaves other attention visible and revives only for new updates". Specified: the close control hides the two
/// optional rows, keeps the problem row and the rail's badges, and hands focus to the Hosts control; host 3 turning
/// required shows it alone; host 7 gaining an update shows every update again, which stays so after host 7's update
/// goes; dismissed again, a reset shows them again.
#[gpui::test]
fn dismissal_hides_optional_rows_until_another_host_gains_an_update(cx: &mut TestAppContext) {
    let listed = vec![
        remote(2, "older", old_build()),
        remote(3, "other", old_build()),
        remote(4, "down", unreachable()),
        remote(7, "later", connected()),
    ];
    let (mut fake, cx) = open(cx, &listed, &[], &[], true);
    assert_eq!(row_ids(cx), [4, 2, 3], "the premise");
    test_support::click(cx, "host-attention-dismiss");
    test_support::settle(cx);
    assert_eq!(row_ids(cx), [4]);
    assert!(
        cx.debug_bounds("host-rail-update-2").is_some(),
        "the badge stays"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("hosts-panel-toggle"));

    let mut now = listed.clone();
    now[1].state = skew(28, 29);
    push_hosts(&mut fake, &now, &[], cx);
    assert_eq!(row_ids(cx), [4, 3]);
    now[3].state = old_build();
    push_hosts(&mut fake, &now, &[], cx);
    assert_eq!(row_ids(cx), [4, 2, 3, 7]);
    now[3].state = connected();
    push_hosts(&mut fake, &now, &[], cx);
    assert_eq!(row_ids(cx), [4, 2, 3], "the dismissal is gone for good");

    test_support::click(cx, "host-attention-dismiss");
    test_support::settle(cx);
    assert_eq!(row_ids(cx), [4, 3], "the premise: dismissed again");
    fake.break_channel();
    cx.run_until_parked();
    fake.connect(vec![
        listing(&[], &[]),
        preferences_state(Preferences {
            welcome_seen: Some(true),
            auto_update_remote_hosts: Some(true),
            ..Preferences::default()
        }),
        hosts(&now),
        progress(&[]),
    ]);
    test_support::settle(cx);
    assert_eq!(row_ids(cx), [4, 2, 3], "a reset shows the reminders again");
}

/// Why this matters: Details is how the user gets from a row to the host's diagnosis (R-QSNZS: Details, or a press on a
/// row outside its action button, opens Hosts with that host's row in view and its menu toggle focused, without
/// changing the session filter, and acknowledges warnings as any opening of Hosts does); the old cases "attention
/// groups problems, work and updates and opens the exact host" and "many attention rows ... opening the last host must
/// scroll its management row into view". Specified: in a short window over thirty current hosts and, last in the
/// registry, one whose setup failed unseen and one with an update, Details on the failed host shows Hosts, clears its
/// warning, focuses its menu toggle inside the panel's visible part, leaves All pressed and sends nothing; back on
/// Sessions, a press on the update row's open control focuses that host's toggle the same way.
#[gpui::test]
fn details_opens_hosts_at_the_host_with_its_toggle_focused(cx: &mut TestAppContext) {
    let mut listed: Vec<HostView> = (10..40)
        .map(|id| remote(id, &format!("host-{id}"), connected()))
        .collect();
    listed.push(remote(40, "failed", connected()));
    listed.push(remote(41, "older", old_build()));
    let (mut fake, cx) = open(cx, &listed, &[run(40, Add, RunStatus::Failed)], &[], true);
    cx.simulate_resize(size(px(900.), px(500.)));
    test_support::settle(cx);
    let warned =
        |cx: &mut VisualTestContext| cx.update(|_, cx| crate::hosts::status::warned(40, cx));
    assert!(warned(cx), "the premise: host 40's failure is unseen");
    let in_view = |cx: &mut VisualTestContext, toggle: &'static str| {
        let panel = test_support::bounds(cx, "hosts-panel");
        let at = test_support::bounds(cx, toggle);
        at.top() >= panel.top() && at.bottom() <= panel.bottom()
    };

    test_support::click(cx, "host-attention-details-40");
    test_support::settle(cx);
    assert!(drawn(cx, "hosts-panel"));
    assert!(!warned(cx));
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-toggle-40"));
    assert!(
        in_view(cx, "host-menu-toggle-40"),
        "the row was scrolled into view"
    );
    assert!(
        !in_view(cx, "host-menu-toggle-10"),
        "the rows scrolled to get there"
    );
    assert!(
        pressed(&frame(cx), "host-rail-all"),
        "the filter is unchanged"
    );
    assert_eq!(sent(&mut fake), []);

    test_support::click(cx, "hosts-panel-toggle");
    test_support::click(cx, "host-attention-open-41");
    test_support::settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-toggle-41"));
    assert!(in_view(cx, "host-menu-toggle-41"));
    assert!(!crate::hosts::tests::details(&frame(cx), 41).is_empty());
    // A window notice can focus the very same row without asking for its details.
    test_support::click(cx, "hosts-panel-toggle");
    cx.update(|window, cx| {
        let mark = crate::focus::Mark::take(cx);
        crate::session_list::open_host(41, mark, window, cx);
    });
    test_support::settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-toggle-41"));
    assert!(crate::hosts::tests::details(&frame(cx), 41).is_empty());
}

/// Both menus sit below the attention list. A new problem or a disappearing one closes them and guards the program
/// behind them. A progress tick leaves the user in control, including the Enter right after dismissing the menu.
#[gpui::test]
fn a_changed_attention_list_guards_the_session_below(cx: &mut TestAppContext) {
    let listed = [remote(5, "busy", connected())];
    let mut state =
        crate::session_list::menu_tests::snapshot(&[(session("a"), 0), (session("b"), 0)], false);
    state.extend([hosts(&listed), progress(&[setup_run(5, 0)])]);
    let mut main = test_support::open_main(cx, state);
    main.terminal_live();
    let terminal = test_support::focused_handle(main.cx);
    main.cx
        .update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    test_support::click(main.cx, "session-menu-b");
    assert!(any_open(main.cx));
    push_run(&mut main.helm, setup_run(5, 1), main.cx);
    assert!(any_open(main.cx));
    test_support::keys(main.cx, "escape escape enter");
    assert!(test_support::terminal_focused(main.cx));
    assert_eq!(main.program_input(), 1);

    test_support::click(main.cx, "session-menu-b");
    assert!(any_open(main.cx));
    let mut grown = listed.to_vec();
    grown.push(remote(9, "down", unreachable()));
    push_hosts(&mut main.helm, &grown, &[], main.cx);
    main.assert_menu_guard();

    let at = test_support::center(main.cx, "session-row-b");
    main.cx.simulate_click(
        at,
        Modifiers {
            control: true,
            ..Modifiers::default()
        },
    );
    test_support::settle(main.cx);
    test_support::request_focus(main.cx, &terminal);
    test_support::click(main.cx, MENU_TOGGLE_ID);
    assert!(drawn(main.cx, MENU_ID));
    push_hosts(&mut main.helm, &listed, &[9], main.cx);
    main.assert_menu_guard();
}

/// Why this matters: the list sits above the sessions, so a row coming or going moves every session menu's button,
/// while progress repaints in place (R-M37S7: changes in what it draws close the session menus below it, while a
/// progress tick does not; old cases "progress-only publications preserve an open session menu", "attention insertion
/// and removal retire existing compact session menus" and, shared with bulk marking, "host attention movement closes
/// the marked menu and reopening remeasures"). Specified: b's row menu stays open through a progress tick of a working
/// row; a new unreachable host closes it; reopened, it sits beside b's moved button as it did before; the marked menu
/// likewise closes when that host leaves and reopens at its toggle's new place.
#[gpui::test]
fn menus_below_close_when_the_list_moves_and_stay_through_progress(cx: &mut TestAppContext) {
    let listed = [remote(5, "busy", connected())];
    let (mut fake, cx) = open(
        cx,
        &listed,
        &[setup_run(5, 0)],
        &[session("a"), session("b")],
        false,
    );
    // Tall enough that the menu never meets the window's bottom edge, which would hold it there rather than beside b.
    cx.simulate_resize(size(px(900.), px(1100.)));
    test_support::settle(cx);
    test_support::click(cx, "session-menu-b");
    let beside = offset(cx, "session-menu", "session-menu-b");
    push_run(&mut fake, setup_run(5, 1), cx);
    assert!(any_open(cx), "a progress tick keeps the menu");

    let mut grown = listed.to_vec();
    grown.push(remote(9, "down", unreachable()));
    let before = test_support::bounds(cx, "session-menu-b");
    push_hosts(&mut fake, &grown, &[], cx);
    assert!(!any_open(cx), "a new row closes the menu");
    assert_ne!(
        test_support::bounds(cx, "session-menu-b"),
        before,
        "the premise: b moved"
    );
    test_support::click(cx, "session-menu-b");
    let again = offset(cx, "session-menu", "session-menu-b");
    assert!(
        same_place(again, beside),
        "{again:?} vs {beside:?}: menu {:?}, button {:?}",
        test_support::bounds(cx, "session-menu"),
        test_support::bounds(cx, "session-menu-b")
    );
    test_support::keys(cx, "escape");

    let at = test_support::center(cx, "session-row-a");
    cx.simulate_click(
        at,
        Modifiers {
            control: true,
            ..Modifiers::default()
        },
    );
    test_support::settle(cx);
    test_support::click(cx, MENU_TOGGLE_ID);
    assert!(drawn(cx, MENU_ID), "the premise: the marked menu is open");
    let below = offset(cx, MENU_ID, MENU_TOGGLE_ID);
    push_hosts(&mut fake, &listed, &[9], cx);
    assert!(!drawn(cx, MENU_ID), "a row leaving closes the marked menu");
    test_support::click(cx, MENU_TOGGLE_ID);
    assert!(same_place(offset(cx, MENU_ID, MENU_TOGGLE_ID), below));
}

/// Why this matters: many hosts needing attention must not push the sessions off a small window (R-BTJAS: it "stays
/// visible while sessions scroll", and "Its own bounded row region scrolls when needed"); the old case "many attention
/// rows scroll above usable sessions in a short narrow sidebar". Specified: in a 420-pixel-high window with twelve
/// update rows under long aliases, the list is at most 280 pixels and 45% of the window high, a session row shows whole
/// below it, and the last row, below the rows' fold at first, is scrolled into the rows' visible part when Tab reaches
/// its open control, with the list itself not moving.
#[gpui::test]
fn many_rows_scroll_inside_a_bounded_list(cx: &mut TestAppContext) {
    let listed: Vec<HostView> = (20..32)
        .map(|id| {
            remote(
                id,
                &format!("host-{id}-{}", "long-alias-".repeat(5)),
                old_build(),
            )
        })
        .collect();
    let (_fake, cx) = open(cx, &listed, &[], &[session("a")], true);
    cx.simulate_resize(size(px(1024.), px(420.)));
    test_support::settle(cx);
    let list = test_support::bounds(cx, "host-attention-list");
    assert!(
        f32::from(list.size.height) <= 280. && f32::from(list.size.height) <= 0.45 * 420.,
        "{list:?}"
    );
    let row = test_support::bounds(cx, "session-row-a");
    assert!(
        row.top() >= list.bottom() && f32::from(row.bottom()) <= 420.,
        "{row:?} under {list:?}"
    );
    let body = test_support::bounds(cx, "host-attention-body");
    assert!(
        test_support::bounds(cx, "host-attention-row-31").top() >= body.bottom(),
        "the premise: the last row starts below the fold"
    );

    // From the rail's All (pressed already, so the click sends nothing), one press at a time, each with its frame, as a
    // user tabs; bounded so a broken Tab order fails rather than hangs.
    test_support::click(cx, "host-rail-all");
    test_support::settle(cx);
    for _ in 0..80 {
        if focused_id(cx).as_deref() == Some("host-attention-open-31") {
            break;
        }
        test_support::keys(cx, "tab");
        test_support::settle(cx);
    }
    assert_eq!(focused_id(cx).as_deref(), Some("host-attention-open-31"));
    let last = test_support::bounds(cx, "host-attention-row-31");
    assert!(
        last.top() >= body.top() && last.bottom() <= body.bottom(),
        "{last:?} in {body:?}"
    );
    assert_eq!(test_support::bounds(cx, "host-attention-list"), list);
}

/// Reopening the app starts the local supervisor. The attention list must point there
/// even with optional updates dismissed, without adding an amber edge or an Update button.
#[test]
fn a_missing_local_supervisor_points_to_reopening_farhelm() {
    use crate::hosts::tests::{LOCAL_DIAL_FAILURE, local_down};

    let local = host(1, "local", local_down(LOCAL_DIAL_FAILURE));
    let status = idle();
    let rows = classify([(&local, &status)], true);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].kind, Kind::Problem);
    assert!(rows[0].cue.is_none() && !rows[0].warnings.any());
    assert_eq!(
        rows[0].words,
        "Farhelm not running — quit and reopen Farhelm"
    );
}

/// A reboot can leave a remote Mac waiting for someone to choose Update. That's a
/// problem with Details, even with reminders dismissed. It doesn't warrant a version badge
/// or an amber edge. Confirmed absence still wins if the two signals occur together.
#[test]
fn a_stopped_remote_supervisor_points_to_update_without_an_update_row() {
    let state = crate::hosts::tests::remote_down();
    let host = remote(2, "build", state.clone());
    let status = idle();
    assert_eq!(crate::hosts::status::update_badge(&host, None, false), None);
    let rows = classify([(&host, &status)], true);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].kind, Kind::Problem);
    assert!(rows[0].cue.is_none() && !rows[0].warnings.any());
    assert_eq!(
        rows[0].words,
        "Farhelm not running — choose Update from this host's menu in Hosts"
    );
    let retrying = remote(
        2,
        "build",
        crate::hosts::tests::connecting(2, Some("Farhelm is not running")),
    );
    assert!(classify([(&retrying, &status)], false).is_empty());

    let mut gone = environment(2, "build", Provider::Container, state);
    gone.environment.as_mut().unwrap().confirmed_missing = true;
    let words = problem_words(&gone, &status).unwrap();
    assert!(
        words.contains("Delete container") && !words.contains("Update"),
        "{words}"
    );
}

/// The action comes last. Check both instructions fit beside Details at minimum width,
/// where a single truncated line would hide how to recover.
#[test]
fn stopped_host_advice_wraps_beside_details() {
    use farhelm_proto::ui_channel::SIDEBAR_WIDTH_RANGE;

    crate::launcher::view_tests::with_real_text_system(|cx| {
        let local = host(1, "local", crate::hosts::tests::local_down("refused"));
        let remote = remote(2, "build", crate::hosts::tests::remote_down());
        let (mut fake, cx) = open_main(
            cx,
            vec![
                listing(&[], &[]),
                preferences_state(Preferences {
                    sidebar_width: Some(*SIDEBAR_WIDTH_RANGE.start()),
                    welcome_seen: Some(true),
                    ..Preferences::default()
                }),
                hosts(&[local, remote]),
            ],
        );
        cx.simulate_resize(size(px(900.), px(700.)));
        answer_everything(&mut fake);
        test_support::settle(cx);
        let nodes = frame(cx);
        let bounds = |id| node(&nodes, id).unwrap().bounds;
        assert_eq!(
            bounds("sidebar").size.width,
            px(*SIDEBAR_WIDTH_RANGE.start() as f32)
        );
        for (id, words) in [
            (1, "Farhelm not running — quit and reopen Farhelm"),
            (
                2,
                "Farhelm not running — choose Update from this host's menu in Hosts",
            ),
        ] {
            let advice = texts_within(&nodes, &format!("host-attention-open-{id}"))
                .into_iter()
                .find(|line| line.text.as_ref() == words)
                .expect("the full advice");
            assert!(advice.bounds.size.height > px(24.));
            assert_eq!(advice.visible_bounds, advice.bounds);
            let details = node(&nodes, &format!("host-attention-details-{id}")).unwrap();
            assert!(advice.bounds.right() <= details.bounds.left());
            assert!(node(&nodes, &format!("host-attention-update-{id}")).is_none());
        }
        assert!(node(&nodes, "host-attention-always-update").is_none());
    });
}

// ---- Sandbox and container hosts in the window ----------------------------------------------------------------------

/// A long provider error can exceed the whole attention list. At minimum sidebar width
/// it wraps below the state, fits beside Details and scrolls by keyboard to the last line without
/// moving the heading. The bundled fonts give the test the app's actual line breaks.
#[test]
fn a_long_delete_failure_wraps_and_scrolls_in_a_narrow_sidebar() {
    use farhelm_proto::ui_channel::SIDEBAR_WIDTH_RANGE;

    let reason = "could not remove the volume because it was still in use ".repeat(10)
        + "by another container";
    let host = environment(2, "env", Provider::Container, deleting(Some(&reason)));
    let text_system = Arc::new(gpui_wgpu::CosmicTextSystem::new_without_system_fonts(
        assets::UI_FONT,
    ));
    let mut cx = HeadlessAppContext::with_asset_source(text_system, Arc::new(assets::Assets));
    cx.update(bootstrap::install).unwrap();
    let (mut fake, handle, events) = FakeHelm::new();
    let _connection = cx.update(|cx| crate::session::start(handle, events, None, cx));
    fake.connect(vec![
        listing(&[], &[]),
        preferences_state(Preferences {
            sidebar_width: Some(*SIDEBAR_WIDTH_RANGE.start()),
            welcome_seen: Some(true),
            ..Preferences::default()
        }),
        hosts(&[host]),
    ]);
    cx.run_until_parked();
    let window = cx
        .open_window(size(px(1000.), px(600.)), |window, cx| {
            let main = cx.new(|cx| MainView::new(window, cx));
            cx.new(|cx| Root::new(main, window, cx))
        })
        .unwrap();
    let draw = |cx: &mut HeadlessAppContext| {
        cx.update_window(window.into(), |_, window, cx| {
            window.set_driver_enabled(true);
            // The list asks for another frame for its height estimates.
            window.draw(cx).clear(cx);
            window.draw(cx).clear(cx);
            window.driver_nodes().to_vec()
        })
        .unwrap()
    };
    let before = draw(&mut cx);
    let bounds = |id| node(&before, id).unwrap().bounds;
    assert_eq!(
        bounds("sidebar").size.width,
        px(*SIDEBAR_WIDTH_RANGE.start() as f32)
    );
    let body = bounds("host-attention-body");
    let heading = bounds("host-attention-heading");
    let list = bounds("host-attention-list");
    assert!(
        list.size.height <= px(280.)
            && list.size.height <= bounds("session-list").size.height * 0.45,
        "{list:?}"
    );

    // The driver records a soft-wrapped paragraph as one string with the height of all
    // its lines. Its visible bounds are the part inside the scroll mask in this frame.
    let text = |nodes: &[gpui::DriverNode], words: &str| {
        texts_within(nodes, "host-attention-open-2")
            .into_iter()
            .find(|line| line.text.as_ref() == words)
            .unwrap_or_else(|| panic!("missing text: {words}"))
    };
    let state = text(&before, "Delete failed");
    let first = text(&before, &reason);
    assert!(first.bounds.top() >= state.bounds.bottom());
    assert!(first.bounds.size.height > body.size.height);
    assert!(first.bounds.right() <= bounds("host-attention-details-2").left());
    assert_eq!(first.visible_bounds.size.width, first.bounds.size.width);
    assert_eq!(first.visible_bounds.top(), first.bounds.top());
    assert!(first.visible_bounds.bottom() <= body.bottom());

    // A single tall row has no later sibling to tab to. It must scroll from its own control.
    let press = |cx: &mut HeadlessAppContext, key: &'static str| {
        cx.update_window(window.into(), |_, window, cx| {
            window.dispatch_keystroke(gpui::Keystroke::parse(key).unwrap(), cx);
        })
        .unwrap();
        cx.run_until_parked();
        draw(cx)
    };
    let focused =
        |nodes: &[gpui::DriverNode]| node(nodes, "host-attention-open-2").unwrap().flags.focused;
    let mut frame = before;
    for _ in 0..80 {
        if focused(&frame) {
            break;
        }
        frame = press(&mut cx, "tab");
    }
    assert!(focused(&frame));
    assert!(text(&frame, &reason).bounds.bottom() > body.bottom());
    let after = press(&mut cx, "end");
    let last = text(&after, &reason);
    assert!(
        last.bounds.bottom() <= body.bottom() && last.bounds.bottom() > body.top(),
        "{last:?} inside {body:?}"
    );
    assert_eq!(last.visible_bounds.bottom(), last.bounds.bottom());
    assert!(focused(&after));
    let home = press(&mut cx, "home");
    assert_eq!(
        text(&home, &reason).visible_bounds.top(),
        first.bounds.top()
    );
    assert_eq!(
        node(&after, "host-attention-heading").unwrap().bounds,
        heading
    );
}

/// A session-owned environment has no rail entry. Its attention row must show why deletion
/// failed and take the user to the right host for Retry, whether they press Details or the row.
#[gpui::test]
fn failed_deletes_show_the_reason_and_open_hosts_for_retry(cx: &mut TestAppContext) {
    let listed = [
        environment(
            2,
            "sandbox",
            Provider::Sandbox,
            deleting(Some("access denied")),
        ),
        environment(
            3,
            "container",
            Provider::Container,
            deleting(Some("volume busy")),
        ),
    ];
    let (mut fake, cx) = open(cx, &listed, &[], &[], true);
    for (id, alias, reason, open, details, toggle) in [
        (
            2,
            "sandbox",
            "access denied",
            "host-attention-open-2",
            "host-attention-details-2",
            "host-menu-toggle-2",
        ),
        (
            3,
            "container",
            "volume busy",
            "host-attention-open-3",
            "host-attention-details-3",
            "host-menu-toggle-3",
        ),
    ] {
        assert_eq!(row_ids(cx), [2, 3]);
        let nodes = frame(cx);
        let words = texts_within(&nodes, &format!("host-attention-row-{id}"));
        assert!(words.iter().any(|line| line.text == "Delete failed"));
        assert!(words.iter().any(|line| line.text == reason));
        assert!(!words.iter().any(|line| line.text == "Retry"));
        assert_eq!(label(&nodes, details), "Details");
        let name = format!("{alias}: Delete failed — {reason}; open Hosts for details");
        assert_eq!(label(&nodes, open), name);
        assert_eq!(hover_help(cx, open), Some(name));
        for target in [details, open] {
            test_support::click(cx, target);
            test_support::settle(cx);
            assert!(drawn(cx, "hosts-panel"));
            assert_eq!(focused_id(cx).as_deref(), Some(toggle));
            assert_eq!(sent(&mut fake), []);
            test_support::click(cx, "hosts-panel-toggle");
            test_support::settle(cx);
        }
    }
}

/// Provider errors are untrusted. The escaped reason must stay attached to the deletion
/// even when a credential warning shares the row and follows it in the spoken and hover text.
#[gpui::test]
fn delete_failures_are_escaped_in_the_row_name_and_help(cx: &mut TestAppContext) {
    let (mut fake, cx) = open(cx, &[], &[], &[], true);
    // Only single-line reasons use the standalone label. The next test covers the LF case.
    for &(raw, shown) in SPOOFING_CORPUS
        .iter()
        .filter(|(raw, _)| !raw.contains('\n'))
    {
        let host = troubled(2, deleting(Some(raw)), Some("delivery refused"), None);
        push_hosts(&mut fake, &[host], &[], cx);
        let open = "host-attention-open-2";
        let nodes = frame(cx);
        let name = format!(
            "env: Delete failed — {shown}; Credentials not delivered; open Hosts for details"
        );
        assert_eq!(label(&nodes, open), name);
        let painted = texts_within(&nodes, open);
        let bounds = |text: &str| {
            painted
                .iter()
                .find(|line| line.text.as_ref() == text)
                .unwrap_or_else(|| panic!("missing text: {text}"))
                .bounds
        };
        assert!(bounds("Delete failed").bottom() <= bounds(shown).top());
        assert!(bounds(shown).bottom() <= bounds("Credentials not delivered").top());
        assert_eq!(hover_help(cx, open), Some(name));
        assert!(
            texts_within(&frame(cx), "host-attention-help-2")
                .iter()
                .any(|line| paints_isolated(&line.text, shown)),
            "{shown}"
        );

        // Start the next hover from outside the row, even if the next reason fits the same space.
        let away = test_support::center(cx, crate::session_list::order::TITLE_ID);
        cx.simulate_mouse_move(away, None, Modifiers::none());
        test_support::advance(cx, crate::layers::HOVER_DELAY);
    }
}

/// The row and its tooltip draw the same failure through different paths. Both must show
/// the command output on separate lines and keep it together in the control's name.
#[test]
fn a_delete_failure_keeps_both_lines_in_the_row_name_and_help() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let host = troubled(
            2,
            deleting(Some("one\ntwo")),
            Some("delivery refused"),
            None,
        );
        let (_fake, cx) = open(cx, &[host], &[], &[], true);
        let open = "host-attention-open-2";
        let expected =
            "env: Delete failed — one\ntwo; Credentials not delivered; open Hosts for details";
        let nodes = frame(cx);
        assert_eq!(label(&nodes, open), expected);
        assert_eq!(hover_help(cx, open).as_deref(), Some(expected));
        let help = frame(cx);
        for painted in [
            texts_within(&nodes, open),
            texts_within(&help, "host-attention-help-2"),
        ] {
            let top = |part| {
                painted
                    .iter()
                    .find(|line| paints_isolated(&line.text, part))
                    .unwrap_or_else(|| panic!("missing {part:?} in {painted:?}"))
                    .bounds
                    .top()
            };
            assert!(top("one") < top("two"));
        }
    });
}

/// An empty error still means deletion failed. Keep Details available without adding an
/// empty reason line or leaving a dangling separator in the row's name.
#[gpui::test]
fn blank_delete_failures_omit_the_reason_line(cx: &mut TestAppContext) {
    let (mut fake, cx) = open(cx, &[], &[], &[], true);
    for blank in ["", " \t\n"] {
        let host = environment(2, "env", Provider::Sandbox, deleting(Some(blank)));
        let rows = classify([(&host, &idle())], false);
        assert_eq!(rows[0].kind, Kind::Problem);
        assert_eq!(rows[0].delete_failure, None);
        push_hosts(&mut fake, &[host], &[], cx);
        let nodes = frame(cx);
        assert_eq!(
            label(&nodes, "host-attention-open-2"),
            "env: Delete failed; open Hosts for details"
        );
        assert_eq!(label(&nodes, "host-attention-details-2"), "Details");
        assert_eq!(texts_within(&nodes, "host-attention-open-2").len(), 2);
    }
}

/// Connecting alone stays quiet, but an existing problem row must explain why
/// waiting won't help. Follow Details to the same advice on the folded Hosts row.
#[gpui::test]
fn missing_evidence_changes_problem_words_without_adding_rows(cx: &mut TestAppContext) {
    let mut listed = [
        host(1, "local", connected()),
        environment(
            2,
            "builder",
            Provider::Container,
            crate::hosts::tests::connecting(2, None),
        ),
    ];
    let machine = listed[1].environment.as_mut().unwrap();
    machine.running_state = farhelm_proto::EnvironmentRunningState::NotRunning;
    machine.confirmed_missing = true;
    let (mut fake, cx) = open(cx, &listed, &[], &[], true);
    assert!(!drawn(cx, "host-attention-list"));
    listed[1].credential_warning = Some("delivery failed".into());
    push_hosts(&mut fake, &listed, &[], cx);
    assert_eq!(row_ids(cx), [2]);
    let words = label(&frame(cx), "host-attention-open-2");
    assert!(words.contains("Container no longer exists"));
    assert!(words.contains("Delete container"));
    assert!(words.contains("Credentials not delivered"));
    assert_eq!(hover_help(cx, "host-attention-open-2"), Some(words));

    listed[1].credential_warning = None;
    listed[1].state = unreachable();
    push_hosts(&mut fake, &listed, &[], cx);
    let words = label(&frame(cx), "host-attention-open-2");
    assert!(words.contains("Delete container"));
    assert!(!words.contains("retrying"));
    test_support::click(cx, "host-attention-details-2");
    test_support::settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-toggle-2"));
    assert!(label(&frame(cx), "host-missing-2").contains("Delete container"));
    assert!(sent(&mut fake).is_empty());
}

/// The list must stop pointing at trouble once the machine recovers or goes away.
/// A stopped container comes before a sandbox being deleted. Both rows use
/// their aliases alone, including in hover help. Only the container offers
/// Details, which focuses its menu toggle in Hosts without sending a command.
/// Deletion has a bar, no progress card and no action. The sandbox leaving
/// the registry removes its row. The container reconnecting clears the list.
#[gpui::test]
fn environment_rows_offer_details_and_go_when_the_environment_recovers(cx: &mut TestAppContext) {
    let mut listed = vec![
        host(1, "local", connected()),
        environment(2, "sandbox", Provider::Sandbox, deleting(None)),
        environment(3, "container", Provider::Container, stopped()),
    ];
    let (mut fake, cx) = open(cx, &listed, &[], &[], true);
    assert_eq!(row_ids(cx), [3, 2]);
    let nodes = frame(cx);
    assert_eq!(
        label(&nodes, "host-attention-heading"),
        "2 hosts need attention"
    );
    let deleting_label = "sandbox: Deleting; open Hosts for details";
    assert_eq!(
        label(&nodes, "host-attention-open-3"),
        "container: Stopped; open Hosts for details"
    );
    assert_eq!(label(&nodes, "host-attention-open-2"), deleting_label);
    let present = |id: &str| node(&nodes, id).is_some();
    assert!(present("host-attention-details-3") && !present("host-attention-update-3"));
    assert!(present("host-attention-progress-2"));
    assert!(!present("host-attention-details-2") && !present("host-attention-update-2"));
    assert_eq!(
        hover_help(cx, "host-attention-open-2"),
        Some(deleting_label.to_owned())
    );
    assert!(
        node(&frame(cx), "host-card-2").is_none(),
        "no run, so no progress card"
    );

    test_support::click(cx, "host-attention-details-3");
    test_support::settle(cx);
    assert!(drawn(cx, "hosts-panel"));
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-toggle-3"));
    assert_eq!(sent(&mut fake), []);
    test_support::click(cx, "hosts-panel-toggle");
    test_support::settle(cx);
    assert_eq!(row_ids(cx), [3, 2], "the premise: back on Sessions");

    listed.remove(1);
    push_hosts(&mut fake, &listed, &[2], cx);
    assert_eq!(row_ids(cx), [3]);
    listed[1].state = connected();
    push_hosts(&mut fake, &listed, &[], cx);
    assert!(!drawn(cx, "host-attention-list"));
}

/// A container can keep stale tunnel health while reconnecting. Show the
/// failure under its alias with a Details action only while connected,
/// even if the helm reports the same failure throughout the reconnect.
#[gpui::test]
fn failed_tunnels_show_only_while_the_host_reads_connected(cx: &mut TestAppContext) {
    let mut listed = vec![
        host(1, "local", connected()),
        troubled(2, connected(), None, Some(tunnels_down())),
    ];
    let (mut fake, cx) = open(cx, &listed, &[], &[], true);
    assert_eq!(row_ids(cx), [2]);
    assert_eq!(
        label(&frame(cx), "host-attention-open-2"),
        "env: Tunnels failed; open Hosts for details"
    );
    assert!(drawn(cx, "host-attention-details-2"));

    listed[1].state = crate::hosts::tests::connecting(1, None);
    push_hosts(&mut fake, &listed, &[], cx);
    assert!(!drawn(cx, "host-attention-list"));
    listed[1].state = connected();
    push_hosts(&mut fake, &listed, &[], cx);
    assert_eq!(row_ids(cx), [2]);
}

/// A container used to show its transport coordinate in attention. The
/// user following Details must find the same recipe, place and suffix
/// in Hosts that identified the problem row, including on the Resume
/// button and in the hover help when the row is too narrow.
#[gpui::test]
fn an_environment_row_names_its_host_as_hosts_does(cx: &mut TestAppContext) {
    let mut container = listed_environment(Provider::Container);
    container.state = stopped();
    let (_fake, cx) = open(
        cx,
        &[host(1, "local", connected()), container],
        &[],
        &[],
        true,
    );
    assert_eq!(row_ids(cx), [2], "the premise: the container has a row");
    let texts: Vec<String> = texts_within(&frame(cx), "host-attention-row-2")
        .into_iter()
        .map(|text| crate::host_text::tests::painted_words(&text.text))
        .collect();
    assert!(
        texts.iter().any(|text| text.starts_with("dev container")),
        "{texts:?}"
    );
    assert!(
        !texts.iter().any(|text| text.starts_with("podman:")),
        "{texts:?}"
    );
    // The narrow sidebar may elide the suffix. Hover and assistive technology
    // get the whole label even then.
    assert!(
        label(&frame(cx), "host-attention-open-2")
            .contains("dev container on Build machine · a12f")
    );
    test_support::click(cx, "host-attention-details-2");
    test_support::settle(cx);
    assert!(
        label(&frame(cx), "host-menu-toggle-2").contains("dev container on Build machine · a12f")
    );
    assert_eq!(
        label(&frame(cx), "host-resume-2"),
        "Resume dev container on Build machine · a12f"
    );
    assert_eq!(
        hover_help(cx, "host-mark-2").as_deref(),
        Some("dev container on Build machine · a12f — Container on one of your container hosts")
    );
}
