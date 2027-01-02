//! Golden scenes for host management: the Hosts panel, a host's menu and settings, the Add host dialog, and the
//! questions, refusals and progress of host setup, update, removal and uninstall. The scene list itself, `SCENES` with
//! each scene's name and size, stays in `mod.rs`.

use crate::focus::Mark;
use crate::host_text::HostText;
use crate::hosts::HostsPanel;
use crate::layers;
use crate::operations::Outcome;
use crate::theme;
use crate::{session, ticker};
use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::ui_channel::HostView;
use gpui::{
    AnyElement, App, AppContext as _, Entity, IntoElement, ParentElement, Styled, Window, div, px,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::{Pending, SceneState, session_list_then, take_pending};

/// Host management shown over the fleet with `buildbox` chosen (the old `hosts-panel` reference with a host chosen, as
/// in `host-rail-host-selected`): the Hosts panel in place of the list's column, Hosts pressed at the rail's foot, and
/// the chosen avatar in the quieter look the rail's choice wears while the panel shows. The fake answers the host query
/// and the list's other commands in order before the panel is shown, so the rail draws the accepted choice.
pub(super) fn hosts_shown_with_a_host_chosen_setup(
    state: &SceneState,
    _: &mut Window,
    cx: &mut App,
) {
    session_list_then(
        state,
        |list, state, _, cx| {
            list.update(cx, |list, cx| list.choose_host(Some(2), cx));
            {
                let mut keep = state.keep.borrow_mut();
                if let Some(helm) = keep
                    .iter_mut()
                    .find_map(|kept| kept.downcast_mut::<FakeHelm>())
                {
                    for command in helm.commands() {
                        helm.reply(command.id, 204, None);
                    }
                }
            }
            list.update(cx, |list, cx| list.show_hosts(cx));
        },
        cx,
    );
}

/// The Add host dialog over the fake helm's reference hosts, as the host rail's Add host opens it (reference
/// `host-add-dialog`), with `dev@new-box` in the destination field, which holds focus. The opener is the scene's ring
/// handle. The fake and the connection are kept for the scene's life, like Settings'.
pub(super) fn host_add_dialog_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    host_add(state, window, cx, AddScene::Form);
}

/// Add host owns the setup question inline, with room for the destination, explanation and masked answer.
pub(super) fn host_add_sign_in_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    use farhelm_proto::ui_channel::{SshConnectionPurpose, SshQuestion, SshQuestionTarget};
    host_add(
        state,
        window,
        cx,
        AddScene::SignIn(SshQuestion {
            id: "golden-add-question".into(),
            attempt: "golden-add-check".into(),
            target: SshQuestionTarget::Draft {
                draft: "golden-add-check".into(),
            },
            purpose: SshConnectionPurpose::Setup,
            startup: false,
            new_address: None,
            prompt: "Verification code:".into(),
            first_prompt: true,
            repeated_prompt: false,
            notice: false,
            link: None,
            expires_at: i64::MAX,
        }),
    );
}

/// Which part of a probe belongs in an open Add form, with no network calls from the scene.
enum AddScene {
    Form,
    SignIn(farhelm_proto::ui_channel::SshQuestion),
    ProbeReply(&'static str, bool, Outcome),
}

fn host_add(state: &SceneState, window: &mut Window, cx: &mut App, scene: AddScene) {
    let (mut helm, handle, events) = FakeHelm::new();
    let connection = session::start(handle, events, None, cx);
    let mut snapshot = vec![crate::hosts::tests::hosts(
        &crate::hosts::tests::reference_hosts(),
    )];
    if let AddScene::SignIn(question) = &scene {
        snapshot.push(crate::sign_in::tests::questions(std::slice::from_ref(
            question,
        )));
    }
    helm.connect(snapshot);
    // The dialog opens only over a live UI session, which the snapshot's connection makes after this setup returns:
    // open once the connection has one, and only once.
    let handle = window.window_handle();
    let opener = state.ring.clone();
    super::once_ui_session(state, helm, connection, cx, move |cx| {
        let _ = handle.update(cx, |_, window, cx| {
            let mark = Mark::take(cx);
            crate::hosts::add::open(&opener, &mark, window, cx);
            let dialog = layers::last_opened::<crate::hosts::add::AddHostDialog>(cx);
            if let Some(dialog) = dialog {
                let destination = match &scene {
                    AddScene::ProbeReply(destination, ..) => *destination,
                    AddScene::Form | AddScene::SignIn(_) => "dev@new-box",
                };
                dialog
                    .read(cx)
                    .destination_input()
                    .set_text(destination, window, cx);
                dialog.update(cx, |dialog, cx| match &scene {
                    AddScene::Form => (),
                    AddScene::SignIn(question) => {
                        dialog.wait_for_setup_for_golden(&question.attempt, destination, window, cx)
                    }
                    AddScene::ProbeReply(_, tailscale, outcome) => {
                        dialog.show_probe_reply_for_golden(*tailscale, outcome.clone(), window, cx)
                    }
                });
            }
        });
    });
}

/// A missing Mac capability is a completed probe with a manual reason, which Add shows on the form.
pub(super) fn host_add_mac_clock(state: &SceneState, window: &mut Window, cx: &mut App) {
    let reply = farhelm_proto::provisioning::ProbeReply::<()>::Manual {
        reason: MAC_MISSING_DATE.into(),
    };
    let body = serde_json::to_value(reply).expect("the manual reply encodes");
    host_add(
        state,
        window,
        cx,
        AddScene::ProbeReply("dev@mac-box", false, Outcome::Done(Some(body))),
    );
}

/// Tailscale uses its own socket. The probe's connection error stays visible on the Tailscale form.
pub(super) fn host_add_tailscale_error(state: &SceneState, window: &mut Window, cx: &mut App) {
    let outcome = probe_refused(
        "SSH could not connect or log in to the host (exit status 255) — host stderr: \
         Warning: Identity file \"work key\" not accessible\nPermission denied (publickey).",
    );
    host_add(
        state,
        window,
        cx,
        AddScene::ProbeReply("dev@mesh-box", true, outcome),
    );
}

/// A locally interrupted probe cannot authorize setup, even when the remote wrapper reported an exit code.
pub(super) fn host_add_stopped_probe(state: &SceneState, window: &mut Window, cx: &mut App) {
    let outcome = probe_refused(
        "the supervisor probe closed before hello completion with signal: 15 (SIGTERM) — \
         host stderr: farhelm-probe-command-started-v1",
    );
    host_add(
        state,
        window,
        cx,
        AddScene::ProbeReply("dev@new-box", false, outcome),
    );
}

/// Both failed probes return gateway errors with the helm's diagnostic as the body.
fn probe_refused(words: &str) -> Outcome {
    Outcome::Refused(crate::operations::Refusal {
        duplicate_identity: None,
        words: HostText::from_host(words),
        status: 502,
        markers: Vec::new(),
    })
}

/// The Add host dialog as an approval card opens it for an agent's host add (no reference screen: the old app's dialog
/// for an agent was the same dialog with two unstyled description lists): who asked, what Add approves, and the fields
/// prefilled with the request's destination and alias. The request asks for Tailscale, so the scene also pins the
/// Tailscale host checkbox pre-checked and the "Tailscale host" line among what Add approves. Pins the agent's lines
/// above the ordinary fields.
pub(super) fn host_add_dialog_agent_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    use farhelm_proto::approvals::{ApprovalAction, ApprovalSession, PendingApproval};
    use farhelm_proto::ui_channel::{Collection, CollectionState, KeyedEntry};
    let request = PendingApproval {
        id: "golden-add".to_owned(),
        host_id: 2,
        host_name: "build-box".to_owned(),
        session: ApprovalSession {
            agent_instance: None,
            id: "7f8c2b1e-6d0e-4c51-9a8e-1e2f3a4b5c6d:a75bff30-1c2d-4e5f-8a9b-0c1d2e3f27a4"
                .to_owned(),
            title: Some("Provision the test fleet".to_owned()),
            host_name: Some("build-box".to_owned()),
            launch_kind: None,
        },
        action: ApprovalAction::HostAdd {
            destination: "ops@new-box.example".to_owned(),
            alias: Some("new-box".to_owned()),
            tailscale: true,
        },
        own_host_session_action: false,
        expires_at_ms: 1,
    };
    let approvals = CollectionState {
        collection: Collection::Approvals,
        meta: crate::test_support::meta(&["golden-add"]),
        entries: vec![KeyedEntry {
            key: "golden-add".to_owned(),
            value: serde_json::to_value(&request).expect("an approval encodes"),
        }],
    };
    let (mut helm, handle, events) = FakeHelm::new();
    let connection = session::start(handle, events, None, cx);
    helm.connect(vec![
        crate::hosts::tests::hosts(&crate::hosts::tests::reference_hosts()),
        approvals,
    ]);
    let arming = cx.new(|_| crate::approvals::answers::Arming::armed_for_scene());
    // Opened once the connection has its UI session, as Add host's own scene opens.
    let handle = window.window_handle();
    let opener = state.ring.clone();
    super::once_ui_session(state, helm, connection, cx, move |cx| {
        let arming = arming.clone();
        let request = request.clone();
        let _ = handle.update(cx, |_, window, cx| {
            let mark = Mark::take(cx);
            if let Some(agent) = crate::approvals::host_add::AgentRequest::of(&request, arming) {
                let _ = crate::hosts::add::open_for_agent(agent, &opener, &mark, window, cx);
            }
        });
    });
}

/// The setup confirmation for the reference screens' plan (reference `host-add-setup-plan`), as a probe's plan opens it
/// in place of Add host: the plan, Copy plan, the footer note and the three answers, focus on Cancel. The opener is the
/// scene's ring handle. The fake and the connection are kept for the scene's life, like Add host's.
pub(super) fn host_add_setup_plan_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    let (mut helm, handle, events) = FakeHelm::new();
    let connection = session::start(handle, events, None, cx);
    helm.connect(vec![crate::hosts::tests::hosts(
        &crate::hosts::tests::reference_hosts(),
    )]);
    let handle = window.window_handle();
    let opener = state.ring.clone();
    super::once_ui_session(state, helm, connection, cx, move |cx| {
        let _ = handle.update(cx, |_, window, cx| {
            let mark = Mark::take(cx);
            let offer = crate::hosts::setup::tests::reference_offer(opener.clone(), mark);
            crate::hosts::setup::confirm(offer, window, cx);
        });
    });
}

/// Add host found a supervisor whose owner last connected three days ago.
/// Use the production question with a frozen age for the screenshot.
pub(super) fn host_add_takeover_setup(_: &SceneState, window: &mut Window, cx: &mut App) {
    let now = ticker::wall_now(cx)
        .duration_since(std::time::UNIX_EPOCH)
        .expect("golden clock follows Unix epoch")
        .as_secs() as i64;
    let owner = farhelm_proto::HelmOwnerRefusal {
        tag: "ab12".into(),
        owner_revision: "owner-1".into(),
        connected: false,
        last_connected_at: now - 3 * 24 * 60 * 60,
    };
    crate::hosts::add::ask_takeover("devbox", &owner, &Mark::take(cx), |_, _| {}, window, cx);
}

/// Show the actual host-wide Suspend question for a connected sandbox.
pub(super) fn host_suspend_confirmation_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    let (mut helm, client, events) = FakeHelm::new();
    let connection = session::start(client, events, None, cx);
    let mut host = crate::hosts::tests::host(4, "tensorlake", crate::hosts::tests::connected());
    host.name = "Build sandbox".into();
    helm.connect(vec![crate::hosts::tests::hosts(&[host])]);
    let window = window.window_handle();
    super::once_ui_session(state, helm, connection, cx, move |cx| {
        window
            .update(cx, |_, window, cx| {
                crate::hosts::show_suspend_question_for_golden(4, window, cx);
            })
            .unwrap();
    });
}

/// The removal confirmation for the reference screens' `build-box` (reference `host-remove-confirmation`), as its menu's
/// Remove opens it: the host's mark, name, phase and build, its destination and what removal keeps, the footer note and
/// the three answers, focus on Remove. The question opens once the connection has a UI session, whose store the
/// snapshot made, as the setup confirmation's scene does; the fake, the connection and the watch are kept for the
/// scene's life.
pub(super) fn host_remove_confirmation_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    let (mut helm, handle, events) = FakeHelm::new();
    let connection = session::start(handle, events, None, cx);
    helm.connect(vec![crate::hosts::tests::hosts(
        &crate::hosts::tests::reference_hosts(),
    )]);
    let handle = window.window_handle();
    super::once_ui_session(state, helm, connection, cx, move |cx| {
        let _ = handle.update(cx, |_, window, cx| {
            let mark = Mark::take(cx);
            let _ = crate::hosts::remove::ask(2, &mark, window, cx);
        });
    });
}

/// Make the Hosts panel over a fake helm holding `listed` hosts, with Details on when `details` is; the scene draws it
/// through [`hosts_panels`]. The fake, the connection and the panel are kept for the scene's life.
fn hosts_panel_scene(state: &SceneState, listed: &[HostView], details: bool, cx: &mut App) {
    hosts_panel_scene_with(state, vec![crate::hosts::tests::hosts(listed)], details, cx);
}

/// [`hosts_panel_scene`] over a fake helm connected with `snapshot`, for a scene that needs more than the hosts.
fn hosts_panel_scene_with(
    state: &SceneState,
    snapshot: Vec<farhelm_proto::ui_channel::CollectionState>,
    details: bool,
    cx: &mut App,
) {
    let (mut helm, handle, events) = FakeHelm::new();
    let connection = session::start(handle, events, None, cx);
    helm.connect(snapshot);
    let panel = cx.new(HostsPanel::new);
    if details {
        panel.update(cx, |panel, cx| panel.show_details(true, cx));
    }
    let mut keep = state.keep.borrow_mut();
    keep.push(Box::new(helm));
    keep.push(Box::new(connection));
    keep.push(Box::new(panel));
}

/// The reference screens' three connected hosts, Details off (reference `hosts-panel`): the heading with its count,
/// switch and Update all, and each row's mark, name and phase.
pub(super) fn hosts_panel_setup(state: &SceneState, _: &mut Window, cx: &mut App) {
    hosts_panel_scene(state, &crate::hosts::tests::reference_hosts(), false, cx);
}

/// The same hosts with Details on (reference `hosts-panel-details`): each row's destination behind its alias and its
/// version, identity and session count.
pub(super) fn hosts_panel_details_setup(state: &SceneState, _: &mut Window, cx: &mut App) {
    hosts_panel_scene(state, &crate::hosts::tests::reference_hosts(), true, cx);
}

/// Both SSH hosts are connected. Only the second failed to bind its remote ports. Keep the saved mappings and
/// the connection snapshot in sync so the editor and Details show the same endpoints before any edits.
fn hosts_with_tunnels() -> Vec<HostView> {
    use farhelm_proto::recipes::Tunnel;
    use farhelm_proto::{TunnelState, TunnelView};

    let mut listed = crate::hosts::tests::reference_hosts();
    let mappings = vec![
        Tunnel {
            sandbox_port: 8080,
            host: "127.0.0.1".into(),
            port: 3000,
        },
        Tunnel {
            sandbox_port: 9000,
            host: "api.example.org".into(),
            port: 443,
        },
    ];
    for (host, state) in listed[1..].iter_mut().zip([
        TunnelState::Up,
        TunnelState::Failed {
            reason: "Port 8080 is already in use.".into(),
        },
    ]) {
        host.outbound_tunnels = Some(mappings.clone());
        host.tunnels = Some(TunnelView {
            tunnels: mappings.clone(),
            state,
        });
    }
    listed
}

/// Compare green and amber dots alongside both sets of mappings. A tunnel failure should leave the host's
/// Connected label intact and give its own reason under Details.
pub(super) fn hosts_panel_ssh_tunnels_setup(state: &SceneState, _: &mut Window, cx: &mut App) {
    hosts_panel_scene(state, &hosts_with_tunnels(), true, cx);
}

/// Details on during a retry. The error on stdout should appear above the exit status and command,
/// even though the Tailscale command itself succeeded.
pub(super) fn hosts_panel_host_unreachable_setup(state: &SceneState, _: &mut Window, cx: &mut App) {
    use crate::hosts::tests::{aliased, connecting, host, reference_hosts};
    let mut listed = reference_hosts();
    listed[1] = aliased(
        host(
            2,
            "ssh",
            connecting(2, Some("Could not read the local Tailscale status")),
        ),
        "build-box",
        "dev@mesh-box",
    );
    listed[1].tailscale = true;
    listed[1].connection_failure = Some(crate::hosts::tests::tailscale_failure());
    hosts_panel_scene(state, &listed, true, cx);
}

/// With Details off, the frozen row shows its owner. Open its action menu
/// to capture Take over next to Retry and Remove.
pub(super) fn hosts_panel_owned_elsewhere_setup(state: &SceneState, _: &mut Window, cx: &mut App) {
    use crate::hosts::tests::{aliased, host, reference_hosts};
    use farhelm_proto::ui_channel::HostStateView;

    let mut listed = reference_hosts();
    listed[1] = aliased(
        host(
            2,
            "ssh",
            HostStateView::OwnedElsewhere {
                suspending_observed_at: None,
                host_identity: "install-2".into(),
                owner: farhelm_proto::HelmOwnerRefusal {
                    tag: "cd34".into(),
                    owner_revision: "owner-2".into(),
                    connected: true,
                    last_connected_at: 42,
                },
            },
        ),
        "build-box",
        "dev@buildbox.example",
    );
    hosts_panel_scene(state, &listed, false, cx);
    state
        .keep
        .borrow_mut()
        .push(Box::new(Pending(Cell::new(true))));
}

/// Details on with a Tensorlake sandbox, `gpu-sandbox`, whose credentials the helm could not deliver, below the
/// reference hosts (against reference `hosts-panel-details`, whose stack had no sandbox): the sandbox's row in the
/// advisory amber though it is connected, and its details naming the sandbox, its recipe and size, then "Credentials
/// not delivered:" with the earlier cleanup warning still visible when a later delivery fails. The tall column fits
/// four rows and the two reasons.
pub(super) fn hosts_panel_credentials_not_delivered_setup(
    state: &SceneState,
    _: &mut Window,
    cx: &mut App,
) {
    use crate::hosts::tests::{aliased, connected, host, reference_hosts};
    let mut sandbox = aliased(
        host(4, "tensorlake", connected()),
        "gpu-sandbox",
        "farhelm-host-fixture-gpubox",
    );
    sandbox.environment = Some(farhelm_proto::EnvironmentHostView {
        name: "farhelm-host-fixture-gpubox".into(),
        place_name: None,
        target: farhelm_proto::LaunchTarget::Environment {
            recipe: "rust-dev".into(),
            place: farhelm_proto::Place::TensorlakeAccount,
        },
        setup_unfinished: false,
        confirmed_missing: false,
        running_state: farhelm_proto::EnvironmentRunningState::Running,
        size: Some(farhelm_proto::recipes::RecipeSize {
            cpus: 2,
            memory_gb: 4,
            disk_gb: 20,
        }),
        tunnels: None,
    });
    sandbox.credential_warning = Some(
        "Claude recipe credential cleanup is pending (could not install the agent settings). \
             could not configure GitHub's git helper (exit status 1)"
            .into(),
    );
    let mut listed = reference_hosts();
    listed.push(sandbox);
    hosts_panel_scene(state, &listed, true, cx);
}

/// The pushed recipe catalog with the one recipe the sandbox scenes choose, `rust-dev`: 2 CPUs, 4 GB memory and 20 GB
/// disk on an image, with two packages and no snapshot built yet.
fn rust_dev_catalog() -> farhelm_proto::ui_channel::CollectionState {
    use farhelm_proto::ui_channel::{Collection, CollectionState, KeyedEntry};
    let recipe = serde_json::json!({
        "name": "rust-dev",
        "size": { "cpus": 2, "memory_gb": 4, "disk_gb": 20 },
        "base": { "kind": "image", "image": "team/devbox-base" },
        "packages": ["jq", "ripgrep"],
        "claude": null, "codex": null,
        "github_token_credential": null,
        "tunnels": [],
    });
    CollectionState {
        collection: Collection::Recipes,
        meta: crate::test_support::meta(&["rust-dev"]),
        entries: vec![KeyedEntry {
            key: "rust-dev".to_owned(),
            value: recipe,
        }],
    }
}

/// Run `open` once the fake helm, connected with the reference hosts and [`rust_dev_catalog`], has made its UI session,
/// as the Add host scenes open their dialog; the fake, the connection and the watch are kept for the scene's life.
/// Right after `open`, the recipe editor's credential catalog read is answered with no credentials, as Settings' recipe
/// editor scene answers it; the scenes that open no editor send no such read, and nothing else they send is answered.
fn with_sandbox_catalog(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
    open: impl Fn(&gpui::FocusHandle, &mut Window, &mut App) + 'static,
) {
    let (mut helm, handle, events) = FakeHelm::new();
    let connection = session::start(handle, events, None, cx);
    helm.connect(vec![
        crate::hosts::tests::hosts(&crate::hosts::tests::reference_hosts()),
        rust_dev_catalog(),
    ]);
    let handle = window.window_handle();
    let opener = state.ring.clone();
    let helm = Rc::new(RefCell::new(helm));
    let answering = helm.clone();
    super::once_ui_session(state, helm, connection, cx, move |cx| {
        let _ = handle.update(cx, |_, window, cx| open(&opener, window, cx));
        let mut helm = answering.borrow_mut();
        for read in helm.commands() {
            if read.path == "/api/credentials" {
                helm.reply(read.id, 200, Some(serde_json::json!([])));
            }
        }
    });
}

/// The Add host dialog on the Tensorlake sandbox kind with a key saved (against reference `host-add-dialog`, whose
/// stack had no Tensorlake account): the kind choice, Name holding `gpubox` and focus, Recipe with `rust-dev` chosen
/// and its summary, and the SSH key disclosure beside Cancel and Continue. It opens as Back reopens it
/// (`hosts::add::reopen_environment`), from the account as read, so no read is answered and no Tensorlake account reached.
pub(super) fn host_add_tensorlake_form_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    with_sandbox_catalog(state, window, cx, reopen_gpubox);
}

/// Reopen Add host on the sandbox kind as [`host_add_tensorlake_form_setup`] pictures it: `gpubox` and `rust-dev`
/// with an API key configured and the scene's ring handle as the opener.
fn reopen_gpubox(opener: &gpui::FocusHandle, window: &mut Window, cx: &mut App) {
    let mark = Mark::take(cx);
    let seed = crate::hosts::add::EnvironmentSeed {
        name: "gpubox".to_owned(),
        recipe: "rust-dev".to_owned(),
        ui: crate::environment_ui::StandaloneUi::Tensorlake,
        skip_at_open: false,
        problem: None,
    };
    let _ = crate::hosts::add::reopen_environment(opener, &mark, seed, window, cx);
}

/// The recipe editor inside Add host (against reference `host-add-dialog`, whose stack had no Tensorlake account), as
/// "New recipe…" in [`host_add_tensorlake_form_setup`]'s form opens it: the editor in place of the fields, focus in its
/// Name, and its Cancel and Save in Add host's footer, with no credentials in the catalog. The editor opens through
/// `hosts::add::open_new_recipe_for_opened` rather than by pressing Recipe and "New recipe…"; the form's own tests pin
/// that click path.
pub(super) fn host_add_tensorlake_recipe_editor_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    with_sandbox_catalog(state, window, cx, |opener, window, cx| {
        reopen_gpubox(opener, window, cx);
        crate::hosts::add::open_new_recipe_for_opened(window, cx);
    });
}

/// The creation question Continue opens for `gpubox` (against reference `host-add-setup-plan`, the SSH setup's
/// confirmation, since the reference stack had no Tensorlake account): its title and size, the helm's plan for a
/// sandbox from `rust-dev` in the helm's words with Copy plan, the billing callout with its pricing link, and Cancel,
/// Back and Create sandbox, focus on Cancel. Use a cold first launch to show the Prepare explanation.
/// The plan is the scene's own, so no Tensorlake account is reached.
pub(super) fn host_add_tensorlake_creation_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    use farhelm_proto::provisioning::{PlanStep, PlanSteps};
    with_sandbox_catalog(state, window, cx, |opener, window, cx| {
        let step = |id: &str, name: &str| PlanStep {
            id: id.into(),
            name: name.into(),
            paths: Vec::new(),
            explanation: None,
        };
        let steps = PlanSteps {
            lead: "Create a Tensorlake sandbox and set it up as a host".into(),
            kept: None,
            warning: None,
            steps: vec![
                step(
                    "build-snapshot",
                    "Build the snapshot for recipe rust-dev (packages, Claude Code and Codex; takes a few minutes)",
                ),
                PlanStep {
                    explanation: Some("Farhelm prepares a snapshot on first use, after a rebuild or Farhelm update, or when the prepared snapshot is more than 24 hours old.".into()),
                    ..step("prepare-snapshot", "Prepare snapshot")
                },
                step(
                    "create-sandbox",
                    "Create sandbox farhelm-host-fixture-gpubox with 2 CPUs, 4 GB memory and 20 GB disk from the prepared snapshot",
                ),
                step(
                    "configure-agents",
                    "Configure host credentials and agent endpoints, preserving other settings",
                ),
                step(
                    "attach-supervisor",
                    "Connect to the supervisor that starts when the sandbox boots",
                ),
            ],
        };
        let confirmation = std::iter::once(steps.lead.clone())
            .chain(
                steps
                    .steps
                    .iter()
                    .enumerate()
                    .map(|(n, step)| format!("{}. {}", n + 1, step.name)),
            )
            .map(|line| line + "\n")
            .collect();
        let resources = farhelm_proto::recipes::RecipeSize {
            cpus: 2,
            memory_gb: 4,
            disk_gb: 20,
        };
        let scope = farhelm_proto::environment::CreationScope::new(
            "rust-dev",
            farhelm_proto::Place::TensorlakeAccount,
            farhelm_proto::environment::CreationOwnership::Standalone,
            Some(resources),
        );
        let offer = crate::hosts::setup::Offer {
            key: crate::operations::OpKey::new_host_add(),
            probe_id: "golden-sandbox-plan".to_owned(),
            confirmation,
            steps,
            target: crate::hosts::setup::Target::Environment(crate::hosts::setup::Environment {
                opener: opener.clone(),
                name: "gpubox".to_owned(),
                recipe: "rust-dev".to_owned(),
                skip_at_open: false,
                creation: crate::hosts::setup::Creation {
                    ui: crate::environment_ui::StandaloneUi::Tensorlake,
                    summary: crate::environment_ui::CreationSummary::new(&scope)
                        .expect("the standalone offer has a billed allocation"),
                },
            }),
            mark: Mark::take(cx),
        };
        crate::hosts::setup::confirm(offer, window, cx);
    });
}

/// The reference screens' setup of `dev@new-box` (`host-setup-running-hosts-panel` and `host-setup-failed-hosts-panel`)
/// with Details on: the three reference hosts and `dev@new-box` failing to connect at `attempt`, its setup's eight steps
/// in `statuses`, the run in `status`, and `reason` on the failed step alone. Motion is reduced, so
/// the running step's ring and the status's dot hold still; the test clock does not move, so the elapsed time reads
/// "0:00" where the reference caught "0:06".
fn host_setup_scene(
    state: &SceneState,
    attempt: u32,
    status: farhelm_proto::provisioning::RunStatus,
    statuses: [farhelm_proto::provisioning::StepStatus; 8],
    reason: Option<&str>,
    cx: &mut App,
) {
    use crate::hosts::tests::{connecting, host, hosts, progress, reference_hosts, run};
    use farhelm_proto::provisioning::{ProvisioningOperation, StepStatus};
    ticker::set_reduced_motion(true, cx);
    let mut new_box = host(
        4,
        "ssh",
        connecting(
            attempt,
            Some(
                "SSH could not connect or log in to the host; SSH stderr: \"ssh: Could not resolve hostname new-box: \
                 Temporary failure in name resolution\"; cause: connection closed before hello",
            ),
        ),
    );
    new_box.name = "dev@new-box".into();
    new_box.destination = Some("dev@new-box".into());
    let mut listed = reference_hosts();
    listed.push(new_box);
    let names = [
        "Create directories",
        "Upload the farhelm binary",
        "Install the farhelm binary",
        "Write the systemd user unit",
        "Reload systemd user units",
        "Enable and start the supervisor",
        "Enable lingering, to start at boot",
        "Connect to the supervisor",
    ];
    let mut setup = run(4, ProvisioningOperation::Add, status);
    setup.steps = names
        .into_iter()
        .zip(statuses)
        .map(|(name, status)| {
            let failed = status == StepStatus::Failed;
            let mut step = crate::hosts::progress::tests::step(name, status);
            step.message = reason.filter(|_| failed).map(str::to_owned);
            step
        })
        .collect();
    setup.message = reason.map(|_| {
        "Connect to the supervisor failed. Choose Re-run in this host's menu to try again.".into()
    });
    hosts_panel_scene_with(state, vec![hosts(&listed), progress(&[setup])], true, cx);
}

/// `dev@new-box`'s setup at its first step (reference `host-setup-running-hosts-panel`): the inline status on its own
/// line under the name, the step list with the running step's amber ring and the rest pending.
pub(super) fn host_setup_running_hosts_panel_setup(
    state: &SceneState,
    _: &mut Window,
    cx: &mut App,
) {
    use farhelm_proto::provisioning::{RunStatus, StepStatus};
    let statuses = std::array::from_fn(|n| {
        if n == 0 {
            StepStatus::Running
        } else {
            StepStatus::Pending
        }
    });
    host_setup_scene(state, 3, RunStatus::Running, statuses, None, cx);
}

/// `dev@new-box`'s setup failed at its last step (reference `host-setup-failed-hosts-panel`): the phase words back,
/// seven steps checked green, the last crossed red with the helm's reason under it, and the run's message after them.
pub(super) fn host_setup_failed_hosts_panel_setup(
    state: &SceneState,
    _: &mut Window,
    cx: &mut App,
) {
    use farhelm_proto::provisioning::{RunStatus, StepStatus};
    let statuses = std::array::from_fn(|n| {
        if n == 7 {
            StepStatus::Failed
        } else {
            StepStatus::Completed
        }
    });
    host_setup_scene(
        state,
        4,
        RunStatus::Failed,
        statuses,
        Some("timed out waiting for the supervisor to connect"),
        cx,
    );
}

/// A retarget can still hold the host lock when Set up is pressed. The registered host shows the refusal under its row.
pub(super) fn host_setup_busy_refusal(state: &SceneState, window: &mut Window, cx: &mut App) {
    use crate::hosts::setup::{self, Target};
    use crate::operations::OpKey;
    let opener = state.ring.clone();
    let handle = window.window_handle();
    let host = crate::hosts::tests::reference_hosts().remove(1);
    setup_refusal_scene(
        state,
        host,
        "/api/hosts/provision",
        "this host is busy with another operation; once it finishes, run setup again",
        cx,
        move |host, cx| {
            let mut offer = setup::tests::reference_offer(opener.clone(), Mark::take(cx));
            offer.key = OpKey::host(&HostView::key(host.id));
            offer.target = Target::Registered {
                host: host.id,
                name: HostText::from_host(host.name.as_str()),
                icon: host.icon,
                color: host.color,
                creates: None,
            };
            setup::submit(offer, handle, cx);
        },
    );
}

/// Settle a real Hosts action against a fake helm, leaving the previous failed setup in the pushed progress list.
fn setup_refusal_scene(
    state: &SceneState,
    host: HostView,
    route: &'static str,
    reason: &'static str,
    cx: &mut App,
    send: impl Fn(&HostView, &mut App) + 'static,
) {
    use crate::hosts::tests::{hosts, progress, run};
    use farhelm_proto::provisioning::{ProvisioningOperation, RunStatus};
    let (mut helm, handle, events) = FakeHelm::new();
    let connection = session::start(handle, events, None, cx);
    let mut earlier = run(host.id, ProvisioningOperation::Add, RunStatus::Failed);
    earlier.message = Some("The previous setup could not connect".into());
    helm.connect(vec![
        hosts(std::slice::from_ref(&host)),
        progress(&[earlier]),
    ]);
    let panel = cx.new(HostsPanel::new);
    state.keep.borrow_mut().push(Box::new(panel));
    let helm = Rc::new(RefCell::new(helm));
    let answering = helm.clone();
    super::once_ui_session(state, helm, connection, cx, move |cx| {
        send(&host, cx);
        let mut helm = answering.borrow_mut();
        let command = helm
            .commands()
            .into_iter()
            .find(|command| command.path == route);
        let command = command.expect("the scene submitted its setup command");
        helm.reply(
            command.id,
            409,
            Some(serde_json::Value::String(reason.into())),
        );
    });
}

/// The Hosts panel with an Update on offer in two rows, Details off (no reference: the old reference screens show no
/// outdated host): `build-box` on an older build, "Old version" with the amber outlined `↑ Update`, and `gpu-1` refused
/// at the handshake on an older protocol, "Needs update" with the red one; the heading's Update all available.
pub(super) fn hosts_panel_updates_setup(state: &SceneState, _: &mut Window, cx: &mut App) {
    use crate::hosts::tests::{reference_hosts, skew};
    let mut listed = reference_hosts();
    listed[1].state = farhelm_proto::ui_channel::HostStateView::Connected {
        identity: Some("c1182bd3-a604-4d1e-855d-ccbf6c992b0b".into()),
        build_version: "0.15.0".into(),
        old_version: true,
        newer_version: false,
        refresh: farhelm_proto::ui_channel::RefreshView::Ok { sessions: 1 },
    };
    listed[2].state = skew(1, 2);
    hosts_panel_scene(state, &listed, false, cx);
}

/// `build-box`'s Update running at its second of three steps, Details off (no reference): the row stays folded and its
/// inline status takes the phase words' place, the count, the running step and the clock without the visible verb.
/// Motion is reduced, so the dot holds still, and the test clock does not move, so the elapsed time reads "0:00".
pub(super) fn host_update_running_hosts_panel_setup(
    state: &SceneState,
    _: &mut Window,
    cx: &mut App,
) {
    use crate::hosts::tests::{hosts, progress, reference_hosts, run};
    use farhelm_proto::provisioning::{ProvisioningOperation, RunStatus, StepStatus};
    ticker::set_reduced_motion(true, cx);
    let mut update = run(2, ProvisioningOperation::Update, RunStatus::Running);
    update.steps = [
        ("Upload the farhelm binary", StepStatus::Completed),
        ("Install the farhelm binary", StepStatus::Running),
        ("Connect to the supervisor", StepStatus::Pending),
    ]
    .into_iter()
    .map(|(name, status)| crate::hosts::progress::tests::step(name, status))
    .collect();
    hosts_panel_scene_with(
        state,
        vec![hosts(&reference_hosts()), progress(&[update])],
        false,
        cx,
    );
}

/// The Mac acquired the desktop app before Update could write anything. Hosts shows why the first step did not run.
pub(super) fn host_mac_update_app_refusal_setup(state: &SceneState, _: &mut Window, cx: &mut App) {
    use crate::hosts::tests::{connecting, hosts, progress, reference_hosts, run};
    use farhelm_proto::provisioning::{ProvisioningOperation, RunStatus, StepStatus};
    let reason = "Farhelm can't update that Mac remotely because the Farhelm desktop app is installed. Open Farhelm on that Mac to start or update it.";
    let mut listed = reference_hosts();
    listed[1].state = connecting(1, None);
    let mut update = run(2, ProvisioningOperation::Update, RunStatus::Failed);
    // Confirmation failed before any step could run.
    update.steps = [
        "Create directories",
        "Upload the farhelm binary",
        "Install the farhelm binary",
        "Write the per-user launchd job",
        "Restart the supervisor",
        "Connect to the supervisor",
    ]
    .map(|name| crate::hosts::progress::tests::step(name, StepStatus::Pending))
    .into();
    update.message = Some(reason.to_owned());
    // Leave the diagnosis below all six steps in the captured viewport.
    hosts_panel_scene_with(
        state,
        vec![hosts(&listed[1..2]), progress(&[update])],
        true,
        cx,
    );
}

/// `dev@new-box`'s setup at its third of eight steps, for the progress card scenes: the reference screens' new host and
/// steps (`host_setup_scene`'s), the first two completed, the third running with an explanation, the host connecting at
/// attempt 3 after `error`, and `message` as the run's own message. Motion is reduced, so the running step's ring holds
/// still, and the test clock does not move, so the elapsed time reads "0:00".
fn progress_card_scene(state: &SceneState, error: &str, message: Option<&str>, cx: &mut App) {
    use crate::hosts::tests::{connecting, host, hosts, progress, reference_hosts, run};
    use farhelm_proto::provisioning::{ProvisioningOperation, RunStatus, StepStatus};
    ticker::set_reduced_motion(true, cx);
    let mut new_box = host(4, "ssh", connecting(3, Some(error)));
    new_box.name = "dev@new-box".into();
    new_box.destination = Some("dev@new-box".into());
    let mut listed = reference_hosts();
    listed.push(new_box);
    let names = [
        "Create directories",
        "Upload the farhelm binary",
        "Install the farhelm binary",
        "Write the systemd user unit",
        "Reload systemd user units",
        "Enable and start the supervisor",
        "Enable lingering, to start at boot",
        "Connect to the supervisor",
    ];
    let mut setup = run(4, ProvisioningOperation::Add, RunStatus::Running);
    setup.steps = names
        .into_iter()
        .enumerate()
        .map(|(n, name)| {
            let status = match n {
                0 | 1 => StepStatus::Completed,
                2 => StepStatus::Running,
                _ => StepStatus::Pending,
            };
            let mut step = crate::hosts::progress::tests::step(name, status);
            if n == 2 {
                step.explanation = Some(
                    "Replaces the farhelm binary in ~/.local/bin and keeps the old one.".into(),
                );
            }
            step
        })
        .collect();
    setup.message = message.map(str::to_owned);
    hosts_panel_scene_with(state, vec![hosts(&listed), progress(&[setup])], false, cx);
}

/// The progress card of `dev@new-box`'s running setup (no reference picture; compared with the old stylesheet's
/// `.host-progress-*` rules): the host's mark and short name, "Setting up: 2 of 8 steps done" and the time, every step
/// with the running one ringed amber and its name set semibold over its explanation, and the connection detail.
pub(super) fn host_progress_card_setup(state: &SceneState, _: &mut Window, cx: &mut App) {
    progress_card_scene(
        state,
        "SSH could not connect or log in to the host; SSH stderr: \"ssh: Could not resolve hostname new-box: \
         Temporary failure in name resolution\"; cause: connection closed before hello",
        None,
        cx,
    );
}

/// The same card in a 300-pixel window with a long connection error and a long run message (no reference picture):
/// the list kept down to the running step, each diagnosis cut to its last whole lines, and "Full details in Hosts".
pub(super) fn host_progress_card_preview_setup(state: &SceneState, _: &mut Window, cx: &mut App) {
    let error = "SSH could not connect or log in to the host; SSH stderr: \"ssh: Could not resolve hostname new-box: \
                 Temporary failure in name resolution\"; cause: connection closed before hello";
    let message = "SSH could not connect or log in to the host (exit status 255) — host stderr: \
                   @@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@\n\
                   WARNING: REMOTE HOST IDENTIFICATION HAS CHANGED!\n\
                   @@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@\n\
                   IT IS POSSIBLE THAT SOMEONE IS DOING SOMETHING NASTY!\n\
                   Host key verification failed.";
    progress_card_scene(state, error, Some(message), cx);
}

/// The progress card of host 4 inside a stand-in of the chrome the layer manager's card form of hover help draws
/// around it (the tooltip's raised ground, border, radius and menu shadow, at the width its hover help gives it), which
/// the card fills. Made once the scene's snapshot has reached the store, which happens after the setup runs.
pub(super) fn progress_cards(state: &SceneState, _: &mut Window, cx: &mut App) -> AnyElement {
    let palette = theme::palette(cx);
    let kept = state.keep.borrow().iter().find_map(|kept| {
        kept.downcast_ref::<Entity<crate::hosts::ProgressCard>>()
            .cloned()
    });
    let card = kept.or_else(|| {
        let card = crate::hosts::progress_card(4, cx)?;
        state.keep.borrow_mut().push(Box::new(card.clone()));
        Some(card)
    });
    div()
        .w(crate::hosts::progress::card::WIDTH)
        .bg(theme::color(palette.bg_2))
        .border_1()
        .border_color(theme::color(palette.border))
        .rounded(theme::metrics::RADIUS_MD)
        .shadow(crate::layers::menu_shadow(palette))
        .children(card)
        .into_any_element()
}

/// The host refusal dialog for a refused Update of `build-box` below the upgrade floor (no reference: the old dialog's
/// look is reference `host-uninstall-refusal`, the same dialog for Uninstall): "Update host · build-box", the red
/// summary, the destination and the helm's numbered remedy with both stop commands, and Close with focus.
pub(super) fn host_update_refusal_setup(_: &SceneState, window: &mut Window, cx: &mut App) {
    use crate::hosts::refusal::{self, Refusal};
    let view = crate::hosts::tests::reference_hosts().remove(1);
    let words = HostText::from_host(
        "The host runs Farhelm \"0.12.0\", which is too old to update in place. The oldest version \
         this Farhelm can update from is 0.14.0.\n\
         1. On that host, stop its Farhelm supervisor service. If Farhelm set it up, run the command for that host's operating system.\n\
         Linux: systemctl --user disable --now farhelm-supervisor.service\n\
         macOS: launchctl bootout \"user/$(id -u)/io.farhelm.supervisor\"\n\
         2. Its Farhelm executable is \"/home/dev/.local/lib/farhelm/farhelm\". Remove its installation folder only if that folder is \
         dedicated to Farhelm (normally ~/.local/lib/farhelm). For a shared or custom binary \
         folder, remove only the Farhelm-owned files, including that executable, and do not \
         delete the shared parent folder.\n\
         3. Its data folder is \"/home/dev/.local/state/farhelm\". Keep it, or delete it only if you accept losing \
         its Farhelm data. A new installation may not use every feature's older data.\n\
         4. Remove the host from Farhelm and set it up again.",
    );
    let reason = crate::operations::Refusal {
        duplicate_identity: None,
        words,
        status: 409,
        markers: Vec::new(),
    };
    let mark = Mark::take(cx);
    let _ = refusal::open(
        Refusal::of("Update host", &view, &reason),
        &mark,
        window,
        cx,
    );
}

/// Add, Update and Uninstall use the same Mac capability check and get the same reason from the helm.
const MAC_MISSING_DATE: &str = "remote Mac provisioning requires the command date";

/// An Update can be refused before any step runs when its Mac is missing the service-stop clock.
pub(super) fn host_update_mac_clock(_: &SceneState, window: &mut Window, cx: &mut App) {
    mac_missing_date_refusal("Update host", window, cx);
}

/// Uninstall likewise cannot start without the clock that bounds its service-stop step.
pub(super) fn host_uninstall_mac_clock(_: &SceneState, window: &mut Window, cx: &mut App) {
    mac_missing_date_refusal(crate::hosts::uninstall::ACTION, window, cx);
}

/// The two existing-host actions show the capability requirement with the host's name and destination.
fn mac_missing_date_refusal(action: &'static str, window: &mut Window, cx: &mut App) {
    use crate::hosts::refusal::{self, Refusal};
    use crate::hosts::tests::{aliased, reference_hosts};
    let view = aliased(reference_hosts().remove(1), "mac-box", "dev@mac-box");
    let reason = crate::operations::Refusal {
        duplicate_identity: None,
        words: HostText::from_host(MAC_MISSING_DATE),
        status: 409,
        markers: Vec::new(),
    };
    let mark = Mark::take(cx);
    let _ = refusal::open(Refusal::of(action, &view, &reason), &mark, window, cx);
}

/// The host refusal dialog for an uninstall of `build-box` refused while a session still runs there (reference
/// `host-uninstall-refusal`, which the helm's real refusal drew): "Uninstall Farhelm · build-box", the red summary, the
/// destination and the helm's words, and Close with focus. No Remove: the helm marks no remedy on this refusal.
pub(super) fn host_uninstall_refusal_setup(_: &SceneState, window: &mut Window, cx: &mut App) {
    use crate::hosts::refusal::{self, Refusal};
    let view = crate::hosts::tests::reference_hosts().remove(1);
    let reason = crate::operations::Refusal {
        duplicate_identity: None,
        words: HostText::from_host(
            "uninstall is refused while sessions on this host have not ended or still have terminal tabs open: \
             \"migrate auth tokens\". Stop those sessions and close their tabs, then choose uninstall again",
        ),
        status: 409,
        markers: Vec::new(),
    };
    let mark = Mark::take(cx);
    let _ = refusal::open(
        Refusal::of(crate::hosts::uninstall::ACTION, &view, &reason),
        &mark,
        window,
        cx,
    );
}

/// The uninstall confirmation for the reference screens' `build-box` (no reference: the old dialog was not captured),
/// as its menu's Uninstall opens it once the helm's plan arrives: the host's mark, name, phase and build, the numbered
/// plan with its paths and Copy plan, the kept data in its amber note, and Cancel and Uninstall, focus on Cancel. The
/// question opens once the connection has a UI session, as the removal confirmation's scene does; the fake, the
/// connection and the watch are kept for the scene's life.
pub(super) fn host_uninstall_confirmation_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    let (mut helm, handle, events) = FakeHelm::new();
    let connection = session::start(handle, events, None, cx);
    helm.connect(vec![crate::hosts::tests::hosts(
        &crate::hosts::tests::reference_hosts(),
    )]);
    let handle = window.window_handle();
    super::once_ui_session(state, helm, connection, cx, move |cx| {
        let _ = handle.update(cx, |_, window, cx| {
            let mark = Mark::take(cx);
            let view = crate::hosts::tests::reference_hosts().remove(1);
            crate::hosts::uninstall::confirm_for_golden(view, &mark, window, cx);
        });
    });
}

/// `build-box`'s uninstall running at its second of six steps, Details off (no reference): the running row opens by
/// itself, its inline status reading "Uninstalling", the count, the running step and the clock, and the run's steps
/// under it with Collapse. Motion is reduced, so the dot holds still, and the test clock does not move, so the elapsed
/// time reads "0:00".
pub(super) fn host_uninstall_running_hosts_panel_setup(
    state: &SceneState,
    _: &mut Window,
    cx: &mut App,
) {
    use crate::hosts::tests::{hosts, progress, reference_hosts, run};
    use farhelm_proto::provisioning::{ProvisioningOperation, RunStatus, StepStatus};
    ticker::set_reduced_motion(true, cx);
    let mut uninstall = run(2, ProvisioningOperation::Uninstall, RunStatus::Running);
    uninstall.steps = crate::hosts::uninstall::tests::reference_steps()
        .steps
        .iter()
        .enumerate()
        .map(|(n, planned)| {
            let status = match n {
                0 => StepStatus::Completed,
                1 => StepStatus::Running,
                _ => StepStatus::Pending,
            };
            crate::hosts::progress::tests::step(&planned.name, status)
        })
        .collect();
    hosts_panel_scene_with(
        state,
        vec![hosts(&reference_hosts()), progress(&[uninstall])],
        false,
        cx,
    );
}

/// The Hosts panel after this window uninstalled `build-box` (no reference): the two hosts left and, above them, the
/// one-line removal notice, "Removed from build-box · data kept", with Copy and ×. The notice is shown once the
/// connection has a UI session, since it belongs to that session's operation store.
pub(super) fn hosts_panel_uninstall_notice_setup(state: &SceneState, _: &mut Window, cx: &mut App) {
    let mut listed = crate::hosts::tests::reference_hosts();
    listed.remove(1);
    let (mut helm, handle, events) = FakeHelm::new();
    let connection = session::start(handle, events, None, cx);
    helm.connect(vec![crate::hosts::tests::hosts(&listed)]);
    let panel = cx.new(HostsPanel::new);
    super::once_ui_session(state, helm, connection, cx, |cx| {
        crate::hosts::uninstall::show_notice_for_golden(
            "build-box",
            "/home/dev/.local/state/farhelm",
            cx,
        );
    });
    state.keep.borrow_mut().push(Box::new(panel));
}

/// The Hosts panel a scene's setup made, as [`hosts_panels`] draws it, in a column tall enough for a setup's eight
/// steps under its row and a failure's messages after them, as the reference screens' sidebar was.
pub(super) fn tall_hosts_panels(state: &SceneState, _: &mut Window, cx: &mut App) -> AnyElement {
    let palette = theme::palette(cx);
    let panel = state
        .keep
        .borrow()
        .iter()
        .find_map(|kept| kept.downcast_ref::<Entity<HostsPanel>>().cloned());
    div()
        .w(theme::metrics::SIDEBAR_WIDTH - px(56.))
        .h(px(900.))
        .bg(theme::color(palette.bg_1))
        .children(panel)
        .into_any_element()
}

/// The Hosts panel a scene's setup made, in the sidebar's column beside the rail (the sidebar's width less the rail's
/// 56 pixels) on the sidebar's surface.
pub(super) fn hosts_panels(state: &SceneState, _: &mut Window, cx: &mut App) -> AnyElement {
    let palette = theme::palette(cx);
    let panel = state
        .keep
        .borrow()
        .iter()
        .find_map(|kept| kept.downcast_ref::<Entity<HostsPanel>>().cloned());
    div()
        .w(theme::metrics::SIDEBAR_WIDTH - px(56.))
        .h(px(394.))
        .bg(theme::color(palette.bg_1))
        .children(panel)
        .into_any_element()
}

/// The reference screens' hosts in the Hosts panel, then `build-box`'s menu opened from its toggle (reference
/// `host-menu`): the header naming it, its destination and build, then Retry, highlighted, Update, Settings, and
/// Uninstall and Remove behind a separator.
/// The menu opens through [`host_menu_scene`] once the toggle has been drawn.
pub(super) fn host_menu_setup(state: &SceneState, _: &mut Window, cx: &mut App) {
    hosts_panel_scene(state, &crate::hosts::tests::reference_hosts(), false, cx);
    state
        .keep
        .borrow_mut()
        .push(Box::new(Pending(Cell::new(true))));
}

/// The Hosts panel at the scene's left, so its menu has room beside it, and once its toggles have been drawn, one press
/// of `build-box`'s toggle after that frame.
pub(super) fn host_menu_scene(state: &SceneState, window: &mut Window, cx: &mut App) -> AnyElement {
    let panel = state
        .keep
        .borrow()
        .iter()
        .find_map(|kept| kept.downcast_ref::<Entity<HostsPanel>>().cloned());
    if let Some(panel) = panel
        && panel.read(cx).toggle_drawn(2)
        && take_pending(state)
    {
        window.defer(cx, move |window, cx| {
            panel.update(cx, |panel, cx| panel.toggle_menu(2, window, cx))
        });
    }
    div()
        .size_full()
        .child(hosts_panels(state, window, cx))
        .into_any_element()
}

/// The reference screens' hosts, with `build-box`'s settings open as its menu opens them (reference
/// `host-settings-dialog`, redrawn for the split dialog): the header with its mark, name, phase and build, the sidebar
/// listing Connection, Appearance, Checkouts, Permissions, Credentials and Tunnels. The Connection page opens with
/// focus on the destination's Edit. Open once the UI session has the host snapshot. Answer the checkout read as the
/// reference stack had it: no folder of the host's own and no default, so the field shows "No default set". The
/// credential catalog's read, sent as it opens for `build-box`'s Credentials section, is answered at once with one
/// GitHub token and one endpoint token, so the section's pickers are ready rather than loading. The fake, the
/// connection and the watch are kept for the scene's life.
pub(super) fn host_settings_dialog_setup(state: &SceneState, window: &mut Window, cx: &mut App) {
    host_settings_scene(state, window, cx, false);
}

/// A working SSH alias can be refused by Tailscale mode. Keep the address format guidance next to the switch.
pub(super) fn host_settings_tailscale_format_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    host_settings_scene(state, window, cx, true);
}

/// Open the real dialog and settle its initial read before the refusal scene edits the SSH route.
fn host_settings_scene(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
    invalid_tailscale_address: bool,
) {
    let (helm, handle, events) = FakeHelm::new();
    let connection = session::start(handle, events, None, cx);
    let helm = Rc::new(RefCell::new(helm));
    let mut listed = hosts_with_tunnels();
    if invalid_tailscale_address {
        listed[1].destination = Some("dev_box".into());
    }
    helm.borrow_mut()
        .connect(vec![crate::hosts::tests::hosts(&listed)]);
    let handle = window.window_handle();
    // The scene's ring handle stands in for the menu's toggle, as it stands in for the gear in the Settings scenes.
    let opener = state.ring.clone();
    let answering = helm.clone();
    super::once_ui_session(state, helm, connection, cx, move |cx| {
        let _ = handle.update(cx, |_, window, cx| {
            let mark = Mark::take(cx);
            crate::hosts::open_settings(2, &opener, &mark, window, cx);
        });
        let mut helm = answering.borrow_mut();
        for read in helm.commands() {
            if read.path == "/api/hosts/2/checkout-root" {
                let answer = serde_json::json!({ "root": null, "default": null });
                helm.reply(read.id, 200, Some(answer));
            }
            if read.path == "/api/credentials" {
                let entry = |name: &str, kind: &str| {
                    serde_json::json!({ "name": name, "kind": kind, "created_at": 1_794_647_100,
                                        "updated_at": 1_794_647_100, "revision": 1, "used_by": [] })
                };
                let answer = serde_json::json!([
                    entry("ci-token", "github_token"),
                    entry("work-endpoint", "endpoint_token"),
                ]);
                helm.reply(read.id, 200, Some(answer));
            }
        }
        if invalid_tailscale_address {
            let _ = handle.update(cx, |_, window, cx| {
                crate::hosts::enable_tailscale_for_golden(window, cx)
            });
            let save = helm
                .commands()
                .into_iter()
                .find(|command| command.path == "/api/hosts/2/tailscale")
                .expect("the switch sent a mode change");
            let guidance = "Tailscale mode needs a node name, full Tailscale DNS name, or IP address. \
                            An SSH login is optional (login@address).";
            helm.reply(save.id, 400, Some(serde_json::json!(guidance)));
        }
    });
}

/// Let the dialog draw Connection once before the Credentials or Tunnels scene switches pages. Both exercise
/// the same sidebar transition that a user makes after opening Host settings.
pub(super) fn host_settings_dialog_end_setup(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) {
    host_settings_dialog_setup(state, window, cx);
    state
        .keep
        .borrow_mut()
        .push(Box::new(Pending(Cell::new(true))));
}

/// Keep Credentials in `host-settings-dialog-end` even though Tunnels now follows it. With no edits the footer
/// shows its note about which pages need Save.
pub(super) fn host_settings_dialog_end(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    if layers::any_open(window, cx) && take_pending(state) {
        window.defer(cx, |_, cx| crate::hosts::show_credentials_for_golden(cx));
    }
    div().into_any_element()
}

/// Removing the second mapping should leave the first row, the shared-host warning, the unsaved dot and the
/// pinned Save and Discard buttons visible together.
pub(super) fn host_settings_tunnels(
    state: &SceneState,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    if layers::any_open(window, cx) && take_pending(state) {
        window.defer(cx, |_, cx| crate::hosts::show_tunnels_for_golden(cx));
    }
    div().into_any_element()
}
