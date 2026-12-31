//! One registry per helm admits work for both providers. A recipe can have
//! independent snapshot jobs and a job at each container host. Delete closes
//! admission across all of them before either provider looks for work to cancel.
//! A configuration import closes it for the whole catalog, and refuses work
//! that began before the import committed (R-DRTZS).
//!
//! The registry mutex protects admission and the live progress channels. It
//! never spans provider I/O. Separate async locks protect each source through
//! a clone's first Running observation, so publication cannot retire it early.
//! Publish progress before waking the helm's UI channel.
//!
//! Snapshot deletion claims coordinate cleanup with recipe saves even
//! for sandboxes with no recipe job. They share the registry's lifetime
//! and have a lock of their own.

use super::recipes::{RecipeState, now_secs};
use crate::{
    feed::FleetEvents,
    store::HelmStore,
    tensorlake::{
        api::TensorlakeError,
        build::{ActiveBuild, ActivePreparation, SnapshotBuilder},
        prepared::PreparedSnapshot,
    },
};
use farhelm_proto::recipes::{BuildView, PrepareView, SnapshotView};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    future::Future,
    sync::{Arc, Mutex},
};
use tokio::sync::watch;

/// Both providers retain unanswered creates for this long before accepting
/// a missing name as proof of absence. At Tensorlake that also takes the key
/// that sent the create (R-689P5). Tensorlake's create can wait ten
/// minutes for capacity, with the name visible before that wait starts.
pub(crate) const CREATE_SETTLE_SECS: i64 = 15 * 60;

/// Admission and job ownership must change under the same lock. Snapshot
/// tasks install and retire their handles here from the Tensorlake adapter
/// (R-0KZF5, R-PXP5W).
#[derive(Default)]
pub(crate) struct Registry {
    pub(crate) active: HashMap<String, Arc<ActiveBuild>>,
    pub(crate) preparing: HashMap<String, Arc<ActivePreparation>>,
    /// Never remove a mutex while callers can retain its owned guard: a new
    /// mutex for the same recipe would defeat source-retirement exclusion
    /// (R-2AHN9).
    snapshot_use: HashMap<String, Arc<tokio::sync::Mutex<()>>>,
    /// Recipes a delete is cleaning up; no build may start for them.
    deleting: HashSet<String>,
    /// Place work shares deletion admission with Tensorlake. Job-owned watch
    /// senders bound retained progress and let concurrent launches join one
    /// outcome rather than starting another build after the first one fails.
    podman_jobs: HashMap<(String, crate::store::HostId), PodmanJob>,
    /// The latest failure of place work that had no recipe entry to keep it
    /// in, such as a first Rebuild refused by the fresh Podman check. Writing
    /// it to storage would create an empty build record for a place that
    /// never owned anything. It lives only in this process: admitting the
    /// next job for that recipe and place clears it, and so do admitting
    /// the recipe's Delete and a configuration import (R-88QNM).
    podman_failures: HashMap<(String, crate::store::HostId), String>,
    /// A configuration import holds this while it replaces the recipe
    /// catalog ([`RecipeBuilds::admit_config_import`]). Every admission
    /// below (a build, a preparation, a place job, a Delete) refuses while it
    /// is set, so no job can record artifacts into a recipe row the import is
    /// about to replace.
    importing: bool,
    /// How many configuration imports have committed in this process.
    ///
    /// `importing` alone cannot protect what work was given to act on. A job
    /// reads the recipe, the API key and SSH access before it takes this lock
    /// to register, and a whole import can start, commit and reopen admission
    /// during those reads. The same goes for a recipe Delete's early checks,
    /// a launch's reads, and an Add sandbox offer, which can wait for its
    /// answer for minutes. Each notes this count before its first read and
    /// compares it when it registers ([`Self::ensure_not_imported`]); R-DRTZS
    /// says which work that is. Only a commit advances it
    /// ([`ConfigImportAdmission::clear_unrecorded_failures`]): a refused
    /// import replaced nothing, so it must not refuse the work it overlapped.
    import_generation: u64,
}

impl Registry {
    /// A snapshot job must check both barriers under the same lock it uses
    /// to install its handle. Only the admission guards can lift them.
    pub(crate) fn is_deleting(&self, name: &str) -> bool {
        self.deleting.contains(name)
    }

    /// The count to note before reading anything the work will act on, for
    /// [`Self::ensure_not_imported`] to compare when the work registers.
    pub(crate) fn import_generation(&self) -> u64 {
        self.import_generation
    }

    /// Refuse work while a configuration import holds the catalog, or when one
    /// has committed since `since` was noted: what the caller read after that
    /// may be the replaced recipe or custom agent, or an API key the import
    /// cleared (R-DRTZS).
    ///
    /// No import may start between this check and the work's registration.
    /// Work kept in this registry checks under the same lock that registers
    /// it. Work that registers an environment host checks after inserting its
    /// row, because that row blocks every later import (R-CC2S1). The error
    /// carries the conflict kind, so a route answers 409 rather than an
    /// internal error.
    pub(crate) fn ensure_not_imported(&self, since: u64) -> anyhow::Result<()> {
        if self.importing || self.import_generation != since {
            return Err(anyhow::Error::new(crate::SupervisorError::helm(
                farhelm_proto::ErrorKind::Conflict,
                CONFIG_IMPORT_OVERLAP.into(),
            )));
        }
        Ok(())
    }
}

/// A Rebuild may accept launch joiners, while a preparation-only job cannot
/// claim that a Rebuild click will replace software. Launches join before
/// selecting a source because the old images stay recorded during a Rebuild.
/// Cancellation is checked between commands so ownership can settle first.
struct PodmanJob {
    progress: watch::Receiver<PodmanProgress>,
    rebuild: bool,
    cancel: Arc<std::sync::atomic::AtomicBool>,
}

/// One owned place job's latest named step and eventual result.
#[derive(Clone, Default)]
pub(crate) struct PodmanProgress {
    pub(crate) line: String,
    pub(crate) result: Option<Result<crate::environment::recipes::PreparedImage, String>>,
}

/// A panic or runtime cancellation cannot leave admission permanently busy.
/// Durable container/image ownership remains for explicit later cleanup.
///
/// Its drop is also where a job's end is announced: the place view reads
/// `building` from this registry entry, so a bump before the entry goes (the
/// job's own last bump, say) lets the re-read it wakes see a finished job
/// still building, with nothing left to announce the change. Every drop
/// removes the entry, so this bump is always a real change.
struct PodmanJobAdmission {
    owner: Arc<RecipeBuilds>,
    key: (String, crate::store::HostId),
    events: Arc<FleetEvents>,
}

impl Drop for PodmanJobAdmission {
    fn drop(&mut self) {
        self.owner.registry().podman_jobs.remove(&self.key);
        self.events.bump();
    }
}

/// What every refusal because of a configuration import says (R-DRTZS).
///
/// The words have to be true both while an import runs and long after it
/// finished: a build meets an import that is still running, while an Add
/// sandbox question can be answered minutes after one committed. So they tell
/// nobody to wait for an import that may be over. The maintainer chose them.
pub(crate) const CONFIG_IMPORT_OVERLAP: &str =
    "This overlapped with a configuration import. Try again once the import has finished.";

/// Admission can fail before any provider has seen the request.
#[derive(Debug)]
pub(crate) enum DeleteAdmissionRefusal {
    /// Another delete of the same recipe is running.
    Deleting,
    /// A configuration import holds the recipe catalog, or committed after
    /// this delete was requested, so the recipe now under that name may not be
    /// the one the user meant (R-DRTZS).
    ConfigImport,
}

/// Every sandbox cleanup spares recipe bases. A builder or preparer can
/// also have produced a snapshot that Farhelm still needs (R-D6B9J).
pub(crate) enum SnapshotProtection {
    Bases,
    BasesAndCurrent,
}

/// A sweep must have a live guard for the snapshot it asks Tensorlake to delete.
pub(crate) enum SnapshotClaim {
    Spared,
    Claimed(SnapshotDeletion),
}

/// The store connection orders a recipe save against a claim. This separate
/// lock lets a deletion settle without the connection or the build registry.
/// Only the guard travels across the network wait.
#[derive(Clone, Default)]
pub(crate) struct SnapshotDeletionClaims(Arc<Mutex<Claims>>);

const SETTLED_CLAIM_LIMIT: usize = 4096;

#[derive(Default)]
struct Claims {
    by_id: HashMap<String, Deletions>,
    /// Exactly the IDs with no active attempts, oldest settlement first.
    settled: VecDeque<String>,
}

/// A retry may overlap another attempt. One refused request says nothing
/// about the others, and no failure can undo a confirmed deletion.
#[derive(Default)]
struct Deletions {
    active: usize,
    fate: Option<SnapshotFate>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SnapshotFate {
    Uncertain,
    Deleted,
}

impl SnapshotDeletionClaims {
    /// Call inside the store read that established this snapshot is expendable.
    /// A retry takes the snapshot out of the eviction queue until it settles.
    pub(super) fn claim(&self, id: String) -> SnapshotDeletion {
        let mut claims = self.0.lock().expect("snapshot claims poisoned");
        let attempts = claims.by_id.entry(id.clone()).or_default();
        attempts.active += 1;
        if attempts.active == 1 && attempts.fate.is_some() {
            claims.settled.retain(|old| old != &id);
        }
        SnapshotDeletion {
            claims: self.clone(),
            id,
            outcome: Some(SnapshotFate::Uncertain),
        }
    }

    /// Call from the save transaction so no cleanup can claim the base
    /// between a clear answer and the write.
    pub(super) fn refusal(&self, id: &str) -> Option<&'static str> {
        let claims = self.0.lock().expect("snapshot claims poisoned");
        let attempts = claims.by_id.get(id)?;
        if attempts.active != 0 {
            return Some(
                "Farhelm is deleting this snapshot along with its sandbox. Choose a different base.",
            );
        }
        Some(match attempts.fate? {
            SnapshotFate::Deleted => {
                "Farhelm deleted this snapshot along with its sandbox. Choose a different base."
            }
            SnapshotFate::Uncertain => {
                "Farhelm started deleting this snapshot and couldn't confirm whether it's gone. Choose a different base."
            }
        })
    }
}

/// One attempt. Drop records its outcome even if the task timed out or was
/// cancelled before it received the guard from the store.
pub(crate) struct SnapshotDeletion {
    claims: SnapshotDeletionClaims,
    id: String,
    outcome: Option<SnapshotFate>,
}

impl SnapshotDeletion {
    /// Consume the guard as soon as the request answers. Cleanup still
    /// handles the original result according to its own retry rules.
    pub(crate) fn settle(mut self, result: &Result<(), TensorlakeError>) {
        self.outcome = match result {
            // The same key just listed the snapshot, so absence is conclusive.
            Ok(()) | Err(TensorlakeError::NotFound { .. }) => Some(SnapshotFate::Deleted),
            // Tensorlake rejected the key or the request itself before acting.
            Err(TensorlakeError::Auth { .. } | TensorlakeError::Refused { .. }) => None,
            // A conflict can mean another deletion is already underway.
            Err(TensorlakeError::Conflict { .. }) => Some(SnapshotFate::Uncertain),
            // None of these answers rules out the deletion taking effect.
            Err(
                TensorlakeError::Transport(_)
                | TensorlakeError::Decode
                | TensorlakeError::Status { .. },
            ) => Some(SnapshotFate::Uncertain),
        };
    }
}

impl Drop for SnapshotDeletion {
    fn drop(&mut self) {
        let mut claims = self.claims.0.lock().expect("snapshot claims poisoned");
        let attempts = claims.by_id.get_mut(&self.id).expect("active claim");
        attempts.active -= 1;
        // Only proof the snapshot is gone can resolve an earlier uncertainty.
        if attempts.fate.is_none() || self.outcome == Some(SnapshotFate::Deleted) {
            attempts.fate = self.outcome;
        }
        if attempts.active != 0 {
            return;
        }
        if attempts.fate.is_none() {
            claims.by_id.remove(&self.id);
            return;
        }
        claims.settled.push_back(std::mem::take(&mut self.id));
        if claims.settled.len() > SETTLED_CLAIM_LIMIT {
            let oldest = claims.settled.pop_front().expect("over the limit");
            claims.by_id.remove(&oldest);
        }
    }
}

/// All providers, the catalog routes and configuration import share this
/// instance. The snapshot engine carries the account's private I/O handles.
pub(crate) struct RecipeBuilds {
    pub(crate) store: HelmStore,
    pub(crate) helm_version: String,
    pub(crate) snapshots: SnapshotBuilder,
    pub(crate) snapshot_claims: SnapshotDeletionClaims,
    registry: Mutex<Registry>,
}

impl RecipeBuilds {
    /// The same helm version determines freshness for every place.
    pub(crate) fn with_snapshots(
        store: HelmStore,
        helm_version: String,
        snapshots: SnapshotBuilder,
    ) -> Self {
        Self {
            store,
            helm_version,
            snapshots,
            snapshot_claims: SnapshotDeletionClaims::default(),
            registry: Mutex::new(Registry::default()),
        }
    }

    /// Release before waiting on a job or notifying a feed observer. Both
    /// can need this lock to publish or inspect the job's outcome.
    pub(crate) fn registry(&self) -> std::sync::MutexGuard<'_, Registry> {
        self.registry.lock().expect("build registry poisoned")
    }

    /// [`Registry::import_generation`] for a caller that does not hold the
    /// registry. Calling through [`Self::registry`] inside another call's
    /// arguments would keep the lock until that call returned.
    pub(crate) fn import_generation(&self) -> u64 {
        self.registry().import_generation()
    }

    /// Both catalog replies and place rows derive from this account state.
    /// Sample live membership once so cleanup can't report a builder or
    /// preparer left behind while this same view shows its job running.
    pub(crate) fn account_view(
        &self,
        name: &str,
        state: &RecipeState,
    ) -> (farhelm_proto::TensorlakeRecipeDetails, bool) {
        let (live, preparing) = {
            let registry = self.registry();
            let build = registry.active.get(name).map(|job| *job.progress.borrow());
            let preparation = registry
                .preparing
                .get(name)
                .map(|job| *job.progress.borrow());
            (build, preparation)
        };
        let build = match (live, state.build_started_at, &state.last_failure) {
            (Some(progress), _, _) => BuildView::Building {
                step: progress.step,
                started_at: progress.started_at,
            },
            (None, Some(started_at), _) => BuildView::Interrupted { started_at },
            (None, None, Some(failure)) => BuildView::Failed {
                step: failure.step,
                message: failure.message.clone(),
                at: failure.at,
            },
            (None, None, None) => BuildView::Idle,
        };
        let cleanup_pending = (live.is_none()
            && (state.builder_sandbox_id.is_some() || state.pending_create_at.is_some()))
            || (preparing.is_none()
                && (state.preparer_sandbox_id.is_some()
                    || state.prepare_pending_create_at.is_some()))
            || (live.is_none() && preparing.is_none() && !state.retired_snapshots.is_empty())
            // No running job owns these: each was set aside to let one start.
            || !state.set_aside.is_empty();
        let snapshot = state.snapshot.as_ref().map(|snapshot| SnapshotView {
            id: snapshot.id.clone(),
            built_at: snapshot.built_at,
            base: snapshot.base.clone(),
            disk_gb: snapshot.disk_gb,
            packages: snapshot.packages.clone(),
            claude_version: snapshot.claude_version.clone(),
            codex_version: snapshot.codex_version.clone(),
        });

        // A failed renewal doesn't discard the previous installation.
        // Its freshness still follows the source that actually got built.
        let preparation = match (
            preparing,
            state.prepare_started_at,
            &state.last_prepare_failure,
        ) {
            (Some(p), _, _) => PrepareView::Preparing {
                step: p.step,
                started_at: p.started_at,
            },
            (None, Some(started_at), _) => PrepareView::Interrupted { started_at },
            (None, None, Some(f)) => PrepareView::Failed {
                step: f.step,
                message: f.message.clone(),
                at: f.at,
            },
            _ => PrepareView::Idle,
        };
        let source = snapshot.as_ref().map(|snapshot| snapshot.id.as_str());
        let prepared = state
            .prepared
            .as_ref()
            .map(|snapshot| snapshot.view(now_secs(), &self.helm_version, source));
        (
            farhelm_proto::TensorlakeRecipeDetails {
                snapshot,
                build,
                prepared,
                preparation,
            },
            cleanup_pending,
        )
    }

    /// Whether a build of `name` is running.
    pub(crate) fn is_building(&self, name: &str) -> bool {
        self.registry().active.contains_key(name)
    }

    /// Whether a Delete of recipe `name` holds the shared deletion admission,
    /// which it keeps until its cleanup ends, also after its route has
    /// answered that the deletion carries on.
    pub(crate) fn is_deleting(&self, name: &str) -> bool {
        self.registry().deleting.contains(name)
    }

    /// Close every recipe admission for a configuration import, or name the
    /// recipes whose work must finish first.
    ///
    /// The import replaces the recipe catalog wholesale, so it must not race
    /// any job that records artifacts into a recipe row (a build, a
    /// preparation, a place job) or a Delete still cleaning one up: such a job
    /// would write its billed resources into a row the import is replacing,
    /// or into the imported recipe of the same name, and nothing would ever
    /// delete them. The check and the closing happen in one hold of the
    /// registry lock, so no job can be admitted between them; the returned
    /// [`ConfigImportAdmission`] keeps every admission closed until it is
    /// dropped. Refusals are the recipe names, sorted and deduplicated, for
    /// the import's busy report.
    pub(crate) fn admit_config_import(
        self: &Arc<Self>,
    ) -> Result<ConfigImportAdmission, Vec<String>> {
        let mut registry = self.registry();
        let busy = Self::busy_recipes(&registry);
        // A second import cannot overlap this one: the route serializes
        // imports itself, but refusing here keeps the flag's owner unique.
        if registry.importing || !busy.is_empty() {
            return Err(busy);
        }
        registry.importing = true;
        Ok(ConfigImportAdmission {
            builds: Arc::clone(self),
        })
    }

    /// The recipes [`Self::admit_config_import`] would refuse for right now,
    /// for an import's inspection. Closes nothing.
    pub(crate) fn config_import_busy_recipes(&self) -> Vec<String> {
        Self::busy_recipes(&self.registry())
    }

    /// A recipe with work under way that still needs container host `place`: a
    /// job there, or the Delete of one of `recipes`, which cleans up at every
    /// place. Stale once it returns; a job admitted later finds no host to act
    /// for once the host's row is gone, because its writes need that row.
    pub(crate) fn recipe_busy_at(
        &self,
        place: crate::store::HostId,
        recipes: &[String],
    ) -> Option<String> {
        let registry = self.registry();
        registry
            .podman_jobs
            .keys()
            .find(|(_, host)| *host == place)
            .map(|(recipe, _)| recipe)
            .or_else(|| {
                recipes
                    .iter()
                    .find(|recipe| registry.deleting.contains(*recipe))
            })
            .cloned()
    }

    /// Every recipe with a build, preparation, place job or Delete in this
    /// registry, sorted and deduplicated.
    fn busy_recipes(registry: &Registry) -> Vec<String> {
        let busy: std::collections::BTreeSet<&String> = registry
            .active
            .keys()
            .chain(registry.preparing.keys())
            .chain(registry.deleting.iter())
            .chain(registry.podman_jobs.keys().map(|(recipe, _)| recipe))
            .collect();
        busy.into_iter().cloned().collect()
    }

    /// Admission is shared by every provider, before any cleanup observes work.
    ///
    /// `imports_seen` is the [`Registry::import_generation`] the caller noted
    /// when the Delete was requested. An import committed since then refuses
    /// it, in the same hold of the lock that would mark the recipe as deleting.
    pub(crate) fn begin_delete(
        self: &Arc<Self>,
        name: &str,
        imports_seen: u64,
        events: &FleetEvents,
    ) -> Result<DeleteGuard, DeleteAdmissionRefusal> {
        let mut registry = self.registry();
        registry
            .ensure_not_imported(imports_seen)
            .map_err(|_| DeleteAdmissionRefusal::ConfigImport)?;
        if !registry.deleting.insert(name.to_owned()) {
            return Err(DeleteAdmissionRefusal::Deleting);
        }
        // Cleanup can pause for confirmation or outlive its HTTP reply.
        // Clear the old failure in Settings as soon as it leaves the registry.
        let before = registry.podman_failures.len();
        registry
            .podman_failures
            .retain(|(recipe, _), _| recipe != name);
        let changed = registry.podman_failures.len() != before;
        drop(registry);
        if changed {
            events.bump();
        }
        Ok(DeleteGuard {
            builds: Arc::clone(self),
            name: name.to_owned(),
            forget_missing_captures: false,
            forget_unconfirmed: Vec::new(),
            blocked: false,
        })
    }

    /// Obtain stable per-recipe exclusion without lending the registry mutex
    /// across a wait. The unchecked form also serves deletion after admission.
    pub(crate) fn snapshot_mutex(&self, name: &str) -> Arc<tokio::sync::Mutex<()>> {
        Arc::clone(
            self.registry()
                .snapshot_use
                .entry(name.to_string())
                .or_insert_with(|| Arc::new(tokio::sync::Mutex::new(()))),
        )
    }

    /// Protect selection and create through the clone's first Running observation.
    /// Acquire only after ensuring/joining snapshots; publication needs this lock
    /// (R-2AHN9, R-7VEFW). This is in-memory exclusion, not a crash-safe source
    /// dependency record (R-F9S5B).
    pub(crate) async fn lock_snapshot_use(
        &self,
        name: &str,
    ) -> anyhow::Result<tokio::sync::OwnedMutexGuard<()>> {
        let guard = self.snapshot_mutex(name).lock_owned().await;
        anyhow::ensure!(
            !self.registry().deleting.contains(name),
            "the recipe is being deleted"
        );
        anyhow::ensure!(
            self.store.tensorlake_recipe_exists(name).await?,
            "the recipe no longer exists"
        );
        Ok(guard)
    }

    /// Local-only reuse decision, also used while a consumer holds source exclusion.
    /// Failure history does not add an invalidation rule to the three cache facts.
    pub(crate) async fn fresh_prepared_snapshot(
        &self,
        name: &str,
    ) -> anyhow::Result<Option<PreparedSnapshot>> {
        anyhow::ensure!(
            !self.registry().deleting.contains(name),
            "the recipe is being deleted"
        );
        let state = self
            .store
            .tensorlake_recipe_state(name)
            .await?
            .ok_or_else(|| anyhow::anyhow!("the recipe no longer exists"))?;
        let source = state.snapshot.as_ref().map(|snapshot| snapshot.id.as_str());
        Ok(state
            .prepared
            .as_ref()
            .filter(|snapshot| {
                snapshot
                    .stale_reason(now_secs(), &self.helm_version, source)
                    .is_none()
            })
            .cloned())
    }

    /// A job can be admitted before the provider records its first step. Keep
    /// its place visible even if the cached provider list loses that place.
    pub(crate) fn active_places(&self) -> HashMap<String, Vec<farhelm_proto::Place>> {
        use farhelm_proto::Place;

        let registry = self.registry();
        let mut places = HashMap::new();
        for recipe in registry.active.keys().chain(registry.preparing.keys()) {
            places
                .entry(recipe.clone())
                .or_insert_with(|| vec![Place::TensorlakeAccount]);
        }
        for (recipe, host) in registry.podman_jobs.keys() {
            places
                .entry(recipe.clone())
                .or_default()
                .push(Place::PodmanHost(*host));
        }
        for entries in places.values_mut() {
            entries.sort_by_key(|place| place.host());
        }
        places
    }

    /// Estimate from the same observation as the recipe card. In particular
    /// a fresh installation can expire before the user answers. Its current
    /// freshness has no say in the permission to renew it.
    pub(crate) fn creation_view(
        &self,
        name: &str,
        recipe: &super::recipes::Recipe,
        state: &RecipeState,
        place: farhelm_proto::Place,
        listed: Option<&super::EnvironmentPlace>,
    ) -> farhelm_proto::RecipePlaceView {
        use farhelm_proto::environment::{CreationOwnership, CreationProposal, CreationScope};
        let reason = match listed {
            Some(current) => current.reason.clone(),
            None => Some("This place is no longer available.".into()),
        };
        let mut view = self.place_view(name, recipe, state, place, reason);
        // Settings can still show the host's refusal for an old image
        // whose recipe no longer offers a launch here.
        view.duplicate_identity = listed.and_then(|current| current.duplicate_identity.clone());
        // Old artifacts remain visible for cleanup even after the base or
        // the place stops supporting new machines.
        let Some(current) = listed.filter(|_| recipe.base.supports(place.provider())) else {
            return view;
        };
        let policy = &current.creation;
        let needs_build = view.built_at.is_none();
        let modes: &[CreationOwnership] = match &view.details {
            farhelm_proto::RecipePlaceDetails::Tensorlake(_) => {
                &[CreationOwnership::Session, CreationOwnership::Standalone]
            }
            farhelm_proto::RecipePlaceDetails::Podman { .. } => &[CreationOwnership::Session],
        };
        for &ownership in modes {
            let scope = CreationScope::new(name, place, ownership, recipe.size);
            let prerequisite = match ownership {
                CreationOwnership::Session => policy.session_reason,
                CreationOwnership::Standalone => policy.standalone_reason,
            };
            let unavailable_reason = current
                .reason
                .as_deref()
                .or(prerequisite)
                .map(str::to_owned)
                .or_else(|| state.source_refusal(&scope, "No snapshot yet"));
            view.creation.push(CreationProposal {
                scope,
                skip_authorized: policy.skip_authorized,
                needs_build,
                needs_prepare: !view.ready,
                unavailable_reason,
                duplicate_identity: current.duplicate_identity.clone(),
            });
        }
        view
    }

    /// Settings reads shared durable state and this registry synchronously.
    /// The Place match and recipe-state layout are exhaustive provider homes;
    /// image existence belongs to actual reuse, never a list's probe fan-out.
    /// An image can stay fresh after the recipe switches to an incompatible
    /// base, and a place can become unavailable. Keep the image's history, but
    /// promise reuse or renewal only where a launch can happen.
    ///
    /// `recipe` is the definition as saved now. An image built from an earlier
    /// one stays ready, because launches keep using it, and the difference
    /// travels as its own fact. A durable start means unfinished work only
    /// once the job is gone. A recorded failure explains more and wins.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub(crate) fn place_view(
        &self,
        name: &str,
        recipe: &super::recipes::Recipe,
        state: &RecipeState,
        place: farhelm_proto::Place,
        unavailable_reason: Option<String>,
    ) -> farhelm_proto::recipes::RecipePlaceView {
        use farhelm_proto::RecipePlaceDetails;
        let supported = recipe.base.supports(place.provider());
        let mut announce_renewal = supported && unavailable_reason.is_none();
        let (built_at, prepared_at, stale, building, step, reason, cleanup_pending, details) =
            match place {
                farhelm_proto::Place::TensorlakeAccount => {
                    let (account, cleanup_pending) = self.account_view(name, state);
                    // A one-line summary can show only one step. Keep both
                    // jobs in details for clients that show them separately.
                    let step = match (&account.build, &account.preparation) {
                        (BuildView::Building { step, .. }, _) => Some(step.label().to_owned()),
                        (_, PrepareView::Preparing { step, .. }) => Some(step.label().to_owned()),
                        _ => None,
                    };
                    let failure = match (&account.build, &account.preparation) {
                        (_, PrepareView::Failed { message, .. })
                        | (BuildView::Failed { message, .. }, _) => Some(message.clone()),
                        _ => None,
                    };
                    (
                        account.snapshot.as_ref().map(|image| image.built_at),
                        account.prepared.as_ref().map(|image| image.prepared_at),
                        account
                            .prepared
                            .as_ref()
                            .and_then(|image| image.stale_reason),
                        step.is_some(),
                        step,
                        failure,
                        cleanup_pending,
                        RecipePlaceDetails::Tensorlake(Box::new(account)),
                    )
                }
                farhelm_proto::Place::PodmanHost(host) => {
                    let current = state.podman.get(&host);
                    // A recent preparer reservation can block the next launch
                    // before it even starts renewing a stale image. Keep the
                    // reason it is stale, without predicting when it will run.
                    let preparation =
                        current.is_some_and(|state| state.prepare_started_at.is_some());
                    announce_renewal &= !preparation;
                    let (building, step) = {
                        let registry = self.registry();
                        let job = registry.podman_jobs.get(&(name.to_owned(), host));
                        (
                            job.is_some(),
                            job.map(|job| job.progress.borrow().line.clone())
                                .filter(|line| !line.is_empty()),
                        )
                    };
                    let stale = current
                        .and_then(|state| state.prepared.as_ref().map(|prepared| (state, prepared)))
                        .and_then(|(state, prepared)| {
                            crate::environment::recipes::prepared_stale_reason(
                                prepared.prepared_at,
                                &prepared.farhelm_version,
                                &prepared.source_image,
                                now_secs(),
                                &self.helm_version,
                                state.image.as_ref().map(|image| image.id.as_str()),
                            )
                        });
                    let cleanup_pending = !building
                        && current.is_some_and(|state| {
                            state.builder_container_id.is_some()
                                || state.preparer_container_id.is_some()
                                || state.build_started_at.is_some()
                                || state.prepare_started_at.is_some()
                                || !state.retired_images.is_empty()
                        });
                    let can_reuse = supported
                        && unavailable_reason.is_none()
                        && stale.is_none()
                        && current
                            .is_some_and(|state| state.image.is_some() && state.prepared.is_some());
                    let failure = current
                        .and_then(|state| {
                            state.last_failure.as_ref().map(|reason| {
                                if can_reuse && state.last_failure_from_rebuild {
                                    let reason = reason.trim_end_matches('.');
                                    format!(
                                        "Rebuild failed: {reason}. New sessions use the previous image."
                                    )
                                } else {
                                    reason.clone()
                                }
                            })
                        })
                        .or_else(|| self.unrecorded_podman_failure(name, host));
                    // Rebuild publishes both images together. Even a preparation
                    // start can be all that survives the first attempt. Over a
                    // stale pair that same start could be an ordinary renewal,
                    // so leave the freshness reason in place (R-Y8CT1).
                    let reason = failure.or_else(|| {
                        let state = current.filter(|_| !building)?;
                        let build = state.build_started_at.is_some();
                        if state.image.is_none() {
                            (build || preparation).then(|| "Build interrupted".to_owned())
                        } else if state.prepared.is_none() {
                            Some("Preparation incomplete".to_owned())
                        } else if build || (preparation && stale.is_none()) {
                            Some(if can_reuse {
                                "Rebuild interrupted. New sessions use the previous image"
                                    .to_owned()
                            } else {
                                "Rebuild interrupted".to_owned()
                            })
                        } else {
                            None
                        }
                    });
                    // After an interrupted preparation the prepared image can
                    // still have a different source. Keep the versions with
                    // the build time of the software image we'll prepare next.
                    let image = current.and_then(|state| state.image.as_ref());
                    (
                        image.map(|image| image.built_at),
                        current.and_then(|state| {
                            state.prepared.as_ref().map(|image| image.prepared_at)
                        }),
                        stale,
                        building,
                        step,
                        reason,
                        cleanup_pending,
                        RecipePlaceDetails::Podman {
                            // Only a base that runs here can be rebuilt here.
                            changed_since_built: supported
                                && image.is_some_and(|image| image.differs_from(recipe)),
                            claude_version: image.and_then(|image| image.claude_version.clone()),
                            codex_version: image.and_then(|image| image.codex_version.clone()),
                        },
                    )
                }
            };
        let freshness = stale.map(|reason| {
            let (fact, next) = match reason {
                farhelm_proto::recipes::PreparedStaleReason::FarhelmUpdated => {
                    ("Farhelm updated", "Preparation runs at next launch")
                }
                farhelm_proto::recipes::PreparedStaleReason::SnapshotRebuilt => (
                    "The software image changed",
                    "Preparation runs at next launch",
                ),
                farhelm_proto::recipes::PreparedStaleReason::Expired => (
                    "Preparation is more than 24 hours old",
                    "It runs again at next launch",
                ),
            };
            if announce_renewal {
                format!("{fact}. {next}")
            } else {
                fact.to_owned()
            }
        });
        farhelm_proto::recipes::RecipePlaceView {
            recipe: name.to_owned(),
            place,
            creation: Vec::new(),
            details,
            ready: built_at.is_some() && prepared_at.is_some() && freshness.is_none(),
            building,
            reason: reason.or(freshness),
            unavailable_reason,
            duplicate_identity: None,
            built_at,
            prepared_at,
            step,
            cleanup_pending,
        }
    }
    /// Admit place work under the same lock as recipe deletion. The owned
    /// task survives its initiating waiter, and every joiner observes its
    /// actual outcome. A new later attempt may retry a finished failure.
    ///
    /// `events` is bumped when a new job is admitted and when it ends (see
    /// [`PodmanJobAdmission`]), the two changes to the place view's
    /// `building` that no step announces; `work` bumps for its own steps.
    ///
    /// `imports_seen` is the [`Registry::import_generation`] the caller noted
    /// before it read the recipe `work` carries. An import committed since
    /// then refuses the job.
    pub(crate) fn start_podman<F, Fut>(
        self: &Arc<Self>,
        name: &str,
        place: crate::store::HostId,
        rebuild: bool,
        imports_seen: u64,
        events: Arc<FleetEvents>,
        work: F,
    ) -> anyhow::Result<watch::Receiver<PodmanProgress>>
    where
        F: FnOnce(watch::Sender<PodmanProgress>, Arc<std::sync::atomic::AtomicBool>) -> Fut
            + Send
            + 'static,
        Fut: Future<Output = anyhow::Result<crate::environment::recipes::PreparedImage>>
            + Send
            + 'static,
    {
        let key = (name.to_owned(), place);
        let mut registry = self.registry();
        anyhow::ensure!(
            !registry.deleting.contains(name),
            "the recipe is being deleted"
        );
        registry.ensure_not_imported(imports_seen)?;
        if let Some(job) = registry.podman_jobs.get(&key) {
            anyhow::ensure!(
                !rebuild || job.rebuild,
                "the recipe is already preparing here; wait for it before rebuilding"
            );
            return Ok(job.progress.clone());
        }
        let (progress, receiver) = watch::channel(PodmanProgress::default());
        let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
        // A new attempt replaces the previous one's unrecorded failure, the
        // way a stored failure is cleared once preparation passes admission.
        registry.podman_failures.remove(&key);
        registry.podman_jobs.insert(
            key.clone(),
            PodmanJob {
                progress: receiver.clone(),
                rebuild,
                cancel: cancel.clone(),
            },
        );
        let owner = Arc::clone(self);
        let ended = Arc::clone(&events);
        tokio::spawn(async move {
            let admission = PodmanJobAdmission {
                owner,
                key,
                events: ended,
            };
            let result = work(progress.clone(), cancel).await.map_err(|error| {
                crate::environment::podman_probe::shown_failure(&error.to_string())
            });
            // Owned work has settled. Retire admission before waking joiners
            // so a new attempt can never join this job's terminal result.
            drop(admission);
            progress.send_modify(|view| view.result = Some(result));
        });
        // Bump with the registry unlocked: a bump observer runs inside the
        // bump and may take it (`FleetEvents::observe_bumps`), as the re-read
        // the bump wakes does later.
        drop(registry);
        events.bump();
        Ok(receiver)
    }

    /// Keep a place job's failure that had no recipe entry to be stored in
    /// (see [`Registry::podman_failures`]), for Settings to show.
    ///
    /// Nothing is kept while the recipe is being deleted. Delete clears the
    /// recipe's failures when it is admitted and only then cancels its jobs,
    /// so a job it cancels fails after that clear; keeping that failure would
    /// show it on a recipe later created under the same name.
    pub(crate) fn remember_podman_failure(
        &self,
        name: &str,
        place: crate::store::HostId,
        reason: String,
    ) {
        let mut registry = self.registry();
        if !registry.deleting.contains(name) {
            registry
                .podman_failures
                .insert((name.to_owned(), place), reason);
        }
    }

    /// Whether this registry holds a failure for the place that its recipe
    /// state does not record. Settings shows a place's card while this holds,
    /// as it does for a stored failure ([`RecipeState::has_visible_state`]).
    /// Tensorlake always stores its failures, so only Podman places answer
    /// yes.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub(crate) fn has_unrecorded_failure(&self, name: &str, place: farhelm_proto::Place) -> bool {
        match place {
            farhelm_proto::Place::TensorlakeAccount => false,
            farhelm_proto::Place::PodmanHost(host) => {
                self.unrecorded_podman_failure(name, host).is_some()
            }
        }
    }

    /// The failure [`Self::remember_podman_failure`] kept for this recipe and
    /// place, if no later attempt or Delete has cleared it.
    fn unrecorded_podman_failure(&self, name: &str, place: crate::store::HostId) -> Option<String> {
        self.registry()
            .podman_failures
            .get(&(name.to_owned(), place))
            .cloned()
    }

    /// Select/create and publication share stable place-specific source
    /// exclusion. Deletion still keys by recipe across every provider/place.
    pub(crate) async fn lock_podman_use(
        &self,
        name: &str,
        place: crate::store::HostId,
    ) -> anyhow::Result<tokio::sync::OwnedMutexGuard<()>> {
        let guard = self
            .snapshot_mutex(&format!("\0podman:{place}:{name}"))
            .lock_owned()
            .await;
        anyhow::ensure!(
            !self.registry().deleting.contains(name),
            "the recipe is being deleted"
        );
        anyhow::ensure!(
            self.store.tensorlake_recipe_exists(name).await?,
            "the recipe no longer exists"
        );
        Ok(guard)
    }

    /// Deletion alone may acquire source exclusion after admission has closed.
    /// A caller cannot turn this into a new launch by omitting the guard.
    pub(crate) async fn lock_podman_cleanup(
        &self,
        name: &str,
        place: crate::store::HostId,
        deletion: &DeleteGuard,
    ) -> anyhow::Result<tokio::sync::OwnedMutexGuard<()>> {
        deletion.check(self, name)?;
        Ok(self
            .snapshot_mutex(&format!("\0podman:{place}:{name}"))
            .lock_owned()
            .await)
    }

    /// Source cleanup waits until each owned task's sender closes, including
    /// its failure cleanup. Commands already running settle before cancellation.
    pub(crate) async fn cancel_podman(
        &self,
        name: &str,
        deletion: &DeleteGuard,
    ) -> anyhow::Result<()> {
        deletion.check(self, name)?;
        let jobs: Vec<_> = self
            .registry()
            .podman_jobs
            .iter()
            .filter(|((recipe, _), _)| recipe == name)
            .map(|(_, job)| {
                job.cancel.store(true, std::sync::atomic::Ordering::SeqCst);
                job.progress.clone()
            })
            .collect();
        for mut job in jobs {
            while job.changed().await.is_ok() {}
        }
        Ok(())
    }

    /// Subscribe to pending publication before selecting a Podman source.
    /// Only jobs still doing owned work are discoverable. Existing receivers
    /// get their result even after the job leaves the registry.
    pub(crate) fn podman_job(
        &self,
        name: &str,
        place: crate::store::HostId,
    ) -> Option<watch::Receiver<PodmanProgress>> {
        self.registry()
            .podman_jobs
            .get(&(name.to_owned(), place))
            .map(|job| job.progress.clone())
    }
}

/// Holds off new jobs at every place until the catalog row is deleted
/// or cleanup fails. See [`RecipeBuilds::begin_delete`].
pub(crate) struct DeleteGuard {
    builds: Arc<RecipeBuilds>,
    name: String,
    forget_missing_captures: bool,
    forget_unconfirmed: Vec<farhelm_proto::tensorlake::RecordedEntry>,
    blocked: bool,
}

impl DeleteGuard {
    /// Apply the recipe Delete request's explicit consent to settle an
    /// unanswered capture if its image is still absent. All other callers
    /// retain ordinary cleanup, including builds retiring incomplete work.
    pub(crate) fn with_missing_capture_consent(mut self, confirmed: bool) -> Self {
        self.forget_missing_captures = confirmed;
        self
    }

    /// Apply the user's choice to forget these entries if the deletion again
    /// cannot confirm them. They are what the question named, and the consent
    /// covers nothing else (R-MSEN9).
    pub(crate) fn with_forget_consent(
        mut self,
        entries: Vec<farhelm_proto::tensorlake::RecordedEntry>,
    ) -> Self {
        self.forget_unconfirmed = entries;
        self
    }

    /// Preserve the answer across a second question. An ordinary failure
    /// ends the attempt, so include every unresolved provider in its report
    /// even if the user had already agreed to forget those records.
    pub(crate) fn block_removal(&mut self, awaiting_answer: bool) {
        self.blocked = true;
        if !awaiting_answer {
            self.forget_unconfirmed.clear();
        }
    }

    /// Only the final provider may act on consent, once every other one is done.
    pub(crate) fn may_finish(&self) -> bool {
        !self.blocked
    }

    /// The entries the user agreed to forget, empty without a question.
    pub(crate) fn may_forget(&self) -> &[farhelm_proto::tensorlake::RecordedEntry] {
        &self.forget_unconfirmed
    }

    /// Consent applies only to a positively observed absent capture tag.
    pub(crate) fn may_forget_missing_captures(&self) -> bool {
        self.forget_missing_captures
    }

    /// A guard from another registry or recipe grants no cleanup authority.
    pub(crate) fn check(&self, builds: &RecipeBuilds, name: &str) -> anyhow::Result<()> {
        anyhow::ensure!(
            std::ptr::eq(self.builds.as_ref(), builds) && self.name == name,
            "recipe cleanup requires this recipe's shared deletion admission"
        );
        Ok(())
    }
}

impl Drop for DeleteGuard {
    fn drop(&mut self) {
        self.builds.registry().deleting.remove(&self.name);
    }
}

/// Every recipe admission held closed for a configuration import; see
/// [`RecipeBuilds::admit_config_import`]. Dropping it reopens them, whether
/// the import committed, was refused or panicked.
pub(crate) struct ConfigImportAdmission {
    builds: Arc<RecipeBuilds>,
}

impl ConfigImportAdmission {
    /// Forget what this registry still holds from before an import. Call it
    /// once the import has committed, and only then.
    ///
    /// Place-check failures kept only in memory are keyed by recipe name and
    /// host ID; after an import both name another installation's recipes and
    /// hosts, so a kept failure would show against an imported recipe that
    /// never ran there (R-88QNM). Advancing the import generation does the
    /// same for work that began before the commit and has not registered yet,
    /// down to an Add sandbox offer still waiting for its answer: it is
    /// refused when it registers ([`Registry::ensure_not_imported`]).
    pub(crate) fn clear_unrecorded_failures(&self) {
        let mut registry = self.builds.registry();
        registry.podman_failures.clear();
        registry.import_generation += 1;
    }
}

impl Drop for ConfigImportAdmission {
    fn drop(&mut self) {
        self.builds.registry().importing = false;
    }
}

/// Run `start` with a whole configuration import between its entry and its
/// first store read, and return what `start` answers.
///
/// This is the interleaving a barrier held only for the import's duration
/// cannot see: admission is open when `start` begins and open again when it
/// registers its job. Holding the store's connection keeps `start` in its
/// first read while the import takes and releases the registry, so the order
/// does not depend on timing. `committed` false is a refused import, which
/// takes the barrier and replaces nothing.
#[cfg(test)]
pub(crate) async fn with_import_during<T>(
    builds: &Arc<RecipeBuilds>,
    committed: bool,
    start: impl Future<Output = T>,
) -> T {
    let mut start = std::pin::pin!(start);
    {
        let db = builds.store.conn();
        let _reads_wait = db.lock();
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        assert!(
            start.as_mut().poll(&mut cx).is_pending(),
            "premise: the start waits for its first store read"
        );
        let import = builds
            .admit_config_import()
            .expect("premise: nothing is registered yet, so the import is admitted");
        if committed {
            import.clear_unrecorded_failures();
        }
    }
    start.await
}

/// A cache miss must never authorize a billed build for a session. A cache
/// hit must still disclose conditional preparation. Both observations use
/// the same allocation, even when the source is smaller. At a container
/// host the same recipe instead permits an unbilled build with no size.
/// A replacement source can grow up to the offered disk for either owner.
#[cfg(test)]
#[farhelm_testtrace::test]
async fn creation_proposals_separate_permission_from_freshness() {
    use super::recipes::{PreparedInstallFacts, Recipe};
    use super::{CreationPolicy, EnvironmentPlace};
    use crate::tensorlake::{Tensorlake, build::BuiltSnapshot};
    use farhelm_proto::Place;
    use farhelm_proto::environment::CreationOwnership::{Session, Standalone};
    use farhelm_proto::recipes::RecipeSize;

    let dir = tempfile::tempdir().unwrap();
    let store = HelmStore::open(&dir.path().join("helm.db")).await.unwrap();
    let provider = Tensorlake::detached(store);
    let builds = provider.builds();
    let recipe = Recipe {
        label: None,
        size: Some(RecipeSize {
            cpus: 2,
            memory_gb: 4,
            disk_gb: 40,
        }),
        base: Default::default(),
        packages: vec![],
        claude: None,
        codex: None,
        github_token_credential: None,
        tunnels: vec![],
    };
    let mut account = EnvironmentPlace {
        place: Place::TensorlakeAccount,
        reason: None,
        duplicate_identity: None,
        creation: CreationPolicy {
            skip_authorized: true,
            ..Default::default()
        },
    };
    let project = |state: &RecipeState, current: &EnvironmentPlace| {
        builds.creation_view("dev", &recipe, state, current.place, Some(current))
    };
    let mut state = RecipeState::default();
    let cold = project(&state, &account);
    let session = cold.proposal(Session).unwrap();
    let add = cold.proposal(Standalone).unwrap();
    assert!(session.needs_build && session.needs_prepare && session.scope.billed);
    assert!(!session.scope.allow_build && session.unavailable_reason.is_some());
    assert!(add.scope.allow_build && add.needs_build && add.unavailable_reason.is_none());
    assert!(add.skip_authorized && session.skip_authorized);

    let container = project(
        &state,
        &EnvironmentPlace {
            place: Place::PodmanHost(5),
            reason: None,
            duplicate_identity: None,
            creation: Default::default(),
        },
    );
    assert!(container.proposal(Standalone).is_none());
    let unbilled = container.proposal(Session).unwrap();
    assert!(unbilled.needs_build && unbilled.scope.allow_build);
    assert!(!unbilled.scope.billed && unbilled.scope.size.is_none());

    state.snapshot = Some(BuiltSnapshot {
        id: "source".into(),
        built_at: now_secs(),
        disk_gb: 20,
        ..Default::default()
    });
    state.prepared = Some(PreparedSnapshot {
        id: "prepared".into(),
        source_snapshot: "source".into(),
        prepared_at: now_secs(),
        farhelm_version: builds.helm_version.clone(),
        disk_gb: 20,
        facts: PreparedInstallFacts {
            home: "/home".into(),
            farhelm_path: "/bin/farhelm".into(),
            state_dir: "/state".into(),
            farhelm_version: builds.helm_version.clone(),
        },
    });
    account.creation.skip_authorized = false;
    let fresh = project(&state, &account);
    let launch = fresh.proposal(Session).unwrap();
    assert!(launch.unavailable_reason.is_none());
    assert!(!launch.skip_authorized && !launch.needs_build && !launch.needs_prepare);
    assert!(launch.scope.allow_prepare);
    assert_eq!(launch.scope.size, recipe.size);
    assert_eq!(launch.scope, session.scope);
    assert_eq!(fresh.proposal(Standalone).unwrap().scope, add.scope);

    state.prepared.as_mut().unwrap().prepared_at -= 86_401;
    let stale = project(&state, &account);
    let renewal = stale.proposal(Session).unwrap();
    assert!(renewal.needs_prepare && !renewal.needs_build);
    assert_eq!(renewal.scope, launch.scope);

    // A replacement can grow within the offered disk. Both kinds of
    // creation need the same remedy once it exceeds that limit.
    state.snapshot.as_mut().unwrap().disk_gb = 40;
    let exact = project(&state, &account);
    state.snapshot.as_mut().unwrap().disk_gb = 41;
    let oversized = project(&state, &account);
    for owner in [Session, Standalone] {
        assert!(exact.proposal(owner).unwrap().unavailable_reason.is_none());
        assert_eq!(
            oversized
                .proposal(owner)
                .unwrap()
                .unavailable_reason
                .as_deref(),
            Some(
                "This recipe's snapshot needs at least 41 GB of disk. Increase the recipe's disk size or rebuild the snapshot."
            )
        );
    }
}

/// A cleanup task can be cancelled at any await. Once the store has
/// issued a guard, losing it must leave the same refusal as a lost reply.
/// A later rejected request cannot prove what the earlier one did.
#[cfg(test)]
#[farhelm_testtrace::test]
fn snapshot_claims_remember_unconfirmed_deletions() {
    let claims = SnapshotDeletionClaims::default();
    let id = "snap";
    let status = |code| TensorlakeError::from_status(code, String::new());
    for error in [status(401), status(422)] {
        claims.claim(id.into()).settle(&Err(error));
        assert_eq!(claims.refusal(id), None);
    }
    for (i, error) in [
        None,
        Some(status(409)),
        Some(status(500)),
        Some(TensorlakeError::Transport("lost".into())),
        Some(TensorlakeError::Decode),
    ]
    .into_iter()
    .enumerate()
    {
        let id = i.to_string();
        let guard = claims.claim(id.clone());
        assert!(claims.refusal(&id).unwrap().contains("is deleting"));
        match error {
            Some(error) => guard.settle(&Err(error)),
            None => drop(guard),
        }
        let uncertain = claims.refusal(&id).unwrap();
        assert!(uncertain.contains("couldn't confirm"));
        for code in [403, 400] {
            claims.claim(id.clone()).settle(&Err(status(code)));
            assert_eq!(claims.refusal(&id), Some(uncertain));
        }
    }
}

/// An answer to one request must leave the others active. Once the last
/// one settles, a confirmed deletion wins in either order, even if the
/// other request disappeared without an answer.
#[cfg(test)]
#[farhelm_testtrace::test]
fn overlapping_snapshot_claims_keep_the_strongest_evidence() {
    let claims = SnapshotDeletionClaims::default();
    let first = claims.claim("gone".into());
    let second = claims.claim("gone".into());
    first.settle(&Ok(()));
    assert!(claims.refusal("gone").unwrap().contains("is deleting"));
    drop(second);

    let first = claims.claim("missing".into());
    let second = claims.claim("missing".into());
    drop(first);
    assert!(claims.refusal("missing").unwrap().contains("is deleting"));
    second.settle(&Err(TensorlakeError::from_status(404, String::new())));
    for id in ["gone", "missing"] {
        assert!(claims.refusal(id).unwrap().contains("deleted"));
    }
}

/// Only the oldest settled claims may be forgotten. A retry moves a
/// formerly settled ID out of that queue, and takes a fresh slot when
/// the last attempt ends.
#[cfg(test)]
#[farhelm_testtrace::test]
fn snapshot_claim_limit_never_evicts_active_deletions() {
    let claims = SnapshotDeletionClaims::default();
    drop(claims.claim("retry".into()));
    let retry = claims.claim("retry".into());
    let active = claims.claim("active".into());
    for i in 0..4096 {
        claims.claim(i.to_string()).settle(&Ok(()));
    }
    assert!(claims.refusal("0").is_some());
    drop(claims.claim("new".into()));
    assert_eq!(claims.refusal("0"), None);
    assert!(claims.refusal("1").is_some());
    for id in ["retry", "active"] {
        assert!(claims.refusal(id).unwrap().contains("is deleting"));
    }
    retry.settle(&Err(TensorlakeError::from_status(401, String::new())));
    assert_eq!(claims.refusal("1"), None);
    assert!(
        claims
            .refusal("retry")
            .unwrap()
            .contains("couldn't confirm")
    );
    drop(active);
    assert_eq!(claims.refusal("2"), None);
    assert!(claims.refusal("3").is_some());
}
