//! One registry per helm admits work for both providers. A recipe can have
//! independent snapshot jobs and a job at each container host. Delete closes
//! admission across all of them before either provider looks for work to cancel.
//! A configuration import closes it for the whole catalog.
//!
//! The registry mutex protects admission and the live progress channels. It
//! never spans provider I/O. Separate async locks protect each source through
//! a clone's first Running observation, so publication cannot retire it early.
//! Publish progress before waking the helm's UI channel.

use super::recipes::{RecipeState, now_secs};
use crate::{
    feed::FleetEvents,
    store::HelmStore,
    tensorlake::{
        build::{ActiveBuild, ActivePreparation, SnapshotBuilder},
        prepared::PreparedSnapshot,
    },
};
use farhelm_proto::recipes::{BuildView, PrepareView, PreparedSnapshotView, SnapshotView};
use std::{
    collections::{HashMap, HashSet},
    future::Future,
    sync::{Arc, Mutex},
};
use tokio::sync::watch;

/// Both providers retain unanswered creates for this long before accepting
/// a missing name as proof of absence. Tensorlake's create can wait ten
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
    /// about to replace, and none can start against a definition it is about
    /// to discard.
    importing: bool,
}

impl Registry {
    /// A snapshot job must check both barriers under the same lock it uses
    /// to install its handle. Only the admission guards can lift them.
    pub(crate) fn is_deleting(&self, name: &str) -> bool {
        self.deleting.contains(name)
    }

    /// An import excludes jobs across the entire catalog.
    pub(crate) fn is_importing(&self) -> bool {
        self.importing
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

/// What a refusal because of a configuration import says, wherever a build,
/// preparation, place job or Delete meets one. The import holds its barrier
/// only for its own transaction, so trying again shortly is the right advice.
pub(crate) const CONFIG_IMPORT_IN_PROGRESS: &str =
    "a configuration import is replacing this Farhelm's configuration; try again when it finishes";

/// Admission can fail before any provider has seen the request.
#[derive(Debug)]
pub(crate) enum DeleteAdmissionRefusal {
    /// Another delete of the same recipe is running.
    Deleting,
    /// A configuration import is replacing the recipe catalog right now.
    ConfigImport,
}

/// All providers, the catalog routes and configuration import share this
/// instance. The snapshot engine carries the account's private I/O handles.
pub(crate) struct RecipeBuilds {
    pub(crate) store: HelmStore,
    pub(crate) helm_version: String,
    pub(crate) snapshots: SnapshotBuilder,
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
            registry: Mutex::new(Registry::default()),
        }
    }

    /// Release before waiting on a job or notifying a feed observer. Both
    /// can need this lock to publish or inspect the job's outcome.
    pub(crate) fn registry(&self) -> std::sync::MutexGuard<'_, Registry> {
        self.registry.lock().expect("build registry poisoned")
    }

    /// The build fields of a recipe's view: its snapshot, the live build or
    /// how the last one ended, and whether something awaits deletion.
    pub(crate) fn view(
        &self,
        name: &str,
        state: &RecipeState,
    ) -> (Option<SnapshotView>, BuildView, bool) {
        let live = self
            .registry()
            .active
            .get(name)
            .map(|active| *active.progress.borrow());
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
        let preparing = self.registry().preparing.contains_key(name);
        let cleanup_pending = (live.is_none()
            && (state.builder_sandbox_id.is_some() || state.pending_create_at.is_some()))
            || (!preparing
                && (state.preparer_sandbox_id.is_some()
                    || state.prepare_pending_create_at.is_some()))
            || (live.is_none() && !preparing && !state.retired_snapshots.is_empty());
        let snapshot = state.snapshot.as_ref().map(|snapshot| SnapshotView {
            id: snapshot.id.clone(),
            built_at: snapshot.built_at,
            base: snapshot.base.clone(),
            disk_gb: snapshot.disk_gb,
            packages: snapshot.packages.clone(),
            claude_version: snapshot.claude_version.clone(),
            codex_version: snapshot.codex_version.clone(),
        });
        (snapshot, build, cleanup_pending)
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
    pub(crate) fn begin_delete(
        self: &Arc<Self>,
        name: &str,
        events: &FleetEvents,
    ) -> Result<DeleteGuard, DeleteAdmissionRefusal> {
        let mut registry = self.registry();
        if registry.importing {
            return Err(DeleteAdmissionRefusal::ConfigImport);
        }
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
            self.store.tensorlake_recipe_row(name).await?.is_some(),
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
        let (_, state) = self
            .store
            .tensorlake_recipe_row(name)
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

    /// Project preparation independently of explicit build progress. An old record
    /// remains visible during renewal and after failure, with its real freshness.
    pub(crate) fn preparation_view(
        &self,
        name: &str,
        state: &RecipeState,
    ) -> (Option<PreparedSnapshotView>, PrepareView) {
        let live = self
            .registry()
            .preparing
            .get(name)
            .map(|active| *active.progress.borrow());
        let preparation = match (live, state.prepare_started_at, &state.last_prepare_failure) {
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
        let source = state.snapshot.as_ref().map(|snapshot| snapshot.id.as_str());
        (
            state
                .prepared
                .as_ref()
                .map(|snapshot| snapshot.view(now_secs(), &self.helm_version, source)),
            preparation,
        )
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

    /// Settings reads shared durable state and this registry synchronously.
    /// The Place match and recipe-state layout are exhaustive provider homes;
    /// image existence belongs to actual reuse, never a list's probe fan-out.
    /// The cached place check qualifies the fallback wording while a container
    /// host cannot launch, even if its image records are still fresh.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub(crate) fn place_view(
        &self,
        name: &str,
        state: &RecipeState,
        place: farhelm_proto::Place,
        unavailable_reason: Option<String>,
    ) -> farhelm_proto::recipes::RecipePlaceView {
        let (built_at, prepared_at, stale, present, building, step, failure, cleanup_pending) =
            match place {
                farhelm_proto::Place::TensorlakeAccount => {
                    let (building, step) = {
                        let registry = self.registry();
                        let step = registry
                            .active
                            .get(name)
                            .map(|job| job.progress.borrow().step.label().to_owned())
                            .or_else(|| {
                                registry
                                    .preparing
                                    .get(name)
                                    .map(|job| job.progress.borrow().step.label().to_owned())
                            });
                        (
                            registry.active.contains_key(name)
                                || registry.preparing.contains_key(name),
                            step,
                        )
                    };
                    let stale = state.prepared.as_ref().and_then(|prepared| {
                        prepared.stale_reason(
                            now_secs(),
                            &self.helm_version,
                            state.snapshot.as_ref().map(|image| image.id.as_str()),
                        )
                    });
                    let failure = state
                        .last_prepare_failure
                        .as_ref()
                        .map(|failure| failure.message.clone())
                        .or_else(|| {
                            state
                                .last_failure
                                .as_ref()
                                .map(|failure| failure.message.clone())
                        });
                    (
                        state.snapshot.as_ref().map(|image| image.built_at),
                        state.prepared.as_ref().map(|image| image.prepared_at),
                        stale,
                        state.prepared.is_some(),
                        building,
                        step,
                        failure,
                        self.view(name, state).2,
                    )
                }
                farhelm_proto::Place::PodmanHost(host) => {
                    let current = state.podman.get(&host);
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
                    // A failure with no entry to keep it in comes from the
                    // registry; it never had an image to fall back on.
                    let failure = current
                        .and_then(|state| {
                            state.last_failure.as_ref().map(|reason| {
                                if unavailable_reason.is_none()
                                    && state.last_failure_from_rebuild
                                    && state.image.is_some()
                                    && state.prepared.is_some()
                                    && stale.is_none()
                                {
                                    format!(
                                        "Rebuild failed: {reason}. New sessions use the previous image."
                                    )
                                } else {
                                    reason.clone()
                                }
                            })
                        })
                        .or_else(|| self.unrecorded_podman_failure(name, host));
                    (
                        current.and_then(|state| state.image.as_ref().map(|image| image.built_at)),
                        current.and_then(|state| {
                            state.prepared.as_ref().map(|image| image.prepared_at)
                        }),
                        stale,
                        current.is_some_and(|state| state.prepared.is_some()),
                        building,
                        step,
                        failure,
                        cleanup_pending,
                    )
                }
            };
        let freshness = stale.map(|reason| {
            match reason {
                farhelm_proto::recipes::PreparedStaleReason::FarhelmUpdated => {
                    "Farhelm updated; preparation runs at next launch"
                }
                farhelm_proto::recipes::PreparedStaleReason::SnapshotRebuilt => {
                    "the software image changed; preparation runs at next launch"
                }
                farhelm_proto::recipes::PreparedStaleReason::Expired => {
                    "preparation is more than 24 hours old; it runs at next launch"
                }
            }
            .to_owned()
        });
        farhelm_proto::recipes::RecipePlaceView {
            recipe: name.to_owned(),
            place,
            ready: built_at.is_some() && present && freshness.is_none(),
            building,
            reason: failure.or(freshness),
            unavailable_reason,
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
    pub(crate) fn start_podman<F, Fut>(
        self: &Arc<Self>,
        name: &str,
        place: crate::store::HostId,
        rebuild: bool,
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
        anyhow::ensure!(!registry.importing, CONFIG_IMPORT_IN_PROGRESS);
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
            self.store.tensorlake_recipe_row(name).await?.is_some(),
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
}

impl DeleteGuard {
    /// Apply the recipe Delete request's explicit consent to settle an
    /// unanswered capture if its image is still absent. All other callers
    /// retain ordinary cleanup, including builds retiring incomplete work.
    pub(crate) fn with_missing_capture_consent(mut self, confirmed: bool) -> Self {
        self.forget_missing_captures = confirmed;
        self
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
    /// Forget every place-check failure kept only in memory, once an import
    /// has committed. Those failures are keyed by recipe name and host ID;
    /// after an import both name another installation's recipes and hosts,
    /// so a kept failure would show against an imported recipe that never
    /// ran there (R-88QNM).
    pub(crate) fn clear_unrecorded_failures(&self) {
        self.builds.registry().podman_failures.clear();
    }
}

impl Drop for ConfigImportAdmission {
    fn drop(&mut self) {
        self.builds.registry().importing = false;
    }
}
