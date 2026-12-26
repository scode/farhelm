//! `/api/config/*`: configuration export, import inspection and import, the
//! helm's half of moving Farhelm's configuration to another machine.
//!
//! The store owns the bundle itself (`store::config_bundle`: what is exported,
//! how an untrusted bundle is unpacked, validated and migrated, and the one
//! transaction that replaces the portable configuration). This module owns
//! everything only the running helm knows: the HTTP surface, the locks that
//! keep live work from racing the replacement, and bringing the running helm
//! in line with what the transaction committed. The routes' contract is
//! R-TV26A; who may reach them is R-GTD84.
//!
//! # The three routes
//!
//! - `POST /api/config/export` takes [`ExportConfigRequest`] and answers the
//!   bundle file's bytes (`application/gzip`). Read-only, so cancellable.
//! - `POST /api/config/import/inspect` takes a bundle file as the body and
//!   answers [`ConfigBundleInspection`] for the confirmation dialog, with the
//!   database's blockers and the running helm's own. Read-only, so
//!   cancellable.
//! - `POST /api/config/import?expected_sha256=<hex>&allow_version_mismatch=<bool>`
//!   takes the same file again and replaces this helm's configuration with
//!   it, answering [`ConfigImportResult`]. Owned by the router (R-97TAW,
//!   R-S6GA7): once the request is accepted the import, including the live
//!   reconciliation after its commit, finishes even if the desktop app goes
//!   away, because a commit without its teardown would leave actors dialing
//!   hosts the registry no longer has (R-CWTPV).
//!
//! All three sit behind the device credential like every other UI route, and
//! no agent request verb reaches them: a supervisor or an agent's command
//! line can neither read a bundle (which may hold every saved secret) nor
//! replace this helm's configuration (R-KT45S). The bundle bodies travel as
//! plain HTTP, never on the UI channel (R-NBRS5).
//!
//! # Consent and order
//!
//! The import request repeats the digest the inspection reported, and the
//! bundle is checked against it before any lock is taken: the user confirmed
//! one exact file (R-MSEN9, R-D49ES). A bundle from another Farhelm version is refused
//! unless the request says the user accepted the mismatch.
//!
//! # Lock order
//!
//! An import takes, for every host at once, the locks host removal
//! (`ProvisioningService::delete_registered_host`) takes for one, plus the
//! helm-wide ones the rest of the helm already nests in a fixed order. Each
//! per-host kind is taken in ascending host ID order, so two holders of
//! several can never wait on each other. The order, outermost first:
//!
//! 1. every registered host's provisioning lock, taken without waiting: a host
//!    busy with a setup, update, uninstall or removal refuses the import
//!    rather than stalling it (the reason host removal never waits, R-09A25).
//!    The rows are read again once these are held, since every edit of a
//!    row's destination or Tailscale choice takes them, and a host added or
//!    removed in between refuses the import;
//! 2. the Tailscale destination lock of every ordinary SSH host that reaches
//!    its machine through Tailscale, since each of those is about to go
//!    (retarget and removal take it after the provisioning lock too);
//! 3. the tunnel mutation gate. It comes before any cache-write lock because
//!    its other holders take a cache-write lock under it: a session's Delete
//!    (`sessions::forget_deleted_session`) forgets the session from its
//!    host's cache while holding the gate, and an import that held a
//!    cache-write lock while waiting here would wait on that Delete forever;
//! 4. automatic-update admission, which the preference writer takes under the
//!    tunnel gate and nothing takes a tunnel or cache-write lock under;
//! 5. every host's cache-write lock, so no session-cache write or registry
//!    edit interleaves with the replacement;
//! 6. the Podman place-claim publication lock, which adoption takes under the
//!    cache-write lock;
//! 7. recipe admission, closed for the import's duration
//!    (`RecipeBuilds::admit_config_import`), a flag set under the build
//!    registry's own short-lived mutex.
//!
//! After the commit the removed hosts are torn down (actors stopped,
//! per-host state forgotten) and automatic sign-ins cancelled while all of
//! these are held. Outbound tunnels retire with their host's connection.
//! Release admission before closing the desktop's localhost tunnels, the
//! removed hosts' included, with the gate and later locks still held.
//!
//! A new holder of any two of these must take them in this order. R-DRTZS
//! states the same order for reviewers; change both together.
//!
//! Imports are serialized with each other by [`ConfigImports`] before any of
//! these, so a second import is refused as "another configuration import"
//! instead of naming the hosts the first one holds.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use axum::Json;
use axum::body::Bytes;
use axum::extract::{Query, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use farhelm_proto::gui_api::config_bundle::{
    ConfigBundleInspection, ConfigImportBlocker, ConfigImportResult, ExportConfigRequest,
};
use serde::Deserialize;

use crate::AppState;
use crate::manager::HostState;
use crate::store::config_bundle::{
    BundleHostRole, ConfigBundleError, ConfigImportApplied, ExportNotImportable, ExportTooLarge,
    MAX_BUNDLE_BYTES, REMOTE_HOSTS_CHANGED, StateDirNotUtf8,
};
use crate::store::{HostId, HostRow};

/// The body cap of the export request: one small JSON object.
pub(crate) const EXPORT_BODY_LIMIT: usize = 1024;

/// The body cap of the inspect and import routes: the largest bundle either
/// side handles. The store checks the same cap again, and the shared constant
/// is what the desktop app caps an export answer at.
pub(crate) const BUNDLE_BODY_LIMIT: usize = farhelm_proto::gui_api::config_bundle::MAX_BUNDLE_BYTES;

// The store keeps its own copy of the cap so no caller can hand it an
// unbounded buffer; the two must never drift apart.
const _: () = assert!(MAX_BUNDLE_BYTES == BUNDLE_BODY_LIMIT);

// ---- Export -----------------------------------------------------------------

/// `POST /api/config/export`: this helm's configuration as a bundle file,
/// with separate opt-ins for saved credentials and SSH host outbound tunnels.
///
/// Malformed bodies and storage failures get fixed replies. Only the local
/// log gets the underlying SQLite or OS cause (R-TD045).
pub(crate) async fn export(
    State(state): State<Arc<AppState>>,
    body: Result<Json<ExportConfigRequest>, axum::extract::rejection::JsonRejection>,
) -> Response {
    let Ok(Json(request)) = body else {
        return (
            StatusCode::BAD_REQUEST,
            "invalid configuration export request",
        )
            .into_response();
    };
    match state.store.export_config_bundle(request).await {
        Ok(bundle) => {
            // The digest is what the import's confirmation later binds to;
            // logging it lets an operator match an export to an import.
            tracing::info!(
                sha256 = %bundle.sha256,
                include_credentials = request.include_credentials,
                include_ssh_host_tunnels = request.include_ssh_host_tunnels,
                "configuration exported"
            );
            (
                [(header::CONTENT_TYPE, "application/gzip")],
                Bytes::from(bundle.bytes),
            )
                .into_response()
        }
        // R-039HR: a state folder that is not UTF-8 is refused by name,
        // which tells the user what to fix; no other diagnostic is shown.
        Err(error) if error.downcast_ref::<StateDirNotUtf8>().is_some() => {
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response()
        }
        // A configuration the import would refuse has no file to offer; the
        // store's fixed sentence says why, so it is shown as is.
        Err(error) if error.is::<ExportTooLarge>() || error.is::<ExportNotImportable>() => {
            (StatusCode::UNPROCESSABLE_ENTITY, error.to_string()).into_response()
        }
        Err(error) => {
            crate::store::warn_storage("configuration export failed in storage", &error);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the configuration could not be exported",
            )
                .into_response()
        }
    }
}

// ---- Inspect ----------------------------------------------------------------

/// `POST /api/config/import/inspect`: what importing this bundle file would
/// do, for the confirmation dialog. Writes nothing and takes no lock for
/// longer than a glance.
///
/// The store reports the blockers its database shows; this adds the ones only
/// the running helm knows, so the dialog can name everything that would
/// refuse the import now. The import checks all of them again under its
/// locks, so an empty list here promises nothing.
pub(crate) async fn inspect(State(state): State<Arc<AppState>>, body: Bytes) -> Response {
    let mut inspection: ConfigBundleInspection =
        match state.store.inspect_config_bundle(body.into()).await {
            Ok(inspection) => inspection,
            Err(error) => return refusal(error),
        };
    match live_blockers(&state).await {
        Ok(blockers) => inspection.blockers.extend(blockers),
        Err(error) => return refusal(ConfigBundleError::Storage(error)),
    }
    Json(inspection).into_response()
}

/// The running helm's own reasons to refuse an import right now, read
/// without taking anything: an import already running, this machine's own host
/// reporting another identity than the recorded one, hosts whose provisioning
/// lock is in use, recipes with work in flight, and provisioning work that
/// holds no host lock yet.
///
/// Nothing here may take a lock another operation tries without waiting:
/// host removal refuses as busy when its try fails (R-09A25), so an
/// inspection that took a host's provisioning lock even briefly could make a
/// concurrent removal fail for no reason.
async fn live_blockers(state: &AppState) -> anyhow::Result<Vec<ConfigImportBlocker>> {
    // A running import holds every host's provisioning lock itself, so its
    // hosts would all read as busy; name the import instead.
    if state.config_imports.running() {
        return Ok(vec![another_import()]);
    }
    let rows = sorted_rows(state).await?;
    let mut blockers = Vec::from_iter(outdated_local_identity(state, &rows));
    for row in &rows {
        if state.manager.host_provision_lock_in_use(row.id) {
            blockers.push(busy_host(row));
        }
    }
    blockers.extend(
        state
            .recipe_builds()
            .config_import_busy_recipes()
            .into_iter()
            .map(busy_recipe),
    );
    blockers.extend(
        state
            .provisioning
            .config_import_activity()
            .await
            .into_iter()
            .map(|what| ConfigImportBlocker::Busy { what }),
    );
    Ok(blockers)
}

// ---- Import -----------------------------------------------------------------

/// The import request's query: the consent the confirmation dialog gave.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ImportQuery {
    /// The `bundle_sha256` of the inspection the user confirmed (R-MSEN9).
    expected_sha256: String,
    /// Whether the user chose "Try to import it anyway" for a bundle from
    /// another Farhelm version. Absent means no.
    #[serde(default)]
    allow_version_mismatch: bool,
}

/// `POST /api/config/import`: replace this helm's configuration with the
/// bundle the user confirmed, then bring the running helm in line with it.
///
/// Router-owned (see the module docs), so this runs to the end once accepted.
pub(crate) async fn import(
    State(state): State<Arc<AppState>>,
    query: Result<Query<ImportQuery>, axum::extract::rejection::QueryRejection>,
    body: Bytes,
) -> Response {
    let Ok(Query(query)) = query else {
        return (
            StatusCode::BAD_REQUEST,
            "the import request must name the confirmed configuration file's digest",
        )
            .into_response();
    };
    match import_bundle(&state, body.into(), query).await {
        Ok(result) => Json(result).into_response(),
        Err(ImportFailure::Refused(error)) => refusal(error),
        Err(ImportFailure::NotReconciled(error)) => {
            crate::store::warn_storage(
                "configuration import committed, but the host connections could not be reconciled",
                &error,
            );
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the configuration was imported, but Farhelm could not start connecting to the imported hosts; \
                 restart Farhelm to connect to them",
            )
                .into_response()
        }
    }
}

/// Why an import did not answer success.
enum ImportFailure {
    /// Nothing was replaced.
    Refused(ConfigBundleError),
    /// The configuration was replaced and the removed hosts were torn down,
    /// but the registry sync that starts the imported hosts' actors failed.
    NotReconciled(anyhow::Error),
}

impl From<ConfigBundleError> for ImportFailure {
    fn from(error: ConfigBundleError) -> Self {
        Self::Refused(error)
    }
}

impl From<anyhow::Error> for ImportFailure {
    fn from(error: anyhow::Error) -> Self {
        Self::Refused(ConfigBundleError::Storage(error))
    }
}

/// Load, lock, apply and reconcile; see the module docs for the order.
async fn import_bundle(
    state: &AppState,
    bytes: Vec<u8>,
    query: ImportQuery,
) -> Result<ConfigImportResult, ImportFailure> {
    // Check the confirmed digest before taking any lock (R-TV26A).
    // Loading then locks the scratch registry to create and remove the
    // private copy. A malformed bundle never takes a lock on live state.
    let loaded = state
        .store
        .load_config_bundle(bytes, Some(query.expected_sha256))
        .await?;
    // `apply_config_bundle` checks the version too. Refuse a mismatch here
    // before locking live state or reporting unrelated blockers (R-TV26A).
    if loaded.manifest().farhelm_version != farhelm_proto::BUILD_VERSION
        && !query.allow_version_mismatch
    {
        return Err(ConfigBundleError::VersionMismatchNotAccepted {
            exported_version: loaded.manifest().farhelm_version.clone(),
        }
        .into());
    }

    let Some(_turn) = state.config_imports.begin() else {
        return Err(ConfigBundleError::Blocked(vec![another_import()]).into());
    };

    // ---- Locks, in the module docs' order --------------------------------
    let listed = sorted_rows(state).await?;
    let mut extra_blockers = Vec::new();
    let mut provisioning = Vec::with_capacity(listed.len());
    for row in &listed {
        match state.manager.try_host_provision_lock(row.id) {
            Some(guard) => provisioning.push(guard),
            None => extra_blockers.push(busy_host(row)),
        }
    }
    if !extra_blockers.is_empty() {
        // Some host is busy, so the import is refused whatever else holds.
        return Err(refused_early(state, &listed, extra_blockers).await);
    }

    // The rows are read again now that their provisioning locks are held.
    // A retarget, a Tailscale toggle or a removal finishing between the
    // first read and the locks would otherwise leave this import retiring a
    // stale destination's route; every such edit takes the provisioning lock,
    // so from here on these rows cannot change. A row that appeared or went
    // meanwhile was never locked, so the import is refused rather than
    // deleting or keeping it unlocked.
    let rows = sorted_rows(state).await?;
    if rows
        .iter()
        .map(|row| row.id)
        .ne(listed.iter().map(|row| row.id))
    {
        let changed = ConfigImportBlocker::Busy {
            what: REMOTE_HOSTS_CHANGED.to_string(),
        };
        return Err(refused_early(state, &rows, vec![changed]).await);
    }
    let removed_rows: Vec<&HostRow> = rows
        .iter()
        .filter(|row| match row.kind.config_bundle_role() {
            BundleHostRole::RemoteHost => true,
            BundleHostRole::ThisMachine | BundleHostRole::Excluded => false,
        })
        .collect();
    let mut destinations = Vec::new();
    for row in &removed_rows {
        if let Some(files) = state.provisioning.lock_tailscale_destination(row).await? {
            destinations.push(((*row).clone(), files));
        }
    }
    let tunnels = state.tunnels.mutation.lock().await;
    let policy = state.provisioning.automatic_update_admission.lock().await;
    let mut host_writes = Vec::with_capacity(rows.len());
    for row in &rows {
        // `None` for a row no actor has run for yet: nothing writes its cache.
        if let Some(guard) = state.manager.host_write_lock(row.id).await {
            host_writes.push(guard);
        }
    }
    let publication = state.podman_places.lock_claim_publication().await;
    extra_blockers.extend(outdated_local_identity(state, &rows));
    let recipes = match state.recipe_builds().admit_config_import() {
        Ok(admission) => Some(admission),
        Err(busy) => {
            extra_blockers.extend(busy.into_iter().map(busy_recipe));
            None
        }
    };
    extra_blockers.extend(
        state
            .provisioning
            .config_import_activity()
            .await
            .into_iter()
            .map(|what| ConfigImportBlocker::Busy { what }),
    );

    let expected_removed: BTreeSet<HostId> = removed_rows.iter().map(|row| row.id).collect();
    let sha256 = loaded.sha256().to_owned();
    let applied = state
        .store
        .apply_config_bundle(
            loaded,
            query.allow_version_mismatch,
            expected_removed,
            extra_blockers,
        )
        .await?;

    // ---- Committed: reconcile the running helm --------------------------
    //
    // Everything from here on runs whatever the outcome, because the
    // configuration is already replaced.
    tracing::info!(
        sha256 = %sha256,
        removed_hosts = applied.removed_ssh_hosts.len(),
        "configuration imported"
    );
    // First, so that nothing that goes wrong below can reopen recipe admission
    // without it. This is also what refuses work that began before the commit
    // and has not registered yet, open Add sandbox offers included (R-DRTZS).
    if let Some(recipes) = &recipes {
        recipes.clear_unrecorded_failures();
    }
    // Torn down while automatic-update admission is still closed, so no
    // automatic update can be admitted for a removed host whose actor has
    // not stopped yet. Its outbound tunnels retire with the actor.
    tear_down_removed_hosts(state, &applied).await;
    if applied.auto_update_remote_hosts_disabled {
        // Under the admission lock, as the preference writer does: an
        // automatic sign-in admitted before the commit must not go on.
        state.provisioning.cancel_automatic_sign_ins();
    }
    // Release before closing desktop localhost tunnels, as the preference writer does:
    // admission must not wait behind a listener shutdown.
    drop(policy);
    // Tunnel consent was reset, so the next tunnel asks its warning again
    // (R-Z0J91); a listener left open would outlive the consent it had. This
    // also closes removed hosts' localhost tunnels, still under the gate, as
    // Remove and uninstall do for one host (`hosts::close_removed_host_locked`).
    state.tunnels.close_all_locked().await;
    drop(recipes);
    drop(publication);
    drop(host_writes);
    drop(tunnels);
    // Retiring a Tailscale route waits on its ssh masters to exit, so it runs
    // with only every host's provisioning lock and the removed hosts'
    // destination locks still held.
    for (row, files) in destinations {
        state
            .provisioning
            .cleanup_tailscale_route(&row, files, true)
            .await;
    }
    drop(provisioning);

    // Registry first, then actors (R-VW8VG): this starts the imported hosts'
    // connections, which find their supervisors still owned by the old
    // machine and offer Take over (R-QPEP8).
    let synced = state.manager.sync_registry().await;
    if applied.ntfy_waiting {
        // The first listing after waiting alerts are on is each host's
        // quiet baseline (R-VVY0N); take it now, as an ntfy save does.
        state.manager.refresh_all_now();
    }
    state.manager.events().bump();
    synced.map_err(ImportFailure::NotReconciled)?;
    Ok(applied.result)
}

/// Tear down every ordinary SSH host the import deleted, by the IDs its
/// transaction reported, with the same teardown host removal uses.
///
/// The caller still holds each host's provisioning and cache-write locks, the
/// tunnel mutation gate, automatic-update admission and the place-claim
/// publication lock. Each actor is
/// stopped by the committed ID, with no registry read that could fail and
/// leave it dialing (R-74XK6); delivery state goes with it (R-GNCXH). Its
/// outbound tunnels retire with the connection. The caller closes desktop
/// localhost tunnels after releasing automatic-update admission, still under the gate.
async fn tear_down_removed_hosts(state: &AppState, applied: &ConfigImportApplied) {
    for &removed in &applied.removed_ssh_hosts {
        let stopped = state
            .provisioning
            .forget_deleted_host_locked(removed, crate::provisioning::RunTask::Abort)
            .await;
        crate::hosts::forget_removed_host_seal(&state.manager, removed);
        // A Podman check of the removed host's endpoint means nothing now.
        state.podman_places.invalidate_check(removed);
        tracing::info!(
            host = removed,
            stopped,
            "configuration import removed the host and stopped its connection actor"
        );
    }
}

// ---- Shared pieces ------------------------------------------------------------

/// An import refused before it takes the locks past the provisioning ones
/// (a busy host, or hosts added or removed meanwhile), naming `blockers` and
/// everything else the inspection would name, so the user sees all there is
/// to clear at once.
///
/// Every addition is a read that takes nothing: what this machine's own host
/// in `rows` reports, the database's blockers without the apply's write
/// transaction (a refusal has nothing to commit), and the recipe and
/// provisioning work in flight. A storage failure reading them refuses as
/// storage instead.
async fn refused_early(
    state: &AppState,
    rows: &[HostRow],
    mut blockers: Vec<ConfigImportBlocker>,
) -> ImportFailure {
    blockers.extend(outdated_local_identity(state, rows));
    match state.store.config_import_database_blockers().await {
        Ok(database) => blockers.extend(database),
        Err(error) => return error.into(),
    }
    blockers.extend(
        state
            .recipe_builds()
            .config_import_busy_recipes()
            .into_iter()
            .map(busy_recipe),
    );
    blockers.extend(
        state
            .provisioning
            .config_import_activity()
            .await
            .into_iter()
            .map(|what| ConfigImportBlocker::Busy { what }),
    );
    ConfigBundleError::Blocked(blockers).into()
}

/// The one-import-at-a-time marker, one per helm (`AppState::config_imports`).
///
/// Imports would serialize anyway, since each needs every host's provisioning
/// lock, but a second import would then be refused as busy work on the hosts
/// the first one holds, which tells the user nothing true. This marker is
/// taken before any of those locks so the refusal names the real reason, and
/// it can be read without taking it, so an inspection meanwhile says the
/// same thing instead of reporting the first import's hosts as busy.
#[derive(Default)]
pub(crate) struct ConfigImports {
    running: AtomicBool,
}

impl ConfigImports {
    /// Mark an import as running, or `None` if one already is. The marker
    /// clears when the returned turn drops, however the import ends; the
    /// import route is owned, so that is only after its reconciliation.
    fn begin(&self) -> Option<ImportTurn<'_>> {
        self.running
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .ok()
            .map(|_| ImportTurn { imports: self })
    }

    /// Whether an import is running right now; stale as soon as it returns.
    fn running(&self) -> bool {
        self.running.load(Ordering::Acquire)
    }
}

/// A running import's hold on [`ConfigImports`].
struct ImportTurn<'a> {
    imports: &'a ConfigImports,
}

impl Drop for ImportTurn<'_> {
    fn drop(&mut self) {
        self.imports.running.store(false, Ordering::Release);
    }
}

/// The blocker for an import refused because another one is running.
fn another_import() -> ConfigImportBlocker {
    ConfigImportBlocker::Busy {
        what: "another configuration import".to_string(),
    }
}

/// Every registered row, in ascending ID order: the order every lock is
/// taken in.
async fn sorted_rows(state: &AppState) -> anyhow::Result<Vec<HostRow>> {
    let mut rows = state.store.list_hosts().await?;
    rows.sort_by_key(|row| row.id);
    Ok(rows)
}

/// The blocker for this machine's own host while the helm knows that it
/// reports another identity than the one recorded in `rows` (R-NEN0F,
/// R-K156Q). The import compares SSH hosts in the bundle with the recorded
/// identity, so it would miss one that is this machine under its new identity
/// and leave that host its trust (R-YQD2C).
///
/// A host with no recorded identity is the database's own blocker, so the two
/// never name the same thing twice. Only the state shown now is read, so a
/// host that is connecting or unreachable is not refused, even if it reported
/// another identity before the user pressed Retry: refusing on those states
/// would keep a user whose supervisor is down from importing at all.
fn outdated_local_identity(state: &AppState, rows: &[HostRow]) -> Option<ConfigImportBlocker> {
    let local = rows
        .iter()
        .find(|row| match row.kind.config_bundle_role() {
            BundleHostRole::ThisMachine => true,
            BundleHostRole::RemoteHost | BundleHostRole::Excluded => false,
        })?;
    local.host_identity.as_ref()?;
    matches!(
        state.manager.state_for_registry_row(local)?,
        HostState::IdentityMismatch { .. } | HostState::Duplicate { .. }
    )
    .then_some(ConfigImportBlocker::LocalHostUnidentified)
}

/// The blocker for a host whose provisioning lock is taken.
fn busy_host(row: &HostRow) -> ConfigImportBlocker {
    ConfigImportBlocker::Busy {
        what: format!(
            "a setup, update, uninstall or removal of {}",
            row.display_name()
        ),
    }
}

/// The blocker for a recipe with a build, preparation, place job or Delete
/// in flight.
fn busy_recipe(recipe: String) -> ConfigImportBlocker {
    ConfigImportBlocker::Busy {
        what: format!("work on recipe {recipe}"),
    }
}

/// One blocker as the refusal's text names it.
fn describe(blocker: &ConfigImportBlocker) -> String {
    match blocker {
        ConfigImportBlocker::EnvironmentHost { name } => {
            format!("the sandbox or container {name} (delete it first)")
        }
        ConfigImportBlocker::RecipeArtifacts { recipe } => {
            format!("recipe {recipe}'s built images or unfinished work (delete the recipe first)")
        }
        ConfigImportBlocker::Busy { what } => format!("{what} (wait for it to finish)"),
        ConfigImportBlocker::LocalHostUnidentified => {
            "your local host isn't connected (wait for it to connect, or open Hosts to see what it needs, such as \
             Take over)"
                .to_string()
        }
    }
}

/// The HTTP answer for a refused load, inspection or import.
///
/// Only local storage errors may supply diagnostics to the log. Bundle
/// refusals stay fixed (R-XQSR9). R-R73TB: each status is chosen here for
/// what the desktop app does with it, not carried over from the store.
fn refusal(error: ConfigBundleError) -> Response {
    let status = match &error {
        // The file is not something this build can import: the user picks
        // another file.
        ConfigBundleError::Malformed(_)
        | ConfigBundleError::Invalid(_)
        | ConfigBundleError::OverLimit(_)
        | ConfigBundleError::UnsupportedSchema { .. } => StatusCode::UNPROCESSABLE_ENTITY,
        // The request does not match what the user confirmed, or this
        // machine has something to settle first: the dialog stays open with
        // the reason.
        ConfigBundleError::VersionMismatchNotAccepted { .. }
        | ConfigBundleError::DigestMismatch
        | ConfigBundleError::Blocked(_) => StatusCode::CONFLICT,
        // This machine's own state folder cannot hold the scratch copy
        // (R-039HR); the message names the folder, so it is shown as is.
        ConfigBundleError::StateDirNotUtf8(_) => StatusCode::INTERNAL_SERVER_ERROR,
        ConfigBundleError::Storage(cause) => {
            crate::store::warn_storage("configuration bundle storage failed", cause);
            StatusCode::INTERNAL_SERVER_ERROR
        }
    };
    (status, refusal_message(&error)).into_response()
}

/// The text a refusal answers with: the store's fixed sentence, followed for
/// a blocked import by every blocker in the order found.
fn refusal_message(error: &ConfigBundleError) -> String {
    match error {
        ConfigBundleError::Blocked(blockers) if !blockers.is_empty() => format!(
            "{error}: {}",
            blockers.iter().map(describe).collect::<Vec<_>>().join("; ")
        ),
        _ => error.to_string(),
    }
}

#[cfg(test)]
#[path = "config_routes_tests.rs"]
mod tests;
