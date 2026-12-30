//! Snapshot build proofs: the engine against an in-memory Tensorlake and a
//! scripted sandbox shell, the store's billing invariants, the build route,
//! and the recipe Delete's reply bound.
//!
//! The in-memory API drives the same [`FakeModel`] the filesystem fake
//! (`e2e.rs`) persists, so both levels share Tensorlake's rules (name uniqueness, 404s,
//! snapshots that complete after a poll). Engine tests run under paused
//! tokio time: the engine's polls and deadlines advance instantly instead of
//! sleeping, and the store's blocking calls hold the clock while they run.

use crate::environment::recipes::RecipeState;
use farhelm_proto::recipes::BuildView;
use std::collections::{HashMap, VecDeque};
use std::sync::Mutex as StdMutex;

use super::*;
use crate::environment::recipes::tests_support;
use crate::tensorlake::api::{
    CreatedSandbox, CreatedSnapshot, SandboxInfo, SandboxPage, SnapshotInfo, SnapshotList,
};
use crate::tensorlake::e2e::{FakeModel, FakeSandbox, default_stdout};
use crate::tensorlake::ssh::AUTH_REFUSED_MESSAGE;
use async_trait::async_trait;
use farhelm_proto::tensorlake::SaveSettings;

// ---------------------------------------------------------------------------
// Fakes
// ---------------------------------------------------------------------------

/// Tensorlake in memory: the shared model, a log of every call as
/// `"<op> <argument>"`, and failures injected per logged call, either for
/// every call (`fail`) or for the next one only (`fail_once`).
///
/// A snapshot DELETE can lose its answer (see [`LostDelete`]).
/// A create can also be made to commit and then lose its answer: `create_reply`
/// replaces the next create's reply with an error after the sandbox exists,
/// and `hold_create` keeps a committed create from answering until released
/// (`create_committed` says when the sandbox exists).
struct MemoryApi {
    model: StdMutex<FakeModel>,
    ops: StdMutex<Vec<String>>,
    fail: StdMutex<HashMap<String, TensorlakeError>>,
    fail_once: StdMutex<HashMap<String, TensorlakeError>>,
    /// Failures for the next status reads of one operation, by resource ID
    /// ([`MemoryApi::fail_polls`]).
    poll_failures: StdMutex<HashMap<&'static str, VecDeque<TensorlakeError>>>,
    /// Override an immediate start even on the lookup by name after a
    /// lost reply. The model still decides absence and termination.
    start_reply: StdMutex<Option<StartReply>>,
    /// How many reads by ID a terminated sandbox still answers as suspending.
    /// When they are used up, it is terminated and a snapshot of it appears,
    /// as when a suspend was under way. Unset, a termination is immediate.
    slow_termination: StdMutex<Option<u32>>,
    /// A sandbox ID whose slow termination never ends, whatever the count.
    stuck_termination: StdMutex<Option<String>>,
    create_reply: StdMutex<Option<TensorlakeError>>,
    lost_delete: StdMutex<Option<LostDelete>>,
    hold_create: watch::Sender<bool>,
    create_committed: watch::Sender<bool>,
    /// A held deletion has reached the provider. Saves can now race the
    /// request without relying on the scheduler to interrupt the sweep.
    hold_delete: watch::Sender<bool>,
    deleting: tokio::sync::Notify,
    /// While set, no lookup of a sandbox or snapshot ever answers.
    hang: std::sync::atomic::AtomicBool,
    /// Inspect durable replacement at the actual deletion boundary, not just
    /// after both publication and retirement have already completed.
    verify_retirement: StdMutex<Option<Retirement>>,
}

/// Tensorlake can accept a create and only later report why the sandbox
/// hasn't started or why it never will.
enum StartReply {
    Pending(Option<String>),
    Terminated { reason: String, details: String },
}

/// The next snapshot DELETE loses its reply. The caller sees the same error
/// whether or not Tensorlake acted. An outage starts only then so the initial
/// lookups can establish that the key reaches both snapshots.
struct LostDelete {
    committed: bool,
    outage: bool,
}

/// What deleting one particular snapshot must find in the store.
#[derive(Clone)]
struct Retirement {
    store: HelmStore,
    retired: String,
    /// Reads the ID of the snapshot that took its place, built or prepared.
    replacement: fn(&RecipeState) -> Option<&str>,
}

impl Default for MemoryApi {
    fn default() -> Self {
        Self {
            model: StdMutex::default(),
            ops: StdMutex::default(),
            fail: StdMutex::default(),
            fail_once: StdMutex::default(),
            poll_failures: StdMutex::default(),
            start_reply: StdMutex::default(),
            slow_termination: StdMutex::default(),
            stuck_termination: StdMutex::default(),
            create_reply: StdMutex::default(),
            lost_delete: StdMutex::default(),
            hold_create: watch::channel(false).0,
            create_committed: watch::channel(false).0,
            hold_delete: watch::channel(false).0,
            deleting: tokio::sync::Notify::new(),
            hang: Default::default(),
            verify_retirement: StdMutex::new(None),
        }
    }
}

impl MemoryApi {
    /// Log the call and answer an injected failure if one is set for it.
    fn call(&self, op: &str, argument: &str) -> Result<(), TensorlakeError> {
        let entry = format!("{op} {argument}");
        self.ops.lock().unwrap().push(entry.clone());
        if let Some(error) = self.fail_once.lock().unwrap().remove(&entry) {
            return Err(error);
        }
        // An ID is letters and digits only; the names a build looks up have
        // hyphens.
        if !argument.contains('-')
            && let Some(error) = self
                .poll_failures
                .lock()
                .unwrap()
                .get_mut(op)
                .and_then(VecDeque::pop_front)
        {
            return Err(error);
        }
        match self.fail.lock().unwrap().get(&entry) {
            Some(error) => Err(error.clone()),
            None => Ok(()),
        }
    }

    /// Never return from a lookup while [`Self::hang`] is set.
    async fn hang(&self) {
        if self.hang.load(std::sync::atomic::Ordering::SeqCst) {
            std::future::pending::<()>().await;
        }
    }

    fn fail_once(&self, entry: &str, error: TensorlakeError) {
        self.fail_once.lock().unwrap().insert(entry.into(), error);
    }

    /// Fail the next `times` calls of `op` that name a resource by its ID.
    ///
    /// The waits under test read an ID that exists only once the job runs, so
    /// a test cannot name the call beforehand as [`Self::fail_once`] needs.
    /// Lookups by name, which are not part of those waits, stay unaffected.
    fn fail_polls(&self, op: &'static str, error: &TensorlakeError, times: usize) {
        self.poll_failures
            .lock()
            .unwrap()
            .entry(op)
            .or_default()
            .extend(std::iter::repeat_n(error.clone(), times));
    }

    /// How many of the failures set by [`Self::fail_polls`] are still unused.
    fn unused_poll_failures(&self, op: &str) -> usize {
        let failures = self.poll_failures.lock().unwrap();
        failures.get(op).map_or(0, VecDeque::len)
    }

    /// How many logged calls of `op` there were, whatever they named.
    fn count(&self, op: &str) -> usize {
        let ops = self.ops();
        ops.iter()
            .filter(|entry| entry.split(' ').next() == Some(op))
            .count()
    }

    /// Wait until `op` was called `count` times, for a test that needs a wait to
    /// be under way. Only meaningful under paused time, where it returns as
    /// soon as the job has nothing else to do.
    async fn called(&self, op: &str, count: usize) {
        tokio::time::timeout(Duration::from_secs(60), async {
            while self.count(op) < count {
                // sleep-ok: paused time; lets the engine's own poll timer run.
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        })
        .await
        .unwrap_or_else(|_| panic!("{op} was called {} times", self.count(op)));
    }

    fn set_status(&self, id: &str, status: &str) {
        let mut model = self.model();
        let sandbox = model.sandboxes.iter_mut().find(|s| s.id == id).unwrap();
        sandbox.status = status.into();
    }

    /// Count one read of `id` against [`Self::slow_termination`].
    fn finish_slow_termination(&self, id: &str) {
        if self.stuck_termination.lock().unwrap().as_deref() == Some(id) {
            return;
        }
        let mut left = self.slow_termination.lock().unwrap();
        let suspending = self
            .model()
            .sandboxes
            .iter()
            .any(|s| s.id == id && s.status == "suspending");
        match left.as_mut() {
            Some(0) if suspending => {
                self.set_status(id, "terminated");
                self.model().plant_snapshot(id);
            }
            Some(reads) if suspending => *reads -= 1,
            _ => {}
        }
    }

    fn ops(&self) -> Vec<String> {
        self.ops.lock().unwrap().clone()
    }

    fn model(&self) -> std::sync::MutexGuard<'_, FakeModel> {
        self.model.lock().unwrap()
    }

    /// Position of the first logged call equal to `entry`.
    fn position(&self, entry: &str) -> usize {
        self.ops()
            .iter()
            .position(|op| op == entry)
            .unwrap_or_else(|| panic!("{entry:?} was never called: {:?}", self.ops()))
    }
}

#[async_trait]
impl TensorlakeApi for MemoryApi {
    async fn list_sandboxes(
        &self,
        _: &ApiKey,
        _: Option<&str>,
    ) -> Result<SandboxPage, TensorlakeError> {
        self.call("list_sandboxes", "")?;
        Ok(SandboxPage {
            sandboxes: self.model().live_sandboxes(),
            next_cursor: None,
        })
    }
    async fn get_sandbox(&self, _: &ApiKey, sandbox: &str) -> Result<SandboxInfo, TensorlakeError> {
        self.call("get_sandbox", sandbox)?;
        self.hang().await;
        self.finish_slow_termination(sandbox);
        let mut info = self.model().get(sandbox)?;
        if info.status == SandboxStatus::Running {
            match self.start_reply.lock().unwrap().as_ref() {
                Some(StartReply::Pending(reason)) => {
                    info.status = SandboxStatus::Pending;
                    info.pending_reason.clone_from(reason);
                }
                Some(StartReply::Terminated { reason, details }) => {
                    info.status = SandboxStatus::Terminated;
                    info.termination_reason = Some(reason.clone());
                    info.error_details = Some(details.clone());
                }
                None => {}
            }
        }
        Ok(info)
    }
    async fn create_sandbox(
        &self,
        _: &ApiKey,
        request: &CreateSandbox,
    ) -> Result<CreatedSandbox, TensorlakeError> {
        self.call("create_sandbox", &request.name)?;
        let created = self.model().create(request)?;
        self.create_committed.send_replace(true);
        self.hold_create
            .subscribe()
            .wait_for(|held| !*held)
            .await
            .unwrap();
        match self.create_reply.lock().unwrap().take() {
            Some(error) => Err(error),
            None => Ok(created),
        }
    }
    async fn suspend_sandbox(&self, _: &ApiKey, _: &str) -> Result<(), TensorlakeError> {
        unreachable!("builds never suspend")
    }
    async fn resume_sandbox(&self, _: &ApiKey, _: &str) -> Result<(), TensorlakeError> {
        unreachable!("builds never resume")
    }
    async fn terminate_sandbox(&self, _: &ApiKey, sandbox: &str) -> Result<(), TensorlakeError> {
        self.call("terminate_sandbox", sandbox)?;
        self.model().terminate(sandbox)?;
        if self.slow_termination.lock().unwrap().is_some() {
            self.set_status(sandbox, "suspending");
        }
        Ok(())
    }
    async fn create_snapshot(
        &self,
        _: &ApiKey,
        sandbox: &str,
        snapshot_type: SnapshotType,
    ) -> Result<CreatedSnapshot, TensorlakeError> {
        assert_eq!(snapshot_type, SnapshotType::Filesystem);
        self.call("create_snapshot", sandbox)?;
        self.model().snapshot(sandbox, 1)
    }
    async fn get_snapshot(&self, _: &ApiKey, id: &str) -> Result<SnapshotInfo, TensorlakeError> {
        self.call("get_snapshot", id)?;
        self.hang().await;
        self.model().poll_snapshot(id)
    }
    async fn list_snapshots(&self, _: &ApiKey) -> Result<SnapshotList, TensorlakeError> {
        self.call("list_snapshots", "")?;
        Ok(self.model().list_snapshots())
    }
    async fn delete_snapshot(&self, _: &ApiKey, id: &str) -> Result<(), TensorlakeError> {
        let verify = self.verify_retirement.lock().unwrap().clone();
        if let Some(expected) = verify.filter(|expected| expected.retired == id) {
            let state = expected
                .store
                .tensorlake_recipe_row(RECIPE)
                .await
                .unwrap()
                .unwrap()
                .1;
            assert_ne!(
                (expected.replacement)(&state).expect("a replacement is recorded"),
                expected.retired,
                "replacement must be durable before old checkpoint deletion"
            );
            assert!(state.retired_snapshots.contains(&expected.retired));
        }
        self.call("delete_snapshot", id)?;
        self.deleting.notify_one();
        self.hold_delete
            .subscribe()
            .wait_for(|held| !*held)
            .await
            .unwrap();
        if let Some(lost) = self.lost_delete.lock().unwrap().take() {
            if lost.committed {
                self.model().delete_snapshot(id)?;
            }
            if lost.outage {
                self.fail.lock().unwrap().insert(
                    format!("get_snapshot {id}"),
                    TensorlakeError::Transport("lookup unavailable".into()),
                );
            }
            return Err(TensorlakeError::Transport("lost DELETE reply".into()));
        }
        self.model().delete_snapshot(id)
    }
}

/// A sandbox shell that answers from a script per step label, defaulting to
/// success with the e2e fake's stdout. It refuses a sandbox the model does
/// not have running, can hold every command until released, and can plant a
/// snapshot of the sandbox when a given step runs (standing in for a
/// suspend snapshot or a checkpoint the build never recorded).
struct ScriptedShell {
    api: Arc<MemoryApi>,
    answers: StdMutex<HashMap<String, VecDeque<Result<ShellOutput, ShellFailure>>>>,
    calls: StdMutex<Vec<(String, String)>>,
    started: watch::Sender<usize>,
    hold: watch::Sender<bool>,
    plant_on: StdMutex<Option<String>>,
    planted: StdMutex<Vec<String>>,
}

impl ScriptedShell {
    fn new(api: Arc<MemoryApi>) -> Arc<Self> {
        Arc::new(Self {
            api,
            answers: StdMutex::default(),
            calls: StdMutex::default(),
            started: watch::channel(0).0,
            hold: watch::channel(false).0,
            plant_on: StdMutex::default(),
            planted: StdMutex::default(),
        })
    }

    /// Queue `answer` for the next run of `label`.
    fn answer(&self, label: &str, answer: Result<ShellOutput, ShellFailure>) {
        self.answers
            .lock()
            .unwrap()
            .entry(label.into())
            .or_default()
            .push_back(answer);
    }

    fn labels(&self) -> Vec<String> {
        self.calls
            .lock()
            .unwrap()
            .iter()
            .map(|(_, label)| label.clone())
            .collect()
    }

    /// Wait until `count` commands have started.
    async fn started(&self, count: usize) {
        self.started
            .subscribe()
            .wait_for(|started| *started >= count)
            .await
            .unwrap();
    }
}

#[async_trait]
impl SandboxShell for ScriptedShell {
    async fn run(
        &self,
        _: &TensorlakeSshAccess,
        sandbox: &str,
        label: &str,
        _: &str,
        _: Duration,
    ) -> Result<ShellOutput, ShellFailure> {
        self.calls
            .lock()
            .unwrap()
            .push((sandbox.to_string(), label.to_string()));
        self.started.send_modify(|started| *started += 1);
        self.hold.subscribe().wait_for(|held| !*held).await.unwrap();
        if !self.api.model().is_running(sandbox) {
            return Err(ShellFailure::Unreachable(format!(
                "{sandbox} is not running"
            )));
        }
        if self.plant_on.lock().unwrap().as_deref() == Some(label) {
            let mut model = self.api.model();
            let id = model.get(sandbox).unwrap().id;
            let planted = model.plant_snapshot(&id);
            self.planted.lock().unwrap().push(planted);
        }
        let queued = self
            .answers
            .lock()
            .unwrap()
            .get_mut(label)
            .and_then(VecDeque::pop_front);
        queued.unwrap_or_else(|| {
            Ok(ShellOutput {
                stdout: default_stdout(label).to_string(),
            })
        })
    }
}

// ---------------------------------------------------------------------------
// Fixture
// ---------------------------------------------------------------------------

const RECIPE: &str = "rust-dev";

#[path = "prepared_tests.rs"]
mod prepared_tests;

#[path = "snapshot_cleanup_tests.rs"]
mod snapshot_cleanup_tests;

#[path = "build_key_tests.rs"]
mod key_tests;

/// Add host must join Settings' active build and use the resulting snapshot.
/// Asking for it again must reuse it without another billed builder. The
/// first progress callback must name and number the step the shell is
/// holding. That also proves the add is waiting before release.
#[farhelm_testtrace::test]
async fn ensure_snapshot_joins_a_build_and_then_reuses_it() {
    let f = fixture().await;
    f.shell.hold.send_replace(true);
    f.start().await;
    f.shell.started(1).await;
    let frozen = f
        .store
        .tensorlake_recipe_row(RECIPE)
        .await
        .unwrap()
        .unwrap()
        .0;
    let builds = Arc::clone(&f.builds);
    let events = Arc::clone(&f.events);
    let definition = frozen.clone();
    let (observed, mut observation) = watch::channel(String::new());
    let waiting = tokio::spawn(async move {
        builds
            .ensure_snapshot(RECIPE, &definition, events, move |message| {
                observed.send_replace(message);
                std::future::ready(())
            })
            .await
            .unwrap()
    });
    tokio::time::timeout(Duration::from_secs(5), observation.changed())
        .await
        .unwrap_or_else(|_| {
            panic!(
                "no build progress, shell held: {}, calls: {:?}",
                *f.shell.hold.borrow(),
                f.shell.labels()
            )
        })
        .unwrap();
    assert_eq!(
        observation.borrow().as_str(),
        "Building snapshot: connecting and checking the base (step 4 of 9)"
    );
    f.shell.hold.send_replace(false);
    let id = waiting.await.unwrap();
    let reused = f
        .builds
        .ensure_snapshot(RECIPE, &frozen, Arc::clone(&f.events), |_| async {
            panic!("a ready snapshot needs no build progress")
        })
        .await
        .unwrap();
    assert_eq!(id, reused);
    assert_eq!(
        f.api
            .ops()
            .iter()
            .filter(|op| op.starts_with("create_sandbox "))
            .count(),
        1
    );
}

/// Add host gets one error string, so it needs the failed step in that
/// string. Recipes gets the step separately and would show it twice if
/// the saved message included it too.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_build_failure_names_the_step_only_for_the_waiting_setup() {
    let f = fixture().await;
    let (frozen, state) = f
        .store
        .tensorlake_recipe_row(RECIPE)
        .await
        .unwrap()
        .unwrap();
    assert!(state.snapshot.is_none());
    let reason = "E: Unable to locate package nope";
    f.shell.answer(
        "packages",
        Err(ShellFailure::Exited {
            code: 1,
            stderr: reason.into(),
        }),
    );
    let error = f
        .builds
        .ensure_snapshot(RECIPE, &frozen, Arc::clone(&f.events), |_| async {})
        .await
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        format!("Snapshot build failed while installing packages (step 5 of 9): {reason}")
    );
    let failure = f.state().await.last_failure.expect("the build failed");
    assert_eq!(
        (failure.step, failure.message.as_str()),
        (BuildStep::Packages, reason)
    );
}

/// Making a recipe's disk smaller leaves its old snapshot in place, so only a
/// rebuild at the new size can start sandboxes again. Setup's own step that
/// waits for a build must judge that rebuild by its result rather than by the
/// snapshot it replaces. A new Add host plan is refused before it gets that
/// far, but a host registered earlier can still reach this step. Specified:
/// with a built 20 GB snapshot and the disk set to 10 GB, `ensure_snapshot`
/// is refused and starts no build; a rebuild that is running is joined; when
/// it succeeds, the new 10 GB snapshot is returned, the old one is deleted,
/// and no further builder was made.
#[farhelm_testtrace::test]
async fn a_rebuild_on_a_smaller_disk_is_joined_and_then_used() {
    let f = fixture().await;
    f.build().await;
    let old = f.state().await.snapshot.unwrap();
    assert_eq!(old.disk_gb, 20);
    let smaller = f.resize(10).await;
    let refusal = f
        .builds
        .ensure_snapshot(RECIPE, &smaller, Arc::clone(&f.events), |_| async {
            panic!("a refused snapshot starts no build")
        })
        .await
        .unwrap_err();
    assert!(refusal.to_string().contains("can't change"), "{refusal:#}");
    assert_eq!(f.builder_ids().len(), 1);

    let already_started = *f.shell.started.borrow();
    f.shell.hold.send_replace(true);
    f.start().await;
    f.shell.started(already_started + 1).await;
    let builds = Arc::clone(&f.builds);
    let events = Arc::clone(&f.events);
    let definition = smaller.clone();
    let (observed, mut observation) = watch::channel(false);
    let waiting = tokio::spawn(async move {
        builds
            .ensure_snapshot(RECIPE, &definition, events, move |_| {
                observed.send_replace(true);
                std::future::ready(())
            })
            .await
    });
    tokio::time::timeout(Duration::from_secs(5), observation.wait_for(|seen| *seen))
        .await
        .unwrap()
        .unwrap();
    f.shell.hold.send_replace(false);
    let used = waiting.await.unwrap().unwrap();
    f.finish().await;
    let new = f.state().await.snapshot.unwrap();
    assert_ne!(new.id, old.id);
    assert_eq!((used, new.disk_gb), (new.id.clone(), 10));
    assert_eq!(f.snapshot_ids(), [new.id], "the larger snapshot is gone");
    assert_eq!(f.builder_ids().len(), 2, "the rebuild was the only one");
}

/// The joined build can be the one that no longer fits: it started before the
/// disk was made smaller. Taking its snapshot unchecked would hand the
/// provider a disk size it refuses, after the host was registered.
/// Specified: with the disk lowered from 20 GB to 10 GB while the first build
/// runs, `ensure_snapshot` for 10 GB joins that build and is refused once it
/// ends; the finished 20 GB snapshot stays, and no second builder was made.
#[farhelm_testtrace::test]
async fn a_joined_build_too_large_for_the_new_disk_is_refused() {
    let f = fixture().await;
    f.shell.hold.send_replace(true);
    f.start().await;
    f.shell.started(1).await;
    let smaller = f.resize(10).await;
    let builds = Arc::clone(&f.builds);
    let events = Arc::clone(&f.events);
    let (observed, mut observation) = watch::channel(false);
    let waiting = tokio::spawn(async move {
        builds
            .ensure_snapshot(RECIPE, &smaller, events, move |_| {
                observed.send_replace(true);
                std::future::ready(())
            })
            .await
    });
    tokio::time::timeout(Duration::from_secs(5), observation.wait_for(|seen| *seen))
        .await
        .unwrap()
        .unwrap();
    f.shell.hold.send_replace(false);
    let refusal = waiting.await.unwrap().unwrap_err();
    assert!(refusal.to_string().contains("can't change"), "{refusal:#}");
    f.finish().await;
    let built = f
        .state()
        .await
        .snapshot
        .expect("the build itself succeeded");
    assert_eq!(built.disk_gb, 20);
    assert_eq!(f.snapshot_ids(), [built.id]);
    assert_eq!(f.builder_ids().len(), 1, "joined, not started again");
}

/// A rebuild can fail (the packages no longer fit, say), and until one
/// succeeds the old snapshot is all the recipe has: a larger disk makes it
/// usable again at once. Specified: with the disk below the snapshot's, a
/// failed rebuild records its failure and keeps the old snapshot;
/// `ensure_snapshot` still refuses the smaller disk without building; and it
/// returns the old snapshot once the disk is restored.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_failed_smaller_rebuild_keeps_the_old_snapshot_and_the_refusal() {
    let f = fixture().await;
    f.build().await;
    let old = f.state().await.snapshot.unwrap();
    let smaller = f.resize(10).await;
    f.shell.answer(
        "packages",
        Err(ShellFailure::Exited {
            code: 1,
            stderr: "No space left on device".into(),
        }),
    );
    f.build().await;
    let state = f.state().await;
    assert_eq!(state.snapshot, Some(old.clone()));
    assert_eq!(
        state.last_failure.expect("the failure is recorded").message,
        "No space left on device"
    );
    assert_eq!(f.snapshot_ids(), std::slice::from_ref(&old.id));

    let ensure = async |definition: &StoredRecipe| {
        f.builds
            .ensure_snapshot(RECIPE, definition, Arc::clone(&f.events), |_| async {
                panic!("neither answer builds anything")
            })
            .await
    };
    let refusal = ensure(&smaller).await.unwrap_err();
    assert!(refusal.to_string().contains("can't change"), "{refusal:#}");
    let restored = f.resize(20).await;
    assert_eq!(ensure(&restored).await.unwrap(), old.id);
    assert_eq!(f.builder_ids().len(), 2, "only the failed rebuild ran");
}

/// Spec: setup that found no usable snapshot, and meets one when it comes to
/// start the build, uses it and creates no builder. That holds too when a
/// Rebuild failed meanwhile and kept the old snapshot: its failure is not this
/// setup's.
///
/// Why: another build of the recipe can finish between setup's read and its
/// start. Setup used to answer that with a second billed build. The test starts
/// at the step after the read, which is where the other build has then ended.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_snapshot_that_appears_before_setup_starts_its_build_is_used() {
    for rebuild_fails in [false, true] {
        let f = fixture().await;
        f.build().await;
        if rebuild_fails {
            f.shell.answer(
                "packages",
                Err(ShellFailure::Exited {
                    code: 1,
                    stderr: "No space left on device".into(),
                }),
            );
            f.build().await;
        }
        let state = f.state().await;
        assert_eq!(state.last_failure.is_some(), rebuild_fails);
        let builders = f.api.count("create_sandbox");
        let recipe = f.resize(20).await;
        let used = f
            .builds
            .join_or_build_missing(RECIPE, &recipe, Arc::clone(&f.events), &mut |_| async {
                panic!("nothing is built, so there is no progress")
            })
            .await
            .unwrap();
        assert_eq!(used, state.snapshot.unwrap().id);
        assert_eq!(f.api.count("create_sandbox"), builders);
    }
}

struct Fixture {
    _dir: tempfile::TempDir,
    store: HelmStore,
    api: Arc<MemoryApi>,
    shell: Arc<ScriptedShell>,
    builds: Arc<RecipeBuilds>,
    events: Arc<FleetEvents>,
    builder: String,
}

/// Shared catalog admission must reject a Podman-only base before starting any
/// billed work or leaving a pending-create marker. Cached Tensorlake artifacts
/// must not let an unsupported frozen definition bypass that check either.
#[farhelm_testtrace::test]
async fn container_bases_are_refused_before_tensorlake_resource_work() {
    let f = fixture().await;
    let mut save = tests_support::save();
    save.base = RecipeBase::ContainerImage {
        reference: "example.test/team/dev:latest".into(),
        user: "dev".into(),
    };
    let spec = f
        .store
        .update_tensorlake_recipe(RECIPE.into(), save)
        .await
        .unwrap()
        .unwrap();
    assert!(!spec.base.supports(farhelm_proto::ProviderKind::Tensorlake));
    assert!(matches!(
        f.builds.start_or_join(RECIPE, Arc::clone(&f.events)).await,
        Err(StartRefusal::UnsupportedBase)
    ));
    assert_eq!(f.state().await, RecipeState::default());
    f.store
        .update_tensorlake_recipe_state(RECIPE, |_, state| {
            state.snapshot = Some(BuiltSnapshot {
                id: "tensorlake-built".into(),
                ..BuiltSnapshot::default()
            });
        })
        .await
        .unwrap()
        .unwrap();
    assert_eq!(f.state().await.snapshot.unwrap().id, "tensorlake-built");
    assert!(
        f.builds
            .ensure_snapshot(RECIPE, &spec, Arc::clone(&f.events), |_| async {})
            .await
            .is_err()
    );
    assert!(
        f.builds
            .ensure_prepared_snapshot_from_built(RECIPE, &spec, Arc::clone(&f.events), |_| async {})
            .await
            .is_err()
    );
    assert!(
        f.api.ops().is_empty(),
        "unsupported bases must never reach the provider"
    );
    let state = f.state().await;
    assert_eq!(state.snapshot.unwrap().id, "tensorlake-built");
    assert!(state.pending_create_at.is_none());
    assert!(state.prepare_pending_create_at.is_none());
}

/// A store with an API key, a stand-in ssh key on disk (nothing runs ssh),
/// the managed recipe [`RECIPE`], and an engine over the fakes.
async fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let store = HelmStore::open(&dir.path().join("helm.db")).await.unwrap();
    store
        .save_tensorlake_config(SaveSettings {
            api_key: Some("test-key".into()),
            ..SaveSettings::default()
        })
        .await
        .ok()
        .expect("save the API key");
    let tensorlake_dir = dir.path().join("tensorlake");
    std::fs::create_dir_all(tensorlake_dir.join("ssh-key")).unwrap();
    std::fs::write(tensorlake_dir.join("ssh-key/id_ed25519"), "private").unwrap();
    std::fs::write(
        tensorlake_dir.join("ssh-key/id_ed25519.pub"),
        "ssh-ed25519 AAAA test\n",
    )
    .unwrap();
    tests_support::create(&store, RECIPE).await;
    let api = Arc::new(MemoryApi::default());
    let shell = ScriptedShell::new(Arc::clone(&api));
    let builds = Arc::new(RecipeBuilds::new(
        store.clone(),
        api.clone(),
        shell.clone(),
        Some(Arc::new(SshKeyStore::new(tensorlake_dir))),
        BuildTimings::default(),
        Arc::new(super::super::prepared::UnavailablePreparer),
        farhelm_proto::BUILD_VERSION.to_string(),
    ));
    let tag = helm_tag(&store.registry_namespace().await.unwrap());
    Fixture {
        _dir: dir,
        store,
        api,
        shell,
        builds,
        events: Arc::new(FleetEvents::new()),
        builder: builder_name(&tag, RECIPE),
    }
}

impl Fixture {
    async fn start(&self) {
        self.builds
            .start_or_join(RECIPE, Arc::clone(&self.events))
            .await
            .expect("the build starts");
    }

    /// Wait for the recipe's running build, if any, to end.
    async fn finish(&self) {
        let task = self
            .builds
            .registry()
            .active
            .get(RECIPE)
            .and_then(|active| active.task.lock().unwrap().take());
        if let Some(task) = task {
            task.await.unwrap();
        }
    }

    async fn build(&self) {
        self.start().await;
        self.finish().await;
    }

    /// Save the recipe with a disk of `disk_gb`, changing nothing else, and
    /// return the definition a new host would then freeze.
    async fn resize(&self, disk_gb: u32) -> StoredRecipe {
        let mut save = tests_support::save();
        save.size.as_mut().unwrap().disk_gb = disk_gb;
        self.store
            .update_tensorlake_recipe(RECIPE.into(), save)
            .await
            .unwrap()
            .unwrap()
    }

    async fn state(&self) -> RecipeState {
        self.store
            .tensorlake_recipe_row(RECIPE)
            .await
            .unwrap()
            .unwrap()
            .1
    }

    /// Plant recorded state as if the saved key had made all of it. A test
    /// about another or an unknown key uses [`Self::set_state_as_is`].
    async fn set_state(&self, change: impl FnOnce(&mut RecipeState) + Send + 'static) {
        self.set_state_as_is(|state| {
            change(state);
            state.record_as_made_with(&crate::tensorlake::reach::fingerprint_of("test-key"));
        })
        .await;
    }

    async fn set_state_as_is(&self, change: impl FnOnce(&mut RecipeState) + Send + 'static) {
        self.store
            .update_tensorlake_recipe_state(RECIPE, move |_, state| change(state))
            .await
            .unwrap()
            .unwrap();
    }

    /// Check what clients see, including interrupted work that has no live
    /// task and therefore can't be observed through its progress channel.
    async fn build_view(&self) -> BuildView {
        self.builds
            .account_view(RECIPE, &self.state().await)
            .0
            .build
    }

    /// Give the still-running machine an extra snapshot that Farhelm
    /// hasn't recorded as its own, and let another recipe depend on it.
    async fn save_machine_snapshot_as_base(&self, id: &str) -> String {
        assert!(self.api.model().is_running(id));
        let base = self.api.model().plant_snapshot(id);
        tests_support::create_on_snapshot(&self.store, "from-machine", &base).await;
        base
    }

    /// The sandbox IDs the model has under the builder's name.
    fn builder_ids(&self) -> Vec<String> {
        self.api
            .model()
            .sandboxes
            .iter()
            .filter(|s| s.name.as_deref() == Some(self.builder.as_str()))
            .map(|s| s.id.clone())
            .collect()
    }

    fn snapshot_ids(&self) -> Vec<String> {
        self.api
            .model()
            .snapshots
            .iter()
            .map(|s| s.id.clone())
            .collect()
    }
}

/// A seeded sandbox the model knows; `name` may be anything, `status` is
/// `running` or `terminated`.
fn seed_sandbox(model: &mut FakeModel, id: &str, name: &str, status: &str) {
    model.sandboxes.push(FakeSandbox {
        id: id.into(),
        name: Some(name.into()),
        status: status.into(),
        image: Some(TENSORLAKE_BASE_IMAGE.into()),
        snapshot_id: None,
        resources: Resources {
            cpus: 2.0,
            memory_mb: 4096,
            disk_mb: 20480,
        },
        timeout_secs: BUILDER_IDLE_TIMEOUT_SECS,
        auto_resume: false,
    });
}

// ---------------------------------------------------------------------------
// Names
// ---------------------------------------------------------------------------

/// Spec: a builder is `farhelm-build-<tag>-<recipe>`, at most 63 bytes for
/// the longest tag and recipe name, never exactly 21 letters and digits
/// (Tensorlake refuses that shape, which is an ID's), and never in the
/// Tensorlake test harness's `farhelm-sbx-` namespace.
///
/// Why: the name is the builder's identity across crashes and the orphan
/// list's attribution; a name Tensorlake refuses would fail every build, and
/// one in the harness's namespace would let the two mistake each other's
/// sandboxes.
#[farhelm_testtrace::test]
fn builder_names_fit_tensorlakes_rules_and_stay_out_of_the_harness_namespace() {
    let longest = builder_name("zzzz", &"r".repeat(32));
    assert_eq!(longest.len(), 51);
    assert!(longest.len() <= 63);
    let short = builder_name("k7q2", "a");
    assert_eq!(short, "farhelm-build-k7q2-a");
    for name in [&longest, &short] {
        assert!(!(name.len() == 21 && name.bytes().all(|b| b.is_ascii_alphanumeric())));
        assert!(!name.starts_with("farhelm-sbx-"));
    }
}

// ---------------------------------------------------------------------------
// The engine
// ---------------------------------------------------------------------------

/// Spec: a build looks for leftovers, creates the builder from the base
/// image with the recipe's size, a 900-second idle timeout and
/// `auto_resume` off, runs ready, packages, claude, codex and prepare in that
/// order against the builder's name, snapshots it, and on completion
/// records the snapshot (with the agents' version lines, packages and disk),
/// terminates the builder and deletes nothing it records; the state ends
/// with no builder, no build running and no failure.
///
/// Why: this is the happy path every Rebuild takes; the create request is
/// what bills, and the end state is the promise that nothing but the
/// recorded snapshot is left.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_build_records_its_snapshot_and_leaves_nothing_else_billing() {
    let f = fixture().await;
    f.build().await;
    let state = f.state().await;
    let snapshot = state.snapshot.clone().expect("a snapshot is recorded");
    assert_eq!(
        (
            snapshot.base.clone(),
            snapshot.disk_gb,
            snapshot.packages.clone(),
            snapshot.claude_version.as_deref(),
            snapshot.codex_version.as_deref(),
        ),
        (
            RecipeBase::ManagedUbuntu,
            20,
            vec!["git".to_string(), "ripgrep".to_string()],
            Some("1.0.0 (Claude Code)"),
            Some("codex-cli 0.1.0"),
        )
    );
    assert_eq!(
        (
            state.builder_sandbox_id,
            state.build_started_at,
            state.last_failure,
            state.retired_snapshots
        ),
        (None, None, None, vec![])
    );
    let model = f.api.model().clone();
    let [builder] = &model.sandboxes[..] else {
        panic!("one builder: {:?}", model.sandboxes);
    };
    assert_eq!(builder.name.as_deref(), Some(f.builder.as_str()));
    assert_eq!(builder.image.as_deref(), Some(TENSORLAKE_BASE_IMAGE));
    assert_eq!(
        builder.resources,
        Resources {
            cpus: 2.0,
            memory_mb: 4096,
            disk_mb: 20480
        }
    );
    assert_eq!((builder.timeout_secs, builder.auto_resume), (900, false));
    assert_eq!(builder.status, "terminated");
    assert_eq!(f.snapshot_ids(), std::slice::from_ref(&snapshot.id));
    assert_eq!(
        f.shell.labels(),
        ["ready", "packages", "claude", "codex", "prepare"]
    );
    assert!(
        f.shell
            .calls
            .lock()
            .unwrap()
            .iter()
            .all(|(sandbox, _)| *sandbox == f.builder)
    );
    assert!(
        f.api.position(&format!("get_snapshot {}", snapshot.id))
            < f.api.position(&format!("terminate_sandbox {}", builder.id))
    );
    assert_eq!(f.build_view().await, BuildView::Idle);
    assert!(
        !f.builds.account_view(RECIPE, &f.state().await).1,
        "nothing awaits cleanup"
    );
}

/// Every base starts the builder from exactly the selected image or snapshot
/// and runs the same package and official-agent layers. Snapshot provenance
/// must describe what was built so later recipe edits can be shown as stale.
#[farhelm_testtrace::test(start_paused = true)]
async fn all_bases_build_their_selected_source_and_record_the_layers() {
    for choice in 0..3 {
        let f = fixture().await;
        let users_snapshot = f.api.model().plant_snapshot("usersbuilder");
        let base = match choice {
            0 => RecipeBase::ManagedUbuntu,
            1 => RecipeBase::TensorlakeImage {
                image: "team/base".into(),
            },
            _ => RecipeBase::TensorlakeSnapshot {
                snapshot_id: users_snapshot.clone(),
            },
        };
        let mut save = tests_support::save();
        save.base = base.clone();
        save.packages = if choice == 1 {
            vec![]
        } else {
            vec!["jq".into()]
        };
        let packages = save.packages.clone();
        f.store
            .update_tensorlake_recipe(RECIPE.into(), save)
            .await
            .unwrap()
            .unwrap();
        f.build().await;
        let built = f
            .state()
            .await
            .snapshot
            .expect("every base produces a snapshot");
        assert_eq!(built.base, base);
        assert_eq!(built.packages, packages);
        assert!(built.claude_version.is_some() && built.codex_version.is_some());
        assert_eq!(
            f.shell.labels(),
            ["ready", "packages", "claude", "codex", "prepare"]
        );
        let model = f.api.model();
        let builder = &model.sandboxes[0];
        match base {
            RecipeBase::ManagedUbuntu => {
                assert_eq!(builder.image.as_deref(), Some(TENSORLAKE_BASE_IMAGE))
            }
            RecipeBase::TensorlakeImage { image } => assert_eq!(builder.image, Some(image)),
            RecipeBase::TensorlakeSnapshot { snapshot_id } => {
                assert_eq!(builder.snapshot_id, Some(snapshot_id))
            }
            RecipeBase::ContainerImage { .. } => {
                panic!("the fixture only selects Tensorlake bases")
            }
        }
        assert_eq!(builder.status, "terminated");
        assert!(
            model
                .snapshots
                .iter()
                .any(|snapshot| snapshot.id == users_snapshot),
            "the user's base is never cleanup-owned"
        );
    }
}

/// A save racing a build cannot relabel its filesystem. The completed result
/// keeps the frozen base and package layer, and an explicit rebuild catches up
/// to the edited definition and only then deletes the previous result.
#[farhelm_testtrace::test(start_paused = true)]
async fn edits_during_build_keep_frozen_provenance_until_rebuilt() {
    let f = fixture().await;
    f.shell.hold.send_replace(true);
    f.start().await;
    f.shell.started(1).await;
    let mut save = tests_support::save();
    save.base = RecipeBase::TensorlakeImage {
        image: "team/next".into(),
    };
    save.packages = vec!["jq".into()];
    f.store
        .update_tensorlake_recipe(RECIPE.into(), save)
        .await
        .unwrap()
        .unwrap();
    f.shell.hold.send_replace(false);
    f.finish().await;
    let previous = f.state().await.snapshot.unwrap();
    assert_eq!(previous.base, RecipeBase::ManagedUbuntu);
    assert_eq!(previous.packages, vec!["git", "ripgrep"]);
    let (spec, _) = f
        .store
        .tensorlake_recipe_row(RECIPE)
        .await
        .unwrap()
        .unwrap();
    assert_ne!(spec.base, previous.base);
    assert_ne!(spec.packages, previous.packages);
    f.build().await;
    let rebuilt = f.state().await.snapshot.unwrap();
    assert_eq!(rebuilt.base, spec.base);
    assert_eq!(rebuilt.packages, spec.packages);
    assert_ne!(rebuilt.id, previous.id);
    assert!(!f.snapshot_ids().contains(&previous.id));
}

/// A failed requirement check must reach neither packages nor either agent
/// installer. The failure remains on the existing step and the builder is swept,
/// while any earlier ready snapshot stays usable.
#[farhelm_testtrace::test(start_paused = true)]
async fn base_requirement_failures_stop_before_installing_and_keep_the_old_snapshot() {
    for requirement in ["systemd", "sudo", "apt", "bash", "curl", "git"] {
        let f = fixture().await;
        let old = f.api.model().plant_snapshot("oldbuilder");
        let id = old.clone();
        f.set_state(move |state| {
            state.snapshot = Some(BuiltSnapshot {
                id,
                ..Default::default()
            })
        })
        .await;
        f.shell.answer(
            "ready",
            Err(ShellFailure::Exited {
                code: 1,
                stderr: format!("missing {requirement}"),
            }),
        );
        f.build().await;
        let state = f.state().await;
        let failure = state.last_failure.unwrap();
        assert_eq!(failure.step, BuildStep::Connecting);
        assert!(failure.message.contains(requirement));
        assert_eq!(f.shell.labels(), ["ready"]);
        assert_eq!(state.snapshot.unwrap().id, old);
        assert!(f.api.model().live_sandboxes().is_empty());
    }
}

/// Spec: a rebuild records its new snapshot and only then deletes the old
/// one; the old one is gone from Tensorlake and from the state.
///
/// Why: "Rebuild snapshot" swaps snapshots; deleting the old one first would
/// leave the recipe with none if the build then failed, and keeping it would
/// bill forever. The fake reads the stored recipe inside the delete call,
/// since the finished build looks the same in either order.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_rebuild_deletes_the_old_snapshot_only_after_recording_the_new_one() {
    let f = fixture().await;
    f.build().await;
    let old = f.state().await.snapshot.unwrap().id;
    *f.api.verify_retirement.lock().unwrap() = Some(Retirement {
        store: f.store.clone(),
        retired: old.clone(),
        replacement: |state| state.snapshot.as_ref().map(|built| built.id.as_str()),
    });
    f.build().await;
    let state = f.state().await;
    let new = state.snapshot.unwrap().id;
    assert_ne!(old, new);
    assert!(state.retired_snapshots.is_empty());
    assert_eq!(f.snapshot_ids(), std::slice::from_ref(&new));
    let second_builder = f.builder_ids()[1].clone();
    assert!(
        f.api.position(&format!("get_snapshot {new}"))
            < f.api.position(&format!("delete_snapshot {old}"))
    );
    assert!(
        f.api
            .position(&format!("terminate_sandbox {second_builder}"))
            < f.api.position(&format!("delete_snapshot {old}")),
        "the old snapshot goes after the swap, at the end of the build"
    );
}

/// Spec: when a step fails, the builder is terminated, its snapshots are
/// deleted, the failure is recorded with its step and the script's message,
/// and the recipe's previous snapshot is untouched.
///
/// Why: a failed Rebuild must leave existing and new hosts on the old
/// snapshot, must show the user why, and must not leave the failed builder
/// or its checkpoints billing.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_failed_step_cleans_up_and_keeps_the_previous_snapshot() {
    let f = fixture().await;
    f.build().await;
    let previous = f.state().await.snapshot.unwrap();
    *f.shell.plant_on.lock().unwrap() = Some("packages".into());
    f.shell.answer(
        "packages",
        Err(ShellFailure::Exited {
            code: 1,
            stderr: "E: Unable to locate package nope".into(),
        }),
    );
    f.build().await;
    let state = f.state().await;
    assert_eq!(state.snapshot, Some(previous.clone()));
    let failure = state.last_failure.clone().expect("the failure is recorded");
    assert_eq!(failure.step, BuildStep::Packages);
    assert_eq!(failure.message, "E: Unable to locate package nope");
    assert_eq!(
        (state.builder_sandbox_id, state.build_started_at),
        (None, None)
    );
    let failed_builder = f.builder_ids()[1].clone();
    assert_eq!(
        f.api.model().get(&failed_builder).unwrap().status,
        SandboxStatus::Terminated
    );
    let planted = f.shell.planted.lock().unwrap()[0].clone();
    assert!(
        !f.snapshot_ids().contains(&planted),
        "the builder's snapshot was swept"
    );
    assert_eq!(f.snapshot_ids(), [previous.id]);
    assert!(matches!(
        f.build_view().await,
        BuildView::Failed {
            step: BuildStep::Packages,
            ..
        }
    ));
}

/// A builder can have snapshots besides the output Farhelm records.
/// Whether the build succeeds or fails, a base chosen while the builder
/// was running survives cleanup without keeping the machine listed.
#[farhelm_testtrace::test(start_paused = true)]
async fn builder_cleanup_keeps_a_base_on_success_and_failure() {
    for fails in [false, true] {
        let f = fixture().await;
        f.shell.hold.send_replace(true);
        if fails {
            f.shell.answer(
                "packages",
                Err(ShellFailure::Exited {
                    code: 1,
                    stderr: "package unavailable".into(),
                }),
            );
        }
        f.start().await;
        tokio::time::timeout(FINISH_WINDOW, f.shell.started(1))
            .await
            .unwrap_or_else(|_| panic!("builder never reached the shell: {:?}", f.api.ops()));
        let id = f.state().await.builder_sandbox_id.unwrap();
        let base = f.save_machine_snapshot_as_base(&id).await;
        f.shell.hold.send_replace(false);
        f.finish().await;
        let state = f.state().await;
        assert_eq!(state.snapshot.is_some(), !fails);
        assert_eq!(
            state.last_failure.map(|failure| failure.step),
            fails.then_some(BuildStep::Packages)
        );
        assert!(state.builder_sandbox_id.is_none());
        assert_eq!(
            f.api.model().get(&id).unwrap().status,
            SandboxStatus::Terminated
        );
        assert!(f.snapshot_ids().contains(&base));
    }
}

/// A retired snapshot is still owned, so it cannot be a new base. It must
/// nevertheless go with its builder even if an earlier deletion failed.
/// The first failure keeps the machine recorded for a retry.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_builder_sweep_continues_after_failure_and_deletes_retired_snapshots() {
    let f = fixture().await;
    let id = "oldbuilder00000000001";
    seed_sandbox(&mut f.api.model(), id, &f.builder, "running");
    let first = f.api.model().plant_snapshot(id);
    let retired = f.api.model().plant_snapshot(id);
    f.set_state(move |state| {
        state.builder_sandbox_id = Some(id.into());
        state.retired_snapshots = vec![retired];
    })
    .await;
    let error = TensorlakeError::Transport("lost answer".into());
    f.api
        .fail_once(&format!("delete_snapshot {first}"), error.clone());
    let key = ApiKey::new("test-key".into());
    assert_eq!(
        f.builds.sweep_owned_sandbox(RECIPE, &key, id, None).await,
        Err(Unsettled::Failed(error))
    );
    assert_eq!(f.snapshot_ids(), [first]);
    assert_eq!(f.state().await.builder_sandbox_id.as_deref(), Some(id));
}

/// Spec: a build first sweeps a builder the state records but that cannot
/// be found by name (terminated): its suspend snapshot and an unrecorded
/// checkpoint are deleted, while another recipe's recorded snapshot taken
/// from that same sandbox is kept; the record is cleared.
///
/// Why: this is the crash between terminating a builder and sweeping its
/// snapshots, the reason the builder's ID is persisted at all; and the keep
/// set is what stops a sweep from deleting a snapshot a recipe relies on.
#[farhelm_testtrace::test(start_paused = true)]
async fn recovery_sweeps_a_recorded_builder_and_keeps_recorded_snapshots() {
    let f = fixture().await;
    tests_support::create(&f.store, "py-data").await;
    let (suspend, checkpoint, recorded) = {
        let mut model = f.api.model();
        seed_sandbox(&mut model, "oldbuilder00000000001", "renamed", "terminated");
        (
            model.plant_snapshot("oldbuilder00000000001"),
            model.plant_snapshot("oldbuilder00000000001"),
            model.plant_snapshot("oldbuilder00000000001"),
        )
    };
    f.set_state(|state| state.builder_sandbox_id = Some("oldbuilder00000000001".into()))
        .await;
    let kept = recorded.clone();
    f.store
        .update_tensorlake_recipe_state("py-data", move |_, state| {
            state.snapshot = Some(BuiltSnapshot {
                id: kept,
                ..BuiltSnapshot::default()
            });
        })
        .await
        .unwrap();
    f.build().await;
    let snapshots = f.snapshot_ids();
    assert!(!snapshots.contains(&suspend) && !snapshots.contains(&checkpoint));
    assert!(
        snapshots.contains(&recorded),
        "another recipe's snapshot is kept"
    );
    assert!(
        f.api.position("terminate_sandbox oldbuilder00000000001")
            < f.api.position(&format!("create_sandbox {}", f.builder))
    );
    let state = f.state().await;
    assert_eq!(state.builder_sandbox_id, None);
    assert!(state.snapshot.is_some());
}

/// Spec: an outstanding create recovers its builder by name after a crash
/// before the ID was persisted, and sweeps it before the next create.
///
/// Why: the pending marker attributes that lost response to this recipe;
/// the name alone must never authorize deleting a colliding sandbox.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_leftover_found_only_by_name_is_swept_before_the_create() {
    let f = fixture().await;
    let leftover_snapshot = {
        let mut model = f.api.model();
        seed_sandbox(&mut model, "leftover0000000000001", &f.builder, "running");
        model.plant_snapshot("leftover0000000000001")
    };
    f.set_state(|state| state.pending_create_at = Some(now_secs()))
        .await;
    assert!(f.state().await.pending_create_at.is_some());
    f.build().await;
    assert_eq!(
        f.api.model().get("leftover0000000000001").unwrap().status,
        SandboxStatus::Terminated
    );
    assert!(!f.snapshot_ids().contains(&leftover_snapshot));
    assert!(
        f.api.position("terminate_sandbox leftover0000000000001")
            < f.api.position(&format!("create_sandbox {}", f.builder))
    );
    assert!(f.state().await.snapshot.is_some());
}

/// A fresh build must refuse an occupied name without modifying its sandbox
/// or snapshots. Its own persisted start is progress, not proof of a create;
/// treating it as ownership would defeat the check on every ordinary build.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_new_build_leaves_an_unrequested_same_name_sandbox_untouched() {
    let f = fixture().await;
    let before = {
        let mut model = f.api.model();
        seed_sandbox(&mut model, "foreign00000000000001", &f.builder, "running");
        model.plant_snapshot("foreign00000000000001");
        model.clone()
    };
    let state = f.state().await;
    assert!(state.build_started_at.is_none());
    assert!(state.builder_sandbox_id.is_none() && state.pending_create_at.is_none());
    assert_eq!(
        f.api.model().get(&f.builder).unwrap().status,
        SandboxStatus::Running
    );

    f.build().await;

    let state = f.state().await;
    let failure = state
        .last_failure
        .as_ref()
        .expect("the occupied name refuses the build");
    assert_eq!(failure.step, BuildStep::Cleaning);
    assert!(failure.message.contains(&f.builder), "{failure:?}");
    assert!(
        failure.message.contains("remove it in Tensorlake"),
        "{failure:?}"
    );
    assert!(state.builder_sandbox_id.is_none() && state.pending_create_at.is_none());
    assert!(state.snapshot.is_none());
    assert_eq!(*f.api.model(), before);
    let calls = f.api.ops();
    assert!(!calls.is_empty(), "the name was checked before refusal");
    assert!(
        calls
            .iter()
            .all(|op| op == &format!("get_sandbox {}", f.builder)),
        "{calls:?}"
    );
    assert!(f.shell.labels().is_empty());
}

/// An interrupted start without an ID or pending create permits deleting
/// the recipe row, but no vendor call. Older state or power loss can leave
/// this shape; guessing ownership from its name would destroy another helm's
/// builder and its snapshots.
#[farhelm_testtrace::test(start_paused = true)]
async fn deleting_an_interrupted_start_leaves_an_unrequested_builder_untouched() {
    let f = fixture().await;
    let before = {
        let mut model = f.api.model();
        seed_sandbox(&mut model, "foreign00000000000001", &f.builder, "running");
        model.plant_snapshot("foreign00000000000001");
        model.clone()
    };
    f.set_state(|state| state.build_started_at = Some(now_secs()))
        .await;
    let state = f.state().await;
    assert!(state.needs_cleanup() && state.build_started_at.is_some());
    assert!(state.builder_sandbox_id.is_none() && state.pending_create_at.is_none());
    assert_eq!(
        f.api.model().get(&f.builder).unwrap().status,
        SandboxStatus::Running
    );

    let guard = f
        .builds
        .clean_for_delete(RECIPE)
        .await
        .expect("only progress needs clearing");

    assert!(!f.state().await.needs_cleanup());
    assert_eq!(
        f.store
            .delete_tensorlake_recipe(RECIPE.into())
            .await
            .unwrap(),
        Ok(())
    );
    assert!(f.api.ops().is_empty(), "{:?}", f.api.ops());
    assert_eq!(*f.api.model(), before);
    drop(guard);
}

/// A saved ID authorizes sweeping that builder's leftovers, not adopting a
/// different sandbox now at its old name. Otherwise the post-sweep lookup
/// would silently turn legitimate cleanup into another helm's data loss.
#[farhelm_testtrace::test(start_paused = true)]
async fn sweeping_a_saved_builder_does_not_adopt_a_different_name_occupant() {
    let f = fixture().await;
    let expected = {
        let mut model = f.api.model();
        seed_sandbox(
            &mut model,
            "oldbuilder00000000001",
            "old-builder",
            "terminated",
        );
        let old_snapshot = model.plant_snapshot("oldbuilder00000000001");
        seed_sandbox(&mut model, "foreign00000000000001", &f.builder, "running");
        model.plant_snapshot("foreign00000000000001");
        let mut expected = model.clone();
        expected
            .snapshots
            .retain(|snapshot| snapshot.id != old_snapshot);
        expected
    };
    f.set_state(|state| state.builder_sandbox_id = Some("oldbuilder00000000001".into()))
        .await;
    let state = f.state().await;
    assert_eq!(
        state.builder_sandbox_id.as_deref(),
        Some("oldbuilder00000000001")
    );
    assert!(state.pending_create_at.is_none());
    assert_eq!(
        f.api.model().get(&f.builder).unwrap().id,
        "foreign00000000000001"
    );

    f.build().await;

    let state = f.state().await;
    assert_eq!(
        state.last_failure.as_ref().unwrap().step,
        BuildStep::Cleaning
    );
    assert!(state.builder_sandbox_id.is_none() && state.pending_create_at.is_none());
    assert!(state.snapshot.is_none());
    assert_eq!(*f.api.model(), expected);
    let calls = f.api.ops();
    assert!(calls.contains(&"terminate_sandbox oldbuilder00000000001".into()));
    assert!(!calls.contains(&"terminate_sandbox foreign00000000000001".into()));
    assert!(
        !calls.iter().any(|op| op.starts_with("create_sandbox ")),
        "{calls:?}"
    );
    assert!(f.shell.labels().is_empty());
}

/// Spec: a retired snapshot whose deletion fails stays listed and the view
/// says cleanup is pending, without failing the build; a later build retries
/// it; one Tensorlake no longer has counts as deleted.
///
/// Why: no path may forget a billed snapshot, and a transient Tensorlake
/// failure must not block building.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_retired_snapshot_that_cannot_be_deleted_stays_listed_and_is_retried() {
    let f = fixture().await;
    let stuck = f.api.model().plant_snapshot("whatever000000000001");
    let retired = vec!["alreadygone000000001".to_string(), stuck.clone()];
    f.set_state(move |state| state.retired_snapshots = retired)
        .await;
    f.api.fail.lock().unwrap().insert(
        format!("delete_snapshot {stuck}"),
        TensorlakeError::Status {
            status: 500,
            message: "try later".into(),
        },
    );
    f.build().await;
    let state = f.state().await;
    assert!(state.snapshot.is_some(), "the build itself succeeded");
    assert_eq!(state.retired_snapshots, std::slice::from_ref(&stuck));
    assert!(
        f.builds.account_view(RECIPE, &state).1,
        "cleanup is pending"
    );
    f.api.fail.lock().unwrap().clear();
    f.build().await;
    assert!(f.state().await.retired_snapshots.is_empty());
    assert!(!f.snapshot_ids().contains(&stuck));
}

/// Spec: starting a build while one runs joins it: one builder is created,
/// and the view shows the running step until it ends.
///
/// Why: Build, Rebuild and Retry are the same route and the user (or two
/// clients) may click twice; two builders would bill twice and race on the
/// recipe's state.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_second_start_joins_the_running_build() {
    let f = fixture().await;
    f.shell.hold.send_replace(true);
    f.start().await;
    f.shell.started(1).await;
    f.start().await;
    assert!(matches!(
        f.build_view().await,
        BuildView::Building {
            step: BuildStep::Connecting,
            ..
        }
    ));
    f.shell.hold.send_replace(false);
    f.finish().await;
    let creates = f
        .api
        .ops()
        .iter()
        .filter(|op| op.starts_with("create_sandbox"))
        .count();
    assert_eq!(creates, 1);
    assert!(f.state().await.snapshot.is_some());
}

/// Spec: a request to build only a missing snapshot starts the first build,
/// joins one that is running, starts over after a failure, and starts nothing
/// once the recipe has a snapshot. An ordinary request still rebuilds.
///
/// Why: the launcher offers Build on a view that can be older than a build
/// Settings has just finished. That press must not buy a second build and
/// retire the snapshot the first one produced.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_build_of_only_a_missing_snapshot_never_replaces_one() {
    let f = fixture().await;
    let missing = || f.builds.build_missing(RECIPE, Arc::clone(&f.events));
    let creates = || {
        f.api
            .ops()
            .iter()
            .filter(|op| op.starts_with("create_sandbox"))
            .count()
    };
    f.shell.answer(
        "packages",
        Err(ShellFailure::Unreachable("no route".into())),
    );
    assert_eq!(missing().await.unwrap(), BuildStart::Running);
    f.finish().await;
    assert!(matches!(f.build_view().await, BuildView::Failed { .. }));
    assert_eq!(creates(), 1);

    f.shell.hold.send_replace(true);
    assert_eq!(missing().await.unwrap(), BuildStart::Running);
    f.shell.started(f.shell.labels().len() + 1).await;
    assert_eq!(missing().await.unwrap(), BuildStart::Running);
    f.shell.hold.send_replace(false);
    f.finish().await;
    assert_eq!(creates(), 2, "the second request joined the retry");
    let built = f.state().await.snapshot.expect("the retry built it");

    assert_eq!(missing().await.unwrap(), BuildStart::AlreadyBuilt);
    assert!(!f.builds.is_building(RECIPE));
    assert_eq!(creates(), 2);
    assert_eq!(f.state().await.snapshot, Some(built.clone()));

    f.build().await;
    assert_eq!(creates(), 3);
    assert_ne!(f.state().await.snapshot, Some(built));
}

/// Spec: a build admitted for a missing snapshot stops before any provider
/// call, and leaves the recipe's state alone, if the recipe has a snapshot by
/// the time the build owns the recipe.
///
/// Why: another build can start and finish between the request's read of the
/// recipe and its admission. The request's own check cannot see that, and what
/// follows bills. Running the job directly pins that order without a race.
#[farhelm_testtrace::test(start_paused = true)]
async fn an_admitted_build_stops_when_the_missing_snapshot_appeared() {
    let f = fixture().await;
    f.build().await;
    let (before, ops) = (f.state().await, f.api.ops());
    assert!(
        before.snapshot.is_some(),
        "the recipe already has a snapshot"
    );
    // Keep the sender for the whole run. A build whose sender is gone reads
    // that as a delete's cancellation and stops at its first provider wait,
    // which would hide a missing check.
    let (_cancel, cancel) = watch::channel(false);
    let recipe = f
        .store
        .tensorlake_recipe_row(RECIPE)
        .await
        .unwrap()
        .unwrap()
        .0;
    let started_at = now_secs();
    let context = BuildContext {
        recipe: RECIPE.into(),
        builder: f.builder.clone(),
        key: f.builds.api_key().await.unwrap().unwrap(),
        access: f.builds.ssh_access().await.unwrap(),
        size: recipe.sandbox_size().unwrap(),
        base: recipe.base,
        packages: recipe.packages,
        events: Arc::clone(&f.events),
        progress: watch::channel(Progress {
            step: BuildStep::Cleaning,
            started_at,
        })
        .0,
        cancel,
        started_at,
        intent: BuildIntent::OnlyMissing,
    };
    f.builds.run(&context).await;
    assert_eq!(f.api.ops(), ops, "nothing reached Tensorlake");
    assert_eq!(f.state().await, before);
}

/// Spec: cleaning up for a delete during a build cancels it at its current
/// wait, terminates the builder it had recorded, sweeps its snapshots,
/// deletes the recipe's snapshot, clears every record, and keeps new builds
/// out until the guard is dropped; the store then deletes the row.
///
/// Why: deleting a recipe must not leave a builder billing, and a build
/// started between the cleanup and the row's deletion would create
/// resources nothing records.
#[farhelm_testtrace::test(start_paused = true)]
async fn deleting_during_a_build_cancels_it_and_cleans_up() {
    let f = fixture().await;
    f.build().await;
    let previous = f.state().await.snapshot.unwrap().id;
    f.shell.hold.send_replace(true);
    f.start().await;
    f.shell.started(6).await;
    let builder = f
        .state()
        .await
        .builder_sandbox_id
        .expect("the builder is recorded");
    let guard = f
        .builds
        .clean_for_delete(RECIPE)
        .await
        .expect("the cleanup succeeds");
    assert!(matches!(
        f.builds.start_or_join(RECIPE, Arc::clone(&f.events)).await,
        Err(StartRefusal::Deleting)
    ));
    assert!(!f.builds.is_building(RECIPE));
    assert_eq!(
        f.api.model().get(&builder).unwrap().status,
        SandboxStatus::Terminated
    );
    assert!(f.snapshot_ids().is_empty(), "{:?}", f.snapshot_ids());
    assert!(!f.snapshot_ids().contains(&previous));
    assert!(!f.state().await.needs_cleanup(), "{:?}", f.state().await);
    assert_eq!(
        f.shell.labels().len(),
        6,
        "the held command was the last one"
    );
    assert_eq!(
        f.store
            .delete_tensorlake_recipe(RECIPE.into())
            .await
            .unwrap(),
        Ok(())
    );
    drop(guard);
}

/// Spec: the store refuses to delete a recipe whose state records a
/// snapshot, a builder, a retired snapshot or an unfinished build.
///
/// Why: the row is the only record of those IDs; deleting it first would
/// leave them billing with nothing that knows them.
#[farhelm_testtrace::test(start_paused = true)]
async fn the_store_refuses_to_forget_a_recipe_with_billed_resources() {
    let f = fixture().await;
    let states: [fn(&mut RecipeState); 4] = [
        |s| s.snapshot = Some(BuiltSnapshot::default()),
        |s| s.builder_sandbox_id = Some("b".into()),
        |s| s.retired_snapshots = vec!["r".into()],
        |s| s.build_started_at = Some(1),
    ];
    for set in states {
        f.set_state(move |state| {
            *state = RecipeState::default();
            set(state);
        })
        .await;
        assert_eq!(
            f.store
                .delete_tensorlake_recipe(RECIPE.into())
                .await
                .unwrap(),
            Err(crate::environment::recipes::Refusal::Cleanup(vec![
                farhelm_proto::ProviderKind::Tensorlake
            ]))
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
}

/// Spec: changing base preserves the current snapshot until a successful
/// replacement build, just as changing packages does.
///
/// Why: an edit must not remove a usable snapshot or hide billed ownership.
#[farhelm_testtrace::test(start_paused = true)]
async fn switching_to_an_image_keeps_the_snapshot_until_rebuilt() {
    let f = fixture().await;
    f.set_state(|state| {
        state.snapshot = Some(BuiltSnapshot {
            id: "snap1".into(),
            ..BuiltSnapshot::default()
        })
    })
    .await;
    let mut save = tests_support::save();
    save.size.as_mut().unwrap().cpus = 4;
    f.store
        .update_tensorlake_recipe(RECIPE.into(), save.clone())
        .await
        .unwrap()
        .ok()
        .unwrap();
    assert!(f.state().await.snapshot.is_some());
    save.base = RecipeBase::TensorlakeImage {
        image: "team-base".into(),
    };
    f.store
        .update_tensorlake_recipe(RECIPE.into(), save)
        .await
        .unwrap()
        .ok()
        .unwrap();
    let state = f.state().await;
    assert_eq!(state.snapshot.unwrap().id, "snap1");
    assert!(state.retired_snapshots.is_empty());
}

/// Spec: a recorded `build_started_at` with no live build reads as
/// interrupted; with a recorded failure and no start it reads as failed.
///
/// Why: nothing reconciles at helm start, so the view is the only place a
/// build cut short by a restart becomes visible, with Retry.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_build_cut_short_by_a_restart_reads_as_interrupted() {
    let f = fixture().await;
    f.set_state(|state| {
        state.build_started_at = Some(5);
        state.builder_sandbox_id = Some("b".into());
    })
    .await;
    assert_eq!(
        f.build_view().await,
        BuildView::Interrupted { started_at: 5 }
    );
    assert!(
        f.builds.account_view(RECIPE, &f.state().await).1,
        "the recorded builder awaits cleanup"
    );
}

/// Spec: a refused key fails the build at the connection step at once, with
/// the registration hint, after one attempt.
///
/// Why: an unregistered key is the most likely first-time failure, and
/// retrying cannot fix it.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_refused_key_fails_at_once_with_the_registration_hint() {
    let f = fixture().await;
    f.shell.answer("ready", Err(ShellFailure::AuthRefused));
    f.build().await;
    let failure = f.state().await.last_failure.unwrap();
    assert_eq!(
        (failure.step, failure.message.as_str()),
        (BuildStep::Connecting, AUTH_REFUSED_MESSAGE)
    );
    assert_eq!(f.shell.labels(), ["ready"]);
    assert_eq!(f.api.model().sandboxes[0].status, "terminated");
}

/// Spec: an unreachable sandbox is retried within the connection window and
/// the build then goes on.
///
/// Why: the sandbox's sshd can come up a moment after Tensorlake reports it
/// running; failing on the first refusal would fail healthy builds.
#[farhelm_testtrace::test(start_paused = true)]
async fn the_first_connection_is_retried_while_sshd_comes_up() {
    let f = fixture().await;
    for _ in 0..2 {
        f.shell.answer(
            "ready",
            Err(ShellFailure::Unreachable("Connection refused".into())),
        );
    }
    f.build().await;
    assert_eq!(
        f.shell.labels()[..4],
        ["ready", "ready", "ready", "packages"]
    );
    assert!(f.state().await.snapshot.is_some());
}

/// Spec: a snapshot that Tensorlake reports failed fails the build at the
/// snapshot step and is swept with the builder.
///
/// Why: only a completed snapshot may be recorded; a failed one is not a
/// usable host image and still bills until deleted.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_failed_snapshot_fails_the_build() {
    let f = fixture().await;
    f.api.model().snapshots_fail = true;
    f.build().await;
    let state = f.state().await;
    assert_eq!(state.last_failure.unwrap().step, BuildStep::Snapshotting);
    assert_eq!(state.snapshot, None);
    assert!(f.snapshot_ids().is_empty());
}

// ---------------------------------------------------------------------------
// Failed status reads
// ---------------------------------------------------------------------------

/// More failed reads than any wait makes before its deadline, so a wait that
/// uses them up has outlived its limit.
const MORE_THAN_ANY_WAIT: usize = 10_000;

/// One failure of each kind that says nothing about the resource: a broken
/// connection, a server error and a rate limit.
fn passing_failures() -> [TensorlakeError; 3] {
    [
        TensorlakeError::Transport("connection reset".into()),
        TensorlakeError::from_status(503, "busy".into()),
        TensorlakeError::from_status(429, "slow down".into()),
    ]
}

/// One failure of each kind that asking again cannot change, 410 standing for
/// a status Farhelm has no special meaning for.
fn final_failures() -> [TensorlakeError; 4] {
    [401, 404, 422, 410].map(|status| TensorlakeError::from_status(status, "no".into()))
}

/// Spec: one failed status read, whether by a broken connection, a 503 or a
/// 429, ends neither the wait for the builder to start nor the wait for its
/// snapshot. The build finishes with one builder and one snapshot request.
///
/// Why: a build takes many minutes and is billed. Failing it for one lost
/// reply throws away the builder and its work, although Tensorlake was still
/// getting on with it. The single create and snapshot requests show that the
/// build waited on, rather than starting over (R-1T7K3).
#[farhelm_testtrace::test(start_paused = true)]
async fn a_status_read_that_fails_in_passing_does_not_end_a_build() {
    for op in ["get_sandbox", "get_snapshot"] {
        for error in passing_failures() {
            let f = fixture().await;
            f.api.fail_polls(op, &error, 1);
            f.build().await;
            let state = f.state().await;
            assert_eq!(state.last_failure, None, "{op}: {error}");
            assert!(state.snapshot.is_some(), "{op}: {error}");
            assert_eq!(f.api.unused_poll_failures(op), 0, "{op}: {error}");
            assert_eq!(f.api.count("create_sandbox"), 1, "{op}: {error}");
            assert_eq!(f.api.count("create_snapshot"), 1, "{op}: {error}");
        }
    }
}

/// Spec: when every status read fails until the wait's own deadline, the build
/// fails at that step, and the message gives the time limit and the last
/// error.
///
/// Why: tolerating failed reads must not remove the limit on a billed wait,
/// and "did not start in time" alone would blame Tensorlake's capacity for
/// what was a connection problem.
#[farhelm_testtrace::test(start_paused = true)]
async fn status_reads_that_keep_failing_end_a_build_at_its_deadline() {
    let busy = TensorlakeError::from_status(503, "busy".into());
    for (op, step, message) in [
        (
            "get_sandbox",
            BuildStep::Starting,
            "Tensorlake did not start the build sandbox within 15 minutes; the last status check failed: \
             Tensorlake answered HTTP 503: busy",
        ),
        (
            "get_snapshot",
            BuildStep::Snapshotting,
            "the snapshot did not complete within 30 minutes; the last status check failed: \
             Tensorlake answered HTTP 503: busy",
        ),
    ] {
        let f = fixture().await;
        f.api.fail_polls(op, &busy, MORE_THAN_ANY_WAIT);
        f.build().await;
        let failure = f.state().await.last_failure.expect("the build failed");
        assert_eq!((failure.step, failure.message.as_str()), (step, message));
    }
}

/// Spec: when Tensorlake said why the builder is still pending and the reads
/// after that fail, the time-out gives that reason as well as the last error.
///
/// Why: with only the error, a wait of 15 minutes for free capacity would look
/// like a connection problem.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_failed_last_read_keeps_the_reason_the_builder_is_pending() {
    let f = fixture().await;
    *f.api.start_reply.lock().unwrap() =
        Some(StartReply::Pending(Some("no_resources_available".into())));
    f.start().await;
    f.api.called("get_sandbox", 3).await;
    let busy = TensorlakeError::from_status(503, "busy".into());
    f.api.fail_polls("get_sandbox", &busy, MORE_THAN_ANY_WAIT);
    f.finish().await;
    let failure = f.state().await.last_failure.expect("the build failed");
    assert_eq!(
        failure.message,
        "Tensorlake did not start the build sandbox within 15 minutes (waiting for Tensorlake capacity); the last \
         status check failed: Tensorlake answered HTTP 503: busy"
    );
}

/// A lost create reply makes the name lookup the builder's first status
/// read. If every poll by ID fails, the timeout still explains the wait.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_builder_timeout_keeps_the_reason_from_recovery() {
    let f = fixture().await;
    *f.api.create_reply.lock().unwrap() = Some(TensorlakeError::Decode);
    *f.api.start_reply.lock().unwrap() = Some(StartReply::Pending(Some("no_capacity".into())));
    let busy = TensorlakeError::from_status(503, "busy".into());
    f.api.fail_polls("get_sandbox", &busy, MORE_THAN_ANY_WAIT);
    f.build().await;
    let failure = f.state().await.last_failure.unwrap();
    assert_eq!(failure.step, BuildStep::Starting);
    assert_eq!(
        failure.message,
        "Tensorlake did not start the build sandbox within 15 minutes (waiting for Tensorlake capacity); the last \
         status check failed: Tensorlake answered HTTP 503: busy"
    );
}

/// If recovery found a running builder, an outage can prevent the
/// required check by ID without proving the builder never started.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_running_builder_times_out_on_confirmation() {
    let f = fixture().await;
    *f.api.create_reply.lock().unwrap() = Some(TensorlakeError::Decode);
    let busy = TensorlakeError::from_status(503, "busy".into());
    f.api.fail_polls("get_sandbox", &busy, MORE_THAN_ANY_WAIT);
    f.build().await;
    let failure = f.state().await.last_failure.unwrap();
    assert_eq!(failure.step, BuildStep::Starting);
    assert_eq!(
        failure.message,
        "Farhelm could not confirm within 15 minutes that the build sandbox was running; \
         the last status check failed: Tensorlake answered HTTP 503: busy"
    );
}

/// After a lost create reply the name lookup can already report failure.
/// An outage on reads by ID must not turn it into a startup timeout or
/// cost cleanup the ID it needs.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_terminated_builder_at_recovery_keeps_its_diagnosis_and_owner() {
    let f = fixture().await;
    *f.api.create_reply.lock().unwrap() = Some(TensorlakeError::Decode);
    *f.api.start_reply.lock().unwrap() = Some(StartReply::Terminated {
        reason: "no_capacity".into(),
        details: "No free CPUs".into(),
    });
    let busy = TensorlakeError::from_status(503, "busy".into());
    f.api.fail_polls("get_sandbox", &busy, MORE_THAN_ANY_WAIT);
    f.build().await;
    let state = f.state().await;
    let failure = state.last_failure.unwrap();
    assert_eq!(failure.step, BuildStep::Starting);
    assert_eq!(
        failure.message,
        "Tensorlake ended the build sandbox (no capacity available — No free CPUs)"
    );
    let id = state
        .builder_sandbox_id
        .expect("cleanup could not confirm termination");
    assert_eq!(state.pending_create_at, None);
    assert!(f.api.ops().contains(&format!("terminate_sandbox {id}")));
}

/// A host joining a pending build gets the busy note while it waits.
/// A later reply without a reason withdraws the capacity diagnosis, so
/// the timeout must claim neither a cause nor an ongoing wait.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_build_waiter_sees_the_busy_note_but_no_superseded_reason() {
    let f = fixture().await;
    let frozen = f
        .store
        .tensorlake_recipe_row(RECIPE)
        .await
        .unwrap()
        .unwrap()
        .0;
    *f.api.start_reply.lock().unwrap() = Some(StartReply::Pending(Some("no_capacity".into())));
    f.start().await;
    f.api.called("get_sandbox", 3).await;
    *f.api.start_reply.lock().unwrap() = Some(StartReply::Pending(None));
    let mut progress = String::new();
    let error = f
        .builds
        .ensure_snapshot(RECIPE, &frozen, Arc::clone(&f.events), |line| {
            progress = line;
            std::future::ready(())
        })
        .await
        .unwrap_err();
    assert_eq!(
        progress,
        "Building snapshot: waiting for the build sandbox to start (step 3 of 9) — \
         This can take several minutes when Tensorlake is busy."
    );
    assert_eq!(
        error.to_string(),
        "Snapshot build failed while waiting for the build sandbox to start (step 3 of 9): \
         Tensorlake did not start the build sandbox within 15 minutes"
    );
}

/// The capacity code explains why the builder ended. Tensorlake's
/// separate detail can narrow that down to the requested machine size.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_terminated_builder_keeps_the_reason_and_details() {
    let f = fixture().await;
    *f.api.start_reply.lock().unwrap() = Some(StartReply::Terminated {
        reason: "no_capacity".into(),
        details: "no machines of this size".into(),
    });
    f.build().await;
    let failure = f.state().await.last_failure.unwrap();
    assert_eq!(failure.step, BuildStep::Starting);
    assert_eq!(
        failure.message,
        "Tensorlake ended the build sandbox (no capacity available — no machines of this size)"
    );
}

/// Spec: a rejected key, a missing resource, a refused request and a status
/// without a special meaning each end the wait after a single read, with
/// Tensorlake's answer as the reason.
///
/// Why: waiting on would keep the user, and possibly a billed builder, waiting
/// up to half an hour for an answer that cannot change. Only one failure is
/// injected, so a wait that went on would finish the build.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_final_answer_ends_a_build_after_one_read() {
    for (op, step) in [
        ("get_sandbox", BuildStep::Starting),
        ("get_snapshot", BuildStep::Snapshotting),
    ] {
        for error in final_failures() {
            let f = fixture().await;
            f.api.fail_polls(op, &error, 1);
            f.build().await;
            let state = f.state().await;
            let failure = state.last_failure.expect("the build failed");
            assert_eq!((failure.step, failure.message), (step, error.to_string()));
            assert_eq!(state.snapshot, None, "{op}: {error}");
        }
    }
}

/// Spec: deleting a recipe while its build's status reads keep failing cancels
/// the build within a poll or two and cleans up, long before the wait's
/// 30-minute deadline.
///
/// Why: a wait that rides out failures must still be cancellable (R-A4JWA), or
/// Delete would hang for as long as Tensorlake is unreachable.
#[farhelm_testtrace::test(start_paused = true)]
async fn cancelling_a_build_does_not_wait_for_its_failing_reads() {
    let f = fixture().await;
    let lost = TensorlakeError::Transport("connection reset".into());
    f.api.fail_polls("get_snapshot", &lost, MORE_THAN_ANY_WAIT);
    f.start().await;
    f.api.called("get_snapshot", 3).await;
    assert!(f.builds.is_building(RECIPE));
    let cancelled = tokio::time::Instant::now();
    let _guard = f
        .builds
        .clean_for_delete(RECIPE)
        .await
        .expect("the cleanup succeeds");
    assert!(cancelled.elapsed() < Duration::from_secs(60));
    assert!(!f.builds.is_building(RECIPE));
    assert!(!f.state().await.needs_cleanup(), "{:?}", f.state().await);
}

// ---------------------------------------------------------------------------
// The route
// ---------------------------------------------------------------------------

/// Spec: the build route requires an API key for every base, and a helm
/// without an API key, and one without Farhelm's ssh key, each with its
/// reason; with both keys it answers 202 with the recipe building, and a
/// second request joins that build (one builder created).
///
/// Why: these are the Build button's outcomes; a second click must never
/// create a second billed builder.
#[farhelm_testtrace::test]
async fn the_build_route_refuses_what_it_cannot_build_and_joins_a_running_build() {
    use crate::rest_harness::FleetBuilder;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt as _;

    let api = Arc::new(MemoryApi::default());
    let shell = ScriptedShell::new(Arc::clone(&api));
    shell.hold.send_replace(true);
    let harness = FleetBuilder::new()
        .await
        .tensorlake_api(api.clone())
        .tensorlake_shell(shell.clone())
        .start()
        .await;
    let call = |method: &'static str, path: String, body: Option<String>| {
        let router = harness.router();
        async move {
            let request = Request::builder()
                .method(method)
                .uri(path)
                .header("host", "127.0.0.1:7433")
                .header("content-type", "application/json")
                .body(body.map_or_else(Body::empty, Body::from))
                .unwrap();
            let response = router.oneshot(request).await.unwrap();
            let status = response.status();
            let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
                .await
                .unwrap();
            (status, String::from_utf8(bytes.to_vec()).unwrap())
        }
    };
    let mut reuse = tests_support::save();
    reuse.base = RecipeBase::TensorlakeImage {
        image: "team-base".into(),
    };
    for (name, save) in [("reuse", reuse), (RECIPE, tests_support::save())] {
        let body = serde_json::json!({ "name": name, "recipe": save });
        let (status, body) = call(
            "POST",
            "/api/tensorlake/recipes".into(),
            Some(body.to_string()),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    let build = |name: &str| format!("/api/tensorlake/recipes/{name}/build");
    assert_eq!(
        call("POST", build("reuse"), None).await,
        (
            StatusCode::BAD_REQUEST,
            "save a Tensorlake API key in Settings first".into()
        )
    );
    assert_eq!(
        call("POST", build(RECIPE), None).await,
        (
            StatusCode::BAD_REQUEST,
            "save a Tensorlake API key in Settings first".into()
        )
    );
    let (status, body) = call(
        "PUT",
        "/api/tensorlake".into(),
        Some(r#"{"api_key":"test-key"}"#.into()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = call("POST", build(RECIPE), None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body.contains("create Farhelm's SSH key"), "{body}");
    let (status, body) = call("POST", "/api/tensorlake/ssh-key".into(), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        call("POST", build("missing"), None).await.0,
        StatusCode::NOT_FOUND
    );

    let (status, body) = call("POST", build(RECIPE), None).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    let view: farhelm_proto::tensorlake::recipes::RecipeView = serde_json::from_str(&body).unwrap();
    assert!(matches!(view.build, BuildView::Building { .. }), "{body}");
    shell.started(1).await;
    let (status, _) = call("POST", build(RECIPE), None).await;
    assert_eq!(status, StatusCode::ACCEPTED);
    shell.hold.send_replace(false);
    let builds = Arc::clone(harness.state.tensorlake.builds());
    let task = builds
        .registry()
        .active
        .get(RECIPE)
        .and_then(|active| active.task.lock().unwrap().take());
    if let Some(task) = task {
        task.await.unwrap();
    }
    assert_eq!(
        api.ops()
            .iter()
            .filter(|op| op.starts_with("create_sandbox"))
            .count(),
        1
    );
    let (_, listed) = call("GET", "/api/tensorlake/recipes".into(), None).await;
    let listed: farhelm_proto::tensorlake::recipes::RecipesView =
        serde_json::from_str(&listed).unwrap();
    let built = listed.recipes.iter().find(|r| r.name == RECIPE).unwrap();
    assert!(
        built.snapshot.is_some() && built.build == BuildView::Idle,
        "{built:?}"
    );

    // A client still offering Build for a missing snapshot gets the current
    // state, not a rebuild. A misspelled restriction must not be dropped,
    // since the request without it would rebuild.
    let only_missing = serde_json::to_string(&BuildSnapshot { only_missing: true }).unwrap();
    let (status, body) = call("POST", build(RECIPE), Some(only_missing)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let view: farhelm_proto::tensorlake::recipes::RecipeView = serde_json::from_str(&body).unwrap();
    assert_eq!(&view, built);
    let misspelled = r#"{"only_misssing":true}"#.to_string();
    let (status, body) = call("POST", build(RECIPE), Some(misspelled)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(
        body.contains("unknown field `only_misssing`"),
        "the decode diagnostic: {body}"
    );
    assert_eq!(
        api.ops()
            .iter()
            .filter(|op| op.starts_with("create_sandbox"))
            .count(),
        1
    );

    // Deleting the built recipe deletes its snapshot first.
    let (status, body) = call("DELETE", format!("/api/tensorlake/recipes/{RECIPE}"), None).await;
    assert_eq!((status, body.as_str()), (StatusCode::OK, "{}"));
    assert!(api.model().snapshots.is_empty());
}

// ---------------------------------------------------------------------------
// Ownership across lost answers, cancellation and restarts
// ---------------------------------------------------------------------------

/// Spec: a delete that arrives while a first build's create has reached
/// Tensorlake but not answered waits for the create to be answered and
/// recorded, making no call of its own until then, then terminates that
/// builder; the row can then be deleted.
///
/// Why: a create dropped mid-flight can still make a sandbox, and on a
/// first build nothing else records it; deleting the recipe then would
/// leave a builder billing with nothing that knows it.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_delete_during_a_create_waits_for_its_answer_and_cleans_up() {
    let f = fixture().await;
    f.api.hold_create.send_replace(true);
    f.start().await;
    f.api
        .create_committed
        .subscribe()
        .wait_for(|committed| *committed)
        .await
        .unwrap();
    let before = f.api.ops();
    let builds = Arc::clone(&f.builds);
    let mut delete = tokio::spawn(async move { builds.clean_for_delete(RECIPE).await.map(drop) });
    // The delete publishes its cancellation before it waits for the build;
    // the create stays held throughout, which is the boundary under test.
    let mut cancel = f
        .builds
        .registry()
        .active
        .get(RECIPE)
        .expect("premise: the build is running")
        .cancel
        .subscribe();
    let cancelled = tokio::time::timeout(
        Duration::from_secs(30),
        cancel.wait_for(|cancelled| *cancelled),
    )
    .await;
    assert!(
        matches!(cancelled, Ok(Ok(_))),
        "the delete never cancelled the build (delete finished: {}, create held: {}, build running: {})",
        delete.is_finished(),
        *f.api.hold_create.borrow(),
        f.builds.is_building(RECIPE),
    );
    // The paused clock moves only once nothing else can run, so this expires
    // when the delete has gone as far as it can.
    tokio::time::timeout(Duration::from_secs(5), &mut delete)
        .await
        .expect_err("the delete waits for the create");
    assert_eq!(f.api.ops(), before, "the delete must not act yet");
    let state = f.state().await;
    assert!(state.pending_create_at.is_some(), "{state:?}");
    assert_eq!(state.builder_sandbox_id, None);
    f.api.hold_create.send_replace(false);
    delete.await.unwrap().expect("the cleanup succeeds");
    let [builder] = &f.builder_ids()[..] else {
        panic!("one builder: {:?}", f.api.model().sandboxes);
    };
    assert_eq!(
        f.api.model().get(builder).unwrap().status,
        SandboxStatus::Terminated
    );
    assert!(!f.state().await.needs_cleanup(), "{:?}", f.state().await);
    assert!(
        f.shell.labels().is_empty(),
        "the build stopped before connecting"
    );
    assert_eq!(
        f.store
            .delete_tensorlake_recipe(RECIPE.into())
            .await
            .unwrap(),
        Ok(())
    );
}

/// Spec: when a create succeeds but its reply cannot be read, the builder
/// is found by its name, recorded, and the build goes on and ends with the
/// builder terminated.
///
/// Why: a success reply that does not decode still means the sandbox
/// exists; giving up on it would leave a builder nothing records.
#[farhelm_testtrace::test(start_paused = true)]
async fn an_unreadable_create_reply_adopts_the_builder_by_name() {
    let f = fixture().await;
    *f.api.create_reply.lock().unwrap() = Some(TensorlakeError::Decode);
    f.build().await;
    let state = f.state().await;
    assert!(state.snapshot.is_some(), "{state:?}");
    assert_eq!(
        (state.builder_sandbox_id, state.pending_create_at),
        (None, None)
    );
    let builder = f.builder_ids()[0].clone();
    assert_eq!(
        f.api.model().get(&builder).unwrap().status,
        SandboxStatus::Terminated
    );
    let create = f.api.position(&format!("create_sandbox {}", f.builder));
    assert!(
        f.api.ops()[create + 1..].contains(&format!("get_sandbox {}", f.builder)),
        "the builder was looked up by name after the create"
    );
}

/// Spec: with the create's reply lost and its fallback lookup failing, the
/// build fails with the pending record kept, and a delete then adopts the
/// builder found by name.
///
/// Why: this is the uncertain outcome itself; the lookup that resolves it
/// must happen at delete time, not only during the build.
#[farhelm_testtrace::test(start_paused = true)]
async fn an_unresolved_create_is_resolved_by_name_at_delete() {
    let f = fixture().await;
    *f.api.create_reply.lock().unwrap() = Some(TensorlakeError::Transport(
        "Tensorlake did not answer in time".into(),
    ));
    let lookup = format!("get_sandbox {}", f.builder);
    let api = Arc::clone(&f.api);
    // Fail the create's fallback lookup, which follows the create call.
    f.api.hold_create.send_replace(true);
    f.start().await;
    api.create_committed
        .subscribe()
        .wait_for(|committed| *committed)
        .await
        .unwrap();
    api.fail_once(
        &lookup,
        TensorlakeError::Status {
            status: 503,
            message: "down".into(),
        },
    );
    api.hold_create.send_replace(false);
    f.finish().await;
    let state = f.state().await;
    assert_eq!(state.builder_sandbox_id, None);
    assert!(state.pending_create_at.is_some(), "{state:?}");
    assert_eq!(state.last_failure.unwrap().step, BuildStep::Creating);
    let builder = f.builder_ids()[0].clone();
    assert_eq!(
        f.api.model().get(&builder).unwrap().status,
        SandboxStatus::Running
    );
    assert_eq!(
        f.store
            .delete_tensorlake_recipe(RECIPE.into())
            .await
            .unwrap(),
        Err(crate::environment::recipes::Refusal::Cleanup(vec![
            farhelm_proto::ProviderKind::Tensorlake
        ])),
        "the store will not forget a pending create"
    );
    let _guard = f
        .builds
        .clean_for_delete(RECIPE)
        .await
        .expect("the cleanup succeeds");
    assert_eq!(
        f.api.model().get(&builder).unwrap().status,
        SandboxStatus::Terminated
    );
    assert!(!f.state().await.needs_cleanup(), "{:?}", f.state().await);
}

/// Spec: a pending create with nothing under the builder's name holds the
/// delete back (with a "try again" message) until the settle window since
/// the create has passed, after which the same lookup clears it.
///
/// Why: right after a lost create, an empty lookup does not prove nothing
/// will appear; treating it as proof would forget a sandbox that starts a
/// moment later.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_pending_create_with_nothing_under_its_name_settles_only_after_the_window() {
    let f = fixture().await;
    let now = crate::environment::recipes::now_secs();
    f.set_state(move |state| state.pending_create_at = Some(now))
        .await;
    match f.builds.clean_for_delete(RECIPE).await {
        Err(CleanupRefusal::Tensorlake(message)) => {
            assert!(message.contains("may still be starting"), "{message}")
        }
        other => panic!("refused: {:?}", other.map(drop)),
    }
    assert!(f.state().await.pending_create_at.is_some());
    f.set_state(move |state| {
        state.pending_create_at = Some(now - crate::environment::build::CREATE_SETTLE_SECS - 1)
    })
    .await;
    let _guard = f.builds.clean_for_delete(RECIPE).await.expect("settled");
    assert!(!f.state().await.needs_cleanup());
}

/// Spec: when recording a new builder's ID fails, the build fails at the
/// create step and leaves that builder running, unrecorded except by the
/// pending-create marker; the next build finds it by name, records it,
/// terminates it and builds normally.
///
/// Why: only a recorded ID may enter a sweep. Terminating the builder from
/// an ID held in memory alone would, if the sweep then failed or the helm
/// stopped, leave its snapshots attributable to nothing, since a terminated
/// sandbox no longer answers to its name.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_failed_builder_record_leaves_the_builder_for_reconciliation() {
    let f = fixture().await;
    f.builds
        .snapshots
        .fail_builder_record
        .store(true, std::sync::atomic::Ordering::SeqCst);
    f.build().await;
    let state = f.state().await;
    assert_eq!(
        state.last_failure.as_ref().unwrap().step,
        BuildStep::Creating
    );
    assert_eq!(state.builder_sandbox_id, None);
    assert!(state.pending_create_at.is_some(), "{state:?}");
    assert!(
        f.builds.account_view(RECIPE, &state).1,
        "cleanup is pending"
    );
    let unrecorded = f.builder_ids()[0].clone();
    assert_eq!(
        f.api.model().get(&unrecorded).unwrap().status,
        SandboxStatus::Running,
        "nothing terminated the unrecorded builder"
    );

    f.build().await;
    assert_eq!(
        f.api.model().get(&unrecorded).unwrap().status,
        SandboxStatus::Terminated
    );
    let last_create = f
        .api
        .ops()
        .iter()
        .rposition(|op| op.starts_with("create_sandbox"))
        .unwrap();
    assert!(
        f.api.position(&format!("terminate_sandbox {unrecorded}")) < last_create,
        "the retry swept the leftover before creating its own builder"
    );
    let state = f.state().await;
    assert!(state.snapshot.is_some(), "{state:?}");
    assert_eq!(
        (state.builder_sandbox_id, state.pending_create_at),
        (None, None)
    );
}

/// Spec: a pending create's builder found by its name is recorded before it is
/// terminated. When that record cannot be written, the build fails with the
/// builder still running and its create still pending, so a later build can
/// find it again. When the write works and the snapshot listing then fails,
/// the record stays (the terminated builder no longer answers to its name),
/// and a fresh engine over the same store, as after a helm restart, deletes
/// its snapshot.
///
/// Why: terminating first and recording never would leave the builder's
/// snapshots unattributable once its name stops resolving, billing for
/// good.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_builder_found_by_name_is_recorded_before_it_is_terminated() {
    let f = fixture().await;
    let snapshot = {
        let mut model = f.api.model();
        seed_sandbox(&mut model, "leftover0000000000001", &f.builder, "running");
        model.plant_snapshot("leftover0000000000001")
    };
    f.set_state(|state| state.pending_create_at = Some(now_secs()))
        .await;
    let pending = f.state().await.pending_create_at;
    assert!(pending.is_some());
    f.builds
        .snapshots
        .fail_builder_record
        .store(true, std::sync::atomic::Ordering::SeqCst);
    f.build().await;
    let state = f.state().await;
    assert_eq!(
        state.last_failure.as_ref().unwrap().step,
        BuildStep::Cleaning
    );
    assert_eq!(
        (state.builder_sandbox_id, state.pending_create_at),
        (None, pending)
    );
    assert_eq!(
        f.api.ops(),
        [format!("get_sandbox {}", f.builder)],
        "nothing may be terminated without its record"
    );
    f.api.fail_once(
        "list_snapshots ",
        TensorlakeError::Status {
            status: 500,
            message: "try later".into(),
        },
    );
    f.build().await;
    let state = f.state().await;
    assert_eq!(
        state.last_failure.as_ref().unwrap().step,
        BuildStep::Cleaning
    );
    assert_eq!(
        state.builder_sandbox_id.as_deref(),
        Some("leftover0000000000001")
    );
    assert!(matches!(
        f.api.model().get(&f.builder),
        Err(TensorlakeError::NotFound { .. })
    ));
    assert!(
        f.snapshot_ids().contains(&snapshot),
        "premise: the sweep stopped"
    );

    let restarted = Arc::new(RecipeBuilds::new(
        f.store.clone(),
        f.api.clone(),
        f.shell.clone(),
        Some(Arc::new(SshKeyStore::new(f._dir.path().join("tensorlake")))),
        BuildTimings::default(),
        Arc::new(super::super::prepared::UnavailablePreparer),
        farhelm_proto::BUILD_VERSION.to_string(),
    ));
    restarted
        .start_or_join(RECIPE, Arc::clone(&f.events))
        .await
        .unwrap();
    let task = restarted
        .registry()
        .active
        .get(RECIPE)
        .and_then(|active| active.task.lock().unwrap().take());
    task.unwrap().await.unwrap();
    assert!(!f.snapshot_ids().contains(&snapshot));
    let state = f.state().await;
    assert!(
        state.snapshot.is_some() && state.last_failure.is_none(),
        "{state:?}"
    );
}

/// Spec: a snapshot base Farhelm built (any recipe's
/// current or retired one) is refused on create and on update with a
/// message naming the owning recipe; a snapshot of the user's own is
/// accepted and survives the save and the retired-snapshot cleanup.
///
/// Why: Farhelm deletes the snapshots it built when their recipe moves on;
/// a recipe built on one, itself included, would be left with a base that
/// no longer exists.
#[farhelm_testtrace::test(start_paused = true)]
async fn reusing_a_snapshot_farhelm_built_is_refused() {
    let f = fixture().await;
    let built = f.api.model().plant_snapshot("builder00000000000001");
    let retired = f.api.model().plant_snapshot("builder00000000000002");
    let users = f.api.model().plant_snapshot("someoneelse0000000001");
    let (b, r) = (built.clone(), retired.clone());
    f.set_state(move |state| {
        state.snapshot = Some(BuiltSnapshot {
            id: b,
            ..BuiltSnapshot::default()
        });
        state.retired_snapshots = vec![r];
    })
    .await;
    let reuse = |snapshot_id: &str| {
        let mut save = tests_support::save();
        save.base = RecipeBase::TensorlakeSnapshot {
            snapshot_id: snapshot_id.into(),
        };
        save
    };
    for id in [&built, &retired] {
        match f
            .store
            .update_tensorlake_recipe(RECIPE.into(), reuse(id))
            .await
            .unwrap()
        {
            Err(crate::environment::recipes::Refusal::Invalid(message)) => {
                assert!(
                    message.contains(&format!("Farhelm built for recipe {RECIPE}")),
                    "{message}"
                )
            }
            _ => panic!("reusing {id} must be refused"),
        }
        assert!(
            f.store
                .create_tensorlake_recipe("other".into(), reuse(id))
                .await
                .unwrap()
                .is_err()
        );
    }
    assert_eq!(
        f.state().await.snapshot.unwrap().id,
        built,
        "the refused save changed nothing"
    );
    f.store
        .update_tensorlake_recipe(RECIPE.into(), reuse(&users))
        .await
        .unwrap()
        .unwrap_or_else(|_| panic!("a snapshot of the user's own is accepted"));
    let key = ApiKey::new("test-key".into());
    f.builds.delete_retired(RECIPE, &key).await.unwrap();
    assert!(
        f.snapshot_ids().contains(&users),
        "the reuse source survives the cleanup"
    );
    assert!(f.snapshot_ids().contains(&built));
    assert!(!f.snapshot_ids().contains(&retired));
}

/// Spec: changing base keeps the old snapshot current, without attempting to
/// delete it or reporting it as retired cleanup.
///
/// Why: a save is not a build and cannot retire the replacement's fallback.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_switch_to_an_image_does_not_attempt_snapshot_deletion() {
    let f = fixture().await;
    let snapshot = f.api.model().plant_snapshot("builder00000000000001");
    let id = snapshot.clone();
    f.set_state(move |state| {
        state.snapshot = Some(BuiltSnapshot {
            id,
            ..BuiltSnapshot::default()
        })
    })
    .await;
    f.api.fail.lock().unwrap().insert(
        format!("delete_snapshot {snapshot}"),
        TensorlakeError::Status {
            status: 500,
            message: "try later".into(),
        },
    );
    let mut save = tests_support::save();
    save.base = RecipeBase::TensorlakeImage {
        image: "team-base".into(),
    };
    f.store
        .update_tensorlake_recipe(RECIPE.into(), save)
        .await
        .unwrap()
        .ok()
        .unwrap();
    let key = ApiKey::new("test-key".into());
    f.builds.delete_retired(RECIPE, &key).await.unwrap();
    let state = f.state().await;
    assert!(state.retired_snapshots.is_empty());
    assert_eq!(state.snapshot.unwrap().id, snapshot);
    assert!(
        !f.api
            .ops()
            .iter()
            .any(|op| op.starts_with("delete_snapshot"))
    );
}

// ---------------------------------------------------------------------------
// The recipe Delete within the host reply bound
// ---------------------------------------------------------------------------
//
// The GUI's channel runs one command at a time and resets the window when one
// stays unanswered for 30 seconds, so `DELETE /api/tensorlake/recipes/{name}`
// answers within `HOST_REPLY_BOUND` (R-FECK4). Its
// longest wait is a build sandbox create that reached Tensorlake and has not
// answered: the delete cancels the build but has to wait for that create,
// which is never cancelled and which the real client allows ten minutes.
// `MemoryApi::hold_create` stands in for it. The tests pause the clock once the
// harness is up and measure each reply on the clock the bound runs on.

/// How long past the bound a test waits for a delete's reply before failing,
/// so a route that lost its bound fails with a message rather than parking the
/// test until nextest's own timeout.
const PAST_THE_BOUND: Duration = Duration::from_secs(10);

/// How long, on the paused clock, a deletion released after its reply gets to
/// finish. Its sweep polls on the engine's own timers, so this is virtual time:
/// generous costs nothing, and a deletion parked for good with no timer left
/// fails at once, when the clock jumps straight here.
const FINISH_WINDOW: Duration = Duration::from_secs(300);

/// The recipe routes and sandbox cleanup must see the same Tensorlake
/// service, including its build registry and in-flight snapshot deletions.
struct DeleteFixture {
    harness: crate::rest_harness::Harness,
    api: Arc<MemoryApi>,
}

impl DeleteFixture {
    /// An empty helm for tests that supply their own billed resources.
    async fn idle() -> Self {
        let api = Arc::new(MemoryApi::default());
        let harness = crate::rest_harness::FleetBuilder::new()
            .await
            .tensorlake_api(api.clone())
            .tensorlake_shell(ScriptedShell::new(Arc::clone(&api)))
            .start()
            .await;
        Self { harness, api }
    }

    /// Save the keys and recipe through the routes, then park its build
    /// inside the sandbox create so Delete has admitted work to wait for.
    async fn new() -> Self {
        let fixture = Self::idle().await;
        let create = serde_json::json!({ "name": RECIPE, "recipe": tests_support::save() });
        for (method, path, body) in [
            (
                "PUT",
                "/api/tensorlake",
                Some(r#"{"api_key":"test-key"}"#.to_string()),
            ),
            ("POST", "/api/tensorlake/ssh-key", None),
            ("POST", "/api/tensorlake/recipes", Some(create.to_string())),
        ] {
            let (status, body, _) = fixture.send(method, path, body).await.unwrap();
            assert_eq!(
                status,
                axum::http::StatusCode::OK,
                "{method} {path}: {body}"
            );
        }
        fixture.api.hold_create.send_replace(true);
        let build = format!("/api/tensorlake/recipes/{RECIPE}/build");
        let (status, body, _) = fixture.send("POST", &build, None).await.unwrap();
        assert_eq!(status, axum::http::StatusCode::ACCEPTED, "{body}");
        fixture
            .api
            .create_committed
            .subscribe()
            .wait_for(|committed| *committed)
            .await
            .unwrap();
        assert!(
            fixture
                .harness
                .state
                .tensorlake
                .builds()
                .is_building(RECIPE)
                && !fixture.build_cancelled(),
            "premise: the build is running, parked in its create, and not cancelled"
        );
        fixture
    }

    /// Send one request through the real router on a task of its own, so the
    /// test can steer the fake while the route waits. The reply comes with how
    /// long it took on the tokio clock, from just before the send.
    fn send(
        &self,
        method: &'static str,
        path: &str,
        body: Option<String>,
    ) -> tokio::task::JoinHandle<(axum::http::StatusCode, String, Duration)> {
        let call = self.send_for_headers(method, path, body);
        tokio::spawn(async move {
            let (status, headers, body, waited) = call.await.unwrap();
            // A slow recipe deletion reports through the recipe list (R-4PAYJ).
            assert!(!headers.contains_key(farhelm_proto::http::HOST_REPLY_BOUND_HEADER));
            (status, body, waited)
        })
    }

    /// [`Self::send`], with the reply's headers too.
    fn send_for_headers(
        &self,
        method: &'static str,
        path: &str,
        body: Option<String>,
    ) -> tokio::task::JoinHandle<(
        axum::http::StatusCode,
        axum::http::HeaderMap,
        String,
        Duration,
    )> {
        use tower::ServiceExt as _;
        let request = axum::http::Request::builder()
            .method(method)
            .uri(path)
            .header("host", "127.0.0.1:7433")
            .header("content-type", "application/json")
            .body(body.map_or_else(axum::body::Body::empty, axum::body::Body::from))
            .unwrap();
        let router = self.harness.router();
        let started = tokio::time::Instant::now();
        tokio::spawn(async move {
            let response = router.oneshot(request).await.unwrap();
            let status = response.status();
            let headers = response.headers().clone();
            let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
                .await
                .unwrap();
            (
                status,
                headers,
                String::from_utf8(bytes.to_vec()).unwrap(),
                started.elapsed(),
            )
        })
    }

    /// Plant a host made from [`RECIPE`] straight into the store, past the
    /// registration guard a running Delete holds. The final check exists for
    /// a host that got in some way the guard does not cover.
    async fn plant_user(&self) -> crate::store::HostId {
        crate::tensorlake::hosts::test_support::plant(
            &self.harness.store,
            "late",
            "farhelm-host-k7q2-late-aaaa",
            RECIPE,
            None,
        )
        .await
    }

    /// Send a DELETE of `recipe` and wait for its reply, failing once
    /// [`PAST_THE_BOUND`] has gone by after the bound without one.
    async fn delete(&self, recipe: &str) -> (axum::http::StatusCode, String, Duration) {
        let call = self.send("DELETE", &format!("/api/tensorlake/recipes/{recipe}"), None);
        tokio::time::timeout(crate::sessions::HOST_REPLY_BOUND + PAST_THE_BOUND, call)
            .await
            .expect("the recipe Delete should answer within the host reply bound")
            .unwrap()
    }

    /// [`Self::delete`] for a Delete that must be answered at once, from local
    /// state: under the paused clock, before any timer could have fired.
    async fn delete_at_once(&self, recipe: &str) -> (axum::http::StatusCode, String) {
        let (status, body, waited) = self.delete(recipe).await;
        assert!(
            waited < Duration::from_secs(1),
            "the Delete of {recipe} answered {status} after {waited:?}: {body}"
        );
        (status, body)
    }

    /// The names `GET /api/tensorlake/recipes` lists.
    async fn listed(&self) -> Vec<String> {
        let (status, body, _) = self
            .send("GET", "/api/tensorlake/recipes", None)
            .await
            .unwrap();
        assert_eq!(status, axum::http::StatusCode::OK, "{body}");
        serde_json::from_str::<farhelm_proto::tensorlake::recipes::RecipesView>(&body)
            .unwrap()
            .recipes
            .into_iter()
            .map(|recipe| recipe.name)
            .collect()
    }

    /// Whether the recipe's running build has been asked to stop.
    fn build_cancelled(&self) -> bool {
        self.harness
            .state
            .tensorlake
            .builds()
            .registry()
            .active
            .get(RECIPE)
            .is_some_and(|active| *active.cancel.borrow())
    }

    /// Wait until the recipe's running build has been asked to stop, which is
    /// the first thing a Delete does once its early in-use check has passed.
    async fn cancel_requested(&self) {
        let mut cancel = {
            let registry = self.harness.state.tensorlake.builds().registry();
            registry.active[RECIPE].cancel.subscribe()
        };
        cancel.wait_for(|cancelled| *cancelled).await.unwrap();
    }
}

/// Why: a recipe's Delete waits for its cancelled build to stop, and a build
/// whose sandbox create Tensorlake has not answered stops only once the create
/// does, which can take minutes. The GUI cannot wait that long, but the
/// deletion must still finish once the reply has gone, or the builder bills
/// with nothing to delete it.
///
/// Spec: with the build parked inside its create, `DELETE
/// /api/tensorlake/recipes/{name}` answers 504 once `HOST_REPLY_BOUND` has
/// passed and not much later, saying the deletion carries on; meanwhile the
/// recipe is still listed, a second Delete is refused at once as already
/// being deleted, Build cannot join the cancelled job, and a save is
/// refused because it would be lost with the row. Once the
/// create answers, the deletion finishes on its own:
/// the feed's bump shows the recipe gone from the list, the builder the create
/// made is terminated and no snapshot is left.
#[farhelm_testtrace::test]
async fn a_delete_waiting_for_a_create_answers_at_the_reply_bound_and_finishes_after() {
    let f = DeleteFixture::new().await;
    let mut bumps = f.harness.manager.events().subscribe();
    tokio::time::pause();
    let (status, body, waited) = f.delete(RECIPE).await;
    assert!(
        f.build_cancelled(),
        "the delete cancelled the build, which is still parked in its create"
    );
    assert_eq!(status, axum::http::StatusCode::GATEWAY_TIMEOUT, "{body}");
    assert!(
        body.contains(
            "the deletion carries on, and the recipe leaves the recipe list once it is deleted; \
             if it is still listed later, delete it again to see why"
        ),
        "{body}"
    );
    let bound = crate::sessions::HOST_REPLY_BOUND;
    assert!(
        waited >= bound && waited < bound + Duration::from_secs(1),
        "the delete answered after {waited:?}"
    );

    // What the 504 promises: the deletion is under way, not abandoned.
    assert_eq!(
        f.delete_at_once(RECIPE).await,
        (
            axum::http::StatusCode::CONFLICT,
            "recipe rust-dev is already being deleted".into()
        )
    );
    let save = serde_json::to_string(&tests_support::save()).unwrap();
    let (status, body, waited) = f
        .send(
            "PUT",
            &format!("/api/tensorlake/recipes/{RECIPE}"),
            Some(save),
        )
        .await
        .unwrap();
    assert_eq!(
        (status, body.as_str()),
        (
            axum::http::StatusCode::CONFLICT,
            "recipe rust-dev is being deleted"
        )
    );
    assert!(
        waited < Duration::from_secs(1),
        "the save answered after {waited:?}"
    );
    let (status, body, _) = f
        .send(
            "POST",
            &format!("/api/tensorlake/recipes/{RECIPE}/build"),
            None,
        )
        .await
        .unwrap();
    assert_eq!(status, axum::http::StatusCode::CONFLICT, "{body}");
    assert_eq!(f.listed().await, [RECIPE]);

    // The deletion bumps the feed once it ends, which is what makes the GUI
    // read the list again. Other bumps may come first, so each one is checked
    // against the list itself.
    bumps.borrow_and_update();
    f.api.hold_create.send_replace(false);
    let mut last = vec![];
    let finished = tokio::time::timeout(FINISH_WINDOW, async {
        loop {
            bumps.changed().await.unwrap();
            last = f.listed().await;
            if last.is_empty() {
                break;
            }
        }
    })
    .await;
    assert!(
        finished.is_ok(),
        "the deletion should finish after its reply; the list still holds {last:?}"
    );
    let model = f.api.model();
    let [builder] = &model.sandboxes[..] else {
        panic!("the create made one builder: {:?}", model.sandboxes);
    };
    assert_eq!(builder.status, "terminated", "{:?}", model.sandboxes);
    assert!(model.snapshots.is_empty(), "{:?}", model.snapshots);
}

/// Why: the 504 says the deletion carries on, so a Delete that local state
/// already refuses must say so instead, at once, without cancelling anything:
/// a refused Delete of a recipe in use must leave its running build alone.
///
/// Spec: with the recipe's build parked inside its create, a Delete of a
/// recipe a host uses answers 409 listing that host at once and leaves the
/// build running and not cancelled, and a Delete
/// of a recipe that does not exist answers 404 "no recipe has that name" at
/// once.
#[farhelm_testtrace::test]
async fn a_delete_local_state_refuses_answers_at_once_and_cancels_nothing() {
    let f = DeleteFixture::new().await;
    let host = crate::tensorlake::hosts::test_support::plant(
        &f.harness.store,
        "one",
        "farhelm-host-k7q2-one-aaaa",
        RECIPE,
        None,
    )
    .await;
    tokio::time::pause();
    assert_eq!(
        f.delete_at_once(RECIPE).await,
        (
            axum::http::StatusCode::CONFLICT,
            serde_json::json!({ "hosts": [{ "id": host, "name": "one" }] }).to_string()
        )
    );
    assert!(
        f.harness.state.tensorlake.builds().is_building(RECIPE) && !f.build_cancelled(),
        "the refused delete left the build running"
    );
    assert_eq!(
        f.delete_at_once("no-such-recipe").await,
        (
            axum::http::StatusCode::NOT_FOUND,
            "no recipe has that name".into()
        )
    );
    f.api.hold_create.send_replace(false);
}

/// Why: a host can start using the recipe after the early check passed. The
/// deleting transaction is then the last thing between that host and a recipe
/// it needs again on Resume, and its refusal has to reach the user in the same
/// form as the early one, or the app shows no list (R-S8BCN).
///
/// Spec: with a Delete admitted and waiting in cleanup, a host made from the
/// recipe appears. Once cleanup finishes, still inside the reply bound, the
/// Delete answers 409 with the in-use marker and that host, and the recipe is
/// still listed.
#[farhelm_testtrace::test]
async fn a_host_that_appears_during_cleanup_refuses_the_delete_with_the_list() {
    use farhelm_proto::http::{RECIPE_IN_USE, RECIPE_IN_USE_HEADER};
    let f = DeleteFixture::new().await;
    let path = format!("/api/tensorlake/recipes/{RECIPE}");
    let call = f.send_for_headers("DELETE", &path, None);
    f.cancel_requested().await;
    let host = f.plant_user().await;
    f.api.hold_create.send_replace(false);
    let (status, headers, body, _) = call.await.unwrap();
    assert_eq!(status, axum::http::StatusCode::CONFLICT, "{body}");
    assert_eq!(headers[RECIPE_IN_USE_HEADER], RECIPE_IN_USE);
    assert_eq!(
        body,
        serde_json::json!({ "hosts": [{ "id": host, "name": "late" }] }).to_string()
    );
    assert_eq!(f.listed().await, [RECIPE]);
}

/// Why: past the reply bound nobody is waiting for the refusal, so the log is
/// where an operator finds out why a recipe the app said was going is still
/// there. A list of hosts alone would not say which recipe or what happened.
///
/// Spec: a Delete answered 504 at the bound, then refused by its final check
/// over a host that appeared during cleanup, keeps the recipe and logs a
/// warning naming the recipe and how many hosts use it.
#[farhelm_testtrace::test]
async fn an_in_use_refusal_after_the_reply_bound_keeps_the_recipe_and_logs_why() {
    let f = DeleteFixture::new().await;
    let mut bumps = f.harness.manager.events().subscribe();
    tokio::time::pause();
    let (status, body, _) = f.delete(RECIPE).await;
    assert_eq!(status, axum::http::StatusCode::GATEWAY_TIMEOUT, "{body}");
    f.plant_user().await;
    bumps.borrow_and_update();
    f.api.hold_create.send_replace(false);
    let builds = Arc::clone(f.harness.state.tensorlake.builds());
    tokio::time::timeout(FINISH_WINDOW, async {
        while builds.is_deleting(RECIPE) {
            bumps.changed().await.unwrap();
        }
    })
    .await
    .expect("the refused deletion ends after its reply");
    assert_eq!(f.listed().await, [RECIPE]);
    // The late-failure line comes last, so its arrival means the work is over.
    assert!(crate::test_capture::late_failure_reply().await.is_some());
    let events = crate::test_capture::current();
    let refused = crate::test_capture::matching(&events, "recipe not deleted: hosts started using");
    let [event] = &refused[..] else {
        panic!("one warning names the refusal: {}", refused.len());
    };
    assert_eq!(event.field("recipe"), Some(RECIPE));
    assert_eq!(event.field("hosts"), Some("1"));
}

/// Why: once the Delete has answered that the deletion carries on, a cleanup
/// that then fails has nobody to tell. The recipe must stay listed (its row is
/// the only record of what still bills), the reason must reach the helm's log,
/// and the 504's advice, deleting it again to see why, must hold.
///
/// Spec: with the build parked inside its create and Tensorlake refusing to
/// terminate the builder that create makes, `DELETE
/// /api/tensorlake/recipes/{name}` answers 504 at the bound; once the create
/// answers, the cleanup fails on its own: the recipe is still listed, its
/// deletion admission is released, the helm logs the late failure with
/// Tensorlake's name and reason, and a second Delete runs the cleanup again and
/// answers that reason at once.
#[farhelm_testtrace::test]
async fn a_delete_that_fails_after_its_reply_keeps_the_recipe_and_logs_why() {
    let f = DeleteFixture::new().await;
    let builder = {
        let model = f.api.model();
        let [builder] = &model.sandboxes[..] else {
            panic!(
                "premise: the held create made one builder: {:?}",
                model.sandboxes
            );
        };
        builder.id.clone()
    };
    f.api.fail.lock().unwrap().insert(
        format!("terminate_sandbox {builder}"),
        TensorlakeError::Status {
            status: 500,
            message: "try later".into(),
        },
    );
    let mut bumps = f.harness.manager.events().subscribe();
    tokio::time::pause();
    let (status, body, _) = f.delete(RECIPE).await;
    assert_eq!(status, axum::http::StatusCode::GATEWAY_TIMEOUT, "{body}");

    // The deletion bumps the feed once it ends, with its admission released
    // first, so the first bump after which the recipe is no longer being
    // deleted is the end of the failed cleanup.
    bumps.borrow_and_update();
    f.api.hold_create.send_replace(false);
    let builds = Arc::clone(f.harness.state.tensorlake.builds());
    let ended = tokio::time::timeout(FINISH_WINDOW, async {
        while builds.is_deleting(RECIPE) {
            bumps.changed().await.unwrap();
        }
    })
    .await;
    assert!(
        ended.is_ok(),
        "the failed cleanup should end after its reply"
    );
    assert!(
        f.api
            .ops()
            .contains(&format!("terminate_sandbox {builder}")),
        "premise: the cleanup reached the refused termination: {:?}",
        f.api.ops()
    );
    assert_eq!(
        f.listed().await,
        [RECIPE],
        "the failed deletion keeps the recipe"
    );
    let logged = crate::test_capture::late_failure_reply().await;
    assert!(
        logged.as_deref().is_some_and(|reply| reply
            .contains("Recipe cleanup failed on Tensorlake:")
            && reply.contains("try later")),
        "the late failure's reason reaches the log: {logged:?}"
    );

    let (status, body) = f.delete_at_once(RECIPE).await;
    assert!(
        status.is_server_error() && status != axum::http::StatusCode::GATEWAY_TIMEOUT,
        "{status}: {body}"
    );
    assert!(body.contains("try later"), "the retry answers why: {body}");
    assert_eq!(f.listed().await, [RECIPE]);
}

// ---------------------------------------------------------------------------
// Configuration import barrier
// ---------------------------------------------------------------------------

/// Spec: a configuration import's admission is refused, naming the recipe,
/// while that recipe's build runs; once admitted, it refuses every build and
/// every Delete with the import's own reason, refuses a second import,
/// forgets the place-check failures kept only in memory when asked, and
/// reopens every admission when dropped.
///
/// Why: the import replaces the recipe catalog wholesale. A job admitted
/// during it would record billed resources into a row the import is
/// replacing (or into the imported recipe of the same name), where nothing
/// would ever delete them, and a kept place-check failure would show against
/// an imported recipe that never ran here (R-88QNM). A barrier that stayed
/// closed after the import would block every later build.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_configuration_import_closes_recipe_admission_until_it_ends() {
    let f = fixture().await;
    f.shell.hold.send_replace(true);
    f.start().await;
    f.shell.started(1).await;
    assert_eq!(f.builds.config_import_busy_recipes(), [RECIPE]);
    assert_eq!(
        f.builds.admit_config_import().err(),
        Some(vec![RECIPE.to_string()]),
        "a running build refuses the import by name"
    );
    f.shell.hold.send_replace(false);
    f.finish().await;
    assert!(f.builds.config_import_busy_recipes().is_empty());

    let admission = match f.builds.admit_config_import() {
        Ok(admission) => admission,
        Err(busy) => panic!("an idle registry admits the import, not {busy:?}"),
    };
    assert!(matches!(
        f.builds.start_or_join(RECIPE, Arc::clone(&f.events)).await,
        Err(StartRefusal::ConfigImport)
    ));
    assert!(matches!(
        f.builds
            .begin_delete(RECIPE, f.builds.import_generation(), &f.events),
        Err(crate::environment::build::DeleteAdmissionRefusal::ConfigImport)
    ));
    assert_eq!(
        f.builds.admit_config_import().err(),
        Some(Vec::new()),
        "a second import is refused while the first holds the barrier"
    );

    f.builds
        .remember_podman_failure(RECIPE, 7, "the place check failed".into());
    let place = farhelm_proto::Place::PodmanHost(7);
    assert!(f.builds.has_unrecorded_failure(RECIPE, place));
    admission.clear_unrecorded_failures();
    assert!(!f.builds.has_unrecorded_failure(RECIPE, place));

    drop(admission);
    // `start` expects the build to be admitted, so this fails if the barrier
    // outlived its admission.
    f.build().await;
}

/// Spec: a build whose request began before a configuration import committed
/// is refused with the import's reason, even though the import has finished
/// and reopened admission by the time the build would be registered. It
/// registers no job and sends Tensorlake nothing. An import that was refused
/// replaced nothing, so a build it overlapped goes ahead.
///
/// Why: the build has by then read the old recipe and the old API key, which
/// the import may have cleared. It would bill a sandbox to that account and
/// record it in the imported recipe of the same name.
#[farhelm_testtrace::test(start_paused = true)]
async fn an_import_committed_while_a_build_reads_its_inputs_refuses_the_build() {
    use crate::environment::build::with_import_during;
    let f = fixture().await;
    let refused = with_import_during(
        &f.builds,
        true,
        f.builds.start_or_join(RECIPE, Arc::clone(&f.events)),
    )
    .await;
    assert!(
        matches!(refused, Err(StartRefusal::ConfigImport)),
        "{refused:?}"
    );
    assert!(!f.builds.is_building(RECIPE));
    assert!(f.api.ops().is_empty(), "{:?}", f.api.ops());

    with_import_during(&f.builds, false, f.start()).await;
    assert!(f.builds.is_building(RECIPE));
    f.finish().await;
    assert!(f.state().await.snapshot.is_some());
}
