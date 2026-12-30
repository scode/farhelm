//! Preparation proofs use the build model's actual resource graph and barriers.
//! A fake installer establishes orchestration contracts; real cloned supervisors
//! are still required to prove boot and identity isolation.

use super::*;
use crate::tensorlake::prepared::{PreparedInstallFacts, PreparedSnapshot, SnapshotPreparer};
use farhelm_proto::tensorlake::recipes::PreparedStaleReason;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// A bounded installer stand-in whose held call proves the preparation phase.
/// Refusing copied state returns before the engine can create a checkpoint.
pub(super) struct FakePreparer {
    started: watch::Sender<usize>,
    hold: watch::Sender<bool>,
    calls: AtomicUsize,
    copied_state: AtomicBool,
}

impl FakePreparer {
    /// Start unheld and successful; each test explicitly establishes its failure
    /// or held-install premise before admitting the engine task.
    pub(super) fn new() -> Arc<Self> {
        Arc::new(Self {
            started: watch::channel(0).0,
            hold: watch::channel(false).0,
            calls: AtomicUsize::new(0),
            copied_state: AtomicBool::new(false),
        })
    }

    /// Wait for installation entry, rather than inferring it from elapsed time.
    async fn entered(&self, count: usize) {
        tokio::time::timeout(
            Duration::from_secs(5),
            self.started.subscribe().wait_for(|n| *n >= count),
        )
        .await
        .unwrap()
        .unwrap();
    }
}

#[async_trait]
impl SnapshotPreparer for FakePreparer {
    async fn prepare(
        &self,
        _: &str,
        _: &TensorlakeSshAccess,
    ) -> anyhow::Result<PreparedInstallFacts> {
        let count = self.calls.fetch_add(1, Ordering::SeqCst) + 1;
        self.started.send_replace(count);
        self.hold.subscribe().wait_for(|held| !*held).await.unwrap();
        anyhow::ensure!(
            !self.copied_state.load(Ordering::SeqCst),
            "copied supervisor.db refuses preparation"
        );
        Ok(facts())
    }
}

/// Valid absolute coordinates carry no identity and need no process environment.
fn facts() -> PreparedInstallFacts {
    PreparedInstallFacts {
        home: "/home/sandbox".into(),
        farhelm_path: "/home/sandbox/.local/lib/farhelm/farhelm".into(),
        state_dir: "/home/sandbox/.local/share/farhelm".into(),
        farhelm_version: farhelm_proto::BUILD_VERSION.into(),
    }
}

/// A complete persisted checkpoint with controllable age and fixed provenance.
pub(super) fn record(at: i64) -> PreparedSnapshot {
    PreparedSnapshot {
        id: "prepared".into(),
        prepared_at: at,
        farhelm_version: farhelm_proto::BUILD_VERSION.into(),
        source_snapshot: "built".into(),
        disk_gb: 20,
        facts: facts(),
    }
}

/// Exactly 24 hours remains reusable; neither rollback nor unrelated recipe
/// settings can become an extra invalidation trigger.
#[test]
fn freshness_has_exactly_three_reasons_and_a_strict_age_boundary() {
    let p = record(1_000);
    let version = farhelm_proto::BUILD_VERSION;
    assert_eq!(p.stale_reason(87_400, version, Some("built")), None);
    assert_eq!(p.stale_reason(999, version, Some("built")), None);
    assert_eq!(
        p.stale_reason(87_401, version, Some("built")),
        Some(PreparedStaleReason::Expired)
    );
    assert_eq!(
        p.stale_reason(1_000, "new", Some("built")),
        Some(PreparedStaleReason::FarhelmUpdated)
    );
    assert_eq!(
        p.stale_reason(1_000, version, Some("other")),
        Some(PreparedStaleReason::SnapshotRebuilt)
    );
    assert_eq!(
        p.stale_reason(1_000, version, None),
        Some(PreparedStaleReason::SnapshotRebuilt)
    );
    assert_eq!(
        p.stale_reason(i64::MAX, "new", None),
        Some(PreparedStaleReason::FarhelmUpdated)
    );
    assert_eq!(
        p.stale_reason(i64::MAX, version, None),
        Some(PreparedStaleReason::SnapshotRebuilt)
    );
    assert_eq!(
        record(i64::MIN).stale_reason(i64::MAX, version, Some("built")),
        Some(PreparedStaleReason::Expired)
    );
}

/// Keep the real builder premise: preparation must clone the snapshot this
/// engine actually built, not a fabricated filesystem or identity proof.
async fn preparation_fixture() -> (Fixture, Arc<FakePreparer>, StoredRecipe) {
    let mut f = fixture().await;
    f.build().await;
    let preparer = FakePreparer::new();
    f.builds = Arc::new(RecipeBuilds::new(
        f.store.clone(),
        f.api.clone(),
        f.shell.clone(),
        f.builds.snapshots.ssh_keys.clone(),
        BuildTimings::default(),
        preparer.clone(),
        farhelm_proto::BUILD_VERSION.into(),
    ));
    let frozen = f
        .store
        .tensorlake_recipe_row(RECIPE)
        .await
        .unwrap()
        .unwrap()
        .0;
    (f, preparer, frozen)
}

/// An owned waiter lets tests observe a held installer while the registry owns
/// the task; cancelling the waiter must not be the job's lifetime authority.
fn ensure(
    f: &Fixture,
    frozen: &StoredRecipe,
) -> tokio::task::JoinHandle<anyhow::Result<PreparedSnapshot>> {
    let builds = Arc::clone(&f.builds);
    let frozen = frozen.clone();
    let events = Arc::clone(&f.events);
    tokio::spawn(async move {
        builds
            .ensure_prepared_snapshot(RECIPE, &frozen, events, |_| async {})
            .await
    })
}

/// Spec: preparing a built snapshot is refused as a conflict, before any
/// installation starts, when a configuration import commits while the
/// preparation reads the API key and SSH access. An import that was refused
/// does not stop it.
///
/// Why: a preparation bills a sandbox with the key it read, which the import
/// may have cleared, and records its snapshot in whatever recipe has the name.
#[farhelm_testtrace::test(start_paused = true)]
async fn an_import_committed_while_a_preparation_reads_its_inputs_refuses_it() {
    use crate::environment::build::with_import_during;
    let (f, preparer, frozen) = preparation_fixture().await;
    let ops = f.api.ops().len();
    let refused = with_import_during(
        &f.builds,
        true,
        f.builds
            .start_preparation(RECIPE, &frozen, Arc::clone(&f.events)),
    )
    .await
    .map(|_| ())
    .expect_err("the preparation read its key before the import committed");
    assert_eq!(
        crate::error_kind(&refused),
        farhelm_proto::ErrorKind::Conflict,
        "{refused:#}"
    );
    assert!(f.builds.registry().preparing.is_empty());
    assert_eq!(f.api.ops().len(), ops, "nothing reached Tensorlake");

    with_import_during(
        &f.builds,
        false,
        f.builds
            .start_preparation(RECIPE, &frozen, Arc::clone(&f.events)),
    )
    .await
    .expect("a refused import replaced nothing");
    ensure(&f, &frozen).await.unwrap().unwrap();
    assert_eq!(preparer.calls.load(Ordering::SeqCst), 1);
}

/// Concurrent consumers subscribe to one installation; the resulting fresh
/// record is reused without billed API calls or another progress wait.
#[farhelm_testtrace::test(start_paused = true)]
async fn concurrent_consumers_join_and_fresh_reuse_creates_nothing() {
    let (f, preparer, frozen) = preparation_fixture().await;
    preparer.hold.send_replace(true);
    let first = ensure(&f, &frozen);
    preparer.entered(1).await;
    let (joined, mut second_waiter_joined) = watch::channel(false);
    let builds = Arc::clone(&f.builds);
    let definition = frozen.clone();
    let events = Arc::clone(&f.events);
    let second = tokio::spawn(async move {
        builds
            .ensure_prepared_snapshot(RECIPE, &definition, events, move |message| {
                assert!(message.starts_with("Preparing snapshot:"));
                joined.send_replace(true);
                std::future::ready(())
            })
            .await
    });
    // The callback runs only after subscribing to this held preparation.
    // Spawning alone would also pass if the second task ran after completion.
    const SECOND_WAITER_JOIN_BOUND: Duration = Duration::from_secs(5);
    tokio::time::timeout(
        SECOND_WAITER_JOIN_BOUND,
        second_waiter_joined.wait_for(|joined| *joined),
    )
    .await
    .expect("the second waiter must observe live preparation progress")
    .unwrap();
    assert!(
        *preparer.hold.borrow(),
        "the installer is still held at subscription"
    );
    // A source guard is available during installation, so Rebuild and another
    // consumer are not serialized behind the full installation duration.
    let guard = tokio::time::timeout(Duration::from_secs(5), f.builds.lock_snapshot_use(RECIPE))
        .await
        .unwrap()
        .unwrap();
    drop(guard);
    preparer.hold.send_replace(false);
    let a = first.await.unwrap().unwrap();
    assert_eq!(a, second.await.unwrap().unwrap());
    assert_eq!(preparer.calls.load(Ordering::SeqCst), 1);
    let calls = f.api.ops().len();
    let mut edited = tests_support::save();
    edited.size.as_mut().unwrap().cpus = frozen.size.unwrap().cpus + 1;
    edited.packages = vec!["jq".into()];
    f.store
        .update_tensorlake_recipe(RECIPE.into(), edited)
        .await
        .unwrap()
        .unwrap();
    let reused = f
        .builds
        .ensure_prepared_snapshot(RECIPE, &frozen, f.events.clone(), |_| async {
            panic!("a fresh checkpoint has no preparation wait")
        })
        .await
        .unwrap();
    assert_eq!(a, reused);
    assert_eq!(f.api.ops().len(), calls);
    assert!(f.state().await.preparer_sandbox_id.is_none());
    assert_eq!(f.snapshot_ids().len(), 2, "only built and prepared remain");
}

/// A rebuild can replace the disk between admission and preparer creation.
/// Hold publication across admission so both setup and session launch have
/// seen an affordable source, then publish one outside the offer.
#[farhelm_testtrace::test(start_paused = true)]
async fn preparation_checks_the_source_under_exclusion() {
    for session in [false, true] {
        let (f, preparer, frozen) = preparation_fixture().await;
        let limit = frozen.sandbox_size().unwrap().disk_gb;
        assert!(f.state().await.snapshot.unwrap().disk_gb <= limit);
        let publication = f.builds.snapshot_mutex(RECIPE).lock_owned().await;
        let builds = Arc::clone(&f.builds);
        let events = Arc::clone(&f.events);
        let (started, mut observed) = watch::channel(false);
        let waiter = tokio::spawn(async move {
            let progress = move |_: String| {
                started.send_replace(true);
                std::future::ready(())
            };
            if session {
                builds
                    .ensure_prepared_snapshot_from_built(RECIPE, &frozen, events, progress)
                    .await
            } else {
                builds
                    .ensure_prepared_snapshot(RECIPE, &frozen, events, progress)
                    .await
            }
        });
        tokio::time::timeout(
            Duration::from_secs(5),
            observed.wait_for(|started| *started),
        )
        .await
        .expect("the waiter joins preparation before source selection")
        .unwrap();
        f.set_state(move |state| {
            let source = state.snapshot.as_mut().unwrap();
            source.id = "replacement".into();
            source.disk_gb = limit + 1;
        })
        .await;
        let before = f.api.model().sandboxes.len();
        drop(publication);
        let error = waiter.await.unwrap().unwrap_err();
        assert!(error.to_string().contains("above the"), "{error:#}");
        assert_eq!(f.api.model().sandboxes.len(), before, "no billed preparer");
        assert_eq!(preparer.calls.load(Ordering::SeqCst), 0);
        assert!(f.state().await.prepare_pending_create_at.is_none());
    }
}

/// A later host disk increase cannot inflate the shared preparation source.
/// Publication retains the new snapshot before deleting the old checkpoint.
#[farhelm_testtrace::test(start_paused = true)]
async fn preparation_uses_source_disk_and_replacement_retains_current_snapshots() {
    let (f, preparer, mut frozen) = preparation_fixture().await;
    let source = f.state().await.snapshot.unwrap();
    let size = frozen.size.as_mut().unwrap();
    size.disk_gb = source.disk_gb + 20;
    size.cpus = 4;
    size.memory_gb = 8;
    let old = ensure(&f, &frozen).await.unwrap().unwrap();
    *f.api.verify_retirement.lock().unwrap() = Some(Retirement {
        store: f.store.clone(),
        retired: old.id.clone(),
        replacement: |state| state.prepared.as_ref().map(|prepared| prepared.id.as_str()),
    });
    f.set_state(|state| state.prepared.as_mut().unwrap().prepared_at = 0)
        .await;
    let new = ensure(&f, &frozen).await.unwrap().unwrap();
    assert_ne!(old.id, new.id);
    assert_eq!(preparer.calls.load(Ordering::SeqCst), 2);
    {
        let model = f.api.model();
        let sandboxes: Vec<_> = model
            .sandboxes
            .iter()
            .filter(|s| {
                s.name
                    .as_deref()
                    .is_some_and(|n| n.starts_with(PREPARER_PREFIX))
            })
            .collect();
        assert_eq!(sandboxes.len(), 2);
        for sandbox in sandboxes {
            assert_eq!(sandbox.resources.disk_mb, u64::from(source.disk_gb) * 1024);
            assert_eq!(sandbox.resources.cpus, 4.0);
            assert_eq!(sandbox.resources.memory_mb, 8192);
            assert_eq!(sandbox.snapshot_id.as_deref(), Some(source.id.as_str()));
            assert_eq!(sandbox.timeout_secs, 900);
            assert!(!sandbox.auto_resume);
        }
    }
    assert!(!f.snapshot_ids().contains(&old.id));
    assert!(f.snapshot_ids().contains(&new.id));
    assert!(f.snapshot_ids().contains(&source.id));
    assert!(f.state().await.retired_snapshots.is_empty());
}

/// A user snapshot of a running preparer can be a recipe's only base.
/// Both a successful install and one that fails before checkpointing must
/// leave that snapshot alone and retire the preparer.
#[farhelm_testtrace::test(start_paused = true)]
async fn preparer_cleanup_keeps_a_base_on_success_and_failure() {
    for fails in [false, true] {
        let (f, preparer, frozen) = preparation_fixture().await;
        preparer.hold.send_replace(true);
        preparer.copied_state.store(fails, Ordering::SeqCst);
        let waiter = ensure(&f, &frozen);
        preparer.entered(1).await;
        let id = f.state().await.preparer_sandbox_id.unwrap();
        let base = f.save_machine_snapshot_as_base(&id).await;
        preparer.hold.send_replace(false);
        let result = waiter.await.unwrap();
        assert_eq!(result.is_err(), fails, "{result:?}");
        let state = f.state().await;
        assert_eq!(state.prepared.is_some(), !fails);
        assert_eq!(
            state.last_prepare_failure.map(|failure| failure.step),
            fails.then_some(PrepareStep::Installing)
        );
        assert!(state.preparer_sandbox_id.is_none());
        assert_eq!(
            f.api.model().get(&id).unwrap().status,
            SandboxStatus::Terminated
        );
        assert!(f.snapshot_ids().contains(&base));
    }
}

/// A copied-state refusal must prevent checkpoint creation, retain the prior
/// stale metadata, and expose a lazy retry rather than returning that old record.
#[farhelm_testtrace::test(start_paused = true)]
async fn copied_state_failure_prevents_checkpoint_and_keeps_previous_record() {
    let (f, preparer, frozen) = preparation_fixture().await;
    let old = ensure(&f, &frozen).await.unwrap().unwrap();
    f.set_state(|state| state.prepared.as_mut().unwrap().prepared_at = 0)
        .await;
    let before = f
        .api
        .ops()
        .iter()
        .filter(|op| op.starts_with("create_snapshot "))
        .count();
    preparer.copied_state.store(true, Ordering::SeqCst);
    let error = ensure(&f, &frozen).await.unwrap().unwrap_err();
    assert!(error.to_string().contains("supervisor.db"));
    assert_eq!(
        f.api
            .ops()
            .iter()
            .filter(|op| op.starts_with("create_snapshot "))
            .count(),
        before
    );
    let state = f.state().await;
    assert_eq!(state.prepared.as_ref().unwrap().id, old.id);
    assert_eq!(
        state.last_prepare_failure.unwrap().step,
        PrepareStep::Installing
    );
    assert!(
        f.builds
            .fresh_prepared_snapshot(RECIPE)
            .await
            .unwrap()
            .is_none()
    );
    assert!(state.preparer_sandbox_id.is_none());
}

/// Rebuild must remain a real build during preparation. A checkpoint produced
/// from the superseded source is recorded then renewed before the waiter returns.
#[farhelm_testtrace::test(start_paused = true)]
async fn rebuilding_during_installation_rechecks_the_prepared_source() {
    let (f, preparer, frozen) = preparation_fixture().await;
    preparer.hold.send_replace(true);
    let pending = ensure(&f, &frozen);
    preparer.entered(1).await;
    let old_source = f.state().await.snapshot.unwrap().id;
    f.build().await;
    let new_source = f.state().await.snapshot.unwrap().id;
    assert_ne!(old_source, new_source, "Rebuild did actual build work");
    preparer.hold.send_replace(false);
    let result = pending.await.unwrap().unwrap();
    assert_eq!(result.source_snapshot, new_source);
    assert_eq!(preparer.calls.load(Ordering::SeqCst), 2);
}

/// An older waiter can resume after another waiter started renewal. Hold that
/// exact observation gap: the old attempt's closed watch must lead into joining
/// the new attempt, not interpreting its durable start as an interruption.
#[farhelm_testtrace::test(start_paused = true)]
async fn an_older_waiter_joins_renewal_already_started_by_another_waiter() {
    let (f, preparer, frozen) = preparation_fixture().await;
    preparer.hold.send_replace(true);
    let builds = Arc::clone(&f.builds);
    let definition = frozen.clone();
    let events = Arc::clone(&f.events);
    let installer = Arc::clone(&preparer);
    let first = tokio::spawn(async move {
        builds
            .ensure_prepared_snapshot(RECIPE, &definition, events, move |message| {
                // A has finished installing; hold B before the first waiter can
                // launch it, so the second waiter must observe B's live marker.
                if message.contains("finishing up") {
                    installer.hold.send_replace(true);
                }
                std::future::ready(())
            })
            .await
    });
    preparer.entered(1).await;
    let (release, release_rx) = watch::channel(false);
    let (callbacks, mut observed) = watch::channel(0usize);
    let builds = Arc::clone(&f.builds);
    let definition = frozen.clone();
    let events = Arc::clone(&f.events);
    let second = tokio::spawn(async move {
        let mut first_callback = true;
        builds
            .ensure_prepared_snapshot(RECIPE, &definition, events, move |_| {
                callbacks.send_modify(|count| *count += 1);
                let hold = std::mem::take(&mut first_callback);
                let mut release = release_rx.clone();
                async move {
                    if hold {
                        release.wait_for(|released| *released).await.unwrap();
                    }
                }
            })
            .await
    });
    tokio::time::timeout(
        Duration::from_secs(5),
        observed.wait_for(|count| *count >= 1),
    )
    .await
    .unwrap()
    .unwrap();
    f.build().await;
    let current_source = f.state().await.snapshot.unwrap().id;
    preparer.hold.send_replace(false);
    preparer.entered(2).await;
    assert!(
        f.state().await.prepare_started_at.is_some(),
        "renewal B is running"
    );
    release.send_replace(true);
    // Initial A progress, A's final progress, then live B progress. The old
    // false-interruption path exits before that third callback can happen.
    tokio::time::timeout(
        Duration::from_secs(5),
        observed.wait_for(|count| *count >= 3),
    )
    .await
    .unwrap()
    .unwrap();
    preparer.hold.send_replace(false);
    let first = first.await.unwrap().unwrap();
    let second = second.await.unwrap().unwrap();
    assert_eq!(first.id, second.id);
    assert_eq!(first.source_snapshot, current_source);
    assert_eq!(preparer.calls.load(Ordering::SeqCst), 2);
}

/// With no outstanding create, a name collision is the user's to resolve.
/// Give them the exact name to look up and leave its occupant alone.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_preparation_name_clash_names_the_blocking_sandbox() {
    let (f, _, frozen) = preparation_fixture().await;
    let tag = helm_tag(&f.store.registry_namespace().await.unwrap());
    let name = preparer_name(&tag, RECIPE);
    seed_sandbox(&mut f.api.model(), "unrelated", &name, "running");
    assert_eq!(f.api.model().get(&name).unwrap().id, "unrelated");
    let creates = f.api.count("create_sandbox");
    let error = ensure(&f, &frozen).await.unwrap().unwrap_err();
    assert!(
        error.to_string().ends_with(&format!(
            "a sandbox named {name} still occupies the recipe's preparation name. \
             Wait for it to finish or remove it in Tensorlake, then retry"
        )),
        "{error}"
    );
    assert_eq!(f.api.count("create_sandbox"), creates);
    assert!(f.api.model().is_running("unrelated"));
}

/// A start marker never grants ownership of an unrelated same-name sandbox.
/// Only a persisted outstanding request permits recovery and termination.
#[farhelm_testtrace::test(start_paused = true)]
async fn interrupted_preparation_requires_pending_create_for_name_recovery() {
    let (f, _, _) = preparation_fixture().await;
    let tag = helm_tag(&f.store.registry_namespace().await.unwrap());
    let name = preparer_name(&tag, RECIPE);
    seed_sandbox(&mut f.api.model(), "unrelated", &name, "running");
    f.set_state(|state| state.prepare_started_at = Some(1))
        .await;
    let key = ApiKey::new("test-key".into());
    f.builds
        .reconcile(MachineRole::Preparation, RECIPE, &key, &name, None)
        .await
        .unwrap();
    assert!(
        !f.api
            .ops()
            .iter()
            .any(|op| op == "terminate_sandbox unrelated")
    );
    f.set_state(|state| state.prepare_pending_create_at = Some(now_secs()))
        .await;
    f.builds
        .reconcile(MachineRole::Preparation, RECIPE, &key, &name, None)
        .await
        .unwrap();
    assert!(
        f.api
            .ops()
            .iter()
            .any(|op| op == "terminate_sandbox unrelated")
    );
    assert!(f.state().await.prepare_pending_create_at.is_none());
    assert!(f.state().await.preparer_sandbox_id.is_none());
}

/// Delete cancels installation outside source exclusion and then clears both
/// resource roles; no prepared or built checkpoint can keep billing unrecorded.
#[farhelm_testtrace::test(start_paused = true)]
async fn recipe_deletion_cancels_preparation_and_cleans_both_roles() {
    let (f, preparer, frozen) = preparation_fixture().await;
    let old = ensure(&f, &frozen).await.unwrap().unwrap();
    f.set_state(|state| state.prepared.as_mut().unwrap().prepared_at = 0)
        .await;
    preparer.hold.send_replace(true);
    let waiting = ensure(&f, &frozen);
    preparer.entered(2).await;
    f.shell.hold.send_replace(true);
    f.start().await;
    f.shell.started(6).await;
    let guard = f.builds.clean_for_delete(RECIPE).await.unwrap();
    assert!(!f.state().await.needs_cleanup());
    assert!(!f.snapshot_ids().contains(&old.id));
    assert!(f.snapshot_ids().is_empty());
    assert!(f.builds.lock_snapshot_use(RECIPE).await.is_err());
    assert!(waiting.await.unwrap().is_err());
    drop(guard);
}

/// Cancellation cannot drop create while Tensorlake has already committed the
/// resource. The pending marker remains until its ID is durably recorded, and
/// until then the recipe's deletion waits and calls nothing. With only the
/// marker it would have to look the sandbox up by name, and could do that
/// before the sandbox exists.
///
/// Two things hold the deletion back, the wait for the preparation task and
/// the recipe's source lock, and this test sees only both of them together.
#[farhelm_testtrace::test(start_paused = true)]
async fn delete_waits_for_preparer_create_and_durable_record() {
    let (f, preparer, frozen) = preparation_fixture().await;
    f.api.create_committed.send_replace(false);
    f.api.hold_create.send_replace(true);
    let waiting = ensure(&f, &frozen);
    f.api
        .create_committed
        .subscribe()
        .wait_for(|created| *created)
        .await
        .unwrap();
    let state = f.state().await;
    assert!(state.prepare_pending_create_at.is_some());
    assert!(state.preparer_sandbox_id.is_none());
    let mut cancellation = f
        .builds
        .registry()
        .preparing
        .get(RECIPE)
        .unwrap()
        .cancel
        .subscribe();
    let before = f.api.ops();
    let builds = Arc::clone(&f.builds);
    let mut deletion = tokio::spawn(async move { builds.clean_for_delete(RECIPE).await.map(drop) });
    tokio::time::timeout(
        Duration::from_secs(5),
        cancellation.wait_for(|cancelled| *cancelled),
    )
    .await
    .unwrap()
    .unwrap();
    // The paused clock moves only once nothing else can run, so this expires
    // when the deletion has gone as far as it can.
    tokio::time::timeout(Duration::from_secs(5), &mut deletion)
        .await
        .expect_err("the deletion waits for the held create");
    assert_eq!(f.api.ops(), before, "the deletion must not act yet");
    let waiting_state = f.state().await;
    assert_eq!(
        waiting_state.prepare_pending_create_at,
        state.prepare_pending_create_at
    );
    assert!(waiting_state.preparer_sandbox_id.is_none());
    f.api.hold_create.send_replace(false);
    deletion.await.unwrap().unwrap();
    assert!(waiting.await.unwrap().is_err());
    assert_eq!(preparer.calls.load(Ordering::SeqCst), 0);
    assert!(!f.state().await.needs_cleanup());
    assert!(
        f.api
            .model()
            .sandboxes
            .iter()
            .all(|sandbox| sandbox.status == "terminated")
    );
}

/// A current prepared snapshot is protected even when its source is a builder
/// being swept, and cannot be selected as another recipe's removable base.
#[farhelm_testtrace::test(start_paused = true)]
async fn prepared_snapshot_is_protected_by_sweeps_and_owned_base_refusal() {
    let (f, _, _) = preparation_fixture().await;
    let builder = f.builder_ids()[0].clone();
    let id = f.api.model().plant_snapshot(&builder);
    let mut prepared = record(now_secs());
    prepared.id = id.clone();
    f.set_state(move |state| state.prepared = Some(prepared))
        .await;
    let key = ApiKey::new("test-key".into());
    f.builds
        .sweep_owned_sandbox(RECIPE, &key, &builder, None)
        .await
        .unwrap();
    assert!(f.snapshot_ids().contains(&id));
    let mut save = tests_support::save();
    save.base = RecipeBase::TensorlakeSnapshot { snapshot_id: id };
    assert!(matches!(
        f.store
            .create_tensorlake_recipe("other".into(), save)
            .await
            .unwrap(),
        Err(crate::environment::recipes::Refusal::Invalid(_))
    ));
}

/// Record a machine left by an earlier build and one left by an earlier
/// preparation, both running at Tensorlake, and return the API key.
async fn seed_both_machines(f: &Fixture) -> ApiKey {
    for id in [LEFT_BUILDER, LEFT_PREPARER] {
        seed_sandbox(&mut f.api.model(), id, "renamed", "running");
    }
    f.set_state(|state| {
        state.builder_sandbox_id = Some(LEFT_BUILDER.into());
        state.preparer_sandbox_id = Some(LEFT_PREPARER.into());
    })
    .await;
    ApiKey::new("test-key".into())
}

const LEFT_BUILDER: &str = "leftbuilder0000000001";
const LEFT_PREPARER: &str = "leftpreparer000000001";

/// Spec: a snapshot that appears only once a build or preparation machine has
/// finished terminating is deleted with the machine, before its record is
/// cleared.
///
/// Why: the machine's record is the only thing that leads to such a snapshot.
/// The sweep used to list snapshots right after asking for the termination, so
/// one that a suspend was still writing was left billing, and nothing showed it.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_sweep_waits_for_a_snapshot_that_appears_at_termination() {
    let f = fixture().await;
    let key = seed_both_machines(&f).await;
    for id in [LEFT_BUILDER, LEFT_PREPARER] {
        *f.api.slow_termination.lock().unwrap() = Some(3);
        let preparing = id == LEFT_PREPARER;
        f.builds
            .sweep_owned_sandbox(RECIPE, &key, id, None)
            .await
            .unwrap();
        assert_eq!(
            f.api.model().get(id).unwrap().status,
            SandboxStatus::Terminated
        );
        assert_eq!(
            f.api.count("delete_snapshot"),
            1 + usize::from(preparing),
            "the late snapshot existed and was deleted"
        );
        assert!(f.snapshot_ids().is_empty());
    }
    let state = f.state().await;
    assert_eq!(state.builder_sandbox_id, None);
    assert_eq!(state.preparer_sandbox_id, None);
}

/// Spec: a machine that has not terminated within 30 seconds stays recorded,
/// and the sweep says so. In a failed build that problem doesn't replace the
/// failure the user sees. The limit on cleaning up after a failure (R-DKE2D)
/// covers the wait too: a shorter one ends it, and the machine stays recorded.
///
/// Why: the record lets the next build or preparation, or the recipe's
/// deletion, repeat the sweep. Clearing it would leave the machine and its
/// snapshots billing.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_machine_that_never_terminates_stays_recorded() {
    let f = fixture().await;
    let key = seed_both_machines(&f).await;
    *f.api.slow_termination.lock().unwrap() = Some(u32::MAX);
    for id in [LEFT_BUILDER, LEFT_PREPARER] {
        let error = f
            .builds
            .sweep_owned_sandbox(RECIPE, &key, id, None)
            .await
            .unwrap_err();
        assert_eq!(
            error.to_string(),
            TensorlakeError::Transport(format!(
                "Tensorlake has not finished terminating sandbox {id} after 30 seconds"
            ))
            .to_string()
        );
    }
    let limit = std::time::Duration::from_secs(5);
    let began = tokio::time::Instant::now();
    let error = f
        .builds
        .sweep_owned_sandbox_with_limit(RECIPE, &key, LEFT_PREPARER, Some(limit))
        .await
        .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("sandbox cleanup did not finish in time"),
        "{error}"
    );
    assert_eq!(began.elapsed(), limit);
    assert_eq!(f.api.count("list_snapshots"), 0);
    let state = f.state().await;
    assert_eq!(state.builder_sandbox_id.as_deref(), Some(LEFT_BUILDER));
    assert_eq!(state.preparer_sandbox_id.as_deref(), Some(LEFT_PREPARER));

    // The same during a build that fails for another reason.
    f.set_state(|state| *state = RecipeState::default()).await;
    f.shell.answer(
        "packages",
        Err(ShellFailure::Exited {
            code: 1,
            stderr: "E: Unable to locate package nope".into(),
        }),
    );
    f.build().await;
    let state = f.state().await;
    assert_eq!(
        state.last_failure.unwrap().message,
        "E: Unable to locate package nope"
    );
    assert_eq!(state.builder_sandbox_id.as_ref(), f.builder_ids().last());
}

/// Spec: a recipe's deletion gives the build and preparation machines 15
/// seconds together to shut down. When the second one is not done by then, the
/// deletion fails with a reason, well before the 20-second reply bound, and
/// only the machine that did shut down is forgotten.
///
/// Why: a Delete that is still running at the bound says to delete the recipe
/// again to see why. If the machines had the 30 seconds a build gives them, or
/// 15 each, the second Delete would run past the bound too, and the reason
/// would never reach the user (R-KF51V).
#[farhelm_testtrace::test(start_paused = true)]
async fn a_delete_says_why_a_machine_is_left_within_its_reply_bound() {
    let f = fixture().await;
    seed_both_machines(&f).await;
    *f.api.slow_termination.lock().unwrap() = Some(9);
    *f.api.stuck_termination.lock().unwrap() = Some(LEFT_PREPARER.into());
    let began = tokio::time::Instant::now();
    let error = f
        .builds
        .clean_for_delete(RECIPE)
        .await
        .map(drop)
        .unwrap_err();
    assert_eq!(
        f.api.model().get(LEFT_BUILDER).unwrap().status,
        SandboxStatus::Terminated,
        "premise: the build machine shut down, using part of the shared time"
    );
    assert_eq!(began.elapsed(), Duration::from_secs(15));
    assert!(began.elapsed() < crate::sessions::HOST_REPLY_BOUND);
    let CleanupRefusal::Tensorlake(reason) = &error else {
        panic!("{error:?}");
    };
    assert!(
        reason.contains("sandbox cleanup did not finish in time"),
        "{reason}"
    );
    let state = f.state().await;
    assert_eq!(state.builder_sandbox_id, None);
    assert_eq!(state.preparer_sandbox_id.as_deref(), Some(LEFT_PREPARER));
}

/// Store deletion must retain every new ownership form, including a pending
/// create with no observed ID and an interrupted task that has not created yet.
#[farhelm_testtrace::test(start_paused = true)]
async fn every_preparation_ownership_record_requires_cleanup() {
    let f = fixture().await;
    for state in [
        RecipeState {
            prepared: Some(record(1)),
            ..RecipeState::default()
        },
        RecipeState {
            preparer_sandbox_id: Some("id".into()),
            ..RecipeState::default()
        },
        RecipeState {
            prepare_pending_create_at: Some(1),
            ..RecipeState::default()
        },
        RecipeState {
            prepare_started_at: Some(1),
            ..RecipeState::default()
        },
        // Moved out of its place by a build under another key. It is as much
        // this recipe's to clean up as the current ones.
        RecipeState {
            set_aside: vec![crate::tensorlake::records::SetAside::Machine {
                role: farhelm_proto::tensorlake::MachineRole::Preparation,
                id: "id".into(),
            }],
            ..RecipeState::default()
        },
    ] {
        let expected = state.clone();
        // As it is, without a key: the row must round-trip unchanged.
        f.set_state_as_is(move |stored| *stored = state).await;
        assert_eq!(
            f.state().await,
            expected,
            "premise: this ownership form is durable"
        );
        assert_eq!(
            f.store
                .delete_tensorlake_recipe(RECIPE.into())
                .await
                .unwrap(),
            Err(crate::environment::recipes::Refusal::Cleanup(vec![
                farhelm_proto::ProviderKind::Tensorlake
            ]))
        );
        assert_eq!(
            f.state().await,
            expected,
            "refusal preserves the complete ownership row"
        );
    }
    f.set_state(|state| *state = RecipeState::default()).await;
    assert_eq!(
        f.store
            .delete_tensorlake_recipe(RECIPE.into())
            .await
            .unwrap(),
        Ok(())
    );
    assert!(
        f.store
            .tensorlake_recipe_row(RECIPE)
            .await
            .unwrap()
            .is_none()
    );
}

/// An ID held only by the failed task is not ownership evidence for termination.
/// Keep the pending marker so deletion can adopt durably before cleaning it up.
#[farhelm_testtrace::test(start_paused = true)]
async fn failed_preparer_record_leaves_pending_ownership_for_delete() {
    let (f, preparer, frozen) = preparation_fixture().await;
    f.builds
        .snapshots
        .fail_preparer_record
        .store(true, Ordering::SeqCst);
    assert!(ensure(&f, &frozen).await.unwrap().is_err());
    let state = f.state().await;
    assert!(state.prepare_pending_create_at.is_some());
    assert!(state.preparer_sandbox_id.is_none());
    assert_eq!(preparer.calls.load(Ordering::SeqCst), 0);
    assert!(f.api.model().sandboxes.iter().any(|sandbox| {
        sandbox.status == "running"
            && sandbox
                .name
                .as_deref()
                .is_some_and(|name| name.starts_with(PREPARER_PREFIX))
    }));
    let guard = f.builds.clean_for_delete(RECIPE).await.unwrap();
    assert!(!f.state().await.needs_cleanup());
    assert!(
        f.api
            .model()
            .sandboxes
            .iter()
            .all(|sandbox| sandbox.status == "terminated")
    );
    drop(guard);
}

/// A temporarily absent name cannot erase billing ownership before the shared
/// create settle window, even when no sandbox ID was ever observed.
#[farhelm_testtrace::test(start_paused = true)]
async fn pending_preparation_absence_waits_for_the_settle_boundary() {
    let (f, _, _) = preparation_fixture().await;
    let tag = helm_tag(&f.store.registry_namespace().await.unwrap());
    let name = preparer_name(&tag, RECIPE);
    let key = ApiKey::new("test-key".into());
    f.set_state(|state| state.prepare_pending_create_at = Some(now_secs()))
        .await;
    assert!(
        f.builds
            .reconcile(MachineRole::Preparation, RECIPE, &key, &name, None)
            .await
            .is_err()
    );
    assert!(f.state().await.prepare_pending_create_at.is_some());
    f.set_state(|state| {
        state.prepare_pending_create_at =
            Some(now_secs() - crate::environment::build::CREATE_SETTLE_SECS)
    })
    .await;
    f.builds
        .reconcile(MachineRole::Preparation, RECIPE, &key, &name, None)
        .await
        .unwrap();
    assert!(f.state().await.prepare_pending_create_at.is_none());
}

/// Spec: a recipe cleanup that cannot record the preparation sandbox it found
/// reports a storage failure, not one of Tensorlake's.
///
/// Why: only a storage failure is logged with its cause. Reported as
/// Tensorlake's, it would leave the user a general message and the log nothing.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_cleanup_that_cannot_record_the_preparer_is_a_storage_failure() {
    let (f, _, _) = preparation_fixture().await;
    let tag = helm_tag(&f.store.registry_namespace().await.unwrap());
    seed_sandbox(
        &mut f.api.model(),
        "found",
        &preparer_name(&tag, RECIPE),
        "running",
    );
    f.set_state(|state| state.prepare_pending_create_at = Some(now_secs()))
        .await;
    f.builds
        .snapshots
        .fail_preparer_record
        .store(true, Ordering::SeqCst);
    let refusal = f.builds.clean_for_delete(RECIPE).await.err().unwrap();
    assert!(matches!(refusal, CleanupRefusal::Storage(_)), "{refusal:?}");
    assert!(f.state().await.prepare_pending_create_at.is_some());
}

/// A host's source-use guard blocks retirement, while independent build work
/// can finish its expensive phases. Releasing it allows atomic publication.
#[farhelm_testtrace::test(start_paused = true)]
async fn source_use_excludes_build_publication_and_retirement() {
    let (f, _, _) = preparation_fixture().await;
    let old = f.state().await.snapshot.unwrap().id;
    // Initial retired cleanup also takes source exclusion. Let that finish,
    // then hold an actual build command before acquiring the consumer's guard.
    let next_command = *f.shell.started.borrow() + 1;
    f.shell.hold.send_replace(true);
    f.start().await;
    f.shell.started(next_command).await;
    let guard = f.builds.lock_snapshot_use(RECIPE).await.unwrap();
    let mut progress = f
        .builds
        .registry()
        .active
        .get(RECIPE)
        .unwrap()
        .progress
        .subscribe();
    f.shell.hold.send_replace(false);
    tokio::time::timeout(
        Duration::from_secs(30),
        progress.wait_for(|progress| progress.step == BuildStep::Finishing),
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(f.state().await.snapshot.unwrap().id, old);
    assert!(!f.api.ops().contains(&format!("delete_snapshot {old}")));
    drop(guard);
    f.finish().await;
    assert_ne!(f.state().await.snapshot.unwrap().id, old);
    assert!(f.api.ops().contains(&format!("delete_snapshot {old}")));
}

/// Spec: one failed status read, whether by a broken connection, a 503 or a
/// 429, ends neither the wait for the preparer to start nor the wait for its
/// snapshot. The preparation finishes with one preparer and one installation.
///
/// Why: a new sandbox waits for this preparation, so failing it for one lost
/// reply fails the setup or launch that asked for it.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_status_read_that_fails_in_passing_does_not_end_a_preparation() {
    for op in ["get_sandbox", "get_snapshot"] {
        for error in passing_failures() {
            let (f, preparer, frozen) = preparation_fixture().await;
            let creates = f.api.count("create_sandbox");
            f.api.fail_polls(op, &error, 1);
            let prepared = ensure(&f, &frozen).await.unwrap();
            assert!(prepared.is_ok(), "{op}: {error}: {prepared:?}");
            assert_eq!(f.api.unused_poll_failures(op), 0, "{op}: {error}");
            assert_eq!(f.api.count("create_sandbox"), creates + 1, "{op}: {error}");
            assert_eq!(preparer.calls.load(Ordering::SeqCst), 1, "{op}: {error}");
        }
    }
}

/// Spec: when every status read fails until the wait's own deadline, the
/// preparation fails at that step and its message ends with the last error.
/// Only the waiting caller needs the step in the message. Recipes has
/// the step in a separate field.
///
/// Why: as for a build, the limit on a billed wait stays, and the message must
/// not hide that Farhelm never got an answer.
#[farhelm_testtrace::test(start_paused = true)]
async fn status_reads_that_keep_failing_end_a_preparation_at_its_deadline() {
    let busy = TensorlakeError::from_status(503, "busy".into());
    for (op, step, phase, message) in [
        (
            "get_sandbox",
            PrepareStep::Starting,
            "starting the preparer sandbox (step 2 of 5)",
            "Tensorlake did not start the preparation sandbox within 15 minutes; the last status check failed: \
             Tensorlake answered HTTP 503: busy",
        ),
        (
            "get_snapshot",
            PrepareStep::Snapshotting,
            "taking the prepared snapshot (step 4 of 5)",
            "the prepared snapshot did not complete in time; the last status check failed: \
             Tensorlake answered HTTP 503: busy",
        ),
    ] {
        let (f, _, frozen) = preparation_fixture().await;
        f.api.fail_polls(op, &busy, MORE_THAN_ANY_WAIT);
        let error = ensure(&f, &frozen).await.unwrap().unwrap_err();
        assert_eq!(
            error.to_string(),
            format!("Snapshot preparation failed while {phase}: {message}")
        );
        let failure = f
            .state()
            .await
            .last_prepare_failure
            .expect("it is recorded");
        assert_eq!((failure.step, failure.message.as_str()), (step, message));
    }
}

/// Losing contact during a capacity wait must not erase what Tensorlake
/// last told us. The caller sees the busy note while waiting and both
/// pieces of evidence when the wait ends. Two full-length fields must
/// still leave the timeout and the beginning of the first field intact.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_failed_last_read_keeps_the_reason_the_preparer_is_pending() {
    let long_reason = "r".repeat(1024);
    for (reason, expected, server_error) in [
        (
            "no_capacity",
            "waiting for Tensorlake capacity",
            "busy".to_owned(),
        ),
        (long_reason.as_str(), long_reason.as_str(), "e".repeat(1024)),
    ] {
        let (f, _, frozen) = preparation_fixture().await;
        let earlier = f.api.count("get_sandbox");
        *f.api.start_reply.lock().unwrap() = Some(StartReply::Pending(Some(reason.into())));
        let mut progress = String::new();
        let waiter =
            f.builds
                .ensure_prepared_snapshot(RECIPE, &frozen, Arc::clone(&f.events), |line| {
                    progress = line;
                    std::future::ready(())
                });
        let outage = async {
            // The name check and two polls by ID establish that the preparer
            // got a reason before the first failed status check.
            f.api.called("get_sandbox", earlier + 3).await;
            let busy = TensorlakeError::from_status(503, server_error.clone());
            f.api.fail_polls("get_sandbox", &busy, MORE_THAN_ANY_WAIT);
        };
        let (result, ()) = tokio::join!(waiter, outage);
        assert_eq!(
            progress,
            "Preparing snapshot: starting the preparer sandbox (step 2 of 5) — \
             This can take several minutes when Tensorlake is busy."
        );
        let message = format!(
            "Tensorlake did not start the preparation sandbox within 15 minutes ({expected}); \
             the last status check failed: Tensorlake answered HTTP 503: {server_error}"
        );
        assert_eq!(
            result.unwrap_err().to_string(),
            format!(
                "Snapshot preparation failed while starting the preparer sandbox (step 2 of 5): {message}"
            )
        );
        assert_eq!(
            f.state().await.last_prepare_failure.unwrap().message,
            message
        );
    }
}

/// The preparer can lose contact right after recovering a create by
/// name. Keep that lookup's reason alongside the last failed poll.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_preparer_timeout_keeps_the_reason_from_recovery() {
    let (f, _, frozen) = preparation_fixture().await;
    *f.api.create_reply.lock().unwrap() = Some(TensorlakeError::Decode);
    *f.api.start_reply.lock().unwrap() = Some(StartReply::Pending(Some("no_capacity".into())));
    let busy = TensorlakeError::from_status(503, "busy".into());
    f.api.fail_polls("get_sandbox", &busy, MORE_THAN_ANY_WAIT);
    let error = ensure(&f, &frozen).await.unwrap().unwrap_err();
    let failure = f.state().await.last_prepare_failure.unwrap();
    assert_eq!(failure.step, PrepareStep::Starting);
    assert!(error.to_string().ends_with(&failure.message), "{error}");
    assert_eq!(
        failure.message,
        "Tensorlake did not start the preparation sandbox within 15 minutes (waiting for Tensorlake capacity); the last \
         status check failed: Tensorlake answered HTTP 503: busy"
    );
}

/// A running preparer still needs confirmation by ID. If the API stops
/// answering then, the saved message and the caller should say so.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_running_preparer_times_out_on_confirmation() {
    let (f, _, frozen) = preparation_fixture().await;
    *f.api.create_reply.lock().unwrap() = Some(TensorlakeError::Decode);
    let busy = TensorlakeError::from_status(503, "busy".into());
    f.api.fail_polls("get_sandbox", &busy, MORE_THAN_ANY_WAIT);
    let error = ensure(&f, &frozen).await.unwrap().unwrap_err();
    let failure = f.state().await.last_prepare_failure.unwrap();
    assert_eq!(failure.step, PrepareStep::Starting);
    assert!(error.to_string().ends_with(&failure.message), "{error}");
    assert_eq!(
        failure.message,
        "Farhelm could not confirm within 15 minutes that the preparation sandbox was running; \
         the last status check failed: Tensorlake answered HTTP 503: busy"
    );
}

/// Failure during recovery still belongs to Starting. A later 404 must
/// not replace the preparer's termination details with a lookup error.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_terminated_preparer_at_recovery_keeps_its_diagnosis() {
    let (f, _, frozen) = preparation_fixture().await;
    *f.api.create_reply.lock().unwrap() = Some(TensorlakeError::Decode);
    *f.api.start_reply.lock().unwrap() = Some(StartReply::Terminated {
        reason: "no_capacity".into(),
        details: "No free CPUs".into(),
    });
    let gone = TensorlakeError::from_status(404, "gone".into());
    f.api.fail_polls("get_sandbox", &gone, 1);
    let error = ensure(&f, &frozen).await.unwrap().unwrap_err();
    let failure = f.state().await.last_prepare_failure.unwrap();
    assert_eq!(failure.step, PrepareStep::Starting);
    assert!(error.to_string().ends_with(&failure.message), "{error}");
    assert_eq!(
        failure.message,
        "Tensorlake ended the preparation sandbox (no capacity available — No free CPUs)"
    );
}

/// Even an unfamiliar code can come with an explanation. Recipes needs
/// both so a user can tell which resource to check, even when both
/// fields reach the HTTP client's display limit.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_terminated_preparer_keeps_the_reason_and_details() {
    for (reason, details) in [
        (
            "ImageNotFound".to_owned(),
            "snapshot no longer available".to_owned(),
        ),
        ("r".repeat(1024), "d".repeat(1024)),
    ] {
        let (f, _, frozen) = preparation_fixture().await;
        let expected = format!("Tensorlake ended the preparation sandbox ({reason} — {details})");
        *f.api.start_reply.lock().unwrap() = Some(StartReply::Terminated { reason, details });
        let error = ensure(&f, &frozen).await.unwrap().unwrap_err();
        assert!(error.to_string().ends_with(&expected), "{error}");
        let failure = f.state().await.last_prepare_failure.unwrap();
        assert_eq!(failure.step, PrepareStep::Starting);
        assert_eq!(failure.message, expected);
    }
}

/// Spec: a rejected key, a missing resource, a refused request and a status
/// without a special meaning each end the preparation's waits after a single
/// read, with Tensorlake's answer as the reason.
///
/// Why: a launch waits on this. Only one failure is injected, so a wait that
/// went on would finish the preparation.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_final_answer_ends_a_preparation_after_one_read() {
    for (op, step) in [
        ("get_sandbox", PrepareStep::Starting),
        ("get_snapshot", PrepareStep::Snapshotting),
    ] {
        for error in final_failures() {
            let (f, _, frozen) = preparation_fixture().await;
            f.api.fail_polls(op, &error, 1);
            assert!(ensure(&f, &frozen).await.unwrap().is_err());
            let state = f.state().await;
            let failure = state.last_prepare_failure.expect("it is recorded");
            assert_eq!((failure.step, failure.message), (step, error.to_string()));
            assert_eq!(state.prepared, None, "{op}: {error}");
        }
    }
}

/// Spec: deleting a recipe while its preparation's status reads keep failing
/// cancels it long before the 30-minute deadline. The same outage prevents
/// Delete from checking the built snapshot, so cleanup finishes on retry.
///
/// Why: the preparation has its own cancellation, apart from the build's, and
/// Delete waits for both.
#[farhelm_testtrace::test(start_paused = true)]
async fn cancelling_a_preparation_does_not_wait_for_its_failing_reads() {
    let (f, _, frozen) = preparation_fixture().await;
    let lost = TensorlakeError::Transport("connection reset".into());
    f.api.fail_polls("get_snapshot", &lost, MORE_THAN_ANY_WAIT);
    let earlier = f.api.count("get_snapshot");
    let waiter = ensure(&f, &frozen);
    f.api.called("get_snapshot", earlier + 3).await;
    assert!(!waiter.is_finished());
    let cancelled = tokio::time::Instant::now();
    assert!(matches!(
        f.builds.clean_for_delete(RECIPE).await,
        Err(CleanupRefusal::Tensorlake(reason)) if reason.contains("connection reset")
    ));
    assert!(cancelled.elapsed() < Duration::from_secs(60));
    assert!(waiter.await.unwrap().is_err());
    assert!(f.state().await.snapshot.is_some());
    f.api.poll_failures.lock().unwrap().clear();
    let _guard = f.builds.clean_for_delete(RECIPE).await.unwrap();
    assert!(!f.state().await.needs_cleanup(), "{:?}", f.state().await);
}

/// A real pair gives the recovery tests the installation facts, lineage and
/// key fingerprints a later launch and a later cleanup each depend on.
async fn deletion_fixture() -> (Fixture, StoredRecipe, RecipeState) {
    let (f, _, frozen) = preparation_fixture().await;
    let prepared = ensure(&f, &frozen).await.unwrap().unwrap();
    let state = f.state().await;
    let built = &state.snapshot.as_ref().unwrap().id;
    assert_eq!(&prepared.source_snapshot, built);
    assert_eq!(state.prepared.as_ref(), Some(&prepared));
    assert_eq!(f.snapshot_ids(), [built.clone(), prepared.id.clone()]);
    assert!(state.retired_snapshots.is_empty());
    for id in [built, &prepared.id] {
        assert_eq!(
            state.tensorlake_keys.get(id),
            Some(&crate::tensorlake::reach::fingerprint_of("test-key"))
        );
    }
    (f, frozen, state)
}

/// The checks may run in either order. Both must precede the first DELETE,
/// and that DELETE must target the prepared layer so a refusal can leave
/// the pair usable.
fn assert_checked_pair(ops: &[String], built: &str, prepared: &str) {
    assert!(
        ops.len() >= 3,
        "expected two lookups and a DELETE, got {ops:?}"
    );
    let mut checks = ops[..2].to_vec();
    checks.sort();
    let mut expected = [
        format!("get_snapshot {built}"),
        format!("get_snapshot {prepared}"),
    ];
    expected.sort();
    assert_eq!(checks, expected, "{ops:?}");
    assert_eq!(ops[2], format!("delete_snapshot {prepared}"));
}

/// A failed Delete must stop at the first refusal. The earlier successful
/// deletes stand, but every survivor keeps its full record and is reusable
/// without billing another build or installation.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_refused_snapshot_delete_keeps_every_survivor_usable() {
    for second in [false, true] {
        let (f, frozen, mut expected) = deletion_fixture().await;
        let built = expected.snapshot.as_ref().unwrap().id.clone();
        let prepared = expected.prepared.as_ref().unwrap().id.clone();
        let target = if second { &built } else { &prepared };
        let before = f.api.ops().len();
        f.api.fail_once(
            &format!("delete_snapshot {target}"),
            TensorlakeError::Refused {
                status: 422,
                message: "snapshot in use".into(),
            },
        );
        let refusal = f.builds.clean_for_delete(RECIPE).await.err().unwrap();
        assert!(
            matches!(&refusal, CleanupRefusal::Tensorlake(reason) if reason.contains("snapshot in use")),
            "{refusal:?}"
        );
        let ops = &f.api.ops()[before..];
        assert_checked_pair(ops, &built, &prepared);
        assert_eq!(f.api.count("delete_snapshot"), if second { 2 } else { 1 });
        if second {
            assert_eq!(ops[3], format!("delete_snapshot {built}"));
            expected.prepared = None;
            expected.tensorlake_keys.remove(&prepared);
            assert_eq!(f.snapshot_ids(), std::slice::from_ref(&built));
        } else {
            assert_eq!(f.snapshot_ids(), [built.clone(), prepared]);
        }
        assert_eq!(f.state().await, expected);
        assert_reuse(&f, &frozen, expected).await;
    }
}

/// Rebuild can change the source while leaving its old preparation in the
/// catalog. Even a definite refusal cannot make that layer usable again.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_refused_preparation_with_an_old_source_stays_retired() {
    let (f, _, mut expected) = deletion_fixture().await;
    f.set_state(|state| {
        state.prepared.as_mut().unwrap().source_snapshot = "previous".into();
    })
    .await;
    let id = expected.prepared.take().unwrap().id;
    f.api.fail_once(
        &format!("delete_snapshot {id}"),
        TensorlakeError::Refused {
            status: 422,
            message: "snapshot in use".into(),
        },
    );
    assert!(matches!(
        f.builds.clean_for_delete(RECIPE).await,
        Err(CleanupRefusal::Tensorlake(_))
    ));
    expected.retired_snapshots.push(id);
    assert_eq!(f.state().await, expected);
    finish_deletion(&f).await;
}

/// A transport error says nothing about whether the checkpoint still
/// exists. Only the follow-up lookup distinguishes the two outcomes. A
/// later failed Rebuild must leave the surviving layers out of its sweep.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_lost_delete_reply_is_checked_before_a_failed_rebuild() {
    for committed in [false, true] {
        let (f, frozen, mut expected) = deletion_fixture().await;
        let built = expected.snapshot.as_ref().unwrap().id.clone();
        let prepared = expected.prepared.as_ref().unwrap().id.clone();
        let before = f.api.ops().len();
        *f.api.lost_delete.lock().unwrap() = Some(LostDelete {
            committed,
            outage: false,
        });
        let refusal = f.builds.clean_for_delete(RECIPE).await.err().unwrap();
        assert!(
            matches!(refusal, CleanupRefusal::Tensorlake(_)),
            "{refusal:?}"
        );
        let ops = &f.api.ops()[before..];
        assert_checked_pair(ops, &built, &prepared);
        assert_eq!(&ops[3..], [format!("get_snapshot {prepared}")]);
        if committed {
            expected.prepared = None;
            expected.tensorlake_keys.remove(&prepared);
        }
        assert_eq!(f.state().await, expected);
        let survivors = f.snapshot_ids();
        assert!(survivors.contains(&built));
        assert_eq!(survivors.contains(&prepared), !committed);

        // Make the failed builder leave a real checkpoint. The sweep must
        // run and delete that one, even though the older layers are spared.
        *f.shell.plant_on.lock().unwrap() = Some("packages".into());
        f.shell.answer(
            "packages",
            Err(ShellFailure::Exited {
                code: 1,
                stderr: "package unavailable".into(),
            }),
        );
        f.build().await;
        let mut after = f.state().await;
        assert_eq!(after.last_failure.take().unwrap().step, BuildStep::Packages);
        assert_eq!(after, expected);
        let planted = f.shell.planted.lock().unwrap()[0].clone();
        assert!(f.api.ops().contains(&format!("delete_snapshot {planted}")));
        assert_eq!(f.snapshot_ids(), survivors);
        assert_reuse(&f, &frozen, expected).await;
    }
}

/// A normal quit after an outage must leave the full last known record.
/// Cleanup after a failed Rebuild cannot delete a surviving build, and a
/// fresh Delete must check for absence before sending another DELETE.
#[farhelm_testtrace::test(start_paused = true)]
async fn an_inconclusive_delete_stays_protected_until_rechecked() {
    for committed in [false, true] {
        let (mut f, _, frozen) = preparation_fixture().await;
        let expected = f.state().await;
        let built = &expected.snapshot.as_ref().unwrap().id;
        let before = f.api.ops().len();
        *f.api.lost_delete.lock().unwrap() = Some(LostDelete {
            committed,
            outage: true,
        });
        let refusal = f.builds.clean_for_delete(RECIPE).await.err().unwrap();
        assert!(
            matches!(&refusal, CleanupRefusal::Tensorlake(reason) if reason.contains("lookup unavailable")),
            "{refusal:?}"
        );
        let lookup = format!("get_snapshot {built}");
        assert_eq!(
            &f.api.ops()[before..],
            [
                lookup.clone(),
                format!("delete_snapshot {built}"),
                lookup.clone()
            ]
        );
        assert_eq!(f.state().await, expected);

        // Only the store and remote account survive the helm restart.
        f.builds = Arc::new(RecipeBuilds::new(
            f.store.clone(),
            f.api.clone(),
            f.shell.clone(),
            f.builds.snapshots.ssh_keys.clone(),
            BuildTimings::default(),
            FakePreparer::new(),
            farhelm_proto::BUILD_VERSION.into(),
        ));
        assert!(matches!(
            f.builds.clean_for_delete(RECIPE).await,
            Err(CleanupRefusal::Tensorlake(_))
        ));
        assert_eq!(f.api.count("delete_snapshot"), 1);
        assert_eq!(f.state().await, expected);
        assert!(f.api.fail.lock().unwrap().remove(&lookup).is_some());
        if !committed {
            f.shell.answer(
                "packages",
                Err(ShellFailure::Exited {
                    code: 1,
                    stderr: "package unavailable".into(),
                }),
            );
            f.build().await;
            assert_eq!(
                f.state().await.last_failure.unwrap().step,
                BuildStep::Packages
            );
            assert_eq!(f.snapshot_ids(), std::slice::from_ref(built));
            assert_reuse(&f, &frozen, expected).await;
        }
        let before = f.api.ops().len();
        finish_deletion(&f).await;
        assert_eq!(f.api.ops()[before], lookup);
        assert_eq!(
            f.api.count("delete_snapshot"),
            if committed { 1 } else { 2 }
        );
    }
}

/// A consented, inaccessible preparation still belongs to the recipe if
/// Delete fails after removing the built source. It can only await cleanup.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_lost_source_delete_retires_the_unreachable_preparation() {
    let (f, _, state) = deletion_fixture().await;
    let id = state.prepared.unwrap().id;
    f.api.fail_once(
        &format!("get_snapshot {id}"),
        TensorlakeError::Auth {
            status: 403,
            message: String::new(),
        },
    );
    *f.api.lost_delete.lock().unwrap() = Some(LostDelete {
        committed: true,
        outage: false,
    });
    let guard = f
        .builds
        .begin_delete(RECIPE, f.builds.import_generation(), &f.events)
        .unwrap()
        .with_forget_consent(vec![RecordedEntry::Snapshot {
            recipe: RECIPE.into(),
            id: id.clone(),
        }]);
    assert!(matches!(
        f.builds.clean_tensorlake(RECIPE, &guard).await,
        Err(CleanupRefusal::Tensorlake(_))
    ));
    let after = f.state().await;
    assert!(after.snapshot.is_none() && after.prepared.is_none());
    assert_eq!(after.retired_snapshots, [id]);
    drop(guard);
    finish_deletion(&f).await;
}

/// A different project's 404 and a rejected key both require consent even
/// after an uncertain DELETE. Rebuild in the new project can go ahead, and
/// later recovery must not replace its new snapshot with the old one.
#[farhelm_testtrace::test(start_paused = true)]
async fn an_unsettled_snapshot_under_a_replaced_key_still_gets_a_question() {
    for rebuild in [false, true] {
        let (f, _, _) = preparation_fixture().await;
        let id = f.state().await.snapshot.unwrap().id;
        *f.api.lost_delete.lock().unwrap() = Some(LostDelete {
            committed: false,
            outage: true,
        });
        assert!(matches!(
            f.builds.clean_for_delete(RECIPE).await,
            Err(CleanupRefusal::Tensorlake(_))
        ));
        let lookup = format!("get_snapshot {id}");
        crate::tensorlake::accounts::save_key(&f.store, Some("replacement")).await;
        let entries = vec![RecordedEntry::Snapshot {
            recipe: RECIPE.into(),
            id: id.clone(),
        }];
        for error in [
            TensorlakeError::Auth {
                status: 403,
                message: String::new(),
            },
            TensorlakeError::NotFound {
                message: String::new(),
            },
        ] {
            f.api.fail.lock().unwrap().insert(lookup.clone(), error);
            assert!(
                matches!(f.builds.clean_for_delete(RECIPE).await,Err(CleanupRefusal::Unconfirmed{entries:offered,..}) if offered==entries)
            );
        }
        if rebuild {
            f.api.fail.lock().unwrap().insert(
                format!("delete_snapshot {id}"),
                TensorlakeError::NotFound {
                    message: String::new(),
                },
            );
            f.build().await;
            let after = f.state().await;
            let new = after.snapshot.unwrap();
            assert_ne!(new.id, id);
            assert_eq!(after.retired_snapshots, [id]);
            f.api.fail.lock().unwrap().remove(&lookup);
            f.api.fail.lock().unwrap().clear();
            f.builds
                .delete_retired(RECIPE, &ApiKey::new("test-key".into()))
                .await
                .unwrap();
            assert_eq!(f.state().await.snapshot, Some(new));
        } else {
            let guard = f
                .builds
                .begin_delete(RECIPE, f.builds.import_generation(), &f.events)
                .unwrap()
                .with_forget_consent(entries);
            f.builds.clean_tensorlake(RECIPE, &guard).await.unwrap();
            assert!(!f.state().await.needs_cleanup());
        }
        assert_eq!(f.api.count("delete_snapshot"), if rebuild { 3 } else { 1 });
    }
}

/// Hold admission through the store's final ownership check, as the route
/// does. Cleanup alone could leave an undeletable row behind.
async fn finish_deletion(f: &Fixture) {
    let _guard = f.builds.clean_for_delete(RECIPE).await.unwrap();
    assert!(f.snapshot_ids().is_empty());
    assert!(!f.state().await.needs_cleanup());
    f.store
        .delete_tensorlake_recipe(RECIPE.into())
        .await
        .unwrap()
        .unwrap();
    assert!(
        f.store
            .tensorlake_recipe_row(RECIPE)
            .await
            .unwrap()
            .is_none()
    );
}

/// Losing the write after Tensorlake accepted DELETE must never turn a
/// removed checkpoint back into a launch target. Once writes work again,
/// retry can settle the remaining ownership and remove the recipe.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_failed_write_after_delete_cannot_revive_a_snapshot() {
    let (f, _, state) = deletion_fixture().await;
    let built = state.snapshot.unwrap().id;
    let prepared = state.prepared.unwrap().id;
    // Refuse just the removal of the checkpoint's key evidence. Retirement
    // has to keep it, so the provider call can still go through.
    f.store
        .conn()
        .call("refuse recording snapshot removal", |conn| {
            conn.execute_batch(
                "CREATE TRIGGER refuse_removal BEFORE UPDATE OF state_json ON tensorlake_recipes
                 WHEN (SELECT count(*) FROM json_each(NEW.state_json, '$.tensorlake_keys'))
                    < (SELECT count(*) FROM json_each(OLD.state_json, '$.tensorlake_keys'))
                 BEGIN SELECT RAISE(ABORT, 'snapshot write failed'); END;",
            )?;
            Ok(())
        })
        .await
        .unwrap();
    let refusal = f.builds.clean_for_delete(RECIPE).await.err().unwrap();
    assert!(
        matches!(&refusal, CleanupRefusal::Storage(error) if format!("{error:#}").contains("snapshot write failed")),
        "{refusal:?}"
    );
    assert_eq!(f.snapshot_ids(), [built]);
    let pending = f.state().await;
    assert!(pending.prepared.is_none());
    assert!(pending.retired_snapshots.contains(&prepared));
    assert_eq!(pending.tensorlake_keys, state.tensorlake_keys);
    f.store
        .conn()
        .call("allow recording snapshot removal", |conn| {
            Ok(conn.execute_batch("DROP TRIGGER refuse_removal")?)
        })
        .await
        .unwrap();
    finish_deletion(&f).await;
}

/// Exercise the same selection as Add host. Reading back the right IDs alone
/// would miss a launch that still creates a billed builder or preparer.
async fn assert_reuse(f: &Fixture, frozen: &StoredRecipe, expected: RecipeState) {
    let creates = f.api.count("create_sandbox");
    let reused = f
        .builds
        .ensure_snapshot(RECIPE, frozen, Arc::clone(&f.events), |_| async {})
        .await
        .unwrap();
    assert_eq!(reused, expected.snapshot.unwrap().id);
    if let Some(saved) = expected.prepared {
        assert_eq!(ensure(f, frozen).await.unwrap().unwrap(), saved);
    }
    assert_eq!(f.api.count("create_sandbox"), creates);
}
