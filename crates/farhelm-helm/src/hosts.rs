//! `/api/hosts` — the host registry as a REST surface (PLAN_M6.md item 5).
//!
//! Everything the UI's hosts panel needs and nothing it does not: the
//! registry's own facts, each host's live connection state with the
//! evidence that makes it actionable (both versions on skew, both
//! identities on a mismatch, the twin on a duplicate), and the six
//! mutations host management (`CONTRACT/hosts-connection.md`) consists of — add, retarget,
//! remove, adopt, retry, alias.
//!
//! ## Two reads, joined
//!
//! A host's facts come from two places that are authoritative about
//! different things, and this module joins them rather than picking one.
//! [`crate::manager::ConnectionManager::snapshots`] is authority for the
//! live state AND for the destination shown beside it — those two are
//! published together under one lock precisely so a freshly retargeted host
//! can never be drawn with the old connection's state. helm.db is authority
//! for what a connection cannot know: the recorded identity (which first
//! contact writes without any actor being reconciled) and the
//! `remote_farhelm`/`remote_state_dir` fields the user set at registration.
//! Reading identity from the snapshot instead would show `NULL` for every
//! host until the next reconcile, which is most of them, most of the time.
//!
//! ## Add always registers
//!
//! `POST /api/hosts` writes the row whether or not anything answers at that
//! destination, and lets the connection state say what was found. That is
//! what makes the registry meaningful for a host that is simply switched
//! off at the moment it is added — and what makes `--ensure-hosts`
//! (`crate::ensure`) a floor rather than a probe.

use crate::environment::{Cleared, EnvironmentStatus, ForgottenByUser, OnUnconfirmed};
use crate::manager::{HostState, RefreshHealth, UnreachableCause};
use crate::store::{HostId, HostKind, HostRow, HostStoreError, KnownManager};
use crate::tensorlake::hosts::DeletionUnconfirmed;
use crate::{AppState, http_error};
use anyhow::Context as _;
use axum::extract::{Path as AxPath, State};
use axum::response::IntoResponse;
use farhelm_proto::EnvironmentRunningState;
use serde::Deserialize;
use std::sync::Arc;

/// A connection proves the machine runs even if the provider couldn't answer.
/// A failed dial proves nothing about compute. In particular, version skew and
/// an unanswered status check can each leave the host disconnected.
///
/// Lifecycle and deletion can invalidate the previous observation. Keep
/// counting that resource until we have confirmation or forget the row.
fn running_state(
    state: &HostState,
    observation: Option<&EnvironmentStatus>,
    create_or_install_recorded: bool,
) -> EnvironmentRunningState {
    use EnvironmentRunningState::{NotRunning, Running, Uncertain};
    match state {
        HostState::Connected { .. } => Running,
        _ if !create_or_install_recorded && observation.is_none() => NotRunning,
        HostState::EnvironmentChanging { .. } | HostState::Deleting { .. } => Uncertain,
        // A re-probe can keep showing Suspended or Stopped while dialing.
        // Only the latest observation can tell us whether that still holds.
        _ => match observation {
            Some(EnvironmentStatus::Running) => Running,
            Some(
                EnvironmentStatus::Suspended { .. }
                | EnvironmentStatus::Stopped
                | EnvironmentStatus::Missing(_)
                | EnvironmentStatus::NotFound(_),
            ) => NotRunning,
            Some(
                EnvironmentStatus::Changing(_)
                | EnvironmentStatus::Suspending
                | EnvironmentStatus::Unknown(_),
            )
            | None => Uncertain,
        },
    }
}

pub(crate) use farhelm_proto::ui_channel::{HostStateView, HostView, RefreshView};

impl From<&RefreshHealth> for RefreshView {
    fn from(health: &RefreshHealth) -> RefreshView {
        match health {
            RefreshHealth::Pending => RefreshView::Pending,
            RefreshHealth::Ok { sessions } => RefreshView::Ok {
                sessions: *sessions,
            },
            RefreshHealth::Failed { error } => RefreshView::Failed {
                error: error.clone(),
            },
        }
    }
}

impl From<&HostState> for HostStateView {
    fn from(state: &HostState) -> HostStateView {
        match state {
            HostState::Connecting {
                attempt,
                stage,
                last_error,
            } => HostStateView::Connecting {
                attempt: *attempt,
                stage: *stage,
                last_error: last_error.clone(),
            },
            HostState::Unreachable { cause, last_error } => HostStateView::Unreachable {
                cause: match cause {
                    UnreachableCause::LocalSupervisorNotRunning => {
                        farhelm_proto::http::LOCAL_SUPERVISOR_NOT_RUNNING
                    }
                    UnreachableCause::RemoteSupervisorStopped => {
                        farhelm_proto::http::REMOTE_SUPERVISOR_STOPPED
                    }
                    // Not shared through proto: the UI never branches on this
                    // label, only on the ones above (see `farhelm_proto::http`).
                    UnreachableCause::TransportFailure => "transport-failure",
                }
                .to_string(),
                last_error: last_error.clone(),
            },
            HostState::Connected {
                identity,
                build_version,
                last_refresh,
            } => {
                let (old_version, newer_version) =
                    version_flags(build_version, farhelm_proto::BUILD_VERSION);
                HostStateView::Connected {
                    identity: identity.clone(),
                    old_version,
                    newer_version,
                    build_version: build_version.clone(),
                    refresh: last_refresh.into(),
                }
            }
            HostState::VersionSkew {
                peer_protocol,
                peer_build,
                our_protocol,
                our_build,
                remediation,
                known_manager,
                // Only automatic updates read it.
                identity_unexpected: _,
            } => HostStateView::VersionSkew {
                peer_protocol: *peer_protocol,
                peer_build: peer_build.clone(),
                our_protocol: *our_protocol,
                our_build: our_build.clone(),
                remediation: remediation.clone(),
                other_manager: known_manager
                    .as_ref()
                    .and_then(KnownManager::other)
                    .map(str::to_owned),
            },
            HostState::IdentityMismatch { recorded, reported } => HostStateView::IdentityMismatch {
                recorded: recorded.clone(),
                reported: reported.clone(),
            },
            HostState::SignInNeeded => HostStateView::SignInNeeded,
            HostState::OwnedElsewhere {
                host_identity,
                owner,
                suspending_observed_at,
            } => HostStateView::OwnedElsewhere {
                host_identity: host_identity.clone(),
                owner: owner.clone(),
                suspending_observed_at: *suspending_observed_at,
            },
            HostState::IdentityUnverified { recorded } => HostStateView::IdentityUnverified {
                recorded: recorded.clone(),
            },
            HostState::Duplicate { twin, identity } => HostStateView::Duplicate {
                twin: *twin,
                identity: identity.clone(),
            },
            HostState::EnvironmentChanging {
                starting,
                direction,
                requested_at,
                observed_at,
            } => HostStateView::EnvironmentChanging {
                starting: *starting,
                direction: *direction,
                requested_at: *requested_at,
                observed_at: *observed_at,
            },
            HostState::Suspended {
                observed_at,
                suspension,
                resume_failed,
            } => HostStateView::Suspended {
                observed_at: *observed_at,
                suspended_by_farhelm_at: suspension.map(|saved| saved.at),
                suspend_cause: suspension.map(|saved| saved.cause).unwrap_or_default(),
                resume_failed: resume_failed.clone(),
            },
            HostState::Stopped { start_failed } => HostStateView::Stopped {
                start_failed: start_failed.clone(),
            },
            HostState::Retired { reason } => HostStateView::Retired {
                reason: reason.clone(),
            },
            HostState::Deleting { failure } => HostStateView::Deleting {
                failure: failure.clone(),
            },
        }
    }
}

/// A connected peer's `(old_version, newer_version)` against build `ours`:
/// the two advisory flags the host view carries. Takes `ours` rather than
/// reading the compiled stamp so a test can check the wiring against a
/// release build; every test binary is a development build, for which
/// `newer_version` is always false.
fn version_flags(peer: &str, ours: &str) -> (bool, bool) {
    (build_is_older(peer, ours), build_is_newer(peer, ours))
}

/// Return whether build `peer` sorts strictly before build `ours` by SemVer
/// precedence.
///
/// Build metadata does not affect the ordering, while prerelease identifiers
/// do, so `1.0.0-rc.2` is older than `1.0.0`. Any unparsable value on either
/// side leaves the age unknown and therefore returns `false`; the connected
/// phase remains usable in that case.
///
/// Kept separate from the compiled build stamp so the ordering can be
/// tested against
/// fixed hypothetical versions. A test that compared literals with the real
/// build stamp broke on every release bump that crossed one of its literals.
pub(crate) fn build_is_older(peer: &str, ours: &str) -> bool {
    release_order(peer, ours) == Some(std::cmp::Ordering::Less)
}

/// SemVer precedence of `peer` against `ours`, `None` when either does not
/// parse. Precedence rather than `Ord`: the `semver` crate's `Ord` also
/// orders build metadata, which SemVer says carries no precedence, so
/// `1.0.0+a` and `1.0.0` are the same release here.
fn release_order(peer: &str, ours: &str) -> Option<std::cmp::Ordering> {
    let peer = semver::Version::parse(peer).ok()?;
    let ours = semver::Version::parse(ours).ok()?;
    Some(peer.cmp_precedence(&ours))
}

/// Return whether build `peer` sorts strictly AFTER build `ours` by SemVer
/// precedence: the mirror of [`build_is_older`], with the same rules for
/// prerelease, build metadata and an unparsable side (unknown, `false`).
///
/// One more case reads as unknown here: `ours` being a development build
/// ([`is_development_build`]). It sorts below every release, so taken
/// literally every released host would be "too new" for a development helm
/// and the helm would refuse Setup and Update on stopped hosts. A development
/// build has no place in the release order to compare from.
///
/// Setup and Update use this to avoid a downgrade that could leave
/// the host unreachable (R-V0PFN, R-K25S1). The desktop app also uses
/// it to compare a released or installed version with the one running.
pub fn build_is_newer(peer: &str, ours: &str) -> bool {
    !is_development_build(ours) && release_order(peer, ours) == Some(std::cmp::Ordering::Greater)
}

// The desktop app's wording and the helm's release decisions share one predicate.
// Re-export it here to preserve the helm's existing public API for native users.
pub use farhelm_proto::is_development_build;

/// Join the manager's live snapshots with helm.db's registry rows into the
/// list `GET /api/hosts` answers with — see the module docs for why the
/// join exists at all.
///
/// Driven by the SNAPSHOTS, not by the registry read: the snapshot set is
/// the set of hosts that have an actor, which is what every other surface
/// (routing, the merged list) also means by "a host". A registry row with
/// no actor yet is one reconcile away and would otherwise appear with no
/// state to show.
///
/// `pub(crate)` for the agent relay (`crate::agent_requests`), which
/// answers an agent's `hosts` verb from this exact listing rather than a
/// second one of its own — the point of routing an agent's questions
/// through the helm is that the agent and the user see one fleet, and two
/// assemblies would eventually disagree. Only the GUI can receive this
/// view whole. The relay's projection omits private connection failures
/// (R-H3RQE).
/// This takes `&AppState` and no axum
/// extractor, so there is nothing to unwrap for a non-HTTP caller.
pub(crate) async fn host_views(state: &AppState) -> anyhow::Result<Vec<HostView>> {
    // Keep the full list for the container check. A holder need not
    // have an actor yet or even be able to host containers itself.
    let hosts = state.store.list_hosts().await?;
    let rows: std::collections::HashMap<HostId, &HostRow> =
        hosts.iter().map(|row| (row.id, row)).collect();
    let credentials = state.store.host_credentials().await?;
    let outbound_tunnels = state.store.host_tunnels().await?;
    let mut provisioning_warnings = state.store.provisioning_warnings().await?;
    Ok(state
        .manager
        .snapshots()
        .into_iter()
        .map(|snapshot| {
            let registry = rows.get(&snapshot.id).copied();
            HostView {
                id: snapshot.id,
                entry_uuid: snapshot.entry_uuid.clone(),
                kind: match snapshot.kind {
                    HostKind::Local => "local",
                    HostKind::Ssh => "ssh",
                    HostKind::Tensorlake => "tensorlake",
                    HostKind::Podman => "podman",
                }
                .to_string(),
                tailscale: registry.is_some_and(|row| row.tailscale),
                is_session_owned: snapshot.is_session_owned,
                environment: registry.and_then(|row| {
                    let handle = row.environment_binding()?.handle;
                    // Older installations can lack both create records (R-SQ526).
                    // Both paths are recorded only once a machine ran, so they
                    // are evidence of one even when a status check goes
                    // unanswered. They confer no authority to delete it.
                    // `setup_unfinished` below has to match the condition on
                    // which the actor refuses to dial and provisioning refuses
                    // Update, or Hosts would offer what the helm then refuses.
                    let installed = row.remote_farhelm.is_some() && row.remote_state_dir.is_some();
                    let target = handle.launch_target();
                    let place_name = target
                        .place()
                        .host()
                        .and_then(|id| rows.get(&id).copied())
                        .map(HostRow::display_name);
                    Some(farhelm_proto::EnvironmentHostView {
                        name: handle.name().to_owned(),
                        place_name,
                        target,
                        size: handle.allocated_size(),
                        confirmed_missing: snapshot.entry_uuid == row.entry_uuid
                            && snapshot
                                .missing_resource
                                .as_deref()
                                .is_some_and(|checked| checked.same_creation(&handle)),
                        running_state: running_state(
                            &snapshot.state,
                            snapshot.environment_status.as_ref(),
                            handle.has_created_or_pending_resource() || installed,
                        ),
                        tunnels: if snapshot.state.is_connected() {
                            snapshot.kind.environment_tunnels(state, snapshot.id)
                        } else {
                            None
                        },
                        setup_unfinished: !installed,
                    })
                }),
                // Only a host that can hold containers has a check to show, and
                // every such host has one: `view` fails only for an SSH row with
                // no destination, which the store's schema refuses. `.ok()` is a
                // backstop so such a row could not fail the whole list; Settings
                // → Containers lists exactly the hosts that carry a check.
                container_check: registry
                    .filter(|row| row.kind.can_host_environments())
                    .and_then(|row| state.podman_places.view(row, &hosts).ok())
                    .map(|view| view.container_check()),
                name: snapshot.display_name(),
                destination: snapshot.destination.clone(),
                alias: snapshot.alias.clone(),
                identity: registry.and_then(|row| row.host_identity.clone()),
                remote_farhelm: registry.and_then(|row| row.remote_farhelm.clone()),
                remote_state_dir: registry.and_then(|row| row.remote_state_dir.clone()),
                yolo_without_asking: registry.is_some_and(|row| row.yolo_without_asking),
                commands_without_asking: registry.is_some_and(|row| row.commands_without_asking),
                own_sessions_without_asking: registry
                    .is_some_and(|row| row.own_sessions_without_asking),
                links_without_asking: registry.is_some_and(|row| row.links_without_asking),
                local_links_without_asking: registry
                    .is_some_and(|row| row.local_links_without_asking),
                icon: registry.map(|row| row.icon).unwrap_or_default(),
                color: registry.map(|row| row.color).unwrap_or_default(),
                state: HostStateView::from(&snapshot.state),
                connection_failure: snapshot.connection_failure,
                retry_probe: snapshot.retry_probe,
                incarnation: snapshot.incarnation,
                trash_epoch: state.trash_requests.epoch(snapshot.id),
                wake_outcome: state.manager.wake_outcome(snapshot.id),
                removal_outcome: snapshot.removal_outcome,
                // An empty list is editable. Absence leaves the decision with
                // the recipe, or with no one for the local host.
                outbound_tunnels: snapshot.kind.has_own_tunnels().then(|| {
                    outbound_tunnels
                        .get(&snapshot.id)
                        .cloned()
                        .unwrap_or_default()
                }),
                tunnels: if snapshot.kind.has_own_tunnels() && snapshot.state.is_connected() {
                    state.manager.host_tunnel_view(snapshot.id)
                } else {
                    None
                },
                // Every host with choices of its own shows them, an
                // unconfigured one as all `None`, so a client can tell "this
                // host selects nothing" from "this host has no such setting".
                credentials: snapshot.kind.has_own_credentials().then(|| {
                    credentials
                        .get(&snapshot.id)
                        .map(crate::credentials::StoredHostCredentials::view)
                        .unwrap_or_default()
                }),
                // Any host Farhelm delivers credentials to: an ordinary SSH
                // host's own choices or an environment's recipe. This can
                // fail during setup, before a connection exists.
                credential_warning: state
                    .provisioning
                    .credential_delivery()
                    .warning(snapshot.id),
                provisioning_warning: provisioning_warnings.remove(&snapshot.id),
            }
        })
        .collect())
}

/// One host's view by id, or a 404-shaped error — the reply every mutation
/// that returns a host renders through, so add and retarget answer in
/// exactly the shape a list row has.
async fn host_view(state: &AppState, host: HostId) -> anyhow::Result<HostView> {
    host_views(state)
        .await?
        .into_iter()
        .find(|view| view.id == host)
        .ok_or_else(|| anyhow::Error::new(HostStoreError::HostNotFound(host)))
}

/// `GET /api/hosts` — every registered host with its live connection state.
///
/// The whole registry every time, never paginated: R-8E8QE's promise is
/// that per-host connection state is ALWAYS visible, and a fleet whose host
/// count needed paging is not a fleet a person is managing by hand.
pub(crate) async fn list_hosts(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    match host_views(&state).await {
        Ok(hosts) => axum::Json(serde_json::json!({ "hosts": hosts })).into_response(),
        Err(e) => http_error(e),
    }
}

/// The body of `POST /api/hosts` and `POST /api/hosts/{id}/destination`.
///
/// `ssh` rather than `destination` deliberately: this is byte-for-byte the
/// entry shape `--ensure-hosts` files carry (`crate::ensure`), and the two
/// paths registering hosts by two different spellings of the same field
/// would be a needless second vocabulary for one concept.
///
/// `deny_unknown_fields` for the same reason the ensure file's entries have
/// it: every field here decides how a host is REACHED, so a typo that is
/// silently ignored produces a registry row that dials the wrong thing (or
/// the right thing the wrong way) and reports success. The two paths
/// register hosts from the same shape and now refuse the same mistakes.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct HostSpec {
    pub(crate) ssh: String,
    #[serde(default)]
    pub(crate) tailscale: bool,
    #[serde(default)]
    pub(crate) remote_farhelm: Option<String>,
    #[serde(default)]
    pub(crate) remote_state_dir: Option<String>,
}

/// Retargeting only writes the address. Older clients can still send back
/// the install fields. The Tailscale policy has its own explicit verb.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DestinationSpec {
    ssh: String,
    #[serde(default, rename = "remote_farhelm")]
    _remote_farhelm: Option<String>,
    #[serde(default, rename = "remote_state_dir")]
    _remote_state_dir: Option<String>,
}

/// The replacement SSH policy is required, including when switching it off.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TailscaleSpec {
    tailscale: bool,
}

/// The body of `POST /api/hosts/{id}/yolo-without-asking`: the new setting, required.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct YoloWithoutAskingSpec {
    pub(crate) yolo_without_asking: bool,
}

/// The stored warning can change while Hosts is open. Compare it under
/// the store's write lock so dismissal needn't wait out an entire Update.
/// The router owns both the write and its announcement.
pub(crate) async fn dismiss_warning(
    State(state): State<Arc<AppState>>,
    AxPath(host): AxPath<HostId>,
    axum::Json(request): axum::Json<farhelm_proto::provisioning::DismissHostWarning>,
) -> impl IntoResponse {
    use axum::http::StatusCode;
    match state
        .store
        .dismiss_provisioning_warning(host, request.warnings)
        .await
    {
        Ok(true) => {
            state.manager.events().bump();
            StatusCode::NO_CONTENT.into_response()
        }
        Ok(false) => {
            tracing::warn!(host, "refused dismissal of a stale host warning");
            (
                StatusCode::CONFLICT,
                "The warning changed or was already cleared. Check the host's current status.",
            )
                .into_response()
        }
        Err(error) => {
            tracing::error!(host, %error, "could not dismiss host warning");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Farhelm couldn't save the dismissal. Check that this computer has free disk space and try again.",
            ).into_response()
        }
    }
}

/// `POST /api/hosts/{id}/yolo-without-asking` — set whether a host asks before YOLO
/// launches, answering with the updated host view.
///
/// Any host, the local one included: the setting belongs to the machine, not
/// how it is registered. Serialized with the host's cache writes through the
/// host write lock, but deliberately not with provisioning: unlike an alias,
/// retarget or removal, it does not take the host's provisioning lock, since
/// no provisioning plan reads this flag and a checkbox should not wait out a
/// minutes-long install or update. The run's own registry writes touch other
/// columns, so neither loses the other's write. No registry reconcile
/// follows, because the connection actors do not read this flag; a change
/// bumps the event feed directly instead, so the UI channel re-reads the
/// host list and pushes the change to the window.
pub(crate) async fn set_yolo_without_asking(
    State(state): State<Arc<AppState>>,
    AxPath(host): AxPath<HostId>,
    axum::Json(spec): axum::Json<YoloWithoutAskingSpec>,
) -> impl IntoResponse {
    // Save, then announce: the HTTP router owns both steps. Dropping the
    // operation between them would leave the setting saved but the window
    // showing the old one, and nothing later re-announces it (the registry
    // reconcile does not compare this flag).
    let serialized = state.manager.host_write_lock(host).await;
    let changed = match state
        .store
        .set_yolo_without_asking(host, spec.yolo_without_asking)
        .await
    {
        Ok(changed) => changed,
        Err(error) => return http_error(error),
    };
    // The UI channel learns of the change through the event feed, exactly as
    // for an alias change; an unchanged write announces nothing.
    if changed {
        state.manager.events().bump();
    }
    drop(serialized);
    tracing::info!(
        host,
        yolo_without_asking = spec.yolo_without_asking,
        "host yolo-without-asking setting changed"
    );
    match host_view(&state, host).await {
        Ok(view) => axum::Json(view).into_response(),
        Err(error) => http_error(error),
    }
}

/// Both identity words are required and validated by the shared vocabulary.
/// Extra fields are refused so a misspelled setting cannot be silently ignored.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AppearanceSpec {
    pub(crate) icon: farhelm_proto::host_appearance::HostIcon,
    pub(crate) color: farhelm_proto::host_appearance::HostColor,
}

/// Save a host's chosen mark and announce it to the window.
///
/// The HTTP router owns the operation: a client leaving after the durable
/// write must not cancel the feed bump and strand the window on the old mark.
/// Actors do not consume decorative identity, so no reconnect or reconcile
/// is needed. The ordinary host write lock serializes it with removal.
pub(crate) async fn set_appearance(
    State(state): State<Arc<AppState>>,
    AxPath(host): AxPath<HostId>,
    axum::Json(spec): axum::Json<AppearanceSpec>,
) -> impl IntoResponse {
    if let Err(error) = set_appearance_for(&state, host, spec.icon, spec.color).await {
        return http_error(error);
    }
    match host_view(&state, host).await {
        Ok(view) => axum::Json(view).into_response(),
        Err(error) => http_error(error),
    }
}

/// Store a host's icon and color under the host write lock: the settings
/// dialog's appearance write, as [`set_appearance`] makes it. The write
/// itself is [`write_appearance_locked`], which an agent's approved edit
/// shares through [`edit_identity_checked`].
///
/// The caller must own the operation through the feed bump (see
/// [`set_commands_without_asking_for`]); the HTTP handler inherits that from
/// the router.
async fn set_appearance_for(
    state: &AppState,
    host: HostId,
    icon: farhelm_proto::host_appearance::HostIcon,
    color: farhelm_proto::host_appearance::HostColor,
) -> anyhow::Result<()> {
    let serialized = state.manager.host_write_lock(host).await;
    write_appearance_locked(state, host, icon, color).await?;
    drop(serialized);
    Ok(())
}

/// The one appearance write, shared by the settings dialog and an agent's
/// approved `farhelm agent host edit` so the two cannot drift: store both
/// words and announce a real change on the event feed.
///
/// The caller holds the host's write lock, which every writer of the row's
/// alias, destination, icon and color holds while it writes. Both words are
/// written together, as the settings dialog sends them; a caller changing
/// only one passes the other's value from a read made under that same lock,
/// or it would write back a value another writer has since replaced.
async fn write_appearance_locked(
    state: &AppState,
    host: HostId,
    icon: farhelm_proto::host_appearance::HostIcon,
    color: farhelm_proto::host_appearance::HostColor,
) -> anyhow::Result<()> {
    if state.store.set_appearance(host, icon, color).await? {
        state.manager.events().bump();
    }
    Ok(())
}

/// The body of `POST /api/hosts/{id}/commands-without-asking`: the new setting, required.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CommandsWithoutAskingSpec {
    pub(crate) commands_without_asking: bool,
}

/// `POST /api/hosts/{id}/commands-without-asking` — set whether the helm carries out acting
/// `farhelm` commands from this host's sessions without asking the user, answering with the
/// updated host view.
///
/// The sibling of [`set_yolo_without_asking`], with the same locking and announcement
/// rules for the same reasons. The HTTP router owns the save through its announcement
/// and the updated host view; the shared write helper does not create a task itself.
pub(crate) async fn set_commands_without_asking(
    State(state): State<Arc<AppState>>,
    AxPath(host): AxPath<HostId>,
    axum::Json(spec): axum::Json<CommandsWithoutAskingSpec>,
) -> impl IntoResponse {
    if let Err(error) =
        set_commands_without_asking_for(&state, host, spec.commands_without_asking).await
    {
        return http_error(error);
    }
    match host_view(&state, host).await {
        Ok(view) => axum::Json(view).into_response(),
        Err(error) => http_error(error),
    }
}

/// Store a host's "run farhelm commands without asking" setting under the host write
/// lock and announce a real change on the event feed.
///
/// The caller must supply ownership: the HTTP handler inherits it from the router,
/// while any non-HTTP caller must run this within its own owned operation. This helper
/// does not spawn a task. Dropping it between the save and the bump would leave other
/// clients showing the old value, for the same reason as [`set_yolo_without_asking`].
pub(crate) async fn set_commands_without_asking_for(
    state: &AppState,
    host: HostId,
    commands_without_asking: bool,
) -> anyhow::Result<()> {
    let serialized = state.manager.host_write_lock(host).await;
    let changed = state
        .store
        .set_commands_without_asking(host, commands_without_asking)
        .await?;
    if changed {
        state.manager.events().bump();
    }
    drop(serialized);
    tracing::info!(
        host,
        commands_without_asking,
        "host commands-without-asking setting changed"
    );
    Ok(())
}

/// The body of `POST /api/hosts/{id}/own-sessions-without-asking`: the new setting, required.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct OwnSessionsWithoutAskingSpec {
    pub(crate) own_sessions_without_asking: bool,
}

/// Save the grant for agents to manage sessions on their own host, returning
/// the updated host view. This route changes no fleet-wide permission.
///
/// The sibling of [`set_yolo_without_asking`], with the same locking and announcement
/// rules for the same reasons. The HTTP router owns the save through its announcement
/// and the updated host view; the shared write helper does not create a task itself.
pub(crate) async fn set_own_sessions_without_asking(
    State(state): State<Arc<AppState>>,
    AxPath(host): AxPath<HostId>,
    axum::Json(spec): axum::Json<OwnSessionsWithoutAskingSpec>,
) -> impl IntoResponse {
    if let Err(error) =
        set_own_sessions_without_asking_for(&state, host, spec.own_sessions_without_asking).await
    {
        return http_error(error);
    }
    match host_view(&state, host).await {
        Ok(view) => axum::Json(view).into_response(),
        Err(error) => http_error(error),
    }
}

/// Store a host's "manage sessions on this host without asking" setting under the host write
/// lock and announce a real change on the event feed.
///
/// The caller must supply ownership: the HTTP handler inherits it from the router,
/// while any non-HTTP caller must run this within its own owned operation. This helper
/// does not spawn a task. Dropping it between the save and the bump would leave other
/// clients showing the old value, for the same reason as [`set_yolo_without_asking`].
pub(crate) async fn set_own_sessions_without_asking_for(
    state: &AppState,
    host: HostId,
    own_sessions_without_asking: bool,
) -> anyhow::Result<()> {
    let serialized = state.manager.host_write_lock(host).await;
    let changed = state
        .store
        .set_own_sessions_without_asking(host, own_sessions_without_asking)
        .await?;
    if changed {
        state.manager.events().bump();
    }
    drop(serialized);
    tracing::info!(
        host,
        own_sessions_without_asking,
        "host own-sessions-without-asking setting changed"
    );
    Ok(())
}

/// A browser permission's explicit new value; an absent field is never a silent reset.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BrowserPermissionSpec {
    allowed: bool,
}

/// Change the public-link grant without authorizing local-network links or commands.
pub(crate) async fn set_links_without_asking(
    State(state): State<Arc<AppState>>,
    AxPath(host): AxPath<HostId>,
    axum::Json(spec): axum::Json<BrowserPermissionSpec>,
) -> impl IntoResponse {
    set_browser_permission(
        state,
        host,
        crate::store::BrowserPermission::Public,
        spec.allowed,
    )
    .await
}

/// Change only the separate grant for addresses on the user's machine or network.
pub(crate) async fn set_local_links_without_asking(
    State(state): State<Arc<AppState>>,
    AxPath(host): AxPath<HostId>,
    axum::Json(spec): axum::Json<BrowserPermissionSpec>,
) -> impl IntoResponse {
    set_browser_permission(
        state,
        host,
        crate::store::BrowserPermission::LocalNetwork,
        spec.allowed,
    )
    .await
}

/// Save and announce one browser permission within its HTTP caller's owned operation.
///
/// Both callers are owned by the router. This shared implementation keeps their locking
/// and real-change announcement rules identical without supplying a separate task.
async fn set_browser_permission(
    state: Arc<AppState>,
    host: HostId,
    permission: crate::store::BrowserPermission,
    allowed: bool,
) -> axum::response::Response {
    let serialized = state.manager.host_write_lock(host).await;
    match state
        .store
        .set_browser_permission(host, permission, allowed)
        .await
    {
        Ok(true) => state.manager.events().bump(),
        Ok(false) => {}
        Err(error) => return http_error(error),
    }
    drop(serialized);
    match host_view(&state, host).await {
        Ok(view) => axum::Json(view).into_response(),
        Err(error) => http_error(error),
    }
}

/// Bound the whole document before decoding, including fields a malformed
/// request could add beyond the 32 allowed mappings.
pub(crate) const TUNNELS_BODY_LIMIT: usize = 16 * 1024;

/// Replace the outbound tunnels for the SSH installation the user edited.
/// The reply confirms the save. Only the live host status can say whether
/// the supervisor has since claimed the ports.
///
/// As with credential choices, adoption takes the same lock through reset
/// and publication. A save either precedes that reset or has to match the
/// new identity. Retire the old connection under the lock too, so a later
/// edit cannot overtake this one between commit and retirement.
pub(crate) async fn put_host_tunnels(
    State(state): State<Arc<AppState>>,
    AxPath(host): AxPath<HostId>,
    body: Result<
        axum::Json<farhelm_proto::ui_channel::SaveHostTunnels>,
        axum::extract::rejection::JsonRejection,
    >,
) -> axum::response::Response {
    use axum::http::StatusCode;
    // Both the decoder and the shared validator can quote input, including
    // unknown field names and invalid destinations. Keep those out of replies.
    let axum::Json(save) = match body {
        Ok(save) => save,
        Err(error) if error.status() == StatusCode::PAYLOAD_TOO_LARGE => {
            return (
                StatusCode::PAYLOAD_TOO_LARGE,
                "The tunnel settings exceed 16 KiB.",
            )
                .into_response();
        }
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                "Expected a host identity and a list of tunnels.",
            )
                .into_response();
        }
    };
    if farhelm_proto::recipes::check_tunnels(&save.tunnels).is_err() {
        return (
            StatusCode::BAD_REQUEST,
            "Invalid tunnel settings. Check the host names and ports.",
        )
            .into_response();
    }
    let serialized = state.manager.host_write_lock(host).await;
    if serialized.is_none() || state.manager.status(host).is_none() {
        // Planning an SSH probe can create the lock before Add publishes
        // the actor. Until then Add can still roll the registry row back.
        // Environment rows can also predate their actors, but their tunnels
        // always come from the recipe.
        return http_error(match registry_row(&state, host).await {
            Ok(row) if !row.kind.has_own_tunnels() => HostStoreError::TunnelsManaged.into(),
            Ok(_) => HostStoreError::HostNotFound(host).into(),
            Err(error) => error,
        });
    }
    match state
        .store
        .save_host_tunnels(host, save.tunnels, save.expected_identity)
        .await
    {
        Ok(true) => {
            state.manager.host_tunnels_changed(host);
            state.manager.events().bump();
        }
        Ok(false) => {}
        Err(error) => return http_error(error),
    }
    drop(serialized);
    match host_view(&state, host).await {
        Ok(view) => axum::Json(view).into_response(),
        Err(error) => http_error(error),
    }
}

/// The request-size cap for `PUT /api/hosts/{id}/credentials` allows for
/// the installation identity, two base URLs of at most `BASE_URL_CAP`
/// (2048) bytes each and three catalog names. No token values.
pub(crate) const CREDENTIALS_BODY_LIMIT: usize = 16 * 1024;

/// `PUT /api/hosts/{id}/credentials` — replace an ordinary SSH host's own
/// credential choices (a GitHub token and each agent's `None | API endpoint`,
/// by catalog name) and answer with the host view plus how delivery went.
///
/// Refused with a 4xx and nothing written: a body that does not decode
/// (with the decoder's diagnostic since choices contain no tokens, R-M6FBY),
/// choices that fail the shared selection checks or name a credential the
/// catalog does not hold with the right kind (400), the local host, an
/// environment host or a changed installation identity (409), and an
/// unknown host (404). During Add, an ordinary SSH row can exist before
/// it has a write lock or appears in the host list (R-1A68K). A save
/// then gets 404 too. Once listed, the host can take choices even before
/// first contact, with an explicit null for the still unknown identity.
///
/// The host write lock covers the identity and reference checks, the
/// commit, the update of the connection's selection snapshot and the event
/// bump. Shape checks run before it. Adoption takes the same lock through
/// publication (R-M6FBY). Delivery runs after release so a slow host never
/// holds up registry writes. Its bound runs from this handler's start
/// (`crate::sessions::HOST_REPLY_BOUND`). The reply reports delivery of
/// this selection separately from the host's current state (R-KRECB).
/// A failed delivery leaves the choices saved.
///
/// Accepted gap (R-VWMFB): when that delivery gives up unfinished (its
/// deadline passes while it waits for the host's delivery lock or the
/// supervisor), a credential file the new choices withdraw can stay on the
/// host until the next connection or save, and a later replacement of that
/// credential does not reach the host to remove it, since the snapshot no
/// longer uses it. The timeout shows in the reply's `delivery` (or,
/// after the reply, the host's warning). A delivery cancelled because the
/// connection ended is redone by the next connection's pass.
pub(crate) async fn put_host_credentials(
    State(state): State<Arc<AppState>>,
    AxPath(host): AxPath<HostId>,
    body: Result<
        axum::Json<farhelm_proto::ui_channel::SaveHostCredentials>,
        axum::extract::rejection::JsonRejection,
    >,
) -> axum::response::Response {
    let reply_by = tokio::time::Instant::now() + crate::sessions::HOST_REPLY_BOUND;
    let axum::Json(save) = match body {
        Ok(save) => save,
        Err(error) => {
            return (
                axum::http::StatusCode::BAD_REQUEST,
                farhelm_proto::text::escaped(&error.body_text()),
            )
                .into_response();
        }
    };
    let expected_identity = save.expected_identity.clone();
    let credentials = match crate::credentials::StoredHostCredentials::saved(save) {
        Ok(credentials) => credentials,
        Err(reason) => {
            return http_error(HostStoreError::InvalidCredentials(reason).into());
        }
    };
    let Some(serialized) = state.manager.host_write_lock(host).await else {
        // No actor has made this host visible yet, or it was removed.
        // Preserve the refusal for a managed row even before its first
        // actor, but never race actor startup by saving without the lock.
        return http_error(match registry_row(&state, host).await {
            Ok(row) if !row.kind.has_own_credentials() => HostStoreError::CredentialsManaged.into(),
            Ok(_) => HostStoreError::HostNotFound(host).into(),
            Err(error) => error,
        });
    };
    let changed = match state
        .store
        .save_host_credentials(host, credentials.clone(), expected_identity)
        .await
    {
        Ok(changed) => changed,
        Err(error) => return http_error(error),
    };
    // Publish the choices in commit order, even for an unchanged save, so
    // a replacement woken by the bump already sees them (R-VWMFB). Capture
    // the lease here too. Once the lock is released, the same host ID could
    // name a different installation. Only delivery itself waits until then.
    let push = state.provisioning.credential_delivery().push_host(
        host,
        credentials.into(),
        reply_by,
        state.manager.events(),
    );
    if changed {
        state.manager.events().bump();
    }
    drop(serialized);
    let delivery = push.await;
    match host_view(&state, host).await {
        Ok(view) => axum::Json(farhelm_proto::ui_channel::SavedHostCredentials {
            host: view,
            delivery,
        })
        .into_response(),
        Err(error) => http_error(error),
    }
}

/// The body of `POST /api/hosts/{id}/alias`.
///
/// `null` (and a whitespace-only string after store canonicalization) clears
/// the optional label; the dedicated shape prevents a typo from looking like
/// a destination edit.
///
/// The `alias` key is REQUIRED — `{}` is a decode failure, not a clear —
/// which is why the field goes through `deserialize_required_alias` rather
/// than a bare `Option<String>`. Serde's derive macro treats any
/// `Option<T>`-typed field as implicitly `#[serde(default)]`: without the
/// custom deserializer, a body of `{}` would decode identically to an
/// explicit `{"alias": null}` and this route would silently treat a caller's
/// missing field as a request to clear the alias.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AliasSpec {
    #[serde(deserialize_with = "deserialize_required_alias")]
    pub(crate) alias: Option<String>,
}

/// Decode `AliasSpec.alias`, requiring the key to be present while still
/// accepting JSON `null`.
///
/// Delegates to `Option<String>`'s own `Deserialize` impl — the decoding
/// behavior is unchanged — but supplying ANY `#[serde(deserialize_with)]`
/// at all is what disables serde's implicit "missing `Option` field means
/// `None`" default; see `AliasSpec`'s own doc for why that default is wrong
/// here specifically.
fn deserialize_required_alias<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Option::<String>::deserialize(deserializer)
}

/// `POST /api/hosts` — register an ssh destination.
///
/// Always registers (module docs); the reply's `state` is where "there was
/// nothing there" shows up, as an ordinary connecting-then-unreachable
/// host rather than as a failed request. The registry refuses unusable
/// destinations and bare ports (400). A destination another row already
/// holds still gets a conflict (409), even if it has a bare port.
///
/// Reconciles before replying so the new row already has an actor and
/// therefore a state to report. That is a synchronous reconcile, not a
/// connection: a host that is down does not delay this reply.
///
/// FAILS CLOSED. The registry write commits first and the live actors have
/// to follow, so a reconcile that fails would otherwise leave a registered
/// host with no actor — invisible in `/api/hosts` (which is driven by the
/// actor set), un-dialed, and indistinguishable from a host that was never
/// added, while a re-add of the same destination is refused as a duplicate.
/// The row is therefore rolled back. A rollback that ALSO fails is reported
/// as such rather than papered over: at that point the database itself is
/// refusing writes and the honest thing is to name the divergence and the
/// remedy.
pub(crate) async fn add_host(
    State(state): State<Arc<AppState>>,
    axum::Json(spec): axum::Json<HostSpec>,
) -> impl IntoResponse {
    // The HTTP router owns the commit through actor creation, so a client
    // leaving between them cannot leave a registered host with no actor.
    let added = state
        .store
        .add_ssh_host_with_mode(
            &spec.ssh,
            spec.remote_farhelm.as_deref(),
            spec.remote_state_dir.as_deref(),
            spec.tailscale,
        )
        .await;
    let host = match added {
        Ok(host) => host,
        Err(e) => return http_error(e),
    };
    if let Err(reconcile) = state.manager.sync_registry().await {
        return match state.store.remove_ssh_host(host).await {
            Ok(()) => {
                // Another handler's reconcile may have run between the
                // commit above and this failure and already started an
                // actor for the row. Left alone it would keep serving (or
                // sit retired in `/api/hosts`) for a host this reply says
                // was never registered, and Remove could not reach it, since
                // the row is gone. Provisioning's rollback stops its actor
                // for the same reason.
                state.manager.stop_actor(host).await;
                state.manager.forget_cache_lock(host);
                http_error(reconcile.context(
                    "the host was not registered: its actor could not be started, so the registry \
                     entry was rolled back",
                ))
            }
            Err(rollback) => http_error(reconcile.context(format!(
                "host {host} is registered but has no connection actor, and the entry could not \
                 be rolled back either ({rollback:#}); restart the helm to reconcile them"
            ))),
        };
    }
    tracing::info!(host, destination = spec.ssh.as_str(), "host registered");
    match host_view(&state, host).await {
        Ok(view) => axum::Json(view).into_response(),
        Err(e) => http_error(e),
    }
}

/// `POST /api/hosts/{id}/destination` — retarget a registered host.
///
/// A verb-shaped route over the field being changed, following the same
/// reasoning `POST /api/sessions/{id}/rename` records: there is exactly one
/// field to change, and a partial-PATCH shape would invent an update
/// vocabulary this API has nowhere else. The body is [`DestinationSpec`].
///
/// The reconcile that follows is what makes the edit TAKE: it tears down
/// the connection to the old address and hands the actor a fresh
/// active-retry window against the new one. Without it a user fixing a
/// wrong destination would watch their fix do nothing until the old
/// connection happened to drop.
///
/// FAILS CLOSED, by CONVERGING rather than rolling back — the asymmetry with
/// `add_host` is deliberate. The durable write here is what the user asked
/// for and is already correct; the only thing at risk is an actor still
/// dialing the old address. `retry_now` asks the actor to reload its row and
/// redial, which is how the connection normally converges on the registry
/// even when the reconcile did not. It is not guaranteed: with an unreadable
/// registry `retry_now` fails outright when it must revive a dead or retired
/// actor, and succeeds without effect when a live actor cannot re-read its
/// row; either way the connection stays on the old address. That is why the
/// handler reports `retry_now`'s outcome rather than assuming success. In the ordinary case what is left over is
/// cosmetic: the hosts list may show the old destination until the next
/// successful reconcile, which the error says.
///
/// ## The retarget and this host's own writers are one queue
///
/// The registry write and the reconcile that invalidates every outstanding
/// connection claim are taken under this host's cache-write lock
/// (`ConnectionManager::host_write_lock`), the lock the host's own cache
/// writers hold, so a cache write in flight for the old connection cannot
/// straddle the move. It first takes the host's provisioning lock
/// (`ConnectionManager::host_provision_lock`), which a confirmed run holds
/// throughout, so a retarget also cannot move the registry out from under a
/// frozen host plan.
///
/// Refuses the reserved local row (409 — it has no destination to change),
/// an unknown id (404), an unusable destination (400), and a destination
/// another host holds (409).
///
/// ## A host that containers need
///
/// While containers, leftovers or recipe images refer to the host, the new
/// address has to lead to the machine and account they were made on (R-S6JK2).
/// [`move_referenced_place`] asks it first and refuses anything it cannot
/// confirm. That check can need a sign-in, so this route can answer 202 with a
/// pending one, as planning a setup does; the client repeats the same request
/// once the sign-in succeeded, and every check runs again. Such a host answers
/// busy instead of waiting for a setup or update, so nothing below about waiting
/// applies to it.
///
/// ## Answering while a setup or Update runs
///
/// Waiting for the provisioning lock means waiting for a whole install or
/// update on this host, which R-F39XV accepts but the GUI's channel cannot: it admits one command at a
/// time and resets the window when one stays unanswered. So the reply comes
/// within the host reply bound (`crate::sessions::HOST_REPLY_BOUND`), saying
/// the change waits for the host's setup or update, while the change itself
/// carries on its own task and lands when the run releases the lock; the
/// pushed hosts list then shows it. Agents' approved edits do not come through
/// here and keep waiting.
///
/// The change is checked first, with the write's own checks run as a dry run
/// (`crate::store::HelmStore::check_ssh_destination`), so a change the registry refuses
/// (an unusable destination, the local row, another host's destination or
/// name) is refused at once rather than promised. Only a change the registry
/// starts to refuse while it waits (another host takes that destination in
/// the meantime) is refused with nobody waiting for the reply; the log records
/// that refusal, and the hosts list shows the destination the host really has.
pub(crate) async fn set_destination(
    State(state): State<Arc<AppState>>,
    AxPath(host): AxPath<HostId>,
    axum::Json(spec): axum::Json<DestinationSpec>,
) -> axum::response::Response {
    // What the write would refuse now is refused at once, so the reply that
    // says the change is waiting is never given for a change that cannot land.
    if let Err(error) = state.store.check_ssh_destination(host, &spec.ssh).await {
        return http_error(error);
    }
    match leaves_a_referenced_place(&state, host, &spec.ssh).await {
        Ok(false) => {}
        Ok(true) => {
            let reply = crate::sessions::within_host_reply_bound_saying(
                move_referenced_place(Arc::clone(&state), host, spec),
                confirmed_but_slow_message(),
            )
            .await;
            return crate::provisioning::activate_pending_sign_in(&state.provisioning, reply);
        }
        Err(error) => return http_error(error),
    }
    crate::sessions::within_host_reply_bound_saying(
        retarget(state, host, spec),
        waiting_for_run_message("destination"),
    )
    .await
}

/// Whether saving `destination` would take `host` away from the address that
/// containers, leftovers or recipe images were made at. Saving the stored
/// address again takes it nowhere, so it needs no check.
async fn leaves_a_referenced_place(
    state: &AppState,
    host: HostId,
    destination: &str,
) -> anyhow::Result<bool> {
    Ok(
        registry_row(state, host).await?.destination.as_deref() != Some(destination)
            && state.store.referenced_place_reason(host).await?.is_some(),
    )
}

/// How long checking a new address may take, from finding out whether it needs
/// a sign-in to the machine's own answer. One limit for both, because together
/// they have to leave time for the refusal to arrive inside the host reply bound
/// (`crate::sessions::HOST_REPLY_BOUND`). The user's time to answer an SSH
/// question is not in it.
pub(crate) const ADDRESS_CHECK: std::time::Duration = std::time::Duration::from_secs(10);

/// The reply for a confirmed address whose save is still running at the host
/// reply bound. The check cannot be what is late, since [`ADDRESS_CHECK`] ends
/// it well before, so the reply can say that the machine was confirmed. It must
/// not say that the change waits for a setup or update, because such a change
/// never does (R-MBSGY).
fn confirmed_but_slow_message() -> String {
    format!(
        "Farhelm confirmed that the new address reaches the same machine and account, but saving \
         it took longer than {} seconds. The hosts list will show whether the address changed.",
        crate::sessions::HOST_REPLY_BOUND.as_secs()
    )
}

/// Change the address of a host that containers, leftovers or recipe images
/// refer to, if the new one leads to the machine and account they were made on.
///
/// Takes the provisioning lock without waiting, as Remove does: a change that
/// waited could only be refused with nobody left to read the refusal (R-MBSGY).
/// The lock then keeps the address still through the check and the write.
async fn move_referenced_place(
    state: Arc<AppState>,
    host: HostId,
    spec: DestinationSpec,
) -> axum::response::Response {
    let confirmed = async {
        let provisioning = provision_lock_or_busy(&state, host)?;
        let row = registry_row(&state, host).await?;
        let identity = confirm_new_address(&state, &row, &spec.ssh).await?;
        anyhow::Ok((provisioning, row, identity))
    }
    .await;
    match confirmed {
        Ok((provisioning, row, identity)) => {
            apply_destination(state, row, spec, provisioning, Some(identity)).await
        }
        Err(error) => crate::provisioning::provisioning_error(error),
    }
}

/// Why the address of container host `row` stays when Farhelm never recorded
/// which machine and account it is, with the way out for a Tailscale host.
///
/// After a rename in Tailscale the saved name may find nothing or find another
/// machine. Nothing can confirm a new address here, and deleting the containers
/// needs the host to be reachable. Suggest a rename back conditionally. The row
/// can't tell us whether the user may rename the machine or whether its short
/// name would qualify even then (R-8NGCK, R-S6JK2).
///
/// A host saved by IP address has no name to give back and gets the plain
/// refusal. Where the control server assigns no names, Farhelm goes by the name
/// a machine reports, which renaming it on the server may not change. The row
/// doesn't say so, and such a host gets the sentence too.
fn unrecorded_machine_message(row: &HostRow) -> String {
    let plain = "Containers or recipe images need this host, and Farhelm hasn't recorded which \
                 machine and account it uses, so it can't confirm that the new address reaches them.";
    // Tailscale's own rename takes the first label; the rest of a full DNS name is the network's.
    let saved_name = row
        .destination
        .as_deref()
        .filter(|_| row.tailscale)
        .and_then(|destination| crate::ssh::tailscale::destination_host(destination).ok())
        .filter(|name| name.parse::<std::net::IpAddr>().is_err())
        .and_then(|name| name.split('.').next());
    match saved_name {
        Some(name) => format!(
            "{plain} If Farhelm can't reach this host because Tailscale lists it under a different \
             name, renaming the machine to \"{name}\" in Tailscale makes it reachable again, as long as \
             no other machine uses that name."
        ),
        None => plain.into(),
    }
}

/// The recorded machine and account of container host `row`, once `destination`
/// has proved to reach them. Every other outcome is a refusal that says why, or
/// a pending sign-in ([`crate::provisioning::is_pending_sign_in`]).
async fn confirm_new_address(
    state: &AppState,
    row: &HostRow,
    destination: &str,
) -> anyhow::Result<crate::store::PodmanPlaceIdentity> {
    use crate::environment::podman_probe::PlaceAnswer;

    let refused = |reason: String| {
        anyhow::Error::new(crate::SupervisorError::helm(
            farhelm_proto::ErrorKind::Conflict,
            format!("The address was not changed. {reason}"),
        ))
    };
    let deadline = tokio::time::Instant::now() + ADDRESS_CHECK;
    // References left over from before Farhelm recorded identities, or from a
    // host whose check never succeeded, have nothing to compare with.
    let Some(identity) = state.store.podman_place_identity(row.id).await? else {
        return Err(refused(unrecorded_machine_message(row)));
    };
    let unreachable = |reason: String| {
        // SSH ends its own sentences with a period, which would stand inside
        // the parenthesis beside this sentence's.
        let reason = reason.trim_end_matches('.');
        refused(format!(
            "Containers or recipe images need this host, and Farhelm could not check that the new \
             address reaches the same machine and account ({reason})."
        ))
    };
    if let Err(error) = state
        .provisioning
        .sign_in_to_new_address(row, destination, deadline)
        .await
    {
        if crate::provisioning::is_pending_sign_in(&error) {
            return Err(error);
        }
        return Err(unreachable(format!("{error:#}")));
    }
    let mut moved = row.clone();
    moved.destination = Some(destination.to_owned());
    let route = crate::access::base_route(&moved)?;
    match state
        .podman_places
        .identify(
            &route,
            crate::ssh::SharedConnection::Provisioning,
            Some(&identity),
            deadline,
        )
        .await
    {
        PlaceAnswer::Confirmed => Ok(identity),
        PlaceAnswer::Unconfirmed => Err(refused(
            "Containers or recipe images need this host, and Farhelm could not confirm that the \
             new address reaches the same machine and account."
                .into(),
        )),
        PlaceAnswer::NoAnswer(reason)
        | PlaceAnswer::SignInRefused(reason)
        | PlaceAnswer::SessionRefused(reason) => Err(unreachable(reason)),
    }
}

/// The reply a destination or alias change gives when it is still waiting
/// for a setup or Update on its host after the host reply bound; see
/// [`set_destination`], "Answering while a setup or Update runs".
fn waiting_for_run_message(what: &str) -> String {
    format!(
        "the host did not take the new {what} within {} seconds, most likely because a setup or \
         update is running on it; the change is still waiting and applies when that finishes, \
         unless the hosts list has changed in a way that refuses it by then, and the hosts list \
         will show the result",
        crate::sessions::HOST_REPLY_BOUND.as_secs()
    )
}

/// The body of [`set_destination`] for a host nothing refers to: wait for the
/// host's provisioning lock, however long that takes, then apply the change.
/// The write refuses if a container started using the host during the wait.
async fn retarget(
    state: Arc<AppState>,
    host: HostId,
    spec: DestinationSpec,
) -> axum::response::Response {
    let provisioning = state.manager.host_provision_lock(host).await;
    let old = match registry_row(&state, host).await {
        Ok(row) => row,
        Err(error) => return http_error(error),
    };
    apply_destination(state, old, spec, provisioning, None).await
}

/// Write the new destination and reconcile the host's connection with it.
/// `confirmed` is the identity a check just found at the new address, for a host
/// whose containers or images depend on it.
async fn apply_destination(
    state: Arc<AppState>,
    old: HostRow,
    spec: DestinationSpec,
    provisioning: crate::manager::ProvisionLockGuard,
    confirmed: Option<crate::store::PodmanPlaceIdentity>,
) -> axum::response::Response {
    let host = old.id;
    // The HTTP router owns the commit through reconciliation, so a client
    // leaving cannot cancel the live connection's convergence on its new address.
    //
    // The provisioning lock is held across the write AND the reconcile: see
    // [`set_destination`]'s docs for the in-flight write it fences out. Dropped
    // before the reply is built, which needs nothing from it.
    let destination = if old.destination.as_deref() != Some(spec.ssh.as_str()) {
        match state.provisioning.lock_tailscale_destination(&old).await {
            Ok(guard) => guard,
            Err(error) => return http_error(error),
        }
    } else {
        None
    };
    let serialized = state.manager.host_write_lock(host).await;
    let written = match &confirmed {
        Some(identity) => {
            state
                .podman_places
                .retarget_confirmed(&state.store, &old, &spec.ssh, identity)
                .await
        }
        None => {
            state
                .podman_places
                .retarget(&state.store, host, &spec.ssh)
                .await
        }
    };
    if let Err(e) = written {
        return http_error(e);
    }
    let reconcile = state.manager.sync_registry().await;
    // Refresh on the new route can commit while the old route's master exits run.
    drop(serialized);
    let parked_for_cleanup = if reconcile.is_err() && destination.is_some() {
        // Keep the registered host visible while withdrawing its old connection until the masters exit.
        state
            .manager
            .hold_connection(
                host,
                HostState::Connecting {
                    attempt: 0,
                    stage: crate::manager::ConnectionStage::WaitingToConnect,
                    last_error: None,
                },
            )
            .await
    } else {
        false
    };
    if let Some(files) = destination {
        state
            .provisioning
            .cleanup_tailscale_route(&old, files, true)
            .await;
    }
    if parked_for_cleanup {
        state.manager.release_hold(host, true);
    }
    if let Err(reconcile) = reconcile {
        // Converge rather than roll back: the durable write is what the
        // user asked for, and `retry_now` makes the ACTOR reload its row and
        // dial whatever the registry says now.
        //
        // Its failures are reported rather than swallowed. `unwrap_or(false)`
        // read as "it either worked or it did not, never mind which", which
        // is exactly the wrong posture on the path whose whole job is
        // convergence: a revival that failed because the registry could not
        // be read leaves the actor pointed at the OLD address, and saying so
        // is the difference between a user who retries and a user who trusts
        // a stale hosts list.
        let converged = match state.manager.retry_now(host).await {
            Ok(found) => format!("reconnect requested: {found}"),
            Err(error) => format!("the reconnect could not be requested either ({error:#})"),
        };
        return http_error(reconcile.context(format!(
            "host {host}'s destination was changed, but its live connection could not be \
             reconciled ({converged}); the hosts list may keep showing the old destination until \
             the next successful reconcile"
        )));
    }
    drop(provisioning);
    if confirmed.is_some() {
        reconnect_containers(&state, host).await;
    }
    tracing::info!(host, destination = spec.ssh.as_str(), "host retargeted");
    match host_view(&state, host).await {
        Ok(view) => axum::Json(view).into_response(),
        Err(e) => http_error(e),
    }
}

/// Dial every container on container host `place` that is not connected, now
/// that the host has another address.
///
/// The registry reconcile wakes only hosts whose own row changed. A container's
/// row did not, although its route goes through this host's, so its sessions
/// would stay unreachable until its next background attempt
/// (`Cadence::reprobe`) while the host itself is back. The window is a fresh one
/// because that host may still be connecting, and a single attempt could come
/// too early. Failing here costs only the earlier attempt, so it is logged and
/// the change still answers success.
async fn reconnect_containers(state: &AppState, place: HostId) {
    let rows = match state.store.list_hosts().await {
        Ok(rows) => rows,
        Err(error) => {
            tracing::warn!(host = place, error = %format!("{error:#}"), "could not look up the containers to reconnect");
            return;
        }
    };
    for row in rows {
        let here = row
            .podman
            .as_ref()
            .is_some_and(|podman| podman.place_host == place);
        let connected = state
            .manager
            .status(row.id)
            .is_some_and(|status| status.state.is_connected());
        if !here || connected {
            continue;
        }
        if let Err(error) = state.manager.retry_now_with_fresh_window(row.id).await {
            tracing::warn!(host = row.id, error = %format!("{error:#}"), "could not reconnect a container");
        }
    }
}

/// How long a Tailscale mode edit waits for the host's route write guard before answering busy.
///
/// Retiring an automatic-only sign-in check releases its read guard at once, so this only has to cover that teardown
/// and a short probe still finishing. It is kept well below [`crate::sessions::HOST_REPLY_BOUND`] because the desktop
/// sends the edit in its ordered command lane: every later command waits behind it, the answer to a sign-in question a
/// manual Update or Uninstall owns included, and the edit's reconnect can add up to the manager's 15-second park bound
/// before the client's 30-second reply watchdog resets the window.
const TAILSCALE_ROUTE_WAIT: std::time::Duration = std::time::Duration::from_secs(5);

/// Park dials before closing shared masters, then replace the policy and restart the actor.
/// Holding the provisioning lock also keeps setup, update and removal from using the old mode during the change.
pub(crate) async fn set_tailscale(
    State(state): State<Arc<AppState>>,
    AxPath(host): AxPath<HostId>,
    axum::Json(spec): axum::Json<TailscaleSpec>,
) -> axum::response::Response {
    let result = async {
        let _provisioning = provision_lock_or_busy(&state, host)?;
        let old = registry_row(&state, host).await?;
        if old.kind != HostKind::Ssh {
            return Err(HostStoreError::SshModeManaged.into());
        }
        if old.tailscale != spec.tailscale {
            if spec.tailscale
                && let Some(destination) = &old.destination
            {
                crate::ssh::tailscale::destination_host(destination)?;
            }
            // Before the connection is parked for the edit.
            if let Some(reason) = state.store.referenced_place_reason(host).await? {
                anyhow::bail!(reason);
            }
            let routing = state.manager.ssh_route_lock(host).write_owned();
            tokio::pin!(routing);
            // Queue the writer before retiring the old check. A fleet wake can otherwise
            // start a fresh probe in the gap and give it the read lock ahead of the edit.
            let queued = futures_util::poll!(&mut routing);
            state.provisioning.cancel_automatic_sign_in_on_host(host);
            let _routing = match queued {
                std::task::Poll::Ready(guard) => guard,
                std::task::Poll::Pending => tokio::time::timeout(TAILSCALE_ROUTE_WAIT, routing)
                    .await
                    .map_err(|_| crate::environment::lifecycle::HostBusy)?,
            };
            let destination = state.provisioning.lock_tailscale_destination(&old).await?;
            state
                .manager
                .hold_connection(
                    host,
                    crate::manager::HostState::Connecting {
                        attempt: 0,
                        stage: crate::manager::ConnectionStage::WaitingToConnect,
                        last_error: None,
                    },
                )
                .await;
            state
                .manager
                .transport()
                .release_shared_connections(&old)
                .await;
            // The actor can finish a cache write on its way to parking.
            // Hold this lock for the registry commit and reconcile.
            let _serialized = state.manager.host_write_lock(host).await;
            let changed = state
                .podman_places
                .set_ssh_tailscale(&state.store, &old, spec.tailscale)
                .await;
            if changed.is_ok()
                && let Some(files) = destination
            {
                // The actor was parked while the old route's masters were released above.
                state
                    .provisioning
                    .cleanup_tailscale_route(&old, files, false)
                    .await;
            }
            let reconciled = match changed {
                Ok(()) => state.manager.sync_registry().await.context(
                    "Tailscale SSH mode was saved, but the connection could not be reconciled",
                ),
                Err(error) => Err(error),
            };
            state.manager.release_hold(host, true);
            reconciled?;
        } else {
            // A retry can finish reconciliation of a mode the first request saved.
            state.manager.sync_registry().await?;
        }
        host_view(&state, host).await
    }
    .await;
    match result {
        Ok(view) => axum::Json(view).into_response(),
        Err(error) => http_error(error),
    }
}

/// `POST /api/hosts/{id}/alias` — replace the display alias without changing
/// where the manager dials. Synchronizing the registry republishes the alias
/// into snapshots.
///
/// This handler does not decide whether to wake event clients. The reconcile
/// that first APPLIES the new row to its actor announces it
/// (`ConnectionManager::sync_registry` bumps for any changed row), whether
/// that is this call's own sync or an unrelated one that ran in between. The
/// earlier shape compared the published alias before and after this call's
/// sync, and lost the announcement when another reconcile applied the edit
/// first. It also covers a retry whose store write reports no change because
/// an earlier attempt wrote the same value but failed to sync: this sync is
/// still the first to change the actor's row, so it still announces.
///
/// Like a destination change, it waits for the provisioning lock and so for
/// any setup or Update running on the host, and answers within the host reply
/// bound while the change carries on (see [`set_destination`], "Answering while
/// a setup or Update runs").
pub(crate) async fn set_alias(
    State(state): State<Arc<AppState>>,
    AxPath(host): AxPath<HostId>,
    axum::Json(spec): axum::Json<AliasSpec>,
) -> axum::response::Response {
    // Refused at once when the write would refuse it now; see `set_destination`.
    if let Err(error) = state.store.check_alias(host, spec.alias.as_deref()).await {
        return http_error(error);
    }
    crate::sessions::within_host_reply_bound_saying(
        async move {
            if let Err(error) = set_alias_for(&state, host, spec.alias.as_deref()).await {
                return http_error(error);
            }
            match host_view(&state, host).await {
                Ok(view) => axum::Json(view).into_response(),
                Err(error) => http_error(error),
            }
        },
        waiting_for_run_message("name"),
    )
    .await
}

/// Store a host's alias under the host's provisioning and write locks: the
/// settings dialog's alias write, as [`set_alias`] makes it. The write
/// itself is [`write_alias_locked`], which an agent's approved edit shares
/// through [`edit_identity_checked`].
///
/// The caller must own the operation through the reconcile (see
/// [`write_alias_locked`]); the HTTP handler inherits that from the router.
async fn set_alias_for(state: &AppState, host: HostId, alias: Option<&str>) -> anyhow::Result<()> {
    let provisioning = state.manager.host_provision_lock(host).await;
    let serialized = state.manager.host_write_lock(host).await;
    write_alias_locked(state, host, alias).await?;
    drop(serialized);
    drop(provisioning);
    Ok(())
}

/// The one alias write, shared by the settings dialog and an agent's
/// approved `farhelm agent host edit` so the two cannot drift: store the
/// alias and synchronize the registry so the new name reaches the actors'
/// snapshots.
///
/// The caller holds the host's provisioning lock and then its write lock,
/// the order every registry edit takes them in, so the alias cannot change
/// under a frozen provisioning plan or straddle a cache write. The caller
/// must also own the operation through the reconcile. The hosts list reads
/// names from the actors' snapshots, which only the reconcile updates (and
/// announces), so a caller dropped between the two would leave the alias
/// saved while the window, even after a reconnect, kept showing the old
/// name.
async fn write_alias_locked(
    state: &AppState,
    host: HostId,
    alias: Option<&str>,
) -> anyhow::Result<()> {
    state.store.update_alias(host, alias).await?;
    // The reconcile that applies the new alias announces it (whether it is
    // this one or an unrelated one that ran first); see `sync_registry`.
    state.manager.sync_registry().await.with_context(|| {
        format!("host {host}'s alias was changed but could not be synchronized")
    })?;
    Ok(())
}

/// The settings dialog fields an agent's approved `farhelm agent host edit`
/// writes, each `None` when the edit leaves that field alone. For the alias,
/// `Some(None)` clears it.
pub(crate) struct IdentityEdit {
    pub(crate) alias: Option<Option<String>>,
    pub(crate) icon: Option<farhelm_proto::host_appearance::HostIcon>,
    pub(crate) color: Option<farhelm_proto::host_appearance::HostColor>,
}

/// Apply an agent's approved [`IdentityEdit`] only while the host still is
/// what the user approved: `expected` judges the row as read under the
/// locks the settings dialog's writers take, and those locks stay held
/// until every part of the edit is written.
///
/// This is what keeps an approval bound to its card. A comparison made
/// before taking the locks could pass and then be overtaken by a retarget,
/// an alias change or an appearance change from the GUI, and the edit would
/// land on a host the user never approved it for, or write back a value the
/// user had just replaced. Here no writer of the row's destination, alias,
/// icon or color can run between `expected`'s read and the last write, so:
///
/// - when `expected` refuses (it returns the caller's own error), nothing
///   is written;
/// - a field the edit leaves alone keeps whatever the GUI wrote last,
///   because the appearance write takes icon and color together and the
///   untouched one comes from that protected read;
/// - an edit of both the alias and the appearance is never split by
///   another writer, since the locks are not released between the two.
///
/// The locks are the ones the GUI's routes take for the same fields: the
/// write lock always (the appearance route takes only that, and the alias
/// and retarget routes write under it too), and before it the provisioning
/// lock only when the alias changes, as the alias route does. An
/// appearance-only edit therefore does not wait out an install or update,
/// as the settings dialog's appearance change does not. The writes are
/// [`write_alias_locked`] and [`write_appearance_locked`], the GUI's own.
///
/// The caller must own the operation through the alias reconcile and the
/// feed bump, as the GUI's routes do; the agent relay's answer task for a
/// mutating verb is never aborted once started.
pub(crate) async fn edit_identity_checked(
    state: &AppState,
    host: HostId,
    edit: IdentityEdit,
    expected: impl FnOnce(&HostRow) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    #[cfg(test)]
    state.approvals.hold_at_host_write_gate(host).await;
    let provisioning = match edit.alias {
        Some(_) => Some(state.manager.host_provision_lock(host).await),
        None => None,
    };
    let serialized = state.manager.host_write_lock(host).await;
    let row = registry_row(state, host).await?;
    expected(&row)?;
    // The alias first: its write is the one with refusals of its own
    // (another host's name), so a refused alias leaves the appearance alone.
    // An appearance write failing after it leaves the alias changed, and the
    // error says the edit failed.
    if let Some(alias) = &edit.alias {
        write_alias_locked(state, host, alias.as_deref()).await?;
    }
    if edit.icon.is_some() || edit.color.is_some() {
        write_appearance_locked(
            state,
            host,
            edit.icon.unwrap_or(row.icon),
            edit.color.unwrap_or(row.color),
        )
        .await?;
    }
    drop(serialized);
    drop(provisioning);
    Ok(())
}

/// The registry's row for `host`, or the store's own not-found refusal
/// ([`HostStoreError::HostNotFound`]) for a host that is not registered.
///
/// `pub(crate)` for the agent relay, which shows a host edit's or remove's
/// card from this row before taking any lock; the checked writes here read
/// it again under their locks.
pub(crate) async fn registry_row(state: &AppState, host: HostId) -> anyhow::Result<HostRow> {
    state
        .store
        .list_hosts()
        .await?
        .into_iter()
        .find(|row| row.id == host)
        .ok_or_else(|| anyhow::Error::new(HostStoreError::HostNotFound(host)))
}

/// Check the host's current selection for launch admission. Delivery can
/// lag a save, so the supervisor checks its own snapshot again at spawn.
pub(crate) async fn codex_endpoint_configured(
    state: &AppState,
    host: HostId,
) -> anyhow::Result<bool> {
    let row = registry_row(state, host).await?;
    state
        .provisioning
        .credential_delivery()
        .codex_endpoint_configured(&row)
        .await
        .map_err(anyhow::Error::msg)
}

/// `DELETE /api/hosts/{id}` — forget a registered host.
///
/// R-NJ35R's remove-merely-forgets contract: the row and its cached
/// sessions go, the actor stops, and nothing about the remote install is
/// touched — re-adding the same destination later rediscovers everything
/// under a fresh host id. Refuses the reserved local row (409) and an
/// unknown id (404).
///
/// The exceptions are the hosts whose removal deletes their machine
/// ([`HostKind::removal_deletes_machine`]): a Tensorlake host's sandbox and a
/// container host's container go first (see [`forget_host_locked`]). That
/// takes a few Tensorlake API calls of up to 20 seconds each, or a few Podman
/// commands of up to 30 seconds each on the container host; a failure answers
/// with the provider's reason and the host stays listed. The Tensorlake
/// provider decides whether removal needs a key (R-TDZ5G) before we commit
/// the registry change.
///
/// If no saved Tensorlake key can confirm the deletion, the 409 also carries
/// [`farhelm_proto::http::TENSORLAKE_FORGET_HEADER`]. The app may then ask
/// whether to forget the sandbox, and repeats the request with
/// `forget_tensorlake=true`. That request tries the whole deletion again, and
/// forgets the host only if it again ends in exactly this refusal.
///
/// ## Answering within the host reply bound
///
/// So the reply comes within the host reply bound
/// (`crate::sessions::HOST_REPLY_BOUND`), as the GUI's ordered channel needs:
/// past it the reply says the removal is still in progress. The removal itself
/// runs on a task of its own, so it finishes whether or not anyone still waits,
/// which also gives this handler the ownership through actor teardown that
/// [`remove_host_for`] asks of its caller. See R-3575J for a late failure
/// and R-TRBNN for ordinary SSH hosts. Until the removal ends it holds the
/// host's provisioning lock, so removing the same host again meanwhile meets
/// the "busy" refusal ([`provision_lock_or_busy`]).
///
/// Machine deletion can reach the bound. Removing an ordinary Tailscale SSH
/// host can also wait briefly for its old masters to exit. The agent relay's
/// removal ([`remove_host_checked`]) refuses machine-deleting hosts before
/// any card and uses the same bounded master retirement for SSH hosts.
///
/// FAILS CLOSED through an INFALLIBLE teardown rather than a reconcile.
/// `stop_actor` takes the id this handler already committed and needs no
/// registry read, so it cannot fail — which matters because the general
/// reconcile can, and a failure there would leave an actor dialing a host
/// the registry no longer has, with its cached sessions already cascaded
/// away. There is no rollback to consider in the other direction: the row
/// is gone, and that is what the user asked for.
///
/// Same empty-object success body as the session verbs, so a caller never
/// has to special-case a bodiless response.
///
/// Removal never waits for an install, update or uninstall of the host: while
/// one runs (it holds the host's provisioning lock), removal answers 409 at
/// once and leaves the run alone. R-09A25
/// requires removal to respond promptly whatever the host is doing, if only
/// to refuse, and a run can sit in a throttled download or stalled upload for
/// a long time. Otherwise removal takes the provisioning lock and then the
/// cache-write lock, deletes the row, and purges that host's retained
/// progress, confirmation ids, and detached-task handle together.
///
/// A container host that containers or recipe images still need is refused from
/// the registry alone, without asking the host anything ([`removal_refusal`]).
/// Whether it can be forgotten instead is a request of its own
/// ([`crate::environment::forget_host::check`]), because that asks the machine.
pub(crate) async fn remove_host(
    State(state): State<Arc<AppState>>,
    AxPath(host): AxPath<HostId>,
    axum::extract::Query(query): axum::extract::Query<RemoveHostQuery>,
) -> axum::response::Response {
    let on_unconfirmed = if query.forget_tensorlake {
        OnUnconfirmed::Forget
    } else {
        OnUnconfirmed::Keep
    };
    let (removal, refusal) = HostRemoval::new(
        query.request,
        farhelm_proto::ui_channel::RemovalAction::Remove,
    );
    bounded_removal(
        Arc::clone(&state),
        host,
        move |report| async move {
            match remove_host_for(&state, host, on_unconfirmed, |_| Ok(()), Some(report)).await {
                Ok(()) => axum::Json(serde_json::json!({})).into_response(),
                Err(error) => match error.downcast_ref::<DeletionUnconfirmed>() {
                    Some(unconfirmed) => forget_offer(host, unconfirmed),
                    None => {
                        let reason = crate::refusal(&error).2;
                        let failure = match error.downcast_ref::<HostStoreError>() {
                            Some(HostStoreError::PlaceStillNeeded(_)) => {
                                RemovalFailure::PlaceStillNeeded(reason)
                            }
                            _ => RemovalFailure::Refused(reason),
                        };
                        let _ = refusal.send(failure);
                        http_error(error)
                    }
                },
            }
        },
        Some(removal),
    )
    .await
}

/// The host routes can fail before they acquire a lock or even read the
/// registry. Capture the refusal at the route boundary so these failures
/// reach the waiter too. A whole-environment Delete uses its own report.
pub(crate) struct HostRemoval {
    request: Option<String>,
    action: farhelm_proto::ui_channel::RemovalAction,
    failure: tokio::sync::oneshot::Receiver<RemovalFailure>,
}

/// Only the waiter knows whether the app will get a marker to start
/// the separate offer check. Preserve the distinction until then.
pub(crate) enum RemovalFailure {
    PlaceStillNeeded(String),
    Refused(String),
}

impl HostRemoval {
    /// The sender takes the text safe to show *after* the deadline, which
    /// can differ from the timely reply that starts a follow-up check.
    pub(crate) fn new(
        request: Option<String>,
        action: farhelm_proto::ui_channel::RemovalAction,
    ) -> (Self, tokio::sync::oneshot::Sender<RemovalFailure>) {
        let (send, failure) = tokio::sync::oneshot::channel();
        (
            Self {
                request,
                action,
                failure,
            },
            send,
        )
    }
}

/// The two facts the HTTP waiter needs arrive at different times. The
/// kind determines the deadline reply, but only a finished attempt can
/// supply a failure. Neither depends on how the route words its HTTP error.
pub(crate) struct RemovalReport {
    machine: tokio::sync::oneshot::Sender<farhelm_proto::ProviderKind>,
    failure: tokio::sync::oneshot::Sender<(
        farhelm_proto::ProviderKind,
        String,
        crate::manager::ProvisionLockGuard,
    )>,
}

/// Remove, confirmed Forget and whole-environment Delete keep ownership
/// through teardown even after their 504. The locked row determines the
/// provider wording when Remove deletes a machine.
///
/// The worker can't tell whether its answer beat the timer. Only the
/// waiter knows that, so it decides whether to offer a follow-up check
/// or publish a late failure. Dropping the environment failure receiver
/// on a timely reply also drops any lock sent with it.
pub(crate) async fn bounded_removal<F>(
    state: Arc<AppState>,
    host: HostId,
    work: impl FnOnce(RemovalReport) -> F,
    mut removal: Option<HostRemoval>,
) -> axum::response::Response
where
    F: std::future::Future<Output = axum::response::Response> + Send + 'static,
{
    let attempt = removal.as_mut().and_then(|removal| {
        state
            .manager
            .begin_removal(host, removal.request.take(), removal.action)
    });
    let (machine, mut provider) = tokio::sync::oneshot::channel();
    let (failure, failed) = tokio::sync::oneshot::channel();
    let task = tokio::spawn(work(RemovalReport { machine, failure }));
    let (mut response, expired) = crate::sessions::await_reply_or_expiry(task, || match &removal {
        Some(removal) => match provider.try_recv() {
            Ok(kind) => crate::sessions::whole_environment_delete_carries_on(Some(kind)),
            Err(_) => removal.action.progress().to_owned(),
        },
        None => crate::sessions::whole_environment_delete_carries_on(None),
    })
    .await;
    if !expired
        && let Some(removal) = &mut removal
        && let Ok(RemovalFailure::PlaceStillNeeded(reason)) = removal.failure.try_recv()
    {
        return removal_refusal(reason);
    }
    if expired {
        if let (Some(request), Some(removal)) = (attempt, removal) {
            let (name, value) = farhelm_proto::ui_channel::HelmMarker::RemovalContinues.header();
            response
                .headers_mut()
                .insert(name, axum::http::HeaderValue::from_static(value));
            state.manager.publish_removal(host, &request, None);
            tokio::spawn(async move {
                // Success retires the slot before the sender drops. If
                // the slot still exists and the sender vanished, the worker
                // ended without reporting (e.g. a panic).
                let reason = match removal.failure.await {
                    Ok(RemovalFailure::PlaceStillNeeded(reason)) => format!(
                        "{reason} If the machine is gone, choose Remove again to check whether you can forget this host."
                    ),
                    Ok(RemovalFailure::Refused(reason)) => reason,
                    Err(_) => {
                        "Farhelm couldn't confirm what happened. Check this host before trying again."
                            .into()
                    }
                };
                state.manager.publish_removal(host, &request, Some(reason));
            });
            return response;
        }
        tokio::spawn(async move {
            let Ok((provider, detail, _provisioning)) = failed.await else {
                return;
            };
            // Keep this attempt ahead of any subsequent Delete. Otherwise
            // a delayed write could replace a newer failure for the same host.
            let events = Arc::clone(state.manager.events());
            if let Err(error) = state
                .store
                .record_late_environment_failure(host, provider, detail, events)
                .await
            {
                tracing::warn!(host, %error, "could not record a late environment deletion failure");
            }
        });
    }
    response
}

/// The query of [`remove_host`].
#[derive(Default, Deserialize)]
pub(crate) struct RemoveHostQuery {
    /// Correlates the GUI's command with late changes to the same host row.
    request: Option<String>,
    /// The user's answer to the question that [`forget_offer`] leads to.
    #[serde(default)]
    forget_tensorlake: bool,
}

/// The marked 409 that lets the app ask whether to forget the sandbox. The
/// body is only the reason, which that question starts with. The full
/// error also sends the reader to this very button (R-6ZWQB).
fn forget_offer(host: HostId, unconfirmed: &DeletionUnconfirmed) -> axum::response::Response {
    use farhelm_proto::http::{TENSORLAKE_FORGET_HEADER, TENSORLAKE_FORGET_OFFERED};
    tracing::warn!(host, "sandbox host not removed: {unconfirmed}");
    (
        axum::http::StatusCode::CONFLICT,
        [(TENSORLAKE_FORGET_HEADER, TENSORLAKE_FORGET_OFFERED)],
        unconfirmed.reason().to_string(),
    )
        .into_response()
}

/// Forget `host` the way [`remove_host`] does, with its refusals: the
/// reserved local row ([`HostStoreError::LocalHostImmutable`]), an unknown
/// id, and a host busy with a setup, update or uninstall (a `Conflict`
/// answered at once, see [`remove_host`]).
///
/// Check the caller's consent against the row protected by the same lock
/// as the removal. Only the two user routes supply a report, and only
/// Hosts can supply consent to forget an unconfirmed sandbox.
///
/// The caller must own the operation through actor teardown, so a dropped
/// caller cannot leave an actor running for a host no longer registered.
/// The HTTP handler runs it on a task of its own ([`remove_host`]).
pub(crate) async fn remove_host_for(
    state: &AppState,
    host: HostId,
    on_unconfirmed: OnUnconfirmed,
    expected: impl FnOnce(&HostRow) -> anyhow::Result<()>,
    report: Option<RemovalReport>,
) -> anyhow::Result<()> {
    let provisioning = provision_lock_or_busy(state, host)?;
    let row = registry_row(state, host).await?;
    expected(&row)?;
    remove_registered_host_locked(state, row, provisioning, on_unconfirmed, report).await
}

/// Remove only a host whose current resource still matches the caller's consent.
/// Agent host removal goes through [`remove_host_for`] with the same check
/// under lock as the user's whole-environment Delete. Here the check is
/// that the host still is what the user approved.
/// `expected` judges the row as read under the host's provisioning lock,
/// held until the row is gone, and its refusal (the caller's own error)
/// removes nothing.
///
/// The provisioning lock is what every destination change holds while it
/// writes, so a retarget cannot land between that read and the removal and
/// have the agent forget the new destination on an approval of the old one.
/// It is taken without waiting, exactly as the GUI's remove takes it, so a
/// host busy with a setup, update or uninstall gets the same prompt refusal.
/// Past the check, the removal is the GUI's own ([`remove_registered_host_locked`]),
/// so an approved remove does exactly what the GUI's remove does, except that
/// it never forgets a sandbox it could not confirm as deleted: only the Hosts
/// question can ask that (R-7S8S4).
///
/// The caller must own the operation through actor teardown, as for
/// [`remove_host_for`]; the agent relay's answer task for a mutating verb
/// is never aborted once started.
pub(crate) async fn remove_host_checked(
    state: &AppState,
    host: HostId,
    expected: impl FnOnce(&HostRow) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    #[cfg(test)]
    state.approvals.hold_at_host_write_gate(host).await;
    remove_host_for(state, host, OnUnconfirmed::Keep, expected, None).await
}

/// Both host Delete entry points honor a seal already known when the attempt starts.
/// The seal path records the result while the lock still excludes the finisher.
async fn remove_registered_host_locked(
    state: &AppState,
    row: HostRow,
    provisioning: crate::manager::ProvisionLockGuard,
    on_unconfirmed: OnUnconfirmed,
    report: Option<RemovalReport>,
) -> anyhow::Result<()> {
    let host = row.id;
    let failure = report
        .filter(|_| row.kind.removal_deletes_machine())
        .zip(row.kind.environment_provider())
        .map(|(report, provider)| {
            let _ = report.machine.send(provider);
            (report.failure, provider)
        });
    // This is the only seal decision for this attempt. A later listing
    // can reveal a seal while destruction is still running (R-3575J).
    if state.manager.is_sealed(host) {
        return crate::sessions::finish_seal_locked(state, host, provisioning, on_unconfirmed)
            .await;
    }
    let result = forget_host_locked(
        state,
        host,
        &provisioning,
        crate::provisioning::RunTask::Abort,
        on_unconfirmed,
    )
    .await;
    if let (Err(error), Some((send, provider))) = (&result, failure) {
        let _ = send.send((provider, format!("{error:#}"), provisioning));
    }
    result
}

/// Destroy a sealed environment and forget its host: the one path for the
/// user's Delete that sealed it and for the helm finishing a seal it found
/// in a listing or recovered from disk after a restart.
///
/// Re-reads the row under `provisioning`, which the caller holds, and acts
/// only on a host that is session-owned and whose removal deletes its
/// machine: a seal is permanent and closes a supervisor to new sessions,
/// so it is never the reason to destroy anything else. Remember the first
/// attempt before touching the provider. The caller holds the lock until it
/// records the outcome that keeps a failure shown until Retry.
pub(crate) async fn finish_sealed_environment(
    state: &AppState,
    host: HostId,
    provisioning: &crate::manager::ProvisionLockGuard,
    on_unconfirmed: OnUnconfirmed,
) -> anyhow::Result<()> {
    let row = registry_row(state, host).await?;
    if !row.is_session_owned() || !row.kind.removal_deletes_machine() {
        return Err(anyhow::Error::new(crate::SupervisorError::helm(
            farhelm_proto::ErrorKind::Conflict,
            format!(
                "host {host} reported a seal but is not a disposable environment; nothing was \
                 destroyed"
            ),
        )));
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs() as i64);
    state
        .store
        .remember_environment_seal(host, now)
        .await
        .context("remembering the seal before deleting the environment")?;
    forget_host_locked(
        state,
        host,
        provisioning,
        crate::provisioning::RunTask::Abort,
        on_unconfirmed,
    )
    .await
}

/// A timely refusal because containers or images still need this host
/// starts a check for **Forget this host** (R-S6JK2). Only this reply
/// can say a check is running.
///
/// Only the user's own Remove comes through here. An agent's removal
/// ([`remove_host_checked`]) shows the plain reason.
fn removal_refusal(reason: String) -> axum::response::Response {
    let mut response = http_error(anyhow::Error::new(HostStoreError::PlaceStillNeeded(
        format!(
            "{reason} If that machine is gone, Farhelm may be able to forget this host with \
             everything recorded there. It is checking now. If it does not ask, you can choose \
             Remove again to repeat the check. If the SSH connection or remote shell is failing, \
             fix it before deleting containers or recipe images."
        ),
    )));
    let (name, value) = farhelm_proto::ui_channel::HelmMarker::CheckForgetHost.header();
    response
        .headers_mut()
        .insert(name, axum::http::HeaderValue::from_static(value));
    response
}

/// The host's provisioning lock, taken without waiting, or removal's
/// "busy" refusal while a setup, update or uninstall holds it; see
/// [`remove_host`] for why removal never waits.
///
/// An earlier removal of the same host holds the lock too, until it ends.
/// Since removal answers within the host reply bound and goes on after that
/// answer, a retry after a timed-out removal of a machine-deleting host meets
/// this refusal while the first removal is still deleting the machine, so the
/// words name that case alongside the others.
pub(crate) fn provision_lock_or_busy(
    state: &AppState,
    host: HostId,
) -> anyhow::Result<crate::manager::ProvisionLockGuard> {
    state.manager.try_host_provision_lock(host).ok_or_else(|| {
        anyhow::Error::new(crate::SupervisorError::helm(
            farhelm_proto::ErrorKind::Conflict,
            "This host is busy with another operation, such as a setup, update, uninstall, or an \
             earlier removal still in progress. Try again after it finishes."
                .to_owned(),
        ))
    })
}

/// The one removal, shared by the GUI's remove and an agent's approved one:
/// delete the row and its cached sessions, stop its actor, purge the host's
/// provisioning memory and close its localhost tunnels. The caller keeps
/// the provisioning lock for the whole operation and any bookkeeping that
/// depends on its result.
///
/// A Tensorlake host's sandbox is deleted first (D6), in an order that
/// keeps the host's own connection out of the way: the connection is held
/// (no client is routable, no dial runs or starts), then its shared ssh
/// connections are closed, then the sandbox is terminated and the snapshots
/// that go with it (R-ZSN74) are deleted, and that proof lets the store
/// forget the row. The one other way is the user's choice, passed as
/// `on_unconfirmed`, and only after this attempt ended unconfirmed as well.
/// The hold lasts until the actor is stopped with the row. A
/// failure leaves the host listed, releases the hold with a fresh retry, and
/// answers with Tensorlake's reason; removing again picks up where it stopped.
/// Fresh-launch cleanup lends its existing guard here and uses Detach:
/// cancelling that provisioning task would abort its own cleanup midway.
pub(crate) async fn forget_host_locked(
    state: &AppState,
    host: HostId,
    _provisioning: &crate::manager::ProvisionLockGuard,
    run_task: crate::provisioning::RunTask,
    on_unconfirmed: OnUnconfirmed,
) -> anyhow::Result<()> {
    let row = registry_row(state, host).await?;
    let cleared = if row.kind.removal_deletes_machine() {
        state
            .manager
            .hold_connection(host, crate::manager::HostState::Deleting { failure: None })
            .await;
        state
            .manager
            .transport()
            .release_shared_connections(&row)
            .await;
        let result = async {
            let binding = row.environment_binding().ok_or_else(|| {
                anyhow::anyhow!("host {host} has no recorded environment binding")
            })?;
            let provider = state
                .manager
                .providers()
                .get(binding.provider())
                .map_err(|reason| {
                    crate::SupervisorError::helm(farhelm_proto::ErrorKind::Conflict, reason.0.host)
                })?;
            provider.destroy(&binding).await
        }
        .await;
        let unconfirmed = result
            .as_ref()
            .err()
            .and_then(|error| error.downcast_ref::<DeletionUnconfirmed>());
        let forgotten = match (on_unconfirmed, unconfirmed) {
            (OnUnconfirmed::Forget, Some(unconfirmed)) => {
                Some(Cleared::Forgotten(ForgottenByUser::after(unconfirmed)))
            }
            (OnUnconfirmed::Keep, _) | (OnUnconfirmed::Forget, None) => None,
        };
        match result
            .map(Cleared::Destroyed)
            .or_else(|error| forgotten.ok_or(error))
        {
            Ok(cleared) => Some(cleared),
            Err(error) => {
                // The caller records a sealed attempt's failure before releasing the
                // provisioning lock. Releasing the connection hold lets its actor retry.
                state.manager.release_hold(host, true);
                return Err(error);
            }
        }
    } else {
        None
    };
    let stopped = match state
        .provisioning
        .delete_registered_host(host, run_task, cleared.as_ref())
        .await
    {
        Ok(stopped) => stopped,
        Err(error) => {
            // Only a machine-deleting host was held; any other is left as it
            // was. The hold ends with a fresh retry, a sealed host's included
            // (R-TYBE0). A destroyed machine cannot come back through a
            // reconnect. One the user chose to forget may still run, and its
            // host stays listed until it is removed again.
            if cleared.is_some() {
                state.manager.release_hold(host, true);
            }
            return Err(error);
        }
    };
    if let (Some(Cleared::Forgotten(_)), Some(binding)) = (&cleared, &row.tensorlake) {
        // The last place Farhelm names it, for a user who looks for it later.
        tracing::warn!(
            host,
            sandbox = binding.sandbox,
            sandbox_id = binding.sandbox_id,
            "forgot a sandbox no saved key could confirm as deleted, as the user chose"
        );
    }
    tracing::info!(
        host,
        stopped,
        "host removed from the registry and its connection actor stopped"
    );
    Ok(())
}

/// Close what a removed host leaves behind outside the registry and its
/// actor: its sessions' localhost tunnels, and any seal outcome it reported.
///
/// The last step of forgetting a host, by Remove or by an uninstall
/// (`ProvisioningService::delete_registered_host`), or by "Forget this host"
/// for a container host (`environment/forget_host.rs`). The caller must hold
/// `tunnels.mutation`: a removed host has no session that can keep a
/// useful listener, and serializing with listener publication is what keeps
/// an open already in flight from leaving a port behind after the actor and
/// its cached sessions are gone. A configuration import does the same in two
/// parts instead: [`forget_removed_host_seal`] for each removed host, and one
/// close of every tunnel later, still under the gate.
pub(crate) async fn close_removed_host_locked(
    tunnels: &crate::tunnels::TunnelManager,
    manager: &crate::manager::ConnectionManager,
    host: HostId,
) {
    tunnels.close_host_locked(host).await;
    forget_removed_host_seal(manager, host);
}

/// Forget any seal outcome a removed host reported: it is gone, so nothing
/// is left to finish for that seal. Shared by host removal and a
/// configuration import's teardown of each host it removed.
pub(crate) fn forget_removed_host_seal(manager: &crate::manager::ConnectionManager, host: HostId) {
    manager.sealed_outcome(host, None);
}

/// The body of `POST /api/hosts/{id}/adopt`: the identity the user was
/// actually shown when they approved the adoption.
///
/// Not optional, and not merely a confirmation checkbox. An empty-bodied
/// adopt means "adopt whatever this host is reporting right now", which is a
/// different promise than the one the UI made: a re-probe landing between
/// the mismatch being displayed and this request arriving can change the
/// reported identity, so a user shown "adopt install B?" would silently
/// adopt install C. Naming what was approved turns that race into a 409 the
/// client answers by asking again.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AdoptReq {
    /// The `state.reported` value from the `HostView` the decision was made
    /// against.
    pub(crate) reported: String,
}

/// `POST /api/hosts/{id}/adopt` — accept the identity a mismatched host is
/// reporting, purging the superseded identity's cached sessions and ending
/// any automatic-update pause left by its failed uninstall.
///
/// The user-decision half of R-NEN0F's never-silently-merge rule: the helm
/// refuses to merge two installs on its own, and this is the explicit
/// acknowledgment that performs the merge the user chose. If the host no
/// longer needs a decision, return 409. The client gets the current phase
/// and any identities to compare from the host view, so the refusal can
/// explain what changed without quoting those values (R-ZTSHZ).
///
/// The body names the identity that was approved, and the check happens
/// under the manager's own lock (see [`AdoptReq`] and
/// `ConnectionManager::adopt`) — so there is no window between "what the
/// user was shown" and "what gets adopted".
///
/// Can also fail after being offered: a rival entry may claim the very
/// identity being adopted in the window between the mismatch being
/// displayed and this call arriving (409), and the row may have been
/// retargeted since (409). The correct client response to all of these is to
/// re-render the host, which now shows a different decision.
///
/// Every refusal is TYPED at the manager and mapped by `http_error`; this
/// handler makes no precheck of its own. It used to, and that was a race
/// wearing a status code: the check and the adoption were two separate lock
/// holds, so a phase change in between produced a 500 from a path that had
/// just been told the host was fine.
pub(crate) async fn adopt_host(
    State(state): State<Arc<AppState>>,
    AxPath(host): AxPath<HostId>,
    axum::Json(req): axum::Json<AdoptReq>,
) -> impl IntoResponse {
    // `adopt` commits the new identity and then resets the host's status and
    // nudges its actor; the HTTP router owns both so a dropped request cannot
    // stop between them and leave the host stuck on a mismatch it already adopted.
    let previous = state.provisioning.run_before_adopt(host).await;
    match state.manager.adopt(host, &req.reported).await {
        Ok(()) => {
            // The router owns this last step too, even if the caller left during adoption.
            if let Some(run) = previous {
                state
                    .provisioning
                    .clear_on_adopt(host, &run, &req.reported)
                    .await;
            }
            axum::Json(serde_json::json!({})).into_response()
        }
        Err(e) => http_error(e),
    }
}

/// The supervisor and owner shown on the frozen row when the user pressed
/// Take over. Refuse a stale click if another refusal has replaced it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TakeoverRequest {
    pub(crate) host_identity: String,
    pub(crate) owner_revision: String,
}

/// Authorize a single takeover hello and wake the host's existing actor.
pub(crate) async fn take_over_host(
    State(state): State<Arc<AppState>>,
    AxPath(host): AxPath<HostId>,
    axum::Json(request): axum::Json<TakeoverRequest>,
) -> impl IntoResponse {
    match state
        .manager
        .take_over(host, &request.host_identity, &request.owner_revision)
    {
        Ok(()) => axum::Json(serde_json::json!({})).into_response(),
        Err(error) => http_error(error.into()),
    }
}

/// `POST /api/hosts/{id}/retry` — reconnect this host now.
///
/// The "try again" control R-8E8QE's always-visible connection state
/// implies, mapped onto the manager's `user_retry`: drop whatever connection
/// the host has, reload its registry row, and attempt it again from
/// scratch. Dropping a live connection starts a fresh retry window. An
/// already unreachable host gets one immediate attempt before returning
/// to background checks if it is still unreachable (R-AGKEP).
///
/// A retired host has no actor to wake. Retry starts one from the current
/// registry row so a panic cannot leave the host waiting indefinitely for
/// another registry sync.
///
/// The hosts listing reports progress while the host stays unreachable.
/// A repeat press during that dial leaves it running.
///
/// 404 for an unknown id, decided by the manager rather than by a
/// pre-check here: `user_retry` reports whether it found a host, so the two
/// cannot disagree about what "unknown" means.
pub(crate) async fn retry_host(
    State(state): State<Arc<AppState>>,
    AxPath(host): AxPath<HostId>,
) -> impl IntoResponse {
    match state.manager.user_retry(host).await {
        Ok(true) => {
            tracing::info!(host, "host reconnect requested");
            axum::Json(serde_json::json!({})).into_response()
        }
        Ok(false) => http_error(anyhow::Error::new(HostStoreError::HostNotFound(host))),
        Err(e) => http_error(e),
    }
}

/// Read one host's cached Podman check without contacting the host, so the
/// answer never waits on it. `POST` on the same path asks for a fresh check
/// in the background ([`refresh_podman_probe`]).
pub(crate) async fn podman_probe(
    State(state): State<Arc<AppState>>,
    AxPath(host): AxPath<HostId>,
) -> axum::response::Response {
    let result = async {
        let rows = state.store.list_hosts().await?;
        let row = rows
            .iter()
            .find(|row| row.id == host)
            .ok_or_else(|| anyhow::Error::new(HostStoreError::HostNotFound(host)))?;
        state.podman_places.view(row, &rows)
    }
    .await;
    match result {
        Ok(view) => axum::Json(view).into_response(),
        Err(error) => http_error(error),
    }
}

/// Refresh one requested place in the background. Repeated requests join the
/// existing attempt and never start synchronous fleet-wide work.
pub(crate) async fn refresh_podman_probe(
    State(state): State<Arc<AppState>>,
    AxPath(host): AxPath<HostId>,
) -> axum::response::Response {
    match state.podman_places.refresh(state.store.clone(), host).await {
        Ok(()) => axum::http::StatusCode::ACCEPTED.into_response(),
        Err(error) => http_error(error),
    }
}

/// Turn lingering on for a container host's account: the button beside the
/// warning that sessions there may end at logout (R-8A4M7).
///
/// It waits on the host, so it answers within the host reply bound
/// (R-JC44E, R-A7P8K). Past that the work carries on: a late success still starts the
/// check that can clear the warning, and a late refusal goes to the helm's log.
/// The reply can say no more than "may", since by
/// then nobody knows which it will be.
pub(crate) async fn enable_lingering(
    State(state): State<Arc<AppState>>,
    AxPath(host): AxPath<HostId>,
    axum::Json(request): axum::Json<farhelm_proto::ui_channel::EnableLingeringRequest>,
) -> axum::response::Response {
    let work = async move {
        match state
            .podman_places
            .enable_lingering(&state.store, host, &request.target)
            .await
        {
            Ok(()) => axum::http::StatusCode::NO_CONTENT.into_response(),
            Err(error) => http_error(error),
        }
    };
    crate::sessions::within_host_reply_bound_saying(
        work,
        format!(
            "The host did not answer within {} seconds. It may still turn lingering on. If the \
             next check confirms it, this warning will disappear.",
            crate::sessions::HOST_REPLY_BOUND.as_secs()
        ),
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::{
        HostStateView, KnownManager, RefreshView, registry_row, unrecorded_machine_message,
    };

    /// A Tailscale host whose name no longer matches can't be reached to delete its containers. Without a recorded
    /// machine its address can't be corrected either, so the refusal suggests a possible remedy.
    ///
    /// Spec (R-S6JK2): refusing the address change of a Tailscale host with no recorded machine adds that renaming the
    /// machine in Tailscale to the saved name makes it reachable, naming the short name alone when a login or a full
    /// DNS name was saved. A host saved by IP address has no such name, and an ordinary SSH host is not found through
    /// Tailscale, so neither says it. This checks the advice, which has the known limits in R-S6JK2.
    #[farhelm_testtrace::test]
    async fn an_unrecorded_machine_keeps_its_address_and_names_the_tailscale_rename() {
        let directory = tempfile::tempdir().unwrap();
        let store = crate::store::HelmStore::open(&directory.path().join("helm.db"))
            .await
            .unwrap();
        let read = async |host| {
            let rows = store.list_hosts().await.unwrap();
            rows.into_iter().find(|row| row.id == host).unwrap()
        };
        for (destination, tailscale, name) in [
            ("dev", true, Some("dev")),
            ("me@build.tail1.ts.net", true, Some("build")),
            ("100.64.0.7", true, None),
            ("fd7a:115c:a1e0::7", true, None),
            ("plain", false, None),
        ] {
            let host = store.add_ssh_host(destination, None, None).await.unwrap();
            if tailscale {
                assert!(
                    store
                        .set_ssh_tailscale(&read(host).await, true)
                        .await
                        .unwrap()
                );
            }
            let plain = "Containers or recipe images need this host, and Farhelm hasn't recorded which machine \
                         and account it uses, so it can't confirm that the new address reaches them.";
            let expected = match name {
                Some(name) => format!(
                    "{plain} If Farhelm can't reach this host because Tailscale lists it under a different name, \
                     renaming the machine to \"{name}\" in Tailscale makes it reachable again, as long as no other \
                     machine uses that name."
                ),
                None => plain.into(),
            };
            assert_eq!(
                unrecorded_machine_message(&read(host).await),
                expected,
                "{destination}"
            );
        }
    }

    /// Hosts uses the actor's observation, diagnosis and attribution so an
    /// older registry read cannot credit a later pause to Farhelm.
    #[farhelm_testtrace::test]
    fn a_suspended_view_preserves_the_actors_confirmation() {
        use crate::manager::HostState;
        let suspended = HostState::Suspended {
            observed_at: 20,
            suspension: None,
            resume_failed: Some("restore failed".into()),
        };
        let expected = |by_farhelm| HostStateView::Suspended {
            observed_at: 20,
            suspended_by_farhelm_at: by_farhelm,
            suspend_cause: if by_farhelm.is_some() {
                farhelm_proto::SuspendCause::Idle
            } else {
                farhelm_proto::SuspendCause::Unknown
            },
            resume_failed: Some("restore failed".into()),
        };
        assert_eq!(HostStateView::from(&suspended), expected(None));
        let confirmed = HostState::Suspended {
            observed_at: 20,
            suspension: Some(crate::store::EnvironmentSuspension {
                at: 30,
                cause: farhelm_proto::SuspendCause::Idle,
            }),
            resume_failed: Some("restore failed".into()),
        };
        assert_eq!(HostStateView::from(&confirmed), expected(Some(30)));
    }
    use crate::rest_harness::{self, FleetBuilder, Harness, HostScript};
    use axum::http::StatusCode;
    use serde_json::Value;
    use std::sync::Arc;

    /// Spec: [`HostStateView::phase`] answers, for every variant, exactly
    /// the string the serializer puts in the `phase` tag.
    ///
    /// This is the guard that lets `phase()` exist at all. Its docstring
    /// admits to being a third copy of one vocabulary — the manager's
    /// `HostState::phase`, the serde renames, and itself — and a copy is
    /// only safe while something compares it to the original. Without this
    /// test, a renamed phase would reach the client under its new word and
    /// reach an agent under its old one, with both sides looking correct.
    #[farhelm_testtrace::test]
    fn phase_matches_the_serialized_tag() {
        for state in [
            HostStateView::Connecting {
                attempt: 1,
                stage: crate::manager::ConnectionStage::WaitingToConnect,
                last_error: None,
            },
            HostStateView::Unreachable {
                cause: "transport-failure".to_string(),
                last_error: "no route".to_string(),
            },
            HostStateView::Connected {
                identity: None,
                build_version: "0.0.0".to_string(),
                old_version: true,
                newer_version: false,
                refresh: RefreshView::Pending,
            },
            HostStateView::VersionSkew {
                peer_protocol: 1,
                peer_build: "0.0.0".to_string(),
                our_protocol: 2,
                our_build: "0.0.1".to_string(),
                remediation: "upgrade".to_string(),
                other_manager: None,
            },
            HostStateView::IdentityMismatch {
                recorded: "a".to_string(),
                reported: "b".to_string(),
            },
            HostStateView::SignInNeeded,
            HostStateView::OwnedElsewhere {
                host_identity: "a".into(),
                suspending_observed_at: None,
                owner: farhelm_proto::HelmOwnerRefusal {
                    tag: "ab12".into(),
                    owner_revision: "owner-1".into(),
                    connected: true,
                    last_connected_at: 1,
                },
            },
            HostStateView::IdentityUnverified {
                recorded: "a".to_string(),
            },
            HostStateView::Duplicate {
                twin: 1,
                identity: "a".to_string(),
            },
            HostStateView::EnvironmentChanging {
                starting: false,
                direction: farhelm_proto::LifecycleDirection::Suspending,
                requested_at: Some(1),
                observed_at: None,
            },
            HostStateView::EnvironmentChanging {
                starting: false,
                direction: farhelm_proto::LifecycleDirection::Resuming,
                requested_at: Some(2),
                observed_at: None,
            },
            HostStateView::Suspended {
                observed_at: 1,
                suspended_by_farhelm_at: None,
                suspend_cause: farhelm_proto::SuspendCause::Unknown,
                resume_failed: None,
            },
            HostStateView::Retired {
                reason: "removed".to_string(),
            },
            HostStateView::Stopped { start_failed: None },
            HostStateView::Deleting { failure: None },
        ] {
            let encoded = serde_json::to_value(&state).unwrap();
            assert_eq!(
                encoded["phase"],
                state.phase(),
                "the phase word and the wire tag disagree for {state:?}"
            );
        }
    }

    /// A failed dial must neither hide a billable machine nor keep counting
    /// one the provider says is gone. A transition invalidates either answer.
    #[farhelm_testtrace::test]
    fn running_state_distinguishes_connection_evidence_from_provider_status() {
        use super::{EnvironmentStatus as Status, HostState, RefreshHealth, running_state};
        use farhelm_proto::EnvironmentRunningState::{NotRunning, Running, Uncertain};

        let refused = HostState::IdentityMismatch {
            recorded: "old".into(),
            reported: "new".into(),
        };
        assert_eq!(running_state(&refused, None, false), NotRunning);
        assert_eq!(running_state(&refused, None, true), Uncertain);
        // The previous phase stays visible while a re-probe dials.
        let previous = HostState::Suspended {
            observed_at: 1,
            suspension: None,
            resume_failed: None,
        };
        assert_eq!(running_state(&previous, None, true), Uncertain);
        assert_eq!(
            running_state(&previous, Some(&Status::Running), true),
            Running
        );
        for (status, expected) in [
            (Status::Running, Running),
            (Status::Unknown("unrecognized".into()), Uncertain),
            (Status::Changing("starting".into()), Uncertain),
            (Status::Suspending, Uncertain),
            (
                Status::Suspended {
                    resume_failed: Some("failed".into()),
                },
                NotRunning,
            ),
            (Status::Stopped, NotRunning),
            (Status::Missing("gone".into()), NotRunning),
        ] {
            // Even if the registry read lacks evidence of a create, it
            // cannot overrule a provider answer in the actor snapshot.
            for recorded in [false, true] {
                assert_eq!(
                    running_state(&refused, Some(&status), recorded),
                    expected,
                    "{status:?}, recorded={recorded}"
                );
            }
        }
        let connected = HostState::Connected {
            identity: None,
            build_version: "test".into(),
            last_refresh: RefreshHealth::Ok { sessions: 0 },
        };
        assert_eq!(running_state(&connected, None, true), Running);
        let deleting = HostState::Deleting {
            failure: Some("failed".into()),
        };
        assert_eq!(
            running_state(&deleting, Some(&Status::Running), true),
            Uncertain
        );
    }

    /// When the provider reports a suspension in progress, the UI needs the time
    /// we noticed it. The provider need not tell us who initiated the change.
    #[farhelm_testtrace::test]
    fn observed_suspension_projects_with_no_request_time() {
        let state = super::HostState::EnvironmentChanging {
            starting: false,
            direction: farhelm_proto::LifecycleDirection::Suspending,
            requested_at: None,
            observed_at: Some(42),
        };
        assert_eq!(
            super::running_state(&state, Some(&super::EnvironmentStatus::Running), true),
            farhelm_proto::EnvironmentRunningState::Uncertain
        );
        assert_eq!(
            serde_json::to_value(HostStateView::from(&state)).unwrap(),
            serde_json::json!({
                "phase": "environment-changing",
                "starting": false,
                "direction": "suspending",
                "requested_at": null,
                "observed_at": 42,
            })
        );
    }

    /// Retry can discover a suspension without reaching the supervisor.
    /// Keep the observation alongside the refusal so the UI can withhold
    /// lifecycle actions and still identify the supervisor and owner
    /// revision for Take over.
    #[farhelm_testtrace::test]
    fn observed_suspension_preserves_the_ownership_refusal() {
        let owner = farhelm_proto::HelmOwnerRefusal {
            tag: "ab12".into(),
            owner_revision: "owner-1".into(),
            connected: true,
            last_connected_at: 1,
        };
        let state = super::HostState::OwnedElsewhere {
            host_identity: "a".into(),
            owner: owner.clone(),
            suspending_observed_at: Some(42),
        };
        assert_eq!(
            serde_json::to_value(HostStateView::from(&state)).unwrap(),
            serde_json::json!({
                "phase": "owned-elsewhere",
                "host_identity": "a",
                "owner": owner,
                "suspending_observed_at": 42,
            })
        );
    }

    /// The app names another Farhelm that manages a host before the user
    /// updates it (R-B6TC1), and can only do so from this field. Specified: a
    /// version refusal carries the other Farhelm's tag, and leaves the field
    /// out both for this Farhelm's own host and when nothing is known.
    #[farhelm_testtrace::test]
    fn a_version_refusal_names_only_another_farhelm() {
        for (known_manager, expected) in [
            (None, None),
            (Some(KnownManager::ThisFarhelm), None),
            (Some(KnownManager::Other("ab12".into())), Some("ab12")),
        ] {
            let state = super::HostState::VersionSkew {
                peer_protocol: 1,
                peer_build: "1.0.0".into(),
                our_protocol: 2,
                our_build: "2.0.0".into(),
                remediation: "update the host".into(),
                known_manager,
                identity_unexpected: true,
            };
            let mut json = serde_json::json!({
                "phase": "version-skew",
                "peer_protocol": 1,
                "peer_build": "1.0.0",
                "our_protocol": 2,
                "our_build": "2.0.0",
                "remediation": "update the host",
            });
            if let Some(tag) = expected {
                json["other_manager"] = tag.into();
            }
            assert_eq!(
                serde_json::to_value(HostStateView::from(&state)).unwrap(),
                json
            );
        }
    }

    /// Explicit lifecycle intent must survive projection without suspension
    /// metadata: clients may only claim Suspended after vendor confirmation.
    /// Pin the Unix-ms request time and both directions. Starting a stopped
    /// machine must stay distinguishable from resuming paused processes.
    #[farhelm_testtrace::test]
    fn environment_lifecycle_intent_projects_without_claiming_suspension() {
        use crate::manager::HostState;
        use farhelm_proto::LifecycleDirection;
        for (direction, word, starting) in [
            (LifecycleDirection::Suspending, "suspending", false),
            (LifecycleDirection::Resuming, "resuming", false),
            (LifecycleDirection::Resuming, "resuming", true),
        ] {
            let state = HostState::EnvironmentChanging {
                starting,
                direction,
                requested_at: Some(1_700_000_000_000),
                observed_at: None,
            };
            let view = HostStateView::from(&state);
            assert_eq!(state.phase(), view.phase());
            assert_eq!(
                serde_json::to_value(&view).unwrap(),
                serde_json::json!({
                    "phase": "environment-changing",
                    "starting": starting,
                    "direction": word,
                    "requested_at": 1_700_000_000_000_i64,
                    "observed_at": null,
                })
            );
            assert_eq!(
                serde_json::from_value::<LifecycleDirection>(serde_json::json!(word)).unwrap(),
                direction
            );
        }
    }

    /// The host list distinguishes the two stopped-supervisor remedies from
    /// other failures. The desktop app uses shared constants, so its own
    /// tests cannot notice the labels changing. The labels are
    /// spelled out here rather than taken from `farhelm_proto::http` so that
    /// editing the shared constant fails this test instead of silently changing
    /// what the API sends.
    #[farhelm_testtrace::test]
    fn unreachable_causes_serialize_to_their_wire_labels() {
        use crate::manager::{HostState, UnreachableCause};
        for (cause, label) in [
            (
                UnreachableCause::LocalSupervisorNotRunning,
                "local-supervisor-not-running",
            ),
            (
                UnreachableCause::RemoteSupervisorStopped,
                "remote-supervisor-stopped",
            ),
            (UnreachableCause::TransportFailure, "transport-failure"),
        ] {
            let state = HostState::Unreachable {
                cause,
                last_error: "no route".to_string(),
            };
            let encoded = serde_json::to_value(HostStateView::from(&state)).unwrap();
            assert_eq!(encoded["cause"], label);
        }
    }

    /// Build age is advisory and follows SemVer precedence rather than
    /// lexical ordering: prereleases sort before the final release, build
    /// metadata does not change precedence, and malformed values stay
    /// unknown instead of being classified as old.
    ///
    /// Every version here is hypothetical and passed explicitly as both
    /// sides of the comparison. Earlier revisions compared literals against
    /// the compiled build stamp, and each release bump that moved the stamp
    /// past a literal failed the release gate (v0.15.0-rc.1 was lost to it).
    #[farhelm_testtrace::test]
    fn connected_build_age_uses_semver_and_tolerates_unknown_values() {
        use super::build_is_older;
        assert!(build_is_older("1.0.0-rc.1", "1.0.0-rc.2"));
        assert!(build_is_older("1.0.0-rc.2", "1.0.0"));
        assert!(build_is_older("1.9.0", "1.10.0"));
        assert!(!build_is_older("1.0.0", "1.0.0-rc.2"));
        assert!(!build_is_older("1.0.0-rc.2+other-build", "1.0.0-rc.2"));
        assert!(!build_is_older("1.0.0", "1.0.0"));
        assert!(!build_is_older("peer-build", "1.0.0"));
        assert!(!build_is_older("1.0.0", "helm-build"));
    }

    /// The newer-than order is the exact mirror of the older-than one, unknown
    /// included.
    ///
    /// Why it matters: it decides the "too new" label and Update's refusal
    /// to downgrade a host, so it must agree with `build_is_older` on every
    /// pair, and an unparsable build must never read as newer (that would
    /// refuse Update on every development build). Specified: a later release,
    /// a release after its own prerelease, and a numerically larger minor are
    /// newer; equal builds, differing build metadata and unparsable builds
    /// are not, and nothing is newer than a development helm (`0.0.0-*`).
    #[farhelm_testtrace::test]
    fn the_newer_than_order_mirrors_the_older_than_one() {
        use super::build_is_newer;
        assert!(build_is_newer("1.0.0-rc.2", "1.0.0-rc.1"));
        assert!(build_is_newer("1.0.0", "1.0.0-rc.2"));
        assert!(build_is_newer("1.10.0", "1.9.0"));
        assert!(!build_is_newer("1.0.0", "1.0.0"));
        assert!(!build_is_newer("1.0.0-rc.2+other-build", "1.0.0-rc.2"));
        assert!(!build_is_newer("peer-build", "1.0.0"));
        assert!(!build_is_newer("1.0.0", "helm-build"));
        assert!(
            !build_is_newer("1.0.0", "0.0.0-unreleased"),
            "a development helm has no release order to call a host newer from"
        );
    }

    /// The two advisory flags of a connected host come from the two
    /// orderings, against the helm's build.
    ///
    /// Why it matters: this is where `newer_version` reaches the hosts
    /// response, and every test binary is a development build, for which the
    /// real wiring always reports `false`; testing the helper with a release
    /// build is the only check that a newer peer is flagged. Specified: a
    /// newer peer is newer only, an older one older only, an equal one
    /// neither.
    #[farhelm_testtrace::test]
    fn a_connected_hosts_version_flags_follow_both_orderings() {
        use super::version_flags;
        assert_eq!(version_flags("2.0.0", "1.0.0"), (false, true));
        assert_eq!(version_flags("0.9.0", "1.0.0"), (true, false));
        assert_eq!(version_flags("1.0.0", "1.0.0"), (false, false));
    }

    /// Issue one request against the harness's real router and return the
    /// status plus the body — decoded as JSON where it is JSON, and as its
    /// own text where it is a refusal (which is prose, per R-0GZCQ's
    /// requirement that errors be readable).
    async fn call(
        harness: &Harness,
        method: &str,
        uri: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value, String) {
        let mut builder = axum::http::Request::builder()
            .method(method)
            .uri(uri)
            .header("host", "127.0.0.1:7433");
        let request = match body {
            Some(body) => {
                builder = builder.header("content-type", "application/json");
                builder
                    .body(axum::body::Body::from(body.to_string()))
                    .unwrap()
            }
            None => builder.body(axum::body::Body::empty()).unwrap(),
        };
        let response = tower::ServiceExt::oneshot(harness.router(), request)
            .await
            .unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let text = String::from_utf8_lossy(&bytes).into_owned();
        let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, json, text)
    }

    /// A helm with just its reserved local row, connected — the starting
    /// point for every host-management test, since add/edit/remove are all
    /// about what happens AROUND the local row.
    async fn lone_local_helm() -> Harness {
        let harness = FleetBuilder::new()
            .await
            .local(HostScript {
                identity: Some("identity-local".to_string()),
                ..HostScript::default()
            })
            .await
            .start()
            .await;
        let local = rest_harness::local_id(&harness.store).await;
        harness.await_refreshed(local).await;
        harness
    }

    /// A destination with a different user catches a name derived from SSH.
    /// Both the hosts list and the session rows must agree with the store
    /// about which name an alias would hide or expose.
    #[farhelm_testtrace::test]
    async fn an_environment_uses_its_resource_name_for_display_and_alias_collisions() {
        let harness = lone_local_helm().await;
        let store = &harness.store;
        let local = rest_harness::local_id(store).await;
        let host = store
            .register_session_sandbox(crate::store::NewTensorlakeHost {
                destination: "route@owned.sandbox.tensorlake.ai".into(),
                entry: Default::default(),
                sandbox: "owned".into(),
                recipe: "test-recipe".into(),
                resources: farhelm_proto::tensorlake::recipes::RecipeSize {
                    cpus: 1,
                    memory_gb: 1,
                    disk_gb: 10,
                },
            })
            .await
            .unwrap();
        harness.manager.sync_registry().await.unwrap();
        let snapshot = harness
            .manager
            .snapshots()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        assert_eq!(
            snapshot.destination.as_deref(),
            Some("route@owned.sandbox.tensorlake.ai")
        );
        assert_eq!(snapshot.alias, None);
        assert_eq!(snapshot.display_name(), "owned");
        let (status, body, text) = call(&harness, "GET", "/api/hosts", None).await;
        assert_eq!(status, StatusCode::OK, "{text}");
        let owned = body["hosts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["id"] == host)
            .unwrap();
        assert_eq!(owned["environment"]["name"], "owned");
        assert_eq!(owned["name"], "owned");

        let taken = |err: anyhow::Error| {
            assert!(
                matches!(err.downcast_ref::<crate::store::HostStoreError>(),
                Some(crate::store::HostStoreError::AliasTaken(name)) if name == "owned"),
                "{err:#}"
            );
        };
        taken(store.update_alias(local, Some("owned")).await.unwrap_err());
        assert!(store.update_alias(host, Some("Builder")).await.unwrap());
        assert!(store.update_alias(local, Some("owned")).await.unwrap());
        taken(store.update_alias(host, None).await.unwrap_err());
    }

    /// Ownership must remain available offline without hiding the resource
    /// from Hosts. Exercise the ordinary manager and authenticated HTTP route,
    /// retaining both the owned sandbox and the local row through suspension.
    /// A legacy install without create records can still be billing until
    /// the provider confirms suspension.
    #[farhelm_testtrace::test]
    async fn session_owned_hosts_stay_listed_with_offline_manager_metadata() {
        let harness = lone_local_helm().await;
        let host = harness
            .store
            .register_session_sandbox(crate::store::NewTensorlakeHost {
                destination: "owned@owned.sandbox.tensorlake.ai".into(),
                entry: crate::store::NewHostEntry::new(Some("Owned sandbox")).unwrap(),
                sandbox: "owned".into(),
                recipe: "test-recipe".into(),
                resources: farhelm_proto::tensorlake::recipes::RecipeSize {
                    cpus: 1,
                    memory_gb: 1,
                    disk_gb: 10,
                },
            })
            .await
            .unwrap();
        harness.manager.sync_registry().await.unwrap();
        let pending = harness.manager.status(host).unwrap();
        assert!(pending.is_session_owned);
        assert!(
            pending.client.is_none(),
            "premise: no sandbox has been provisioned or dialed"
        );
        // Park the actor without an observation so no status check can
        // mask the difference between a registration and an installation.
        let offline = crate::manager::HostState::IdentityMismatch {
            recorded: "old".into(),
            reported: "new".into(),
        };
        assert!(harness.manager.hold_connection(host, offline).await);
        let assert_running_state = async |expected: &str| {
            let (status, body, text) = call(&harness, "GET", "/api/hosts", None).await;
            assert_eq!(status, StatusCode::OK, "{text}");
            let hosts = body["hosts"].as_array().unwrap();
            let owned = hosts.iter().find(|row| row["id"] == host).unwrap();
            assert_eq!(owned["environment"]["running_state"], expected, "{text}");
        };
        assert_running_state("not_running").await;
        assert!(
            harness
                .store
                .admit_tensorlake_install(host, "/fixture/farhelm", "/fixture/state")
                .await
                .unwrap()
        );
        assert_running_state("uncertain").await;
        let suspended = crate::manager::HostState::Suspended {
            observed_at: 100,
            suspension: None,
            resume_failed: None,
        };
        assert!(
            harness
                .manager
                .hold_connection(host, suspended.clone())
                .await
        );
        let status = harness.manager.status(host).unwrap();
        assert!(status.is_session_owned);
        assert!(status.client.is_none());
        assert_eq!(status.state, suspended);
        let snapshots = harness.manager.snapshots();
        assert_eq!(snapshots.len(), 2);
        assert!(
            snapshots
                .iter()
                .find(|row| row.id == host)
                .unwrap()
                .is_session_owned
        );
        let local = rest_harness::local_id(&harness.store).await;
        assert!(!harness.manager.status(local).unwrap().is_session_owned);
        let (status, body, text) = call(&harness, "GET", "/api/hosts", None).await;
        assert_eq!(status, StatusCode::OK, "{text}");
        let hosts = body["hosts"].as_array().unwrap();
        assert_eq!(hosts.len(), 2);
        let owned = hosts.iter().find(|row| row["id"] == host).unwrap();
        assert_eq!(owned["is_session_owned"], true);
        assert_eq!(owned["kind"], "tensorlake");
        assert!(owned.get("tensorlake").is_none());
        assert_eq!(owned["environment"]["name"], "owned");
        assert_eq!(owned["environment"]["size"]["disk_gb"], 10);
        assert_eq!(owned["environment"]["running_state"], "not_running");
        assert_eq!(owned["state"]["phase"], "suspended");
        assert_eq!(
            hosts.iter().find(|row| row["id"] == local).unwrap()["is_session_owned"],
            false
        );
    }

    /// The list must always contain the helm's own machine, named as
    /// itself, with no destination and no management affordances implied.
    ///
    /// R-FMHRZ: the registry always has one local row for the machine
    /// running the helm, created at open if absent and never registered,
    /// retargeted or removed through the management API. Asserted on the
    /// JSON because that is what a hosts panel decodes.
    #[farhelm_testtrace::test]
    async fn the_local_host_is_always_listed_and_carries_no_destination() {
        let harness = lone_local_helm().await;
        let (status, body, _) = call(&harness, "GET", "/api/hosts", None).await;
        assert_eq!(status, StatusCode::OK);

        let hosts = body["hosts"].as_array().expect("hosts is an array");
        assert_eq!(hosts.len(), 1, "a fresh registry has exactly the local row");
        let local = &hosts[0];
        assert_eq!(local["kind"], "local");
        assert_eq!(local["destination"], Value::Null);
        assert_eq!(local["name"], "this machine");
        assert_eq!(
            local["identity"], "identity-local",
            "the identity comes from the registry, which learns it at first contact"
        );
        assert_eq!(local["state"]["phase"], "connected");
        assert_eq!(
            local["state"]["refresh"]["status"], "ok",
            "a connected host reports how its last cache refresh went"
        );
    }

    /// The hosts view publishes the CONNECTION token, and a reconnection
    /// changes it.
    ///
    /// Spec: every host row carries `incarnation`, equal to what the manager
    /// has published for that host, and a host that drops and comes back
    /// carries a larger one.
    ///
    /// The UI's provisioning panel binds a displayed plan to this token so a
    /// plan prepared against one connection is not left actionable on the
    /// next; the change-on-reconnect half is what makes that binding mean
    /// anything.
    #[farhelm_testtrace::test]
    async fn the_hosts_view_publishes_the_connection_token() {
        let harness = lone_local_helm().await;
        let local = rest_harness::local_id(&harness.store).await;

        let (status, body, _) = call(&harness, "GET", "/api/hosts", None).await;
        assert_eq!(status, StatusCode::OK);
        let before = body["hosts"][0]["incarnation"]
            .as_u64()
            .expect("every host row carries the connection it is on");
        assert_eq!(
            before,
            harness
                .manager
                .status(local)
                .expect("the local host has an actor")
                .incarnation,
            "the published number is the one a claim is validated against, not a second counter"
        );
        assert!(
            before > 0,
            "a connected host is on some connection; 0 means never connected"
        );

        harness.fleet.kill_connection(local);
        harness.await_refreshed_after(local, before).await;

        let (_, body, _) = call(&harness, "GET", "/api/hosts", None).await;
        let after = body["hosts"][0]["incarnation"]
            .as_u64()
            .expect("still a number");
        assert!(
            after > before,
            "a reconnection is a different connection ({before} then {after}), and a client \
             holding the old number must be refused rather than served"
        );
    }

    /// Adding a host ALWAYS registers it, and the connection state — not
    /// the request's status — is what says whether anything answered.
    ///
    /// This is the property that makes the registry meaningful for a
    /// machine that is simply switched off when it is added, and it is what
    /// `--ensure-hosts` depends on: a startup floor that only registered
    /// reachable hosts would guarantee nothing.
    #[farhelm_testtrace::test]
    async fn adding_a_host_that_is_down_still_registers_it() {
        let harness = lone_local_helm().await;
        // Down BEFORE the POST, which is the case that matters: a host
        // scripted down only afterwards would have connected first, so the
        // registration would prove nothing about a machine that was
        // switched off at the moment it was added. The id is not known
        // until the POST answers, so the script is planted against the id
        // the registry is about to mint.
        harness.fleet.take_down_next_host();

        let (status, body, text) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@switched-off" })),
        )
        .await;
        assert_eq!(
            status,
            StatusCode::OK,
            "a host that answers nothing is registered anyway: {text}"
        );
        let id = body["id"].as_i64().expect("the new host's id");
        assert_eq!(body["kind"], "ssh");
        assert_eq!(body["destination"], "user@switched-off");
        assert_eq!(
            body["name"], "user@switched-off",
            "an ssh host is named by the destination it was registered at"
        );
        assert_eq!(
            body["identity"],
            Value::Null,
            "a host that has never been reached has no identity to report"
        );

        harness
            .await_state(id, |state| state.phase() == "unreachable-reprobing")
            .await;
        let (_, body, _) = call(&harness, "GET", "/api/hosts", None).await;
        let added = body["hosts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|host| host["id"] == id)
            .expect("the added host is in the list");
        assert_eq!(added["state"]["phase"], "unreachable-reprobing");
        assert!(
            added["state"]["last_error"].is_string(),
            "an unreachable host carries the transport's own words: {added}"
        );
    }

    /// The registry's refusals must reach the caller as the statuses their
    /// meanings imply, not all as one generic failure.
    ///
    /// Each of these is a different thing for a UI to say: fix what you
    /// typed (400), that address is already registered (409), that row
    /// cannot be changed at all (409), there is no such host (404). Pinned
    /// together because they share one mapping (`http_error`'s
    /// `HostStoreError` arm) and a regression there would move all of them
    /// at once.
    #[farhelm_testtrace::test]
    async fn host_management_refusals_map_to_their_own_statuses() {
        let harness = lone_local_helm().await;
        let local = rest_harness::local_id(&harness.store).await;
        let (_, first, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@taken" })),
        )
        .await;
        let taken = first["id"].as_i64().unwrap();

        // The registry's address checks surface as client errors before
        // the helm tries to connect to a newly entered address.
        for unusable in [
            // Option-shaped: ssh's own getopt would read it as an option.
            "-oProxyCommand=touch /tmp/pwned",
            "",
            "podman:container",
            "user@build:2222",
            // Embedded NUL: argv is NUL-terminated, so a destination
            // carrying one is either an opaque spawn failure or — worse —
            // silently truncated, registering one address and dialing
            // another.
            "good.example\u{0}evil.example",
        ] {
            let (status, _, text) = call(
                &harness,
                "POST",
                "/api/hosts",
                Some(serde_json::json!({ "ssh": unusable })),
            )
            .await;
            assert_eq!(
                status,
                StatusCode::BAD_REQUEST,
                "{unusable:?} must be refused at the registry boundary: {text}"
            );
        }

        // The same rule on the EDIT path: a registry that validated only
        // one of its two writers would be validating nothing.
        let (status, _, text) = call(
            &harness,
            "POST",
            &format!("/api/hosts/{taken}/destination"),
            Some(serde_json::json!({ "ssh": "good.example\u{0}evil.example" })),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{text}");

        let (status, _, text) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@taken" })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{text}");

        // The reserved local row is not user management surface at all.
        let (status, _, text) =
            call(&harness, "DELETE", &format!("/api/hosts/{local}"), None).await;
        assert_eq!(status, StatusCode::CONFLICT, "{text}");
        let (status, _, text) = call(
            &harness,
            "POST",
            &format!("/api/hosts/{local}/destination"),
            Some(serde_json::json!({ "ssh": "user@nope" })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{text}");

        // Every verb that names a host must answer 404 for an id nothing
        // holds — a well-formed request against a host that is not there,
        // which is a different thing from a malformed one. Adopt carries a
        // well-formed body here for exactly that reason: its extractor runs
        // before the handler, so an empty body would test the extractor
        // rather than the lookup.
        for (method, uri, body) in [
            ("DELETE", "/api/hosts/9999".to_string(), None),
            (
                "POST",
                "/api/hosts/9999/adopt".to_string(),
                Some(serde_json::json!({ "reported": "anything" })),
            ),
            ("POST", "/api/hosts/9999/retry".to_string(), None),
        ] {
            let (status, _, text) = call(&harness, method, &uri, body).await;
            assert_eq!(
                status,
                StatusCode::NOT_FOUND,
                "{method} {uri} must 404 for a host nothing holds: {text}"
            );
        }

        // Retry on a host that DOES exist is accepted — the 404s above are
        // about the id, not about the verb being unimplemented.
        let (status, _, text) =
            call(&harness, "POST", &format!("/api/hosts/{taken}/retry"), None).await;
        assert_eq!(status, StatusCode::OK, "{text}");
    }

    /// Spec: while a setup or Update holds a host's provisioning lock, a
    /// destination change and an alias change each answer within the host
    /// reply bound (504, saying the change waits for the setup or update), and
    /// both still land once the lock is released. A change the registry would
    /// refuse anyway (another host's destination) is refused at once instead,
    /// never answered as waiting.
    ///
    /// Why: R-F39XV lets registry edits wait for an install or update, which
    /// runs for minutes, but the GUI's channel admits one command at a time
    /// and resets the window when one stays unanswered for 30 seconds. And a
    /// refusal that came only after the run would reach nobody, since the 504
    /// went out long before. The held lock stands in for the run, which holds
    /// it from start to finish; the paused clock makes the bound exact, and the
    /// outer timeouts turn a missing bound into a failure rather than a hang.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn registry_edits_behind_a_running_setup_answer_within_the_bound_and_land_after() {
        let harness = lone_local_helm().await;
        let mut hosts = Vec::new();
        for destination in ["user@busy", "user@other"] {
            let (_, added, _) = call(
                &harness,
                "POST",
                "/api/hosts",
                Some(serde_json::json!({ "ssh": destination })),
            )
            .await;
            let host = added["id"].as_i64().unwrap();
            harness.await_refreshed(host).await;
            hosts.push(host);
        }
        let host = hosts[0];
        let run = harness.manager.host_provision_lock(host).await;
        let bounded = |method, uri: String, body| {
            let harness = &harness;
            async move {
                tokio::time::timeout(
                    crate::sessions::HOST_REPLY_BOUND + std::time::Duration::from_secs(5),
                    call(harness, method, &uri, Some(body)),
                )
                .await
                .expect("the route answered within the host reply bound")
            }
        };

        let (status, _, text) = bounded(
            "POST",
            format!("/api/hosts/{host}/destination"),
            serde_json::json!({ "ssh": "user@other" }),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{text}");
        assert!(
            text.contains("user@other"),
            "the duplicate-destination refusal: {text}"
        );
        let (status, _, text) = bounded(
            "POST",
            format!("/api/hosts/{host}/destination"),
            serde_json::json!({ "ssh": "user@moved" }),
        )
        .await;
        assert_eq!(status, StatusCode::GATEWAY_TIMEOUT, "{text}");
        assert!(
            text.contains("new destination") && text.contains("setup or update"),
            "{text}"
        );
        let (status, _, text) = bounded(
            "POST",
            format!("/api/hosts/{host}/alias"),
            serde_json::json!({ "alias": "Busy box" }),
        )
        .await;
        assert_eq!(status, StatusCode::GATEWAY_TIMEOUT, "{text}");
        assert!(
            text.contains("new name") && text.contains("setup or update"),
            "{text}"
        );
        let row = |rows: Vec<crate::store::HostRow>| {
            rows.into_iter()
                .find(|row| row.id == host)
                .expect("the host stays registered")
        };
        let before = row(harness.store.list_hosts().await.unwrap());
        assert_eq!(
            (before.destination.as_deref(), before.alias.as_deref()),
            (Some("user@busy"), None),
            "premise: neither change landed while the run held the lock"
        );

        drop(run);
        tokio::time::timeout(std::time::Duration::from_secs(5), async {
            loop {
                let now = row(harness.store.list_hosts().await.unwrap());
                if now.destination.as_deref() == Some("user@moved")
                    && now.alias.as_deref() == Some("Busy box")
                {
                    break;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("both changes carried on after their replies and landed once the run ended");
    }

    /// Turning on Tailscale for an ordinary SSH alias explains which address format to use.
    #[farhelm_testtrace::test]
    async fn invalid_tailscale_addresses_keep_the_same_format_guidance() {
        let harness = lone_local_helm().await;
        let (status, ordinary, text) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "dev_box" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");
        assert_eq!(ordinary["destination"], "dev_box");
        assert_eq!(ordinary["tailscale"], false);
        let id = ordinary["id"].as_i64().unwrap();
        let (status, _, message) = call(
            &harness,
            "POST",
            &format!("/api/hosts/{id}/tailscale"),
            Some(serde_json::json!({ "tailscale": true })),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(
            message,
            "Tailscale mode needs a node name, full Tailscale DNS name, or IP address. \
             An SSH login is optional (login@address)."
        );
    }

    /// The old master has to exit while its route is still the registered
    /// route. Only the replacement connection can use the new policy.
    ///
    /// A route held by a reader the edit cannot retire answers busy after the
    /// editor's own short wait, which keeps the desktop's ordered command lane
    /// from stalling for the whole host reply bound.
    #[farhelm_testtrace::test]
    async fn tailscale_toggle_releases_the_old_route_before_writing() {
        let harness = lone_local_helm().await;
        let destination = "user@tailnode.example";
        let (status, added, text) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": destination, "tailscale": true })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");
        assert_eq!(added["tailscale"], true);
        let host = added["id"].as_i64().unwrap();
        harness.await_refreshed(host).await;
        let previous = harness.manager.status(host).unwrap().incarnation;
        let before = registry_row(&harness.state, host).await.unwrap();
        assert!(before.tailscale);
        assert!(harness.fleet.dialed_rows(host).last().unwrap().tailscale);
        let key_dir = crate::ssh::tailscale::known_hosts_dir(
            harness.state.provisioning.helm_state_dir(),
            destination,
        )
        .unwrap();
        tokio::fs::create_dir_all(&key_dir).await.unwrap();
        tokio::fs::write(key_dir.join("pin"), b"fixture")
            .await
            .unwrap();

        let route = format!("/api/hosts/{host}/tailscale");
        let held = harness.manager.ssh_route_lock(host).read_owned().await;
        // The held reader has no sign-in to retire. Let the route wait expire on the virtual clock.
        tokio::time::pause();
        let before_wait = tokio::time::Instant::now();
        let (status, _, text) = call(
            &harness,
            "POST",
            &route,
            Some(serde_json::json!({ "tailscale": false })),
        )
        .await;
        // The editor gives up after its own short wait, not the 20-second host reply bound, so the desktop's ordered
        // command lane is not held long enough to trip its 30-second watchdog.
        assert!(before_wait.elapsed() >= super::TAILSCALE_ROUTE_WAIT);
        assert!(before_wait.elapsed() < crate::sessions::HOST_REPLY_BOUND);
        tokio::time::resume();
        assert_eq!(status, StatusCode::CONFLICT, "{text}");
        assert!(registry_row(&harness.state, host).await.unwrap().tailscale);
        assert_eq!(harness.manager.status(host).unwrap().incarnation, previous);
        drop(held);

        let (release_started, finish_release) = harness.fleet.hold_next_release(host);
        let ((status, body, text), ()) = tokio::join!(
            call(
                &harness,
                "POST",
                &route,
                Some(serde_json::json!({ "tailscale": false }))
            ),
            async {
                let released =
                    tokio::time::timeout(std::time::Duration::from_secs(5), release_started)
                        .await
                        .expect("the old connection reached release")
                        .unwrap();
                assert!(released.tailscale);
                assert_eq!(released.destination.as_deref(), Some(destination));
                assert!(registry_row(&harness.state, host).await.unwrap().tailscale);
                assert!(key_dir.is_dir());
                finish_release.send(()).unwrap();
            },
        );
        assert_eq!(status, StatusCode::OK, "{text}");
        assert_eq!(body["tailscale"], false);
        assert!(!key_dir.exists());
        harness.await_refreshed_after(host, previous).await;
        assert!(!harness.fleet.dialed_rows(host).last().unwrap().tailscale);
        let after = registry_row(&harness.state, host).await.unwrap();
        assert_eq!(before.host_identity, after.host_identity);
        assert_eq!(before.entry_uuid, after.entry_uuid);

        let (status, _, _) = call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/destination"),
            Some(serde_json::json!({ "ssh": destination, "tailscale": true })),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(!registry_row(&harness.state, host).await.unwrap().tailscale);
    }

    /// Retargeting a host must take effect on the CONNECTION, not just in
    /// the registry.
    ///
    /// A user fixing a mistyped destination and watching nothing happen
    /// until the old connection incidentally drops is the failure this
    /// pins against: the edit tears the current connection down and dials
    /// the new address.
    #[farhelm_testtrace::test]
    async fn retargeting_a_host_reconnects_it_to_the_new_destination() {
        let harness = lone_local_helm().await;
        let (_, added, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@typo" })),
        )
        .await;
        let host = added["id"].as_i64().unwrap();
        harness.await_refreshed(host).await;

        let (status, body, text) = call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/destination"),
            Some(serde_json::json!({ "ssh": "user@correct" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");
        assert_eq!(body["destination"], "user@correct");
        assert_eq!(
            body["name"], "user@correct",
            "the displayed name follows the destination, with no separate naming surface"
        );
        harness.await_refreshed(host).await;

        // The assertion that actually distinguishes "retargeted" from
        // "reconnected to the same place": states and identities look
        // identical either way, so only the DIALED destinations can tell a
        // manager that honoured the edit from one that did not.
        let dialed: Vec<Option<String>> = harness
            .fleet
            .dialed_rows(host)
            .into_iter()
            .map(|row| row.destination)
            .collect();
        assert_eq!(
            dialed.first().and_then(|d| d.as_deref()),
            Some("user@typo"),
            "the first dial went to the address the host was registered at"
        );
        assert_eq!(
            dialed.last().and_then(|d| d.as_deref()),
            Some("user@correct"),
            "the edit must be DIALED, not merely recorded: {dialed:?}"
        );
    }

    /// Retarget and Remove retire the saved Tailscale route after the registry stops offering it, while the
    /// old pins are still available to retirement. A replacement registered during exit keeps its pins.
    #[farhelm_testtrace::test]
    async fn retarget_and_remove_retire_the_old_tailscale_route() {
        use futures_util::FutureExt as _;

        const OLD: &str = "user@old.tailnode.example";
        const NEW: &str = "user@new.tailnode.example";
        for (retarget, replacement) in [(true, false), (true, true), (false, false), (false, true)]
        {
            let case = format!("retarget={retarget} replacement={replacement}");
            let harness = lone_local_helm().await;
            let (status, added, text) = call(
                &harness,
                "POST",
                "/api/hosts",
                Some(serde_json::json!({ "ssh": OLD, "tailscale": true })),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{text}");
            let host = added["id"].as_i64().unwrap();
            harness.await_refreshed(host).await;
            let old = registry_row(&harness.state, host).await.unwrap();
            assert!(old.tailscale);
            assert_eq!(old.destination.as_deref(), Some(OLD));
            let key_dir = crate::ssh::tailscale::known_hosts_dir(
                harness.state.provisioning.helm_state_dir(),
                OLD,
            )
            .unwrap();
            tokio::fs::create_dir_all(&key_dir).await.unwrap();
            let pin = key_dir.join("fixture-pin");
            tokio::fs::write(&pin, b"old").await.unwrap();
            // Discovery can still hold the old host's route while retirement uses the destination gate.
            let _discovery = harness.manager.ssh_route_lock(host).read_owned().await;

            let (started, finish) = harness.fleet.hold_next_release(host);
            let request = async {
                if retarget {
                    call(
                        &harness,
                        "POST",
                        &format!("/api/hosts/{host}/destination"),
                        Some(serde_json::json!({"ssh": NEW})),
                    )
                    .await
                } else {
                    call(&harness, "DELETE", &format!("/api/hosts/{host}"), None).await
                }
            };
            let ((status, _, text), ()) = tokio::join!(request, async {
                let released = tokio::time::timeout(std::time::Duration::from_secs(5), started)
                    .await
                    .unwrap_or_else(|_| {
                        panic!("retirement reached the old host's transport: {case}")
                    })
                    .unwrap();
                assert!(released.tailscale);
                assert_eq!(released.destination.as_deref(), Some(OLD));
                let rows = harness.store.list_hosts().await.unwrap();
                assert!(
                    rows.iter()
                        .all(|row| row.destination.as_deref() != Some(OLD)),
                    "old destination freed before retiring: {case}"
                );
                assert_eq!(
                    rows.iter()
                        .find(|row| row.id == host)
                        .and_then(|row| row.destination.as_deref()),
                    retarget.then_some(NEW),
                    "registry before retiring: {case}"
                );
                assert_eq!(
                    harness
                        .manager
                        .snapshots()
                        .iter()
                        .find(|row| row.id == host)
                        .and_then(|row| row.destination.as_deref()),
                    retarget.then_some(NEW),
                    "actor after the edit: {case}"
                );
                assert_eq!(tokio::fs::read(&pin).await.unwrap(), b"old");
                if replacement {
                    let id = harness
                        .store
                        .add_ssh_host_with_mode(OLD, None, None, true)
                        .await
                        .unwrap();
                    assert_ne!(id, host);
                }
                assert!(
                    crate::ssh::tailscale::lock_destination_files(key_dir.clone())
                        .now_or_never()
                        .is_none(),
                    "fresh preparation must wait for exit: {case}"
                );
                finish.send(()).unwrap();
            });
            assert_eq!(status, StatusCode::OK, "{case}: {text}");
            let files = crate::ssh::tailscale::lock_destination_files(key_dir.clone())
                .now_or_never()
                .expect("the finished retirement released the destination");

            if replacement {
                // A later cleanup for the former row must also skip the exit while the destination is in use.
                let (mut started, finish) = harness.fleet.hold_next_release(host);
                drop(finish);
                harness
                    .state
                    .provisioning
                    .cleanup_tailscale_route(&old, files, true)
                    .await;
                assert!(matches!(
                    started.try_recv(),
                    Err(tokio::sync::oneshot::error::TryRecvError::Empty)
                ));
                assert_eq!(tokio::fs::read(&pin).await.unwrap(), b"old");
            } else {
                assert!(!key_dir.exists());
            }
        }
    }

    /// A destination claimed before the durable write must leave the old Tailscale connection and its pins available.
    /// Call the commit path directly to model a claim made after the HTTP preflight.
    #[farhelm_testtrace::test]
    async fn failed_tailscale_retarget_preserves_the_old_route() {
        const OLD: &str = "user@old.tailnode.example";
        const TAKEN: &str = "user@taken.tailnode.example";
        let harness = lone_local_helm().await;
        let host = harness
            .store
            .add_ssh_host_with_mode(OLD, None, None, true)
            .await
            .unwrap();
        harness.manager.sync_registry().await.unwrap();
        harness.await_refreshed(host).await;
        harness
            .store
            .check_ssh_destination(host, TAKEN)
            .await
            .unwrap();
        harness.store.add_ssh_host(TAKEN, None, None).await.unwrap();
        let pins = crate::ssh::tailscale::known_hosts_dir(
            harness.state.provisioning.helm_state_dir(),
            OLD,
        )
        .unwrap();
        tokio::fs::create_dir_all(&pins).await.unwrap();
        let pin = pins.join("fixture-pin");
        tokio::fs::write(&pin, b"old").await.unwrap();
        let (mut started, finish) = harness.fleet.hold_next_release(host);
        drop(finish);
        let response = super::retarget(
            Arc::clone(&harness.state),
            host,
            super::DestinationSpec {
                ssh: TAKEN.into(),
                _remote_farhelm: None,
                _remote_state_dir: None,
            },
        )
        .await;
        assert_eq!(response.status(), StatusCode::CONFLICT);
        assert_eq!(
            registry_row(&harness.state, host)
                .await
                .unwrap()
                .destination
                .as_deref(),
            Some(OLD)
        );
        assert!(matches!(
            started.try_recv(),
            Err(tokio::sync::oneshot::error::TryRecvError::Empty)
        ));
        assert_eq!(tokio::fs::read(pin).await.unwrap(), b"old");
    }

    /// Removing a host forgets it AND its cached sessions, while the host
    /// itself is untouched — R-NJ35R's remove-merely-forgets contract, as
    /// the REST layer expresses it.
    ///
    /// The cache half is the part worth asserting: a removal that dropped
    /// the registry row but left cache rows behind would leave sessions in
    /// the merged list with no host to name. The manager's write-lock entry
    /// must go too: repeated add/remove cycles must not retain one per old id.
    #[farhelm_testtrace::test]
    async fn removing_a_host_forgets_it_and_its_cached_sessions() {
        let harness = lone_local_helm().await;
        let (_, added, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@doomed" })),
        )
        .await;
        let host = added["id"].as_i64().unwrap();
        harness.fleet.edit(host, |script| {
            script.identity = Some("identity-doomed".to_string());
            script.sessions = vec![rest_harness::session("doomed-1", 100)];
        });
        harness
            .manager
            .retry_now(host)
            .await
            .expect("the host exists");
        // The INTENDED refresh, not merely a refreshed state: this host
        // already connected once under the default script (no identity, no
        // sessions), and waiting for the loose condition would let the
        // assertion below run against that empty first pass.
        harness.await_refreshed_as(host, "identity-doomed", 1).await;

        let (_, sessions, _) = call(&harness, "GET", "/api/sessions", None).await;
        assert_eq!(sessions["total"], 1, "the host's session is listed first");

        assert!(
            harness.manager.host_write_lock(host).await.is_some(),
            "test premise: the registered host has a cache-write lock"
        );
        let (status, _, text) = call(&harness, "DELETE", &format!("/api/hosts/{host}"), None).await;
        assert_eq!(status, StatusCode::OK, "{text}");
        assert!(
            harness.manager.host_write_lock(host).await.is_none(),
            "removal forgets the host's cache-write lock without a later reconcile"
        );

        let (_, hosts, _) = call(&harness, "GET", "/api/hosts", None).await;
        assert_eq!(
            hosts["hosts"].as_array().unwrap().len(),
            1,
            "only the local row remains"
        );
        let (_, sessions, _) = call(&harness, "GET", "/api/sessions", None).await;
        assert_eq!(
            sessions["total"], 0,
            "the removed host's cached sessions went with it"
        );
    }

    /// Setting an alias makes the listing report it as `name`, with
    /// `destination` untouched — the alias replaces only the display label,
    /// never the identity the manager actually dials — and the `alias` key
    /// itself carries the value back so a client can prefill the editor
    /// without reverse-engineering it out of `name`.
    #[farhelm_testtrace::test]
    async fn setting_an_alias_renames_the_listing_without_touching_the_destination() {
        let harness = lone_local_helm().await;
        let (_, added, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@aliasable" })),
        )
        .await;
        let host = added["id"].as_i64().unwrap();
        harness.await_refreshed(host).await;

        let (status, body, text) = call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/alias"),
            Some(serde_json::json!({ "alias": "Build Box" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");
        assert_eq!(body["name"], "Build Box");
        assert_eq!(body["alias"], "Build Box");
        assert_eq!(
            body["destination"], "user@aliasable",
            "the alias must never change what the helm actually dials"
        );

        let (_, hosts, _) = call(&harness, "GET", "/api/hosts", None).await;
        let listed = hosts["hosts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["id"] == host)
            .expect("the aliased host is still listed");
        assert_eq!(listed["name"], "Build Box");
        assert_eq!(listed["alias"], "Build Box");
        assert_eq!(listed["destination"], "user@aliasable");
    }

    /// Clearing an alias with an explicit JSON `null` restores the derived
    /// name — the raw destination, for an ssh row — and the `alias` key
    /// itself goes back to `null` rather than disappearing from the reply.
    #[farhelm_testtrace::test]
    async fn clearing_an_alias_with_null_restores_the_derived_name() {
        let harness = lone_local_helm().await;
        let (_, added, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@clearable" })),
        )
        .await;
        let host = added["id"].as_i64().unwrap();
        harness.await_refreshed(host).await;
        call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/alias"),
            Some(serde_json::json!({ "alias": "Temporary Name" })),
        )
        .await;

        let (status, body, text) = call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/alias"),
            Some(serde_json::json!({ "alias": null })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");
        assert_eq!(
            body["name"], "user@clearable",
            "clearing the alias falls back to the raw destination"
        );
        assert_eq!(body["alias"], serde_json::Value::Null);
    }

    /// Aliasing onto another host's current display name is a conflict
    /// naming that host — the REST wrapper around the store's
    /// `AliasTaken` refusal, pinned here on the SAME-destination-string
    /// case (`update_alias_rejects_a_collision_with_another_hosts_alias`
    /// and its sibling in `store.rs` cover the derived-name and mirror
    /// cases at the store layer).
    #[farhelm_testtrace::test]
    async fn aliasing_onto_another_hosts_name_is_a_conflict() {
        let harness = lone_local_helm().await;
        let (_, added, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@rival-name" })),
        )
        .await;
        let rival = added["id"].as_i64().unwrap();
        harness.await_refreshed(rival).await;
        let (_, added, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@contender" })),
        )
        .await;
        let contender = added["id"].as_i64().unwrap();
        harness.await_refreshed(contender).await;

        let (status, _, text) = call(
            &harness,
            "POST",
            &format!("/api/hosts/{contender}/alias"),
            Some(serde_json::json!({ "alias": "user@rival-name" })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{text}");
        assert!(
            text.contains("user@rival-name"),
            "the refusal must name the host already wearing that name: {text}"
        );
    }

    /// The alias route bumps the fleet's revision on a real change and
    /// stays silent on a repeat of the same value — the REST-level pin of
    /// `update_alias_reports_changed_and_stores_the_trimmed_value`'s
    /// `changed` return, since `set_alias` only calls `events().bump()`
    /// when the store reports a real change (a registry reconcile that
    /// changes no host's shape is itself a no-op bump-wise; see
    /// `feed::tests::registry_shape_changes_invalidate_and_no_op_reconciles_do_not`).
    #[farhelm_testtrace::test]
    async fn setting_an_alias_bumps_the_revision_only_on_a_real_change() {
        let harness = lone_local_helm().await;
        let (_, added, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@revision-check" })),
        )
        .await;
        let host = added["id"].as_i64().unwrap();
        harness.await_refreshed(host).await;

        let events = Arc::clone(harness.manager.events());
        let before = events.revision();
        call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/alias"),
            Some(serde_json::json!({ "alias": "Revision Box" })),
        )
        .await;
        let after_set = events.revision();
        assert!(
            after_set > before,
            "a real alias change must bump the revision so every client redraws the name"
        );

        call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/alias"),
            Some(serde_json::json!({ "alias": "Revision Box" })),
        )
        .await;
        assert_eq!(
            events.revision(),
            after_set,
            "repeating the same alias must not bump again"
        );
    }

    /// Spec: `POST /api/hosts/{id}/yolo-without-asking` stores the setting, answers
    /// with the host view carrying it, bumps the fleet's revision on a real
    /// change, and stays silent on a repeat of the same value.
    ///
    /// Why: the event feed is how the UI channel learns to re-read the host list; a
    /// change that did not bump it would leave the window showing an outdated YOLO
    /// confirmation setting.
    #[farhelm_testtrace::test]
    async fn setting_yolo_without_asking_stores_it_and_bumps_the_revision_only_on_a_real_change() {
        let harness = lone_local_helm().await;
        let (_, added, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@yolo-check" })),
        )
        .await;
        let host = added["id"].as_i64().unwrap();
        harness.await_refreshed(host).await;
        assert_eq!(
            added["yolo_without_asking"], false,
            "a new host starts asking before YOLO launches"
        );

        let events = Arc::clone(harness.manager.events());
        let before = events.revision();
        let (status, view, _) = call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/yolo-without-asking"),
            Some(serde_json::json!({ "yolo_without_asking": true })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(view["yolo_without_asking"], true);
        let after_set = events.revision();
        assert!(after_set > before, "a real change must bump the revision");

        call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/yolo-without-asking"),
            Some(serde_json::json!({ "yolo_without_asking": true })),
        )
        .await;
        assert_eq!(events.revision(), after_set, "a repeat must not bump again");
    }

    /// Browser settings routes change and publish only their named grant. Invalid bodies
    /// cannot silently clear trust, repeats do not churn the feed, and command authority stays off.
    #[farhelm_testtrace::test]
    async fn browser_permission_routes_publish_only_the_selected_setting() {
        let harness = lone_local_helm().await;
        let host = crate::rest_harness::local_id(&harness.store).await;
        let events = harness.manager.events();
        for (route, field, other) in [
            (
                "links-without-asking",
                "links_without_asking",
                "local_links_without_asking",
            ),
            (
                "local-links-without-asking",
                "local_links_without_asking",
                "links_without_asking",
            ),
        ] {
            let url = format!("/api/hosts/{host}/{route}");
            let (status, _, _) = call(&harness, "POST", &url, Some(serde_json::json!({}))).await;
            assert_eq!(
                status,
                StatusCode::UNPROCESSABLE_ENTITY,
                "a missing value cannot mean reset"
            );
            let before = events.revision();
            let (status, view, text) = call(
                &harness,
                "POST",
                &url,
                Some(serde_json::json!({"allowed": true})),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{text}");
            assert_eq!(view[field], true);
            assert_eq!(view[other], false);
            assert_eq!(view["commands_without_asking"], false);
            let changed = events.revision();
            assert!(changed > before);
            call(
                &harness,
                "POST",
                &url,
                Some(serde_json::json!({"allowed": true})),
            )
            .await;
            assert_eq!(
                events.revision(),
                changed,
                "a repeat does not publish a false change"
            );
            let (status, view, _) = call(
                &harness,
                "POST",
                &url,
                Some(serde_json::json!({"allowed": false})),
            )
            .await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(view[field], false);
        }
    }

    /// Spec: `POST /api/hosts/{id}/commands-without-asking` stores the setting, answers
    /// with the host view carrying it, leaves the YOLO setting alone, bumps the fleet's
    /// revision on a real change, and stays silent on a repeat of the same value.
    ///
    /// Why: the settings dialog's switch and the rest of the window read the setting
    /// from the host list, so a change that did not bump the feed would leave the window
    /// showing a host as asking when its agents already act unasked, or the reverse.
    #[farhelm_testtrace::test]
    async fn setting_commands_without_asking_stores_it_and_bumps_the_revision_only_on_a_real_change()
     {
        let harness = lone_local_helm().await;
        let (_, added, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@commands-check" })),
        )
        .await;
        let host = added["id"].as_i64().unwrap();
        harness.await_refreshed(host).await;
        assert_eq!(
            added["commands_without_asking"], false,
            "a new host starts asking before farhelm commands"
        );

        let events = Arc::clone(harness.manager.events());
        let before = events.revision();
        let (status, view, _) = call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/commands-without-asking"),
            Some(serde_json::json!({ "commands_without_asking": true })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(view["commands_without_asking"], true);
        assert_eq!(view["yolo_without_asking"], false, "a separate setting");
        let after_set = events.revision();
        assert!(after_set > before, "a real change must bump the revision");

        call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/commands-without-asking"),
            Some(serde_json::json!({ "commands_without_asking": true })),
        )
        .await;
        assert_eq!(events.revision(), after_set, "a repeat must not bump again");
    }

    /// Own-host settings writes preserve fleet-wide authority and publish real changes.
    /// A missing or misspelled value must fail rather than silently revoke a grant;
    /// repeated saves must not make the UI channel re-run its reads when the stored
    /// value is unchanged.
    #[farhelm_testtrace::test]
    async fn own_session_permission_route_is_independent_and_requires_an_explicit_value() {
        let harness = lone_local_helm().await;
        let host = rest_harness::local_id(&harness.store).await;
        harness
            .store
            .set_commands_without_asking(host, true)
            .await
            .unwrap();
        let route = format!("/api/hosts/{host}/own-sessions-without-asking");
        for body in [serde_json::json!({}), serde_json::json!({"allowed": true})] {
            let (status, _, _) = call(&harness, "POST", &route, Some(body)).await;
            assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        }
        let events = Arc::clone(harness.manager.events());
        for allowed in [true, false] {
            let before = events.revision();
            let body = serde_json::json!({"own_sessions_without_asking": allowed});
            let (status, view, _) = call(&harness, "POST", &route, Some(body.clone())).await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(view["own_sessions_without_asking"], allowed);
            assert_eq!(view["commands_without_asking"], true);
            assert_eq!(view["yolo_without_asking"], false);
            let after = events.revision();
            assert!(after > before);
            assert_eq!(
                call(&harness, "POST", &route, Some(body)).await.0,
                StatusCode::OK
            );
            assert_eq!(events.revision(), after);
        }
    }

    /// The local row accepts an alias through the REST route too — the
    /// store-level acceptance (`update_alias_accepts_the_local_row` in
    /// `store.rs`) reaching all the way through `set_alias`'s handler.
    #[farhelm_testtrace::test]
    async fn the_local_host_accepts_an_alias() {
        let harness = lone_local_helm().await;
        let local = rest_harness::local_id(&harness.store).await;

        let (status, body, text) = call(
            &harness,
            "POST",
            &format!("/api/hosts/{local}/alias"),
            Some(serde_json::json!({ "alias": "My Laptop" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");
        assert_eq!(body["name"], "My Laptop");
        assert_eq!(body["alias"], "My Laptop");
    }

    /// A session's `host_name` follows its host's alias — the manager
    /// snapshot's alias reaching the session view the same way it reaches
    /// the hosts listing's `name`, so a session row and the host panel
    /// never disagree about what a host is called.
    #[farhelm_testtrace::test]
    async fn session_rows_carry_the_alias_in_host_name() {
        let harness = lone_local_helm().await;
        let (_, added, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@session-alias" })),
        )
        .await;
        let host = added["id"].as_i64().unwrap();
        harness.fleet.edit(host, |script| {
            script.identity = Some("identity-session-alias".to_string());
            script.sessions = vec![rest_harness::session("aliased-session", 100)];
        });
        harness
            .manager
            .retry_now(host)
            .await
            .expect("the host exists");
        harness
            .await_refreshed_as(host, "identity-session-alias", 1)
            .await;

        call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/alias"),
            Some(serde_json::json!({ "alias": "Session Host" })),
        )
        .await;

        let (_, sessions, _) = call(&harness, "GET", "/api/sessions", None).await;
        let row = sessions["sessions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["id"] == harness.session_ref(host, "aliased-session").as_str())
            .expect("the aliased host's session is listed");
        assert_eq!(row["host_name"], "Session Host");
    }

    /// `HostView.alias` must be present in the JSON for EVERY row, `null`
    /// when unset — a client has to be able to tell "this helm supports
    /// aliases and this host has none" from "this key was never sent"
    /// without inspecting `name`, and the two would be indistinguishable if
    /// an unset alias were simply omitted.
    #[farhelm_testtrace::test]
    async fn the_alias_key_is_always_present_even_when_unset() {
        let harness = lone_local_helm().await;
        let (_, added, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@no-alias" })),
        )
        .await;
        let host = added["id"].as_i64().unwrap();
        harness.await_refreshed(host).await;

        let (_, hosts, _) = call(&harness, "GET", "/api/hosts", None).await;
        for row in hosts["hosts"].as_array().unwrap() {
            assert!(
                row.as_object().unwrap().contains_key("alias"),
                "every row, aliased or not, must carry the `alias` key: {row}"
            );
        }
        let unaliased = hosts["hosts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["id"] == host)
            .unwrap();
        assert_eq!(unaliased["alias"], serde_json::Value::Null);
    }

    /// `HostStoreError::InvalidAlias` must reach the client as 400, not
    /// fall through to a generic 500 — the one mapping in
    /// `find_cause::<HostStoreError>` (`lib.rs`) nothing else exercises
    /// through this route: `AliasTaken` is proven at 409 elsewhere in this
    /// file, and every other host-management route already pins the shared
    /// `HostNotFound` -> 404 branch.
    #[farhelm_testtrace::test]
    async fn an_invalid_alias_is_refused_with_400_and_leaves_the_stored_alias_untouched() {
        let harness = lone_local_helm().await;
        let (_, added, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@invalid-alias" })),
        )
        .await;
        let host = added["id"].as_i64().unwrap();
        harness.await_refreshed(host).await;
        call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/alias"),
            Some(serde_json::json!({ "alias": "Kept Name" })),
        )
        .await;

        for invalid in ["a".repeat(65), "bad\u{0007}name".to_string()] {
            let (status, _, text) = call(
                &harness,
                "POST",
                &format!("/api/hosts/{host}/alias"),
                Some(serde_json::json!({ "alias": invalid })),
            )
            .await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{invalid:?}: {text}");
        }

        let (_, hosts, _) = call(&harness, "GET", "/api/hosts", None).await;
        let row = hosts["hosts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["id"] == host)
            .unwrap();
        assert_eq!(
            row["alias"], "Kept Name",
            "a refused write must leave the previously stored alias exactly as it was"
        );
    }

    /// `AliasSpec.alias` is REQUIRED — a body of `{}` is a decode failure
    /// (422, axum's ordinary `JsonRejection` for a missing field), never a
    /// silent clear. Plain `Option<String>` fields are implicitly
    /// `#[serde(default)]` under serde's derive macro, which would make
    /// `{}` decode identically to an explicit `{"alias": null}`;
    /// `AliasSpec`'s own doc explains the fix.
    #[farhelm_testtrace::test]
    async fn an_alias_body_missing_the_key_is_refused_and_leaves_the_stored_alias_untouched() {
        let harness = lone_local_helm().await;
        let (_, added, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@missing-alias-key" })),
        )
        .await;
        let host = added["id"].as_i64().unwrap();
        harness.await_refreshed(host).await;
        call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/alias"),
            Some(serde_json::json!({ "alias": "Untouched Name" })),
        )
        .await;

        let (status, _, text) = call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/alias"),
            Some(serde_json::json!({})),
        )
        .await;
        assert_eq!(
            status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "a body with no `alias` key at all must be refused, not treated as a clear: {text}"
        );

        let (_, hosts, _) = call(&harness, "GET", "/api/hosts", None).await;
        let row = hosts["hosts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["id"] == host)
            .unwrap();
        assert_eq!(
            row["alias"], "Untouched Name",
            "`{{}}` must not have cleared the existing alias"
        );
    }

    /// A retry of the SAME alias, after an earlier attempt's store write
    /// landed but its synchronization never reached the manager (standing
    /// in for a failed sync by writing through the store directly, which
    /// this harness's route never does on its own), must still bump the
    /// revision — this retry's own sync is what finally makes the change
    /// observable, even though the STORE itself reports no change on this
    /// second write. `set_alias`'s own doc explains why bumping only on the
    /// store's `changed` flag would leave every already-subscribed client
    /// stale indefinitely in exactly this sequence.
    #[farhelm_testtrace::test]
    async fn retrying_the_same_alias_after_a_stranded_write_still_bumps_once_synced() {
        let harness = lone_local_helm().await;
        let (_, added, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@stranded-alias" })),
        )
        .await;
        let host = added["id"].as_i64().unwrap();
        harness.await_refreshed(host).await;

        // Simulate attempt 1's outcome directly: the store write landed,
        // but (standing in for a synchronization failure) the manager's
        // published snapshot never caught up, because nothing here called
        // `sync_registry`.
        let landed = harness
            .store
            .update_alias(host, Some("Stranded Name"))
            .await
            .expect("the durable write itself succeeds");
        assert!(landed, "sanity: this is a real change to the stored column");

        let events = Arc::clone(harness.manager.events());
        let before = events.revision();

        // Attempt 2: the SAME value, through the real route. The store
        // reports no change (it already holds "Stranded Name"), but this
        // call's own sync is the first one to actually publish it.
        let (status, body, text) = call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/alias"),
            Some(serde_json::json!({ "alias": "Stranded Name" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");
        assert_eq!(body["alias"], "Stranded Name");
        assert!(
            events.revision() > before,
            "the retry's own sync is what makes the alias observable for the first time; every \
             already-subscribed client depends on this bump to ever see it"
        );
    }

    /// A host reinstalled at a known address must FREEZE awaiting a
    /// decision, surface both identities, and resolve only when the user
    /// adopts — at which point the dead install's cached sessions are gone.
    ///
    /// R-NEN0F forbids silently merging two installs, and adopt is the
    /// explicit acknowledgment that performs the merge the user chose. The
    /// purge is the part that would be easy to get wrong and hard to
    /// notice: carrying the old identity's sessions forward would
    /// misattribute one install's history to another.
    #[farhelm_testtrace::test]
    async fn adopting_resolves_an_identity_mismatch_and_purges_the_old_cache() {
        let harness = lone_local_helm().await;
        let (_, added, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@reinstalled" })),
        )
        .await;
        let host = added["id"].as_i64().unwrap();
        harness.fleet.edit(host, |script| {
            script.identity = Some("identity-before".to_string());
            script.sessions = vec![rest_harness::session("from-the-old-install", 100)];
        });
        harness
            .manager
            .retry_now(host)
            .await
            .expect("the host exists");
        // The pre-reinstall state has to be REACHED before it is broken —
        // see `await_refreshed_as`. Breaking it while the host was still on
        // its default script would leave nothing cached to purge, which is
        // the half of this test that matters.
        harness.await_refreshed_as(host, "identity-before", 1).await;

        // The machine is wiped and reinstalled: same address, new identity.
        harness.fleet.edit(host, |script| {
            script.identity = Some("identity-after".to_string());
            script.sessions = vec![rest_harness::session("from-the-new-install", 200)];
        });
        harness.fleet.kill_connection(host);
        harness
            .await_state(host, |state| state.phase() == "identity-mismatch")
            .await;

        let (_, hosts, _) = call(&harness, "GET", "/api/hosts", None).await;
        let frozen = &hosts["hosts"].as_array().unwrap()[1];
        assert_eq!(frozen["state"]["phase"], "identity-mismatch");
        assert_eq!(frozen["state"]["recorded"], "identity-before");
        assert_eq!(
            frozen["state"]["reported"], "identity-after",
            "both identities are named, because the decision needs both"
        );

        let (status, _, text) = call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/adopt"),
            Some(serde_json::json!({ "reported": "identity-after" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");
        harness.await_refreshed_as(host, "identity-after", 1).await;

        let (_, sessions, _) = call(&harness, "GET", "/api/sessions", None).await;
        let ids: Vec<&str> = sessions["sessions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["id"].as_str().unwrap())
            .collect();
        let expected = harness.session_ref(host, "from-the-new-install");
        assert_eq!(
            ids,
            vec![expected.as_str()],
            "the superseded identity's cached sessions describe a dead install and must be gone"
        );
    }

    // ---------------------------------------------------------------------
    // An ordinary SSH host's own credential choices
    // ---------------------------------------------------------------------

    /// Create one catalog entry through the real route, as Settings does. The
    /// value is a fictional token; these tests are about names, not values.
    async fn create_credential(harness: &Harness, name: &str, kind: &str) {
        let (status, _, text) = call(
            harness,
            "POST",
            "/api/credentials",
            Some(serde_json::json!({
                "name": name,
                "kind": kind,
                "secret": "fictional-token-value",
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{text}");
    }

    /// Add an ordinary SSH host through the real route and return its id.
    async fn add_ssh_host(harness: &Harness, destination: &str) -> i64 {
        let (status, added, text) = call(
            harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": destination })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");
        added["id"].as_i64().unwrap()
    }

    /// One host's row from `GET /api/hosts`, as a client reads it.
    async fn listed_host(harness: &Harness, host: i64) -> Value {
        let (status, hosts, text) = call(harness, "GET", "/api/hosts", None).await;
        assert_eq!(status, StatusCode::OK, "{text}");
        hosts["hosts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["id"] == host)
            .cloned()
            .unwrap_or_else(|| panic!("host {host} is not listed"))
    }

    /// A click can race an automatic Update. The old command must not
    /// dismiss the new one, even when the host id still matches.
    #[farhelm_testtrace::test]
    async fn dismiss_warning_compares_the_list_shown_in_hosts() {
        use serde_json::json;
        let harness = lone_local_helm().await;
        let host = add_ssh_host(&harness, "warning.example").await;
        let path = format!("/api/hosts/{host}/dismiss-warning");
        harness
            .store
            .save_provisioning_warning(
                host,
                farhelm_proto::provisioning::ProvisioningOperation::Update,
                vec!["new command".into()],
            )
            .await
            .unwrap();
        let row = listed_host(&harness, host).await;
        let warnings = &row["provisioning_warning"]["warnings"];
        assert_eq!(*warnings, json!(["new command"]));
        // A destination edit can correct a typo. It doesn't establish
        // that the administrator made the change or that the host changed.
        let (status, edited, text) = call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/destination"),
            Some(json!({"ssh": "corrected.example"})),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");
        assert_eq!(edited["provisioning_warning"], row["provisioning_warning"]);
        let (status, _, text) = call(
            &harness,
            "POST",
            &path,
            Some(json!({"warnings": ["old command"]})),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{text}");
        assert_eq!(
            listed_host(&harness, host).await["provisioning_warning"]["dismissed"],
            false
        );
        let (status, _, text) =
            call(&harness, "POST", &path, Some(json!({"warnings": warnings}))).await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{text}");
        assert_eq!(
            listed_host(&harness, host).await["provisioning_warning"]["dismissed"],
            true
        );
    }

    /// A probe can reserve the route between Add's registry commit and its
    /// first actor. A rejected save in that window must leave no listeners
    /// for the actor to start when Add finishes.
    #[farhelm_testtrace::test]
    async fn an_ssh_route_lock_does_not_publish_a_host_for_tunnel_saves() {
        let harness = lone_local_helm().await;
        let host = harness
            .store
            .add_ssh_host("pending.example", None, None)
            .await
            .unwrap();
        let _route = harness.manager.ssh_route_lock(host);
        let body = serde_json::json!({
            "expected_identity": null,
            "tunnels": [{"sandbox_port": 9000, "host": "localhost", "port": 8000}]
        });
        let (status, _, text) = call(
            &harness,
            "PUT",
            &format!("/api/hosts/{host}/tunnels"),
            Some(body),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{text}");
        assert!(
            harness
                .store
                .tunnels_for_host(host)
                .await
                .unwrap()
                .is_empty()
        );
    }

    /// An offline edit should appear in the host list without a dial. The
    /// first connection will claim the ports, so there is no live status
    /// yet. Only a changed list, including clearing it, invalidates the feed.
    #[farhelm_testtrace::test]
    async fn offline_tunnel_saves_invalidate_only_on_change() {
        let harness = lone_local_helm().await;
        harness.fleet.take_down_next_host();
        let host = add_ssh_host(&harness, "user@offline").await;
        harness
            .await_state(host, |state| state.phase() == "unreachable-reprobing")
            .await;
        let row = listed_host(&harness, host).await;
        assert_eq!(row["identity"], Value::Null);
        assert_eq!(row["outbound_tunnels"], serde_json::json!([]));
        let nudges = harness.manager.nudge_revision(host);
        let path = format!("/api/hosts/{host}/tunnels");
        let mappings =
            serde_json::json!([{"sandbox_port": 9000, "host": "localhost", "port": 8000}]);
        let events = harness.manager.events();
        for (tunnels, changed) in [
            (mappings.clone(), true),
            (mappings, false),
            (serde_json::json!([]), true),
        ] {
            let before = events.revision();
            let body = serde_json::json!({"expected_identity": null, "tunnels": tunnels});
            let (status, saved, text) = call(&harness, "PUT", &path, Some(body)).await;
            assert_eq!(status, StatusCode::OK, "{text}");
            assert_eq!(events.revision() > before, changed, "{text}");
            assert_eq!(saved["outbound_tunnels"], tunnels);
            assert_eq!(saved["tunnels"], Value::Null);
            assert_eq!(saved["state"]["phase"], "unreachable-reprobing");
            assert_eq!(
                listed_host(&harness, host).await["outbound_tunnels"],
                tunnels
            );
            assert_eq!(harness.manager.nudge_revision(host), nudges);
        }
    }

    /// A malformed or stale draft cannot grant access. Keep the host
    /// identity unknown so omission would succeed if treated as null.
    #[farhelm_testtrace::test]
    async fn host_tunnel_saves_require_valid_mappings_and_the_edited_installation() {
        use serde_json::json;
        let harness = lone_local_helm().await;
        harness.fleet.take_down_next_host();
        let host = add_ssh_host(&harness, "user@offline").await;
        harness
            .await_state(host, |state| state.phase() == "unreachable-reprobing")
            .await;
        let row = listed_host(&harness, host).await;
        assert_eq!(row["identity"], Value::Null);
        assert_eq!(row["outbound_tunnels"], json!([]));
        let path = format!("/api/hosts/{host}/tunnels");
        let tunnel = json!({"sandbox_port": 9000, "host": "localhost", "port": 8000});
        for (body, expected) in [
            (json!({"tunnels": [tunnel]}), StatusCode::BAD_REQUEST),
            (
                json!({"expected_identity": null, "tunnels": [tunnel], "private-marker": true}),
                StatusCode::BAD_REQUEST,
            ),
            (
                json!({"expected_identity": null, "tunnels": [{"sandbox_port": 9000, "host": "private-marker/invalid", "port": 8000}]}),
                StatusCode::BAD_REQUEST,
            ),
            (
                json!({"expected_identity": null, "tunnels": [tunnel, tunnel]}),
                StatusCode::BAD_REQUEST,
            ),
            (
                json!({"expected_identity": "old", "tunnels": [tunnel]}),
                StatusCode::CONFLICT,
            ),
            (
                json!({"expected_identity": "x".repeat(16 * 1024), "tunnels": [tunnel]}),
                StatusCode::PAYLOAD_TOO_LARGE,
            ),
        ] {
            let (status, _, text) = call(&harness, "PUT", &path, Some(body)).await;
            assert_eq!(status, expected, "{text}");
            assert!(
                !text.contains("private-marker"),
                "refusal echoed input: {text}"
            );
            assert_eq!(
                listed_host(&harness, host).await["outbound_tunnels"],
                json!([])
            );
        }
    }

    /// One catalog entry from `GET /api/credentials`.
    async fn listed_credential(harness: &Harness, name: &str) -> Value {
        let (status, rows, text) = call(harness, "GET", "/api/credentials", None).await;
        assert_eq!(status, StatusCode::OK, "{text}");
        rows.as_array()
            .unwrap()
            .iter()
            .find(|row| row["name"] == name)
            .cloned()
            .unwrap_or_else(|| panic!("credential {name} is not listed"))
    }

    /// What a host that selects nothing reads as.
    fn no_credentials() -> Value {
        serde_json::json!({ "claude": null, "codex": null, "github_token_credential": null })
    }

    /// The request names the installation the user chose credentials
    /// for. That field is separate from the choices a listing returns.
    fn credential_save(mut choices: Value, identity: Option<&str>) -> Value {
        choices["expected_identity"] = serde_json::json!(identity);
        choices
    }

    /// Spec: `PUT /api/hosts/{id}/credentials` on an ordinary SSH host stores
    /// its choices, confirms delivery and lists them on the host. The
    /// catalog names the host by alias in each credential's `used_by_hosts`
    /// and refuses to delete either while it is chosen. Saving all-`None` clears the choices,
    /// the uses, and the stored value, after which deletion goes through. The
    /// local host lists no credential choices at all.
    ///
    /// Why it matters: deletion refused while a host still names the
    /// credential is what keeps a saved host from pointing at nothing; and
    /// Settings → Credentials can only tell the user why Delete is refused if
    /// the catalog names the hosts as well as the recipes.
    #[farhelm_testtrace::test]
    async fn an_ssh_hosts_credential_choices_save_and_block_deleting_what_they_name() {
        let harness = lone_local_helm().await;
        let host = add_ssh_host(&harness, "user@build").await;
        harness
            .await_state(host, |state| state.phase() == "connected")
            .await;
        let (status, _, text) = call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/alias"),
            Some(serde_json::json!({ "alias": "Build box" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");
        assert_eq!(
            listed_host(&harness, host).await["credentials"],
            no_credentials(),
            "premise: an unconfigured SSH host lists choices, all None"
        );
        let local = rest_harness::local_id(&harness.store).await;
        assert!(
            listed_host(&harness, local)
                .await
                .get("credentials")
                .is_none(),
            "the local host has no credential choices to list"
        );
        create_credential(&harness, "gh", "github_token").await;
        create_credential(&harness, "api", "endpoint_token").await;

        let choices = serde_json::json!({
            "claude": { "base_url": "https://llm.example/v1", "token_credential": "api" },
            "codex": null,
            "github_token_credential": "gh",
        });
        let (status, saved, text) = call(
            &harness,
            "PUT",
            &format!("/api/hosts/{host}/credentials"),
            Some(credential_save(choices.clone(), None)),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");
        assert_eq!(saved["host"]["id"], host);
        assert_eq!(saved["host"]["credentials"], choices);
        assert_eq!(saved["delivery"], "confirmed");
        assert_eq!(listed_host(&harness, host).await["credentials"], choices);
        for name in ["gh", "api"] {
            let credential = listed_credential(&harness, name).await;
            assert_eq!(credential["used_by"], serde_json::json!([]));
            assert_eq!(
                credential["used_by_hosts"],
                serde_json::json!(["Build box"])
            );
            let (status, _, text) = call(
                &harness,
                "DELETE",
                &format!("/api/credentials/{name}"),
                None,
            )
            .await;
            assert_eq!(status, StatusCode::CONFLICT, "{name} is chosen: {text}");
        }

        let (status, saved, text) = call(
            &harness,
            "PUT",
            &format!("/api/hosts/{host}/credentials"),
            Some(credential_save(serde_json::json!({}), None)),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");
        assert_eq!(saved["host"]["credentials"], no_credentials());
        assert!(
            harness.store.host_credentials().await.unwrap().is_empty(),
            "choosing nothing stores nothing"
        );
        for name in ["gh", "api"] {
            assert_eq!(
                listed_credential(&harness, name).await["used_by_hosts"],
                serde_json::json!([])
            );
            let (status, _, text) = call(
                &harness,
                "DELETE",
                &format!("/api/credentials/{name}"),
                None,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{name} is no longer chosen: {text}");
        }
    }

    /// A client must say which installation it chose, even before first
    /// contact. Otherwise a request missing the check altogether could
    /// silently authorize sending credentials to the first machine to answer.
    #[farhelm_testtrace::test]
    async fn a_host_credential_save_requires_the_identity_even_before_first_contact() {
        let harness = lone_local_helm().await;
        harness.fleet.take_down_next_host();
        let host = add_ssh_host(&harness, "user@offline").await;
        harness
            .await_state(host, |state| state.phase() == "unreachable-reprobing")
            .await;
        create_credential(&harness, "gh", "github_token").await;
        let row = listed_host(&harness, host).await;
        assert_eq!(row["identity"], Value::Null);
        assert_eq!(row["credentials"], no_credentials());

        let (status, _, text) = call(
            &harness,
            "PUT",
            &format!("/api/hosts/{host}/credentials"),
            Some(serde_json::json!({ "github_token_credential": "gh" })),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{text}");
        assert!(text.contains("missing field `expected_identity`"), "{text}");
        assert_eq!(
            listed_host(&harness, host).await["credentials"],
            no_credentials()
        );
    }

    /// A disconnected host's choices are saved and listed. The reply says
    /// the host was offline (R-KRECB) because its first connection will pick
    /// up the choices and there's no failed attempt to warn about.
    #[farhelm_testtrace::test]
    async fn saving_a_disconnected_ssh_hosts_credentials_commits_them_with_no_delivery_failure() {
        let harness = lone_local_helm().await;
        // Down before it is added, so it never connects: a host taken down
        // after connecting could still be mid-delivery when the save runs.
        harness.fleet.take_down_next_host();
        let host = add_ssh_host(&harness, "user@switched-off").await;
        harness
            .await_state(host, |state| state.phase() == "unreachable-reprobing")
            .await;
        create_credential(&harness, "gh", "github_token").await;
        assert_eq!(
            listed_host(&harness, host).await["state"]["phase"],
            "unreachable-reprobing",
            "premise: the host is not connected when the save runs"
        );

        let choices = serde_json::json!({
            "claude": null,
            "codex": null,
            "github_token_credential": "gh",
        });
        let (status, saved, text) = call(
            &harness,
            "PUT",
            &format!("/api/hosts/{host}/credentials"),
            Some(credential_save(choices.clone(), None)),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");
        assert_eq!(saved["delivery"], "offline", "{saved}");
        let phase = &saved["host"]["state"]["phase"];
        assert!(
            phase.is_string() && phase != "connected",
            "the reply's host says it was not connected: {saved}"
        );
        assert_eq!(saved["host"]["credentials"], choices);
        assert_eq!(listed_host(&harness, host).await["credentials"], choices);
        assert_eq!(
            listed_host(&harness, host).await["credential_warning"],
            Value::Null,
            "a save waiting for a connection is not a delivery failure"
        );
    }

    /// Spec: a host credential save is refused with 400 and changes nothing
    /// when it names a credential the catalog does not hold, or holds with the
    /// other kind (a GitHub token as an endpoint token and the reverse), when
    /// an endpoint's base URL fails the recipe's URL check, and when the body
    /// carries a field the decoder does not know. The refusal names that field.
    ///
    /// Why it matters: a host naming a missing or wrong-kind credential would
    /// have nothing valid to deliver, and an unknown field silently dropped
    /// would save something other than what the user chose. The checks are
    /// the recipe's, shared, so the two consumers cannot disagree.
    #[farhelm_testtrace::test]
    async fn host_credential_saves_refuse_names_the_catalog_does_not_hold_with_that_kind() {
        let harness = lone_local_helm().await;
        let host = add_ssh_host(&harness, "user@build").await;
        create_credential(&harness, "gh", "github_token").await;
        create_credential(&harness, "api", "endpoint_token").await;
        let kept = serde_json::json!({
            "claude": null,
            "codex": null,
            "github_token_credential": "gh",
        });
        let path = format!("/api/hosts/{host}/credentials");
        let (status, _, text) = call(
            &harness,
            "PUT",
            &path,
            Some(credential_save(kept.clone(), None)),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "premise: a valid save: {text}");

        let endpoint = |token: &str| serde_json::json!({ "base_url": "https://llm.example", "token_credential": token });
        for refused in [
            serde_json::json!({ "github_token_credential": "api" }),
            serde_json::json!({ "github_token_credential": "missing" }),
            serde_json::json!({ "codex": endpoint("gh") }),
            serde_json::json!({ "claude": endpoint("missing") }),
            serde_json::json!({ "claude": { "base_url": "ftp://llm.example", "token_credential": null } }),
            serde_json::json!({ "github_token_credential": "Not A Name" }),
        ] {
            let (status, _, text) = call(
                &harness,
                "PUT",
                &path,
                Some(credential_save(refused.clone(), None)),
            )
            .await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}: {text}");
            assert_eq!(
                listed_host(&harness, host).await["credentials"],
                kept,
                "{refused} changed the stored choices"
            );
        }
        let (status, _, text) = call(
            &harness,
            "PUT",
            &path,
            Some(credential_save(
                serde_json::json!({ "github_token_credential": "gh", "secret": "pasted" }),
                None,
            )),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(text.contains("unknown field `secret`"), "{text}");
        assert!(!text.contains("pasted"), "{text}");
        assert_eq!(listed_host(&harness, host).await["credentials"], kept);
    }

    /// Spec: the local host and an environment host refuse a credential save
    /// with 409 ("only ordinary SSH hosts have credential choices of their
    /// own"), an unknown host with 404, and none of them stores anything.
    ///
    /// Why it matters: the local machine keeps its user's own sign-ins and an
    /// environment's credentials come from its recipe; a stored choice on
    /// either would be a second, silent source of credentials for that host.
    #[farhelm_testtrace::test]
    async fn only_ordinary_ssh_hosts_take_credential_choices() {
        let harness = lone_local_helm().await;
        create_credential(&harness, "gh", "github_token").await;
        let local = rest_harness::local_id(&harness.store).await;
        let sandbox = harness
            .store
            .register_tensorlake_host(crate::store::NewTensorlakeHost {
                destination: "env@env.sandbox.tensorlake.ai".into(),
                entry: crate::store::NewHostEntry::new(Some("env")).unwrap(),
                sandbox: "env".into(),
                recipe: "dev".into(),
                resources: farhelm_proto::tensorlake::recipes::RecipeSize {
                    cpus: 1,
                    memory_gb: 1,
                    disk_gb: 10,
                },
            })
            .await
            .unwrap();
        let choices = credential_save(serde_json::json!({ "github_token_credential": "gh" }), None);
        for host in [local, sandbox] {
            let (status, _, text) = call(
                &harness,
                "PUT",
                &format!("/api/hosts/{host}/credentials"),
                Some(choices.clone()),
            )
            .await;
            assert_eq!(status, StatusCode::CONFLICT, "host {host}: {text}");
            assert!(
                text.contains("only ordinary SSH hosts have credential choices of their own"),
                "{text}"
            );
        }
        let (status, _, text) = call(
            &harness,
            "PUT",
            "/api/hosts/9999/credentials",
            Some(choices),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{text}");
        assert!(harness.store.host_credentials().await.unwrap().is_empty());
        assert_eq!(
            listed_credential(&harness, "gh").await["used_by_hosts"],
            serde_json::json!([])
        );
    }

    /// Spec (R-KRECB, the "exactly for ordinary SSH hosts" half): in
    /// `GET /api/hosts`, an environment host's row has no `credentials`
    /// field, for a Tensorlake sandbox and a Podman container alike, while
    /// the ordinary SSH host listed beside them carries its all-`None`
    /// choices.
    ///
    /// Why it matters: a client reads the field's presence as "this host has
    /// credential choices of its own". An environment host's credentials come
    /// from its recipe and its save is refused
    /// (`only_ordinary_ssh_hosts_take_credential_choices`), so a listed
    /// object there would offer choices that cannot be saved. The other tests
    /// pin the SSH and local rows; this one pins the environment rows.
    #[farhelm_testtrace::test]
    async fn environment_hosts_list_no_credential_choices() {
        let harness = lone_local_helm().await;
        let (place, sandbox, container) = listed_environments(&harness).await;
        assert_eq!(
            listed_host(&harness, place).await["credentials"],
            no_credentials(),
            "premise: the same listing carries an ordinary SSH host's choices"
        );
        for (host, kind) in [(sandbox, "tensorlake"), (container, "podman")] {
            let row = listed_host(&harness, host).await;
            assert_eq!(
                row["kind"], kind,
                "premise: host {host} is listed as {kind}"
            );
            assert!(
                row.get("credentials").is_none(),
                "the {kind} host must list no credential choices: {row}"
            );
        }
    }

    /// A container's SSH host keeps its own settings. The container and
    /// sandbox use their recipes, and the local host has no remote ports.
    #[farhelm_testtrace::test]
    async fn only_ordinary_ssh_hosts_take_tunnels() {
        let harness = lone_local_helm().await;
        let (place, sandbox, container) = listed_environments(&harness).await;
        let local = rest_harness::local_id(&harness.store).await;
        assert_eq!(
            listed_host(&harness, place).await["outbound_tunnels"],
            serde_json::json!([])
        );
        for (host, kind) in [
            (local, "local"),
            (sandbox, "tensorlake"),
            (container, "podman"),
        ] {
            let row = listed_host(&harness, host).await;
            assert_eq!(row["kind"], kind);
            assert!(row.get("outbound_tunnels").is_none(), "{row}");
            assert!(row.get("tunnels").is_none(), "{row}");
            let body = serde_json::json!({"expected_identity": row["identity"], "tunnels": []});
            let (status, _, text) = call(
                &harness,
                "PUT",
                &format!("/api/hosts/{host}/tunnels"),
                Some(body),
            )
            .await;
            assert_eq!(status, StatusCode::CONFLICT, "{kind}: {text}");
        }
        let body = serde_json::json!({"expected_identity": null, "tunnels": []});
        let (status, _, text) = call(&harness, "PUT", "/api/hosts/9999/tunnels", Some(body)).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{text}");
    }

    /// Return a container's SSH host, a sandbox and the container, all
    /// published so tests see the API's per-kind settings through GET.
    async fn listed_environments(harness: &Harness) -> (i64, i64, i64) {
        let place = add_ssh_host(harness, "user@place").await;
        let sandbox = harness
            .store
            .register_tensorlake_host(crate::store::NewTensorlakeHost {
                destination: "env@env.sandbox.tensorlake.ai".into(),
                entry: crate::store::NewHostEntry::new(Some("env")).unwrap(),
                sandbox: "env".into(),
                recipe: "dev".into(),
                resources: farhelm_proto::tensorlake::recipes::RecipeSize {
                    cpus: 1,
                    memory_gb: 1,
                    disk_gb: 10,
                },
            })
            .await
            .unwrap();
        let container = harness
            .store
            .register_session_container(crate::store::NewPodmanHost {
                name: "farhelm-sess-listing".into(),
                recipe: "dev".into(),
                place_host: place,
                user: "image-user".into(),
                home: "/home/image-user".into(),
                uid: 1000,
            })
            .await
            .unwrap();
        // The listing follows the manager's actors, not the registry alone;
        // rows written straight to the store need their actors started.
        harness.manager.sync_registry().await.unwrap();
        (place, sandbox, container)
    }

    /// Spec: adopting a new identity for an ordinary SSH host through
    /// `POST /api/hosts/{id}/adopt` resets its credential choices to none,
    /// and the catalog stops naming it as a use. A save for the previous
    /// installation that reaches the write after adoption cannot restore
    /// those choices. A fresh save for the adopted installation can.
    ///
    /// Why it matters (R-NQMYN): the choices said which tokens to hand one
    /// install; a new identity at the same address is a reinstall or another
    /// machine the user has not judged, and must not receive them unasked.
    #[farhelm_testtrace::test]
    async fn adopting_a_new_identity_resets_the_hosts_credential_choices() {
        let harness = lone_local_helm().await;
        let host = add_ssh_host(&harness, "user@reinstalled").await;
        harness.fleet.edit(host, |script| {
            script.identity = Some("identity-before".to_string());
        });
        harness
            .manager
            .retry_now(host)
            .await
            .expect("the host exists");
        harness.await_refreshed_as(host, "identity-before", 0).await;
        create_credential(&harness, "gh", "github_token").await;
        let path = format!("/api/hosts/{host}/credentials");
        let choices = serde_json::json!({ "github_token_credential": "gh" });
        let old = credential_save(choices.clone(), Some("identity-before"));
        let (status, _, text) = call(&harness, "PUT", &path, Some(old.clone())).await;
        assert_eq!(status, StatusCode::OK, "{text}");
        assert_eq!(
            listed_credential(&harness, "gh").await["used_by_hosts"],
            serde_json::json!(["user@reinstalled"]),
            "premise: the host chose the token before the reinstall"
        );

        harness.fleet.edit(host, |script| {
            script.identity = Some("identity-after".to_string());
        });
        harness.fleet.kill_connection(host);
        harness
            .await_state(host, |state| state.phase() == "identity-mismatch")
            .await;
        let (status, _, text) = call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/adopt"),
            Some(serde_json::json!({ "reported": "identity-after" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");

        assert_eq!(
            listed_host(&harness, host).await["credentials"],
            no_credentials()
        );
        assert_eq!(
            listed_credential(&harness, "gh").await["used_by_hosts"],
            serde_json::json!([])
        );

        harness.await_refreshed_as(host, "identity-after", 0).await;
        let delivery = harness.state.provisioning.credential_delivery();
        assert!(!delivery.snapshot_uses(host, "gh"));
        let (status, _, text) = call(&harness, "PUT", &path, Some(old)).await;
        assert_eq!(status, StatusCode::CONFLICT, "{text}");
        assert_eq!(text, "The host identity changed.");
        assert_eq!(
            listed_host(&harness, host).await["credentials"],
            no_credentials()
        );
        assert!(!delivery.snapshot_uses(host, "gh"));

        let fresh = credential_save(choices, Some("identity-after"));
        let (status, _, text) = call(&harness, "PUT", &path, Some(fresh)).await;
        assert_eq!(status, StatusCode::OK, "{text}");
        assert!(delivery.snapshot_uses(host, "gh"));
    }

    /// Spec: a credential delivery warning the host shows (here, from a save
    /// its supervisor refused) is gone from the host view once a new
    /// identity is adopted through `POST /api/hosts/{id}/adopt`, although no
    /// later delivery has succeeded: the host is down after the adoption, so
    /// no reconnect can have cleared it instead.
    ///
    /// Why it matters (R-NQMYN): the warning describes a delivery to the
    /// install being replaced. Shown on the adopted one, it would tell the
    /// user something failed on a machine that has received nothing and
    /// whose choices were just reset to none.
    #[farhelm_testtrace::test]
    async fn adopting_a_new_identity_clears_the_hosts_credential_warning() {
        let (harness, host, mut peer) = spliced_ssh_helm().await;
        create_credential(&harness, "gh", "github_token").await;
        let refused = r#"could not install the GitHub token: "fixture refusal""#;
        let path = format!("/api/hosts/{host}/credentials");
        let ((status, saved, text), slot) = tokio::join!(
            call(&harness, "PUT", &path, Some(build_host_save())),
            async {
                let (req_id, slot, _) = next_file_sync(&mut peer).await;
                peer.send(&farhelm_proto::ControlMsg::Error {
                    create_unaccepted: false,
                    lasting_refusal: false,
                    req_id,
                    kind: farhelm_proto::ErrorKind::InvalidRequest,
                    message: "fixture refusal".into(),
                })
                .await;
                slot
            }
        );
        assert_eq!(status, StatusCode::OK, "{text}");
        assert_eq!(slot, farhelm_proto::CredentialFileSlot::GithubToken);
        assert_eq!(saved["delivery"], serde_json::json!({ "failed": refused }));
        assert_eq!(
            listed_host(&harness, host).await["credential_warning"],
            refused,
            "premise: the refused delivery shows on the host"
        );

        harness.fleet.edit(host, |script| {
            script.identity = Some("identity-after".to_string());
        });
        harness.fleet.kill_connection(host);
        harness
            .await_state(host, |state| state.phase() == "identity-mismatch")
            .await;
        assert_eq!(
            listed_host(&harness, host).await["credential_warning"],
            refused,
            "premise: the warning outlives the connection"
        );
        harness.fleet.edit(host, |script| script.reachable = false);
        let (status, _, text) = call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/adopt"),
            Some(serde_json::json!({ "reported": "identity-after" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");
        assert_eq!(
            listed_host(&harness, host).await["credential_warning"],
            Value::Null
        );
    }

    /// A helm whose one ordinary SSH host, `user@build`, is connected through
    /// the test's own supervisor end, which sees every request the helm sends
    /// it other than session lists and browser forwarding.
    ///
    /// The host's first connect removes both credential files, since nothing
    /// is chosen yet and a fresh row says nothing about what its supervisor
    /// holds; this answers those two removals as synced, so the peer it
    /// returns starts at the test's own exchange.
    async fn spliced_ssh_helm() -> (Harness, crate::store::HostId, rest_harness::FakeSupervisor) {
        let (client, supervisor) = tokio::io::duplex(1024 * 1024);
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh(
                "user@build",
                HostScript {
                    identity: Some("identity-build".to_string()),
                    peer: Some(client),
                    peer_sees_credential_files: true,
                    ..HostScript::default()
                },
            )
            .await;
        let (harness, peer) = tokio::join!(
            async {
                let harness = builder.start().await;
                harness.await_refreshed(host).await;
                harness
            },
            async {
                let mut peer = rest_harness::FakeSupervisor::accept(supervisor).await;
                for expected in [
                    farhelm_proto::CredentialFileSlot::AgentCredentials,
                    farhelm_proto::CredentialFileSlot::GithubToken,
                ] {
                    let (req_id, slot, content) = next_file_sync(&mut peer).await;
                    assert_eq!(
                        (slot, content),
                        (expected, None),
                        "the first connect removes both files"
                    );
                    peer.send(&farhelm_proto::ControlMsg::CredentialFileSynced { req_id })
                        .await;
                }
                peer
            }
        );
        (harness, host, peer)
    }

    /// Choose the fixture token for the installation in [`spliced_ssh_helm`].
    fn build_host_save() -> Value {
        credential_save(
            serde_json::json!({ "github_token_credential": "gh" }),
            Some("identity-build"),
        )
    }

    /// The next request the supervisor end receives, which must be a
    /// credential file sync: its request id, slot and content.
    async fn next_file_sync(
        peer: &mut rest_harness::FakeSupervisor,
    ) -> (u64, farhelm_proto::CredentialFileSlot, Option<String>) {
        match peer.recv().await {
            farhelm_proto::ControlMsg::SyncCredentialFile {
                req_id,
                slot,
                content,
                ..
            } => (req_id, slot, content.map(|content| content.0)),
            other => panic!("expected a credential file sync, got {other:?}"),
        }
    }

    /// A save interrupted by a disconnect stays unconfirmed even if the
    /// host is already connected again when the handler builds its reply.
    /// Here the new connection actually refuses the token. Treating its
    /// Connected status as a receipt would contradict the warning in the
    /// very same reply.
    #[farhelm_testtrace::test]
    async fn a_failed_reconnect_does_not_confirm_an_interrupted_credential_save() {
        let (harness, host, _first_peer) = spliced_ssh_helm().await;
        create_credential(&harness, "gh", "github_token").await;
        let first = harness.manager.status(host).unwrap().incarnation;
        let delivery = harness.state.provisioning.credential_delivery();
        assert!(!delivery.snapshot_uses(host, "gh"));
        let held = delivery.hold_delivery_lock(host).await.unwrap();

        // Poll the handler ourselves. The router would run it on a task
        // of its own, free to read the host view before the reconnect.
        // At the commit bump the save has published its selection. Its
        // delivery cannot finish on this connection while we hold the lock.
        let mut bumps = harness.manager.events().subscribe();
        let save = super::put_host_credentials(
            axum::extract::State(Arc::clone(&harness.state)),
            axum::extract::Path(host),
            Ok(axum::Json(
                serde_json::from_value(build_host_save()).unwrap(),
            )),
        );
        tokio::pin!(save);
        tokio::time::timeout(std::time::Duration::from_secs(10), async {
            while !delivery.snapshot_uses(host, "gh") {
                tokio::select! {
                    response = &mut save => panic!("save finished with the lock held: {response:?}"),
                    changed = bumps.changed() => changed.expect("the helm holds its feed"),
                }
            }
        })
        .await
        .unwrap_or_else(|_| {
            let state = harness.manager.status(host).map(|status| status.state);
            panic!("save never published its choices, host state {state:?}");
        });

        // The actor has dropped the first lease by the time it dials
        // again. Release the lock so this connection can retry the token.
        let (client, supervisor) = tokio::io::duplex(1024 * 1024);
        harness
            .fleet
            .edit(host, |script| script.peer = Some(client));
        harness.fleet.kill_connection(host);
        let mut peer = rest_harness::FakeSupervisor::accept(supervisor).await;
        drop(held);
        let (req_id, slot, content) = next_file_sync(&mut peer).await;
        assert_eq!(slot, farhelm_proto::CredentialFileSlot::GithubToken);
        assert_eq!(content.as_deref(), Some("fictional-token-value"));
        peer.send(&farhelm_proto::ControlMsg::Error {
            create_unaccepted: false,
            lasting_refusal: false,
            req_id,
            kind: farhelm_proto::ErrorKind::InvalidRequest,
            message: "fixture refusal".into(),
        })
        .await;
        harness.await_refreshed_after(host, first).await;

        let response = save.await;
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let saved: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(
            saved["host"]["credentials"]["github_token_credential"],
            "gh"
        );
        assert_eq!(saved["host"]["state"]["phase"], "connected");
        assert_eq!(
            saved["host"]["credential_warning"],
            r#"could not install the GitHub token: "fixture refusal""#
        );
        assert_eq!(saved["delivery"], "unconfirmed", "{saved}");
    }

    /// Spec: saving credentials for a connected ordinary SSH host delivers
    /// them over its supervisor connection before the reply: the chosen
    /// GitHub token is installed as a `SyncCredentialFile` (the launch
    /// credentials file was already removed on connect, and nothing selects
    /// an endpoint now), and the reply confirms delivery. The host then
    /// lists no credential warning.
    ///
    /// Why it matters: a save is the user's way to hand a running host a
    /// token; it has to work over the connection the host already has, since
    /// a host signed in interactively, or allowing one SSH session, has no
    /// second channel for the helm to use.
    #[farhelm_testtrace::test]
    async fn saving_a_connected_ssh_hosts_credentials_delivers_them_before_the_reply() {
        let (harness, host, mut peer) = spliced_ssh_helm().await;
        create_credential(&harness, "gh", "github_token").await;
        let path = format!("/api/hosts/{host}/credentials");
        let ((status, saved, text), requests) = tokio::join!(
            call(&harness, "PUT", &path, Some(build_host_save())),
            async {
                let (req_id, slot, content) = next_file_sync(&mut peer).await;
                peer.send(&farhelm_proto::ControlMsg::CredentialFileSynced { req_id })
                    .await;
                (slot, content)
            }
        );
        assert_eq!(status, StatusCode::OK, "{text}");
        assert_eq!(saved["delivery"], "confirmed");
        assert_eq!(
            requests,
            (
                farhelm_proto::CredentialFileSlot::GithubToken,
                Some("fictional-token-value".to_string())
            )
        );
        assert_eq!(
            listed_host(&harness, host).await["credential_warning"],
            Value::Null
        );
    }

    /// The bug this pins (R-SD8RV: a host's alias replaces its destination
    /// everywhere but host details): a credential replacement's delivery
    /// failure named its host from the row its connection registered with,
    /// and an alias edit renames a connected host without reconnecting it, so
    /// the report went on naming the host by its address until it reconnected.
    /// Specified: an ordinary SSH host connected without an alias, its GitHub
    /// token chosen and delivered, is given one through
    /// `POST /api/hosts/{id}/alias` with the same connection still up; a
    /// replacement of that token, which its supervisor refuses to install,
    /// then reports the failure under the new alias, not `user@build`.
    #[farhelm_testtrace::test]
    async fn a_failed_replacement_names_an_ssh_host_by_the_alias_it_was_just_given() {
        let (harness, host, mut peer) = spliced_ssh_helm().await;
        create_credential(&harness, "gh", "github_token").await;
        assert_eq!(
            listed_host(&harness, host).await["alias"],
            Value::Null,
            "premise: the host has no alias, so it is named by its destination"
        );
        let path = format!("/api/hosts/{host}/credentials");
        let ((status, saved, text), ()) = tokio::join!(
            call(&harness, "PUT", &path, Some(build_host_save())),
            async {
                let (req_id, _, _) = next_file_sync(&mut peer).await;
                peer.send(&farhelm_proto::ControlMsg::CredentialFileSynced { req_id })
                    .await;
            }
        );
        assert_eq!(status, StatusCode::OK, "{text}");
        assert_eq!(
            saved["delivery"], "confirmed",
            "premise: the connection holds the token, so a replacement goes to it"
        );
        let connection = harness.manager.status(host).unwrap().incarnation;

        let (status, _, text) = call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/alias"),
            Some(serde_json::json!({ "alias": "Build box" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");
        assert_eq!(
            harness.manager.status(host).unwrap().incarnation,
            connection,
            "premise: the rename kept the connection the delivery registered"
        );

        let ((status, replaced, text), slot) = tokio::join!(
            call(
                &harness,
                "PUT",
                "/api/credentials/gh",
                Some(serde_json::json!({ "secret": "fictional-second-token" })),
            ),
            async {
                let (req_id, slot, _) = next_file_sync(&mut peer).await;
                peer.send(&farhelm_proto::ControlMsg::Error {
                    create_unaccepted: false,
                    lasting_refusal: false,
                    req_id,
                    kind: farhelm_proto::ErrorKind::InvalidRequest,
                    message: "fixture refusal".into(),
                })
                .await;
                slot
            }
        );
        assert_eq!(status, StatusCode::OK, "{text}");
        assert_eq!(slot, farhelm_proto::CredentialFileSlot::GithubToken);
        let named: Vec<&Value> = replaced["delivery_failures"]
            .as_array()
            .map(|failures| failures.iter().map(|failure| &failure["host"]).collect())
            .unwrap_or_default();
        assert_eq!(named, [&Value::from("Build box")], "{replaced}");
    }

    /// Spec: a host credential save makes its committed choices the
    /// selection snapshot of the host's connection without waiting for its
    /// own delivery: with the host's delivery lock held, so the save's
    /// delivery pass cannot read anything, the snapshot uses the newly chosen
    /// GitHub token by the time the save's commit is announced on the host
    /// feed. Once the lock is free the token is delivered and the save
    /// confirms delivery.
    ///
    /// Why it matters (R-VWMFB): a credential replacement selects hosts by
    /// that snapshot. Left to the save's delivery pass, which can give up
    /// before it reads the choices, the snapshot could stay stale, and a
    /// later replacement would pass by a token the host newly selects or
    /// reinstall one it withdrew.
    #[farhelm_testtrace::test]
    async fn a_host_credential_save_updates_the_replacement_snapshot_before_delivering() {
        let (harness, host, mut peer) = spliced_ssh_helm().await;
        create_credential(&harness, "gh", "github_token").await;
        let delivery = harness.state.provisioning.credential_delivery();
        assert!(
            !delivery.snapshot_uses(host, "gh"),
            "premise: the connection's snapshot selects nothing"
        );
        let held = delivery
            .hold_delivery_lock(host)
            .await
            .expect("premise: the connected host has a delivery entry");
        let mut bumps = harness.state.manager.events().subscribe();
        let path = format!("/api/hosts/{host}/credentials");
        let ((status, saved, text), slot) = tokio::join!(
            call(&harness, "PUT", &path, Some(build_host_save())),
            async {
                // Checked before each wait, after subscribing, so the save's
                // bump still wakes it if it lands in between.
                tokio::time::timeout(std::time::Duration::from_secs(10), async {
                    while !delivery.snapshot_uses(host, "gh") {
                        bumps.changed().await.expect("the helm holds its feed");
                    }
                })
                .await
                .expect("the save should update the snapshot while its delivery waits");
                drop(held);
                let (req_id, slot, _) = next_file_sync(&mut peer).await;
                peer.send(&farhelm_proto::ControlMsg::CredentialFileSynced { req_id })
                    .await;
                slot
            }
        );
        assert_eq!(status, StatusCode::OK, "{text}");
        assert_eq!(saved["delivery"], "confirmed");
        assert_eq!(slot, farhelm_proto::CredentialFileSlot::GithubToken);
    }

    /// Spec: when the connected host does not answer its credential file
    /// sync, a host credential save still replies at the host reply bound
    /// (20 seconds) with the choices saved and a delivery failure saying the
    /// delivery is still being carried out.
    ///
    /// Why it matters: the GUI runs one command at a time and resets the
    /// window when one goes unanswered for 30 seconds, so a stalled host must
    /// not hold the save's reply; and the user must learn the value is saved
    /// but not yet delivered. The paused clock makes the bound exact.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_host_credential_save_answers_at_the_reply_bound_when_the_host_is_silent() {
        let (harness, host, mut peer) = spliced_ssh_helm().await;
        create_credential(&harness, "gh", "github_token").await;
        let path = format!("/api/hosts/{host}/credentials");
        let started = tokio::time::Instant::now();
        let ((status, saved, text), (_, slot, _)) = tokio::join!(
            rest_harness::within_reply_bound(call(&harness, "PUT", &path, Some(build_host_save()))),
            // Received and never answered.
            next_file_sync(&mut peer)
        );
        rest_harness::assert_answered_at_reply_bound(started.elapsed(), "the host credential save");
        assert_eq!(slot, farhelm_proto::CredentialFileSlot::GithubToken);
        assert_eq!(status, StatusCode::OK, "{text}");
        assert_eq!(
            saved["host"]["credentials"]["github_token_credential"],
            "gh"
        );
        let failure = saved["delivery"]["failed"].as_str().unwrap_or_default();
        assert!(failure.contains("still being carried out"), "{saved}");
    }

    /// The adoption's invalidation arrives AFTER the state it invalidates
    /// has been settled, never before.
    ///
    /// Spec: by the time an adoption bumps the fleet revision, the host's
    /// own state has already stopped being an identity mismatch — so the UI
    /// channel's re-read of the hosts collection on that bump cannot push the
    /// newly adopted identity sitting beside an offer to adopt it.
    /// Adoption must still hold the host write lock here. Otherwise a
    /// credential save can publish its old selection after adoption has
    /// reset it, or adoption can forget a save for the new installation.
    ///
    /// The ordering is the entire content of this test, and the bug it
    /// closes is a loop rather than a cosmetic glitch: the top-level identity
    /// is read from the registry (already updated by the commit) while the
    /// phase comes from the actor (not yet touched), so a re-read on the
    /// bump would make the GUI render "this host reports identity-after,
    /// which you have not accepted" and offer the adopt verb again — for an
    /// adoption that has already happened. Pressing it is refused, because
    /// the host is no longer mismatched, so the offer is one the UI cannot
    /// honour.
    ///
    /// Observed from INSIDE the bump rather than from a subscriber, and that
    /// is not a shortcut. There is no await point between the state publish
    /// and the bump — which is exactly what makes the ordering safe — so a
    /// woken subscriber is polled after both have happened and cannot tell
    /// the two orders apart. See `manager::FleetEvents::on_bump`.
    #[farhelm_testtrace::test]
    async fn an_adoption_settles_the_hosts_state_before_it_invalidates() {
        let harness = lone_local_helm().await;
        let (_, added, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@reinstalled" })),
        )
        .await;
        let host = added["id"].as_i64().unwrap();
        harness.fleet.edit(host, |script| {
            script.identity = Some("identity-before".to_string());
        });
        harness
            .manager
            .retry_now(host)
            .await
            .expect("the host exists");
        harness.await_refreshed_as(host, "identity-before", 0).await;

        harness.fleet.edit(host, |script| {
            script.identity = Some("identity-after".to_string());
        });
        harness.fleet.kill_connection(host);
        harness
            .await_state(host, |state| state.phase() == "identity-mismatch")
            .await;

        // The first bump is adoption's. Later ones can be the reconnect,
        // which no longer needs the host write lock. A `Weak` because the closure
        // outlives nothing and the manager owns the events it is installed
        // on — a strong handle would be a cycle that never drops.
        let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        harness.manager.events().observe_bumps({
            let manager = std::sync::Arc::downgrade(&harness.manager);
            let seen = std::sync::Arc::clone(&seen);
            move || {
                if let Some(manager) = manager.upgrade()
                    && let Some(status) = manager.status(host)
                {
                    seen.lock().expect("phase log poisoned").push((
                        status.state.phase().to_string(),
                        held_locks(&manager, host).write,
                    ));
                }
            }
        });

        let (status, _, text) = call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/adopt"),
            Some(serde_json::json!({ "reported": "identity-after" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");

        let seen = seen.lock().expect("phase log poisoned").clone();
        assert!(
            !seen.is_empty(),
            "the adoption must publish its own invalidation rather than leaving it to the \
             reconnect"
        );
        assert!(
            seen[0].1,
            "adoption must serialize with credential saves through publication: {seen:?}"
        );
        assert!(
            seen.iter().all(|(phase, _)| phase != "identity-mismatch"),
            "the state a client is woken to re-read must not still be offering the adoption it \
             was just told about: {seen:?}"
        );
    }

    /// A stale Adopt on a connected host must tell the user the decision
    /// is gone. The manager's internal phase name stays out of the dialog.
    #[farhelm_testtrace::test]
    async fn adopting_a_connected_host_is_refused_without_exposing_the_phase() {
        let harness = lone_local_helm().await;
        let local = rest_harness::local_id(&harness.store).await;
        let (status, _, text) = call(
            &harness,
            "POST",
            &format!("/api/hosts/{local}/adopt"),
            Some(serde_json::json!({ "reported": "whatever" })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{text}");
        assert_eq!(text, "This host no longer has a changed host ID to adopt.");
    }

    /// Only approval of the displayed identity can resolve the mismatch.
    ///
    /// A stale approval can arrive after the host changes again. Leave the
    /// decision open and explain the conflict without quoting either raw ID
    /// in the dialog (R-ZTSHZ). Malformed requests cannot approve it either.
    #[farhelm_testtrace::test]
    async fn adopting_without_the_displayed_identity_is_refused() {
        let harness = lone_local_helm().await;
        let (_, added, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@reinstalled" })),
        )
        .await;
        let host = added["id"].as_i64().unwrap();
        harness.fleet.edit(host, |script| {
            script.identity = Some("identity-before".to_string());
        });
        harness.manager.retry_now(host).await.expect("host exists");
        harness.await_refreshed_as(host, "identity-before", 0).await;
        harness.fleet.edit(host, |script| {
            script.identity = Some("identity-after".to_string());
        });
        harness.fleet.kill_connection(host);
        harness
            .await_state(host, |state| state.phase() == "identity-mismatch")
            .await;

        let (status, _, text) = call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/adopt"),
            Some(serde_json::json!({ "reported": "identity-the-user-saw-earlier" })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{text}");
        assert_eq!(
            text,
            "This host now reports a different host ID than the one you approved, so nothing was adopted."
        );
        assert!(matches!(
            harness.manager.state(host),
            Some(crate::manager::HostState::IdentityMismatch { recorded, reported })
                if recorded == "identity-before" && reported == "identity-after"
        ));

        // A body missing the field entirely is a decode failure, never a
        // silent "adopt whatever is current".
        let (status, _, _) = call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/adopt"),
            Some(serde_json::json!({})),
        )
        .await;
        assert_eq!(
            status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "an adopt with no approved identity must not be accepted at all"
        );

        // Unknown fields must not turn a malformed approval into an adoption.
        let (status, _, text) = call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/adopt"),
            Some(serde_json::json!({
                "reported": "identity-after",
                "unexpected": true,
            })),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{text}");

        let (status, _, text) = call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/adopt"),
            Some(serde_json::json!({ "reported": "identity-after" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");
    }

    /// A retired host must come back through RETRY, and retry must be an
    /// immediate attempt rather than an early wake-up.
    ///
    /// Retirement is what an actor's task ENDING looks like — it panicked,
    /// or its row was pulled out from under it — and nothing in the manager
    /// restarts one on a timer, because a timer cannot resurrect a task. So
    /// without this, an actor that died left its host dark until something
    /// else synced the registry, behind a control that visibly did nothing.
    /// The immediacy half is asserted by pushing the re-probe cadence an hour
    /// out: anything that reconnects within the test's own patience did so
    /// because retry made it happen.
    #[farhelm_testtrace::test]
    async fn retrying_a_retired_host_respawns_its_actor_and_reconnects() {
        let harness = lone_local_helm().await;
        let (_, added, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@doomed-actor" })),
        )
        .await;
        let host = added["id"].as_i64().unwrap();
        harness.fleet.edit(host, |script| {
            script.identity = Some("identity-doomed-actor".to_string());
        });
        harness.manager.retry_now(host).await.expect("host exists");
        harness
            .await_refreshed_as(host, "identity-doomed-actor", 0)
            .await;

        // Take the actor down the way a bug would: the transport panics on
        // the next dial, the task dies, and the entry stays in the map with
        // its last published status — which is exactly what `retired` is.
        harness
            .fleet
            .edit(host, |script| script.panic_on_dial = true);
        harness.fleet.kill_connection(host);
        harness
            .await_state(host, |state| state.phase() == "retired")
            .await;
        let (_, hosts, _) = call(&harness, "GET", "/api/hosts", None).await;
        let retired = hosts["hosts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["id"] == host)
            .expect("a retired entry stays visible rather than vanishing");
        assert_eq!(
            retired["state"]["phase"], "retired",
            "an entry with no actor must say so rather than reading connected"
        );

        // The bug is fixed (or was transient) and the user presses retry.
        harness
            .fleet
            .edit(host, |script| script.panic_on_dial = false);

        let (status, _, text) =
            call(&harness, "POST", &format!("/api/hosts/{host}/retry"), None).await;
        assert_eq!(status, StatusCode::OK, "{text}");
        harness
            .await_refreshed_as(host, "identity-doomed-actor", 0)
            .await;
    }

    /// Only the user's POST should report a failed Retry in the hosts
    /// listing. A second press must dial again and clear it on success.
    ///
    /// The harness's re-probe interval is an hour, so an attempt observed
    /// here can only have come from the retry — which is the whole point of
    /// the control existing beside an always-visible connection state.
    #[farhelm_testtrace::test]
    async fn retrying_an_unreachable_host_dials_immediately() {
        let harness = lone_local_helm().await;
        let (_, added, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@down" })),
        )
        .await;
        let host = added["id"].as_i64().unwrap();
        harness.fleet.take_down(host);
        harness
            .await_state(host, |state| state.phase() == "unreachable-reprobing")
            .await;
        assert!(
            listed_host(&harness, host)
                .await
                .get("retry_probe")
                .is_none()
        );
        let mut bumps = harness.manager.events().subscribe();
        let (status, _, text) =
            call(&harness, "POST", &format!("/api/hosts/{host}/retry"), None).await;
        assert_eq!(status, StatusCode::OK, "{text}");
        tokio::time::timeout(std::time::Duration::from_secs(10), async {
            while listed_host(&harness, host).await["retry_probe"] != "failed" {
                bumps.changed().await.expect("the helm holds its feed");
            }
        })
        .await
        .unwrap_or_else(|_| panic!("no failed Retry: {:?}", harness.manager.snapshots()));
        let before = harness.fleet.dials(host);

        // The host comes back, but nothing would notice for an hour.
        harness.fleet.edit(host, |script| {
            script.reachable = true;
            script.identity = Some("identity-back".to_string());
        });
        let (status, _, text) =
            call(&harness, "POST", &format!("/api/hosts/{host}/retry"), None).await;
        assert_eq!(status, StatusCode::OK, "{text}");

        harness.await_refreshed_as(host, "identity-back", 0).await;
        assert!(
            listed_host(&harness, host)
                .await
                .get("retry_probe")
                .is_none()
        );
        assert!(
            harness.fleet.dials(host) > before,
            "retry must dial, not merely shorten a wait"
        );
    }

    /// The optional registration fields must reach the DIAL, not just the
    /// row: a `remote_farhelm`/`remote_state_dir` that were recorded and
    /// then ignored would look identical in every API response and fail
    /// only against a real host.
    #[farhelm_testtrace::test]
    async fn a_hosts_remote_fields_reach_the_transport_that_dials_it() {
        let harness = lone_local_helm().await;
        let (status, body, text) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({
                "ssh": "user@remote",
                "remote_farhelm": "/opt/farhelm",
                "remote_state_dir": "/srv/state",
            })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");
        let host = body["id"].as_i64().unwrap();
        assert_eq!(body["remote_farhelm"], "/opt/farhelm");
        assert_eq!(body["remote_state_dir"], "/srv/state");

        harness
            .await_state(host, |state| {
                !matches!(
                    state,
                    crate::manager::HostState::Connecting { attempt: 0, .. }
                )
            })
            .await;
        let dialed = harness
            .fleet
            .dialed_rows(host)
            .into_iter()
            .next()
            .expect("the host was dialed at least once");
        assert_eq!(dialed.destination.as_deref(), Some("user@remote"));
        assert_eq!(
            dialed.remote_farhelm.as_deref(),
            Some("/opt/farhelm"),
            "the registered remote binary must be what the transport is handed"
        );
        assert_eq!(dialed.remote_state_dir.as_deref(), Some("/srv/state"));
    }

    /// A version-skewed host's JSON must carry everything the remediation
    /// needs: both protocol numbers, both build strings, and the sentence
    /// telling the user what to do.
    ///
    /// R-7H7DZ requires errors to be actionable rather than merely
    /// diagnostic, and a chip that said only "version skew" would leave the
    /// user to guess WHICH side is behind. PR 7's host panel renders these
    /// fields directly, so their presence is a contract rather than a
    /// convenience.
    #[farhelm_testtrace::test]
    async fn a_version_skewed_host_reports_both_versions_and_its_remediation() {
        let harness = lone_local_helm().await;
        let (_, added, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@ancient" })),
        )
        .await;
        let host = added["id"].as_i64().unwrap();
        harness.fleet.edit(host, |script| {
            script.protocol = farhelm_proto::PROTOCOL_VERSION + 1;
            script.build = "peer-build-from-the-future".to_string();
        });
        harness.fleet.kill_connection(host);
        harness
            .await_state(host, |state| state.phase() == "version-skew")
            .await;

        let (_, hosts, _) = call(&harness, "GET", "/api/hosts", None).await;
        let skewed = hosts["hosts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["id"] == host)
            .expect("the skewed host is listed");
        let state = &skewed["state"];
        assert_eq!(state["phase"], "version-skew");
        assert_eq!(state["peer_protocol"], farhelm_proto::PROTOCOL_VERSION + 1);
        assert_eq!(state["our_protocol"], farhelm_proto::PROTOCOL_VERSION);
        assert_eq!(state["peer_build"], "peer-build-from-the-future");
        assert_eq!(state["our_build"], farhelm_proto::BUILD_VERSION);
        assert!(
            state["remediation"]
                .as_str()
                .is_some_and(|text| !text.is_empty()),
            "the state must carry the sentence a user acts on, not just the diagnosis: {state}"
        );
    }

    /// A compatible supervisor that predates this helm's build remains in
    /// the connected phase while the REST state carries an advisory age
    /// flag. The phase and its operational meaning must not become the
    /// version-skew refusal used for incompatible protocols. The scripted
    /// hello changes only on reconnect, so both waits name a build: merely
    /// waiting for `connected` could read the previous connection.
    ///
    /// The peer build is `0.0.0-0`, the lowest version SemVer can express
    /// (a numeric prerelease identifier of zero sorts before every other
    /// prerelease), so it is older than whatever this helm's real build stamp
    /// is: the `0.0.0-unreleased` sentinel on main and any release number
    /// alike. A realistic-looking literal here only held until the workspace
    /// version crossed it.
    #[farhelm_testtrace::test]
    async fn a_connected_older_build_is_flagged_without_version_skew() {
        let harness = lone_local_helm().await;
        // This fixture observes the old-build advisory without provisioning the scripted host.
        harness.state._automatic_updates.stop();
        let (_, added, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@older" })),
        )
        .await;
        let host = added["id"].as_i64().unwrap();
        harness
            .await_state(host, |state| {
                matches!(
                    state,
                    crate::manager::HostState::Connected { build_version, .. }
                        if build_version == "peer-build"
                )
            })
            .await;
        harness.fleet.edit(host, |script| {
            script.build = "0.0.0-0".to_string();
        });
        harness.fleet.kill_connection(host);
        harness
            .await_state(host, |state| {
                matches!(
                    state,
                    crate::manager::HostState::Connected { build_version, .. }
                        if build_version == "0.0.0-0"
                )
            })
            .await;

        let (_, hosts, _) = call(&harness, "GET", "/api/hosts", None).await;
        let state = &hosts["hosts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["id"] == host)
            .expect("the older host is listed")["state"];
        assert_eq!(state["phase"], "connected");
        assert_eq!(state["old_version"], true);
        assert_eq!(state["build_version"], "0.0.0-0");
    }

    /// Editing a RETIRED host must bring it back, not wedge it.
    ///
    /// The shape this replaces overwrote the retired state with
    /// `connecting` and nudged a receiver that had already been dropped, so
    /// an edit to a host whose actor had died left it reading "connecting"
    /// forever — a phase that would never advance, in front of a retry
    /// control that could not help because the edit had already erased the
    /// evidence that a respawn was needed. The stuck state is now
    /// unconstructible: a reconcile that finds a dead handle respawns it,
    /// whether or not the row changed.
    #[farhelm_testtrace::test]
    async fn editing_a_retired_host_respawns_it_rather_than_wedging_it() {
        let harness = lone_local_helm().await;
        let (_, added, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@will-die" })),
        )
        .await;
        let host = added["id"].as_i64().unwrap();
        harness.fleet.edit(host, |script| {
            script.identity = Some("identity-before-death".to_string());
        });
        harness.manager.retry_now(host).await.expect("host exists");
        harness
            .await_refreshed_as(host, "identity-before-death", 0)
            .await;

        // Its actor dies the way a bug would kill it.
        harness
            .fleet
            .edit(host, |script| script.panic_on_dial = true);
        harness.fleet.kill_connection(host);
        harness
            .await_state(host, |state| state.phase() == "retired")
            .await;

        // The user, seeing a dead host, fixes what they think is wrong: the
        // address. The edit must take AND revive.
        //
        // Same identity across the edit, deliberately: the same machine is
        // simply being reached at a corrected address, so the revived actor
        // must CONNECT rather than freeze — a changed identity here would
        // (correctly) produce a mismatch and test something else entirely.
        harness
            .fleet
            .edit(host, |script| script.panic_on_dial = false);
        let (status, body, text) = call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/destination"),
            Some(serde_json::json!({ "ssh": "user@corrected" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");
        assert_eq!(body["destination"], "user@corrected");

        harness
            .await_refreshed_as(host, "identity-before-death", 0)
            .await;
        assert_eq!(
            harness
                .fleet
                .dialed_rows(host)
                .last()
                .and_then(|row| row.destination.clone())
                .as_deref(),
            Some("user@corrected"),
            "the revived actor must dial the EDITED address, not the old one"
        );
    }

    /// A claim captured on one incarnation must not validate against a
    /// LATER one, across a retire, an edit, and a respawn.
    ///
    /// The per-actor counter this replaced reset to zero on every respawn,
    /// so a claim taken on a retired actor's Nth connection validated
    /// perfectly against its replacement's Nth — a delayed mutation reply
    /// filing a session against a host that had since died, been retargeted,
    /// and come back. The token is now drawn from a manager-wide counter
    /// that is never reused, and the write also re-checks that the map's
    /// entry is the very handle the claim was taken through.
    #[farhelm_testtrace::test]
    async fn a_claim_from_a_previous_incarnation_never_validates() {
        let harness = lone_local_helm().await;
        let (_, added, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@reborn" })),
        )
        .await;
        let host = added["id"].as_i64().unwrap();
        harness.fleet.edit(host, |script| {
            script.identity = Some("identity-reborn".to_string());
        });
        harness.manager.retry_now(host).await.expect("host exists");
        harness.await_refreshed_as(host, "identity-reborn", 0).await;

        // The claim a mutation would have captured, taken now.
        let stale = crate::manager::SessionClaim {
            host,
            is_session_owned: false,
            entry_uuid: harness.manager.status(host).expect("connected").entry_uuid,
            incarnation: harness.manager.status(host).expect("connected").incarnation,
            identity: Some("identity-reborn".to_string()),
        };

        // The actor dies, the row is edited, and a replacement comes up —
        // the exact sequence that used to hand the replacement the same
        // token the original had.
        harness
            .fleet
            .edit(host, |script| script.panic_on_dial = true);
        harness.fleet.kill_connection(host);
        harness
            .await_state(host, |state| state.phase() == "retired")
            .await;
        harness
            .fleet
            .edit(host, |script| script.panic_on_dial = false);
        let (status, _, text) = call(
            &harness,
            "POST",
            &format!("/api/hosts/{host}/destination"),
            Some(serde_json::json!({ "ssh": "user@reborn-elsewhere" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");
        harness.await_refreshed_as(host, "identity-reborn", 0).await;

        let error = harness
            .manager
            .remember_session(
                &stale,
                &crate::store::CachedRow::new(
                    stale.host,
                    (rest_harness::session("from-a-past-life", 100)).clone(),
                )
                .unwrap(),
            )
            .await
            .expect_err("a claim from a previous incarnation must never validate");
        assert!(
            format!("{error:#}").contains("connection changed"),
            "the refusal must say why it declined: {error:#}"
        );
        assert!(
            harness
                .store
                .cached_sessions(host)
                .await
                .expect("cache read")
                .is_empty(),
            "and nothing may have been written"
        );
    }

    /// A retry racing a removal must leave no ghost: either the host is
    /// gone, or it is gone — never an actor dialing a host the registry has
    /// forgotten.
    ///
    /// The two paths share the reconcile discipline precisely so this
    /// interleaving has one outcome. Without it, a revival that read the
    /// registry just before a removal committed would install an actor into
    /// a map the removal had already drained: nothing would ever stop it,
    /// and nothing would ever show it.
    #[farhelm_testtrace::test]
    async fn a_retry_racing_a_removal_leaves_no_ghost() {
        let harness = lone_local_helm().await;
        let (_, added, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@doomed-twice" })),
        )
        .await;
        let host = added["id"].as_i64().unwrap();
        harness
            .fleet
            .edit(host, |script| script.panic_on_dial = true);
        harness.fleet.kill_connection(host);
        harness
            .await_state(host, |state| state.phase() == "retired")
            .await;
        harness
            .fleet
            .edit(host, |script| script.panic_on_dial = false);

        // Both at once. Whichever order they resolve in, the registry is
        // the arbiter and the actor map must agree with it.
        let manager = Arc::clone(&harness.manager);
        let retrying = tokio::spawn(async move { manager.retry_now(host).await });
        let (status, _, text) = call(&harness, "DELETE", &format!("/api/hosts/{host}"), None).await;
        assert_eq!(status, StatusCode::OK, "{text}");
        let _ = retrying.await.expect("the retry task did not panic");

        // Whatever the interleaving, the removal is what the user asked for
        // and it is what holds.
        let (_, hosts, _) = call(&harness, "GET", "/api/hosts", None).await;
        let ids: Vec<i64> = hosts["hosts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| entry["id"].as_i64().unwrap())
            .collect();
        assert!(
            !ids.contains(&host),
            "a removed host must not come back as a ghost: {ids:?}"
        );
        assert!(
            harness.manager.state(host).is_none(),
            "and no actor may remain behind the registry's back"
        );
    }

    /// A second entry reaching an already-registered install surfaces as an
    /// entry needing resolution, while the machine is served only once.
    ///
    /// Keep the duplicate visible so the user can correct a mistyped
    /// address or remove an unwanted SSH entry. Only the entry holding
    /// the ID may contribute sessions (R-JWFRY).
    #[farhelm_testtrace::test]
    async fn a_second_entry_for_one_install_is_marked_duplicate_and_serves_nothing() {
        let harness = lone_local_helm().await;
        let (_, first, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@box" })),
        )
        .await;
        let original = first["id"].as_i64().unwrap();
        harness.fleet.edit(original, |script| {
            script.identity = Some("identity-shared".to_string());
            script.sessions = vec![rest_harness::session("only-once", 100)];
        });
        harness
            .manager
            .retry_now(original)
            .await
            .expect("the host exists");
        // The original must be holding the shared identity WITH its session
        // cached before the twin is introduced; otherwise the twin can win
        // the identity claim and the roles under test swap.
        harness
            .await_refreshed_as(original, "identity-shared", 1)
            .await;

        // The same machine, registered again under its other address.
        let (_, second, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "box.internal" })),
        )
        .await;
        let twin = second["id"].as_i64().unwrap();
        harness.fleet.edit(twin, |script| {
            script.identity = Some("identity-shared".to_string());
            script.sessions = vec![rest_harness::session("only-once", 100)];
        });
        harness
            .manager
            .retry_now(twin)
            .await
            .expect("the host exists");
        harness
            .await_state(twin, |state| state.phase() == "duplicate")
            .await;

        let (_, hosts, _) = call(&harness, "GET", "/api/hosts", None).await;
        let duplicate = hosts["hosts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|host| host["id"] == twin)
            .expect("the duplicate entry stays visible so it can be resolved");
        assert_eq!(duplicate["state"]["phase"], "duplicate");
        assert_eq!(
            duplicate["state"]["twin"], original,
            "the entry names the row that owns the host, which is where it appears"
        );

        let (_, sessions, _) = call(&harness, "GET", "/api/sessions", None).await;
        assert_eq!(
            sessions["total"], 1,
            "the host's session is listed once, under the entry that owns it"
        );
        assert_eq!(sessions["sessions"][0]["host"], original);
    }

    /// A duplicate stays frozen until Retry. In the meantime the original
    /// holder can adopt another ID and a third entry can claim the old one.
    /// The cached check, recipe and launch refusal must follow the registry
    /// even without a fresh Podman check or a new hello on the refused row.
    #[farhelm_testtrace::test]
    async fn container_checks_follow_the_current_farhelm_id_holder() {
        use crate::manager::HostState;
        use crate::store::{DialedAs, FirstContactOutcome};
        use farhelm_proto::ui_channel::{DuplicateIdentityRefusal, DuplicateIdentitySurface};
        use farhelm_proto::{Place, RecipePlaceView, recipes::RecipeBase};

        let builder = FleetBuilder::new().await.production_podman();
        let store = builder.store();
        let local = store.list_hosts().await.unwrap().remove(0);
        let dialed = DialedAs::of(&local);
        assert!(matches!(
            store
                .record_first_contact(local.id, &dialed, "prod 1")
                .await
                .unwrap(),
            FirstContactOutcome::Recorded
        ));
        // A container-only recipe keeps its unavailable places in the list.
        let mut recipe = crate::environment::recipes::tests_support::save();
        recipe.base = RecipeBase::ContainerImage {
            reference: "ubuntu:24.04".into(),
            user: "dev".into(),
        };
        store
            .create_tensorlake_recipe("dev".into(), recipe)
            .await
            .unwrap()
            .unwrap();
        let (builder, host) = builder
            .ssh(
                "duplicate.test",
                HostScript {
                    identity: Some("prod 1".into()),
                    ..HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness
            .await_state(host, |state| {
                matches!(state,
                    HostState::Duplicate { twin, .. } if *twin == local.id
                )
            })
            .await;
        let store = &harness.store;
        let path = format!("/api/hosts/{host}/podman-probe");
        let (_, probe, _) = call(&harness, "GET", &path, None).await;
        assert_eq!(
            probe["duplicate_identity"]["holder_name"],
            "Local (this machine)"
        );
        store
            .adopt_identity(local.id, &dialed, "prod 1", "other")
            .await
            .unwrap();
        let (_, probe, _) = call(&harness, "GET", &path, None).await;
        assert!(probe["duplicate_identity"]["holder_name"].is_null());
        let reason = probe["reason"].as_str().unwrap();
        assert!(
            reason.contains("another entry") && !reason.contains("Local"),
            "{reason}"
        );

        let holder = store
            .add_ssh_host("current.test", None, None)
            .await
            .unwrap();
        let rows = store.list_hosts().await.unwrap();
        let row = rows.iter().find(|row| row.id == holder).unwrap();
        assert!(matches!(
            store
                .record_first_contact(holder, &DialedAs::of(row), "prod 1")
                .await
                .unwrap(),
            FirstContactOutcome::Recorded
        ));
        let expected = DuplicateIdentityRefusal {
            identity: "prod 1".into(),
            holder_name: Some("current.test".into()),
            surface: DuplicateIdentitySurface::ContainerCheck,
        };
        let text = crate::manager::duplicate_refusal_text(&expected);
        assert!(
            text.contains("\"prod<U+0020>1\"") && text.contains("\"current.test\""),
            "{text}"
        );
        assert!(text.contains("Hosts panel in the main window"), "{text}");
        let hosts = super::host_views(&harness.state).await.unwrap();
        let check = hosts
            .into_iter()
            .find(|row| row.id == host)
            .unwrap()
            .container_check
            .unwrap();
        assert!(!check.usable);
        assert_eq!(check.reason.as_ref(), Some(&text));
        assert_eq!(check.duplicate_identity.as_ref(), Some(&expected));
        let (_, places, _) = call(&harness, "GET", "/api/recipe-places", None).await;
        let places: Vec<RecipePlaceView> = serde_json::from_value(places).unwrap();
        let view = places
            .iter()
            .find(|view| view.place == Place::PodmanHost(host))
            .unwrap();
        assert_eq!(view.duplicate_identity.as_ref(), Some(&expected));
        assert_eq!(view.unavailable_reason.as_ref(), Some(&text));
        let proposal = view
            .proposal(farhelm_proto::environment::CreationOwnership::Session)
            .unwrap();
        assert_eq!(proposal.duplicate_identity.as_ref(), Some(&expected));
        assert_eq!(proposal.unavailable_reason.as_ref(), Some(&text));

        let request = serde_json::from_value(serde_json::json!({
            "recipe": "dev", "place": {"kind": "podman_host", "host": host},
            "request": {"cwd": "~", "command": {"command": "true", "yolo": false}},
        }))
        .unwrap();
        let response = crate::sessions::create_environment_session(
            axum::extract::State(harness.state.clone()),
            axum::Json(request),
        )
        .await;
        assert_eq!(response.status(), StatusCode::CONFLICT);
        assert_eq!(
            response.extensions().get::<DuplicateIdentityRefusal>(),
            Some(&expected)
        );
        let body = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        assert_eq!(body.as_ref(), text.as_bytes());
        assert_eq!(store.list_hosts().await.unwrap().len(), rows.len());
    }

    /// A chosen identity must be durable and announced exactly once per
    /// change, so the window can redraw without reconnecting the host.
    /// Unknown words, malformed input and absent hosts are refused without
    /// changing the mark or event revision. Local and remote rows share the
    /// route, while retaining different defaults.
    #[farhelm_testtrace::test]
    async fn appearance_route_validates_stores_and_announces_only_changes() {
        let harness = lone_local_helm().await;
        let (status, added, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({"ssh": "user@appearance-check"})),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let host = added["id"].as_i64().unwrap();
        harness.await_refreshed(host).await;
        assert_eq!(added["icon"], "cloud");
        assert_eq!(added["color"], "default");
        let route = format!("/api/hosts/{host}/appearance");
        let events = Arc::clone(harness.manager.events());
        let before = events.revision();
        let (status, view, text) = call(
            &harness,
            "POST",
            &route,
            Some(serde_json::json!({"icon": "rocket", "color": "teal"})),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");
        assert_eq!(view["icon"], "rocket");
        assert_eq!(view["color"], "teal");
        let saved = harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        assert_eq!(saved.icon.as_str(), "rocket");
        assert_eq!(saved.color.as_str(), "teal");
        let after = events.revision();
        assert!(after > before, "a changed identity must wake other clients");
        let (status, _, _) = call(
            &harness,
            "POST",
            &route,
            Some(serde_json::json!({"icon": "rocket", "color": "teal"})),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(events.revision(), after, "a repeat must stay silent");
        for invalid in [
            serde_json::json!({"icon": "spaceship", "color": "teal"}),
            serde_json::json!({"icon": "rocket", "color": "infrared"}),
            serde_json::json!({"icon": "rocket"}),
            serde_json::json!({"icon": "rocket", "color": "teal", "colour": "sand"}),
        ] {
            let (status, _, text) = call(&harness, "POST", &route, Some(invalid)).await;
            assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{text}");
        }
        let local = harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.kind == crate::store::HostKind::Local)
            .unwrap()
            .id;
        let local_route = format!("/api/hosts/{local}/appearance");
        let (_, listing, _) = call(&harness, "GET", "/api/hosts", None).await;
        let local_view = listing["hosts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["id"] == local)
            .unwrap();
        assert_eq!(local_view["icon"], "laptop");
        assert_eq!(local_view["color"], "red");
        let (status, view, text) = call(
            &harness,
            "POST",
            &local_route,
            Some(serde_json::json!({"icon": "cloud", "color": "teal"})),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");
        assert_eq!(view["icon"], "cloud");
        assert_eq!(view["color"], "teal");
        let local_after = events.revision();
        assert!(local_after > after, "local changes wake other clients too");
        let (status, _, text) = call(
            &harness,
            "POST",
            &format!("/api/hosts/{}/appearance", 99_999),
            Some(serde_json::json!({"icon": "cloud", "color": "default"})),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{text}");
        assert_eq!(
            events.revision(),
            local_after,
            "refusals cannot announce a change"
        );
        let (_, listing, _) = call(&harness, "GET", "/api/hosts", None).await;
        let saved = listing["hosts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["id"] == host)
            .unwrap();
        assert_eq!(saved["icon"], "rocket");
        assert_eq!(saved["color"], "teal");
    }

    // -----------------------------------------------------------------
    // The agent's checked host writes and the GUI writers' locks
    // -----------------------------------------------------------------

    /// Which of a host's two registry locks another writer would find taken
    /// at one instant.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct HeldLocks {
        /// The provisioning lock: what the alias and retarget routes, and
        /// every install, update and uninstall, hold while they write.
        provisioning: bool,
        /// The cache-write lock: what every writer of the row's destination,
        /// alias, icon and color holds while it writes.
        write: bool,
    }

    /// Probe both of `host`'s registry locks without waiting on either: a
    /// lock that is free is taken and released at once, and one that is
    /// taken is reported as held.
    ///
    /// Non-blocking on purpose, so a probe can run inside a checked write's
    /// `expected` closure or a bump observer, where waiting on a lock the
    /// caller holds would deadlock. The cache-write lock has no `try_`
    /// method, so its acquisition is polled once; `unconstrained` keeps
    /// tokio's cooperative budget from turning a free lock into a spurious
    /// "held".
    fn held_locks(
        manager: &crate::manager::ConnectionManager,
        host: crate::store::HostId,
    ) -> HeldLocks {
        use futures_util::FutureExt as _;
        let write = match tokio::task::unconstrained(manager.host_write_lock(host)).now_or_never() {
            None => true,
            Some(Some(_free)) => false,
            Some(None) => panic!("premise: host {host} has a cache-write lock (a live actor)"),
        };
        HeldLocks {
            provisioning: manager.try_host_provision_lock(host).is_none(),
            write,
        }
    }

    /// Spec: an agent's checked host edit compares the row against its card
    /// while holding the locks the GUI writers of the same fields take: the
    /// cache-write lock always, and the provisioning lock too exactly when
    /// the alias changes. A combined alias and appearance edit keeps both
    /// held through each write it makes. An appearance-only edit does not
    /// take the provisioning lock.
    ///
    /// Why: the comparison is what binds a user's Allow to what the card
    /// showed. Made before the locks, it can pass and then be overtaken by a
    /// GUI retarget or appearance change before the write, which then lands
    /// on a host or overwrites a value the user never approved. The racing
    /// tests in `agent_requests` finish their GUI write before the edit
    /// reaches its comparison, so they cannot see where the comparison sits
    /// relative to the locks; these probes can. The appearance-only case
    /// pins that an approved restyle does not wait out an install, as the
    /// settings dialog's own appearance change does not.
    #[farhelm_testtrace::test]
    async fn a_checked_host_edit_compares_and_writes_under_the_gui_writers_locks() {
        use farhelm_proto::host_appearance::{HostColor, HostIcon};
        let harness = lone_local_helm().await;
        let (_, added, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@checked-edit" })),
        )
        .await;
        let host = added["id"].as_i64().unwrap();
        harness.await_refreshed(host).await;
        let state = &harness.state;
        assert_eq!(
            held_locks(&state.manager, host),
            HeldLocks {
                provisioning: false,
                write: false,
            },
            "premise: nothing holds the host's locks before the edit"
        );

        let cases = [
            (
                "alias only",
                super::IdentityEdit {
                    alias: Some(Some("Alias Only".to_string())),
                    icon: None,
                    color: None,
                },
                HeldLocks {
                    provisioning: true,
                    write: true,
                },
            ),
            (
                "appearance only",
                super::IdentityEdit {
                    alias: None,
                    icon: Some(HostIcon::Rocket),
                    color: None,
                },
                HeldLocks {
                    provisioning: false,
                    write: true,
                },
            ),
        ];
        for (case, edit, expected_locks) in cases {
            let mut at_check = None;
            super::edit_identity_checked(state, host, edit, |_| {
                at_check = Some(held_locks(&state.manager, host));
                Ok(())
            })
            .await
            .unwrap_or_else(|error| panic!("{case}: {error:#}"));
            assert_eq!(at_check, Some(expected_locks), "{case}: locks at the check");
        }

        // The combined edit: the locks at the check, and at every feed bump
        // from the check until the edit returns, which includes the alias
        // reconcile's announcement and the appearance write's. The runtime
        // is single-threaded and nothing awaits between the edit's release
        // of its locks and `armed` being cleared, so no bump can be observed
        // after the release.
        let armed = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let at_bumps: Arc<std::sync::Mutex<Vec<HeldLocks>>> = Default::default();
        harness.manager.events().observe_bumps({
            // A `Weak`: the observer is stored in the manager's own events.
            let manager = Arc::downgrade(&harness.manager);
            let armed = Arc::clone(&armed);
            let at_bumps = Arc::clone(&at_bumps);
            move || {
                if armed.load(std::sync::atomic::Ordering::SeqCst)
                    && let Some(manager) = manager.upgrade()
                {
                    at_bumps
                        .lock()
                        .expect("lock probe log poisoned")
                        .push(held_locks(&manager, host));
                }
            }
        });
        let mut at_check = None;
        super::edit_identity_checked(
            state,
            host,
            super::IdentityEdit {
                alias: Some(Some("Both Parts".to_string())),
                icon: Some(HostIcon::House),
                color: Some(HostColor::Teal),
            },
            |_| {
                at_check = Some(held_locks(&state.manager, host));
                armed.store(true, std::sync::atomic::Ordering::SeqCst);
                Ok(())
            },
        )
        .await
        .expect("the combined edit");
        armed.store(false, std::sync::atomic::Ordering::SeqCst);
        let both = HeldLocks {
            provisioning: true,
            write: true,
        };
        assert_eq!(at_check, Some(both), "combined: locks at the check");
        let at_bumps = at_bumps.lock().expect("lock probe log poisoned").clone();
        assert!(
            at_bumps.len() >= 2,
            "the alias reconcile and the appearance write each announce: {at_bumps:?}"
        );
        assert!(
            at_bumps.iter().all(|held| *held == both),
            "both locks stay held through both parts of the edit: {at_bumps:?}"
        );
        let row = super::registry_row(state, host).await.unwrap();
        assert_eq!(row.alias.as_deref(), Some("Both Parts"));
        assert_eq!((row.icon, row.color), (HostIcon::House, HostColor::Teal));
        assert_eq!(
            held_locks(&state.manager, host),
            HeldLocks {
                provisioning: false,
                write: false,
            },
            "the edit releases both locks"
        );
    }

    /// Spec: an agent's checked host remove compares the row against its
    /// card while holding the host's provisioning lock, the one every
    /// retarget holds while it writes.
    ///
    /// Why: a comparison made before taking that lock can pass and then be
    /// overtaken by a GUI retarget, and the agent would forget the machine
    /// the user had just pointed the host at on an approval given for the
    /// old one. The racing test in `agent_requests` cannot see where the
    /// comparison sits relative to the lock; this probe can.
    #[farhelm_testtrace::test]
    async fn a_checked_host_remove_compares_under_the_provisioning_lock() {
        let harness = lone_local_helm().await;
        let (_, added, _) = call(
            &harness,
            "POST",
            "/api/hosts",
            Some(serde_json::json!({ "ssh": "user@checked-remove" })),
        )
        .await;
        let host = added["id"].as_i64().unwrap();
        harness.await_refreshed(host).await;
        let state = &harness.state;
        assert!(
            !held_locks(&state.manager, host).provisioning,
            "premise: nothing holds the provisioning lock before the remove"
        );
        let mut at_check = None;
        super::remove_host_checked(state, host, |_| {
            at_check = Some(held_locks(&state.manager, host).provisioning);
            Ok(())
        })
        .await
        .expect("the remove");
        assert_eq!(at_check, Some(true), "the provisioning lock at the check");
        assert!(
            super::registry_row(state, host).await.is_err(),
            "the host was removed"
        );
    }
}

/// Readiness and proposed work for every recipe share one listing of places.
/// These estimates can go stale before launch, so admission checks again.
///
/// Recipe cards keep failures for places the provider still lists, including
/// after the recipe changes to an incompatible base. A removed place stays
/// on the card while it has active work or recorded resources to clean up.
pub(crate) async fn recipe_places(State(state): State<Arc<AppState>>) -> axum::response::Response {
    let result = async {
        let places = state.manager.providers().places().await?;
        let recipes = state.store.tensorlake_recipe_rows().await?;
        let builds = state.recipe_builds();
        let active_places = builds.active_places();
        let mut views = Vec::new();
        for (name, recipe, build) in recipes {
            let mut candidates = build.recorded_places();
            // A failure kept only in the build registry (one with no recipe
            // entry to store it, such as a refused first Rebuild) counts as
            // visible state too, or an unusable place would hide its reason.
            let visible = |place: farhelm_proto::Place| {
                build.has_visible_state(place) || builds.has_unrecorded_failure(&name, place)
            };
            for place in &places {
                if (recipe.base.supports(place.place.provider()) || visible(place.place))
                    && !candidates.contains(&place.place)
                {
                    candidates.push(place.place);
                }
            }
            for &place in active_places.get(&name).into_iter().flatten() {
                if !candidates.contains(&place) {
                    candidates.push(place);
                }
            }
            for place in candidates {
                let listed = places.iter().find(|current| current.place == place);
                let view = builds.creation_view(&name, &recipe, &build, place, listed);
                if view.building
                    || match listed {
                        Some(_) => {
                            view.unavailable_reason.is_none()
                                || visible(place)
                                || recipe.base.sole_provider() == Some(place.provider())
                        }
                        None => build.has_resources(place),
                    }
                {
                    views.push(view);
                }
            }
        }
        Ok::<_, anyhow::Error>(views)
    }
    .await;
    match result {
        Ok(views) => axum::Json(views).into_response(),
        Err(error) => http_error(error),
    }
}

/// Rebuild targets an explicit place and admits work through its provider's
/// existing build engine. The feed carries progress after this response or after
/// Settings closes; the adapter never owns a second task or image registry.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RebuildRecipeRequest {
    pub(crate) place: farhelm_proto::Place,
}

/// Delegate explicit rebuild admission to the selected provider and shared job registry.
pub(crate) async fn rebuild_recipe(
    State(state): State<Arc<AppState>>,
    AxPath(name): AxPath<String>,
    body: Result<axum::Json<RebuildRecipeRequest>, axum::extract::rejection::JsonRejection>,
) -> axum::response::Response {
    let Ok(axum::Json(body)) = body else {
        return (axum::http::StatusCode::BAD_REQUEST, "invalid recipe place").into_response();
    };
    let provider = match state.manager.providers().get(body.place.provider()) {
        Ok(provider) => provider,
        Err(reason) => return (axum::http::StatusCode::CONFLICT, reason.0.host).into_response(),
    };
    match provider
        .rebuild_recipe(&name, body.place, Arc::clone(state.manager.events()))
        .await
    {
        Ok(()) => axum::http::StatusCode::ACCEPTED.into_response(),
        Err(error) => http_error(error),
    }
}

/// Environment tunnel engines are provider-owned. Public projection only selects
/// the already-observed view. No read starts a new listener or provider request.
impl HostKind {
    fn environment_tunnels(
        self,
        state: &AppState,
        host: HostId,
    ) -> Option<farhelm_proto::TunnelView> {
        match self {
            Self::Local | Self::Ssh => None,
            Self::Tensorlake => state.tensorlake.tunnel_view(host),
            Self::Podman => state
                .podman
                .as_ref()
                .and_then(|podman| podman.tunnel_view(host)),
        }
    }
}
