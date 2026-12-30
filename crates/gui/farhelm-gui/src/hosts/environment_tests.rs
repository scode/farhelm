//! Tests of a sandbox's and a container's own host actions over the helm client's fake: Delete sandbox and Delete
//! container (which always ask), Retry on a failed deletion (which deletes again), a sandbox's Re-run of its failed
//! setup (the creation question, or none under Tensorlake's own skip), the deletion and rerun actions each refusing
//! while a session launch is in flight, and Resume (which never asks) and Suspend (which asks unless every session
//! there is known idle), which a launch elsewhere does not hold. One test puts an agent's approval card over Delete
//! sandbox's question.
//!
//! Most tests start from the Hosts panel's harness (`hosts/tests.rs`) over the reference hosts plus a Tensorlake
//! sandbox `gpubox` (4) and a container `crate-1` (5), in a column of the sidebar's width and a window as large as the
//! reference screens'. No test reaches a real provider: the fake helm answers every request.

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::provisioning::{ProvisioningOperation, RunStatus};
use farhelm_proto::recipes::RecipeSize;
use farhelm_proto::ui_channel::{
    Collection, CollectionState, HelmMarker, HostStateView, HostView, KeyedEntry, PREFERENCES_KEY,
    RefreshView, SessionList,
};
use gpui::{Modifiers, MouseButton, TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use crate::hosts::LAUNCH_IN_FLIGHT;
use crate::hosts::tests::{
    connected, connecting, host, hosts, open_panel_in_column, progress, reference_hosts, run,
    start_work,
};
use crate::launcher::launch_tests::launch_to;
use crate::operations::{OpKey, Work};
use crate::session;
use crate::session_list::environment_tests::{bash_session, idle, listing};
use crate::session_list::host_rail::tests::hover_help;
use crate::session_list::tests::{Fixture, session};
use crate::test_support::{
    self, any_open, center, click, focused_id, frame, keys, label, meta, one_command, settle,
};

// ---- Fixtures ------------------------------------------------------------------------------------------------------

/// The Tensorlake sandbox `gpubox` (host 4) in `state`, created from `rust-dev` at 2 CPUs and 4 GB.
pub(super) fn sandbox(state: HostStateView) -> HostView {
    let mut view = host(4, "tensorlake", state);
    view.name = "gpubox".into();
    view.alias = Some("gpubox".into());
    view.destination = Some("farhelm-host-k7q2@farhelm-host-k7q2.sandbox.invalid".into());
    view.environment = Some(farhelm_proto::EnvironmentHostView {
        name: "farhelm-host-k7q2".into(),
        place_name: None,
        target: farhelm_proto::LaunchTarget::Environment {
            recipe: "rust-dev".into(),
            place: farhelm_proto::Place::TensorlakeAccount,
        },
        setup_unfinished: false,
        confirmed_missing: false,
        running_state: crate::hosts::tests::running_state(&view.state),
        size: Some(RecipeSize {
            cpus: 2,
            memory_gb: 4,
            disk_gb: 20,
        }),
        tunnels: None,
    });
    view
}

/// The container `crate-1` (host 5), connected.
fn container() -> HostView {
    let mut view = host(5, "podman", connected());
    view.name = "crate-1".into();
    view
}

/// The preference row with both "without asking" preferences set to `on`: removing hosts and setting them up.
fn skip_everything(on: bool) -> CollectionState {
    CollectionState {
        collection: Collection::Preferences,
        meta: meta(&[PREFERENCES_KEY]),
        entries: vec![KeyedEntry {
            key: PREFERENCES_KEY.into(),
            value: json!({
                "skip_host_remove_confirmation": on,
                "skip_host_setup_confirmation": on,
            }),
        }],
    }
}

/// Whether the store holds both "without asking" preferences on, as [`skip_everything`] sets them: the premise of the
/// tests that show a question is asked anyway.
fn skips_both(cx: &mut VisualTestContext) -> bool {
    cx.update(|_, cx| {
        let preferences = session::current_store(cx).and_then(|store| {
            store
                .read(cx)
                .collections()
                .get::<farhelm_proto::ui_channel::Preferences>(PREFERENCES_KEY)
                .cloned()
        });
        preferences.is_some_and(|preferences| {
            preferences.skip_host_remove_confirmation == Some(true)
                && preferences.skip_host_setup_confirmation == Some(true)
        })
    })
}

/// The panel over the reference hosts, `gpubox` in `state`, `crate-1`, and `more`.
pub(crate) fn panel(
    cx: &mut TestAppContext,
    state: HostStateView,
    more: Vec<CollectionState>,
) -> (FakeHelm, &mut VisualTestContext) {
    let mut listed = reference_hosts();
    listed.push(sandbox(state));
    listed.push(container());
    let mut snapshot = vec![hosts(&listed)];
    snapshot.extend(more);
    let (helm, _, cx) = open_panel_in_column(cx, snapshot);
    cx.simulate_resize(size(px(1600.), px(1000.)));
    settle(cx);
    (helm, cx)
}

/// `gpubox` in `state`, as the helm pushes a change of its phase.
fn sandbox_changes(state: HostStateView) -> farhelm_proto::ui_channel::CollectionChanges {
    let view = sandbox(state);
    farhelm_proto::ui_channel::CollectionChanges {
        collection: Collection::Hosts,
        meta: meta(&["1", "2", "3", "4", "5"]),
        upsert: vec![KeyedEntry {
            key: HostView::key(view.id),
            value: serde_json::to_value(&view).expect("a host view encodes"),
        }],
        remove: Vec::new(),
    }
}

/// Push `gpubox` in `state` as the helm does when its phase changes.
fn push_sandbox(helm: &mut FakeHelm, state: HostStateView) {
    helm.push(sandbox_changes(state));
}

/// Whether the operation store holds no failure under host `id`'s key, so that nothing shows it later either.
fn nothing_recorded(cx: &mut VisualTestContext, id: &'static str) -> bool {
    cx.update(|_, cx| {
        session::current_operations(cx)
            .is_some_and(|operations| operations.read(cx).failure(&OpKey::host(id)).is_none())
    })
}

/// The labels of the open question's answers, in their drawn order.
fn answers(cx: &mut VisualTestContext) -> Vec<String> {
    frame(cx)
        .into_iter()
        .filter(|node| {
            node.element_id.as_deref().is_some_and(|id| {
                matches!(
                    id,
                    "prompt-cancel" | "prompt-alternative-0" | "prompt-confirm"
                )
            })
        })
        .filter_map(|node| node.label.map(|label| label.to_string()))
        .collect()
}

/// Every text run of a fresh frame joined, whitespace collapsed.
fn painted(cx: &mut VisualTestContext) -> String {
    frame(cx)
        .iter()
        .flat_map(|node| node.texts.iter().map(|text| text.text.to_string()))
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The work in flight on host `id`'s key.
fn work(cx: &mut VisualTestContext, id: &str) -> Option<Work> {
    cx.update(|_, cx| {
        session::current_operations(cx)?
            .read(cx)
            .in_flight(&OpKey::host(id))
    })
}

/// The helm's Tensorlake creation plan for `gpubox`'s rerun, under the one-use id `probe_id`.
pub(super) fn plan(probe_id: &str) -> Value {
    json!({
        "result": "tensorlake-provisionable",
        "probe_id": probe_id,
        "sandbox": "farhelm-host-k7q2",
        "destination": "farhelm-host-k7q2",
        "recipe": "rust-dev",
        "skip_authorized": true,
        "scope": {
            "recipe": "rust-dev", "place": { "kind": "tensorlake_account" }, "ownership": "standalone",
            "size": {"cpus": 2, "memory_gb": 4, "disk_gb": 20},
            "billed": true, "allow_build": false, "allow_prepare": false
        },
        "resources": { "cpus": 2, "memory_gb": 4, "disk_gb": 20 },
        "confirmation": "Create a Tensorlake sandbox\n1. Create the sandbox\n",
        "steps": {
            "lead": "Create a Tensorlake sandbox",
            "kept": null,
            "steps": [{ "id": "create-sandbox", "name": "Create the sandbox", "paths": [], "explanation": null }],
        },
    })
}

/// The Tensorlake account as `GET /api/tensorlake` answers it, with "Create Tensorlake sandboxes without asking" set to
/// `skips`.
pub(super) fn account(skips: bool) -> Value {
    json!({ "api_key_set": true, "create_without_asking": skips, "helm_tag": "fixture",
            "ssh_key": { "state": "not_created" } })
}

// ---- A machine's forwards ------------------------------------------------------------------------------------------

/// Why this matters: the old spec checked the row's status turn amber for a connected sandbox whose forwards failed
/// ("tunnel failures make a connected host amber"), since agents may work while their inference endpoint is
/// unreachable; the ink actually painted is what is tested, not the function that picks it. Specified: `gpubox`,
/// connected with its forwards failed, paints its row's status dot in the palette's amber (`warn`) and not its green
/// (`ok`), while its words stay "Connected".
#[gpui::test]
fn failed_forwards_paint_the_rows_status_amber(cx: &mut TestAppContext) {
    use farhelm_proto::{TunnelState, TunnelView};
    let mut gpubox = sandbox(connected());
    if let Some(binding) = gpubox.environment.as_mut() {
        binding.tunnels = Some(TunnelView {
            tunnels: Vec::new(),
            state: TunnelState::Failed {
                reason: "listen port taken".into(),
            },
        });
    }
    let mut listed = reference_hosts();
    listed.push(gpubox);
    let (_helm, _, cx) = open_panel_in_column(cx, vec![hosts(&listed)]);
    cx.simulate_resize(size(px(1600.), px(1000.)));
    settle(cx);
    assert_eq!(label(cx, "host-status-4").as_deref(), Some("Connected"));
    let status = frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some("host-status-4"))
        .expect("the row's status is drawn")
        .bounds;
    let palette = cx.update(|_, cx| crate::theme::palette(cx));
    let (scale, quads) = cx.update(|window, _| (window.scale_factor(), window.painted_quads()));
    let status = status.scale(scale);
    let inks: Vec<_> = quads
        .into_iter()
        .filter(|quad| {
            quad.bounds.origin.x >= status.origin.x
                && quad.bounds.origin.y >= status.origin.y
                && quad.bounds.bottom_right().x <= status.bottom_right().x
                && quad.bounds.bottom_right().y <= status.bottom_right().y
        })
        .map(|quad| quad.background)
        .collect();
    assert!(
        inks.contains(&gpui::Background::from(crate::theme::color(palette.warn))),
        "the dot paints amber"
    );
    assert!(
        !inks.contains(&gpui::Background::from(crate::theme::color(palette.ok))),
        "and not green"
    );
}

// ---- A machine's mark ----------------------------------------------------------------------------------------------

/// A container on this machine used to read as a remote host reached over SSH. The Hosts mark must name the
/// same provider as the session mark. Its help describes where the container runs or how Farhelm reaches the
/// sandbox, without repeating the badge label as a prefix.
#[gpui::test]
fn a_machines_mark_is_named_by_its_provider(cx: &mut TestAppContext) {
    let (_helm, cx) = panel(cx, connected(), Vec::new());
    assert_eq!(label(cx, "host-mark-4").as_deref(), Some("Sandbox"));
    assert_eq!(
        hover_help(cx, "host-mark-4").as_deref(),
        Some("Tensorlake sandbox, reached over SSH")
    );
    assert_eq!(label(cx, "host-mark-5").as_deref(), Some("Container"));
    assert_eq!(
        hover_help(cx, "host-mark-5").as_deref(),
        Some("Container on one of your container hosts")
    );
}

// ---- An approval card over the deletion ----------------------------------------------------------------------------

/// Why this matters (R-EN4P4, R-2J825, R-4PAGG): on Linux a click focuses the button it presses. Answering an agent's
/// card over a sandbox's Delete question put focus on the card, and once the card went, focus moved to the nearest
/// control under it, which was Delete sandbox; the user's next Enter then destroyed every session in the machine. The
/// question starts on Cancel so that Enter is harmless, and a card must not undo that.
///
/// It runs in the real main window with a real card, since where the card sits over the question decides which control is
/// nearest. Specified, where a click focuses controls: with `gpubox`'s Delete question open on Cancel and a request
/// arriving over it, a click on the card's Deny once its pause is over sends the Deny and leaves focus on Cancel, and so
/// does the card going; Enter then closes the question and deletes nothing.
#[gpui::test]
fn a_clicked_approval_card_leaves_a_machines_deletion_on_cancel(cx: &mut TestAppContext) {
    use crate::approvals::answers::ARM_DELAY;
    use crate::approvals::region_tests::{push, stop, waiting};
    use crate::session_list::host_rail::tests::answer_everything;

    let listed = [host(1, "local", connected()), sandbox(connected())];
    let (mut helm, cx) = crate::session_list::tests::open_main(
        cx,
        vec![
            crate::session_list::tests::listing(&["a"], &[session("a")]),
            crate::session_list::tests::preferences(&["a"], None),
            hosts(&listed),
            waiting(&[]),
        ],
    );
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
    cx.simulate_resize(size(px(1200.), px(700.)));
    settle(cx);
    answer_everything(&mut helm);

    let avatar = center(cx, "host-rail-host-4");
    cx.simulate_mouse_down(avatar, MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(avatar, MouseButton::Right, Modifiers::none());
    settle(cx);
    click(cx, "host-menu-delete");
    finish_listing(&mut helm, cx, 4);
    assert_eq!(answers(cx), ["Cancel", "Delete sandbox"]);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("prompt-cancel"),
        "premise: the question starts on Cancel"
    );

    push(&mut helm, &[stop("a", "box")], &[]);
    settle(cx);
    cx.executor().advance_clock(ARM_DELAY);
    settle(cx);
    click(cx, "approval-a-answer-deny");
    let (_, body) = one_command(&mut helm, Method::Post, "/api/approvals/a");
    assert_eq!(body, json!({ "answer": "deny" }), "the click answered");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));

    push(&mut helm, &[], &["a"]);
    settle(cx);
    assert_eq!(label(cx, "approval-region"), None, "the card is gone");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    keys(cx, "enter");
    assert!(!any_open(cx), "Enter closed the question");
    assert!(helm.commands().is_empty(), "and deleted nothing");
}

// ---- Delete sandbox and Delete container ---------------------------------------------------------------------------

/// Absence changes the advice even on a folded row. Following it must still
/// open the ordinary whole-machine question with Cancel focused, including
/// when setup never finished and the user skips ordinary Remove questions.
#[gpui::test]
fn a_missing_machine_points_to_confirmed_deletion_with_details_closed(cx: &mut TestAppContext) {
    use crate::session_list::environment_tests::{Provider, environment_host};
    for (provider, owned, noun) in [
        (Provider::Sandbox, false, "sandbox"),
        (Provider::Sandbox, true, "sandbox"),
        (Provider::Container, true, "container"),
    ] {
        let mut app = cx.new_app();
        let mut view = environment_host(provider, connecting(1, None));
        view.is_session_owned = owned;
        let environment = view.environment.as_mut().unwrap();
        environment.setup_unfinished = !owned;
        environment.running_state = farhelm_proto::EnvironmentRunningState::NotRunning;
        environment.confirmed_missing = true;
        let (mut helm, _, cx) =
            open_panel_in_column(&mut app, vec![hosts(&[view]), skip_everything(true)]);
        let nodes = frame(cx);
        assert!(!crate::hosts::tests::details_switch(&nodes));
        assert!(crate::hosts::tests::details(&nodes, 2).is_empty());
        assert_eq!(label(cx, "host-status-2").as_deref(), Some("Connecting"));
        let message = label(cx, "host-missing-2").unwrap();
        assert!(
            message
                .to_lowercase()
                .contains(&format!("{noun} no longer exists"))
        );
        assert!(message.contains(&format!("Open this host’s menu and choose Delete {noun}.")));
        click(cx, "host-menu-toggle-2");
        assert_eq!(
            label(cx, "host-menu-delete"),
            Some(format!("Delete {noun}"))
        );
        click(cx, "host-menu-delete");
        finish_listing(&mut helm, cx, 2);
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
        keys(cx, "enter");
        assert!(!any_open(cx));
        assert!(helm.commands().is_empty());
    }
}

/// An empty listing releases Delete without weakening its permanent warning.
/// The fake helm serializes replies, so settle this before the next command.
fn finish_listing(helm: &mut FakeHelm, cx: &mut VisualTestContext, host: i64) {
    let (read, _) = one_command(helm, Method::Get, &format!("/api/sessions?host={host}"));
    helm.reply(read, 200, Some(listing(&[], false)));
    settle(cx);
}

/// A click meant for the checking screen must not delete the environment
/// before the frame with its session names reaches the user.
#[gpui::test]
fn delete_waits_for_the_frame_with_session_names(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx, connected(), Vec::new());
    click(cx, "host-menu-toggle-4");
    click(cx, "host-menu-delete");
    let (read, _) = one_command(&mut helm, Method::Get, "/api/sessions?host=4");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    test_support::show_next_frame(cx);
    helm.reply(
        read,
        200,
        Some(listing(&on_gpubox([idle("a").title("First")]), false)),
    );
    settle(cx);
    // Raw input preserves the interval between drawing and presenting.
    let at = center(cx, "prompt-confirm");
    cx.simulate_click(at, Modifiers::none());
    test_support::check(cx);
    assert!(helm.commands().is_empty());
    test_support::show_next_frame(cx);
    assert_eq!(
        label(cx, "host-known-sessions").as_deref(),
        Some("Known sessions: First")
    );
    click(cx, "prompt-confirm");
    one_command(&mut helm, Method::Delete, "/api/hosts/4");
}

/// A failed read cannot establish that the sandbox is empty. Keep the
/// warning and let the user decide whether to proceed without names.
#[gpui::test]
fn delete_after_listing_failure_keeps_the_warning(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx, connected(), Vec::new());
    click(cx, "host-menu-toggle-4");
    click(cx, "host-menu-delete");
    let (read, _) = one_command(&mut helm, Method::Get, "/api/sessions?host=4");
    let before = label(cx, "host-remove-explanation").unwrap();
    helm.reply(read, 503, Some(json!("unavailable")));
    settle(cx);
    assert_eq!(label(cx, "host-remove-explanation"), Some(before));
    assert!(label(cx, "host-checking-sessions").is_none());
    assert!(label(cx, "host-known-sessions").is_none());
    click(cx, "prompt-confirm");
    one_command(&mut helm, Method::Delete, "/api/hosts/4");
}

/// The sidebar can contain only another host's sessions. Both questions
/// must use the fresh listing, including its evidence of omitted rows.
#[gpui::test]
fn host_confirmations_name_sessions_outside_the_sidebar(cx: &mut TestAppContext) {
    let sidebar = crate::session_list::tests::listing(&["other"], &[session("other").host(2)]);
    let (mut helm, cx) = panel(cx, connected(), vec![sidebar]);
    let rows = on_gpubox([
        idle("a").title("Fix login"),
        idle("b").title(""),
        idle("c").title("C"),
        idle("d").title("D"),
        idle("e").title("E"),
        idle("f").title("F"),
    ]);
    click(cx, "host-menu-toggle-4");
    click(cx, "host-menu-delete");
    let (read, _) = one_command(&mut helm, Method::Get, "/api/sessions?host=4");
    helm.reply(read, 200, Some(listing(&rows, false)));
    settle(cx);
    assert_eq!(
        label(cx, "host-known-sessions").as_deref(),
        Some("Known sessions: Fix login, b, C, D, E, and 1 more")
    );
    keys(cx, "escape");
    click(cx, "host-menu-toggle-5");
    click(cx, "host-menu-delete");
    let (read, _) = one_command(&mut helm, Method::Get, "/api/sessions?host=5");
    helm.reply(
        read,
        200,
        Some(listing(
            &[idle("container").host(5).title("Container work")],
            false,
        )),
    );
    settle(cx);
    assert_eq!(
        label(cx, "host-known-sessions").as_deref(),
        Some("Known sessions: Container work")
    );
    keys(cx, "escape");
    suspend_read(cx, &mut helm, 200, listing(&rows, true));
    assert_eq!(
        label(cx, "host-known-sessions").as_deref(),
        Some("Known sessions: Fix login, b, C, D, E, and more")
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
}

/// Long names can push the warning out of view. Tab must still reach
/// the scrollable question before the user answers it.
#[test]
fn suspend_names_are_keyboard_scrollable() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (mut helm, cx) = panel(cx, connected(), Vec::new());
        let rows = on_gpubox(
            ["a", "b", "c", "d", "e"].map(|id| idle(id).title(&"long title ".repeat(20))),
        );
        suspend_read(cx, &mut helm, 200, listing(&rows, true));
        cx.simulate_resize(size(px(720.), px(400.)));
        settle(cx);
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
        let nodes = frame(cx);
        let names = nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some("host-known-sessions"))
            .expect("the listing was drawn");
        assert!(names.bounds.bottom() > crate::test_support::bounds(cx, "prompt-body").bottom());
        for _ in 0..4 {
            keys(cx, "tab");
            if focused_id(cx).as_deref() == Some("prompt-body-stop") {
                break;
            }
        }
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-body-stop"));
    });
}

/// Hosts must warn about both irreversible deletion and a possible leftover. The GUI can't tell from the
/// sandbox name alone whether the helm has a record that lets it delete the sandbox.
///
/// Even with "Remove hosts without asking" on, both outcomes appear on screen and in the accessible name.
/// Focus starts on Cancel.
/// Cancel sends nothing. Confirming sends the ordinary host Delete without consent to forget a tracked sandbox.
#[gpui::test]
fn delete_sandbox_always_asks_naming_the_sandbox_and_what_goes_with_it(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx, connected(), vec![skip_everything(true)]);
    assert!(
        skips_both(cx),
        "the premise: removing and setting up hosts without asking are on"
    );
    click(cx, "host-menu-toggle-4");
    assert_eq!(
        label(cx, "host-menu-delete").as_deref(),
        Some("Delete sandbox")
    );
    assert!(
        painted(cx).contains("Terminate this Tensorlake sandbox and delete its snapshots"),
        "the item says what it removes"
    );
    assert_eq!(label(cx, "host-menu-remove"), None, "no Remove beside it");
    click(cx, "host-menu-delete");
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Delete sandbox · gpubox"),
        "it asked, though removing hosts without asking is on"
    );
    let text = painted(cx);
    let explanation = label(cx, "host-remove-explanation").unwrap_or_default();
    for shown in [
        "farhelm-host-k7q2",
        "Delete the whole sandbox? Every session, running process, file, checkout, unpushed change and snapshot in \
         it will be permanently removed, except any snapshot that a recipe on this helm \
         uses as its base. This cannot be undone.",
        "If Farhelm has neither a sandbox ID nor a pending creation request, it removes only this host entry. \
         Check Tensorlake for leftover sandboxes in case a crash or an older version lost the record.",
    ] {
        assert!(text.contains(shown), "{shown:?} is drawn: {text}");
        assert!(
            explanation.contains(shown),
            "{shown:?} reaches a screen reader: {explanation}"
        );
    }
    assert_eq!(
        answers(cx),
        ["Cancel", "Delete sandbox: checking for known sessions."]
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    let (read, _) = one_command(&mut helm, Method::Get, "/api/sessions?host=4");
    assert!(label(cx, "host-checking-sessions").is_some());
    click(cx, "prompt-confirm");
    assert!(helm.commands().is_empty(), "Delete waits for the listing");
    click(cx, "prompt-cancel");
    assert!(!any_open(cx), "Cancel closed the question");
    helm.reply(read, 200, Some(listing(&on_gpubox([idle("late")]), false)));
    settle(cx);
    assert!(!any_open(cx), "a late listing cannot reopen the question");
    assert!(helm.commands().is_empty(), "Cancel kept the host");

    click(cx, "host-menu-toggle-4");
    click(cx, "host-menu-delete");
    finish_listing(&mut helm, cx, 4);
    click(cx, "prompt-confirm");
    let (_, body) = one_command(&mut helm, Method::Delete, "/api/hosts/4");
    assert_eq!(body, Value::Null);
    assert_eq!(work(cx, "4"), Some(Work::RemoveHost));
}

/// Why this matters: a deletion still running at the helm's reply bound destroys the machine all the same. A question
/// that stayed up saying it couldn't, beside a Cancel that promises to keep the host, would be wrong about an
/// irreversible action (R-TRBNN). A real refusal still has to stay where the user answered.
///
/// Specified: a 409 to Delete sandbox keeps the question up with the helm's words. Pressed again, the question stays up
/// while the helm pushes the host as being deleted. Answered 504, it closes with nothing under the row and nothing
/// recorded under the host's key, and the row reads "Deleting…".
#[gpui::test]
fn a_deletion_the_helm_answers_at_its_bound_closes_the_question(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx, connected(), Vec::new());
    click(cx, "host-menu-toggle-4");
    click(cx, "host-menu-delete");
    finish_listing(&mut helm, cx, 4);
    click(cx, "prompt-confirm");
    let (refused, _) = one_command(&mut helm, Method::Delete, "/api/hosts/4");
    let busy = "host 4 is busy with a setup";
    helm.reply(refused, 409, Some(json!(busy)));
    settle(cx);
    assert!(any_open(cx), "a refusal keeps the question up");
    assert_eq!(
        label(cx, "host-remove-refused"),
        Some(format!("Couldn't remove this host: {busy}"))
    );

    click(cx, "prompt-confirm");
    let (late, _) = one_command(&mut helm, Method::Delete, "/api/hosts/4");
    push_sandbox(&mut helm, HostStateView::Deleting { failure: None });
    settle(cx);
    assert!(any_open(cx), "the question waits for the helm's answer");
    let words = "Deleting the sandbox didn't finish within 20 seconds. It's still in progress. \
                 If it fails, check Notifications or Hosts for the reason.";
    helm.reply(late, 504, Some(json!(words)));
    settle(cx);
    assert!(
        !any_open(cx),
        "the deletion carries on, so the question closed"
    );
    assert_eq!(label(cx, "host-error-4"), None, "the row shows no failure");
    assert!(nothing_recorded(cx, "4"));
    assert_eq!(label(cx, "host-status-4").as_deref(), Some("Deleting…"));
}

/// The helm's reason in a refusal that offers to forget `gpubox`'s sandbox.
const NOT_SEEN: &str = "The saved Tensorlake API key can't see sandbox farhelm-host-k7q2";

/// Refuse the Delete out for `gpubox` with the offer to forget its sandbox. Returns the path it went out on.
fn offer_to_forget(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> String {
    let commands = helm.commands();
    assert_eq!(commands.len(), 1, "one Delete is out: {commands:?}");
    assert_eq!(commands[0].method, Method::Delete);
    helm.reply_marked(
        commands[0].id,
        409,
        vec![HelmMarker::TensorlakeForget],
        Some(json!(NOT_SEEN)),
    );
    settle(cx);
    commands[0].path.clone()
}

/// Why this matters: a sandbox made with a key that is gone for good could otherwise never leave the list, and one that
/// may still cost money must not leave it without a warning (R-ZSN74). A held or repeated Enter from the first answer
/// must not give the second.
///
/// Specified: the marked refusal of Delete sandbox puts "Forget sandbox · gpubox" in the first question's place, with
/// the sandbox's name, the helm's reason, the way out and the warning, and focus on Cancel. Enter there keeps the host,
/// sends nothing and gives focus back to the row's toggle, where it was before the first question. Asked again, Forget
/// sandbox repeats the Delete with the consent. If that fails for another reason, the question stays with it.
#[gpui::test]
fn a_sandbox_no_key_can_confirm_is_forgotten_only_after_a_second_question(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx, connected(), Vec::new());
    for forget in [false, true] {
        click(cx, "host-menu-toggle-4");
        click(cx, "host-menu-delete");
        finish_listing(&mut helm, cx, 4);
        click(cx, "prompt-confirm");
        assert_eq!(offer_to_forget(&mut helm, cx), "/api/hosts/4");
        assert_eq!(
            label(cx, "prompt").as_deref(),
            Some("Forget sandbox · gpubox")
        );
        assert_eq!(answers(cx), ["Cancel", "Forget sandbox"]);
        assert_eq!(
            label(cx, "host-remove-explanation"),
            Some(format!(
                "Forget farhelm-host-k7q2? {NOT_SEEN}. Farhelm can't confirm that this sandbox and its snapshots were \
                 deleted. If you save a key that can see it, Farhelm can delete it. Forget sandbox tries the deletion \
                 once more with the currently saved key. If that still can't be confirmed, Farhelm forgets this host \
                 and its sessions, and the sandbox and its snapshots may still exist and cost money. Check your \
                 Tensorlake account."
            ))
        );
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
        assert_eq!(work(cx, "4"), None, "nothing is out while it asks");
        if !forget {
            keys(cx, "enter");
            assert!(!any_open(cx), "Enter is Cancel here");
            assert!(helm.commands().is_empty(), "and keeps the host");
            assert_eq!(focused_id(cx).as_deref(), Some("host-menu-toggle-4"));
        }
    }
    click(cx, "prompt-confirm");
    let (id, body) = one_command(
        &mut helm,
        Method::Delete,
        "/api/hosts/4?forget_tensorlake=true",
    );
    assert_eq!(body, Value::Null);
    assert_eq!(work(cx, "4"), Some(Work::RemoveHost));
    helm.reply(id, 503, Some(json!("Tensorlake did not answer")));
    settle(cx);
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Forget sandbox · gpubox"),
        "an outage does not end the question"
    );
    assert_eq!(
        label(cx, "host-remove-refused").as_deref(),
        Some("Couldn't remove this host: Tensorlake did not answer")
    );
}

/// Why this matters: a result that arrives after the user moved on may open nothing (R-DJG9G), or their next Enter
/// would answer a question about money they never read. The offer must still be reachable.
///
/// Specified: Shift-Tab while Delete sandbox is out, then the marked refusal: the first question stays, with the
/// helm's reason and focus where the user put it. Pressing Delete sandbox again gets the same refusal and now asks.
#[gpui::test]
fn the_offer_to_forget_waits_for_a_user_who_moved_on(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx, connected(), Vec::new());
    click(cx, "host-menu-toggle-4");
    click(cx, "host-menu-delete");
    finish_listing(&mut helm, cx, 4);
    click(cx, "prompt-confirm");
    keys(cx, "shift-tab");
    let put = focused_id(cx);
    offer_to_forget(&mut helm, cx);
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Delete sandbox · gpubox"),
        "the first question stays"
    );
    assert_eq!(
        label(cx, "host-remove-refused"),
        Some(format!("Couldn't remove this host: {NOT_SEEN}"))
    );
    assert_eq!(focused_id(cx), put, "focus stays where the user put it");

    click(cx, "prompt-confirm");
    assert_eq!(
        offer_to_forget(&mut helm, cx),
        "/api/hosts/4",
        "the retry carries no consent"
    );
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Forget sandbox · gpubox")
    );
}

/// Why this matters: a container's deletion is the same command in the container's own words, which come from one
/// exhaustive per-provider module rather than a comparison of providers here.
///
/// Specified: `crate-1`'s menu offers "Delete container", and its question reads "Delete container · crate-1" with
/// "Delete the whole container? … This cannot be undone." and the answer "Delete container".
#[gpui::test]
fn a_containers_menu_offers_delete_container_in_its_own_words(cx: &mut TestAppContext) {
    let (_helm, cx) = panel(cx, connected(), Vec::new());
    click(cx, "host-menu-toggle-5");
    assert_eq!(
        label(cx, "host-menu-delete").as_deref(),
        Some("Delete container")
    );
    click(cx, "host-menu-delete");
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Delete container · crate-1")
    );
    assert!(painted(cx).contains(
        "Delete the whole container? Every session, running process, file, checkout and unpushed change in it will \
         be permanently removed. This cannot be undone."
    ));
    assert_eq!(
        answers(cx),
        ["Cancel", "Delete container: checking for known sessions."]
    );
}

/// Why this matters: R-4PAGG starts a confirmation that irreversibly deletes a disposable sandbox or container host on
/// Cancel, since a machine's deletion destroys everything in it. The old dialog started on its Delete, so a habitual
/// Enter deleted the machine; this pins that start for every provider, where an SSH host's Remove, which only forgets
/// the entry, keeps focus on Remove (`hosts/remove/tests.rs`,
/// `remove_asks_naming_the_host_its_destination_and_what_removal_keeps`).
///
/// Specified: for `gpubox` (Delete sandbox) and `crate-1` (Delete container) in turn, the menu's Delete opens the
/// question with focus on Cancel, and Enter closes it with nothing sent.
#[gpui::test]
fn a_machines_deletion_starts_on_cancel_and_enter_keeps_it(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx, connected(), Vec::new());
    // The selectors are literal because the test bridge's click takes a `'static` selector.
    for (id, toggle) in [("4", "host-menu-toggle-4"), ("5", "host-menu-toggle-5")] {
        click(cx, toggle);
        click(cx, "host-menu-delete");
        finish_listing(&mut helm, cx, id.parse().unwrap());
        assert!(any_open(cx), "host {id}: the question opened");
        // Confirm is enabled here, since the menu's Delete and the question's confirm read the same offer, so the start
        // on Cancel is the deletion's rule and not the one for a disabled confirm, which would also start there.
        assert_eq!(
            focused_id(cx).as_deref(),
            Some("prompt-cancel"),
            "host {id}: focus starts on Cancel"
        );
        keys(cx, "enter");
        assert!(!any_open(cx), "host {id}: Enter answered Cancel");
        assert!(helm.commands().is_empty(), "host {id}: nothing was sent");
    }
}

/// Why this matters: a deletion is a host registry change, which the migration keeps out of the way of a session
/// launch, with a reason rather than a disabled item.
///
/// Specified: with a launcher `Launch` in flight, Delete sandbox's answer sends nothing and the question says "Delete
/// sandbox gpubox: not started, a session launch is in progress; try again when it finishes".
#[gpui::test]
fn delete_sandbox_refuses_during_a_launch(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx, connected(), Vec::new());
    click(cx, "host-menu-toggle-4");
    click(cx, "host-menu-delete");
    finish_listing(&mut helm, cx, 4);
    start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
    click(cx, "prompt-confirm");
    assert!(helm.commands().is_empty(), "no deletion was sent");
    assert_eq!(
        label(cx, "host-remove-not-started"),
        Some(format!("Delete sandbox gpubox: {LAUNCH_IN_FLIGHT}"))
    );
}

// ---- Retry on a failed deletion ------------------------------------------------------------------------------------

/// A failed deletion may leave a sandbox and its snapshots billing. The recommended menu command must
/// retry deletion rather than reconnect to a sealed Farhelm. The helm answers
/// it within its reply bound, so a deletion still running then has not failed again and must not read as if it had.
///
/// Specified: on `gpubox` shown "Delete failed", the row's details say Farhelm could not finish deleting the sandbox
/// and its snapshots with the provider's reason; Retry is described "Finish the deletion" and sends
/// `POST /api/hosts/4/retry-delete` under the host's key. A 504 opens nothing and leaves nothing under the row or
/// recorded under the host's key, while a 500 to the next Retry opens "Retry host · gpubox" with the helm's words.
#[gpui::test]
fn retry_on_a_failed_deletion_deletes_again_and_a_late_answer_carries_on(cx: &mut TestAppContext) {
    let failed = HostStateView::Deleting {
        failure: Some("Tensorlake refused the termination".into()),
    };
    let (mut helm, cx) = panel(cx, failed, Vec::new());
    click(cx, "host-details-toggle");
    // The machine's line is the row's first detail, the destination behind the alias next; the deletion's evidence
    // follows them.
    assert_eq!(
        label(cx, "host-detail-4-2").as_deref(),
        Some(
            "Couldn't finish deleting this sandbox and its snapshots — some may still exist and keep billing: Tensorlake refused the termination"
        )
    );
    assert_eq!(
        label(cx, "host-detail-4-3").as_deref(),
        Some("Choose Retry from this host's menu in Hosts to try deleting it again.")
    );
    click(cx, "host-menu-toggle-4");
    assert!(painted(cx).contains("Finish the deletion"));
    click(cx, "host-menu-retry");
    let (id, body) = one_command(&mut helm, Method::Post, "/api/hosts/4/retry-delete");
    assert_eq!(body, Value::Null);
    assert_eq!(work(cx, "4"), Some(Work::RetryHost));
    // The helm's own words for a retry still running at its bound (`retry_delete_carries_on`).
    let words = "retrying the deletion did not finish within 20 seconds; it carries on, and the host's state in the \
                 hosts list will show the result";
    helm.reply(id, 504, Some(json!(words)));
    settle(cx);
    assert!(!any_open(cx), "the 504 is no failure");
    assert_eq!(label(cx, "host-error-4"), None, "the row shows no failure");
    assert!(nothing_recorded(cx, "4"));

    click(cx, "host-menu-toggle-4");
    click(cx, "host-menu-retry");
    let (id, _) = one_command(&mut helm, Method::Post, "/api/hosts/4/retry-delete");
    let failure = "the helm's database refused\ndisk full";
    helm.reply(id, 500, Some(json!(failure)));
    settle(cx);
    assert_eq!(
        label(cx, "host-refusal-title").as_deref(),
        Some("Retry host · gpubox")
    );
    super::tests::assert_diagnostic(&frame(cx), "host-refusal-reason", failure);
}

/// Why this matters: when a deletion fails, Retry keeps its name and place, but what it does turns from a reconnect into
/// finishing the deletion, and a sandbox's files and sessions go with that. Suspend and Update go at the same time, so
/// this does not show that Retry's changed line alone would close the menu; it shows that the menu a user could press
/// that Retry in closes, by itself, with no press (R-2805S). Specified: with connected `gpubox`'s menu open, its
/// deletion failing closes the menu and sends nothing; the menu opened again offers "Finish the deletion".
#[gpui::test]
fn a_failed_deletion_closes_the_menu_opened_before_it(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx, connected(), Vec::new());
    click(cx, "host-menu-toggle-4");
    assert!(
        painted(cx).contains("Try the connection again"),
        "the premise"
    );
    push_sandbox(
        &mut helm,
        HostStateView::Deleting {
            failure: Some("Tensorlake refused the termination".into()),
        },
    );
    settle(cx);
    assert!(!test_support::any_open(cx), "the menu closed");
    assert!(helm.commands().is_empty());
    click(cx, "host-menu-toggle-4");
    assert!(painted(cx).contains("Finish the deletion"));
}

/// Why this matters: a press can arrive after the helm's push and before the redraw that shows it (R-G9KB0). A Retry
/// drawn as a reconnect would then destroy the sandbox's machine again, which the user did not ask for with that press.
/// Another window can also have started the deletion, or started it again, and then the row offers no Retry at all.
/// Specified: `gpubox`'s menu is open and shows what Retry does. The store takes a failed deletion where the sandbox was
/// connected, or a deletion under way where it was connected or its deletion had failed, and Retry is pressed before the
/// redraw. The press reaches Retry, which closes the menu, and nothing is sent, not even the thing that was drawn.
#[gpui::test]
fn a_retry_pressed_before_the_redraw_does_nothing_once_its_meaning_changed(
    cx: &mut TestAppContext,
) {
    let failed = || HostStateView::Deleting {
        failure: Some("Tensorlake refused the termination".into()),
    };
    let deleting = || HostStateView::Deleting { failure: None };
    let (mut helm, cx) = panel(cx, connected(), Vec::new());
    for (drawn, words, now) in [
        (connected(), "Try the connection again", failed()),
        (connected(), "Try the connection again", deleting()),
        (failed(), "Finish the deletion", deleting()),
    ] {
        push_sandbox(&mut helm, drawn);
        settle(cx);
        click(cx, "host-menu-toggle-4");
        test_support::show_next_frame(cx);
        assert!(painted(cx).contains(words), "the premise: drawn as {words}");
        let retry = test_support::center(cx, "host-menu-retry");
        let changes = farhelm_helm_client::collections::decode_changes(sandbox_changes(now));
        cx.update(|window, cx| {
            let store = session::current_store(cx).unwrap();
            store.update(cx, |store, cx| store.apply(&changes.unwrap(), cx));
            test_support::click_before_redraw(retry, window, cx);
            // The changed menu closes itself too, but only once it is drawn, so this shows that the press landed.
            assert!(
                !crate::layers::any_open(window, cx),
                "{words}: Retry closed the menu"
            );
        });
        settle(cx);
        assert!(helm.commands().is_empty(), "{words}: nothing was sent");
    }
}

// ---- A sandbox's Re-run --------------------------------------------------------------------------------------------

/// MenuItem's painted line is part of its accessible description, and the driver exposes only the painted one. Look
/// under Re-run so a warning elsewhere on the panel cannot satisfy this.
fn rerun_note(nodes: &[gpui::DriverNode]) -> &gpui::DriverText {
    let item = nodes
        .iter()
        .position(|node| node.element_id.as_deref() == Some("host-menu-rerun"))
        .expect("the failed setup offers Re-run");
    nodes
        .iter()
        .filter(|node| {
            std::iter::successors(node.parent, |index| nodes[*index].parent)
                .any(|index| index == item)
        })
        .flat_map(|node| &node.texts)
        .find(|line| line.text.contains("SSH key"))
        .expect("Re-run describes the SSH key before the probe")
}

/// The extra lines in the Re-run description must fit in the menu even at minimum window size.
/// Opening the menu to read them cannot itself start the probe.
#[test]
fn the_smallest_window_shows_the_key_warning_inside_rerun() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (mut helm, cx) = failed_setup(cx, Vec::new());
        cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
        settle(cx);
        click(cx, "host-menu-toggle-4");
        let nodes = frame(cx);
        let note = rerun_note(&nodes);
        crate::hosts::tests::assert_key_disclosure(&note.text);
        assert_eq!(
            note.visible_bounds, note.bounds,
            "the key warning is not clipped"
        );
        let item = crate::test_support::bounds(cx, "host-menu-rerun");
        assert!(
            note.bounds.is_contained_within(&item),
            "the warning fits inside Re-run: {:?} in {item:?}",
            note.bounds
        );
        let viewport = gpui::Bounds::new(
            gpui::point(px(0.), px(0.)),
            crate::bootstrap::MIN_WINDOW_SIZE,
        );
        assert!(item.is_contained_within(&viewport), "Re-run at {item:?}");
        assert!(helm.commands().is_empty());
    });
}

/// Re-run can generate a key before a confirmation could warn about it. Check the menu before pressing Re-run, then
/// answer the press-time account read, which sends the setup probe.
///
/// The probe waits for no other command, and the helm reads the saved key and the "without asking" setting during it.
/// It therefore has to follow the read's answer, which comes after every save sent before the press (R-PW287). Until
/// then the host's key is held, so nothing else can start on the host.
fn rerun_probe(cx: &mut VisualTestContext, helm: &mut FakeHelm, skips_at_press: bool) -> u64 {
    click(cx, "host-menu-toggle-4");
    crate::hosts::tests::assert_key_disclosure(&rerun_note(&frame(cx)).text);
    assert!(helm.commands().is_empty(), "opening the menu never probes");
    click(cx, "host-menu-rerun");
    let (read, _) = one_command(helm, Method::Get, "/api/tensorlake");
    assert_eq!(
        work(cx, "4"),
        Some(Work::Probe),
        "the host is held while the read is out"
    );
    helm.reply(read, 200, Some(account(skips_at_press)));
    settle(cx);
    let (probe, body) = one_command(helm, Method::Post, "/api/hosts/probe");
    assert_eq!(
        body,
        json!({ "target": { "kind": "tensorlake-host", "host": 4 } })
    );
    assert_eq!(work(cx, "4"), Some(Work::Probe));
    probe
}

/// The panel with `gpubox`'s setup failed, and `more`.
fn failed_setup(
    cx: &mut TestAppContext,
    more: Vec<CollectionState>,
) -> (FakeHelm, &mut VisualTestContext) {
    let mut more = more;
    more.push(progress(&[run(
        4,
        ProvisioningOperation::Add,
        RunStatus::Failed,
    )]));
    panel(cx, connected(), more)
}

/// Why this matters: running a sandbox's failed setup again creates it again, which bills, so it asks the sandbox's
/// creation question with the size it bills for, and only Tensorlake's own "Create Tensorlake sandboxes without asking"
/// may skip that question: the SSH setup preference never stands in for it. A rerun has no form to go back to, so the
/// question has no Back.
///
/// Specified: with "Set up new hosts without asking" on, Re-run on `gpubox` probes `{"kind": "tensorlake-host", "host":
/// 4}`. A skip enabled after Re-run cannot waive the billing question. The question shows "Create Tensorlake sandbox ·
/// gpubox", its size, the billing callout, and only Cancel and Create sandbox. Create
/// sandbox sends `POST /api/hosts/provision` with the plan's id under the host's key.
#[gpui::test]
fn a_sandboxs_rerun_asks_its_creation_question_without_back(cx: &mut TestAppContext) {
    let (mut helm, cx) = failed_setup(cx, vec![skip_everything(true)]);
    assert!(
        skips_both(cx),
        "the premise: removing and setting up hosts without asking are on"
    );
    let probe = rerun_probe(cx, &mut helm, false);
    helm.reply(probe, 200, Some(plan("probe-1")));
    settle(cx);
    let (read, _) = one_command(&mut helm, Method::Get, "/api/tensorlake");
    helm.reply(read, 200, Some(account(true)));
    settle(cx);
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Create Tensorlake sandbox · gpubox")
    );
    let text = painted(cx);
    for shown in [
        "rust-dev",
        "2 CPUs · 4 GB memory · 20 GB disk",
        "bills while running",
        "24 hours without a Farhelm connection",
        "This sandbox stays until you delete it in Hosts",
    ] {
        assert!(text.contains(shown), "{shown:?} is drawn: {text}");
    }
    // A recovery attempt can still fail to find the sandbox. The offer rules out both snapshot steps.
    assert!(text.contains("Setup will not build or prepare a snapshot."));
    assert!(!text.contains("temporary sandbox"));
    assert_eq!(answers(cx), ["Cancel", "Create sandbox"]);
    assert!(helm.commands().is_empty(), "nothing before an answer");
    click(cx, "prompt-confirm");
    let (_, body) = one_command(&mut helm, Method::Post, "/api/hosts/provision");
    assert_eq!(
        body,
        json!({ "probe_id": "probe-1", "consent": "answered" })
    );
    assert_eq!(work(cx, "4"), Some(Work::Setup));
}

/// The creation question names a sandbox in the list and bills for it, so it must go when the sandbox does (R-2805S)
/// rather than offer to create a host that is no longer there.
///
/// Specified: with the question of `gpubox`'s Re-run open, a pushed hosts list without `gpubox` closes it and nothing is
/// sent.
#[gpui::test]
fn a_sandboxs_rerun_question_closes_when_the_sandbox_is_gone(cx: &mut TestAppContext) {
    let (mut helm, cx) = failed_setup(cx, Vec::new());
    let probe = rerun_probe(cx, &mut helm, false);
    helm.reply(probe, 200, Some(plan("probe-1")));
    settle(cx);
    let (read, _) = one_command(&mut helm, Method::Get, "/api/tensorlake");
    helm.reply(read, 200, Some(account(false)));
    settle(cx);
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Create Tensorlake sandbox · gpubox"),
        "the premise: the question opened"
    );
    helm.push(farhelm_proto::ui_channel::CollectionChanges {
        collection: Collection::Hosts,
        meta: meta(&["1", "2", "3", "5"]),
        upsert: Vec::new(),
        remove: vec![HostView::key(4)],
    });
    settle(cx);
    assert!(!any_open(cx), "the question went with its sandbox");
    assert!(helm.commands().is_empty(), "and created nothing");
}

/// R-RHMWC, R-XJC7V: after a restart the helm retains no run, and the menu has to offer the setup rerun from the host
/// alone. The probe can still create Farhelm's SSH key, so the menu has to say so here too, with every question skipped.
///
/// Specified: the menu of `gpubox`, marked as never set up and with no run, offers Re-run with the key note and no
/// Update, and choosing Re-run sends the same `tensorlake-host` probe a failed run's rerun sends. A marked container's
/// menu offers neither. The inline Update needs no check here: it is drawn only for hosts that were connected to, which
/// an unfinished one never is.
#[gpui::test]
fn an_unfinished_sandbox_is_set_up_again_without_a_retained_run(cx: &mut TestAppContext) {
    let unfinished = |mut view: HostView| {
        view.state = HostStateView::Unreachable {
            cause: "transport_failure".into(),
            last_error: "run setup again to continue".into(),
        };
        view.environment
            .as_mut()
            .expect("an environment host")
            .setup_unfinished = true;
        view
    };
    let mut crate_1 = container();
    crate_1.environment = sandbox(connected()).environment;
    let listed = [unfinished(sandbox(connected())), unfinished(crate_1)];
    let (mut helm, _, cx) = open_panel_in_column(cx, vec![hosts(&listed), skip_everything(true)]);
    cx.simulate_resize(size(px(1600.), px(1000.)));
    settle(cx);
    assert!(skips_both(cx), "the premise: questions are skipped");
    let listed_ids = |cx: &mut VisualTestContext| {
        frame(cx)
            .into_iter()
            .filter_map(|node| node.element_id.map(|id| id.to_string()))
            .filter(|id| id.starts_with("host-menu-"))
            .collect::<Vec<_>>()
    };
    for (machine, toggle, rerun) in [
        ("container", "host-menu-toggle-5", false),
        ("sandbox", "host-menu-toggle-4", true),
    ] {
        click(cx, toggle);
        let offered = listed_ids(cx);
        let offers = |item: &str| offered.iter().any(|id| id == item);
        assert!(
            offers("host-menu-settings"),
            "the {machine}'s menu is open: {offered:?}"
        );
        assert_eq!(offers("host-menu-rerun"), rerun, "{machine}: {offered:?}");
        assert!(!offers("host-menu-update"), "{machine}: {offered:?}");
        keys(cx, "escape");
    }
    rerun_probe(cx, &mut helm, true);
}

/// A session host can need setup recovery even when no sessions are listed. Its recorded ownership
/// still determines the idle limit. With no last session to delete, the user needs to know they
/// can delete the sandbox in Hosts. The host menu has no Add form to go Back to.
#[gpui::test]
fn a_session_owned_rerun_discloses_the_sessions_lifetime(cx: &mut TestAppContext) {
    let mut view = sandbox(connected());
    view.is_session_owned = true;
    let failed = run(4, ProvisioningOperation::Add, RunStatus::Failed);
    let (mut helm, _, cx) = open_panel_in_column(cx, vec![hosts(&[view]), progress(&[failed])]);
    cx.simulate_resize(size(px(1600.), px(1000.)));
    settle(cx);
    let probe = rerun_probe(cx, &mut helm, false);
    let mut offer = plan("session-rerun");
    offer["scope"]["ownership"] = json!("session");
    helm.reply(probe, 200, Some(offer));
    settle(cx);
    let (read, _) = one_command(&mut helm, Method::Get, "/api/tensorlake");
    helm.reply(read, 200, Some(account(false)));
    settle(cx);

    assert_eq!(answers(cx), ["Cancel", "Create sandbox"]);
    let text = painted(cx);
    assert!(
        text.contains("30 minutes without a Farhelm connection"),
        "{text}"
    );
    assert!(text.contains("Deleting its last session"), "{text}");
    assert!(
        text.contains("If the sandbox has no sessions, delete it in Hosts."),
        "{text}"
    );
    assert!(
        !text.contains("Usage Credits")
            && !text.contains("This sandbox stays until you delete it in Hosts")
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert!(helm.commands().is_empty());
    keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    keys(cx, "enter");
    let (_, body) = one_command(&mut helm, Method::Post, "/api/hosts/provision");
    assert_eq!(
        body,
        json!({"probe_id": "session-rerun", "consent": "answered"})
    );
    assert_eq!(work(cx, "4"), Some(Work::Setup));
}

/// Why this matters: the Tensorlake skip is the user's own choice to create sandboxes without a question, and a read
/// of it that fails must not be taken for that choice.
///
/// The offer and both account reads must grant the skip. Restoring confirmation or
/// losing the account read while the probe is out makes the billing question necessary again.
#[gpui::test]
fn the_tensorlake_skip_creates_without_asking_and_a_failed_read_asks(cx: &mut TestAppContext) {
    let (mut helm, cx) = failed_setup(cx, Vec::new());
    let probe = rerun_probe(cx, &mut helm, true);
    helm.reply(probe, 200, Some(plan("probe-1")));
    settle(cx);
    let (read, _) = one_command(&mut helm, Method::Get, "/api/tensorlake");
    helm.reply(read, 200, Some(account(true)));
    settle(cx);
    let (create, body) = one_command(&mut helm, Method::Post, "/api/hosts/provision");
    assert_eq!(body, json!({ "probe_id": "probe-1", "consent": "skipped" }));
    assert!(!any_open(cx), "no question");
    // A refused submission leaves the failed setup available for another Re-run.
    helm.reply(create, 409, Some(json!("the plan is unknown")));
    settle(cx);
    for (id, authorized, status, body) in [
        ("probe-2", true, 200, account(false)),
        (
            "probe-3",
            true,
            500,
            json!("the settings could not be read"),
        ),
        ("probe-4", false, 200, account(true)),
    ] {
        let probe = rerun_probe(cx, &mut helm, true);
        let mut offer = plan(id);
        offer["skip_authorized"] = json!(authorized);
        helm.reply(probe, 200, Some(offer));
        settle(cx);
        let (read, _) = one_command(&mut helm, Method::Get, "/api/tensorlake");
        helm.reply(read, status, Some(body));
        settle(cx);
        assert_eq!(
            label(cx, "prompt").as_deref(),
            Some("Create Tensorlake sandbox · gpubox"),
            "the provider requires confirmation for {id}"
        );
        assert!(helm.commands().is_empty(), "nothing was submitted for {id}");
        keys(cx, "escape");
        assert!(!any_open(cx), "Cancel leaves Re-run available");
    }
}

// ---- Resume --------------------------------------------------------------------------------------------------------

/// `gpubox` suspended outside Farhelm.
fn suspended() -> HostStateView {
    HostStateView::Suspended {
        observed_at: 0,
        suspended_by_farhelm_at: None,
        suspend_cause: farhelm_proto::SuspendCause::Unknown,
        resume_failed: None,
    }
}

/// `gpubox` resuming, asked at the epoch.
fn resuming() -> HostStateView {
    HostStateView::EnvironmentChanging {
        starting: false,
        direction: farhelm_proto::LifecycleDirection::Resuming,
        requested_at: Some(0),
        observed_at: None,
    }
}

/// Why this matters: a suspended sandbox is out of reach until it resumes, and the old row put its Resume inline,
/// where the user sees the phase, besides the menu. A Tensorlake Resume routinely outlasts the helm's 20-second reply
/// bound, so the 504 that says it carries on must not read as a failure. The request is the host's, on its key.
///
/// Specified: suspended `gpubox`'s row draws "Resume", named "Resume gpubox"; pressing it sends
/// `POST /api/hosts/4/resume` with no body and no question, as `Resume` work on the host's key, the row's status reads
/// "Resuming…" meanwhile beside its Resume, drawn unavailable, and focus moves to the row's menu toggle; the helm's 504
/// opens nothing and leaves no record under the host's key; pushed resuming, the row's status still reads "Resuming…"
/// and its Resume shows unavailable.
#[gpui::test]
fn the_rows_resume_sends_the_hosts_resume_and_a_late_answer_is_no_failure(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx, suspended(), Vec::new());
    assert_eq!(label(cx, "host-resume-4").as_deref(), Some("Resume gpubox"));
    click(cx, "host-resume-4");
    let (id, body) = one_command(&mut helm, Method::Post, "/api/hosts/4/resume");
    assert_eq!(body, Value::Null);
    assert!(!any_open(cx), "Resume never asks");
    assert_eq!(work(cx, "4"), Some(Work::Resume));
    assert_eq!(label(cx, "host-status-4").as_deref(), Some("Resuming…"));
    assert!(
        frame(cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some("host-resume-4"))
            .is_some_and(|node| !node.flags.click),
        "Resume stays inline, unavailable, while its request is out"
    );
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("host-menu-toggle-4"),
        "the press hands focus to the row's menu toggle"
    );
    helm.reply(
        id,
        504,
        Some(json!(
            "resuming the host did not finish within 20 seconds; it carries on, and the host's state in the hosts \
             list and the session list will show the result"
        )),
    );
    settle(cx);
    assert!(!any_open(cx), "the 504 is no failure");
    assert!(
        nothing_recorded(cx, "4"),
        "nothing recorded under the host's key"
    );
    push_sandbox(&mut helm, resuming());
    settle(cx);
    assert_eq!(label(cx, "host-status-4").as_deref(), Some("Resuming…"));
    assert!(
        frame(cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some("host-resume-4"))
            .is_some_and(|node| !node.flags.click),
        "Resume shows unavailable while the change runs"
    );
}

/// Why this matters: R-6HA0W: a Suspend shows "Suspending…" with a spinner and how long ago Tensorlake was asked, and
/// a Resume the same (R-8AHAF), so a user watching a slow provider can tell a change still waiting from one that
/// stalled; the count must move with nothing pushed, under reduced motion too, where only the panel's one-second clock
/// redraws it.
///
/// Specified: under reduced motion, `gpubox` pushed resuming, asked 12 seconds before the test clock, reads "asked
/// Tensorlake 12 s ago" after its status's "Resuming…", and a second later, with nothing pushed, the panel has redrawn
/// by itself to read "asked Tensorlake 13 s ago"; the status is still named "Resuming…".
#[gpui::test]
fn a_changing_row_counts_the_seconds_since_farhelm_asked(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx, suspended(), Vec::new());
    // Under reduced motion no pulse redraws the panel, so only the one-second clock can move the count on.
    cx.update(|_, cx| crate::ticker::set_reduced_motion(true, cx));
    let now = cx.update(|_, cx| crate::ticker::wall_now(cx));
    let now_ms = now
        .duration_since(std::time::UNIX_EPOCH)
        .map(|since| i64::try_from(since.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or(0);
    push_sandbox(
        &mut helm,
        HostStateView::EnvironmentChanging {
            starting: false,
            direction: farhelm_proto::LifecycleDirection::Resuming,
            requested_at: Some(now_ms - 12_000),
            observed_at: None,
        },
    );
    settle(cx);
    assert_eq!(label(cx, "host-status-4").as_deref(), Some("Resuming…"));
    assert!(
        painted(cx).contains("Resuming… asked Tensorlake 12s ago"),
        "{}",
        painted(cx)
    );
    // What the window last drew, not a fresh frame of the test's own: only the panel's clock can have redrawn it.
    cx.update(|_, cx| crate::render_count::reset(cx));
    crate::test_support::advance(cx, std::time::Duration::from_secs(1));
    assert!(
        cx.update(|_, cx| crate::render_count::count("hosts-panel", cx)) > 0,
        "the clock redrew the panel by itself"
    );
    let drawn = cx
        .update(|window, _| window.driver_nodes().to_vec())
        .iter()
        .flat_map(|node| node.texts.iter().map(|text| text.text.to_string()))
        .collect::<Vec<_>>()
        .join(" ");
    assert!(drawn.contains("asked Tensorlake 13s ago"), "{drawn}");
}

/// Why this matters: R-6HA0W, R-8AHAF: a changing machine shows its words "with a spinner" until the provider
/// confirms, which here is the shared pulse on the row's dot; the ticker's rule is that a view holds the pulse only
/// while it draws a pulsing mark, and never under reduced motion, where the dot stays still.
///
/// An externally initiated suspension still pulses even though the helm has no request time.
/// A connected or suspended host needs no pulse, and reduced motion suppresses it during Resume too.
#[gpui::test]
fn a_changing_rows_dot_pulses_while_the_change_lasts(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx, suspended(), Vec::new());
    let ticks_in_half_a_second = |cx: &mut VisualTestContext| {
        let before = cx.update(|_, cx| crate::ticker::ticks(cx));
        crate::test_support::advance(cx, std::time::Duration::from_millis(500));
        cx.update(|_, cx| crate::ticker::ticks(cx)) - before
    };
    assert_eq!(ticks_in_half_a_second(cx), 0, "the premise: nothing pulses");
    push_sandbox(
        &mut helm,
        HostStateView::EnvironmentChanging {
            starting: false,
            direction: farhelm_proto::LifecycleDirection::Suspending,
            requested_at: None,
            observed_at: Some(1),
        },
    );
    settle(cx);
    assert_eq!(label(cx, "host-status-4").as_deref(), Some("Suspending…"));
    assert!(!painted(cx).contains("asked Tensorlake"));
    assert!(ticks_in_half_a_second(cx) > 0, "an observed change pulses");
    push_sandbox(&mut helm, resuming());
    settle(cx);
    assert!(ticks_in_half_a_second(cx) > 0, "the changing dot pulses");
    push_sandbox(&mut helm, connected());
    settle(cx);
    assert_eq!(ticks_in_half_a_second(cx), 0, "and stops with the change");
    cx.update(|_, cx| crate::ticker::set_reduced_motion(true, cx));
    push_sandbox(&mut helm, resuming());
    settle(cx);
    assert_eq!(ticks_in_half_a_second(cx), 0, "still under reduced motion");
}

/// In the frozen ownership case (R-Y54PP), keep Retry, Take over and
/// Delete available, while even a Resume press from an older frame must
/// respect the suspension seen on the latest Retry.
#[gpui::test]
fn a_suspending_host_keeps_its_ownership_remedies(cx: &mut TestAppContext) {
    let state = crate::session_list::environment_tests::owned_elsewhere(Some(1_700_000_000_000));
    let (_helm, cx) = panel(cx, state, Vec::new());
    assert_eq!(
        label(cx, "host-status-4").as_deref(),
        Some("Managed by another Farhelm")
    );
    assert_eq!(work(cx, "4"), None);
    cx.update(|window, cx| super::lifecycle::resume(4, crate::focus::Mark::take(cx), window, cx));
    assert_eq!(work(cx, "4"), None);
    click(cx, "host-menu-toggle-4");
    for id in ["host-menu-retry", "host-menu-take-over", "host-menu-delete"] {
        assert!(
            frame(cx)
                .iter()
                .any(|node| node.element_id.as_deref() == Some(id) && node.flags.click),
            "{id}"
        );
    }
    for id in [
        "host-menu-suspend",
        "host-menu-resume",
        "host-menu-update",
        "host-menu-rerun",
    ] {
        assert!(
            !frame(cx)
                .iter()
                .any(|node| node.element_id.as_deref() == Some(id) && node.flags.click),
            "{id}"
        );
    }
}

/// Why this matters: every control carries its help, and Resume's is the provider's, which says what continues; the
/// old button had none, a recorded deviation.
///
/// Specified: suspended `gpubox`'s inline Resume is helped by "Resume this environment; preserved processes continue".
#[gpui::test]
fn the_inline_resume_carries_the_providers_help(cx: &mut TestAppContext) {
    let (_helm, cx) = panel(cx, suspended(), Vec::new());
    assert_eq!(
        hover_help(cx, "host-resume-4").as_deref(),
        Some("Resume this sandbox and continue its running processes")
    );
}

/// Why this matters: the menu offers Resume where the row does, and the helm can refuse a Resume (the provider refused
/// it, the host is busy); the old app showed that refusal in its host refusal dialog.
///
/// Specified: suspended `gpubox`'s menu offers "Resume" after Retry; choosing it sends `POST /api/hosts/4/resume`; the
/// helm's 409 opens "Resume host · gpubox" with its words, and no record stays under the host's key to show again.
#[gpui::test]
fn the_menus_resume_shows_a_refusal_in_the_refusal_dialog(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx, suspended(), Vec::new());
    click(cx, "host-menu-toggle-4");
    assert_eq!(label(cx, "host-menu-resume").as_deref(), Some("Resume"));
    assert!(
        crate::test_support::bounds(cx, "host-menu-retry").top()
            < crate::test_support::bounds(cx, "host-menu-resume").top(),
        "Resume comes after Retry"
    );
    click(cx, "host-menu-resume");
    let (id, _) = one_command(&mut helm, Method::Post, "/api/hosts/4/resume");
    helm.reply(id, 409, Some(json!("Tensorlake refused the resume")));
    settle(cx);
    assert!(
        nothing_recorded(cx, "4"),
        "shown in the dialog, so not again under the row"
    );
    assert_eq!(
        label(cx, "host-refusal-title").as_deref(),
        Some("Resume host · gpubox")
    );
    assert_eq!(
        label(cx, "host-refusal-reason").as_deref(),
        Some("Tensorlake refused the resume")
    );
}

/// Why this matters: a connected sandbox has nothing to resume, so its row must not offer it.
///
/// Specified: a connected sandbox's row draws no Resume, and its menu offers none.
#[gpui::test]
fn a_connected_sandbox_offers_no_resume(cx: &mut TestAppContext) {
    let (_helm, cx) = panel(cx, connected(), Vec::new());
    assert_eq!(label(cx, "host-resume-4"), None);
    click(cx, "host-menu-toggle-4");
    assert!(
        label(cx, "host-menu-delete").is_some(),
        "the premise: the menu is open"
    );
    assert_eq!(label(cx, "host-menu-resume"), None);
}

/// Why this matters: R-0762X, R-ETMN8: Suspend and Resume are not changes to the host registry, refused only while
/// this window's own launch targets or wakes that same host, and launches on other hosts proceed beside them; the
/// registry exclusion that holds a host's setup or removal during any launch must not hold a Resume.
///
/// Specified: with a launcher `Launch` in flight (one this window started for no host of the panel's), suspended
/// `gpubox`'s inline Resume sends `POST /api/hosts/4/resume`.
#[gpui::test]
fn a_launch_elsewhere_does_not_hold_resume(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx, suspended(), Vec::new());
    start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
    assert!(
        cx.update(|_, cx| crate::hosts::launch_in_flight(cx)),
        "the premise: a launch is in flight"
    );
    click(cx, "host-resume-4");
    one_command(&mut helm, Method::Post, "/api/hosts/4/resume");
    assert_eq!(work(cx, "4"), Some(Work::Resume));
}

/// Why this matters: the attention list's working rows and the rail's ring are for setup, Update and uninstall only
/// (R-7PNC1, R-X5SGW), and the old attention list treated an explicit lifecycle request as routine work, so a
/// Resume in flight must neither add a working row, which would also hide a problem behind it, nor ring the rail.
///
/// Specified: in the main window, with suspended `gpubox` in the rail, a Resume from the Hosts panel is in flight on
/// the host's key; with Hosts closed again, the rail draws no ring for `gpubox` and nothing reads "Resuming".
#[gpui::test]
fn a_resume_in_flight_is_no_live_work(cx: &mut TestAppContext) {
    let mut listed = reference_hosts();
    listed.push(sandbox(suspended()));
    let (mut helm, cx) = crate::session_list::tests::open_main(
        cx,
        vec![
            crate::session_list::tests::listing(&["a"], &[session("a")]),
            crate::session_list::tests::preferences(&["a"], None),
            hosts(&listed),
        ],
    );
    crate::session_list::host_rail::tests::answer_everything(&mut helm);
    assert!(
        crate::session_list::menu_tests::drawn(cx, "host-rail-dot-4"),
        "the premise: the rail lists gpubox"
    );
    click(cx, "hosts-panel-toggle");
    click(cx, "host-resume-4");
    // Opening Hosts may write a preference beside the Resume, so only the Resume is looked for.
    let sent = helm.commands();
    assert!(
        sent.iter()
            .any(|command| (command.method, command.path.as_str())
                == (Method::Post, "/api/hosts/4/resume")),
        "the Resume was sent: {sent:?}"
    );
    click(cx, "hosts-panel-toggle");
    assert_eq!(work(cx, "4"), Some(Work::Resume), "the premise: it is out");
    assert!(!crate::session_list::menu_tests::drawn(
        cx,
        "host-rail-ring-4"
    ));
    assert!(
        !painted(cx).contains("Resuming"),
        "no working row: {}",
        painted(cx)
    );
}

// ---- Suspend -------------------------------------------------------------------------------------------------------

/// Open `gpubox`'s menu, choose Suspend and answer its activity read (`GET /api/sessions?host=4`) with `status` and
/// `body`.
fn suspend_read(cx: &mut VisualTestContext, helm: &mut FakeHelm, status: u16, body: Value) {
    click(cx, "host-menu-toggle-4");
    click(cx, "host-menu-suspend");
    let (read, _) = one_command(helm, Method::Get, "/api/sessions?host=4");
    helm.reply(read, status, Some(body));
    settle(cx);
}

/// `rows` as sessions on `gpubox` (host 4), as the helm lists them for `GET /api/sessions?host=4`.
fn on_gpubox<const N: usize>(rows: [Fixture; N]) -> [Fixture; N] {
    rows.map(|row| row.host(4))
}

/// Hold the operation store's launch key for a launcher `Launch`, as a launch in flight does, without a command on the
/// wire: the fake helm answers in order, so a sent launch left unanswered would stop the read's reply behind it.
fn hold_launch(cx: &mut VisualTestContext) {
    cx.update(|_, cx| {
        let operations = session::current_operations(cx).expect("a UI session");
        operations.update(cx, |operations, cx| {
            operations
                .hold(&OpKey::new_launch(), Work::Launch, cx)
                .expect("the launch holds its key");
        });
    });
    settle(cx);
}

/// Why this matters: Suspend freezes every process on the machine, so it may go at once only when Farhelm knows no
/// agent there is working (R-0QQ0X: a connected host after the activity read and a complete listing with
/// conclusive non-working statuses); the old Hosts panel read the host's own listing for that, never the pushed one. A
/// Suspend routinely outlasts the helm's reply bound, so its 504 must not read as a failure, and the request is the
/// host's, on its key.
///
/// Specified: connected `gpubox`'s menu offers "Suspend"; choosing it sends `GET /api/sessions?host=4` and nothing
/// else; a complete listing of an idle and a waiting session asks nothing and sends `POST /api/hosts/4/suspend` with no
/// body, as `Suspend` work on the host's key, the row's status reading "Suspending…"; the helm's 504 opens nothing and
/// leaves no record under the host's key; pushed suspending, the row's status still reads "Suspending…".
#[gpui::test]
fn suspend_goes_at_once_when_every_session_there_is_idle(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx, connected(), Vec::new());
    click(cx, "host-menu-toggle-4");
    assert_eq!(label(cx, "host-menu-suspend").as_deref(), Some("Suspend"));
    keys(cx, "escape");
    let waiting = session("b").status(json!({"state": "waiting"}));
    suspend_read(
        cx,
        &mut helm,
        200,
        listing(&on_gpubox([idle("a"), waiting]), false),
    );
    assert!(!any_open(cx), "a known idle host is not asked about");
    let (id, body) = one_command(&mut helm, Method::Post, "/api/hosts/4/suspend");
    assert_eq!(body, Value::Null);
    assert_eq!(work(cx, "4"), Some(Work::Suspend));
    assert_eq!(label(cx, "host-status-4").as_deref(), Some("Suspending…"));
    helm.reply(
        id,
        504,
        Some(json!(
            "suspending the host did not finish within 20 seconds; it carries on, and the host's state in the hosts \
             list and the session list will show the result"
        )),
    );
    settle(cx);
    assert!(!any_open(cx), "the 504 is no failure");
    assert!(
        nothing_recorded(cx, "4"),
        "nothing recorded under the host's key"
    );
    push_sandbox(
        &mut helm,
        HostStateView::EnvironmentChanging {
            starting: false,
            direction: farhelm_proto::LifecycleDirection::Suspending,
            requested_at: Some(0),
            observed_at: None,
        },
    );
    settle(cx);
    assert_eq!(label(cx, "host-status-4").as_deref(), Some("Suspending…"));
}

/// Why this matters: suspending a machine where a session works freezes it mid-task, and an incomplete or failed read,
/// or a host that is not connected, proves nothing about that; the old question asked then, with Cancel focused first
/// so a stray Enter keeps the machine running, and nothing went out before the answer.
///
/// Specified: answered with a running shell session, with a session whose
/// status is unknown, with an idle session read stale, with an idle but truncated listing, with a failed read (503),
/// and, with `gpubox` pushed connecting before the click, with an idle complete listing, Suspend asks "Suspend gpubox?"
/// each time, with the same wording for shell and unknown session types and a statement that Suspend preserves
/// running processes. Cancel holds focus and nothing is sent
/// before the answer, and Cancel (clicked and Escape, in turn) sends nothing. The last question's Suspend sends
/// `POST /api/hosts/4/suspend`.
#[gpui::test]
fn suspend_asks_when_a_session_works_or_its_activity_is_unknown(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx, connected(), Vec::new());
    let unknown = session("u").status(json!({"state": "unknown"}));
    let shell = bash_session("b").agent_kind("generic").invocation("bash");
    let busy = listing(&on_gpubox([idle("a"), shell]), false);
    let decoded: SessionList =
        serde_json::from_value(busy.clone()).expect("a complete activity reply");
    assert!(!decoded.truncated);
    let bash = &decoded.sessions[1];
    assert_eq!(bash.host, 4);
    assert!(bash.info.launch.is_shell() && !bash.stale);
    assert_eq!(bash.info.status, farhelm_proto::SessionStatus::Running);
    assert!(cx.update(|_, cx| matches!(
        super::listed(4, cx).map(|host| host.state),
        Some(HostStateView::Connected {
            refresh: RefreshView::Ok { .. },
            ..
        })
    )));
    let cases = [
        (200, busy, "a running shell session"),
        (
            200,
            listing(&on_gpubox([idle("a"), unknown]), false),
            "a session whose status is unknown",
        ),
        (
            200,
            listing(&on_gpubox([idle("a").stale()]), false),
            "an idle session read stale",
        ),
        (
            200,
            listing(&on_gpubox([idle("a")]), true),
            "a listing the cap cut",
        ),
        (503, json!("the helm is busy"), "a failed read"),
        (
            200,
            listing(&on_gpubox([idle("a")]), false),
            "a host already unreachable at the click",
        ),
    ];
    let last = cases.len() - 1;
    for (index, (status, body, why)) in cases.into_iter().enumerate() {
        if index == last {
            push_sandbox(&mut helm, connecting(1, Some("connection refused")));
            settle(cx);
        }
        suspend_read(cx, &mut helm, status, body);
        assert_eq!(
            label(cx, "prompt").as_deref(),
            Some("Suspend gpubox?"),
            "{why}"
        );
        assert_eq!(
            label(cx, "host-suspend-line").as_deref(),
            Some(
                "A session on gpubox is still active, or Farhelm couldn't check its status. Suspending freezes \
                 running processes so they pick up where they left off when you resume."
            ),
            "{why}"
        );
        assert_eq!(answers(cx), ["Cancel", "Suspend"], "{why}");
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"), "{why}");
        assert!(
            helm.commands().is_empty(),
            "nothing before the answer ({why})"
        );
        if index == last {
            break;
        }
        if index % 2 == 0 {
            click(cx, "prompt-cancel");
        } else {
            keys(cx, "escape");
        }
        settle(cx);
        assert!(!any_open(cx), "the question closed ({why})");
        assert!(helm.commands().is_empty(), "Cancel sends nothing ({why})");
    }
    click(cx, "prompt-confirm");
    let (_, body) = one_command(&mut helm, Method::Post, "/api/hosts/4/suspend");
    assert_eq!(body, Value::Null);
    assert_eq!(work(cx, "4"), Some(Work::Suspend));
}

/// Why this matters: the activity read's reply opens the question whenever it lands, so input already on its way could
/// freeze the machine before the user saw it asked (R-G9KB0).
///
/// Specified: with a running session on `gpubox`, until a frame showing the question is presented, Tab then Enter, and
/// a click, on Suspend send nothing and leave it open, and Escape closes it. Asked again and presented, Enter on
/// Suspend sends `POST /api/hosts/4/suspend`. The raw events matter: `click` and `keys` present a frame first.
#[gpui::test]
fn an_unpresented_host_suspend_question_takes_only_cancel(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx, connected(), Vec::new());
    let running = || listing(&on_gpubox([session("a")]), false);
    suspend_read(cx, &mut helm, 200, running());
    cx.simulate_keystrokes("tab");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    cx.simulate_keystrokes("enter");
    assert!(helm.commands().is_empty(), "Enter on an unseen question");
    let confirm = center(cx, "prompt-confirm");
    cx.simulate_click(confirm, gpui::Modifiers::none());
    assert!(helm.commands().is_empty(), "a click on an unseen question");
    assert_eq!(label(cx, "prompt").as_deref(), Some("Suspend gpubox?"));
    cx.simulate_keystrokes("escape");
    assert!(!any_open(cx), "Escape needs no presented frame");

    suspend_read(cx, &mut helm, 200, running());
    keys(cx, "tab enter");
    one_command(&mut helm, Method::Post, "/api/hosts/4/suspend");
}

/// Why this matters: the helm can refuse a Suspend (the provider refused it, the host is busy); the old app showed
/// that refusal in its host refusal dialog.
///
/// Specified: the helm's 409 to `gpubox`'s Suspend opens "Suspend host · gpubox" with its words.
#[gpui::test]
fn the_menus_suspend_shows_a_refusal_in_the_refusal_dialog(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx, connected(), Vec::new());
    suspend_read(cx, &mut helm, 200, listing(&on_gpubox([idle("a")]), false));
    let (id, _) = one_command(&mut helm, Method::Post, "/api/hosts/4/suspend");
    helm.reply(id, 409, Some(json!("Tensorlake refused the suspend")));
    settle(cx);
    assert_eq!(
        label(cx, "host-refusal-title").as_deref(),
        Some("Suspend host · gpubox")
    );
    assert_eq!(
        label(cx, "host-refusal-reason").as_deref(),
        Some("Tensorlake refused the suspend")
    );
}

/// Why this matters: R-0QQ0X asks for "a connected host after the activity read": a host that disconnects while the
/// read is out proves nothing about the agents the read listed, even when it lists none, and a check made only at the
/// click would miss it (the old e2e "an empty cached listing asks when the host disconnects during the read").
///
/// Specified: with connected `gpubox`, Suspend's read is out; `gpubox` is pushed connecting, and its row reads
/// "Connecting"; the read then answers with an empty, complete listing, and Suspend asks "Suspend gpubox?",
/// sending nothing.
#[gpui::test]
fn suspend_asks_when_the_host_disconnects_during_its_read(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx, connected(), Vec::new());
    click(cx, "host-menu-toggle-4");
    click(cx, "host-menu-suspend");
    let (read, _) = one_command(&mut helm, Method::Get, "/api/sessions?host=4");
    push_sandbox(&mut helm, connecting(1, Some("connection refused")));
    settle(cx);
    assert_eq!(
        label(cx, "host-status-4").as_deref(),
        Some(crate::hosts::identity::phase::words(&connecting(
            1,
            Some("connection refused")
        ))),
        "the premise: gpubox reads connecting while the read is out"
    );
    helm.reply(read, 200, Some(listing(&[], false)));
    settle(cx);
    assert_eq!(label(cx, "prompt").as_deref(), Some("Suspend gpubox?"));
    assert!(helm.commands().is_empty(), "nothing before the answer");
}

/// Why this matters: the read and the question can outlast the phase they were asked in. A question about a host
/// already suspended, being suspended or deleted, or gone would ask about something no longer true, and its answer
/// would only meet a refusal; the other host questions close when their host goes.
///
/// Specified: pushed suspended while its read is out, `gpubox`'s Suspend opens no question and sends nothing; asked
/// while connected, then pushed suspended while the question is up, the question's Suspend sends nothing; asked again
/// while connected, the question closes when the registry drops `gpubox`.
#[gpui::test]
fn the_suspend_question_follows_its_host(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx, connected(), Vec::new());
    let running = || listing(&on_gpubox([session("a")]), false);

    click(cx, "host-menu-toggle-4");
    click(cx, "host-menu-suspend");
    let (read, _) = one_command(&mut helm, Method::Get, "/api/sessions?host=4");
    push_sandbox(&mut helm, suspended());
    settle(cx);
    helm.reply(read, 200, Some(running()));
    settle(cx);
    assert!(!any_open(cx), "no question about a suspended host");
    assert!(helm.commands().is_empty(), "nothing was sent");

    push_sandbox(&mut helm, connected());
    settle(cx);
    suspend_read(cx, &mut helm, 200, running());
    assert_eq!(label(cx, "prompt").as_deref(), Some("Suspend gpubox?"));
    push_sandbox(&mut helm, suspended());
    settle(cx);
    click(cx, "prompt-confirm");
    assert!(helm.commands().is_empty(), "no Suspend of a suspended host");

    push_sandbox(&mut helm, connected());
    settle(cx);
    suspend_read(cx, &mut helm, 200, running());
    assert_eq!(label(cx, "prompt").as_deref(), Some("Suspend gpubox?"));
    helm.push(farhelm_proto::ui_channel::CollectionChanges {
        collection: Collection::Hosts,
        meta: meta(&["1", "2", "3", "5"]),
        upsert: Vec::new(),
        remove: vec![HostView::key(4)],
    });
    settle(cx);
    assert!(!any_open(cx), "the question closed with its host");
}

/// Why this matters: a question never opens over what the user turned to while the read was out (R-V4P1S), and
/// dropping the Suspend silently would leave the user wondering what their press did; Uninstall's late plan says so
/// under the row, and Suspend follows it.
///
/// Specified: with `gpubox`'s Suspend read out, a key press moves the user on; the read's answer, a running session,
/// opens nothing and sends nothing, and the row reads "Session check finished in the background. Choose Suspend again
/// to confirm."
#[gpui::test]
fn a_suspend_read_after_the_user_moved_on_says_so(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx, connected(), Vec::new());
    click(cx, "host-menu-toggle-4");
    click(cx, "host-menu-suspend");
    let (read, _) = one_command(&mut helm, Method::Get, "/api/sessions?host=4");
    keys(cx, "shift-tab");
    helm.reply(read, 200, Some(listing(&on_gpubox([session("a")]), false)));
    settle(cx);
    assert!(!any_open(cx), "no question");
    assert!(helm.commands().is_empty(), "nothing was sent");
    assert_eq!(
        label(cx, "host-error-4").as_deref(),
        Some("Session check finished in the background. Choose Suspend again to confirm.")
    );
}

/// Why this matters: R-0762X, R-ETMN8: Suspend and Resume are not changes to the host registry, refused only while
/// this window's own launch targets or wakes that same host, and launches on other hosts proceed beside them; the
/// registry exclusion that holds a host's setup or removal during any launch must not hold a Suspend.
///
/// Specified: with a launcher `Launch` holding its key (for no host of the panel's), connected `gpubox`'s Suspend, its
/// read listing an idle session, sends `POST /api/hosts/4/suspend`.
#[gpui::test]
fn a_launch_elsewhere_does_not_hold_suspend(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx, connected(), Vec::new());
    hold_launch(cx);
    assert!(
        cx.update(|_, cx| crate::hosts::launch_in_flight(cx)),
        "the premise: a launch is in flight"
    );
    suspend_read(cx, &mut helm, 200, listing(&on_gpubox([idle("a")]), false));
    one_command(&mut helm, Method::Post, "/api/hosts/4/suspend");
    assert_eq!(work(cx, "4"), Some(Work::Suspend));
}

/// A host-level Suspend could freeze the supervisor before it answers a create already sent to that host.
/// The open launch protects its destination while the other host's menu stays actionable.
/// Check that Resume on the destination loses activation and focus before the launch replies.
#[gpui::test]
fn a_pending_launch_holds_its_hosts_lifecycle_controls(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx, connected(), Vec::new());
    let create = launch_to(&mut helm, cx, 4);
    assert_eq!(
        create.body.unwrap()["host"],
        4,
        "the unanswered launch targets gpubox"
    );
    assert!(
        cx.update(|_, cx| { crate::launcher::launch::host_lifecycle_refusal(5, cx).is_none() }),
        "the same launch leaves the other host available"
    );
    click(cx, "host-menu-toggle-5");
    assert!(
        frame(cx).iter().any(|node| {
            node.element_id.as_deref() == Some("host-menu-suspend") && node.flags.click
        }),
        "the other host's menu still offers Suspend"
    );
    keys(cx, "escape");
    click(cx, "host-menu-toggle-4");
    assert_eq!(
        hover_help(cx, "host-menu-suspend").as_deref(),
        Some("A session is still starting on this host. Try again once it finishes.")
    );
    click(cx, "host-menu-suspend");
    assert!(
        label(cx, "host-menu-suspend").is_some(),
        "the disabled item left its menu open"
    );
    assert!(
        helm.commands()
            .iter()
            .all(|command| command.path != "/api/sessions?host=4"),
        "Suspend did not start its activity read"
    );
    keys(cx, "escape");
    // The helm pushes a command's changes before its reply. Exercise the interval in which the host row has
    // changed but the launcher still owns the destination.
    push_sandbox(&mut helm, suspended());
    settle(cx);
    assert!(
        frame(cx).iter().any(|node| {
            node.element_id.as_deref() == Some("host-resume-4")
                && !node.flags.click
                && !node.flags.focusable
        }),
        "inline Resume has neither an activation target nor a focus target"
    );
    assert_eq!(
        hover_help(cx, "host-resume-4").as_deref(),
        Some("A session is still starting on this host. Try again once it finishes.")
    );
    click(cx, "host-resume-4");
    assert!(
        helm.commands()
            .iter()
            .all(|command| !command.path.ends_with("/resume"))
    );
    helm.reply(
        create.id,
        409,
        Some(json!({"error": "The host was suspended"})),
    );
    settle(cx);
    assert!(
        cx.update(|_, cx| crate::launcher::launch::host_lifecycle_refusal(4, cx).is_none()),
        "a launch refusal releases the host even while the draft has a notice"
    );
    click(cx, "host-resume-4");
    one_command(&mut helm, Method::Post, "/api/hosts/4/resume");
}
