//! Checkout configuration: WHERE fresh checkouts are created (a working-copy
//! root) and WHAT runs after cloning (an optional post-clone shell command),
//! plus the `farhelm helm checkout-config` CLI that edits it.
//! Global prepared-checkout and agent-trust switches are frozen for each create;
//! their dedicated client routes do not change destination-preview revisions.
//!
//! The shape is a global setting with optional per-host overrides, stored in
//! helm.db (tables introduced in schema 27 — see
//! [`crate::store::CHECKOUT_CONFIG_SCHEMA`] for their current shape). Preview
//! and create consume the same resolved snapshot.
//! The running helm observes CLI writes and invalidates client readers.
//! Only a cache clear or switching off ready checkouts contacts hosts here.
//! Neither creates directories or runs the configured hook.
//! Dedicated authenticated client routes expose the all-hosts root and
//! post-clone command, and each host's own root alongside its global default.
//! Per-host post-clone overrides remain outside client replies.
//!
//! ## Inheritance semantics (binding)
//!
//! - A NULL override (or no override row at all) means INHERIT the global
//!   value for that field. Clearing a host override returns that field to
//!   inheritance; clearing a global value unsets it.
//! - An EMPTY post-clone string is an explicit DISABLED. It is stored
//!   verbatim and normalized to "no hook" only AFTER inheritance resolves,
//!   so a host override of `""` disables a hook that the global setting
//!   would otherwise provide — distinguishable from NULL, which would
//!   inherit it.
//! - Every ACTUAL change to a stored root or hook (global or override) increments
//!   the global `revision`, in the same transaction as the change. Writing
//!   the value that is already there bumps nothing, so the revision is a
//!   cheap changed-only signal for future readers.
//!   The separate per-agent trust and prepared-checkout switches change no path
//!   and leave previews valid. Accepted creates retain their resolved choices.
//! - Overrides are config for the REGISTRY ROW: a retarget or adoption of
//!   that row leaves them in place (they say nothing about the machine that
//!   used to be behind it), while removing the host cascades them away.

use crate::store::{HelmStore, HostId, HostRow};
use anyhow::Context;
use farhelm_proto::{CheckoutCacheClearScope, LaunchHarness};
use rusqlite::OptionalExtension;
use std::path::{Path, PathBuf};

/// One explicit all-hosts choice, without exposing other checkout configuration.
/// Missing or extra fields are refused rather than interpreted as a default.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CheckoutSpareBody {
    enabled: bool,
}

/// Read the choice for future creates; retained creates carry their own value.
pub(crate) async fn get_checkout_spare(
    axum::extract::State(state): axum::extract::State<std::sync::Arc<crate::AppState>>,
) -> axum::response::Response {
    use axum::response::IntoResponse;
    match state.store.checkout_config_snapshot(None).await {
        Ok(snapshot) => axum::Json(CheckoutSpareBody {
            enabled: snapshot.keep_spare,
        })
        .into_response(),
        Err(error) => crate::http_error(error),
    }
}

/// Persist and announce the global switch under the router's mutation ownership.
/// A disconnected caller cannot leave a committed write without invalidation.
/// Path previews and accepted launches retain their choices. R-9D6XX covers
/// the separate best-effort discard.
pub(crate) async fn put_checkout_spare(
    axum::extract::State(state): axum::extract::State<std::sync::Arc<crate::AppState>>,
    axum::Json(body): axum::Json<CheckoutSpareBody>,
) -> axum::response::Response {
    use axum::response::IntoResponse;
    match state.store.set_keep_spare(body.enabled).await {
        Ok(()) => {
            state.manager.events().bump();
            if !body.enabled {
                // The snapshot fixes the recipients. A host that reconnects
                // before we get its client has a new incarnation and misses
                // this discard. Each send can outlive the save independently.
                for host in state.manager.snapshots() {
                    if host.state.is_connected()
                        && let Ok((claim, client)) =
                            crate::sessions::host_client(&state, host.id).await
                        && claim.incarnation == host.incarnation
                    {
                        let store = state.store.clone();
                        tokio::spawn(async move {
                            if let Err(error) = discard_ready_checkouts(&store, &client).await {
                                tracing::warn!(
                                    host = host.id,
                                    error = %crate::manager::peer_text(&format!("{error:#}")),
                                    "discard of ready checkouts was not confirmed"
                                );
                            }
                        });
                    }
                }
            }
            axum::http::StatusCode::NO_CONTENT.into_response()
        }
        Err(error) => crate::http_error(error),
    }
}

/// Recheck the switch at dispatch. An enable racing a discard already
/// on its way can cost a ready checkout, which the next launch can rebuild.
/// This best-effort work never holds off idle suspension (R-AM9XZ).
/// Leave per-repository diagnostics to the host (R-FMJAG).
async fn discard_ready_checkouts(
    store: &HelmStore,
    client: &crate::client::SupervisorClient,
) -> anyhow::Result<()> {
    if !store.checkout_config_snapshot(None).await?.keep_spare {
        tokio::time::timeout(
            crate::sessions::HOST_REPLY_BOUND,
            client.clear_checkout_caches(CheckoutCacheClearScope::ReadyCheckoutsOnly),
        )
        .await
        .context("the host did not answer in time. The discard may still finish")??;
    }
    Ok(())
}

/// Clear both cached copies on the currently connected host. Unlike Trash,
/// this names no previously listed entries and needs no incarnation check.
/// Keep the activity guard inside the work that can outlive the 504 (R-AM9XZ).
pub(crate) async fn clear_checkout_caches(
    axum::extract::State(state): axum::extract::State<std::sync::Arc<crate::AppState>>,
    axum::extract::Path(host): axum::extract::Path<HostId>,
) -> axum::response::Response {
    use crate::sessions::{HOST_REPLY_BOUND, host_client, within_host_reply_bound_saying};
    use axum::response::IntoResponse;

    within_host_reply_bound_saying(
        async move {
            let _activity = state.manager.activity().mutation(host);
            let (_, client) = match host_client(&state, host).await {
                Ok(target) => target,
                Err(error) => return crate::http_error(error),
            };
            match client
                .clear_checkout_caches(CheckoutCacheClearScope::All)
                .await
            {
                Ok(result) => axum::Json(result).into_response(),
                Err(error) => crate::http_error(error),
            }
        },
        format!(
            "The host did not answer within {} seconds. The cache may still be cleared.",
            HOST_REPLY_BOUND.as_secs()
        ),
    )
    .await
}

/// Explicit boolean opt-in; a missing or unknown field is a refused write.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ClaudeTrustBody {
    enabled: bool,
}

/// The band needs the persisted opt-out even when it changed elsewhere.
#[derive(serde::Serialize)]
struct ClaudeTrustState {
    enabled: bool,
    hint_dismissed: bool,
}

/// The supported trust settings share a wire grammar, but each harness owns
/// its own switch and hint dismissal. Unknown path words fail during extraction;
/// known harnesses without a switch are refused before touching storage.
pub(crate) async fn get_agent_trust(
    axum::extract::State(state): axum::extract::State<std::sync::Arc<crate::AppState>>,
    axum::extract::Path(harness): axum::extract::Path<LaunchHarness>,
) -> axum::response::Response {
    use axum::response::IntoResponse;
    if trust_column(harness).is_err() {
        return axum::http::StatusCode::BAD_REQUEST.into_response();
    }
    let result = async {
        let snapshot = state.store.checkout_config_snapshot(None).await?;
        let preferences = state.store.preferences().await?;
        agent_trust_state(harness, &snapshot, &preferences)
    }
    .await;
    match result {
        Ok(value) => axum::Json(value).into_response(),
        Err(error) => crate::http_error(error),
    }
}

/// An explicit boolean changes one global opt-in. Terminal Codex and
/// Codex (Farhelm) share the Codex setting.
/// The legacy Claude route remains available with exactly the same grammar.
/// Persistence and invalidation share ownership: SQLite can finish after a
/// disconnected caller drops its waiter, and that write must still be announced.
/// The authenticated router supplies that lifetime for the entire handler.
pub(crate) async fn put_agent_trust(
    axum::extract::State(state): axum::extract::State<std::sync::Arc<crate::AppState>>,
    axum::extract::Path(harness): axum::extract::Path<LaunchHarness>,
    axum::Json(body): axum::Json<ClaudeTrustBody>,
) -> axum::response::Response {
    use axum::response::IntoResponse;
    if trust_column(harness).is_err() {
        return axum::http::StatusCode::BAD_REQUEST.into_response();
    }
    match state.store.set_agent_trust(harness, body.enabled).await {
        Ok(()) => {
            state.manager.events().bump();
            axum::http::StatusCode::NO_CONTENT.into_response()
        }
        Err(error) => crate::http_error(error),
    }
}

/// SQL identifiers come only from this exhaustive capability map. A new
/// harness must explicitly choose whether it supports a workspace trust setting.
#[warn(clippy::wildcard_enum_match_arm)]
fn trust_column(harness: LaunchHarness) -> anyhow::Result<&'static str> {
    match harness {
        LaunchHarness::Claude | LaunchHarness::ClaudeDirect => Ok("claude_trust"),
        LaunchHarness::Codex | LaunchHarness::CodexDirect => Ok("codex_trust"),
        LaunchHarness::Muse => Ok("muse_trust"),
        LaunchHarness::Pi => Ok("pi_trust"),
        LaunchHarness::Antigravity => Ok("antigravity_trust"),
        LaunchHarness::GrokBuild => Ok("grok_trust"),
        LaunchHarness::Cursor
        | LaunchHarness::Goose
        | LaunchHarness::Omp
        | LaunchHarness::OpenCode
        | LaunchHarness::Grok
        | LaunchHarness::AntigravityAcp
        | LaunchHarness::Bash
        | LaunchHarness::Zsh
        | LaunchHarness::Custom => {
            anyhow::bail!("this harness has no workspace-trust setting")
        }
    }
}

/// Pair each opt-in with its own shared dismissal; another agent's hint
/// must never inherit Claude's persisted answer.
#[warn(clippy::wildcard_enum_match_arm)]
fn agent_trust_state(
    harness: LaunchHarness,
    snapshot: &CheckoutConfigSnapshot,
    preferences: &crate::store::Preferences,
) -> anyhow::Result<ClaudeTrustState> {
    let (enabled, dismissed) = match harness {
        LaunchHarness::Claude | LaunchHarness::ClaudeDirect => (
            snapshot.claude_trust,
            preferences.claude_trust_hint_dismissed,
        ),
        LaunchHarness::Codex | LaunchHarness::CodexDirect => {
            (snapshot.codex_trust, preferences.codex_trust_hint_dismissed)
        }
        LaunchHarness::Muse => (snapshot.muse_trust, preferences.muse_trust_hint_dismissed),
        LaunchHarness::Pi => (snapshot.pi_trust, preferences.pi_trust_hint_dismissed),
        LaunchHarness::Antigravity => (
            snapshot.antigravity_trust,
            preferences.antigravity_trust_hint_dismissed,
        ),
        LaunchHarness::GrokBuild => (snapshot.grok_trust, preferences.grok_trust_hint_dismissed),
        LaunchHarness::Cursor
        | LaunchHarness::Goose
        | LaunchHarness::Omp
        | LaunchHarness::OpenCode
        | LaunchHarness::Grok
        | LaunchHarness::AntigravityAcp
        | LaunchHarness::Bash
        | LaunchHarness::Zsh
        | LaunchHarness::Custom => {
            anyhow::bail!("this harness has no workspace-trust setting")
        }
    };
    Ok(ClaudeTrustState {
        enabled,
        hint_dismissed: dismissed == Some(true),
    })
}

/// Read the all-hosts trust choice independently of executable hook text.
pub(crate) async fn get_claude_trust(
    axum::extract::State(state): axum::extract::State<std::sync::Arc<crate::AppState>>,
) -> axum::response::Response {
    use axum::response::IntoResponse;
    match state.store.checkout_config_snapshot(None).await {
        Ok(snapshot) => match state.store.preferences().await {
            Ok(preferences) => axum::Json(ClaudeTrustState {
                enabled: snapshot.claude_trust,
                hint_dismissed: preferences.claude_trust_hint_dismissed == Some(true),
            })
            .into_response(),
            Err(error) => crate::http_error(error),
        },
        Err(error) => crate::http_error(error),
    }
}

/// Save the opt-in without changing the path-preview revision. It affects no
/// directory selection, and accepted creates already carry their own snapshot.
/// The router owns the write and event tail even if the caller leaves.
pub(crate) async fn put_claude_trust(
    axum::extract::State(state): axum::extract::State<std::sync::Arc<crate::AppState>>,
    axum::Json(body): axum::Json<ClaudeTrustBody>,
) -> axum::response::Response {
    use axum::response::IntoResponse;
    match state.store.set_claude_trust(body.enabled).await {
        Ok(()) => {
            state.manager.events().bump();
            axum::http::StatusCode::NO_CONTENT.into_response()
        }
        Err(error) => crate::http_error(error),
    }
}

#[cfg(test)]
mod spare_tests {
    use super::*;
    use crate::rest_harness;
    use crate::rest_harness::{FakeSupervisor, FleetBuilder, HostScript};
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use farhelm_proto::{CheckoutCacheClearResult, ControlMsg};
    use std::time::Duration;
    use tokio::time::timeout;
    use tower::ServiceExt;

    /// Requests use the actual protected router, including typed extraction.
    fn request(method: &str, body: serde_json::Value) -> Request<Body> {
        Request::builder()
            .method(method)
            .uri("/api/checkout-spare")
            .header("host", "127.0.0.1:7433")
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap()
    }

    /// The host is the only input. In particular, there is no listing
    /// whose incarnation or selected IDs a client would have to echo.
    fn clear(host: HostId) -> Request<Body> {
        Request::builder()
            .method("POST")
            .uri(format!("/api/hosts/{host}/checkout-cache/clear"))
            .header("host", "127.0.0.1:7433")
            .body(Body::empty())
            .unwrap()
    }

    /// The save and both sends must finish before either host answers or
    /// times out. A stalled host must neither serialize the requests nor
    /// keep an idle sandbox running on account of this best-effort work.
    #[farhelm_testtrace::test]
    async fn switch_off_reaches_each_connected_host_without_waiting() {
        let (a, first) = tokio::io::duplex(65536);
        let (b, second) = tokio::io::duplex(65536);
        let script = |peer, identity: &str| HostScript {
            identity: Some(identity.to_owned()),
            peer: Some(peer),
            ..Default::default()
        };
        let builder = FleetBuilder::new().await.local(script(a, "one")).await;
        let (builder, remote) = builder.ssh("other.invalid", script(b, "two")).await;
        let (h, mut first, mut second) = tokio::join!(
            builder.start(),
            FakeSupervisor::accept(first),
            FakeSupervisor::accept(second),
        );
        let local = rest_harness::local_id(&h.store).await;
        for host in [local, remote] {
            h.await_refreshed(host).await;
            assert_eq!(h.manager.activity().snapshot(host).in_flight, 0);
        }
        let scope = CheckoutCacheClearScope::ReadyCheckoutsOnly;
        let (one, two) = timeout(Duration::from_secs(5), async {
            let response = h
                .router()
                .oneshot(request("PUT", serde_json::json!({"enabled": false})))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::NO_CONTENT);
            tokio::join!(
                first.recv_cache_clear(scope),
                second.recv_cache_clear(scope)
            )
        })
        .await
        .expect("both hosts were connected, neither has answered");
        for (host, peer, req_id) in [(local, &mut first, one), (remote, &mut second, two)] {
            assert_eq!(h.manager.activity().snapshot(host).in_flight, 0);
            peer.send(&ControlMsg::CheckoutCachesCleared {
                req_id,
                result: Default::default(),
            })
            .await;
        }
    }

    /// Put the enable between the off write and the background dispatch.
    /// The next request on the FIFO must be the explicit clear, which also
    /// checks that the helm bounds even a misbehaving host's failure text.
    #[farhelm_testtrace::test]
    async fn reenable_skips_discard_and_clear_bounds_host_errors() {
        let (client, peer) = tokio::io::duplex(65536);
        let (h, mut peer) = tokio::join!(
            rest_harness::spliced_helm(client),
            FakeSupervisor::accept(peer)
        );
        let local = rest_harness::local_id(&h.store).await;
        let (_, client) = crate::sessions::host_client(&h.state, local).await.unwrap();
        h.store.set_keep_spare(false).await.unwrap();
        assert!(
            !h.store
                .checkout_config_snapshot(None)
                .await
                .unwrap()
                .keep_spare
        );
        h.store.set_keep_spare(true).await.unwrap();
        timeout(
            Duration::from_secs(5),
            discard_ready_checkouts(&h.store, &client),
        )
        .await
        .expect("a re-enabled switch skips the send")
        .unwrap();
        let (response, ()) = tokio::join!(h.router().oneshot(clear(local)), async {
            let req_id = peer.recv_cache_clear(CheckoutCacheClearScope::All).await;
            peer.send(&ControlMsg::CheckoutCachesCleared {
                req_id,
                result: CheckoutCacheClearResult {
                    cleared_repos: 2,
                    skipped_busy: 3,
                    failures: 1,
                    first_error: Some("x".repeat(8192)),
                },
            })
            .await;
        });
        let response = response.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = axum::body::to_bytes(response.into_body(), 5000)
            .await
            .unwrap();
        let result: CheckoutCacheClearResult = serde_json::from_slice(&body).unwrap();
        assert_eq!(
            (result.cleared_repos, result.skipped_busy, result.failures),
            (2, 3, 1)
        );
        assert_eq!(result.first_error, Some("x".repeat(4096)));
    }

    /// The router must refuse even a suspended or changing host without
    /// trying to wake it. Park the actor so each real routing decision sees
    /// exactly the injected phase, independent of its retry ladder.
    #[farhelm_testtrace::test]
    async fn cache_clear_requires_a_connected_host() {
        use crate::manager::{ConnectionStage, HostState, UnreachableCause};
        use farhelm_proto::ui_channel::{DuplicateIdentityRefusal, DuplicateIdentitySurface};
        let h = rest_harness::idle_helm().await;
        let local = rest_harness::local_id(&h.store).await;
        let response = h.router().oneshot(clear(local + 1)).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        let dials = h.fleet.dials(local);
        for state in [
            HostState::SignInNeeded,
            HostState::Connecting {
                attempt: 0,
                stage: ConnectionStage::WaitingToConnect,
                last_error: None,
            },
            HostState::Unreachable {
                cause: UnreachableCause::TransportFailure,
                last_error: "unreachable".into(),
            },
            HostState::VersionSkew {
                peer_protocol: farhelm_proto::PROTOCOL_VERSION - 1,
                peer_build: "older".into(),
                our_protocol: farhelm_proto::PROTOCOL_VERSION,
                our_build: "current".into(),
                remediation: "update".into(),
                known_manager: None,
                identity_unexpected: false,
            },
            HostState::OwnedElsewhere {
                host_identity: "host".into(),
                owner: farhelm_proto::HelmOwnerRefusal {
                    tag: "owner".into(),
                    owner_revision: "revision".into(),
                    connected: true,
                    last_connected_at: 0,
                },
                suspending_observed_at: None,
            },
            HostState::IdentityMismatch {
                recorded: "old".into(),
                reported: "new".into(),
            },
            HostState::IdentityUnverified {
                recorded: "old".into(),
            },
            HostState::Duplicate {
                twin: 7,
                identity: "shared".into(),
            },
            HostState::EnvironmentChanging {
                direction: farhelm_proto::LifecycleDirection::Suspending,
                requested_at: Some(1),
                observed_at: None,
                starting: false,
            },
            HostState::Stopped { start_failed: None },
            HostState::Suspended {
                observed_at: 1,
                suspension: None,
                resume_failed: None,
            },
            HostState::Retired {
                reason: "retired".into(),
            },
            HostState::Deleting { failure: None },
        ] {
            let phase = state.phase();
            assert!(h.manager.hold_connection(local, state).await);
            let status = h.manager.status(local).unwrap();
            assert_eq!(status.state.phase(), phase);
            assert!(status.client.is_none());
            let response = h.router().oneshot(clear(local)).await.unwrap();
            assert_eq!(response.status(), StatusCode::CONFLICT);
            // The historical twin cannot justify naming a holder. With
            // no other row, only the refused host and ID reach the UI.
            let duplicate = response.extensions().get::<DuplicateIdentityRefusal>();
            if let HostState::Duplicate { identity, .. } = &status.state {
                let raw = duplicate.unwrap();
                assert_eq!(&raw.identity, identity);
                assert!(raw.holder_name.is_none());
                assert!(
                    matches!(&raw.surface, DuplicateIdentitySurface::HostAction { host_name } if host_name == "Local (this machine)")
                );
            } else {
                assert!(duplicate.is_none());
            }
            let body = axum::body::to_bytes(response.into_body(), 4096)
                .await
                .unwrap();
            let text = String::from_utf8_lossy(&body);
            assert!(
                text.contains("this machine") && text.contains("nothing was queued"),
                "{text}"
            );
            // Cache clear must use the same explanation as a session
            // operation against this exact state.
            assert_eq!(
                text,
                crate::sessions::session_refusal_for_test(&h.manager, local).await
            );
            assert_eq!(h.fleet.dials(local), dials);
        }
    }

    /// A failed holder lookup costs us a name, not the reason for the
    /// refusal. Keep the 409 and the raw ID for the Checkouts panel.
    #[farhelm_testtrace::test]
    async fn cache_clear_keeps_a_duplicate_conflict_when_the_registry_is_unreadable() {
        use farhelm_proto::ui_channel::DuplicateIdentityRefusal;

        let h = rest_harness::idle_helm().await;
        let local = rest_harness::local_id(&h.store).await;
        let duplicate = crate::manager::HostState::Duplicate {
            twin: 7,
            identity: "prod 1".into(),
        };
        assert!(h.manager.hold_connection(local, duplicate).await);
        assert!(h.manager.status(local).unwrap().client.is_none());
        // Break decoding after the actor has its routing snapshot. No
        // connection change or retry is needed to reproduce a failed read.
        h.store
            .connection_for_test()
            .lock()
            .execute(
                "UPDATE hosts SET alias = CAST(X'FF' AS TEXT) WHERE id = ?1",
                [local],
            )
            .unwrap();
        assert!(h.store.list_hosts().await.is_err());
        let response = h.router().oneshot(clear(local)).await.unwrap();
        assert_eq!(response.status(), StatusCode::CONFLICT);
        let raw = response
            .extensions()
            .get::<DuplicateIdentityRefusal>()
            .unwrap();
        assert_eq!(raw.identity, "prod 1");
        assert!(raw.holder_name.is_none());
        let body = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        let text = std::str::from_utf8(&body).unwrap();
        assert!(
            text.contains(r#"Farhelm ID "prod<U+0020>1""#) && text.contains("another entry"),
            "{text}"
        );
    }

    /// A timeout only ends the window's wait. A late failure must release
    /// the idle suspension guard without becoming a Trash or session notice.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn cache_clear_timeout_keeps_activity_until_the_reply() {
        let (client, peer) = tokio::io::duplex(65536);
        let (h, mut peer) = tokio::join!(
            rest_harness::spliced_helm(client),
            FakeSupervisor::accept(peer)
        );
        let local = rest_harness::local_id(&h.store).await;
        let activity = h.manager.activity();
        assert_eq!(activity.snapshot(local).in_flight, 0);
        assert!(h.store.notices().await.unwrap().notices.is_empty());
        let start = tokio::time::Instant::now();
        let (response, req_id) = rest_harness::within_reply_bound(async {
            tokio::join!(
                h.router().oneshot(clear(local)),
                peer.recv_cache_clear(CheckoutCacheClearScope::All)
            )
        })
        .await;
        rest_harness::assert_answered_at_reply_bound(start.elapsed(), "cache clear");
        let response = response.unwrap();
        assert_eq!(response.status(), StatusCode::GATEWAY_TIMEOUT);
        let body = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        assert!(String::from_utf8_lossy(&body).contains("may still be cleared"));
        assert_eq!(activity.snapshot(local).in_flight, 1);
        peer.send(&ControlMsg::Error {
            req_id,
            kind: farhelm_proto::ErrorKind::Internal,
            message: "worker stopped".into(),
            create_unaccepted: false,
            lasting_refusal: false,
        })
        .await;
        timeout(Duration::from_secs(5), async {
            while activity.snapshot(local).in_flight != 0 {
                activity.changed().await;
            }
        })
        .await
        .expect("the late refusal releases the clear's activity guard");
        assert!(h.store.notices().await.unwrap().notices.is_empty());
    }

    /// Global policy must affect fresh resolution without changing previews,
    /// host overrides or trust, and every acknowledged write must wake readers.
    #[farhelm_testtrace::test]
    async fn spare_http_choice_is_global_typed_and_invalidates_without_changing_paths() {
        let h = rest_harness::idle_helm().await;
        let host = h
            .store
            .add_ssh_host("spare-route.invalid", None, None)
            .await
            .unwrap();
        h.store
            .set_checkout_root(Some(host), "/host-only")
            .await
            .unwrap();
        h.store.set_claude_trust(true).await.unwrap();
        let original = h.store.checkout_config_snapshot(Some(host)).await.unwrap();
        assert!(original.keep_spare, "fresh configuration defaults on");
        let response = h
            .router()
            .oneshot(request("GET", serde_json::Value::Null))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = axum::body::to_bytes(response.into_body(), 1024)
            .await
            .unwrap();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&body).unwrap(),
            serde_json::json!({"enabled":true})
        );
        let mut events = h.manager.events().subscribe();
        for enabled in [false, true, false] {
            let before = *events.borrow_and_update();
            let response = h
                .router()
                .oneshot(request("PUT", serde_json::json!({"enabled":enabled})))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::NO_CONTENT);
            assert!(
                *events.borrow() > before,
                "a committed setting must invalidate readers"
            );
            let mut expected = original.clone();
            expected.keep_spare = enabled;
            assert_eq!(
                h.store.checkout_config_snapshot(Some(host)).await.unwrap(),
                expected
            );
            assert_eq!(
                h.store
                    .resolve_checkout_config(Some(host))
                    .await
                    .unwrap()
                    .keep_spare,
                enabled
            );
        }
        for body in [
            serde_json::json!({}),
            serde_json::json!({"enabled":null}),
            serde_json::json!({"enabled":"true"}),
            serde_json::json!({"enabled":true,"host":1}),
        ] {
            let before = *events.borrow_and_update();
            let response = h.router().oneshot(request("PUT", body)).await.unwrap();
            assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
            assert!(
                !h.store
                    .resolve_checkout_config(None)
                    .await
                    .unwrap()
                    .keep_spare
            );
            assert_eq!(*events.borrow(), before);
        }
        for method in ["GET", "PUT"] {
            let response = h
                .unauthenticated_router()
                .oneshot(request(method, serde_json::json!({"enabled":true})))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        }
        assert!(
            !h.store
                .resolve_checkout_config(None)
                .await
                .unwrap()
                .keep_spare
        );
    }

    /// Real old schemas lack the column; upgrades opt future creates in but
    /// never overwrite a later explicit opt-out on a version-only rewind.
    #[farhelm_testtrace::test]
    async fn spare_schema_upgrade_defaults_on_and_preserves_a_saved_opt_out() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("helm.db");
        let store = HelmStore::open(&path).await.unwrap();
        store
            .set_checkout_root(None, "~/retained-root")
            .await
            .unwrap();
        store.set_claude_trust(true).await.unwrap();
        drop(store);
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch(
            "ALTER TABLE checkout_config DROP COLUMN keep_spare; PRAGMA user_version = 66;",
        )
        .unwrap();
        assert_eq!(conn.query_row("SELECT count(*) FROM pragma_table_info('checkout_config') WHERE name = 'keep_spare'", [], |row| row.get::<_, i64>(0)).unwrap(), 0,
            "premise: this upgrade really adds a missing column");
        drop(conn);
        let store = HelmStore::open(&path).await.unwrap();
        let before = store.checkout_config_snapshot(None).await.unwrap();
        assert!(before.keep_spare && before.claude_trust);
        assert_eq!(before.global_root.as_deref(), Some("~/retained-root"));
        store.set_keep_spare(false).await.unwrap();
        drop(store);
        let store = HelmStore::open(&path).await.unwrap();
        assert!(
            !store
                .resolve_checkout_config(None)
                .await
                .unwrap()
                .keep_spare
        );
        drop(store);
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch("PRAGMA user_version = 66;").unwrap();
        drop(conn);
        let store = HelmStore::open(&path).await.unwrap();
        let mut expected = before;
        expected.keep_spare = false;
        assert_eq!(
            store.checkout_config_snapshot(None).await.unwrap(),
            expected
        );
    }

    /// Registering this route in the owned group matters before extraction:
    /// cancellation at body EOF must still finish persistence and invalidation.
    #[farhelm_testtrace::test]
    async fn spare_save_survives_a_disconnected_caller_at_body_extraction() {
        use axum::body::Bytes;
        use std::time::Duration;
        use tokio::sync::{mpsc, oneshot};
        let h = rest_harness::idle_helm().await;
        assert!(
            h.store
                .checkout_config_snapshot(None)
                .await
                .unwrap()
                .keep_spare
        );
        let mut events = h.manager.events().subscribe();
        let before = *events.borrow_and_update();
        let (send, receive) = mpsc::channel::<Result<Bytes, std::io::Error>>(2);
        send.send(Ok(Bytes::from_static(br#"{"enabled":false}"#)))
            .await
            .unwrap();
        let (at_eof, waiting) = oneshot::channel();
        let stream = futures_util::stream::unfold(
            (receive, Some(at_eof), false),
            |(mut receive, mut at_eof, delivered)| async move {
                if delivered && let Some(at_eof) = at_eof.take() {
                    let _ = at_eof.send(());
                }
                receive
                    .recv()
                    .await
                    .map(|bytes| (bytes, (receive, at_eof, true)))
            },
        );
        let req = Request::builder()
            .method("PUT")
            .uri("/api/checkout-spare")
            .header("host", "127.0.0.1:7433")
            .header("content-type", "application/json")
            .body(Body::from_stream(stream))
            .unwrap();
        let caller = tokio::spawn(h.router().oneshot(req));
        tokio::time::timeout(Duration::from_secs(5), waiting)
            .await
            .unwrap()
            .unwrap();
        assert!(
            h.store
                .checkout_config_snapshot(None)
                .await
                .unwrap()
                .keep_spare,
            "premise: extraction is waiting, so the setting is not committed"
        );
        caller.abort();
        assert!(caller.await.unwrap_err().is_cancelled());
        assert!(!send.is_closed(), "the owned extractor survives its waiter");
        drop(send);
        tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                events.changed().await.unwrap();
                if !h
                    .store
                    .checkout_config_snapshot(None)
                    .await
                    .unwrap()
                    .keep_spare
                {
                    assert!(*events.borrow_and_update() > before);
                    break;
                }
            }
        })
        .await
        .expect("the disconnected save must commit and announce");
    }
}

#[cfg(test)]
mod claude_trust_tests {
    use super::agent_trust_state;
    use crate::{rest_harness, store::HelmStore};
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use farhelm_proto::LaunchHarness;
    use tower::ServiceExt;

    /// A disconnected settings save must still announce its committed opt-in.
    /// The real router must retain both route shapes and every supported switch.
    /// A body parked after its valid bytes proves authenticated ownership has
    /// started before cancellation; calling a handler directly would bypass it.
    #[farhelm_testtrace::test]
    async fn cancelled_trust_saves_still_publish_the_committed_choice() {
        use axum::body::Bytes;
        use std::time::Duration;
        use tokio::sync::{mpsc, oneshot};
        for agent in [
            None,
            Some(LaunchHarness::Claude),
            Some(LaunchHarness::Codex),
            Some(LaunchHarness::Muse),
            Some(LaunchHarness::Pi),
        ] {
            let helm = rest_harness::idle_helm().await;
            let selected = agent.unwrap_or(LaunchHarness::Claude);
            assert!(
                !agent_trust_state(
                    selected,
                    &helm.store.checkout_config_snapshot(None).await.unwrap(),
                    &helm.store.preferences().await.unwrap(),
                )
                .unwrap()
                .enabled,
                "fixture premise: this save changes a disabled trust setting"
            );
            let mut events = helm.state.manager.events().subscribe();
            let revision = *events.borrow_and_update();
            let (send, receive) = mpsc::channel::<Result<Bytes, std::io::Error>>(2);
            send.send(Ok(Bytes::from_static(br#"{"enabled":true}"#)))
                .await
                .unwrap();
            let (at_eof, waiting) = oneshot::channel();
            // Auth has passed when the extractor asks for EOF. Keeping its
            // sender open prevents any save before the caller is cancelled;
            // dropping it on failure also releases detached fixture work.
            let stream = futures_util::stream::unfold(
                (receive, Some(at_eof), false),
                |(mut receive, mut at_eof, delivered)| async move {
                    if delivered && let Some(at_eof) = at_eof.take() {
                        let _ = at_eof.send(());
                    }
                    receive
                        .recv()
                        .await
                        .map(|bytes| (bytes, (receive, at_eof, true)))
                },
            );
            let uri = match agent {
                None => "/api/checkout-claude-trust".to_string(),
                Some(agent) => format!(
                    "/api/checkout-agent-trust/{}",
                    serde_json::to_value(agent).unwrap().as_str().unwrap()
                ),
            };
            let request = Request::builder()
                .method("PUT")
                .uri(uri)
                .header("host", "127.0.0.1:7433")
                .header("content-type", "application/json")
                .body(Body::from_stream(stream))
                .unwrap();
            let caller = tokio::spawn(helm.router().oneshot(request));
            tokio::time::timeout(Duration::from_secs(5), waiting)
                .await
                .expect("the authenticated trust extractor must reach EOF")
                .expect("the extractor must report entry");
            assert_eq!(*events.borrow(), revision, "the gated save has not begun");
            caller.abort();
            let cancelled = tokio::time::timeout(Duration::from_secs(5), caller)
                .await
                .expect("the trust caller must stop after abort")
                .expect_err("the gated caller must be cancelled");
            assert!(cancelled.is_cancelled());
            assert!(!send.is_closed(), "the router must retain extraction");
            drop(send);
            tokio::time::timeout(Duration::from_secs(5), events.changed())
                .await
                .expect("the committed trust save must announce after cancellation")
                .expect("the helm still owns its event feed");
            let snapshot = helm.store.checkout_config_snapshot(None).await.unwrap();
            let preferences = helm.store.preferences().await.unwrap();
            assert!(
                agent_trust_state(selected, &snapshot, &preferences)
                    .unwrap()
                    .enabled
            );
            assert_eq!(*events.borrow(), revision + 1);
        }
    }

    /// Construct the generic route through its public path grammar; storage
    /// assertions alone cannot catch a missing route or a permissive JSON body.
    fn agent_request(method: &str, harness: &str, body: serde_json::Value) -> Request<Body> {
        Request::builder()
            .method(method)
            .uri(format!("/api/checkout-agent-trust/{harness}"))
            .header("host", "127.0.0.1:7433")
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap()
    }

    /// Both Codex routes see the same switch and dismissal. The old Claude
    /// route and the generic Claude route must agree without broadening PUT.
    #[farhelm_testtrace::test]
    async fn agent_trust_routes_are_independent_and_keep_claude_compatibility() {
        let harness = rest_harness::idle_helm().await;
        let revision = harness
            .store
            .checkout_config_snapshot(None)
            .await
            .unwrap()
            .revision;
        for agent in ["claude", "codex", "muse", "pi", "antigravity", "grok-build"] {
            let response = harness
                .router()
                .oneshot(agent_request("GET", agent, serde_json::Value::Null))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            let body = axum::body::to_bytes(response.into_body(), 1024)
                .await
                .unwrap();
            assert_eq!(
                serde_json::from_slice::<serde_json::Value>(&body).unwrap(),
                serde_json::json!({"enabled":false,"hint_dismissed":false})
            );
        }
        for agent in ["claude", "codex", "muse", "pi", "antigravity", "grok-build"] {
            let response = harness
                .router()
                .oneshot(agent_request(
                    "PUT",
                    agent,
                    serde_json::json!({"enabled":true}),
                ))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::NO_CONTENT);
            for invalid in [
                serde_json::json!({}),
                serde_json::json!({"enabled":null}),
                serde_json::json!({"enabled":"true"}),
                serde_json::json!({"enabled":false,"hint_dismissed":true}),
            ] {
                let response = harness
                    .router()
                    .oneshot(agent_request("PUT", agent, invalid))
                    .await
                    .unwrap();
                assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
            }
        }
        harness
            .store
            .update_preferences(crate::store::PreferencePatch {
                codex_trust_hint_dismissed: Some(Some(true)),
                pi_trust_hint_dismissed: Some(Some(true)),
                antigravity_trust_hint_dismissed: Some(Some(true)),
                grok_trust_hint_dismissed: Some(Some(true)),
                ..Default::default()
            })
            .await
            .unwrap();
        for (agent, dismissed) in [
            ("claude", false),
            ("codex", true),
            ("codex-direct", true),
            ("muse", false),
            ("pi", true),
            ("antigravity", true),
            ("grok-build", true),
        ] {
            let response = harness
                .router()
                .oneshot(agent_request("GET", agent, serde_json::Value::Null))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            let body = axum::body::to_bytes(response.into_body(), 1024)
                .await
                .unwrap();
            assert_eq!(
                serde_json::from_slice::<serde_json::Value>(&body).unwrap(),
                serde_json::json!({"enabled":true,"hint_dismissed":dismissed})
            );
        }
        let response = harness
            .router()
            .oneshot(request("PUT", serde_json::json!({"enabled":false})))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        let snapshot = harness.store.checkout_config_snapshot(None).await.unwrap();
        assert!(!snapshot.claude_trust);
        assert!(snapshot.codex_trust && snapshot.muse_trust && snapshot.pi_trust);
        assert!(snapshot.antigravity_trust && snapshot.grok_trust);
        assert_eq!(snapshot.revision, revision);
        for agent in ["cursor", "goose", "omp", "open_code", "grok", "unknown"] {
            for method in ["GET", "PUT"] {
                let response = harness
                    .router()
                    .oneshot(agent_request(
                        method,
                        agent,
                        serde_json::json!({"enabled":true}),
                    ))
                    .await
                    .unwrap();
                assert_eq!(
                    response.status(),
                    StatusCode::BAD_REQUEST,
                    "{method} {agent}"
                );
            }
        }
        assert_eq!(
            harness.store.checkout_config_snapshot(None).await.unwrap(),
            snapshot
        );
    }

    /// Upgrading an actual schema-92 shape must leave Antigravity trust off
    /// and its discovery hint available, independently of existing choices.
    /// Both fields must survive reopening after an explicit save.
    #[farhelm_testtrace::test]
    async fn antigravity_trust_and_hint_migrate_from_schema_92() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("helm.db");
        let store = HelmStore::open(&path).await.unwrap();
        store
            .set_agent_trust(LaunchHarness::Codex, true)
            .await
            .unwrap();
        drop(store);
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch(
            "ALTER TABLE checkout_config DROP COLUMN antigravity_trust;
             ALTER TABLE preferences DROP COLUMN antigravity_trust_hint_dismissed;
             PRAGMA user_version = 92;",
        )
        .unwrap();
        drop(conn);

        let store = HelmStore::open(&path).await.unwrap();
        let settings = store.resolve_checkout_config(None).await.unwrap();
        assert!(settings.codex_trust);
        assert!(!settings.antigravity_trust);
        assert_eq!(
            store
                .preferences()
                .await
                .unwrap()
                .antigravity_trust_hint_dismissed,
            None
        );
        store
            .set_agent_trust(LaunchHarness::Antigravity, true)
            .await
            .unwrap();
        store
            .update_preferences(crate::store::PreferencePatch {
                antigravity_trust_hint_dismissed: Some(Some(true)),
                ..Default::default()
            })
            .await
            .unwrap();
        drop(store);

        let store = HelmStore::open(&path).await.unwrap();
        assert!(
            store
                .resolve_checkout_config(None)
                .await
                .unwrap()
                .antigravity_trust
        );
        assert_eq!(
            store
                .preferences()
                .await
                .unwrap()
                .antigravity_trust_hint_dismissed,
            Some(true)
        );
    }

    /// Upgrading a schema-121 database must leave Grok trust off and its hint
    /// available: nobody has chosen either yet, and trust makes Grok save the
    /// folder in its own files. Both must survive reopening after a save.
    #[farhelm_testtrace::test]
    async fn grok_trust_and_hint_migrate_from_schema_121() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("helm.db");
        let store = HelmStore::open(&path).await.unwrap();
        store
            .set_agent_trust(LaunchHarness::Codex, true)
            .await
            .unwrap();
        drop(store);
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch(
            "ALTER TABLE checkout_config DROP COLUMN grok_trust;
             ALTER TABLE preferences DROP COLUMN grok_trust_hint_dismissed;
             PRAGMA user_version = 121;",
        )
        .unwrap();
        drop(conn);

        let store = HelmStore::open(&path).await.unwrap();
        let settings = store.resolve_checkout_config(None).await.unwrap();
        assert!(settings.codex_trust, "an existing choice is kept");
        assert!(!settings.grok_trust);
        assert_eq!(
            store.preferences().await.unwrap().grok_trust_hint_dismissed,
            None
        );
        store
            .set_agent_trust(LaunchHarness::GrokBuild, true)
            .await
            .unwrap();
        store
            .update_preferences(crate::store::PreferencePatch {
                grok_trust_hint_dismissed: Some(Some(true)),
                ..Default::default()
            })
            .await
            .unwrap();
        drop(store);

        let store = HelmStore::open(&path).await.unwrap();
        assert!(
            store
                .resolve_checkout_config(None)
                .await
                .unwrap()
                .grok_trust
        );
        assert_eq!(
            store.preferences().await.unwrap().grok_trust_hint_dismissed,
            Some(true)
        );
    }

    /// A real schema-56 upgrade has none of the six columns. Old launcher
    /// memory must not opt anyone in; a version-only rewind must not erase a
    /// later explicit choice. Reopening also checks durable sparse dismissals.
    #[farhelm_testtrace::test]
    async fn agent_trust_schema_upgrade_persists_and_tolerates_rewound_fixtures() {
        use farhelm_proto::LaunchHarness;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("helm.db");
        let store = HelmStore::open_fixture(&path).await.unwrap();
        store.set_claude_trust(true).await.unwrap();
        store
            .update_preferences(crate::store::PreferencePatch {
                compact: Some(Some(true)),
                ..Default::default()
            })
            .await
            .unwrap();
        drop(store);
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch(
            "ALTER TABLE checkout_config DROP COLUMN codex_trust;
            ALTER TABLE checkout_config DROP COLUMN muse_trust;
            ALTER TABLE checkout_config DROP COLUMN pi_trust;
            ALTER TABLE preferences DROP COLUMN codex_trust_hint_dismissed;
            ALTER TABLE preferences DROP COLUMN muse_trust_hint_dismissed;
            ALTER TABLE preferences DROP COLUMN pi_trust_hint_dismissed;
            UPDATE preferences SET remembered_workspace_trust = 1;
            PRAGMA user_version = 56;",
        )
        .unwrap();
        assert_eq!(conn.query_row("SELECT count(*) FROM pragma_table_info('checkout_config') WHERE name IN ('codex_trust','muse_trust','pi_trust')", [], |row| row.get::<_, i64>(0)).unwrap(), 0);
        assert_eq!(conn.query_row("SELECT count(*) FROM pragma_table_info('preferences') WHERE name IN ('codex_trust_hint_dismissed','muse_trust_hint_dismissed','pi_trust_hint_dismissed')", [], |row| row.get::<_, i64>(0)).unwrap(), 0);
        drop(conn);
        let store = HelmStore::open(&path).await.unwrap();
        let snapshot = store.checkout_config_snapshot(None).await.unwrap();
        assert!(snapshot.claude_trust);
        assert!(!snapshot.codex_trust && !snapshot.muse_trust && !snapshot.pi_trust);
        assert_eq!(
            store.preferences().await.unwrap(),
            crate::store::Preferences {
                compact: Some(true),
                ..Default::default()
            }
        );
        for agent in [LaunchHarness::Codex, LaunchHarness::Muse, LaunchHarness::Pi] {
            store.set_agent_trust(agent, true).await.unwrap();
        }
        assert!(
            store
                .set_agent_trust(LaunchHarness::Goose, true)
                .await
                .is_err()
        );
        store
            .update_preferences(
                serde_json::from_value(serde_json::json!({
                    "codex_trust_hint_dismissed": true, "muse_trust_hint_dismissed": true,
                    "pi_trust_hint_dismissed": true, "remembered_workspace_trust": false
                }))
                .unwrap(),
            )
            .await
            .unwrap();
        store
            .update_preferences(
                serde_json::from_value(serde_json::json!({"muse_trust_hint_dismissed":null}))
                    .unwrap(),
            )
            .await
            .unwrap();
        drop(store);
        let conn = rusqlite::Connection::open(&path).unwrap();
        assert!(
            conn.query_row(
                "SELECT remembered_workspace_trust FROM preferences WHERE singleton = 1",
                [],
                |row| row.get::<_, bool>(0)
            )
            .unwrap(),
            "retired writes leave historical data untouched"
        );
        conn.execute_batch("PRAGMA user_version = 56;").unwrap();
        drop(conn);
        let store = HelmStore::open(&path).await.unwrap();
        let resolved = store.resolve_checkout_config(None).await.unwrap();
        assert!(
            resolved.claude_trust
                && resolved.codex_trust
                && resolved.muse_trust
                && resolved.pi_trust
        );
        assert_eq!(resolved.config_revision, snapshot.revision);
        assert_eq!(
            store.preferences().await.unwrap(),
            crate::store::Preferences {
                compact: Some(true),
                codex_trust_hint_dismissed: Some(true),
                pi_trust_hint_dismissed: Some(true),
                ..Default::default()
            }
        );
        store
            .update_preferences(
                serde_json::from_value(serde_json::json!({"codex_trust_hint_dismissed":false}))
                    .unwrap(),
            )
            .await
            .unwrap();
        let preferences = store.preferences().await.unwrap();
        assert_eq!(preferences.codex_trust_hint_dismissed, Some(false));
        assert_eq!(preferences.pi_trust_hint_dismissed, Some(true));
    }

    /// Exercise the protected route's boolean grammar; an omitted opt-in
    /// must never become an accepted no-op or implicit enable.
    fn request(method: &str, body: serde_json::Value) -> Request<Body> {
        Request::builder()
            .method(method)
            .uri("/api/checkout-claude-trust")
            .header("host", "127.0.0.1:7433")
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap()
    }

    /// The setting is global and typed, while the preview's path revision
    /// stays fixed. A shared dismissal reaches the band's read independently.
    #[farhelm_testtrace::test]
    async fn claude_trust_http_setting_and_shared_hint_contract() {
        let harness = rest_harness::idle_helm().await;
        let revision = harness
            .store
            .checkout_config_snapshot(None)
            .await
            .unwrap()
            .revision;
        for enabled in [false, true, false] {
            let response = harness
                .router()
                .oneshot(request("PUT", serde_json::json!({"enabled": enabled})))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::NO_CONTENT);
            let snapshot = harness.store.checkout_config_snapshot(None).await.unwrap();
            assert_eq!(snapshot.claude_trust, enabled);
            assert_eq!(snapshot.revision, revision);
        }
        for invalid in [
            serde_json::json!({}),
            serde_json::json!({"enabled": null}),
            serde_json::json!({"enabled":"true"}),
            serde_json::json!({"enabled":true,"host":1}),
        ] {
            let response = harness
                .router()
                .oneshot(request("PUT", invalid))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
            assert!(
                !harness
                    .store
                    .resolve_checkout_config(None)
                    .await
                    .unwrap()
                    .claude_trust
            );
        }
        harness
            .store
            .update_preferences(crate::store::PreferencePatch {
                claude_trust_hint_dismissed: Some(Some(true)),
                ..Default::default()
            })
            .await
            .unwrap();
        let response = harness
            .router()
            .oneshot(request("GET", serde_json::json!(null)))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(response.into_body(), 1024)
            .await
            .unwrap();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&bytes).unwrap(),
            serde_json::json!({"enabled":false,"hint_dismissed":true})
        );
    }

    /// Real schema-52 files have neither column. Upgrading must preserve
    /// existing preferences, start off, and persist both new choices on reopen.
    #[farhelm_testtrace::test]
    async fn claude_trust_schema_upgrade_and_persistence() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("helm.db");
        let store = HelmStore::open(&path).await.unwrap();
        store
            .update_preferences(crate::store::PreferencePatch {
                compact: Some(Some(true)),
                ..Default::default()
            })
            .await
            .unwrap();
        drop(store);
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch("ALTER TABLE checkout_config DROP COLUMN claude_trust; ALTER TABLE preferences DROP COLUMN claude_trust_hint_dismissed; PRAGMA user_version = 52;").unwrap();
        assert_eq!(conn.query_row("SELECT count(*) FROM pragma_table_info('checkout_config') WHERE name = 'claude_trust'", [], |row| row.get::<_, i64>(0)).unwrap(), 0);
        drop(conn);
        let store = HelmStore::open(&path).await.unwrap();
        assert!(
            !store
                .resolve_checkout_config(None)
                .await
                .unwrap()
                .claude_trust
        );
        let preferences = store.preferences().await.unwrap();
        assert_eq!(preferences.compact, Some(true));
        assert_eq!(preferences.claude_trust_hint_dismissed, None);
        store.set_claude_trust(true).await.unwrap();
        store
            .update_preferences(crate::store::PreferencePatch {
                claude_trust_hint_dismissed: Some(Some(true)),
                ..Default::default()
            })
            .await
            .unwrap();
        drop(store);
        let store = HelmStore::open(&path).await.unwrap();
        assert!(
            store
                .resolve_checkout_config(None)
                .await
                .unwrap()
                .claude_trust
        );
        assert_eq!(
            store
                .preferences()
                .await
                .unwrap()
                .claude_trust_hint_dismissed,
            Some(true)
        );
    }
}

/// The folder route's configuration surface, deliberately narrower than
/// [`CheckoutConfigSnapshot`]. A missing field is not a request to clear it;
/// callers must send `root: null` explicitly, and cannot supply hook/host keys.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CheckoutRootBody {
    #[serde(deserialize_with = "serde::Deserialize::deserialize")]
    root: Option<String>,
    #[serde(default, deserialize_with = "crate::store::double_option")]
    expected: Option<Option<String>>,
}

/// Read only the all-hosts folder, never the effective configuration of a host.
/// Keeping a dedicated reply shape prevents host overrides or other settings
/// from silently becoming part of this route.
pub(crate) async fn get_checkout_root(
    axum::extract::State(state): axum::extract::State<std::sync::Arc<crate::AppState>>,
) -> axum::response::Response {
    use axum::response::IntoResponse;
    match state.store.checkout_config_snapshot(None).await {
        Ok(snapshot) => axum::Json(serde_json::json!({
            "root": snapshot.global_root,
            "compare_on_save": true,
        }))
        .into_response(),
        Err(error) => crate::http_error(error),
    }
}

/// Explicitly save or clear the all-hosts folder, with the CLI's validation.
/// Refusals reach the user; a guarded write can fail even at a valid path. The
/// revision watcher remains the sole feed publisher, avoiding duplicate or
/// misattributed notifications when HTTP and CLI writes race. Nothing here
/// expands paths, contacts a host, creates a folder or changes its override.
pub(crate) async fn put_checkout_root(
    axum::extract::State(state): axum::extract::State<std::sync::Arc<crate::AppState>>,
    axum::Json(body): axum::Json<CheckoutRootBody>,
) -> axum::response::Response {
    put_setting(&state.store, None, Field::Root, body.root, body.expected).await
}

/// Read a registered host's own folder and the global default in one snapshot.
/// Registry existence, rather than a connected actor, decides whether the host
/// is configurable. The default is only a placeholder in the editor. Saves
/// compare the stored override because a change to the default is independent.
pub(crate) async fn get_host_checkout_root(
    axum::extract::State(state): axum::extract::State<std::sync::Arc<crate::AppState>>,
    axum::extract::Path(host): axum::extract::Path<HostId>,
) -> axum::response::Response {
    use axum::response::IntoResponse;
    if let Err(error) = crate::hosts::registry_row(&state, host).await {
        return crate::http_error(error);
    }
    match state.store.checkout_config_snapshot(Some(host)).await {
        Ok(snapshot) => axum::Json(serde_json::json!({
            "root": snapshot.host_override.and_then(|value| value.root),
            "default": snapshot.global_root,
            "compare_on_save": true,
        }))
        .into_response(),
        Err(error) => crate::http_error(error),
    }
}

/// Save or clear only this host's folder, including while it is disconnected.
/// Null restores inheritance; non-null text uses the CLI's shape validation
/// and stays unexpanded. The existing revision watcher publishes committed
/// changes, and accepted creates keep their original configuration.
pub(crate) async fn put_host_checkout_root(
    axum::extract::State(state): axum::extract::State<std::sync::Arc<crate::AppState>>,
    axum::extract::Path(host): axum::extract::Path<HostId>,
    axum::Json(body): axum::Json<CheckoutRootBody>,
) -> axum::response::Response {
    if let Err(error) = crate::hosts::registry_row(&state, host).await {
        return crate::http_error(error);
    }
    put_setting(
        &state.store,
        Some(host),
        Field::Root,
        body.root,
        body.expected,
    )
    .await
}

/// Preserve unset and explicitly disabled commands as distinct stored states.
/// A missing key is invalid rather than an implicit clear; this route never
/// accepts or serializes a host override.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CheckoutPostCloneBody {
    #[serde(deserialize_with = "serde::Deserialize::deserialize")]
    command: Option<String>,
    #[serde(default, deserialize_with = "crate::store::double_option")]
    expected: Option<Option<String>>,
}

/// Read the all-hosts command verbatim without resolving host inheritance.
/// Settings may display an empty command as an empty draft, but merely opening
/// the dialog must not turn an explicit disable into an unset value.
pub(crate) async fn get_checkout_post_clone(
    axum::extract::State(state): axum::extract::State<std::sync::Arc<crate::AppState>>,
) -> axum::response::Response {
    use axum::response::IntoResponse;
    match state.store.checkout_config_snapshot(None).await {
        Ok(snapshot) => axum::Json(serde_json::json!({
            "command": snapshot.global_post_clone,
            "compare_on_save": true,
        }))
        .into_response(),
        Err(error) => crate::http_error(error),
    }
}

/// Save only the global command, reporting a validation refusal before writing.
/// The existing setter keeps revision changes transactional; its watcher
/// publishes invalidation. Already accepted checkouts retain their frozen
/// command, so this configuration write does not alter a running preparation.
pub(crate) async fn put_checkout_post_clone(
    axum::extract::State(state): axum::extract::State<std::sync::Arc<crate::AppState>>,
    axum::Json(body): axum::Json<CheckoutPostCloneBody>,
) -> axum::response::Response {
    put_setting(
        &state.store,
        None,
        Field::PostClone,
        body.command,
        body.expected,
    )
    .await
}

/// The comparison is opt-in for older clients. A missing expected key uses
/// the legacy unconditional write, while an explicit null requires an unset
/// field. GET advertises support because older helms reject extra PUT keys.
async fn put_setting(
    store: &HelmStore,
    host: Option<HostId>,
    field: Field,
    value: Option<String>,
    expected: Option<Option<String>>,
) -> axum::response::Response {
    use axum::http::StatusCode;
    use axum::response::IntoResponse;
    if let Some(value) = value.as_deref() {
        let validation = match field {
            Field::Root => validate_root(value),
            Field::PostClone => validate_post_clone(value),
        };
        if let Err(error) = validation {
            return (StatusCode::BAD_REQUEST, error.to_string()).into_response();
        }
    }
    match store.write_setting(host, field, value, expected).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(error) if error.is::<CheckoutSettingChanged>() => {
            (StatusCode::CONFLICT, error.to_string()).into_response()
        }
        Err(error) => crate::http_error(error),
    }
}

/// A refusal can be displayed without revealing the current value or echoing
/// what was sent, especially for a post-clone command.
#[derive(Debug, thiserror::Error)]
#[error("This checkout setting changed elsewhere. Review the current value before saving again.")]
struct CheckoutSettingChanged;

/// Publish committed external configuration changes through the ordinary
/// invalidation feed. The CLI writes SQLite directly, so an in-process setter
/// callback would miss precisely the edits an open composer needs to observe.
///
/// The serving future owns this loop in its select: shutdown drops it, rather
/// than leaving a detached watcher holding the database open. Reads are serial
/// and the interval starts after each read; a slow database cannot accumulate
/// work or cause catch-up bursts. A failed read preserves the last observation.
pub(crate) async fn watch_revision(
    store: HelmStore,
    events: std::sync::Arc<crate::feed::FleetEvents>,
    mut observed: i64,
) {
    let mut read_failed = false;
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(3)).await;
        match publish_revision_change(&store, &events, &mut observed).await {
            Ok(_) => read_failed = false,
            Err(error) => {
                if !read_failed {
                    tracing::warn!(%error, "cannot observe checkout configuration changes");
                }
                read_failed = true;
            }
        }
    }
}

/// Advance only after a successful database read and notify only on a change.
/// The caller establishes its baseline before serving clients, closing the
/// startup gap in which a preview could otherwise precede the first observation.
async fn publish_revision_change(
    store: &HelmStore,
    events: &crate::feed::FleetEvents,
    observed: &mut i64,
) -> anyhow::Result<bool> {
    let revision = store.checkout_config_snapshot(None).await?.revision;
    if revision == *observed {
        return Ok(false);
    }
    *observed = revision;
    events.bump();
    Ok(true)
}

/// Longest configured checkout root accepted, bytes (Design A's cap).
///
/// Enforced at set time for global and host settings alike, before any
/// database write: a root the filesystem layer later cannot canonicalize
/// or name in an error is a config bug, not a runtime surprise. UTF-8
/// multi-byte characters count per byte, matching how the path travels.
pub const MAX_ROOT_BYTES: usize = 4096;

/// Longest configured post-clone hook accepted, bytes (Design A's cap).
///
/// Enforced at set time; the resolved hook travels in private supervisor
/// persistence, and errors never quote the body back.
pub const MAX_POST_CLONE_BYTES: usize = 16 * 1024;

/// The effective checkout configuration for one scope: the global value
/// with any per-host override applied per field, after inheritance and
/// empty-string normalization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedCheckoutConfig {
    /// Default-on all-hosts policy, frozen per create without changing its path.
    pub keep_spare: bool,
    /// Global opt-in, frozen on create without invalidating path previews.
    pub claude_trust: bool,
    /// Codex's per-launch opt-in, in any folder: nothing is written to Codex's configuration.
    pub codex_trust: bool,
    /// Muse's per-launch opt-in, independent of its tool-permission mode.
    pub muse_trust: bool,
    /// Pi's per-launch project-resource approval, in any folder.
    pub pi_trust: bool,
    /// Antigravity opt-in for managed checkouts and plain folders.
    pub antigravity_trust: bool,
    /// The saved Grok trust switch used where the destination follows Settings (R-DAWVX, R-NGR7Y).
    pub grok_trust: bool,
    /// Where fresh checkouts are created. Stored unexpanded — `~` and
    /// `~/...` are expanded by the target supervisor, never here.
    pub root: Option<String>,
    /// The post-clone shell command, if one is configured. `None` covers
    /// unset, inherited-nothing, AND a host's explicit empty-string
    /// disable; use [`Self::config_revision`] or the snapshot view when
    /// the distinction matters.
    pub post_clone: Option<String>,
    /// The global revision at the moment of this snapshot: bumped on every
    /// actual root or hook change, stable across no-op, trust and spare writes.
    pub config_revision: i64,
}

/// Everything stored for one scope, BEFORE inheritance: what `show`
/// renders and what [`resolve_snapshot`] turns into a
/// [`ResolvedCheckoutConfig`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckoutConfigSnapshot {
    /// Global prepared-checkout switch; independent of host root/hook overrides.
    pub keep_spare: bool,
    pub claude_trust: bool,
    /// Global switches, independent of host root and hook inheritance.
    pub codex_trust: bool,
    /// Muse's global trust switch, independent of the root/hook override.
    pub muse_trust: bool,
    /// Pi's global resource approval, independent of the root/hook override.
    pub pi_trust: bool,
    /// Global Antigravity trust applies independently of host checkout overrides.
    pub antigravity_trust: bool,
    /// Grok's global trust switch, independent of the root/hook override.
    pub grok_trust: bool,
    pub global_root: Option<String>,
    pub global_post_clone: Option<String>,
    pub revision: i64,
    /// The host's override row, when one exists. `None` covers both "no
    /// host requested" and "no override row for this host".
    pub host_override: Option<CheckoutHostOverride>,
}

/// One host's stored overrides. `None` per field means inherit; a
/// post-clone of `Some("")` means explicitly disable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckoutHostOverride {
    pub root: Option<String>,
    pub post_clone: Option<String>,
}

/// Which column a setter writes. A tiny enum rather than `&str` column
/// names so no caller can pass an arbitrary identifier into the SQL.
#[derive(Debug, Clone, Copy)]
enum Field {
    Root,
    PostClone,
}

impl Field {
    fn column(self) -> &'static str {
        match self {
            Field::Root => "root",
            Field::PostClone => "post_clone",
        }
    }
}

impl HelmStore {
    /// Save future-create policy without invalidating a destination preview.
    /// The supervisor acts only on a create's retained value, never this row.
    pub async fn set_keep_spare(&self, enabled: bool) -> anyhow::Result<()> {
        let conn = self.conn();
        tokio::task::spawn_blocking(move || -> anyhow::Result<()> {
            conn.lock().execute(
                "UPDATE checkout_config SET keep_spare = ?1 WHERE singleton = 1",
                [enabled],
            )?;
            Ok(())
        })
        .await
        .context("prepared checkout setting write task panicked")?
    }

    /// This opt-in does not change the preview's destination or ownership.
    /// Keeping its write outside revision bumps preserves open path previews.
    pub async fn set_claude_trust(&self, enabled: bool) -> anyhow::Result<()> {
        self.set_agent_trust(LaunchHarness::Claude, enabled).await
    }

    /// Save one global opt-in without invalidating path previews. Unsupported
    /// harnesses fail before any write; accepted creates retain their snapshot.
    ///
    /// Committed at FULL sync, unlike [`HelmStore::set_keep_spare`] beside it:
    /// turning trust off withdraws a permission, and a power loss must not
    /// bring back one the app already showed as off (R-7D4YH). Turning it on
    /// takes the same path, since one rare write costs nothing worth a branch.
    pub async fn set_agent_trust(
        &self,
        harness: LaunchHarness,
        enabled: bool,
    ) -> anyhow::Result<()> {
        let column = trust_column(harness)?;
        self.conn()
            .call_full_sync_if(
                true,
                "agent trust setting write task panicked",
                move |conn| {
                    conn.execute(
                        &format!("UPDATE checkout_config SET {column} = ?1 WHERE singleton = 1"),
                        [enabled],
                    )?;
                    Ok(())
                },
            )
            .await
    }

    /// Read everything stored for one scope in one database snapshot. No
    /// caching: every call re-reads, so a value is never served stale
    /// against a write another connection just committed.
    pub async fn checkout_config_snapshot(
        &self,
        host: Option<HostId>,
    ) -> anyhow::Result<CheckoutConfigSnapshot> {
        let conn = self.conn();
        tokio::task::spawn_blocking(move || -> anyhow::Result<CheckoutConfigSnapshot> {
            let conn = conn.lock();
            read_snapshot(&conn, host)
        })
        .await
        .context("checkout config read task panicked")?
    }

    /// Resolve the effective checkout configuration for one scope — the
    /// global value with any host override applied per field, an
    /// empty-string post-clone override disabling the hook, and the global
    /// revision. See the module docs for the full inheritance contract.
    pub async fn resolve_checkout_config(
        &self,
        host: Option<HostId>,
    ) -> anyhow::Result<ResolvedCheckoutConfig> {
        Ok(resolve_snapshot(
            &self.checkout_config_snapshot(host).await?,
        ))
    }

    /// Set the checkout root for one scope. The path is validated here
    /// (absolute, `~`, or `~/...`; stored UNEXPANDED — only the target
    /// supervisor expands it) and the global revision increments only if
    /// the stored value actually changes. Never contacts a host, creates a
    /// directory, or runs anything.
    pub async fn set_checkout_root(&self, host: Option<HostId>, root: &str) -> anyhow::Result<()> {
        validate_root(root)?;
        self.write_setting(host, Field::Root, Some(root.to_owned()), None)
            .await
    }

    /// Set the post-clone shell command for one scope. Stored verbatim; an
    /// empty string is a legitimate explicit disable on a host whose
    /// global hook it must override. The command is configuration the
    /// operator configured explicitly, so a cap refusal names the
    /// limit but never quotes the body back.
    pub async fn set_checkout_post_clone(
        &self,
        host: Option<HostId>,
        command: &str,
    ) -> anyhow::Result<()> {
        validate_post_clone(command)?;
        self.write_setting(host, Field::PostClone, Some(command.to_owned()), None)
            .await
    }

    /// Clear the checkout root for one scope: on a host, remove the
    /// override so the field inherits again; globally, unset it.
    pub async fn clear_checkout_root(&self, host: Option<HostId>) -> anyhow::Result<()> {
        self.write_setting(host, Field::Root, None, None).await
    }

    /// Clear the post-clone setting for one scope, with the same
    /// clear-to-inherit / global-unset split as [`Self::clear_checkout_root`].
    pub async fn clear_checkout_post_clone(&self, host: Option<HostId>) -> anyhow::Result<()> {
        self.write_setting(host, Field::PostClone, None, None).await
    }

    /// Compare the exact stored field and write within one IMMEDIATE
    /// transaction, so even a CLI using another connection cannot land between
    /// the check and the write. Check before the no-op path: a stale save
    /// still needs to tell the editor to reload. Only a changed value bumps
    /// the revision. A named host must exist in the registry — a typo'd id
    /// is a typed not-found error, never a silent write against nothing, even
    /// when the host was removed after an HTTP route checked its existence.
    async fn write_setting(
        &self,
        host: Option<HostId>,
        field: Field,
        value: Option<String>,
        expected: Option<Option<String>>,
    ) -> anyhow::Result<()> {
        let conn = self.conn();
        tokio::task::spawn_blocking(move || -> anyhow::Result<()> {
            let mut conn = conn.lock();
            let tx = conn
                .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
                .context("beginning checkout config transaction")?;
            if let Some(host) = host {
                let known: Option<i64> = tx
                    .query_row(
                        "SELECT 1 FROM hosts WHERE id = ?1",
                        rusqlite::params![host],
                        |row| row.get(0),
                    )
                    .optional()
                    .context("checking the host exists")?;
                if known.is_none() {
                    return Err(crate::store::HostStoreError::HostNotFound(host).into());
                }
            }
            let current = read_field(&tx, host, field)?;
            if expected.is_some_and(|expected| current != expected) {
                return Err(CheckoutSettingChanged.into());
            }
            if current == value {
                tx.commit()
                    .context("committing no-op checkout config write")?;
                return Ok(());
            }
            write_field(&tx, host, field, value.as_deref())?;
            tx.execute(
                "UPDATE checkout_config SET revision = revision + 1 WHERE singleton = 1",
                [],
            )
            .context("bumping the checkout config revision")?;
            tx.commit().context("committing checkout config write")?;
            Ok(())
        })
        .await
        .context("checkout config write task panicked")?
    }
}

/// Read one stored field for one scope, inside the caller's transaction.
fn read_field(
    conn: &rusqlite::Connection,
    host: Option<HostId>,
    field: Field,
) -> anyhow::Result<Option<String>> {
    let column = field.column();
    Ok(match host {
        Some(host) => conn
            .query_row(
                &format!("SELECT {column} FROM checkout_config_host WHERE host_id = ?1"),
                rusqlite::params![host],
                |row| row.get(0),
            )
            .optional()
            .with_context(|| format!("reading the host checkout {column} override"))?
            .flatten(),
        None => conn
            .query_row(
                &format!("SELECT {column} FROM checkout_config WHERE singleton = 1"),
                [],
                |row| row.get(0),
            )
            .optional()
            .with_context(|| format!("reading the global checkout {column}"))?
            .flatten(),
    })
}

/// Write one stored field for one scope, inside the caller's transaction:
/// hosts get an upserted override row (deleted outright once both fields
/// are NULL, so "no row" and "all-inherit" stay the same state on disk),
/// and the global singleton gets an UPDATE that relies on the schema's own
/// minted row.
fn write_field(
    conn: &rusqlite::Transaction<'_>,
    host: Option<HostId>,
    field: Field,
    value: Option<&str>,
) -> anyhow::Result<()> {
    let column = field.column();
    match host {
        Some(host) => {
            let updated = conn
                .execute(
                    &format!("UPDATE checkout_config_host SET {column} = ?2 WHERE host_id = ?1"),
                    rusqlite::params![host, value],
                )
                .context("updating the host checkout override")?;
            if updated == 0 {
                conn.execute(
                    &format!(
                        "INSERT INTO checkout_config_host (host_id, {column}) VALUES (?1, ?2)"
                    ),
                    rusqlite::params![host, value],
                )
                .context("inserting the host checkout override")?;
            }
            // Canonical storage: a row with nothing left to override is the
            // same as no row, so remove it rather than accumulate husks.
            conn.execute(
                "DELETE FROM checkout_config_host
                 WHERE host_id = ?1 AND root IS NULL AND post_clone IS NULL",
                rusqlite::params![host],
            )
            .context("pruning an all-NULL checkout override row")?;
        }
        None => {
            conn.execute(
                &format!("UPDATE checkout_config SET {column} = ?1 WHERE singleton = 1"),
                rusqlite::params![value],
            )
            .context("updating the global checkout setting")?;
        }
    }
    Ok(())
}

/// Read the whole stored state for one scope in one snapshot.
///
/// The two SELECTs run inside ONE explicit transaction: without it, each
/// autocommit read sees its own view, so a concurrent CLI (or another
/// `HelmStore` on a second connection) could commit a settings change
/// between them — the reader would then pair a new override with an old
/// revision, or stitch global and override values that never coexisted,
/// and present the mixture as `config_revision`. A deferred transaction is
/// enough: it pins the snapshot SQLite actually reads from, and it upgrades
/// to a write lock only if someone writes mid-read. (`unchecked_transaction`
/// is the immutable-reference form; its default DEFERRED behavior is the
/// pinning one.)
fn read_snapshot(
    conn: &rusqlite::Connection,
    host: Option<HostId>,
) -> anyhow::Result<CheckoutConfigSnapshot> {
    let _tx = conn
        .unchecked_transaction()
        .context("opening the checkout config snapshot transaction")?;
    // In the order of the SELECT below: root, post_clone, revision, then the switches.
    type GlobalRow = (
        Option<String>,
        Option<String>,
        i64,
        bool,
        bool,
        bool,
        bool,
        bool,
        bool,
        bool,
    );
    let (global_root, global_post_clone, revision, claude_trust, codex_trust, muse_trust, pi_trust, keep_spare, antigravity_trust, grok_trust): GlobalRow = conn
        .query_row(
            "SELECT root, post_clone, revision, claude_trust, codex_trust, muse_trust, pi_trust, keep_spare, antigravity_trust, grok_trust FROM checkout_config WHERE singleton = 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?, row.get(6)?, row.get(7)?, row.get(8)?, row.get(9)?)),
        )
        .optional()
        .context("reading the global checkout config")?
        .unwrap_or((None, None, 0, false, false, false, false, true, false, false));
    let host_override = match host {
        Some(host) => conn
            .query_row(
                "SELECT root, post_clone FROM checkout_config_host WHERE host_id = ?1",
                rusqlite::params![host],
                |row| {
                    Ok(CheckoutHostOverride {
                        root: row.get(0)?,
                        post_clone: row.get(1)?,
                    })
                },
            )
            .optional()
            .context("reading the host checkout config override")?,
        None => None,
    };
    Ok(CheckoutConfigSnapshot {
        keep_spare,
        claude_trust,
        codex_trust,
        muse_trust,
        pi_trust,
        antigravity_trust,
        grok_trust,
        global_root,
        global_post_clone,
        revision,
        host_override,
    })
}

/// Apply the inheritance contract to a snapshot: per-field override wins,
/// NULL inherits, and an empty post-clone string disables the hook only
/// AFTER the override-vs-global choice is made.
fn resolve_snapshot(snapshot: &CheckoutConfigSnapshot) -> ResolvedCheckoutConfig {
    let raw_post_clone = snapshot
        .host_override
        .as_ref()
        .and_then(|o| o.post_clone.clone())
        .or_else(|| snapshot.global_post_clone.clone());
    ResolvedCheckoutConfig {
        keep_spare: snapshot.keep_spare,
        claude_trust: snapshot.claude_trust,
        codex_trust: snapshot.codex_trust,
        muse_trust: snapshot.muse_trust,
        pi_trust: snapshot.pi_trust,
        antigravity_trust: snapshot.antigravity_trust,
        grok_trust: snapshot.grok_trust,
        root: snapshot
            .host_override
            .as_ref()
            .and_then(|o| o.root.clone())
            .or_else(|| snapshot.global_root.clone()),
        // The empty string is stored verbatim and only HERE becomes "no
        // hook" — the whole reason it is distinguishable from NULL.
        post_clone: match raw_post_clone {
            Some(value) if value.is_empty() => None,
            other => other,
        },
        config_revision: snapshot.revision,
    }
}

/// Accept exactly the root shapes the design allows: absolute paths, `~`,
/// and `~/...`. Stored UNEXPANDED — expansion belongs to the target
/// supervisor, and storing the expanded form of one machine's home would
/// be wrong on every other host. Relative paths and `~user` forms are
/// refused with a message that says what IS accepted.
fn validate_root_path(path: &str) -> anyhow::Result<()> {
    if path.is_empty() {
        anyhow::bail!("Checkout folder must not be empty. Use an absolute path, ~ or ~/...");
    }
    if path == "~" || path.starts_with("~/") {
        return Ok(());
    }
    if path.starts_with('~') {
        anyhow::bail!(
            "Checkout folder does not support ~user paths. Use an absolute path, ~ or ~/..."
        );
    }
    if Path::new(path).is_absolute() {
        return Ok(());
    }
    anyhow::bail!(
        "Checkout folder must be an absolute path (or ~, ~/...), not the relative path '{path}'."
    )
}

/// Validate before a write so HTTP can distinguish a user's refused value
/// from database failures, while CLI and client setters keep one contract.
pub(crate) fn validate_root(root: &str) -> anyhow::Result<()> {
    validate_root_path(root)?;
    if root.len() > MAX_ROOT_BYTES {
        anyhow::bail!(
            "Checkout folder path is {} bytes. The limit is {MAX_ROOT_BYTES} bytes.",
            root.len()
        );
    }
    Ok(())
}

/// Keep HTTP and CLI cap refusals identical without echoing executable text.
/// An empty command is valid: disabling inheritance is a stored setting.
/// A NUL byte is refused here because no process argument can carry one:
/// saved, it would only surface after every later clone, as a failed hook.
pub(crate) fn validate_post_clone(command: &str) -> anyhow::Result<()> {
    if command.contains('\0') {
        anyhow::bail!("post-clone command contains a NUL character, which no shell can run");
    }
    if command.len() > MAX_POST_CLONE_BYTES {
        anyhow::bail!(
            "post-clone command is {} bytes; the limit is {MAX_POST_CLONE_BYTES} bytes",
            command.len()
        );
    }
    Ok(())
}

/// What one `farhelm helm checkout-config` invocation should do.
#[derive(Debug, Clone)]
pub enum CheckoutConfigAction {
    Show,
    SetRoot { path: String },
    ClearRoot,
    SetPostClone { command: String },
    ClearPostClone,
}

/// The `farhelm helm checkout-config` implementation: resolve the state
/// dir from the explicit flag or the platform default (the PURE resolution
/// — unlike token control's, this path never creates the directory),
/// open the existing current-schema helm.db without creating or migrating
/// it (storage rule R1.5), and apply the action. Returns the text to print.
pub async fn checkout_config_cli(
    state_dir: Option<PathBuf>,
    host: Option<HostId>,
    action: CheckoutConfigAction,
) -> anyhow::Result<String> {
    let state_dir = match state_dir {
        Some(dir) => dir,
        None => farhelm_common::default_state_dir()?,
    };
    let db_path = state_dir.join("helm.db");
    let read_only = matches!(action, CheckoutConfigAction::Show);
    let store = if read_only {
        HelmStore::open_existing_current_schema_read_only(&db_path).await?
    } else {
        HelmStore::open_existing_current_schema(&db_path).await?
    };
    // An explicit host id must name a registered host: validate against
    // the registry so a typo cannot be mistaken for a global write or
    // silently resolve as "no override". The refusal is also where somebody
    // finds the right id, since the app shows hosts by name.
    let label = match host {
        Some(host) => {
            let rows: Vec<HostRow> = store.list_hosts().await?;
            let Some(row) = rows.iter().find(|row| row.id == host) else {
                let known = rows.iter().map(host_label).collect::<Vec<_>>().join(", ");
                anyhow::bail!(
                    "no host with id {host} is registered in this helm. Registered hosts: {}",
                    if known.is_empty() { "none" } else { &known }
                );
            };
            Some(host_label(row))
        }
        None => None,
    };
    let scope = match &label {
        Some(label) => format!("host {label}"),
        None => "global".to_string(),
    };
    match action {
        CheckoutConfigAction::Show => Ok(render_show(
            &store.checkout_config_snapshot(host).await?,
            label.as_deref(),
        )),
        CheckoutConfigAction::SetRoot { path } => {
            validate_root_path(&path)?;
            store.set_checkout_root(host, &path).await?;
            after_write(
                &store,
                host,
                &scope,
                &format!("set checkout folder: {path}"),
            )
            .await
        }
        CheckoutConfigAction::ClearRoot => {
            store.clear_checkout_root(host).await?;
            after_write(&store, host, &scope, "cleared checkout folder").await
        }
        CheckoutConfigAction::SetPostClone { command } => {
            store.set_checkout_post_clone(host, &command).await?;
            // An empty command turns the hook off for what the scope covers. The global one covers every host without
            // its own command, so its confirmation must not say "this host".
            let described = match (command.is_empty(), host) {
                (true, Some(_)) => {
                    "set post-clone command to empty (disabled for this host)".to_string()
                }
                (true, None) => "set post-clone command to empty (disabled for hosts \
                                 without their own command)"
                    .to_string(),
                (false, _) => format!("set post-clone command: {command}"),
            };
            after_write(&store, host, &scope, &described).await
        }
        CheckoutConfigAction::ClearPostClone => {
            store.clear_checkout_post_clone(host).await?;
            after_write(&store, host, &scope, "cleared post-clone command").await
        }
    }
}

/// A host as this command prints it: the id `--host` takes, then its registry name, as in `3 (builder)` (R-BBSA6). That
/// is the alias, else the name Farhelm derives. For a sandbox or container that belongs to a session, the derived name
/// is the resource's own, where the app shows a friendlier one (R-3YMM2).
///
/// The id alone does not tell the operator which machine they are changing. The name alone would not do either: names
/// can repeat, so the id stays what selects. A host without a name is shown by its id only.
fn host_label(row: &HostRow) -> String {
    let name = row.display_name();
    if name.is_empty() {
        row.id.to_string()
    } else {
        format!("{} ({})", row.id, farhelm_proto::text::escaped(&name))
    }
}

/// The confirmation line for a completed write, with the post-write
/// revision so an operator (and a test) can see the change landed.
async fn after_write(
    store: &HelmStore,
    host: Option<HostId>,
    scope: &str,
    what: &str,
) -> anyhow::Result<String> {
    let revision = store.checkout_config_snapshot(host).await?.revision;
    Ok(format!("{scope}: {what}\nrevision is now {revision}\n"))
}

/// Explain the launch exception (R-04S18) without treating a fallback as a stored setting in `show`.
const UNSET_FOLDER: &str = "unset (new managed checkouts require a default or per-host folder \
                           unless the session has its own sandbox or container)";

/// Render `show`: the stored values plus the effective inheritance for the
/// selected scope, and the revision. `host` is the selected host's
/// [`host_label`]; without one the scope is global. The post-clone command
/// is printed verbatim — it is the operator's own config, read back from
/// their own database by their own CLI.
fn render_show(snapshot: &CheckoutConfigSnapshot, host: Option<&str>) -> String {
    let mut out = String::new();
    match host {
        Some(host) => {
            out.push_str(&format!("scope: host {host}\n"));
            out.push_str(&format!(
                "checkout folder: {}\n",
                root_line(&snapshot.host_override, snapshot)
            ));
            out.push_str(&format!(
                "post-clone command: {}\n",
                post_clone_line(&snapshot.host_override, snapshot)
            ));
        }
        None => {
            out.push_str("scope: global\n");
            out.push_str(&format!(
                "default checkout folder: {}\n",
                snapshot.global_root.as_deref().unwrap_or(UNSET_FOLDER)
            ));
            out.push_str(&format!(
                "post-clone command: {}\n",
                global_line_disabled_aware(&snapshot.global_post_clone)
            ));
        }
    }
    out.push_str(&format!("revision: {}\n", snapshot.revision));
    out
}

/// The root line for a host scope: override, inherited value, or unset.
fn root_line(
    host_override: &Option<CheckoutHostOverride>,
    snapshot: &CheckoutConfigSnapshot,
) -> String {
    match host_override.as_ref().and_then(|o| o.root.clone()) {
        Some(root) => format!("{root} (host override)"),
        None => match &snapshot.global_root {
            Some(root) => format!("{root} (inherited from global)"),
            None => UNSET_FOLDER.to_string(),
        },
    }
}

/// The post-clone line for a host scope, where the empty-string override's
/// "disable" meaning must be visible rather than silently normalized away.
fn post_clone_line(
    host_override: &Option<CheckoutHostOverride>,
    snapshot: &CheckoutConfigSnapshot,
) -> String {
    match host_override.as_ref().map(|o| o.post_clone.clone()) {
        Some(Some(command)) if command.is_empty() => match &snapshot.global_post_clone {
            Some(global) if !global.is_empty() => {
                format!("disabled by host override (global would run: {global})")
            }
            _ => "disabled by host override".to_string(),
        },
        Some(Some(command)) => format!("{command} (host override)"),
        // No override: whatever the global row says is what this host gets.
        _ => match &snapshot.global_post_clone {
            Some(global) if global.is_empty() => "disabled (global setting)".to_string(),
            Some(global) => format!("{global} (inherited from global)"),
            None => "unset".to_string(),
        },
    }
}

/// The global row's own value: an empty stored post-clone reads as an
/// explicit "disabled".
fn global_line_disabled_aware(value: &Option<String>) -> String {
    match value {
        Some(value) if value.is_empty() => "disabled".to_string(),
        Some(value) => value.clone(),
        None => "unset".to_string(),
    }
}

#[cfg(test)]
mod root_route_tests {
    use crate::rest_harness;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    /// Exercise authentication, extraction and the registered client route,
    /// rather than passing an already-decoded value straight to its handler.
    fn request(method: &str, body: serde_json::Value) -> Request<Body> {
        Request::builder()
            .method(method)
            .uri("/api/checkout-root")
            .header("host", "127.0.0.1:7433")
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap()
    }

    /// Keep reply inspection bounded and compare the exact public shape so
    /// private fields cannot silently become part of a successful read.
    async fn read(harness: &rest_harness::Harness) -> serde_json::Value {
        let response = harness
            .router()
            .oneshot(request("GET", serde_json::Value::Null))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(response.into_body(), 8192)
            .await
            .unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    /// The client sees the global folder only, even when a host overrides it
    /// and both scopes hold executable hook text. A snapshot serialization
    /// would leak these values; exact reply equality rules that mechanism out.
    #[farhelm_testtrace::test]
    async fn get_exposes_only_global_root() {
        let harness = rest_harness::idle_helm().await;
        assert_eq!(
            read(&harness).await,
            serde_json::json!({"root": null, "compare_on_save": true})
        );
        let host = harness
            .store
            .add_ssh_host("checkout-route.invalid", None, None)
            .await
            .unwrap();
        harness
            .store
            .set_checkout_root(None, "~/global-checkouts")
            .await
            .unwrap();
        harness
            .store
            .set_checkout_root(Some(host), "/host-only-checkouts")
            .await
            .unwrap();
        harness
            .store
            .set_checkout_post_clone(None, "global-private-hook-marker")
            .await
            .unwrap();
        harness
            .store
            .set_checkout_post_clone(Some(host), "host-private-hook-marker")
            .await
            .unwrap();
        let snapshot = harness
            .store
            .checkout_config_snapshot(Some(host))
            .await
            .unwrap();
        assert_eq!(
            snapshot.global_post_clone.as_deref(),
            Some("global-private-hook-marker")
        );
        assert_eq!(
            snapshot.host_override.as_ref().unwrap().root.as_deref(),
            Some("/host-only-checkouts")
        );
        assert_eq!(
            snapshot
                .host_override
                .as_ref()
                .unwrap()
                .post_clone
                .as_deref(),
            Some("host-private-hook-marker")
        );
        assert_eq!(
            read(&harness).await,
            serde_json::json!({"root": "~/global-checkouts", "compare_on_save": true})
        );
    }

    /// HTTP writes share the CLI watcher's changed-only publication contract:
    /// one observation publishes once, a repeated observation or no-op does
    /// not. Clearing preserves host overrides and hooks, which this public
    /// route must never edit.
    #[farhelm_testtrace::test]
    async fn put_sets_clears_and_invalidates_changed_values() {
        let harness = rest_harness::idle_helm().await;
        let host = harness
            .store
            .add_ssh_host("checkout-route.invalid", None, None)
            .await
            .unwrap();
        harness
            .store
            .set_checkout_root(Some(host), "/host-checkouts")
            .await
            .unwrap();
        harness
            .store
            .set_checkout_post_clone(None, "private-hook-marker")
            .await
            .unwrap();
        assert_eq!(
            read(&harness).await,
            serde_json::json!({"root": null, "compare_on_save": true})
        );
        let mut revision = harness.manager.events().revision();
        let mut observed = harness
            .store
            .checkout_config_snapshot(None)
            .await
            .unwrap()
            .revision;
        for (root, changed) in [
            (Some("~/checkouts"), true),
            (Some("~/checkouts"), false),
            (None, true),
        ] {
            let response = harness
                .router()
                .oneshot(request("PUT", serde_json::json!({"root": root})))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::NO_CONTENT);
            assert_eq!(
                read(&harness).await,
                serde_json::json!({"root": root, "compare_on_save": true})
            );
            assert_eq!(
                harness.manager.events().revision(),
                revision,
                "the HTTP route must leave publication to the watcher"
            );
            assert_eq!(
                super::publish_revision_change(
                    &harness.store,
                    harness.manager.events(),
                    &mut observed
                )
                .await
                .unwrap(),
                changed
            );
            let after = harness.manager.events().revision();
            assert_eq!(
                after > revision,
                changed,
                "only a changed committed revision must invalidate"
            );
            assert!(
                !super::publish_revision_change(
                    &harness.store,
                    harness.manager.events(),
                    &mut observed
                )
                .await
                .unwrap()
            );
            assert_eq!(harness.manager.events().revision(), after);
            revision = after;
        }
        let snapshot = harness
            .store
            .checkout_config_snapshot(Some(host))
            .await
            .unwrap();
        assert_eq!(
            snapshot.global_post_clone.as_deref(),
            Some("private-hook-marker")
        );
        assert_eq!(
            snapshot.host_override.unwrap().root.as_deref(),
            Some("/host-checkouts")
        );
    }

    /// A default folder set after the editor opened must survive a save based
    /// on its earlier unset state. Even a stale no-op needs to signal a reload.
    #[farhelm_testtrace::test]
    async fn a_stale_global_folder_save_cannot_overwrite_a_cli_edit() {
        let harness = rest_harness::idle_helm().await;
        let expected = read(&harness).await["root"].clone();
        assert!(expected.is_null(), "the editor loaded an unset folder");
        harness.store.set_checkout_root(None, "/cli").await.unwrap();
        let before = harness.store.checkout_config_snapshot(None).await.unwrap();
        assert_eq!(before.global_root.as_deref(), Some("/cli"));
        for root in ["/dialog", "/cli"] {
            let response = harness
                .router()
                .oneshot(request(
                    "PUT",
                    serde_json::json!({"root": root, "expected": expected}),
                ))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::CONFLICT);
            assert_eq!(
                harness.store.checkout_config_snapshot(None).await.unwrap(),
                before
            );
        }
    }

    /// Path refusals are user-visible 400s and leave the prior value and
    /// revision intact. The same setter contract serves the GUI and CLI.
    #[farhelm_testtrace::test]
    async fn put_refusal_preserves_root_and_revision() {
        let harness = rest_harness::idle_helm().await;
        harness
            .store
            .set_checkout_root(None, "/saved-checkouts")
            .await
            .unwrap();
        let before = harness.store.checkout_config_snapshot(None).await.unwrap();
        assert_eq!(
            read(&harness).await,
            serde_json::json!({"root": "/saved-checkouts", "compare_on_save": true})
        );
        let feed_before = harness.manager.events().revision();
        for (value, message) in [
            ("relative", "not the relative path 'relative'"),
            ("~another", "does not support ~user paths"),
            ("", "must not be empty"),
        ] {
            let response = harness
                .router()
                .oneshot(request("PUT", serde_json::json!({"root": value})))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::BAD_REQUEST);
            let bytes = axum::body::to_bytes(response.into_body(), 8192)
                .await
                .unwrap();
            assert!(String::from_utf8(bytes.to_vec()).unwrap().contains(message));
            assert_eq!(
                harness.store.checkout_config_snapshot(None).await.unwrap(),
                before
            );
            assert_eq!(harness.manager.events().revision(), feed_before);
        }
    }

    /// Authentication and exact request grammar protect the configuration
    /// write. Missing root cannot accidentally clear it, and extra private
    /// fields cannot be accepted as ignored client configuration.
    #[farhelm_testtrace::test]
    async fn route_requires_authentication_and_explicit_root() {
        let harness = rest_harness::idle_helm().await;
        harness
            .store
            .set_checkout_root(None, "/saved-checkouts")
            .await
            .unwrap();
        for method in ["GET", "PUT"] {
            let response = harness
                .unauthenticated_router()
                .oneshot(request(method, serde_json::json!({"root": null})))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        }
        for body in [
            serde_json::json!({}),
            serde_json::json!({"root": null, "post_clone": "private"}),
            serde_json::json!({"root": null, "host": 1}),
            serde_json::json!({"root": 3}),
        ] {
            let response = harness
                .router()
                .oneshot(request("PUT", body))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
            assert_eq!(
                read(&harness).await,
                serde_json::json!({"root": "/saved-checkouts", "compare_on_save": true})
            );
        }
    }
}

#[cfg(test)]
mod host_root_route_tests {
    use crate::rest_harness;
    use crate::store::HostId;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    /// Use the registered route so authentication and strict JSON extraction
    /// remain part of the configuration contract under test.
    fn request(host: HostId, method: &str, body: serde_json::Value) -> Request<Body> {
        Request::builder()
            .method(method)
            .uri(format!("/api/hosts/{host}/checkout-root"))
            .header("host", "127.0.0.1:7433")
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap()
    }

    /// A registry-only host has no actor to answer a configuration request.
    /// This premise prevents a connected fixture from hiding a live-host check.
    async fn disconnected_host(harness: &rest_harness::Harness) -> HostId {
        let host = harness
            .store
            .add_ssh_host("host-root-route.invalid", None, None)
            .await
            .unwrap();
        assert!(harness.store.entry_uuid_of(host).await.unwrap().is_some());
        assert!(harness.manager.state(host).is_none());
        assert_eq!(harness.fleet.dials(host), 0);
        host
    }

    /// Bound reply reads and compare full objects at call sites: a permissive
    /// field lookup would miss accidental disclosure of hook configuration.
    async fn read(harness: &rest_harness::Harness, host: HostId) -> serde_json::Value {
        let response = harness
            .router()
            .oneshot(request(host, "GET", serde_json::Value::Null))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(response.into_body(), 8192)
            .await
            .unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    /// Use default is a write against the override the editor loaded, even
    /// when its draft is untouched. A new global default is unrelated to the
    /// host override and must not make a fresh save stale.
    #[farhelm_testtrace::test]
    async fn host_folder_save_and_clear_compare_only_the_override() {
        let harness = rest_harness::idle_helm().await;
        let host = disconnected_host(&harness).await;
        harness
            .store
            .set_checkout_root(Some(host), "/old")
            .await
            .unwrap();
        let expected = read(&harness, host).await["root"].clone();
        assert_eq!(expected, "/old");
        harness
            .store
            .set_checkout_root(Some(host), "/cli")
            .await
            .unwrap();
        let before = harness
            .store
            .checkout_config_snapshot(Some(host))
            .await
            .unwrap();
        assert_eq!(
            before.host_override.as_ref().unwrap().root.as_deref(),
            Some("/cli")
        );
        for root in [Some("/dialog"), None] {
            let response = harness
                .router()
                .oneshot(request(
                    host,
                    "PUT",
                    serde_json::json!({"root": root, "expected": expected}),
                ))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::CONFLICT);
            assert_eq!(
                harness
                    .store
                    .checkout_config_snapshot(Some(host))
                    .await
                    .unwrap(),
                before
            );
        }

        let refreshed = read(&harness, host).await;
        assert_eq!(refreshed["root"], "/cli");
        harness
            .store
            .set_checkout_root(None, "/independent-default")
            .await
            .unwrap();
        let response = harness
            .router()
            .oneshot(request(
                host,
                "PUT",
                serde_json::json!({"root": null, "expected": refreshed["root"]}),
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        let after = harness
            .store
            .checkout_config_snapshot(Some(host))
            .await
            .unwrap();
        assert_eq!(after.host_override, None);
        assert_eq!(after.global_root.as_deref(), Some("/independent-default"));
        assert_eq!(after.revision, before.revision + 2);
    }

    /// Host settings distinguish an unset override from its current default,
    /// including a host whose only override is private hook text. Reading this
    /// editor must never reveal either scope's post-clone command.
    #[farhelm_testtrace::test]
    async fn get_separates_override_from_default_and_hides_hooks() {
        let harness = rest_harness::idle_helm().await;
        let host = disconnected_host(&harness).await;
        assert_eq!(
            read(&harness, host).await,
            serde_json::json!({"root": null, "default": null, "compare_on_save": true})
        );
        harness
            .store
            .set_checkout_root(None, "~/default")
            .await
            .unwrap();
        harness
            .store
            .set_checkout_post_clone(None, "global-private-hook")
            .await
            .unwrap();
        harness
            .store
            .set_checkout_post_clone(Some(host), "host-private-hook")
            .await
            .unwrap();
        let snapshot = harness
            .store
            .checkout_config_snapshot(Some(host))
            .await
            .unwrap();
        assert_eq!(
            snapshot.global_post_clone.as_deref(),
            Some("global-private-hook")
        );
        assert_eq!(
            snapshot.host_override.unwrap().post_clone.as_deref(),
            Some("host-private-hook")
        );
        assert_eq!(
            read(&harness, host).await,
            serde_json::json!({"root": null, "default": "~/default", "compare_on_save": true})
        );
        harness
            .store
            .set_checkout_root(Some(host), "/host-folder")
            .await
            .unwrap();
        assert_eq!(
            read(&harness, host).await,
            serde_json::json!({"root": "/host-folder", "default": "~/default", "compare_on_save": true})
        );
    }

    /// Set and clear work without a connection, preserve hooks and the global
    /// folder, and bump the stored revision only for actual changes. After a
    /// clear, changing the default is reflected immediately rather than copied
    /// into the host's configuration at save time.
    #[farhelm_testtrace::test]
    async fn put_sets_and_clears_disconnected_host_without_changing_other_settings() {
        let harness = rest_harness::idle_helm().await;
        let host = disconnected_host(&harness).await;
        harness
            .store
            .set_checkout_root(None, "~/default")
            .await
            .unwrap();
        harness
            .store
            .set_checkout_post_clone(None, "global-hook")
            .await
            .unwrap();
        harness
            .store
            .set_checkout_post_clone(Some(host), "host-hook")
            .await
            .unwrap();
        let mut revision = harness
            .store
            .checkout_config_snapshot(Some(host))
            .await
            .unwrap()
            .revision;
        for (root, changed) in [
            (Some("~/host-folder"), true),
            (Some("~/host-folder"), false),
            (None, true),
            (None, false),
        ] {
            let response = harness
                .router()
                .oneshot(request(host, "PUT", serde_json::json!({"root": root})))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::NO_CONTENT);
            assert_eq!(
                read(&harness, host).await,
                serde_json::json!({"root": root, "default": "~/default", "compare_on_save": true})
            );
            let snapshot = harness
                .store
                .checkout_config_snapshot(Some(host))
                .await
                .unwrap();
            assert_eq!(snapshot.revision, revision + i64::from(changed));
            assert_eq!(snapshot.global_root.as_deref(), Some("~/default"));
            assert_eq!(snapshot.global_post_clone.as_deref(), Some("global-hook"));
            let own = snapshot.host_override.unwrap();
            assert_eq!(own.root.as_deref(), root);
            assert_eq!(own.post_clone.as_deref(), Some("host-hook"));
            revision = snapshot.revision;
        }
        harness
            .store
            .set_checkout_root(None, "/new-default")
            .await
            .unwrap();
        assert_eq!(
            read(&harness, host).await,
            serde_json::json!({"root": null, "default": "/new-default", "compare_on_save": true})
        );
        assert!(harness.manager.state(host).is_none());
        assert_eq!(harness.fleet.dials(host), 0);
    }

    /// An unknown registry id must not look like an inherited configuration or
    /// become a generic storage failure. Neither a set nor a clear may write
    /// configuration or bump its revision for a nonexistent host.
    #[farhelm_testtrace::test]
    async fn unknown_host_get_and_put_return_not_found() {
        let harness = rest_harness::idle_helm().await;
        let host = i64::MAX;
        assert!(harness.store.entry_uuid_of(host).await.unwrap().is_none());
        let before = harness.store.checkout_config_snapshot(None).await.unwrap();
        for (method, body) in [
            ("GET", serde_json::Value::Null),
            ("PUT", serde_json::json!({"root": "/host-folder"})),
            ("PUT", serde_json::json!({"root": null})),
        ] {
            let response = harness
                .router()
                .oneshot(request(host, method, body))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::NOT_FOUND);
            assert_eq!(
                harness.store.checkout_config_snapshot(None).await.unwrap(),
                before
            );
        }
    }

    /// Path-shape refusals retain the existing override and revision. This
    /// protects an offline edit from turning a typo into an inherited value.
    #[farhelm_testtrace::test]
    async fn invalid_path_preserves_configuration() {
        let harness = rest_harness::idle_helm().await;
        let host = disconnected_host(&harness).await;
        harness
            .store
            .set_checkout_root(Some(host), "/saved")
            .await
            .unwrap();
        let before = harness
            .store
            .checkout_config_snapshot(Some(host))
            .await
            .unwrap();
        for root in ["relative", "~another", ""] {
            let response = harness
                .router()
                .oneshot(request(host, "PUT", serde_json::json!({"root": root})))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::BAD_REQUEST);
            let bytes = axum::body::to_bytes(response.into_body(), 8192)
                .await
                .unwrap();
            assert!(!bytes.is_empty(), "a refused path needs a visible reason");
            assert_eq!(
                harness
                    .store
                    .checkout_config_snapshot(Some(host))
                    .await
                    .unwrap(),
                before
            );
        }
    }

    /// The per-host route uses the same explicit nullable-root grammar as the
    /// global route. Missing fields cannot clear an override, and neither hook
    /// text nor a caller-supplied default can enter this write surface.
    #[farhelm_testtrace::test]
    async fn route_requires_authentication_and_strict_root_body() {
        let harness = rest_harness::idle_helm().await;
        let host = disconnected_host(&harness).await;
        harness
            .store
            .set_checkout_root(Some(host), "/saved")
            .await
            .unwrap();
        let before = harness
            .store
            .checkout_config_snapshot(Some(host))
            .await
            .unwrap();
        for method in ["GET", "PUT"] {
            let response = harness
                .unauthenticated_router()
                .oneshot(request(host, method, serde_json::json!({"root": null})))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        }
        for body in [
            serde_json::json!({}),
            serde_json::json!({"root": null, "post_clone": "private"}),
            serde_json::json!({"root": null, "default": "/other"}),
            serde_json::json!({"root": null, "host": 1}),
            serde_json::json!({"root": 3}),
        ] {
            let response = harness
                .router()
                .oneshot(request(host, "PUT", body))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        }
        assert_eq!(
            harness
                .store
                .checkout_config_snapshot(Some(host))
                .await
                .unwrap(),
            before
        );
    }
}

#[cfg(test)]
mod post_clone_route_tests {
    use super::MAX_POST_CLONE_BYTES;
    use crate::rest_harness;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    /// Drive the registered protected route, including authentication and the
    /// required nullable body, instead of bypassing extraction in a handler call.
    fn request(method: &str, body: serde_json::Value) -> Request<Body> {
        Request::builder()
            .method(method)
            .uri("/api/checkout-post-clone")
            .header("host", "127.0.0.1:7433")
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap()
    }

    /// Compare the exact public shape within a bound large enough for an
    /// accepted command, so host configuration cannot leak unnoticed.
    async fn read(harness: &rest_harness::Harness) -> serde_json::Value {
        let response = harness
            .router()
            .oneshot(request("GET", serde_json::Value::Null))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(response.into_body(), 128 * 1024)
            .await
            .unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    /// An explicit disable and an unset command look the same in Settings.
    /// Treating them as equal lets an editor silently undo a CLI change.
    #[farhelm_testtrace::test]
    async fn post_clone_compares_unset_and_disabled_as_distinct_values() {
        let harness = rest_harness::idle_helm().await;
        let expected = read(&harness).await["command"].clone();
        assert!(expected.is_null(), "the editor loaded an unset command");
        harness
            .store
            .set_checkout_post_clone(None, "")
            .await
            .unwrap();
        let before = harness.store.checkout_config_snapshot(None).await.unwrap();
        assert_eq!(before.global_post_clone.as_deref(), Some(""));
        let response = harness
            .router()
            .oneshot(request(
                "PUT",
                serde_json::json!({"command": "private-hook", "expected": expected}),
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::CONFLICT);
        let reason = axum::body::to_bytes(response.into_body(), 8192)
            .await
            .unwrap();
        assert!(
            std::str::from_utf8(&reason)
                .unwrap()
                .contains("changed elsewhere")
        );
        assert!(
            !std::str::from_utf8(&reason)
                .unwrap()
                .contains("private-hook")
        );
        assert_eq!(
            harness.store.checkout_config_snapshot(None).await.unwrap(),
            before
        );

        let refreshed = read(&harness).await;
        assert_eq!(refreshed["command"], "");
        let response = harness
            .router()
            .oneshot(request(
                "PUT",
                serde_json::json!({"command": "  new-hook  ", "expected": refreshed["command"]}),
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert_eq!(read(&harness).await["command"], "  new-hook  ");
    }

    /// Each saved state survives reads verbatim, while global command writes
    /// leave folders and host commands alone. Changed-only revision publication
    /// remains the watcher's responsibility, including after a no-op save.
    #[farhelm_testtrace::test]
    async fn states_round_trip_without_exposing_or_changing_host_overrides() {
        let harness = rest_harness::idle_helm().await;
        let host = harness
            .store
            .add_ssh_host("command-route.invalid", None, None)
            .await
            .unwrap();
        harness
            .store
            .set_checkout_root(None, "~/global-checkouts")
            .await
            .unwrap();
        harness
            .store
            .set_checkout_root(Some(host), "/host-root-marker")
            .await
            .unwrap();
        harness
            .store
            .set_checkout_post_clone(Some(host), "host-command-marker")
            .await
            .unwrap();
        let before = harness
            .store
            .checkout_config_snapshot(Some(host))
            .await
            .unwrap();
        assert_eq!(before.global_post_clone, None);
        assert_eq!(
            before.host_override.as_ref().unwrap().root.as_deref(),
            Some("/host-root-marker")
        );
        assert_eq!(
            before.host_override.as_ref().unwrap().post_clone.as_deref(),
            Some("host-command-marker")
        );
        assert_eq!(
            read(&harness).await,
            serde_json::json!({"command": null, "compare_on_save": true})
        );
        let mut observed = before.revision;
        let mut feed = harness.manager.events().revision();
        for (command, changed) in [
            (Some("  first command\nsecond command  "), true),
            (Some("changed command"), true),
            (Some(""), true),
            (Some(""), false),
            (None, true),
        ] {
            let response = harness
                .router()
                .oneshot(request("PUT", serde_json::json!({"command": command})))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::NO_CONTENT);
            let snapshot = harness
                .store
                .checkout_config_snapshot(Some(host))
                .await
                .unwrap();
            assert_eq!(snapshot.global_post_clone.as_deref(), command);
            assert_eq!(snapshot.global_root, before.global_root);
            assert_eq!(snapshot.host_override, before.host_override);
            assert_eq!(snapshot.revision, observed + i64::from(changed));
            assert_eq!(
                read(&harness).await,
                serde_json::json!({"command": command, "compare_on_save": true})
            );
            assert_eq!(
                harness
                    .store
                    .checkout_config_snapshot(Some(host))
                    .await
                    .unwrap(),
                snapshot,
                "GET must not normalize a stored command"
            );
            assert_eq!(
                harness.manager.events().revision(),
                feed,
                "HTTP leaves publication to the watcher"
            );
            assert_eq!(
                super::publish_revision_change(
                    &harness.store,
                    harness.manager.events(),
                    &mut observed
                )
                .await
                .unwrap(),
                changed
            );
            let after = harness.manager.events().revision();
            assert_eq!(after > feed, changed);
            assert!(
                !super::publish_revision_change(
                    &harness.store,
                    harness.manager.events(),
                    &mut observed
                )
                .await
                .unwrap()
            );
            assert_eq!(harness.manager.events().revision(), after);
            feed = after;
        }
    }

    /// A NUL byte can be typed into the HTTP route but never reach a process
    /// argument, so saving it would turn every later managed checkout into a
    /// post-clone failure. It is refused at save time, without echoing the
    /// command, and leaves the stored configuration as it was.
    #[farhelm_testtrace::test]
    async fn nul_refusal_preserves_configuration() {
        let harness = rest_harness::idle_helm().await;
        let before = harness.store.checkout_config_snapshot(None).await.unwrap();
        let reply = harness
            .router()
            .oneshot(request(
                "PUT",
                serde_json::json!({"command": "make\u{0}setup"}),
            ))
            .await
            .unwrap();
        assert_eq!(reply.status(), StatusCode::BAD_REQUEST);
        let bytes = axum::body::to_bytes(reply.into_body(), 8192).await.unwrap();
        assert_eq!(
            String::from_utf8(bytes.to_vec()).unwrap(),
            "post-clone command contains a NUL character, which no shell can run"
        );
        assert_eq!(
            harness.store.checkout_config_snapshot(None).await.unwrap(),
            before
        );
    }

    /// The cap counts UTF-8 bytes, not characters, and refusal never echoes
    /// executable text or changes configuration. The exact boundary still saves.
    #[farhelm_testtrace::test]
    async fn cap_refusal_preserves_configuration_revision_and_feed() {
        let harness = rest_harness::idle_helm().await;
        let accepted = "x".repeat(MAX_POST_CLONE_BYTES);
        let reply = harness
            .router()
            .oneshot(request("PUT", serde_json::json!({"command": accepted})))
            .await
            .unwrap();
        assert_eq!(reply.status(), StatusCode::NO_CONTENT);
        assert_eq!(
            read(&harness).await,
            serde_json::json!({"command": accepted, "compare_on_save": true})
        );
        let before = harness.store.checkout_config_snapshot(None).await.unwrap();
        let feed = harness.manager.events().revision();
        let refused = "é".repeat(MAX_POST_CLONE_BYTES / 2 + 1);
        let reply = harness
            .router()
            .oneshot(request("PUT", serde_json::json!({"command": refused})))
            .await
            .unwrap();
        assert_eq!(reply.status(), StatusCode::BAD_REQUEST);
        let bytes = axum::body::to_bytes(reply.into_body(), 8192).await.unwrap();
        assert_eq!(
            String::from_utf8(bytes.to_vec()).unwrap(),
            "post-clone command is 16386 bytes; the limit is 16384 bytes"
        );
        assert_eq!(
            harness.store.checkout_config_snapshot(None).await.unwrap(),
            before
        );
        let mut observed = before.revision;
        assert!(
            !super::publish_revision_change(
                &harness.store,
                harness.manager.events(),
                &mut observed
            )
            .await
            .unwrap()
        );
        assert_eq!(harness.manager.events().revision(), feed);
    }

    /// Unauthenticated access and malformed writes cannot read or mutate the
    /// setting. Missing command is invalid; only an explicit null clears it.
    #[farhelm_testtrace::test]
    async fn authentication_and_exact_body_are_required() {
        let harness = rest_harness::idle_helm().await;
        harness
            .store
            .set_checkout_post_clone(None, "saved command")
            .await
            .unwrap();
        let before = harness.store.checkout_config_snapshot(None).await.unwrap();
        for method in ["GET", "PUT"] {
            let reply = harness
                .unauthenticated_router()
                .oneshot(request(method, serde_json::json!({"command": null})))
                .await
                .unwrap();
            assert_eq!(reply.status(), StatusCode::UNAUTHORIZED);
        }
        for body in [
            serde_json::json!({}),
            serde_json::json!({"command": null, "host": 1}),
            serde_json::json!({"command": null, "root": "/other"}),
            serde_json::json!({"command": 3}),
        ] {
            let reply = harness
                .router()
                .oneshot(request("PUT", body))
                .await
                .unwrap();
            assert_eq!(reply.status(), StatusCode::UNPROCESSABLE_ENTITY);
            assert_eq!(
                harness.store.checkout_config_snapshot(None).await.unwrap(),
                before
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::HelmStore;
    use farhelm_proto::SessionInfo;
    use std::os::unix::fs::PermissionsExt;

    /// A private, freshly initialized helm.db per test — never the user's
    /// real state directory.
    async fn fresh_store() -> (tempfile::TempDir, HelmStore) {
        let dir = tempfile::tempdir().expect("tempdir");
        let store = HelmStore::open(&dir.path().join("helm.db"))
            .await
            .expect("create fixture helm.db");
        (dir, store)
    }

    /// CLI writes use a separate database connection. Only committed revision
    /// changes may invalidate clients; failed reads must leave the observation
    /// pending so a later successful read can still publish it.
    #[tokio::test]
    async fn checkout_revision_feed_observes_external_changes_and_preserves_failed_reads() {
        let (dir, reader) = fresh_store().await;
        let writer = HelmStore::open(&dir.path().join("helm.db")).await.unwrap();
        let events = crate::feed::FleetEvents::new();
        let mut observed = reader
            .checkout_config_snapshot(None)
            .await
            .unwrap()
            .revision;
        assert_eq!(observed, 0);
        assert!(
            !publish_revision_change(&reader, &events, &mut observed)
                .await
                .unwrap()
        );
        assert_eq!(events.revision(), 0);

        writer.set_checkout_root(None, "/first-root").await.unwrap();
        assert_eq!(
            writer
                .checkout_config_snapshot(None)
                .await
                .unwrap()
                .revision,
            1
        );
        assert!(
            publish_revision_change(&reader, &events, &mut observed)
                .await
                .unwrap()
        );
        assert_eq!((observed, events.revision()), (1, 1));
        writer.set_checkout_root(None, "/first-root").await.unwrap();
        assert!(
            !publish_revision_change(&reader, &events, &mut observed)
                .await
                .unwrap()
        );
        assert_eq!(
            events.revision(),
            1,
            "no-op CLI writes must not wake every browser"
        );

        writer
            .set_checkout_root(None, "/second-root")
            .await
            .unwrap();
        // Make the reader fail after a real unseen commit. Restoring this
        // private fixture's table must not erase the pending notification.
        writer
            .conn()
            .lock()
            .execute_batch("ALTER TABLE checkout_config RENAME TO checkout_config_unavailable")
            .unwrap();
        assert!(
            publish_revision_change(&reader, &events, &mut observed)
                .await
                .is_err()
        );
        assert_eq!((observed, events.revision()), (1, 1));
        writer
            .conn()
            .lock()
            .execute_batch("ALTER TABLE checkout_config_unavailable RENAME TO checkout_config")
            .unwrap();
        assert!(
            publish_revision_change(&reader, &events, &mut observed)
                .await
                .unwrap()
        );
        assert_eq!((observed, events.revision()), (2, 2));
    }

    /// Register an ssh host and return its id — a stable registered HostId,
    /// exactly what the CLI's `--host` is defined against.
    async fn ssh_host(store: &HelmStore, destination: &str) -> HostId {
        store
            .add_ssh_host(destination, None, None)
            .await
            .expect("register ssh host")
    }

    /// Build a complete wire-shaped session so migration evidence covers the
    /// persisted cache JSON rather than only its ordering columns.
    fn migration_session(id: &str, created_at: i64) -> SessionInfo {
        SessionInfo {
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
            restart_settling: false,
            has_background_work: false,
            background_work_unknown: false,
            agent_kind: farhelm_proto::AgentKind::Generic,
            id: id.into(),
            title: id.into(),
            created_at,
            last_activity_at: created_at + 1,
            last_work_started_at: 0,
            creation_seq: None,
            cwd: format!("/srv/{id}"),
            canonical_cwd: None,
            invocation: "codex --resume retained".into(),
            launch: farhelm_proto::SessionLaunch::plain_command("codex --resume retained"),
            status: farhelm_proto::SessionStatus::Waiting,
            annotation: None,
            restart_offer: farhelm_proto::RestartOffer::default(),
            tabs: Vec::new(),
            github_repo: None,
            working_copy: None,
            notifications: Vec::new(),
        }
    }

    // ---- Inheritance and revision semantics --------------------------

    /// Spec: global set/clear round-trips for both fields, and clearing an
    /// already-unset field is a quiet no-op rather than an error.
    #[tokio::test]
    async fn checkout_global_set_clear_round_trips() {
        let (_dir, store) = fresh_store().await;
        assert_eq!(
            store.resolve_checkout_config(None).await.unwrap(),
            ResolvedCheckoutConfig {
                keep_spare: true,
                claude_trust: false,
                codex_trust: false,
                muse_trust: false,
                pi_trust: false,
                antigravity_trust: false,
                grok_trust: false,
                root: None,
                post_clone: None,
                config_revision: 0
            },
            "a fresh helm leaves root, hook and trust unset, with prepared checkouts on"
        );

        store.set_checkout_root(None, "~/work").await.unwrap();
        store
            .set_checkout_post_clone(None, "make sync")
            .await
            .unwrap();
        let resolved = store.resolve_checkout_config(None).await.unwrap();
        assert_eq!(resolved.root.as_deref(), Some("~/work"));
        assert_eq!(resolved.post_clone.as_deref(), Some("make sync"));
        assert_eq!(resolved.config_revision, 2, "one bump per actual change");

        store.clear_checkout_root(None).await.unwrap();
        store.clear_checkout_post_clone(None).await.unwrap();
        let resolved = store.resolve_checkout_config(None).await.unwrap();
        assert_eq!(resolved.root, None);
        assert_eq!(resolved.post_clone, None);
        assert_eq!(resolved.config_revision, 4, "clearing a set value counts");
    }

    /// Spec: precedence is PER FIELD — a host override wins only the field
    /// it names, NULL inherits, and a second host with no override row
    /// inherits everything.
    #[tokio::test]
    async fn checkout_host_overrides_win_per_field_while_null_inherits() {
        let (_dir, store) = fresh_store().await;
        store.set_checkout_root(None, "/global/root").await.unwrap();
        store
            .set_checkout_post_clone(None, "global-hook")
            .await
            .unwrap();

        let host = ssh_host(&store, "override.example").await;
        store
            .set_checkout_root(Some(host), "/host/root")
            .await
            .unwrap();
        let resolved = store.resolve_checkout_config(Some(host)).await.unwrap();
        assert_eq!(resolved.root.as_deref(), Some("/host/root"));
        assert_eq!(
            resolved.post_clone.as_deref(),
            Some("global-hook"),
            "the unoverridden field inherits the global value"
        );
        assert_eq!(resolved.config_revision, 3);

        let plain = ssh_host(&store, "plain.example").await;
        let resolved = store.resolve_checkout_config(Some(plain)).await.unwrap();
        assert_eq!(resolved.root.as_deref(), Some("/global/root"));
        assert_eq!(resolved.post_clone.as_deref(), Some("global-hook"));
    }

    /// Spec: the empty-string post-clone override DISABLES a global hook —
    /// stored verbatim, normalized to None only after inheritance — while
    /// a host without the override still runs the hook, and clearing the
    /// override restores it.
    #[tokio::test]
    async fn checkout_empty_post_clone_override_disables_a_global_hook() {
        let (_dir, store) = fresh_store().await;
        store
            .set_checkout_post_clone(None, "global-hook")
            .await
            .unwrap();
        let host = ssh_host(&store, "disable.example").await;

        store.set_checkout_post_clone(Some(host), "").await.unwrap();
        let resolved = store.resolve_checkout_config(Some(host)).await.unwrap();
        assert_eq!(resolved.post_clone, None, "an empty override disables");
        assert_eq!(
            store
                .resolve_checkout_config(None)
                .await
                .unwrap()
                .post_clone,
            Some("global-hook".to_string()),
            "the global hook itself is untouched"
        );

        store.clear_checkout_post_clone(Some(host)).await.unwrap();
        assert_eq!(
            store
                .resolve_checkout_config(Some(host))
                .await
                .unwrap()
                .post_clone,
            Some("global-hook".to_string()),
            "clearing the override returns to inheritance"
        );
    }

    /// Spec: clearing a host root override returns that field to
    /// inheritance, and the override row is pruned once nothing in it is
    /// left to override.
    #[tokio::test]
    async fn checkout_clearing_host_overrides_returns_to_inheritance() {
        let (_dir, store) = fresh_store().await;
        store.set_checkout_root(None, "/global/root").await.unwrap();
        let host = ssh_host(&store, "clear.example").await;
        store
            .set_checkout_root(Some(host), "/host/root")
            .await
            .unwrap();
        assert_eq!(
            store
                .resolve_checkout_config(Some(host))
                .await
                .unwrap()
                .root,
            Some("/host/root".to_string())
        );

        store.clear_checkout_root(Some(host)).await.unwrap();
        let snapshot = store.checkout_config_snapshot(Some(host)).await.unwrap();
        assert_eq!(
            snapshot.host_override, None,
            "an all-NULL override row must be pruned, not left behind"
        );
        assert_eq!(
            store
                .resolve_checkout_config(Some(host))
                .await
                .unwrap()
                .root,
            Some("/global/root".to_string())
        );
    }

    /// Spec: the revision increments on REAL changes only, and the bump is
    /// durable — visible through a SECOND independently opened connection,
    /// not just the writer's own handle.
    #[tokio::test]
    async fn checkout_revision_bumps_only_on_real_changes_seen_from_a_second_connection() {
        let (dir, store) = fresh_store().await;
        let path = dir.path().join("helm.db");
        let reopen = || HelmStore::open(&path);
        let observer = reopen().await.expect("second connection");

        let revision = || async {
            observer
                .checkout_config_snapshot(None)
                .await
                .unwrap()
                .revision
        };

        assert_eq!(revision().await, 0);
        store.set_checkout_root(None, "/one").await.unwrap();
        assert_eq!(revision().await, 1, "an actual change bumps");
        store.set_checkout_root(None, "/one").await.unwrap();
        assert_eq!(revision().await, 1, "writing the SAME value must NOT bump");

        store.set_checkout_root(None, "/two").await.unwrap();
        assert_eq!(revision().await, 2);
        store.clear_checkout_root(None).await.unwrap();
        assert_eq!(revision().await, 3);
        store.clear_checkout_root(None).await.unwrap();
        assert_eq!(
            revision().await,
            3,
            "clearing an already-cleared value must NOT bump"
        );
        assert_eq!(
            store.resolve_checkout_config(None).await.unwrap().root,
            None,
            "the no-op writes left the value where the real writes put it"
        );
    }

    /// Spec: per-host choices are config for the registry ROW — removing
    /// the host cascades the override away (ON DELETE CASCADE), while the
    /// global settings and other hosts are untouched.
    #[tokio::test]
    async fn checkout_host_removal_cascades_the_override_away() {
        let (_dir, store) = fresh_store().await;
        store.set_checkout_root(None, "/global/root").await.unwrap();
        let host = ssh_host(&store, "cascade.example").await;
        store
            .set_checkout_post_clone(Some(host), "host-hook")
            .await
            .unwrap();

        store.remove_ssh_host(host).await.expect("remove the host");
        let snapshot = store.checkout_config_snapshot(Some(host)).await.unwrap();
        assert_eq!(
            snapshot.host_override, None,
            "the override row must be gone with its host"
        );
        assert_eq!(snapshot.revision, 2, "the cascade is not a settings write");
        assert_eq!(
            store.resolve_checkout_config(None).await.unwrap().root,
            Some("/global/root".to_string()),
            "global settings survive a host removal"
        );
    }

    /// Spec: root validation at set time — absolute, `~`, and `~/...`
    /// accepted and stored unexpanded; relative paths and `~user` forms
    /// refused with a message naming what is accepted. Rejected writes
    /// must not touch the stored value or the revision.
    #[tokio::test]
    async fn checkout_root_validation_rejects_relative_and_tilde_user_paths() {
        let (_dir, store) = fresh_store().await;
        for accepted in ["/abs/path", "~/work", "~"] {
            store
                .set_checkout_root(None, accepted)
                .await
                .unwrap_or_else(|_| panic!("an accepted root shape must store: {accepted}"));
            assert_eq!(
                store.resolve_checkout_config(None).await.unwrap().root,
                Some(accepted.to_string()),
                "accepted shapes are stored UNEXPANDED"
            );
        }
        for rejected in ["relative/path", "./here", "~alice/repos", ""] {
            let error = store
                .set_checkout_root(None, rejected)
                .await
                .expect_err("a rejected root shape must be refused");
            let message = format!("{error:#}");
            assert!(
                message.contains("Checkout folder") && message.contains("absolute path"),
                "the refusal must say what is accepted: {message}"
            );
        }
        assert_eq!(
            store.resolve_checkout_config(None).await.unwrap().root,
            Some("~".to_string()),
            "the last accepted value survives every rejected write"
        );
        assert_eq!(
            store.checkout_config_snapshot(None).await.unwrap().revision,
            3,
            "only the three accepted writes bumped the revision; every refusal was a no-op"
        );
    }

    /// Spec (Design A caps): a configured root is at most 4096 bytes and a
    /// post-clone hook at most 16 KiB, enforced at set time for global and
    /// host settings alike, before any database write. The exact boundary
    /// is accepted; one byte over is refused naming the limit. The hook
    /// refusal must not echo the body back.
    #[tokio::test]
    async fn checkout_settings_enforce_byte_caps_at_set_time() {
        let (_dir, store) = fresh_store().await;

        // Exact-limit acceptance: "/" + 4095 ASCII bytes = 4096 bytes total.
        let root_ok = format!("/{}", "a".repeat(4095));
        store.set_checkout_root(None, &root_ok).await.unwrap();
        // One byte over.
        let root_over = format!("{root_ok}x");
        assert_eq!(root_over.len(), MAX_ROOT_BYTES + 1);
        let error = store
            .set_checkout_root(None, &root_over)
            .await
            .expect_err("an over-limit root is refused");
        assert!(format!("{error:#}").contains("limit is 4096"));

        // Exact-limit hook accepted; one byte over refused WITHOUT the
        // body in the error.
        let hook_ok = "x".repeat(MAX_POST_CLONE_BYTES);
        store.set_checkout_post_clone(None, &hook_ok).await.unwrap();
        let hook_over = format!("{hook_ok}y");
        let error = store
            .set_checkout_post_clone(None, &hook_over)
            .await
            .expect_err("an over-limit hook is refused");
        let message = format!("{error:#}");
        assert!(message.contains("limit is 16384"), "{message}");
        assert!(
            !message.contains(&hook_over[..64]),
            "the hook body must not be quoted: {message}"
        );

        // Host overrides enforce the same caps.
        let host = ssh_host(&store, "cap.example").await;
        let error = store
            .set_checkout_root(Some(host), &root_over)
            .await
            .expect_err("host overrides enforce the root cap too");
        assert!(format!("{error:#}").contains("limit is 4096"));

        // The host HOOK cap is enforced too, at the same boundary.
        let hook_exact = "y".repeat(MAX_POST_CLONE_BYTES);
        store
            .set_checkout_post_clone(Some(host), &hook_exact)
            .await
            .unwrap();
        let error = store
            .set_checkout_post_clone(Some(host), &hook_over)
            .await
            .expect_err("a host hook over the limit is refused");
        assert!(
            format!("{error:#}").contains("limit is 16384"),
            "the refusal names the limit: {error:#}"
        );

        // BYTE counting, not character counting: "/" + 2047 two-byte chars
        // + 1 ASCII byte is exactly 4096 bytes and is ACCEPTED, and adding
        // one more char (4098 bytes, 2050 chars — under 4096 by character
        // count) is REFUSED — a character-count implementation would pass
        // this root.
        let multibyte_exact = format!("/{}a", "é".repeat(2047));
        assert_eq!(multibyte_exact.len(), MAX_ROOT_BYTES);
        assert_eq!(multibyte_exact.chars().count(), 2049);
        store
            .set_checkout_root(None, &multibyte_exact)
            .await
            .unwrap();
        let multibyte_over = format!("{multibyte_exact}é");
        assert_eq!(multibyte_over.len(), MAX_ROOT_BYTES + 2);
        assert!(multibyte_over.chars().count() < 4096);
        let error = store
            .set_checkout_root(None, &multibyte_over)
            .await
            .expect_err("a root over the byte limit is refused even under 4096 chars");
        assert!(format!("{error:#}").contains("limit is 4096"));

        // Refused writes change nothing: the stored global values and the
        // host override are still the last ACCEPTED values.
        let snapshot = store.checkout_config_snapshot(None).await.unwrap();
        assert_eq!(
            snapshot.global_root.as_deref(),
            Some(multibyte_exact.as_str())
        );
        let host_snapshot = store.checkout_config_snapshot(Some(host)).await.unwrap();
        assert_eq!(
            host_snapshot
                .host_override
                .as_ref()
                .and_then(|o| o.post_clone.clone())
                .as_deref(),
            Some(hook_exact.as_str()),
            "the host hook keeps its accepted value after the refused write"
        );

        // Refusals write nothing: revision still reflects the accepted
        // writes only (global root, global hook, host hook, multibyte
        // root — the host root attempt was refused as over-limit).
        assert_eq!(
            snapshot.revision, 4,
            "cap refusals are no-ops like other rejected writes"
        );
    }

    /// Spec (single-snapshot resolution): the global values, the override,
    /// and the revision come from ONE consistent view — a writer that
    /// commits between the reader's internal SELECTs must not be
    /// observable as a mixture.
    ///
    /// The observable must DISTINGUISH the transactional read from two
    /// bare autocommit SELECTs, so the test genuinely interleaves a racing
    /// commit between them: an authorizer on the reading connection fires
    /// at the PREPARE of the host-override SELECT — after the global
    /// SELECT has fully completed, before the override read runs — and
    /// commits a root change on a second connection at that instant.
    ///
    /// - With the snapshot transaction (`unchecked_transaction`): WAL lets
    ///   the racing commit land while the reader retains its earlier view,
    ///   returning the OLD override with the OLD revision.
    /// - Without the transaction (the original defect): the commit lands
    ///   in the gap and the reader returns the NEW override tagged with
    ///   the OLD revision — the mixture this test fails on.
    #[tokio::test]
    async fn checkout_config_snapshot_reads_one_consistent_view() {
        use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
        use std::sync::Arc;
        use std::sync::atomic::{AtomicBool, Ordering};

        let (dir, store) = fresh_store().await;
        let path = dir.path().join("helm.db");
        store.set_checkout_root(None, "/one").await.unwrap();
        let host = ssh_host(&store, "snapshot.example").await;
        store
            .set_checkout_root(Some(host), "/host-one")
            .await
            .unwrap();
        let revision_before = store.checkout_config_snapshot(None).await.unwrap().revision;

        // The racing writer: a second, independently opened connection.
        let writer = HelmStore::open(&path).await.unwrap();
        let writer_conn = writer.conn();
        // WAL permits the interposed commit to finish without waiting for
        // the reader. The old-value assertion then proves snapshot isolation,
        // rather than merely observing a write that could not commit.
        let journal_mode: String = writer_conn
            .lock()
            .query_row("PRAGMA journal_mode", [], |row| row.get(0))
            .expect("read journal mode");
        assert_eq!(
            journal_mode.to_ascii_lowercase(),
            "wal",
            "fixture premise: WAL allows a writer to commit during the read snapshot"
        );

        // Shared evidence, written inside the closure and asserted after
        // the read: whether the interposer ran, and exactly what the
        // racing write did (both UPDATEs, then the COMMIT's outcome).
        let interposed = Arc::new(AtomicBool::new(false));
        let commit_attempted = Arc::new(AtomicBool::new(false));
        let commit_landed = Arc::new(AtomicBool::new(false));
        let commit_error = Arc::new(std::sync::Mutex::new(None::<rusqlite::ErrorCode>));

        // The reading connection, with the interposer registered.
        let reader = HelmStore::open(&path).await.unwrap();
        {
            let conn = reader.conn();
            let conn = conn.lock();
            let interposed = interposed.clone();
            let commit_attempted = commit_attempted.clone();
            let commit_landed = commit_landed.clone();
            let commit_error = commit_error.clone();
            let registered = Arc::new(AtomicBool::new(false));
            conn.authorizer(Some(move |ctx: AuthContext<'_>| {
                // Fire exactly once, at the first prepare-time read of the
                // override table: the global SELECT is complete by then.
                if matches!(
                    ctx.action,
                    AuthAction::Read { table_name: "checkout_config_host", .. }
                ) && !registered.swap(true, Ordering::SeqCst)
                {
                    interposed.store(true, Ordering::SeqCst);
                    // Record each boundary so an early write failure cannot
                    // masquerade as isolation of a successfully racing commit.
                    (|| {
                        let mut conn = writer_conn.lock();
                        let tx = match conn.transaction() {
                            Ok(tx) => tx,
                            Err(error) => {
                                *commit_error.lock().unwrap() = error.sqlite_error_code();
                                return;
                            }
                        };
                        if let Err(error) = tx.execute(
                            "UPDATE checkout_config_host SET root = '/host-two' WHERE host_id = ?1",
                            rusqlite::params![host],
                        ) {
                            *commit_error.lock().unwrap() = error.sqlite_error_code();
                            return;
                        }
                        if let Err(error) = tx.execute(
                            "UPDATE checkout_config SET revision = revision + 1 WHERE singleton = 1",
                            [],
                        ) {
                            *commit_error.lock().unwrap() = error.sqlite_error_code();
                            return;
                        }
                        commit_attempted.store(true, Ordering::SeqCst);
                        match tx.commit() {
                            Ok(()) => commit_landed.store(true, Ordering::SeqCst),
                            Err(error) => {
                                *commit_error.lock().unwrap() = error.sqlite_error_code();
                            }
                        }
                    })();
                }
                Authorization::Allow
            }))
            .expect("register authorizer");
        }

        let snapshot = reader.checkout_config_snapshot(Some(host)).await.unwrap();

        // A successful racing commit is the premise: without it, old values
        // would say nothing about the reader retaining one consistent view.
        assert!(
            interposed.load(Ordering::SeqCst),
            "the authorizer interposition must have fired at the override SELECT"
        );
        assert!(
            commit_attempted.load(Ordering::SeqCst),
            "both UPDATEs must have succeeded and COMMIT been attempted"
        );
        let commit_error = *commit_error.lock().unwrap();
        assert_eq!(
            commit_error, None,
            "the racing write must succeed while the snapshot transaction remains open"
        );
        assert!(
            commit_landed.load(Ordering::SeqCst),
            "WAL must admit the racing commit while the snapshot transaction is open"
        );
        assert_eq!(
            snapshot.host_override.as_ref().and_then(|o| o.root.clone()),
            Some("/host-one".to_string()),
            "the override must come from the same snapshot as the revision"
        );
        assert_eq!(snapshot.revision, revision_before);

        // A new transaction sees the already committed change. The one-shot
        // authorizer stays registered but cannot manufacture another write.
        let after = reader.checkout_config_snapshot(Some(host)).await.unwrap();
        assert_eq!(
            after.host_override.as_ref().and_then(|o| o.root.clone()),
            Some("/host-two".to_string()),
            "the next snapshot sees the write that already committed"
        );
        assert_eq!(after.revision, revision_before + 1);
    }

    // ---- R1.5: the never-create, never-migrate opening mode ----------

    /// Rewind a current-schema database to the exact schema-26 shape.
    /// Later checkout configuration tables and `remembered_workspace_trust`
    /// did not exist in v26; remove them, restore the retired `archived`
    /// cache column, and remove repository-history provenance and environment
    /// launch storage before stamping the old version. Tests then exercise the
    /// real migrations instead of a current schema carrying an old label.
    async fn rewind_to_v26(path: &Path) {
        let store = HelmStore::open_fixture(path).await.expect("open to rewind");
        let conn = store.conn();
        tokio::task::spawn_blocking(move || {
            let conn = conn.lock();
            // Schema 36 dropped the profile tables a v26 file still holds.
            conn.execute_batch(crate::store::PROFILE_TABLES_V15)
                .unwrap();
            // Every table a later schema added goes, including schema 38's
            // `launch_templates`, schema 41's `session_notification_marks`,
            // schema 47's `ntfy_alerts`, schema 52's `session_pins`, schema
            // 54's `registry_namespace`, schema 70's `tensorlake_account`,
            // schema 71's `tensorlake_recipes`, schema 75's `credentials`,
            // schema 84's provider-neutral launch history and host preference,
            // schema 86's `session_mutes`, schema 87's session groups
            // (members first, since they reference the groups), and schema
            // 105's `session_blocked`.
            // A new table that is missing here fails the DDL comparison
            // below, not a migration.
            // Every later preference column also goes, including nullable
            // additions: an unset value still changes the historical shape.
            // This includes the session-confirmation choice added in schema 48:
            // the test compares the result with the frozen v26 DDL, which
            // has none of them.
            conn.execute_batch(
                "-- Schema 102 added global repository history.
                 DROP TABLE github_repository_replacement_admissions;
                 DROP TABLE github_repository_history;
                 -- Schema 100 added registered custom agents.
                 DROP TABLE custom_agents;
                 DROP TABLE checkout_config_host;
                 DROP TABLE checkout_config;
                 DROP TABLE launch_templates;
                 DROP TABLE session_notification_marks;
                 DROP TABLE ntfy_alerts;
                 DROP TABLE session_pins;
                 DROP TABLE registry_namespace;
                 DROP TABLE tensorlake_account;
                 DROP TABLE tensorlake_recipes;
                 DROP TABLE credentials;
                 DROP TABLE environment_launch_history;
                 DROP TABLE session_mutes;
                 DROP TABLE session_group_members;
                 DROP TABLE session_groups;
                 DROP TABLE session_blocked;
                 -- Remove later preference columns too so they get appended after schema 101's.
                 ALTER TABLE preferences DROP COLUMN idle_auto_suspend_minutes;
                 ALTER TABLE preferences DROP COLUMN voice_shortcut;
                 ALTER TABLE preferences DROP COLUMN voice_preamble;
                 ALTER TABLE preferences DROP COLUMN voice_input_device_uid;
                 ALTER TABLE preferences DROP COLUMN allow_claude_direct;
                 ALTER TABLE preferences DROP COLUMN grok_trust_hint_dismissed;
                 -- Schema 101 added the opt-out from network announcement checks.
                 ALTER TABLE preferences DROP COLUMN check_announcements;
                 -- Schema 95 added the remembered dismissals of the hook setup prompt and hint.
                 ALTER TABLE preferences DROP COLUMN grok_hook_hint_dismissed;
                 ALTER TABLE preferences DROP COLUMN antigravity_hook_hint_dismissed;
                 -- Schema 85 added the settings the old app kept per device.
                 ALTER TABLE preferences DROP COLUMN appearance;
                 ALTER TABLE preferences DROP COLUMN sidebar_width;
                 ALTER TABLE preferences DROP COLUMN host_rail_open;
                 ALTER TABLE preferences DROP COLUMN sound_waiting;
                 ALTER TABLE preferences DROP COLUMN sound_approval;
                 ALTER TABLE preferences DROP COLUMN sound_turn_finished;
                 -- A missing value still requires dropping the later sign-in sound column.
                 ALTER TABLE preferences DROP COLUMN sound_ssh_sign_in;
                 ALTER TABLE preferences DROP COLUMN antigravity_trust_hint_dismissed;
                 ALTER TABLE preferences DROP COLUMN last_whats_new_release;
                 ALTER TABLE preferences DROP COLUMN show_whats_new;
                 ALTER TABLE preferences DROP COLUMN terminal_text_size;
                 ALTER TABLE preferences DROP COLUMN last_container_host;
                 ALTER TABLE create_history_sessions DROP COLUMN github_repo;
                 ALTER TABLE session_cache ADD COLUMN archived INTEGER NOT NULL DEFAULT 0;
                 ALTER TABLE preferences DROP COLUMN remembered_workspace_trust;
                 ALTER TABLE preferences DROP COLUMN skip_host_remove_confirmation;
                 ALTER TABLE preferences DROP COLUMN skip_host_setup_confirmation;
                 ALTER TABLE preferences DROP COLUMN terminal_link_click;
                 ALTER TABLE preferences DROP COLUMN welcome_seen;
                 ALTER TABLE preferences DROP COLUMN claude_trust_hint_dismissed;
                 ALTER TABLE preferences DROP COLUMN tunnel_consent;
                 ALTER TABLE preferences DROP COLUMN name_session_on_quick_launch;
                 ALTER TABLE preferences DROP COLUMN codex_trust_hint_dismissed;
                 ALTER TABLE preferences DROP COLUMN muse_trust_hint_dismissed;
                 ALTER TABLE preferences DROP COLUMN pi_trust_hint_dismissed;
                 ALTER TABLE preferences DROP COLUMN color_terminal_frames;
                 ALTER TABLE preferences DROP COLUMN remembered_wrapper_prefixes;
                 ALTER TABLE preferences DROP COLUMN open_extensions;
                 ALTER TABLE preferences DROP COLUMN template_shortcuts;
                 ALTER TABLE preferences DROP COLUMN quick_launch_template;
                 ALTER TABLE preferences DROP COLUMN skip_session_confirmations;
                 ALTER TABLE preferences DROP COLUMN feedback_contact;
                 -- Schema 66 added the shared visit history, which v26 did not have.
                 ALTER TABLE preferences DROP COLUMN visit_history;
                 -- Schema 68 added automatic host updates, also absent from v26.
                 ALTER TABLE preferences DROP COLUMN auto_update_remote_hosts;
                 -- Schema 69 added the announcement queue and the creating build.
                 DROP TABLE announcements;
                 DROP TABLE helm_creation_build;
                 ALTER TABLE hosts DROP COLUMN icon;
                 ALTER TABLE hosts DROP COLUMN color;
                 ALTER TABLE hosts DROP COLUMN commands_without_asking;
                 ALTER TABLE hosts DROP COLUMN yolo_without_asking;
                 ALTER TABLE hosts DROP COLUMN links_without_asking;
                 ALTER TABLE hosts DROP COLUMN local_links_without_asking;
                 ALTER TABLE hosts DROP COLUMN managed_by;
                 ALTER TABLE hosts DROP COLUMN environment_suspend_cause;
                 -- Both CHECKs name the environment columns dropped below.
                 ALTER TABLE hosts DROP COLUMN tunnels_json;
                 ALTER TABLE hosts DROP COLUMN credentials_json;
                 ALTER TABLE hosts DROP COLUMN sign_in_needed;
                 ALTER TABLE hosts DROP COLUMN tailscale;
                 -- Schemas 97 and 98 added container place claims and each
                 -- container's recorded machine and account, newer than the seal.
                 ALTER TABLE hosts DROP COLUMN podman_place_uid;
                 ALTER TABLE hosts DROP COLUMN podman_place_machine_id;
                 DROP TABLE podman_place_claims;
                 -- Schema 89 added the remembered environment seal; newest first, so
                 -- the older environment columns below come off in the same order.
                 ALTER TABLE hosts DROP COLUMN environment_sealed_at;
                 -- Schema 83 added the container place index and coordinates.
                 -- Remove the index before its column, and the provider's
                 -- columns before the older environment ownership constraint.
                 DROP INDEX hosts_place_host;
                 ALTER TABLE hosts DROP COLUMN environment_provider;
                 ALTER TABLE hosts DROP COLUMN place_host;
                 ALTER TABLE hosts DROP COLUMN podman_container_id;
                 ALTER TABLE hosts DROP COLUMN podman_user;
                 ALTER TABLE hosts DROP COLUMN podman_home;
                 ALTER TABLE hosts DROP COLUMN podman_uid;
                 ALTER TABLE hosts DROP COLUMN podman_pending_create_at;
                 -- Schema 82's ownership check refers to the Tensorlake columns.
                 ALTER TABLE hosts DROP COLUMN session_owned;
                 -- Schema 72 added the Tensorlake host columns.
                 ALTER TABLE hosts DROP COLUMN tensorlake_sandbox;
                 ALTER TABLE hosts DROP COLUMN tensorlake_sandbox_id;
                 ALTER TABLE hosts DROP COLUMN tensorlake_recipe;
                 ALTER TABLE hosts DROP COLUMN tensorlake_resources;
                 ALTER TABLE hosts DROP COLUMN environment_suspended_at;
                 ALTER TABLE hosts DROP COLUMN tensorlake_pending_create_at;
                 ALTER TABLE hosts DROP COLUMN provisioning_warning_json;
                 ALTER TABLE hosts DROP COLUMN tensorlake_key_fingerprint;
                 -- Schema 77 added the Tensorlake credential-delivery record.
                 ALTER TABLE hosts DROP COLUMN tensorlake_credential_delivery;
                 -- Schema 79 added the prepared-snapshot installation facts.
                 ALTER TABLE hosts DROP COLUMN tensorlake_prepared_install_json;
                 -- Schema 80 added the own-host session grant.
                 ALTER TABLE hosts DROP COLUMN own_sessions_without_asking;
                 -- Schema 81 added the shared condition notices.
                 DROP TABLE notices;
                 -- Schema 62 added host entry UUIDs, which v26 did not have.
                 DROP INDEX hosts_entry_uuid;
                 ALTER TABLE hosts DROP COLUMN entry_uuid;
                 -- Viewer-state pairing keyed seen state by host entry; v26 keyed
                 -- it by the bare session id alone.
                 DROP TABLE session_seen;
                 CREATE TABLE session_seen (
                     session_id       TEXT NOT NULL PRIMARY KEY,
                     seen_activity_at INTEGER NOT NULL
                 ) STRICT;
                 -- Schema 65 dropped the one-owner-per-session-id cache index v26 had.
                 CREATE UNIQUE INDEX session_cache_one_owner ON session_cache (session_id);
                 PRAGMA user_version = 26;",
            )
            .unwrap();
            let version: i64 = conn
                .query_row("PRAGMA user_version", [], |row| row.get(0))
                .unwrap();
            assert_eq!(version, 26, "fixture premise: the file is at v26");
            let historical = rusqlite::Connection::open_in_memory().unwrap();
            historical
                .execute_batch(include_str!("../tests/fixtures/helm-v26.sql"))
                .unwrap();
            assert_eq!(
                historical_schema_objects(&conn),
                historical_schema_objects(&historical),
                "the populated downgrade fixture must match the frozen historical DDL",
            );
        })
        .await
        .unwrap();
    }

    /// Compare schema constraints rather than SQLite's preserved formatting.
    /// These DDL literals contain no comment delimiters inside quoted values;
    /// stripping comments and whitespace avoids ALTER TABLE's formatting noise
    /// without hiding columns, indexes, defaults or CHECK constraints.
    fn historical_schema_objects(conn: &rusqlite::Connection) -> Vec<(String, String)> {
        let mut stmt = conn.prepare(
            "SELECT name, COALESCE(sql, '') FROM sqlite_master WHERE name NOT LIKE 'sqlite_%' ORDER BY name",
        ).unwrap();
        stmt.query_map([], |row| {
            let sql: String = row.get(1)?;
            let normalized = sql
                .lines()
                .map(|line| line.split("--").next().unwrap_or_default())
                .flat_map(str::split_whitespace)
                .collect::<Vec<_>>()
                .join(" ")
                .replace(" ,", ",")
                .replace(" )", ")");
            Ok((row.get(0)?, normalized))
        })
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap()
    }

    /// Spec (R1.5): an OLDER-schema database is refused WITHOUT migrating —
    /// the error tells the operator to start or update the helm, the file
    /// is left byte-for-byte at v26 (version stamp and missing tables
    /// intact), and only the helm's own `open` migrates it.
    #[tokio::test]
    async fn checkout_open_existing_refuses_older_schema_without_migrating() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("helm.db");
        {
            let store = HelmStore::open(&path).await.expect("create current schema");
            store
                .set_checkout_root(None, "/pre-existing")
                .await
                .unwrap();
        }
        rewind_to_v26(&path).await;

        let error = HelmStore::open_existing_current_schema(&path)
            .await
            .expect_err("an older schema must be refused");
        let message = format!("{error:#}");
        assert!(
            message.contains("26") && message.contains("start (or update) the helm"),
            "the refusal must name the version and the remedy: {message}"
        );
        {
            // The refusal must not have migrated behind the error: the file
            // is still stamped v26 with no config tables, and the pre-existing
            // global value the config tables would have lost is irrelevant —
            // the rewind already discarded it, which is exactly what a real
            // v26 database looks like.
            let conn = rusqlite::Connection::open(&path).expect("reopen raw");
            let version: i64 = conn
                .query_row("PRAGMA user_version", [], |row| row.get(0))
                .unwrap();
            assert_eq!(version, 26);
            let tables: i64 = conn
                .query_row(
                    "SELECT count(*) FROM sqlite_master WHERE name LIKE 'checkout_config%'",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(tables, 0, "no config table may appear before a migration");
        }

        let store = HelmStore::open(&path)
            .await
            .expect("the helm's own open migrates");
        assert_eq!(
            store.checkout_config_snapshot(None).await.unwrap().revision,
            0,
            "a migrated v26 database starts with fresh, unset config"
        );
    }

    /// Spec (R1.5): with no database present, the existing-only open fails
    /// and the file still does not exist afterwards — the CREATE flag is
    /// omitted at the sqlite level, so no code path can mint a helm.db (or
    /// a state directory) behind a config command's back.
    #[tokio::test]
    async fn checkout_open_existing_never_creates_the_database() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("helm.db");
        let error = HelmStore::open_existing_current_schema(&path)
            .await
            .expect_err("an absent database must be refused");
        assert!(
            format!("{error:#}").contains("start (or update) the helm"),
            "the refusal must point at the remedy: {error:#}"
        );
        assert!(!path.exists(), "no database may be created");
        let error = HelmStore::open_existing_current_schema_read_only(&path)
            .await
            .expect_err("the read-only variant refuses too");
        assert!(!path.exists(), "still nothing created");
        let _ = error;
    }

    /// Spec (R1.5): a CURRENT-schema database opens in both modes and the
    /// read-only connection serves the same resolved values — while being
    /// a connection that could not write even if a future caller tried.
    #[tokio::test]
    async fn checkout_open_existing_read_only_serves_resolution() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("helm.db");
        let host = {
            let store = HelmStore::open(&path).await.expect("create");
            store.set_checkout_root(None, "/root").await.unwrap();
            let host = ssh_host(&store, "readonly.example").await;
            store.set_checkout_post_clone(Some(host), "").await.unwrap();
            host
        };
        let store = HelmStore::open_existing_current_schema_read_only(&path)
            .await
            .expect("read-only open at the current schema");
        let resolved = store.resolve_checkout_config(Some(host)).await.unwrap();
        assert_eq!(resolved.root.as_deref(), Some("/root"));
        assert_eq!(resolved.post_clone, None, "the empty override disables");

        // A write attempt through the read-only connection must fail
        // rather than silently succeed.
        let error = store
            .set_checkout_root(None, "/should-fail")
            .await
            .expect_err("a read-only connection cannot write");
        assert!(
            format!("{error:#}")
                .to_lowercase()
                .contains("readonly database"),
            "the failure should be sqlite's own read-only refusal: {error:#}"
        );
    }

    /// Spec: upgrading v26 creates the config tables while preserving
    /// populated historical cache and create-history content, including its
    /// ordering and bounded eviction state; the upgraded helm still starts
    /// checkout configuration unset at revision 0, like a fresh database.
    #[tokio::test]
    async fn checkout_migration_from_26_recreates_the_config_tables() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("helm.db");
        let store = HelmStore::open(&path).await.expect("create current schema");
        let host = ssh_host(&store, "migration.example").await;
        let identity = "migration-identity";
        {
            let conn = store.conn();
            let conn = conn.lock();
            conn.execute(
                "UPDATE hosts SET host_identity = ?2 WHERE id = ?1",
                rusqlite::params![host, identity],
            )
            .unwrap();
        }
        let cached = migration_session("cached-migration", 1_700_000_042);
        store
            .replace_host_sessions(
                host,
                identity,
                (vec![cached.clone()])
                    .into_iter()
                    .map(|info| crate::store::CachedRow::new(host, info).unwrap())
                    .collect(),
                false,
            )
            .await
            .unwrap();
        for sequence in 1..=100 {
            let mut entry =
                migration_session(&format!("history-{sequence}"), 1_700_000_000 + sequence);
            entry.creation_seq = Some(sequence as u64);
            entry.launch = crate::launches::test_agent_launch(farhelm_proto::LaunchSelection {
                custom_agent: None,
                guarded_reviewer: None,
                permission_flags: None,
                harness: farhelm_proto::LaunchHarness::Codex,
                model: Some(format!("model-{sequence}")),
                effort: None,
                permissions: None,
                wrapper_prefix: None,
                container: None,
                workspace_trust: None,
            });
            store
                .record_create_history(host, identity, &entry)
                .await
                .unwrap();
        }
        let history_entry = SessionInfo {
            title: "history title".into(),
            creation_seq: Some(9_999),
            launch: crate::launches::test_agent_launch(farhelm_proto::LaunchSelection {
                custom_agent: None,
                guarded_reviewer: None,
                permission_flags: None,
                harness: farhelm_proto::LaunchHarness::Codex,
                model: Some("gpt-6-astra".into()),
                effort: Some(farhelm_proto::LaunchEffort::High.into()),
                permissions: Some(farhelm_proto::LaunchPermission::Approve),
                wrapper_prefix: None,
                container: None,
                workspace_trust: None,
            }),
            ..migration_session("history-retained", 1_700_000_100)
        };
        store
            .record_create_history(host, identity, &history_entry)
            .await
            .unwrap();
        {
            // v26 predates these two additive wire fields. Keep the cached
            // JSON at that historical shape while retaining every field v26
            // did persist, then prove the decoded content remains identical.
            let conn = store.conn();
            let conn = conn.lock();
            conn.execute(
                "UPDATE session_cache
                 SET info_json = json_remove(info_json, '$.github_repo', '$.working_copy')
                 WHERE session_id = ?1",
                ["cached-migration"],
            )
            .unwrap();
            let json: String = conn
                .query_row(
                    "SELECT info_json FROM session_cache WHERE session_id = 'cached-migration'",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            assert!(!json.contains("github_repo"));
            assert!(!json.contains("working_copy"));
        }
        let cached_before = store.cached_sessions(host).await.unwrap();
        let launches_before = store.launch_history(host, identity).await.unwrap();
        let folders_before = store.folder_history(host, identity).await.unwrap();
        assert_eq!(cached_before, vec![cached]);
        assert_eq!(launches_before.len(), 100);
        assert_eq!(folders_before.len(), 100);
        assert_eq!(launches_before[0].cwd, "/srv/history-retained");
        assert!(
            !launches_before
                .iter()
                .any(|entry| entry.cwd == "/srv/history-1"),
            "the oldest entry must establish the bounded eviction premise"
        );

        drop(store);
        rewind_to_v26(&path).await;
        let raw = rusqlite::Connection::open(&path).unwrap();
        let version: i64 = raw
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, 26, "fixture premise: exact v26 version");
        let additive_tables: i64 = raw
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE name IN ('checkout_config', 'checkout_config_host')",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(
            additive_tables, 0,
            "neither checkout configuration table existed in v26"
        );
        drop(raw);

        let store = HelmStore::open(&path)
            .await
            .expect("migrate to current schema");
        assert_eq!(store.cached_sessions(host).await.unwrap(), cached_before);
        assert_eq!(
            store.launch_history(host, identity).await.unwrap(),
            launches_before
        );
        assert_eq!(
            store.folder_history(host, identity).await.unwrap(),
            folders_before
        );
        let snapshot = store.checkout_config_snapshot(None).await.unwrap();
        assert_eq!(snapshot.global_root, None);
        assert_eq!(snapshot.global_post_clone, None);
        assert_eq!(snapshot.revision, 0);
        // The migrated tables are usable, not just present.
        store
            .set_checkout_root(None, "/post-migration")
            .await
            .unwrap();
        assert_eq!(
            store.resolve_checkout_config(None).await.unwrap().root,
            Some("/post-migration".to_string())
        );
    }

    /// A newer schema is refused by both checkout-config actions while the
    /// production command preserves the database bytes and mode independently.
    #[tokio::test]
    async fn checkout_config_refuses_newer_schema_for_show_and_mutation() {
        let dir = tempfile::tempdir().unwrap();
        let state_dir = dir.path().join("state");
        std::fs::create_dir(&state_dir).unwrap();
        let path = state_dir.join("helm.db");
        let store = HelmStore::open(&path).await.unwrap();
        drop(store);
        let conn = rusqlite::Connection::open(&path).unwrap();
        let current_version: i64 = conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        let newer_version = current_version + 1;
        assert!(newer_version > current_version);
        conn.pragma_update(None, "user_version", newer_version)
            .unwrap();
        drop(conn);
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o640)).unwrap();
        let before = std::fs::read(&path).unwrap();
        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o640);

        let show = checkout_config_cli(Some(state_dir.clone()), None, CheckoutConfigAction::Show)
            .await
            .expect_err("show must refuse a newer schema");
        assert!(format!("{show:#}").contains(&format!("schema version {newer_version}")));
        assert_eq!(std::fs::read(&path).unwrap(), before);
        assert_eq!(
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            mode
        );

        let mutation = checkout_config_cli(
            Some(state_dir),
            None,
            CheckoutConfigAction::SetRoot {
                path: "/refused".into(),
            },
        )
        .await
        .expect_err("mutation must refuse a newer schema");
        assert!(format!("{mutation:#}").contains(&format!("schema version {newer_version}")));
        assert_eq!(std::fs::read(&path).unwrap(), before);
        assert_eq!(
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            mode
        );
    }

    // ---- The CLI-facing command layer (in-process) --------------------

    /// Spec: the CLI layer refuses an absent helm.db with the
    /// start-or-update remedy (creating nothing), and `show` renders the
    /// stored values, the effective inheritance, and the revision for both
    /// scopes. A host scope names the host beside its id, and an id that is
    /// not registered is refused with every registered host's id and name
    /// (R-BBSA6). The name is the alias once there is one, and a direction
    /// override in it is spelled out.
    ///
    /// Why the names: the app shows hosts by name, so a number alone leaves
    /// the operator to guess which machine it means.
    #[tokio::test]
    async fn checkout_cli_reports_absent_database_and_renders_show() {
        let dir = tempfile::tempdir().expect("tempdir");
        let state_dir = dir.path().join("state");
        let error = checkout_config_cli(Some(state_dir.clone()), None, CheckoutConfigAction::Show)
            .await
            .expect_err("an absent database must be refused");
        assert!(
            format!("{error:#}").contains("start (or update) the helm"),
            "{error:#}"
        );
        assert!(
            !state_dir.exists(),
            "the state dir must not be created either"
        );

        let state_dir = dir.path().join("populated");
        std::fs::create_dir(&state_dir).unwrap();
        {
            let store = HelmStore::open(&state_dir.join("helm.db"))
                .await
                .expect("fixture db");
            store.set_checkout_root(None, "/global/root").await.unwrap();
            let host = ssh_host(&store, "render.example").await;
            store.set_checkout_post_clone(Some(host), "").await.unwrap();

            let global =
                checkout_config_cli(Some(state_dir.clone()), None, CheckoutConfigAction::Show)
                    .await
                    .unwrap();
            // Both writes above (global root, host disable) bumped the
            // revision, so BOTH views report revision 2 here.
            assert_eq!(
                global,
                "scope: global\ndefault checkout folder: /global/root\npost-clone command: unset\nrevision: 2\n"
            );
            let host_view = checkout_config_cli(
                Some(state_dir.clone()),
                Some(host),
                CheckoutConfigAction::Show,
            )
            .await
            .unwrap();
            assert_eq!(
                host_view,
                format!(
                    "scope: host {host} (render.example)\ncheckout folder: /global/root (inherited from global)\n\
                     post-clone command: disabled by host override\nrevision: 2\n"
                )
            );

            let local = store
                .list_hosts()
                .await
                .unwrap()
                .into_iter()
                .find(|row| row.id != host)
                .expect("premise: the helm's own machine is registered too")
                .id;
            store
                .update_alias(host, Some("build\u{202e}er"))
                .await
                .expect("an alias may hold a direction override");
            let missing = host + local;
            let refusal = checkout_config_cli(
                Some(state_dir.clone()),
                Some(missing),
                CheckoutConfigAction::Show,
            )
            .await
            .expect_err("an unregistered id must be refused");
            assert_eq!(
                refusal.to_string(),
                format!(
                    "no host with id {missing} is registered in this helm. \
                     Registered hosts: {local} (this machine), {host} (build<U+202E>er)"
                )
            );
        }
    }

    /// The confirmation is all the operator sees after turning the hook off, and an empty command means different things
    /// by scope: for a host, disabled there (R-QCSJ1); globally, disabled for the hosts that inherit (R-TA02J).
    /// Specified: an empty command with a host says the hook is disabled for this host; without one it says the hook is
    /// disabled for hosts without their own command, and never "this host"; a non-empty command is echoed in either
    /// scope.
    #[tokio::test]
    async fn checkout_cli_says_which_hosts_an_empty_post_clone_command_covers() {
        let dir = tempfile::tempdir().expect("tempdir");
        let store = HelmStore::open(&dir.path().join("helm.db"))
            .await
            .expect("fixture db");
        let host = ssh_host(&store, "render.example").await;
        for (scope, command, expected) in [
            (
                Some(host),
                "",
                format!(
                    "host {host} (render.example): set post-clone command to empty (disabled for this host)\n"
                ),
            ),
            (
                None,
                "",
                "global: set post-clone command to empty (disabled for hosts without their own command)\n"
                    .to_owned(),
            ),
            (
                None,
                "make setup",
                "global: set post-clone command: make setup\n".to_owned(),
            ),
            (
                Some(host),
                "make setup",
                format!("host {host} (render.example): set post-clone command: make setup\n"),
            ),
        ] {
            let printed = checkout_config_cli(
                Some(dir.path().to_owned()),
                scope,
                CheckoutConfigAction::SetPostClone {
                    command: command.to_owned(),
                },
            )
            .await
            .expect("the write succeeds");
            assert!(
                printed.starts_with(&expected),
                "{scope:?} {command:?}: {printed}"
            );
        }
    }
}
