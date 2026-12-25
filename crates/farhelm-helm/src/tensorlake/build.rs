//! Recipe snapshots: a built software layer, then a lazy Farhelm installation
//! checkpoint that new hosts clone. Each layer has independent task admission.
//!
//! A build creates a builder sandbox from the recipe's base
//! ([`TENSORLAKE_BASE_IMAGE`] for Tensorlake Ubuntu) with the recipe's size,
//! checks the base's requirements ([`build_script::ready`]), installs its apt
//! packages and the two agents (the scripts are in `build_script.rs`),
//! empties `/etc/machine-id`, takes a filesystem snapshot and waits for it
//! to complete, records the snapshot ID, terminates the builder and deletes
//! the snapshots whose source is the builder (its suspend snapshots). A
//! rebuild does the same and then deletes the recipe's previous snapshot;
//! sandboxes already started from it keep working (checked live).
//!
//! # Billing is the invariant
//!
//! Every builder and snapshot bills until deleted, so the engine's rule is
//! that a durable record of each exists from the moment Tensorlake has it
//! until it is gone, in the recipe's `state_json` ([`crate::environment::recipes::RecipeState`]).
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
//!   Tensorlake confirmed the deletion (or answered "not found").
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
    collections::HashSet,
    future::Future,
    sync::{Arc, Mutex},
    time::Duration,
};

use farhelm_proto::tensorlake::recipes::{
    BuildSnapshot, BuildStep, PrepareStep, RecipeBase, RecipeSize,
};
use serde::{Deserialize, Serialize};
use tokio::sync::watch;

use super::api::{
    ApiKey, CreateSandbox, Resources, SandboxSource, SandboxStatus, SnapshotStatus, SnapshotType,
    StatusPolls, TensorlakeApi, TensorlakeError,
};
use super::build_script;
use super::config::helm_tag;
use super::prepared::{PreparedSnapshot, SnapshotPreparer};
use super::shell::{SandboxShell, ShellFailure, ShellOutput};
use super::ssh::TensorlakeSshAccess;
use super::ssh_key::SshKeyStore;
use crate::AppState;
use crate::environment::{
    build::{CONFIG_IMPORT_OVERLAP, CREATE_SETTLE_SECS, DeleteGuard, RecipeBuilds},
    recipes::{
        Recipe as StoredRecipe, Refusal, now_secs, refusal_response, storage_failure, view_response,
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
    Storage(anyhow::Error),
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

/// How long each wait of a build may take. Fields rather than constants so
/// tests can use the same engine with its real values under paused time.
#[derive(Clone, Debug)]
pub(crate) struct BuildTimings {
    /// Between two status reads of a sandbox or snapshot.
    pub(crate) poll: Duration,
    /// For the builder to run after create. Tensorlake may wait for capacity.
    pub(crate) start: Duration,
    /// For the builder name to become free, including an unrelated occupant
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

impl HelmStore {
    /// Both current snapshot layers are protected, whatever sandbox produced
    /// them. A builder sweep must not erase a separately recorded installation.
    async fn recorded_tensorlake_snapshots(&self) -> anyhow::Result<HashSet<String>> {
        Ok(self
            .tensorlake_recipe_rows()
            .await?
            .into_iter()
            .flat_map(|(_, _, state)| {
                state
                    .snapshot
                    .map(|snapshot| snapshot.id)
                    .into_iter()
                    .chain(state.prepared.map(|snapshot| snapshot.id))
            })
            .collect())
    }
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
        let (_, state) = self
            .store
            .tensorlake_recipe_row(name)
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
                progress(format!("Snapshot build: {step:?}")).await;
                if receiver.changed().await.is_err() {
                    break;
                }
            }
        }
        let (_, state) = self
            .store
            .tensorlake_recipe_row(name)
            .await?
            .ok_or_else(|| anyhow::anyhow!("the recipe no longer exists"))?;
        // Only a build that this setup waited for speaks for it. With the
        // snapshot already there, a recorded failure is some earlier Rebuild's.
        if started == BuildStart::Running
            && let Some(failure) = state.last_failure
        {
            anyhow::bail!("{}", failure.message);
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
                    let sweep = self.sweep_builder(&ctx.recipe, &ctx.key, id);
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
        let id = self.create_builder(ctx, builder).await?;

        ctx.enter(BuildStep::Starting);
        self.wait_running(ctx, &id).await?;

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
        self.store
            .update_tensorlake_recipe_state(&ctx.recipe, move |_, state| {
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
            .remote(ctx, self.sweep_builder(&ctx.recipe, &ctx.key, &id))
            .await?
        {
            tracing::warn!(recipe = %ctx.recipe, "could not delete the build sandbox: {error}");
        }
        if let Err(error) = self
            .remote(ctx, self.delete_retired(&ctx.recipe, &ctx.key))
            .await?
        {
            tracing::warn!(recipe = %ctx.recipe, "could not delete a superseded snapshot: {error}");
        }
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
            self.reconcile_builder(&ctx.recipe, &ctx.key, &ctx.builder, None),
        )
        .await?
        .map_err(|error| failed(step, error))?;
        // A retired snapshot that still cannot be deleted does not block the
        // build: it stays listed, and the list says something awaits cleanup.
        if let Err(error) = self
            .remote(ctx, self.delete_retired(&ctx.recipe, &ctx.key))
            .await?
        {
            tracing::warn!(recipe = %ctx.recipe, "could not delete a retired snapshot: {error}");
        }
        let deadline = tokio::time::Instant::now() + self.snapshots.timings.name_free;
        loop {
            match self
                .remote(ctx, self.snapshots.api.get_sandbox(&ctx.key, &ctx.builder))
                .await?
            {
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

    /// Step 2: create the builder and record its ID at once.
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
    ) -> Result<String, Stop> {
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
        let sent = now_secs();
        match self
            .store
            .update_tensorlake_recipe_state(&ctx.recipe, move |_, state| {
                state.pending_create_at = Some(sent);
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
        let id = match self.snapshots.api.create_sandbox(&ctx.key, &request).await {
            Ok(created) => created.sandbox_id,
            Err(error) if create_was_refused(&error) => {
                // Tensorlake answered and made nothing. If this write is
                // lost the marker only costs a later lookup.
                let _ = self
                    .store
                    .update_tensorlake_recipe_state(&ctx.recipe, |_, state| {
                        state.pending_create_at = None;
                    })
                    .await;
                return Err(failed(step, error));
            }
            Err(error) => match self.snapshots.api.get_sandbox(&ctx.key, &ctx.builder).await {
                Ok(found) => found.id,
                _ => return Err(failed(step, error)),
            },
        };
        self.record_builder(&ctx.recipe, &id)
            .await
            .map_err(|error| storage(step, error))?;
        *builder = Some(id.clone());
        Ok(id)
    }

    /// Record `id` as the recipe's builder, which settles a pending create.
    async fn record_builder(&self, recipe: &str, id: &str) -> anyhow::Result<()> {
        #[cfg(test)]
        if self
            .snapshots
            .fail_builder_record
            .swap(false, std::sync::atomic::Ordering::SeqCst)
        {
            anyhow::bail!("injected failure recording the builder");
        }
        let id = id.to_string();
        self.store
            .update_tensorlake_recipe_state(recipe, move |_, state| {
                state.builder_sandbox_id = Some(id);
                state.pending_create_at = None;
            })
            .await?
            .ok_or_else(|| anyhow::anyhow!("the recipe was deleted"))
    }

    /// Settle what earlier builds may have left of the recipe's builder,
    /// for the next build and for the recipe's deletion alike.
    ///
    /// A recorded builder is swept first, so its record is never replaced
    /// while its snapshots may remain. Only an outstanding pending-create
    /// marker then permits looking up the builder's name. A recorded ID
    /// authorizes only that ID, never a different sandbox now at the name;
    /// build starts alone authorize neither lookup nor adoption.
    ///
    /// A sandbox recovered from that request is recorded BEFORE it is
    /// terminated, because it then no longer answers to its name and only
    /// the recorded ID attributes its snapshots; the record stays until the
    /// whole sweep succeeded. Nothing under the name settles a pending
    /// create only once [`CREATE_SETTLE_SECS`] have passed since it was
    /// sent.
    ///
    /// `sweep_by` is when the recipe's deletion gives up on a sweep
    /// ([`DELETE_SWEEP_WAIT`]); a build passes none.
    async fn reconcile_builder(
        &self,
        recipe: &str,
        key: &ApiKey,
        builder: &str,
        sweep_by: Option<tokio::time::Instant>,
    ) -> Result<(), ReconcileFailure> {
        let storage = |error| ReconcileFailure::Storage("build", error);
        let tensorlake = |error| ReconcileFailure::Tensorlake("build", error);
        let state = self
            .store
            .tensorlake_recipe_row(recipe)
            .await
            .map_err(storage)?
            .ok_or_else(|| storage(anyhow::anyhow!("the recipe was deleted")))?
            .1;
        if let Some(id) = &state.builder_sandbox_id {
            self.sweep_owned_sandbox(recipe, key, id, false, sweep_by)
                .await
                .map_err(tensorlake)?;
        }
        if state.pending_create_at.is_none() {
            return Ok(());
        }
        match self.snapshots.api.get_sandbox(key, builder).await {
            Ok(found) => {
                self.record_builder(recipe, &found.id)
                    .await
                    .map_err(storage)?;
                self.sweep_owned_sandbox(recipe, key, &found.id, false, sweep_by)
                    .await
                    .map_err(tensorlake)?;
            }
            Err(TensorlakeError::NotFound { .. }) => {
                if let Some(sent) = state.pending_create_at {
                    if now_secs() < sent + CREATE_SETTLE_SECS {
                        return Err(ReconcileFailure::StillStarting("build"));
                    }
                    self.store
                        .update_tensorlake_recipe_state(recipe, |_, state| {
                            state.pending_create_at = None;
                        })
                        .await
                        .map_err(storage)?;
                }
            }
            Err(error) => return Err(tensorlake(error)),
        }
        Ok(())
    }

    /// Step 3: wait for the builder to run. A read that fails in passing
    /// ([`StatusPolls`]) does not end the wait: the builder already bills, and
    /// failing the build would delete it.
    async fn wait_running(&self, ctx: &BuildContext, id: &str) -> Result<(), Stop> {
        let step = BuildStep::Starting;
        let deadline = tokio::time::Instant::now() + self.snapshots.timings.start;
        let mut polls = StatusPolls::default();
        // Why Tensorlake last said the builder is not running yet. A failed
        // read keeps it, since it is still the best explanation of the wait.
        let mut waiting = String::new();
        loop {
            let read = self
                .remote(ctx, self.snapshots.api.get_sandbox(&ctx.key, id))
                .await?;
            if let Some(info) = polls.settle(read).map_err(|error| failed(step, error))? {
                match info.status {
                    SandboxStatus::Running => return Ok(()),
                    SandboxStatus::Terminated => {
                        let reason = info
                            .termination_reason
                            .or(info.error_details)
                            .unwrap_or_else(|| "no reason given".into());
                        return Err(failed(
                            step,
                            format!("Tensorlake ended the build sandbox ({reason})"),
                        ));
                    }
                    _ => {}
                }
                waiting = info
                    .pending_reason
                    .map(|reason| format!(" ({reason})"))
                    .unwrap_or_default();
            }
            if tokio::time::Instant::now() >= deadline {
                return Err(failed(
                    step,
                    format!(
                        "the build sandbox did not start within {} minutes{waiting}{}",
                        self.snapshots.timings.start.as_secs() / 60,
                        polls.failure_note()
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
                    &build_script::ready(),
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
    /// The snapshot's ID is not recorded until it completes; a build that
    /// stops before then leaves it attributable by its source, the builder,
    /// whose sweep deletes it.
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

    /// Terminate builder `id`, wait until that is done, delete every snapshot
    /// taken from it except the ones a recipe records, then clear the recipe's
    /// record of the builder. A not-found answer counts as done everywhere. On
    /// any failure the record stays, so the next build or the delete tries
    /// again.
    async fn sweep_builder(
        &self,
        recipe: &str,
        key: &ApiKey,
        id: &str,
    ) -> Result<(), TensorlakeError> {
        self.sweep_owned_sandbox(recipe, key, id, false, None).await
    }

    /// Both job roles sweep only their own recorded sandbox. The same source
    /// exclusion used by creates prevents a sweep from retiring a source mid-boot.
    /// With `sweep_by`, it gives up then, and the machine stays recorded.
    async fn sweep_owned_sandbox(
        &self,
        recipe: &str,
        key: &ApiKey,
        id: &str,
        preparing: bool,
        sweep_by: Option<tokio::time::Instant>,
    ) -> Result<(), TensorlakeError> {
        let limit = sweep_by.map(|by| by.saturating_duration_since(tokio::time::Instant::now()));
        self.sweep_owned_sandbox_with_limit(recipe, key, id, preparing, limit)
            .await
    }

    /// Bound only resource discovery/deletion, never the ownership write that
    /// settles it. A timed-out resource phase keeps the old durable owner.
    async fn sweep_owned_sandbox_with_limit(
        &self,
        recipe: &str,
        key: &ApiKey,
        id: &str,
        preparing: bool,
        limit: Option<Duration>,
    ) -> Result<(), TensorlakeError> {
        let resources = async {
            let source = self.snapshot_mutex(recipe).lock_owned().await;
            match self.snapshots.api.terminate_sandbox(key, id).await {
                Ok(()) | Err(TensorlakeError::NotFound { .. }) => {}
                Err(error) => return Err(error),
            }
            // Terminating only starts here. The machine may have been
            // suspending or taking a snapshot, and one that Tensorlake lists
            // only once it is done would be missed below and bill for good
            // (R-D6B9J, R-CBBM5).
            super::hosts::wait_until_terminated(self.snapshots.api.as_ref(), key, id, id)
                .await
                .map_err(TensorlakeError::from)?;
            let keep = self
                .store
                .recorded_tensorlake_snapshots()
                .await
                .map_err(|error| {
                    tracing::warn!("Tensorlake snapshot sweep: storage failed: {error:#}");
                    TensorlakeError::Transport(
                        "Farhelm could not read its recorded snapshots".into(),
                    )
                })?;
            let snapshots = self.snapshots.api.list_snapshots(key).await?;
            let mut first_error = None;
            for snapshot in snapshots.snapshots.iter().filter(|snapshot| {
                snapshot.sandbox_id.as_deref() == Some(id) && !keep.contains(&snapshot.id)
            }) {
                match self.snapshots.api.delete_snapshot(key, &snapshot.id).await {
                    Ok(()) | Err(TensorlakeError::NotFound { .. }) => {}
                    Err(error) => {
                        first_error.get_or_insert(error);
                    }
                }
            }
            if let Some(error) = first_error {
                return Err(error);
            }
            Ok(source)
        };
        let _source = match limit {
            Some(limit) => tokio::time::timeout(limit, resources).await.map_err(|_| {
                TensorlakeError::Transport("sandbox cleanup did not finish in time".into())
            })??,
            None => resources.await?,
        };
        let id = id.to_string();
        self.store
            .update_tensorlake_recipe_state(recipe, move |_, state| {
                if !preparing && state.builder_sandbox_id.as_deref() == Some(id.as_str()) {
                    state.builder_sandbox_id = None;
                }
                if preparing && state.preparer_sandbox_id.as_deref() == Some(id.as_str()) {
                    state.preparer_sandbox_id = None;
                }
            })
            .await
            .map_err(|error| {
                tracing::warn!("Tensorlake snapshot sweep: storage failed: {error:#}");
                TensorlakeError::Transport("Farhelm could not record the deletion".into())
            })?;
        Ok(())
    }

    /// Delete the recipe's retired snapshots, removing each from the record
    /// once Tensorlake confirms (or says it is gone). Failures stay listed
    /// and are returned, the first one only.
    pub(crate) async fn delete_retired(
        &self,
        recipe: &str,
        key: &ApiKey,
    ) -> Result<(), TensorlakeError> {
        let _source = self.snapshot_mutex(recipe).lock_owned().await;
        let retired = match self.store.tensorlake_recipe_row(recipe).await {
            Ok(Some((_, state))) => state.retired_snapshots,
            Ok(None) => return Ok(()),
            Err(error) => {
                tracing::warn!("Tensorlake snapshot cleanup: storage failed: {error:#}");
                return Err(TensorlakeError::Transport(
                    "Farhelm could not read its recorded snapshots".into(),
                ));
            }
        };
        let mut first_error = None;
        for id in retired {
            match self.snapshots.api.delete_snapshot(key, &id).await {
                Ok(()) | Err(TensorlakeError::NotFound { .. }) => {
                    let _ = self
                        .store
                        .update_tensorlake_recipe_state(recipe, move |_, state| {
                            state.retired_snapshots.retain(|retired| *retired != id);
                        })
                        .await;
                }
                Err(error) => {
                    first_error.get_or_insert(error);
                }
            }
        }
        first_error.map_or(Ok(()), Err)
    }

    /// Delete the billed resources recorded for recipe `name`, for the
    /// recipe's deletion: cancel both job roles and wait outside source exclusion,
    /// reconcile their recorded owners and outstanding creates, then delete both
    /// current snapshots and retired snapshots. Each record
    /// is cleared as its deletion succeeds; on failure the rest stays, so a
    /// retry finishes the job.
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
        let (_, state) = self
            .store
            .tensorlake_recipe_row(name)
            .await
            .map_err(CleanupRefusal::Storage)?
            .ok_or(CleanupRefusal::Missing)?;
        // An interrupted start still has progress state to clear, even when
        // no create record authorizes looking up or deleting its name.
        if !state.tensorlake_needs_cleanup() {
            return Ok(());
        }
        let key = self
            .api_key()
            .await
            .map_err(CleanupRefusal::Storage)?
            .ok_or(CleanupRefusal::NoApiKey)?;
        let tag = helm_tag(
            &self
                .store
                .registry_namespace()
                .await
                .map_err(CleanupRefusal::Storage)?,
        );
        let tensorlake = |error: TensorlakeError| CleanupRefusal::Tensorlake(error.to_string());
        // The recipe's own snapshot goes to the retired list first, so the
        // sweeps below may delete it too (nothing records it any more) and
        // `delete_retired` removes whatever is left.
        let publication = self.snapshot_mutex(name).lock_owned().await;
        self.store
            .update_tensorlake_recipe_state(name, |_, state| {
                if let Some(snapshot) = state.snapshot.take() {
                    state.retired_snapshots.push(snapshot.id);
                }
                if let Some(snapshot) = state.prepared.take() {
                    state.retired_snapshots.push(snapshot.id);
                }
            })
            .await
            .map_err(CleanupRefusal::Storage)?;
        drop(publication);
        let unsettled = |failure| match failure {
            ReconcileFailure::Storage(_, error) => CleanupRefusal::Storage(error),
            other => CleanupRefusal::Tensorlake(super::shell::shown(&other.to_string())),
        };
        // One deadline for both machines, so that together they leave time for
        // the reply that says why.
        let sweep_by = Some(tokio::time::Instant::now() + DELETE_SWEEP_WAIT);
        self.reconcile_builder(name, &key, &builder_name(&tag, name), sweep_by)
            .await
            .map_err(unsettled)?;
        self.reconcile_preparer(name, &key, &preparer_name(&tag, name), sweep_by)
            .await
            .map_err(unsettled)?;
        self.delete_retired(name, &key).await.map_err(tensorlake)?;
        self.store
            .update_tensorlake_recipe_state(name, |_, state| {
                state.build_started_at = None;
                state.prepare_started_at = None;
            })
            .await
            .map_err(CleanupRefusal::Storage)?;
        Ok(())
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

/// All incoming preparer/API messages pass through the existing bounded peer
/// text filter. In particular, an anyhow chain is never logged or displayed.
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
                        .tensorlake_recipe_row(name)
                        .await?
                        .is_some_and(|(_, state)| state.snapshot.is_some()),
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
                progress(format!(
                    "Preparing snapshot: {} (step {} of {})",
                    step.label(),
                    step.number(),
                    PrepareStep::COUNT
                ))
                .await;
                if receiver.changed().await.is_err() {
                    break;
                }
            }
            anyhow::ensure!(
                !receiver.borrow().persistence_failed,
                "Farhelm could not save preparation progress"
            );
            let (_, state) = self
                .store
                .tensorlake_recipe_row(name)
                .await?
                .ok_or_else(|| anyhow::anyhow!("the recipe no longer exists"))?;
            if let Some(failure) = state.last_prepare_failure {
                anyhow::bail!("{}", failure.message);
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
                            true,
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
        self.reconcile_preparer(&ctx.recipe, &ctx.key, &ctx.sandbox, None)
            .await
            .map_err(|error| prepare_failed(creating, error))?;
        let _ = self.delete_retired(&ctx.recipe, &ctx.key).await;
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
                        "a sandbox still occupies the recipe's preparation name; remove it in Tensorlake or retry later",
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
            .tensorlake_recipe_row(&ctx.recipe)
            .await
            .map_err(|_| prepare_failed(creating, "Farhelm could not read preparation progress"))?
            .ok_or_else(|| prepare_failed(creating, "the recipe was deleted"))?
            .1;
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
        let id = self.create_preparer(ctx, &source, sandbox).await?;
        ctx.enter(PrepareStep::Starting);
        // Both waits below outlive a read that fails in passing, like the
        // build's own: the preparer already bills by then.
        let deadline = tokio::time::Instant::now() + self.snapshots.timings.start;
        let mut polls = StatusPolls::default();
        loop {
            let read = self
                .prepare_remote(ctx, self.snapshots.api.get_sandbox(&ctx.key, &id))
                .await?;
            let info = polls
                .settle(read)
                .map_err(|error| prepare_failed(PrepareStep::Starting, error))?;
            match info.map(|info| info.status) {
                Some(SandboxStatus::Running) => break,
                Some(SandboxStatus::Terminated) => {
                    return Err(prepare_failed(
                        PrepareStep::Starting,
                        "Tensorlake ended the preparation sandbox",
                    ));
                }
                _ => {}
            }
            if tokio::time::Instant::now() >= deadline {
                return Err(prepare_failed(
                    PrepareStep::Starting,
                    format!(
                        "the preparation sandbox did not start in time{}",
                        polls.failure_note()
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
        self.store
            .update_tensorlake_recipe_state(&ctx.recipe, move |_, state| {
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
            .sweep_owned_sandbox(&ctx.recipe, &ctx.key, &id, true, None)
            .await
        {
            tracing::warn!(recipe = %ctx.recipe, "could not delete the preparation sandbox: {error}");
        }
        if let Err(error) = self.delete_retired(&ctx.recipe, &ctx.key).await {
            tracing::warn!(recipe = %ctx.recipe, "could not delete a superseded snapshot: {error}");
        }
        Ok(())
    }

    /// The pending marker and observed ID writes bracket an uncancellable create.
    /// Only that outstanding marker authorizes later recovery by deterministic name.
    async fn create_preparer(
        &self,
        ctx: &PrepareContext,
        source: &BuiltSnapshot,
        sandbox: &mut Option<String>,
    ) -> Result<String, PrepareStop> {
        let step = PrepareStep::Creating;
        // A rebuild can publish a larger source after admission, even while
        // a waiter is joining another preparation. This is the source we
        // actually hold under exclusion through the preparer's first Running.
        if source.disk_gb > ctx.size.disk_gb {
            return Err(prepare_failed(
                step,
                format!(
                    "Snapshot preparation needs {} GB of disk, above the {} GB limit. Increase the recipe's disk size or rebuild its snapshot.",
                    source.disk_gb, ctx.size.disk_gb
                ),
            ));
        }
        let sent = now_secs();
        self.store
            .update_tensorlake_recipe_state(&ctx.recipe, move |_, state| {
                state.prepare_pending_create_at = Some(sent);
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
        let id = match self.snapshots.api.create_sandbox(&ctx.key, &request).await {
            Ok(created) => created.sandbox_id,
            Err(error) if create_was_refused(&error) => {
                let _ = self
                    .store
                    .update_tensorlake_recipe_state(&ctx.recipe, |_, state| {
                        state.prepare_pending_create_at = None;
                    })
                    .await;
                return Err(prepare_failed(step, error));
            }
            Err(error) => match self.snapshots.api.get_sandbox(&ctx.key, &ctx.sandbox).await {
                Ok(found) => found.id,
                _ => return Err(prepare_failed(step, error)),
            },
        };
        self.record_preparer(&ctx.recipe, &id).await.map_err(|_| {
            prepare_failed(step, "Farhelm could not record the preparation sandbox")
        })?;
        *sandbox = Some(id.clone());
        Ok(id)
    }

    /// Recording an observed owner settles the pending request in the same write.
    async fn record_preparer(&self, recipe: &str, id: &str) -> anyhow::Result<()> {
        #[cfg(test)]
        if self
            .snapshots
            .fail_preparer_record
            .swap(false, std::sync::atomic::Ordering::SeqCst)
        {
            anyhow::bail!("injected failure recording the preparer");
        }
        let id = id.to_string();
        self.store
            .update_tensorlake_recipe_state(recipe, move |_, state| {
                state.preparer_sandbox_id = Some(id);
                state.prepare_pending_create_at = None;
            })
            .await?
            .ok_or_else(|| anyhow::anyhow!("the recipe was deleted"))
    }

    /// Reconcile only a recorded ID or outstanding create; a preparation start
    /// alone is never evidence that a same-name sandbox belongs to this helm.
    /// `sweep_by` is as for [`Self::reconcile_builder`].
    async fn reconcile_preparer(
        &self,
        recipe: &str,
        key: &ApiKey,
        name: &str,
        sweep_by: Option<tokio::time::Instant>,
    ) -> Result<(), ReconcileFailure> {
        let storage = |error| ReconcileFailure::Storage("preparation", error);
        let tensorlake = |error| ReconcileFailure::Tensorlake("preparation", error);
        let state = self
            .store
            .tensorlake_recipe_row(recipe)
            .await
            .map_err(storage)?
            .ok_or_else(|| storage(anyhow::anyhow!("the recipe was deleted")))?
            .1;
        if let Some(id) = state.preparer_sandbox_id {
            self.sweep_owned_sandbox(recipe, key, &id, true, sweep_by)
                .await
                .map_err(tensorlake)?;
        }
        if let Some(sent) = state.prepare_pending_create_at {
            match self.snapshots.api.get_sandbox(key, name).await {
                Ok(found) => {
                    self.record_preparer(recipe, &found.id)
                        .await
                        .map_err(storage)?;
                    self.sweep_owned_sandbox(recipe, key, &found.id, true, sweep_by)
                        .await
                        .map_err(tensorlake)?;
                }
                Err(TensorlakeError::NotFound { .. })
                    if now_secs().saturating_sub(sent) >= CREATE_SETTLE_SECS =>
                {
                    self.store
                        .update_tensorlake_recipe_state(recipe, |_, state| {
                            state.prepare_pending_create_at = None;
                        })
                        .await
                        .map_err(storage)?;
                }
                Err(TensorlakeError::NotFound { .. }) => {
                    return Err(ReconcileFailure::StillStarting("preparation"));
                }
                Err(error) => return Err(tensorlake(error)),
            }
        }
        Ok(())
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
