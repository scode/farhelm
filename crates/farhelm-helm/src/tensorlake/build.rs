//! Recipe snapshots: a built software layer, then a lazy Farhelm installation
//! checkpoint that new hosts clone. Each layer has independent task admission.
//!
//! A build creates a builder sandbox from the recipe's base
//! ([`TENSORLAKE_BASE_IMAGE`] for Tensorlake Ubuntu) with the recipe's size,
//! checks the base's requirements ([`build_script::ready`]), installs its apt
//! packages and the two agents (the scripts are in `build_script.rs`),
//! empties `/etc/machine-id`, takes a filesystem snapshot and waits for it
//! to complete, records the snapshot ID, terminates the builder and sweeps
//! the builder's other snapshots under R-D6B9J. A rebuild does the same
//! and then deletes the recipe's previous snapshot. Sandboxes already
//! started from it keep working (checked live).
//!
//! # Billing is the invariant
//!
//! Every builder and snapshot bills until deleted. The engine tracks what
//! it still has to clean up in the recipe's `state_json`
//! ([`crate::environment::recipes::RecipeState`]). Once the sweep succeeds,
//! Farhelm stops tracking snapshots it spared as recipe bases (R-0JKHE).
//!
//! The shared state also holds Podman artifacts by place. Every Tensorlake
//! read-modify-write preserves those fields in the same immediate transaction.
//!
//! - the builder's sandbox ID is persisted right after create returns. Its
//!   name alone is not enough: once terminated, a sandbox can no longer be
//!   found by name reliably, and its snapshots are attributable only by its
//!   ID;
//! - a crash before that point leaves the pending-create marker written
//!   before the request, which lets the next build recover by name. A name
//!   match without that marker is not evidence that this helm created it;
//! - the new snapshot's ID is recorded in the same write that moves the old
//!   one to `retired_snapshots`, so the old one is deleted only after the new
//!   one is recorded, and a crash between the two leaves both recorded;
//! - a builder ID or retired snapshot is removed from the state only after
//!   Tensorlake confirmed the deletion, or answered "not found" to a key known
//!   to reach it ([`super::reach`]), or the user chose to forget it (R-2665F).
//!
//! What the saved key cannot confirm stays recorded. A build or preparation
//! sets it aside and goes on ([`super::records`]); the recipe's deletion
//! refuses, and may then offer to forget it.
//!
//! Nothing runs at helm start (no reconcile pass). A build the helm's exit
//! interrupted shows as interrupted (a persisted `build_started_at` with no
//! live build), and the next build or the recipe's deletion finishes the
//! cleanup from what the state records.
//!
//! # One build per recipe
//!
//! [`RecipeBuilds`] is the in-memory registry: at most one build per recipe
//! (a second Build click joins the running one), different recipes build
//! concurrently with one builder each. A build is a task the registry owns,
//! not the HTTP request that started it. Progress is a `watch` channel the
//! recipes GET reads, plus a feed bump per step so clients re-read.
//!
//! Deleting a recipe cancels its build and then cleans up. Cancellation is
//! cooperative: only the waits on Tensorlake and on the sandbox (API calls,
//! script runs, poll sleeps) are cancelled, never a state write, so a
//! cancelled build has recorded everything it created before the delete
//! reads the state.
//!
//! Preparation follows the same ownership rules in a separate sandbox. Its
//! installer ([`SnapshotPreparer`]) receives no recipe credentials or host ID and
//! returns only after supervisor state is absent. A per-recipe mutex excludes
//! source retirement through clone create, durable ID recording and Running.
//! Installation does not hold that mutex: Rebuild may publish meanwhile, and
//! ensure-prepared rechecks the source before returning. This mutex is not a
//! durable dependency registry; interrupted creates retain ordinary vendor
//! failure/retry behavior when source retirement overlaps them.

use std::{
    future::Future,
    sync::{Arc, Mutex},
    time::Duration,
};

use farhelm_proto::tensorlake::recipes::{
    BuildSnapshot, BuildStep, PrepareStep, RecipeBase, RecipeSize,
};
use farhelm_proto::tensorlake::{MachineRecord, MachineRole, RecordedEntry};
use serde::{Deserialize, Serialize};
use tokio::sync::watch;

use super::api::{
    ApiKey, CreateSandbox, Resources, SandboxSource, SandboxStatus, SnapshotStatus, SnapshotType,
    StartObservation, StatusPolls, TensorlakeApi, TensorlakeError, format_start_timeout,
    format_termination_reason,
};
use super::build_script::{self, ReadinessSubject};
use super::config::helm_tag;
use super::prepared::{PreparedSnapshot, SnapshotPreparer};
use super::reach::{Settled, Unconfirmed, Unsettled, may_still_appear, settle};
use super::records::{SetAside, machine_name};
use super::shell::{SandboxShell, ShellFailure, ShellOutput};
use super::ssh::TensorlakeSshAccess;
use super::ssh_key::SshKeyStore;
use crate::AppState;
use crate::environment::{
    build::{CONFIG_IMPORT_OVERLAP, DeleteGuard, RecipeBuilds, SnapshotClaim, SnapshotProtection},
    recipes::{
        Recipe as StoredRecipe, RecipeState, Refusal, now_secs, refusal_response, storage_failure,
        view_response,
    },
};
use crate::{feed::FleetEvents, store::HelmStore};
use axum::{
    body::Bytes,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};

/// How long a recipe's deletion gives its build and preparation machines
/// together to shut down and be swept.
///
/// Less than [`crate::sessions::HOST_REPLY_BOUND`], and less than the wait a
/// build allows. A second Delete has no job left to cancel, so with this limit
/// the reason a machine cannot be cleaned up arrives in its reply. With the
/// longer wait every Delete would time out first, and "delete it again to see
/// why" would never show anything (R-KF51V).
const DELETE_SWEEP_WAIT: Duration = Duration::from_secs(15);

/// The account adapter translates its own cleanup errors to HTTP failures.
/// Only Tensorlake errors are safe to show verbatim.
#[derive(Debug)]
pub(super) enum CleanupRefusal {
    Missing,
    NoApiKey,
    Tensorlake(String),
    /// The user has not agreed to forget all the doubtful entries. Reachable
    /// current snapshots stay in use and out of this list. `reason` is a
    /// sentence without its period.
    Unconfirmed {
        reason: String,
        entries: Vec<RecordedEntry>,
    },
    Storage(anyhow::Error),
}

/// A recorded entry the key could not confirm, and why.
struct Doubt {
    entry: RecordedEntry,
    why: Unconfirmed,
}

/// The standard Tensorlake Ubuntu base. The one place its image
/// is named: goal D1's fallback, should Tensorlake's ssh to CAS-format
/// sandboxes regress, changes this to `tensorlake/legacy/ubuntu-systemd`.
pub(crate) const TENSORLAKE_BASE_IMAGE: &str = "tensorlake/ubuntu-systemd";

/// The name prefix of every builder sandbox. Specific on purpose: the
/// repository's Tensorlake test harness names its sandboxes `farhelm-sbx-`
/// (`.agents/tensorlake.md`), and the orphan list must never take one of those
/// for a builder.
pub(crate) const BUILDER_PREFIX: &str = "farhelm-build-";

/// Separate namespace so preparation cannot occupy the recipe's build name.
pub(crate) const PREPARER_PREFIX: &str = "farhelm-prepare-";

/// A deterministic name permits recovery only with its pending-create marker.
pub(crate) fn preparer_name(tag: &str, recipe: &str) -> String {
    format!("{PREPARER_PREFIX}{tag}-{recipe}")
}

/// The builder's idle timeout, in seconds. A builder only goes idle if the
/// helm died mid-build (an open ssh channel counts as activity); then this
/// bounds how long it bills as a running sandbox before Tensorlake suspends
/// it, leaving a suspend snapshot the next build sweeps.
pub(crate) const BUILDER_IDLE_TIMEOUT_SECS: u64 = 900;

/// The builder sandbox's name for a recipe: `farhelm-build-<helm tag>-<recipe>`.
///
/// Fixed per recipe and helm, so a build can find a builder an earlier crash
/// left before its ID was recorded, and so the orphan list can attribute it.
/// The recipe name's grammar (`check_recipe_name`) is a subset of a
/// Tensorlake name's, so no sanitizing happens and two recipes can never
/// share a builder.
pub(crate) fn builder_name(tag: &str, recipe: &str) -> String {
    let name = format!("{BUILDER_PREFIX}{tag}-{recipe}");
    debug_assert!(name.len() <= 63, "{name}");
    name
}

/// Only the live progress line gets the wait note. The same step label
/// also appears in saved failures, when the wait is already over.
fn with_wait_note(mut line: String, note: Option<&str>) -> String {
    if let Some(note) = note {
        line.push_str(" — ");
        line.push_str(note);
    }
    line
}

/// How long each wait of a build may take. Fields rather than constants so
/// tests can use the same engine with its real values under paused time.
#[derive(Clone, Debug)]
pub(crate) struct BuildTimings {
    /// Between two status reads of a sandbox or snapshot.
    pub(crate) poll: Duration,
    /// For the builder or preparer to run after create. Tensorlake may wait for capacity.
    pub(crate) start: Duration,
    /// For the builder or preparer name to become free, including an unrelated occupant
    /// this helm must leave alone.
    pub(crate) name_free: Duration,
    /// For ssh to reach the builder: its sshd can lag its "running" state.
    pub(crate) connect_window: Duration,
    /// Between two connection attempts within that window.
    pub(crate) connect_pause: Duration,
    /// Each script's bound.
    pub(crate) ready: Duration,
    pub(crate) packages: Duration,
    pub(crate) agent: Duration,
    pub(crate) prepare: Duration,
    /// For the snapshot to complete.
    pub(crate) snapshot: Duration,
    /// For the best-effort cleanup after a failed build.
    pub(crate) failure_sweep: Duration,
}

impl Default for BuildTimings {
    fn default() -> Self {
        Self {
            poll: Duration::from_secs(2),
            start: Duration::from_secs(15 * 60),
            name_free: Duration::from_secs(2 * 60),
            connect_window: Duration::from_secs(60),
            connect_pause: Duration::from_secs(3),
            // systemd gets 180 s inside the script.
            ready: Duration::from_secs(4 * 60),
            packages: Duration::from_secs(45 * 60),
            agent: Duration::from_secs(10 * 60),
            prepare: Duration::from_secs(2 * 60),
            snapshot: Duration::from_secs(30 * 60),
            failure_sweep: Duration::from_secs(2 * 60),
        }
    }
}

// ---------------------------------------------------------------------------
// Persisted state
// ---------------------------------------------------------------------------

/// The snapshot a build recorded. Times are seconds since the epoch.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub(crate) struct BuiltSnapshot {
    pub(crate) id: String,
    pub(crate) built_at: i64,
    /// Missing in older state, whose builds always used Tensorlake Ubuntu.
    pub(crate) base: RecipeBase,
    /// The builder's disk, which is the smallest disk a sandbox started from
    /// this snapshot can have.
    pub(crate) disk_gb: u32,
    pub(crate) packages: Vec<String>,
    pub(crate) claude_version: Option<String>,
    pub(crate) codex_version: Option<String>,
}

/// How the last build failed, for the list's status line.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub(crate) struct FailureRecord {
    pub(crate) step: BuildStep,
    pub(crate) message: String,
    pub(crate) at: i64,
}

/// A running build's progress, as the GET reports it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Progress {
    pub(crate) step: BuildStep,
    pub(crate) started_at: i64,
}

/// A running snapshot build. Delete must take and await its task before cleanup.
pub(crate) struct ActiveBuild {
    pub(crate) progress: watch::Sender<Progress>,
    /// Set to true to cancel the build at its next wait.
    cancel: watch::Sender<bool>,
    /// The build's task, taken by whoever waits for it to end (a delete).
    task: Mutex<Option<tokio::task::JoinHandle<()>>>,
}

/// What a build request may do to a snapshot the recipe already has. Every
/// request joins a build that is already running, whatever its intent.
///
/// That leaves R-327ED's known gap: a rebuild can join a missing-only build
/// that is about to stop. The window is one store write long and the snapshot
/// is seconds old, so joining stays simple instead of carrying the stronger
/// intent over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BuildIntent {
    /// Build even if that replaces the current snapshot.
    Always,
    /// Never replace a snapshot. For a Build pressed on a view that showed none,
    /// and for a host's setup that found none. Either can be out of date by the
    /// time the build would start.
    OnlyMissing,
}

/// How an admitted build request was met.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BuildStart {
    /// A build of the recipe is running, started by this request or joined.
    Running,
    /// The recipe already had the snapshot that was asked for. Nothing started.
    AlreadyBuilt,
}

/// Setup's host has a smaller disk than the recipe's snapshot needs (R-V9QJ4).
///
/// Only setup compares the two this way, and it does so after the host is
/// registered, when its size can no longer change (R-1Q83D). So the text never
/// suggests a larger recipe disk or host alone, also not in a first setup. A
/// size that is wrong from the start is refused before that, with words of its
/// own.
#[derive(Debug, thiserror::Error)]
#[error(
    "This host's disk is {host_gb} GB and can't change, but the recipe's snapshot needs {snapshot_gb} GB. \
     Rebuild the recipe's snapshot with a disk of at most {host_gb} GB and run setup again, or delete \
     this host and add it again with a recipe disk of at least {snapshot_gb} GB"
)]
pub(crate) struct SnapshotTooLarge {
    pub(crate) snapshot_gb: u32,
    pub(crate) host_gb: u32,
}

/// The ID of a built snapshot, or a refusal if `host`'s disk is too small.
fn usable(snapshot: BuiltSnapshot, host: &StoredRecipe) -> anyhow::Result<String> {
    let host_gb = host.sandbox_size()?.disk_gb;
    if snapshot.disk_gb > host_gb {
        return Err(SnapshotTooLarge {
            snapshot_gb: snapshot.disk_gb,
            host_gb,
        }
        .into());
    }
    Ok(snapshot.id)
}

/// Why a build did not start.
#[derive(Debug)]
pub(crate) enum StartRefusal {
    Missing,
    /// The shared catalog can contain bases this build engine cannot use.
    UnsupportedBase,
    NoApiKey,
    /// Farhelm's ssh key is missing or unreadable; the text says which.
    NoSshKey(String),
    /// The recipe is being deleted.
    Deleting,
    /// A configuration import is replacing the recipe catalog right now, or
    /// replaced it while this request was reading what it would build with.
    ConfigImport,
    Storage(anyhow::Error),
}

/// Account handles and installer used only by the snapshot jobs. Keeping
/// these together lets the shared registry own the jobs without performing
/// any Tensorlake API or shell operations.
pub(crate) struct SnapshotBuilder {
    api: Arc<dyn TensorlakeApi>,
    shell: Arc<dyn SandboxShell>,
    preparer: Arc<dyn SnapshotPreparer>,
    /// `None` for a helm without a state directory, which keeps no key.
    ssh_keys: Option<Arc<SshKeyStore>>,
    timings: BuildTimings,
    /// Makes the next write of a new builder's ID fail, for tests of the
    /// window between a create and its record.
    #[cfg(test)]
    fail_builder_record: std::sync::atomic::AtomicBool,
    /// The preparation counterpart exercises ownership after an acknowledged
    /// create whose durable ID write fails.
    #[cfg(test)]
    fail_preparer_record: std::sync::atomic::AtomicBool,
}

/// What one build works with, fixed when it starts.
struct BuildContext {
    recipe: String,
    builder: String,
    key: ApiKey,
    access: TensorlakeSshAccess,
    size: RecipeSize,
    base: RecipeBase,
    packages: Vec<String>,
    events: Arc<FleetEvents>,
    progress: watch::Sender<Progress>,
    cancel: watch::Receiver<bool>,
    started_at: i64,
    /// Rechecked as the build takes ownership of the recipe ([`RecipeBuilds::run`]).
    intent: BuildIntent,
}

impl BuildContext {
    /// Enter `step`: publish it and tell clients to re-read.
    fn enter(&self, step: BuildStep) {
        self.progress.send_replace(Progress {
            step,
            started_at: self.started_at,
        });
        self.events.bump();
    }
}

/// Why a build stopped early.
enum Stop {
    /// A delete cancelled it; the delete cleans up.
    Cancelled,
    Failed(BuildStep, String),
}

/// What a step's failure says: a step failure with its message.
fn failed(step: BuildStep, message: impl std::fmt::Display) -> Stop {
    Stop::Failed(step, message.to_string())
}

/// A storage failure inside a build fails the build at `step`; the error is
/// logged in full and shown as a fixed sentence.
fn storage(step: BuildStep, error: anyhow::Error) -> Stop {
    tracing::warn!("Tensorlake snapshot build: storage failed: {error:#}");
    failed(step, "Farhelm could not save the build's progress")
}

impl RecipeBuilds {
    /// Inject the exact installer and version selected at helm assembly. Detached
    /// tests use an explicit unavailable installer; production has no late fallback.
    pub(crate) fn new(
        store: HelmStore,
        api: Arc<dyn TensorlakeApi>,
        shell: Arc<dyn SandboxShell>,
        ssh_keys: Option<Arc<SshKeyStore>>,
        timings: BuildTimings,
        preparer: Arc<dyn SnapshotPreparer>,
        helm_version: String,
    ) -> Self {
        Self::with_snapshots(
            store,
            helm_version,
            SnapshotBuilder {
                api,
                shell,
                ssh_keys,
                timings,
                preparer,
                #[cfg(test)]
                fail_builder_record: std::sync::atomic::AtomicBool::new(false),
                #[cfg(test)]
                fail_preparer_record: std::sync::atomic::AtomicBool::new(false),
            },
        )
    }

    /// The saved API key, if any.
    async fn api_key(&self) -> anyhow::Result<Option<ApiKey>> {
        Ok(self.store.tensorlake_config().await?.api_key())
    }

    /// Start a build of the recipe `name`, or join the one already running
    /// (a second Build, Rebuild or Retry click starts nothing).
    ///
    /// Refuses a base that Tensorlake cannot build before resource work, a
    /// recipe that does not exist, and a helm
    /// without an API key or ssh key. `events` is bumped at every step.
    pub(crate) async fn start_or_join(
        self: &Arc<Self>,
        name: &str,
        events: Arc<FleetEvents>,
    ) -> Result<(), StartRefusal> {
        self.start_definition(name, events, None, BuildIntent::Always)
            .await
            .map(|_| ())
    }

    /// Build the recipe `name` only if it has no snapshot, or join the build
    /// already running. Refuses for the same reasons as [`Self::start_or_join`].
    ///
    /// This is for a client offering to build a missing snapshot. Its view can
    /// be older than a build someone else started and finished, and that press
    /// must not buy a rebuild (R-327ED).
    pub(crate) async fn build_missing(
        self: &Arc<Self>,
        name: &str,
        events: Arc<FleetEvents>,
    ) -> Result<BuildStart, StartRefusal> {
        self.start_definition(name, events, None, BuildIntent::OnlyMissing)
            .await
    }

    /// Build the definition a host's confirmation froze, while retaining the
    /// same per-recipe admission as Settings' rebuild action. The public
    /// rebuild route passes no override and reads the current definition.
    async fn start_definition(
        self: &Arc<Self>,
        name: &str,
        events: Arc<FleetEvents>,
        frozen: Option<StoredRecipe>,
        intent: BuildIntent,
    ) -> Result<BuildStart, StartRefusal> {
        // The job stays registered until its last provider call settles.
        // A Delete can already have cancelled it, so even a join needs
        // admission. Recheck after the asynchronous prerequisite reads. A
        // whole import can commit during those reads, so the recheck compares
        // against the imports seen before them.
        let can_join = |registry: &crate::environment::build::Registry, imports_seen| {
            if registry.is_deleting(name) {
                return Err(StartRefusal::Deleting);
            }
            registry
                .ensure_not_imported(imports_seen)
                .map_err(|_| StartRefusal::ConfigImport)?;
            Ok(registry.active.contains_key(name))
        };
        let imports_seen = {
            let registry = self.registry();
            let imports_seen = registry.import_generation();
            if can_join(&registry, imports_seen)? {
                return Ok(BuildStart::Running);
            }
            imports_seen
        };
        let (stored, state) = self
            .store
            .tensorlake_recipe_row(name)
            .await
            .map_err(StartRefusal::Storage)?
            .ok_or(StartRefusal::Missing)?;
        let spec = frozen.unwrap_or(stored);
        if !spec.base.supports(farhelm_proto::ProviderKind::Tensorlake) {
            return Err(StartRefusal::UnsupportedBase);
        }
        if intent == BuildIntent::OnlyMissing && state.snapshot.is_some() {
            return Ok(BuildStart::AlreadyBuilt);
        }
        let key = self
            .api_key()
            .await
            .map_err(StartRefusal::Storage)?
            .ok_or(StartRefusal::NoApiKey)?;
        let access = self.ssh_access().await.map_err(StartRefusal::NoSshKey)?;
        let tag = helm_tag(
            &self
                .store
                .registry_namespace()
                .await
                .map_err(StartRefusal::Storage)?,
        );

        let mut registry = self.registry();
        if can_join(&registry, imports_seen)? {
            return Ok(BuildStart::Running);
        }
        let started_at = now_secs();
        let (progress, _) = watch::channel(Progress {
            step: BuildStep::Cleaning,
            started_at,
        });
        let (cancel, cancel_rx) = watch::channel(false);
        let active = Arc::new(ActiveBuild {
            progress: progress.clone(),
            cancel,
            task: Mutex::new(None),
        });
        let context = BuildContext {
            recipe: name.to_string(),
            builder: builder_name(&tag, name),
            key,
            access,
            size: spec.sandbox_size().map_err(StartRefusal::Storage)?,
            base: spec.base,
            packages: spec.packages,
            events,
            progress,
            cancel: cancel_rx,
            started_at,
            intent,
        };
        let engine = Arc::clone(self);
        let mine = Arc::clone(&active);
        // The task removes its own entry when it ends; it cannot get there
        // before the entry exists, because removing needs the registry lock
        // held here until the insert below.
        let task = tokio::spawn(async move {
            engine.run(&context).await;
            let mut registry = engine.registry();
            if registry
                .active
                .get(&context.recipe)
                .is_some_and(|current| Arc::ptr_eq(current, &mine))
            {
                registry.active.remove(&context.recipe);
            }
            drop(registry);
            context.events.bump();
        });
        *active.task.lock().expect("build task slot poisoned") = Some(task);
        registry.active.insert(name.to_string(), active);
        Ok(BuildStart::Running)
    }

    /// Return a recipe's built snapshot, building it when absent
    /// and joining an already running rebuild. A host keeps its confirmed
    /// definition; edits made while confirmation was open cannot change the
    /// base, packages or size of a build it starts. Unsupported bases refuse
    /// even when an older Tensorlake snapshot remains recorded. Existing snapshots keep the
    /// recipe's explicit-rebuild semantics (base or package edits do not rebuild).
    /// Progress follows the same watch channel Settings reads, without a
    /// second builder, detached waiter, or polling timer.
    pub(crate) async fn ensure_snapshot<F, Fut>(
        self: &Arc<Self>,
        name: &str,
        frozen: &StoredRecipe,
        events: Arc<FleetEvents>,
        mut progress: F,
    ) -> anyhow::Result<String>
    where
        F: FnMut(String) -> Fut,
        Fut: Future<Output = ()>,
    {
        anyhow::ensure!(
            frozen
                .base
                .supports(farhelm_proto::ProviderKind::Tensorlake),
            "this recipe's base cannot run on Tensorlake"
        );
        let state = self
            .store
            .tensorlake_recipe_state(name)
            .await?
            .ok_or_else(|| anyhow::anyhow!("the recipe no longer exists"))?;
        if !self.is_building(name)
            && let Some(snapshot) = state.snapshot
        {
            return usable(snapshot, frozen);
        }
        self.join_or_build_missing(name, frozen, events, &mut progress)
            .await
    }

    /// The part of [`Self::ensure_snapshot`] after it found no snapshot to use,
    /// or a build running.
    ///
    /// Other builds go on between that read and this start. One that finished
    /// may have left the snapshot this setup needs, and one that failed may
    /// have been a Rebuild that kept the old snapshot. So this asks only for a
    /// missing snapshot: replacing one is an explicit Rebuild's business
    /// (R-AM4NQ), and it is billed.
    ///
    /// Setup sees just the error string. Include the step here so the
    /// recipe can still display the saved step and reason separately.
    async fn join_or_build_missing<F, Fut>(
        self: &Arc<Self>,
        name: &str,
        frozen: &StoredRecipe,
        events: Arc<FleetEvents>,
        progress: &mut F,
    ) -> anyhow::Result<String>
    where
        F: FnMut(String) -> Fut,
        Fut: Future<Output = ()>,
    {
        let started = self
            .start_definition(name, events, Some(frozen.clone()), BuildIntent::OnlyMissing)
            .await
            .map_err(|reason| {
                anyhow::anyhow!(match reason {
                    StartRefusal::Missing => "the recipe no longer exists".into(),
                    StartRefusal::UnsupportedBase =>
                        "this recipe's base cannot run on Tensorlake".into(),
                    StartRefusal::NoApiKey =>
                        "save a Tensorlake API key in Settings → Tensorlake first".into(),
                    StartRefusal::NoSshKey(message) => message,
                    StartRefusal::Deleting => "the recipe is being deleted".into(),
                    StartRefusal::ConfigImport => CONFIG_IMPORT_OVERLAP.into(),
                    StartRefusal::Storage(error) => {
                        let message = "Farhelm could not read the recipe";
                        crate::store::warn_storage(message, &error);
                        message.into()
                    }
                })
            })?;
        let receiver = self
            .registry()
            .active
            .get(name)
            .map(|active| active.progress.subscribe());
        if let Some(mut receiver) = receiver {
            loop {
                let step = receiver.borrow_and_update().step;
                let line = format!(
                    "Building snapshot: {} (step {} of {})",
                    step.label(),
                    step.number(),
                    BuildStep::COUNT
                );
                progress(with_wait_note(line, step.wait_note())).await;
                if receiver.changed().await.is_err() {
                    break;
                }
            }
        }
        let state = self
            .store
            .tensorlake_recipe_state(name)
            .await?
            .ok_or_else(|| anyhow::anyhow!("the recipe no longer exists"))?;
        // Only a build that this setup waited for speaks for it. With the
        // snapshot already there, a recorded failure is some earlier Rebuild's.
        if started == BuildStart::Running
            && let Some(failure) = state.last_failure
        {
            anyhow::bail!(
                "Snapshot build failed while {} (step {} of {}): {}",
                failure.step.label(),
                failure.step.number(),
                BuildStep::COUNT,
                failure.message
            );
        }
        let snapshot = state
            .snapshot
            .ok_or_else(|| anyhow::anyhow!("The snapshot build ended without a snapshot"))?;
        usable(snapshot, frozen)
    }

    /// Farhelm's ssh access, or why it has none. The key is never created
    /// here: creating it is the user's explicit action in Settings.
    async fn ssh_access(&self) -> Result<TensorlakeSshAccess, String> {
        let Some(keys) = &self.snapshots.ssh_keys else {
            return Err("this helm keeps no SSH key for Tensorlake".into());
        };
        match keys.read().await? {
            Some(key) => Ok(TensorlakeSshAccess::new(
                keys.tensorlake_dir(),
                key.private_key_path,
            )),
            None => Err(
                "create Farhelm's SSH key in Settings → Tensorlake and register it with Tensorlake first"
                    .into(),
            ),
        }
    }

    /// One whole build, ending with the state written either way. A build
    /// asked for only a missing snapshot ends here, before any provider call,
    /// if the recipe has one by now.
    async fn run(&self, ctx: &BuildContext) {
        let at = ctx.started_at;
        let intent = ctx.intent;
        // Another build can start and finish while this one is being admitted,
        // after its request read the recipe. That build recorded its snapshot
        // before it left the registry, so this first write, made while the
        // recipe is ours, is where the answer is final. Nothing has been
        // billed yet.
        let started = self
            .store
            .update_tensorlake_recipe_state(&ctx.recipe, move |_, state| {
                if intent == BuildIntent::OnlyMissing && state.snapshot.is_some() {
                    return false;
                }
                state.build_started_at = Some(at);
                state.last_failure = None;
                true
            })
            .await;
        match started {
            Ok(Some(true)) => {}
            Ok(Some(false) | None) => return,
            Err(error) => {
                tracing::warn!("Tensorlake snapshot build could not start: {error:#}");
                return;
            }
        }
        ctx.events.bump();
        let mut builder = None;
        let outcome = self.steps(ctx, &mut builder).await;
        let failure = match outcome {
            Ok(()) => return,
            Err(Stop::Cancelled) => None,
            Err(Stop::Failed(step, message)) => {
                if let Some(id) = &builder {
                    // Best effort and bounded: what fails here stays recorded
                    // for the next build or the recipe's deletion. `builder`
                    // is only ever a durably recorded ID, so the sweep can
                    // never terminate a sandbox nothing records.
                    let sweep = self.sweep_owned_sandbox(&ctx.recipe, &ctx.key, id, None);
                    let problem =
                        match tokio::time::timeout(self.snapshots.timings.failure_sweep, sweep)
                            .await
                        {
                            Ok(Ok(())) => None,
                            Ok(Err(error)) => Some(error.to_string()),
                            Err(_) => Some("it did not finish in time".to_string()),
                        };
                    if let Some(problem) = problem {
                        tracing::warn!(
                            recipe = %ctx.recipe,
                            "could not clean up after a failed snapshot build: {problem}"
                        );
                    }
                }
                Some(FailureRecord {
                    step,
                    message,
                    at: now_secs(),
                })
            }
        };
        if let Err(error) = self
            .store
            .update_tensorlake_recipe_state(&ctx.recipe, move |_, state| {
                state.build_started_at = None;
                if failure.is_some() {
                    state.last_failure = failure;
                }
            })
            .await
        {
            tracing::warn!("Tensorlake snapshot build could not record its end: {error:#}");
        }
    }

    /// Wait for `future` unless the build is cancelled first.
    async fn remote<T>(
        &self,
        ctx: &BuildContext,
        future: impl Future<Output = T>,
    ) -> Result<T, Stop> {
        let mut cancel = ctx.cancel.clone();
        tokio::select! {
            biased;
            _ = cancel.wait_for(|cancelled| *cancelled) => Err(Stop::Cancelled),
            output = future => Ok(output),
        }
    }

    /// Sleep one poll interval, cancellably.
    async fn pause(&self, ctx: &BuildContext, length: Duration) -> Result<(), Stop> {
        self.remote(ctx, tokio::time::sleep(length)).await
    }

    /// The build's steps, in order. `builder` is set as soon as the builder
    /// exists, for the failure path's cleanup.
    async fn steps(&self, ctx: &BuildContext, builder: &mut Option<String>) -> Result<(), Stop> {
        ctx.enter(BuildStep::Cleaning);
        self.clean_leftovers(ctx).await?;

        ctx.enter(BuildStep::Creating);
        let (id, start) = self.create_builder(ctx, builder).await?;

        ctx.enter(BuildStep::Starting);
        self.wait_running(ctx, &id, start).await?;

        ctx.enter(BuildStep::Connecting);
        self.connect(ctx).await?;

        ctx.enter(BuildStep::Packages);
        self.script(
            ctx,
            BuildStep::Packages,
            "packages",
            &build_script::packages(&ctx.packages),
            self.snapshots.timings.packages,
        )
        .await?;

        ctx.enter(BuildStep::ClaudeCode);
        let claude = self
            .script(
                ctx,
                BuildStep::ClaudeCode,
                "claude",
                &build_script::claude_code(),
                self.snapshots.timings.agent,
            )
            .await?
            .last_line();

        ctx.enter(BuildStep::Codex);
        let codex = self
            .script(
                ctx,
                BuildStep::Codex,
                "codex",
                &build_script::codex(),
                self.snapshots.timings.agent,
            )
            .await?
            .last_line();

        ctx.enter(BuildStep::Snapshotting);
        self.script(
            ctx,
            BuildStep::Snapshotting,
            "prepare",
            &build_script::prepare(),
            self.snapshots.timings.prepare,
        )
        .await?;
        let snapshot = self.take_snapshot(ctx, &id).await?;

        ctx.enter(BuildStep::Finishing);
        let built = BuiltSnapshot {
            id: snapshot,
            built_at: now_secs(),
            base: ctx.base.clone(),
            disk_gb: ctx.size.disk_gb,
            packages: ctx.packages.clone(),
            claude_version: claude,
            codex_version: codex,
        };
        // One write records the new snapshot and retires the old one, so the
        // old one is deleted only after the new one is recorded. The snapshot's
        // frozen base and packages remain visible if the recipe changed during
        // the build; edits require another explicit rebuild.
        let publication = self.snapshot_mutex(&ctx.recipe).lock_owned().await;
        let key = ctx.key.fingerprint();
        self.store
            .update_tensorlake_recipe_state(&ctx.recipe, move |_, state| {
                state.tensorlake_keys.insert(built.id.clone(), key);
                if let Some(old) = state.snapshot.take() {
                    state.retired_snapshots.push(old.id);
                }
                state.snapshot = Some(built);
                state.build_started_at = None;
                state.last_failure = None;
            })
            .await
            .map_err(|error| storage(BuildStep::Finishing, error))?;
        drop(publication);
        // The snapshot is recorded: from here on the build has succeeded, and
        // a failed deletion only leaves something for the next build.
        if let Err(error) = self
            .remote(
                ctx,
                self.sweep_owned_sandbox(&ctx.recipe, &ctx.key, &id, None),
            )
            .await?
        {
            tracing::warn!(recipe = %ctx.recipe, "could not delete the build sandbox: {error}");
        }
        let retired = self
            .remote(ctx, self.delete_retired(&ctx.recipe, &ctx.key))
            .await?;
        log_leftovers(&ctx.recipe, "delete a superseded snapshot", retired);
        Ok(())
    }

    /// Step 1: clean recorded resources and recover an outstanding create.
    ///
    /// A same-name sandbox without a create record is left alone. The name
    /// must still become free before this build can create its own builder.
    async fn clean_leftovers(&self, ctx: &BuildContext) -> Result<(), Stop> {
        let step = BuildStep::Cleaning;
        self.remote(
            ctx,
            self.make_place(MachineRole::Build, &ctx.recipe, &ctx.key, &ctx.builder),
        )
        .await?
        .map_err(|error| failed(step, error))?;
        // What still cannot be deleted here does not block the build: it stays
        // listed, and the list says something awaits cleanup.
        let retired = self
            .remote(ctx, self.delete_retired(&ctx.recipe, &ctx.key))
            .await?;
        log_leftovers(&ctx.recipe, "delete a retired snapshot", retired);
        let aside = self
            .remote(
                ctx,
                self.retry_set_aside(&[MachineRole::Build], &ctx.recipe, &ctx.key, None),
            )
            .await?;
        log_leftovers(&ctx.recipe, "delete a machine set aside", aside);
        let deadline = tokio::time::Instant::now() + self.snapshots.timings.name_free;
        loop {
            match self
                .remote(ctx, self.snapshots.api.get_sandbox(&ctx.key, &ctx.builder))
                .await?
            {
                // Nothing recorded is at stake here: this only asks whether the
                // name is free for the machine this key is about to create.
                Err(TensorlakeError::NotFound { .. }) => return Ok(()),
                Ok(found) if found.status == SandboxStatus::Terminated => return Ok(()),
                Ok(_) => {}
                Err(error) => return Err(failed(step, error)),
            }
            if tokio::time::Instant::now() >= deadline {
                return Err(failed(
                    step,
                    format!(
                        "a sandbox named {} still occupies the recipe's build name. Wait for it to finish or remove it in Tensorlake, then retry",
                        ctx.builder
                    ),
                ));
            }
            self.pause(ctx, self.snapshots.timings.poll).await?;
        }
    }

    /// Step 2: record the builder's ID and pass any reason from recovery
    /// to the start wait.
    ///
    /// Neither the create nor recording its outcome is cancellable: a
    /// create whose request is dropped can still make a sandbox, and only a
    /// recorded ID, or the pending marker written before the request goes
    /// out, attributes it. A delete waits for this step instead.
    ///
    /// An answer that is not a refusal (a transport failure, a reply that
    /// does not decode, a server error) does not mean nothing was created,
    /// so the builder is looked up by name and adopted if it exists; if it
    /// cannot be found yet, the pending marker stays for the next build or
    /// the delete to resolve. `builder` is set only once the ID is recorded:
    /// when recording fails, the builder is left running and the pending
    /// marker stays, so the next build or the delete finds it by name and
    /// adopts it before terminating it. Terminating it from the ID held only
    /// here would lose its snapshots' attribution if the sweep then failed.
    async fn create_builder(
        &self,
        ctx: &BuildContext,
        builder: &mut Option<String>,
    ) -> Result<(String, StartObservation), Stop> {
        let step = BuildStep::Creating;
        let source = match &ctx.base {
            RecipeBase::ManagedUbuntu => SandboxSource::Image(TENSORLAKE_BASE_IMAGE.to_string()),
            RecipeBase::TensorlakeImage { image } => SandboxSource::Image(image.clone()),
            RecipeBase::TensorlakeSnapshot { snapshot_id } => {
                SandboxSource::Snapshot(snapshot_id.clone())
            }
            RecipeBase::ContainerImage { .. } => {
                return Err(failed(step, "this recipe's base cannot run on Tensorlake"));
            }
        };
        let (sent, key) = (now_secs(), ctx.key.fingerprint());
        match self
            .store
            .update_tensorlake_recipe_state(&ctx.recipe, move |_, state| {
                state.note_create(MachineRole::Build, sent, key);
            })
            .await
        {
            Ok(Some(())) => {}
            Ok(None) => return Err(failed(step, "the recipe was deleted")),
            Err(error) => return Err(storage(step, error)),
        }
        let request = CreateSandbox {
            name: ctx.builder.clone(),
            source,
            resources: Resources {
                cpus: f64::from(ctx.size.cpus),
                memory_mb: u64::from(ctx.size.memory_gb) * 1024,
                disk_mb: u64::from(ctx.size.disk_gb) * 1024,
            },
            timeout_secs: BUILDER_IDLE_TIMEOUT_SECS,
            auto_resume: false,
            max_pending_secs: 900,
        };
        let (id, start) = match self.snapshots.api.create_sandbox(&ctx.key, &request).await {
            Ok(created) => (created.sandbox_id, StartObservation::default()),
            Err(error) if create_was_refused(&error) => {
                // Tensorlake answered and made nothing. If this write is
                // lost the marker only costs a later lookup.
                let _ = self
                    .store
                    .update_tensorlake_recipe_state(&ctx.recipe, |_, state| {
                        state.clear_create(MachineRole::Build);
                    })
                    .await;
                return Err(failed(step, error));
            }
            Err(error) => match self.snapshots.api.get_sandbox(&ctx.key, &ctx.builder).await {
                Ok(found) => found.into_recovered_start(),
                _ => return Err(failed(step, error)),
            },
        };
        self.record_machine(MachineRole::Build, &ctx.recipe, &id, &ctx.key)
            .await
            .map_err(|error| storage(step, error))?;
        *builder = Some(id.clone());
        Ok((id, start))
    }

    /// Record `id` as the recipe's machine of this role, which settles a
    /// pending create, together with the key whose answer named it.
    async fn record_machine(
        &self,
        role: MachineRole,
        recipe: &str,
        id: &str,
        key: &ApiKey,
    ) -> anyhow::Result<()> {
        #[cfg(test)]
        {
            let fail = match role {
                MachineRole::Build => &self.snapshots.fail_builder_record,
                MachineRole::Preparation => &self.snapshots.fail_preparer_record,
            };
            if fail.swap(false, std::sync::atomic::Ordering::SeqCst) {
                anyhow::bail!("injected failure recording the {}", role_word(role));
            }
        }
        let (id, key) = (id.to_string(), key.fingerprint());
        self.store
            .update_tensorlake_recipe_state(recipe, move |_, state| {
                state.note_machine(role, id, key);
            })
            .await?
            .ok_or_else(|| anyhow::anyhow!("the recipe was deleted"))
    }

    /// Settle what earlier jobs may have left in this role's place, for the
    /// next job of that role and for the recipe's deletion alike. Returns what
    /// the key could not confirm, which stays recorded where it is.
    ///
    /// A recorded machine is swept first, so its record is never replaced
    /// while its snapshots may remain. Only an outstanding pending-create
    /// marker then permits looking up the role's name. A recorded ID
    /// authorizes only that ID, never a different sandbox now at the name;
    /// job starts alone authorize neither lookup nor adoption.
    ///
    /// A sandbox recovered from that request is recorded BEFORE it is
    /// terminated, because it then no longer answers to its name and only
    /// the recorded ID attributes its snapshots; the record stays until the
    /// whole sweep succeeded. Nothing under the name settles a pending
    /// create only once 15 minutes have passed since it was sent, and only
    /// under the key that sent it ([`may_still_appear`], [`settle`]).
    ///
    /// `sweep_by` is when the recipe's deletion gives up on a sweep
    /// ([`DELETE_SWEEP_WAIT`]); a job passes none.
    async fn reconcile(
        &self,
        role: MachineRole,
        recipe: &str,
        key: &ApiKey,
        name: &str,
        sweep_by: Option<tokio::time::Instant>,
    ) -> Result<Vec<Doubt>, ReconcileFailure> {
        let word = role_word(role);
        let storage = |error| ReconcileFailure::Storage(word, error);
        let doubt = |record, why| Doubt {
            entry: RecordedEntry::Machine {
                recipe: recipe.into(),
                role,
                name: name.into(),
                record,
            },
            why,
        };
        let state = self.recipe_state(recipe).await.map_err(storage)?;
        let mut doubts = Vec::new();
        // Sweeping a sandbox found by name below can end in a doubt of its own,
        // if Tensorlake refuses the key by then.
        let sweep = async |id: &str| match self.sweep_owned_sandbox(recipe, key, id, sweep_by).await
        {
            Ok(()) => Ok(None),
            Err(Unsettled::Unconfirmed(why)) => {
                Ok(Some(doubt(MachineRecord::Id { id: id.into() }, why)))
            }
            Err(Unsettled::Failed(error)) => Err(ReconcileFailure::Tensorlake(word, error)),
        };
        if let Some(id) = state.machine_id(role) {
            doubts.extend(sweep(id).await?);
        }
        let Some(sent_at) = state.create_sent_at(role) else {
            return Ok(doubts);
        };
        let create = MachineRecord::Create { sent_at };
        let recent = may_still_appear(sent_at);
        if !state.may_look_up_by_name(role, &key.fingerprint()) {
            if recent {
                return Err(ReconcileFailure::StillStarting(word));
            }
            doubts.push(doubt(create, Unconfirmed::NotSeen));
            return Ok(doubts);
        }
        let answer = self.snapshots.api.get_sandbox(key, name).await;
        let settled = match answer {
            Err(TensorlakeError::NotFound { .. }) if recent => {
                return Err(ReconcileFailure::StillStarting(word));
            }
            Err(error) if recent => return Err(ReconcileFailure::Tensorlake(word, error)),
            answer => settle(state.create_key(role), key, answer),
        };
        match settled {
            Ok(Settled::Reached(found)) => {
                self.record_machine(role, recipe, &found.id, key)
                    .await
                    .map_err(storage)?;
                doubts.extend(sweep(&found.id).await?);
            }
            Ok(Settled::Gone) => {
                self.store
                    .update_tensorlake_recipe_state(recipe, move |_, state| {
                        state.clear_create(role);
                    })
                    .await
                    .map_err(storage)?;
            }
            Err(Unsettled::Unconfirmed(why)) => doubts.push(doubt(create, why)),
            Err(Unsettled::Failed(error)) => {
                return Err(ReconcileFailure::Tensorlake(word, error));
            }
        }
        Ok(doubts)
    }

    /// Clear this role's place for a new machine: delete what is there, and
    /// set aside what the key cannot confirm (R-BXWM2). Leaving that in place
    /// would stop the recipe from building for as long as it exists, and a new
    /// machine would overwrite its only record.
    async fn make_place(
        &self,
        role: MachineRole,
        recipe: &str,
        key: &ApiKey,
        name: &str,
    ) -> Result<(), ReconcileFailure> {
        let doubts = self.reconcile(role, recipe, key, name, None).await?;
        if doubts.is_empty() {
            return Ok(());
        }
        for doubt in &doubts {
            tracing::warn!(
                recipe,
                sandbox = name,
                "set aside a leftover {} sandbox: {}",
                role_word(role),
                doubt.why.reason("it")
            );
        }
        self.store
            .update_tensorlake_recipe_state(recipe, move |_, state| {
                for doubt in doubts {
                    if let RecordedEntry::Machine { record, .. } = doubt.entry {
                        state.set_machine_aside(role, &record);
                    }
                }
            })
            .await
            .and_then(|stored| stored.ok_or_else(|| anyhow::anyhow!("the recipe was deleted")))
            .map_err(|error| ReconcileFailure::Storage(role_word(role), error))
    }

    /// Try again to delete the machines set aside, of either role. Failures
    /// stay listed; the first one is returned.
    ///
    /// A create without an answer is looked for only if its role is in
    /// `clear`, the roles whose place the caller has cleared, and only under
    /// the key that sent it. Otherwise the name could lead to the newer
    /// machine of a job that runs at the same time, and this would terminate
    /// it. The recipe's deletion passes both roles, with no job left running.
    async fn retry_set_aside(
        &self,
        clear: &[MachineRole],
        recipe: &str,
        key: &ApiKey,
        sweep_by: Option<tokio::time::Instant>,
    ) -> Result<Vec<Doubt>, TensorlakeError> {
        let unreadable = |error: anyhow::Error| {
            tracing::warn!("Tensorlake machines set aside: storage failed: {error:#}");
            TensorlakeError::Transport("Farhelm could not read or record its sandboxes".into())
        };
        let set_aside = self
            .recipe_state(recipe)
            .await
            .map_err(unreadable)?
            .set_aside;
        if set_aside.is_empty() {
            return Ok(Vec::new());
        }
        let tag = helm_tag(&self.store.registry_namespace().await.map_err(unreadable)?);
        let mut doubts = Vec::new();
        let mut first_error = None;
        for entry in set_aside {
            let role = entry.role();
            let name = machine_name(role, &tag, recipe);
            let found = match &entry {
                SetAside::Machine { id, .. } => Ok(Some(id.clone())),
                SetAside::Create { .. } if !clear.contains(&role) => continue,
                SetAside::Create { key: sender, .. } => {
                    if sender.as_ref() == Some(&key.fingerprint()) {
                        let answer = self.snapshots.api.get_sandbox(key, &name).await;
                        settle(sender.as_ref(), key, answer).map(|settled| match settled {
                            Settled::Reached(found) => Some(found.id),
                            Settled::Gone => None,
                        })
                    } else {
                        Err(Unsettled::Unconfirmed(Unconfirmed::NotSeen))
                    }
                }
            };
            // A successful lookup replaces a create marker with an ID. If
            // termination then fails, the question must name that new ID.
            let mut record = entry.record();
            let outcome = match found {
                Ok(id) => {
                    if matches!(entry, SetAside::Create { .. }) {
                        // Known by ID from here on, or settled as absent.
                        let (was, id, key) = (entry.clone(), id.clone(), key.fingerprint());
                        self.store
                            .update_tensorlake_recipe_state(recipe, move |_, state| {
                                state.set_aside.retain(|other| *other != was);
                                if let Some(id) = id {
                                    state.tensorlake_keys.insert(id.clone(), key);
                                    state.set_aside.push(SetAside::Machine { role, id });
                                }
                            })
                            .await
                            .map_err(unreadable)?;
                    }
                    match id {
                        Some(id) => {
                            record = MachineRecord::Id { id: id.clone() };
                            self.sweep_owned_sandbox(recipe, key, &id, sweep_by).await
                        }
                        None => Ok(()),
                    }
                }
                Err(unsettled) => Err(unsettled),
            };
            match outcome {
                Ok(()) => {}
                Err(Unsettled::Unconfirmed(why)) => doubts.push(Doubt {
                    entry: RecordedEntry::Machine {
                        recipe: recipe.into(),
                        role,
                        name,
                        record,
                    },
                    why,
                }),
                Err(Unsettled::Failed(error)) => {
                    first_error.get_or_insert(error);
                }
            }
        }
        first_error.map_or(Ok(doubts), Err)
    }

    /// The recipe's recorded state, or an error once it is deleted.
    async fn recipe_state(&self, recipe: &str) -> anyhow::Result<RecipeState> {
        self.store
            .tensorlake_recipe_state(recipe)
            .await?
            .ok_or_else(|| anyhow::anyhow!("the recipe was deleted"))
    }

    /// Step 3: wait for the builder to run. A read that fails in passing
    /// ([`StatusPolls`]) does not end the wait: the builder already bills, and
    /// failing the build would delete it. Only another answer can replace
    /// or withdraw the pending reason, including one seen during recovery.
    async fn wait_running(
        &self,
        ctx: &BuildContext,
        id: &str,
        mut start: StartObservation,
    ) -> Result<(), Stop> {
        let step = BuildStep::Starting;
        let deadline = tokio::time::Instant::now() + self.snapshots.timings.start;
        let mut polls = StatusPolls::default();
        loop {
            let read = self
                .remote(ctx, start.read(self.snapshots.api.as_ref(), &ctx.key, id))
                .await?;
            if let Some(info) = polls.settle(read).map_err(|error| failed(step, error))? {
                match info.status {
                    SandboxStatus::Running => return Ok(()),
                    SandboxStatus::Terminated => {
                        let reason = format_termination_reason(
                            info.termination_reason.as_deref(),
                            info.error_details.as_deref(),
                        );
                        return Err(failed(
                            step,
                            format!("Tensorlake ended the build sandbox ({reason})"),
                        ));
                    }
                    _ => {}
                }
                start.update_wait(&info);
            }
            if tokio::time::Instant::now() >= deadline {
                return Err(failed(
                    step,
                    format_start_timeout(
                        "the build sandbox",
                        self.snapshots.timings.start,
                        &start,
                        &polls.failure_note(),
                    ),
                ));
            }
            self.pause(ctx, self.snapshots.timings.poll).await?;
        }
    }

    /// Step 4: reach the builder and check it can be a host. Only "could
    /// not reach it" is retried, within a short window (sshd can come up a
    /// moment after the sandbox reports running); a refused key fails at
    /// once, since retrying cannot register it.
    async fn connect(&self, ctx: &BuildContext) -> Result<(), Stop> {
        let step = BuildStep::Connecting;
        let deadline = tokio::time::Instant::now() + self.snapshots.timings.connect_window;
        loop {
            match self
                .run_script(
                    ctx,
                    "ready",
                    &build_script::ready(ReadinessSubject::Sandbox),
                    self.snapshots.timings.ready,
                )
                .await?
            {
                Ok(_) => return Ok(()),
                Err(ShellFailure::Unreachable(_)) if tokio::time::Instant::now() < deadline => {
                    self.pause(ctx, self.snapshots.timings.connect_pause)
                        .await?;
                }
                Err(error) => return Err(failed(step, error)),
            }
        }
    }

    /// Run one script in the builder, cancellably.
    async fn run_script(
        &self,
        ctx: &BuildContext,
        label: &str,
        script: &str,
        timeout: Duration,
    ) -> Result<Result<ShellOutput, ShellFailure>, Stop> {
        self.remote(
            ctx,
            self.snapshots
                .shell
                .run(&ctx.access, &ctx.builder, label, script, timeout),
        )
        .await
    }

    /// Run one script, failing the build at `step` if it fails.
    async fn script(
        &self,
        ctx: &BuildContext,
        step: BuildStep,
        label: &str,
        script: &str,
        timeout: Duration,
    ) -> Result<ShellOutput, Stop> {
        self.run_script(ctx, label, script, timeout)
            .await?
            .map_err(|error| failed(step, error))
    }

    /// Step 8: take a filesystem snapshot and wait until Tensorlake has it
    /// durably (`completed`, not merely `local_ready`). The request is sent
    /// once; only the status reads after it may fail in passing
    /// ([`StatusPolls`]).
    ///
    /// A build interrupted before completion has no record of the ID.
    /// The builder's sweep finds the snapshot by its source (R-6982A).
    async fn take_snapshot(&self, ctx: &BuildContext, id: &str) -> Result<String, Stop> {
        let step = BuildStep::Snapshotting;
        let snapshot = self
            .remote(
                ctx,
                self.snapshots
                    .api
                    .create_snapshot(&ctx.key, id, SnapshotType::Filesystem),
            )
            .await?
            .map_err(|error| failed(step, error))?
            .snapshot_id;
        let deadline = tokio::time::Instant::now() + self.snapshots.timings.snapshot;
        let mut polls = StatusPolls::default();
        loop {
            let read = self
                .remote(ctx, self.snapshots.api.get_snapshot(&ctx.key, &snapshot))
                .await?;
            let info = polls.settle(read).map_err(|error| failed(step, error))?;
            match info.map(|info| info.status) {
                Some(SnapshotStatus::Completed) => return Ok(snapshot),
                Some(SnapshotStatus::Failed) => {
                    return Err(failed(step, "Tensorlake could not complete the snapshot"));
                }
                Some(SnapshotStatus::LocalReady | SnapshotStatus::Unknown) | None => {}
            }
            if tokio::time::Instant::now() >= deadline {
                return Err(failed(
                    step,
                    format!(
                        "the snapshot did not complete within {} minutes{}",
                        self.snapshots.timings.snapshot.as_secs() / 60,
                        polls.failure_note()
                    ),
                ));
            }
            self.pause(ctx, self.snapshots.timings.poll).await?;
        }
    }

    /// Clear a builder or preparer's record only after terminating it and
    /// sweeping its snapshots under R-D6B9J and R-CBBM5. "Not found" on
    /// termination counts only under a key known to reach the machine
    /// (R-2665F). On any failure the record stays, so the next job or
    /// the delete tries again.
    ///
    /// The same source exclusion used by creates prevents a sweep from retiring
    /// a source mid-boot. With `sweep_by`, it gives up then.
    async fn sweep_owned_sandbox(
        &self,
        recipe: &str,
        key: &ApiKey,
        id: &str,
        sweep_by: Option<tokio::time::Instant>,
    ) -> Result<(), Unsettled> {
        let limit = sweep_by.map(|by| by.saturating_duration_since(tokio::time::Instant::now()));
        self.sweep_owned_sandbox_with_limit(recipe, key, id, limit)
            .await
    }

    /// Bound only resource discovery/deletion, never the ownership write that
    /// settles it. A timed-out resource phase keeps the old durable owner.
    async fn sweep_owned_sandbox_with_limit(
        &self,
        recipe: &str,
        key: &ApiKey,
        id: &str,
        limit: Option<Duration>,
    ) -> Result<(), Unsettled> {
        let unreadable = |error: anyhow::Error| {
            tracing::warn!("Tensorlake snapshot sweep: storage failed: {error:#}");
            TensorlakeError::Transport("Farhelm could not read or record its sandboxes".into())
        };
        let recorded = self
            .recipe_state(recipe)
            .await
            .map_err(unreadable)?
            .tensorlake_keys
            .remove(id);
        let resources = async {
            let source = self.snapshot_mutex(recipe).lock_owned().await;
            let terminated = self.snapshots.api.terminate_sandbox(key, id).await;
            if let Settled::Reached(()) = settle(recorded.as_ref(), key, terminated)?
                && recorded.as_ref() != Some(&key.fingerprint())
            {
                // Recorded before the rest: if a later step fails, the retry
                // finds the machine gone, and only this makes that count.
                let (id, key) = (id.to_string(), key.fingerprint());
                self.store
                    .update_tensorlake_recipe_state(recipe, move |_, state| {
                        state.tensorlake_keys.insert(id, key);
                    })
                    .await
                    .map_err(unreadable)?;
            }
            // Terminating only starts here. The machine may have been
            // suspending or taking a snapshot, and one that Tensorlake lists
            // only once it is done would be missed below and bill for good
            // (R-D6B9J, R-CBBM5).
            super::hosts::wait_until_terminated(self.snapshots.api.as_ref(), key, id, id)
                .await
                .map_err(TensorlakeError::from)?;
            let snapshots = self.snapshots.api.list_snapshots(key).await?;
            let mut first_error = None;
            for snapshot in snapshots
                .snapshots
                .into_iter()
                .filter(|snapshot| snapshot.sandbox_id.as_deref() == Some(id))
            {
                // A failed delete still lets us clean up the next snapshot.
                // An unreadable recipe makes every remaining one suspect.
                let guard = match self
                    .store
                    .claim_tensorlake_snapshot_for_delete(
                        &self.snapshot_claims,
                        &snapshot.id,
                        SnapshotProtection::BasesAndCurrent,
                    )
                    .await
                {
                    Ok(SnapshotClaim::Spared) => continue,
                    Ok(SnapshotClaim::Claimed(guard)) => guard,
                    Err(error) => {
                        tracing::warn!("Tensorlake snapshot sweep: storage failed: {error:#}");
                        first_error.get_or_insert(TensorlakeError::Transport(
                            "Farhelm could not check which snapshots its recipes use".into(),
                        ));
                        break;
                    }
                };
                let result = self.snapshots.api.delete_snapshot(key, &snapshot.id).await;
                guard.settle(&result);
                match result {
                    // The key that saw it in the listing now confirms it's gone.
                    Ok(()) | Err(TensorlakeError::NotFound { .. }) => {}
                    Err(error) => {
                        first_error.get_or_insert(error);
                    }
                }
            }
            if let Some(error) = first_error {
                return Err(error.into());
            }
            Ok::<_, Unsettled>(source)
        };
        let _source = match limit {
            Some(limit) => tokio::time::timeout(limit, resources).await.map_err(|_| {
                TensorlakeError::Transport("sandbox cleanup did not finish in time".into())
            })??,
            None => resources.await?,
        };
        let id = id.to_string();
        self.store
            .update_tensorlake_recipe_state(recipe, move |_, state| state.forget_machine(&id))
            .await
            .map_err(|error| {
                tracing::warn!("Tensorlake snapshot sweep: storage failed: {error:#}");
                TensorlakeError::Transport("Farhelm could not record the deletion".into())
            })?;
        Ok(())
    }

    /// Delete the recipe's retired snapshots, removing each from the record
    /// once Tensorlake confirms, or says that it is gone to a key known to
    /// reach it (R-2665F). Failures stay listed and the first one is returned,
    /// or else what the key could not confirm. A deletion that could not be
    /// recorded is a failure too: the snapshot is still listed, and nobody
    /// doubts that the key saw it.
    async fn delete_retired(
        &self,
        recipe: &str,
        key: &ApiKey,
    ) -> Result<Vec<Doubt>, TensorlakeError> {
        let _source = self.snapshot_mutex(recipe).lock_owned().await;
        let state = match self.store.tensorlake_recipe_state(recipe).await {
            Ok(Some(state)) => state,
            Ok(None) => return Ok(Vec::new()),
            Err(error) => {
                tracing::warn!("Tensorlake snapshot cleanup: storage failed: {error:#}");
                return Err(TensorlakeError::Transport(
                    "Farhelm could not read its recorded snapshots".into(),
                ));
            }
        };
        let mut doubts = Vec::new();
        let mut first_error = None;
        for id in state.retired_snapshots {
            let deleted = self.snapshots.api.delete_snapshot(key, &id).await;
            match settle(state.tensorlake_keys.get(&id), key, deleted) {
                Ok(_) => {
                    let recorded = self
                        .store
                        .update_tensorlake_recipe_state(recipe, move |_, state| {
                            state.retired_snapshots.retain(|retired| *retired != id);
                        })
                        .await;
                    if let Err(error) = recorded {
                        tracing::warn!("Tensorlake snapshot cleanup: storage failed: {error:#}");
                        first_error.get_or_insert(TensorlakeError::Transport(
                            "Farhelm could not record that a snapshot was deleted".into(),
                        ));
                    }
                }
                Err(Unsettled::Unconfirmed(why)) => doubts.push(Doubt {
                    entry: RecordedEntry::Snapshot {
                        recipe: recipe.into(),
                        id,
                    },
                    why,
                }),
                Err(Unsettled::Failed(error)) => {
                    first_error.get_or_insert(error);
                }
            }
        }
        first_error.map_or(Ok(doubts), Err)
    }

    /// Delete the billed resources recorded for recipe `name`, for the
    /// recipe's deletion: cancel both job roles and wait outside source exclusion,
    /// reconcile their recorded owners and outstanding creates, delete retired
    /// snapshots, then check the current ones and delete them once nothing needs
    /// consent. Each record is cleared as its deletion succeeds; on failure the
    /// rest stays, so a retry finishes the job.
    /// A missing ID and pending marker, including a legacy or power-loss
    /// gap, leave any same-name sandbox for explicit cleanup.
    ///
    /// The returned guard keeps builds of `name` from starting until it is
    /// dropped, so the caller can delete the row with nothing new recorded.
    #[cfg(test)]
    async fn clean_for_delete(self: &Arc<Self>, name: &str) -> Result<DeleteGuard, CleanupRefusal> {
        let guard = self
            .begin_delete(name, self.import_generation(), &FleetEvents::new())
            .expect("test deletion admitted");
        self.clean_tensorlake(name, &guard).await?;
        Ok(guard)
    }

    /// Tensorlake keeps its current cancellation/reconciliation semantics under
    /// admission held by the common catalog deletion operation.
    pub(super) async fn clean_tensorlake(
        self: &Arc<Self>,
        name: &str,
        deletion: &DeleteGuard,
    ) -> Result<(), CleanupRefusal> {
        deletion
            .check(self, name)
            .map_err(CleanupRefusal::Storage)?;
        let tasks = {
            let registry = self.registry();
            let build = registry.active.get(name).and_then(|active| {
                active.cancel.send_replace(true);
                active.task.lock().expect("build task slot poisoned").take()
            });
            let prepare = registry.preparing.get(name).and_then(|active| {
                active.cancel.send_replace(true);
                active
                    .task
                    .lock()
                    .expect("preparation task slot poisoned")
                    .take()
            });
            (build, prepare)
        };
        for task in [tasks.0, tasks.1].into_iter().flatten() {
            // The task stops at its next wait and writes its end; a panic in
            // it has nothing left to wait for.
            let _ = task.await;
        }
        let state = self
            .store
            .tensorlake_recipe_state(name)
            .await
            .map_err(CleanupRefusal::Storage)?
            .ok_or(CleanupRefusal::Missing)?;
        // An interrupted start still has progress state to clear, even when
        // no create record authorizes looking up or deleting its name.
        if !state.tensorlake_needs_cleanup() {
            return Ok(());
        }
        // An unreadable account is an ordinary failure, never a missing key:
        // only a missing key may lead to the offer to forget.
        let key = self.api_key().await.map_err(CleanupRefusal::Storage)?;
        let tag = helm_tag(
            &self
                .store
                .registry_namespace()
                .await
                .map_err(CleanupRefusal::Storage)?,
        );
        let mut doubts = match &key {
            Some(key) => self.sweep_for_delete(name, key, &tag).await?,
            None => {
                let entries = state.tensorlake_entries(name, &tag);
                let creating = |role| state.create_sent_at(role).is_some_and(may_still_appear);
                if entries.is_empty()
                    || creating(MachineRole::Build)
                    || creating(MachineRole::Preparation)
                {
                    return Err(CleanupRefusal::NoApiKey);
                }
                entries
                    .into_iter()
                    .map(|(entry, _)| Doubt {
                        entry,
                        why: Unconfirmed::NoKey,
                    })
                    .collect()
            }
        };

        // Sweep helpers take source exclusion themselves. Hold it continuously
        // from the current checks through the last ownership write.
        let _source = self.snapshot_mutex(name).lock_owned().await;
        let current = self
            .store
            .tensorlake_recipe_state(name)
            .await
            .map_err(CleanupRefusal::Storage)?
            .ok_or(CleanupRefusal::Missing)?;
        let mut reachable = Vec::new();
        if let Some(key) = &key {
            for id in [
                current.snapshot.as_ref().map(|s| &s.id),
                current.prepared.as_ref().map(|s| &s.id),
            ]
            .into_iter()
            .flatten()
            {
                let answer = self.snapshots.api.get_snapshot(key, id).await;
                match settle(current.tensorlake_keys.get(id), key, answer) {
                    Ok(Settled::Reached(_)) => {
                        reachable.push(id.clone());
                        let (id, fingerprint) = (id.clone(), key.fingerprint());
                        self.change_cleanup(name, move |state| {
                            state.tensorlake_keys.insert(id, fingerprint);
                        })
                        .await?;
                    }
                    Ok(Settled::Gone) => {
                        let id = id.clone();
                        self.change_cleanup(name, move |state| Retired::remove(state, &id))
                            .await?;
                    }
                    Err(Unsettled::Unconfirmed(why)) => doubts.push(Doubt {
                        entry: RecordedEntry::Snapshot {
                            recipe: name.into(),
                            id: id.clone(),
                        },
                        why,
                    }),
                    Err(Unsettled::Failed(error)) => {
                        return Err(CleanupRefusal::Tensorlake(error.to_string()));
                    }
                }
            }
        }

        // Use catalog order, even when the machine sweep found the doubts
        // in a different order. Reachable snapshots are never a consent item.
        let offered: Vec<_> = current
            .tensorlake_entries(name, &tag)
            .into_iter()
            .map(|(entry, _)| entry)
            .filter(|entry| doubts.iter().any(|d| &d.entry == entry))
            .collect();
        if offered
            .iter()
            .any(|entry| !deletion.may_forget().contains(entry))
        {
            return Err(CleanupRefusal::Unconfirmed {
                reason: doubts[0].why.reason(&recipe_things(&offered)),
                entries: offered,
            });
        }
        if !deletion.may_finish() {
            return Ok(());
        }
        if let Some(key) = &key {
            // Preparation depends on the built layer. A refusal on the first
            // DELETE must leave the source usable without any reconstruction.
            for id in reachable.into_iter().rev() {
                self.delete_current(name, key, id).await?;
            }
        }
        let recipe = name.to_owned();
        let forgotten = self
            .change_cleanup(name, move |state| {
                let left: Vec<_> = state
                    .tensorlake_entries(&recipe, &tag)
                    .into_iter()
                    .map(|(entry, _)| entry)
                    .collect();
                if !left.iter().all(|entry| offered.contains(entry)) {
                    return None;
                }
                state.drop_tensorlake_records();
                Some(left)
            })
            .await?
            .ok_or_else(|| {
                CleanupRefusal::Tensorlake(
                    "This recipe's sandboxes or snapshots changed during deletion. Try again."
                        .into(),
                )
            })?;
        for entry in forgotten {
            tracing::warn!(
                recipe = name,
                ?entry,
                "forgot a Tensorlake resource no saved key could confirm, as the user chose"
            );
        }
        Ok(())
    }

    /// A missing row cannot count as a successful recording of a remote change.
    async fn change_cleanup<T: Send + 'static>(
        &self,
        name: &str,
        change: impl FnOnce(&mut RecipeState) -> T + Send + 'static,
    ) -> Result<T, CleanupRefusal> {
        self.store
            .update_tensorlake_recipe_state(name, move |_, state| change(state))
            .await
            .map_err(CleanupRefusal::Storage)?
            .ok_or(CleanupRefusal::Missing)
    }

    /// Only the ID about to be sent moves to retirement. A later refusal or
    /// failed write therefore cannot strand the other layer in cleanup.
    async fn delete_current(
        &self,
        name: &str,
        key: &ApiKey,
        id: String,
    ) -> Result<(), CleanupRefusal> {
        let target = id.clone();
        let saved = self
            .change_cleanup(name, move |state| Retired::take(state, &target))
            .await?;
        // Both the DELETE and the follow-up use the key that just reached
        // this snapshot. Either can therefore confirm its absence.
        let (gone, failure) = match self.snapshots.api.delete_snapshot(key, &id).await {
            Ok(()) | Err(TensorlakeError::NotFound { .. }) => (true, None),
            Err(error @ (TensorlakeError::Auth { .. } | TensorlakeError::Refused { .. })) => {
                (false, Some(error.to_string()))
            }
            Err(error) => {
                let answer = self.snapshots.api.get_snapshot(key, &id).await;
                match settle(Some(&key.fingerprint()), key, answer) {
                    Ok(Settled::Gone) => (true, Some(error.to_string())),
                    Ok(Settled::Reached(_)) => (false, Some(error.to_string())),
                    Err(why) => {
                        let why = why.to_string();
                        let gap = farhelm_proto::text::sentence_gap(&why);
                        (
                            false,
                            Some(format!(
                                "Farhelm couldn't confirm whether the snapshot was deleted. {why}{gap}Starting a sandbox from this recipe may fail."
                            )),
                        )
                    }
                }
            }
        };
        // On uncertainty keep the last known source, including after a
        // normal restart. It must not become a cleanup target just because
        // the network went down. Only Tensorlake can confirm it on use, and
        // another Delete always checks it before acting on a prior answer.
        self.change_cleanup(name, move |state| {
            if gone {
                Retired::remove(state, &id);
            } else {
                saved.put_back(state);
            }
        })
        .await?;
        match failure {
            None => Ok(()),
            Some(reason) => Err(CleanupRefusal::Tensorlake(reason)),
        }
    }

    /// Finish obsolete work first. Both machine sweeps still see the current
    /// snapshots and spare them even if the user later declines the question.
    async fn sweep_for_delete(
        &self,
        name: &str,
        key: &ApiKey,
        tag: &str,
    ) -> Result<Vec<Doubt>, CleanupRefusal> {
        let tensorlake = |error: TensorlakeError| CleanupRefusal::Tensorlake(error.to_string());
        let unsettled = |failure| match failure {
            ReconcileFailure::Storage(_, error) => CleanupRefusal::Storage(error),
            other => CleanupRefusal::Tensorlake(super::shell::shown(&other.to_string())),
        };
        // One deadline for every machine, so that together they leave time for
        // the reply that says why.
        let sweep_by = Some(tokio::time::Instant::now() + DELETE_SWEEP_WAIT);
        let mut doubts = Vec::new();
        for role in [MachineRole::Build, MachineRole::Preparation] {
            let machine = machine_name(role, tag, name);
            doubts.extend(
                self.reconcile(role, name, key, &machine, sweep_by)
                    .await
                    .map_err(unsettled)?,
            );
        }
        let both = [MachineRole::Build, MachineRole::Preparation];
        doubts.extend(
            self.retry_set_aside(&both, name, key, sweep_by)
                .await
                .map_err(tensorlake)?,
        );
        doubts.extend(self.delete_retired(name, key).await.map_err(tensorlake)?);
        Ok(doubts)
    }
}

/// Original metadata for just the layer being deleted. An orphan has only
/// a retirement record.
struct Retired {
    snapshot: Option<BuiltSnapshot>,
    prepared: Option<PreparedSnapshot>,
}

impl Retired {
    /// Keep ownership durable without exposing a possibly deleted layer.
    fn take(state: &mut RecipeState, id: &str) -> Self {
        let snapshot = state.snapshot.take_if(|s| s.id == id);
        let prepared = state.prepared.take_if(|s| s.id == id);
        if snapshot.is_some() || prepared.is_some() {
            state.retired_snapshots.push(id.into());
        }
        Self { snapshot, prepared }
    }

    /// A confirmed absence settles the ID. Keep an orphan for cleanup even
    /// when the key cannot tell us whether the orphan still exists.
    fn remove(state: &mut RecipeState, id: &str) {
        state.retired_snapshots.retain(|old| old != id);
        state.prepared.take_if(|s| s.id == id);
        state.snapshot.take_if(|s| s.id == id);
        if state.snapshot.is_none()
            && let Some(orphan) = state.prepared.take()
        {
            state.retired_snapshots.push(orphan.id);
        }
    }

    /// A rebuild can leave a preparation of a different built snapshot.
    /// Only the actual matching source makes it usable again.
    fn put_back(self, state: &mut RecipeState) {
        if let Some(snapshot) = self.snapshot
            && state.snapshot.is_none()
        {
            state.retired_snapshots.retain(|id| id != &snapshot.id);
            state.snapshot = Some(snapshot);
        }
        if let Some(prepared) = self.prepared
            && state.prepared.is_none()
            && state
                .snapshot
                .as_ref()
                .is_some_and(|s| s.id == prepared.source_snapshot)
        {
            state.retired_snapshots.retain(|id| id != &prepared.id);
            state.prepared = Some(prepared);
        }
    }
}

// ---------------------------------------------------------------------------
// Lazy preparation: separate admission, shared snapshot ownership
// ---------------------------------------------------------------------------

/// Persisted failure survives a helm restart without losing the earlier snapshot.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub(crate) struct PrepareFailureRecord {
    pub(crate) step: PrepareStep,
    pub(crate) message: String,
    pub(crate) at: i64,
}

/// Live task outcome includes persistence failure because that failure itself
/// may be impossible to record in the recipe's durable failure history.
#[derive(Clone, Copy)]
pub(crate) struct PrepareProgress {
    pub(crate) step: PrepareStep,
    pub(crate) started_at: i64,
    /// A failed ownership write cannot always be persisted as last_failure.
    /// Carry that failure to live waiters rather than spinning lazy retries.
    persistence_failed: bool,
}

/// An owned preparation task; request cancellation only detaches its waiter.
pub(crate) struct ActivePreparation {
    pub(crate) progress: watch::Sender<PrepareProgress>,
    cancel: watch::Sender<bool>,
    task: Mutex<Option<tokio::task::JoinHandle<()>>>,
}

/// Frozen sizing and access for one preparation. Its source is selected later,
/// under exclusion, so admission cannot freeze an already-retired snapshot ID.
struct PrepareContext {
    recipe: String,
    sandbox: String,
    key: ApiKey,
    access: TensorlakeSshAccess,
    size: RecipeSize,
    events: Arc<FleetEvents>,
    progress: watch::Sender<PrepareProgress>,
    cancel: watch::Receiver<bool>,
    started_at: i64,
}

impl PrepareContext {
    /// Publish phase changes through the same invalidation feed as builds.
    fn enter(&self, step: PrepareStep) {
        self.progress.send_replace(PrepareProgress {
            step,
            started_at: self.started_at,
            persistence_failed: false,
        });
        self.events.bump();
    }
}

/// Cancellation delegates cleanup to the deleting caller; failure attempts a
/// bounded sweep and keeps any ownership that could not be settled.
enum PrepareStop {
    Cancelled,
    Failed(PrepareStep, String),
}

/// Bound a single error, including unbounded installer output. A start
/// diagnosis assembled from two already bounded fields must keep both
/// fields and the sentence that explains them (see `prepare_steps`).
fn prepare_failed(step: PrepareStep, error: impl std::fmt::Display) -> PrepareStop {
    PrepareStop::Failed(step, super::shell::shown(&error.to_string()))
}

impl RecipeBuilds {
    /// Ensure a fresh installation checkpoint, joining one task per recipe.
    /// Rebuild remains separate: if it changes the source during installation,
    /// the completed checkpoint is recorded but renewed before returning to Add.
    pub(crate) async fn ensure_prepared_snapshot<F, Fut>(
        self: &Arc<Self>,
        name: &str,
        frozen: &StoredRecipe,
        events: Arc<FleetEvents>,
        progress: F,
    ) -> anyhow::Result<PreparedSnapshot>
    where
        F: FnMut(String) -> Fut,
        Fut: Future<Output = ()>,
    {
        self.ensure_prepared_snapshot_inner(name, frozen, events, progress, false)
            .await
    }

    /// Prepare an existing software snapshot without starting a billed build.
    /// Session launch can renew the installation checkpoint, but a missing
    /// software snapshot needs its own explicit Build (R-8N38Y).
    pub(crate) async fn ensure_prepared_snapshot_from_built<F, Fut>(
        self: &Arc<Self>,
        name: &str,
        frozen: &StoredRecipe,
        events: Arc<FleetEvents>,
        progress: F,
    ) -> anyhow::Result<PreparedSnapshot>
    where
        F: FnMut(String) -> Fut,
        Fut: Future<Output = ()>,
    {
        self.ensure_prepared_snapshot_inner(name, frozen, events, progress, true)
            .await
    }

    /// Share preparation admission and source-change handling between Add host
    /// and session launch. Only Add host may start a missing software build.
    /// As in [`Self::join_or_build_missing`], the step goes into the error
    /// returned to the waiter and stays separate in the recipe.
    async fn ensure_prepared_snapshot_inner<F, Fut>(
        self: &Arc<Self>,
        name: &str,
        frozen: &StoredRecipe,
        events: Arc<FleetEvents>,
        mut progress: F,
        built_only: bool,
    ) -> anyhow::Result<PreparedSnapshot>
    where
        F: FnMut(String) -> Fut,
        Fut: Future<Output = ()>,
    {
        anyhow::ensure!(
            frozen
                .base
                .supports(farhelm_proto::ProviderKind::Tensorlake),
            "this recipe's base cannot run on Tensorlake"
        );
        loop {
            if built_only {
                anyhow::ensure!(
                    self.store
                        .tensorlake_recipe_state(name)
                        .await?
                        .is_some_and(|state| state.snapshot.is_some()),
                    "This recipe has no built snapshot. Build it in Settings → Recipes first."
                );
            } else {
                self.ensure_snapshot(name, frozen, Arc::clone(&events), &mut progress)
                    .await?;
            }
            if let Some(snapshot) = self.fresh_prepared_snapshot(name).await? {
                return Ok(snapshot);
            }
            let mut receiver = self
                .start_preparation(name, frozen, Arc::clone(&events))
                .await?;
            loop {
                let step = receiver.borrow_and_update().step;
                let line = format!(
                    "Preparing snapshot: {} (step {} of {})",
                    step.label(),
                    step.number(),
                    PrepareStep::COUNT
                );
                progress(with_wait_note(line, step.wait_note())).await;
                if receiver.changed().await.is_err() {
                    break;
                }
            }
            anyhow::ensure!(
                !receiver.borrow().persistence_failed,
                "Farhelm could not save preparation progress"
            );
            let state = self
                .store
                .tensorlake_recipe_state(name)
                .await?
                .ok_or_else(|| anyhow::anyhow!("the recipe no longer exists"))?;
            if let Some(failure) = state.last_prepare_failure {
                anyhow::bail!(
                    "Snapshot preparation failed while {} (step {} of {}): {}",
                    failure.step.label(),
                    failure.step.number(),
                    PrepareStep::COUNT,
                    failure.message
                );
            }
            // This watch describes the attempt we joined. The durable start
            // marker may already belong to a newer preparation another waiter
            // started after Rebuild; the next iteration must join that job.
            anyhow::ensure!(
                state.prepared.is_some(),
                "Snapshot preparation ended without a snapshot"
            );
            // Freshness is rechecked at the top, outside source exclusion. A
            // concurrent Rebuild may require another preparation, never a stale return.
        }
    }

    /// Admit preparation independently from Build/Rebuild, subscribing while the
    /// registry lock still protects the task so a fast completion cannot be missed.
    async fn start_preparation(
        self: &Arc<Self>,
        name: &str,
        frozen: &StoredRecipe,
        events: Arc<FleetEvents>,
    ) -> anyhow::Result<watch::Receiver<PrepareProgress>> {
        let imports_seen = {
            let registry = self.registry();
            anyhow::ensure!(!registry.is_deleting(name), "the recipe is being deleted");
            if let Some(active) = registry.preparing.get(name) {
                return Ok(active.progress.subscribe());
            }
            registry.import_generation()
        };
        let key = self.api_key().await?.ok_or_else(|| {
            anyhow::anyhow!("save a Tensorlake API key in Settings → Tensorlake first")
        })?;
        let access = self.ssh_access().await.map_err(anyhow::Error::msg)?;
        let tag = helm_tag(&self.store.registry_namespace().await?);
        let mut registry = self.registry();
        anyhow::ensure!(!registry.is_deleting(name), "the recipe is being deleted");
        registry.ensure_not_imported(imports_seen)?;
        if let Some(active) = registry.preparing.get(name) {
            return Ok(active.progress.subscribe());
        }
        let started_at = now_secs();
        let (progress, receiver) = watch::channel(PrepareProgress {
            step: PrepareStep::Creating,
            started_at,
            persistence_failed: false,
        });
        let (cancel, cancel_rx) = watch::channel(false);
        let active = Arc::new(ActivePreparation {
            progress: progress.clone(),
            cancel,
            task: Mutex::new(None),
        });
        let ctx = PrepareContext {
            recipe: name.to_string(),
            sandbox: preparer_name(&tag, name),
            key,
            access,
            size: frozen.sandbox_size()?,
            events,
            progress,
            cancel: cancel_rx,
            started_at,
        };
        let engine = Arc::clone(self);
        let mine = Arc::clone(&active);
        let task = tokio::spawn(async move {
            engine.run_preparation(&ctx).await;
            let mut registry = engine.registry();
            if registry
                .preparing
                .get(&ctx.recipe)
                .is_some_and(|current| Arc::ptr_eq(current, &mine))
            {
                registry.preparing.remove(&ctx.recipe);
            }
            drop(registry);
            ctx.events.bump();
        });
        *active.task.lock().expect("preparation task slot poisoned") = Some(task);
        registry.preparing.insert(name.to_string(), active);
        Ok(receiver)
    }

    /// Cancel only remote work and waits. Create plus its ownership writes are
    /// awaited unconditionally so recipe deletion never loses a billed sandbox.
    async fn prepare_remote<T>(
        &self,
        ctx: &PrepareContext,
        future: impl Future<Output = T>,
    ) -> Result<T, PrepareStop> {
        let mut cancel = ctx.cancel.clone();
        tokio::select! { biased;
            _ = cancel.wait_for(|cancelled| *cancelled) => Err(PrepareStop::Cancelled),
            output = future => Ok(output),
        }
    }

    /// Record lifecycle boundaries even on failure; interrupted ownership is
    /// reconciled lazily by the next preparation or explicit recipe deletion.
    async fn run_preparation(&self, ctx: &PrepareContext) {
        let at = ctx.started_at;
        if !matches!(
            self.store
                .update_tensorlake_recipe_state(&ctx.recipe, move |_, state| {
                    state.prepare_started_at = Some(at);
                    state.last_prepare_failure = None;
                })
                .await,
            Ok(Some(()))
        ) {
            ctx.progress
                .send_modify(|progress| progress.persistence_failed = true);
            return;
        }
        ctx.events.bump();
        let mut sandbox = None;
        let failure = match self.prepare_steps(ctx, &mut sandbox).await {
            Ok(()) => return,
            Err(PrepareStop::Cancelled) => None,
            Err(PrepareStop::Failed(step, message)) => {
                if let Some(id) = sandbox {
                    // A failed best-effort sweep retains the durable owner.
                    let swept = self
                        .sweep_owned_sandbox_with_limit(
                            &ctx.recipe,
                            &ctx.key,
                            &id,
                            Some(self.snapshots.timings.failure_sweep),
                        )
                        .await;
                    if let Err(error) = swept {
                        tracing::warn!(
                            recipe = %ctx.recipe,
                            "could not clean up after a failed snapshot preparation: {error}"
                        );
                    }
                }
                Some(PrepareFailureRecord {
                    step,
                    message,
                    at: now_secs(),
                })
            }
        };
        if self
            .store
            .update_tensorlake_recipe_state(&ctx.recipe, move |_, state| {
                state.prepare_started_at = None;
                if failure.is_some() {
                    state.last_prepare_failure = failure;
                }
            })
            .await
            .is_err()
        {
            ctx.progress
                .send_modify(|progress| progress.persistence_failed = true);
        }
    }

    /// Installation never holds source exclusion. Only selection/create/Running
    /// and publication need to serialize with source retirement.
    async fn prepare_steps(
        &self,
        ctx: &PrepareContext,
        sandbox: &mut Option<String>,
    ) -> Result<(), PrepareStop> {
        let creating = PrepareStep::Creating;
        // These helpers include durable ownership writes. Await them whole:
        // cancellation must never drop a record after an observed vendor change.
        let role = MachineRole::Preparation;
        self.make_place(role, &ctx.recipe, &ctx.key, &ctx.sandbox)
            .await
            .map_err(|error| prepare_failed(creating, error))?;
        let retired = self.delete_retired(&ctx.recipe, &ctx.key).await;
        log_leftovers(&ctx.recipe, "delete a retired snapshot", retired);
        let aside = self
            .retry_set_aside(&[role], &ctx.recipe, &ctx.key, None)
            .await;
        log_leftovers(&ctx.recipe, "delete a machine set aside", aside);
        let deadline = tokio::time::Instant::now() + self.snapshots.timings.name_free;
        loop {
            match self
                .prepare_remote(ctx, self.snapshots.api.get_sandbox(&ctx.key, &ctx.sandbox))
                .await?
            {
                Err(TensorlakeError::NotFound { .. }) => break,
                Ok(found) if found.status == SandboxStatus::Terminated => break,
                Ok(_) if tokio::time::Instant::now() < deadline => {}
                Ok(_) => {
                    return Err(prepare_failed(
                        creating,
                        format!(
                            "a sandbox named {} still occupies the recipe's preparation name. Wait for it to finish or remove it in Tensorlake, then retry",
                            ctx.sandbox
                        ),
                    ));
                }
                Err(error) => return Err(prepare_failed(creating, error)),
            }
            self.prepare_remote(ctx, tokio::time::sleep(self.snapshots.timings.poll))
                .await?;
        }
        let source_guard = self
            .prepare_remote(ctx, self.snapshot_mutex(&ctx.recipe).lock_owned())
            .await?;
        // Another waiter may have completed preparation between the caller's
        // freshness read and admission. Avoid a second billed create.
        let state = self
            .store
            .tensorlake_recipe_state(&ctx.recipe)
            .await
            .map_err(|_| prepare_failed(creating, "Farhelm could not read preparation progress"))?
            .ok_or_else(|| prepare_failed(creating, "the recipe was deleted"))?;
        let source = state
            .snapshot
            .ok_or_else(|| prepare_failed(creating, "the recipe has no built snapshot"))?;
        if state.prepared.as_ref().is_some_and(|prepared| {
            prepared
                .stale_reason(now_secs(), &self.helm_version, Some(&source.id))
                .is_none()
        }) {
            let _ = self
                .store
                .update_tensorlake_recipe_state(&ctx.recipe, |_, state| {
                    state.prepare_started_at = None;
                })
                .await;
            return Ok(());
        }
        // A successful read supersedes the previous reason even if it
        // supplies none. A failed read says nothing about capacity.
        let (id, mut start) = self.create_preparer(ctx, &source, sandbox).await?;
        ctx.enter(PrepareStep::Starting);
        // Both waits below outlive a read that fails in passing, like the
        // build's own: the preparer already bills by then.
        let deadline = tokio::time::Instant::now() + self.snapshots.timings.start;
        let mut polls = StatusPolls::default();
        // HttpTensorlake cleans, redacts and bounds each status and error
        // field to 1024 characters (R-CMWQX). Both the termination and
        // timeout messages below can include two of them. Applying the
        // shell's 2000-character tail filter via prepare_failed would
        // cut off the diagnosis at the front.
        loop {
            let read = self
                .prepare_remote(ctx, start.read(self.snapshots.api.as_ref(), &ctx.key, &id))
                .await?;
            let info = polls
                .settle(read)
                .map_err(|error| prepare_failed(PrepareStep::Starting, error))?;
            if let Some(info) = info {
                match info.status {
                    SandboxStatus::Running => break,
                    SandboxStatus::Terminated => {
                        let reason = format_termination_reason(
                            info.termination_reason.as_deref(),
                            info.error_details.as_deref(),
                        );
                        return Err(PrepareStop::Failed(
                            PrepareStep::Starting,
                            format!("Tensorlake ended the preparation sandbox ({reason})"),
                        ));
                    }
                    _ => {}
                }
                start.update_wait(&info);
            }
            if tokio::time::Instant::now() >= deadline {
                return Err(PrepareStop::Failed(
                    PrepareStep::Starting,
                    format_start_timeout(
                        "the preparation sandbox",
                        self.snapshots.timings.start,
                        &start,
                        &polls.failure_note(),
                    ),
                ));
            }
            self.prepare_remote(ctx, tokio::time::sleep(self.snapshots.timings.poll))
                .await?;
        }
        drop(source_guard);
        ctx.enter(PrepareStep::Installing);
        let facts = self
            .prepare_remote(
                ctx,
                self.snapshots.preparer.prepare(&ctx.sandbox, &ctx.access),
            )
            .await?
            .map_err(|error| prepare_failed(PrepareStep::Installing, error))?;
        if facts.farhelm_version != self.helm_version
            || !facts.home.is_absolute()
            || !facts.farhelm_path.is_absolute()
            || !facts.state_dir.is_absolute()
        {
            return Err(prepare_failed(
                PrepareStep::Installing,
                "the preparer returned incompatible installation coordinates or version",
            ));
        }
        ctx.enter(PrepareStep::Snapshotting);
        let snapshot = self
            .prepare_remote(
                ctx,
                self.snapshots
                    .api
                    .create_snapshot(&ctx.key, &id, SnapshotType::Filesystem),
            )
            .await?
            .map_err(|error| prepare_failed(PrepareStep::Snapshotting, error))?
            .snapshot_id;
        let deadline = tokio::time::Instant::now() + self.snapshots.timings.snapshot;
        let mut polls = StatusPolls::default();
        loop {
            let read = self
                .prepare_remote(ctx, self.snapshots.api.get_snapshot(&ctx.key, &snapshot))
                .await?;
            let info = polls
                .settle(read)
                .map_err(|error| prepare_failed(PrepareStep::Snapshotting, error))?;
            match info.map(|info| info.status) {
                Some(SnapshotStatus::Completed) => break,
                Some(SnapshotStatus::Failed) => {
                    return Err(prepare_failed(
                        PrepareStep::Snapshotting,
                        "Tensorlake could not complete the prepared snapshot",
                    ));
                }
                _ => {}
            }
            if tokio::time::Instant::now() >= deadline {
                return Err(prepare_failed(
                    PrepareStep::Snapshotting,
                    format!(
                        "the prepared snapshot did not complete in time{}",
                        polls.failure_note()
                    ),
                ));
            }
            self.prepare_remote(ctx, tokio::time::sleep(self.snapshots.timings.poll))
                .await?;
        }
        ctx.enter(PrepareStep::Finishing);
        let prepared = PreparedSnapshot {
            id: snapshot,
            prepared_at: now_secs(),
            farhelm_version: self.helm_version.clone(),
            source_snapshot: source.id,
            disk_gb: source.disk_gb,
            facts,
        };
        let publication = self
            .prepare_remote(ctx, self.snapshot_mutex(&ctx.recipe).lock_owned())
            .await?;
        let key = ctx.key.fingerprint();
        self.store
            .update_tensorlake_recipe_state(&ctx.recipe, move |_, state| {
                state.tensorlake_keys.insert(prepared.id.clone(), key);
                if let Some(old) = state.prepared.replace(prepared) {
                    state.retired_snapshots.push(old.id);
                }
                state.prepare_started_at = None;
                state.last_prepare_failure = None;
            })
            .await
            .map_err(|_| {
                prepare_failed(
                    PrepareStep::Finishing,
                    "Farhelm could not save the prepared snapshot",
                )
            })?
            .ok_or_else(|| prepare_failed(PrepareStep::Finishing, "the recipe was deleted"))?;
        drop(publication);
        // The preparation has already succeeded, and both records stay for the
        // next one to retry, so a failure here is only logged.
        if let Err(error) = self
            .sweep_owned_sandbox(&ctx.recipe, &ctx.key, &id, None)
            .await
        {
            tracing::warn!(recipe = %ctx.recipe, "could not delete the preparation sandbox: {error}");
        }
        let retired = self.delete_retired(&ctx.recipe, &ctx.key).await;
        log_leftovers(&ctx.recipe, "delete a superseded snapshot", retired);
        Ok(())
    }

    /// The pending marker and observed ID writes bracket an uncancellable create.
    /// Only that outstanding marker authorizes later recovery by deterministic name.
    /// A reason from that lookup belongs to the subsequent start wait.
    async fn create_preparer(
        &self,
        ctx: &PrepareContext,
        source: &BuiltSnapshot,
        sandbox: &mut Option<String>,
    ) -> Result<(String, StartObservation), PrepareStop> {
        let step = PrepareStep::Creating;
        // A rebuild can publish a larger source after admission, even while
        // a waiter is joining another preparation. This is the source we
        // actually hold under exclusion through the preparer's first Running.
        if source.disk_gb > ctx.size.disk_gb {
            return Err(prepare_failed(
                step,
                format!(
                    "The snapshot needs {0} GB of disk, above the {1} GB limit for this preparation. \
                     For a new sandbox, make sure the recipe's disk is at least {0} GB. \
                     An existing host's disk can't grow, so if the snapshot is too large for it, \
                     rebuild the snapshot to fit",
                    source.disk_gb, ctx.size.disk_gb
                ),
            ));
        }
        let (sent, key) = (now_secs(), ctx.key.fingerprint());
        self.store
            .update_tensorlake_recipe_state(&ctx.recipe, move |_, state| {
                state.note_create(MachineRole::Preparation, sent, key);
            })
            .await
            .map_err(|_| prepare_failed(step, "Farhelm could not record the preparation create"))?
            .ok_or_else(|| prepare_failed(step, "the recipe was deleted"))?;
        let request = CreateSandbox {
            name: ctx.sandbox.clone(),
            source: SandboxSource::Snapshot(source.id.clone()),
            resources: Resources {
                cpus: f64::from(ctx.size.cpus),
                memory_mb: u64::from(ctx.size.memory_gb) * 1024,
                disk_mb: u64::from(source.disk_gb) * 1024,
            },
            timeout_secs: BUILDER_IDLE_TIMEOUT_SECS,
            auto_resume: false,
            max_pending_secs: 900,
        };
        let (id, start) = match self.snapshots.api.create_sandbox(&ctx.key, &request).await {
            Ok(created) => (created.sandbox_id, StartObservation::default()),
            Err(error) if create_was_refused(&error) => {
                let _ = self
                    .store
                    .update_tensorlake_recipe_state(&ctx.recipe, |_, state| {
                        state.clear_create(MachineRole::Preparation);
                    })
                    .await;
                return Err(prepare_failed(step, error));
            }
            Err(error) => match self.snapshots.api.get_sandbox(&ctx.key, &ctx.sandbox).await {
                Ok(found) => found.into_recovered_start(),
                _ => return Err(prepare_failed(step, error)),
            },
        };
        self.record_machine(MachineRole::Preparation, &ctx.recipe, &id, &ctx.key)
            .await
            .map_err(|_| {
                prepare_failed(step, "Farhelm could not record the preparation sandbox")
            })?;
        *sandbox = Some(id.clone());
        Ok((id, start))
    }
}

/// The word for a role in logs and messages.
fn role_word(role: MachineRole) -> &'static str {
    match role {
        MachineRole::Build => "build",
        MachineRole::Preparation => "preparation",
    }
}

/// What a recipe's leftovers are called in the reason that comes before their
/// names: "this recipe's sandbox", "this recipe's sandboxes and snapshot".
fn recipe_things(entries: &[RecordedEntry]) -> String {
    let snapshots = entries
        .iter()
        .filter(|entry| matches!(entry, RecordedEntry::Snapshot { .. }))
        .count();
    let counted = [
        (entries.len() - snapshots, "sandbox", "sandboxes"),
        (snapshots, "snapshot", "snapshots"),
    ];
    let named: Vec<&str> = counted
        .into_iter()
        .filter(|(count, ..)| *count > 0)
        .map(|(count, one, several)| if count == 1 { one } else { several })
        .collect();
    format!("this recipe's {}", named.join(" and "))
}

/// Log what a job could not clean up and goes on without. All of it stays
/// recorded, and the recipe's row says that something awaits deletion.
fn log_leftovers(recipe: &str, doing: &str, outcome: Result<Vec<Doubt>, TensorlakeError>) {
    match outcome {
        Ok(doubts) => {
            for doubt in doubts {
                tracing::warn!(recipe, entry = ?doubt.entry, "could not {doing}: {}",
                    doubt.why.reason("it"));
            }
        }
        Err(error) => tracing::warn!(recipe, "could not {doing}: {error}"),
    }
}

/// Whether a create failure is Tensorlake refusing the request, which
/// creates nothing, as opposed to an answer that leaves the outcome open.
pub(crate) fn create_was_refused(error: &TensorlakeError) -> bool {
    matches!(
        error,
        TensorlakeError::Auth { .. }
            | TensorlakeError::Refused { .. }
            | TensorlakeError::Conflict { .. }
            | TensorlakeError::NotFound { .. }
    )
}

/// Why settling what an earlier job left at Tensorlake did not finish. Each
/// case names the job, "build" or "preparation", for its message. A storage
/// failure stays apart from Tensorlake's, because the message leaves its cause
/// out and a recipe's cleanup has to log it.
#[derive(Debug, thiserror::Error)]
enum ReconcileFailure {
    /// A create Farhelm sent may still produce a sandbox.
    #[error(
        "a {0} sandbox Farhelm asked Tensorlake for may still be starting; try again in a few minutes"
    )]
    StillStarting(&'static str),
    #[error("Farhelm could not delete the previous {0} sandbox: {1}")]
    Tensorlake(&'static str, TensorlakeError),
    #[error("Farhelm could not record the previous {0} sandbox")]
    Storage(&'static str, anyhow::Error),
}

/// `POST /api/tensorlake/recipes/{name}/build`: start building the recipe's
/// snapshot, or join the build already running. Build, Rebuild and Retry
/// all land here. Answers 202 with the recipe's view, which shows the build
/// running; progress then arrives through the feed and this list's GET.
///
/// The optional body is a [`BuildSnapshot`]. A client that only offers to
/// build a missing snapshot says so there, and gets 200 with the current view
/// if the recipe turns out to have one (R-327ED).
pub(crate) async fn build_recipe(
    State(state): State<Arc<AppState>>,
    Path(name): Path<String>,
    body: Bytes,
) -> Response {
    let request = if body.is_empty() {
        BuildSnapshot::default()
    } else {
        match serde_json::from_slice(&body) {
            Ok(request) => request,
            Err(error) => {
                let reason = farhelm_proto::text::escaped(&error.to_string());
                return (StatusCode::BAD_REQUEST, reason).into_response();
            }
        }
    };
    let builds = Arc::clone(state.tensorlake.builds());
    let events = Arc::clone(state.manager.events());
    let started = if request.only_missing {
        builds.build_missing(&name, events).await
    } else {
        builds
            .start_or_join(&name, events)
            .await
            .map(|()| BuildStart::Running)
    };
    match started {
        Ok(BuildStart::Running) => {
            state.manager.events().bump();
            view_response(&state, &name, StatusCode::ACCEPTED).await
        }
        // Nothing was accepted, so this is a plain read of the current state.
        Ok(BuildStart::AlreadyBuilt) => view_response(&state, &name, StatusCode::OK).await,
        Err(StartRefusal::Missing) => refusal_response(&name, Refusal::Missing),
        Err(StartRefusal::UnsupportedBase) => (
            StatusCode::BAD_REQUEST,
            "this recipe's base cannot run on Tensorlake",
        )
            .into_response(),
        Err(StartRefusal::NoApiKey) => (
            StatusCode::BAD_REQUEST,
            "save a Tensorlake API key in Settings first",
        )
            .into_response(),
        Err(StartRefusal::NoSshKey(reason)) => (StatusCode::BAD_REQUEST, reason).into_response(),
        Err(StartRefusal::Deleting) => (
            StatusCode::CONFLICT,
            format!("recipe {name} is being deleted"),
        )
            .into_response(),
        Err(StartRefusal::ConfigImport) => {
            (StatusCode::CONFLICT, CONFIG_IMPORT_OVERLAP).into_response()
        }
        Err(StartRefusal::Storage(error)) => storage_failure("start the snapshot build", error),
    }
}

#[cfg(test)]
#[path = "build_tests.rs"]
mod tests;
