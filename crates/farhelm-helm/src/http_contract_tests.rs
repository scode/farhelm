//! Golden JSON for the helm's HTTP views of sessions and hosts, and for the
//! recipe Delete refusal that lists hosts.
//!
//! The files under `crates/farhelm-helm/http-contract/` are the contract. The
//! tests here prove that the helm serializes exactly those bytes' JSON value,
//! so a field added or renamed on the helm side fails here first. The old
//! Dioxus UI kept its own decoders for [`SessionListBody`] and [`HostView`]
//! and decoded the same files with them; that half went when that UI was
//! deleted. The desktop app's startup check still decodes
//! `host-list.json` (`crates/farhelm-desktop/src/local_host.rs`), so a helm
//! change that breaks its read of the local row fails there too.
//!
//! The values are fully populated on purpose: an `Option` left at `None` or a
//! defaulted field would let a rename of that field slip through both sides.
//! Connecting uses final setup rather than its initial stage so the fixture also
//! catches a projection that replaces observed progress with a default.

use crate::aggregate::{SessionListBody, SessionRow};
use crate::hosts::{HostStateView, HostView, RefreshView};
use farhelm_proto::{
    GithubRepo, LaunchEffort, LaunchHarness, LaunchPermission, LaunchSelection, RestartOffer,
    SessionInfo, SessionStatus, TabInfo, WorkingCopyInfo,
};

/// The one session-list fixture.
const SESSION_LIST_JSON: &str = include_str!("../http-contract/session-list.json");

/// The one host-list fixture.
const HOST_LIST_JSON: &str = include_str!("../http-contract/host-list.json");

/// The one recipe-in-use refusal fixture.
const RECIPE_IN_USE_JSON: &str = include_str!("../http-contract/recipe-in-use.json");

/// A `GET /api/sessions` body whose single row sets every field the wire
/// carries, including the helm's own row fields beside the flattened
/// `SessionInfo`. These are public references, written out independently of
/// the production projection so the shared fixture also pins the boundary.
fn session_list_body() -> SessionListBody {
    let repo = GithubRepo {
        owner: "octo".to_string(),
        name: "widgets".to_string(),
    };
    // Composed by the real compiler, so the row's start and resume
    // commands are the ones a session launched from these choices carries,
    // and `invocation` is what the listing derives from them.
    let launch = crate::launches::compile(LaunchSelection {
        custom_agent: None,
        guarded_reviewer: None,
        permission_flags: None,
        harness: LaunchHarness::Codex,
        model: Some("gpt-5".to_string()),
        effort: Some(LaunchEffort::High.into()),
        permissions: Some(LaunchPermission::Yolo),
        wrapper_prefix: None,
        container: None,
        workspace_trust: Some(true),
    })
    .expect("a valid Codex selection compiles");
    let info = SessionInfo {
        persistent_hook_setup: Default::default(),
        tracking_skip: None,
        terminal_missing: false,
        unsaved_conversation: None,
        launch_order: Default::default(),
        screen_yolo: false,
        permission_summary: None,
        claude_trust_prompt: false,
        unknown_authoritative: false,
        workspace_trust_prompt: false,
        agent_instance: None,
        restart_settling: false,
        has_background_work: false,
        background_work_unknown: false,
        agent_kind: farhelm_proto::AgentKind::Codex,
        id: "11111111-1111-4111-8111-111111111111:fh-0123abcd".to_string(),
        title: "Fix the widget".to_string(),
        created_at: 1_700_000_000,
        last_activity_at: 1_700_000_100,
        last_work_started_at: 1_700_000_050_000,
        creation_seq: Some(7),
        cwd: "~/src/widgets".to_string(),
        canonical_cwd: Some("/home/user/src/widgets".to_string()),
        invocation: launch.display_command(),
        launch,
        status: SessionStatus::Exited { exit_code: Some(3) },
        annotation: Some("left a note".to_string()),
        restart_offer: RestartOffer::Resume,
        tabs: vec![TabInfo {
            id: "tab-1".to_string(),
            number: None,
        }],
        github_repo: Some(repo.clone()),
        working_copy: Some(WorkingCopyInfo {
            id: "wc-1".to_string(),
            repo,
            canonical_path: "/home/user/src/widgets".to_string(),
            origin_session_id: "11111111-1111-4111-8111-111111111111:fh-0123abcd".to_string(),
        }),
        notifications: vec![farhelm_proto::SessionNotification {
            seq: 4,
            at: 1_700_000_095,
            text: "Restart stopped offering to resume the conversation.".to_string(),
            dropped_conversation_id: None,
            podman_container_ids: vec![],
            resolved: true,
        }],
    };
    SessionListBody {
        sessions: vec![SessionRow {
            info,
            host: 2,
            entry_uuid: "11111111-1111-4111-8111-111111111111".to_string(),
            host_identity: Some("install-identity".to_string()),
            host_name: "buildbox".to_string(),
            stale: true,
            seen_activity_at: Some(1_700_000_090),
            seen_marked_at: Some(1_700_000_100),
            pinned: true,
            pin_position: Some(7),
            group: Some(3),
            mute: Some(farhelm_proto::SessionMute {
                until: Some(1_700_003_600_000),
            }),
            // Helm-only and never serialized, so the contract has nothing to show for it.
            activity_order_hold: None,
            notifications_read_through: 3,
            late_successes: Default::default(),
            blocked: true,
        }],
        groups: vec![farhelm_proto::ui_channel::SessionGroup {
            id: 3,
            name: "Widgets".into(),
            position: 0,
            collapsed: false,
            members: 2,
        }],
        total: 5,
        matching: Some(1),
        truncated: true,
    }
}

/// A `GET /api/hosts` body with one host per connection phase, so every
/// `HostStateView` variant's payload is pinned.
fn host_list_body() -> serde_json::Value {
    let host = |id: i64, kind: &'static str, state: HostStateView| HostView {
        environment: None,
        container_check: None,
        id,
        tailscale: id == 2,
        entry_uuid: "11111111-1111-4111-8111-111111111111".to_string(),
        kind: kind.to_string(),
        destination: (kind != "local").then(|| format!("user@host{id}")),
        alias: (kind != "local").then(|| format!("alias{id}")),
        name: format!("host{id}"),
        identity: Some(format!("identity{id}")),
        remote_farhelm: (kind != "local").then(|| "~/.local/bin/farhelm".to_string()),
        remote_state_dir: (kind != "local").then(|| "~/.local/state/farhelm".to_string()),
        yolo_without_asking: false,
        commands_without_asking: false,
        own_sessions_without_asking: false,
        is_session_owned: false,
        links_without_asking: false,
        local_links_without_asking: false,
        icon: Default::default(),
        color: Default::default(),
        retry_probe: matches!(state, HostStateView::Unreachable { .. })
            .then_some(farhelm_proto::ui_channel::RetryProbe::Running),
        state,
        connection_failure: None,
        incarnation: 4,
        trash_epoch: 0,
        wake_outcome: None,
        removal_outcome: None,
        credentials: None,
        outbound_tunnels: None,
        tunnels: None,
        credential_warning: None,
        provisioning_warning: None,
    };
    let mut hosts = vec![
        host(
            1,
            "local",
            HostStateView::Connected {
                identity: Some("identity1".to_string()),
                build_version: "0.16.0".to_string(),
                old_version: false,
                newer_version: false,
                refresh: RefreshView::Ok { sessions: 3 },
            },
        ),
        host(
            2,
            "ssh",
            HostStateView::Connecting {
                attempt: 2,
                stage: crate::manager::ConnectionStage::SettingUp,
                last_error: Some("connection refused".to_string()),
            },
        ),
        host(
            3,
            "ssh",
            HostStateView::Unreachable {
                cause: "transport-failure".to_string(),
                last_error: "timed out".to_string(),
            },
        ),
        host(
            4,
            "ssh",
            HostStateView::VersionSkew {
                peer_protocol: 28,
                peer_build: "0.15.0".to_string(),
                our_protocol: 29,
                our_build: "0.16.0".to_string(),
                remediation: "Update the host.".to_string(),
                other_manager: None,
            },
        ),
        host(
            5,
            "ssh",
            HostStateView::IdentityMismatch {
                recorded: "old".to_string(),
                reported: "new".to_string(),
            },
        ),
        host(
            6,
            "ssh",
            HostStateView::IdentityUnverified {
                recorded: "old".to_string(),
            },
        ),
        host(
            7,
            "ssh",
            HostStateView::Duplicate {
                twin: 2,
                identity: "identity2".to_string(),
            },
        ),
        host(
            8,
            "ssh",
            HostStateView::Retired {
                reason: "removed".to_string(),
            },
        ),
        host(
            9,
            "ssh",
            HostStateView::Connected {
                identity: None,
                build_version: "0.15.0".to_string(),
                old_version: true,
                newer_version: false,
                refresh: RefreshView::Failed {
                    error: "list failed".to_string(),
                },
            },
        ),
        host(
            10,
            "ssh",
            HostStateView::Connected {
                identity: None,
                build_version: "0.16.0".to_string(),
                old_version: false,
                newer_version: false,
                refresh: RefreshView::Pending,
            },
        ),
        // A session-owned sandbox carries its fresh launch target and metadata.
        // The ordinary host fixtures also pin omission of the environment field.
        HostView {
            is_session_owned: true,
            environment: Some(environment_view(
                11,
                farhelm_proto::EnvironmentRunningState::Running,
            )),
            ..host(
                11,
                "tensorlake",
                HostStateView::Connected {
                    identity: Some("identity11".to_string()),
                    build_version: "0.16.0".to_string(),
                    old_version: false,
                    newer_version: false,
                    refresh: RefreshView::Ok { sessions: 1 },
                },
            )
        },
        // The suspended sandbox carries a late Resume failure's outcome, so
        // `wake_outcome`'s tag, `result` word and `reason` are pinned too.
        HostView {
            environment: Some(environment_view(
                12,
                farhelm_proto::EnvironmentRunningState::NotRunning,
            )),
            wake_outcome: Some(farhelm_proto::ui_channel::WakeOutcome {
                request: "contract-fixture".to_string(),
                outcome: farhelm_proto::ui_channel::WakeResult::Failed {
                    reason: "Tensorlake did not finish resuming this host within 120 seconds. \
                             Try again."
                        .to_string(),
                },
            }),
            ..host(
                12,
                "tensorlake",
                HostStateView::Suspended {
                    observed_at: 1_700_000_100_000,
                    suspended_by_farhelm_at: Some(1_700_000_000_000),
                    suspend_cause: farhelm_proto::SuspendCause::User,
                    resume_failed: None,
                },
            )
        },
    ];
    // Hosts that can hold containers carry their Podman check: a passed one
    // being checked again, a refused one with its reason, and a passed one whose
    // account does not linger, so every field is
    // set somewhere. The rest leave `container_check` out, as a sandbox or
    // container host always does.
    hosts[0].container_check = Some(farhelm_proto::ui_channel::ContainerCheckView {
        duplicate_identity: None,
        checked_at: Some(1_700_000_200),
        refreshing: true,
        usable: true,
        reason: None,
        lingering_command: None,
        check_id: Some(1),
        lingering_target: None,
        lingering_unverified: false,
    });
    hosts[1].container_check = Some(farhelm_proto::ui_channel::ContainerCheckView {
        duplicate_identity: None,
        checked_at: Some(1_700_000_300),
        refreshing: false,
        usable: false,
        reason: Some("Podman is not installed on this host".to_string()),
        lingering_command: None,
        check_id: Some(2),
        lingering_target: None,
        lingering_unverified: false,
    });
    hosts[8].container_check = Some(farhelm_proto::ui_channel::ContainerCheckView {
        duplicate_identity: None,
        checked_at: Some(1_700_000_400),
        refreshing: false,
        usable: true,
        reason: None,
        lingering_command: Some("sudo loginctl enable-linger dev".to_string()),
        check_id: Some(3),
        lingering_target: Some("a".repeat(64)),
        lingering_unverified: true,
    });
    // A refused check needs the raw fields alongside the HTTP explanation.
    // The other checks pin omission when no identity is in dispute.
    let duplicate = farhelm_proto::ui_channel::DuplicateIdentityRefusal {
        identity: "identity2".into(),
        holder_name: Some("host2".into()),
        surface: farhelm_proto::ui_channel::DuplicateIdentitySurface::ContainerCheck,
    };
    hosts[6].container_check = Some(farhelm_proto::ui_channel::ContainerCheckView {
        reason: Some(crate::manager::duplicate_refusal_text(&duplicate)),
        duplicate_identity: Some(duplicate),
        checked_at: None,
        refreshing: false,
        usable: false,
        lingering_command: None,
        check_id: None,
        lingering_target: None,
        lingering_unverified: false,
    });
    // An ordinary SSH host's own credential choices, every field set somewhere.
    // The local host and environment hosts leave `credentials` out.
    hosts[1].credentials = Some(farhelm_proto::ui_channel::HostCredentialsView {
        claude: Some(farhelm_proto::recipes::EndpointView {
            base_url: "https://llm.example/v1".to_string(),
            token_credential: Some("work-endpoint".to_string()),
        }),
        codex: Some(farhelm_proto::recipes::EndpointView {
            base_url: "http://127.0.0.1:8080".to_string(),
            token_credential: None,
        }),
        github_token_credential: Some("work-github".to_string()),
    });
    // Delivery warnings have the same wire field on every host.
    hosts[1].credential_warning = Some("could not install the GitHub token".to_string());
    // Pin both fields together, including the full text of a dismissed warning.
    hosts[1].provisioning_warning = Some(farhelm_proto::provisioning::ProvisioningWarning {
        operation: farhelm_proto::provisioning::ProvisioningOperation::Update,
        warnings: vec!["Lingering was refused".into()],
        dismissed: true,
    });
    // Pin both the saved mapping and the connected lease. A disconnected
    // host still has the former, so clients need distinct wire fields.
    let mapping = farhelm_proto::recipes::Tunnel {
        sandbox_port: 8080,
        host: "localhost".to_string(),
        port: 3000,
    };
    hosts[9].outbound_tunnels = Some(vec![mapping.clone()]);
    hosts[9].tunnels = Some(farhelm_proto::TunnelView {
        tunnels: vec![mapping],
        state: farhelm_proto::TunnelState::Up,
    });
    // The route builds its envelope with `json!` rather than a struct
    // (`hosts::list_hosts`); this is the same envelope.
    serde_json::json!({ "hosts": hosts })
}

/// Pin the same recipe and size on a session-owned and a standalone host.
/// A connection failure alone would not tell the client whether either runs.
fn environment_view(
    id: i64,
    running_state: farhelm_proto::EnvironmentRunningState,
) -> farhelm_proto::EnvironmentHostView {
    farhelm_proto::EnvironmentHostView {
        name: format!("farhelm-host-k7q2-host{id}-m3x9"),
        place_name: None,
        tunnels: None,
        setup_unfinished: false,
        confirmed_missing: false,
        running_state,
        target: farhelm_proto::LaunchTarget::Environment {
            recipe: "rust-dev".into(),
            place: farhelm_proto::Place::TensorlakeAccount,
        },
        size: Some(farhelm_proto::recipes::RecipeSize {
            cpus: 2,
            memory_gb: 4,
            disk_gb: 20,
        }),
    }
}

/// Parse a fixture, naming the file on failure so a hand edit that broke the
/// JSON is obvious.
fn fixture(name: &str, text: &str) -> serde_json::Value {
    serde_json::from_str(text).unwrap_or_else(|e| panic!("{name} is not valid JSON: {e}"))
}

/// Why this matters: the UI decodes `GET /api/sessions` with a hand-kept
/// mirror, and a helm-side rename would otherwise reach users as rows that
/// silently lose a field.
///
/// Specification: the helm's session-list body, with every field set,
/// serializes to exactly the shared fixture's JSON value.
#[farhelm_testtrace::test]
fn session_list_body_serializes_to_the_shared_fixture() {
    let actual = serde_json::to_value(session_list_body()).unwrap();
    assert_eq!(
        actual,
        fixture("session-list.json", SESSION_LIST_JSON),
        "the helm's session-list JSON changed; update \
         crates/farhelm-helm/http-contract/session-list.json to:\n{}",
        serde_json::to_string_pretty(&actual).unwrap()
    );
}

/// Startup and the Hosts panel read the same listing. A Retry has to
/// reach both without changing the unreachable host's phase.
///
/// Specification: a host list with one host per connection phase serializes
/// to exactly the shared fixture's JSON value.
#[farhelm_testtrace::test]
fn host_list_serializes_to_the_shared_fixture() {
    let actual = host_list_body();
    assert_eq!(
        actual,
        fixture("host-list.json", HOST_LIST_JSON),
        "the helm's host-list JSON changed; update \
         crates/farhelm-helm/http-contract/host-list.json to:\n{}",
        serde_json::to_string_pretty(&actual).unwrap()
    );
}

/// Why this matters: the desktop app reads this refusal as a list of hosts and
/// replays the same file in its own tests, so neither side can change the
/// shape alone.
///
/// Specification: the refusal of a Delete whose recipe two hosts use has
/// exactly the shared fixture as its body.
#[farhelm_testtrace::test]
async fn the_recipe_in_use_refusal_serializes_to_the_shared_fixture() {
    use farhelm_proto::recipes::RecipeHost;
    let host = |id, name: &str| RecipeHost {
        id,
        name: name.to_string(),
    };
    let response = crate::environment::recipes::refusal_response(
        "rust-dev",
        crate::environment::recipes::Refusal::InUse(vec![
            host(7, "farhelm-host-k7q2-host7-m3x9"),
            host(12, "gpu box"),
        ]),
    );
    let body = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&body).unwrap(),
        fixture("recipe-in-use.json", RECIPE_IN_USE_JSON)
    );
}
