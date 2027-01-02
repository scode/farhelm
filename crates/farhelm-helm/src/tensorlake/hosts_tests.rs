//! Startup, removal, Suspend/Resume and the status check against a scripted Tensorlake.
//!
//! [`FakeApi`] keeps sandboxes and snapshots in memory and records every
//! call, so a test can say both what Tensorlake ended up holding and in what
//! order Farhelm asked. Rows are planted through the store's own
//! registration ([`super::test_support::plant`]); no test touches the
//! network.

use super::test_support::plant;
use super::*;
use crate::environment::recipes::tests_support;
use crate::manager::HostState;
use crate::store::{EnvironmentSuspension, HelmStore, HostStoreError};
use crate::tensorlake::api::{
    CreateSandbox, CreatedSandbox, CreatedSnapshot, SandboxInfo, SandboxPage, SnapshotInfo,
    SnapshotList, SnapshotStatus, SnapshotType,
};
use farhelm_proto::SuspendCause;
use farhelm_proto::{LifecycleDirection, tensorlake::SaveSettings};
use std::sync::{Arc, Mutex};

const KEY: &str = "tl_test_key";

#[path = "hosts_key_tests.rs"]
mod key_tests;

/// Provider translation preserves every existing dial decision and diagnosis.
/// Only the host that stays can promise to connect once the sandbox is running.
/// Suspending and Suspended both forbid dialing. Only the latter confirms
/// compute has stopped, which determines whether the host might still bill.
#[farhelm_testtrace::test]
fn tensorlake_status_translation_preserves_every_state() {
    let name = "farhelm-host-fixture";
    assert_eq!(
        environment_status(name, SandboxStatus::Running, None),
        EnvironmentStatus::Running
    );
    assert_eq!(
        environment_status(name, SandboxStatus::Suspending, None),
        EnvironmentStatus::Suspending
    );
    assert_eq!(
        environment_status(name, SandboxStatus::Suspended, None),
        EnvironmentStatus::Suspended {
            resume_failed: None
        }
    );
    for details in [None, Some("restore failed".to_string())] {
        assert_eq!(
            environment_status(name, SandboxStatus::ResumeFailed, details.clone()),
            EnvironmentStatus::Suspended {
                resume_failed: Some(details.unwrap_or_else(|| "Tensorlake gave no reason".into()))
            }
        );
    }
    for (status, state) in [
        (SandboxStatus::Pending, "starting"),
        (SandboxStatus::Snapshotting, "taking a snapshot"),
    ] {
        assert_eq!(
            environment_status(name, status, None),
            EnvironmentStatus::Changing(StatusReason {
                host: format!("sandbox {name} is {state}; Farhelm connects once it is running"),
                launch: Some(format!("sandbox {name} is {state}")),
            })
        );
    }
    assert_eq!(
        environment_status(name, SandboxStatus::Unknown, None),
        EnvironmentStatus::Unknown(StatusReason {
            host: format!(
                "sandbox {name} is in a state Farhelm does not know; Farhelm connects once it is running"
            ),
            launch: Some(format!(
                "sandbox {name} is in a state Farhelm does not know"
            )),
        })
    );
    assert_eq!(
        environment_status(name, SandboxStatus::Terminated, None),
        EnvironmentStatus::Missing(StatusReason {
            host: format!(
                "Tensorlake reported that sandbox {name} no longer exists (terminated or deleted outside Farhelm). \
                 Delete this host only if Hosts still says the sandbox no longer exists."
            ),
            launch: Some(format!(
                "Tensorlake no longer has sandbox {name} (it was terminated or deleted outside Farhelm)"
            )),
        })
    );
}

/// One scripted failure: the call named `call` (as recorded in
/// [`FakeState::calls`]) answers `error` instead of doing its work.
type Failure = (&'static str, TensorlakeError);

/// Startup can take several polls. Script what each one sees before
/// falling back to the stored status, just as after a temporary outage.
#[derive(Clone)]
enum StatusRead {
    Stored,
    Pending(Option<&'static str>),
    Terminated {
        code: &'static str,
        details: &'static str,
    },
}

#[derive(Default)]
struct FakeState {
    /// id → (name, status)
    sandboxes: Vec<(String, String, SandboxStatus)>,
    snapshots: Vec<SnapshotInfo>,
    /// Every call, as `"<call> <argument>"`, in order. When the fake also
    /// receives progress, `step` records the message between API calls.
    calls: Vec<String>,
    failures: Vec<Failure>,
    /// Ordered answers let the initial lookup succeed and a later poll fail.
    reads: std::collections::VecDeque<Result<StatusRead, TensorlakeError>>,
    /// When set, terminate leaves the sandbox in this state instead of
    /// `Terminated`, standing in for a termination Tensorlake has not
    /// finished.
    terminate_leaves: Option<SandboxStatus>,
    /// Delay status lookups to exercise the remaining phase budget on a late poll.
    get_delay: Option<Duration>,
    /// When set, terminate announces itself and waits for the test before
    /// doing anything, so a test can look at the helm mid-removal.
    terminate_gate: Option<Arc<Gate>>,
    /// Hold Suspend at its API boundary to inspect routing and admission.
    suspend_gate: Option<Arc<Gate>>,
    /// Hold Resume before changing status, so the actor and API still agree
    /// that the sandbox is suspended throughout the observed request.
    resume_gate: Option<Arc<Gate>>,
    /// A separate marked fake owns only tunnel execution; FakeApi still
    /// supplies the lifecycle status. It holds no FakeApi, so
    /// keeping this service here cannot form an ownership cycle.
    tunnels: Option<super::super::Tensorlake>,
    /// Park resource acquisition before it owns a lease, to prove a hold
    /// cancels a late recipe read rather than starting forwards afterwards.
    connected_gate: Option<Arc<Gate>>,
    /// Hold the actor's status read after Suspend independently of the confirming API poll.
    suspended_status_gate: Option<Arc<Gate>>,
}

/// A pause point inside a fake call: the call notifies `entered`, then waits
/// for `release`. `Notify` keeps a permit, so neither side can miss the other.
#[derive(Default)]
struct Gate {
    entered: tokio::sync::Notify,
    release: tokio::sync::Notify,
}

/// An in-memory Tensorlake for removal, lifecycle and status checks.
/// Sandboxes are found by id or name, as the real API finds them.
#[derive(Clone, Default)]
struct FakeApi(Arc<Mutex<FakeState>>);

/// Lifecycle tests need the actor to observe the same sandbox the REST
/// service mutates. A separate offline status source would dial blindly
/// after a successful Suspend and hide the persistent-state contract.
#[async_trait::async_trait]
impl EnvironmentProvider for FakeApi {
    /// This observation fixture must fail if production sends creation or Settings work here.
    async fn places(&self) -> anyhow::Result<Vec<crate::environment::EnvironmentPlace>> {
        unreachable!("observation fixture")
    }
    async fn rebuild_recipe(
        &self,
        _: &str,
        _: farhelm_proto::Place,
        _: std::sync::Arc<crate::feed::FleetEvents>,
    ) -> anyhow::Result<()> {
        unreachable!("observation fixture")
    }
    async fn clean_recipe(
        &self,
        _: &str,
        _: &crate::environment::build::DeleteGuard,
    ) -> anyhow::Result<()> {
        unreachable!("observation fixture")
    }
    async fn ensure_prepared(
        &self,
        _: &str,
        _: &crate::environment::recipes::Recipe,
        _: farhelm_proto::Place,
        _: std::sync::Arc<crate::feed::FleetEvents>,
        _: &dyn crate::environment::PreparationProgress,
    ) -> anyhow::Result<crate::environment::PreparedArtifact> {
        unreachable!("observation fixture")
    }
    async fn create(
        &self,
        _: &crate::environment::EnvironmentBinding,
        _: Option<crate::environment::PreparedArtifact>,
        _: &dyn crate::environment::PreparationProgress,
    ) -> anyhow::Result<crate::environment::CreatedEnvironment> {
        unreachable!("observation fixture")
    }
    async fn list_owned(
        &self,
        _: farhelm_proto::Place,
    ) -> anyhow::Result<Vec<crate::environment::OwnedEnvironment>> {
        unreachable!("observation fixture")
    }

    async fn connected(
        &self,
        row: &HostRow,
        client: Arc<crate::client::SupervisorClient>,
        events: Arc<crate::feed::FleetEvents>,
    ) -> ConnectedResources {
        let (service, gate) = {
            let state = self.0.lock().unwrap();
            (state.tunnels.clone(), state.connected_gate.clone())
        };
        let Some(service) = service else {
            return ConnectedResources::default();
        };
        if let Some(gate) = gate {
            gate.entered.notify_one();
            gate.release.notified().await;
        }
        EnvironmentProvider::connected(&service, row, client, events).await
    }

    async fn status(
        &self,
        binding: &EnvironmentBinding,
    ) -> Result<EnvironmentStatus, StatusUnanswered> {
        let ProviderHandle::Tensorlake(binding) = &binding.handle else {
            panic!("the Tensorlake fake received another provider's binding");
        };
        let key = ApiKey::new(KEY.into());
        let answer = self.get_sandbox(&key, &binding.sandbox).await;
        if let Ok(info) = &answer {
            let gate = self.0.lock().unwrap().suspended_status_gate.take();
            if let Some(gate) = gate {
                assert!(matches!(
                    info.status,
                    SandboxStatus::Suspended | SandboxStatus::ResumeFailed
                ));
                gate.entered.notify_one();
                gate.release.notified().await;
            }
        }
        judged_status(binding, &key, answer)
    }

    async fn change_lifecycle(
        &self,
        _: crate::environment::lifecycle::Change<'_>,
    ) -> anyhow::Result<()> {
        unreachable!("lifecycle dispatch uses the test AppState's Tensorlake service")
    }

    async fn destroy(&self, _binding: &EnvironmentBinding) -> anyhow::Result<Destroyed> {
        unreachable!("destruction dispatch uses the test AppState's Tensorlake service")
    }
}

impl FakeApi {
    fn with_sandbox(self, id: &str, name: &str, status: SandboxStatus) -> Self {
        self.0
            .lock()
            .unwrap()
            .sandboxes
            .push((id.into(), name.into(), status));
        self
    }

    fn with_snapshot(self, id: &str, sandbox_id: &str) -> Self {
        self.0.lock().unwrap().snapshots.push(SnapshotInfo {
            id: id.into(),
            sandbox_id: Some(sandbox_id.into()),
            status: SnapshotStatus::Completed,
            snapshot_type: Some(SnapshotType::Filesystem),
            size_bytes: None,
            created_at: None,
        });
        self
    }

    fn failing(self, call: &'static str, error: TensorlakeError) -> Self {
        self.0.lock().unwrap().failures.push((call, error));
        self
    }

    /// Let the first status read answer, then fail the next `times` with
    /// `error`. The first is the lookup every start, Suspend and Resume makes
    /// before its wait begins.
    fn failing_reads_after_the_first(self, error: &TensorlakeError, times: usize) -> Self {
        {
            let reads = &mut self.0.lock().unwrap().reads;
            reads.push_back(Ok(StatusRead::Stored));
            reads.extend(std::iter::repeat_n(Err(error.clone()), times));
        }
        self
    }

    /// How many status reads were made.
    fn reads(&self) -> usize {
        self.calls()
            .iter()
            .filter(|c| c.starts_with("get "))
            .count()
    }

    fn calls(&self) -> Vec<String> {
        self.0.lock().unwrap().calls.clone()
    }

    fn snapshot_ids(&self) -> Vec<String> {
        let state = self.0.lock().unwrap();
        state.snapshots.iter().map(|s| s.id.clone()).collect()
    }

    /// Record the call and answer a scripted failure for it, if any.
    fn enter(
        &self,
        call: &'static str,
        argument: &str,
        key: &ApiKey,
    ) -> Result<(), TensorlakeError> {
        assert_eq!(key.expose(), KEY, "every call carries the saved key");
        let mut state = self.0.lock().unwrap();
        state.calls.push(format!("{call} {argument}"));
        match state.failures.iter().position(|(name, _)| *name == call) {
            Some(index) => Err(state.failures.remove(index).1),
            None => Ok(()),
        }
    }
}

fn not_found() -> TensorlakeError {
    TensorlakeError::NotFound {
        message: "not found".into(),
    }
}

#[async_trait::async_trait]
impl TensorlakeApi for FakeApi {
    async fn list_sandboxes(
        &self,
        _: &ApiKey,
        _: Option<&str>,
    ) -> Result<SandboxPage, TensorlakeError> {
        unimplemented!("removal never lists sandboxes")
    }

    async fn get_sandbox(
        &self,
        key: &ApiKey,
        sandbox: &str,
    ) -> Result<SandboxInfo, TensorlakeError> {
        self.enter("get", sandbox, key)?;
        let scripted = self.0.lock().unwrap().reads.pop_front().transpose()?;
        let delay = self.0.lock().unwrap().get_delay;
        if let Some(delay) = delay {
            // sleep-ok: provider latency drives the termination test's last lookup past the phase deadline
            tokio::time::sleep(delay).await;
        }
        let state = self.0.lock().unwrap();
        let (id, name, status) = state
            .sandboxes
            .iter()
            .find(|(id, name, _)| id == sandbox || name == sandbox)
            .cloned()
            .ok_or_else(not_found)?;
        let mut info = SandboxInfo {
            id,
            name: Some(name),
            status,
            created_at: None,
            image: None,
            resources: None,
            snapshot_id: None,
            error_details: (status == SandboxStatus::ResumeFailed)
                .then(|| "the snapshot could not be restored".to_string()),
            termination_reason: None,
            pending_reason: None,
            auto_resume: None,
        };
        match scripted {
            Some(StatusRead::Pending(reason)) => {
                info.status = SandboxStatus::Pending;
                info.pending_reason = reason.map(str::to_owned);
            }
            Some(StatusRead::Terminated { code, details }) => {
                info.status = SandboxStatus::Terminated;
                info.termination_reason = Some(code.into());
                info.error_details = Some(details.into());
            }
            Some(StatusRead::Stored) | None => {}
        }
        Ok(info)
    }

    async fn create_sandbox(
        &self,
        key: &ApiKey,
        request: &CreateSandbox,
    ) -> Result<CreatedSandbox, TensorlakeError> {
        self.enter("create", &request.name, key)?;
        // A successful create reaches Running once any scripted pending
        // replies run out. The returned ID must work for the first poll.
        let mut state = self.0.lock().unwrap();
        assert!(state.sandboxes.is_empty(), "unexpected second create");
        let sandbox_id = "sbx-1".to_string();
        state.sandboxes.push((
            sandbox_id.clone(),
            request.name.clone(),
            SandboxStatus::Running,
        ));
        Ok(CreatedSandbox {
            sandbox_id,
            status: SandboxStatus::Pending,
        })
    }

    async fn suspend_sandbox(&self, key: &ApiKey, sandbox: &str) -> Result<(), TensorlakeError> {
        let gate = self.0.lock().unwrap().suspend_gate.clone();
        if let Some(gate) = gate {
            gate.entered.notify_one();
            gate.release.notified().await;
        }
        self.enter("suspend", sandbox, key)?;
        self.0
            .lock()
            .unwrap()
            .sandboxes
            .iter_mut()
            .find(|(id, name, _)| id == sandbox || name == sandbox)
            .ok_or_else(not_found)?
            .2 = SandboxStatus::Suspended;
        Ok(())
    }

    async fn resume_sandbox(&self, key: &ApiKey, sandbox: &str) -> Result<(), TensorlakeError> {
        let gate = self.0.lock().unwrap().resume_gate.clone();
        if let Some(gate) = gate {
            gate.entered.notify_one();
            gate.release.notified().await;
        }
        self.enter("resume", sandbox, key)?;
        self.0
            .lock()
            .unwrap()
            .sandboxes
            .iter_mut()
            .find(|(id, name, _)| id == sandbox || name == sandbox)
            .ok_or_else(not_found)?
            .2 = SandboxStatus::Running;
        Ok(())
    }

    async fn terminate_sandbox(&self, key: &ApiKey, sandbox: &str) -> Result<(), TensorlakeError> {
        let gate = self.0.lock().unwrap().terminate_gate.clone();
        if let Some(gate) = gate {
            gate.entered.notify_one();
            gate.release.notified().await;
        }
        self.enter("terminate", sandbox, key)?;
        let mut state = self.0.lock().unwrap();
        let leaves = state.terminate_leaves.unwrap_or(SandboxStatus::Terminated);
        let entry = state
            .sandboxes
            .iter_mut()
            .find(|(id, name, _)| id == sandbox || name == sandbox)
            .ok_or_else(not_found)?;
        entry.2 = leaves;
        Ok(())
    }

    async fn create_snapshot(
        &self,
        _: &ApiKey,
        _: &str,
        _: SnapshotType,
    ) -> Result<CreatedSnapshot, TensorlakeError> {
        unimplemented!("removal never snapshots")
    }

    async fn get_snapshot(&self, _: &ApiKey, _: &str) -> Result<SnapshotInfo, TensorlakeError> {
        unimplemented!("removal lists snapshots instead")
    }

    async fn list_snapshots(&self, key: &ApiKey) -> Result<SnapshotList, TensorlakeError> {
        self.enter("list-snapshots", "", key)?;
        Ok(SnapshotList {
            snapshots: self.0.lock().unwrap().snapshots.clone(),
        })
    }

    async fn delete_snapshot(&self, key: &ApiKey, snapshot: &str) -> Result<(), TensorlakeError> {
        self.enter("delete-snapshot", snapshot, key)?;
        let mut state = self.0.lock().unwrap();
        let before = state.snapshots.len();
        state.snapshots.retain(|s| s.id != snapshot);
        if state.snapshots.len() == before {
            return Err(not_found());
        }
        Ok(())
    }
}

/// A store with an API key saved, its directory, and a service over `api`.
async fn service(api: &FakeApi) -> (tempfile::TempDir, HelmStore, Tensorlake) {
    let dir = tempfile::tempdir().expect("tempdir");
    let store = HelmStore::open(&dir.path().join("helm.db"))
        .await
        .expect("open a fresh store");
    store
        .save_tensorlake_config(SaveSettings {
            api_key: Some(KEY.into()),
            clear_api_key: false,
            create_without_asking: None,
        })
        .await
        .map_err(|_| "save failed")
        .expect("save the API key");
    let tensorlake = Tensorlake::detached(store.clone()).with_api(Arc::new(api.clone()));
    (dir, store, tensorlake)
}

/// The stored row for `host`.
async fn row(store: &HelmStore, host: crate::store::HostId) -> HostRow {
    store
        .list_hosts()
        .await
        .unwrap()
        .into_iter()
        .find(|row| row.id == host)
        .expect("the host row exists")
}

/// Some tests care only about the outcome of starting a prepared sandbox.
/// An unexpected request to prepare a new snapshot still fails those tests.
struct NoProgress;

#[async_trait::async_trait]
impl crate::environment::PreparationProgress for NoProgress {
    async fn needed(&self) {
        unreachable!()
    }
    async fn step(&self, _: String) {}
}

/// Put progress in the same log as requests to catch a message published
/// only after the slow call it was meant to explain.
#[async_trait::async_trait]
impl crate::environment::PreparationProgress for FakeApi {
    async fn needed(&self) {
        unreachable!("the snapshot is already prepared")
    }
    async fn step(&self, text: String) {
        self.0.lock().unwrap().calls.push(format!("step {text}"));
    }
}

/// The name both kinds of row get in the start tests below.
const START_SANDBOX: &str = "farhelm-sess-k7q2-owned-abcd";

/// Who starts the sandbox in the tests below, and whose it is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Starter {
    /// Setup of a host the user added.
    Setup,
    /// Setup run again on a sandbox that a failed session launch left behind.
    SetupOfALeftover,
    /// A session launch, which goes through the provider trait.
    Launch,
}

/// Run a start against `api` and return its error text, or the empty string for
/// one that succeeds. `recorded` says whether the row has the sandbox's ID;
/// without it the row never asked for a sandbox.
async fn start_failure(api: &FakeApi, starter: Starter, recorded: bool) -> String {
    let (_dir, store, tensorlake) = service(api).await;
    let host = match (starter, recorded) {
        (Starter::Setup, _) => {
            let id = recorded.then_some("sbx-1");
            plant(&store, "dev", START_SANDBOX, "rust", id).await
        }
        (_, true) => register_owned_sandbox(&store).await,
        (_, false) => register_unrequested_session_sandbox(&store).await,
    };
    let stored = row(&store, host).await;
    assert_eq!(stored.is_session_owned(), starter != Starter::Setup);
    let binding = stored.environment_binding().unwrap();
    let error = if starter == Starter::Launch {
        tensorlake.create(&binding, None, api).await.err()
    } else {
        tensorlake
            .create_recorded(&binding, None, None, None, api, None)
            .await
            .err()
    };
    error.map_or_else(String::new, |error| error.to_string())
}

/// The create request, startup and SSH can each take time. A pending
/// reason should survive a missed poll and disappear when Tensorlake
/// withdraws it or the gateway becomes the only thing left to wait for.
#[farhelm_testtrace::test(start_paused = true)]
async fn creation_progress_follows_the_wait_through_ssh() {
    let api = FakeApi::default();
    api.0.lock().unwrap().reads.extend([
        Ok(StatusRead::Stored), // Initial lookup finds no sandbox.
        Ok(StatusRead::Pending(None)),
        Ok(StatusRead::Pending(Some("no_capacity"))),
        Err(TensorlakeError::Transport("connection reset".into())),
        Ok(StatusRead::Pending(Some(" "))),
        Ok(StatusRead::Pending(Some("no_resources_available"))),
        Ok(StatusRead::Stored), // Running.
    ]);
    let (dir, store, tensorlake) = service(&api).await;
    let host = plant(&store, "dev", START_SANDBOX, "rust", None).await;
    let binding = row(&store, host).await.environment_binding().unwrap();
    let facts = crate::environment::recipes::PreparedInstallFacts {
        home: "/home/sandbox".into(),
        farhelm_path: "/home/sandbox/.local/lib/farhelm/farhelm".into(),
        state_dir: "/home/sandbox/.local/share/farhelm".into(),
        farhelm_version: farhelm_proto::BUILD_VERSION.into(),
    };
    // Unit-test provisioning selects the offline backend. Its explicit
    // refusal proves the step changed before the SSH wait returned.
    let backend = crate::provisioning::ProductionProvisioning::new(
        store.clone(),
        dir.path(),
        crate::provisioning::PayloadSelection::Default,
        crate::RELEASE_BUILD,
        None,
    )
    .unwrap()
    .delivery
    .backend()
    .unwrap();
    let error = tensorlake
        .create_recorded(
            &binding,
            Some(crate::tensorlake::api::SandboxSource::Snapshot(
                "prepared".into(),
            )),
            Some(&facts),
            None,
            &api,
            Some(backend),
        )
        .await
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        "this backend cannot wait for Tensorlake SSH"
    );
    assert_eq!(
        api.calls(),
        [
            format!("get {START_SANDBOX}"),
            "step Asking Tensorlake for a sandbox. This can take several minutes when Tensorlake is busy.".into(),
            format!("create {START_SANDBOX}"),
            "step Waiting for the sandbox to start.".into(),
            "get sbx-1".into(),
            "get sbx-1".into(),
            "step waiting for Tensorlake capacity".into(),
            "get sbx-1".into(),
            "get sbx-1".into(),
            "step Waiting for the sandbox to start.".into(),
            "get sbx-1".into(),
            "step waiting for Tensorlake capacity".into(),
            "get sbx-1".into(),
            "step Connecting to the sandbox.".into(),
        ]
    );
}

/// A lost create reply sends us back to Tensorlake to look up the name.
/// That can be a long wait in its own right. Retire the create note
/// before asking. A reason from the lookup must be visible even before
/// the first poll by ID returns.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_lost_create_reply_replaces_the_busy_note_before_recovery() {
    // The name is absent on the first lookup, but the sandbox exists by
    // the time we look again after losing the reply.
    let api = FakeApi::default()
        .with_sandbox("sbx-1", START_SANDBOX, SandboxStatus::Running)
        .failing(
            "create",
            TensorlakeError::Transport("connection reset".into()),
        );
    api.0.lock().unwrap().reads.extend([
        Err(not_found()),
        Ok(StatusRead::Pending(Some("no_resources_available"))),
    ]);
    let (_dir, store, tensorlake) = service(&api).await;
    let host = plant(&store, "dev", START_SANDBOX, "rust", None).await;
    let binding = row(&store, host).await.environment_binding().unwrap();
    let created = tensorlake
        .create_recorded(
            &binding,
            Some(crate::tensorlake::api::SandboxSource::Snapshot(
                "prepared".into(),
            )),
            None,
            None,
            &api,
            None,
        )
        .await
        .unwrap();
    assert!(!created, "the lookup recovered an existing sandbox");
    assert_eq!(
        api.calls(),
        [
            format!("get {START_SANDBOX}"),
            "step Asking Tensorlake for a sandbox. This can take several minutes when Tensorlake is busy.".into(),
            format!("create {START_SANDBOX}"),
            "step Waiting for the sandbox to start.".into(),
            format!("get {START_SANDBOX}"),
            "step waiting for Tensorlake capacity".into(),
            "get sbx-1".into(),
        ]
    );
}

/// After a lost create reply, Running by name calls for confirmation
/// by ID. Only a new answer can put us back in the ordinary start wait,
/// including Pending without a reason.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_recovered_running_sandbox_needs_confirmation_until_the_next_answer() {
    let api = FakeApi::default()
        .with_sandbox("sbx-1", START_SANDBOX, SandboxStatus::Running)
        .failing("create", TensorlakeError::Decode);
    api.0.lock().unwrap().reads.extend([
        Err(not_found()),
        Ok(StatusRead::Stored),
        Err(TensorlakeError::from_status(503, "busy".into())),
        Ok(StatusRead::Pending(None)),
        Ok(StatusRead::Stored),
    ]);
    let (_dir, store, tensorlake) = service(&api).await;
    let host = plant(&store, "dev", START_SANDBOX, "rust", None).await;
    let binding = row(&store, host).await.environment_binding().unwrap();
    let source = crate::tensorlake::api::SandboxSource::Snapshot("prepared".into());
    assert!(
        !tensorlake
            .create_recorded(&binding, Some(source), None, None, &api, None)
            .await
            .unwrap()
    );
    assert_eq!(
        &api.calls()[5..],
        [
            "step Checking that the sandbox is running.",
            "get sbx-1",
            "get sbx-1",
            "step Waiting for the sandbox to start.",
            "get sbx-1",
        ]
    );
}

/// A lost create reply can leave only one chance to learn why the sandbox
/// ended. Save its ID for cleanup even when the name lookup already shows
/// termination. A later 404 would hide the provider's diagnosis.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_terminated_recovery_records_the_sandbox_and_reports_its_reason() {
    let api = FakeApi::default()
        .with_sandbox("sbx-1", START_SANDBOX, SandboxStatus::Terminated)
        .failing("create", TensorlakeError::Decode);
    api.0.lock().unwrap().reads.extend([
        Err(not_found()),
        Ok(StatusRead::Terminated {
            code: "no_capacity",
            details: "No free CPUs",
        }),
        Err(not_found()),
    ]);
    let (_dir, store, tensorlake) = service(&api).await;
    let host = plant(&store, "dev", START_SANDBOX, "rust", None).await;
    let binding = row(&store, host).await.environment_binding().unwrap();
    let error = tensorlake
        .create_recorded(
            &binding,
            Some(crate::tensorlake::api::SandboxSource::Snapshot(
                "prepared".into(),
            )),
            None,
            None,
            &api,
            None,
        )
        .await
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        "Tensorlake terminated this sandbox: no capacity available — No free CPUs. Delete this host and add a new one"
    );
    assert_eq!(api.reads(), 2, "the initial lookup and recovery only");
    let saved = row(&store, host).await.tensorlake.unwrap();
    assert_eq!(saved.sandbox_id.as_deref(), Some("sbx-1"));
    assert_eq!(saved.pending_create_at, None);
}

/// A failed check says nothing about capacity. At timeout the latest
/// answer still counts, even if it came from adoption or withdrew a
/// previous reason.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_start_timeout_uses_the_last_answer_even_if_later_checks_fail() {
    for (first_poll, pending) in [
        (None, " (waiting for Tensorlake capacity)"),
        (
            Some(StatusRead::Pending(Some("loading image"))),
            " (loading image)",
        ),
        (Some(StatusRead::Pending(None)), ""),
    ] {
        let api = FakeApi::default().with_sandbox("sbx-1", START_SANDBOX, SandboxStatus::Pending);
        {
            let reads = &mut api.0.lock().unwrap().reads;
            reads.push_back(Ok(StatusRead::Pending(Some("no_capacity")))); // Adoption.
            if let Some(answer) = first_poll {
                reads.push_back(Ok(answer));
            }
            reads.extend(std::iter::repeat_n(
                Err(TensorlakeError::from_status(503, "busy".into())),
                // The poll at the deadline can run before timeout wins.
                // Don't let the fake revert to a successful Pending reply.
                10_000,
            ));
        }
        assert_eq!(
            start_failure(&api, Starter::Setup, true).await,
            format!(
                "Tensorlake did not start the sandbox within 15 minutes{pending}; the last status check failed: \
                 Tensorlake answered HTTP 503: busy. Run setup again"
            )
        );
        assert!(!api.0.lock().unwrap().reads.is_empty());
        assert_eq!(
            &api.calls()[..3],
            [
                "get sbx-1",
                "step waiting for Tensorlake capacity",
                "get sbx-1"
            ]
        );
    }
}

/// The provider's short code can obscure the actual cause. Keep both
/// parts of its answer alongside the advice for the retained host.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_terminated_start_keeps_the_reason_and_details() {
    let api = FakeApi::default().with_sandbox("sbx-1", START_SANDBOX, SandboxStatus::Pending);
    api.0.lock().unwrap().reads.extend([
        Ok(StatusRead::Stored),
        Ok(StatusRead::Terminated {
            code: "no_capacity",
            details: "No free CPUs",
        }),
    ]);
    assert_eq!(
        start_failure(&api, Starter::Setup, true).await,
        "Tensorlake terminated this sandbox: no capacity available — No free CPUs. \
         Delete this host and add a new one"
    );
    // Adoption goes straight to waiting for startup. No create was sent.
    assert_eq!(
        api.calls(),
        [
            "get sbx-1",
            "step Waiting for the sandbox to start.",
            "get sbx-1"
        ]
    );
}

/// Spec: every way a start can fail for good gives a next step that fits who is
/// running. Setup says what to do with its host, also on a sandbox that a
/// failed launch left behind. A launch says to launch again and nothing about a
/// host: where its cleanup fails too, it adds that itself (R-DS5H8).
///
/// Why: a failed launch deletes its host before the user reads the message, so
/// "delete this host" and "run setup again" pointed at nothing. Setup keeps its
/// host whoever owns the sandbox, so launching again would not help there.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_failed_start_advises_by_who_is_running() {
    const LAUNCH_AGAIN: &str = "Launch again";
    let collision = format!(
        "A sandbox named {START_SANDBOX} already exists, but Farhelm has no record of asking for it."
    );
    let gone = format!(
        "Tensorlake no longer has sandbox {START_SANDBOX} (it was terminated or deleted outside Farhelm)."
    );
    for (status, recorded, failure, setup) in [
        (
            Some(SandboxStatus::Terminated),
            true,
            "Tensorlake terminated this sandbox: no reason given.",
            "Delete this host and add a new one",
        ),
        (
            Some(SandboxStatus::Pending),
            true,
            "Tensorlake did not start the sandbox within 15 minutes.",
            "Run setup again",
        ),
        (
            Some(SandboxStatus::Running),
            false,
            collision.as_str(),
            "Delete this host entry and add a new host. Deleting this entry leaves the existing sandbox untouched",
        ),
        (
            None,
            false,
            "The sandbox disappeared before setup.",
            "Run setup again",
        ),
        (
            None,
            true,
            gone.as_str(),
            "Delete this host to remove it from the list",
        ),
    ] {
        for (starter, advice) in [
            (Starter::Setup, setup),
            (Starter::SetupOfALeftover, setup),
            (Starter::Launch, LAUNCH_AGAIN),
        ] {
            let mut api = FakeApi::default();
            if let Some(status) = status {
                api = api.with_sandbox("sbx-1", START_SANDBOX, status);
            }
            assert_eq!(
                start_failure(&api, starter, recorded).await,
                format!("{failure} {advice}"),
                "{starter:?}"
            );
        }
    }
}

/// Spec: a start goes on after a status read that fails in passing, and
/// succeeds once the sandbox runs. When the reads keep failing, the wait ends
/// at its 15 minutes and names the last error. An earlier Running means
/// it was confirmation that failed. A rejected key ends it after
/// that one read.
///
/// Why: the wait is meant to last 15 minutes. Ending it for one lost reply
/// deleted a session's new sandbox and reported "Not launched."
#[farhelm_testtrace::test(start_paused = true)]
async fn a_start_outlives_a_failed_status_read() {
    let sandbox =
        || FakeApi::default().with_sandbox("sbx-1", START_SANDBOX, SandboxStatus::Running);
    let busy = TensorlakeError::from_status(503, "busy".into());

    for error in [
        &busy,
        &TensorlakeError::Transport("connection reset".into()),
    ] {
        let api = sandbox().failing_reads_after_the_first(error, 1);
        assert_eq!(
            start_failure(&api, Starter::Launch, true).await,
            "",
            "{error}"
        );
        assert_eq!(api.reads(), 3, "the lookup, the failed read, the answer");
    }

    let api = sandbox().failing_reads_after_the_first(&busy, 10_000);
    let began = tokio::time::Instant::now();
    assert_eq!(
        start_failure(&api, Starter::Setup, true).await,
        "Farhelm could not confirm within 15 minutes that the sandbox was running; the last status check failed: \
         Tensorlake answered HTTP 503: busy. Run setup again"
    );
    assert_eq!(
        &api.calls()[..3],
        [
            "get sbx-1",
            "step Checking that the sandbox is running.",
            "get sbx-1"
        ]
    );
    assert!(began.elapsed() >= Duration::from_secs(900));

    let rejected = TensorlakeError::from_status(401, "revoked".into());
    let api = sandbox().failing_reads_after_the_first(&rejected, 1);
    assert_eq!(
        start_failure(&api, Starter::Setup, true).await,
        rejected.to_string()
    );
    assert_eq!(api.reads(), 2);

    // A sandbox deleted during the wait can't be brought back either.
    let deleted = TensorlakeError::from_status(404, "gone".into());
    let api = sandbox().failing_reads_after_the_first(&deleted, 1);
    assert_eq!(
        start_failure(&api, Starter::Setup, true).await,
        format!(
            "Tensorlake no longer has sandbox {START_SANDBOX} (it was terminated or deleted \
             outside Farhelm). Delete this host to remove it from the list"
        )
    );
}

/// Spec: when Farhelm cannot read its recipes during a Rebuild or a cleanup, the
/// user gets the general message and the log gets one warning with the cause:
/// the recipe that cannot be decoded, or the database's own error.
///
/// Why: both used to drop the error, so nobody could tell from the message or
/// the log what went wrong.
#[farhelm_testtrace::test]
async fn a_recipes_storage_failure_reaches_the_log() {
    let (_dir, store, tensorlake) = service(&FakeApi::default()).await;
    let events = Arc::new(crate::feed::FleetEvents::new());
    crate::environment::recipes::tests_support::create(&store, "garbled").await;
    store
        .conn()
        .call("garble a recipe", |conn| {
            Ok(conn
                .execute_batch("UPDATE tensorlake_recipes SET state_json = '{\"snapshot\": 7}'")?)
        })
        .await
        .unwrap();
    let garbled = tensorlake
        .rebuild_recipe(
            "garbled",
            farhelm_proto::Place::TensorlakeAccount,
            Arc::clone(&events),
        )
        .await
        .unwrap_err();
    let deletion = tensorlake
        .builds()
        .begin_delete("rust", tensorlake.builds().import_generation(), &events)
        .unwrap();
    store
        .conn()
        .call("break the recipes", |conn| {
            Ok(conn.execute_batch("DROP TABLE tensorlake_recipes")?)
        })
        .await
        .unwrap();

    let rebuild = tensorlake
        .rebuild_recipe(
            "other",
            farhelm_proto::Place::TensorlakeAccount,
            Arc::clone(&events),
        )
        .await
        .unwrap_err();
    let cleanup = tensorlake
        .clean_recipe("rust", &deletion)
        .await
        .unwrap_err();
    let log = crate::test_capture::current();
    let build = "could not read or record recipe build ownership";
    let clean = "could not read or record recipe cleanup ownership";
    for (error, message) in [(garbled, build), (rebuild, build), (cleanup, clean)] {
        assert_eq!(error.to_string(), message);
    }
    let causes = |message| -> Vec<String> {
        crate::test_capture::matching(&log, message)
            .iter()
            .map(|event| {
                event
                    .field("error")
                    .expect("the cause is logged")
                    .to_string()
            })
            .collect()
    };
    let builds = causes(build);
    assert_eq!(builds.len(), 2, "{builds:?}");
    assert!(builds[0].contains("garbled"), "{builds:?}");
    assert!(builds[1].contains("no such table"), "{builds:?}");
    let cleanups = causes(clean);
    assert_eq!(cleanups.len(), 1, "{cleanups:?}");
    assert!(cleanups[0].contains("no such table"), "{cleanups:?}");
}

/// Setup that finds the sandbox suspended says to resume it, also on a sandbox
/// that a failed session launch left behind, because it keeps the sandbox. A
/// session launch doesn't: it may already have deleted the sandbox by the time
/// the user sees the error. Setup adds the instruction to run it again itself.
/// Even one suspension answer must reach setup. A later outage would
/// otherwise leave the host held and prevent Hosts from offering Resume.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_suspension_during_creation_suggests_resume_only_where_the_sandbox_is_kept() {
    let name = "farhelm-sess-k7q2-owned-abcd";
    for (status, setup, launch) in [
        (
            SandboxStatus::Suspending,
            "The sandbox is suspending. Wait for it to finish, then resume it",
            "The sandbox started suspending during launch. Launch again",
        ),
        (
            SandboxStatus::Suspended,
            "The sandbox is suspended. Resume it first",
            "The sandbox was suspended during launch. Launch again",
        ),
        (
            SandboxStatus::ResumeFailed,
            "The sandbox is suspended. Resume it first",
            "The sandbox was suspended during launch. Launch again",
        ),
    ] {
        for session_owned in [false, true] {
            let mut api = FakeApi::default().with_sandbox("sbx-1", name, status);
            if !session_owned {
                let busy = TensorlakeError::from_status(503, "busy".into());
                api = api.failing_reads_after_the_first(&busy, 10_000);
            }
            let (_dir, store, tensorlake) = service(&api).await;
            let host = if session_owned {
                register_owned_sandbox(&store).await
            } else {
                plant(&store, "dev", name, "rust", Some("sbx-1")).await
            };
            let stored = row(&store, host).await;
            assert_eq!(stored.is_session_owned(), session_owned);
            let binding = stored.environment_binding().unwrap();
            let error = tensorlake
                .create_recorded(&binding, None, None, None, &NoProgress, None)
                .await
                .unwrap_err();
            assert_eq!(error.to_string(), setup, "session_owned: {session_owned}");
            assert_eq!(api.reads(), 1, "recovery already settled setup");
            if session_owned {
                let error = tensorlake
                    .create(&binding, None, &NoProgress)
                    .await
                    .err()
                    .expect("a suspended sandbox ends the launch");
                assert_eq!(error.to_string(), launch);
            }
        }
    }
}

/// Why: removing a Tensorlake host must stop everything it bills for, and
/// suspend snapshots outlive their sandbox (D6, goal criterion 5).
///
/// Spec: with the sandbox id recorded, removal terminates the sandbox, waits
/// until Tensorlake reports it terminated, then deletes exactly the
/// snapshots whose source is that sandbox, in that order, and the proof it
/// returns lets the store forget the row. Another sandbox's snapshot stays.
#[farhelm_testtrace::test]
async fn removal_terminates_then_sweeps_the_sandboxes_snapshots() {
    let api = FakeApi::default()
        .with_sandbox(
            "sbx-1",
            "farhelm-host-k7q2-dev-m3x9",
            SandboxStatus::Running,
        )
        .with_snapshot("snap-a", "sbx-1")
        .with_snapshot("snap-other", "sbx-2")
        .with_snapshot("snap-b", "sbx-1");
    let (_dir, store, tensorlake) = service(&api).await;
    let host = plant(
        &store,
        "dev",
        "farhelm-host-k7q2-dev-m3x9",
        "rust",
        Some("sbx-1"),
    )
    .await;
    let proof = tensorlake
        .delete_sandbox(&row(&store, host).await)
        .await
        .expect("the sandbox is deleted");
    assert_eq!(
        api.calls(),
        [
            "terminate sbx-1",
            "get sbx-1",
            "list-snapshots ",
            "delete-snapshot snap-a",
            "delete-snapshot snap-b",
        ]
    );
    assert_eq!(api.snapshot_ids(), ["snap-other"]);
    store
        .remove_host_row(host, Some(&proof))
        .await
        .expect("the proof lets the store forget the row");
    assert!(
        store
            .list_hosts()
            .await
            .unwrap()
            .iter()
            .all(|r| r.id != host)
    );
}

/// Why: a user can take a snapshot of a sandbox and base a recipe on it.
/// Deleting the sandbox used to delete that snapshot too, and the recipe
/// could not be built again.
///
/// Spec: of a sandbox's snapshots, the one a recipe names as its base stays
/// and every other goes. The removal still counts as finished, so the store
/// forgets the row and the kept snapshot holds nothing back.
#[farhelm_testtrace::test]
async fn removal_keeps_the_snapshot_a_recipe_uses_as_its_base() {
    let base = "userssnapshot00000001";
    let api = FakeApi::default()
        .with_sandbox(
            "sbx-1",
            "farhelm-host-k7q2-dev-m3x9",
            SandboxStatus::Running,
        )
        .with_snapshot("snap-a", "sbx-1")
        .with_snapshot(base, "sbx-1")
        .with_snapshot("snap-b", "sbx-1");
    let (_dir, store, tensorlake) = service(&api).await;
    let host = plant(
        &store,
        "dev",
        "farhelm-host-k7q2-dev-m3x9",
        "rust",
        Some("sbx-1"),
    )
    .await;
    tests_support::create(&store, "ordinary").await;
    tests_support::create_on_snapshot(&store, "from-dev", base).await;
    let proof = tensorlake
        .delete_sandbox(&row(&store, host).await)
        .await
        .expect("the sandbox is deleted");
    assert_eq!(api.snapshot_ids(), [base]);
    store
        .remove_host_row(host, Some(&proof))
        .await
        .expect("the proof lets the store forget the row");
}

/// Why: while a recipe can't be read, any of the sandbox's snapshots might be
/// its base, and a snapshot deleted on a guess is gone for good.
///
/// Spec: with one unreadable recipe, a removal terminates the sandbox but
/// deletes none of its snapshots, and fails with a 503 refusal that names the
/// recipe and says what to do. The store keeps the row. Once the recipe can
/// be read, removing again deletes the snapshots, except that recipe's base.
#[farhelm_testtrace::test]
async fn a_removal_that_cannot_read_the_recipes_deletes_no_snapshot() {
    let base = "userssnapshot00000001";
    let api = FakeApi::default()
        .with_sandbox(
            "sbx-1",
            "farhelm-host-k7q2-dev-m3x9",
            SandboxStatus::Running,
        )
        .with_snapshot(base, "sbx-1")
        .with_snapshot("snap-a", "sbx-1");
    let (_dir, store, tensorlake) = service(&api).await;
    let host = plant(
        &store,
        "dev",
        "farhelm-host-k7q2-dev-m3x9",
        "rust",
        Some("sbx-1"),
    )
    .await;
    tests_support::create_on_snapshot(&store, "from-dev", base).await;
    let readable = tests_support::replace_spec(&store, "from-dev", "{}").await;

    let error = tensorlake
        .delete_sandbox(&row(&store, host).await)
        .await
        .expect_err("unreadable recipes fail the removal");
    let refusal = error
        .downcast_ref::<crate::SupervisorError>()
        .expect("a helm refusal");
    assert_eq!(refusal.kind(), ErrorKind::Unavailable);
    let message = error.to_string();
    for part in [
        "left the remaining snapshots alone",
        "from-dev",
        "Once Farhelm can read its recipes, use Delete sandbox in Hosts to finish.",
    ] {
        assert!(message.contains(part), "{part:?} missing from {message}");
    }
    assert_eq!(
        api.calls(),
        ["terminate sbx-1", "get sbx-1", "list-snapshots "],
        "the sandbox is gone, the listing came first, and no delete was tried"
    );
    assert_eq!(api.snapshot_ids(), [base, "snap-a"]);
    let refused = store
        .remove_ssh_host(host)
        .await
        .expect_err("no proof, no forgetting");
    assert!(matches!(
        refused.downcast_ref::<HostStoreError>(),
        Some(HostStoreError::SandboxNotDeleted(id)) if *id == host
    ));

    tests_support::replace_spec(&store, "from-dev", &readable).await;
    let proof = tensorlake
        .delete_sandbox(&row(&store, host).await)
        .await
        .expect("removing again finishes");
    assert_eq!(api.snapshot_ids(), [base]);
    store
        .remove_host_row(host, Some(&proof))
        .await
        .expect("the proof lets the store forget the row");
}

/// Why: a removal that crashed or failed partway is finished by removing
/// again (goal criterion 5), so every step must accept that its work was
/// already done.
///
/// Spec: a second removal of the same row, after the first deleted
/// everything, succeeds: the terminate and the termination poll both answer
/// not-found, which count as done, and there is nothing left to sweep. So
/// does a removal whose terminate and snapshot delete answer not-found
/// outright.
#[farhelm_testtrace::test]
async fn removal_is_idempotent() {
    let api = FakeApi::default()
        .with_sandbox(
            "sbx-1",
            "farhelm-host-k7q2-dev-m3x9",
            SandboxStatus::Suspended,
        )
        .with_snapshot("snap-a", "sbx-1");
    let (_dir, store, tensorlake) = service(&api).await;
    let host = plant(
        &store,
        "dev",
        "farhelm-host-k7q2-dev-m3x9",
        "rust",
        Some("sbx-1"),
    )
    .await;
    let planted = row(&store, host).await;
    tensorlake
        .delete_sandbox(&planted)
        .await
        .expect("first removal");
    // Tensorlake forgets a terminated sandbox eventually; the retry meets that.
    api.0.lock().unwrap().sandboxes.clear();
    tensorlake
        .delete_sandbox(&planted)
        .await
        .expect("a second removal finds nothing left and succeeds");
    let after_first = api
        .calls()
        .iter()
        .position(|c| c == "delete-snapshot snap-a")
        .unwrap();
    assert_eq!(
        api.calls()[after_first + 1..],
        ["terminate sbx-1", "get sbx-1", "list-snapshots "]
    );

    let api = FakeApi::default()
        .with_sandbox(
            "sbx-1",
            "farhelm-host-k7q2-dev-m3x9",
            SandboxStatus::Running,
        )
        .with_snapshot("snap-a", "sbx-1")
        .failing("terminate", not_found())
        .failing("delete-snapshot", not_found());
    let (_dir, store, tensorlake) = service(&api).await;
    let host = plant(
        &store,
        "dev",
        "farhelm-host-k7q2-dev-m3x9",
        "rust",
        Some("sbx-1"),
    )
    .await;
    // The scripted terminate answers not-found without terminating; the
    // poll must still see an end, so the sandbox is gone by then.
    api.0.lock().unwrap().sandboxes.clear();
    tensorlake
        .delete_sandbox(&row(&store, host).await)
        .await
        .expect("not-found from terminate and delete counts as done");
}

/// Why: the row is written before the sandbox is created (P3), so a create
/// that never answered leaves a row with no recorded id; removing it must
/// still work, and must find the sandbox by name if it did come up.
///
/// Spec: a never-sent row makes no API calls. An outstanding create permits
/// recovery by name, followed by termination and a sweep of the returned ID.
#[farhelm_testtrace::test]
async fn removal_without_a_recorded_id_finds_the_sandbox_by_name() {
    let api = FakeApi::default();
    let (_dir, store, tensorlake) = service(&api).await;
    let host = plant(&store, "dev", "farhelm-host-k7q2-dev-m3x9", "rust", None).await;
    tensorlake
        .delete_sandbox(&row(&store, host).await)
        .await
        .expect("a sandbox that never existed needs nothing deleted");
    assert!(
        api.calls().is_empty(),
        "a never-sent row grants no name lookup"
    );

    let api = FakeApi::default()
        .with_sandbox(
            "sbx-9",
            "farhelm-host-k7q2-dev-m3x9",
            SandboxStatus::Running,
        )
        .with_snapshot("snap-a", "sbx-9");
    let (_dir, store, tensorlake) = service(&api).await;
    let host = plant(&store, "dev", "farhelm-host-k7q2-dev-m3x9", "rust", None).await;
    store
        .set_tensorlake_pending_create(
            host,
            Some((
                crate::environment::recipes::now_secs(),
                crate::tensorlake::reach::fingerprint_of(KEY),
            )),
        )
        .await
        .unwrap();
    assert!(
        row(&store, host)
            .await
            .tensorlake
            .unwrap()
            .pending_create_at
            .is_some()
    );
    tensorlake
        .delete_sandbox(&row(&store, host).await)
        .await
        .expect("the sandbox found by name is deleted");
    assert_eq!(
        api.calls(),
        [
            "get farhelm-host-k7q2-dev-m3x9",
            "terminate sbx-9",
            "get sbx-9",
            "list-snapshots ",
            "delete-snapshot snap-a",
        ]
    );
}

/// Why: a terminated sandbox's name can stop resolving, so an id a removal
/// recovered by name and then lost would make the retry take "never
/// existed" and forget the host while the snapshots the first attempt did
/// not sweep keep billing (goal criterion 5).
///
/// Spec: a removal with an outstanding create saves the id it found by
/// name before terminating. When it cannot save the id, it fails with the
/// sandbox untouched and the create still pending. When it can and its
/// snapshot listing then fails, the row keeps that id, and a retry after the
/// name stops resolving terminates and sweeps by the saved id before issuing
/// its proof.
#[farhelm_testtrace::test]
async fn a_recovered_id_is_saved_before_terminating_so_a_retry_still_sweeps() {
    let api = FakeApi::default()
        .with_sandbox(
            "sbx-9",
            "farhelm-host-k7q2-dev-m3x9",
            SandboxStatus::Running,
        )
        .with_snapshot("snap-a", "sbx-9")
        .failing(
            "list-snapshots",
            TensorlakeError::Status {
                status: 500,
                message: "try later".into(),
            },
        );
    let (_dir, store, tensorlake) = service(&api).await;
    let host = plant(&store, "dev", "farhelm-host-k7q2-dev-m3x9", "rust", None).await;
    let pending = crate::environment::recipes::now_secs();
    let key = crate::tensorlake::reach::fingerprint_of(KEY);
    store
        .set_tensorlake_pending_create(host, Some((pending, key)))
        .await
        .unwrap();
    store
        .connection_for_test()
        .lock()
        .execute_batch(
            "CREATE TEMP TRIGGER refuse_recovered_id BEFORE UPDATE OF tensorlake_sandbox_id ON hosts
             BEGIN SELECT RAISE(ABORT, 'injected sandbox ID write failure'); END;",
        )
        .unwrap();
    tensorlake
        .delete_sandbox(&row(&store, host).await)
        .await
        .expect_err("a removal that cannot save the id must stop");
    assert_eq!(
        api.calls(),
        ["get farhelm-host-k7q2-dev-m3x9"],
        "nothing may be terminated without its record"
    );
    let binding = row(&store, host).await.tensorlake.unwrap();
    assert_eq!(
        (binding.sandbox_id, binding.pending_create_at),
        (None, Some(pending))
    );
    store
        .connection_for_test()
        .lock()
        .execute_batch("DROP TRIGGER refuse_recovered_id")
        .unwrap();
    tensorlake
        .delete_sandbox(&row(&store, host).await)
        .await
        .expect_err("the failed listing fails the removal");
    assert!(api.calls().contains(&"terminate sbx-9".to_string()));
    assert_eq!(
        row(&store, host)
            .await
            .tensorlake
            .unwrap()
            .sandbox_id
            .as_deref(),
        Some("sbx-9"),
        "the id found by name was saved"
    );

    // Tensorlake forgets the terminated sandbox: its name no longer resolves.
    api.0.lock().unwrap().sandboxes.clear();
    let earlier = api.calls().len();
    let proof = tensorlake
        .delete_sandbox(&row(&store, host).await)
        .await
        .expect("the retry finishes the job");
    assert_eq!(
        api.calls()[earlier..],
        [
            "terminate sbx-9",
            "get sbx-9",
            "list-snapshots ",
            "delete-snapshot snap-a",
        ],
        "the retry sweeps by the saved id rather than looking the name up"
    );
    assert!(api.snapshot_ids().is_empty());
    store.remove_host_row(host, Some(&proof)).await.unwrap();
}

/// Why: the row is Farhelm's only record of a billing sandbox, so a removal
/// that could not finish must keep it (D6), and say why in words the user
/// can act on.
///
/// Spec: a snapshot delete Tensorlake refuses fails the removal with a 503
/// refusal naming the snapshot; a missing API key fails it with the 409 that
/// says to save one or to forget the sandbox from Hosts; in both cases the
/// store still refuses to forget the row without a proof.
#[farhelm_testtrace::test]
async fn a_removal_that_cannot_finish_keeps_the_row() {
    let api = FakeApi::default()
        .with_sandbox(
            "sbx-1",
            "farhelm-host-k7q2-dev-m3x9",
            SandboxStatus::Running,
        )
        .with_snapshot("snap-a", "sbx-1")
        .failing(
            "delete-snapshot",
            TensorlakeError::Conflict {
                message: "snapshot is still being written".into(),
            },
        );
    let (_dir, store, tensorlake) = service(&api).await;
    let host = plant(
        &store,
        "dev",
        "farhelm-host-k7q2-dev-m3x9",
        "rust",
        Some("sbx-1"),
    )
    .await;
    let error = tensorlake
        .delete_sandbox(&row(&store, host).await)
        .await
        .expect_err("a refused snapshot delete fails the removal");
    let refusal = error
        .downcast_ref::<crate::SupervisorError>()
        .expect("a helm refusal");
    assert_eq!(refusal.kind(), ErrorKind::Unavailable);
    assert!(error.to_string().contains("snap-a"), "{error}");
    let refused = store
        .remove_ssh_host(host)
        .await
        .expect_err("no proof, no forgetting");
    assert!(matches!(
        refused.downcast_ref::<HostStoreError>(),
        Some(HostStoreError::SandboxNotDeleted(id)) if *id == host
    ));

    store
        .save_tensorlake_config(SaveSettings {
            api_key: None,
            clear_api_key: true,
            create_without_asking: None,
        })
        .await
        .map_err(|_| "save failed")
        .unwrap();
    let error = tensorlake
        .delete_sandbox(&row(&store, host).await)
        .await
        .expect_err("no key, no removal");
    assert!(error.is::<DeletionUnconfirmed>(), "{error:#}");
    assert_eq!(crate::error_kind(&error), ErrorKind::Conflict);
    assert!(
        error.to_string().contains("Settings → Tensorlake"),
        "{error}"
    );
    assert!(
        store
            .list_hosts()
            .await
            .unwrap()
            .iter()
            .any(|r| r.id == host)
    );
}

/// Why: a suspend in flight when the sandbox is terminated may still be
/// writing its snapshot; sweeping before termination finishes would miss it
/// and leave it billing.
///
/// Spec: while Tensorlake keeps reporting the sandbox as not yet terminated,
/// removal polls once a second and gives up after 30 seconds with a refusal
/// that says to try again, without listing or deleting any snapshot.
#[farhelm_testtrace::test(start_paused = true)]
async fn removal_waits_for_termination_before_sweeping() {
    let api = FakeApi::default()
        .with_sandbox(
            "sbx-1",
            "farhelm-host-k7q2-dev-m3x9",
            SandboxStatus::Running,
        )
        .with_snapshot("snap-a", "sbx-1");
    api.0.lock().unwrap().terminate_leaves = Some(SandboxStatus::Suspending);
    let (_dir, store, tensorlake) = service(&api).await;
    let host = plant(
        &store,
        "dev",
        "farhelm-host-k7q2-dev-m3x9",
        "rust",
        Some("sbx-1"),
    )
    .await;
    let started = tokio::time::Instant::now();
    let error = tensorlake
        .delete_sandbox(&row(&store, host).await)
        .await
        .expect_err("a termination that never finishes fails the removal");
    assert_eq!(
        error.to_string(),
        "Tensorlake has not finished terminating sandbox farhelm-host-k7q2-dev-m3x9 after 30 seconds. \
         The host stays in the list until its sandbox is deleted. To try again, use Delete sandbox in \
         Hosts."
    );
    assert!(
        started.elapsed() <= TERMINATION_WAIT,
        "{:?}",
        started.elapsed()
    );
    let calls = api.calls();
    assert!(
        calls.iter().filter(|c| *c == "get sbx-1").count() >= 29,
        "{calls:?}"
    );
    assert!(
        !calls.iter().any(|c| c.starts_with("list-snapshots")),
        "{calls:?}"
    );
    assert_eq!(api.snapshot_ids(), ["snap-a"]);
}

/// A second lookup can start inside the termination phase with less than one API call's budget left. The phase must
/// end at its own deadline even though the scripted provider has yet to answer that lookup.
#[farhelm_testtrace::test(start_paused = true)]
async fn termination_deadline_cuts_off_a_late_status_poll() {
    let name = "farhelm-host-k7q2-dev-m3x9";
    let api = FakeApi::default().with_sandbox("sbx-1", name, SandboxStatus::Suspending);
    api.0.lock().unwrap().get_delay = Some(Duration::from_secs(18));
    let started = tokio::time::Instant::now();
    let error = wait_until_terminated(&api, &ApiKey::new(KEY.into()), name, "sbx-1")
        .await
        .unwrap_err();
    assert_eq!(api.calls(), ["get sbx-1", "get sbx-1"]);
    assert_eq!(started.elapsed(), TERMINATION_WAIT);
    assert_eq!(
        error.to_string(),
        format!("Tensorlake has not finished terminating sandbox {name} after 30 seconds"),
        "the shared wait gives no advice of its own"
    );
}

/// Why: the connection actor decides Suspended versus dialing from this
/// answer, and must be able to tell "suspended" from "Tensorlake could not
/// answer" (which dials anyway).
///
/// Spec: a sandbox Tensorlake has answers its status (and a failed resume's
/// diagnosis); one it does not have is `NotFound`; an API failure and a
/// missing key are `Unavailable` with a reason, never a guess.
#[farhelm_testtrace::test]
async fn the_status_check_tells_answers_from_unavailability() {
    let api = FakeApi::default()
        .with_sandbox("sbx-1", "farhelm-host-a", SandboxStatus::Suspended)
        .with_sandbox("sbx-2", "farhelm-host-b", SandboxStatus::ResumeFailed)
        .failing(
            "get",
            TensorlakeError::Auth {
                status: 403,
                message: String::new(),
            },
        );
    let (_dir, store, tensorlake) = service(&api).await;
    // As after a create that got no answer, whose key can also say "gone".
    let check = async |sandbox: &str| {
        let binding = crate::store::TensorlakeBinding {
            sandbox: sandbox.into(),
            sandbox_id: None,
            pending_create_at: Some(1),
            key: Some(crate::tensorlake::reach::fingerprint_of(KEY)),
            recipe: "rust".into(),
            resources: None,
        };
        tensorlake.check_sandbox(1, &binding).await
    };
    assert!(matches!(
        check("farhelm-host-a").await,
        Err(StatusUnanswered(StatusReason { host, launch: None }, _, AskAgain::Later)) if host.contains("rejected the API key")
    ));
    assert_eq!(
        check("farhelm-host-a").await,
        Ok(EnvironmentStatus::Suspended {
            resume_failed: None
        })
    );
    assert_eq!(
        check("farhelm-host-b").await,
        Ok(EnvironmentStatus::Suspended {
            resume_failed: Some("the snapshot could not be restored".into())
        })
    );
    assert_eq!(
        check("farhelm-host-gone").await,
        Ok(super::not_found("farhelm-host-gone"))
    );
    store
        .save_tensorlake_config(SaveSettings {
            api_key: None,
            clear_api_key: true,
            create_without_asking: None,
        })
        .await
        .map_err(|_| "save failed")
        .unwrap();
    let calls = api.calls().len();
    assert!(matches!(
        check("farhelm-host-a").await,
        Err(StatusUnanswered(StatusReason { host, launch: None }, _, AskAgain::Later)) if host.contains("No Tensorlake API key")
    ));
    assert_eq!(api.calls().len(), calls, "no key, no call");
}

// ---------------------------------------------------------------------------
// The host model in the store (schema 72)
// ---------------------------------------------------------------------------

/// Planned setup and discovery share the convergence writer. Neither may
/// open an unfinished sandbox's dial gate, even without a reported identity;
/// only explicit admission after the copied-state check may record paths.
#[farhelm_testtrace::test]
async fn ordinary_ssh_convergence_requires_tensorlake_install_admission() {
    let dir = tempfile::tempdir().unwrap();
    let store = HelmStore::open(&dir.path().join("helm.db")).await.unwrap();
    let host = plant(
        &store,
        "dev",
        "farhelm-host-test-dev-aaaa",
        "test-recipe",
        None,
    )
    .await;
    let before = store.list_hosts().await.unwrap();
    for identity in [None, Some("copied-identity")] {
        let error = store
            .register_probed_ssh_host(
                &super::test_support::destination("farhelm-host-test-dev-aaaa"),
                Some("/copied/farhelm"),
                Some("/copied/state"),
                identity,
                None,
            )
            .await
            .unwrap_err();
        assert!(
            matches!(error.downcast_ref::<HostStoreError>(), Some(HostStoreError::TensorlakeSetupRequired(id)) if *id == host)
        );
        assert_eq!(store.list_hosts().await.unwrap(), before);
    }
    assert!(
        store
            .admit_tensorlake_install(host, "/admitted/farhelm", "/admitted/state")
            .await
            .unwrap()
    );
    let row = store
        .list_hosts()
        .await
        .unwrap()
        .into_iter()
        .find(|row| row.id == host)
        .unwrap();
    assert_eq!(row.remote_farhelm.as_deref(), Some("/admitted/farhelm"));
    assert_eq!(row.remote_state_dir.as_deref(), Some("/admitted/state"));
    assert!(
        row.host_identity.is_none(),
        "admission never imports a discovered identity"
    );
}

/// Why: an upgraded helm's existing hosts must stay exactly what they were;
/// only a row Farhelm registers as a sandbox may become one.
///
/// Spec: a database rewound to schema 71 without its Tensorlake columns or
/// the schema-82 session owner (and with an ssh host in it) reopens with
/// seven provider columns and both attribution columns
/// present and null, and the ssh host still decodes as an ordinary ssh host
/// with no binding. Reopening runs the schema-72 binding migration, the
/// schema-73 pending-create migration and the schema-77 credential-delivery
/// migration and schema-79 prepared-create recovery; all remain null for an
/// ordinary host, which must never gain inferred installation facts.
#[farhelm_testtrace::test]
async fn schema_72_leaves_every_existing_host_ordinary() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("helm.db");
    let store = HelmStore::open(&path).await.unwrap();
    let ssh = store.add_ssh_host("user@box", None, None).await.unwrap();
    drop(store);
    let conn = rusqlite::Connection::open(&path).unwrap();
    // Schema 82's session-ownership column carries a CHECK that names
    // tensorlake_sandbox, so SQLite refuses to drop that column while the
    // owner column is still there. Schema 71 had neither; drop the owner first.
    // The credential and outbound tunnel CHECKs also name it.
    conn.execute_batch(
        "ALTER TABLE hosts DROP COLUMN tunnels_json;
         ALTER TABLE hosts DROP COLUMN credentials_json;
         ALTER TABLE hosts DROP COLUMN session_owned;",
    )
    .unwrap();
    for column in [
        "managed_by",
        "tensorlake_sandbox",
        "tensorlake_sandbox_id",
        "tensorlake_recipe",
        "tensorlake_resources",
        "environment_suspended_at",
        "environment_suspend_cause",
        "tensorlake_pending_create_at",
        "tensorlake_key_fingerprint",
        "tensorlake_credential_delivery",
        "tensorlake_prepared_install_json",
    ] {
        conn.execute_batch(&format!("ALTER TABLE hosts DROP COLUMN {column};"))
            .unwrap();
    }
    conn.execute_batch("PRAGMA user_version = 71;").unwrap();
    let columns = |conn: &rusqlite::Connection| -> i64 {
        conn.query_row(
            "SELECT count(*) FROM pragma_table_info('hosts') WHERE name LIKE 'tensorlake_%'",
            [],
            |row| row.get(0),
        )
        .unwrap()
    };
    assert_eq!(
        columns(&conn),
        0,
        "fixture premise: schema 71 has no Tensorlake columns"
    );
    drop(conn);

    let store = HelmStore::open(&path).await.unwrap();
    let hosts = store.list_hosts().await.unwrap();
    let ssh_row = hosts.iter().find(|row| row.id == ssh).unwrap();
    assert_eq!(ssh_row.kind, crate::store::HostKind::Ssh);
    assert_eq!(ssh_row.tensorlake, None);
    drop(store);
    let conn = rusqlite::Connection::open(&path).unwrap();
    assert_eq!(columns(&conn), 8);
    assert_eq!(
        conn.query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
            .unwrap(),
        crate::store::SCHEMA_VERSION,
        "the schema 72 step runs as part of the whole ladder to the current version"
    );
    let nulls: i64 = conn
        .query_row(
            "SELECT count(*) FROM hosts WHERE tensorlake_sandbox IS NULL \
             AND tensorlake_sandbox_id IS NULL AND tensorlake_recipe IS NULL \
             AND tensorlake_resources IS NULL AND environment_suspended_at IS NULL AND environment_suspend_cause IS NULL \
             AND tensorlake_pending_create_at IS NULL \
             AND tensorlake_credential_delivery IS NULL \
             AND tensorlake_prepared_install_json IS NULL",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(nulls, 2, "the local row and the ssh row");
}

/// Why: the sandbox column is what makes a row a Tensorlake host; the local
/// row can never be one, and the schema holds that even against a hand edit.
///
/// Spec: naming a sandbox on the local row is refused by the CHECK; an ssh
/// row may carry one.
#[farhelm_testtrace::test]
async fn only_an_ssh_row_can_name_a_sandbox() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("helm.db");
    let store = HelmStore::open(&path).await.unwrap();
    store.add_ssh_host("user@box", None, None).await.unwrap();
    drop(store);
    let conn = rusqlite::Connection::open(&path).unwrap();
    let local = conn.execute(
        "UPDATE hosts SET tensorlake_sandbox = 'x', tensorlake_recipe = 'r' WHERE kind = 'local'",
        [],
    );
    assert!(
        matches!(&local, Err(rusqlite::Error::SqliteFailure(error, _)) if error.code == rusqlite::ErrorCode::ConstraintViolation),
        "{local:?}"
    );
    conn.execute(
        "UPDATE hosts SET tensorlake_sandbox = 'x', tensorlake_recipe = 'r' WHERE kind = 'ssh'",
        [],
    )
    .unwrap();
}

/// Why: every reader must derive the same kind from the same columns, or a
/// sandbox row would be retargeted or forgotten as a plain ssh row; and a
/// sandbox row a hand edit broke must fail loudly like any corrupt registry
/// row (P2).
///
/// Spec: a registered Tensorlake host lists as `HostKind::Tensorlake` with
/// its binding (sandbox, recipe, size, the id once recorded, the suspend
/// time once set), the cloud icon and default color, YOLO on and the other
/// permissions off; a sandbox row whose recipe was removed by hand fails the
/// whole registry read.
#[farhelm_testtrace::test]
async fn a_tensorlake_host_decodes_with_its_binding() {
    let api = FakeApi::default();
    let (_dir, store, _tensorlake) = service(&api).await;
    let host = plant(
        &store,
        "gpu dev",
        "farhelm-host-k7q2-gpu-dev-m3x9",
        "gpu-dev",
        None,
    )
    .await;
    let planted = row(&store, host).await;
    assert_eq!(planted.kind, crate::store::HostKind::Tensorlake);
    assert_eq!(planted.alias.as_deref(), Some("gpu dev"));
    assert_eq!(
        planted.destination.as_deref(),
        Some("farhelm-host-k7q2-gpu-dev-m3x9@farhelm-host-k7q2-gpu-dev-m3x9.sandbox.tensorlake.ai")
    );
    assert_eq!(
        planted.tensorlake,
        Some(crate::store::TensorlakeBinding {
            sandbox: "farhelm-host-k7q2-gpu-dev-m3x9".into(),
            sandbox_id: None,
            pending_create_at: None,
            key: None,
            recipe: "gpu-dev".into(),
            resources: Some(farhelm_proto::tensorlake::recipes::RecipeSize {
                cpus: 2,
                memory_gb: 4,
                disk_gb: 20,
            }),
        })
    );
    assert_eq!(
        planted.icon,
        farhelm_proto::host_appearance::HostIcon::Cloud
    );
    assert_eq!(
        planted.color,
        farhelm_proto::host_appearance::HostColor::Default
    );
    assert!(
        planted.yolo_without_asking,
        "D17: new Tensorlake hosts start YOLO without asking"
    );
    assert!(!planted.commands_without_asking);
    assert!(!planted.own_sessions_without_asking);
    assert!(!planted.links_without_asking);
    assert!(!planted.local_links_without_asking);

    assert!(
        store
            .set_tensorlake_sandbox_id(
                host,
                "sbx-7",
                &crate::tensorlake::reach::fingerprint_of(KEY)
            )
            .await
            .unwrap()
    );
    assert!(
        store
            .set_environment_suspension(
                host,
                Some(EnvironmentSuspension {
                    at: 1_700_000_000_000,
                    cause: SuspendCause::User
                })
            )
            .await
            .unwrap()
    );
    let binding = row(&store, host).await.tensorlake.unwrap();
    assert_eq!(binding.sandbox_id.as_deref(), Some("sbx-7"));
    assert_eq!(
        row(&store, host).await.environment_suspension,
        Some(EnvironmentSuspension {
            at: 1_700_000_000_000,
            cause: SuspendCause::User
        })
    );
    // A delayed Running observation can clear an earlier episode, but a
    // Suspend that has since finished owns its timestamp, including ties.
    let stamp = 1_700_000_000_000;
    for (seen, expected) in [
        (stamp - 1, Some(stamp)),
        (stamp, Some(stamp)),
        (stamp + 1, None),
        (stamp + 1, None),
    ] {
        store
            .clear_suspend_attribution_before(host, seen)
            .await
            .unwrap();
        assert_eq!(
            row(&store, host).await.environment_suspension,
            expected.map(|at| EnvironmentSuspension {
                at,
                cause: SuspendCause::User
            })
        );
    }
    let local = store.list_hosts().await.unwrap()[0].id;
    assert!(
        !store
            .set_tensorlake_sandbox_id(
                local,
                "sbx-x",
                &crate::tensorlake::reach::fingerprint_of(KEY)
            )
            .await
            .unwrap(),
        "only a Tensorlake row takes a sandbox id"
    );

    store
        .conn()
        .call("test hand edit", move |conn| {
            conn.execute(
                "UPDATE hosts SET tensorlake_recipe = NULL WHERE id = ?1",
                [host],
            )?;
            Ok(())
        })
        .await
        .unwrap();
    let error = store
        .list_hosts()
        .await
        .expect_err("a broken binding fails the read");
    assert!(error.to_string().contains("no recipe"), "{error:#}");
}

/// Why: a Tensorlake host must obey every kind decision as a sandbox, not
/// fall through to whatever an ssh row does (P2); this pins the predicate
/// table in one place.
///
/// Spec: each predicate answers per kind as the design's table says.
#[farhelm_testtrace::test]
fn the_kind_predicates_decide_for_sandboxes() {
    use crate::ssh::SshAccessKind;
    use crate::store::HostKind::{Local, Ssh, Tensorlake};
    let table = [
        // kind, reserved local, remote install, panel updates, panel uninstalls,
        // missing local supervisor, remote, destination editable,
        // removal deletes machine, ssh access
        (
            Local, true, false, false, false, true, false, false, false, None,
        ),
        (
            Ssh,
            false,
            true,
            true,
            true,
            false,
            true,
            true,
            false,
            Some(SshAccessKind::UserConfig),
        ),
        (
            Tensorlake,
            false,
            true,
            true,
            false,
            false,
            true,
            false,
            true,
            Some(SshAccessKind::Tensorlake),
        ),
    ];
    for (kind, local, install, updates, uninstalls, missing, remote, editable, deletes, access) in
        table
    {
        assert_eq!(kind.is_reserved_local(), local, "{kind:?}");
        assert_eq!(kind.has_remote_install(), install, "{kind:?}");
        assert_eq!(kind.panel_updates(), updates, "{kind:?}");
        assert_eq!(kind.panel_uninstalls(), uninstalls, "{kind:?}");
        assert_eq!(kind.reports_missing_local_supervisor(), missing, "{kind:?}");
        assert_eq!(kind.is_remote(), remote, "{kind:?}");
        assert_eq!(kind.destination_is_editable(), editable, "{kind:?}");
        assert_eq!(kind.removal_deletes_machine(), deletes, "{kind:?}");
        assert_eq!(kind.ssh_access(), access, "{kind:?}");
    }
    assert_eq!(
        Tensorlake.column(),
        Ssh.column(),
        "a sandbox is an ssh row on disk"
    );
}

/// Why: the store is where "no path forgets a Tensorlake host while its
/// sandbox bills" is enforced (goal criterion 5), so every edit path that
/// could lose the sandbox must be refused there, whoever calls it.
///
/// Spec: retargeting a Tensorlake host is refused (`DestinationManaged`) and
/// changes nothing; forgetting it without a proof, or with a proof for
/// another host, is refused (`SandboxNotDeleted`); its alias and appearance
/// stay editable; forgetting an ordinary ssh host still needs no proof.
#[farhelm_testtrace::test]
async fn the_store_refuses_to_lose_a_sandbox() {
    let api = FakeApi::default();
    let (_dir, store, _tensorlake) = service(&api).await;
    let host = plant(
        &store,
        "gpu dev",
        "farhelm-host-k7q2-gpu-dev-m3x9",
        "gpu-dev",
        None,
    )
    .await;
    let ssh = store.add_ssh_host("user@box", None, None).await.unwrap();
    let before = row(&store, host).await;

    let retarget = store
        .update_ssh_destination(host, "user@elsewhere")
        .await
        .expect_err("a sandbox's destination is not editable");
    assert!(matches!(
        retarget.downcast_ref::<HostStoreError>(),
        Some(HostStoreError::DestinationManaged)
    ));
    assert_eq!(row(&store, host).await, before);

    for proof in [
        None,
        Some(Destroyed::Tensorlake(SandboxDeleted::attest(ssh))),
    ] {
        let refused = store
            .remove_host_row(host, proof.as_ref())
            .await
            .expect_err("no proof for this host, no forgetting");
        assert!(matches!(
            refused.downcast_ref::<HostStoreError>(),
            Some(HostStoreError::SandboxNotDeleted(id)) if *id == host
        ));
    }
    assert_eq!(row(&store, host).await, before);

    assert!(store.update_alias(host, Some("renamed")).await.unwrap());
    store
        .set_appearance(
            host,
            farhelm_proto::host_appearance::HostIcon::Rocket,
            farhelm_proto::host_appearance::HostColor::Default,
        )
        .await
        .unwrap();
    assert_eq!(
        row(&store, host).await.icon,
        farhelm_proto::host_appearance::HostIcon::Rocket
    );
    store
        .remove_ssh_host(ssh)
        .await
        .expect("an ssh host is merely forgotten");
}

/// Why: a recipe a host was made from must not disappear under it (P9), and
/// the user has to delete every such host first, so each check names them all.
/// A host can start using the recipe between the two checks, while the delete
/// is already cancelling builds and cleaning up.
///
/// Spec: with no host, the early check lets a delete proceed. Once hosts use
/// the recipe, both the early check and the deleting transaction refuse with
/// the same list, in registry order, whatever state each host is in: one whose
/// setup never finished, one suspended, and one a session owns. A host's name
/// is its alias, or its sandbox's name without one, and a host made from
/// another recipe is not listed. As hosts are removed the list shrinks, and
/// with none left the delete succeeds.
#[farhelm_testtrace::test]
async fn a_recipe_in_use_cannot_be_deleted() {
    use crate::environment::recipes::Refusal;
    let api = FakeApi::default();
    let (_dir, store, tensorlake) = service(&api).await;
    crate::environment::recipes::tests_support::create(&store, "dev").await;
    let early = async || store.recipe_delete_refusal("dev".into()).await.unwrap();
    assert_eq!(early().await, None, "premise: nothing uses the recipe yet");

    let unfinished = plant(&store, "one", "farhelm-host-k7q2-one-aaaa", "dev", None).await;
    let suspended = plant(
        &store,
        "two",
        "farhelm-host-k7q2-two-bbbb",
        "dev",
        Some("sbx-2"),
    )
    .await;
    assert!(store.update_alias(suspended, None).await.unwrap());
    store
        .set_environment_suspension(
            suspended,
            Some(EnvironmentSuspension {
                at: 1_700_000_000,
                cause: SuspendCause::User,
            }),
        )
        .await
        .unwrap();
    plant(
        &store,
        "other",
        "farhelm-host-k7q2-oth-cccc",
        "gpu-dev",
        None,
    )
    .await;
    let owned = register_owned_sandbox(&store).await;

    let mut users = vec![
        (unfinished, "one"),
        (suspended, "farhelm-host-k7q2-two-bbbb"),
        (owned, "Owned sandbox"),
    ];
    while !users.is_empty() {
        let listed = users
            .iter()
            .map(|(id, name)| farhelm_proto::recipes::RecipeHost {
                id: *id,
                name: (*name).to_owned(),
            })
            .collect::<Vec<_>>();
        assert_eq!(early().await, Some(Refusal::InUse(listed.clone())));
        assert_eq!(
            store.delete_tensorlake_recipe("dev".into()).await.unwrap(),
            Err(Refusal::InUse(listed))
        );
        let (host, _) = users.remove(0);
        let proof = tensorlake
            .delete_sandbox(&row(&store, host).await)
            .await
            .unwrap();
        store.remove_host_row(host, Some(&proof)).await.unwrap();
    }
    assert_eq!(
        store.delete_tensorlake_recipe("dev".into()).await.unwrap(),
        Ok(())
    );
}

// ---------------------------------------------------------------------------
// Removal through the REST route
// ---------------------------------------------------------------------------

/// Register the same session-owned fixture for whole-sandbox Delete and startup destruction tests.
async fn register_owned_sandbox(store: &HelmStore) -> HostId {
    let host = register_unrequested_session_sandbox(store).await;
    store
        .set_tensorlake_sandbox_id(
            host,
            "sbx-1",
            &crate::tensorlake::reach::fingerprint_of(KEY),
        )
        .await
        .unwrap();
    host
}

/// A session's sandbox host before any create was sent: it reserves the name
/// and records neither an ID nor an outstanding create.
async fn register_unrequested_session_sandbox(store: &HelmStore) -> HostId {
    store
        .save_tensorlake_config(SaveSettings {
            api_key: Some(KEY.into()),
            ..Default::default()
        })
        .await
        .ok()
        .unwrap();
    store
        .register_session_sandbox(crate::store::NewTensorlakeHost {
            destination: super::test_support::destination("farhelm-sess-k7q2-owned-abcd"),
            entry: crate::store::NewHostEntry::new(Some("Owned sandbox")).unwrap(),
            sandbox: "farhelm-sess-k7q2-owned-abcd".into(),
            recipe: "dev".into(),
            resources: farhelm_proto::tensorlake::recipes::RecipeSize {
                cpus: 1,
                memory_gb: 1,
                disk_gb: 10,
            },
        })
        .await
        .unwrap()
}

/// A suspended disposable resource with two cached sessions and an explicitly
/// incomplete listing. Delete must use whole-resource consent, never infer that
/// the selected session is its last member or reconnect to find out.
async fn suspended_session_sandbox(api: &FakeApi) -> (crate::rest_harness::Harness, HostId) {
    let harness = crate::rest_harness::FleetBuilder::new()
        .await
        .tensorlake_api(Arc::new(api.clone()))
        .start()
        .await;
    let host = register_owned_sandbox(&harness.store).await;
    let stored = row(&harness.store, host).await;
    harness
        .store
        .record_first_contact(host, &crate::store::DialedAs::of(&stored), "owned-install")
        .await
        .unwrap();
    let sessions = ["selected", "leftover"]
        .into_iter()
        .map(|id| {
            crate::store::CachedRow::new(host, crate::rest_harness::session(id, 123)).unwrap()
        })
        .collect();
    harness
        .store
        .replace_host_sessions(host, "owned-install", sessions, true)
        .await
        .unwrap();
    harness.manager.sync_registry().await.unwrap();
    assert!(
        harness
            .manager
            .hold_connection(
                host,
                HostState::Suspended {
                    observed_at: 123,
                    suspension: None,
                    resume_failed: None,
                }
            )
            .await
    );
    assert!(
        harness.manager.status(host).unwrap().client.is_none(),
        "premise: no supervisor is reachable"
    );
    assert_eq!(harness.store.cached_sessions(host).await.unwrap().len(), 2);
    assert!(
        row(&harness.store, host).await.cache_truncated,
        "premise: cached names are not a complete inventory"
    );
    (harness, host)
}

/// Exercise consent and route ownership through the authenticated user API.
async fn delete_sandbox_session(
    harness: &crate::rest_harness::Harness,
    host: HostId,
    query: &str,
) -> (axum::http::StatusCode, String) {
    use tower::ServiceExt as _;
    let request = axum::http::Request::builder()
        .method("DELETE")
        .uri(format!(
            "/api/sessions/{}{}",
            harness.session_ref(host, "selected"),
            query
        ))
        .header("host", "127.0.0.1:7433")
        .body(axum::body::Body::empty())
        .unwrap();
    let response = harness.router().oneshot(request).await.unwrap();
    let status = response.status();
    let body = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    (status, String::from_utf8(body.to_vec()).unwrap())
}

/// A known seal takes precedence even over an idempotent Suspend. The
/// actor is parked, so any API call here comes from
/// the requests under test.
#[farhelm_testtrace::test]
async fn sealed_sandbox_refuses_lifecycle_before_lookup() {
    let api = FakeApi::default().with_sandbox(
        "sbx-1",
        "farhelm-sess-k7q2-owned-abcd",
        SandboxStatus::Suspended,
    );
    let (harness, host) = suspended_session_sandbox(&api).await;
    crate::environment::lifecycle::assert_sealed_refusals(&harness, host).await;
    assert!(api.calls().is_empty(), "{:?}", api.calls());
}

/// Deleting a whole sandbox need not involve a seal. Its temporary Deleting state
/// must leave neither a lifecycle refusal nor a hold behind on failure.
#[farhelm_testtrace::test]
async fn failed_unsealed_deletion_still_allows_resume_and_suspend() {
    let api = FakeApi::default()
        .with_sandbox(
            "sbx-1",
            "farhelm-sess-k7q2-owned-abcd",
            SandboxStatus::Suspended,
        )
        .failing(
            "terminate",
            TensorlakeError::Transport("retry later".into()),
        );
    let (harness, host) = suspended_session_sandbox(&api).await;
    let (status, text) = delete_sandbox_session(&harness, host, "?delete_sandbox=true").await;
    assert!(
        status.is_server_error() && text.contains("retry later"),
        "{status}: {text}"
    );
    assert!(!harness.manager.is_sealed(host));
    for verb in ["resume", "suspend"] {
        let (status, text) = lifecycle_host(&harness, host, verb).await;
        assert_eq!(status, axum::http::StatusCode::OK, "{text}");
        assert!(api.calls().contains(&format!("{verb} sbx-1")));
    }
}

/// Whole-sandbox Delete is deliberately destructive for every leftover. It
/// works suspended with an incomplete cache and needs explicit unconditional
/// consent, so an old browser page could not silently inherit this new consequence.
#[farhelm_testtrace::test]
async fn session_delete_destroys_the_whole_suspended_sandbox_with_explicit_consent() {
    let api = FakeApi::default()
        .with_sandbox(
            "sbx-1",
            "farhelm-sess-k7q2-owned-abcd",
            SandboxStatus::Suspended,
        )
        .with_snapshot("snapshot", "sbx-1")
        .with_snapshot("other-snapshot", "sbx-2");
    let (harness, host) = suspended_session_sandbox(&api).await;
    for query in ["", "?delete_sandbox=true&only_if_agent_ended=true"] {
        let (status, text) = delete_sandbox_session(&harness, host, query).await;
        assert_eq!(status, axum::http::StatusCode::CONFLICT, "{text}");
        assert!(
            api.calls().is_empty(),
            "refusal must precede every vendor mutation"
        );
        assert_eq!(harness.store.cached_sessions(host).await.unwrap().len(), 2);
    }
    let (status, text) = delete_sandbox_session(&harness, host, "?delete_sandbox=true").await;
    assert_eq!(status, axum::http::StatusCode::OK, "{text}");
    assert!(
        !harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .iter()
            .any(|row| row.id == host)
    );
    assert!(
        harness
            .store
            .cached_sessions(host)
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(api.snapshot_ids(), ["other-snapshot"]);
    let calls = api.calls();
    assert!(
        calls.iter().any(|call| call == "terminate sbx-1"),
        "{calls:?}"
    );
    assert!(
        !calls.iter().any(|call| call.starts_with("resume ")),
        "{calls:?}"
    );
    let outcome: farhelm_proto::SessionDeleteOutcome = serde_json::from_str(&text).unwrap();
    assert_eq!(outcome, farhelm_proto::SessionDeleteOutcome::default());
}

/// A failed snapshot sweep must keep the named resource and both cached
/// sessions as the retry handle. A later explicit Delete finishes that same
/// cleanup; no last-session proof or automatic retry is introduced.
#[farhelm_testtrace::test]
async fn failed_session_sandbox_cleanup_stays_visible_for_explicit_retry() {
    let api = FakeApi::default()
        .with_sandbox(
            "sbx-1",
            "farhelm-sess-k7q2-owned-abcd",
            SandboxStatus::Suspended,
        )
        .with_snapshot("snapshot", "sbx-1")
        .failing(
            "delete-snapshot",
            TensorlakeError::Transport("retry later".into()),
        );
    let (harness, host) = suspended_session_sandbox(&api).await;
    let (status, text) = delete_sandbox_session(&harness, host, "?delete_sandbox=true").await;
    assert!(!status.is_success(), "{text}");
    assert!(row(&harness.store, host).await.is_session_owned());
    assert_eq!(harness.store.cached_sessions(host).await.unwrap().len(), 2);
    let (status, text) = delete_sandbox_session(&harness, host, "?delete_sandbox=true").await;
    assert_eq!(status, axum::http::StatusCode::OK, "{text}");
    assert!(api.snapshot_ids().is_empty());
}

/// Start over the saved facts from a previous helm's failed destruction. The provider reports a suspended
/// sandbox to the actor, without a supervisor connection that could report a fresh seal.
async fn start_with_remembered_sandbox_seal(
    api: &FakeApi,
) -> (crate::rest_harness::Harness, HostId) {
    let builder = crate::rest_harness::FleetBuilder::new()
        .await
        .tensorlake_api(Arc::new(api.clone()))
        .sandboxes(Arc::new(api.clone()));
    let store = builder.store();
    let host = register_owned_sandbox(store).await;
    store
        .admit_tensorlake_install(host, "/fixture/farhelm", "/fixture/state")
        .await
        .unwrap();
    store.remember_environment_seal(host, 123).await.unwrap();
    let harness = builder.start().await;
    let initial = harness.manager.status(host).unwrap();
    assert!(matches!(
        initial.state,
        HostState::Deleting { failure: None }
    ));
    assert!(initial.client.is_none());
    harness
        .await_state(host, |state| matches!(state, HostState::Suspended { .. }))
        .await;
    assert_eq!(harness.fleet.dials(host), 0);
    (harness, host)
}

/// Wait for the status that Hosts reads. A seal outcome can change this status without moving the actor's connection.
async fn wait_for_sealed_sandbox(
    harness: &crate::rest_harness::Harness,
    host: HostId,
    mut ready: impl FnMut(Option<HostState>) -> bool,
) {
    let mut changes = harness.manager.events().subscribe();
    tokio::time::timeout(Duration::from_secs(5), async {
        while !ready(harness.manager.state(host)) {
            changes
                .changed()
                .await
                .expect("the harness owns the event feed");
        }
    })
    .await
    .unwrap_or_else(|_| panic!("seal did not settle: {:?}", harness.manager.state(host)));
}

/// A sandbox can be suspended by the time the helm restarts. The saved seal must send cleanup through the provider
/// and forget the host even though the supervisor sends no listing.
#[farhelm_testtrace::test]
async fn startup_finishes_a_remembered_seal_on_a_suspended_sandbox() {
    let api = FakeApi::default()
        .with_sandbox(
            "sbx-1",
            "farhelm-sess-k7q2-owned-abcd",
            SandboxStatus::Suspended,
        )
        .with_snapshot("snapshot", "sbx-1");
    let (harness, host) = start_with_remembered_sandbox_seal(&api).await;
    let finisher = crate::sessions::spawn_seal_finisher(Arc::clone(&harness.state));
    wait_for_sealed_sandbox(&harness, host, |state| {
        state.is_none() && !harness.manager.is_sealed(host)
    })
    .await;
    finisher.abort();
    assert!(api.calls().contains(&"terminate sbx-1".to_owned()));
    assert!(api.snapshot_ids().is_empty());
    assert_eq!(harness.fleet.dials(host), 0);
    assert!(
        harness
            .store
            .remembered_environment_seals()
            .await
            .unwrap()
            .is_empty()
    );
}

/// The startup attempt can still fail. Hosts must show that new reason and let the user finish through Retry,
/// without another connection or spontaneous attempt.
#[farhelm_testtrace::test]
async fn a_remembered_seal_that_fails_at_startup_keeps_retry_available() {
    let api = FakeApi::default()
        .with_sandbox(
            "sbx-1",
            "farhelm-sess-k7q2-owned-abcd",
            SandboxStatus::Suspended,
        )
        .failing(
            "terminate",
            TensorlakeError::Transport("retry later".into()),
        );
    let (harness, host) = start_with_remembered_sandbox_seal(&api).await;
    let finisher = crate::sessions::spawn_seal_finisher(Arc::clone(&harness.state));
    wait_for_sealed_sandbox(&harness, host, |state| {
        matches!(state, Some(HostState::Deleting { failure: Some(reason) }) if reason.contains("retry later"))
    })
    .await;
    assert_eq!(
        harness.store.remembered_environment_seals().await.unwrap(),
        [host]
    );
    assert!(
        harness.manager.sealed_pending().is_empty(),
        "failure waits for Retry"
    );
    assert_eq!(
        api.calls()
            .iter()
            .filter(|call| *call == "terminate sbx-1")
            .count(),
        1
    );
    assert!(harness.manager.status(host).unwrap().client.is_none());

    let (status, text) = lifecycle_host(&harness, host, "retry-delete").await;
    assert_eq!(status, axum::http::StatusCode::OK, "{text}");
    assert!(harness.manager.state(host).is_none());
    assert!(
        harness
            .store
            .remembered_environment_seals()
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(harness.fleet.dials(host), 0);
    finisher.abort();
}

/// Delete from Hosts on an already failed seal must update the reason shown with Retry.
/// Script two distinct failures so the old reason cannot satisfy the second assertion.
#[farhelm_testtrace::test]
async fn deleting_an_already_failed_sealed_host_shows_the_new_reason() {
    let api = FakeApi::default()
        .with_sandbox(
            "sbx-1",
            "farhelm-sess-k7q2-owned-abcd",
            SandboxStatus::Suspended,
        )
        .failing(
            "terminate",
            TensorlakeError::Transport("first refusal".into()),
        )
        .failing(
            "terminate",
            TensorlakeError::Transport("second refusal".into()),
        );
    let (harness, host) = start_with_remembered_sandbox_seal(&api).await;
    let finisher = crate::sessions::spawn_seal_finisher(Arc::clone(&harness.state));
    wait_for_sealed_sandbox(&harness, host, |state| {
        matches!(state, Some(HostState::Deleting { failure: Some(reason) }) if reason.contains("first refusal"))
    }).await;
    // The failure is published before the finisher releases the provisioning lock. Join it before Delete.
    finisher.abort();
    let _ = finisher.await;

    let (status, body) = delete_host(&harness, host).await;
    assert!(
        !status.is_success() && body.contains("second refusal"),
        "{status}: {body}"
    );
    let shown = harness.manager.state(host);
    assert!(
        matches!(&shown, Some(HostState::Deleting { failure: Some(reason) }) if reason.contains("second refusal")),
        "{shown:?}"
    );
    assert!(
        harness.manager.sealed_pending().is_empty(),
        "the new failure waits for Retry"
    );
}

/// A helm over `api` with the key saved and one planted Tensorlake host,
/// reconciled so it has an actor like any listed host.
async fn helm_with_sandbox_host(
    api: &FakeApi,
) -> (crate::rest_harness::Harness, crate::store::HostId) {
    sandbox_helm(api, false).await
}

/// The idle timer tests need both halves of a working host, a supervisor to
/// ask about activity and a provider which really changes its reported state.
pub(crate) async fn running_sandbox() -> (crate::rest_harness::Harness, HostId) {
    let api = FakeApi::default()
        .with_sandbox(
            "sbx-1",
            "farhelm-host-k7q2-gpu-dev-m3x9",
            SandboxStatus::Running,
        )
        .with_sandbox(
            "sbx-2",
            "farhelm-host-k7q2-other-m3x9",
            SandboxStatus::Running,
        );
    let (helm, host) = sandbox_helm(&api, true).await;
    helm.await_refreshed(host).await;
    (helm, host)
}

/// Register the second resource on the same helm so both timers share
/// a scheduler while their supervisors and provider transitions stay independent.
pub(crate) async fn add_second_sandbox(helm: &crate::rest_harness::Harness) -> HostId {
    let host = plant(
        &helm.store,
        "other",
        "farhelm-host-k7q2-other-m3x9",
        "other",
        Some("sbx-2"),
    )
    .await;
    helm.store
        .admit_tensorlake_install(host, "/fixture/farhelm", "/fixture/state")
        .await
        .unwrap();
    helm.manager.sync_registry().await.unwrap();
    helm.await_refreshed(host).await;
    host
}

/// Preserve removal tests' API-call isolation while lifecycle tests opt into
/// the actor's status seam. Both use the same registration and saved key.
async fn sandbox_helm(
    api: &FakeApi,
    actor_checks_status: bool,
) -> (crate::rest_harness::Harness, HostId) {
    let mut builder = crate::rest_harness::FleetBuilder::new()
        .await
        .tensorlake_api(Arc::new(api.clone()));
    if actor_checks_status {
        builder = builder.sandboxes(Arc::new(api.clone()));
    }
    let harness = builder.start().await;
    harness
        .store
        .save_tensorlake_config(SaveSettings {
            api_key: Some(KEY.into()),
            clear_api_key: false,
            create_without_asking: None,
        })
        .await
        .map_err(|_| "save failed")
        .unwrap();
    let host = plant(
        &harness.store,
        "gpu dev",
        "farhelm-host-k7q2-gpu-dev-m3x9",
        "gpu-dev",
        Some("sbx-1"),
    )
    .await;
    // Removal exercises an installed host. Initial setup's durable gate
    // stays closed on rows without these coordinates, before any dial.
    harness
        .store
        .admit_tensorlake_install(host, "/fixture/farhelm", "/fixture/state")
        .await
        .unwrap();
    harness.state.manager.sync_registry().await.unwrap();
    (harness, host)
}

/// `DELETE /api/hosts/{id}` through the real protected router.
async fn delete_host(
    harness: &crate::rest_harness::Harness,
    host: crate::store::HostId,
) -> (axum::http::StatusCode, String) {
    use tower::ServiceExt as _;
    let request = axum::http::Request::builder()
        .method("DELETE")
        .uri(format!("/api/hosts/{host}"))
        .header("host", "127.0.0.1:7433")
        .body(axum::body::Body::empty())
        .unwrap();
    let response = harness.router().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

/// Exercise the protected lifecycle routes rather than bypassing admission,
/// task ownership or the provisioning lock in a service-only test.
async fn lifecycle_host(
    harness: &crate::rest_harness::Harness,
    host: HostId,
    verb: &str,
) -> (axum::http::StatusCode, String) {
    let (status, _, body) = lifecycle_host_with_headers(harness, host, verb).await;
    (status, body)
}

/// [`lifecycle_host`], keeping the response headers for the tests that check
/// the helm-only markers a client acts on.
async fn lifecycle_host_with_headers(
    harness: &crate::rest_harness::Harness,
    host: HostId,
    verb: &str,
) -> (axum::http::StatusCode, axum::http::HeaderMap, String) {
    lifecycle_host_with_body(harness, host, verb, None).await
}

/// [`lifecycle_host_with_headers`] with an optional JSON body, sent with a
/// JSON content type the way the UI channel routes a command's body. `None`
/// sends no body and no content type, as the hosts panel's Resume arrives.
async fn lifecycle_host_with_body(
    harness: &crate::rest_harness::Harness,
    host: HostId,
    verb: &str,
    body: Option<serde_json::Value>,
) -> (axum::http::StatusCode, axum::http::HeaderMap, String) {
    use tower::ServiceExt as _;
    let builder = axum::http::Request::builder()
        .method("POST")
        .uri(format!("/api/hosts/{host}/{verb}"))
        .header("host", "127.0.0.1:7433");
    let request = match body {
        Some(body) => builder
            .header("content-type", "application/json")
            .body(axum::body::Body::from(body.to_string())),
        None => builder.body(axum::body::Body::empty()),
    }
    .unwrap();
    let response = harness.router().oneshot(request).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = axum::body::to_bytes(response.into_body(), 4096)
        .await
        .unwrap();
    (status, headers, String::from_utf8(bytes.to_vec()).unwrap())
}

const UNCONFIRMED_SANDBOX: &str = "farhelm-host-fixture";

/// Register the row that setup leaves before admitting a sandbox. The actor checks such a row's status when a create is
/// outstanding (R-W601X), so its checks go to a fake of their own: the log of `api` then holds only the requests of the
/// explicit lifecycle action.
async fn unconfirmed_sandbox_helm(
    api: &FakeApi,
    pending_create_at: Option<i64>,
) -> (crate::rest_harness::Harness, HostId) {
    let harness = crate::rest_harness::FleetBuilder::new()
        .await
        .tensorlake_api(Arc::new(api.clone()))
        .sandboxes(Arc::new(FakeApi::default()))
        .start()
        .await;
    harness
        .store
        .save_tensorlake_config(SaveSettings {
            api_key: Some(KEY.into()),
            clear_api_key: false,
            create_without_asking: None,
        })
        .await
        .map_err(|_| "save failed")
        .unwrap();
    let host = plant(&harness.store, "fixture", UNCONFIRMED_SANDBOX, "rust", None).await;
    assert!(
        harness
            .store
            .set_tensorlake_pending_create(
                host,
                pending_create_at.map(|sent| (sent, crate::tensorlake::reach::fingerprint_of(KEY)))
            )
            .await
            .unwrap()
    );
    harness.manager.sync_registry().await.unwrap();
    let binding = row(&harness.store, host).await.tensorlake.unwrap();
    assert!(binding.sandbox_id.is_none());
    assert_eq!(binding.pending_create_at, pending_create_at);
    assert!(api.calls().is_empty());
    (harness, host)
}

/// Reserving a name before Create confers no ownership. Neither verb may even look up the unrelated same-name
/// sandbox, and the ownership refusal must take precedence when the API key is missing.
#[farhelm_testtrace::test]
async fn lifecycle_refuses_a_reserved_name_without_sandbox_ownership() {
    let api =
        FakeApi::default().with_sandbox("unrelated", UNCONFIRMED_SANDBOX, SandboxStatus::Running);
    let (harness, host) = unconfirmed_sandbox_helm(&api, None).await;
    for with_key in [true, false] {
        if !with_key {
            harness
                .store
                .save_tensorlake_config(SaveSettings {
                    api_key: None,
                    clear_api_key: true,
                    create_without_asking: None,
                })
                .await
                .map_err(|_| "clear failed")
                .unwrap();
        }
        let before = harness
            .manager
            .status(host)
            .expect("the host has a connection actor");
        for verb in ["suspend", "resume"] {
            let (status, headers, body) = lifecycle_host_with_headers(&harness, host, verb).await;
            assert_eq!(status, axum::http::StatusCode::CONFLICT, "{verb}: {body}");
            assert_eq!(
                body,
                "This host has no confirmed Tensorlake sandbox yet; finish setup or delete the host entry",
            );
            assert!(!headers.contains_key(farhelm_proto::http::HOST_BUSY_HEADER));
            let after = harness
                .manager
                .status(host)
                .expect("the host remained registered");
            assert_eq!(
                after.incarnation, before.incarnation,
                "{verb} must leave routing alone"
            );
            assert!(api.calls().is_empty());
        }
    }
}

/// An unanswered create permits one lookup. A mutation refusal must leave the recovered ID saved so a retry reaches
/// the original sandbox even after its name is reused. The mutation and confirming status poll both use the ID.
#[farhelm_testtrace::test]
async fn lifecycle_uses_the_recovered_sandbox_id_before_mutating_and_on_retry() {
    for (verb, initial) in [
        ("suspend", SandboxStatus::Running),
        ("resume", SandboxStatus::Suspended),
    ] {
        let api = FakeApi::default()
            .with_sandbox("sbx-owned", UNCONFIRMED_SANDBOX, initial)
            .failing(
                verb,
                TensorlakeError::Transport("injected lifecycle refusal".into()),
            );
        let (harness, host) =
            unconfirmed_sandbox_helm(&api, Some(crate::environment::recipes::now_secs())).await;
        let gate = Arc::new(Gate::default());
        if verb == "suspend" {
            api.0.lock().unwrap().suspend_gate = Some(gate.clone());
        } else {
            api.0.lock().unwrap().resume_gate = Some(gate.clone());
        }
        let harness = Arc::new(harness);
        let request = tokio::spawn({
            let harness = harness.clone();
            async move { lifecycle_host(&harness, host, verb).await }
        });
        tokio::time::timeout(Duration::from_secs(10), gate.entered.notified())
            .await
            .expect("the lifecycle call reached the mutation boundary");
        let recovered = row(&harness.store, host).await.tensorlake.unwrap();
        assert_eq!(recovered.sandbox_id.as_deref(), Some("sbx-owned"));
        assert_eq!(recovered.pending_create_at, None);
        assert_eq!(api.calls(), [format!("get {UNCONFIRMED_SANDBOX}")]);
        {
            let mut fake = api.0.lock().unwrap();
            fake.suspend_gate = None;
            fake.resume_gate = None;
            fake.sandboxes[0].1 = "renamed-sandbox".into();
            fake.sandboxes
                .push(("sbx-unrelated".into(), UNCONFIRMED_SANDBOX.into(), initial));
        }
        gate.release.notify_one();
        let (status, body) = request.await.unwrap();
        assert_eq!(
            status,
            axum::http::StatusCode::SERVICE_UNAVAILABLE,
            "{body}"
        );
        assert!(body.contains("injected lifecycle refusal"), "{body}");

        let (status, body) = lifecycle_host(&harness, host, verb).await;
        assert_eq!(status, axum::http::StatusCode::OK, "{body}");
        assert_eq!(
            api.calls(),
            [
                format!("get {UNCONFIRMED_SANDBOX}"),
                format!("{verb} sbx-owned"),
                "get sbx-owned".into(),
                format!("{verb} sbx-owned"),
                "get sbx-owned".into()
            ],
        );
        assert_eq!(api.0.lock().unwrap().sandboxes[1].2, initial);
    }
}

/// A no-op lifecycle action still settles the outstanding Create. The next action needs its ID even though the first
/// never sends a mutation.
#[farhelm_testtrace::test]
async fn lifecycle_records_recovered_id_even_if_the_sandbox_is_already_at_target() {
    for (verb, target) in [
        ("suspend", SandboxStatus::Suspended),
        ("resume", SandboxStatus::Running),
    ] {
        let api = FakeApi::default().with_sandbox("sbx-owned", UNCONFIRMED_SANDBOX, target);
        let (harness, host) =
            unconfirmed_sandbox_helm(&api, Some(crate::environment::recipes::now_secs())).await;
        let (status, body) = lifecycle_host(&harness, host, verb).await;
        assert_eq!(status, axum::http::StatusCode::OK, "{body}");
        let binding = row(&harness.store, host).await.tensorlake.unwrap();
        assert_eq!(binding.sandbox_id.as_deref(), Some("sbx-owned"));
        assert_eq!(binding.pending_create_at, None);
        assert_eq!(api.calls(), [format!("get {UNCONFIRMED_SANDBOX}")]);
    }
}

/// Spec: Resume on a suspending sandbox answers 409 with the reason after one
/// status read. No resume is sent, the refusal has no busy marker, and the host
/// is free again at once.
///
/// Why: the resume used to be sent, and could then wait 120 seconds for a
/// sandbox that settled as suspended, with the host held. The missing
/// marker is what gives a launch its draft back instead of making it retry by
/// itself (R-A4G88).
#[farhelm_testtrace::test]
async fn resume_is_refused_at_once_while_the_sandbox_is_suspending() {
    let api = FakeApi::default().with_sandbox(
        "sbx-owned",
        UNCONFIRMED_SANDBOX,
        SandboxStatus::Suspending,
    );
    let sent = crate::environment::recipes::now_secs();
    let (harness, host) = unconfirmed_sandbox_helm(&api, Some(sent)).await;
    let (status, headers, body) = lifecycle_host_with_headers(&harness, host, "resume").await;
    assert_eq!(status, axum::http::StatusCode::CONFLICT, "{body}");
    assert!(
        body.contains("The sandbox is still suspending. Try again once the suspension finishes."),
        "{body}"
    );
    assert!(!headers.contains_key(farhelm_proto::http::HOST_BUSY_HEADER));
    assert_eq!(api.calls(), [format!("get {UNCONFIRMED_SANDBOX}")]);
    assert!(harness.manager.try_host_provision_lock(host).is_some());
    harness
        .await_state(host, |state| {
            !matches!(state, HostState::EnvironmentChanging { .. })
        })
        .await;
}

/// Spec: once Tensorlake has accepted a Suspend or Resume, one status read that
/// fails in passing does not end it: the route answers 200 and the request was
/// sent once. A 404 ends it after that read, with the reason, and the host is
/// no longer held.
///
/// Why: the change was already under way, so the failure Farhelm reported was
/// wrong moments later, and a launch waiting for the Resume failed with it.
#[farhelm_testtrace::test]
async fn an_accepted_lifecycle_change_outlives_a_failed_status_read() {
    let gone = TensorlakeError::from_status(404, "gone".into());
    for (verb, initial) in [
        ("suspend", SandboxStatus::Running),
        ("resume", SandboxStatus::Suspended),
    ] {
        for (error, expected, reads) in [
            (
                TensorlakeError::Transport("connection reset".into()),
                axum::http::StatusCode::OK,
                3,
            ),
            (gone.clone(), axum::http::StatusCode::SERVICE_UNAVAILABLE, 2),
        ] {
            let api = FakeApi::default()
                .with_sandbox("sbx-owned", UNCONFIRMED_SANDBOX, initial)
                .failing_reads_after_the_first(&error, 1);
            let sent = crate::environment::recipes::now_secs();
            let (harness, host) = unconfirmed_sandbox_helm(&api, Some(sent)).await;
            let (status, body) = lifecycle_host(&harness, host, verb).await;
            assert_eq!(status, expected, "{verb}: {body}");
            assert_eq!(api.reads(), reads, "{verb}: {:?}", api.calls());
            let sent = format!("{verb} sbx-owned");
            assert_eq!(api.calls().iter().filter(|call| **call == sent).count(), 1);
            if error == gone {
                assert!(body.contains(&gone.to_string()), "{body}");
                // The hold ends with the failure, a moment after the reply.
                harness
                    .await_state(host, |state| {
                        !matches!(state, HostState::EnvironmentChanging { .. })
                    })
                    .await;
            }
        }
    }
}

/// Spec: when every status read after an accepted request fails, the change
/// ends at its own limit, 60 seconds for Suspend and 120 for Resume, and names
/// the last error. The limit alone would suggest that Tensorlake was slow. An
/// error that ends with a period of its own reads as well as one without.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_lifecycle_change_that_cannot_be_checked_ends_at_its_limit() {
    for (resume, doing, seconds, initial, reason) in [
        (false, "suspending", 60, SandboxStatus::Running, "busy"),
        (true, "resuming", 120, SandboxStatus::Suspended, "Busy."),
    ] {
        let busy = TensorlakeError::from_status(503, reason.into());
        let api = FakeApi::default()
            .with_sandbox("sbx-owned", UNCONFIRMED_SANDBOX, initial)
            .failing_reads_after_the_first(&busy, 10_000);
        let sent = crate::environment::recipes::now_secs();
        let (harness, host) = unconfirmed_sandbox_helm(&api, Some(sent)).await;
        let error = super::super::lifecycle::change(&harness.state, host, resume)
            .await
            .unwrap_err();
        assert_eq!(
            error.to_string(),
            format!(
                "Tensorlake did not finish {doing} this host within {seconds} seconds. The last \
                 status check failed: Tensorlake answered HTTP 503: {}. Try again.",
                reason.trim_end_matches('.')
            )
        );
    }
}

/// A slow ID write must finish under the owning operation's lock. When it finishes past the provider deadline,
/// the recovered ID survives for retry, but the operation may no longer send Suspend.
#[farhelm_testtrace::test(start_paused = true)]
async fn lifecycle_keeps_the_lock_through_identity_write_past_provider_deadline() {
    use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
    let api =
        FakeApi::default().with_sandbox("sbx-owned", UNCONFIRMED_SANDBOX, SandboxStatus::Running);
    let (harness, host) =
        unconfirmed_sandbox_helm(&api, Some(crate::environment::recipes::now_secs())).await;
    let (entered, write_started) = tokio::sync::oneshot::channel();
    let (release, wait_for_release) = std::sync::mpsc::channel();
    let mut entered = Some(entered);
    harness
        .store
        .connection_for_test()
        .lock()
        .authorizer(Some(move |context: AuthContext<'_>| {
            if matches!(
                context.action,
                AuthAction::Update {
                    table_name: "hosts",
                    column_name: "tensorlake_sandbox_id"
                }
            ) && let Some(entered) = entered.take()
            {
                let _ = entered.send(());
                // Keep the connection's write blocked independently of the fixture's virtual clock.
                if wait_for_release
                    .recv_timeout(Duration::from_secs(10))
                    .is_err()
                {
                    return Authorization::Deny;
                }
            }
            Authorization::Allow
        }))
        .unwrap();
    let mut change = std::pin::pin!(crate::tensorlake::lifecycle::change(
        &harness.state,
        host,
        false
    ));
    tokio::select! {
        result = change.as_mut() => panic!("expected the lifecycle operation to reach the gated write: {result:?}"),
        result = write_started => result.expect("the ID update reached the SQLite gate"),
    }
    assert_eq!(api.calls(), [format!("get {UNCONFIRMED_SANDBOX}")]);
    tokio::time::advance(Duration::from_secs(61)).await;
    // sleep-ok: wait for the timer driver to observe the advanced clock before polling the gated change
    tokio::time::sleep_until(tokio::time::Instant::now()).await;
    let polled = std::future::poll_fn(|cx| std::task::Poll::Ready(change.as_mut().poll(cx))).await;
    assert!(
        polled.is_pending(),
        "deadline must leave the store write awaited"
    );
    assert!(harness.manager.try_host_provision_lock(host).is_none());
    release.send(()).unwrap();

    let error = change.await.unwrap_err();
    assert!(error.to_string().contains("within 60 seconds"), "{error:#}");
    let recovered = row(&harness.store, host).await.tensorlake.unwrap();
    assert_eq!(recovered.sandbox_id.as_deref(), Some("sbx-owned"));
    assert_eq!(recovered.pending_create_at, None);
    assert_eq!(api.calls(), [format!("get {UNCONFIRMED_SANDBOX}")]);
    assert!(harness.manager.try_host_provision_lock(host).is_some());
}

/// A failed identity write leaves the original Create unsettled. A provider mutation must wait until Farhelm
/// durably knows which sandbox it owns.
#[farhelm_testtrace::test]
async fn lifecycle_sends_no_mutation_if_recovered_id_cannot_be_saved() {
    use axum::http::StatusCode;
    for (raise, expected_status) in [
        (
            "RAISE(ABORT, 'injected sandbox ID write failure')",
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
        ("RAISE(IGNORE)", StatusCode::CONFLICT),
    ] {
        let api = FakeApi::default().with_sandbox(
            "sbx-owned",
            UNCONFIRMED_SANDBOX,
            SandboxStatus::Running,
        );
        let pending = crate::environment::recipes::now_secs();
        let (harness, host) = unconfirmed_sandbox_helm(&api, Some(pending)).await;
        // IGNORE exercises an update that finds no row without deleting the fixture's host under a live operation.
        harness
            .store
            .connection_for_test()
            .lock()
            .execute_batch(&format!(
            "CREATE TEMP TRIGGER refuse_recovered_id BEFORE UPDATE OF tensorlake_sandbox_id ON hosts
             BEGIN SELECT {raise}; END;",
        ))
            .unwrap();
        let (status, body) = lifecycle_host(&harness, host, "suspend").await;
        assert_eq!(status, expected_status, "{body}");
        if status == StatusCode::CONFLICT {
            assert!(
                body.contains("This Tensorlake host is no longer registered"),
                "{body}"
            );
        }
        let binding = row(&harness.store, host).await.tensorlake.unwrap();
        assert!(binding.sandbox_id.is_none());
        assert_eq!(binding.pending_create_at, Some(pending));
        assert_eq!(api.calls(), [format!("get {UNCONFIRMED_SANDBOX}")]);
    }
}

/// Activity can arrive while the provider validates a request. Withdrawing
/// permission then must spare both the live client and the sandbox.
#[farhelm_testtrace::test]
async fn lifecycle_cancellation_preserves_the_connected_viewer() {
    use crate::environment::lifecycle::{LifecycleOp, change_locked};
    use std::sync::atomic::{AtomicBool, Ordering};

    let api = FakeApi::default().with_sandbox(
        "sbx-1",
        "farhelm-host-k7q2-gpu-dev-m3x9",
        SandboxStatus::Running,
    );
    let (harness, host) = sandbox_helm(&api, true).await;
    harness.await_state(host, HostState::is_connected).await;
    let manager = &harness.manager;
    let before = manager.status(host).unwrap().incarnation;
    let lock = manager.try_host_provision_lock(host).unwrap();
    let checked = AtomicBool::new(false);
    change_locked(
        manager,
        host,
        LifecycleOp::Suspend(SuspendCause::Idle),
        &lock,
        &|| {
            checked.store(true, Ordering::Relaxed);
            false
        },
    )
    .await
    .unwrap();
    assert!(checked.load(Ordering::Relaxed));
    let after = manager.status(host).unwrap();
    assert!(after.state.is_connected());
    assert_eq!(after.incarnation, before);
    assert_no_suspend_asked(&api);
    assert_eq!(row(&harness.store, host).await.environment_suspension, None);
}

/// Suspend must withdraw routing without losing the registered machine. Resume
/// must preserve the host/session identity while earning a fresh connection.
/// Repeating either verb is safe and does not issue a second vendor mutation.
/// A later external pause must stay unattributed even when storage still
/// carries a stamp from before the actor last saw Running.
#[farhelm_testtrace::test]
async fn lifecycle_suspend_resume_preserves_the_host_and_is_idempotent() {
    let api = FakeApi::default().with_sandbox(
        "sbx-1",
        "farhelm-host-k7q2-gpu-dev-m3x9",
        SandboxStatus::Running,
    );
    let (harness, host) = sandbox_helm(&api, true).await;
    harness.await_state(host, HostState::is_connected).await;
    let before = harness.state.manager.status(host).unwrap().incarnation;
    // A prior Farhelm suspension may have been resumed through Tensorlake's
    // own controls. A new Suspend must replace that stale wording timestamp.
    harness
        .store
        .set_environment_suspension(
            host,
            Some(EnvironmentSuspension {
                at: 1,
                cause: SuspendCause::User,
            }),
        )
        .await
        .unwrap();
    let gate = Arc::new(Gate::default());
    api.0.lock().unwrap().suspended_status_gate = Some(gate.clone());
    let mut suspended_at = None;
    let mut previous_observation = None;
    for attempt in 0..2 {
        let (status, body) = lifecycle_host(&harness, host, "suspend").await;
        assert_eq!(status, axum::http::StatusCode::OK, "{body}");
        if attempt == 0 {
            tokio::time::timeout(Duration::from_secs(2), gate.entered.notified())
                .await
                .unwrap_or_else(|_| {
                    panic!(
                        "post-Suspend status check never entered: state {:?}, provider calls {:?}",
                        harness.manager.state(host),
                        api.calls()
                    )
                });
            assert!(matches!(
                harness.manager.state(host),
                Some(HostState::Suspended { .. })
            ));
            gate.release.notify_one();
        }
        let saved = row(&harness.store, host)
            .await
            .environment_suspension
            .unwrap();
        assert!(saved.at > 1, "a fresh suspension replaces stale metadata");
        assert_eq!(saved.cause, SuspendCause::User);
        if let Some(previous) = suspended_at {
            assert_eq!(
                saved, previous,
                "repeated Suspend keeps its original attribution"
            );
        }
        suspended_at = Some(saved);
        let HostState::Suspended { observed_at, .. } = harness.manager.state(host).unwrap() else {
            panic!("the confirmed suspension must stay visible during the actor recheck");
        };
        if let Some(previous) = previous_observation.replace(observed_at) {
            assert_eq!(
                previous, observed_at,
                "repeating Suspend must not look like a new pause"
            );
        }
    }
    harness
        .await_state(host, |state| matches!(state, HostState::Suspended { .. }))
        .await;
    let suspended = harness.state.manager.status(host).unwrap();
    assert!(matches!(suspended.state, HostState::Suspended { .. }));
    assert!(suspended.client.is_none());
    assert!(
        row(&harness.store, host)
            .await
            .environment_suspension
            .is_some()
    );
    assert_eq!(
        api.calls()
            .iter()
            .filter(|call| call.starts_with("suspend "))
            .count(),
        1
    );
    // The actor only clears an older stamp, so Resume itself must clear this one.
    let store = &harness.store;
    assert!(
        store
            .set_environment_suspension(
                host,
                Some(EnvironmentSuspension {
                    at: i64::MAX,
                    cause: SuspendCause::User
                })
            )
            .await
            .unwrap()
    );
    let mut resumed_incarnation = None;
    for _ in 0..2 {
        let (status, body) = lifecycle_host(&harness, host, "resume").await;
        assert_eq!(status, axum::http::StatusCode::OK, "{body}");
        harness.await_state(host, HostState::is_connected).await;
        let current = harness.state.manager.status(host).unwrap().incarnation;
        if let Some(previous) = resumed_incarnation {
            assert_eq!(
                current, previous,
                "repeated Resume must not detach connected viewers"
            );
        }
        resumed_incarnation = Some(current);
    }
    harness.await_state(host, HostState::is_connected).await;
    assert_ne!(
        harness.state.manager.status(host).unwrap().incarnation,
        before
    );
    assert!(
        row(&harness.store, host)
            .await
            .environment_suspension
            .is_none()
    );
    assert_eq!(
        api.calls()
            .iter()
            .filter(|call| call.starts_with("resume "))
            .count(),
        1
    );
    let manager = &harness.state.manager;
    let seen = manager.running_seen_at(host).unwrap();
    store
        .set_environment_suspension(
            host,
            Some(EnvironmentSuspension {
                at: seen - 1,
                cause: SuspendCause::User,
            }),
        )
        .await
        .unwrap();
    api.0.lock().unwrap().sandboxes[0].2 = SandboxStatus::Suspended;

    let (status, body) = lifecycle_host(&harness, host, "suspend").await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    assert_eq!(row(store, host).await.environment_suspension, None);
    assert!(matches!(
        harness
            .await_state(host, |s| matches!(s, HostState::Suspended { .. }))
            .await,
        HostState::Suspended {
            suspension: None,
            ..
        }
    ));
    let calls = api.calls();
    assert_eq!(
        calls
            .iter()
            .filter(|call| call.starts_with("suspend "))
            .count(),
        1
    );
}

/// A failed Resume leaves the original pause in force. Another Suspend
/// must keep both its attribution (even when unknown) and the diagnosis.
/// Hold the actor's recheck so it cannot mask a lost diagnosis by repairing it.
#[farhelm_testtrace::test]
async fn lifecycle_suspend_after_failed_resume_keeps_the_diagnosis_and_attribution() {
    for saved in [
        None,
        Some(EnvironmentSuspension {
            at: 123,
            cause: SuspendCause::StopAndSuspend,
        }),
    ] {
        let api = FakeApi::default().with_sandbox(
            "sbx-1",
            "farhelm-host-k7q2-gpu-dev-m3x9",
            SandboxStatus::ResumeFailed,
        );
        let (harness, host) = sandbox_helm(&api, true).await;
        let first = harness
            .await_state(host, |s| matches!(s, HostState::Suspended { .. }))
            .await;
        let HostState::Suspended {
            observed_at,
            resume_failed,
            ..
        } = first
        else {
            unreachable!()
        };
        assert_eq!(
            resume_failed.as_deref(),
            Some(r#""the snapshot could not be restored""#)
        );
        if saved.is_some() {
            assert!(
                harness
                    .store
                    .set_environment_suspension(host, saved)
                    .await
                    .unwrap()
            );
        }
        assert_eq!(
            row(&harness.store, host).await.environment_suspension,
            saved
        );
        let recheck = Arc::new(Gate::default());
        api.0.lock().unwrap().suspended_status_gate = Some(recheck.clone());
        let (status, body) = lifecycle_host(&harness, host, "suspend").await;
        assert_eq!(status, axum::http::StatusCode::OK, "{body}");
        tokio::time::timeout(Duration::from_secs(10), recheck.entered.notified())
            .await
            .unwrap_or_else(|_| {
                panic!(
                    "no recheck after Suspend: {:?}, {:?}",
                    harness.manager.state(host),
                    api.calls()
                )
            });
        let visible = harness.manager.state(host);
        recheck.release.notify_one();
        assert_eq!(
            visible,
            Some(HostState::Suspended {
                observed_at,
                suspension: saved,
                resume_failed
            })
        );
        assert_eq!(
            row(&harness.store, host).await.environment_suspension,
            saved
        );
        let calls = api.calls();
        assert!(
            !calls.iter().any(|call| call.starts_with("suspend ")),
            "{calls:?}"
        );
        assert_eq!(
            api.0.lock().unwrap().sandboxes[0].2,
            SandboxStatus::ResumeFailed
        );
    }
}

/// A request can join a suspension already underway or lose the race
/// after its initial status read. Neither gives it credit for the pause.
/// The actor missed the intervening resume. Only the lifecycle request
/// knows the old pause ended, so it must retire the old pair as well.
#[farhelm_testtrace::test]
async fn lifecycle_does_not_claim_a_concurrent_suspension() {
    for (conflict, settled) in [
        (false, SandboxStatus::Suspended),
        (true, SandboxStatus::Suspended),
        (true, SandboxStatus::ResumeFailed),
    ] {
        let api = FakeApi::default().with_sandbox(
            "sbx-1",
            "farhelm-host-k7q2-gpu-dev-m3x9",
            SandboxStatus::Suspended,
        );
        let (harness, host) = sandbox_helm(&api, true).await;
        harness
            .await_state(host, |s| matches!(s, HostState::Suspended { .. }))
            .await;
        // Give the earlier pause a distinctive observation time. The actor
        // sees no Running between that pause and this request.
        let saved = EnvironmentSuspension {
            at: 123,
            cause: SuspendCause::StopAndSuspend,
        };
        assert!(
            harness
                .store
                .set_environment_suspension(host, Some(saved))
                .await
                .unwrap()
        );
        let previous = HostState::Suspended {
            observed_at: saved.at,
            suspension: Some(saved),
            resume_failed: None,
        };
        assert!(
            harness
                .manager
                .hold_connection(host, previous.clone())
                .await
        );
        let first = Arc::new(Gate::default());
        api.0.lock().unwrap().suspended_status_gate = Some(first.clone());
        harness.manager.release_hold(host, false);
        tokio::time::timeout(Duration::from_secs(10), first.entered.notified())
            .await
            .unwrap_or_else(|_| {
                panic!(
                    "no recheck of prior pause: {:?}",
                    harness.manager.state(host)
                )
            });
        assert_eq!(harness.manager.state(host), Some(previous));
        assert_eq!(harness.manager.running_seen_at(host), None);
        let recheck = Arc::new(Gate::default());
        let request = Arc::new(Gate::default());
        {
            let mut state = api.0.lock().unwrap();
            state.suspended_status_gate = Some(recheck.clone());
            if conflict {
                state.sandboxes[0].2 = SandboxStatus::Running;
                state.suspend_gate = Some(request.clone());
                state.failures.push((
                    "suspend",
                    TensorlakeError::Conflict {
                        message: "another request won".into(),
                    },
                ));
            } else {
                state.sandboxes[0].2 = SandboxStatus::Suspending;
            }
        }
        first.release.notify_one();
        let other = async {
            if conflict {
                tokio::time::timeout(Duration::from_secs(10), request.entered.notified())
                    .await
                    .unwrap_or_else(|_| panic!("Suspend never reached the API: {:?}", api.calls()));
                api.0.lock().unwrap().sandboxes[0].2 = settled;
                request.release.notify_one();
            }
        };
        let ((status, body), ()) = tokio::join!(lifecycle_host(&harness, host, "suspend"), other);
        assert_eq!(status, axum::http::StatusCode::OK, "{body}");
        tokio::time::timeout(Duration::from_secs(10), recheck.entered.notified())
            .await
            .unwrap_or_else(|_| {
                panic!(
                    "no post-Suspend recheck: {:?}, {:?}",
                    harness.manager.state(host),
                    api.calls()
                )
            });
        let visible = harness.manager.state(host);
        recheck.release.notify_one();
        assert_eq!(harness.manager.running_seen_at(host), None);
        assert!(
            matches!(
                visible,
                Some(HostState::Suspended {
                    observed_at,
                    suspension: None,
                    ref resume_failed,
                }) if observed_at > saved.at && resume_failed.is_some() == (settled == SandboxStatus::ResumeFailed)
            ),
            "{visible:?}"
        );
        assert_eq!(row(&harness.store, host).await.environment_suspension, None);
    }
}

/// External suspension can precede the actor's detection. A real Resume
/// must invalidate that old Connected token; only a repeated Resume once
/// running and recovered may preserve a connected viewer's token.
#[farhelm_testtrace::test]
async fn lifecycle_resume_replaces_a_pre_suspension_connected_actor() {
    let api = FakeApi::default().with_sandbox(
        "sbx-1",
        "farhelm-host-k7q2-gpu-dev-m3x9",
        SandboxStatus::Running,
    );
    let (harness, host) = sandbox_helm(&api, true).await;
    harness.await_state(host, HostState::is_connected).await;
    let before = harness.state.manager.status(host).unwrap().incarnation;
    api.0.lock().unwrap().sandboxes[0].2 = SandboxStatus::Suspended;
    assert!(
        harness
            .state
            .manager
            .status(host)
            .unwrap()
            .state
            .is_connected(),
        "premise: the actor has not detected the external suspension"
    );
    let (status, body) = lifecycle_host(&harness, host, "resume").await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    assert!(
        !harness
            .state
            .manager
            .status(host)
            .unwrap()
            .state
            .is_connected()
            || harness.state.manager.status(host).unwrap().incarnation != before,
        "the pre-suspension connection must be withdrawn before success"
    );
    harness.await_state(host, HostState::is_connected).await;
    let recovered = harness.state.manager.status(host).unwrap().incarnation;
    assert_ne!(recovered, before);
    let (status, body) = lifecycle_host(&harness, host, "resume").await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    assert_eq!(
        harness.state.manager.status(host).unwrap().incarnation,
        recovered
    );
    assert_eq!(
        api.calls()
            .iter()
            .filter(|call| call.starts_with("resume "))
            .count(),
        1
    );
}

/// A failed suspend may not strand a hold, and a busy lifecycle request may
/// not race removal or an update. Neither refusal forgets the registered host.
///
/// Only the busy refusal carries the host-busy marker: a launch waking its
/// host waits out a refusal with the marker and gives up at once on any other
/// (R-A4G88), so a marker on the vendor failure or on
/// the not-an-environment refusal would have it wait for nothing.
#[farhelm_testtrace::test]
async fn lifecycle_refusal_releases_the_hold_and_busy_hosts_do_not_mutate() {
    let busy_marker = |headers: &axum::http::HeaderMap| {
        headers
            .get(farhelm_proto::http::HOST_BUSY_HEADER)
            .map(|value| value.to_str().unwrap().to_owned())
    };
    let api = FakeApi::default()
        .with_sandbox(
            "sbx-1",
            "farhelm-host-k7q2-gpu-dev-m3x9",
            SandboxStatus::Running,
        )
        .failing(
            "suspend",
            TensorlakeError::Transport("injected failure".into()),
        );
    let (harness, host) = sandbox_helm(&api, true).await;
    harness.await_state(host, HostState::is_connected).await;
    let (status, headers, body) = lifecycle_host_with_headers(&harness, host, "suspend").await;
    assert_eq!(
        status,
        axum::http::StatusCode::SERVICE_UNAVAILABLE,
        "{body}"
    );
    assert_eq!(busy_marker(&headers), None, "a vendor failure is not busy");
    harness.await_state(host, HostState::is_connected).await;
    let lock = harness.state.manager.try_host_provision_lock(host).unwrap();
    let calls = api.calls().len();
    for verb in ["suspend", "resume"] {
        let (status, headers, body) = lifecycle_host_with_headers(&harness, host, verb).await;
        assert_eq!(status, axum::http::StatusCode::CONFLICT, "{verb}: {body}");
        assert_eq!(
            busy_marker(&headers).as_deref(),
            Some(farhelm_proto::http::HOST_BUSY_OPERATION),
            "{verb}: {body}"
        );
        assert!(body.contains("This host is busy"), "{verb}: {body}");
    }
    assert_eq!(api.calls().len(), calls);
    drop(lock);
    let local = harness
        .store
        .list_hosts()
        .await
        .unwrap()
        .into_iter()
        .find(|row| row.kind.is_reserved_local())
        .unwrap()
        .id;
    // Even if an edit has the lock, waiting cannot make Resume applicable.
    let _edit = harness.manager.try_host_provision_lock(local).unwrap();
    let (status, headers, body) = lifecycle_host_with_headers(&harness, local, "resume").await;
    assert_eq!(status, axum::http::StatusCode::CONFLICT, "{body}");
    assert_eq!(
        busy_marker(&headers),
        None,
        "not an environment host is not busy"
    );
}

/// Resume is an explicit recovery action even when a transport bug retired
/// the actor. Releasing a hold alone cannot wake a dead task; the fresh retry
/// must revive it before the host can carry sessions again.
#[farhelm_testtrace::test]
async fn lifecycle_resume_revives_a_retired_actor() {
    let api = FakeApi::default().with_sandbox(
        "sbx-1",
        "farhelm-host-k7q2-gpu-dev-m3x9",
        SandboxStatus::Running,
    );
    let (harness, host) = sandbox_helm(&api, true).await;
    harness.await_state(host, HostState::is_connected).await;
    harness
        .fleet
        .edit(host, |script| script.panic_on_dial = true);
    harness.fleet.kill_connection(host);
    harness
        .await_state(host, |state| matches!(state, HostState::Retired { .. }))
        .await;
    api.0.lock().unwrap().sandboxes[0].2 = SandboxStatus::Suspended;
    harness
        .fleet
        .edit(host, |script| script.panic_on_dial = false);
    let (status, body) = lifecycle_host(&harness, host, "resume").await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    harness.await_state(host, HostState::is_connected).await;
}

/// A concurrent Retry cannot reopen a held transport, and Remove cannot
/// terminate a sandbox while Suspend owns its operation lock. Observe both
/// while the vendor call is deliberately unsettled, before releasing it.
/// After confirmation an active Retry may briefly publish Connecting while
/// rechecking the sandbox; inspect attribution once that probe settles.
#[farhelm_testtrace::test]
async fn lifecycle_suspend_holds_routing_and_excludes_removal() {
    let api = FakeApi::default().with_sandbox(
        "sbx-1",
        "farhelm-host-k7q2-gpu-dev-m3x9",
        SandboxStatus::Running,
    );
    let gate = Arc::new(Gate::default());
    api.0.lock().unwrap().suspend_gate = Some(gate.clone());
    let (harness, host) = sandbox_helm(&api, true).await;
    harness.await_state(host, HostState::is_connected).await;
    let harness = Arc::new(harness);
    let suspended = tokio::spawn({
        let harness = harness.clone();
        async move { lifecycle_host(&harness, host, "suspend").await }
    });
    tokio::time::timeout(Duration::from_secs(10), gate.entered.notified())
        .await
        .unwrap();
    let held = harness.state.manager.status(host).unwrap();
    assert!(held.client.is_none());
    let HostState::EnvironmentChanging {
        direction,
        requested_at: Some(requested_at),
        observed_at: None,
        starting: false,
    } = held.state
    else {
        panic!(
            "unconfirmed suspension must publish its intent: {:?}",
            held.state
        );
    };
    assert_eq!(direction, LifecycleDirection::Suspending);
    assert!(requested_at > 0);
    assert_eq!(api.0.lock().unwrap().sandboxes[0].2, SandboxStatus::Running);
    assert!(
        row(&harness.store, host)
            .await
            .environment_suspension
            .is_none(),
        "no completion time exists before the vendor confirms"
    );
    let dials = harness.fleet.dials(host);
    harness.state.manager.retry_now(host).await.unwrap();
    let (status, body) = delete_host(&harness, host).await;
    assert_eq!(status, axum::http::StatusCode::CONFLICT, "{body}");
    assert_eq!(harness.fleet.dials(host), dials);
    gate.release.notify_one();
    let (status, body) = suspended.await.unwrap();
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    assert_eq!(
        api.0.lock().unwrap().sandboxes[0].2,
        SandboxStatus::Suspended
    );
    harness
        .await_state(host, |state| matches!(state, HostState::Suspended { .. }))
        .await;
    let view = crate::hosts::host_views(&harness.state)
        .await
        .unwrap()
        .into_iter()
        .find(|view| view.id == host)
        .unwrap();
    let crate::hosts::HostStateView::Suspended {
        suspended_by_farhelm_at,
        suspend_cause: SuspendCause::User,
        ..
    } = view.state
    else {
        panic!(
            "the settled suspension must retain its confirmation: {:?}",
            view.state
        );
    };
    assert!(suspended_by_farhelm_at.is_some_and(|at| at >= requested_at));
}

/// A disconnected Resume shows intent while Tensorlake is still suspended.
/// It must not publish another Suspended state between confirmation and the
/// fresh connection, and its request cannot open a transport while held.
#[farhelm_testtrace::test]
async fn lifecycle_resume_holds_its_direction_until_the_api_finishes() {
    let api = FakeApi::default().with_sandbox(
        "sbx-1",
        "farhelm-host-k7q2-gpu-dev-m3x9",
        SandboxStatus::Suspended,
    );
    let gate = Arc::new(Gate::default());
    api.0.lock().unwrap().resume_gate = Some(gate.clone());
    let (harness, host) = sandbox_helm(&api, true).await;
    harness
        .await_state(host, |state| matches!(state, HostState::Suspended { .. }))
        .await;
    let harness = Arc::new(harness);
    let resumed = tokio::spawn({
        let harness = harness.clone();
        async move { lifecycle_host(&harness, host, "resume").await }
    });
    tokio::time::timeout(Duration::from_secs(10), gate.entered.notified())
        .await
        .unwrap();
    let held = harness.state.manager.status(host).unwrap();
    assert!(matches!(
        held.state,
        HostState::EnvironmentChanging {
            direction: LifecycleDirection::Resuming,
            requested_at: Some(1..),
            observed_at: None,
            starting: false,
        }
    ));
    assert!(held.client.is_none());
    assert_eq!(
        api.0.lock().unwrap().sandboxes[0].2,
        SandboxStatus::Suspended
    );
    let dials = harness.fleet.dials(host);
    harness.state.manager.retry_now(host).await.unwrap();
    assert_eq!(harness.fleet.dials(host), dials);
    gate.release.notify_one();
    let (status, body) = resumed.await.unwrap();
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    assert!(!matches!(
        harness.state.manager.state(host),
        Some(HostState::Suspended { .. })
    ));
    harness.await_state(host, HostState::is_connected).await;
}

/// How [`lifecycle_outcomes_before_and_after_the_reply_bound_in_each_direction`]
/// ends a Suspend or Resume it holds at Tensorlake's gate.
#[derive(Clone, Copy, Debug)]
enum HeldOutcome {
    /// Tensorlake refuses the call once released, well inside the bound.
    Refused,
    /// The call stays held until Tensorlake's own budget (60 seconds for
    /// Suspend, 120 for Resume) runs out, long after the host reply bound.
    LateFailure,
    /// The call succeeds once released after the host reply bound.
    LateSuccess,
}

/// The exact 504 text a host's Suspend (`resume` false) or Resume still
/// running at the host reply bound answers with, written out here so that a
/// change to the wording is a deliberate change to this test too.
fn still_changing_text(resume: bool) -> String {
    format!(
        "{} the host did not finish within 20 seconds; it carries on, and the host's state in \
         the hosts list and the session list will show the result",
        if resume { "resuming" } else { "suspending" }
    )
}

/// Neither a vendor refusal nor an expired lifecycle budget may strand a
/// connection hold, and since the GUI's ordered channel resets the window
/// when a command goes unanswered for 30 seconds, a change Tensorlake has not
/// settled by the host reply bound must answer then and still finish.
///
/// Spec, for each direction with Tensorlake's suspend or resume call held at
/// a gate (observed held, showing Suspending or Resuming, before any outcome):
///
/// - Refused: the route answers Tensorlake's reason with a 503.
/// - LateFailure: at `HOST_REPLY_BOUND` the route answers the exact
///   carries-on 504 ([`still_changing_text`]) while the change still holds the
///   host's provisioning lock; once Tensorlake's budget runs out, the change
///   gives the host back (it leaves Suspending or Resuming).
/// - LateSuccess: the same 504 at the bound with the lock still held; once
///   released, the change finishes with nobody waiting: Suspend leaves the
///   host Suspended with its completion time stored, Resume connects it again
///   with the stale suspension time it started with cleared.
///
/// After either failure no suspension time is stored and a running sandbox
/// obtains a fresh connection.
#[farhelm_testtrace::test(start_paused = true)]
async fn lifecycle_outcomes_before_and_after_the_reply_bound_in_each_direction() {
    let bound = crate::sessions::HOST_REPLY_BOUND;
    for resume in [false, true] {
        for outcome in [
            HeldOutcome::Refused,
            HeldOutcome::LateFailure,
            HeldOutcome::LateSuccess,
        ] {
            let verb = if resume { "resume" } else { "suspend" };
            let initial = if resume {
                SandboxStatus::Suspended
            } else {
                SandboxStatus::Running
            };
            let api =
                FakeApi::default().with_sandbox("sbx-1", "farhelm-host-k7q2-gpu-dev-m3x9", initial);
            let gate = Arc::new(Gate::default());
            {
                let mut state = api.0.lock().unwrap();
                if resume {
                    state.resume_gate = Some(gate.clone());
                } else {
                    state.suspend_gate = Some(gate.clone());
                }
                if !matches!(outcome, HeldOutcome::LateSuccess) {
                    state.failures.push((
                        verb,
                        TensorlakeError::Transport("injected lifecycle failure".into()),
                    ));
                }
            }
            let (harness, host) = sandbox_helm(&api, true).await;
            if resume {
                harness
                    .await_state(host, |state| matches!(state, HostState::Suspended { .. }))
                    .await;
            } else {
                harness.await_state(host, HostState::is_connected).await;
            }
            if resume && matches!(outcome, HeldOutcome::LateSuccess) {
                // A suspension time the late Resume must clear, so that its
                // absence afterwards shows the change ran after the reply.
                harness
                    .store
                    .set_environment_suspension(
                        host,
                        Some(EnvironmentSuspension {
                            at: 1,
                            cause: SuspendCause::User,
                        }),
                    )
                    .await
                    .unwrap();
            }
            let harness = Arc::new(harness);
            let request = tokio::spawn({
                let harness = harness.clone();
                async move { lifecycle_host_with_headers(&harness, host, verb).await }
            });
            tokio::time::timeout(Duration::from_secs(10), gate.entered.notified())
                .await
                .unwrap();
            assert!(matches!(
                harness.state.manager.state(host),
                Some(HostState::EnvironmentChanging { direction, .. })
                    if direction == if resume { LifecycleDirection::Resuming } else { LifecycleDirection::Suspending }
            ));
            assert_eq!(api.0.lock().unwrap().sandboxes[0].2, initial);
            if let HeldOutcome::Refused = outcome {
                gate.release.notify_one();
                let (status, _, body) = request.await.unwrap();
                assert_eq!(
                    status,
                    axum::http::StatusCode::SERVICE_UNAVAILABLE,
                    "{body}"
                );
                assert!(body.contains("injected lifecycle failure"), "{body}");
            } else {
                tokio::time::advance(bound).await;
                let (status, headers, body) = request.await.unwrap();
                // The launcher recognizes a pending Resume by its unmarked 504.
                for marker in farhelm_proto::ui_channel::HelmMarker::ALL {
                    assert!(
                        !headers.contains_key(marker.header().0),
                        "{verb}: {marker:?}"
                    );
                }
                assert_eq!(
                    (status, body.as_str()),
                    (
                        axum::http::StatusCode::GATEWAY_TIMEOUT,
                        still_changing_text(resume).as_str()
                    ),
                    "{outcome:?}"
                );
                assert!(
                    harness
                        .state
                        .manager
                        .try_host_provision_lock(host)
                        .is_none(),
                    "{verb} {outcome:?}: the change still runs after its reply"
                );
                if let HeldOutcome::LateSuccess = outcome {
                    gate.release.notify_one();
                    if resume {
                        harness.await_state(host, HostState::is_connected).await;
                    } else {
                        harness
                            .await_state(host, |state| matches!(state, HostState::Suspended { .. }))
                            .await;
                    }
                    let suspended_at = row(&harness.store, host).await.environment_suspension;
                    assert_eq!(suspended_at.is_some(), !resume, "{suspended_at:?}");
                    continue;
                }
                let budget = Duration::from_secs(if resume { 120 } else { 60 });
                tokio::time::advance(budget - bound).await;
                harness
                    .await_state(host, |state| {
                        !matches!(state, HostState::EnvironmentChanging { .. })
                    })
                    .await;
            }
            assert!(
                row(&harness.store, host)
                    .await
                    .environment_suspension
                    .is_none()
            );
            // A refused Resume leaves the sandbox suspended. Simulate it
            // running externally before asking the actor to prove recovery;
            // a leftover hold would still prevent this retry from dialing.
            api.0.lock().unwrap().sandboxes[0].2 = SandboxStatus::Running;
            harness.state.manager.retry_now(host).await.unwrap();
            harness.await_state(host, HostState::is_connected).await;
        }
    }
}

/// `host`'s `wake_outcome` as the hosts list serves it, read through the same
/// assembly `GET /api/hosts` and the UI channel's hosts collection use.
async fn wake_outcome_of(
    harness: &crate::rest_harness::Harness,
    host: HostId,
) -> Option<farhelm_proto::ui_channel::WakeOutcome> {
    crate::hosts::host_views(&harness.state)
        .await
        .unwrap()
        .into_iter()
        .find(|view| view.id == host)
        .expect("the host is listed")
        .wake_outcome
}

/// Wait until `host`'s entry in the hosts list carries an outcome tagged
/// `request`, re-reading after each fleet feed bump (the signal the UI
/// channel re-reads on), and return it.
async fn await_wake_outcome(
    harness: &crate::rest_harness::Harness,
    host: HostId,
    request: &str,
) -> farhelm_proto::ui_channel::WakeOutcome {
    // Subscribed before the first read, so a bump between the read and the
    // wait still wakes the wait.
    let mut events = harness.state.manager.events().subscribe();
    tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            if let Some(outcome) = wake_outcome_of(harness, host)
                .await
                .filter(|outcome| outcome.request == request)
            {
                return outcome;
            }
            events
                .changed()
                .await
                .expect("the fleet feed outlives the test");
        }
    })
    .await
    .unwrap_or_else(|_| {
        panic!(
            "no outcome tagged {request} reached host {host}'s entry; it shows {:?}",
            harness.state.manager.wake_outcome(host)
        )
    })
}

/// The point of tagging a Resume: past the 20-second reply bound the
/// launcher's only answer is the carries-on 504, and before the outcome was
/// recorded a failure after that reached only the helm's log, so the launcher
/// waited out its whole minute and then reported a generic failure.
///
/// Spec, with Tensorlake's resume call held at a gate past the bound and then
/// failing with its own words: the 504 arrives while nothing is recorded yet
/// (the Resume has not ended); once it fails, the host's entry carries the
/// tag with a failed outcome whose reason is the provider's failure as the
/// error reply would have worded it. A second tagged Resume, which succeeds,
/// replaces that outcome with a ready one under its own tag, in place by the
/// time its reply arrives.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_tagged_resume_publishes_its_late_failure_and_the_next_one_replaces_it() {
    let api = FakeApi::default().with_sandbox(
        "sbx-1",
        "farhelm-host-k7q2-gpu-dev-m3x9",
        SandboxStatus::Suspended,
    );
    let gate = Arc::new(Gate::default());
    {
        let mut state = api.0.lock().unwrap();
        state.resume_gate = Some(gate.clone());
        state.failures.push((
            "resume",
            TensorlakeError::Transport("injected late failure".into()),
        ));
    }
    let (harness, host) = sandbox_helm(&api, true).await;
    harness
        .await_state(host, |state| matches!(state, HostState::Suspended { .. }))
        .await;
    assert_eq!(wake_outcome_of(&harness, host).await, None, "premise");

    let harness = Arc::new(harness);
    let request = tokio::spawn({
        let harness = harness.clone();
        async move {
            lifecycle_host_with_body(
                &harness,
                host,
                "resume",
                Some(serde_json::json!({ "request": "wake-late" })),
            )
            .await
        }
    });
    tokio::time::timeout(Duration::from_secs(10), gate.entered.notified())
        .await
        .unwrap();
    assert!(matches!(
        harness.state.manager.state(host),
        Some(HostState::EnvironmentChanging {
            direction: LifecycleDirection::Resuming,
            ..
        })
    ));
    tokio::time::advance(crate::sessions::HOST_REPLY_BOUND).await;
    let (status, _, body) = request.await.unwrap();
    assert_eq!(
        (status, body.as_str()),
        (
            axum::http::StatusCode::GATEWAY_TIMEOUT,
            still_changing_text(true).as_str()
        )
    );
    assert_eq!(
        wake_outcome_of(&harness, host).await,
        None,
        "a Resume still running at its reply has no outcome yet"
    );

    gate.release.notify_one();
    let failed = await_wake_outcome(&harness, host, "wake-late").await;
    assert_eq!(
        failed.outcome,
        farhelm_proto::ui_channel::WakeResult::Failed {
            reason: format!(
                "Tensorlake could not resume this host: {}",
                TensorlakeError::Transport("injected late failure".into())
            ),
        }
    );

    // The failed call left the sandbox suspended; let the actor settle on
    // that before the second Resume, which now goes through at once.
    harness
        .await_state(host, |state| matches!(state, HostState::Suspended { .. }))
        .await;
    api.0.lock().unwrap().resume_gate = None;
    let (status, _, body) = lifecycle_host_with_body(
        &harness,
        host,
        "resume",
        Some(serde_json::json!({ "request": "wake-ready" })),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    assert_eq!(
        wake_outcome_of(&harness, host).await,
        Some(farhelm_proto::ui_channel::WakeOutcome {
            request: "wake-ready".into(),
            outcome: farhelm_proto::ui_channel::WakeResult::Ready,
        }),
        "the later tagged Resume replaced the earlier outcome"
    );
}

/// Only a sender that tagged its Resume reads an outcome, and only a terminal
/// one: the hosts panel and session controls send no tag, and the launcher
/// retries a busy refusal itself, so recording that refusal as a failure would
/// make a launcher reading the hosts list give up on a host it only had to
/// wait for.
///
/// Spec, on a connected sandbox whose Resume succeeds at once: a Resume with
/// no body and one with `{}` both succeed and leave no outcome; a tagged one
/// records a ready outcome; a tagged one refused because another operation
/// holds the host (with the busy marker) leaves that earlier outcome in place.
#[farhelm_testtrace::test]
async fn only_a_tagged_resume_that_is_not_refused_as_busy_is_recorded() {
    let api = FakeApi::default().with_sandbox(
        "sbx-1",
        "farhelm-host-k7q2-gpu-dev-m3x9",
        SandboxStatus::Running,
    );
    let (harness, host) = sandbox_helm(&api, true).await;
    harness.await_state(host, HostState::is_connected).await;
    assert_eq!(wake_outcome_of(&harness, host).await, None, "premise");

    for body in [None, Some(serde_json::json!({}))] {
        let (status, _, reply) =
            lifecycle_host_with_body(&harness, host, "resume", body.clone()).await;
        assert_eq!(status, axum::http::StatusCode::OK, "{body:?}: {reply}");
        assert_eq!(
            wake_outcome_of(&harness, host).await,
            None,
            "{body:?}: an untagged Resume records nothing"
        );
    }

    let first = farhelm_proto::ui_channel::WakeOutcome {
        request: "wake-first".into(),
        outcome: farhelm_proto::ui_channel::WakeResult::Ready,
    };
    let (status, _, reply) = lifecycle_host_with_body(
        &harness,
        host,
        "resume",
        Some(serde_json::json!({ "request": "wake-first" })),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{reply}");
    assert_eq!(wake_outcome_of(&harness, host).await, Some(first.clone()));

    let lock = harness.state.manager.try_host_provision_lock(host).unwrap();
    let (status, headers, reply) = lifecycle_host_with_body(
        &harness,
        host,
        "resume",
        Some(serde_json::json!({ "request": "wake-busy" })),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::CONFLICT, "{reply}");
    assert_eq!(
        headers
            .get(farhelm_proto::http::HOST_BUSY_HEADER)
            .map(|value| value.to_str().unwrap()),
        Some(farhelm_proto::http::HOST_BUSY_OPERATION),
        "premise: this is the busy refusal"
    );
    drop(lock);
    assert_eq!(
        wake_outcome_of(&harness, host).await,
        Some(first),
        "a busy refusal is not recorded and does not replace the earlier outcome"
    );
}

// ---------------------------------------------------------------------------
// Stop and suspend
// ---------------------------------------------------------------------------

/// How the supervisor [`stop_peer`] stands in for answers a session's Stop.
#[derive(Clone, Copy)]
enum StopAnswer {
    /// Never: the Stop stays unanswered for as long as the test runs.
    Never,
    /// Stopped, with every tab closed.
    Clean,
    /// Stopped, but with this cleanup notice: a tab it could not close.
    LeavesBehind(&'static str),
    /// The agent started working after the user saw an idle session.
    Working,
    /// The supervisor's own deadline expired before the helm's reply bound.
    TimedOut,
}

impl StopAnswer {
    /// Keep the supervisor's replies identical across both HTTP routes.
    fn reply(self, req_id: u64) -> Option<farhelm_proto::ControlMsg> {
        use farhelm_proto::ControlMsg;
        match self {
            StopAnswer::Never => None,
            StopAnswer::Clean => Some(ControlMsg::SessionStopped {
                agent_instance: None,
                req_id,
                notice: None,
            }),
            StopAnswer::LeavesBehind(notice) => Some(ControlMsg::SessionStopped {
                agent_instance: None,
                req_id,
                notice: Some(notice.to_string()),
            }),
            StopAnswer::Working => Some(ControlMsg::Error {
                req_id,
                kind: farhelm_proto::ErrorKind::Conflict,
                message: "the agent started working".into(),
                create_unaccepted: false,
                lasting_refusal: false,
            }),
            StopAnswer::TimedOut => Some(ControlMsg::Error {
                req_id,
                kind: farhelm_proto::ErrorKind::Timeout,
                message: "the supervisor could not finish stopping in time".into(),
                create_unaccepted: false,
                lasting_refusal: false,
            }),
        }
    }
}

/// A supervisor peer that answers the helm's first `StopSession` as `answer`
/// says and ignores everything else, reading on until the helm drops the
/// connection so that it never ends the connection itself. The receiver
/// yields the stopped session's id once the Stop has arrived.
fn stop_peer(
    answer: StopAnswer,
) -> (
    tokio::io::DuplexStream,
    tokio::sync::oneshot::Receiver<String>,
) {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (arrived, stop) = tokio::sync::oneshot::channel();
    tokio::spawn(async move {
        let (read, write) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(read);
        let mut writer = FrameWriter::new(write);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let mut arrived = Some(arrived);
        while let Ok(Some(frame)) = reader.read_frame().await {
            let Ok(ControlMsg::StopSession {
                req_id, session_id, ..
            }) = parse_control(&frame)
            else {
                continue;
            };
            let reply = answer.reply(req_id);
            if let Some(reply) = reply {
                writer.write_control(&reply).await.unwrap();
            }
            if let Some(arrived) = arrived.take() {
                let _ = arrived.send(session_id);
            }
        }
    });
    (client_side, stop)
}

/// Wait up to ten seconds for [`stop_peer`]'s Stop to arrive and check that
/// it named the fixture's session, so that a Stop that never arrives fails
/// here rather than parking the test until nextest's timeout.
async fn stop_arrived(stopped: tokio::sync::oneshot::Receiver<String>) {
    let session = tokio::time::timeout(Duration::from_secs(10), stopped)
        .await
        .expect("premise: the Stop reached the supervisor")
        .unwrap();
    assert_eq!(session, "sess-1");
}

/// A helm over `api` with the key saved and one session-owned sandbox host
/// (an environment created for its session), whose actor reads the
/// sandbox's status from `api` and whose supervisor is `peer`, listing one
/// session, `sess-1`, under an identity so that the session is cached and
/// routable. Returns once the host is connected with that listing.
async fn session_sandbox_helm(
    api: &FakeApi,
    peer: tokio::io::DuplexStream,
) -> (crate::rest_harness::Harness, HostId) {
    sandbox_with_sessions(api, peer, &[("sess-1", None)]).await
}

/// Install the complete listing before the request. A missing member is
/// an admission error, so a partial fixture would bypass the Stop loop.
async fn sandbox_with_sessions(
    api: &FakeApi,
    peer: tokio::io::DuplexStream,
    sessions: &[(&str, Option<&str>)],
) -> (crate::rest_harness::Harness, HostId) {
    let harness = crate::rest_harness::FleetBuilder::new()
        .await
        .tensorlake_api(Arc::new(api.clone()))
        .sandboxes(Arc::new(api.clone()))
        .start()
        .await;
    harness
        .store
        .save_tensorlake_config(SaveSettings {
            api_key: Some(KEY.into()),
            ..Default::default()
        })
        .await
        .ok()
        .unwrap();
    let host = harness
        .store
        .register_session_sandbox(crate::store::NewTensorlakeHost {
            destination: super::test_support::destination("farhelm-sess-k7q2-owned-abcd"),
            entry: crate::store::NewHostEntry::new(Some("Owned sandbox")).unwrap(),
            sandbox: "farhelm-sess-k7q2-owned-abcd".into(),
            recipe: "dev".into(),
            resources: farhelm_proto::tensorlake::recipes::RecipeSize {
                cpus: 1,
                memory_gb: 1,
                disk_gb: 10,
            },
        })
        .await
        .unwrap();
    harness
        .store
        .set_tensorlake_sandbox_id(
            host,
            "sbx-1",
            &crate::tensorlake::reach::fingerprint_of(KEY),
        )
        .await
        .unwrap();
    harness
        .store
        .admit_tensorlake_install(host, "/fixture/farhelm", "/fixture/state")
        .await
        .unwrap();
    harness.fleet.edit(host, |script| {
        *script = crate::rest_harness::HostScript {
            identity: Some("owned-install".into()),
            sessions: sessions
                .iter()
                .map(|&(id, agent)| {
                    let mut info = crate::rest_harness::session(id, 100);
                    info.agent_instance = agent.map(str::to_owned);
                    info
                })
                .collect(),
            peer: Some(peer),
            ..crate::rest_harness::HostScript::default()
        }
    });
    harness.manager.sync_registry().await.unwrap();
    harness
        .await_refreshed_as(host, "owned-install", sessions.len())
        .await;
    (harness, host)
}

/// Keep every stage marker so a refusal with the wrong recovery action
/// fails the test even if the expected marker is present too.
struct StopAndSuspendReply {
    status: axum::http::StatusCode,
    markers: Vec<farhelm_proto::ui_channel::HelmMarker>,
    body: String,
    waited: Duration,
}

/// Send Stop and suspend on its own task so the test can observe which half
/// reached its peer and measure the bound from the original send.
fn spawn_stop_and_suspend(
    harness: &crate::rest_harness::Harness,
    host: HostId,
) -> tokio::task::JoinHandle<StopAndSuspendReply> {
    let request = crate::tensorlake::tests::request(
        "POST",
        &harness.session_uri(host, "/api/sessions/sess-1/stop-and-suspend"),
        Some("{}".into()),
    );
    spawn_stop_request(harness, request)
}

/// Measure both routes from submission so a new deadline per Stop
/// cannot hide behind the time taken to reach the last supervisor call.
fn spawn_stop_request(
    harness: &crate::rest_harness::Harness,
    request: axum::http::Request<axum::body::Body>,
) -> tokio::task::JoinHandle<StopAndSuspendReply> {
    use tower::ServiceExt;
    let router = harness.router();
    let started = tokio::time::Instant::now();
    tokio::spawn(async move {
        let (parts, body) = router.oneshot(request).await.unwrap().into_parts();
        let bytes = axum::body::to_bytes(body, 1 << 16).await.unwrap();
        StopAndSuspendReply {
            status: parts.status,
            markers: farhelm_proto::ui_channel::HelmMarker::ALL
                .into_iter()
                .filter(|marker| {
                    let (name, value) = marker.header();
                    parts.headers.get(name).is_some_and(|sent| sent == value)
                })
                .collect(),
            body: String::from_utf8(bytes.to_vec()).unwrap(),
            waited: started.elapsed(),
        }
    })
}

/// The same text applies while Stop or Suspend is pending. It also applies
/// if the work finishes by the time the reply reaches the user.
const STOP_AND_SUSPEND_TIMEOUT_NOTICE: &str = "Stop and suspend did not finish within 20 seconds \
    and may or may not still be running. The environment suspends only if Stop finishes cleanly. \
    Check the session list for the result.";

/// Pin the helm deadline as the source of the notice. A 504 alone could have
/// come from the supervisor and would need to be shown as a failure.
async fn notice_at_the_bound(call: tokio::task::JoinHandle<StopAndSuspendReply>, expected: &str) {
    let bound = crate::sessions::HOST_REPLY_BOUND;
    let StopAndSuspendReply {
        status,
        markers,
        body,
        waited,
    } = crate::tensorlake::tests::reply_of(call).await;
    assert!(
        waited >= bound && waited < bound + Duration::from_secs(1),
        "the route answered after {waited:?}: {status} {body}"
    );
    assert_eq!(
        (status, body.as_str()),
        (axum::http::StatusCode::GATEWAY_TIMEOUT, expected)
    );
    assert_eq!(
        markers,
        [farhelm_proto::ui_channel::HelmMarker::StopAndSuspendReplyBound]
    );
}

/// Why: Stop and suspend is one command with one reply, so one bound must
/// cover its Stop and its Suspend together for the GUI's ordered channel,
/// and the user's suspension must still happen after the reply.
///
/// Spec: with the supervisor answering the Stop cleanly and Tensorlake's
/// suspend call held (both observed first), on a paused clock, the route
/// answers 504 at `HOST_REPLY_BOUND`, counted from the send, with
/// [`STOP_AND_SUSPEND_TIMEOUT_NOTICE`], while the Suspend still holds the host's
/// provisioning lock and the sandbox still runs. Released, the Suspend
/// finishes with nobody waiting: the host is Suspended with its completion
/// time and cause stored. A later manual Suspend preserves both.
#[farhelm_testtrace::test]
async fn stop_and_suspend_answers_at_the_reply_bound_and_suspends_after() {
    let api = FakeApi::default().with_sandbox(
        "sbx-1",
        "farhelm-sess-k7q2-owned-abcd",
        SandboxStatus::Running,
    );
    let gate = Arc::new(Gate::default());
    api.0.lock().unwrap().suspend_gate = Some(gate.clone());
    let (peer, stopped) = stop_peer(StopAnswer::Clean);
    let (harness, host) = session_sandbox_helm(&api, peer).await;

    tokio::time::pause();
    let call = spawn_stop_and_suspend(&harness, host);
    stop_arrived(stopped).await;
    tokio::time::timeout(Duration::from_secs(10), gate.entered.notified())
        .await
        .expect("premise: the Suspend reached Tensorlake and is held there");
    notice_at_the_bound(call, STOP_AND_SUSPEND_TIMEOUT_NOTICE).await;
    assert!(
        harness
            .state
            .manager
            .try_host_provision_lock(host)
            .is_none(),
        "the Suspend still runs after the reply"
    );
    assert_eq!(api.0.lock().unwrap().sandboxes[0].2, SandboxStatus::Running);

    gate.release.notify_one();
    tokio::time::resume();
    harness
        .await_state(host, |state| matches!(state, HostState::Suspended { .. }))
        .await;
    let saved = row(&harness.store, host)
        .await
        .environment_suspension
        .unwrap();
    assert_eq!(saved.cause, SuspendCause::StopAndSuspend);
    // Publication precedes lock release. Wait until the late operation is
    // done so a legitimate busy refusal cannot race the follow-up request.
    drop(
        tokio::time::timeout(
            Duration::from_secs(10),
            harness.manager.host_provision_lock(host),
        )
        .await
        .expect("late Stop and suspend still owns the provisioning lock"),
    );
    // Repeating Suspend from Hosts must not relabel a completed Stop and suspend.
    let (status, body) = lifecycle_host(&harness, host, "suspend").await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    assert_eq!(
        row(&harness.store, host).await.environment_suspension,
        Some(saved)
    );
}

/// Fail unless Tensorlake was never asked to suspend the sandbox. Its status
/// reads are not counted: the connection actor reads the status before every
/// dial, whatever the route does.
fn assert_no_suspend_asked(api: &FakeApi) {
    let calls = api.calls();
    assert!(
        !calls.iter().any(|call| call.starts_with("suspend ")),
        "{calls:?}"
    );
    assert_eq!(api.0.lock().unwrap().sandboxes[0].2, SandboxStatus::Running);
}

/// Why: the reply at the bound cannot tell which half is running, so what
/// keeps a partial outcome truthful is that the environment is never
/// suspended before its agent has stopped cleanly, bound or no bound.
///
/// Spec: with the supervisor never answering the Stop (observed arriving),
/// on a paused clock, the route answers 504 at `HOST_REPLY_BOUND` with
/// [`STOP_AND_SUSPEND_TIMEOUT_NOTICE`], with Tensorlake never asked to suspend
/// and the host still connected. When Stop cannot check for open
/// terminal tabs, the route answers within the bound with the 409 that says so and
/// that the environment was not suspended, again with no suspend asked.
#[farhelm_testtrace::test]
async fn stop_and_suspend_never_suspends_before_its_stop_finishes() {
    let api = FakeApi::default().with_sandbox(
        "sbx-1",
        "farhelm-sess-k7q2-owned-abcd",
        SandboxStatus::Running,
    );
    let (peer, stopped) = stop_peer(StopAnswer::Never);
    let (harness, host) = session_sandbox_helm(&api, peer).await;
    tokio::time::pause();
    let call = spawn_stop_and_suspend(&harness, host);
    stop_arrived(stopped).await;
    notice_at_the_bound(call, STOP_AND_SUSPEND_TIMEOUT_NOTICE).await;
    assert_no_suspend_asked(&api);
    assert!(
        harness
            .state
            .manager
            .state(host)
            .is_some_and(|state| state.is_connected()),
        "an unfinished Stop leaves the host as it was"
    );
    tokio::time::resume();
    drop(harness);

    let api = FakeApi::default().with_sandbox(
        "sbx-1",
        "farhelm-sess-k7q2-owned-abcd",
        SandboxStatus::Running,
    );
    let (peer, stopped) = stop_peer(StopAnswer::LeavesBehind(
        "The session stopped, but Farhelm couldn't read this host's folder of past launches to check for other open terminal tabs. Any unchecked tabs may still be running.",
    ));
    let (harness, host) = session_sandbox_helm(&api, peer).await;
    let call = spawn_stop_and_suspend(&harness, host);
    stop_arrived(stopped).await;
    let StopAndSuspendReply {
        status,
        body,
        waited,
        markers,
    } = crate::tensorlake::tests::reply_of(call).await;
    assert_eq!(
        markers,
        [farhelm_proto::ui_channel::HelmMarker::StopAndSuspendCleanupIncomplete]
    );
    assert!(waited < crate::sessions::HOST_REPLY_BOUND, "{waited:?}");
    assert_eq!(
        (status, body.as_str()),
        (
            axum::http::StatusCode::CONFLICT,
            "The session stopped. Cleanup was incomplete, so Farhelm skipped suspension: \
             The session stopped, but Farhelm couldn't read this host's folder of past launches to check for other open terminal tabs. Any unchecked tabs may still be running."
        )
    );
    assert_no_suspend_asked(&api);
}

/// A busy host and incomplete cleanup both answer 409. Only a clean Stop
/// followed by a busy Suspend carries both the failure and busy markers.
#[farhelm_testtrace::test]
async fn stop_and_suspend_keeps_the_busy_refusal_after_a_clean_stop() {
    use farhelm_proto::ui_channel::HelmMarker;
    let api = FakeApi::default().with_sandbox(
        "sbx-1",
        "farhelm-sess-k7q2-owned-abcd",
        SandboxStatus::Running,
    );
    let (peer, stopped) = stop_peer(StopAnswer::Clean);
    let (harness, host) = session_sandbox_helm(&api, peer).await;
    let _busy = harness.manager.try_host_provision_lock(host).unwrap();
    let call = spawn_stop_and_suspend(&harness, host);
    stop_arrived(stopped).await;
    let reply = crate::tensorlake::tests::reply_of(call).await;
    assert_eq!(reply.status, axum::http::StatusCode::CONFLICT);
    assert_eq!(
        reply.markers,
        [
            HelmMarker::HostBusy,
            HelmMarker::StopAndSuspendSuspendFailed
        ]
    );
    assert!(
        reply.body.contains("The session stopped."),
        "{}",
        reply.body
    );
    assert_no_suspend_asked(&api);
}

/// Once the provider has been asked to suspend, a transport failure must
/// retain its ordinary 503 and identify Suspend as the failed step. A busy
/// marker or the helm's deadline marker would suggest the wrong recovery.
#[farhelm_testtrace::test]
async fn stop_and_suspend_keeps_the_provider_failure_after_a_clean_stop() {
    use farhelm_proto::ui_channel::HelmMarker;
    let api = FakeApi::default()
        .with_sandbox(
            "sbx-1",
            "farhelm-sess-k7q2-owned-abcd",
            SandboxStatus::Running,
        )
        .failing(
            "suspend",
            TensorlakeError::Transport("injected failure".into()),
        );
    let (peer, stopped) = stop_peer(StopAnswer::Clean);
    let (harness, host) = session_sandbox_helm(&api, peer).await;
    let call = spawn_stop_and_suspend(&harness, host);
    stop_arrived(stopped).await;
    let reply = crate::tensorlake::tests::reply_of(call).await;
    assert!(api.calls().iter().any(|call| call.starts_with("suspend ")));
    assert_eq!(reply.status, axum::http::StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(reply.markers, [HelmMarker::StopAndSuspendSuspendFailed]);
    assert!(
        reply.body.starts_with("The session stopped."),
        "{}",
        reply.body
    );
}

/// A supervisor Stop timeout prevents the Suspend even though the HTTP
/// status matches the helm deadline. The desktop needs the failure without
/// a continuation marker so it can report that Stop failed.
#[farhelm_testtrace::test]
async fn stop_and_suspend_returns_supervisor_timeout_without_helm_marker() {
    let api = FakeApi::default().with_sandbox(
        "sbx-1",
        "farhelm-sess-k7q2-owned-abcd",
        SandboxStatus::Running,
    );
    let (peer, stopped) = stop_peer(StopAnswer::TimedOut);
    let (harness, host) = session_sandbox_helm(&api, peer).await;

    let call = spawn_stop_and_suspend(&harness, host);
    stop_arrived(stopped).await;
    let StopAndSuspendReply {
        status,
        markers,
        body,
        waited,
    } = crate::tensorlake::tests::reply_of(call).await;
    assert!(waited < crate::sessions::HOST_REPLY_BOUND, "{waited:?}");
    assert_eq!(status, axum::http::StatusCode::GATEWAY_TIMEOUT);
    assert_eq!(body, "the supervisor could not finish stopping in time");
    assert!(markers.is_empty(), "the supervisor's 504 is a failure");
    assert_no_suspend_asked(&api);
}

/// Exercise the host route through the same router, supervisor wire and
/// provider as the single-session route. Keep one unselected session on
/// the host so that "all selected" differs from "all on the host".
mod grouped {
    use super::*;
    use crate::rest_harness::{FakeSupervisor, Harness};
    use crate::tensorlake::tests::reply_of;
    use axum::http::StatusCode;
    use farhelm_proto::{
        ControlMsg, FailedRun, HostStopAndSuspendOutcome, HostStopAndSuspendRequest,
        HostStopSessionTarget, HostSuspendOutcome, SessionStopRequest,
    };

    /// Match the ID and name registered by `sandbox_with_sessions` so
    /// the actor can dial and a clean group needs a real Suspend call.
    fn running() -> FakeApi {
        FakeApi::default().with_sandbox(
            "sbx-1",
            "farhelm-sess-k7q2-owned-abcd",
            SandboxStatus::Running,
        )
    }

    /// Keep the supervisor end in the test. A Stop has no answer until the
    /// test supplies one, so the next Stop and Suspend can be observed separately.
    async fn fixture(api: &FakeApi) -> (Harness, HostId, FakeSupervisor) {
        let (client, peer) = tokio::io::duplex(64 * 1024);
        let ((harness, host), supervisor) = tokio::join!(
            sandbox_with_sessions(
                api,
                client,
                &[
                    ("a", None),
                    ("b", None),
                    ("c", Some("second")),
                    ("unmarked", None)
                ]
            ),
            FakeSupervisor::accept(peer),
        );
        (harness, host, supervisor)
    }

    /// Use different guards in non-list order. Reusing the first session's
    /// consent for its siblings would authorize stopping a different agent.
    /// The final target alone needs the work check so a dropped guard can't
    /// pass just because some other session needed the same check.
    fn targets(harness: &Harness, host: HostId) -> Vec<HostStopSessionTarget> {
        let mut sessions: Vec<_> = ["c", "a", "b"]
            .map(|id| HostStopSessionTarget {
                id: harness.session_ref(host, id),
                request: SessionStopRequest::default(),
            })
            .into();
        sessions[0].request.failed_run = Some(FailedRun::Id([7; 16]));
        sessions[0].request.expected_agent_instance = Some("second".into());
        sessions[1].request.refuse_if_agent_running = true;
        sessions[1].request.refuse_if_tabs_open = false;
        sessions[2].request.refuse_if_working = true;
        sessions
    }

    /// Return immediately so the test can answer Stops on the same runtime.
    fn post(
        harness: &Harness,
        host: HostId,
        sessions: &[HostStopSessionTarget],
    ) -> tokio::task::JoinHandle<StopAndSuspendReply> {
        let body = serde_json::to_string(&HostStopAndSuspendRequest {
            sessions: sessions.to_vec(),
        })
        .unwrap();
        spawn_stop_request(
            harness,
            crate::tensorlake::tests::request(
                "POST",
                &format!("/api/hosts/{host}/stop-and-suspend"),
                Some(body),
            ),
        )
    }

    /// Ignore connection housekeeping while observing the supervisor side
    /// of the route. The helm must strip only the entry prefix from the ID.
    async fn next_stop(peer: &mut FakeSupervisor) -> (u64, String, SessionStopRequest) {
        loop {
            if let ControlMsg::StopSession {
                req_id,
                session_id,
                expected_agent,
                refuse_if_agent_running,
                refuse_if_tabs_open,
                refuse_if_working,
                failed_run,
            } = peer.recv().await
            {
                let farhelm_proto::AgentTarget::Exact(expected_agent_instance) = expected_agent
                else {
                    panic!("grouped Stop lost its target");
                };
                return (
                    req_id,
                    session_id,
                    SessionStopRequest {
                        expected_agent_instance,
                        refuse_if_agent_running,
                        refuse_if_tabs_open,
                        refuse_if_working,
                        failed_run,
                    },
                );
            }
        }
    }

    /// Check consent at the supervisor, where a dropped guard could
    /// actually stop a new agent or close an unexpected tab.
    async fn expect_stop(
        harness: &Harness,
        host: HostId,
        peer: &mut FakeSupervisor,
        target: &HostStopSessionTarget,
    ) -> u64 {
        let (req_id, id, request) = tokio::time::timeout(Duration::from_secs(10), next_stop(peer))
            .await
            .unwrap_or_else(|_| {
                panic!("missing {target:?}, host {:?}", harness.manager.state(host))
            });
        assert_eq!(harness.session_ref(host, &id), target.id);
        assert_eq!(request, target.request);
        req_id
    }

    /// A bad final target must leave even the valid first target untouched.
    /// Observe the wire while awaiting refusal so a premature Stop fails here
    /// instead of hanging the request until the helm deadline.
    #[farhelm_testtrace::test]
    async fn grouped_stop_checks_every_target_before_stopping_any() {
        let api = running().with_sandbox(
            "sbx-2",
            "farhelm-host-k7q2-other-m3x9",
            SandboxStatus::Running,
        );
        let (harness, host, mut peer) = fixture(&api).await;
        let other = plant(
            &harness.store,
            "other",
            "farhelm-host-k7q2-other-m3x9",
            "dev",
            Some("sbx-2"),
        )
        .await;
        harness
            .store
            .admit_tensorlake_install(other, "/fixture/farhelm", "/fixture/state")
            .await
            .unwrap();
        harness.fleet.edit(other, |script| {
            script.identity = Some("other-install".into());
            script.sessions = vec![crate::rest_harness::session("a", 100)];
        });
        harness.manager.sync_registry().await.unwrap();
        harness.await_refreshed_as(other, "other-install", 1).await;

        let valid = targets(&harness, host);
        let mut invalid = valid.clone();
        invalid[2].request.refuse_if_agent_running = true;
        invalid[2].request.failed_run = Some(FailedRun::Unknown);
        let mut cases = vec![
            (vec![], StatusCode::BAD_REQUEST),
            (invalid, StatusCode::BAD_REQUEST),
        ];
        for (id, status) in [
            (valid[0].id.clone(), StatusCode::BAD_REQUEST),
            ("b".into(), StatusCode::BAD_REQUEST),
            (harness.session_ref(other, "a"), StatusCode::BAD_REQUEST),
            (harness.session_ref(host, "absent"), StatusCode::NOT_FOUND),
        ] {
            let mut sessions = valid.clone();
            sessions[2].id = id;
            cases.push((sessions, status));
        }
        for (sessions, expected) in cases {
            tokio::select! {
                reply = reply_of(post(&harness, host, &sessions)) => {
                    assert_eq!(reply.status, expected, "{sessions:?}: {}", reply.body);
                }
                stop = next_stop(&mut peer) => panic!("Stop before admission: {stop:?}"),
            }
        }

        // A standalone sandbox can suspend from Hosts, but a session
        // selection has no authority to freeze it.
        let standalone = HostStopSessionTarget {
            id: harness.session_ref(other, "a"),
            request: SessionStopRequest::default(),
        };
        let reply = reply_of(post(&harness, other, &[standalone])).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{}", reply.body);
        assert_no_suspend_asked(&api);

        let (down, suspended) = suspended_session_sandbox(&api).await;
        let mut selected = valid[0].clone();
        selected.id = down.session_ref(suspended, "selected");
        let reply = reply_of(post(&down, suspended, &[selected])).await;
        assert_eq!(reply.status, StatusCode::CONFLICT, "{}", reply.body);
        assert!(reply.body.contains("suspended"), "{}", reply.body);
    }

    /// Match each result to the exact request seen at the supervisor.
    /// A supervisor timeout here is a completed Stop failure, distinct from
    /// the helm timing out while awaiting the whole operation.
    async fn run(api: &FakeApi, answers: [StopAnswer; 3]) -> HostSuspendOutcome {
        let (harness, host, mut peer) = fixture(api).await;
        let sessions = targets(&harness, host);
        let call = post(&harness, host, &sessions);
        for (target, answer) in sessions.iter().zip(answers) {
            let req_id = expect_stop(&harness, host, &mut peer, target).await;
            assert_no_suspend_asked(api);
            peer.send(&answer.reply(req_id).unwrap()).await;
        }
        let reply = reply_of(call).await;
        assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
        assert!(reply.markers.is_empty());
        let outcome: HostStopAndSuspendOutcome = serde_json::from_str(&reply.body).unwrap();
        assert_eq!(outcome.sessions.len(), sessions.len());
        for ((result, target), answer) in outcome.sessions.iter().zip(sessions).zip(answers) {
            assert_eq!(result.id, target.id);
            use farhelm_proto::HostStopResult;
            match (answer, &result.result) {
                (
                    StopAnswer::Working,
                    HostStopResult::Failed {
                        error,
                        duplicate_identity: None,
                    },
                ) => {
                    assert!(target.request.refuse_if_working);
                    assert!(error.contains("the agent started working"), "{error}");
                }
                (
                    StopAnswer::TimedOut,
                    HostStopResult::Failed {
                        error,
                        duplicate_identity: None,
                    },
                ) => {
                    assert!(error.contains("could not finish stopping in time"));
                }
                (StopAnswer::LeavesBehind(text), HostStopResult::Stopped { notice }) => {
                    assert_eq!(notice.as_deref(), Some(text));
                }
                (StopAnswer::Clean, HostStopResult::Stopped { notice: None }) => {}
                _ => panic!("wrong Stop outcome for {target:?}: {result:?}"),
            }
        }
        outcome.suspend
    }

    /// A failed Stop determines the host result even when another session
    /// left a tab behind, regardless of which reply came first.
    /// All selected sessions get a Stop. If the last agent has since started
    /// working, its refusal alone must still prevent suspending the host.
    #[farhelm_testtrace::test]
    async fn grouped_stop_continues_after_failure_and_reports_each_result() {
        use StopAnswer::*;
        let notice = LeavesBehind("could not close tab");
        for (answers, expected) in [
            (
                [Clean, Clean, Working],
                HostSuspendOutcome::SkippedStopFailed,
            ),
            (
                [notice, Clean, Clean],
                HostSuspendOutcome::SkippedCleanupIncomplete,
            ),
            (
                [TimedOut, notice, Clean],
                HostSuspendOutcome::SkippedStopFailed,
            ),
            (
                [notice, TimedOut, Clean],
                HostSuspendOutcome::SkippedStopFailed,
            ),
            (
                [TimedOut, Clean, Clean],
                HostSuspendOutcome::SkippedStopFailed,
            ),
        ] {
            let api = running();
            assert_eq!(run(&api, answers).await, expected);
            assert_no_suspend_asked(&api);
        }
    }

    /// A seal reported after the supervisor stopped the final target
    /// leaves that Stop successful but prevents Suspend. The same group
    /// submitted after the seal must fail before sending even one Stop.
    #[farhelm_testtrace::test]
    async fn grouped_stop_distinguishes_a_late_seal_from_a_sealed_host() {
        let api = running();
        let (harness, host, mut peer) = fixture(&api).await;
        let sessions = targets(&harness, host);
        let call = post(&harness, host, &sessions);
        for target in &sessions {
            let id = expect_stop(&harness, host, &mut peer, target).await;
            peer.send(&StopAnswer::Clean.reply(id).unwrap()).await;
        }
        // The final reply is in the in-memory pipe. On this single-threaded
        // runtime the helm cannot process it until the test yields again.
        harness.manager.note_sealed(host);
        let reply = reply_of(call).await;
        assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
        let outcome: HostStopAndSuspendOutcome = serde_json::from_str(&reply.body).unwrap();
        assert_eq!(outcome.sessions.len(), sessions.len());
        assert!(outcome.sessions.iter().all(|session| matches!(
            session.result,
            farhelm_proto::HostStopResult::Stopped { notice: None }
        )));
        assert!(
            matches!(outcome.suspend, HostSuspendOutcome::Failed { error } if error.contains("being deleted"))
        );
        tokio::select! {
            reply = reply_of(post(&harness, host, &sessions)) => {
                assert_eq!(reply.status, StatusCode::CONFLICT, "{}", reply.body);
                assert!(reply.body.contains("Farhelm is deleting the Tensorlake sandbox"), "{}", reply.body);
            }
            stop = next_stop(&mut peer) => panic!("Stop after seal: {stop:?}"),
        }
        assert_no_suspend_asked(&api);
    }

    /// Suspend belongs to the host. Even a provider rejection gets one
    /// request and leaves all the clean Stop results intact.
    #[farhelm_testtrace::test]
    async fn grouped_stop_suspends_once_only_after_all_stops_are_clean() {
        for fails in [false, true] {
            let mut api = running();
            if fails {
                api = api.failing(
                    "suspend",
                    TensorlakeError::Transport("injected failure".into()),
                );
            }
            let outcome = run(&api, [StopAnswer::Clean; 3]).await;
            let calls: Vec<_> = api
                .calls()
                .into_iter()
                .filter(|s| s.starts_with("suspend "))
                .collect();
            assert_eq!(calls, ["suspend sbx-1"]);
            if fails {
                assert!(
                    matches!(outcome, HostSuspendOutcome::Failed { error } if error.contains("injected failure"))
                );
            } else {
                assert_eq!(outcome, HostSuspendOutcome::Suspended);
                assert_eq!(
                    api.0.lock().unwrap().sandboxes[0].2,
                    SandboxStatus::Suspended
                );
            }
        }
    }

    /// Spend part of the reply budget on the first Stop and hold the
    /// second past the original deadline. A fresh budget for each Stop
    /// would answer late. Both the outstanding Stop and the group must
    /// still inhibit idle suspension while the last operations run.
    #[farhelm_testtrace::test]
    async fn grouped_stop_has_one_reply_bound_and_keeps_working() {
        let api = running();
        let (harness, host, mut peer) = fixture(&api).await;
        tokio::time::pause();
        let sessions = targets(&harness, host);
        let call = post(&harness, host, &sessions);
        let first = expect_stop(&harness, host, &mut peer, &sessions[0]).await;
        tokio::time::advance(Duration::from_secs(5)).await;
        peer.send(&StopAnswer::Clean.reply(first).unwrap()).await;
        let second = expect_stop(&harness, host, &mut peer, &sessions[1]).await;
        tokio::select! {
            () = notice_at_the_bound(call,
                "Stop and suspend may still be running after 20 seconds. Farhelm suspends this sandbox or container \
                 only if every selected session on it stops cleanly. Check the session list for the result."
            ) => {}
            early = next_stop(&mut peer) => panic!("concurrent Stop: {early:?}"),
        }
        tokio::time::resume();
        assert_no_suspend_asked(&api);
        assert_eq!(
            harness.manager.activity().snapshot(host).in_flight,
            2,
            "the second Stop and its group outlive the reply"
        );
        peer.send(&StopAnswer::Clean.reply(second).unwrap()).await;
        let third = expect_stop(&harness, host, &mut peer, &sessions[2]).await;
        assert_no_suspend_asked(&api);
        peer.send(&StopAnswer::Clean.reply(third).unwrap()).await;
        harness
            .await_state(host, |s| matches!(s, HostState::Suspended { .. }))
            .await;
        assert_eq!(
            row(&harness.store, host)
                .await
                .environment_suspension
                .unwrap()
                .cause,
            SuspendCause::StopAndSuspend
        );
    }
}

/// Suspend and Delete must drop actual actor-owned tunnel leases before
/// reaching their vendor calls. Resume acquires a new lease from the edited
/// recipe. A stalled acquisition must be cancelled by a hold too: otherwise
/// it can start forwards after the lifecycle operation retired its connection.
/// The marked fake replaces listener execution only; REST admission, manager
/// parking, lease ownership and recipe loading are production paths.
#[farhelm_testtrace::test]
async fn lifecycle_holds_end_tunnels_and_resume_reads_the_recipe_again() {
    use crate::tensorlake::e2e::E2eTensorlake;
    use farhelm_proto::{
        TunnelState,
        tensorlake::recipes::{RecipeBase, RecipeSave, RecipeSize, Tunnel},
    };
    let api = FakeApi::default().with_sandbox(
        "sbx-1",
        "farhelm-host-k7q2-gpu-dev-m3x9",
        SandboxStatus::Running,
    );
    let (harness, host) = sandbox_helm(&api, true).await;
    harness.await_state(host, HostState::is_connected).await;
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("fake");
    std::fs::create_dir(&root).unwrap();
    std::fs::write(root.join("ENABLED"), "farhelm-e2e-tensorlake-v1\n").unwrap();
    let fake = Arc::new(E2eTensorlake::new(root, dir.path()).unwrap());
    let service = super::super::Tensorlake(Arc::new(super::super::Inner::new(
        harness.store.clone(),
        fake.clone(),
        fake.clone(),
        None,
        Some(fake),
        crate::provisioning::credential_delivery::CredentialDelivery::detached(
            harness.store.clone(),
        ),
        Arc::new(crate::tensorlake::prepared::UnavailablePreparer),
    )));
    let mut recipe = RecipeSave {
        label: None,
        size: Some(RecipeSize {
            cpus: 2,
            memory_gb: 4,
            disk_gb: 20,
        }),
        packages: vec![],
        base: RecipeBase::TensorlakeImage {
            image: "tensorlake/ubuntu-systemd".into(),
        },
        claude: None,
        codex: None,
        github_token_credential: None,
        tunnels: vec![Tunnel {
            sandbox_port: 8080,
            host: "127.0.0.1".into(),
            port: 8080,
        }],
    };
    harness
        .store
        .create_tensorlake_recipe("gpu-dev".into(), recipe.clone())
        .await
        .unwrap()
        .unwrap();
    api.0.lock().unwrap().tunnels = Some(service.clone());
    let before = harness.state.manager.status(host).unwrap().incarnation;
    harness.state.manager.retry_now(host).await.unwrap();
    harness.await_refreshed_after(host, before).await;
    // Connected publication follows lease acquisition, so a receiver exists
    // here. Up establishes the executing fake's readiness before teardown.
    let mut first = service.0.tunnels.subscribe(host).unwrap();
    tokio::time::timeout(
        Duration::from_secs(10),
        first.wait_for(|view| view.state == TunnelState::Up),
    )
    .await
    .unwrap()
    .unwrap();
    let suspend_gate = Arc::new(Gate::default());
    api.0.lock().unwrap().suspend_gate = Some(suspend_gate.clone());
    let harness = Arc::new(harness);
    let suspended = tokio::spawn({
        let harness = harness.clone();
        async move { lifecycle_host(&harness, host, "suspend").await }
    });
    tokio::time::timeout(Duration::from_secs(10), suspend_gate.entered.notified())
        .await
        .unwrap();
    assert_eq!(
        api.0.lock().unwrap().sandboxes[0].2,
        SandboxStatus::Running,
        "premise: Suspend has not mutated the vendor yet"
    );
    assert!(
        service.tunnel_view(host).is_none(),
        "lease must drop before Suspend reaches the API"
    );
    tokio::time::timeout(Duration::from_secs(10), first.changed())
        .await
        .unwrap()
        .expect_err("the old tunnel worker must end");
    recipe.tunnels[0].port = 9090;
    harness
        .store
        .update_tensorlake_recipe("gpu-dev".into(), recipe)
        .await
        .unwrap()
        .unwrap();
    suspend_gate.release.notify_one();
    let (status, body) = suspended.await.unwrap();
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    assert!(service.tunnel_view(host).is_none());
    let (status, body) = lifecycle_host(&harness, host, "resume").await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    harness.await_state(host, HostState::is_connected).await;
    let mut resumed = service.0.tunnels.subscribe(host).unwrap();
    tokio::time::timeout(
        Duration::from_secs(10),
        resumed.wait_for(|view| view.state == TunnelState::Up),
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(
        resumed.borrow().tunnels[0].port,
        9090,
        "Resume reads the current recipe"
    );

    // Hold while the next connected phase is still waiting for its recipe.
    // Releasing this gate afterwards must not resurrect the cancelled work.
    let connected_gate = Arc::new(Gate::default());
    api.0.lock().unwrap().connected_gate = Some(connected_gate.clone());
    harness.state.manager.retry_now(host).await.unwrap();
    tokio::time::timeout(Duration::from_secs(10), connected_gate.entered.notified())
        .await
        .unwrap();
    let suspended = tokio::spawn({
        let harness = harness.clone();
        async move { lifecycle_host(&harness, host, "suspend").await }
    });
    tokio::time::timeout(Duration::from_secs(10), suspend_gate.entered.notified())
        .await
        .expect("a hold must cancel resource acquisition before its API call");
    connected_gate.release.notify_one();
    api.0.lock().unwrap().connected_gate = None;
    assert!(service.tunnel_view(host).is_none());
    suspend_gate.release.notify_one();
    let (status, body) = suspended.await.unwrap();
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    let (status, body) = lifecycle_host(&harness, host, "resume").await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    harness.await_state(host, HostState::is_connected).await;
    let mut deleting = service.0.tunnels.subscribe(host).unwrap();
    tokio::time::timeout(
        Duration::from_secs(10),
        deleting.wait_for(|view| view.state == TunnelState::Up),
    )
    .await
    .unwrap()
    .unwrap();
    let terminate_gate = Arc::new(Gate::default());
    api.0.lock().unwrap().terminate_gate = Some(terminate_gate.clone());
    let deleted = tokio::spawn({
        let harness = harness.clone();
        async move { delete_host(&harness, host).await }
    });
    tokio::time::timeout(Duration::from_secs(10), terminate_gate.entered.notified())
        .await
        .unwrap();
    assert_eq!(
        api.0.lock().unwrap().sandboxes[0].2,
        SandboxStatus::Running,
        "premise: Delete has not terminated the vendor sandbox yet"
    );
    assert!(
        service.tunnel_view(host).is_none(),
        "lease must drop before Delete reaches the API"
    );
    terminate_gate.release.notify_one();
    let (status, body) = deleted.await.unwrap();
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    assert!(harness.state.manager.status(host).is_none());
}

/// Why: `DELETE /api/hosts/{id}` is the GUI's removal, and for a Tensorlake
/// host it must delete the sandbox before the host leaves the list, and keep
/// the host when it cannot (D6, goal criterion 5).
///
/// Spec: a removal Tensorlake refuses partway answers 503 with the reason
/// and leaves the host listed with its actor; removing again finishes the
/// job (terminate, sweep), answers 200 and the host is gone from the
/// registry and the fleet.
#[farhelm_testtrace::test]
async fn the_rest_removal_deletes_the_sandbox_before_forgetting_the_host() {
    let api = FakeApi::default()
        .with_sandbox(
            "sbx-1",
            "farhelm-host-k7q2-gpu-dev-m3x9",
            SandboxStatus::Running,
        )
        .with_snapshot("snap-a", "sbx-1")
        .failing(
            "list-snapshots",
            TensorlakeError::Status {
                status: 500,
                message: "try later".into(),
            },
        );
    let (harness, host) = helm_with_sandbox_host(&api).await;
    let (status, body) = delete_host(&harness, host).await;
    assert_eq!(
        status,
        axum::http::StatusCode::SERVICE_UNAVAILABLE,
        "{body}"
    );
    assert!(body.contains("try later"), "{body}");
    assert!(
        harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .iter()
            .any(|r| r.id == host)
    );
    assert!(
        harness.state.manager.status(host).is_some(),
        "the actor stays"
    );

    let (status, body) = delete_host(&harness, host).await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    assert!(
        harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .iter()
            .all(|r| r.id != host)
    );
    assert!(
        harness.state.manager.status(host).is_none(),
        "the actor stopped"
    );
    assert!(api.snapshot_ids().is_empty());
    assert!(api.calls().contains(&"terminate sbx-1".to_string()));
}

/// Why: closing a sandbox's shared connections only helps if the host's own
/// actor cannot open new ones while the removal waits on Tensorlake, and a
/// host being deleted must not take new work (review P2-2, design C §7.1).
///
/// Spec: while a removal's terminate call is pending, the host is listed as
/// not connected with no routable client, and neither a retry nor time
/// passing produces a dial; once terminate answers, the removal finishes and
/// the host is gone without having been dialed again.
#[farhelm_testtrace::test]
async fn no_dial_or_client_while_the_sandbox_is_being_terminated() {
    let api = FakeApi::default().with_sandbox(
        "sbx-1",
        "farhelm-host-k7q2-gpu-dev-m3x9",
        SandboxStatus::Running,
    );
    let gate = Arc::new(Gate::default());
    api.0.lock().unwrap().terminate_gate = Some(Arc::clone(&gate));
    let (harness, host) = helm_with_sandbox_host(&api).await;
    harness
        .state
        .manager
        .wait_for_state(host, |state| {
            matches!(state, crate::manager::HostState::Connected { .. })
        })
        .await
        .expect("premise: the host's actor connects first");
    let harness = Arc::new(harness);
    let removal = tokio::spawn({
        let harness = Arc::clone(&harness);
        async move { delete_host(&harness, host).await }
    });
    gate.entered.notified().await;
    let dials = harness.fleet.dials(host);
    let held = harness.state.manager.status(host).expect("still listed");
    assert!(held.client.is_none(), "no routable client mid-removal");
    assert!(!held.state.is_connected(), "{:?}", held.state);

    harness.state.manager.retry_now(host).await.unwrap();
    // sleep-ok: an observation window longer than the harness's retry ladder, in which no dial may happen
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    assert_eq!(
        harness.fleet.dials(host),
        dials,
        "no dial while terminating"
    );
    assert!(harness.state.manager.status(host).unwrap().client.is_none());

    gate.release.notify_one();
    let (status, body) = removal.await.unwrap();
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    assert!(harness.state.manager.status(host).is_none());
    assert_eq!(harness.fleet.dials(host), dials);
}

/// A Retry of a retired host must inherit removal's hold before starting a
/// replacement. Otherwise its still-running sandbox accepts a new connection
/// after removal has already closed the shared masters.
#[farhelm_testtrace::test]
async fn retry_preserves_a_retired_hosts_removal_hold() {
    removal_hold_survives_replacement(true, false).await;
}

/// Registry reconciliation can replace a dead actor after an unrelated host
/// edit. It must preserve the same exclusion as Retry throughout termination,
/// with no dial or routable client even though the sandbox is still Running.
#[farhelm_testtrace::test]
async fn registry_sync_preserves_a_retired_hosts_removal_hold() {
    removal_hold_survives_replacement(false, false).await;
}

/// Failed removal must release the replacement's hold, rather than only the
/// dead actor's: a Running sandbox must reconnect and become routable again
/// while its retained host row lets the user retry removal.
#[farhelm_testtrace::test]
async fn failed_removal_releases_the_replacement_actors_hold() {
    removal_hold_survives_replacement(true, true).await;
}

/// Exercise replacement through the real removal route with termination held
/// before it changes sandbox state. Retirement is observed before removal;
/// the dial count and routability distinguish a carried hold from a new actor
/// that merely has not connected yet. A refused termination leaves the sandbox
/// Running so reconnection after release is observable too.
async fn removal_hold_survives_replacement(retry: bool, fail_removal: bool) {
    let api = FakeApi::default().with_sandbox(
        "sbx-1",
        "farhelm-host-k7q2-gpu-dev-m3x9",
        SandboxStatus::Running,
    );
    if fail_removal {
        api.0.lock().unwrap().failures.push((
            "terminate",
            TensorlakeError::Status {
                status: 500,
                message: "try later".into(),
            },
        ));
    }
    let gate = Arc::new(Gate::default());
    api.0.lock().unwrap().terminate_gate = Some(Arc::clone(&gate));
    let (harness, host) = helm_with_sandbox_host(&api).await;
    harness
        .await_state(host, |state| state.is_connected())
        .await;
    harness
        .fleet
        .edit(host, |script| script.panic_on_dial = true);
    harness.fleet.kill_connection(host);
    harness
        .await_state(host, |state| state.phase() == "retired")
        .await;
    assert!(harness.state.manager.status(host).unwrap().client.is_none());
    harness
        .fleet
        .edit(host, |script| script.panic_on_dial = false);

    let harness = Arc::new(harness);
    let removal = tokio::spawn({
        let harness = Arc::clone(&harness);
        async move { delete_host(&harness, host).await }
    });
    tokio::time::timeout(std::time::Duration::from_secs(10), gate.entered.notified())
        .await
        .expect("removal reaches termination after holding the retired host");
    assert_eq!(
        api.0.lock().unwrap().sandboxes[0].2,
        SandboxStatus::Running,
        "premise: termination has not stopped the sandbox"
    );
    let dials = harness.fleet.dials(host);
    let held = harness.state.manager.status(host).unwrap().state;
    assert!(!held.is_connected());
    if retry {
        harness.state.manager.retry_now(host).await.unwrap();
    } else {
        harness.state.manager.sync_registry().await.unwrap();
    }
    // sleep-ok: let an erroneously unheld replacement dial over an interval longer than the harness's retry ladder
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    let status = harness
        .state
        .manager
        .status(host)
        .expect("held row stays listed");
    assert_eq!(
        harness.fleet.dials(host),
        dials,
        "replacement cannot dial during removal"
    );
    assert!(
        status.client.is_none(),
        "replacement cannot route during removal"
    );
    assert_eq!(
        status.state, held,
        "replacement preserves removal's presentation"
    );
    assert_eq!(api.0.lock().unwrap().sandboxes[0].2, SandboxStatus::Running);

    gate.release.notify_one();
    let (status, body) = tokio::time::timeout(std::time::Duration::from_secs(10), removal)
        .await
        .expect("removal completes after termination is released")
        .unwrap();
    if fail_removal {
        assert_eq!(
            status,
            axum::http::StatusCode::SERVICE_UNAVAILABLE,
            "{body}"
        );
        assert!(body.contains("try later"), "{body}");
        harness
            .await_state(host, |state| state.is_connected())
            .await;
        assert!(
            harness.state.manager.status(host).unwrap().client.is_some(),
            "the failed removal releases the current actor for routing"
        );
        assert_eq!(harness.fleet.dials(host), dials + 1);
        assert!(
            harness
                .store
                .list_hosts()
                .await
                .unwrap()
                .iter()
                .any(|row| row.id == host)
        );
    } else {
        assert_eq!(status, axum::http::StatusCode::OK, "{body}");
        assert!(harness.state.manager.status(host).is_none());
        assert_eq!(
            harness.fleet.dials(host),
            dials,
            "success stops the held replacement"
        );
    }
}
