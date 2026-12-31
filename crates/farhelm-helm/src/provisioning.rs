//! Discovery-first supervisor provisioning and its host-scoped REST state.
//!
//! Provisioning is a convergence operation, not an installer transaction.
//! For an existing machine, the confirmed [`plan::ProvisioningPlan`] describes the work:
//! the helm describes each frozen action once for confirmation and progress,
//! and the executor walks those same actions after confirmation. A failed
//! action leaves completed work in place so rerunning can resume from content
//! and hash comparisons.
//!
//! A Tensorlake add instead confirms a frozen recipe and sandbox creation.
//! There is no machine to inspect yet: its inner Farhelm plan is computed
//! during the run and spliced into progress without another confirmation.
//!
//! Transport is deliberately below that plan. Local setup executes and
//! copies directly; remote setup uses the user's `ssh` for everything,
//! payload uploads included, sharing the option-safe SSH prefix with the
//! steady-state connection manager.

mod agent_endpoints;
#[cfg(feature = "test-seams")]
pub use agent_endpoints::CLAUDE_TOKENLESS_AUTH_TOKEN;
/// The release asset inventory (plan §1) — the archive and binary names a
/// GitHub release publishes. Drives every Rust payload source directly
/// (this module's own docstring is the authoritative account of who reads
/// it, and how later non-Rust consumers stay aligned with it instead).
pub mod assets;
mod backend;
mod command_status;
pub(crate) mod credential_delivery;
/// A filesystem-controlled provisioning backend for unit tests, which debug
/// builds also select at startup for the GPUI app's end-to-end runs (see
/// `ProductionProvisioning::new`). Release builds do not contain it at all.
#[cfg(any(test, debug_assertions))]
mod e2e;
mod http;
mod installation;
mod macos;
mod payloads;
mod plan;
mod release_payloads;
mod service;
mod setup_sign_in;
mod snapshot_preparer;
// What a test's stand-in for `ssh` must do with the helm's pipes; every ssh
// launcher in these tests goes through it.
#[cfg(any(test, all(feature = "test-seams", target_os = "linux")))]
mod ssh_stand_in;
mod uninstall_refusal;

pub use backend::{LocalSupervisorDiscovery, discover_local_supervisor};
// Place commands and the Tensorlake snapshot builder share these bounds.
pub(crate) use backend::{
    CommandLauncher, CommandResult, ProvisioningBackend, SystemLauncher, capture_child,
    capture_child_with_marker, isolate_process_group,
};
// Container hosts turn lingering on with setup's own command and words, but
// only when the user asks (`environment::podman_probe`).
pub(crate) use backend::{
    ENABLE_LINGER_SCRIPT, linger_admin_command, linger_failure_reason, linger_log_stderr,
};
pub(crate) use http::{
    activate_pending_sign_in, is_pending_sign_in, probe_host, provision_host, provisioning_error,
    provisioning_runs, provisioning_state, take_over_discovered_host, uninstall_host, update_host,
};
pub(crate) use payloads::PayloadSelection;
pub(crate) use plan::ProvisioningTarget;
pub use release_payloads::{RELEASE_KEY_RING, verify_signed_metadata, verify_signed_sums};
#[cfg(test)]
// Keep private installer/backend construction in provisioning while provider
// tests reuse the same complete launch fixture without widening production APIs.
pub(crate) use service::session_launch_failure_tests;
pub(crate) use service::{AutomaticUpdates, ProductionProvisioning, ProvisioningService, RunTask};
pub(crate) use setup_sign_in::{cancel as cancel_ssh_sign_in, list as ssh_sign_in_completions};

#[cfg(test)]
mod tests {
    mod automatic_sign_in;
    mod macos_real_tests;
    mod new_address;

    /// These refusals pass straight through to a person who never saw the
    /// internal probe or plan. Each should tell them how to retry the action.
    #[farhelm_testtrace::test]
    fn stale_setup_requests_offer_a_retry_in_product_terms() {
        assert_eq!(
            ProvisioningRequestError::UnknownPlan.to_string(),
            "This request expired or was already used. Start the action again."
        );
        assert_eq!(
            ProvisioningRequestError::SshRouteChanged.to_string(),
            "The SSH connection settings changed. Try again."
        );
    }

    #[allow(unused_imports)]
    use super::*;

    use super::assets::*;
    use super::backend::*;
    #[allow(unused_imports)]
    use super::e2e::*;
    use super::http::*;
    use super::payloads::*;
    use super::plan::*;
    use super::real_runs::*;
    use super::stop_fixture::*;
    // The loopback release fixture lives with the download source it was
    // built for; this module borrows it for the one end-to-end test that
    // drives a real download through a real provisioning run.
    use super::release_payloads::test_support::{FixtureRelease, expected_member};
    #[allow(unused_imports)]
    use super::service::*;
    use crate::AppState;
    use crate::manager::{ConnectionManager, HostState};
    use crate::rest_harness::{FleetBuilder, Harness, HostScript};
    use crate::store::{
        DialedAs, HelmStore, HostId, HostKind, HostRow, HostStoreError, KnownManager,
    };
    use async_trait::async_trait;
    use axum::body::{Body, to_bytes};
    use axum::extract::{Path as AxPath, State};
    use axum::http::StatusCode;
    use axum::response::IntoResponse;
    use farhelm_proto::ControlMsg;
    use std::collections::{HashMap, VecDeque};
    use std::path::{Component, Path, PathBuf};
    use std::process::Stdio;
    use std::sync::Arc;
    use std::sync::Mutex;
    use std::time::Duration;
    #[cfg(target_os = "linux")]
    use tokio::io::AsyncReadExt;
    use tokio::io::AsyncWriteExt;
    use tower::ServiceExt;

    /// Ordinary setup consumes only its one-use id. A billed setup answer
    /// on that path would mean the client confirmed a different offer.
    fn ordinary_add(probe_id: String) -> AddRequest {
        AddRequest {
            probe_id,
            consent: None,
        }
    }

    /// A confirmation may only describe the run if progress preserves every
    /// frozen action's identity, wording and paths in the same order.
    fn assert_plan_progress_matches(plan: &ProvisioningPlan, steps: &PlanSteps) {
        assert_eq!(steps.steps.len(), plan.actions.len());
        let progress = ProvisioningView::for_plan(1, "test-run".to_string(), plan);
        assert_eq!(progress.steps.len(), steps.steps.len());
        for ((action, planned), running) in
            plan.actions.iter().zip(&steps.steps).zip(&progress.steps)
        {
            assert_eq!(planned.id, action.label());
            assert_eq!(running.step, planned.id);
            assert_eq!(running.name, planned.name);
            assert_eq!(running.paths, planned.paths);
            assert_eq!(running.explanation, planned.explanation);
        }
    }

    /// A payload source whose bytes are irrelevant to the fake executor.
    #[derive(Debug)]
    struct FixedPayloads(PathBuf);

    #[async_trait]
    impl PayloadSource for FixedPayloads {
        async fn path(&self, _arch: PayloadTarget) -> anyhow::Result<PathBuf> {
            Ok(self.0.clone())
        }
    }

    /// A payload source whose downloads a test can hold open, standing in for
    /// a release that takes minutes to arrive. Open until [`Self::hold`].
    #[derive(Debug)]
    pub(super) struct HeldPayloads {
        path: PathBuf,
        /// One permit per request, so a test can wait for several runs that
        /// download at once.
        requests: tokio::sync::Semaphore,
        held: tokio::sync::watch::Sender<bool>,
        /// What [`PayloadSource::installs_own_release`] answers.
        own_release: std::sync::atomic::AtomicBool,
        /// Whether a request fails once it is let through.
        broken: std::sync::atomic::AtomicBool,
    }

    impl HeldPayloads {
        pub(super) fn hold(&self) {
            self.held.send_replace(true);
        }

        pub(super) fn release(&self) {
            self.held.send_replace(false);
        }

        /// Wait until `runs` runs are inside their download. Call it after
        /// [`Self::hold`], or a request may already have gone through.
        pub(super) async fn downloading(&self, runs: u32) {
            tokio::time::timeout(Duration::from_secs(5), self.requests.acquire_many(runs))
                .await
                .expect("every confirmed run asks for its files")
                .unwrap()
                .forget();
        }
    }

    #[async_trait]
    impl PayloadSource for HeldPayloads {
        fn installs_own_release(&self) -> bool {
            self.own_release.load(std::sync::atomic::Ordering::SeqCst)
        }

        async fn path(&self, _target: PayloadTarget) -> anyhow::Result<PathBuf> {
            self.requests.add_permits(1);
            self.held.subscribe().wait_for(|held| !held).await?;
            anyhow::ensure!(
                !self.broken.load(std::sync::atomic::Ordering::SeqCst),
                "the download broke off"
            );
            Ok(self.path.clone())
        }
    }

    /// Answer each launch with the next scripted remote command, recording
    /// the program the backend asked for. The script stands in for what sshd
    /// would run, behind [`super::ssh_stand_in`], so an ssh launch gets a
    /// shared connection's pipe behavior and a local one runs as itself.
    /// `shared` records, per launch, whether the stand-in gave it a shared
    /// connection, so a test that depends on sharing can assert it.
    struct ScriptLauncher {
        startup: &'static str,
        scripts: Mutex<VecDeque<String>>,
        programs: Mutex<Vec<String>>,
        shared: Mutex<Vec<bool>>,
    }

    impl ScriptLauncher {
        fn new(scripts: impl IntoIterator<Item = String>) -> Arc<Self> {
            Self::with_startup("", scripts)
        }

        /// Run the startup file outside both wrappers. In particular, an
        /// early exit must leave neither a start marker nor a status record.
        fn with_startup(
            startup: &'static str,
            scripts: impl IntoIterator<Item = String>,
        ) -> Arc<Self> {
            Arc::new(Self {
                startup,
                scripts: Mutex::new(scripts.into_iter().collect()),
                programs: Mutex::new(Vec::new()),
                shared: Mutex::new(Vec::new()),
            })
        }
    }

    impl CommandLauncher for ScriptLauncher {
        fn spawn(
            &self,
            command: &mut tokio::process::Command,
        ) -> std::io::Result<tokio::process::Child> {
            self.programs.lock().unwrap().push(
                command
                    .as_std()
                    .get_program()
                    .to_string_lossy()
                    .into_owned(),
            );
            let script = self
                .scripts
                .lock()
                .unwrap()
                .pop_front()
                .expect("one scripted child per launch");
            self.shared
                .lock()
                .unwrap()
                .push(super::ssh_stand_in::shares_connection(command));
            let mut scripted = tokio::process::Command::new("sh");
            let script = super::ssh_stand_in::replacement_script(command, &script);
            if !self.startup.is_empty() {
                assert_eq!(command.as_std().get_program(), "ssh");
                assert!(
                    script.starts_with("printf ") && script.contains("farhelm-stdout-start-v1")
                );
            }
            scripted
                .arg("-c")
                .arg(format!("{}\n{script}", self.startup));
            super::ssh_stand_in::spawn_remote(command, scripted)
        }
    }

    /// Execute remote shell commands locally, except that the payload upload
    /// (the backend's own upload script over ssh) discards the real payload and publishes
    /// exact fixture bytes instead. This isolates digest and cleanup checks
    /// from SSH setup without replacing the backend's own shell command
    /// construction. Like every ssh launcher here, it runs the remote side
    /// behind [`super::ssh_stand_in`].
    struct ScriptedTransferLauncher {
        temporary: PathBuf,
        bytes: &'static str,
        exit_status: i32,
        /// Plant an ordinary save during upload, after any preliminary inspection.
        edit: Option<(PathBuf, &'static str)>,
    }

    impl CommandLauncher for ScriptedTransferLauncher {
        fn spawn(
            &self,
            command: &mut tokio::process::Command,
        ) -> std::io::Result<tokio::process::Child> {
            let mut child = tokio::process::Command::new("sh");
            let program = command.as_std().get_program().to_string_lossy();
            assert_eq!(program, "ssh");
            let remote = command
                .as_std()
                .get_args()
                .last()
                .unwrap()
                .to_string_lossy()
                .into_owned();
            let temporary = shell_path(&self.temporary)
                .map_err(|error| std::io::Error::other(error.rendered()))?;
            // Compare the payload after decoding both layers of shell quoting.
            let script = super::ssh_stand_in::provisioning_script(command);
            if script.strip_prefix(REMOTE_RUNTIME_PREFIX)
                == Some(upload_script(&self.temporary).unwrap().as_str())
            {
                if let Some((path, bytes)) = &self.edit {
                    std::fs::write(path, bytes)?;
                }
                let body = format!(
                    "cat >/dev/null; printf '%s' {} > {}; exit {}",
                    shell_words::quote(self.bytes),
                    temporary,
                    self.exit_status
                );
                child
                    .arg("-c")
                    .arg(super::ssh_stand_in::replacement_script(command, &body));
            } else {
                child.arg("-c").arg(remote);
            }
            super::ssh_stand_in::spawn_remote(command, child)
        }
    }

    /// Hold the upload's command open after consuming stdin, while exposing any
    /// additional launch. The gate models buffered-input drain without a second
    /// sshd fixture: the production upload and its progress still run under sh.
    /// Linux-only because that remote script relies on GNU stat.
    #[cfg(target_os = "linux")]
    struct GatedUploadLauncher {
        temporary: PathBuf,
        started: PathBuf,
        release: PathBuf,
        launches: Mutex<usize>,
    }

    #[cfg(target_os = "linux")]
    impl CommandLauncher for GatedUploadLauncher {
        fn spawn(
            &self,
            command: &mut tokio::process::Command,
        ) -> std::io::Result<tokio::process::Child> {
            assert_eq!(command.as_std().get_program(), "ssh");
            *self.launches.lock().unwrap() += 1;
            let remote = command
                .as_std()
                .get_args()
                .last()
                .unwrap()
                .to_string_lossy();
            let body = super::ssh_stand_in::provisioning_script(command);
            let upload = upload_script(&self.temporary).unwrap();
            let script = if body.strip_prefix(REMOTE_RUNTIME_PREFIX) == Some(upload.as_str()) {
                let script = format!(
                    "umask 022; ({upload}); result=$?; printf '%s' $$ > {started}.pending && mv {started}.pending {started} || exit 1; \
                     while [ ! -e {release} ]; do sleep 0.01; done; exit \"$result\"",
                    started = shell_path(&self.started).unwrap(),
                    release = shell_path(&self.release).unwrap(),
                );
                super::ssh_stand_in::replacement_script(command, &script)
            } else {
                remote.into_owned()
            };
            let mut child = tokio::process::Command::new("sh");
            child.args(["-c", &script]);
            super::ssh_stand_in::spawn_remote(command, child)
        }
    }

    fn frame_script(frame: farhelm_proto::Frame) -> String {
        let mut bytes = Vec::new();
        frame.encode(&mut bytes).expect("encode scripted frame");
        let octal = bytes
            .iter()
            .map(|byte| format!("\\{byte:03o}"))
            .collect::<String>();
        format!("printf '{octal}'")
    }

    fn test_system_backend(root: &Path) -> SystemBackend {
        SystemBackend {
            control_dir: root.to_path_buf(),
            linger: LingerBehavior::Simulated(Ok(())),
            launcher: Arc::new(SystemLauncher),
            runtime_units: false,
            one_shot: false,
            helm_store: None,
            fail_before_rename: false,
        }
    }

    /// Exercise the production install path with the same immutable payload
    /// snapshot the orchestration layer supplies during a real run.
    async fn install_test_payload(
        backend: &SystemBackend,
        target: &ProvisioningTarget,
        source: &Path,
        destination: &Path,
        temporary: &Path,
        mode: u32,
    ) -> Result<ActionOutcome, BackendFailure> {
        let prepared = stage_payload(source).await?;
        backend
            .install_path(target, &prepared, destination, temporary, mode)
            .await
    }

    /// Recorder for orchestration tests, including planted failure, linger,
    /// registration-order, and in-flight barriers.
    pub(super) struct FakeBackend {
        probe: Mutex<Option<Result<ProbeObservation, BackendFailure>>>,
        /// How many probes reached this backend: what proves a refusal
        /// came before anything dialed the host.
        probes: std::sync::atomic::AtomicUsize,
        reach: Mutex<ReachOutcome>,
        /// Keep the original failure so tests can exercise the same
        /// distinction between a failed login shell and a missing host.
        inspect_failure: Mutex<Option<BackendFailure>>,
        /// What the installed program answers about its version, `Err` for a
        /// connection that fails while asking.
        installed: Mutex<Result<Option<&'static str>, &'static str>>,
        /// A program that answers another version than `installed`.
        installed_at: Mutex<Option<(PathBuf, &'static str)>>,
        /// Every program that was asked for its version, in order.
        asked_programs: Mutex<Vec<PathBuf>>,
        pub(super) operations: Mutex<Vec<String>>,
        pub(super) fail: Mutex<Option<String>>,
        skip: Mutex<Option<String>>,
        linger: Mutex<Option<Result<(), String>>>,
        registration: Mutex<Option<(HelmStore, String)>>,
        pub(super) entered: tokio::sync::Notify,
        pub(super) release: tokio::sync::Notify,
        pub(super) block_first: std::sync::atomic::AtomicBool,
        /// Hand the test the real step's progress sender and hold the
        /// upload until `release`, so it can inspect intermediate reports.
        hold_upload: Mutex<Option<tokio::sync::oneshot::Sender<TransferProgress>>>,
        /// Hold one named credential step until its deadline, independently
        /// of a refusal at another step in the same pass.
        pub(super) stall: Mutex<Option<&'static str>>,
        /// Pause discovery after the service's initial registry read. Shares
        /// the fixture's notifications with the existing action gate.
        block_probe: std::sync::atomic::AtomicBool,
        pub(super) stateful: std::sync::atomic::AtomicBool,
        /// gh refuses to configure its Git helper while the host still accepts the token file. Separate from `fail`,
        /// which holds one operation's name, so a test can fail another step at the same time.
        pub(super) github_setup_fails: std::sync::atomic::AtomicBool,
        /// Installing or removing a file takes effect on the host and then fails, as when the connection drops before
        /// the reply. `fail` instead fails before anything changes.
        pub(super) replies_lost: std::sync::atomic::AtomicBool,
        /// Run once when the named operation is recorded: what that step
        /// "did" to the far side, for a test that needs the host to change
        /// at a specific point in the run (the new supervisor coming up at
        /// `restart-supervisor`, say) rather than before the run starts.
        pub(super) on_operation: Mutex<Option<OperationHook>>,
        /// The paths an UNINSTALL inspection finds on the host; `None`
        /// means every path asked about exists, which is a fully installed
        /// host and what most uninstall tests start from.
        present: Mutex<Option<Vec<PathBuf>>>,
        /// An answering supervisor every probe reports once the one-shot
        /// `probe` slot is spent: UNINSTALL probes at planning and again at
        /// confirmation, and both must see the same supervisor.
        repeat_probe: Mutex<Option<RepeatProbe>>,
        /// Canonical paths an UNINSTALL inspection reports for named paths
        /// (a symlink's target); any path not listed resolves to itself.
        canonical: Mutex<HashMap<PathBuf, PathBuf>>,
        /// Paths an UNINSTALL inspection reports as symlinks themselves,
        /// each with the target the host resolves it to, or `None` for a
        /// dangling link the host cannot resolve. Takes precedence over
        /// `canonical` for the paths it names.
        symlinks: Mutex<HashMap<PathBuf, Option<PathBuf>>>,
        /// The supervisor's default state directory the inspection reports.
        default_state_dir: Mutex<PathBuf>,
        /// The unit's `ActiveState`, as an inspection reports it; a running
        /// provisioned unit by default.
        unit_state: Mutex<String>,
        /// Where an inspection says systemd loaded the unit from, when not
        /// from the planned unit path (the first path asked about).
        unit_fragment: Mutex<Option<PathBuf>>,
        /// The state directory an inspection says the service's running
        /// supervisor uses, when a test decides it (`Some(None)` for one
        /// that cannot be read). By default the service runs the connected
        /// supervisor.
        running_state_dir: Mutex<Option<Option<PathBuf>>>,
        /// The host's mount points an inspection reports; none by default.
        mounts: Mutex<Vec<PathBuf>>,
        /// Run the production inspection script for filesystem fixtures while
        /// keeping connection discovery and mutators scripted. This carries
        /// the script's output into the real planning checks without building
        /// an already-normalized inspection in the test.
        uninstall_script: Mutex<Option<Arc<SystemBackend>>>,
        /// With a scripted resolver, every request records the exact access it would use. Without one, asking for a
        /// Tailscale peer panics, so any test of an ordinary SSH host also shows that nothing asks for one there.
        tailscale_peers: Mutex<Option<TailscalePeers>>,
    }

    struct TailscalePeers {
        available: VecDeque<crate::ssh::tailscale::TailscaleSshAccess>,
        requests: Vec<(&'static str, Option<crate::ssh::SshAccess>)>,
    }

    /// The supervisor `FakeBackend::repeat_probe` reports on every probe.
    #[derive(Clone)]
    struct RepeatProbe {
        identity: Option<String>,
        dial_farhelm: PathBuf,
        dial_state_dir: Option<PathBuf>,
    }

    /// An operation name and what to run when [`FakeBackend`] records it; see
    /// `FakeBackend::on_operation`.
    type OperationHook = (&'static str, Box<dyn FnOnce() + Send>);

    impl FakeBackend {
        /// Record the authority of an operation independently of its simulated result.
        fn record_peer(&self, operation: &'static str, target: &ProvisioningTarget) {
            if let Some(fixture) = self.tailscale_peers.lock().unwrap().as_mut() {
                fixture
                    .requests
                    .push((operation, target.prepared_access().cloned()));
            }
        }

        pub(super) fn absent(home: PathBuf) -> Arc<Self> {
            Arc::new(Self {
                probe: Mutex::new(Some(Ok(ProbeObservation::Absent))),
                probes: std::sync::atomic::AtomicUsize::new(0),
                reach: Mutex::new(ReachOutcome::Supported(Reach {
                    user_unit_dir: home.join(".config/systemd/user"),
                    home,
                    arch: PayloadTarget::LinuxX86_64,
                    distro_id: "ubuntu".to_string(),
                    launchd_domain: None,
                })),
                inspect_failure: Mutex::new(None),
                installed: Mutex::new(Ok(None)),
                installed_at: Mutex::new(None),
                asked_programs: Mutex::new(Vec::new()),
                operations: Mutex::new(Vec::new()),
                fail: Mutex::new(None),
                skip: Mutex::new(None),
                linger: Mutex::new(Some(Ok(()))),
                registration: Mutex::new(None),
                entered: tokio::sync::Notify::new(),
                release: tokio::sync::Notify::new(),
                block_first: std::sync::atomic::AtomicBool::new(false),
                hold_upload: Mutex::new(None),
                stall: Mutex::new(None),
                block_probe: std::sync::atomic::AtomicBool::new(false),
                stateful: std::sync::atomic::AtomicBool::new(false),
                github_setup_fails: std::sync::atomic::AtomicBool::new(false),
                replies_lost: std::sync::atomic::AtomicBool::new(false),
                on_operation: Mutex::new(None),
                present: Mutex::new(None),
                repeat_probe: Mutex::new(None),
                canonical: Mutex::new(HashMap::new()),
                symlinks: Mutex::new(HashMap::new()),
                default_state_dir: Mutex::new(PathBuf::from("/home/test/.local/state/farhelm")),
                unit_state: Mutex::new("active".to_string()),
                unit_fragment: Mutex::new(None),
                running_state_dir: Mutex::new(None),
                mounts: Mutex::new(Vec::new()),
                uninstall_script: Mutex::new(None),
                tailscale_peers: Mutex::new(None),
            })
        }

        fn supervisor(home: PathBuf) -> Arc<Self> {
            let backend = Self::absent(home.clone());
            *backend.probe.lock().unwrap() = Some(Ok(ProbeObservation::Supervisor {
                database_schema: None,
                build_version: "test-build".to_string(),
                host_identity: Some("test-identity".to_string()),
                dial_farhelm: home.join("farhelm"),
                dial_state_dir: Some(home.join("state")),
            }));
            backend
        }

        /// A probe answer shaped like a live-but-older supervisor: present,
        /// build known from the skew payload, identity unknowable. What the
        /// UPDATE flow must accept — see the skewed-supervisor tests.
        fn skewed(home: PathBuf) -> Arc<Self> {
            let backend = Self::absent(home.clone());
            *backend.probe.lock().unwrap() = Some(Ok(ProbeObservation::SkewedSupervisor {
                database_schema: None,
                peer_build: "0.1.1-old".to_string(),
                dial_farhelm: home.join("farhelm"),
                dial_state_dir: Some(home.join("state")),
            }));
            backend
        }

        fn failing_probe(home: PathBuf, message: &str) -> Arc<Self> {
            let backend = Self::absent(home);
            *backend.probe.lock().unwrap() =
                Some(Err(BackendFailure::new("the ssh probe failed", message)));
            backend
        }

        fn manual(home: PathBuf, reason: &str) -> Arc<Self> {
            let backend = Self::absent(home);
            *backend.reach.lock().unwrap() = ReachOutcome::Manual(reason.to_string());
            backend
        }

        /// What a file change that has already taken effect reports; see `replies_lost`.
        fn reply(&self) -> Result<(), BackendFailure> {
            if self.replies_lost.load(std::sync::atomic::Ordering::SeqCst) {
                return Err(BackendFailure::new("planted lost reply", ""));
            }
            Ok(())
        }

        fn record(&self, operation: &str) -> Result<ActionOutcome, BackendFailure> {
            self.operations.lock().unwrap().push(operation.to_string());
            let hook = {
                let mut slot = self.on_operation.lock().unwrap();
                if slot.as_ref().is_some_and(|(name, _)| *name == operation) {
                    slot.take()
                } else {
                    None
                }
            };
            if let Some((_, hook)) = hook {
                hook();
            }
            if self.fail.lock().unwrap().as_deref() == Some(operation) {
                return Err(BackendFailure::new(
                    format!("planted failure in {operation}"),
                    "\u{1b}[31mhost said no\nnext",
                ));
            }
            if self.skip.lock().unwrap().as_deref() == Some(operation) {
                return Ok(ActionOutcome::Skipped(format!(
                    "planted skip in {operation}"
                )));
            }
            Ok(ActionOutcome::Completed)
        }
    }

    #[async_trait]
    impl ProvisioningBackend for FakeBackend {
        /// Exercise the timeout remedy without making every other fixture
        /// bypass the real connection check.
        async fn injected_attach(
            &self,
            _target: &ProvisioningTarget,
        ) -> Result<Option<ActionOutcome>, BackendFailure> {
            if self.fail.lock().unwrap().as_deref() == Some("attach-supervisor") {
                return Err(BackendFailure::attach_timeout());
            }
            Ok(None)
        }

        async fn prepare_tailscale_access(
            &self,
            _state_dir: &Path,
            _destination: &str,
        ) -> anyhow::Result<crate::ssh::tailscale::TailscaleSshAccess> {
            let mut fixture = self.tailscale_peers.lock().unwrap();
            let fixture = fixture.as_mut().expect("a scripted Tailscale resolver");
            fixture.requests.push(("resolve", None));
            Ok(fixture
                .available
                .pop_front()
                .expect("a prepared fixture peer"))
        }

        async fn remove_temporary_copies(
            &self,
            _target: &ProvisioningTarget,
            directory: &Path,
            prefix: &str,
        ) -> Result<(), BackendFailure> {
            let event = if prefix.starts_with(".agent-credentials") {
                "sweep-agent-credentials-copies"
            } else {
                "sweep-github-token-copies"
            };
            self.record(event)?;
            if *self.stall.lock().unwrap() == Some(event) {
                std::future::pending::<()>().await;
            }
            // The fixture's own directory may not exist yet, as on a host
            // nothing was delivered to.
            if self.stateful.load(std::sync::atomic::Ordering::SeqCst)
                && let Ok(mut entries) = tokio::fs::read_dir(directory).await
            {
                while let Some(entry) = entries.next_entry().await.unwrap() {
                    if entry.file_name().to_str().unwrap().starts_with(prefix) {
                        tokio::fs::remove_file(entry.path()).await.unwrap();
                    }
                }
            }
            self.reply()
        }

        async fn remove_owned_file(
            &self,
            _target: &ProvisioningTarget,
            path: &Path,
        ) -> Result<(), BackendFailure> {
            let event = if path.ends_with("agent-credentials") {
                "remove-agent-credentials"
            } else {
                "remove-github-token"
            };
            self.record(event)?;
            if self.stateful.load(std::sync::atomic::Ordering::SeqCst) {
                match tokio::fs::remove_file(path).await {
                    Ok(()) => {}
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                    Err(_) => {
                        return Err(BackendFailure::new(
                            "fixture could not remove its credential file",
                            "",
                        ));
                    }
                }
            }
            self.reply()
        }

        async fn setup_github_git(
            &self,
            _target: &ProvisioningTarget,
        ) -> Result<(), BackendFailure> {
            self.record("configure-github-helper")?;
            if self
                .github_setup_fails
                .load(std::sync::atomic::Ordering::SeqCst)
            {
                return Err(BackendFailure::new("planted gh setup failure", ""));
            }
            Ok(())
        }
        async fn host_home(&self, _target: &ProvisioningTarget) -> Result<PathBuf, BackendFailure> {
            self.record("read-home")?;
            match &*self.reach.lock().unwrap() {
                ReachOutcome::Supported(reach) => Ok(reach.home.clone()),
                _ => Err(BackendFailure::new("fixture has no home", "")),
            }
        }

        /// Stateful credential fixtures read only their owned home; ordinary
        /// provisioning fixtures still model an absent agent configuration.
        async fn read_small_file(
            &self,
            _target: &ProvisioningTarget,
            path: &Path,
        ) -> Result<Option<Vec<u8>>, BackendFailure> {
            let event = if path.ends_with(".claude.json") {
                "read-claude-onboarding"
            } else {
                "read-agent-settings"
            };
            self.record(event)?;
            if *self.stall.lock().unwrap() == Some(event) {
                std::future::pending::<()>().await;
            }
            if !self.stateful.load(std::sync::atomic::Ordering::SeqCst) {
                return Ok(None);
            }
            match tokio::fs::read(path).await {
                Ok(bytes) => Ok(Some(bytes)),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(_) => Err(BackendFailure::new(
                    "fixture could not read agent settings",
                    "",
                )),
            }
        }
        async fn probe(&self, target: &ProbeTarget) -> Result<ProbeObservation, BackendFailure> {
            self.record_peer("probe", &target.transport);
            self.probes
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if self
                .block_probe
                .swap(false, std::sync::atomic::Ordering::SeqCst)
            {
                self.entered.notify_one();
                self.release.notified().await;
            }
            if let Some(once) = self.probe.lock().unwrap().take() {
                return once;
            }
            Ok(match self.repeat_probe.lock().unwrap().clone() {
                Some(repeat) => ProbeObservation::Supervisor {
                    database_schema: None,
                    build_version: "test-build".to_string(),
                    host_identity: repeat.identity,
                    dial_farhelm: repeat.dial_farhelm,
                    dial_state_dir: repeat.dial_state_dir,
                },
                None => ProbeObservation::Absent,
            })
        }

        async fn installed_version(
            &self,
            target: &ProbeTarget,
        ) -> Result<Option<String>, BackendFailure> {
            self.record_peer("installed-version", &target.transport);
            let program = &target.probe_farhelm;
            self.asked_programs.lock().unwrap().push(program.clone());
            if let Some((path, version)) = &*self.installed_at.lock().unwrap()
                && path == program
            {
                return Ok(Some(version.to_string()));
            }
            match *self.installed.lock().unwrap() {
                Ok(version) => Ok(version.map(str::to_string)),
                Err(reason) => Err(BackendFailure::new("planted version failure", reason)),
            }
        }

        async fn inspect(&self, target: &ProbeTarget) -> Result<ReachOutcome, BackendFailure> {
            self.record_peer("inspect", &target.transport);
            if let Some(failure) = self.inspect_failure.lock().unwrap().take() {
                return Err(failure);
            }
            Ok(self.reach.lock().unwrap().clone())
        }

        async fn ensure_directories(
            &self,
            target: &ProvisioningTarget,
            directories: &[DirectorySpec],
        ) -> Result<ActionOutcome, BackendFailure> {
            self.record_peer("create-directories", target);
            let registration = self.registration.lock().unwrap().take();
            if let Some((store, destination)) = registration {
                let registered = store
                    .list_hosts()
                    .await
                    .unwrap()
                    .iter()
                    .any(|row| row.destination.as_deref() == Some(destination.as_str()));
                assert!(
                    registered,
                    "the host row must exist before the first action"
                );
            }
            if self.stateful.load(std::sync::atomic::Ordering::SeqCst) {
                for directory in directories {
                    tokio::fs::create_dir_all(&directory.path)
                        .await
                        .map_err(|error| {
                            BackendFailure::new(
                                format!("creating stateful fixture {}", directory.path.display()),
                                error.to_string(),
                            )
                        })?;
                    set_mode(&directory.path, directory.mode).await?;
                }
            }
            let result = self.record("create-directories")?;
            if self
                .block_first
                .swap(false, std::sync::atomic::Ordering::SeqCst)
            {
                self.entered.notify_one();
                self.release.notified().await;
            }
            Ok(result)
        }

        async fn upload_path(
            &self,
            target: &ProvisioningTarget,
            _payload: &PreparedPayload,
            _destination: &Path,
            _temporary: &Path,
        ) -> Result<ActionOutcome, BackendFailure> {
            self.record_peer("upload-farhelm", target);
            self.record("upload-farhelm")
        }

        async fn upload_path_with_progress(
            &self,
            target: &ProvisioningTarget,
            payload: &PreparedPayload,
            destination: &Path,
            temporary: &Path,
            progress: TransferProgress,
        ) -> Result<ActionOutcome, BackendFailure> {
            let hold = self.hold_upload.lock().unwrap().take();
            if let Some(hold) = hold {
                hold.send(progress).unwrap();
                self.release.notified().await;
            }
            self.upload_path(target, payload, destination, temporary)
                .await
        }

        async fn install_path(
            &self,
            target: &ProvisioningTarget,
            payload: &PreparedPayload,
            destination: &Path,
            _temporary: &Path,
            _mode: u32,
        ) -> Result<ActionOutcome, BackendFailure> {
            self.record_peer("install-farhelm", target);
            if self.stateful.load(std::sync::atomic::Ordering::SeqCst) {
                tokio::fs::copy(payload.path(), destination)
                    .await
                    .map_err(|error| {
                        BackendFailure::new(
                            format!("installing stateful fixture {}", destination.display()),
                            error.to_string(),
                        )
                    })?;
            }
            self.record("install-farhelm")
        }

        async fn install_bytes_checked(
            &self,
            target: &ProvisioningTarget,
            content: &[u8],
            destination: &Path,
            _temporary: &Path,
            mode: u32,
            expected: Option<ExpectedSettings<'_>>,
        ) -> Result<ActionOutcome, BackendFailure> {
            self.record_peer("install-bytes", target);
            // A refused install must leave the fixture's previous bytes intact,
            // just as an unsuccessful atomic replacement does on the host.
            let event = if destination.ends_with("agent-credentials") {
                "wrote-agent-credentials"
            } else if destination.ends_with(".claude/settings.json") {
                "write-legacy-claude-settings"
            } else if destination.ends_with(".claude.json") {
                "write-claude-onboarding"
            } else {
                "write-unit"
            };
            let outcome = self.record(event)?;
            if *self.stall.lock().unwrap() == Some(event) {
                std::future::pending::<()>().await;
            }
            if self.stateful.load(std::sync::atomic::Ordering::SeqCst) {
                if let Some(expected) = expected {
                    if expected.regular_only
                        && tokio::fs::symlink_metadata(destination)
                            .await
                            .is_ok_and(|metadata| !metadata.is_file())
                    {
                        return Err(BackendFailure::new(super::backend::NOT_REGULAR, ""));
                    }
                    let current = match tokio::fs::read(destination).await {
                        Ok(bytes) => Some(bytes),
                        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
                        Err(error) => {
                            return Err(BackendFailure::new(
                                "reading fixture settings",
                                error.to_string(),
                            ));
                        }
                    };
                    if current.as_deref().map(hex_sha256).as_deref() != expected.hash {
                        return Err(BackendFailure::new(super::backend::DESTINATION_CHANGED, ""));
                    }
                }
                tokio::fs::write(destination, content)
                    .await
                    .map_err(|error| {
                        BackendFailure::new(
                            format!("writing stateful fixture {}", destination.display()),
                            error.to_string(),
                        )
                    })?;
                set_mode(destination, mode).await?;
            }
            self.reply()?;
            Ok(outcome)
        }

        async fn daemon_reload(
            &self,
            target: &ProvisioningTarget,
        ) -> Result<ActionOutcome, BackendFailure> {
            self.record_peer("daemon-reload", target);
            self.record("daemon-reload")
        }

        async fn enable_now(
            &self,
            target: &ProvisioningTarget,
            _unit: &str,
            _unit_path: &Path,
        ) -> Result<ActionOutcome, BackendFailure> {
            self.record_peer("enable-supervisor", target);
            self.record("enable-supervisor")
        }

        async fn enable_linger(
            &self,
            target: &ProvisioningTarget,
        ) -> Result<ActionOutcome, BackendFailure> {
            self.record_peer("enable-linger", target);
            self.record("enable-linger")?;
            match self.linger.lock().unwrap().take().unwrap_or(Ok(())) {
                Ok(()) => Ok(ActionOutcome::Completed),
                Err(message) => Ok(ActionOutcome::Degraded(linger_degraded_message(
                    &message, "dev",
                ))),
            }
        }

        async fn restart(
            &self,
            target: &ProvisioningTarget,
            _unit: &str,
        ) -> Result<ActionOutcome, BackendFailure> {
            self.record_peer("restart-supervisor", target);
            self.record("restart-supervisor")
        }

        async fn inspect_uninstall(
            &self,
            target: &ProvisioningTarget,
            unit: &str,
            launchd_domain: Option<&str>,
            paths: &[&Path],
            removed: &Path,
        ) -> Result<UninstallInspection, BackendFailure> {
            self.record_peer("inspect-uninstall", target);
            self.operations
                .lock()
                .unwrap()
                .push("inspect-uninstall".to_string());
            let script = self.uninstall_script.lock().unwrap().clone();
            if let Some(script) = script {
                return script
                    .inspect_uninstall(target, unit, launchd_domain, paths, removed)
                    .await;
            }
            let present = self.present.lock().unwrap().clone();
            let symlinks = self.symlinks.lock().unwrap().clone();
            let host_path = |path: &Path| {
                let link = symlinks.get(path);
                // A present hook in this fake has the expected shape.
                // The script fixture below exercises unexpected entries.
                let hook = farhelm_proto::AgentKind::ALL
                    .iter()
                    .filter_map(|kind| kind.persistent_hook_place())
                    .find(|place| path.ends_with(place.under_home));
                let exists = match &present {
                    Some(paths) => paths.iter().any(|p| p == path),
                    // A complete installation without any hooks.
                    None => hook.is_none(),
                };
                let mut host = HostPath {
                    path: path.to_path_buf(),
                    exists,
                    symlink: link.is_some(),
                    dir: exists && link.is_none() && hook.is_some_and(|place| place.is_folder),
                    canonical: match link {
                        Some(target) => target.clone(),
                        None => Some(
                            self.canonical
                                .lock()
                                .unwrap()
                                .get(path)
                                .cloned()
                                .unwrap_or_else(|| path.to_path_buf()),
                        ),
                    },
                    raw: None,
                    under_removed: false,
                };
                // The fake models no home alias, so nothing is respelled.
                host.raw = host.canonical.clone();
                // As the real script and the e2e fake answer: a path whose
                // resolution lies in the removed folder, that folder
                // included, is inside it by identity too.
                host.under_removed = host
                    .canonical
                    .as_ref()
                    .is_some_and(|canonical| canonical.starts_with(removed));
                host
            };
            let unit_active_state = self.unit_state.lock().unwrap().clone();
            let fragment = self.unit_fragment.lock().unwrap().clone();
            let connected = self
                .repeat_probe
                .lock()
                .unwrap()
                .as_ref()
                .and_then(|probe| probe.dial_state_dir.clone());
            let running = self.running_state_dir.lock().unwrap().clone();
            let running = running.unwrap_or_else(|| {
                Some(connected.unwrap_or_else(|| self.default_state_dir.lock().unwrap().clone()))
            });
            Ok(UninstallInspection {
                paths: paths.iter().map(|path| host_path(path)).collect(),
                default_state_dir: host_path(&self.default_state_dir.lock().unwrap().clone()),
                unit_active_state,
                // By default the unit loaded from the planned path.
                unit_fragment: match fragment {
                    Some(path) => Some(host_path(&path)),
                    None => paths.first().map(|path| host_path(path)),
                },
                running_state_dir: running.as_deref().map(host_path),
                mounts: self.mounts.lock().unwrap().clone(),
            })
        }

        async fn disable(
            &self,
            target: &ProvisioningTarget,
            _unit: &str,
        ) -> Result<ActionOutcome, BackendFailure> {
            self.record_peer("disable-supervisor", target);
            self.record("disable-supervisor")
        }

        async fn remove_unit(
            &self,
            target: &ProvisioningTarget,
            _destination: &Path,
        ) -> Result<ActionOutcome, BackendFailure> {
            self.record_peer("remove-unit", target);
            self.record("remove-unit")
        }

        async fn stop(
            &self,
            target: &ProvisioningTarget,
            _unit: &str,
            _farhelm_program: &Path,
            _state_dir: &Path,
        ) -> Result<ActionOutcome, BackendFailure> {
            self.record_peer("stop-supervisor", target);
            self.record("stop-supervisor")
        }

        async fn remove_directory(
            &self,
            target: &ProvisioningTarget,
            _path: &Path,
        ) -> Result<ActionOutcome, BackendFailure> {
            self.record_peer("remove-directory", target);
            self.record("remove-directory")
        }
    }

    /// The reserved local registry row, which every store mints on open.
    async fn local_row(harness: &Harness) -> HostId {
        harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.kind == HostKind::Local)
            .expect("the reserved local row always exists")
            .id
    }

    /// Build an isolated scripted helm whose local actor can reconnect after
    /// provisioning's attach step. No process, unit, or real user path is
    /// involved in these contract tests.
    async fn harness() -> Harness {
        let harness = FleetBuilder::new()
            .await
            .local(HostScript::default())
            .await
            .start()
            .await;
        let local = harness.store.list_hosts().await.unwrap()[0].id;
        harness.await_refreshed(local).await;
        harness
    }

    fn layout(root: &Path) -> PlanLayout {
        PlanLayout {
            local_state_dir: root.join("state"),
            override_lib_dir: Some(root.join("lib")),
            override_farhelm_path: None,
            override_state_dir: Some(root.join("state")),
            override_unit_dir: Some(root.join("units")),
            unit_name: format!("farhelm-provisioning-test-{}.service", uuid::Uuid::new_v4()),
        }
    }

    /// An unsupported executable path must refuse both add and update before
    /// there is an executable plan to confirm. The backend failure keeps the
    /// renderer's actionable explanation for the host-setup response.
    #[farhelm_testtrace::test]
    fn provisioning_plan_refuses_dollar_program_paths() {
        let root = tempfile::tempdir().unwrap();
        let mut layout = layout(root.path());
        let executable = root.path().join("dollar$install/farhelm");
        layout.override_farhelm_path = Some(executable.clone());
        let reach = Reach {
            home: root.path().join("home"),
            user_unit_dir: root.path().join("units"),
            arch: PayloadTarget::LinuxX86_64,
            distro_id: "ubuntu".to_string(),
            launchd_domain: None,
        };
        assert!(!root.path().join("lib").exists() && !root.path().join("units").exists());
        for operation in [ProvisioningOperation::Add, ProvisioningOperation::Update] {
            let error = layout
                .plan(operation, ProvisioningTarget::ssh("host"), &reach, "nonce")
                .expect_err("dollar paths cannot produce a plan");
            let failure = error
                .downcast_ref::<BackendFailure>()
                .expect("renderer refusal survives planning");
            let message = failure.rendered();
            assert!(message.contains(executable.to_str().unwrap()), "{message}");
            assert!(
                message.contains("contains '$'")
                    && message.contains("install farhelm at a path without '$'"),
                "{message}"
            );
            assert!(!root.path().join("lib").exists() && !root.path().join("units").exists());
        }
    }

    /// A stored executable value with no file name must fail planning rather
    /// than reach the old temporary-name expectation and panic the request.
    #[farhelm_testtrace::test]
    fn update_plan_refuses_componentless_remote_farhelm_values() {
        let root = tempfile::tempdir().unwrap();
        let reach = Reach {
            home: root.path().join("home"),
            user_unit_dir: root.path().join("units"),
            arch: PayloadTarget::LinuxX86_64,
            distro_id: "ubuntu".to_string(),
            launchd_domain: None,
        };

        for value in [".", "/", ".."] {
            let row = HostRow {
                id: 1,
                entry_uuid: "00000000-0000-4000-8000-000000000001".to_string(),
                kind: HostKind::Ssh,
                destination: Some("user@host".to_string()),
                tailscale: false,
                alias: None,
                remote_farhelm: Some(value.to_string()),
                remote_state_dir: None,
                host_identity: None,
                cache_truncated: false,
                sign_in_needed: false,
                known_manager: None,
                yolo_without_asking: false,
                commands_without_asking: false,
                own_sessions_without_asking: false,
                session_owned: false,
                links_without_asking: false,
                local_links_without_asking: false,
                icon: Default::default(),
                color: Default::default(),
                podman: None,
                environment_suspension: None,
                tensorlake: None,
            };
            let error = layout(root.path())
                .plan_for_row(&row, ProvisioningTarget::ssh("user@host"), &reach, "nonce")
                .expect_err("a componentless executable must be refused, not panic");
            // A configuration refusal (409), not a host failure (502).
            assert!(
                matches!(
                    error.downcast_ref::<http::ProvisioningRequestError>(),
                    Some(http::ProvisioningRequestError::Refused(_))
                ),
                "{error:#}"
            );
            assert!(format!("{error:#}").contains(value), "{error:#}");
        }
    }

    /// An update installs over the registered binary when it lives in a
    /// shared bin directory, and still ensures Farhelm's private directory.
    ///
    /// Why it matters: a registered binary can live in `~/.local/bin`, next
    /// to the user's own programs. The update targets that registered
    /// binary, ensures both its directory and Farhelm's private
    /// `~/.local/lib/farhelm`, and progress repeats the paths the plan asks
    /// the user to authorize.
    #[farhelm_testtrace::test]
    fn update_plan_installs_the_registered_binary_and_ensures_the_private_directory() {
        let root = tempfile::tempdir().unwrap();
        let home = root.path().join("home");
        let binary = home.join(".local/bin/farhelm");
        let reach = Reach {
            home: home.clone(),
            user_unit_dir: root.path().join("units"),
            arch: PayloadTarget::LinuxX86_64,
            distro_id: "ubuntu".to_string(),
            launchd_domain: None,
        };
        let row = HostRow {
            id: 1,
            entry_uuid: "00000000-0000-4000-8000-000000000001".to_string(),
            kind: HostKind::Ssh,
            destination: Some("user@host".to_string()),
            tailscale: false,
            alias: None,
            remote_farhelm: Some(binary.to_string_lossy().into_owned()),
            remote_state_dir: None,
            host_identity: None,
            cache_truncated: false,
            sign_in_needed: false,
            known_manager: None,
            yolo_without_asking: false,
            commands_without_asking: false,
            own_sessions_without_asking: false,
            session_owned: false,
            links_without_asking: false,
            local_links_without_asking: false,
            icon: Default::default(),
            color: Default::default(),
            podman: None,
            environment_suspension: None,
            tensorlake: None,
        };
        let plan = PlanLayout::production(root.path().join("state"))
            .plan_for_row(&row, ProvisioningTarget::ssh("user@host"), &reach, "nonce")
            .expect("an absolute registered binary plans an update");

        let private = home.join(".local/lib/farhelm");
        let installed = plan
            .actions
            .iter()
            .find_map(|action| match action {
                ProvisioningAction::InstallPayload { destination, .. } => Some(destination.clone()),
                _ => None,
            })
            .expect("the plan installs the payload");
        assert_eq!(installed, binary);
        assert!(
            plan.actions.iter().any(|action| matches!(
                action,
                ProvisioningAction::EnsureDirectories { directories }
                    if directories.iter().any(|dir| dir.path == private)
                        && directories.iter().any(|dir| Some(dir.path.as_path()) == binary.parent())
            )),
            "both the private directory and the binary's directory are ensured: {:?}",
            plan.actions
        );
        let steps = plan.steps();
        assert_eq!(steps.steps.len(), plan.actions.len());
        assert_eq!(
            steps.steps[0].paths.len(),
            4,
            "the shared binary directory is also named"
        );
        assert_eq!(steps.steps[0].paths[0].short, "~/.local/lib/farhelm");
        assert_eq!(steps.steps[0].paths[1].short, "~/.local/bin");
        assert_eq!(steps.steps[0].paths[2].short, "~/.local/state/farhelm");
        assert_eq!(
            steps.steps[0].paths[3].short,
            root.path().join("units").display().to_string(),
            "a path outside the host's home keeps its full spelling"
        );
        for (action, step) in plan.actions.iter().zip(&steps.steps) {
            if let ProvisioningAction::InstallPayload {
                destination,
                temporary,
                ..
            } = action
            {
                assert_eq!(step.paths.len(), 2, "the install names both touched paths");
                assert_eq!(step.paths[0].full, destination.display().to_string());
                assert_eq!(step.paths[1].full, temporary.display().to_string());
                assert_eq!(
                    step.paths[0].short,
                    format!("~/{}", destination.strip_prefix(&home).unwrap().display())
                );
                assert_eq!(
                    step.paths[1].short,
                    format!("~/{}", temporary.strip_prefix(&home).unwrap().display())
                );
            }
        }
        assert_plan_progress_matches(&plan, &steps);
    }

    /// An update click authorizes a plan without a second dialog, so its
    /// copyable text must still name every action and preserve the host's
    /// concrete paths if a client displays or records it.
    #[farhelm_testtrace::test]
    fn update_confirmation_names_every_run_step_exactly() {
        let root = tempfile::tempdir().unwrap();
        let reach = Reach {
            home: root.path().to_path_buf(),
            user_unit_dir: root.path().join("units"),
            arch: PayloadTarget::LinuxX86_64,
            distro_id: "ubuntu".to_string(),
            launchd_domain: None,
        };
        let plan = layout(root.path())
            .plan(
                ProvisioningOperation::Update,
                ProvisioningTarget::ssh("user@updating"),
                &reach,
                "nonce",
            )
            .unwrap();
        let ProvisioningAction::UploadPayload {
            temporary: upload, ..
        } = &plan.actions[1]
        else {
            panic!("the remote update stages its binary first")
        };
        let ProvisioningAction::WriteUnit {
            unit,
            temporary: unit_temp,
            ..
        } = &plan.actions[3]
        else {
            panic!("the update writes its user unit")
        };
        let unit_path = root.path().join("units").join(unit);
        assert_eq!(
            plan.confirmation(),
            format!(
                concat!(
                    "Farhelm will set up user@updating (ubuntu, x86_64):\n",
                    "- Create directories\n",
                    "  {}\n",
                    "  {}\n",
                    "  {}\n",
                    "  Existing shared directories keep their permissions.\n",
                    "- Upload the farhelm binary\n",
                    "  {}\n",
                    "- Install the farhelm binary\n",
                    "  {}\n",
                    "  {}\n",
                    "- Write the systemd user unit\n",
                    "  {}\n",
                    "  {}\n",
                    "  Unit: {}\n",
                    "- Reload systemd user units\n",
                    "- Enable and start the supervisor\n",
                    "  {}\n",
                    "  The supervisor runs persistently under the systemd user manager\n",
                    "- Enable lingering, to start at boot\n",
                    "  The supervisor starts at boot if lingering succeeds. If lingering is refused, the supervisor starts at login instead, and sessions may end when this account's last login closes.\n",
                    "- Restart the supervisor\n",
                    "- Connect to the supervisor\n",
                ),
                root.path().join("lib").display(),
                root.path().join("state").display(),
                root.path().join("units").display(),
                upload.display(),
                root.path().join("lib/farhelm").display(),
                upload.display(),
                unit_path.display(),
                unit_temp.display(),
                unit,
                unit_path.display(),
            )
        );
        let steps = plan.steps();
        assert_plan_progress_matches(&plan, &steps);
        assert_eq!(steps.steps.last().unwrap().id, "attach-supervisor");
        assert!(steps.kept.is_none());
    }

    /// The ssh probe finds a farhelm installed by the install script in
    /// `~/.local/bin` even when that directory is not on the probe's PATH.
    ///
    /// Why it matters: a non-interactive ssh command does not read the login
    /// profile that usually adds `~/.local/bin` to PATH, so a host running
    /// Farhelm from the standard installer probed as having no supervisor,
    /// and the helm offered to install a second copy over it. The script is
    /// run under a local `sh` with a controlled HOME and PATH, the same shape
    /// the remote side sees. The environment invocation also keeps its
    /// stdin deadline when the script resolves a binary off PATH.
    #[cfg(unix)]
    #[farhelm_testtrace::test]
    fn the_probe_script_finds_an_install_script_binary_off_path() {
        let home = tempfile::tempdir().unwrap();
        let bin = home.path().join(".local/bin");
        std::fs::create_dir_all(&bin).unwrap();
        let farhelm = bin.join("farhelm");
        std::fs::write(&farhelm, "#!/bin/sh\nprintf 'ARGS:%s\\n' \"$*\"\n").unwrap();
        std::fs::set_permissions(
            &farhelm,
            std::os::unix::fs::PermissionsExt::from_mode(0o755),
        )
        .unwrap();

        // An empty PATH directory the fixture owns: a system directory could
        // hold a real farhelm that `command -v` would (correctly) prefer.
        // The script needs nothing from PATH; the shell is named absolutely
        // and everything it runs is a builtin.
        let empty_path = home.path().join("empty-path");
        std::fs::create_dir(&empty_path).unwrap();
        for (route, expected) in [
            (
                crate::access::RemoteRoute::Ssh {
                    destination: "ordinary.example".into(),
                    access: crate::ssh::SshAccessKind::UserConfig,
                },
                "ARGS:internal stdio",
            ),
            (
                crate::tensorlake::ssh::route("sandbox"),
                "ARGS:internal stdio --stdin-idle-limit-secs 120",
            ),
        ] {
            let output = std::process::Command::new("/bin/sh")
                .arg("-c")
                .arg(SystemBackend::probe_script("farhelm", None, &route))
                .env_clear()
                .env("HOME", home.path())
                .env("PATH", &empty_path)
                .output()
                .expect("run the probe script under sh");
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(output.status.success(), "{stderr}");
            assert!(
                stderr.contains(&format!("{REMOTE_RESOLVED_PREFIX}{}", farhelm.display())),
                "the probe must resolve the install-script binary: {stderr}"
            );
            assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), expected);
        }
    }

    /// A bare executable name is valid for SSH steady state, but an update
    /// must not install a guessed absolute copy that the remote PATH ignores.
    #[farhelm_testtrace::test]
    fn update_plan_refuses_relative_remote_farhelm_with_actionable_context() {
        let root = tempfile::tempdir().unwrap();
        let row = HostRow {
            id: 1,
            entry_uuid: "00000000-0000-4000-8000-000000000001".to_string(),
            kind: HostKind::Ssh,
            destination: Some("user@host".to_string()),
            tailscale: false,
            alias: None,
            remote_farhelm: Some("farhelm".to_string()),
            remote_state_dir: None,
            host_identity: None,
            cache_truncated: false,
            sign_in_needed: false,
            known_manager: None,
            yolo_without_asking: false,
            commands_without_asking: false,
            own_sessions_without_asking: false,
            session_owned: false,
            links_without_asking: false,
            local_links_without_asking: false,
            icon: Default::default(),
            color: Default::default(),
            podman: None,
            environment_suspension: None,
            tensorlake: None,
        };
        let reach = Reach {
            home: root.path().join("home"),
            user_unit_dir: root.path().join("units"),
            arch: PayloadTarget::LinuxX86_64,
            distro_id: "ubuntu".to_string(),
            launchd_domain: None,
        };
        let error = layout(root.path())
            .plan_for_row(&row, ProvisioningTarget::ssh("user@host"), &reach, "nonce")
            .expect_err("a PATH-resolved executable cannot be updated in place");
        assert!(
            matches!(
                error.downcast_ref::<http::ProvisioningRequestError>(),
                Some(http::ProvisioningRequestError::Refused(_))
            ),
            "a registration the user must fix is a 409 refusal, not a 502: {error:#}"
        );
        let rendered = format!("{error:#}");
        assert!(rendered.contains("absolute remote_farhelm"), "{rendered}");
        assert!(rendered.contains("\"farhelm\""), "{rendered}");
        assert!(rendered.contains("remote PATH"), "{rendered}");
    }

    pub(super) fn service(
        harness: &Harness,
        backend: Arc<FakeBackend>,
        root: &Path,
    ) -> Arc<ProvisioningService> {
        let payload = root.join("payload");
        std::fs::write(&payload, b"farhelm test payload").expect("write fixed payload fixture");
        service_with_payloads(harness, backend, root, Arc::new(FixedPayloads(payload)))
    }

    /// [`service`], with downloads the test can hold open.
    pub(super) fn service_with_held_payloads(
        harness: &Harness,
        backend: Arc<FakeBackend>,
        root: &Path,
    ) -> (Arc<ProvisioningService>, Arc<HeldPayloads>) {
        let payloads = held_payloads(root);
        let service = service_with_payloads(harness, backend, root, payloads.clone());
        (service, payloads)
    }

    /// The payload source of [`service_with_held_payloads`], for a test that
    /// builds its service with another layout.
    fn held_payloads(root: &Path) -> Arc<HeldPayloads> {
        let path = root.join("payload");
        std::fs::write(&path, b"farhelm test payload").expect("write held payload fixture");
        Arc::new(HeldPayloads {
            path,
            requests: tokio::sync::Semaphore::new(0),
            held: tokio::sync::watch::Sender::new(false),
            own_release: std::sync::atomic::AtomicBool::new(false),
            broken: std::sync::atomic::AtomicBool::new(false),
        })
    }

    /// Drive a real payload source through planning and execution with a
    /// scripted host transport. Payload selection stays independent of how
    /// the test carries out actions on the host.
    fn service_with_payloads(
        harness: &Harness,
        backend: Arc<FakeBackend>,
        root: &Path,
        payloads: Arc<dyn PayloadSource>,
    ) -> Arc<ProvisioningService> {
        ProvisioningService::injected(
            harness.store.clone(),
            Arc::clone(&harness.manager),
            backend,
            payloads,
            layout(root),
            PathBuf::from("/test/farhelm"),
        )
    }

    /// Wait for a real admitted run to finish, including background admission.
    /// The empty view is Completed with no run ID; that idle state must not
    /// satisfy a caller whose listener has not yet started its Update.
    async fn wait_finished(service: &ProvisioningService, host: HostId) -> ProvisioningView {
        try_wait_finished(service, host)
            .await
            .expect("provisioning run did not finish")
    }

    /// [`wait_finished`] that returns `None` at its bound instead of
    /// panicking, so a caller whose competing failure modes all look like
    /// "never finished" can report the state that tells them apart.
    async fn try_wait_finished(
        service: &ProvisioningService,
        host: HostId,
    ) -> Option<ProvisioningView> {
        tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                let view = service.view(host).await.unwrap();
                if view.run_id.is_some()
                    && matches!(view.status, RunStatus::Completed | RunStatus::Failed)
                {
                    return view;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .ok()
    }

    /// Staged archives require a manual Update even with a saved opt-in and
    /// both kinds of eligible host. A direct automatic admission must leave
    /// a valid plan usable by the same service's manual confirmation.
    #[farhelm_testtrace::test]
    async fn staged_payloads_require_manual_updates() {
        let (builder, older) = FleetBuilder::new()
            .await
            .ssh(
                "older.example",
                HostScript {
                    build: "1.0.0".into(),
                    identity: Some("test-identity".into()),
                    ..HostScript::default()
                },
            )
            .await;
        let (builder, skewed) = builder
            .ssh(
                "skewed.example",
                HostScript {
                    protocol: farhelm_proto::PROTOCOL_VERSION - 1,
                    build: "1.0.0".into(),
                    ..HostScript::default()
                },
            )
            .await;
        // Without this the skewed host would be left alone for another reason.
        record_manager(builder.store(), skewed, KnownManager::ThisFarhelm).await;
        let harness = builder.start().await;
        harness.state._automatic_updates.stop();
        harness.await_refreshed_as(older, "test-identity", 0).await;
        harness
            .await_state(older, |state| {
                matches!(state, HostState::Connected { build_version, .. } if build_version == "1.0.0")
            })
            .await;
        harness
            .await_state(skewed, |state| {
                matches!(state, HostState::VersionSkew { peer_protocol, our_protocol, peer_build, .. }
                    if peer_protocol < our_protocol && peer_build == "1.0.0")
            })
            .await;
        harness
            .store
            .update_preferences(crate::store::PreferencePatch {
                auto_update_remote_hosts: Some(Some(true)),
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(
            harness
                .store
                .preferences()
                .await
                .unwrap()
                .auto_update_remote_hosts,
            Some(true)
        );

        let root = tempfile::tempdir().unwrap();
        let staged = tempfile::tempdir().unwrap();
        let archive = farhelm_archive_for(PayloadTarget::LinuxX86_64);
        let bytes = b"staged farhelm payload";
        write_release_archive(
            staged.path(),
            archive.package,
            archive.target,
            archive.member,
            bytes,
        );
        let payloads = Arc::new(DirectoryPayloads::new(
            staged.path().to_path_buf(),
            root.path().join(DIRECTORY_PAYLOAD_CACHE),
        ));
        let backend = FakeBackend::supervisor(root.path().to_path_buf());
        backend
            .stateful
            .store(true, std::sync::atomic::Ordering::SeqCst);
        *backend.repeat_probe.lock().unwrap() = Some(RepeatProbe {
            identity: Some("test-identity".into()),
            dial_farhelm: root.path().join("farhelm"),
            dial_state_dir: Some(root.path().join("state")),
        });
        let service = service_with_payloads(&harness, backend.clone(), root.path(), payloads);
        *service.helm_build_override.lock().unwrap() = Some("2.0.0".into());

        let mut attempted = HashMap::new();
        service
            .scan_automatic_updates(&mut attempted)
            .await
            .unwrap();
        assert!(attempted.is_empty());
        assert_eq!(backend.probes.load(std::sync::atomic::Ordering::SeqCst), 0);
        {
            let memory = service.memory.lock().await;
            assert!(memory.plans.is_empty() && memory.runs.is_empty());
        }

        let plan = service.plan_update(older).await.unwrap();
        let host = harness.manager.status(older).expect("connected earlier");
        let declined = service
            .start_automatic_update(
                older,
                host.entry_uuid,
                host.incarnation,
                ProvisionRequest {
                    probe_id: plan.probe_id.clone(),
                },
                AutomaticAdmission::Scan,
            )
            .await
            .unwrap();
        assert!(declined.is_none());
        assert!(service.memory.lock().await.runs.is_empty());
        assert_eq!(backend.probes.load(std::sync::atomic::Ordering::SeqCst), 1);
        assert!(backend.operations.lock().unwrap().is_empty());

        service
            .start_update(
                older,
                ProvisionRequest {
                    probe_id: plan.probe_id,
                },
            )
            .await
            .unwrap();
        let finished = wait_finished(&service, older).await;
        assert_eq!(
            finished.status,
            RunStatus::Completed,
            "{:?}",
            finished.message
        );
        assert_eq!(std::fs::read(plan.plan.farhelm_path).unwrap(), bytes);
    }

    /// Automatic Update logs the same failure that manual Update shows.
    /// Only the app gets the host's text, even with another error around it.
    #[farhelm_testtrace::test]
    async fn startup_output_reaches_manual_update_but_not_automatic_update_logs() {
        let events = crate::test_capture::current();
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh(
                "update.example",
                HostScript {
                    build: "1.0.0".into(),
                    ..Default::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness.state._automatic_updates.stop();
        harness
            .await_state(host, |state| matches!(state, HostState::Connected { .. }))
            .await;
        let root = tempfile::tempdir().unwrap();
        let mut backend = test_system_backend(root.path());
        let launcher = ScriptLauncher::with_startup(
            "printf 'private-greeting\\n'; exit 255",
            ["exit 0".into(), "exit 0".into()],
        );
        backend.launcher = launcher.clone();
        let service = ProvisioningService::injected(
            harness.store.clone(),
            Arc::clone(&harness.manager),
            Arc::new(backend),
            held_payloads(root.path()),
            layout(root.path()),
            PathBuf::from("/test/farhelm"),
        );
        *service.helm_build_override.lock().unwrap() = Some("2.0.0".into());
        let mut attempted = HashMap::new();
        service
            .scan_automatic_updates(&mut attempted)
            .await
            .unwrap();
        assert!(attempted.contains_key(&host));
        assert_eq!(*launcher.programs.lock().unwrap(), ["ssh"]);
        assert!(service.memory.lock().await.runs.is_empty());
        assert!(events.snapshot().unwrap().events().iter().all(|event| {
            event
                .fields
                .values()
                .chain(event.span_fields.values())
                .all(|value| !value.contains("private-greeting"))
        }));

        let error = service.plan_update_for_ui(host).await.unwrap_err();
        assert!(
            error
                .to_string()
                .contains(&crate::ssh::startup_banner::StartupBannerError::Ended.to_string()),
            "{error:#}"
        );
        assert!(!format!("{error:#}").contains("private-greeting"));
        let response = provisioning_error(error.context("checking the host"));
        let message =
            String::from_utf8(to_bytes(response.into_body(), 8192).await.unwrap().to_vec())
                .unwrap();
        assert!(message.starts_with("checking the host: "), "{message}");
        assert!(message.contains("private-greeting\\n"), "{message}");
    }

    /// A refused automatic plan consumes this incarnation's attempt, but an
    /// off preference or an already busy host consumes neither the probe nor
    /// its future opportunity. Toggle cycling is not permission to retry.
    #[farhelm_testtrace::test]
    async fn automatic_updates_skip_off_and_busy_then_remember_refusals() {
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh(
                "update.example",
                HostScript {
                    build: "1.0.0".into(),
                    ..Default::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness.state._automatic_updates.stop();
        harness
            .await_state(host, |state| matches!(state, HostState::Connected { .. }))
            .await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::failing_probe(root.path().into(), "planted refusal");
        let service = service(&harness, backend.clone(), root.path());
        *service.helm_build_override.lock().unwrap() = Some("2.0.0".into());
        let mut attempted = HashMap::new();
        harness
            .store
            .update_preferences(crate::store::PreferencePatch {
                auto_update_remote_hosts: Some(Some(false)),
                ..Default::default()
            })
            .await
            .unwrap();
        service
            .scan_automatic_updates(&mut attempted)
            .await
            .unwrap();
        assert!(attempted.is_empty());
        assert!(
            backend.probe.lock().unwrap().is_some(),
            "off must not inspect a remote"
        );
        harness
            .store
            .update_preferences(crate::store::PreferencePatch {
                auto_update_remote_hosts: Some(None),
                ..Default::default()
            })
            .await
            .unwrap();
        service.memory.lock().await.busy.insert(host);
        service
            .scan_automatic_updates(&mut attempted)
            .await
            .unwrap();
        assert!(attempted.is_empty());
        assert!(
            backend.probe.lock().unwrap().is_some(),
            "busy is a skip, not a failed attempt"
        );
        service.memory.lock().await.busy.remove(&host);
        let incarnation = harness.manager.status(host).unwrap().incarnation;
        service
            .scan_automatic_updates(&mut attempted)
            .await
            .unwrap();
        assert!(matches!(
            attempted.get(&host),
            Some(super::service::AttemptState::Attempted(seen)) if *seen == incarnation
        ));
        assert!(
            backend.probe.lock().unwrap().is_none(),
            "eligible remote reached ordinary planning"
        );
        assert!(
            service.memory.lock().await.runs.is_empty(),
            "a planning refusal starts no run"
        );
        *backend.probe.lock().unwrap() = Some(Err(BackendFailure::new(
            "second probe",
            "must remain untouched",
        )));
        for enabled in [true, false, true] {
            harness
                .store
                .update_preferences(crate::store::PreferencePatch {
                    auto_update_remote_hosts: Some(Some(enabled)),
                    ..Default::default()
                })
                .await
                .unwrap();
            service
                .scan_automatic_updates(&mut attempted)
                .await
                .unwrap();
            assert!(
                backend.probe.lock().unwrap().is_some(),
                "same connection never retries a refusal"
            );
        }
        harness.fleet.kill_connection(host);
        tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                harness
                    .await_state(host, |state| matches!(state, HostState::Connected { .. }))
                    .await;
                if harness.manager.status(host).unwrap().incarnation != incarnation {
                    break;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("fixture must reconnect with a fresh incarnation");
        service
            .scan_automatic_updates(&mut attempted)
            .await
            .unwrap();
        assert!(
            backend.probe.lock().unwrap().is_none(),
            "a fresh connection admits another attempt"
        );
    }

    /// Wait for the listener's completed-scan boundary, not a scheduling delay.
    /// The count advances only after the real scan finishes, before its next
    /// revision wait; a later event cannot be mistaken for startup work.
    async fn wait_for_automatic_scan(scans: &mut tokio::sync::watch::Receiver<u64>, minimum: u64) {
        let _completed = tokio::time::timeout(
            Duration::from_secs(5),
            scans.wait_for(|count| *count >= minimum),
        )
        .await
        .expect("automatic listener must finish the named scan")
        .expect("automatic listener must remain alive");
    }

    /// Channel closure witnesses destruction of the real listener future. A
    /// stop request alone is cooperative and does not establish that boundary.
    async fn wait_for_automatic_listener_end(scans: &mut tokio::sync::watch::Receiver<u64>) {
        tokio::time::timeout(Duration::from_secs(5), async {
            while scans.changed().await.is_ok() {}
        })
        .await
        .expect("the automatic listener future must be destroyed");
    }

    /// A host taken by manual work after planning gets another opportunity
    /// on the same connection once the incumbent releases its claim.
    #[farhelm_testtrace::test]
    async fn automatic_update_losing_the_busy_claim_leaves_the_host_eligible() {
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh(
                "update.example",
                HostScript {
                    build: "1.0.0".into(),
                    ..Default::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness.state._automatic_updates.stop();
        harness
            .await_state(host, |state| matches!(state, HostState::Connected { .. }))
            .await;
        let incarnation = harness.manager.status(host).unwrap().incarnation;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::skewed(root.path().into());
        let service = service(&harness, backend.clone(), root.path());
        *service.helm_build_override.lock().unwrap() = Some("2.0.0".into());
        let gate = Arc::new(TestBoundaryGate {
            reached: tokio::sync::Notify::new(),
            release: tokio::sync::Notify::new(),
        });
        *service.automatic_admission_gate.lock().unwrap() = Some((Arc::clone(&gate), None));
        let mut attempted = HashMap::new();
        let scan = service.scan_automatic_updates(&mut attempted);
        let take_host = async {
            gate.reached.notified().await;
            let mut memory = service.memory.lock().await;
            assert!(memory.runs.is_empty(), "the automatic plan is still held");
            assert!(memory.busy.insert(host), "manual work can claim the host");
            gate.release.notify_one();
        };
        let (result, ()) = tokio::time::timeout(Duration::from_secs(5), async {
            tokio::join!(scan, take_host)
        })
        .await
        .expect("the plan must reach and lose admission");
        result.unwrap();
        assert!(!attempted.contains_key(&host));
        {
            let mut memory = service.memory.lock().await;
            assert!(memory.runs.is_empty(), "the busy host refused the run");
            assert!(memory.busy.remove(&host));
        }
        assert_eq!(
            harness.manager.status(host).unwrap().incarnation,
            incarnation
        );
        // Consume a distinct planning refusal so retry is observable without
        // leaving an accepted run using the fixture after the test ends.
        *backend.probe.lock().unwrap() = Some(Err(BackendFailure::new("retry probe", "")));
        service
            .scan_automatic_updates(&mut attempted)
            .await
            .unwrap();
        assert!(backend.probe.lock().unwrap().is_none());
        assert!(service.memory.lock().await.runs.is_empty());
        assert!(matches!(
            attempted.get(&host),
            Some(super::service::AttemptState::Attempted(seen)) if *seen == incarnation
        ));
    }

    /// Stop and drop must both destroy a suspended, unaccepted admission. The
    /// one-shot sender lives only in that held future; its destruction before
    /// releasing the hold proves cancellation, rather than a quiet observation
    /// window in which a detached admission could still resume later.
    #[farhelm_testtrace::test]
    async fn stopping_or_dropping_automatic_listener_cancels_pending_admission() {
        for drop_owner in [false, true] {
            let (builder, host) = FleetBuilder::new()
                .await
                .ssh(
                    "update.example",
                    HostScript {
                        build: "1.0.0".into(),
                        ..Default::default()
                    },
                )
                .await;
            let harness = builder.start().await;
            harness.state._automatic_updates.stop();
            harness
                .await_state(host, |state| matches!(state, HostState::Connected { .. }))
                .await;
            let root = tempfile::tempdir().unwrap();
            let backend = FakeBackend::skewed(root.path().into());
            let service = service(&harness, backend.clone(), root.path());
            *service.helm_build_override.lock().unwrap() = Some("2.0.0".into());
            harness
                .store
                .update_preferences(crate::store::PreferencePatch {
                    auto_update_remote_hosts: Some(Some(true)),
                    ..Default::default()
                })
                .await
                .unwrap();
            let gate = Arc::new(TestBoundaryGate {
                reached: tokio::sync::Notify::new(),
                release: tokio::sync::Notify::new(),
            });
            let (drop_witness, mut dropped) = tokio::sync::oneshot::channel();
            *service.automatic_admission_gate.lock().unwrap() =
                Some((Arc::clone(&gate), Some(drop_witness)));
            let mut listener = Some(AutomaticUpdates::start(&service));
            let mut scans = listener.as_ref().unwrap().completed_scans();
            tokio::time::timeout(Duration::from_secs(5), gate.reached.notified())
                .await
                .expect("real listener reaches the pre-admission suspension");
            {
                let memory = service.memory.lock().await;
                assert!(
                    memory.runs.is_empty() && !memory.busy.contains(&host),
                    "fixture premise: this attempt is not accepted"
                );
            }
            assert!(backend.operations.lock().unwrap().is_empty());
            assert!(
                matches!(
                    dropped.try_recv(),
                    Err(tokio::sync::oneshot::error::TryRecvError::Empty)
                ),
                "fixture premise: held admission still owns its drop witness before cancellation"
            );
            if drop_owner {
                drop(listener.take());
            } else {
                listener.as_ref().unwrap().stop();
            }
            tokio::time::timeout(Duration::from_secs(5), dropped)
                .await
                .expect("held admission future must be destroyed before release")
                .expect_err("drop witness is never sent; cancellation destroys its sender");
            wait_for_automatic_listener_end(&mut scans).await;
            gate.release.notify_one();
            let memory = service.memory.lock().await;
            assert!(memory.runs.is_empty() && !memory.busy.contains(&host));
            assert!(backend.operations.lock().unwrap().is_empty());
            drop(memory);
            assert_eq!(
                harness
                    .store
                    .preferences()
                    .await
                    .unwrap()
                    .auto_update_remote_hosts,
                Some(true),
                "cancellation is proved with authorization still enabled"
            );
        }
    }

    /// A claimed run owns its remaining launch even if its listener disappears.
    /// The intentionally held host lock suspends launch after progress/busy are
    /// published; cancelling and observing listener destruction before releasing
    /// it must still produce the same run's ordinary failure and clear busy.
    #[farhelm_testtrace::test]
    async fn accepted_automatic_run_outlives_listener_cancellation() {
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh(
                "update.example",
                HostScript {
                    build: "1.0.0".into(),
                    ..Default::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness.state._automatic_updates.stop();
        harness
            .await_state(host, |state| matches!(state, HostState::Connected { .. }))
            .await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::skewed(root.path().into());
        *backend.fail.lock().unwrap() = Some("create-directories".into());
        let service = service(&harness, backend.clone(), root.path());
        *service.helm_build_override.lock().unwrap() = Some("2.0.0".into());
        harness
            .store
            .update_preferences(crate::store::PreferencePatch {
                auto_update_remote_hosts: Some(Some(true)),
                ..Default::default()
            })
            .await
            .unwrap();
        let held = harness.manager.host_provision_lock(host).await;
        let listener = AutomaticUpdates::start(&service);
        let mut scans = listener.completed_scans();
        let run_id = tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                if let Some(run_id) = service.view(host).await.unwrap().run_id {
                    return run_id;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("the automatic run must publish its admission before the held host lock");
        assert!(service.memory.lock().await.busy.contains(&host));
        assert!(
            backend.operations.lock().unwrap().is_empty(),
            "fixture premise: admitted launch is still held before host actions"
        );
        listener.stop();
        wait_for_automatic_listener_end(&mut scans).await;
        drop(held);
        let failed = wait_finished(&service, host).await;
        assert_eq!(failed.run_id.as_deref(), Some(run_id.as_str()));
        assert_eq!(failed.status, RunStatus::Failed);
        assert_eq!(
            backend.operations.lock().unwrap().as_slice(),
            ["create-directories"]
        );
        assert!(!service.memory.lock().await.busy.contains(&host));
    }

    /// A completed opt-out wins over a plan held immediately before admission.
    /// Test both preference-write ownership branches, including a patch that
    /// also revokes tunnel consent. A skipped plan consumes no retry opportunity.
    #[farhelm_testtrace::test]
    async fn automatic_admission_rechecks_committed_opt_out_without_consuming_retry() {
        for combined_consent in [false, true] {
            let (builder, host) = FleetBuilder::new()
                .await
                .ssh(
                    "update.example",
                    HostScript {
                        build: "1.0.0".into(),
                        ..Default::default()
                    },
                )
                .await;
            let harness = builder.start().await;
            harness.state._automatic_updates.stop();
            harness
                .await_state(host, |state| matches!(state, HostState::Connected { .. }))
                .await;
            let root = tempfile::tempdir().unwrap();
            let backend = FakeBackend::skewed(root.path().into());
            *backend.fail.lock().unwrap() = Some("create-directories".into());
            let service = service(&harness, backend.clone(), root.path());
            *service.helm_build_override.lock().unwrap() = Some("2.0.0".into());
            let state = Arc::new(AppState::with_provisioning(
                Arc::clone(&harness.manager),
                harness.store.clone(),
                Arc::clone(&service),
            ));
            state._automatic_updates.stop();
            harness
                .store
                .update_preferences(crate::store::PreferencePatch {
                    auto_update_remote_hosts: Some(Some(true)),
                    ..Default::default()
                })
                .await
                .unwrap();
            let gate = Arc::new(TestBoundaryGate {
                reached: tokio::sync::Notify::new(),
                release: tokio::sync::Notify::new(),
            });
            *service.automatic_admission_gate.lock().unwrap() = Some((Arc::clone(&gate), None));
            let scanning = Arc::clone(&service);
            let scan = tokio::spawn(async move {
                let mut attempted = HashMap::new();
                scanning
                    .scan_automatic_updates(&mut attempted)
                    .await
                    .unwrap();
                attempted
            });
            tokio::time::timeout(Duration::from_secs(5), gate.reached.notified())
                .await
                .expect("automatic plan reaches its pre-admission hold");
            assert!(
                service.memory.lock().await.runs.is_empty(),
                "fixture premise: the held plan has not been admitted"
            );
            assert!(backend.operations.lock().unwrap().is_empty());
            let patch = if combined_consent {
                serde_json::json!({"auto_update_remote_hosts":false,"tunnel_consent":false})
            } else {
                serde_json::json!({"auto_update_remote_hosts":false})
            };
            let response = crate::preferences::put_preferences(
                State(Arc::clone(&state)),
                axum::Json(serde_json::from_value(patch).unwrap()),
            )
            .await
            .into_response();
            assert_eq!(response.status(), StatusCode::NO_CONTENT);
            assert_eq!(
                harness
                    .store
                    .preferences()
                    .await
                    .unwrap()
                    .auto_update_remote_hosts,
                Some(false)
            );
            gate.release.notify_one();
            let mut attempted = tokio::time::timeout(Duration::from_secs(5), scan)
                .await
                .expect("revoked admission completes")
                .unwrap();
            assert!(
                attempted.is_empty(),
                "opt-out is a skip, not a failed attempt"
            );
            {
                let memory = service.memory.lock().await;
                assert!(
                    memory.runs.is_empty() && memory.busy.is_empty() && memory.plans.is_empty()
                );
            }
            assert!(
                backend.operations.lock().unwrap().is_empty(),
                "a completed opt-out forbids every host action"
            );
            // Re-enabling the same connection gets a fresh probe rather than
            // inheriting a failure marker from the policy skip.
            *backend.probe.lock().unwrap() = Some(Ok(ProbeObservation::SkewedSupervisor {
                database_schema: None,
                peer_build: "1.0.0".into(),
                dial_farhelm: root.path().join("farhelm"),
                dial_state_dir: Some(root.path().join("state")),
            }));
            let response = crate::preferences::put_preferences(
                State(Arc::clone(&state)),
                axum::Json(
                    serde_json::from_value(serde_json::json!({"auto_update_remote_hosts":true}))
                        .unwrap(),
                ),
            )
            .await
            .into_response();
            assert_eq!(response.status(), StatusCode::NO_CONTENT);
            service
                .scan_automatic_updates(&mut attempted)
                .await
                .unwrap();
            assert_eq!(
                wait_finished(&service, host).await.status,
                RunStatus::Failed
            );
            assert_eq!(
                backend.operations.lock().unwrap().as_slice(),
                ["create-directories"]
            );
        }
    }

    /// Isolate the wake that starts the first run. Learning the install
    /// paths reconnects the fixture host. If that finishes after the
    /// planted failure, another run is legitimate (R-ZXJSR). Stopping
    /// the listener here leaves the accepted run to publish its failure.
    fn stop_listener_on_first_action(backend: &FakeBackend, listener: AutomaticUpdates) {
        *backend.on_operation.lock().unwrap() =
            Some(("create-directories", Box::new(move || listener.stop())));
    }

    /// Automatic updates can start without a window. Clearing a stored opt-out
    /// through the preference handler restores the default and wakes the listener,
    /// which retains ordinary failed-run progress for clients.
    #[farhelm_testtrace::test]
    async fn automatic_updates_wake_without_a_window() {
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh(
                "update.example",
                HostScript {
                    build: "1.0.0".into(),
                    ..Default::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness.state._automatic_updates.stop();
        // Finish publishing the first refresh before testing the preference
        // wake. Connected status alone can precede its fleet publication.
        harness.await_refreshed(host).await;
        harness.refresh_to_completion(host).await;
        // The scripted local actor also publishes while its initial dials settle.
        let local = crate::rest_harness::local_id(&harness.store).await;
        harness
            .await_state(local, |state| {
                matches!(state, HostState::Unreachable { .. })
            })
            .await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::skewed(root.path().into());
        *backend.fail.lock().unwrap() = Some("create-directories".into());
        let service = service(&harness, backend.clone(), root.path());
        *service.helm_build_override.lock().unwrap() = Some("2.0.0".into());
        harness
            .store
            .update_preferences(crate::store::PreferencePatch {
                auto_update_remote_hosts: Some(Some(false)),
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(
            harness
                .store
                .preferences()
                .await
                .unwrap()
                .auto_update_remote_hosts,
            Some(false)
        );
        let listener = AutomaticUpdates::start(&service);
        let mut scans = listener.completed_scans();
        wait_for_automatic_scan(&mut scans, 1).await;
        assert!(
            service.memory.lock().await.runs.is_empty(),
            "fixture premise: the completed initial off scan starts nothing"
        );
        assert!(
            backend.probe.lock().unwrap().is_some(),
            "the initial off scan did not inspect the host"
        );
        stop_listener_on_first_action(&backend, listener);
        let cleared = crate::preferences::put_preferences(
            State(Arc::clone(&harness.state)),
            axum::Json(
                serde_json::from_value(serde_json::json!({"auto_update_remote_hosts": null}))
                    .unwrap(),
            ),
        )
        .await
        .into_response();
        assert_eq!(cleared.status(), StatusCode::NO_CONTENT);
        let failed = wait_finished(&service, host).await;
        assert_eq!(failed.status, RunStatus::Failed);
        assert_eq!(failed.steps[0].step, "create-directories");
        assert_eq!(failed.steps[0].status, StepStatus::Failed);
        assert_eq!(
            backend.operations.lock().unwrap().as_slice(),
            ["create-directories"]
        );
    }

    /// A host that becomes old after the enabled listener's initial scan must
    /// wake the same no-window path. Neither startup nor an enabling write can
    /// satisfy this proof: authorization stays on while the fleet changes.
    #[farhelm_testtrace::test]
    async fn automatic_updates_wake_for_a_newly_eligible_host() {
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh(
                "update.example",
                HostScript {
                    build: "2.0.0".into(),
                    ..Default::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness.state._automatic_updates.stop();
        harness
            .await_state(host, |state| matches!(state, HostState::Connected { .. }))
            .await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::skewed(root.path().into());
        *backend.fail.lock().unwrap() = Some("create-directories".into());
        let service = service(&harness, backend.clone(), root.path());
        *service.helm_build_override.lock().unwrap() = Some("2.0.0".into());
        harness
            .store
            .update_preferences(crate::store::PreferencePatch {
                auto_update_remote_hosts: Some(Some(true)),
                ..Default::default()
            })
            .await
            .unwrap();
        let listener = AutomaticUpdates::start(&service);
        let mut scans = listener.completed_scans();
        wait_for_automatic_scan(&mut scans, 1).await;
        assert!(service.memory.lock().await.runs.is_empty());
        assert!(
            backend.probe.lock().unwrap().is_some(),
            "fixture premise: enabled startup saw an up-to-date host"
        );
        assert!(
            matches!(harness.manager.state(host), Some(HostState::Connected { build_version, .. }) if build_version == "2.0.0")
        );
        stop_listener_on_first_action(&backend, listener);
        harness
            .fleet
            .edit(host, |script| script.build = "1.0.0".into());
        harness.fleet.kill_connection(host);
        let failed = wait_finished(&service, host).await;
        assert_eq!(failed.status, RunStatus::Failed);
        assert_eq!(failed.steps[0].step, "create-directories");
        assert_eq!(failed.steps[0].status, StepStatus::Failed);
        assert_eq!(
            backend.operations.lock().unwrap().as_slice(),
            ["create-directories"]
        );
    }

    /// Failure releases the normal busy claim and publishes a revision. The
    /// attempt reservation must survive that boundary so the next real scan
    /// cannot replace failed progress with another run on the same connection.
    #[farhelm_testtrace::test]
    async fn automatic_failed_run_is_not_retried_by_its_completion() {
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh(
                "update.example",
                HostScript {
                    build: "1.0.0".into(),
                    ..Default::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness.state._automatic_updates.stop();
        harness
            .await_state(host, |state| matches!(state, HostState::Connected { .. }))
            .await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::skewed(root.path().into());
        *backend.fail.lock().unwrap() = Some("daemon-reload".into());
        backend
            .block_first
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let service = service(&harness, backend.clone(), root.path());
        *service.helm_build_override.lock().unwrap() = Some("2.0.0".into());
        harness
            .store
            .update_preferences(crate::store::PreferencePatch {
                auto_update_remote_hosts: Some(Some(true)),
                ..Default::default()
            })
            .await
            .unwrap();
        let mut attempted = HashMap::new();
        let original_incarnation = harness.manager.status(host).unwrap().incarnation;
        service
            .scan_automatic_updates(&mut attempted)
            .await
            .unwrap();
        tokio::time::timeout(Duration::from_secs(5), backend.entered.notified())
            .await
            .expect("first action reached its fixture gate");
        harness
            .await_state(host, |state| matches!(state, HostState::Connected { .. }))
            .await;
        assert_ne!(
            harness.manager.status(host).unwrap().incarnation,
            original_incarnation,
            "fixture premise: learning the install paths caused an update-owned reconnect"
        );
        backend.release.notify_one();
        let failed = wait_finished(&service, host).await;
        assert_eq!(failed.status, RunStatus::Failed);
        assert!(!service.memory.lock().await.busy.contains(&host));
        assert!(matches!(
            attempted.get(&host),
            Some(super::service::AttemptState::Attempted(seen)) if *seen == original_incarnation
        ));
        // A scan returns at once while the automatic slot is taken (R-5PK8W),
        // which would make the no-retry check below pass vacuously. The run
        // gives the slot back just after publishing its end.
        tokio::time::timeout(Duration::from_secs(5), async {
            while service.automatic_run_slots.available_permits() == 0 {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("premise: the failed run gave the automatic slot back");
        service
            .scan_automatic_updates(&mut attempted)
            .await
            .unwrap();
        assert_eq!(service.view(host).await.unwrap().run_id, failed.run_id);
        assert_eq!(
            backend
                .operations
                .lock()
                .unwrap()
                .iter()
                .filter(|operation| operation.as_str() == "daemon-reload")
                .count(),
            1
        );
    }

    /// Automatic updates run one host at a time in a slot of their own
    /// (R-WWEPC, R-R4XDT, R-5PK8W): while one is stuck on a slow host, every
    /// interactive run slot stays free, the scan's admission of a second
    /// host's automatic update is declined rather than queued (an update
    /// whose sign-in check just succeeded is the exception; the answered case
    /// is covered in
    /// `an_answered_sign_in_updates_beside_a_running_automatic_update_without_a_shared_slot`),
    /// the automatic scan probes no host, that
    /// host stays free for the user's own Update, which runs to completion,
    /// and once the stuck update ends the scan plans again and the declined
    /// host's automatic update is admitted.
    ///
    /// Why it matters: automatic updates used to take the same four slots as
    /// setups, manual Updates, uninstalls and new environment launches, so
    /// four slow background updates (a large fleet on a slow link) stalled
    /// every one of those across the fleet until an update finished. And an
    /// automatic update queued for its slot would have held its host busy and
    /// locked behind every other host's update, refusing that host's Update,
    /// edits and environment actions, and letting an answered sign-in's
    /// connection lapse before the run used it.
    #[farhelm_testtrace::test]
    async fn automatic_updates_run_one_at_a_time_without_taking_an_interactive_slot() {
        let older = || HostScript {
            build: "1.0.0".into(),
            ..Default::default()
        };
        let (builder, first) = FleetBuilder::new()
            .await
            .ssh("first.example", older())
            .await;
        let (builder, second) = builder.ssh("second.example", older()).await;
        let harness = builder.start().await;
        harness.state._automatic_updates.stop();
        for host in [first, second] {
            harness
                .await_state(host, |state| matches!(state, HostState::Connected { .. }))
                .await;
        }
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::skewed(root.path().into());
        // The first run to reach its first action parks there: the slow
        // background update holding the automatic budget.
        backend
            .block_first
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let service = service(&harness, backend.clone(), root.path());
        *service.helm_build_override.lock().unwrap() = Some("2.0.0".into());
        harness
            .store
            .update_preferences(crate::store::PreferencePatch {
                auto_update_remote_hosts: Some(Some(true)),
                ..Default::default()
            })
            .await
            .unwrap();
        // The fixture's probe answer is one-shot: planning spends one and a
        // run's revalidation another, so each is set right before its use.
        let arm_probe = || {
            *backend.probe.lock().unwrap() = Some(Ok(ProbeObservation::SkewedSupervisor {
                database_schema: None,
                peer_build: "0.1.1-old".to_string(),
                dial_farhelm: root.path().join("farhelm"),
                dial_state_dir: Some(root.path().join("state")),
            }));
        };
        let admit_automatic = |host: HostId, probe_id: String| {
            let status = harness.manager.status(host).expect("connected host");
            let service = Arc::clone(&service);
            async move {
                service
                    .start_automatic_update(
                        host,
                        status.entry_uuid,
                        status.incarnation,
                        ProvisionRequest { probe_id },
                        AutomaticAdmission::Scan,
                    )
                    .await
                    .unwrap()
            }
        };
        let interactive_slots_free = || {
            assert_eq!(
                service.run_slots.available_permits(),
                MAX_CONCURRENT_RUNS,
                "an automatic update holds no interactive run slot"
            );
        };

        let plan = service.plan_update(first).await.unwrap();
        arm_probe();
        admit_automatic(first, plan.probe_id)
            .await
            .expect("premise: the first eligible host is admitted");
        tokio::time::timeout(Duration::from_secs(5), backend.entered.notified())
            .await
            .expect("premise: the first automatic update reached its first action");
        assert_eq!(
            service.automatic_run_slots.available_permits(),
            0,
            "premise: the stuck update holds the automatic slot"
        );
        interactive_slots_free();

        arm_probe();
        let plan = service.plan_update(second).await.unwrap();
        assert!(
            admit_automatic(second, plan.probe_id).await.is_none(),
            "a second host's automatic update is declined while the slot is taken"
        );
        interactive_slots_free();

        // The automatic scan plans nothing while the slot is taken: planning
        // would only probe hosts, or open sign-in questions whose answers
        // would each start another update beside the stuck one. The premise
        // that this scan would plan a host with the slot free is shown once
        // the slot is given back.
        let probes_before = backend.probes.load(std::sync::atomic::Ordering::SeqCst);
        let mut attempted = HashMap::new();
        service
            .scan_automatic_updates(&mut attempted)
            .await
            .unwrap();
        assert_eq!(
            backend.probes.load(std::sync::atomic::Ordering::SeqCst),
            probes_before,
            "a scan probes no host while the automatic slot is taken"
        );
        assert!(
            attempted.is_empty(),
            "a scan that planned nothing spends no host's attempt: {:?}",
            attempted.keys().collect::<Vec<_>>()
        );

        // The declined host is neither busy nor locked: the user's own Update
        // of it is admitted at once and runs to completion beside the stuck
        // automatic update. Queued for the slot, it would be refused as busy.
        arm_probe();
        let plan = service.plan_update(second).await.unwrap();
        arm_probe();
        service
            .start_update(
                second,
                ProvisionRequest {
                    probe_id: plan.probe_id,
                },
            )
            .await
            .expect("the declined host takes the user's Update");
        let finished = wait_finished(&service, second).await;
        assert_eq!(
            finished.status,
            RunStatus::Completed,
            "the user's Update finished while the automatic update was stuck: {:?}",
            finished.message
        );
        assert_eq!(
            service.view(first).await.unwrap().status,
            RunStatus::Running,
            "premise: the first automatic update is still stuck"
        );
        // The user's run gives its interactive slot back just after
        // publishing its end, so wait for it rather than assert at once.
        tokio::time::timeout(Duration::from_secs(5), async {
            while service.run_slots.available_permits() < MAX_CONCURRENT_RUNS {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("the user's ended Update gave its interactive slot back");
        assert_eq!(
            service.automatic_run_slots.available_permits(),
            0,
            "premise: the stuck update still holds the automatic slot"
        );

        backend.release.notify_one();
        let finished = wait_finished(&service, first).await;
        assert_eq!(
            finished.status,
            RunStatus::Completed,
            "{:?}",
            finished.message
        );
        // The run's task gives the slot back just after publishing its end.
        tokio::time::timeout(Duration::from_secs(5), async {
            while service.automatic_run_slots.available_permits() == 0 {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("the ended automatic update gave its slot back");

        // The host declined earlier is admitted once the slot is free.
        arm_probe();
        let plan = service.plan_update(second).await.unwrap();
        arm_probe();
        admit_automatic(second, plan.probe_id)
            .await
            .expect("the freed slot admits the declined host's automatic update");
        let finished = wait_finished(&service, second).await;
        assert_eq!(
            finished.status,
            RunStatus::Completed,
            "{:?}",
            finished.message
        );

        tokio::time::timeout(Duration::from_secs(5), async {
            while service.automatic_run_slots.available_permits() == 0 {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("the declined host's ended update gave the slot back");

        // With the slot free, the same scan does plan: it reaches a host's
        // probe. This comes last because aborting the scan does not end that
        // planning, which runs on a task of its own and stays parked at the
        // probe (holding a planning slot and that host's route read lock)
        // until the test ends.
        backend
            .block_probe
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let scan = tokio::spawn({
            let service = Arc::clone(&service);
            async move {
                let mut attempted = HashMap::new();
                service.scan_automatic_updates(&mut attempted).await
            }
        });
        tokio::time::timeout(Duration::from_secs(5), backend.entered.notified())
            .await
            .expect("with the automatic slot free, the scan probes a host");
        scan.abort();
        let _ = scan.await;
    }

    /// Dropping an automatic update's slot frees it before it wakes the
    /// fleet's watchers, so the automatic scan that wakes finds it free.
    ///
    /// Why it matters: the scan stops planning while the slot is taken, and
    /// only a fleet event wakes it again. A run publishes its end (and bumps)
    /// before its task drops the slot, so if the drop's own wake came before
    /// the release, the last wake would find the slot still taken and no
    /// further automatic update would start until some unrelated event.
    #[farhelm_testtrace::test]
    async fn an_automatic_run_slot_is_free_by_the_time_its_drop_wakes_the_fleet() {
        let slots = Arc::new(tokio::sync::Semaphore::new(MAX_CONCURRENT_AUTOMATIC_RUNS));
        let events = Arc::new(crate::feed::FleetEvents::new());
        let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
        events.observe_bumps({
            let slots = Arc::clone(&slots);
            let seen = Arc::clone(&seen);
            move || seen.lock().unwrap().push(slots.available_permits())
        });
        let slot = AutomaticRunSlot::new(
            Arc::clone(&slots).try_acquire_owned().unwrap(),
            Arc::clone(&events),
        );
        assert_eq!(slots.available_permits(), 0, "premise: the slot is held");
        drop(slot);
        assert_eq!(
            *seen.lock().unwrap(),
            [MAX_CONCURRENT_AUTOMATIC_RUNS],
            "one wake, which sees the slot already free"
        );
    }

    /// A successful discovery is use-as-is: it creates the SSH registry row
    /// and returns the peer's hello without constructing an install plan.
    #[farhelm_testtrace::test]
    async fn probe_registers_an_answering_supervisor_as_is() {
        let (builder, expected_host) = FleetBuilder::new()
            .await
            .ssh(
                "user@example",
                HostScript {
                    reachable: false,
                    identity: Some("test-identity".to_string()),
                    ..HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness
            .await_state(expected_host, |state| {
                matches!(state, HostState::Unreachable { .. })
            })
            .await;
        harness.fleet.edit(expected_host, |script| {
            script.reachable = true;
        });
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::supervisor(root.path().to_path_buf());
        let provisioner = service(&harness, backend.clone(), root.path());
        let response = provisioner
            .probe(ProbeRequest {
                target: ProbeDestination::Ssh {
                    destination: "user@example".to_string(),
                    tailscale: None,
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            })
            .await
            .unwrap();
        assert!(matches!(
            response,
            ProbeResponse::Discovered {
                host_id,
                build_version,
                host_identity: Some(identity),
                ..
            } if host_id == expected_host
                && build_version == "test-build"
                && identity == "test-identity"
        ));
        assert!(
            harness
                .store
                .list_hosts()
                .await
                .unwrap()
                .iter()
                .any(|row| row.destination.as_deref() == Some("user@example"))
        );
        let row = harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.destination.as_deref() == Some("user@example"))
            .unwrap();
        assert_eq!(
            row.remote_farhelm.as_deref(),
            Some(root.path().join("farhelm").to_str().unwrap())
        );
        assert_eq!(
            row.remote_state_dir.as_deref(),
            Some(root.path().join("state").to_str().unwrap())
        );
        assert_eq!(row.host_identity.as_deref(), Some("test-identity"));
        harness
            .await_refreshed_as(expected_host, "test-identity", 0)
            .await;
        let client = harness
            .manager
            .status(expected_host)
            .and_then(|status| status.client)
            .expect("discovery must leave an operable manager client");
        assert!(client.list_sessions().await.unwrap().sessions.is_empty());
        assert!(backend.operations.lock().unwrap().is_empty());
    }

    /// A probe from the add host dialog: a new entry for `destination`,
    /// optionally under `alias`.
    fn new_entry_probe(destination: &str, alias: Option<&str>) -> ProbeRequest {
        ProbeRequest {
            target: ProbeDestination::Ssh {
                destination: destination.to_string(),
                tailscale: None,
            },
            remote_farhelm: None,
            remote_state_dir: None,
            new_entry: Some(http::NewEntryRequest {
                alias: alias.map(str::to_string),
                from_agent: false,
            }),
        }
    }

    /// The stored row for `host`, which the test expects to exist.
    async fn stored_row(store: &HelmStore, host: HostId) -> HostRow {
        store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .expect("the host row exists")
    }

    /// Whether the scripted probe answer is still unspent, which is how these
    /// tests prove a request never contacted the destination over ssh.
    fn probe_unused(backend: &FakeBackend) -> bool {
        backend.probe.lock().unwrap().is_some()
    }

    /// Setup can learn of a duplicate from discovery before the sessions
    /// connection sees it. The refusal must name the confirmed holder and
    /// leave both entries intact. Either SSH entry can be removed, but the
    /// built-in entry must stay.
    #[farhelm_testtrace::test]
    async fn setup_discovery_explains_a_duplicate_on_an_existing_entry() {
        let harness = harness().await;
        let store = &harness.store;
        let holder = store
            .add_ssh_host("holder.example", None, None)
            .await
            .unwrap();
        store.update_alias(holder, Some("Build box")).await.unwrap();
        let row = stored_row(store, holder).await;
        assert_eq!(
            store
                .record_first_contact(holder, &DialedAs::of(&row), "test-identity")
                .await
                .unwrap(),
            crate::store::FirstContactOutcome::Recorded
        );
        let destination = "second.example";
        let ssh = store.add_ssh_host(destination, None, None).await.unwrap();
        let ssh_target = ProbeDestination::SshHost {
            host: ssh,
            destination: destination.into(),
        };
        let either = "correct the wrong SSH address or remove whichever entry you don't want";
        for (host, target, recorded, advice) in [
            (ssh, ssh_target.clone(), None, either),
            (ssh, ssh_target, Some("original"), either),
            (
                local_row(&harness).await,
                ProbeDestination::Local,
                None,
                "remove the other entry",
            ),
        ] {
            assert_eq!(stored_row(store, host).await.host_identity, None);
            // Try the same discovery after the SSH entry has recorded a
            // different ID. The store now reports a mismatch first.
            if let Some(id) = recorded {
                let row = stored_row(store, host).await;
                assert_eq!(
                    store
                        .record_first_contact(host, &DialedAs::of(&row), id)
                        .await
                        .unwrap(),
                    crate::store::FirstContactOutcome::Recorded
                );
            }
            let root = tempfile::tempdir().unwrap();
            let backend = FakeBackend::supervisor(root.path().to_path_buf());
            let service = service(&harness, backend.clone(), root.path());
            let error = service
                .probe(ProbeRequest {
                    target,
                    remote_farhelm: None,
                    remote_state_dir: None,
                    new_entry: None,
                })
                .await
                .unwrap_err();
            assert!(!probe_unused(&backend));
            let Some(ProvisioningRequestError::Refused(message)) = error.downcast_ref() else {
                panic!("expected a setup refusal for host {host}: {error:#}");
            };
            // Retained failures render the whole chain. An appended store
            // error could name a holder that is no longer current.
            assert_eq!(format!("{error:#}"), *message);
            assert_eq!(
                message,
                &format!(
                    "Farhelm couldn't register this supervisor because the reported Farhelm ID \
                     (\"test-identity\") matched \"Build box\" when Farhelm checked. \
                     If Hosts shows the same conflict, {advice}. If you keep this entry, choose Retry from its menu."
                )
            );
            assert_eq!(
                stored_row(store, host).await.host_identity.as_deref(),
                recorded
            );
            assert_eq!(
                stored_row(store, holder).await.host_identity.as_deref(),
                Some("test-identity")
            );
        }
    }

    /// Update's probe can see another entry's ID before the connection
    /// does. Preserve the refresh, but don't tell the user to adopt an ID
    /// the other entry already holds.
    #[farhelm_testtrace::test]
    async fn update_probe_explains_a_duplicate_before_the_connection_sees_it() {
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh(
                "second.example",
                HostScript {
                    identity: Some("original".into()),
                    ..HostScript::default()
                },
            )
            .await;
        let (builder, holder) = builder
            .ssh(
                "holder.example",
                HostScript {
                    identity: Some("test-identity".into()),
                    ..HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness.await_refreshed_as(host, "original", 0).await;
        harness.await_refreshed_as(holder, "test-identity", 0).await;
        let before = harness.manager.nudge_revision(host);
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::supervisor(root.path().to_path_buf());
        let service = service(&harness, backend, root.path());
        let refusal = refused_update(service.plan_update(host).await.unwrap_err());
        assert!(refusal.contains("matched \"holder.example\""), "{refusal}");
        assert!(refusal.contains("remove whichever entry"), "{refusal}");
        assert!(!refusal.contains("Adopt"), "{refusal}");
        assert_eq!(harness.manager.nudge_revision(host), before + 1);
    }

    /// Discovery of a running supervisor must retain the policy which authenticated the peer.
    #[farhelm_testtrace::test]
    async fn tailscale_discovery_registers_the_route_that_authenticated() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::supervisor(root.path().to_path_buf());
        assert!(probe_unused(&backend));
        let peer = uninstall_peer(root.path(), "100.100.1.11", "ssh-ed25519 AAAA", true).await;
        script_peers(&backend, [peer]);
        let service = service(&harness, backend.clone(), root.path());
        let mut request = new_entry_probe("user@tailnode.example", Some("Build box"));
        request.target = ProbeDestination::Ssh {
            destination: "user@tailnode.example".into(),
            tailscale: Some(true),
        };
        let response = service.probe(request).await.unwrap();
        let ProbeResponse::Discovered { host_id, .. } = response else {
            panic!("an answering supervisor must be registered: {response:?}");
        };
        assert!(!probe_unused(&backend));
        let row = stored_row(&harness.store, host_id).await;
        assert!(row.tailscale);
        assert_eq!(row.alias.as_deref(), Some("Build box"));
        assert_eq!(row.host_identity.as_deref(), Some("test-identity"));
        // The host's containers must reach the same peer as its supervisor.
        assert!(matches!(
            crate::access::base_route(&row).unwrap(),
            crate::access::BaseRoute::Ssh {
                access: crate::ssh::SshAccessKind::Tailscale,
                ..
            }
        ));
    }

    /// A legacy caller setting up an existing host inherits its registered
    /// route. If that mode changes before confirmation, the old plan cannot
    /// run against its frozen destination.
    #[farhelm_testtrace::test]
    async fn tailscale_setup_plan_keeps_the_mode_and_refuses_a_stale_confirmation() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let peer = uninstall_peer(root.path(), "100.100.1.11", "ssh-ed25519 AAAA", true).await;
        script_peers(&backend, [peer]);
        let service = service(&harness, backend.clone(), root.path());
        let destination = "user@tailnode.example";
        let host = harness
            .store
            .add_ssh_host_with_mode(destination, None, None, true)
            .await
            .unwrap();
        harness.manager.sync_registry().await.unwrap();
        let row = stored_row(&harness.store, host).await;
        assert!(row.tailscale);
        // An explicit mismatch needs a settings change. A legacy request that
        // leaves the choice open below must still inherit the stored mode.
        let mismatch = service
            .probe(ProbeRequest {
                target: ProbeDestination::Ssh {
                    destination: destination.into(),
                    tailscale: Some(false),
                },
                ..known_ssh_probe(destination)
            })
            .await
            .expect_err("discovery must not override the host's Tailscale setting");
        assert_eq!(
            mismatch.to_string(),
            "Change the Tailscale setting for this host in Host settings, then try again."
        );
        let response = service
            .probe(ProbeRequest {
                target: ProbeDestination::Ssh {
                    destination: destination.into(),
                    tailscale: None,
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            })
            .await
            .unwrap();
        let ProbeResponse::Provisionable { plan, probe_id, .. } = response else {
            panic!("an absent supervisor must be offered setup: {response:?}");
        };
        assert!(matches!(
            plan.target.route(),
            Some(crate::access::RemoteRoute::Ssh {
                access: crate::ssh::SshAccessKind::Tailscale,
                ..
            })
        ));
        assert_eq!(
            serde_json::to_value(&plan.target).unwrap()["tailscale"],
            true
        );
        assert!(harness.store.set_ssh_tailscale(&row, false).await.unwrap());
        let error = service.start_add(ordinary_add(probe_id)).await.unwrap_err();
        assert!(
            matches!(
                error.downcast_ref::<crate::store::HostStoreError>(),
                Some(crate::store::HostStoreError::SshModeChanged(id)) if *id == host
            ),
            "{error:#}"
        );
        assert!(backend.operations.lock().unwrap().is_empty());
        assert_eq!(stored_row(&harness.store, host).await.remote_farhelm, None);
    }

    /// Adding, from the add host dialog, a destination that is already a host
    /// entry is refused before ssh, naming the entry by its display name.
    ///
    /// Why it matters: the maintainer decided a duplicate add is almost
    /// certainly a mistake. Converging (what a host row's "set up again"
    /// still does) silently rewrote the existing entry's paths and told the
    /// person nothing. Specified: the probe fails as `AlreadyAdded` carrying
    /// the existing entry's alias, the destination is never probed, and the
    /// existing row keeps its paths.
    #[farhelm_testtrace::test]
    async fn an_add_of_an_existing_destination_is_refused_before_ssh() {
        let harness = harness().await;
        let existing = harness
            .store
            .add_ssh_host("dup@host", Some("/kept/farhelm"), None)
            .await
            .unwrap();
        harness
            .store
            .update_alias(existing, Some("Old box"))
            .await
            .unwrap();
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::supervisor(root.path().to_path_buf());
        let provisioner = service(&harness, backend.clone(), root.path());
        let err = provisioner
            .probe(new_entry_probe("dup@host", Some("New name")))
            .await
            .expect_err("a duplicate add must be refused");
        assert!(
            matches!(
                err.downcast_ref::<crate::store::HostStoreError>(),
                Some(crate::store::HostStoreError::AlreadyAdded(name)) if name == "Old box"
            ),
            "{err:#}"
        );
        assert!(
            probe_unused(&backend),
            "nothing may contact the destination"
        );
        let row = stored_row(&harness.store, existing).await;
        assert_eq!(row.remote_farhelm.as_deref(), Some("/kept/farhelm"));
        assert_eq!(row.alias.as_deref(), Some("Old box"));
    }

    /// A new bare port must be explained before SSH starts. Once that same
    /// address is on file, Add names the existing entry and Set up again
    /// still reaches discovery and registers its answer on the same entry.
    #[farhelm_testtrace::test]
    async fn a_bare_port_stops_add_but_not_setup_of_a_saved_host() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::supervisor(root.path().to_path_buf());
        let provisioner = service(&harness, backend.clone(), root.path());
        let destination = "build:2222";
        assert!(probe_unused(&backend));
        let error = provisioner
            .probe(new_entry_probe(destination, None))
            .await
            .unwrap_err();
        assert!(
            matches!(
                error.downcast_ref::<ProvisioningRequestError>(),
                Some(ProvisioningRequestError::InvalidProbe(message))
                    if message.contains("ssh://user@host:2222")
            ),
            "{error:#}"
        );
        assert!(probe_unused(&backend));

        let host = harness.store.plant_host_with_port_for_tests().await;
        harness
            .store
            .update_alias(host, Some("Build box"))
            .await
            .unwrap();
        let error = provisioner
            .probe(new_entry_probe(destination, None))
            .await
            .unwrap_err();
        assert!(
            matches!(
                error.downcast_ref::<HostStoreError>(),
                Some(HostStoreError::AlreadyAdded(name)) if name == "Build box"
            ),
            "{error:#}"
        );
        assert!(probe_unused(&backend));

        let response = provisioner
            .probe(ProbeRequest {
                target: ProbeDestination::SshHost {
                    host,
                    destination: destination.to_owned(),
                },
                new_entry: None,
                remote_farhelm: None,
                remote_state_dir: None,
            })
            .await
            .unwrap();
        assert!(matches!(response, ProbeResponse::Discovered { host_id, .. } if host_id == host));
        assert!(!probe_unused(&backend));
        assert_eq!(
            stored_row(&harness.store, host)
                .await
                .destination
                .as_deref(),
            Some(destination)
        );
    }

    /// The add host dialog's alias is checked before ssh: a taken alias and
    /// a malformed one are refused without probing the destination.
    ///
    /// Why it matters: a probe can take seconds and, for a host without
    /// Farhelm, leads to a setup confirmation; refusing the alias only at
    /// registration would let the person go through all of that first.
    /// Specified: an alias equal to another host's display name is
    /// `AliasTaken` and a control character is `InvalidAlias`, both with the
    /// probe unspent and no row for the destination.
    #[farhelm_testtrace::test]
    async fn an_add_with_a_taken_or_malformed_alias_is_refused_before_ssh() {
        let harness = harness().await;
        harness
            .store
            .add_ssh_host("named@host", None, None)
            .await
            .unwrap();
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::supervisor(root.path().to_path_buf());
        let provisioner = service(&harness, backend.clone(), root.path());
        let taken = provisioner
            .probe(new_entry_probe("fresh@host", Some("named@host")))
            .await
            .expect_err("a taken alias must be refused");
        assert!(
            matches!(
                taken.downcast_ref::<crate::store::HostStoreError>(),
                Some(crate::store::HostStoreError::AliasTaken(name)) if name == "named@host"
            ),
            "{taken:#}"
        );
        let malformed = provisioner
            .probe(new_entry_probe("fresh@host", Some("bad\u{7}alias")))
            .await
            .expect_err("a malformed alias must be refused");
        assert!(
            matches!(
                malformed.downcast_ref::<crate::store::HostStoreError>(),
                Some(crate::store::HostStoreError::InvalidAlias(_))
            ),
            "{malformed:#}"
        );
        assert!(
            probe_unused(&backend),
            "nothing may contact the destination"
        );
        assert!(
            !harness
                .store
                .list_hosts()
                .await
                .unwrap()
                .iter()
                .any(|row| row.destination.as_deref() == Some("fresh@host"))
        );
    }

    /// A new host without a name is shown by its destination, so a destination that is another host's alias is refused,
    /// and before ssh.
    ///
    /// Why it matters: the refusal used to come only from the registration, after the machine had been contacted and
    /// possibly after the user had confirmed a setup plan. Specified (R-NDRWS): `AliasTaken` names the other host, the
    /// probe is unspent and the list has no new row.
    #[farhelm_testtrace::test]
    async fn an_unnamed_add_of_another_hosts_alias_is_refused_before_ssh() {
        let harness = harness().await;
        let store = &harness.store;
        let other = store.add_ssh_host("other@host", None, None).await.unwrap();
        store.update_alias(other, Some("devbox")).await.unwrap();
        let hosts = store.list_hosts().await.unwrap().len();
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::supervisor(root.path().to_path_buf());
        let refused = service(&harness, backend.clone(), root.path())
            .probe(new_entry_probe("devbox", None))
            .await
            .expect_err("the destination would be a second host shown as devbox");
        assert!(
            matches!(
                refused.downcast_ref::<crate::store::HostStoreError>(),
                Some(crate::store::HostStoreError::AliasTaken(name)) if name == "devbox"
            ),
            "{refused:#}"
        );
        assert!(
            probe_unused(&backend),
            "nothing may contact the destination"
        );
        assert_eq!(store.list_hosts().await.unwrap().len(), hosts);
    }

    /// The alias typed in the add host dialog survives a setup confirmation
    /// and is on the host the confirmed add registers.
    ///
    /// Why it matters: a host without Farhelm goes through a confirmation
    /// step before anything is registered, and an alias dropped there would
    /// leave the person renaming the host by hand right after adding it.
    /// Specified: a probe that finds nothing yields a confirmable plan, and
    /// confirming it registers the destination with the alias.
    #[farhelm_testtrace::test]
    async fn a_setup_confirmation_registers_the_dialogs_alias() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let provisioner = service(&harness, backend, root.path());
        let ProbeResponse::Provisionable { probe_id, .. } = provisioner
            .probe(new_entry_probe("confirm.example", Some("Build box")))
            .await
            .unwrap()
        else {
            panic!("an absent supervisor must yield a confirmable plan")
        };
        let accepted = provisioner.start_add(ordinary_add(probe_id)).await.unwrap();
        let row = stored_row(&harness.store, accepted.host_id).await;
        assert_eq!(row.destination.as_deref(), Some("confirm.example"));
        assert_eq!(row.alias.as_deref(), Some("Build box"));
        wait_finished(&provisioner, accepted.host_id).await;
    }

    /// A duplicate that appears while the setup confirmation is open is
    /// refused when the add is confirmed, before anything is installed.
    ///
    /// Why it matters: the check before ssh ran when the plan was made; the
    /// same destination can be added meanwhile (an agent's request, the command
    /// line). Confirming must not then converge onto that entry and run an
    /// install under it. Specified: the confirmation fails as `AlreadyAdded`,
    /// no run starts, and the other entry is unchanged.
    #[farhelm_testtrace::test]
    async fn a_duplicate_added_before_confirmation_is_refused_at_confirmation() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let provisioner = service(&harness, backend.clone(), root.path());
        let ProbeResponse::Provisionable { probe_id, .. } = provisioner
            .probe(new_entry_probe("late.example", None))
            .await
            .unwrap()
        else {
            panic!("an absent supervisor must yield a confirmable plan")
        };
        let other = harness
            .store
            .add_ssh_host("late.example", Some("/other/farhelm"), None)
            .await
            .unwrap();
        let err = provisioner
            .start_add(ordinary_add(probe_id))
            .await
            .expect_err("the confirmation must refuse the duplicate");
        assert!(
            matches!(
                err.downcast_ref::<crate::store::HostStoreError>(),
                Some(crate::store::HostStoreError::AlreadyAdded(name)) if name == "late.example"
            ),
            "{err:#}"
        );
        assert!(backend.operations.lock().unwrap().is_empty());
        let row = stored_row(&harness.store, other).await;
        assert_eq!(row.remote_farhelm.as_deref(), Some("/other/farhelm"));
    }

    /// A host-row probe carries no Add dialog marker. It may refresh the existing host or prepare to set it up again.
    fn known_ssh_probe(destination: &str) -> ProbeRequest {
        ProbeRequest {
            target: ProbeDestination::Ssh {
                destination: destination.to_owned(),
                tailscale: None,
            },
            remote_farhelm: None,
            remote_state_dir: None,
            new_entry: None,
        }
    }

    /// Stop both discovery outcomes at a real route reader. Remove must finish before the reply, and the reply must
    /// refuse the deleted entry even when another host has already adopted its destination.
    #[farhelm_testtrace::test]
    async fn remove_host_finishes_while_discovery_is_using_its_route() {
        const DESTINATION: &str = "discovery.example";
        let root = tempfile::tempdir().unwrap();
        for backend in [
            FakeBackend::supervisor(root.path().into()),
            FakeBackend::skewed(root.path().into()),
        ] {
            let harness = harness().await;
            let service = service(&harness, backend.clone(), root.path());
            let state = AppState::with_provisioning(
                Arc::clone(&harness.manager),
                harness.store.clone(),
                Arc::clone(&service),
            );
            let host = harness
                .store
                .add_ssh_host(DESTINATION, None, None)
                .await
                .unwrap();
            backend
                .block_probe
                .store(true, std::sync::atomic::Ordering::SeqCst);
            let probe_service = Arc::clone(&service);
            let probe =
                tokio::spawn(
                    async move { probe_service.probe(known_ssh_probe(DESTINATION)).await },
                );
            tokio::time::timeout(Duration::from_secs(5), backend.entered.notified())
                .await
                .expect("premise: discovery is blocked after reading the registered row");
            let route = harness.manager.ssh_route_lock(host);
            assert!(
                route.try_write().is_err(),
                "premise: discovery holds the route read guard"
            );

            tokio::time::timeout(
                Duration::from_secs(5),
                crate::hosts::remove_host_checked(&state, host, |_| Ok(())),
            )
            .await
            .expect("Remove must answer while discovery is still blocked")
            .unwrap();
            assert!(
                route.try_write().is_err(),
                "the original discovery is still in flight"
            );
            let replacement = harness
                .store
                .add_ssh_host(DESTINATION, Some("/replacement/farhelm"), None)
                .await
                .expect("the original row and its destination claim are gone");
            backend.release.notify_one();
            let error = tokio::time::timeout(Duration::from_secs(5), probe)
                .await
                .expect("discovery must settle after its reply is released")
                .unwrap()
                .expect_err("discovery cannot register a supervisor for the removed host");
            assert!(
                matches!(
                    error.downcast_ref::<HostStoreError>(),
                    Some(HostStoreError::HostNotFound(id)) if *id == host
                ),
                "{error:#}"
            );
            let row = stored_row(&harness.store, replacement).await;
            assert_eq!(row.remote_farhelm.as_deref(), Some("/replacement/farhelm"));
        }
    }

    /// An already retained setup plan is cleared on removal. A probe that was still away can return a plan later,
    /// but its confirmation must fail against the original entry before it can touch the replacement.
    #[farhelm_testtrace::test]
    async fn remove_host_rejects_stale_install_confirmations() {
        const DESTINATION: &str = "install.example";
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().into());
        let service = service(&harness, backend.clone(), root.path());
        let state = AppState::with_provisioning(
            Arc::clone(&harness.manager),
            harness.store.clone(),
            Arc::clone(&service),
        );
        let host = harness
            .store
            .add_ssh_host(DESTINATION, None, None)
            .await
            .unwrap();
        let ProbeResponse::Provisionable { probe_id, .. } =
            service.probe(known_ssh_probe(DESTINATION)).await.unwrap()
        else {
            panic!("premise: the registered host offers setup");
        };
        backend
            .block_probe
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let probe_service = Arc::clone(&service);
        let late =
            tokio::spawn(async move { probe_service.probe(known_ssh_probe(DESTINATION)).await });
        tokio::time::timeout(Duration::from_secs(5), backend.entered.notified())
            .await
            .expect("premise: a second probe waits on the same host");
        tokio::time::timeout(
            Duration::from_secs(5),
            crate::hosts::remove_host_checked(&state, host, |_| Ok(())),
        )
        .await
        .expect("Remove must answer before the outstanding probe")
        .unwrap();
        let error = service
            .start_add(ordinary_add(probe_id))
            .await
            .expect_err("Remove discards the earlier retained plan");
        assert!(
            matches!(
                error.downcast_ref::<ProvisioningRequestError>(),
                Some(ProvisioningRequestError::UnknownPlan)
            ),
            "{error:#}"
        );

        let replacement = harness
            .store
            .add_ssh_host(DESTINATION, None, None)
            .await
            .unwrap();
        // An old setup must report its missing row even if the replacement is busy with its own work.
        assert!(service.memory.lock().await.busy.insert(replacement));
        backend.release.notify_one();
        let ProbeResponse::Provisionable { probe_id, .. } =
            tokio::time::timeout(Duration::from_secs(5), late)
                .await
                .expect("the last probe should return after release")
                .unwrap()
                .unwrap()
        else {
            panic!("premise: the second probe offers setup after Remove's purge");
        };
        let error = service
            .start_add(ordinary_add(probe_id))
            .await
            .expect_err("the late confirmation cannot register the removed row");
        assert!(
            matches!(
                error.downcast_ref::<HostStoreError>(),
                Some(HostStoreError::HostNotFound(id)) if *id == host
            ),
            "{error:#}"
        );
        assert!(backend.operations.lock().unwrap().is_empty());
        let memory = service.memory.lock().await;
        assert!(!memory.busy.contains(&host));
        assert!(memory.busy.contains(&replacement));
    }

    /// Discovery may have saved the reply before Remove commits. Once Remove stops the actor, reconciliation needs
    /// to report the missing host instead of presenting the expected absent actor as an internal error.
    #[farhelm_testtrace::test]
    async fn remove_host_after_discovery_write_reports_the_missing_entry() {
        const DESTINATION: &str = "reconciling.example";
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let service = service(
            &harness,
            FakeBackend::supervisor(root.path().into()),
            root.path(),
        );
        let state = AppState::with_provisioning(
            Arc::clone(&harness.manager),
            harness.store.clone(),
            Arc::clone(&service),
        );
        let host = harness
            .store
            .add_ssh_host(DESTINATION, None, None)
            .await
            .unwrap();
        let gate = Arc::new(service::TestBoundaryGate {
            reached: tokio::sync::Notify::new(),
            release: tokio::sync::Notify::new(),
        });
        *service.registry_sync_gate.lock().unwrap() = Some(Arc::clone(&gate));
        let probe_service = Arc::clone(&service);
        let probe =
            tokio::spawn(async move { probe_service.probe(known_ssh_probe(DESTINATION)).await });
        tokio::time::timeout(Duration::from_secs(5), gate.reached.notified())
            .await
            .expect("premise: discovery saved the reply and is waiting to reconcile");
        assert_eq!(
            stored_row(&harness.store, host)
                .await
                .host_identity
                .as_deref(),
            Some("test-identity")
        );
        tokio::time::timeout(
            Duration::from_secs(5),
            crate::hosts::remove_host_checked(&state, host, |_| Ok(())),
        )
        .await
        .expect("Remove must proceed while this reply is being reconciled")
        .unwrap();
        gate.release.notify_one();
        let error = tokio::time::timeout(Duration::from_secs(5), probe)
            .await
            .expect("the committed probe should settle after release")
            .unwrap()
            .expect_err("the actor for the removed row cannot be retried");
        assert!(
            matches!(
                error.downcast_ref::<HostStoreError>(),
                Some(HostStoreError::HostNotFound(id)) if *id == host
            ),
            "{error:#}"
        );
    }

    /// Retarget can win while the setup plan waits for confirmation. Refusing its old route must leave the new
    /// destination's stored coordinates as they were, without starting a probe or installation against either host.
    #[farhelm_testtrace::test]
    async fn stale_setup_confirmation_preserves_retargeted_host_paths() {
        const DESTINATION: &str = "before.example";
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().into());
        let service = service(&harness, backend.clone(), root.path());
        let host = harness
            .store
            .add_ssh_host(DESTINATION, None, None)
            .await
            .unwrap();
        let ProbeResponse::Provisionable { probe_id, .. } =
            service.probe(known_ssh_probe(DESTINATION)).await.unwrap()
        else {
            panic!("premise: the host offers setup");
        };
        let locked = harness.manager.try_host_provision_lock(host).unwrap();
        let error = tokio::time::timeout(
            Duration::from_secs(5),
            service.start_add(ordinary_add(probe_id)),
        )
        .await
        .expect("confirmation refuses promptly when a retarget owns the lock")
        .expect_err("confirmation cannot write under the retarget's lock");
        assert!(matches!(
            error.downcast_ref::<ProvisioningRequestError>(),
            Some(ProvisioningRequestError::Refused(_))
        ));
        let held = stored_row(&harness.store, host).await;
        assert_eq!(held.remote_farhelm, None);
        assert_eq!(held.remote_state_dir, None);
        drop(locked);
        let ProbeResponse::Provisionable { probe_id, .. } =
            service.probe(known_ssh_probe(DESTINATION)).await.unwrap()
        else {
            panic!("premise: the unlocked host offers setup again");
        };
        {
            let _guard = harness
                .manager
                .try_host_provision_lock(host)
                .expect("an outstanding confirmation must not reserve the host");
            harness
                .store
                .update_ssh_destination(host, "after.example")
                .await
                .unwrap();
        }
        let before = stored_row(&harness.store, host).await;
        assert_eq!(before.destination.as_deref(), Some("after.example"));
        let error = service
            .start_add(ordinary_add(probe_id))
            .await
            .expect_err("an old confirmation cannot install at the former destination");
        assert!(
            matches!(
                error.downcast_ref::<HostStoreError>(),
                Some(HostStoreError::StaleAttempt { host: stale }) if *stale == host
            ),
            "{error:#}"
        );
        assert_eq!(backend.probes.load(std::sync::atomic::Ordering::SeqCst), 2);
        assert!(backend.operations.lock().unwrap().is_empty());
        assert!(!service.memory.lock().await.busy.contains(&host));
        let after = stored_row(&harness.store, host).await;
        assert_eq!(after.remote_farhelm, before.remote_farhelm);
        assert_eq!(after.remote_state_dir, before.remote_state_dir);
    }

    /// Replayed setup requests already name a row. A destination shared with a newly registered entry must not
    /// make a delayed replay discover it under the old user's action.
    #[farhelm_testtrace::test]
    async fn remove_host_refuses_a_replayed_registered_setup_before_dialing() {
        const DESTINATION: &str = "replay.example";
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::supervisor(root.path().into());
        let service = service(&harness, backend.clone(), root.path());
        let host = harness
            .store
            .add_ssh_host(DESTINATION, None, None)
            .await
            .unwrap();
        let replay = || {
            serde_json::from_value::<ProbeRequest>(
            serde_json::json!({"target": {"kind": "ssh-host", "host": host, "destination": DESTINATION}}),
        ).unwrap()
        };
        harness
            .store
            .update_ssh_destination(host, "new-route.example")
            .await
            .unwrap();
        let error = service
            .probe(replay())
            .await
            .expect_err("the request used the old destination");
        assert!(matches!(
            error.downcast_ref::<HostStoreError>(),
            Some(HostStoreError::StaleAttempt { host: stale }) if *stale == host
        ));
        harness.store.remove_ssh_host(host).await.unwrap();
        harness
            .store
            .add_ssh_host(DESTINATION, None, None)
            .await
            .unwrap();
        let error = service
            .probe(replay())
            .await
            .expect_err("the replay still belongs to the removed host");
        assert!(matches!(
            error.downcast_ref::<HostStoreError>(),
            Some(HostStoreError::HostNotFound(id)) if *id == host
        ));
        assert!(probe_unused(&backend));
    }

    /// A probe that finds a supervisor finishes registering the host even if
    /// its request is dropped after the host's row is saved.
    ///
    /// Why it matters: registration saves the row and then starts the host's
    /// connection actor. Run on the request's task, a dropped request
    /// between the two left a saved host with no actor, missing from the host
    /// list and never dialed until something unrelated re-read the registry
    /// (R-S6GA7). Specified: with the
    /// registration held after the save, dropping the probe request still
    /// ends with the host's actor running and the host connected.
    #[farhelm_testtrace::test]
    async fn a_dropped_probe_still_finishes_registering_a_discovered_host() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::supervisor(root.path().to_path_buf());
        let service = service(&harness, backend, root.path());
        let gate = Arc::new(service::TestBoundaryGate {
            reached: tokio::sync::Notify::new(),
            release: tokio::sync::Notify::new(),
        });
        *service.registry_sync_gate.lock().unwrap() = Some(Arc::clone(&gate));
        let probe = tokio::spawn({
            let service = Arc::clone(&service);
            async move {
                service
                    .probe(ProbeRequest {
                        target: ProbeDestination::Ssh {
                            destination: "user@dropped".to_string(),
                            tailscale: None,
                        },
                        remote_farhelm: None,
                        remote_state_dir: None,
                        new_entry: None,
                    })
                    .await
            }
        });
        tokio::time::timeout(std::time::Duration::from_secs(10), gate.reached.notified())
            .await
            .expect("test premise: registration reaches the reconcile after saving the row");
        let host = harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.destination.as_deref() == Some("user@dropped"))
            .expect("test premise: the row is saved before the reconcile")
            .id;
        assert!(
            harness.manager.status(host).is_none(),
            "test premise: no actor runs for the host before the reconcile"
        );
        // The fleet's peer for this host reports the identity the probe
        // recorded, so the dial below can connect rather than freeze.
        harness.fleet.edit(host, |script| {
            script.identity = Some("test-identity".to_string());
        });
        // The client goes away, which is axum dropping the handler's future.
        probe.abort();
        let dropped = probe.await;
        assert!(
            dropped.as_ref().is_err_and(|join| join.is_cancelled()),
            "test premise: the probe was still in flight when dropped"
        );
        gate.release.notify_one();

        tokio::time::timeout(std::time::Duration::from_secs(10), async {
            while harness.manager.status(host).is_none() {
                // sleep-ok: polling interval for the actor set, which raises no event a test can await.
                tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("the discovered host's actor must start after its probe request was dropped");
        // And the owned task's dial goes through: the host connects.
        // `await_state` bounds the wait itself and reports the last state on
        // a stall.
        harness
            .await_state(host, |state| matches!(state, HostState::Connected { .. }))
            .await;
    }

    /// Positive absence may offer a plan, but probing itself must not create
    /// a registry row, directory, unit, or payload transfer.
    #[farhelm_testtrace::test]
    async fn positive_absence_returns_a_concrete_plan_without_touching_the_host() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        let before = harness.store.list_hosts().await.unwrap();
        let response = service
            .probe(ProbeRequest {
                target: ProbeDestination::Ssh {
                    destination: "user@absent".to_string(),
                    tailscale: None,
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            })
            .await
            .unwrap();
        let ProbeResponse::Provisionable {
            probe_id: _probe_id,
            plan,
            confirmation,
            steps,
        } = response
        else {
            panic!("positive absence must offer provisioning")
        };
        assert_eq!(harness.store.list_hosts().await.unwrap(), before);
        assert!(backend.operations.lock().unwrap().is_empty());
        let ProvisioningAction::UploadPayload {
            temporary: farhelm_temp,
            ..
        } = &plan.actions[1]
        else {
            panic!("the second action must stage the Farhelm binary")
        };
        let ProvisioningAction::WriteUnit {
            unit,
            temporary: unit_temp,
            ..
        } = &plan.actions[3]
        else {
            panic!("the fourth action must write the unit")
        };
        let farhelm = root.path().join("lib/farhelm");
        let unit_path = root.path().join("units").join(unit);
        let expected = format!(
            concat!(
                "Farhelm will set up user@absent (ubuntu, x86_64):\n",
                "- Create directories\n",
                "  {}\n",
                "  {}\n",
                "  {}\n",
                "  Existing shared directories keep their permissions.\n",
                "- Upload the farhelm binary\n",
                "  {}\n",
                "- Install the farhelm binary\n",
                "  {}\n",
                "  {}\n",
                "- Write the systemd user unit\n",
                "  {}\n",
                "  {}\n",
                "  Unit: {}\n",
                "- Reload systemd user units\n",
                "- Enable and start the supervisor\n",
                "  {}\n",
                "  The supervisor runs persistently under the systemd user manager\n",
                "- Enable lingering, to start at boot\n",
                "  The supervisor starts at boot if lingering succeeds. If lingering is refused, the supervisor starts at login instead, and sessions may end when this account's last login closes.\n",
                "- Connect to the supervisor\n",
            ),
            root.path().join("lib").display(),
            root.path().join("state").display(),
            root.path().join("units").display(),
            farhelm_temp.display(),
            farhelm.display(),
            farhelm_temp.display(),
            unit_path.display(),
            unit_temp.display(),
            unit,
            unit_path.display(),
        );
        assert_eq!(confirmation, expected);
        assert_eq!(
            steps.lead,
            "Farhelm will set up user@absent (ubuntu, x86_64):"
        );
        assert_plan_progress_matches(&plan, &steps);
        assert_eq!(steps.steps[0].paths[0].short, "~/lib");
        assert_eq!(
            steps.steps[0].paths[0].full,
            root.path().join("lib").display().to_string()
        );
        assert!(steps.kept.is_none());
    }

    /// Unsupported hosts stay on the manual-run path without retaining
    /// confirmation authority or touching either registry or executor.
    #[farhelm_testtrace::test]
    async fn manual_fallback_retains_nothing_and_mutates_nothing() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::manual(root.path().to_path_buf(), "unsupported fixture");
        let service = service(&harness, backend.clone(), root.path());
        let before = harness.store.list_hosts().await.unwrap();

        let response = service
            .probe(ProbeRequest {
                target: ProbeDestination::Ssh {
                    destination: "manual.example".to_string(),
                    tailscale: None,
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            })
            .await
            .unwrap();

        assert!(matches!(
            response,
            ProbeResponse::Manual { reason } if reason == "unsupported fixture"
        ));
        assert_eq!(harness.store.list_hosts().await.unwrap(), before);
        assert!(backend.operations.lock().unwrap().is_empty());
        let memory = service.memory.lock().await;
        assert!(memory.plans.is_empty());
        assert!(memory.runs.is_empty());
        assert!(memory.busy.is_empty());
    }

    /// Why this matters: the add-host form probes with the paths the user
    /// typed, and a `~/...` path was probed literally, so a host with
    /// Farhelm installed read as "not installed" and was offered setup.
    /// Spec: an ssh probe whose remote farhelm path or state directory is not
    /// absolute (a bare program name stays valid for the executable) is
    /// refused as an invalid request naming the value and asking for an
    /// absolute path, before anything is probed or registered.
    #[farhelm_testtrace::test]
    async fn a_probe_with_a_non_absolute_remote_path_is_refused_before_probing() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        let hosts_before = harness.store.list_hosts().await.unwrap().len();
        for (farhelm, state_dir, rejected) in [
            (Some("~/.local/bin/farhelm"), None, "~/.local/bin/farhelm"),
            (Some("bin/farhelm"), None, "bin/farhelm"),
            (None, Some("~/state"), "~/state"),
            (None, Some("state"), "state"),
        ] {
            let error = service
                .probe(ProbeRequest {
                    target: ProbeDestination::Ssh {
                        destination: "tilde.example".to_string(),
                        tailscale: None,
                    },
                    remote_farhelm: farhelm.map(str::to_string),
                    remote_state_dir: state_dir.map(str::to_string),
                    new_entry: None,
                })
                .await
                .expect_err("a non-absolute remote path must be refused");
            assert!(
                matches!(
                    error.downcast_ref::<http::ProvisioningRequestError>(),
                    Some(http::ProvisioningRequestError::InvalidProbe(message))
                        if message.contains(&format!("{rejected:?}"))
                            && message.contains("absolute path")
                ),
                "{error:#}"
            );
        }
        assert!(
            backend.probe.lock().unwrap().is_some(),
            "nothing may be probed with a refused path"
        );
        assert_eq!(
            harness.store.list_hosts().await.unwrap().len(),
            hosts_before
        );
    }

    /// Why: the Add host dialog shows this refusal, and the ordinary one
    /// repeats the destination, which here would be thousands of characters.
    /// Specifies: probing a destination over 4096 bytes is refused as an
    /// invalid request that names the limit and not the value.
    #[farhelm_testtrace::test]
    async fn a_probe_with_an_overlong_destination_is_refused_without_repeating_it() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        let error = service
            .probe(ProbeRequest {
                target: ProbeDestination::Ssh {
                    destination: "x".repeat(4097),
                    tailscale: None,
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            })
            .await
            .expect_err("an overlong destination must be refused");
        assert!(
            matches!(
                error.downcast_ref::<http::ProvisioningRequestError>(),
                Some(http::ProvisioningRequestError::InvalidProbe(message))
                    if message == "the SSH destination is longer than 4096 bytes"
            ),
            "{error:#}"
        );
        assert!(
            backend.probe.lock().unwrap().is_some(),
            "nothing may be probed"
        );
    }

    /// Why this matters: a host registered with a `~` path before such paths
    /// were refused has no field to correct them, and running its set up
    /// action again is what repairs it (the plan installs to absolute paths
    /// and registration stores those). That action sends the row's stored
    /// paths back as the request's own, so refusing them would leave the
    /// host stuck. Spec: a probe for a destination whose stored row holds
    /// `~` paths runs and offers a plan, both when the request repeats the
    /// stored paths and when it omits them.
    #[farhelm_testtrace::test]
    async fn a_probe_of_a_row_stored_with_tilde_paths_still_runs() {
        for repeats_stored in [true, false] {
            let harness = harness().await;
            let host = harness
                .store
                .add_ssh_host(
                    "old-tilde.example",
                    Some("/opt/farhelm"),
                    Some("/srv/state"),
                )
                .await
                .unwrap();
            let planted = harness
                .store
                .plant_remote_paths_for_tests(host, "~/.local/bin/farhelm", "~/state")
                .await;
            assert_eq!(planted, 1, "test premise: the pre-rule values were planted");
            let root = tempfile::tempdir().unwrap();
            let backend = FakeBackend::absent(root.path().to_path_buf());
            let service = service(&harness, backend.clone(), root.path());
            let (remote_farhelm, remote_state_dir) = if repeats_stored {
                (
                    Some("~/.local/bin/farhelm".to_string()),
                    Some("~/state".to_string()),
                )
            } else {
                (None, None)
            };
            let response = service
                .probe(ProbeRequest {
                    target: ProbeDestination::Ssh {
                        destination: "old-tilde.example".to_string(),
                        tailscale: None,
                    },
                    remote_farhelm,
                    remote_state_dir,
                    new_entry: None,
                })
                .await
                .unwrap_or_else(|error| {
                    panic!("repeats_stored={repeats_stored}: the stored row's own paths must not refuse its set up: {error:#}")
                });
            assert!(
                matches!(response, ProbeResponse::Provisionable { .. }),
                "repeats_stored={repeats_stored}: {response:?}"
            );
            assert!(
                backend.probe.lock().unwrap().is_none(),
                "repeats_stored={repeats_stored}: the host must have been probed"
            );
        }
    }

    /// A development build resolves its absent payload before directories or
    /// any other host state changes, then releases the host for another run.
    #[farhelm_testtrace::test]
    async fn no_payloads_fails_before_the_first_mutation_and_releases_the_host() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = ProvisioningService::injected(
            harness.store.clone(),
            Arc::clone(&harness.manager),
            backend.clone(),
            Arc::new(NoPayloads),
            layout(root.path()),
            PathBuf::from("/test/farhelm"),
        );

        for attempt in 0..2 {
            let response = service
                .probe(ProbeRequest {
                    target: ProbeDestination::Ssh {
                        destination: "payloads.example".to_string(),
                        tailscale: None,
                    },
                    remote_farhelm: None,
                    remote_state_dir: None,
                    new_entry: None,
                })
                .await
                .unwrap();
            let ProbeResponse::Provisionable { probe_id, .. } = response else {
                panic!("attempt {attempt} must retain a plan")
            };
            let accepted = service
                .start_add(ordinary_add(probe_id))
                .await
                .expect("the released host must admit the retry");
            let failed = wait_finished(&service, accepted.host_id).await;
            assert_eq!(failed.status, RunStatus::Failed);
            assert!(failed.steps[1].message.as_deref().is_some_and(|message| {
                message.contains(
                    "this farhelm was built from source and carries no provisioning payloads",
                )
            }));
            assert_eq!(failed.steps[0].status, StepStatus::Pending);
            assert_eq!(failed.steps[1].status, StepStatus::Failed);
            assert_ne!(
                failed.steps[1].message, failed.message,
                "only the step names the reason"
            );
            assert!(backend.operations.lock().unwrap().is_empty());
            assert!(service.memory.lock().await.busy.is_empty());
        }
    }

    /// A failed post-insert actor reconciliation rolls back only the new row,
    /// leaving the consumed confirmation recoverable through a fresh probe.
    #[farhelm_testtrace::test]
    async fn failed_registry_sync_rolls_back_a_newly_registered_host() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        let response = service
            .probe(ProbeRequest {
                target: ProbeDestination::Ssh {
                    destination: "rollback.example".to_string(),
                    tailscale: None,
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            })
            .await
            .unwrap();
        let ProbeResponse::Provisionable { probe_id, .. } = response else {
            panic!("absence must produce a plan")
        };
        service
            .fail_registry_sync
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let error = service
            .start_add(ordinary_add(probe_id))
            .await
            .expect_err("the planted reconciliation failure must surface");
        assert!(
            error
                .to_string()
                .contains("planted registry synchronization failure")
        );
        assert!(
            harness
                .store
                .list_hosts()
                .await
                .unwrap()
                .iter()
                .all(|row| row.destination.as_deref() != Some("rollback.example"))
        );
        assert!(backend.operations.lock().unwrap().is_empty());

        let retry = service
            .probe(ProbeRequest {
                target: ProbeDestination::Ssh {
                    destination: "rollback.example".to_string(),
                    tailscale: None,
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            })
            .await
            .unwrap();
        assert!(matches!(retry, ProbeResponse::Provisionable { .. }));
    }

    /// Confirming an already-registered but absent SSH host replaces stale
    /// dial coordinates with the installation paths before attachment.
    #[farhelm_testtrace::test]
    async fn confirmed_add_repairs_stale_registered_paths() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let host = harness
            .store
            .add_ssh_host(
                "stale.example",
                Some("/stale/farhelm"),
                Some("/stale/state"),
            )
            .await
            .unwrap();
        harness.manager.sync_registry().await.unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend, root.path());
        let response = service
            .probe(ProbeRequest {
                target: ProbeDestination::Ssh {
                    destination: "stale.example".to_string(),
                    tailscale: None,
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            })
            .await
            .unwrap();
        let ProbeResponse::Provisionable { probe_id, .. } = response else {
            panic!("the stopped registered host must offer recovery")
        };
        let accepted = service.start_add(ordinary_add(probe_id)).await.unwrap();
        assert_eq!(accepted.host_id, host);
        assert_eq!(
            wait_finished(&service, host).await.status,
            RunStatus::Completed
        );
        let repaired = service.host_row(host).await.unwrap();
        assert_eq!(
            repaired.remote_farhelm.as_deref(),
            root.path().join("lib/farhelm").to_str()
        );
        assert_eq!(
            repaired.remote_state_dir.as_deref(),
            root.path().join("state").to_str()
        );
    }

    /// A remote literally named `local` remains an SSH destination; transport
    /// choice comes from the request tag rather than hostname spelling.
    #[farhelm_testtrace::test]
    async fn local_hostname_does_not_alias_the_local_transport() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend, root.path());
        let response = service
            .probe(ProbeRequest {
                target: ProbeDestination::Ssh {
                    destination: "local".to_string(),
                    tailscale: None,
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            })
            .await
            .unwrap();
        let ProbeResponse::Provisionable { plan, .. } = response else {
            panic!("the absent SSH host must produce a plan")
        };
        assert!(matches!(
            plan.target.route(),
            Some(crate::access::RemoteRoute::Ssh { destination, .. }) if destination == "local"
        ));
    }

    /// UPDATE previews the installation coordinates already stored on the
    /// row and leaves both registry and host untouched until confirmation.
    #[farhelm_testtrace::test]
    async fn update_plan_uses_registered_paths_without_mutation() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let farhelm = root.path().join("custom/bin/farhelm");
        let state_dir = root.path().join("custom/state");
        let host = harness
            .store
            .add_ssh_host("custom.example", farhelm.to_str(), state_dir.to_str())
            .await
            .unwrap();
        harness.manager.sync_registry().await.unwrap();
        // The first connection records who manages the host (R-F3K7T). It must be over before the
        // rows are read, or its write would count as the plan's.
        harness.await_state(host, HostState::is_connected).await;
        let before = harness.store.list_hosts().await.unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());

        let preview = service.plan_update(host).await.unwrap();

        assert_eq!(preview.plan.farhelm_path, farhelm);
        assert_eq!(preview.plan.state_dir, state_dir);
        assert_eq!(harness.store.list_hosts().await.unwrap(), before);
        assert!(backend.operations.lock().unwrap().is_empty());
    }

    /// Update must never substitute for a container's copied-state admission,
    /// and neither must an ordinary SSH probe that names the container's stored
    /// destination, which is no SSH endpoint at all (R-EH3SH).
    /// A confirmed container can still be an interrupted first installation,
    /// whose absent coordinates must survive without even probing its image.
    #[farhelm_testtrace::test]
    async fn update_refuses_unfinished_container_before_probing() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let place = local_row(&harness).await;
        let host = harness
            .store
            .register_session_container(crate::store::NewPodmanHost {
                name: "farhelm-sess-test-unfinished-update".into(),
                recipe: "dev".into(),
                place_host: place,
                user: "ubuntu".into(),
                home: "/home/ubuntu".into(),
                uid: 1000,
            })
            .await
            .unwrap();
        harness
            .store
            .set_podman_container_id(host, &"a".repeat(64))
            .await
            .unwrap();
        let before = harness.store.list_hosts().await.unwrap();
        let row = before.iter().find(|row| row.id == host).unwrap();
        assert!(row.podman.as_ref().unwrap().container_id.is_some());
        assert!(row.remote_farhelm.is_none() && row.remote_state_dir.is_none());
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());

        let update = service.plan_update(host).await.unwrap_err();
        let probe = service
            .probe(ProbeRequest {
                target: ProbeDestination::Ssh {
                    destination: row.destination.clone().unwrap(),
                    tailscale: None,
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            })
            .await
            .unwrap_err();

        for refusal in [update, probe] {
            assert!(
                refusal
                    .to_string()
                    .contains("Setup for this container hasn't finished"),
                "{refusal:#}"
            );
        }
        assert_eq!(backend.probes.load(std::sync::atomic::Ordering::SeqCst), 0);
        assert!(backend.operations.lock().unwrap().is_empty());
        assert_eq!(harness.store.list_hosts().await.unwrap(), before);
    }

    /// A floor refusal must describe the answering installation without
    /// treating a shared binary directory as disposable Farhelm state.
    /// Missing data coordinates stay unknown, and remote controls remain
    /// escaped text rather than changing a terminal's rendering.
    #[farhelm_testtrace::test]
    fn upgrade_floor_advice_preserves_shared_directories_and_unknown_data() {
        for program in [
            Path::new("/home/fixture/.local/lib/farhelm/farhelm"),
            Path::new("/opt/shared/bin/farhelm"),
        ] {
            let data = Path::new("/srv/farhelm-data");
            let text = service::upgrade_floor_refusal("0.9.0", "1.0.0", program, Some(data))
                .expect("the literal source is below the literal floor");
            assert!(text.contains(&crate::manager::peer_text(program.to_str().unwrap())));
            assert!(text.contains(&crate::manager::peer_text(data.to_str().unwrap())));
            assert!(text.contains("only if that folder is dedicated to Farhelm"));
            assert!(text.contains("remove only the Farhelm-owned files"));
            assert!(text.contains("do not delete the shared parent folder"));
            assert!(text.contains("only if you accept losing"));
        }
        let program = Path::new("/opt/shared/\u{1b}[31mfarhelm");
        let text = service::upgrade_floor_refusal("0.9.0", "1.0.0", program, None).unwrap();
        assert!(text.contains(&crate::manager::peer_text(program.to_str().unwrap())));
        assert!(!text.contains('\u{1b}'));
        assert!(text.contains("did not report its data folder"));
        assert!(!text.contains("Its data folder is"));
    }

    /// The commands must be usable on the host, even before OS inspection.
    /// Only Farhelm can introduce a new instruction. At confirmation the
    /// app keeps the steps on separate lines while logs get one line.
    #[farhelm_testtrace::test]
    fn upgrade_floor_commands_and_steps_survive_confirmation() {
        let refusal = service::upgrade_floor_refusal(
            "0.9.0",
            "1.0.0",
            Path::new("/opt/bin/\n5. forged"),
            Some(Path::new("/srv/data\r\n6. forged")),
        )
        .unwrap();
        let lines: Vec<_> = refusal.lines().collect();
        assert_eq!(lines.len(), 7, "{refusal}");
        assert!(lines[0].contains("oldest version this Farhelm can update from is 1.0.0"));
        assert!(lines[1].starts_with("1. "));
        assert_eq!(
            lines[2],
            "Linux: systemctl --user disable --now farhelm-supervisor.service"
        );
        assert_eq!(
            lines[3],
            r#"macOS: launchctl bootout "user/$(id -u)/io.farhelm.supervisor""#
        );
        assert!(!refusal.contains("gui/"));
        assert!(lines[4].starts_with("2. ") && lines[4].contains(r"/opt/bin/\n5. forged"));
        assert!(lines[5].starts_with("3. ") && lines[5].contains(r"/srv/data\r\n6. forged"));
        assert!(lines[6].starts_with("4. "));

        let failure = service::changed_update_target(refusal.clone());
        let app = failure.rendered_for_app();
        assert!(app.ends_with(&format!("\n{refusal}")));
        assert_eq!(failure.rendered(), app.replace('\n', " "));
    }

    /// Update refuses a below-floor source on both protocol paths, first
    /// while planning and again for the exact admitted run at confirmation.
    /// A host can change between those probes, so the second refusal must
    /// name the newly observed coordinates without saving them or mutating
    /// the host. Literal policy inputs survive future production floor raises.
    #[farhelm_testtrace::test]
    async fn update_refuses_a_host_below_its_upgrade_floor() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let registered_program = root.path().join("registered/bin/farhelm");
        let registered_data = root.path().join("registered/data");
        let host = harness
            .store
            .add_ssh_host(
                "floor.example",
                registered_program.to_str(),
                registered_data.to_str(),
            )
            .await
            .unwrap();
        harness.manager.sync_registry().await.unwrap();
        // As in the test above: the first connection's own write must be over.
        harness.await_state(host, HostState::is_connected).await;
        let before = harness.store.list_hosts().await.unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let mut service = service(&harness, backend.clone(), root.path());
        Arc::get_mut(&mut service)
            .expect("the fresh injected service has no other owners")
            .upgrade_floor = "1.0.0";
        *service.helm_build_override.lock().unwrap() = Some("2.0.0".to_string());
        let observed_program = root.path().join("observed/shared/bin/farhelm");
        let observed_data = root.path().join("observed/data");
        assert_ne!(registered_program, observed_program);
        assert_ne!(registered_data, observed_data);
        let observe = |skewed: bool, build: &str, program: &Path, data: &Path| {
            Some(Ok(if skewed {
                ProbeObservation::SkewedSupervisor {
                    database_schema: None,
                    peer_build: build.to_string(),
                    dial_farhelm: program.to_path_buf(),
                    dial_state_dir: Some(data.to_path_buf()),
                }
            } else {
                ProbeObservation::Supervisor {
                    database_schema: None,
                    build_version: build.to_string(),
                    host_identity: None,
                    dial_farhelm: program.to_path_buf(),
                    dial_state_dir: Some(data.to_path_buf()),
                }
            }))
        };
        for skewed in [false, true] {
            *backend.probe.lock().unwrap() =
                observe(skewed, "0.9.0", &observed_program, &observed_data);
            let error = service
                .plan_update(host)
                .await
                .expect_err("the source is too old");
            assert!(matches!(
                error.downcast_ref::<http::ProvisioningRequestError>(),
                Some(http::ProvisioningRequestError::Refused(_))
            ));
            let text = format!("{error:#}");
            for expected in [
                "0.9.0",
                "1.0.0",
                "stop its Farhelm supervisor service",
                observed_program.to_str().unwrap(),
                observed_data.to_str().unwrap(),
                "Remove the host from Farhelm and set it up again",
            ] {
                assert!(text.contains(expected), "{expected}: {text}");
            }
            assert!(
                !text.contains(registered_program.to_str().unwrap()),
                "{text}"
            );
            assert!(backend.operations.lock().unwrap().is_empty());
            assert_eq!(harness.store.list_hosts().await.unwrap(), before);

            for build in [
                "1.0.0",
                "1.1.0",
                "0.0.0-unreleased",
                "0.0.0-other+build",
                "unknown",
                "",
            ] {
                *backend.probe.lock().unwrap() =
                    observe(skewed, build, &observed_program, &observed_data);
                service
                    .plan_update(host)
                    .await
                    .unwrap_or_else(|error| panic!("{build:?}, skewed={skewed}: {error:#}"));
            }
            *backend.probe.lock().unwrap() =
                observe(skewed, "1.0.0", &observed_program, &observed_data);
            let preview = service
                .plan_update(host)
                .await
                .expect("the floor itself plans");
            assert_eq!(preview.plan.farhelm_path, observed_program);
            assert_eq!(preview.plan.state_dir, observed_data);
            assert_eq!(harness.store.list_hosts().await.unwrap(), before);
            let changed_program = root.path().join("changed/shared/bin/farhelm");
            let changed_data = root.path().join("changed/data");
            assert_ne!(changed_program, observed_program);
            assert_ne!(changed_data, observed_data);
            *backend.probe.lock().unwrap() =
                observe(skewed, "0.9.0", &changed_program, &changed_data);
            let accepted = service
                .start_update(
                    host,
                    ProvisionRequest {
                        probe_id: preview.probe_id,
                    },
                )
                .await
                .expect("the admitted run rechecks its source");
            // An earlier failed run can still occupy the published view.
            // Wait for this acceptance's identity, not any terminal status.
            let view = tokio::time::timeout(Duration::from_secs(5), async {
                loop {
                    let view = service.view(host).await.unwrap();
                    if view.run_id.as_deref() == Some(accepted.run_id.as_str())
                        && matches!(view.status, RunStatus::Completed | RunStatus::Failed)
                    {
                        break view;
                    }
                    tokio::task::yield_now().await;
                }
            })
            .await
            .unwrap_or_else(|_| panic!("accepted run {} did not finish", accepted.run_id));
            assert_eq!(view.status, RunStatus::Failed);
            let message = view.message.unwrap_or_default();
            for expected in [
                "oldest version this Farhelm can update from is 1.0.0",
                "\n1. ",
                changed_program.to_str().unwrap(),
                changed_data.to_str().unwrap(),
            ] {
                assert!(message.contains(expected), "{expected}: {message}");
            }
            assert!(!message.contains("host stderr"), "{message}");
            assert!(backend.operations.lock().unwrap().is_empty());
            assert_eq!(harness.store.list_hosts().await.unwrap(), before);
        }
    }

    /// Update refuses a host whose supervisor database schema is newer than
    /// the one this helm's supervisor opens, at planning and at confirmation.
    ///
    /// Why it matters: a development build ranks below every release, so a
    /// release helm updating a host back from one passes the version check.
    /// If that build migrated the host's database forward, the supervisor
    /// Update installs refuses it and restarts forever, and the host stays
    /// unreachable until the development build is put back. Specified: a
    /// release helm planning against a development-build host, on the
    /// current protocol or a skewed one, refuses when the reported schema is
    /// higher than its own, naming the schema and the way out, and plans when
    /// it is equal or unreported; a plan made while the schema was equal is
    /// refused at confirmation on either protocol path once it is higher,
    /// before anything is installed. That refusal is the helm's own message,
    /// not quoted or attributed to the host's stderr.
    #[farhelm_testtrace::test]
    async fn update_refuses_a_host_whose_database_schema_is_newer() {
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh("schema.example", HostScript::default())
            .await;
        let harness = builder.start().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        *service.helm_build_override.lock().unwrap() = Some("1.0.0".to_string());
        let ours = farhelm_proto::SUPERVISOR_SCHEMA_VERSION;
        let observe = |skewed: bool, database_schema: Option<i64>| {
            let (dial_farhelm, dial_state_dir) =
                (root.path().join("farhelm"), Some(root.path().join("state")));
            let build = "0.0.0-unreleased".to_string();
            Some(Ok(if skewed {
                ProbeObservation::SkewedSupervisor {
                    peer_build: build,
                    dial_farhelm,
                    dial_state_dir,
                    database_schema,
                }
            } else {
                ProbeObservation::Supervisor {
                    build_version: build,
                    host_identity: None,
                    dial_farhelm,
                    dial_state_dir,
                    database_schema,
                }
            }))
        };

        for skewed in [false, true] {
            for (schema, refused) in [(Some(ours + 1), true), (Some(ours), false), (None, false)] {
                *backend.probe.lock().unwrap() = observe(skewed, schema);
                let planned = service.plan_update(host).await;
                if refused {
                    let text = format!("{:#}", planned.expect_err("a newer schema must refuse"));
                    assert!(text.contains(&format!("schema {}", ours + 1)), "{text}");
                    assert!(
                        text.contains("at least as new"),
                        "names the way out: {text}"
                    );
                } else {
                    planned.unwrap_or_else(|error| panic!("{schema:?} must plan: {error:#}"));
                }
            }
        }

        // Planning cannot vouch for a later confirmation: the host can move
        // past this build's schema while the prepared update waits.
        for skewed in [false, true] {
            *backend.probe.lock().unwrap() = observe(skewed, Some(ours));
            let preview = service
                .plan_update(host)
                .await
                .expect("an equal schema plans");
            *backend.probe.lock().unwrap() = observe(skewed, Some(ours + 1));
            let accepted = service
                .start_update(
                    host,
                    ProvisionRequest {
                        probe_id: preview.probe_id,
                    },
                )
                .await
                .expect("the confirmation is accepted and revalidated in the run");
            let view = wait_finished(&service, accepted.host_id).await;
            assert_eq!(view.status, RunStatus::Failed);
            let message = view.message.unwrap_or_default();
            assert!(
                message.contains(&format!("schema {}", ours + 1)),
                "{message}"
            );
            assert!(!message.contains("host stderr"), "{message}");
            assert!(
                backend.operations.lock().unwrap().is_empty(),
                "nothing was installed"
            );
        }
    }

    /// Update refuses a host whose supervisor runs a newer farhelm than this
    /// helm, at planning and again at confirmation, naming both versions.
    ///
    /// Why it matters: Update installs this helm's own build, so on a newer
    /// host it was a downgrade. An older supervisor refuses a database written
    /// with a newer schema and its unit keeps restarting, leaving the host
    /// unreachable until the newer build is reinstalled by hand (R-V0PFN:
    /// Update never downgrades a host). Specified: a plan against a host
    /// reporting a newer build, on the current protocol or a skewed one, is
    /// refused with both versions in the message; a plan made while the
    /// host was older is refused at confirmation if the host has meanwhile
    /// become newer.
    #[farhelm_testtrace::test]
    async fn update_refuses_a_host_running_a_newer_farhelm() {
        let newer = "999.0.0".to_string();
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh(
                "newer.example",
                HostScript {
                    identity: Some("recorded-identity".to_string()),
                    ..HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness
            .await_refreshed_as(host, "recorded-identity", 0)
            .await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::skewed(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        // A release helm: a development build never calls a host newer.
        *service.helm_build_override.lock().unwrap() = Some("1.0.0".to_string());

        for observation in [
            ProbeObservation::Supervisor {
                database_schema: None,
                build_version: newer.clone(),
                host_identity: Some("recorded-identity".to_string()),
                dial_farhelm: root.path().join("farhelm"),
                dial_state_dir: Some(root.path().join("state")),
            },
            ProbeObservation::SkewedSupervisor {
                database_schema: None,
                peer_build: newer.clone(),
                dial_farhelm: root.path().join("farhelm"),
                dial_state_dir: Some(root.path().join("state")),
            },
        ] {
            *backend.probe.lock().unwrap() = Some(Ok(observation));
            let refusal = service
                .plan_update(host)
                .await
                .expect_err("a newer host must not be planned for update");
            let text = format!("{refusal:#}");
            assert!(
                text.contains(&newer) && text.contains("1.0.0"),
                "the refusal names both versions: {text}"
            );
            assert!(text.contains("never installs an older version"), "{text}");
        }

        // Planned while the host was older, confirmed after it became newer.
        *backend.probe.lock().unwrap() = Some(Ok(ProbeObservation::SkewedSupervisor {
            database_schema: None,
            peer_build: "0.9.0".to_string(),
            dial_farhelm: root.path().join("farhelm"),
            dial_state_dir: Some(root.path().join("state")),
        }));
        let preview = service
            .plan_update(host)
            .await
            .expect("an older host plans");
        *backend.probe.lock().unwrap() = Some(Ok(ProbeObservation::SkewedSupervisor {
            database_schema: None,
            peer_build: newer.clone(),
            dial_farhelm: root.path().join("farhelm"),
            dial_state_dir: Some(root.path().join("state")),
        }));
        let accepted = service
            .start_update(
                host,
                ProvisionRequest {
                    probe_id: preview.probe_id,
                },
            )
            .await
            .expect("the confirmation is accepted and revalidated in the run");
        let view = wait_finished(&service, accepted.host_id).await;
        assert_eq!(
            view.status,
            RunStatus::Failed,
            "the run refuses at revalidation"
        );
        let message = view.message.unwrap_or_default();
        assert!(
            message.contains(&newer) && message.contains("newer"),
            "the run's failure says why: {message}"
        );
        assert!(
            backend.operations.lock().unwrap().is_empty(),
            "nothing was installed on the newer host"
        );
    }

    /// An uninstall whose confirming request is dropped while it waits for the
    /// host's provisioning lock still runs, and does not leave the host busy.
    ///
    /// Why it matters: starting a run marks the host busy and then waits for
    /// the lock before spawning the run that clears the mark, all on the
    /// request's task. A dropped request in that window left the host refusing
    /// every later setup or update as busy until the helm restarted
    /// (R-S6GA7). An Update's confirmation
    /// no longer waits for the lock
    /// (`a_manual_update_confirmation_refuses_at_once_while_the_host_lock_is_held`),
    /// so an uninstall's, which still does, carries this case. Update keeps the
    /// same owned task, unexercised here: its claim is still followed by awaits
    /// before the run is spawned (the host row's read), and a request dropped
    /// there would leave the host busy; a test of that window would need a
    /// gate inside it, which nothing offers today. Specified: with
    /// the provisioning lock held, a confirmation is issued and its waiter
    /// dropped once the host shows busy; after the lock is released the run
    /// completes and forgets the host.
    #[farhelm_testtrace::test]
    async fn a_dropped_uninstall_confirmation_still_runs_and_clears_busy() {
        let (harness, host, _root, _backend, service) = uninstall_fixture(Vec::new(), false).await;
        let preview = service.plan_uninstall(host).await.unwrap();
        let held = harness.manager.host_provision_lock(host).await;
        let waiter = tokio::spawn({
            let service = Arc::clone(&service);
            async move {
                service
                    .start_uninstall(
                        host,
                        ProvisionRequest {
                            probe_id: preview.probe_id,
                        },
                    )
                    .await
            }
        });
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(5);
        while !service.memory.lock().await.busy.contains(&host) {
            assert!(
                tokio::time::Instant::now() < deadline,
                "test premise: the confirmation must mark the host busy"
            );
            // sleep-ok: poll for the confirmation to reach its busy mark.
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
        waiter.abort();
        let _ = waiter.await;
        drop(held);

        wait_forgotten(&harness, &service, host).await;
        assert!(!service.memory.lock().await.busy.contains(&host));
    }

    /// A manual Update's confirmation refuses at once as busy while another
    /// operation holds the host's provisioning lock, and leaves nothing behind.
    ///
    /// Why it matters: a Tensorlake host's Suspend, Resume or removal can hold
    /// that lock for minutes, and a confirmation that waited for it kept the
    /// GUI's request open that long; the refusal tells the user to choose
    /// Update again, as a busy sandbox's setup rerun does. The automatic
    /// update still waits for the lock
    /// (`accepted_automatic_run_outlives_listener_cancellation`). Specified:
    /// with a failed earlier Update retained and the lock held, the
    /// confirmation answers without waiting with a refusal saying the host is
    /// busy and to choose Update again; the host is not left busy and the
    /// earlier failed run is still its run (so its Re-run stays offered);
    /// once the lock is free, a new plan's confirmation runs to completion.
    /// The automatic update's retry record needs no check of its own: every
    /// path that changes it also replaces or removes the host's run.
    #[farhelm_testtrace::test]
    async fn a_manual_update_confirmation_refuses_at_once_while_the_host_lock_is_held() {
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh(
                "held.example",
                HostScript {
                    identity: Some("recorded-identity".to_string()),
                    ..HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness
            .await_refreshed_as(host, "recorded-identity", 0)
            .await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::skewed(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        let preview = service.plan_update(host).await.unwrap();
        *backend.probe.lock().unwrap() = Some(Ok(ProbeObservation::SkewedSupervisor {
            database_schema: None,
            peer_build: "0.1.1-old".to_string(),
            dial_farhelm: root.path().join("farhelm"),
            dial_state_dir: Some(root.path().join("state")),
        }));

        // A failed earlier Update, as the GUI shows it with its Re-run.
        let earlier = ProvisioningView {
            host_id: host,
            run_id: Some("earlier-update".into()),
            operation: Some(ProvisioningOperation::Update),
            status: RunStatus::Failed,
            steps: Vec::new(),
            message: Some("disk full".into()),
            outcome_unknown: false,
            duplicate_identity: None,
        };
        service.insert_run_for_test(earlier.clone()).await;
        let held = harness.manager.host_provision_lock(host).await;
        let refused = tokio::time::timeout(
            Duration::from_secs(5),
            service.start_update(
                host,
                ProvisionRequest {
                    probe_id: preview.probe_id,
                },
            ),
        )
        .await
        .expect("the confirmation answers without waiting for the lock")
        .expect_err("the confirmation is refused while the lock is held");
        let text = refusal_text(refused);
        assert!(text.contains("busy with another operation"), "{text}");
        assert!(text.contains("choose Update again"), "{text}");
        {
            let memory = service.memory.lock().await;
            assert!(
                !memory.busy.contains(&host),
                "the refusal left the host busy"
            );
            assert_eq!(
                memory.runs.get(&host),
                Some(&earlier),
                "the earlier failed run is still the host's"
            );
        }
        drop(held);

        let retry = service.plan_update(host).await.unwrap();
        service
            .start_update(
                host,
                ProvisionRequest {
                    probe_id: retry.probe_id,
                },
            )
            .await
            .unwrap();
        assert_eq!(
            wait_finished(&service, host).await.status,
            RunStatus::Completed
        );
    }

    /// A completed hello must confirm the recorded host at both Update
    /// boundaries. Missing and changed identities have different remedies.
    #[farhelm_testtrace::test]
    async fn update_refuses_missing_identity_at_planning_and_confirmation() {
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh(
                "update-identity.example",
                HostScript {
                    identity: Some("recorded-identity".into()),
                    ..HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness
            .await_refreshed_as(host, "recorded-identity", 0)
            .await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::supervisor(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        let report_identity = |identity: Option<&str>| {
            *backend.probe.lock().unwrap() = Some(Ok(ProbeObservation::Supervisor {
                build_version: "test-build".into(),
                database_schema: None,
                host_identity: identity.map(str::to_owned),
                dial_farhelm: root.path().join("farhelm"),
                dial_state_dir: Some(root.path().join("state")),
            }));
        };

        report_identity(None);
        let refusal = refusal_text(
            service
                .plan_update(host)
                .await
                .expect_err("unverified Update"),
        );
        let lead = "Farhelm can't update this host until its host ID is verified.";
        assert!(refusal.contains(lead), "{refusal}");
        assert!(refusal.contains("without an identity"), "{refusal}");
        assert!(
            refusal.contains("wait") || refusal.contains("Wait"),
            "{refusal}"
        );
        assert!(
            refusal.contains("change this entry's destination"),
            "{refusal}"
        );

        for reported in [None, Some("different-identity")] {
            report_identity(Some("recorded-identity"));
            let preview = service
                .plan_update(host)
                .await
                .expect("verified Update plans");
            report_identity(reported);
            service
                .start_update(
                    host,
                    ProvisionRequest {
                        probe_id: preview.probe_id,
                    },
                )
                .await
                .unwrap();
            let run = wait_finished(&service, host).await;
            assert_eq!(run.status, RunStatus::Failed, "{run:?}");
            let text = run.message.expect("Update gives a remedy");
            match reported {
                None => {
                    assert!(text.contains(lead), "{text}");
                    assert!(text.contains("without an identity"), "{text}");
                    assert!(text.contains("reports its identity again"), "{text}");
                }
                Some(identity) => {
                    assert!(
                        text.contains(&format!(
                            "it now reports host ID {} instead of the expected {}",
                            crate::manager::peer_text(identity),
                            crate::manager::peer_text("recorded-identity"),
                        )),
                        "{text}"
                    );
                    // Planning again would be refused too, so the way out has to be named.
                    assert!(text.contains("Choose Adopt or fix"), "{text}");
                    assert!(!text.contains("host stderr"), "{text}");
                }
            }
            assert!(
                backend.operations.lock().unwrap().is_empty(),
                "no host actions ran"
            );
        }
    }

    /// UPDATE against a skewed supervisor — the host left behind by a
    /// protocol bump — must plan and execute, with the recorded identity
    /// carried forward unverified rather than treated as a mismatch: a
    /// supervisor that old may report no identity, so demanding a match
    /// would make the one host UPDATE exists for permanently un-updatable
    /// (R-DMXPN).
    /// The plan targets the dial coordinates the skewed probe resolved, and
    /// the run completes end to end (plan → confirm-time revalidation, which
    /// sees the host STILL skewed → execution). Regression test for the
    /// 2026-09-01 field failure where the skew refusal aborted planning as
    /// a probe error.
    #[farhelm_testtrace::test]
    async fn update_plans_and_executes_against_a_skewed_supervisor() {
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh(
                "skewed.example",
                HostScript {
                    identity: Some("recorded-identity".to_string()),
                    ..HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        // A recorded identity is the interesting precondition: it is what a
        // naive "identity must match" rule would wrongly compare against
        // the skewed probe's nothing.
        harness
            .await_refreshed_as(host, "recorded-identity", 0)
            .await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::skewed(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());

        let preview = service.plan_update(host).await.unwrap();
        assert_eq!(preview.plan.farhelm_path, root.path().join("farhelm"));
        assert_eq!(preview.plan.state_dir, root.path().join("state"));
        assert!(
            backend.operations.lock().unwrap().is_empty(),
            "planning must not mutate the host"
        );

        // A clean Update must clear advice left by a previous installation.
        harness
            .store
            .save_provisioning_warning(host, ProvisioningOperation::Add, vec!["old command".into()])
            .await
            .unwrap();
        assert!(
            harness
                .store
                .provisioning_warnings()
                .await
                .unwrap()
                .contains_key(&host)
        );
        // Confirmation still sees a skewed host. The Update hasn't run yet.
        *backend.probe.lock().unwrap() = Some(Ok(ProbeObservation::SkewedSupervisor {
            database_schema: None,
            peer_build: "0.1.1-old".to_string(),
            dial_farhelm: root.path().join("farhelm"),
            dial_state_dir: Some(root.path().join("state")),
        }));
        service
            .start_update(
                host,
                ProvisionRequest {
                    probe_id: preview.probe_id,
                },
            )
            .await
            .unwrap();
        assert_eq!(
            wait_finished(&service, host).await.status,
            RunStatus::Completed
        );
        assert!(
            !backend.operations.lock().unwrap().is_empty(),
            "the update run must actually execute its plan"
        );
        assert!(
            !harness
                .store
                .provisioning_warnings()
                .await
                .unwrap()
                .contains_key(&host),
            "a clean Update clears earlier warnings"
        );
        let row = harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        assert_eq!(
            row.host_identity.as_deref(),
            Some("recorded-identity"),
            "an unverifiable skewed probe must neither clear nor replace the recorded identity"
        );
    }

    /// Run UPDATE against `host` through to the end, the way an outdated
    /// host's update is planned and confirmed, and return the finished run.
    /// Both probes find a skewed supervisor if the host `answers`, and
    /// nothing if it doesn't. What the helm sees when the attach
    /// step reconnects is whatever the fleet script says by then;
    /// `on_operation` can change it at a chosen step.
    async fn run_update_to_the_end(
        harness: &Harness,
        host: HostId,
        root: &std::path::Path,
        answers: bool,
        on_operation: Option<OperationHook>,
    ) -> ProvisioningView {
        let observation = || {
            Some(Ok(if answers {
                ProbeObservation::SkewedSupervisor {
                    database_schema: None,
                    peer_build: "0.1.1-old".to_string(),
                    dial_farhelm: root.join("farhelm"),
                    dial_state_dir: Some(root.join("state")),
                }
            } else {
                ProbeObservation::Absent
            }))
        };
        let backend = FakeBackend::absent(root.to_path_buf());
        *backend.probe.lock().unwrap() = observation();
        *backend.on_operation.lock().unwrap() = on_operation;
        let service = service(harness, backend.clone(), root);
        let preview = service.plan_update(host).await.unwrap();
        *backend.probe.lock().unwrap() = observation();
        service
            .start_update(
                host,
                ProvisionRequest {
                    probe_id: preview.probe_id,
                },
            )
            .await
            .unwrap();
        wait_finished(&service, host).await
    }

    /// Updating a host the helm currently holds as protocol-skewed completes
    /// once the new supervisor speaks the right protocol: the skew refusal
    /// the host held BEFORE the attach step never stops that step.
    ///
    /// Why it matters: the attach step now stops early when the helm refuses
    /// the supervisor it just installed. An outdated host's update is the
    /// main reason to run UPDATE at all, and its pre-update skew is still
    /// published when the step starts; if that stale refusal counted, every
    /// such update would fail at once. Specified: the far side keeps the old
    /// protocol until the run's own supervisor restart, which is when the
    /// script switches to the current one (as a real update's new binary
    /// would), and the run completes.
    ///
    /// Switching at the restart step rather than before the run is what
    /// keeps the premise reliable: every dial before that step, whatever
    /// caused it, still sees the old protocol and can only republish the
    /// stale refusal. The row is registered with the install paths the
    /// update's probe reports, so the run has no reason to rewrite them
    /// either.
    ///
    /// The install also reports an identity throughout: the incompatible
    /// hello must leave it unrecorded, and the update's compatible attach
    /// must record it before completion. This is the first-contact case
    /// that the host row must keep following rather than treating the newly
    /// learned identity as a different install.
    #[farhelm_testtrace::test]
    async fn updating_a_skewed_host_is_not_stopped_by_its_old_refusal() {
        let root = tempfile::tempdir().unwrap();
        let farhelm = root.path().join("farhelm").display().to_string();
        let state_dir = root.path().join("state").display().to_string();
        let identity = "identity-learned-after-skew-update";
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh_at(
                "outdated.example",
                Some(&farhelm),
                Some(&state_dir),
                HostScript {
                    protocol: farhelm_proto::PROTOCOL_VERSION - 1,
                    identity: Some(identity.to_string()),
                    ..HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        // This test owns the manual update. An older protocol also qualifies for the default-on listener.
        harness.state._automatic_updates.stop();
        harness
            .manager
            .wait_for_state(host, |state| matches!(state, HostState::VersionSkew { .. }))
            .await
            .expect("actor is running");
        let before = harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .expect("the skewed host is registered");
        assert_eq!(
            before.host_identity, None,
            "an incompatible hello must not establish the install's identity"
        );

        let fleet = Arc::clone(&harness.fleet);
        let manager = Arc::clone(&harness.manager);
        let premise = Arc::new(Mutex::new(None));
        let premise_seen = Arc::clone(&premise);
        let finished = run_update_to_the_end(
            &harness,
            host,
            root.path(),
            true,
            Some((
                "restart-supervisor",
                Box::new(move || {
                    *premise_seen.lock().unwrap() = manager.state(host);
                    fleet.edit(host, |script| {
                        script.protocol = farhelm_proto::PROTOCOL_VERSION;
                    });
                }),
            )),
        )
        .await;
        assert!(
            matches!(
                *premise.lock().unwrap(),
                Some(HostState::VersionSkew { .. })
            ),
            "test premise: the stale refusal was published when the new supervisor came up: {:?}",
            premise.lock().unwrap()
        );
        assert_eq!(
            finished.status,
            RunStatus::Completed,
            "the update must attach to the fixed supervisor: {:?}",
            finished.message
        );
        let after = harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .expect("the updated host remains registered");
        assert_eq!(
            after.host_identity.as_deref(),
            Some(identity),
            "the update's first compatible attach must durably record the identity"
        );
        let connected = harness.manager.state(host);
        assert!(
            matches!(
                &connected,
                Some(HostState::Connected { identity: reported, .. })
                    if reported.as_deref() == Some(identity)
            ),
            "the completed update must have connected the newly identified install: {connected:?}"
        );
    }

    /// Store who manages `host`, as an earlier dial of the current row would have.
    async fn record_manager(store: &HelmStore, host: HostId, manager: KnownManager) {
        let rows = store.list_hosts().await.unwrap();
        let row = rows.iter().find(|row| row.id == host).unwrap();
        let dialed = DialedAs::of(row);
        assert!(
            store
                .record_host_manager(host, &dialed, manager)
                .await
                .unwrap()
        );
    }

    /// Why: a host on another protocol version is out of reach until it is updated, and the
    /// record that another Farhelm manages it only keeps *automatic* updates away. A user who
    /// has read whose host it is must still be able to update it (R-67TBP), or it could never be
    /// used from here again.
    ///
    /// Specified: with another Farhelm recorded, the scan leaves the host alone, and the user's
    /// Update goes through to the end, both while the host answers with its old protocol and
    /// when nothing answers there, at planning or at confirmation. The scripted host has no
    /// owner of its own after the update, so it lets this Farhelm in, and that connection makes
    /// it this Farhelm's. One that still has another owner would refuse instead (R-QPEP8).
    #[farhelm_testtrace::test]
    async fn a_user_can_update_a_skewed_host_that_another_farhelm_manages() {
        for reachable in [true, false] {
            let (builder, host) = FleetBuilder::new()
                .await
                .ssh(
                    "shared.example",
                    HostScript {
                        reachable,
                        protocol: farhelm_proto::PROTOCOL_VERSION - 1,
                        ..HostScript::default()
                    },
                )
                .await;
            record_manager(builder.store(), host, KnownManager::Other("ab12".into())).await;
            let harness = builder.start().await;
            harness.state._automatic_updates.stop();
            harness
                .await_state(host, |state| match state {
                    HostState::VersionSkew { known_manager, .. } => {
                        reachable && *known_manager == Some(KnownManager::Other("ab12".into()))
                    }
                    HostState::Unreachable { .. } => !reachable,
                    _ => false,
                })
                .await;
            let root = tempfile::tempdir().unwrap();
            let idle = service(
                &harness,
                FakeBackend::skewed(root.path().to_path_buf()),
                root.path(),
            );
            let mut attempted = HashMap::new();
            idle.scan_automatic_updates(&mut attempted).await.unwrap();
            assert!(attempted.is_empty(), "answering: {reachable}");

            let fleet = Arc::clone(&harness.fleet);
            let finished = run_update_to_the_end(
                &harness,
                host,
                root.path(),
                reachable,
                Some((
                    "restart-supervisor",
                    Box::new(move || {
                        fleet.edit(host, |script| {
                            script.reachable = true;
                            script.protocol = farhelm_proto::PROTOCOL_VERSION;
                        });
                    }),
                )),
            )
            .await;
            assert_eq!(
                finished.status,
                RunStatus::Completed,
                "answering: {reachable}: {:?}",
                finished.message
            );
            let rows = harness.store.list_hosts().await.unwrap();
            assert_eq!(
                rows.iter()
                    .find(|row| row.id == host)
                    .unwrap()
                    .known_manager,
                Some(KnownManager::ThisFarhelm)
            );
        }
    }

    /// Why: an entry can leave out where Farhelm is on the host, and Update stores the paths it
    /// found before it installs anything. That names the same supervisor, so it must not count
    /// as pointing the entry elsewhere: the record of an earlier connection would be gone, and
    /// after a failed automatic update no later one would ever run (R-F3K7T, R-39HEM).
    ///
    /// Specified: an Update of a skewed host that this Farhelm manages, with no paths stored,
    /// stores them and then fails. The host is still known to be this Farhelm's.
    #[farhelm_testtrace::test]
    async fn a_failed_first_update_keeps_who_manages_the_host() {
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh(
                "no-paths.example",
                HostScript {
                    build: "1.0.0".into(),
                    protocol: farhelm_proto::PROTOCOL_VERSION - 1,
                    ..HostScript::default()
                },
            )
            .await;
        record_manager(builder.store(), host, KnownManager::ThisFarhelm).await;
        let harness = builder.start().await;
        harness.state._automatic_updates.stop();
        let skewed = |state: &HostState| matches!(state, HostState::VersionSkew { .. });
        harness.await_state(host, skewed).await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::skewed(root.path().to_path_buf());
        *backend.fail.lock().unwrap() = Some("restart-supervisor".into());
        let service = service(&harness, backend.clone(), root.path());
        // A release build below 1.0.0 would refuse to downgrade the scripted host
        // before storing either path. Give the helm a newer build in this test.
        *service.helm_build_override.lock().unwrap() = Some("2.0.0".into());
        // A failed Update cannot certify that an earlier warning is fixed.
        harness
            .store
            .save_provisioning_warning(host, ProvisioningOperation::Add, vec!["old command".into()])
            .await
            .unwrap();
        let warnings = harness.store.provisioning_warnings().await.unwrap();
        assert!(warnings.contains_key(&host));
        let preview = service.plan_update(host).await.unwrap();
        *backend.probe.lock().unwrap() = Some(Ok(ProbeObservation::SkewedSupervisor {
            database_schema: None,
            peer_build: "1.0.0".to_string(),
            dial_farhelm: root.path().join("farhelm"),
            dial_state_dir: Some(root.path().join("state")),
        }));
        service
            .start_update(
                host,
                ProvisionRequest {
                    probe_id: preview.probe_id,
                },
            )
            .await
            .unwrap();
        let finished = wait_finished(&service, host).await;
        assert_eq!(finished.status, RunStatus::Failed, "{:?}", finished.message);
        assert_eq!(
            harness.store.provisioning_warnings().await.unwrap(),
            warnings
        );

        let rows = harness.store.list_hosts().await.unwrap();
        let row = rows.iter().find(|row| row.id == host).unwrap();
        assert!(
            row.remote_farhelm.is_some() && row.remote_state_dir.is_some(),
            "premise: the update stored both paths"
        );
        assert_eq!(row.known_manager, Some(KnownManager::ThisFarhelm));
    }

    /// When the helm refuses the supervisor an UPDATE just installed, the
    /// run fails at once with that refusal and its remedy, for each of the
    /// four ways a supervisor can answer and still be refused.
    ///
    /// Why it matters: the attach step used to recognize only success, so a
    /// refused supervisor (another protocol version, a reinstalled machine's
    /// new identity, no identity, another entry's identity) held the host
    /// busy for the full 30 seconds and then failed as "timed out", while
    /// the hosts panel already showed the real reason. Specified: each
    /// refusal ends the run as failed, with a message naming it, not
    /// labeled as host stderr, and not the timeout. The run must finish
    /// inside `wait_finished`'s few seconds, which the 30-second timeout
    /// could not; no elapsed time is asserted beyond that.
    #[farhelm_testtrace::test]
    async fn a_refused_supervisor_fails_the_update_with_the_refusal() {
        struct Case {
            name: &'static str,
            refuse: fn(&mut HostScript),
            expect: &'static [&'static str],
        }
        let cases = [
            Case {
                name: "skew",
                refuse: |script| script.protocol = farhelm_proto::PROTOCOL_VERSION + 1,
                expect: &["protocol version mismatch", "\"9.9.9-new\""],
            },
            Case {
                name: "mismatch",
                refuse: |script| script.identity = Some("reinstalled-identity".to_string()),
                expect: &[
                    "reports identity \"reinstalled-identity\"",
                    "adopt the identity or fix the destination",
                ],
            },
            Case {
                name: "unverified",
                refuse: |script| script.identity = None,
                expect: &["answered without an identity", "\"recorded-identity\""],
            },
            Case {
                name: "duplicate",
                refuse: |script| script.identity = Some("twin-identity".to_string()),
                expect: &[
                    "Farhelm ID (\"twin-identity\") matched \"twin.example\" when Farhelm checked",
                    "If Hosts shows the same conflict, correct the wrong SSH address or remove whichever entry you don't want",
                    "If you keep this entry, choose Retry from its menu",
                ],
            },
        ];
        for case in cases {
            let (builder, host) = FleetBuilder::new()
                .await
                .ssh(
                    "refused.example",
                    HostScript {
                        identity: Some("recorded-identity".to_string()),
                        ..HostScript::default()
                    },
                )
                .await;
            let (builder, twin) = builder
                .ssh(
                    "twin.example",
                    HostScript {
                        identity: Some("twin-identity".to_string()),
                        ..HostScript::default()
                    },
                )
                .await;
            let harness = builder.start().await;
            harness
                .await_refreshed_as(host, "recorded-identity", 0)
                .await;
            harness.await_refreshed_as(twin, "twin-identity", 0).await;
            harness.fleet.edit(host, |script| {
                script.build = "9.9.9-new".to_string();
                (case.refuse)(script);
            });

            let root = tempfile::tempdir().unwrap();
            let finished = run_update_to_the_end(&harness, host, root.path(), true, None).await;
            let message = finished
                .steps
                .last()
                .unwrap()
                .message
                .as_deref()
                .unwrap_or_default();
            assert_eq!(
                finished.status,
                RunStatus::Failed,
                "{}: {message}",
                case.name
            );
            assert!(
                message.contains("the helm refused the supervisor this run installed"),
                "{}: the failure must name the refusal: {message}",
                case.name
            );
            for expected in case.expect {
                assert!(
                    message.contains(expected),
                    "{}: expected {expected:?} in {message}",
                    case.name
                );
            }
            assert!(
                !message.contains("timed out") && !message.contains("host stderr"),
                "{}: not the timeout, and not labeled as host output: {message}",
                case.name
            );
        }
    }

    /// An attach that Farhelm gives up on says so itself, without quoting the
    /// reason as output of the host, which printed nothing.
    ///
    /// Specified for both ways of giving up: a host that stays silent past
    /// the attach step's limit, and a host whose entry is gone. Only the
    /// former lets a session launch substitute its timeout diagnosis.
    #[farhelm_testtrace::test]
    async fn an_attach_given_up_on_is_not_quoted_as_host_output() {
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh("silent.example", HostScript::default())
            .await;
        let harness = builder.start().await;
        harness
            .await_state(host, |state| matches!(state, HostState::Connected { .. }))
            .await;
        let root = tempfile::tempdir().unwrap();
        let service = service(
            &harness,
            FakeBackend::absent(root.path().to_path_buf()),
            root.path(),
        );
        let target = ProvisioningTarget::ssh("silent.example");
        let missing = service
            .attach_supervisor(host + 1000, &target)
            .await
            .unwrap_err();
        assert_eq!(
            missing.rendered(),
            "stopped waiting for the supervisor because this host is no longer in your list of hosts"
        );

        harness.fleet.take_down(host);
        harness
            .await_state(host, |state| !matches!(state, HostState::Connected { .. }))
            .await;
        // The clock jumps ahead whenever every task waits, so the step's thirty seconds take none here.
        tokio::time::pause();
        let silent = service.attach_supervisor(host, &target).await.unwrap_err();
        assert!(silent.is_timeout());
        assert!(!missing.is_timeout());
        assert_eq!(
            silent.rendered(),
            "timed out waiting for the supervisor to connect"
        );
    }

    /// Add host and Re-run must both leave a newer installation alone. An
    /// older program on PATH can hide it, and the newer version can arrive
    /// after planning, while the question is on screen.
    #[farhelm_testtrace::test]
    async fn setup_refuses_a_stopped_host_with_a_newer_farhelm() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        *service.helm_build_override.lock().unwrap() = Some("2.0.0".into());
        *backend.installed.lock().unwrap() = Ok(Some("1.0.0"));
        let replaced = root.path().join("lib/farhelm");
        let check = |message: &str| {
            for expected in [
                "Setup",
                "3.0.0",
                "2.0.0",
                "Update Farhelm on this computer first",
            ] {
                assert!(message.contains(expected), "{message}");
            }
            assert!(backend.operations.lock().unwrap().is_empty());
        };

        // The failed confirmation itself leaves the entry that offers Re-run.
        let mut failed_host = None;
        for _ in 0..2 {
            let destination = "stopped.example";
            let request = || match failed_host {
                None => new_entry_probe(destination, None),
                Some(host) => ProbeRequest {
                    target: ProbeDestination::SshHost {
                        host,
                        destination: destination.into(),
                    },
                    ..known_ssh_probe(destination)
                },
            };
            *backend.installed_at.lock().unwrap() = Some((replaced.clone(), "3.0.0"));
            let error = service.probe(request()).await.unwrap_err();
            let Some(ProvisioningRequestError::Refused(message)) = error.downcast_ref() else {
                panic!("expected an ordinary setup refusal: {error:#}");
            };
            check(message);
            assert!(service.memory.lock().await.plans.is_empty());

            *backend.installed_at.lock().unwrap() = None;
            let response = service.probe(request()).await.unwrap();
            let ProbeResponse::Provisionable { plan, probe_id, .. } = response else {
                panic!("expected setup over an older version: {response:?}");
            };
            assert_eq!(plan.farhelm_path, replaced);
            *backend.installed_at.lock().unwrap() = Some((replaced.clone(), "3.0.0"));
            let accepted = service.start_add(ordinary_add(probe_id)).await.unwrap();
            if let Some(host) = failed_host {
                assert_eq!(accepted.host_id, host);
            }
            let view = wait_finished(&service, accepted.host_id).await;
            assert_eq!(view.status, RunStatus::Failed);
            check(&view.message.unwrap());
            failed_host = Some(accepted.host_id);
        }
    }

    /// A broken connection tells us nothing about the installed version.
    /// Setup must stop before offering a plan or acting on a confirmed one,
    /// even when the host had no Farhelm at planning time.
    #[farhelm_testtrace::test]
    async fn setup_stops_when_the_version_check_loses_its_connection() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        *service.helm_build_override.lock().unwrap() = Some("2.0.0".into());
        let request = || new_entry_probe("stopped.example", None);
        *backend.installed.lock().unwrap() = Err("connection closed");
        let error = service.probe(request()).await.unwrap_err();
        assert!(
            format!("{error:#}").contains("connection closed"),
            "{error:#}"
        );
        assert!(service.memory.lock().await.plans.is_empty());
        assert!(backend.operations.lock().unwrap().is_empty());

        *backend.installed.lock().unwrap() = Ok(None);
        let response = service.probe(request()).await.unwrap();
        let ProbeResponse::Provisionable { probe_id, .. } = response else {
            panic!("expected setup: {response:?}");
        };
        *backend.installed.lock().unwrap() = Err("connection closed");
        let accepted = service.start_add(ordinary_add(probe_id)).await.unwrap();
        let view = wait_finished(&service, accepted.host_id).await;
        assert_eq!(view.status, RunStatus::Failed);
        let message = view.message.unwrap_or_default();
        assert!(message.contains("connection closed"), "{message}");
        assert!(
            view.steps
                .iter()
                .all(|step| step.status == StepStatus::Pending && step.message.is_none())
        );
        assert!(backend.operations.lock().unwrap().is_empty());
    }

    /// Setup can install on a fresh host or replace a program with an
    /// unreadable version. A development helm sorts below every release,
    /// so it must also be able to install over a known release.
    #[farhelm_testtrace::test]
    async fn setup_goes_ahead_without_a_comparable_installed_version() {
        for (installed, helm) in [
            (None, "2.0.0"),
            (Some("unreadable"), "2.0.0"),
            (Some("3.0.0"), "0.0.0-unreleased"),
        ] {
            let harness = harness().await;
            let root = tempfile::tempdir().unwrap();
            let backend = FakeBackend::absent(root.path().to_path_buf());
            *backend.installed.lock().unwrap() = Ok(installed);
            let service = service(&harness, backend.clone(), root.path());
            *service.helm_build_override.lock().unwrap() = Some(helm.into());
            let response = service
                .probe(new_entry_probe("fresh.example", None))
                .await
                .unwrap();
            let ProbeResponse::Provisionable { probe_id, .. } = response else {
                panic!("expected setup: {response:?}");
            };
            let accepted = service.start_add(ordinary_add(probe_id)).await.unwrap();
            let view = wait_finished(&service, accepted.host_id).await;
            assert_eq!(view.status, RunStatus::Completed, "{:?}", view.message);
            assert!(
                backend
                    .operations
                    .lock()
                    .unwrap()
                    .iter()
                    .any(|op| op == "install-farhelm")
            );
        }
    }

    /// Update refuses a host where nothing answers but a newer farhelm is
    /// installed, when planning and again when confirming.
    ///
    /// Why it matters: with the supervisor stopped, nothing reported a
    /// version, and Update put an older one over a host that had been updated
    /// from another computer. The older supervisor then refuses the newer
    /// database and the host stays down. Specified: the refusal names both
    /// versions, says that the newer one is installed rather than running,
    /// and leaves the host unchanged; it also applies when the newer version
    /// arrives after planning, and when a host that answered during planning
    /// has gone silent. A connection that fails while asking stops the Update
    /// too.
    #[farhelm_testtrace::test]
    async fn update_refuses_a_stopped_host_with_a_newer_farhelm() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let host = harness
            .store
            .add_ssh_host("stopped.example", None, None)
            .await
            .unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        *service.helm_build_override.lock().unwrap() = Some("2.0.0".into());
        let refusal = "No supervisor is answering on this host, but Farhelm \"3.0.0\" is installed \
                       there, which is newer than this helm's 2.0.0";
        let set = |installed| *backend.installed.lock().unwrap() = installed;

        set(Ok(Some("3.0.0")));
        let error = service.plan_update(host).await.unwrap_err();
        assert!(refused_update(error).starts_with(refusal));
        set(Err("connection closed"));
        let error = service.plan_update(host).await.unwrap_err();
        assert!(format!("{error:#}").contains("connection closed"));

        let older = ProbeObservation::Supervisor {
            database_schema: None,
            build_version: "1.0.0".into(),
            host_identity: None,
            dial_farhelm: root.path().join("farhelm"),
            dial_state_dir: Some(root.path().join("state")),
        };
        for (planned_from, confirmed_from, expected) in [
            (ProbeObservation::Absent, Ok(Some("3.0.0")), refusal),
            (older, Ok(Some("3.0.0")), refusal),
            (
                ProbeObservation::Absent,
                Err("connection closed"),
                "connection closed",
            ),
        ] {
            set(Ok(Some("1.0.0")));
            *backend.probe.lock().unwrap() = Some(Ok(planned_from));
            let planned = service.plan_update(host).await.unwrap();
            set(confirmed_from);
            service
                .start_update(
                    host,
                    ProvisionRequest {
                        probe_id: planned.probe_id,
                    },
                )
                .await
                .unwrap();
            let view = wait_finished(&service, host).await;
            assert_eq!(view.status, RunStatus::Failed);
            let message = view.message.unwrap_or_default();
            assert!(message.contains(expected), "{message}");
            assert!(backend.operations.lock().unwrap().is_empty());
        }
    }

    /// When the host's entry records no program, Update asks both the program
    /// a lookup by name finds and the one it would write over.
    ///
    /// Why it matters: the lookup takes the host's PATH first, so an old copy
    /// there used to answer for a newer one in Farhelm's own folder, which was
    /// then replaced. Specified: a newer version at the place Update writes to
    /// refuses it, while planning and when confirming.
    #[farhelm_testtrace::test]
    async fn update_asks_the_program_it_would_replace_on_a_stopped_host() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let host = harness
            .store
            .add_ssh_host("stopped.example", None, None)
            .await
            .unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        *backend.installed.lock().unwrap() = Ok(Some("1.0.0"));
        let service = service(&harness, backend.clone(), root.path());
        *service.helm_build_override.lock().unwrap() = Some("2.0.0".into());

        let planned = service.plan_update(host).await.unwrap();
        let asked = backend.asked_programs.lock().unwrap().clone();
        let [by_name, replaced] = asked.as_slice() else {
            panic!("premise: two programs are asked: {asked:?}");
        };
        assert_eq!(by_name, Path::new("farhelm"));
        assert!(replaced.is_absolute(), "{replaced:?}");

        *backend.installed_at.lock().unwrap() = Some((replaced.clone(), "3.0.0"));
        let refusal = "Farhelm \"3.0.0\" is installed there";
        let error = service.plan_update(host).await.unwrap_err();
        assert!(refused_update(error).contains(refusal));
        service
            .start_update(
                host,
                ProvisionRequest {
                    probe_id: planned.probe_id,
                },
            )
            .await
            .unwrap();
        let view = wait_finished(&service, host).await;
        assert_eq!(view.status, RunStatus::Failed);
        let message = view.message.unwrap_or_default();
        assert!(message.contains(refusal), "{message}");
        assert!(backend.operations.lock().unwrap().is_empty());
    }

    /// Update still goes ahead on a stopped host whose installed version is
    /// older or can't be read, and one that a development helm can't compare.
    ///
    /// Why it matters: Update is the way to start a stopped host again
    /// (R-N565P) and to put a missing program back.
    #[farhelm_testtrace::test]
    async fn update_goes_ahead_on_a_stopped_host_without_a_newer_farhelm() {
        for (installed, helm) in [
            (None, "2.0.0"),
            (Some("1.0.0"), "2.0.0"),
            (Some("2.0.0"), "2.0.0"),
            (Some("3.0.0"), "0.0.0-unreleased"),
        ] {
            let harness = harness().await;
            let root = tempfile::tempdir().unwrap();
            let host = harness
                .store
                .add_ssh_host("stopped.example", None, None)
                .await
                .unwrap();
            let backend = FakeBackend::absent(root.path().to_path_buf());
            *backend.installed.lock().unwrap() = Ok(installed);
            // Reaching the first step proves both checks let the Update through.
            *backend.fail.lock().unwrap() = Some("create-directories".into());
            let service = service(&harness, backend.clone(), root.path());
            *service.helm_build_override.lock().unwrap() = Some(helm.into());
            let planned = service.plan_update(host).await.unwrap();
            service
                .start_update(
                    host,
                    ProvisionRequest {
                        probe_id: planned.probe_id,
                    },
                )
                .await
                .unwrap();
            wait_finished(&service, host).await;
            assert_eq!(
                *backend.operations.lock().unwrap(),
                ["create-directories"],
                "{installed:?} against {helm}"
            );
        }
    }

    /// An Update from this helm's own release succeeds only if that release is
    /// what answers afterwards.
    ///
    /// Why it matters: a supervisor started by hand, or by a desktop app on
    /// the host, can keep the updated service from starting. The Update then
    /// reported success while the old version was still in use. Specified: an
    /// older build that answers fails the run with both versions and what to
    /// do, also when it is refused for its older protocol; the installed build
    /// or a newer one completes it; and files from a staged directory carry no
    /// version, so any build completes that run.
    #[farhelm_testtrace::test]
    async fn an_update_fails_while_the_old_build_still_answers() {
        let current = farhelm_proto::PROTOCOL_VERSION;
        for (own_release, answers, protocol, status) in [
            (true, "1.0.0", current, RunStatus::Failed),
            (true, "1.0.0", current - 1, RunStatus::Failed),
            (true, "2.0.0", current, RunStatus::Completed),
            (true, "2.1.0", current, RunStatus::Completed),
            (false, "1.0.0", current, RunStatus::Completed),
        ] {
            let build = |build: &str| HostScript {
                build: build.into(),
                ..HostScript::default()
            };
            let (builder, host) = FleetBuilder::new()
                .await
                .ssh("old.example", build("1.0.0"))
                .await;
            let harness = builder.start().await;
            harness
                .await_state(host, |state| matches!(state, HostState::Connected { .. }))
                .await;
            let root = tempfile::tempdir().unwrap();
            let backend = FakeBackend::absent(root.path().to_path_buf());
            let (service, payloads) =
                service_with_held_payloads(&harness, backend.clone(), root.path());
            payloads
                .own_release
                .store(own_release, std::sync::atomic::Ordering::SeqCst);
            *service.helm_build_override.lock().unwrap() = Some("2.0.0".into());
            let planned = service.plan_update(host).await.unwrap();
            harness.fleet.edit(host, |script| {
                script.build = answers.to_string();
                script.protocol = protocol;
            });
            service
                .start_update(
                    host,
                    ProvisionRequest {
                        probe_id: planned.probe_id,
                    },
                )
                .await
                .unwrap();
            let finished = wait_finished(&service, host).await;
            let message = finished.message.unwrap_or_default();
            assert_eq!(
                finished.status, status,
                "{own_release} {answers} {protocol}: {message}"
            );
            if status == RunStatus::Failed {
                assert!(!message.contains("Re-run"), "the step carries the remedy");
                let message = finished.steps.last().unwrap().message.as_deref().unwrap();
                assert!(
                    message
                        .ends_with("Stop it, then choose Re-run in this host's menu to try again.")
                );
                assert!(
                    message.contains(
                        "Farhelm \"2.0.0\" was installed, but the supervisor answering on this \
                         host is still Farhelm \"1.0.0\""
                    ),
                    "{message}"
                );
                assert!(!message.contains("host stderr"), "{message}");
                assert!(!message.contains("protocol"), "{message}");
            }
        }
    }

    /// An automatic Update that left the old build answering isn't repeated on
    /// the connection it ended with.
    ///
    /// Why it matters: the host still needs an update by its version, so a run
    /// that counted as done made the next scan install the same files again,
    /// over and over.
    #[farhelm_testtrace::test]
    async fn an_automatic_update_answered_by_the_old_build_is_not_repeated() {
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh(
                "old.example",
                HostScript {
                    build: "1.0.0".into(),
                    ..HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness.state._automatic_updates.stop();
        harness
            .await_state(host, |state| matches!(state, HostState::Connected { .. }))
            .await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let (service, payloads) =
            service_with_held_payloads(&harness, backend.clone(), root.path());
        payloads
            .own_release
            .store(true, std::sync::atomic::Ordering::SeqCst);
        *service.helm_build_override.lock().unwrap() = Some("2.0.0".into());
        let mut attempted = HashMap::new();
        service
            .scan_automatic_updates(&mut attempted)
            .await
            .unwrap();
        let first = wait_finished(&service, host).await;
        assert_eq!(first.status, RunStatus::Failed, "{:?}", first.message);
        // A scan returns at once while the automatic slot is taken (R-5PK8W),
        // and skips a host that isn't connected or is up to date. Rule all of
        // that out, so that only the failed run can explain the skip below.
        tokio::time::timeout(Duration::from_secs(5), async {
            while service.automatic_run_slots.available_permits() == 0 {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("premise: the failed run gave the automatic slot back");
        assert!(
            matches!(
                harness.manager.state(host),
                Some(HostState::Connected { build_version, .. }) if build_version == "1.0.0"
            ),
            "premise: the old build is still connected"
        );

        // Forget the listener's own memory of the attempt: the failed run alone must hold the host back.
        attempted.clear();
        let probes = || backend.probes.load(std::sync::atomic::Ordering::SeqCst);
        let before = probes();
        service
            .scan_automatic_updates(&mut attempted)
            .await
            .unwrap();
        assert_eq!(probes(), before, "the next scan plans nothing for the host");
        assert_eq!(service.view(host).await.unwrap().run_id, first.run_id);
    }

    /// ADD discovery of a skewed supervisor registers the host instead of
    /// erroring or installing over it: something live owns that state
    /// directory, and once registered the host carries the manager's
    /// version-skew state and the update action that fixes it. Identity is
    /// recorded as unknown, since a refused hello confirms none (R-DMXPN).
    #[farhelm_testtrace::test]
    async fn probe_registers_a_skewed_supervisor_for_update() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::skewed(root.path().to_path_buf());
        let provisioner = service(&harness, backend.clone(), root.path());
        let response = provisioner
            .probe(ProbeRequest {
                target: ProbeDestination::Ssh {
                    destination: "user@skewed.example".to_string(),
                    tailscale: None,
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            })
            .await
            .unwrap();
        assert!(matches!(
            &response,
            ProbeResponse::Discovered {
                build_version,
                host_identity: None,
                ..
            } if build_version == "0.1.1-old"
        ));
        let row = harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.destination.as_deref() == Some("user@skewed.example"))
            .expect("the skewed supervisor must be registered");
        assert_eq!(
            row.remote_farhelm.as_deref(),
            Some(root.path().join("farhelm").to_str().unwrap())
        );
        assert_eq!(row.host_identity, None);
        assert!(
            backend.operations.lock().unwrap().is_empty(),
            "discovery must not install over a live supervisor"
        );
    }

    /// A supervisor that turns SKEWED between ADD confirmation and
    /// execution — planned against absence, live-but-older by confirm time —
    /// must be registered and adopted rather than installed over: something
    /// live owns that state directory, and the finished run's message points
    /// the operator at the update action, the one thing that fixes skew.
    /// Covers the confirmation-revalidation arm the other skew tests do not
    /// reach.
    #[farhelm_testtrace::test]
    async fn add_confirmation_registers_a_supervisor_that_turned_skewed() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        let response = service
            .probe(ProbeRequest {
                target: ProbeDestination::Ssh {
                    destination: "turned-skewed.example".to_string(),
                    tailscale: None,
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            })
            .await
            .unwrap();
        let ProbeResponse::Provisionable { probe_id, .. } = response else {
            panic!("an absent host must yield an install plan")
        };
        *backend.probe.lock().unwrap() = Some(Ok(ProbeObservation::SkewedSupervisor {
            database_schema: None,
            peer_build: "0.1.1-old".to_string(),
            dial_farhelm: root.path().join("farhelm"),
            dial_state_dir: Some(root.path().join("state")),
        }));
        let accepted = service.start_add(ordinary_add(probe_id)).await.unwrap();
        let finished = wait_finished(&service, accepted.host_id).await;
        assert_eq!(finished.status, RunStatus::Completed);
        assert!(
            finished
                .message
                .as_deref()
                .is_some_and(|message| message.contains("incompatible supervisor")
                    && message.contains("Choose Update")
                    && message.contains("Too new")),
            "the outcome must say what was found and what fixes it: {:?}",
            finished.message
        );
        assert!(
            backend.operations.lock().unwrap().is_empty(),
            "confirmation must not install over the live skewed supervisor"
        );
        let row = harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.destination.as_deref() == Some("turned-skewed.example"))
            .expect("the skewed supervisor must be registered");
        assert_eq!(row.host_identity, None);
    }

    /// Manual and backend planning failures retain no UPDATE claim; once
    /// inspection recovers, the same host can immediately produce a plan.
    #[farhelm_testtrace::test]
    async fn update_planning_failures_release_the_host_for_retry() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        // An SSH row: UPDATE on the reserved LOCAL row is refused outright
        // now, which would mask the retry behaviour under test.
        let host = harness
            .store
            .add_ssh_host("retry.example", None, None)
            .await
            .unwrap();
        harness.manager.sync_registry().await.unwrap();
        let backend = FakeBackend::manual(root.path().to_path_buf(), "manual only");
        let service = service(&harness, backend.clone(), root.path());

        assert!(service.plan_update(host).await.is_err());
        let idle = service.view(host).await.unwrap();
        assert_eq!(idle.status, RunStatus::Completed);
        assert!(idle.run_id.is_none());
        *backend.reach.lock().unwrap() = ReachOutcome::Supported(Reach {
            home: root.path().to_path_buf(),
            user_unit_dir: root.path().join("units"),
            arch: PayloadTarget::LinuxX86_64,
            distro_id: "ubuntu".to_string(),
            launchd_domain: None,
        });
        *backend.inspect_failure.lock().unwrap() = Some(BackendFailure::new(
            "planted inspection failure",
            "inspection broke",
        ));
        assert!(service.plan_update(host).await.is_err());
        assert!(service.memory.lock().await.busy.is_empty());

        let recovered = service.plan_update(host).await.unwrap();
        assert!(!recovered.probe_id.is_empty());
    }

    /// A supported-transport failure that needs manual installation must
    /// remain actionable at the UPDATE endpoint.
    ///
    /// This is not a backend failure: the planner reached the host and
    /// learned that automatic installation is unavailable. Returning a
    /// conflict keeps the response distinct from a successful plan without
    /// manufacturing authority to run one.
    #[farhelm_testtrace::test]
    async fn manual_update_requirement_is_an_http_conflict_without_a_plan() {
        let mut harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let host = harness
            .store
            .add_ssh_host("manual-update.example", None, None)
            .await
            .unwrap();
        harness.manager.sync_registry().await.unwrap();
        let backend = FakeBackend::manual(root.path().to_path_buf(), "manual installation");
        let service = service(&harness, backend, root.path());
        let state = Arc::new(AppState::with_provisioning(
            Arc::clone(&harness.manager),
            harness.store.clone(),
            Arc::clone(&service),
        ));
        harness.state = Arc::clone(&state);
        let response = harness
            .router()
            .oneshot(
                axum::http::Request::builder()
                    .method("POST")
                    .uri(format!("/api/hosts/{host}/update"))
                    .header("host", "127.0.0.1:7433")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::CONFLICT);
        assert!(service.memory.lock().await.plans.is_empty());
    }

    /// The sentence of an Update refused while planning. The type is what
    /// makes the reply a 409 rather than a host failure's 502, and the text
    /// must not pass for the host's words.
    fn refused_update(error: anyhow::Error) -> String {
        let Some(ProvisioningRequestError::Refused(message)) = error.downcast_ref() else {
            panic!("an open identity decision is an ordinary refusal: {error:#}");
        };
        assert!(!message.contains("host stderr"), "{message}");
        message.clone()
    }

    /// UPDATE is not an identity-resolution mechanism: both frozen mismatch
    /// and duplicate rows are refused before host inspection begins.
    ///
    /// Why the wording matters: these refusals used to read as output of the
    /// host, and a host listed twice was told apart only by an internal
    /// number nothing on screen shows. The frozen duplicate can outlive
    /// adoption, a third entry claiming the ID and removal. Only name the
    /// holder as of each refusal. Without one, advise Retry alone.
    #[farhelm_testtrace::test]
    async fn update_refuses_identity_freeze_states() {
        let (builder, mismatch_host) = FleetBuilder::new()
            .await
            .ssh(
                "mismatch.example",
                HostScript {
                    identity: Some("identity-old".to_string()),
                    ..HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness
            .await_refreshed_as(mismatch_host, "identity-old", 0)
            .await;
        let harness = harness
            .restart_with(|fleet| {
                fleet.edit(mismatch_host, |script| {
                    script.identity = Some("identity-new".to_string());
                });
            })
            .await;
        harness
            .await_state(mismatch_host, |state| {
                matches!(state, HostState::IdentityMismatch { .. })
            })
            .await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let mismatch_service = service(&harness, backend.clone(), root.path());
        let before = harness.manager.nudge_revision(mismatch_host);
        let error = mismatch_service
            .plan_update(mismatch_host)
            .await
            .expect_err("identity mismatch must refuse UPDATE");
        assert_eq!(
            refused_update(error),
            "Farhelm can't update this host because it now reports host ID \"identity-new\" instead \
             of the expected \"identity-old\". Choose Adopt or fix this host's destination first."
        );
        assert!(backend.operations.lock().unwrap().is_empty());

        assert_eq!(harness.manager.nudge_revision(mismatch_host), before);
        harness
            .manager
            .adopt(mismatch_host, "identity-new")
            .await
            .unwrap();

        let shared = || HostScript {
            identity: Some("shared-identity".to_string()),
            ..HostScript::default()
        };
        let (builder, first) = FleetBuilder::new()
            .await
            .ssh("first.example", shared())
            .await;
        let (builder, second) = builder.ssh("second.example", shared()).await;
        let harness = builder.start().await;
        let duplicate = tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                for host in [first, second] {
                    if matches!(
                        harness.manager.state(host),
                        Some(HostState::Duplicate { .. })
                    ) {
                        return host;
                    }
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("one shared identity row must freeze as duplicate");
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        let error = service
            .plan_update(duplicate)
            .await
            .expect_err("duplicate identity must refuse UPDATE");
        let other = if duplicate == first { second } else { first };
        let confirmed = |name: &str| {
            format!(
                "Farhelm can't update this host because the reported Farhelm ID (\"shared-identity\") \
                 matched {name:?} when Farhelm checked. If Hosts shows the same conflict, correct the wrong SSH \
                 address or remove whichever entry you don't want. If you keep this entry, choose Retry from its menu."
            )
        };
        let row = service.host_row(other).await.unwrap();
        assert_eq!(row.host_identity.as_deref(), Some("shared-identity"));
        assert_eq!(refused_update(error), confirmed(&row.display_name()));

        // Change only the registry. The actor's frozen report must still
        // point to the original entry even after the ID changes hands.
        harness
            .store
            .adopt_identity(other, &DialedAs::of(&row), "shared-identity", "replacement")
            .await
            .unwrap();
        const UNCONFIRMED: &str = "Farhelm can't update this host because the reported Farhelm ID \
             (\"shared-identity\") matched another entry, but Farhelm couldn't confirm which entry \
             still has it. Choose Retry from this host's menu in Hosts.";
        assert_eq!(
            refused_update(service.plan_update(duplicate).await.unwrap_err()),
            UNCONFIRMED
        );
        let third = harness
            .store
            .add_ssh_host("third.example", None, None)
            .await
            .unwrap();
        harness
            .store
            .update_alias(third, Some("New holder"))
            .await
            .unwrap();
        let row = service.host_row(third).await.unwrap();
        assert!(matches!(
            harness
                .store
                .record_first_contact(third, &DialedAs::of(&row), "shared-identity")
                .await
                .unwrap(),
            crate::store::FirstContactOutcome::Recorded
        ));
        assert!(
            matches!(harness.manager.state(duplicate), Some(HostState::Duplicate { twin, .. }) if twin == other)
        );
        assert_eq!(
            refused_update(service.plan_update(duplicate).await.unwrap_err()),
            confirmed("New holder")
        );

        // The user follows that advice but hasn't pressed Retry yet.
        harness.store.remove_host_row(third, None).await.unwrap();
        harness.store.remove_host_row(other, None).await.unwrap();
        assert!(
            matches!(
                harness.manager.state(duplicate),
                Some(HostState::Duplicate { .. })
            ),
            "premise: the host stays marked as listed twice until Retry"
        );
        assert_eq!(
            refused_update(service.plan_update(duplicate).await.unwrap_err()),
            UNCONFIRMED
        );
        assert!(backend.operations.lock().unwrap().is_empty());
    }

    /// The advice for a host listed twice names only what its two entries allow
    /// (R-JWFRY): removing the other entry only when that merely forgets it, and
    /// changing a destination only on a host that has one.
    ///
    /// Why it matters: a setup fails with this sentence when the address the user
    /// typed leads back to this computer, whose entry has no Remove, or to a
    /// sandbox or container Farhelm manages, which Remove would delete. An Update
    /// of a sandbox or container that is listed twice is refused with it too, and
    /// neither has a Remove or a destination of its own.
    ///
    /// Specified: for each kind of refused host, the exact advice when the other
    /// entry is an ordinary SSH host, is any other kind, and is no longer listed.
    /// The local host beside an entry that can't be forgotten gets no advice.
    #[farhelm_testtrace::test]
    fn a_shared_identity_never_advises_removing_a_host_that_is_not_just_forgotten() {
        const TWICE: &str =
            "the reported Farhelm ID (\"shared\") matched \"twin\" when Farhelm checked";
        const STILL: &str = "If Hosts shows the same conflict";
        const RETRY: &str = "If you keep this entry, choose Retry from its menu";
        let text = |refused, twin: Option<HostKind>| {
            use super::service::ListedTwice;
            let listed = twin.map_or(ListedTwice::Unconfirmed, |holder| ListedTwice::Confirmed {
                refused,
                holder,
                name: "twin".to_string(),
            });
            super::service::shared_identity(&listed, "shared")
        };
        let deleted =
            "remove the other entry or use this host's menu to delete its sandbox or container";
        let cases = [
            (
                HostKind::Ssh,
                "correct the wrong SSH address or remove whichever entry you don't want",
                Some("remove this entry or correct its SSH address"),
            ),
            (
                HostKind::Tensorlake,
                deleted,
                Some("use this host's menu to delete its sandbox or container"),
            ),
            (
                HostKind::Podman,
                deleted,
                Some("use this host's menu to delete its sandbox or container"),
            ),
            (HostKind::Local, "remove the other entry", None),
        ];
        for (kind, forgettable, kept) in cases {
            assert_eq!(
                text(kind, Some(HostKind::Ssh)),
                format!("{TWICE}. {STILL}, {forgettable}. {RETRY}"),
                "{kind:?}"
            );
            for twin in [HostKind::Local, HostKind::Tensorlake, HostKind::Podman] {
                let expected = match kept {
                    Some(advice) => format!("{TWICE}. {STILL}, {advice}. {RETRY}"),
                    None => format!("{TWICE}. Check Hosts for the current status"),
                };
                assert_eq!(text(kind, Some(twin)), expected, "{kind:?} beside {twin:?}");
            }
            assert_eq!(
                text(kind, None),
                "the reported Farhelm ID (\"shared\") matched another entry, but Farhelm couldn't \
                 confirm which entry still has it. Choose Retry from this host's menu in Hosts",
                "{kind:?}"
            );
        }
    }

    /// The same refusal ends a run whose host's identity froze after the plan
    /// was made: the user reads the identities and the remedy, not a quote of
    /// "host stderr", and nothing on the host has changed.
    #[farhelm_testtrace::test]
    async fn an_identity_frozen_after_planning_refuses_the_confirmed_update() {
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh(
                "changing.example",
                HostScript {
                    identity: Some("identity-old".to_string()),
                    ..HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness.await_refreshed_as(host, "identity-old", 0).await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        *backend.probe.lock().unwrap() = None;
        *backend.repeat_probe.lock().unwrap() = Some(RepeatProbe {
            identity: Some("identity-old".into()),
            dial_farhelm: root.path().join("farhelm"),
            dial_state_dir: Some(root.path().join("state")),
        });
        let service = service(&harness, backend.clone(), root.path());
        let planned = service.plan_update(host).await.unwrap();

        harness.fleet.edit(host, |script| {
            script.identity = Some("identity-new".to_string());
        });
        harness.fleet.kill_connection(host);
        harness
            .await_state(host, |state| {
                matches!(state, HostState::IdentityMismatch { .. })
            })
            .await;
        service
            .start_update(
                host,
                ProvisionRequest {
                    probe_id: planned.probe_id,
                },
            )
            .await
            .unwrap();
        let view = wait_finished(&service, host).await;
        assert_eq!(view.status, RunStatus::Failed);
        let message = view.message.unwrap_or_default();
        assert!(
            message.contains("\"identity-new\" instead of the expected \"identity-old\""),
            "{message}"
        );
        assert!(!message.contains("host stderr"), "{message}");
        assert!(backend.operations.lock().unwrap().is_empty());
    }

    /// A Tensorlake status source whose answer a test switches between
    /// running and suspended.
    struct SwitchedSandboxes(Mutex<crate::environment::EnvironmentStatus>);

    impl SwitchedSandboxes {
        /// Seed the provider observation before the first actor starts.
        fn new(status: crate::tensorlake::api::SandboxStatus) -> Arc<Self> {
            Arc::new(Self(Mutex::new(
                crate::tensorlake::hosts::environment_status("fixture", status, None),
            )))
        }

        /// Change only the observation. The test still exercises the actor's
        /// normal retry cadence and the binding's real static status policy.
        fn set(&self, status: crate::tensorlake::api::SandboxStatus) {
            *self.0.lock().unwrap() =
                crate::tensorlake::hosts::environment_status("fixture", status, None);
        }
    }

    #[async_trait]
    impl crate::environment::EnvironmentProvider for SwitchedSandboxes {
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
        /// This fixture scripts status only; it intentionally acquires no connection resources.
        async fn connected(
            &self,
            _: &crate::store::HostRow,
            _: std::sync::Arc<crate::client::SupervisorClient>,
            _: std::sync::Arc<crate::feed::FleetEvents>,
        ) -> crate::environment::ConnectedResources {
            crate::environment::ConnectedResources::default()
        }

        async fn status(
            &self,
            _binding: &crate::environment::EnvironmentBinding,
        ) -> Result<crate::environment::EnvironmentStatus, crate::environment::StatusUnanswered>
        {
            Ok(self.0.lock().unwrap().clone())
        }

        async fn change_lifecycle(
            &self,
            _: crate::environment::lifecycle::Change<'_>,
        ) -> anyhow::Result<()> {
            unreachable!("the provisioning fixture scripts status only")
        }

        async fn destroy(
            &self,
            _binding: &crate::environment::EnvironmentBinding,
        ) -> anyhow::Result<crate::environment::Destroyed> {
            unreachable!("the provisioning fixture scripts status only")
        }
    }

    /// A helm with one installed Tensorlake host whose sandbox `sandboxes`
    /// reports on. Its coordinates admit dialing. A host whose setup is
    /// unfinished is never dialed, whatever the status (R-W601X).
    async fn sandbox_harness(sandboxes: Arc<SwitchedSandboxes>) -> (Harness, HostId) {
        let harness = FleetBuilder::new().await.sandboxes(sandboxes).start().await;
        let host = crate::tensorlake::hosts::test_support::plant(
            &harness.store,
            "gpu dev",
            "farhelm-host-k7q2-gpu-dev-m3x9",
            "gpu-dev",
            Some("sbx-1"),
        )
        .await;
        harness
            .store
            .admit_tensorlake_install(host, "/fixture/farhelm", "/fixture/state")
            .await
            .unwrap();
        harness.manager.sync_registry().await.unwrap();
        (harness, host)
    }

    /// A discovery begun before the sandbox row exists must not admit copied
    /// state after Tensorlake setup refuses it. The gate holds discovery at
    /// its remote probe, after the initial registry read; only a transactional
    /// refusal can keep both coordinates and identity unset when it returns.
    #[farhelm_testtrace::test]
    async fn late_ssh_discovery_cannot_admit_a_refused_tensorlake_install() {
        use crate::tensorlake::{Tensorlake, e2e::E2eTensorlake};
        use farhelm_proto::tensorlake::{SaveSettings, recipes::RecipeBase};
        let harness = FleetBuilder::new().await.start().await;
        let root = tempfile::tempdir().unwrap();
        let api_dir = root.path().join("api");
        let backend_dir = root.path().join("backend");
        for (dir, marker) in [
            (&api_dir, "farhelm-e2e-tensorlake-v1\n"),
            (&backend_dir, "farhelm-e2e-provisioning-v1\n"),
        ] {
            std::fs::create_dir(dir).unwrap();
            std::fs::write(dir.join("ENABLED"), marker).unwrap();
            std::fs::write(dir.join("config.json"), "{}").unwrap();
        }
        std::fs::write(backend_dir.join("config.json"), r#"{"default":{"fail_action":"check-supervisor-state","message":"image contains Farhelm supervisor state"}}"#).unwrap();
        let api = Arc::new(E2eTensorlake::new(api_dir, root.path()).unwrap());
        let tensorlake = Tensorlake::production(harness.store.clone(), root.path())
            .unwrap()
            .with_shell(api.clone())
            .with_api(api);
        harness
            .store
            .save_tensorlake_config(SaveSettings {
                api_key: Some("fixture-key".into()),
                ..Default::default()
            })
            .await
            .ok()
            .expect("save fixture Tensorlake settings");
        let mut recipe = crate::environment::recipes::tests_support::save();
        recipe.base = RecipeBase::TensorlakeImage {
            image: "example/systemd".into(),
        };
        harness
            .store
            .create_tensorlake_recipe("test-recipe".into(), recipe)
            .await
            .unwrap()
            .unwrap();
        let sandbox_service = ProvisioningService::injected(
            harness.store.clone(),
            Arc::clone(&harness.manager),
            Arc::new(E2eProvisioningBackend::new(backend_dir.clone(), root.path()).unwrap()),
            Arc::new(E2ePayloads(backend_dir.join("ENABLED"))),
            PlanLayout::production(root.path().to_path_buf()),
            "/fixture/farhelm".into(),
        );
        let tensorlake = tensorlake.with_preparer(
            sandbox_service.snapshot_preparer(),
            sandbox_service.credential_delivery(),
        );
        let ProbeResponse::TensorlakeProvisionable {
            probe_id,
            destination,
            ..
        } = sandbox_service
            .probe_tensorlake(
                ProbeRequest {
                    target: ProbeDestination::Tensorlake {
                        name: "Race host".into(),
                        recipe: "test-recipe".into(),
                    },
                    remote_farhelm: None,
                    remote_state_dir: None,
                    new_entry: None,
                },
                tensorlake.clone(),
            )
            .await
            .unwrap()
        else {
            panic!("expected sandbox offer")
        };
        let backend = FakeBackend::supervisor(root.path().to_path_buf());
        backend
            .block_probe
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let ordinary_service = service(&harness, backend.clone(), root.path());
        let discovery = tokio::spawn({
            let ordinary_service = ordinary_service.clone();
            let destination = destination.clone();
            async move {
                ordinary_service
                    .probe(ProbeRequest {
                        target: ProbeDestination::Ssh {
                            destination,
                            tailscale: None,
                        },
                        remote_farhelm: Some("/copied/farhelm".into()),
                        remote_state_dir: Some("/copied/state".into()),
                        new_entry: None,
                    })
                    .await
            }
        });
        tokio::time::timeout(Duration::from_secs(5), backend.entered.notified())
            .await
            .expect("ordinary discovery reaches its probe gate");
        assert!(
            harness
                .store
                .list_hosts()
                .await
                .unwrap()
                .iter()
                .all(|row| row.destination.as_deref() != Some(destination.as_str())),
            "premise: initial discovery read saw no sandbox row"
        );
        let accepted = sandbox_service
            .start_add(AddRequest {
                probe_id,
                consent: Some(farhelm_proto::provisioning::SetupConsent::Answered),
            })
            .await
            .unwrap();
        let failed = wait_finished(&sandbox_service, accepted.host_id).await;
        assert_eq!(failed.status, RunStatus::Failed);
        assert!(failed.message.unwrap().contains("supervisor state"));
        let row = harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == accepted.host_id)
            .unwrap();
        assert!(
            row.tensorlake.as_ref().unwrap().sandbox_id.is_none(),
            "preparation refused copied state before creating the host clone"
        );
        assert!(
            row.remote_farhelm.is_none()
                && row.remote_state_dir.is_none()
                && row.host_identity.is_none()
        );
        harness.fleet.edit(row.id, |script| {
            script.reachable = true;
            script.identity = Some("test-identity".into());
        });
        backend.release.notify_one();
        let error = tokio::time::timeout(Duration::from_secs(5), discovery)
            .await
            .unwrap()
            .unwrap()
            .unwrap_err();
        assert!(
            matches!(error.downcast_ref::<crate::store::HostStoreError>(), Some(crate::store::HostStoreError::TensorlakeSetupRequired(host)) if *host == row.id),
            "late convergence must refuse: {error:#}"
        );
        let unchanged = harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|r| r.id == row.id)
            .unwrap();
        assert_eq!(
            unchanged, row,
            "late discovery writes neither coordinates nor identity"
        );
        drop(ordinary_service);
        drop(sandbox_service);
        drop(tensorlake);
        let harness = harness.restart_with(|_| {}).await;
        harness.await_state(row.id, |state| matches!(state, HostState::Unreachable { last_error, .. } if last_error.contains("hasn't finished"))).await;
        let restarted = harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|r| r.id == row.id)
            .unwrap();
        assert!(
            restarted.remote_farhelm.is_none()
                && restarted.remote_state_dir.is_none()
                && restarted.host_identity.is_none()
        );
        assert_eq!(harness.fleet.dials(row.id), 0);
        // The same peer answers once explicitly admitted; a dead peer must
        // not make the zero-dial assertion pass accidentally.
        assert!(
            harness
                .store
                .admit_tensorlake_install(row.id, "/fixture/farhelm", "/fixture/state")
                .await
                .unwrap()
        );
        harness.manager.sync_registry().await.unwrap();
        harness.manager.retry_now(row.id).await.unwrap();
        harness.await_refreshed_as(row.id, "test-identity", 0).await;
    }

    /// Why: every provisioning action opens ssh to the host, and a
    /// suspended sandbox refuses new connections and hangs new sessions on
    /// old ones (goal criterion 4); Farhelm must not dial a sandbox it knows
    /// to be suspended, and the user needs to hear that resuming comes first.
    ///
    /// Spec: with the host Suspended, planning an Update and probing to set
    /// the host up again are both refused with a resume-first message, and
    /// the backend sees no probe at all.
    #[farhelm_testtrace::test]
    async fn a_suspended_sandbox_is_never_probed_for_update_or_setup() {
        let (harness, host) = sandbox_harness(SwitchedSandboxes::new(
            crate::tensorlake::api::SandboxStatus::Suspended,
        ))
        .await;
        harness
            .await_state(host, |state| matches!(state, HostState::Suspended { .. }))
            .await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        let update = service
            .plan_update(host)
            .await
            .expect_err("a suspended sandbox is not updated");
        assert!(
            format!("{update:#}").contains("resume the sandbox first"),
            "{update:#}"
        );
        // Tensorlake users read this refusal as it was before container
        // sessions shared the gate: it names the provider.
        assert!(
            format!("{update:#}").contains("this host's Tensorlake sandbox is suspended"),
            "{update:#}"
        );
        let setup = service
            .probe(ProbeRequest {
                target: ProbeDestination::Ssh {
                    tailscale: None,
                    destination: crate::tensorlake::hosts::test_support::destination(
                        "farhelm-host-k7q2-gpu-dev-m3x9",
                    ),
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            })
            .await
            .expect_err("a suspended sandbox is not set up again");
        assert!(
            format!("{setup:#}").contains("resume the sandbox first"),
            "{setup:#}"
        );
        assert_eq!(
            backend.probes.load(std::sync::atomic::Ordering::SeqCst),
            0,
            "nothing reached the host"
        );
    }

    /// Neither a fresh probe nor an earlier plan may bypass the actor's
    /// stopped or changing state. Hold that observation on a test sandbox
    /// (even Stopped, which Tensorlake doesn't report) with the provisioning
    /// lock free so only the lifecycle check can account for the refusal.
    #[farhelm_testtrace::test]
    async fn stopped_or_changing_environments_refuse_update_setup_and_confirmation() {
        use farhelm_proto::LifecycleDirection;
        use std::sync::atomic::Ordering::SeqCst;

        let changing = |direction| HostState::EnvironmentChanging {
            direction,
            requested_at: Some(1),
            observed_at: None,
            starting: false,
        };
        for (state, remedy) in [
            (
                HostState::Stopped { start_failed: None },
                "use Resume before setting it up or updating it",
            ),
            (
                changing(LifecycleDirection::Suspending),
                "wait for that operation",
            ),
            (
                HostState::EnvironmentChanging {
                    direction: LifecycleDirection::Suspending,
                    requested_at: None,
                    observed_at: Some(1),
                    starting: false,
                },
                "wait for that operation",
            ),
            (
                changing(LifecycleDirection::Resuming),
                "wait for that operation",
            ),
        ] {
            let (harness, host) = sandbox_harness(SwitchedSandboxes::new(
                crate::tensorlake::api::SandboxStatus::Running,
            ))
            .await;
            harness
                .await_state(host, |state| matches!(state, HostState::Connected { .. }))
                .await;
            let root = tempfile::tempdir().unwrap();
            let backend = FakeBackend::absent(root.path().to_path_buf());
            let service = service(&harness, backend.clone(), root.path());
            let setup = || ProbeRequest {
                target: ProbeDestination::Ssh {
                    tailscale: None,
                    destination: crate::tensorlake::hosts::test_support::destination(
                        "farhelm-host-k7q2-gpu-dev-m3x9",
                    ),
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            };
            let planned = service.probe(setup()).await.unwrap();
            let ProbeResponse::Provisionable { probe_id, .. } = planned else {
                panic!("an absent supervisor must be offered setup: {planned:?}")
            };
            assert_eq!(backend.probes.load(SeqCst), 1);
            let before = stored_row(&harness.store, host).await;

            assert!(harness.manager.hold_connection(host, state.clone()).await);
            assert_eq!(harness.manager.state(host), Some(state.clone()));
            drop(harness.manager.try_host_provision_lock(host).unwrap());
            let confirmation = service.start_add(ordinary_add(probe_id)).await.unwrap_err();
            assert!(
                format!("{confirmation:#}").contains(remedy),
                "{state:?}: {confirmation:#}"
            );
            let after = stored_row(&harness.store, host).await;
            assert_eq!(after.remote_farhelm, before.remote_farhelm);
            assert_eq!(after.remote_state_dir, before.remote_state_dir);
            let update = service.plan_update(host).await.unwrap_err();
            assert!(
                format!("{update:#}").contains(remedy),
                "{state:?}: {update:#}"
            );
            let setup = service.probe(setup()).await.unwrap_err();
            assert!(
                format!("{setup:#}").contains(remedy),
                "{state:?}: {setup:#}"
            );
            assert_eq!(
                backend.probes.load(SeqCst),
                1,
                "only the original plan probed"
            );
            assert!(backend.operations.lock().unwrap().is_empty());
        }
    }

    /// Failed destruction leaves the seal in effect after the connection hold has gone. A fresh Setup or Update
    /// request must not dial the host while the user can still retry deletion.
    #[farhelm_testtrace::test]
    async fn a_deleting_environment_refuses_update_and_setup_before_dialing() {
        use crate::environment::ProviderHandle;
        use farhelm_proto::{Place, recipes::RecipeSize};
        use std::sync::atomic::Ordering::SeqCst;

        let harness = harness().await;
        let host = ProviderHandle::register_session(
            &harness.store,
            "farhelm-sess-test-sealed".into(),
            "dev".into(),
            Place::TensorlakeAccount,
            Some(RecipeSize {
                cpus: 2,
                memory_gb: 4,
                disk_gb: 20,
            }),
            None,
        )
        .await
        .unwrap();
        harness
            .store
            .set_tensorlake_sandbox_id(
                host,
                "sbx-1",
                &crate::tensorlake::reach::fingerprint_of("fixture-key"),
            )
            .await
            .unwrap();
        harness
            .store
            .admit_tensorlake_install(host, "/fixture/farhelm", "/fixture/state")
            .await
            .unwrap();
        harness.manager.sync_registry().await.unwrap();
        // The first connection records who manages the host (R-F3K7T). It must be over before the row
        // is read, or its write would count as the refused requests'.
        harness.await_state(host, HostState::is_connected).await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        let before = stored_row(&harness.store, host).await;
        let setup = ProbeRequest {
            target: ProbeDestination::Ssh {
                tailscale: None,
                destination: before.destination.clone().unwrap(),
            },
            remote_farhelm: None,
            remote_state_dir: None,
            new_entry: None,
        };
        assert!(before.is_session_owned());
        assert_eq!(before.remote_farhelm.as_deref(), Some("/fixture/farhelm"));
        assert_eq!(before.remote_state_dir.as_deref(), Some("/fixture/state"));

        harness
            .manager
            .sealed_outcome(host, Some("provider unavailable".to_owned()));
        assert!(matches!(
            harness.manager.state(host),
            Some(HostState::Deleting { failure: Some(_) })
        ));
        drop(harness.manager.try_host_provision_lock(host).unwrap());
        for refusal in [
            service.plan_update_for_ui(host).await.unwrap_err(),
            service.probe(setup).await.unwrap_err(),
        ] {
            assert!(
                format!("{refusal:#}").contains("being deleted"),
                "{refusal:#}"
            );
        }
        assert_eq!(backend.probes.load(SeqCst), 0);
        assert!(backend.operations.lock().unwrap().is_empty());
        assert_eq!(stored_row(&harness.store, host).await, before);
        assert!(harness.manager.sealed_failed(host));
    }

    /// Why: a plan is confirmed some time after it was made, and a sandbox
    /// suspended in between must not be dialed by the confirmed run.
    ///
    /// Spec: a setup and an Update planned while the sandbox ran (one probe
    /// each), confirmed after it was found suspended, refuse before writing
    /// changed install paths or dialing again. Reconciliation of new paths
    /// would replace the actor that carries the suspension observation. The
    /// setup is refused at the confirmation itself; the Update is accepted and
    /// its run fails.
    #[farhelm_testtrace::test]
    async fn a_plan_made_while_running_does_not_run_once_suspended() {
        let sandboxes = SwitchedSandboxes::new(crate::tensorlake::api::SandboxStatus::Running);
        let (harness, host) = sandbox_harness(Arc::clone(&sandboxes)).await;
        harness
            .await_state(host, |state| matches!(state, HostState::Connected { .. }))
            .await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        let planned = service
            .probe(ProbeRequest {
                target: ProbeDestination::Ssh {
                    tailscale: None,
                    destination: crate::tensorlake::hosts::test_support::destination(
                        "farhelm-host-k7q2-gpu-dev-m3x9",
                    ),
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            })
            .await
            .unwrap();
        let ProbeResponse::Provisionable { probe_id, plan, .. } = planned else {
            panic!("an absent supervisor must be offered setup: {planned:?}")
        };
        let update = service.plan_update(host).await.unwrap();
        assert_eq!(backend.probes.load(std::sync::atomic::Ordering::SeqCst), 2);

        let before = stored_row(&harness.store, host).await;
        assert_ne!(before.remote_farhelm.as_deref(), plan.farhelm_path.to_str());
        assert_ne!(before.remote_state_dir.as_deref(), plan.state_dir.to_str());
        sandboxes.set(crate::tensorlake::api::SandboxStatus::Suspended);
        harness.fleet.kill_connection(host);
        harness
            .await_state(host, |state| matches!(state, HostState::Suspended { .. }))
            .await;
        let refusal = service
            .start_add(ordinary_add(probe_id))
            .await
            .expect_err("confirmation must refuse before changing the connection");
        assert!(
            format!("{refusal:#}").contains("resume the sandbox first"),
            "{refusal:#}"
        );
        service
            .start_update(
                host,
                ProvisionRequest {
                    probe_id: update.probe_id,
                },
            )
            .await
            .unwrap();
        let updated = wait_finished(&service, host).await;
        assert_eq!(updated.status, RunStatus::Failed, "{updated:?}");
        assert!(
            updated
                .message
                .as_deref()
                .is_some_and(|message| message.contains("resume the sandbox first")),
            "{updated:?}"
        );
        let after = stored_row(&harness.store, host).await;
        assert_eq!(after.remote_farhelm, before.remote_farhelm);
        assert_eq!(after.remote_state_dir, before.remote_state_dir);
        assert!(matches!(
            harness.manager.state(host),
            Some(HostState::Suspended { .. })
        ));
        assert_eq!(
            backend.probes.load(std::sync::atomic::Ordering::SeqCst),
            2,
            "neither confirmed run probed anything"
        );
        assert!(backend.operations.lock().unwrap().is_empty());
    }

    /// Script the next probe's ownership refusal and return the same owner
    /// the confirmation would display. An identityless supervisor can
    /// report its owner without providing the identity needed for takeover.
    fn report_supervisor_owner(
        backend: &FakeBackend,
        root: &Path,
        host_identity: Option<&str>,
    ) -> farhelm_proto::HelmOwnerRefusal {
        let owner = farhelm_proto::HelmOwnerRefusal {
            tag: "ab12".into(),
            owner_revision: "owner-1".into(),
            connected: false,
            last_connected_at: 42,
        };
        *backend.probe.lock().unwrap() = Some(Ok(ProbeObservation::OwnedSupervisor {
            owner: owner.clone(),
            build_version: "test-build".into(),
            host_identity: host_identity.map(str::to_string),
            dial_farhelm: root.join("lib/farhelm"),
            dial_state_dir: Some(root.join("state")),
        }));
        owner
    }

    /// Add host can register an owned supervisor only after a person
    /// confirms takeover. The agent gets a remedy that works before the
    /// host has a row in Hosts.
    ///
    /// The confirmation has to reach the supervisor, which is what moves
    /// control: the first hello after it asks to take over from the owner the
    /// person saw, on the installation they saw, even when an earlier dial
    /// failed. It counts once: the person agreed to replace the owner they
    /// were shown, so a later connection asks for nothing.
    #[farhelm_testtrace::test]
    async fn takeover_discovery_waits_for_one_user_confirmation() {
        use farhelm_proto::io::{FrameReader, FrameWriter, read_hello};

        /// A supervisor that accepts one connection's hello as the owned
        /// installation, hands over what the helm said about itself, and keeps
        /// the connection up until the fleet drops it.
        fn owned_supervisor() -> (
            tokio::io::DuplexStream,
            tokio::sync::oneshot::Receiver<farhelm_proto::HelmHello>,
        ) {
            let (client, server) = tokio::io::duplex(4096);
            let (heard, hello) = tokio::sync::oneshot::channel();
            tokio::spawn(async move {
                let (reader, writer) = tokio::io::split(server);
                let mut reader = FrameReader::new(reader);
                let mut writer = FrameWriter::new(writer);
                let request = read_hello(&mut reader).await.unwrap();
                let ControlMsg::Hello {
                    helm: Some(helm), ..
                } = request
                else {
                    panic!("a helm introduces itself: {request:?}");
                };
                let mut reply = ControlMsg::hello("supervisor");
                let ControlMsg::Hello { host_identity, .. } = &mut reply else {
                    unreachable!("hello constructor");
                };
                *host_identity = Some("owned-installation".into());
                writer.write_control(&reply).await.unwrap();
                let _ = heard.send(helm);
                while let Ok(Some(_)) = reader.read_frame().await {}
            });
            (client, hello)
        }

        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        let mut agent = new_entry_probe("builder.example", Some("builder"));
        agent.new_entry.as_mut().unwrap().from_agent = true;
        report_supervisor_owner(&backend, root.path(), Some("owned-installation"));
        let refused = service
            .probe(agent)
            .await
            .expect_err("an agent cannot offer takeover");
        assert!(
            matches!(
                refused.downcast_ref::<ProvisioningRequestError>(),
                Some(ProvisioningRequestError::Refused(message))
                    if message == "Another Farhelm (ab12) manages this host. To take it over, close this dialog and choose Add host in Hosts."
            ),
            "{refused:#}"
        );
        assert!(!probe_unused(&backend), "the owned supervisor answered");
        assert_eq!(harness.store.list_hosts().await.unwrap().len(), 1);

        let owner = report_supervisor_owner(&backend, root.path(), Some("owned-installation"));
        let offered = service
            .probe(new_entry_probe("builder.example", Some("builder")))
            .await
            .unwrap();
        let ProbeResponse::OwnedElsewhere {
            probe_id,
            owner: displayed,
        } = offered
        else {
            panic!("expected consent for an owned supervisor, got {offered:?}");
        };
        assert_eq!(displayed, owner);
        assert_eq!(harness.store.list_hosts().await.unwrap().len(), 1);
        harness.fleet.take_down_next_host();
        let response = service
            .confirm_takeover(ProvisionRequest {
                probe_id: probe_id.clone(),
            })
            .await
            .unwrap();
        let ProbeResponse::Discovered {
            host_id,
            host_identity,
            ..
        } = response
        else {
            panic!("an accepted takeover registers the discovered host");
        };
        assert_eq!(host_identity.as_deref(), Some("owned-installation"));
        let row = stored_row(&harness.store, host_id).await;
        assert_eq!(row.destination.as_deref(), Some("builder.example"));
        assert_eq!(
            row.remote_farhelm.as_deref(),
            root.path().join("lib/farhelm").to_str()
        );
        assert!(matches!(
            service
                .confirm_takeover(ProvisionRequest { probe_id })
                .await
                .unwrap_err()
                .downcast_ref::<ProvisioningRequestError>(),
            Some(ProvisioningRequestError::UnknownPlan)
        ));
        assert!(backend.operations.lock().unwrap().is_empty());

        harness
            .await_state(host_id, |state| {
                matches!(state, HostState::Unreachable { .. })
            })
            .await;
        let (peer, hello) = owned_supervisor();
        harness.fleet.edit(host_id, |script| {
            script.reachable = true;
            script.identity = Some("owned-installation".into());
            script.peer = Some(peer);
        });
        assert!(harness.manager.retry_now(host_id).await.unwrap());
        let asked = tokio::time::timeout(Duration::from_secs(30), hello)
            .await
            .expect("the retry reaches the supervisor")
            .unwrap();
        assert_eq!(asked.take_over.as_ref(), Some(&owner.owner_revision));
        assert_eq!(
            asked.expected_host_identity.as_deref(),
            Some("owned-installation")
        );
        harness.await_refreshed(host_id).await;

        let (peer, hello) = owned_supervisor();
        harness
            .fleet
            .edit(host_id, |script| script.peer = Some(peer));
        harness.fleet.kill_connection(host_id);
        let again = tokio::time::timeout(Duration::from_secs(30), hello)
            .await
            .expect("the helm reconnects")
            .unwrap();
        assert_eq!(again.take_over, None, "the confirmation was already used");
        assert_eq!(
            again.expected_host_identity.as_deref(),
            Some("owned-installation")
        );
    }

    /// Take over needs the host's install identity. Both entrances must
    /// explain why it is unavailable when the supervisor gives only its owner.
    #[farhelm_testtrace::test]
    async fn a_new_owned_host_without_install_identity_explains_the_refusal() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        let before = harness.store.list_hosts().await.unwrap().len();
        for from_agent in [false, true] {
            let mut request = new_entry_probe("identityless.example", None);
            request.new_entry.as_mut().unwrap().from_agent = from_agent;
            report_supervisor_owner(&backend, root.path(), None);
            let refused = service
                .probe(request)
                .await
                .expect_err("takeover needs an identity");
            assert!(
                matches!(
                    refused.downcast_ref::<ProvisioningRequestError>(),
                    Some(ProvisioningRequestError::Refused(message))
                        if message == "Another Farhelm (ab12) manages this host. Farhelm cannot take it over because the host reported no install identity."
                ),
                "from_agent={from_agent}: {refused:#}"
            );
            assert!(!probe_unused(&backend), "the owned supervisor answered");
            assert_eq!(harness.store.list_hosts().await.unwrap().len(), before);
        }
        assert!(backend.operations.lock().unwrap().is_empty());
    }

    /// Setup can discover different ownership before the connection actor
    /// does. A row already exists, so the remedy still points to Hosts.
    #[farhelm_testtrace::test]
    async fn an_owned_host_found_during_setup_points_to_take_over_in_hosts() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let destination = "owner.example";
        let host = harness
            .store
            .add_ssh_host(destination, None, None)
            .await
            .unwrap();
        assert_eq!(
            stored_row(&harness.store, host)
                .await
                .destination
                .as_deref(),
            Some(destination)
        );
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        let request = ProbeRequest {
            target: ProbeDestination::Ssh {
                destination: destination.into(),
                tailscale: None,
            },
            remote_farhelm: None,
            remote_state_dir: None,
            new_entry: None,
        };
        // Even an identityless observation keeps the remedy for a listed host.
        report_supervisor_owner(&backend, root.path(), None);
        let refused = service
            .probe(request)
            .await
            .expect_err("the host has another owner");
        assert!(
            matches!(
                refused.downcast_ref::<ProvisioningRequestError>(),
                Some(ProvisioningRequestError::Refused(message))
                    if message == "Another Farhelm (ab12) manages this host. Use Take over in Hosts first."
            ),
            "{refused:#}"
        );
        assert!(!probe_unused(&backend), "the owned supervisor answered");
        assert!(backend.operations.lock().unwrap().is_empty());
    }

    /// The sessions connection learns about the other owner independently
    /// of the provisioning probe. Only this hello can put Take over in Hosts.
    fn ownership_refusal_peer() -> (tokio::io::DuplexStream, tokio::task::JoinHandle<()>) {
        use farhelm_proto::io::{FrameReader, FrameWriter, read_hello};

        let (client, server) = tokio::io::duplex(4096);
        let peer = tokio::spawn(async move {
            let (reader, writer) = tokio::io::split(server);
            let request = read_hello(&mut FrameReader::new(reader)).await.unwrap();
            assert!(matches!(request, ControlMsg::Hello { helm: Some(_), .. }));
            let mut reply = ControlMsg::hello("supervisor");
            let ControlMsg::Hello {
                host_identity,
                helm_owner_refusal,
                ..
            } = &mut reply
            else {
                unreachable!("hello constructor");
            };
            *host_identity = Some("owned-installation".into());
            *helm_owner_refusal = Some(farhelm_proto::HelmOwnerRefusal {
                tag: "ab12".into(),
                owner_revision: "owner-1".into(),
                connected: true,
                last_connected_at: 42,
            });
            FrameWriter::new(writer)
                .write_control(&reply)
                .await
                .unwrap();
        });
        (client, peer)
    }

    /// A registered host frozen on ownership cannot even start the
    /// provisioning probes behind Setup, Update or uninstall. The refusals
    /// must leave the connection alone so Take over stays available.
    #[farhelm_testtrace::test]
    async fn an_owned_elsewhere_host_refuses_setup_update_and_uninstall() {
        let (client, peer) = ownership_refusal_peer();
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh(
                "owner.example",
                HostScript {
                    peer: Some(client),
                    ..HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        let state = harness
            .await_state(host, |state| {
                matches!(state, HostState::OwnedElsewhere { .. })
            })
            .await;
        assert!(!state.is_connected());
        peer.await.unwrap();
        let before = harness.manager.nudge_revision(host);
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        let setup = ProbeRequest {
            target: ProbeDestination::Ssh {
                destination: "owner.example".into(),
                tailscale: None,
            },
            remote_farhelm: None,
            remote_state_dir: None,
            new_entry: None,
        };
        assert!(
            service
                .probe(setup)
                .await
                .unwrap_err()
                .to_string()
                .contains("ab12")
        );
        assert!(refused_update(service.plan_update(host).await.unwrap_err()).contains("ab12"));
        assert!(
            service
                .plan_uninstall(host)
                .await
                .unwrap_err()
                .to_string()
                .contains("ab12")
        );
        assert_eq!(backend.probes.load(std::sync::atomic::Ordering::SeqCst), 0);
        assert!(backend.operations.lock().unwrap().is_empty());
        assert_eq!(harness.manager.nudge_revision(host), before);
    }

    /// Both the plan and its final check can be the first to discover another owner.
    /// Count requests at dispatch, since the actor can combine several before it dials.
    #[farhelm_testtrace::test]
    async fn setup_and_update_refresh_once_on_finding_another_owner() {
        for (setup, confirm) in [(true, false), (false, false), (true, true), (false, true)] {
            let (builder, host) = FleetBuilder::new()
                .await
                .ssh("owner.example", HostScript::default())
                .await;
            let harness = builder.start().await;
            harness.await_refreshed(host).await;
            let root = tempfile::tempdir().unwrap();
            let backend = FakeBackend::absent(root.path().into());
            let service = service(&harness, backend.clone(), root.path());
            let probe = || known_ssh_probe("owner.example");
            if confirm {
                // Hold the final check so any nudge to register the host
                // belongs to the baseline, never to the refusal.
                let probe_id = if setup {
                    let ProbeResponse::Provisionable { probe_id, .. } =
                        service.probe(probe()).await.unwrap()
                    else {
                        panic!("an absent host should offer setup")
                    };
                    probe_id
                } else {
                    service.plan_update(host).await.unwrap().probe_id
                };
                backend
                    .block_probe
                    .store(true, std::sync::atomic::Ordering::SeqCst);
                let run = if setup {
                    service.start_add(ordinary_add(probe_id)).await.unwrap()
                } else {
                    service
                        .start_update(host, ProvisionRequest { probe_id })
                        .await
                        .unwrap()
                };
                assert_eq!(run.host_id, host);
                tokio::time::timeout(Duration::from_secs(5), backend.entered.notified())
                    .await
                    .expect("confirmed run reached its final check");
            }
            let before = harness.manager.nudge_revision(host);
            report_supervisor_owner(&backend, root.path(), Some("owned-installation"));
            let message = if confirm {
                backend.release.notify_one();
                let failed = wait_finished(&service, host).await;
                assert_eq!(failed.status, RunStatus::Failed, "{failed:?}");
                failed.message.unwrap()
            } else if setup {
                service.probe(probe()).await.unwrap_err().to_string()
            } else {
                refused_update(service.plan_update_for_ui(host).await.unwrap_err())
            };
            assert!(message.contains("Take over"), "{message}");
            assert_eq!(
                harness.manager.nudge_revision(host),
                before + 1,
                "setup={setup}, confirm={confirm}"
            );
            assert!(backend.operations.lock().unwrap().is_empty());
        }
    }

    /// An ownership refusal can also reveal that this address now reaches another entry's machine.
    /// Update prompts a new hello. Only an unclaimed replacement can be adopted, so the connection
    /// must name the other entry when it holds that identity, even though another helm owns the peer.
    #[farhelm_testtrace::test]
    async fn an_update_refresh_checks_for_a_duplicate_before_offering_adopt_on_an_owner_refusal() {
        for claimed in [true, false] {
            let sibling_identity = if claimed {
                "owned-installation"
            } else {
                "unrelated"
            };
            let (builder, host) = FleetBuilder::new()
                .await
                .ssh(
                    "old.example",
                    HostScript {
                        identity: Some("original".into()),
                        ..Default::default()
                    },
                )
                .await;
            let (builder, sibling) = builder
                .ssh(
                    "sibling.example",
                    HostScript {
                        identity: Some(sibling_identity.into()),
                        ..Default::default()
                    },
                )
                .await;
            let harness = builder.start().await;
            harness.await_refreshed_as(host, "original", 0).await;
            harness
                .await_refreshed_as(sibling, sibling_identity, 0)
                .await;

            // Keep the original connection up. Only Update's refresh should reach this peer.
            let (client, peer) = ownership_refusal_peer();
            harness
                .fleet
                .edit(host, |script| script.peer = Some(client));
            let root = tempfile::tempdir().unwrap();
            let backend = FakeBackend::supervisor(root.path().into());
            report_supervisor_owner(&backend, root.path(), Some("owned-installation"));
            let service = service(&harness, backend, root.path());
            let refusal = refused_update(service.plan_update_for_ui(host).await.unwrap_err());
            assert!(refusal.contains("ab12"), "{refusal}");
            let settled = harness
                .await_state(host, |state| {
                    matches!(
                        state,
                        HostState::Duplicate { .. }
                            | HostState::IdentityMismatch { .. }
                            | HostState::OwnedElsewhere { .. }
                    )
                })
                .await;
            peer.await.unwrap();
            let expected = if claimed {
                HostState::Duplicate {
                    twin: sibling,
                    identity: "owned-installation".into(),
                }
            } else {
                HostState::IdentityMismatch {
                    recorded: "original".into(),
                    reported: "owned-installation".into(),
                }
            };
            assert_eq!(settled, expected);
            let rows = harness.store.list_hosts().await.unwrap();
            let row = rows.iter().find(|row| row.id == host).unwrap();
            assert_eq!(row.host_identity.as_deref(), Some("original"));
        }
    }

    /// The connection can make an offer while Update is still probing.
    /// Keep it usable even if the probe got a different answer.
    #[farhelm_testtrace::test]
    async fn a_late_refusal_keeps_the_connections_offer() {
        for (owned, probe_found_owner) in
            [(false, false), (true, true), (false, true), (true, false)]
        {
            // An owner refusal from a different installation would offer Adopt first.
            let identity = if owned { "owned-installation" } else { "old" };
            let (builder, host) = FleetBuilder::new()
                .await
                .ssh(
                    "race.example",
                    HostScript {
                        identity: Some(identity.into()),
                        ..Default::default()
                    },
                )
                .await;
            let harness = builder.start().await;
            harness.await_refreshed_as(host, identity, 0).await;
            let root = tempfile::tempdir().unwrap();
            let backend = FakeBackend::supervisor(root.path().into());
            if probe_found_owner {
                report_supervisor_owner(&backend, root.path(), Some(identity));
            }
            backend
                .block_probe
                .store(true, std::sync::atomic::Ordering::SeqCst);
            let service = service(&harness, backend.clone(), root.path());
            let checking = tokio::spawn(async move { service.plan_update_for_ui(host).await });
            tokio::time::timeout(Duration::from_secs(5), backend.entered.notified())
                .await
                .expect("Update reached the live probe");
            let peer = if owned {
                let (client, peer) = ownership_refusal_peer();
                harness
                    .fleet
                    .edit(host, |script| script.peer = Some(client));
                Some(peer)
            } else {
                harness.fleet.edit(host, |script| {
                    script.identity = Some("test-identity".into())
                });
                None
            };
            harness.fleet.kill_connection(host);
            let offered = |state: &HostState| {
                if owned {
                    matches!(state, HostState::OwnedElsewhere { .. })
                } else {
                    matches!(state, HostState::IdentityMismatch { .. })
                }
            };
            harness.await_state(host, offered).await;
            if let Some(peer) = peer {
                peer.await.unwrap();
            }
            let before = harness.manager.nudge_revision(host);
            backend.release.notify_one();
            let message = refused_update(checking.await.unwrap().unwrap_err());
            assert!(
                message.contains(if probe_found_owner {
                    "Take over"
                } else {
                    "Adopt"
                }),
                "{message}"
            );
            assert_eq!(harness.manager.nudge_revision(host), before);
            assert!(offered(&harness.manager.state(host).unwrap()));
            if !owned {
                harness.manager.adopt(host, "test-identity").await.unwrap();
            }
        }
    }

    /// The downgrade refusal must still name both versions when it is a
    /// replacement machine that runs the newer release. The identity change
    /// should prompt one refresh whichever check found it.
    #[farhelm_testtrace::test]
    async fn a_newer_replacement_still_prompts_a_connection_refresh() {
        for confirm in [false, true] {
            let (harness, host, root, backend, service) =
                uninstall_fixture(Vec::new(), false).await;
            *service.helm_build_override.lock().unwrap() = Some("2.0.0".into());
            let plan = if confirm {
                Some(service.plan_update(host).await.unwrap())
            } else {
                None
            };
            *backend.probe.lock().unwrap() = Some(Ok(ProbeObservation::Supervisor {
                database_schema: None,
                build_version: "3.0.0".into(),
                host_identity: Some("replacement".into()),
                dial_farhelm: root.path().join("lib/farhelm"),
                dial_state_dir: Some(root.path().join("state")),
            }));
            let before = harness.manager.nudge_revision(host);
            let refusal = if let Some(plan) = plan {
                service
                    .start_update(
                        host,
                        ProvisionRequest {
                            probe_id: plan.probe_id,
                        },
                    )
                    .await
                    .unwrap();
                let failed = wait_finished(&service, host).await;
                assert_eq!(failed.status, RunStatus::Failed, "{failed:?}");
                failed.message.unwrap()
            } else {
                refused_update(service.plan_update(host).await.unwrap_err())
            };
            assert!(
                refusal.contains("3.0.0") && refusal.contains("2.0.0"),
                "{refusal}"
            );
            assert_eq!(harness.manager.nudge_revision(host), before + 1);
            assert!(backend.operations.lock().unwrap().is_empty());
        }
    }

    /// A working connection can survive a change at the address. The final
    /// probe of an automatic Update must leave it up even when that probe is
    /// the first to discover the replacement or the other owner.
    #[farhelm_testtrace::test]
    async fn automatic_confirmation_leaves_the_sessions_connection_alone() {
        for owned in [false, true] {
            let (harness, host, root, backend, service) =
                uninstall_fixture(Vec::new(), false).await;
            harness.state._automatic_updates.stop();
            *service.helm_build_override.lock().unwrap() = Some("2.0.0".into());
            let previous = harness.manager.status(host).unwrap().incarnation;
            harness
                .fleet
                .edit(host, |script| script.build = "1.0.0".into());
            harness.fleet.kill_connection(host);
            harness.await_refreshed_after(host, previous).await;
            let connected = harness.manager.status(host).unwrap();
            let plan = service.plan_update(host).await.unwrap();
            if owned {
                report_supervisor_owner(&backend, root.path(), Some(UNINSTALL_IDENTITY));
            } else {
                backend
                    .repeat_probe
                    .lock()
                    .unwrap()
                    .as_mut()
                    .unwrap()
                    .identity = Some("replacement".into());
            }
            let before = harness.manager.nudge_revision(host);
            service
                .start_automatic_update(
                    host,
                    connected.entry_uuid,
                    connected.incarnation,
                    ProvisionRequest {
                        probe_id: plan.probe_id,
                    },
                    AutomaticAdmission::Scan,
                )
                .await
                .unwrap()
                .expect("the old build was eligible");
            let failed = wait_finished(&service, host).await;
            assert_eq!(failed.status, RunStatus::Failed, "{failed:?}");
            let message = failed.message.unwrap();
            assert!(
                message.contains(if owned { "Take over" } else { "Adopt" }),
                "{message}"
            );
            assert_eq!(harness.manager.nudge_revision(host), before);
            assert_eq!(
                harness.manager.status(host).unwrap().incarnation,
                connected.incarnation
            );
        }
    }

    /// Retired and Sign-in needed both have no connection. A refusal must
    /// revive a dead actor but leave a saved wait for the user to resolve.
    #[farhelm_testtrace::test]
    async fn a_refusal_revives_a_retired_host_but_keeps_a_saved_sign_in_wait() {
        let (builder, retired) = FleetBuilder::new()
            .await
            .ssh(
                "retired.example",
                HostScript {
                    panic_on_dial: true,
                    ..Default::default()
                },
            )
            .await;
        let (builder, waiting) = builder.ssh("waiting.example", HostScript::default()).await;
        let row = stored_row(builder.store(), waiting).await;
        assert!(
            builder
                .store()
                .set_sign_in_needed(waiting, &DialedAs::of(&row))
                .await
                .unwrap()
        );
        let harness = builder.start().await;
        harness
            .await_state(waiting, |state| matches!(state, HostState::SignInNeeded))
            .await;
        harness
            .await_state(retired, |state| matches!(state, HostState::Retired { .. }))
            .await;
        harness
            .fleet
            .edit(retired, |script| script.panic_on_dial = false);
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().into());
        let service = service(&harness, backend.clone(), root.path());
        let reason = refusal_text(service.plan_uninstall(retired).await.unwrap_err());
        assert!(
            reason.contains("Choose Retry")
                && reason.ends_with(super::uninstall_refusal::REMOVE_INSTEAD),
            "{reason}"
        );
        let before = harness.manager.nudge_revision(waiting);
        for host in [waiting, retired] {
            report_supervisor_owner(&backend, root.path(), None);
            assert!(
                refused_update(service.plan_update(host).await.unwrap_err()).contains("Take over")
            );
        }
        harness.await_refreshed(retired).await;
        assert_eq!(harness.manager.nudge_revision(waiting), before + 1);
        assert!(stored_row(&harness.store, waiting).await.sign_in_needed);
        assert!(matches!(
            harness.manager.state(waiting),
            Some(HostState::SignInNeeded)
        ));
    }

    /// UPDATE binds the confirmed mutation to the identity observed during
    /// planning. A different answer in the final preflight must refuse the
    /// run and ask the sessions connection to check for the new identity.
    #[farhelm_testtrace::test]
    async fn confirmed_update_rechecks_identity_before_mutation() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let host = harness
            .store
            .add_ssh_host("identity.example", None, None)
            .await
            .unwrap();
        let row = harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        harness
            .store
            .record_first_contact(host, &DialedAs::of(&row), "expected-identity")
            .await
            .unwrap();
        harness.manager.sync_registry().await.unwrap();
        let backend = FakeBackend::supervisor(root.path().to_path_buf());
        *backend.probe.lock().unwrap() = Some(Ok(ProbeObservation::Supervisor {
            database_schema: None,
            build_version: "planned".to_string(),
            host_identity: Some("expected-identity".to_string()),
            dial_farhelm: root.path().join("lib/farhelm"),
            dial_state_dir: Some(root.path().join("state")),
        }));
        let service = service(&harness, backend.clone(), root.path());
        let plan = service.plan_update(host).await.unwrap();
        *backend.probe.lock().unwrap() = Some(Ok(ProbeObservation::Supervisor {
            database_schema: None,
            build_version: "changed".to_string(),
            host_identity: Some("other-identity".to_string()),
            dial_farhelm: root.path().join("lib/farhelm"),
            dial_state_dir: Some(root.path().join("state")),
        }));
        let before = harness.manager.nudge_revision(host);
        let accepted = service
            .start_update(
                host,
                ProvisionRequest {
                    probe_id: plan.probe_id,
                },
            )
            .await
            .unwrap();
        let failed = wait_finished(&service, accepted.host_id).await;
        assert_eq!(harness.manager.nudge_revision(host), before + 1);
        assert_eq!(failed.status, RunStatus::Failed);
        assert_eq!(
            failed.message.as_deref(),
            Some(
                "Farhelm can't update this host because it now reports host ID \"other-identity\" \
                 instead of the expected \"expected-identity\". Choose Adopt or fix this host's \
                 destination first."
            )
        );
        assert!(backend.operations.lock().unwrap().is_empty());
    }

    /// Setup and Update retain registration failures separately. A valid
    /// ID whose quoted form fills the diagnostic excerpt must leave the
    /// holder and remedy visible in both runs.
    #[farhelm_testtrace::test]
    async fn confirmed_add_and_update_keep_duplicate_advice_after_a_long_escaped_id() {
        let identity = "\u{1}".repeat(256);
        let quoted = crate::manager::peer_text(&identity);
        assert_ne!(
            crate::diagnostic::display_lines(&quoted),
            quoted,
            "the ordinary diagnostic excerpt must cut the quoted ID"
        );
        let (builder, holder) = FleetBuilder::new()
            .await
            .ssh(
                "holder.example",
                HostScript {
                    identity: Some(identity.clone()),
                    ..HostScript::default()
                },
            )
            .await;
        let (builder, target) = builder.ssh("update.example", HostScript::default()).await;
        let harness = builder.start().await;
        harness.await_refreshed_as(holder, &identity, 0).await;
        harness.await_refreshed(target).await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        let response = service
            .probe(known_ssh_probe("race.example"))
            .await
            .unwrap();
        let ProbeResponse::Provisionable { probe_id, .. } = response else {
            panic!("initial absence must return a plan")
        };
        *backend.repeat_probe.lock().unwrap() = Some(RepeatProbe {
            identity: Some(identity),
            dial_farhelm: root.path().join("late/farhelm"),
            dial_state_dir: Some(root.path().join("late/state")),
        });
        let accepted = service.start_add(ordinary_add(probe_id)).await.unwrap();
        let add = wait_finished(&service, accepted.host_id).await;

        // With no ID on record, Update accepts the probe's ID at planning.
        // The same answer at confirmation takes it to registration.
        assert_eq!(stored_row(&harness.store, target).await.host_identity, None);
        let plan = service.plan_update(target).await.unwrap();
        let accepted = service
            .start_update(
                target,
                ProvisionRequest {
                    probe_id: plan.probe_id,
                },
            )
            .await
            .unwrap();
        let update = wait_finished(&service, accepted.host_id).await;
        for (operation, view) in [("Add", add), ("Update", update)] {
            assert_eq!(view.status, RunStatus::Failed, "{operation}");
            let message = view.message.unwrap();
            assert!(!message.contains('\u{1}'), "{operation}");
            assert!(message.contains(&quoted), "{operation}: {message}");
            assert!(
                message.contains("matched \"holder.example\""),
                "{operation}: {message}"
            );
            assert!(
                message.contains("remove whichever entry"),
                "{operation}: {message}"
            );
            assert!(
                message.ends_with("choose Retry from its menu."),
                "{operation}: {message}"
            );
        }
        assert!(backend.operations.lock().unwrap().is_empty());
    }

    /// Confirmation closes the absence race: a supervisor that starts after
    /// planning is registered and used as-is without any plan action. Even
    /// a newer release is usable, since there is no install to refuse, both
    /// here and when the same supervisor answers a later discovery.
    #[farhelm_testtrace::test]
    async fn confirmed_add_reprobes_and_uses_a_new_supervisor_as_is() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        *service.helm_build_override.lock().unwrap() = Some("2.0.0".into());
        let response = service
            .probe(ProbeRequest {
                target: ProbeDestination::Ssh {
                    destination: "race.example".to_string(),
                    tailscale: None,
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            })
            .await
            .unwrap();
        let ProbeResponse::Provisionable { probe_id, .. } = response else {
            panic!("initial absence must return a plan")
        };
        let running = || ProbeObservation::Supervisor {
            database_schema: None,
            build_version: "3.0.0".to_string(),
            host_identity: Some("late-identity".to_string()),
            dial_farhelm: root.path().join("late/farhelm"),
            dial_state_dir: Some(root.path().join("late/state")),
        };
        *backend.installed.lock().unwrap() = Ok(Some("3.0.0"));
        *backend.probe.lock().unwrap() = Some(Ok(running()));
        let accepted = service.start_add(ordinary_add(probe_id)).await.unwrap();
        let view = wait_finished(&service, accepted.host_id).await;
        assert_eq!(view.status, RunStatus::Completed);
        assert!(
            view.steps
                .iter()
                .all(|step| step.status == StepStatus::Skipped)
        );
        assert!(backend.operations.lock().unwrap().is_empty());
        let row = service.host_row(accepted.host_id).await.unwrap();
        assert_eq!(row.host_identity.as_deref(), Some("late-identity"));
        assert_eq!(
            row.remote_farhelm.as_deref(),
            Some(root.path().join("late/farhelm").to_str().unwrap())
        );
        *backend.probe.lock().unwrap() = Some(Ok(running()));
        let response = service
            .probe(known_ssh_probe("race.example"))
            .await
            .unwrap();
        assert!(
            matches!(response, ProbeResponse::Discovered { host_id, .. } if host_id == accepted.host_id)
        );
        assert!(backend.operations.lock().unwrap().is_empty());
    }

    /// A slow upload needs visible progress, but a byte that doesn't
    /// change the displayed amount shouldn't wake every fleet subscriber.
    /// Hold the upload open across two distinct amounts and a third
    /// report that rounds to the second. Completion clears the amount.
    #[farhelm_testtrace::test]
    async fn upload_progress_publishes_only_new_amounts() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let host = harness
            .store
            .add_ssh_host("upload.example", None, None)
            .await
            .unwrap();
        harness.manager.sync_registry().await.unwrap();
        harness.await_refreshed(host).await;
        let backend = FakeBackend::absent(root.path().to_owned());
        let (hold, held) = tokio::sync::oneshot::channel();
        *backend.hold_upload.lock().unwrap() = Some(hold);
        let service = service(&harness, backend.clone(), root.path());
        let plan = service.plan_update(host).await.unwrap();
        service
            .start_update(
                host,
                ProvisionRequest {
                    probe_id: plan.probe_id,
                },
            )
            .await
            .unwrap();
        let progress = tokio::time::timeout(Duration::from_secs(5), held)
            .await
            .expect("the run reached the upload")
            .unwrap();
        let view = service.view(host).await.unwrap();
        assert_eq!(view.steps[1].step, "upload-farhelm");
        assert_eq!(view.steps[1].status, StepStatus::Running);
        assert_eq!(view.steps[1].message, None);

        // Update can still be reconnecting the host after saving its paths.
        // Every connection change wakes the same fleet feed as the upload.
        // Join the connection tasks while the fake backend holds the upload
        // open, then end the run at the next step, before it needs to attach.
        harness.manager.shutdown_and_wait().await;
        *backend.fail.lock().unwrap() = Some("install-farhelm".into());

        const MIB: u64 = 1024 * 1024;
        let mut feed = harness.manager.events().subscribe();
        for (received, text) in [(MIB / 2, "0.5 of 48.0 MiB"), (12 * MIB, "12.0 of 48.0 MiB")] {
            let before = *feed.borrow_and_update();
            progress.send(Some((received, 48 * MIB))).unwrap();
            tokio::time::timeout(Duration::from_secs(5), feed.changed())
                .await
                .expect("a new amount wakes the fleet")
                .unwrap();
            assert_eq!(*feed.borrow(), before + 1);
            let view = service.view(host).await.unwrap();
            assert_eq!(view.steps[1].status, StepStatus::Running);
            assert_eq!(view.steps[1].message.as_deref(), Some(text));
        }
        // The step consumes a pending report before polling the upload
        // again. Sample there, before the completion itself bumps the feed.
        let before = *feed.borrow();
        let (sample, mut sampled) = tokio::sync::oneshot::channel();
        *backend.on_operation.lock().unwrap() = Some((
            "upload-farhelm",
            Box::new(move || {
                sample.send(*feed.borrow()).unwrap();
            }),
        ));
        progress.send(Some((12 * MIB + 1, 48 * MIB))).unwrap();
        backend.release.notify_one();
        let view = wait_finished(&service, host).await;
        assert_eq!(sampled.try_recv().expect("the upload completed"), before);
        assert_eq!(view.steps[1].status, StepStatus::Completed);
        assert_eq!(view.steps[1].message, None);
        assert!(progress.is_closed(), "the finished step no longer listens");
    }

    /// While a run gets its files, the step that needs them shows as running,
    /// and says so when they are being downloaded.
    ///
    /// Why it matters: the first setup or update after a new release can
    /// spend minutes downloading. With no step running the list looked stuck.
    /// Specified: during the download only the payload's step is running, with
    /// "Downloading Farhelm" when the source is this helm's own release and no
    /// text for staged files, which aren't downloaded; once the files are
    /// there the first step runs and the payload's step waits again, without
    /// the text; and a download that fails leaves that step failed with the
    /// reason instead.
    #[farhelm_testtrace::test]
    async fn a_download_shows_on_the_step_that_needs_the_files() {
        for (own_release, broken) in [(true, false), (false, false), (true, true)] {
            let harness = harness().await;
            let root = tempfile::tempdir().unwrap();
            let backend = FakeBackend::absent(root.path().to_path_buf());
            backend
                .block_first
                .store(true, std::sync::atomic::Ordering::SeqCst);
            // Ends the run at the step under test without scripting a whole installation.
            *backend.fail.lock().unwrap() = Some("upload-farhelm".into());
            let (service, payloads) =
                service_with_held_payloads(&harness, backend.clone(), root.path());
            payloads
                .own_release
                .store(own_release, std::sync::atomic::Ordering::SeqCst);
            payloads
                .broken
                .store(broken, std::sync::atomic::Ordering::SeqCst);
            payloads.hold();
            let ProbeResponse::Provisionable { probe_id, .. } = service
                .probe(ProbeRequest {
                    target: ProbeDestination::Ssh {
                        destination: "download.example".into(),
                        tailscale: None,
                    },
                    remote_farhelm: None,
                    remote_state_dir: None,
                    new_entry: None,
                })
                .await
                .unwrap()
            else {
                panic!("setup of an empty host must return a plan");
            };
            let host = service
                .start_add(ordinary_add(probe_id))
                .await
                .unwrap()
                .host_id;
            // Everything but the pending steps, by index.
            let steps = async || {
                let view = service.view(host).await.unwrap();
                view.steps
                    .into_iter()
                    .enumerate()
                    .filter(|(_, step)| {
                        step.status != StepStatus::Pending || step.message.is_some()
                    })
                    .map(|(index, step)| (index, step.step, step.status, step.message))
                    .collect::<Vec<_>>()
            };

            payloads.downloading(1).await;
            let text = own_release.then(|| "Downloading Farhelm".to_string());
            assert_eq!(
                steps().await,
                [(1, "upload-farhelm".into(), StepStatus::Running, text)]
            );
            payloads.release();
            if broken {
                let failed = wait_finished(&service, host).await;
                assert_eq!(failed.status, RunStatus::Failed);
                assert!(
                    failed.steps[1]
                        .message
                        .as_deref()
                        .is_some_and(|message| message.contains("the download broke off")),
                    "{failed:?}"
                );
                assert_eq!(
                    steps().await,
                    [(
                        1,
                        "upload-farhelm".into(),
                        StepStatus::Failed,
                        failed.steps[1].message.clone()
                    )]
                );
                continue;
            }
            tokio::time::timeout(Duration::from_secs(5), backend.entered.notified())
                .await
                .expect("the first step runs once the files are there");
            assert_eq!(
                steps().await,
                [(0, "create-directories".into(), StepStatus::Running, None)]
            );
            backend.release.notify_one();
            wait_finished(&service, host).await;
        }
    }

    /// An Update checks the host after its files have arrived, so a newer
    /// Farhelm installed there during the download is noticed.
    ///
    /// Why it matters: a release download can take minutes on a slow link.
    /// Checks made before it describe a host that may since have been updated
    /// from another computer, and the run would then downgrade it. Specified:
    /// a confirmed Update asks the host nothing while its download is open; a
    /// host that reports a newer build once the files are there is refused
    /// with both versions named, and nothing on it changes.
    #[farhelm_testtrace::test]
    async fn an_update_notices_a_newer_host_after_its_download() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let host = harness
            .store
            .add_ssh_host("download.example", None, None)
            .await
            .unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let (service, payloads) =
            service_with_held_payloads(&harness, backend.clone(), root.path());
        *service.helm_build_override.lock().unwrap() = Some("2.0.0".into());
        let reports = |build: &str| {
            Some(Ok(ProbeObservation::Supervisor {
                database_schema: None,
                build_version: build.to_string(),
                host_identity: None,
                dial_farhelm: root.path().join("farhelm"),
                dial_state_dir: Some(root.path().join("state")),
            }))
        };
        *backend.probe.lock().unwrap() = reports("1.0.0");
        let planned = service.plan_update(host).await.unwrap();
        let probes = || backend.probes.load(std::sync::atomic::Ordering::SeqCst);
        assert_eq!(probes(), 1, "premise: planning asked the host once");

        payloads.hold();
        service
            .start_update(
                host,
                ProvisionRequest {
                    probe_id: planned.probe_id,
                },
            )
            .await
            .unwrap();
        payloads.downloading(1).await;
        assert_eq!(probes(), 1, "the last checks wait for the files");
        assert_eq!(
            service.view(host).await.unwrap().status,
            RunStatus::Running,
            "premise: the run is still downloading"
        );
        *backend.probe.lock().unwrap() = reports("3.0.0");
        payloads.release();

        let view = wait_finished(&service, host).await;
        assert_eq!(view.status, RunStatus::Failed);
        let message = view.message.unwrap_or_default();
        assert!(
            message.contains(
                "This host changed before Update could run, so Farhelm didn't update it:"
            ) && message.contains("3.0.0")
                && message.contains("2.0.0"),
            "{message}"
        );
        assert_eq!(probes(), 2);
        assert!(backend.operations.lock().unwrap().is_empty());
    }

    /// Plan a setup and an Update of hosts inspected as `planned`, let the
    /// inspection answer `current` while the confirmed runs still download
    /// their files, and require both runs to fail with `expected` in their
    /// message and nothing done on either host. When only facts changed, the
    /// message must also name the menu command that starts again.
    ///
    /// The change comes during the download because that is when a host has
    /// minutes to become another one, and a check made before the files
    /// arrive would miss it. The service file goes to the inspected folder,
    /// as in production, and not to the override other tests use, which would
    /// hide a changed folder.
    async fn assert_confirmation_refuses(planned: Reach, current: ReachOutcome, expected: &str) {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let arch = planned.arch;
        *backend.reach.lock().unwrap() = ReachOutcome::Supported(planned);
        let payloads = held_payloads(root.path());
        let service = ProvisioningService::injected(
            harness.store.clone(),
            Arc::clone(&harness.manager),
            backend.clone(),
            payloads.clone(),
            PlanLayout {
                override_unit_dir: None,
                ..layout(root.path())
            },
            PathBuf::from("/test/farhelm"),
        );
        let ProbeResponse::Provisionable { probe_id, plan, .. } = service
            .probe(ProbeRequest {
                target: ProbeDestination::Ssh {
                    destination: "setup.example".into(),
                    tailscale: None,
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            })
            .await
            .unwrap()
        else {
            panic!("a host without a supervisor must return a setup plan");
        };
        assert_eq!(plan.host_arch, arch);
        let store = &harness.store;
        let host = store
            .add_ssh_host("update.example", None, None)
            .await
            .unwrap();
        let update = service.plan_update(host).await.unwrap();
        assert_eq!(update.plan.host_arch, arch);

        payloads.hold();
        let setup = service.start_add(ordinary_add(probe_id)).await.unwrap();
        let request = ProvisionRequest {
            probe_id: update.probe_id,
        };
        let update = service.start_update(host, request).await.unwrap();
        payloads.downloading(2).await;
        let desktop = matches!(current, ReachOutcome::MacDesktopApp);
        let only_facts_changed = matches!(current, ReachOutcome::Supported(_));
        *backend.reach.lock().unwrap() = current;
        payloads.release();
        for (accepted, remedy) in [
            (setup, "Choose Re-run from this host's menu"),
            (update, "Choose Update from this host's menu"),
        ] {
            let view = wait_finished(&service, accepted.host_id).await;
            assert_eq!(view.status, RunStatus::Failed, "{expected}");
            let message = view.message.unwrap();
            assert!(message.contains(expected), "{expected}: {message}");
            if desktop {
                assert_eq!(
                    message,
                    super::service::mac_app_refusal(view.operation.unwrap())
                );
                assert!(message.contains("Open Farhelm on that Mac"));
                assert!(
                    view.steps
                        .iter()
                        .all(|step| step.status == StepStatus::Pending)
                );
            }
            assert!(
                !only_facts_changed || message.contains(remedy),
                "{remedy}: {message}"
            );
        }
        assert!(backend.operations.lock().unwrap().is_empty(), "{expected}");
    }

    /// Setup and Update authorize the Mac login that planning inspected.
    /// Refuse if the app now owns the next launch or the same SSH name reaches
    /// a different launchd user, including when that changes while the run is
    /// still downloading its files, which can take minutes.
    #[farhelm_testtrace::test]
    async fn confirmed_mac_provisioning_refuses_a_new_app_or_changed_target() {
        let reach = Reach {
            user_unit_dir: "/Users/dev/Library/LaunchAgents".into(),
            home: "/Users/dev".into(),
            arch: PayloadTarget::MacosAarch64,
            distro_id: "macOS".into(),
            launchd_domain: Some("user/501".into()),
        };
        let app = "Farhelm desktop app";
        assert_confirmation_refuses(reach.clone(), ReachOutcome::MacDesktopApp, app).await;
        let other_user = Reach {
            launchd_domain: Some("user/502".into()),
            ..reach.clone()
        };
        assert_confirmation_refuses(
            reach,
            ReachOutcome::Supported(other_user),
            "no longer matches what",
        )
        .await;
    }

    /// Why this matters: with no supervisor on a Linux host there is no
    /// identity to compare, so outside Tailscale, where the peer is pinned
    /// (R-HG9BC), only the inspected facts can tell that the address now
    /// leads to another machine. Setup and Update would otherwise install a
    /// program for the wrong processor, or files in folders that machine
    /// doesn't use.
    ///
    /// Spec (R-4G4QQ, R-1NQV8): a confirmed setup and a confirmed Update of a
    /// Linux host where nothing answers fail, with nothing done on the host,
    /// when its processor, its home or its service folder is no longer the
    /// planned one. When the host no longer meets the requirements, the
    /// message gives that reason.
    #[farhelm_testtrace::test]
    async fn confirmed_linux_provisioning_refuses_a_changed_target() {
        let reach = Reach {
            user_unit_dir: "/home/dev/.config/systemd/user".into(),
            home: "/home/dev".into(),
            arch: PayloadTarget::LinuxX86_64,
            distro_id: "ubuntu".into(),
            launchd_domain: None,
        };
        let changed = [
            Reach {
                arch: PayloadTarget::LinuxAarch64,
                ..reach.clone()
            },
            Reach {
                home: "/home/other".into(),
                ..reach.clone()
            },
            Reach {
                user_unit_dir: "/srv/config/systemd/user".into(),
                ..reach.clone()
            },
        ];
        for changed in changed {
            assert_confirmation_refuses(
                reach.clone(),
                ReachOutcome::Supported(changed),
                "no longer matches what",
            )
            .await;
        }
        let reason = "This host needs a running systemd user manager";
        assert_confirmation_refuses(reach, ReachOutcome::Manual(reason.into()), reason).await;
    }

    /// An SSH/auth failure is an error with the host's diagnostic, never the
    /// absence result that unlocks setup.
    #[farhelm_testtrace::test]
    async fn ssh_failure_never_offers_provisioning() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::failing_probe(root.path().to_path_buf(), "Permission denied");
        let service = service(&harness, backend, root.path());
        let before = harness.store.list_hosts().await.unwrap();
        let error = service
            .probe(ProbeRequest {
                target: ProbeDestination::Ssh {
                    destination: "user@denied".to_string(),
                    tailscale: None,
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            })
            .await
            .expect_err("an SSH failure must not become an offer");
        assert!(format!("{error:#}").contains("Permission denied"));
        assert_eq!(harness.store.list_hosts().await.unwrap(), before);
    }

    /// A probe that finds a live supervisor for a host with a failed ADD on
    /// record resolves that run but leaves another operation's busy claim
    /// alone.
    ///
    /// Why it matters: the resolution used to clear the host's busy marker
    /// unconditionally. The failed run had already released its own, so the
    /// marker it cleared belonged to someone else, typically a rerun just
    /// confirmed and still registering, and a second install or update was
    /// then accepted beside it, the two overwriting each other's progress.
    /// Specified: with a failed ADD retained and the host claimed busy, a
    /// probe that discovers a supervisor marks the failed run completed and
    /// the host is still busy afterwards.
    #[farhelm_testtrace::test]
    async fn a_probe_resolving_a_failed_add_leaves_another_busy_claim() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        *backend.fail.lock().unwrap() = Some("daemon-reload".to_string());
        let service = service(&harness, backend.clone(), root.path());
        let request = || ProbeRequest {
            target: ProbeDestination::Ssh {
                destination: "user@resolved".to_string(),
                tailscale: None,
            },
            remote_farhelm: None,
            remote_state_dir: None,
            new_entry: None,
        };
        let ProbeResponse::Provisionable { probe_id, .. } = service.probe(request()).await.unwrap()
        else {
            panic!("expected plan")
        };
        let accepted = service.start_add(ordinary_add(probe_id)).await.unwrap();
        let failed = wait_finished(&service, accepted.host_id).await;
        assert_eq!(
            failed.status,
            RunStatus::Failed,
            "test premise: the ADD failed"
        );
        // Discovery only used the supervisor as-is. It cannot vouch for
        // lingering, so it must leave an earlier warning alone.
        harness
            .store
            .save_provisioning_warning(
                accepted.host_id,
                ProvisioningOperation::Update,
                vec!["old command".into()],
            )
            .await
            .unwrap();
        let warnings = harness.store.provisioning_warnings().await.unwrap();
        assert!(warnings.contains_key(&accepted.host_id));
        // A second plan for the same host, taken while nothing answers yet, so
        // the end of the test can try to confirm it.
        let ProbeResponse::Provisionable {
            probe_id: second, ..
        } = service.probe(request()).await.unwrap()
        else {
            panic!("expected a second plan")
        };
        // Planted directly: it stands in for the claim a just-confirmed rerun
        // holds while it registers the host, a gap a few awaits long that a
        // test cannot hold open from outside.
        assert!(
            service.memory.lock().await.busy.insert(accepted.host_id),
            "test premise: the failed ADD released its own claim, and another operation now holds one"
        );

        *backend.probe.lock().unwrap() = Some(Ok(ProbeObservation::Supervisor {
            database_schema: None,
            build_version: "test-build".to_string(),
            host_identity: Some("test-identity".to_string()),
            dial_farhelm: root.path().join("farhelm"),
            dial_state_dir: Some(root.path().join("state")),
        }));
        let discovered = service.probe(request()).await.unwrap();
        assert!(
            matches!(discovered, ProbeResponse::Discovered { host_id, .. } if host_id == accepted.host_id),
            "test premise: the probe discovered a supervisor on the same host, got {discovered:?}"
        );
        let resolved = service.view(accepted.host_id).await.unwrap();
        assert_eq!(resolved.status, RunStatus::Completed);
        assert!(
            resolved
                .message
                .as_deref()
                .unwrap()
                .contains("skipped installation")
        );
        assert!(
            resolved
                .steps
                .iter()
                .any(|s| s.status == StepStatus::Skipped)
        );
        assert!(
            resolved.steps.iter().all(|s| match s.status {
                StepStatus::Completed | StepStatus::Degraded => true,
                StepStatus::Skipped => s.message.is_none(),
                _ => false,
            }),
            "discovery must retire the previous failure"
        );
        assert_eq!(
            harness.store.provisioning_warnings().await.unwrap(),
            warnings
        );
        assert!(
            service.memory.lock().await.busy.contains(&accepted.host_id),
            "another operation's busy claim must survive the resolution"
        );
        let error = service
            .start_add(ordinary_add(second))
            .await
            .expect_err("a second install must be refused while the host is busy");
        assert!(
            matches!(
                error.downcast_ref::<ProvisioningRequestError>(),
                Some(ProvisioningRequestError::Busy)
            ),
            "{error:#}"
        );
    }

    /// Confirmation registers the destination before the first plan action,
    /// and a second operation for that host is refused while the first waits.
    /// The user sees when to retry without needing to recognize a registry ID.
    #[farhelm_testtrace::test]
    async fn registration_precedes_the_run_and_busy_hosts_refuse_a_second_run() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        backend
            .block_first
            .store(true, std::sync::atomic::Ordering::SeqCst);
        *backend.fail.lock().unwrap() = Some("daemon-reload".to_string());
        *backend.registration.lock().unwrap() =
            Some((harness.store.clone(), "user@ordered".to_string()));
        let service = service(&harness, backend.clone(), root.path());
        let first = service
            .probe(ProbeRequest {
                target: ProbeDestination::Ssh {
                    destination: "user@ordered".to_string(),
                    tailscale: None,
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            })
            .await
            .unwrap();
        let ProbeResponse::Provisionable { probe_id, .. } = first else {
            panic!("expected plan")
        };
        let accepted = service.start_add(ordinary_add(probe_id)).await.unwrap();
        backend.entered.notified().await;
        let second = service
            .probe(ProbeRequest {
                target: ProbeDestination::Ssh {
                    destination: "user@ordered".to_string(),
                    tailscale: None,
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            })
            .await
            .unwrap();
        let ProbeResponse::Provisionable { probe_id, .. } = second else {
            panic!("expected second plan")
        };
        let error = service
            .start_add(ordinary_add(probe_id))
            .await
            .expect_err("the in-flight host must refuse another run");
        assert_eq!(
            error.to_string(),
            "This host is busy with another operation, such as a setup, update, or uninstall. Try again after it finishes."
        );
        let progress = service.view(accepted.host_id).await.unwrap();
        assert_eq!(progress.run_id.as_deref(), Some(accepted.run_id.as_str()));
        backend.release.notify_one();
        let _ = wait_finished(&service, accepted.host_id).await;
    }

    /// Confirming an Add for a host whose run is in flight is refused before
    /// the host's row is touched, and the refused plan stays confirmable.
    ///
    /// Why it matters: registering an Add rewrites an existing row's dial
    /// paths and drops its connection. Doing that before the busy check let a
    /// refused Add repoint a host in the middle of an Update at paths the
    /// Update never installed, and threw away the plan, so the user could not
    /// simply confirm again afterwards. Specified: while the first run is
    /// blocked, a second Add (probed with a different state directory) is
    /// refused as in flight, the host row (given paths that differ from the
    /// plan's, so a rewrite would show) is unchanged, and once the first run
    /// finishes the same confirmation is accepted.
    #[farhelm_testtrace::test]
    async fn a_refused_add_leaves_the_busy_host_row_and_its_plan_alone() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        backend
            .block_first
            .store(true, std::sync::atomic::Ordering::SeqCst);
        *backend.fail.lock().unwrap() = Some("daemon-reload".to_string());
        *backend.registration.lock().unwrap() =
            Some((harness.store.clone(), "user@busy".to_string()));
        let service = service(&harness, backend.clone(), root.path());
        let probe = |state_dir: Option<String>| ProbeRequest {
            target: ProbeDestination::Ssh {
                destination: "user@busy".to_string(),
                tailscale: None,
            },
            remote_farhelm: None,
            remote_state_dir: state_dir,
            new_entry: None,
        };
        let ProbeResponse::Provisionable { probe_id, .. } =
            service.probe(probe(None)).await.unwrap()
        else {
            panic!("expected plan")
        };
        let accepted = service.start_add(ordinary_add(probe_id)).await.unwrap();
        backend.entered.notified().await;
        // The host's first connection records who manages it (R-F3K7T). It must be over before the
        // rows are read, or its write would count as the refused Add's.
        harness
            .await_state(accepted.host_id, HostState::is_connected)
            .await;
        let ProbeResponse::Provisionable { probe_id, plan, .. } = service
            .probe(probe(Some("/elsewhere/state".to_string())))
            .await
            .unwrap()
        else {
            panic!("expected second plan")
        };
        // Give the busy host paths the pending plan would overwrite, so a
        // registration before the busy check changes the row visibly.
        harness
            .store
            .register_probed_ssh_host(
                "user@busy",
                Some("/custom/bin/farhelm"),
                Some("/custom/state"),
                None,
                None,
            )
            .await
            .unwrap();
        assert_ne!(
            plan.state_dir.to_str(),
            Some("/custom/state"),
            "test premise: the plan's paths differ from the row's"
        );
        let rows_before = harness.store.list_hosts().await.unwrap();
        let error = service
            .start_add(AddRequest {
                consent: None,
                probe_id: probe_id.clone(),
            })
            .await
            .expect_err("the in-flight host must refuse another run");
        assert!(
            matches!(
                error.downcast_ref::<ProvisioningRequestError>(),
                Some(ProvisioningRequestError::Busy)
            ),
            "{error:#}"
        );
        assert_eq!(
            harness.store.list_hosts().await.unwrap(),
            rows_before,
            "a refused Add must not rewrite the busy host's row"
        );
        backend.release.notify_one();
        let _ = wait_finished(&service, accepted.host_id).await;
        let retried = service
            .start_add(ordinary_add(probe_id))
            .await
            .expect("the refused plan is still confirmable");
        let _ = wait_finished(&service, retried.host_id).await;
    }

    /// Only host setup offers Re-run. Keep that advice out of the
    /// copyable diagnosis shared with sandbox launches.
    #[farhelm_testtrace::test]
    async fn ssh_attach_timeout_offers_rerun_once() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        *backend.fail.lock().unwrap() = Some("attach-supervisor".to_owned());
        let service = service(&harness, backend, root.path());
        let ProbeResponse::Provisionable { probe_id, .. } = service
            .probe(known_ssh_probe("timeout.example"))
            .await
            .unwrap()
        else {
            panic!("expected plan")
        };
        let accepted = service.start_add(ordinary_add(probe_id)).await.unwrap();
        let view = wait_finished(&service, accepted.host_id).await;
        assert_eq!(view.status, RunStatus::Failed);
        let failed = view
            .steps
            .iter()
            .find(|step| step.status == StepStatus::Failed)
            .unwrap();
        assert_eq!(
            failed.message.as_deref(),
            Some("timed out waiting for the supervisor to connect")
        );
        assert_eq!(
            view.message.unwrap(),
            format!(
                "{} failed. Choose Re-run in this host's menu to try again.",
                failed.name
            )
        );
    }

    /// Keep the host's explanation on the failed step alone. Escape
    /// terminal controls and preserve completed actions for the retry.
    #[farhelm_testtrace::test]
    async fn a_failing_step_is_reported_with_escaped_host_stderr() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        backend
            .stateful
            .store(true, std::sync::atomic::Ordering::SeqCst);
        *backend.fail.lock().unwrap() = Some("daemon-reload".to_string());
        let service = service(&harness, backend.clone(), root.path());
        let response = service
            .probe(ProbeRequest {
                target: ProbeDestination::Ssh {
                    destination: "failing-step.example".to_string(),
                    tailscale: None,
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            })
            .await
            .unwrap();
        let ProbeResponse::Provisionable { probe_id, .. } = response else {
            panic!("expected plan")
        };
        let accepted = service.start_add(ordinary_add(probe_id)).await.unwrap();
        let view = wait_finished(&service, accepted.host_id).await;
        assert_eq!(view.status, RunStatus::Failed);
        let message = view.message.unwrap();
        assert_eq!(
            message,
            format!(
                "{} failed. Choose Re-run in this host's menu to try again.",
                view.steps[4].name
            )
        );
        let detail = view.steps[4].message.as_deref().unwrap();
        assert!(
            detail.ends_with("host stderr: \\u{1b}[31mhost said no\nnext"),
            "{detail}"
        );
        assert_eq!(
            backend.operations.lock().unwrap().as_slice(),
            [
                "create-directories",
                "upload-farhelm",
                "install-farhelm",
                "write-unit",
                "daemon-reload"
            ]
        );
        assert!(root.path().join("lib").is_dir());
        assert!(root.path().join("state").is_dir());
        assert_eq!(
            std::fs::read(root.path().join("lib/farhelm")).unwrap(),
            b"farhelm test payload"
        );
        let unit_paths = std::fs::read_dir(root.path().join("units"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect::<Vec<_>>();
        assert_eq!(unit_paths.len(), 1);
        assert!(
            std::fs::read_to_string(&unit_paths[0])
                .unwrap()
                .contains("KillMode=process")
        );

        *backend.fail.lock().unwrap() = None;
        let retry = service
            .probe(ProbeRequest {
                target: ProbeDestination::Ssh {
                    destination: "failing-step.example".to_string(),
                    tailscale: None,
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            })
            .await
            .unwrap();
        let ProbeResponse::Provisionable { probe_id, .. } = retry else {
            panic!("the failed run must release the host for recovery")
        };
        let accepted = service.start_add(ordinary_add(probe_id)).await.unwrap();
        assert_eq!(
            wait_finished(&service, accepted.host_id).await.status,
            RunStatus::Completed
        );
    }

    /// An upload failure is its own visible step and cannot advance to
    /// installation. A new update plan may retry after the host claim is
    /// released, preserving the existing binary until the retry succeeds.
    #[farhelm_testtrace::test]
    async fn failed_remote_upload_stops_before_install_and_update_can_retry() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let host = harness
            .store
            .add_ssh_host("upload-retry.example", None, None)
            .await
            .unwrap();
        harness.manager.sync_registry().await.unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        backend
            .stateful
            .store(true, std::sync::atomic::Ordering::SeqCst);
        std::fs::create_dir_all(root.path().join("lib")).unwrap();
        std::fs::write(root.path().join("lib/farhelm"), b"old binary").unwrap();
        *backend.fail.lock().unwrap() = Some("upload-farhelm".to_string());
        let service = service(&harness, backend.clone(), root.path());

        let first = service.plan_update(host).await.unwrap();
        let accepted = service
            .start_update(
                host,
                ProvisionRequest {
                    probe_id: first.probe_id,
                },
            )
            .await
            .unwrap();
        let failed = wait_finished(&service, accepted.host_id).await;
        assert_eq!(failed.status, RunStatus::Failed);
        assert_eq!(failed.steps[1].status, StepStatus::Failed);
        assert_eq!(failed.steps[2].status, StepStatus::Pending);
        assert!(
            failed
                .message
                .unwrap()
                .starts_with(&format!("{} failed.", failed.steps[1].name))
        );
        assert_eq!(
            std::fs::read(root.path().join("lib/farhelm")).unwrap(),
            b"old binary"
        );
        assert_eq!(
            backend.operations.lock().unwrap().as_slice(),
            ["create-directories", "upload-farhelm"]
        );

        *backend.fail.lock().unwrap() = None;
        let retry = service.plan_update(host).await.unwrap();
        let accepted = service
            .start_update(
                host,
                ProvisionRequest {
                    probe_id: retry.probe_id,
                },
            )
            .await
            .unwrap();
        let completed = wait_finished(&service, accepted.host_id).await;
        assert_eq!(completed.status, RunStatus::Completed);
        assert_eq!(completed.steps[1].status, StepStatus::Completed);
        assert_eq!(completed.steps[2].status, StepStatus::Completed);
        assert_eq!(
            std::fs::read(root.path().join("lib/farhelm")).unwrap(),
            b"farhelm test payload"
        );
        assert!(
            backend
                .operations
                .lock()
                .unwrap()
                .windows(3)
                .any(|actions| actions
                    == ["create-directories", "upload-farhelm", "install-farhelm"])
        );
    }

    /// Linger success keeps the boot promise and says nothing. When lingering
    /// is refused, or fails some other way, the run still completes, and both
    /// the linger step and the finished run's own message say that sessions
    /// may end at logout and give the administrator's command.
    ///
    /// Why it matters: without lingering, closing Farhelm can end the sessions
    /// on that host. The run's summary once left out both the loss and
    /// the remedy. Its degraded step, summary and persisted warning must
    /// all give the same advice.
    #[farhelm_testtrace::test]
    async fn conditional_linger_reports_both_outcomes() {
        for failure in [
            None,
            Some("Lingering was refused"),
            Some("Lingering could not be enabled (loginctl exited with status 1)"),
        ] {
            let harness = harness().await;
            let root = tempfile::tempdir().unwrap();
            let backend = FakeBackend::absent(root.path().to_path_buf());
            *backend.linger.lock().unwrap() =
                Some(failure.map_or(Ok(()), |reason| Err(reason.to_string())));
            let service = service(&harness, backend, root.path());
            let response = service
                .probe(ProbeRequest {
                    target: ProbeDestination::Ssh {
                        destination: "linger.example".to_string(),
                        tailscale: None,
                    },
                    remote_farhelm: None,
                    remote_state_dir: None,
                    new_entry: None,
                })
                .await
                .unwrap();
            let ProbeResponse::Provisionable { probe_id, .. } = response else {
                panic!("expected plan")
            };
            let accepted = service.start_add(ordinary_add(probe_id)).await.unwrap();
            let view = wait_finished(&service, accepted.host_id).await;
            assert_eq!(view.status, RunStatus::Completed);
            let expected = failure.map(|reason| {
                format!(
                    "{reason}. The supervisor starts at login, not at boot. Sessions may end when \
                     this account's last login closes (for example, when Farhelm disconnects). To \
                     prevent that, an administrator can run: sudo loginctl enable-linger dev"
                )
            });
            assert_eq!(view.message, expected);
            let step = view
                .steps
                .iter()
                .find(|step| step.step == "enable-linger")
                .expect("Linux setup has a linger step");
            assert_eq!(step.message, expected);
            let warnings = harness.store.provisioning_warnings().await.unwrap();
            assert_eq!(
                warnings
                    .get(&accepted.host_id)
                    .map(|warning| warning.warnings.clone()),
                expected.map(|message| vec![message])
            );
        }
    }

    /// Probe and confirmed ADD share the host-scoped progress reader:
    /// provision returns 202 with an identity, then GET exposes that run.
    #[farhelm_testtrace::test]
    async fn rest_surface_starts_and_rereads_a_host_scoped_run() {
        let mut harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend, root.path());
        harness.state = Arc::new(AppState::with_provisioning(
            Arc::clone(&harness.manager),
            harness.store.clone(),
            Arc::clone(&service),
        ));
        let router = harness.router();
        let probe = router
            .clone()
            .oneshot(
                axum::http::Request::builder()
                    .method("POST")
                    .uri("/api/hosts/probe")
                    .header("host", "127.0.0.1:7433")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        r#"{"target":{"kind":"ssh","destination":"rest.example"}}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(probe.status(), StatusCode::OK);
        let probe: serde_json::Value =
            serde_json::from_slice(&to_bytes(probe.into_body(), usize::MAX).await.unwrap())
                .unwrap();
        let probe_id = probe["probe_id"].as_str().unwrap();
        let provision = router
            .clone()
            .oneshot(
                axum::http::Request::builder()
                    .method("POST")
                    .uri("/api/hosts/provision")
                    .header("host", "127.0.0.1:7433")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::json!({ "probe_id": probe_id }).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(provision.status(), StatusCode::ACCEPTED);
        let accepted: serde_json::Value =
            serde_json::from_slice(&to_bytes(provision.into_body(), usize::MAX).await.unwrap())
                .unwrap();
        let host = accepted["host_id"].as_i64().unwrap();
        let run = accepted["run_id"].as_str().unwrap().to_string();
        let finished = wait_finished(&service, host).await;
        assert_eq!(finished.status, RunStatus::Completed);
        let progress = router
            .oneshot(
                axum::http::Request::builder()
                    .method("GET")
                    .uri(format!("/api/hosts/{host}/provisioning"))
                    .header("host", "127.0.0.1:7433")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(progress.status(), StatusCode::OK);
        let progress: serde_json::Value =
            serde_json::from_slice(&to_bytes(progress.into_body(), usize::MAX).await.unwrap())
                .unwrap();
        assert_eq!(progress["run_id"], run);
        assert_eq!(progress["status"], "completed");
    }

    // -----------------------------------------------------------------------------------------------------------------
    // Removing a host the moment its run reads as ended
    // -----------------------------------------------------------------------------------------------------------------

    /// Spec: once a host's setup reads as ended, completed or failed, the
    /// host's removal (`DELETE /api/hosts/{id}`) is accepted at once: the
    /// route answers 200 and the row is gone, even while the run's task has
    /// not yet finished after publishing that end.
    ///
    /// Why: removal refuses with a 409 ("busy with a setup, update or
    /// uninstall") while a run holds the host's provisioning lock, and the
    /// run task used to keep that lock until the task ended, a moment after
    /// it published the end. A client that read "completed" and removed the
    /// host right away could land in that moment and be refused for a run
    /// that was over; the GPUI app's end-to-end smoke hit it on a loaded
    /// build machine, and the command line or anyone else removing a host
    /// right after setup could too. The run end gate parks the task right
    /// after it published the end, which is the scheduler delay that opened
    /// the gap, so the test sees the order and not a timing.
    ///
    /// The scripted provisioning backend carries the runs: one destination
    /// completes, the other fails at the install step, so both of the run's
    /// ways of ending are covered.
    #[farhelm_testtrace::test]
    async fn a_host_whose_setup_reads_as_ended_is_removed_at_once() {
        let mut harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let scripted = root.path().join("scripted");
        std::fs::create_dir(&scripted).unwrap();
        std::fs::write(scripted.join("ENABLED"), "farhelm-e2e-provisioning-v1\n").unwrap();
        std::fs::write(
            scripted.join("config.json"),
            serde_json::json!({
                "default": {},
                "targets": {"ssh:ends-failed.example": {"fail_action": "install-farhelm"}},
            })
            .to_string(),
        )
        .unwrap();
        let service = ProvisioningService::injected(
            harness.store.clone(),
            Arc::clone(&harness.manager),
            Arc::new(E2eProvisioningBackend::new(scripted.clone(), root.path()).unwrap()),
            Arc::new(E2ePayloads(scripted.join("ENABLED"))),
            layout(root.path()),
            PathBuf::from("/test/farhelm"),
        );
        harness.state = Arc::new(AppState::with_provisioning(
            Arc::clone(&harness.manager),
            harness.store.clone(),
            Arc::clone(&service),
        ));
        let router = harness.router();

        for (destination, ended) in [
            ("ends-completed.example", RunStatus::Completed),
            ("ends-failed.example", RunStatus::Failed),
        ] {
            let gate = Arc::new(service::TestBoundaryGate {
                reached: tokio::sync::Notify::new(),
                release: tokio::sync::Notify::new(),
            });
            *service.run_end_gate.lock().unwrap() = Some(Arc::clone(&gate));
            let ProbeResponse::Provisionable { probe_id, .. } = service
                .probe(new_entry_probe(destination, None))
                .await
                .unwrap()
            else {
                panic!("{destination}: the scripted backend offers a setup plan")
            };
            let accepted = service.start_add(ordinary_add(probe_id)).await.unwrap();
            let host = accepted.host_id;
            tokio::time::timeout(Duration::from_secs(10), gate.reached.notified())
                .await
                .unwrap_or_else(|_| panic!("{destination}: the run reached its end"));
            let view = service.view(host).await.unwrap();
            assert_eq!(
                (view.run_id.as_deref(), view.status),
                (Some(accepted.run_id.as_str()), ended),
                "{destination}: test premise: this run's end is what a client reads"
            );

            let (status, text) = send(
                &router,
                axum::http::Request::builder()
                    .method("DELETE")
                    .uri(format!("/api/hosts/{host}"))
                    .header("host", "127.0.0.1:7433")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{destination}: {text}");
            assert!(
                harness
                    .store
                    .list_hosts()
                    .await
                    .unwrap()
                    .iter()
                    .all(|row| row.id != host),
                "{destination}: the removal forgot the host"
            );
        }
    }

    // -----------------------------------------------------------------------------------------------------------------
    // The host reply bound on the routes that probe
    // -----------------------------------------------------------------------------------------------------------------

    /// Send one request through `router` and return its status and body text,
    /// failing the test if no answer comes within a little more than the host
    /// reply bound, so a route that lost its bound fails rather than hangs.
    async fn send(
        router: &axum::Router,
        request: axum::http::Request<Body>,
    ) -> (StatusCode, String) {
        let response = tokio::time::timeout(
            crate::sessions::HOST_REPLY_BOUND + Duration::from_secs(5),
            router.clone().oneshot(request),
        )
        .await
        .expect("the route answered within the host reply bound")
        .unwrap();
        let status = response.status();
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (status, String::from_utf8_lossy(&body).into_owned())
    }

    /// A refusal and then Attach reach the host while the sessions connection is already asking.
    /// The refusal must preserve the question so that attachment can still use
    /// that dial. Neither the answer nor a brief second notice proves SSH has finished.
    /// Start the service clock at authentication even if Attach joined after the answer.
    /// The controls never ask, so even a failed preflight gets only the original window.
    #[farhelm_testtrace::test]
    async fn attach_waits_for_the_sessions_question_instead_of_retrying_it() {
        use crate::manager::{ConnectionStage, HostState};
        use crate::transport::{HostTransport, TransportConnection};
        use std::future::Future;
        use std::pin::Pin;
        use std::sync::atomic::{AtomicUsize, Ordering};

        #[derive(Clone, Copy, PartialEq)]
        enum SignIn {
            Cancel,
            Answer,
            Retry,
            Silent,
            BeforeQuestion,
        }

        struct Asking {
            host: HostId,
            fleet: Arc<crate::rest_harness::ScriptedFleet>,
            release: tokio::sync::Notify,
            answered: tokio::sync::Notify,
            authenticate: tokio::sync::Notify,
            opening: tokio::sync::Notify,
            ready: tokio::sync::Notify,
            attempts: AtomicUsize,
            sign_in: SignIn,
            fail_first_hello: bool,
        }

        impl HostTransport for Asking {
            fn sign_in<'a>(
                &'a self,
                host: &'a crate::store::HostRow,
                _deadline: Duration,
                _startup: bool,
                question: &'a mut (dyn FnMut(bool) + Send),
            ) -> Pin<Box<dyn Future<Output = anyhow::Result<()>> + Send + 'a>> {
                Box::pin(async move {
                    if host.id != self.host {
                        return Ok(());
                    }
                    let previous = self.attempts.fetch_add(1, Ordering::Relaxed);
                    if self.sign_in == SignIn::BeforeQuestion {
                        return Err(crate::ssh_sign_in::BeforeQuestion {
                            snapshot: crate::transport::SshObservation::new().snapshot(),
                            timed_out: true,
                            tailscale_offline: false,
                        }
                        .into());
                    }
                    if previous != 0 || self.sign_in == SignIn::Silent {
                        // Once the test has answered, the master is live even if the supervisor is not ready yet.
                        return Ok(());
                    }
                    question(true);
                    self.release.notified().await;
                    question(false);
                    if self.sign_in != SignIn::Cancel {
                        self.answered.notify_one();
                        self.authenticate.notified().await;
                        // A second notice opens and closes within a single poll of sign_in.
                        question(true);
                        question(false);
                        Ok(())
                    } else {
                        Err(crate::ssh_sign_in::SignInNeeded.into())
                    }
                })
            }

            fn connect<'a>(
                &'a self,
                host: &'a crate::store::HostRow,
            ) -> Pin<Box<dyn Future<Output = anyhow::Result<TransportConnection>> + Send + 'a>>
            {
                if host.id == self.host
                    && self.fail_first_hello
                    && self.attempts.load(Ordering::Relaxed) == 1
                {
                    return Box::pin(std::future::ready(Err(anyhow::anyhow!(
                        "supervisor still starting"
                    ))));
                }
                Box::pin(async move {
                    if host.id == self.host {
                        self.opening.notify_one();
                        self.ready.notified().await;
                    }
                    self.fleet.connect(host).await
                })
            }
        }

        tokio::time::pause();
        for (sign_in, join_late, fail_first_hello, timeout) in [
            (SignIn::Cancel, false, false, false),
            (SignIn::Answer, false, false, false),
            (SignIn::Answer, true, true, false),
            (SignIn::Answer, false, true, true),
            (SignIn::Answer, true, false, true),
            (SignIn::Retry, false, false, false),
            (SignIn::Silent, false, false, true),
            (SignIn::BeforeQuestion, false, false, true),
        ] {
            let answer = sign_in != SignIn::Cancel;
            let mut harness = harness().await;
            harness.manager.shutdown();
            let host = harness
                .store
                .add_ssh_host("setup.example", None, None)
                .await
                .unwrap();
            let transport = Arc::new(Asking {
                host,
                fleet: Arc::clone(&harness.fleet),
                release: tokio::sync::Notify::new(),
                answered: tokio::sync::Notify::new(),
                authenticate: tokio::sync::Notify::new(),
                opening: tokio::sync::Notify::new(),
                ready: tokio::sync::Notify::new(),
                attempts: AtomicUsize::new(0),
                sign_in,
                fail_first_hello,
            });
            harness.manager = ConnectionManager::start(
                harness.store.clone(),
                transport.clone(),
                crate::manager::Cadence {
                    connect_backoff: vec![],
                    // Isolate the service deadline from the individual dial's timeout.
                    attempt_timeout: Duration::from_secs(45),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
            let root = super::ssh_stand_in::control_root();
            let backend = FakeBackend::supervisor(root.path().into());
            let mut service = service(&harness, backend.clone(), root.path());
            let login = Arc::new(crate::ssh_sign_in::SignIn::new(
                root.path().into(),
                "/bin/true".into(),
                Arc::default(),
            ));
            Arc::get_mut(&mut service).unwrap().setup_sign_in = Some(Arc::new(
                super::setup_sign_in::SetupSignIn::new(login, "/bin/true".into()),
            ));
            let target = ProvisioningTarget::remote(crate::access::RemoteRoute::Ssh {
                destination: "setup.example".into(),
                access: crate::ssh::SshAccessKind::UserConfig,
            });
            if matches!(sign_in, SignIn::Silent | SignIn::BeforeQuestion) {
                // Verify the first attempt reached the service or exhausted its ladder
                // before counting the new attempt requested by Attach.
                if sign_in == SignIn::Silent {
                    tokio::time::timeout(Duration::from_secs(5), transport.opening.notified())
                        .await
                        .unwrap();
                } else {
                    tokio::time::timeout(
                        Duration::from_secs(5),
                        harness.manager.wait_for_state(host, |state| {
                            matches!(state, HostState::Unreachable { .. })
                        }),
                    )
                    .await
                    .unwrap()
                    .unwrap();
                }
                assert_eq!(transport.attempts.load(Ordering::Relaxed), 1);
                let start = tokio::time::Instant::now();
                let failure = tokio::time::timeout(
                    Duration::from_secs(31),
                    service.attach_supervisor(host, &target),
                )
                .await
                .expect("ordinary retries must not extend Attach")
                .unwrap_err();
                assert_eq!(
                    failure.rendered(),
                    "timed out waiting for the supervisor to connect"
                );
                assert!(start.elapsed() >= Duration::from_secs(30));
                assert_eq!(transport.attempts.load(Ordering::Relaxed), 2);
                continue;
            }
            tokio::time::timeout(
                Duration::from_secs(5),
                harness.manager.wait_for_state(host, |state| {
                    matches!(
                        state,
                        HostState::Connecting {
                            stage: ConnectionStage::WaitingForSignIn,
                            ..
                        }
                    )
                }),
            )
            .await
            .expect("premise: the first dial asks")
            .unwrap();

            report_supervisor_owner(&backend, root.path(), None);
            let before = harness.manager.nudge_revision(host);
            assert!(
                refused_update(service.plan_update(host).await.unwrap_err()).contains("Take over")
            );
            assert_eq!(harness.manager.nudge_revision(host), before + 1);
            let close_question = async {
                transport.release.notify_one();
                if answer {
                    tokio::time::timeout(Duration::from_secs(2), transport.answered.notified())
                        .await
                        .expect("SSH must still own the answered dial");
                    assert!(matches!(
                        harness.manager.status(host).unwrap().state,
                        HostState::Connecting {
                            stage: ConnectionStage::ConnectingToHost,
                            ..
                        }
                    ));
                }
            };
            tokio::pin!(close_question);
            if join_late {
                close_question.as_mut().await;
            }
            let attach = service.attach_supervisor(host, &target);
            tokio::pin!(attach);
            assert!(futures_util::poll!(&mut attach).is_pending());
            if !join_late {
                // sleep-ok: cross the old attach deadline while the still-live sign-in holds its question.
                tokio::time::advance(Duration::from_secs(31)).await;
                assert!(futures_util::poll!(&mut attach).is_pending());
                close_question.await;
            }
            assert_eq!(transport.attempts.load(Ordering::Relaxed), 1);
            if answer {
                // sleep-ok: let Attach see the closed question before crossing another full window.
                tokio::time::advance(Duration::from_millis(25)).await;
                assert!(futures_util::poll!(&mut attach).is_pending());
                // sleep-ok: authentication alone would exhaust the service budget.
                tokio::time::advance(Duration::from_secs(31)).await;
                harness.manager.host_tunnels_changed(host);
                assert!(futures_util::poll!(&mut attach).is_pending());
                assert_eq!(transport.attempts.load(Ordering::Relaxed), 1);
                if sign_in == SignIn::Retry {
                    assert!(harness.manager.retry_now(host).await.unwrap());
                } else {
                    transport.authenticate.notify_one();
                }
                tokio::time::timeout(Duration::from_secs(2), transport.opening.notified())
                    .await
                    .expect("the signed-in dial or its retry must reach the service");
                // sleep-ok: first observe the completed sign-in near the end of the service window.
                tokio::time::advance(Duration::from_secs(29)).await;
                harness.manager.host_tunnels_changed(host);
                assert!(futures_util::poll!(&mut attach).is_pending());
                if !timeout {
                    transport.ready.notify_one();
                }
            }
            let result = tokio::time::timeout(Duration::from_secs(5), attach)
                .await
                .expect("attachment settles within the original service window");
            if timeout {
                assert_eq!(
                    result.unwrap_err().rendered(),
                    "timed out waiting for the supervisor to connect"
                );
            } else if answer {
                assert!(matches!(result, Ok(ActionOutcome::Completed)));
                assert!(harness.manager.status(host).unwrap().state.is_connected());
            } else {
                let failure = result.unwrap_err().rendered();
                assert!(failure.starts_with("Sign-in needed"), "{failure}");
            }
            assert_eq!(
                transport.attempts.load(Ordering::Relaxed),
                1 + usize::from(fail_first_hello || sign_in == SignIn::Retry)
            );
        }
    }

    /// Setup planning returns promptly enough to free the UI's command slot for the answer or Remove. Batch discovery
    /// starts only on the repeated request, after the sign-in attempt confirms its setup socket.
    #[farhelm_testtrace::test]
    async fn ssh_setup_preflight_returns_pending_then_allows_the_probe() {
        use farhelm_proto::ui_channel::{
            PendingSshSignIn, SshConnectionPurpose, SshQuestionTarget, SshSignInCompletion,
            SshSignInOutcome,
        };
        use std::os::unix::fs::PermissionsExt as _;

        /// The completion for this exact reply id is the oracle for cancellation, timeout and authentication.
        async fn completed_attempt(
            router: &axum::Router,
            feed: &mut tokio::sync::watch::Receiver<u64>,
            attempt: &str,
        ) -> SshSignInOutcome {
            tokio::time::timeout(Duration::from_secs(7), async {
                loop {
                    let reply = router
                        .clone()
                        .oneshot(
                            axum::http::Request::builder()
                                .uri("/api/ssh-sign-in-completions")
                                .header("host", "127.0.0.1:7433")
                                .body(Body::empty())
                                .unwrap(),
                        )
                        .await
                        .unwrap();
                    assert_eq!(reply.status(), StatusCode::OK);
                    let body = to_bytes(reply.into_body(), 16 * 1024).await.unwrap();
                    let snapshot: serde_json::Value = serde_json::from_slice(&body).unwrap();
                    let completions: Vec<SshSignInCompletion> =
                        serde_json::from_value(snapshot["completions"].clone()).unwrap();
                    if let Some(done) = completions.into_iter().find(|done| done.attempt == attempt)
                    {
                        return done.outcome;
                    }
                    feed.changed().await.unwrap();
                }
            })
            .await
            .unwrap_or_else(|_| panic!("no completion for setup attempt {attempt}"))
        }

        /// Observe this attempt's live question before answering it or removing its host.
        async fn wait_for_setup_question(
            questions: &crate::askpass::Questions,
            feed: &mut tokio::sync::watch::Receiver<u64>,
            attempt: &str,
        ) -> farhelm_proto::ui_channel::SshQuestion {
            tokio::time::timeout(Duration::from_secs(5), async {
                loop {
                    if let Some(question) = questions
                        .list()
                        .into_iter()
                        .find(|question| question.attempt == attempt)
                    {
                        return question;
                    }
                    feed.changed().await.unwrap();
                }
            })
            .await
            .expect("the setup SSH process should be waiting for a code")
        }

        let mut harness = harness().await;
        let root = super::ssh_stand_in::control_root();
        let program = root.path().join("ssh");
        // Model the SSH process's two local inspections and its askpass exchange. The marker belongs only to
        // this fixture and stands for a live setup master that subsequent clients can reuse.
        std::fs::write(
            &program,
            r#"#!/usr/bin/env python3
import os
from pathlib import Path
import signal
import socket
import struct
import sys

master = Path(__file__).with_name("setup-master")
assert any(arg.startswith('ControlPath="') and arg.endswith('/p%C"') for arg in sys.argv)
if "-O" in sys.argv:
    sys.exit(0 if master.is_file() else 255)
if "-G" in sys.argv:
    print(f"controlpath {master}")
    sys.exit(0)

assert "BatchMode=no" in sys.argv and sys.argv[-1] == "true"
if "offline.example" in sys.argv:
    Path(__file__).with_name("offline-attempt").touch()
    signal.pause()
silent = Path(__file__).with_name("silent-first-attempt")
if not silent.exists():
    silent.touch()
    signal.pause()
if "registered.example" in sys.argv:
    Path(__file__).with_name("registered-pid").write_text(str(os.getpid()))
prompt = b"Verification code:"
with socket.socket(socket.AF_UNIX) as connection:
    connection.connect(os.environ["FARHELM_SSH_ASKPASS_SOCKET"])
    connection.sendall(struct.pack("!BH", 0, len(prompt)) + prompt)
    with connection.makefile("rb") as response:
        size = struct.unpack("!H", response.read(2))[0]
        if response.read(size) != b"fixture-code":
            sys.exit(255)
master.touch()
"#,
        )
        .unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();

        let backend = FakeBackend::supervisor(root.path().to_path_buf());
        let mut service = service(&harness, backend.clone(), root.path());
        let questions = Arc::new(crate::askpass::Questions::default());
        questions.publish_to(Arc::clone(harness.manager.events()));
        let sign_in = Arc::new(crate::ssh_sign_in::SignIn::new(
            root.path().to_path_buf(),
            PathBuf::from("/bin/true"),
            Arc::clone(&questions),
        ));
        Arc::get_mut(&mut service).unwrap().setup_sign_in = Some(Arc::new(
            super::setup_sign_in::SetupSignIn::new(sign_in, program)
                .with_timeout(Duration::from_secs(3)),
        ));
        let mut state = AppState::with_provisioning(
            Arc::clone(&harness.manager),
            harness.store.clone(),
            service,
        );
        state.ssh_questions = Arc::clone(&questions);
        harness.state = Arc::new(state);
        let router = harness.router();
        let request = |path: &str, body: serde_json::Value| {
            axum::http::Request::builder()
                .method("POST")
                .uri(path)
                .header("host", "127.0.0.1:7433")
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap()
        };
        let probe = || {
            request(
                "/api/hosts/probe",
                serde_json::json!({
                    "target": {"kind": "ssh", "destination": "setup.example"},
                    "new_entry":{"alias":"Setup test"},
                }),
            )
        };
        let mut feed = harness.manager.events().subscribe();
        let (status, body) = send(&router, probe()).await;
        assert_eq!(status, StatusCode::ACCEPTED, "{body}");
        let abandoned: PendingSshSignIn = serde_json::from_str(&body).unwrap();
        let silent = root.path().join("silent-first-attempt");
        tokio::time::timeout(Duration::from_secs(5), async {
            while !silent.is_file() {
                // sleep-ok: poll for the owned SSH stand-in to reach its silent blocking point.
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("premise: the first child reached the wait before asking");
        assert!(questions.list().is_empty());
        let cancel_path = format!("/api/ssh-sign-in-drafts/{}/cancel", abandoned.attempt);
        let (status, _) = send(&router, request(&cancel_path, serde_json::Value::Null)).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        assert_eq!(
            completed_attempt(&router, &mut feed, &abandoned.attempt).await,
            SshSignInOutcome::Failed {
                reason: "SSH sign-in was cancelled".into()
            }
        );

        // A different silent destination times out independently of closing the abandoned draft.
        let (status, body) = send(
            &router,
            request(
                "/api/hosts/probe",
                serde_json::json!({
                    "target": {"kind": "ssh", "destination": "offline.example"},
                    "new_entry": {"alias": "Offline test"},
                }),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED, "{body}");
        let offline: PendingSshSignIn = serde_json::from_str(&body).unwrap();
        let outcome = completed_attempt(&router, &mut feed, &offline.attempt).await;
        assert!(
            root.path().join("offline-attempt").is_file(),
            "premise: the preflight reached the silent peer"
        );
        assert!(questions.list().is_empty());
        // The timeout killed SSH locally. It has no remote exit status.
        let SshSignInOutcome::Failed { reason } = outcome else {
            panic!("a silent SSH peer cannot have signed in");
        };
        assert!(reason.contains("SSH sign-in timed out"));
        assert!(!reason.contains("Exit status"));

        // Remove must complete while the registered check is still asking, then close its question and SSH process.
        let host = harness
            .store
            .add_ssh_host("registered.example", None, None)
            .await
            .unwrap();
        let (status, body) = send(
            &router,
            request(
                "/api/hosts/probe",
                serde_json::json!({
                    "target": {"kind": "ssh-host", "host": host, "destination": "registered.example"}
                }),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED, "{body}");
        let registered: PendingSshSignIn = serde_json::from_str(&body).unwrap();
        let question = wait_for_setup_question(&questions, &mut feed, &registered.attempt).await;
        assert_eq!(question.target, SshQuestionTarget::Host { host });
        assert_eq!(question.purpose, SshConnectionPurpose::Setup);
        let pid = stand_in_pid(&root.path().join("registered-pid"), "registered SSH client").await;
        assert!(
            alive(pid),
            "premise: the registered SSH child is still asking"
        );
        let route_lock = harness.manager.ssh_route_lock(host);
        assert!(
            route_lock.try_write().is_err(),
            "premise: the question owns the route read guard"
        );
        let remove = axum::http::Request::builder()
            .method("DELETE")
            .uri(format!("/api/hosts/{host}"))
            .header("host", "127.0.0.1:7433")
            .body(Body::empty())
            .unwrap();
        let (status, body) = tokio::time::timeout(Duration::from_secs(5), send(&router, remove))
            .await
            .expect("Remove must respond without an answer to the open question");
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(
            completed_attempt(&router, &mut feed, &registered.attempt).await,
            SshSignInOutcome::Failed {
                reason: "SSH sign-in was cancelled".into()
            }
        );
        assert!(questions.list().is_empty());
        wait_for_exit(pid, "removing the host must end its SSH child").await;
        assert!(route_lock.try_write().is_ok());
        assert!(
            harness
                .store
                .list_hosts()
                .await
                .unwrap()
                .iter()
                .all(|row| row.id != host)
        );

        // Cancelling the question itself also stops SSH, but Add needs the failure to unlock its fields.
        // Unlike closing the draft above, it leaves the user in the dialog, ready to try again.
        let (status, body) = send(&router, probe()).await;
        assert_eq!(status, StatusCode::ACCEPTED, "{body}");
        let draft: PendingSshSignIn = serde_json::from_str(&body).unwrap();
        let question = wait_for_setup_question(&questions, &mut feed, &draft.attempt).await;
        let (status, body) = send(
            &router,
            request(
                &format!("/api/ssh-questions/{}", question.id),
                serde_json::json!({"action":"cancel"}),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
        assert!(matches!(
            completed_attempt(&router, &mut feed, &draft.attempt).await,
            SshSignInOutcome::Failed { .. }
        ));

        let (status, body) = send(&router, probe()).await;
        assert_eq!(status, StatusCode::ACCEPTED, "{body}");
        let pending: PendingSshSignIn = serde_json::from_str(&body).unwrap();
        let question = wait_for_setup_question(&questions, &mut feed, &pending.attempt).await;
        assert_eq!(question.purpose, SshConnectionPurpose::Setup);
        assert_eq!(question.attempt, pending.attempt);
        assert_eq!(
            question.target,
            SshQuestionTarget::Draft {
                draft: pending.attempt.clone()
            }
        );
        assert_eq!(backend.probes.load(std::sync::atomic::Ordering::SeqCst), 0);

        let (status, body) = send(
            &router,
            request(
                &format!("/api/ssh-questions/{}", question.id),
                serde_json::json!({"action":"send", "answer":"fixture-code"}),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
        let outcome = completed_attempt(&router, &mut feed, &pending.attempt).await;
        assert_eq!(outcome, SshSignInOutcome::Ready);
        assert!(questions.list().is_empty());
        assert_eq!(backend.probes.load(std::sync::atomic::Ordering::SeqCst), 0);

        let (status, body) = send(&router, probe()).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&body).unwrap()["result"],
            "discovered"
        );
        assert_eq!(backend.probes.load(std::sync::atomic::Ordering::SeqCst), 1);
    }

    /// Spec: `POST /api/hosts/probe` answers within the host reply bound when
    /// the host stalls (504, saying a late supervisor still gets added), and
    /// the probe carries on: once the host answers with a running supervisor,
    /// that host is registered although nobody is waiting for the reply.
    ///
    /// Why: the GUI resets the window when a command stays unanswered for 30
    /// seconds (R-JC44E), while an SSH probe can take far longer. Without the
    /// bound a slow host would reset the window; without the probe carrying
    /// on, a supervisor that answered just after the timeout would be lost.
    /// The paused clock makes the bound exact.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn probe_route_answers_a_stalled_host_within_the_bound_and_still_registers_it_later() {
        let mut harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::supervisor(root.path().to_path_buf());
        backend
            .block_probe
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let service = service(&harness, backend.clone(), root.path());
        harness.state = Arc::new(AppState::with_provisioning(
            Arc::clone(&harness.manager),
            harness.store.clone(),
            Arc::clone(&service),
        ));
        let router = harness.router();
        let registered = |hosts: &[HostRow]| {
            hosts
                .iter()
                .any(|row| row.destination.as_deref() == Some("late.example"))
        };

        let (status, text) = send(
            &router,
            axum::http::Request::builder()
                .method("POST")
                .uri("/api/hosts/probe")
                .header("host", "127.0.0.1:7433")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"target":{"kind":"ssh","destination":"late.example"}}"#,
                ))
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::GATEWAY_TIMEOUT, "{text}");
        assert!(
            text.contains("carries on") && text.contains("added to the hosts list"),
            "{text}"
        );
        assert_eq!(
            backend.probes.load(std::sync::atomic::Ordering::SeqCst),
            1,
            "premise: the timeout came from the stalled probe, not before it"
        );
        assert!(
            !registered(&harness.store.list_hosts().await.unwrap()),
            "premise: nothing is registered while the probe is held"
        );

        backend.release.notify_one();
        tokio::time::timeout(Duration::from_secs(5), async {
            while !registered(&harness.store.list_hosts().await.unwrap()) {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("the probe carried on after its reply and registered the late supervisor");
    }

    /// Spec: Update's plan request (`POST /api/hosts/{id}/update` without a
    /// body) answers within the host reply bound when the host stalls, saying
    /// nothing changed so the user can try again.
    ///
    /// Why: planning probes the host exactly as the add probe does, so it can
    /// keep the GUI's channel waiting just as long; see the probe route's test
    /// above for the watchdog it protects. The late answer must still
    /// refresh the connection so Take over can appear after the timeout.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn update_planning_answers_a_stalled_host_within_the_bound() {
        let mut harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        harness.state = Arc::new(AppState::with_provisioning(
            Arc::clone(&harness.manager),
            harness.store.clone(),
            Arc::clone(&service),
        ));
        let router = harness.router();
        let host = harness
            .store
            .add_ssh_host("stalled-update.example", None, None)
            .await
            .unwrap();
        harness.manager.sync_registry().await.unwrap();
        harness.await_refreshed(host).await;
        let before = harness.manager.nudge_revision(host);
        backend
            .block_probe
            .store(true, std::sync::atomic::Ordering::SeqCst);

        let (status, text) = send(
            &router,
            axum::http::Request::builder()
                .method("POST")
                .uri(format!("/api/hosts/{host}/update"))
                .header("host", "127.0.0.1:7433")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::GATEWAY_TIMEOUT, "{text}");
        assert!(text.contains("Nothing was changed on the host"), "{text}");
        assert_eq!(
            backend.probes.load(std::sync::atomic::Ordering::SeqCst),
            1,
            "premise: the timeout came from the stalled planning probe"
        );
        assert_eq!(harness.manager.nudge_revision(host), before);
        let (client, peer) = ownership_refusal_peer();
        harness
            .fleet
            .edit(host, |script| script.peer = Some(client));
        report_supervisor_owner(&backend, root.path(), Some("owned-installation"));
        backend.release.notify_one();
        harness
            .await_state(host, |state| {
                matches!(state, HostState::OwnedElsewhere { .. })
            })
            .await;
        peer.await.unwrap();
        assert_eq!(harness.manager.nudge_revision(host), before + 1);
    }

    /// Spec: uninstall's plan request (`POST /api/hosts/{id}/uninstall`
    /// without a body) answers within the host reply bound when the host
    /// stalls, saying nothing changed and to choose uninstall again.
    ///
    /// Why: the GPUI app sends this request through its channel, whose
    /// watchdog resets the window when a command stays unanswered for 30
    /// seconds, and planning probes and inspects the host as Update's planning
    /// does (see `update_planning_answers_a_stalled_host_within_the_bound`).
    /// The host here is not connected, so planning reaches the probe that
    /// looks for an answering supervisor, which the backend holds.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn uninstall_planning_answers_a_stalled_host_within_the_bound() {
        let mut harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        harness.state = Arc::new(AppState::with_provisioning(
            Arc::clone(&harness.manager),
            harness.store.clone(),
            Arc::clone(&service),
        ));
        let router = harness.router();
        let host = harness
            .store
            .add_ssh_host("stalled-uninstall.example", None, None)
            .await
            .unwrap();
        harness.manager.sync_registry().await.unwrap();
        backend
            .block_probe
            .store(true, std::sync::atomic::Ordering::SeqCst);

        let (status, text) = send(
            &router,
            axum::http::Request::builder()
                .method("POST")
                .uri(format!("/api/hosts/{host}/uninstall"))
                .header("host", "127.0.0.1:7433")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::GATEWAY_TIMEOUT, "{text}");
        assert!(
            text.contains("nothing was changed") && text.contains("choose uninstall again"),
            "{text}"
        );
        assert_eq!(
            backend.probes.load(std::sync::atomic::Ordering::SeqCst),
            1,
            "premise: the timeout came from the stalled planning probe"
        );
        backend.release.notify_one();
    }

    /// A valid host with no retained operation has a stable, explicit idle
    /// JSON shape rather than masquerading as missing progress.
    #[farhelm_testtrace::test]
    async fn progress_route_returns_the_idle_shape_before_any_run() {
        let mut harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let service = service(
            &harness,
            FakeBackend::absent(root.path().to_path_buf()),
            root.path(),
        );
        harness.state = Arc::new(AppState::with_provisioning(
            Arc::clone(&harness.manager),
            harness.store.clone(),
            service,
        ));
        let host = harness.store.list_hosts().await.unwrap()[0].id;
        let response = harness
            .router()
            .oneshot(
                axum::http::Request::builder()
                    .uri(format!("/api/hosts/{host}/provisioning"))
                    .header("host", "127.0.0.1:7433")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let progress: serde_json::Value =
            serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap())
                .unwrap();
        assert_eq!(progress["host_id"], host);
        assert!(progress["run_id"].is_null());
        assert!(progress["operation"].is_null());
        assert_eq!(progress["status"], "completed");
        assert_eq!(progress["steps"], serde_json::json!([]));
        assert_eq!(
            progress["message"],
            "no provisioning run has been recorded for this host"
        );
    }

    /// UPDATE uses the router-level plan/confirm handshake, returns a 202 run
    /// identity only after confirmation, exposes progress, and refuses a
    /// second confirmed plan while the host is busy.
    #[farhelm_testtrace::test]
    async fn update_route_plans_confirms_and_enforces_in_flight_exclusion() {
        let mut harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        let state = Arc::new(AppState::with_provisioning(
            Arc::clone(&harness.manager),
            harness.store.clone(),
            Arc::clone(&service),
        ));
        harness.state = Arc::clone(&state);
        let router = harness.router();
        // An SSH row: the reserved LOCAL row has no UPDATE action at all
        // now (D1), and this test is about the handshake, not that rule.
        let host = harness
            .store
            .add_ssh_host("update-route.example", None, None)
            .await
            .unwrap();
        harness.manager.sync_registry().await.unwrap();

        async fn plan(router: &axum::Router, host: HostId) -> String {
            let response = router
                .clone()
                .oneshot(
                    axum::http::Request::builder()
                        .method("POST")
                        .uri(format!("/api/hosts/{host}/update"))
                        .header("host", "127.0.0.1:7433")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            let value: serde_json::Value =
                serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap())
                    .unwrap();
            value["probe_id"].as_str().unwrap().to_string()
        }

        let first = plan(&router, host).await;
        let second = plan(&router, host).await;
        assert!(
            backend.operations.lock().unwrap().is_empty(),
            "UPDATE planning mutated the host before confirmation"
        );
        backend
            .block_first
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let confirm = |probe_id: &str| {
            axum::http::Request::builder()
                .method("POST")
                .uri(format!("/api/hosts/{host}/update"))
                .header("host", "127.0.0.1:7433")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({ "probe_id": probe_id }).to_string(),
                ))
                .unwrap()
        };
        let accepted = router.clone().oneshot(confirm(&first)).await.unwrap();
        assert_eq!(accepted.status(), StatusCode::ACCEPTED);
        let accepted: serde_json::Value =
            serde_json::from_slice(&to_bytes(accepted.into_body(), usize::MAX).await.unwrap())
                .unwrap();
        assert_eq!(accepted["host_id"], host);
        backend.entered.notified().await;
        let busy = router.clone().oneshot(confirm(&second)).await.unwrap();
        assert_eq!(busy.status(), StatusCode::CONFLICT);
        let progress = router
            .oneshot(
                axum::http::Request::builder()
                    .uri(format!("/api/hosts/{host}/provisioning"))
                    .header("host", "127.0.0.1:7433")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let progress: serde_json::Value =
            serde_json::from_slice(&to_bytes(progress.into_body(), usize::MAX).await.unwrap())
                .unwrap();
        assert_eq!(progress["operation"], "update");
        assert_eq!(progress["status"], "running");
        backend.release.notify_one();
        assert_eq!(
            wait_finished(&service, host).await.status,
            RunStatus::Completed
        );
    }

    /// An in-flight provisioning run never makes the host's cache writes wait.
    ///
    /// Why it matters: the run lasts minutes, and every session write-back and
    /// refresh commit for the host takes the cache-write lock, so a run that
    /// held that lock froze the host's session list and hung replies to
    /// session operations that had already happened (R-1QVQG). Specified: while a confirmed run is blocked in
    /// its backend, the host's cache-write lock is available at once.
    #[farhelm_testtrace::test]
    async fn a_running_update_leaves_the_cache_write_lock_free() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let host = harness
            .store
            .add_ssh_host(
                "cache-free.example",
                Some("/opt/farhelm"),
                Some("/tmp/state"),
            )
            .await
            .unwrap();
        harness.manager.sync_registry().await.unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        backend
            .block_first
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let service = service(&harness, backend.clone(), root.path());
        let plan = service.plan_update(host).await.unwrap();
        service
            .start_update(
                host,
                ProvisionRequest {
                    probe_id: plan.probe_id,
                },
            )
            .await
            .unwrap();
        backend.entered.notified().await;

        let cache_write = tokio::time::timeout(
            Duration::from_secs(10),
            harness.manager.host_write_lock(host),
        )
        .await
        .expect("cache writes must not wait on a running update")
        .expect("a registered host has a cache-write lock");
        drop(cache_write);

        backend.release.notify_one();
        wait_finished(&service, host).await;
    }

    /// Host removal refuses at once while a run is in flight, leaving the run
    /// alone, and once the run is over it removes the host and purges retained
    /// progress and unconsumed UPDATE confirmations with the durable row
    /// instead of leaving process-local ghosts.
    ///
    /// Why it matters: a run can sit in a throttled download or stalled upload
    /// for a long time, and removal waiting behind it made "Remove host" hang
    /// (R-09A25: removal responds promptly, if only to refuse). The registered executable path is
    /// absolute because update planning refuses relative `remote_farhelm`.
    #[farhelm_testtrace::test]
    async fn removal_refuses_during_a_run_and_purges_after_it() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let host = harness
            .store
            .add_ssh_host("remove.example", Some("/opt/farhelm"), Some("/tmp/state"))
            .await
            .unwrap();
        harness.manager.sync_registry().await.unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        backend
            .block_first
            .store(true, std::sync::atomic::Ordering::SeqCst);
        *backend.fail.lock().unwrap() = Some("daemon-reload".to_string());
        let service = service(&harness, backend.clone(), root.path());
        let first = service.plan_update(host).await.unwrap();
        let retained = service.plan_update(host).await.unwrap();
        let _accepted = service
            .start_update(
                host,
                ProvisionRequest {
                    probe_id: first.probe_id,
                },
            )
            .await
            .unwrap();
        backend.entered.notified().await;
        let state = Arc::new(AppState::with_provisioning(
            Arc::clone(&harness.manager),
            harness.store.clone(),
            Arc::clone(&service),
        ));
        let refused = tokio::time::timeout(
            Duration::from_secs(10),
            crate::hosts::remove_host(
                State(Arc::clone(&state)),
                AxPath(host),
                axum::extract::Query(Default::default()),
            ),
        )
        .await
        .expect("removal must answer promptly while a run is in flight")
        .into_response();
        assert_eq!(refused.status(), StatusCode::CONFLICT);
        assert!(
            harness
                .store
                .list_hosts()
                .await
                .unwrap()
                .iter()
                .any(|row| row.id == host),
            "a refused removal leaves the host registered"
        );

        backend.release.notify_one();
        wait_finished(&service, host).await;
        let removal = crate::hosts::remove_host(
            State(state),
            AxPath(host),
            axum::extract::Query(Default::default()),
        )
        .await
        .into_response();
        assert_eq!(removal.status(), StatusCode::OK);
        let memory = service.memory.lock().await;
        assert!(!memory.runs.contains_key(&host));
        assert!(!memory.busy.contains(&host));
        assert!(!memory.plans.contains_key(&retained.probe_id));
        drop(memory);
        assert!(
            harness
                .store
                .list_hosts()
                .await
                .unwrap()
                .iter()
                .all(|row| row.id != host)
        );
    }

    // ---- UNINSTALL -----------------------------------------------------
    //
    // The hosts panel's uninstall removes Farhelm from a remote host through
    // the same plan/confirm/run machinery as ADD and UPDATE. These tests pin
    // what the user is promised: nothing changes on the host until the plan
    // is confirmed, nothing runs while a session or tab is alive, the data
    // directory stays, the host leaves the list only after a successful run,
    // and a failed run can be continued.

    /// The identity every UNINSTALL fixture's supervisor reports, matching
    /// the scripted host's hello so the probe agrees with the connection.
    const UNINSTALL_IDENTITY: &str = "test-identity";

    /// A connected remote host serving `sessions`, with a fake backend whose
    /// probe keeps finding the supervisor installed in the fixture layout's
    /// lib directory, and a service planning with that layout.
    ///
    /// The layout's paths are all under the returned temporary root, so
    /// nothing here can name a real install; the fake backend touches no
    /// files anyway.
    async fn uninstall_fixture(
        sessions: Vec<farhelm_proto::SessionInfo>,
        truncated: bool,
    ) -> (
        Harness,
        HostId,
        tempfile::TempDir,
        Arc<FakeBackend>,
        Arc<ProvisioningService>,
    ) {
        uninstall_fixture_with_peer(sessions, truncated, tempfile::tempdir().unwrap(), None).await
    }

    /// An identityless Tailscale supervisor lets the fixture vary its SSH peer
    /// independently of the application identity checked by the probe.
    async fn uninstall_fixture_with_peer(
        sessions: Vec<farhelm_proto::SessionInfo>,
        truncated: bool,
        root: tempfile::TempDir,
        peer: Option<crate::ssh::tailscale::TailscaleSshAccess>,
    ) -> (
        Harness,
        HostId,
        tempfile::TempDir,
        Arc<FakeBackend>,
        Arc<ProvisioningService>,
    ) {
        let tailscale = peer.is_some();
        let count = sessions.len();
        let identity = (!tailscale).then(|| UNINSTALL_IDENTITY.to_string());
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh(
                "uninstall.example",
                HostScript {
                    identity: identity.clone(),
                    tailscale_peer: peer,
                    sessions,
                    truncated,
                    ..HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        if tailscale {
            harness.await_refreshed(host).await;
            let previous = harness.manager.status(host).unwrap().incarnation;
            let row = stored_row(&harness.store, host).await;
            assert!(harness.store.set_ssh_tailscale(&row, true).await.unwrap());
            harness.manager.sync_registry().await.unwrap();
            harness.await_refreshed_after(host, previous).await;
        } else {
            harness
                .await_refreshed_as(host, UNINSTALL_IDENTITY, count)
                .await;
        }
        let backend = FakeBackend::absent(root.path().to_path_buf());
        *backend.probe.lock().unwrap() = None;
        *backend.repeat_probe.lock().unwrap() = Some(RepeatProbe {
            identity,
            dial_farhelm: root.path().join("lib/farhelm"),
            dial_state_dir: Some(root.path().join("state")),
        });
        let service = service(&harness, backend.clone(), root.path());
        (harness, host, root, backend, service)
    }

    /// A session in `status` with `tabs` open, for the running-session
    /// refusals.
    fn uninstall_session(
        title: &str,
        status: farhelm_proto::SessionStatus,
        tabs: usize,
    ) -> farhelm_proto::SessionInfo {
        let mut session = crate::rest_harness::session(title, 1);
        session.status = status;
        session.tabs = (0..tabs)
            .map(|index| farhelm_proto::TabInfo {
                id: format!("{title}-tab-{index}"),
                number: None,
            })
            .collect();
        session
    }

    /// The plan's step labels, in order.
    fn step_labels(plan: &ProvisioningPlan) -> Vec<&'static str> {
        plan.actions.iter().map(ProvisioningAction::label).collect()
    }

    /// Wait until `host` is fully forgotten, which is how a successful
    /// UNINSTALL ends: its progress view goes with the row, so
    /// [`wait_finished`] has nothing to read.
    ///
    /// The row goes first, then the actor and finally the run. Seeing the
    /// actor gone alone could still catch the run before the purge. Tailscale
    /// cleanup and closing the host's tunnels come after the purge, so a
    /// test about those has to wait for them itself.
    async fn wait_forgotten(harness: &Harness, service: &ProvisioningService, host: HostId) {
        let forgotten = tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                let row_gone = harness
                    .store
                    .list_hosts()
                    .await
                    .unwrap()
                    .iter()
                    .all(|row| row.id != host);
                if row_gone
                    && harness.manager.status(host).is_none()
                    && !service.memory.lock().await.runs.contains_key(&host)
                {
                    return;
                }
                tokio::task::yield_now().await;
            }
        })
        .await;
        assert!(
            forgotten.is_ok(),
            "the uninstalled host was not forgotten: row present = {}, actor present = {}, run present = {:?}",
            harness
                .store
                .list_hosts()
                .await
                .unwrap()
                .iter()
                .any(|row| row.id == host),
            harness.manager.status(host).is_some(),
            service
                .memory
                .try_lock()
                .map(|memory| memory.runs.contains_key(&host))
        );
    }

    /// A push between host removal and progress removal must already omit the host. Otherwise the sidebar
    /// reports an unknown uninstall outcome. Check the state at each bump because a subscriber can see
    /// the two bumps coalesced. Both Remove and the last step of Uninstall use this teardown.
    #[farhelm_testtrace::test(flavor = "current_thread")]
    async fn teardown_withdraws_the_actor_before_publishing_progress_removal() {
        for (task, status) in [
            (RunTask::Detach, RunStatus::Running),
            (RunTask::Abort, RunStatus::Failed),
        ] {
            let (harness, host, _root, _backend, service) =
                uninstall_fixture(Vec::new(), false).await;
            let _provision = harness.manager.host_provision_lock(host).await;
            let _write = harness.manager.host_write_lock(host).await.unwrap();
            service
                .insert_run_for_test(ProvisioningView {
                    host_id: host,
                    run_id: Some("uninstall".into()),
                    operation: Some(ProvisioningOperation::Uninstall),
                    status,
                    steps: Vec::new(),
                    message: None,
                    outcome_unknown: false,
                    duplicate_identity: None,
                })
                .await;
            harness.store.remove_host_row(host, None).await.unwrap();
            assert!(harness.manager.status(host).is_some());
            assert!(service.memory.lock().await.runs.contains_key(&host));

            let snapshots = Arc::new(Mutex::new(Vec::new()));
            let observed = Arc::clone(&snapshots);
            let weak = Arc::downgrade(&service);
            let manager = Arc::downgrade(&harness.manager);
            harness.manager.events().observe_bumps(move || {
                let service = weak.upgrade().unwrap();
                let actor = manager.upgrade().unwrap().status(host).is_some();
                let run = service.memory.try_lock().unwrap().runs.contains_key(&host);
                observed.lock().unwrap().push((actor, run));
            });
            // The fixture has no outstanding run task. With no contended lock, both publications happen
            // on this thread before any other publisher can run, even at the end of a cooperative budget.
            let stopped =
                tokio::task::unconstrained(service.forget_deleted_host_locked(host, task)).await;
            harness.manager.events().observe_bumps(|| {});
            assert!(stopped);
            assert_eq!(
                *snapshots.lock().unwrap(),
                [(false, true), (false, false)],
                "{task:?}"
            );
        }
    }

    /// The text of a planning refusal, asserting it is the 409 kind rather
    /// than a transport failure or an internal error.
    fn refusal_text(error: anyhow::Error) -> String {
        match error.downcast_ref::<ProvisioningRequestError>() {
            Some(
                ProvisioningRequestError::Refused(text)
                | ProvisioningRequestError::RemoveInstead(text, _),
            ) => text.clone(),
            _ => panic!("expected a provisioning refusal, got {error:#}"),
        }
    }

    /// Why this matters: the user decides whether to remove Farhelm from a
    /// host by reading this plan, so it has to name exactly what goes and
    /// what stays, and producing it must not change anything.
    ///
    /// Spec: a connected host with no running sessions plans, in order,
    /// disabling the unit, removing its unit file, reloading the user manager
    /// so the stop ends the unit's whole control group, stopping the unit and
    /// the state directory's terminal hosts, removing the lib directory, and
    /// forgetting the host. Cleanup freezes the dialed `farhelm` and the
    /// state directory for the hosts. The confirmation names the unit, the
    /// unit file and the lib directory by their concrete paths, says it is an
    /// uninstall from that destination, says the lib directory goes with
    /// everything in it, and distinguishes the local settings and listings
    /// that disappear from the session data left on the host. It names
    /// the kept state directory and the credential files that may remain,
    /// explains how to clear them before uninstalling, points out spare
    /// clones outside that directory that need separate cleanup, then names
    /// the hooks Farhelm set up for Grok and Antigravity when the host has
    /// them in their standard places, with how to delete them. It
    /// has no warning about unchecked sessions, since they were checked. The
    /// plan and progress entries also name the same ordered actions; planning
    /// only inspects and leaves the host untouched.
    #[farhelm_testtrace::test]
    async fn uninstall_plans_the_removals_and_names_the_kept_data() {
        let (harness, host, root, backend, service) = uninstall_fixture(Vec::new(), false).await;
        let before = harness.store.list_hosts().await.unwrap();

        let preview = service.plan_uninstall(host).await.unwrap();

        assert_eq!(preview.plan.operation, ProvisioningOperation::Uninstall);
        assert_eq!(
            step_labels(&preview.plan),
            [
                "disable-supervisor",
                "remove-unit",
                "daemon-reload",
                "stop-supervisor",
                "remove-directory",
                "forget-host",
            ]
        );
        let lib = root.path().join("lib");
        let state = root.path().join("state");
        assert!(
            matches!(
                &preview.plan.actions[3],
                ProvisioningAction::StopSupervisor {
                    farhelm_program, state_dir, ..
                } if farhelm_program == &lib.join("farhelm") && state_dir == &state
            ),
            "the cleanup uses the dialed farhelm for the hosts of this host's frozen state \
             directory"
        );
        let ProvisioningAction::RemoveUnit {
            destination: unit, ..
        } = &preview.plan.actions[1]
        else {
            panic!("the second action removes the unit file")
        };
        assert_eq!(
            preview.confirmation,
            format!(
                concat!(
                    "Farhelm will uninstall from uninstall.example (ubuntu, x86_64):\n",
                    "- Disable the supervisor\n",
                    "- Remove the systemd user unit\n",
                    "  {}\n",
                    "- Reload systemd user units\n",
                    "- Stop Farhelm’s background service and end any remaining terminals and agents on this host\n",
                    "- Remove the install directory\n",
                    "  {}\n",
                    "  The Farhelm binary, and anything else in that directory, is removed.\n",
                    "- Remove the host from the list\n",
                    "  Farhelm forgets the host's name, icon, color, permissions, checkout settings, ",
                    "credential choices, tunnels, recent folders and recent setups. Its sessions (including ",
                    "ended ones) leave the session list and lose their groups, pins, mutes and read marks. ",
                    "For container templates that use this host, pick a host again.\n",
                    "Farhelm data, including session data, stays on the host in {}. Deleting that folder by hand removes the data too. ",
                    "That folder may still contain your GitHub token (github-token) and Claude Code or Codex API tokens (agent-credentials). ",
                    "To clear them first, cancel. While connected, set GitHub token, Claude Code and Codex to None in Host settings → Credentials. Save and look for “Credentials saved and sent to this host”. If you can’t save or confirm delivery, check the folder on the host and remove any remaining copies by hand. ",
                    "If you used managed checkouts, any hidden .farhelm-spares folders stay inside your ",
                    "checkout folders and you can delete them by hand after uninstalling.\n",
                ),
                unit.display(),
                lib.display(),
                state.display(),
            )
        );
        assert_plan_progress_matches(&preview.plan, &preview.steps);
        assert_eq!(
            preview.steps.warning, None,
            "a connected host's sessions were checked"
        );
        assert!(!preview.confirmation.contains("place"));
        assert_eq!(preview.plan.state_dir, state);
        assert_eq!(harness.store.list_hosts().await.unwrap(), before);
        assert_eq!(*backend.operations.lock().unwrap(), ["inspect-uninstall"]);

        let home = &preview.plan.host_home;
        let grok = home.join(".grok/hooks/farhelm.json");
        let antigravity = home.join(".gemini/config/plugins/farhelm");
        *backend.present.lock().unwrap() = Some(vec![
            unit.clone(),
            lib.clone(),
            lib.join("farhelm"),
            state.clone(),
            grok.clone(),
            antigravity.clone(),
        ]);
        let with_hooks = service.plan_uninstall(host).await.unwrap();
        assert_eq!(with_hooks.plan.actions, preview.plan.actions);
        assert_eq!(
            with_hooks.confirmation,
            format!(
                "{} The hooks Farhelm set up for Grok Build 2.x stay in {}. Delete that file to remove them. \
                 The hooks Farhelm set up for Antigravity stay in {}. Delete that folder to remove them.\n",
                preview.confirmation.trim_end(),
                grok.display(),
                antigravity.display(),
            )
        );
        assert_ne!(
            with_hooks.plan, preview.plan,
            "a confirmation of the plan without the hooks no longer matches"
        );
    }

    /// Let the real SSH reader classify the failure before handing it to
    /// the uninstall fixture. Only discovery reports shell output at 255.
    /// Use an ordinary startup exit for the later inspection.
    async fn uninstall_startup_failure(root: &Path, at_probe: bool) -> BackendFailure {
        let mut backend = test_system_backend(root);
        backend.launcher = ScriptLauncher::with_startup(
            if at_probe {
                "printf 'private-greeting\\n%128scut-tail' ''; echo diagnostic >&2; exit 255"
            } else {
                "printf 'private-greeting\\n%128scut-tail' ''; echo diagnostic >&2; exit 3"
            },
            ["exit 0".into()],
        );
        let failure = backend.probe(&scripted_ssh_target()).await.unwrap_err();
        assert!(failure.is_startup_failure(), "{failure}");
        assert!(!failure.to_string().contains("private-greeting"));
        failure
    }

    /// Both the planning reply and the run's progress should keep the
    /// remedy and evidence, escaping and shortening the greeting once.
    fn assert_uninstall_startup_message(message: &str, code: i32) {
        use crate::ssh::startup_banner::StartupBannerError;
        assert!(
            message.contains(&StartupBannerError::Ended.to_string()),
            "{message}"
        );
        assert!(
            message.contains(&format!("exit status {code}")) && message.contains("diagnostic"),
            "{message}"
        );
        assert!(
            message.contains("private-greeting\\n") && message.contains("(truncated)"),
            "{message}"
        );
        assert!(!message.contains("cut-tail"), "{message}");
    }

    /// A disconnected retry may already have removed the service. A failed
    /// probe or inspection must still explain the shell problem, even when
    /// there is no text to quote. Ordinary connection failures retain the
    /// diagnostic and Remove advice. Neither failure can authorize removal.
    #[farhelm_testtrace::test]
    async fn offline_uninstall_keeps_startup_failures_at_probe_and_inspection() {
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh(
                "down.example",
                HostScript {
                    reachable: false,
                    ..HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness
            .await_state(host, |state| !state.is_connected())
            .await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        for at_probe in [true, false] {
            let failure = BackendFailure::new("SSH failed", "network unreachable");
            if at_probe {
                *backend.probe.lock().unwrap() = Some(Err(failure));
            } else {
                *backend.probe.lock().unwrap() = Some(Ok(ProbeObservation::Absent));
                *backend.inspect_failure.lock().unwrap() = Some(failure);
            }
            let error = service.plan_uninstall(host).await.unwrap_err();
            let Some(ProvisioningRequestError::Refused(message)) = error.downcast_ref() else {
                panic!("expected plain refusal: {error}");
            };
            assert!(
                message.contains("network unreachable")
                    && message.ends_with(super::uninstall_refusal::REMOVE_INSTEAD),
                "{message}"
            );
        }
        for at_probe in [true, false] {
            let failure = uninstall_startup_failure(root.path(), at_probe).await;
            if at_probe {
                *backend.probe.lock().unwrap() = Some(Err(failure));
            } else {
                *backend.probe.lock().unwrap() = Some(Ok(ProbeObservation::Absent));
                *backend.inspect_failure.lock().unwrap() = Some(failure);
            }
            let error = service.plan_uninstall(host).await.unwrap_err();
            assert!(!format!("{error:#}").contains("private-greeting"));
            let response = provisioning_error(error);
            assert_eq!(response.status(), StatusCode::BAD_GATEWAY);
            let message = to_bytes(response.into_body(), 8192).await.unwrap();
            assert_uninstall_startup_message(
                std::str::from_utf8(&message).unwrap(),
                if at_probe { 255 } else { 3 },
            );
        }

        // Output beginning with a NUL still proves something answered, but
        // there's no text to quote. Don't use the excerpt as the error type.
        let mut shell = test_system_backend(root.path());
        shell.launcher = ScriptLauncher::with_startup("printf '\\000'; exit 75", ["exit 0".into()]);
        let failure = shell.probe(&scripted_ssh_target()).await.unwrap_err();
        assert_eq!(failure.rendered_for_app(), failure.to_string());
        *backend.probe.lock().unwrap() = Some(Err(failure));
        let error = service.plan_uninstall(host).await.unwrap_err();
        assert!(
            error.to_string().contains(
                &crate::ssh::startup_banner::StartupBannerError::ForcedCommand.to_string()
            ),
            "{error}"
        );
        assert!(backend.operations.lock().unwrap().is_empty());
        assert!(service.memory.lock().await.plans.is_empty());
    }

    /// An ordinary host can start printing a greeting after the plan was
    /// made. Revalidation must stop before the first removal and keep the
    /// excerpt in progress, without losing the host entry.
    #[farhelm_testtrace::test]
    async fn confirmed_uninstall_keeps_the_startup_excerpt_during_revalidation() {
        let (harness, host, root, backend, service) = uninstall_fixture(Vec::new(), false).await;
        let preview = service.plan_uninstall(host).await.unwrap();
        backend.operations.lock().unwrap().clear();
        let failure = uninstall_startup_failure(root.path(), true).await;
        *backend.probe.lock().unwrap() = Some(Err(failure));
        service
            .start_uninstall(
                host,
                ProvisionRequest {
                    probe_id: preview.probe_id,
                },
            )
            .await
            .unwrap();
        let view = wait_finished(&service, host).await;
        assert_eq!(view.status, RunStatus::Failed, "{view:?}");
        assert_uninstall_startup_message(view.message.as_deref().unwrap(), 255);
        assert!(backend.operations.lock().unwrap().is_empty());
        assert!(
            harness
                .store
                .list_hosts()
                .await
                .unwrap()
                .iter()
                .any(|row| row.id == host)
        );
    }

    /// A stopped service still needs a connection for Uninstall. When the
    /// registered program is a bare name, Update can't start that service
    /// (R-NH767). Point to starting it on the host and keep Remove available.
    #[farhelm_testtrace::test]
    async fn uninstall_does_not_suggest_update_for_a_bare_program_name() {
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh_at(
                "down.example",
                Some("fh"),
                None,
                HostScript {
                    reachable: false,
                    ..HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness
            .await_state(host, |state| !state.is_connected())
            .await;
        let row = stored_row(&harness.store, host).await;
        assert_eq!(row.remote_farhelm.as_deref(), Some("fh"));
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        *backend.unit_state.lock().unwrap() = "inactive".into();
        let service = service(&harness, backend, root.path());
        let stopped = refusal_text(service.plan_uninstall(host).await.unwrap_err());
        for words in [
            "service isn't running",
            "Start the service on the host",
            "Uninstall again",
            super::uninstall_refusal::REMOVE_INSTEAD,
        ] {
            assert!(stopped.contains(words), "{stopped}");
        }
        assert!(
            !stopped.contains("Update") && !stopped.contains("Re-run"),
            "{stopped}"
        );
    }

    /// Why this matters: an uninstall that failed near its end is retried on a host where no supervisor answers, and
    /// the agent hooks are asked about in the same inspection as the installation. If their answers were read as the
    /// installation's, the retry would be refused for good.
    ///
    /// Spec: an unconnected host whose registered program is a bare name, so that no program path is asked about, with
    /// the lib directory and Grok's hook file left and that file's path not resolvable, still plans the rest of the
    /// removal, and the plan names the hook file.
    #[farhelm_testtrace::test]
    async fn a_retry_without_a_program_path_does_not_take_a_hook_file_for_the_program() {
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh_at(
                "down.example",
                Some("farhelm"),
                None,
                HostScript {
                    reachable: false,
                    ..HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness
            .await_state(host, |state| !state.is_connected())
            .await;
        let row = stored_row(&harness.store, host).await;
        assert_eq!(
            row.remote_farhelm.as_deref(),
            Some("farhelm"),
            "the premise: the program is registered by a bare name"
        );
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        let lib = root.path().join("lib");
        *backend.present.lock().unwrap() = Some(vec![lib.clone()]);
        *backend.unit_state.lock().unwrap() = "inactive".to_string();
        let without = service.plan_uninstall(host).await.unwrap();
        assert!(
            !without.confirmation.contains("hooks"),
            "{}",
            without.confirmation
        );

        let grok = without.plan.host_home.join(".grok/hooks/farhelm.json");
        *backend.present.lock().unwrap() = Some(vec![lib, grok.clone()]);
        backend.symlinks.lock().unwrap().insert(grok.clone(), None);
        let retry = service.plan_uninstall(host).await.unwrap();
        assert_eq!(step_labels(&retry.plan), step_labels(&without.plan));
        assert!(
            retry.confirmation.contains(&format!(
                "The hooks Farhelm set up for Grok Build 2.x stay in {}. Delete that file",
                grok.display()
            )),
            "{}",
            retry.confirmation
        );
    }

    /// Why this matters: the host may only leave the list once Farhelm is
    /// really gone from it, and a run that removed it must not leave the
    /// helm holding progress, plans or a connection for a host it forgot.
    ///
    /// Spec: confirming runs the planned host actions in plan order after a
    /// second inspection, then deletes the registry row, stops the host's
    /// connection actor, and purges its progress, busy marker and pending
    /// plans, including a second plan made for the same host. A discovery
    /// reader can hold the route lock through the final ForgetHost step.
    #[farhelm_testtrace::test]
    async fn a_confirmed_uninstall_runs_in_order_and_forgets_the_host() {
        let (harness, host, _root, backend, service) = uninstall_fixture(Vec::new(), false).await;
        let first = service.plan_uninstall(host).await.unwrap();
        let second = service.plan_uninstall(host).await.unwrap();
        backend.operations.lock().unwrap().clear();
        let probe = harness.manager.ssh_route_lock(host).read_owned().await;

        service
            .start_uninstall(
                host,
                ProvisionRequest {
                    probe_id: first.probe_id,
                },
            )
            .await
            .unwrap();
        wait_forgotten(&harness, &service, host).await;

        assert_eq!(
            *backend.operations.lock().unwrap(),
            [
                "inspect-uninstall",
                "disable-supervisor",
                "remove-unit",
                "daemon-reload",
                "stop-supervisor",
                "remove-directory",
            ]
        );
        assert!(harness.manager.status(host).is_none());
        let memory = service.memory.lock().await;
        assert!(!memory.runs.contains_key(&host));
        assert!(!memory.busy.contains(&host));
        assert!(!memory.plans.contains_key(&second.probe_id));
        drop(probe);
    }

    /// A tunnel outlives its session's agent, so a host with only ended
    /// sessions can be uninstalled while one of its tunnels still listens.
    /// The app would then offer no way to close that one port: the host and
    /// its sessions have left it.
    ///
    /// Spec: a tunnel opened from an ended session accepts connections until
    /// its host is uninstalled, and afterwards its port refuses them
    /// (R-C5RDQ, R-790N1).
    #[farhelm_testtrace::test]
    async fn a_confirmed_uninstall_closes_the_hosts_tunnels() {
        let exited = farhelm_proto::SessionStatus::Exited { exit_code: Some(0) };
        let ended = uninstall_session("ended", exited, 0);
        let (harness, host, _root, _backend, service) =
            uninstall_fixture(vec![ended.clone()], false).await;
        let session = crate::store::SessionKey::new(host, ended.id);
        let mut state = AppState::with_provisioning(
            Arc::clone(&harness.manager),
            harness.store.clone(),
            Arc::clone(&service),
        );
        state.link_opener = Some(Arc::new(|_| Ok(())));
        let state = Arc::new(state);
        harness
            .store
            .update_preferences(crate::store::PreferencePatch {
                tunnel_consent: Some(Some(true)),
                ..Default::default()
            })
            .await
            .unwrap();
        let tunnel = crate::tunnels::open_url(&state, &session, "http://localhost:3000/")
            .await
            .unwrap()
            .tunnel;
        let local = (std::net::Ipv4Addr::LOCALHOST, tunnel.local_port);
        tokio::net::TcpStream::connect(local)
            .await
            .expect("control: the tunnel listens before the uninstall");

        let planned = service.plan_uninstall(host).await.unwrap();
        service
            .start_uninstall(
                host,
                ProvisionRequest {
                    probe_id: planned.probe_id,
                },
            )
            .await
            .unwrap();
        wait_forgotten(&harness, &service, host).await;
        // Closing the tunnels is the last thing the run does, after what
        // `wait_forgotten` sees, so the port is asked until it refuses.
        let ended = tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                if let Err(error) = tokio::net::TcpStream::connect(local).await {
                    return error;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("the uninstalled host's tunnel still accepts connections");
        assert_eq!(
            ended.kind(),
            std::io::ErrorKind::ConnectionRefused,
            "the port is closed, not merely failing: {ended}"
        );
    }

    /// Prepare real SSH pins from an isolated status command while the fixture simulates removal.
    async fn uninstall_peer(
        root: &Path,
        address: &str,
        key: &str,
        direct: bool,
    ) -> crate::ssh::tailscale::TailscaleSshAccess {
        uninstall_peer_in(root, root, address, key, direct).await
    }

    /// Like [`uninstall_peer`], with the setup master's socket directory under `runtime`.
    ///
    /// Two pins of one peer prepared under different runtime directories compare as the same peer but name different
    /// setup masters, which is how a test tells the planning pin from the confirmation pin.
    async fn uninstall_peer_in(
        root: &Path,
        runtime: &Path,
        address: &str,
        key: &str,
        direct: bool,
    ) -> crate::ssh::tailscale::TailscaleSshAccess {
        use std::os::unix::fs::PermissionsExt;

        let program = root.join("fixture-tailscale");
        let status = serde_json::json!({
            "BackendState": "Running",
            "TUN": direct,
            "Peer": {"fixture": {
                "HostName": "uninstall",
                "DNSName": "uninstall.example.",
                "TailscaleIPs": [address],
                "sshHostKeys": [key]
            }}
        });
        std::fs::write(
            &program,
            format!(
                "#!/bin/sh\nprintf '%s' {}\n",
                crate::ssh::shell_quote(&status.to_string())
            ),
        )
        .unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
        crate::ssh::tailscale::TailscaleSshAccess::prepare_with(
            &program,
            &root.join("state"),
            runtime,
            "uninstall.example",
        )
        .await
        .unwrap()
    }

    /// Let `backend` resolve these peers, one for each time a plan or a confirmed run asks for one.
    fn script_peers<const N: usize>(
        backend: &FakeBackend,
        available: [crate::ssh::tailscale::TailscaleSshAccess; N],
    ) {
        *backend.tailscale_peers.lock().unwrap() = Some(TailscalePeers {
            available: available.into(),
            requests: Vec::new(),
        });
    }

    /// Capture the production command at the spawn boundary without starting SSH or a removal script.
    #[derive(Default)]
    struct UninstallCommandRecorder(Mutex<Vec<Vec<std::ffi::OsString>>>);

    impl CommandLauncher for UninstallCommandRecorder {
        fn spawn(
            &self,
            command: &mut tokio::process::Command,
        ) -> std::io::Result<tokio::process::Child> {
            assert_eq!(command.as_std().get_program(), "ssh");
            self.0
                .lock()
                .unwrap()
                .push(command.as_std().get_args().map(ToOwned::to_owned).collect());
            Err(std::io::Error::other(
                "fixture captures argv without executing it",
            ))
        }
    }

    /// The supervisor probe and the shared batch path must both carry the pin when building a command.
    async fn check_pinned_uninstall_commands(
        root: &Path,
        target: &ProvisioningTarget,
        peer: &crate::ssh::tailscale::TailscaleSshAccess,
    ) {
        let recorder = Arc::new(UninstallCommandRecorder::default());
        let mut backend = SystemBackend::new(root.join("state"));
        backend.launcher = recorder.clone();
        let probe = ProbeTarget {
            transport: target.clone(),
            probe_farhelm: root.join("lib/farhelm"),
            probe_state_dir: Some(root.join("state")),
        };
        assert!(backend.probe(&probe).await.is_err());
        assert!(backend.inspect(&probe).await.is_err());
        assert!(
            backend
                .remove_directory(target, &root.join("lib"))
                .await
                .is_err()
        );
        let commands = recorder.0.lock().unwrap();
        assert_eq!(commands.len(), 3);
        for args in commands.iter() {
            for option in peer.options() {
                assert!(
                    args.iter()
                        .any(|arg| arg.as_os_str() == std::ffi::OsStr::new(&option)),
                    "missing {option}"
                );
            }
        }
    }

    /// The replacement connection must finish its first refresh so every later list request is attributable to it.
    async fn reconnect_uninstall_fixture(
        harness: &Harness,
        host: HostId,
        peer: &crate::ssh::tailscale::TailscaleSshAccess,
    ) {
        let previous = harness.manager.status(host).unwrap().incarnation;
        harness
            .fleet
            .edit(host, |script| script.tailscale_peer = Some(peer.clone()));
        assert!(harness.manager.retry_now(host).await.unwrap());
        harness.await_refreshed_after(host, previous).await;
        let client = harness.manager.status(host).unwrap().client.unwrap();
        assert_eq!(client.tailscale_peer(), Some(peer));
        assert!(client.peer_hello().host_identity.is_none());
    }

    /// An accepted run uses one fresh pin for the setup master and every backend step: the pin confirmation prepared,
    /// never the planning pin, which may name another setup master for the same peer.
    /// Either kind of drift refuses before querying sessions or changing the registered host.
    ///
    /// The setup check can also wait minutes for the user to sign in, and a session launch can put a container on the
    /// host meanwhile. Such a container refuses at the end of the confirmation (R-S6JK2), when the host has only been
    /// looked at.
    ///
    /// The last case has no connection: the supervisor is stopped and its unit file gone, so an earlier uninstall can
    /// still be finished. No supervisor is left to say which machine this is, so the pinned peer alone must refuse a
    /// name that leads to another one, before that machine is probed or inspected.
    #[farhelm_testtrace::test]
    async fn tailscale_uninstall_pins_the_confirmed_peer_or_refuses_peer_drift() {
        use std::os::unix::fs::PermissionsExt;
        use tokio::io::AsyncWriteExt;

        for change in [
            "none",
            "address",
            "key",
            "policy",
            "sessions-peer",
            "during-sign-in",
            "container-during-sign-in",
        ] {
            let container = change == "container-during-sign-in";
            // Keep the simulated setup master within macOS's Unix socket limit as well.
            let root = tempfile::Builder::new()
                .prefix("f")
                .tempdir_in("/tmp")
                .unwrap();
            let original =
                uninstall_peer(root.path(), "100.100.1.11", "ssh-ed25519 AAAA", true).await;
            let original_access = crate::ssh::SshAccess::Tailscale(original.clone());
            assert!(
                original_access
                    .control_socket(root.path(), crate::ssh::SharedConnection::Provisioning,)
                    .is_some(),
                "the fixture needs a shareable setup master"
            );
            let (address, key, direct) = match change {
                "key" => ("100.100.1.11", "ssh-ed25519 BBBB", true),
                "policy" => ("100.100.1.11", "ssh-ed25519 AAAA", false),
                _ => ("100.100.1.12", "ssh-ed25519 AAAA", true),
            };
            let changed = uninstall_peer(root.path(), address, key, direct).await;
            assert!(!original.same_peer(&changed));
            let (harness, host, root, backend, mut service) =
                uninstall_fixture_with_peer(Vec::new(), false, root, Some(original.clone())).await;
            let row = stored_row(&harness.store, host).await;
            assert!(row.tailscale && row.host_identity.is_none());
            let live_client = || harness.manager.status(host).unwrap().client.unwrap();
            assert_eq!(live_client().tailscale_peer(), Some(&original));

            // An already live setup master must be checked with the same pin as the removal commands.
            // The script stands in for ssh -O check and records the literal options it received.
            let program = root.path().join("fixture-ssh");
            let receipt = root.path().join("ssh-options");
            std::fs::write(
                &program,
                r#"#!/usr/bin/env python3
from pathlib import Path
import socket
import sys

root = Path(__file__).parent
mode = sys.argv.index("-O")
assert sys.argv[mode + 1] == "check"
gate = root / "setup-check"
if gate.exists():
    with socket.socket(socket.AF_UNIX) as connection:
        connection.connect(str(gate))
        assert connection.recv(1) == b"1"
(root / "ssh-options").write_text("\n".join(sys.argv[1:]))
"#,
            )
            .unwrap();
            std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
            let relay = Arc::new(crate::ssh_sign_in::SignIn::new(
                root.path().join("state"),
                "/bin/true".into(),
                Arc::default(),
            ));
            Arc::get_mut(&mut service).unwrap().setup_sign_in = Some(Arc::new(
                super::setup_sign_in::SetupSignIn::new(relay, program)
                    .with_timeout(Duration::from_secs(45)),
            ));

            // In the accepted case the confirmation pins the same peer under another socket directory. The run must
            // use that pin, whose setup master the confirmation signed in, rather than the planning pin; the peer
            // comparison alone cannot tell the two apart.
            let relocated = if change == "none" {
                let runtime = root.path().join("r");
                std::fs::create_dir(&runtime).unwrap();
                let relocated = uninstall_peer_in(
                    root.path(),
                    &runtime,
                    "100.100.1.11",
                    "ssh-ed25519 AAAA",
                    true,
                )
                .await;
                assert!(relocated.same_peer(&original));
                assert_ne!(
                    relocated, original,
                    "the pins must differ in their setup master"
                );
                let provisioning = crate::ssh::SharedConnection::Provisioning;
                assert_ne!(
                    crate::ssh::SshAccess::Tailscale(relocated.clone())
                        .control_socket(root.path(), provisioning),
                    original_access.control_socket(root.path(), provisioning),
                    "premise: the two pins name different setup master sockets"
                );
                Some(relocated)
            } else {
                None
            };
            let confirmed = if matches!(change, "address" | "key" | "policy") {
                &changed
            } else if let Some(relocated) = &relocated {
                relocated
            } else {
                &original
            };
            let confirmed_access = crate::ssh::SshAccess::Tailscale(confirmed.clone());
            *backend.tailscale_peers.lock().unwrap() = Some(TailscalePeers {
                available: VecDeque::from([original.clone(), confirmed.clone(), changed.clone()]),
                requests: Vec::new(),
            });

            let proposal = service.plan_uninstall(host).await.unwrap();
            assert_eq!(
                proposal.plan.target.prepared_access(),
                Some(&original_access)
            );
            assert_eq!(
                serde_json::to_value(&proposal.plan.target).unwrap(),
                serde_json::json!({
                    "kind": "ssh", "destination": "uninstall.example", "tailscale": true
                })
            );
            if change == "none" {
                check_pinned_uninstall_commands(root.path(), &proposal.plan.target, &original)
                    .await;
            }

            if change == "sessions-peer" {
                reconnect_uninstall_fixture(&harness, host, &changed).await;
            }
            let gate = change
                .ends_with("during-sign-in")
                .then(|| tokio::net::UnixListener::bind(root.path().join("setup-check")).unwrap());
            let mut list_requests = harness.fleet.host_requests(host);
            std::fs::remove_file(&receipt).unwrap();
            backend
                .tailscale_peers
                .lock()
                .unwrap()
                .as_mut()
                .unwrap()
                .requests
                .clear();
            service
                .start_uninstall(
                    host,
                    ProvisionRequest {
                        probe_id: proposal.probe_id,
                    },
                )
                .await
                .unwrap();

            if let Some(gate) = gate {
                let (mut held_check, _) =
                    tokio::time::timeout(Duration::from_secs(5), gate.accept())
                        .await
                        .expect("confirmation reached its pinned setup check")
                        .unwrap();
                assert_eq!(harness.fleet.host_requests(host), list_requests + 1);
                if container {
                    register_container_on(&harness, host).await;
                } else {
                    reconnect_uninstall_fixture(&harness, host, &changed).await;
                }
                list_requests = harness.fleet.host_requests(host);
                held_check.write_all(b"1").await.unwrap();
            }

            let steps: &[&str] = if change != "none" {
                let view = wait_finished(&service, host).await;
                assert_eq!(view.status, RunStatus::Failed, "{view:?}");
                let reason = if container {
                    "farhelm-sess-kept"
                } else if matches!(change, "sessions-peer" | "during-sign-in") {
                    "The sessions connection reaches a different Tailscale peer"
                } else {
                    "The Tailscale peer changed"
                };
                let message = view.message.as_deref().expect("a refusal in words");
                assert!(
                    message.contains(reason),
                    "{change}: expected {reason:?} in the refusal"
                );
                // The container case finishes the check, which asks for the sessions once more.
                assert_eq!(
                    harness.fleet.host_requests(host),
                    list_requests + usize::from(container)
                );
                assert_eq!(receipt.exists(), change.ends_with("during-sign-in"));
                assert_eq!(
                    stored_row(&harness.store, host).await.entry_uuid,
                    row.entry_uuid
                );
                if container {
                    &["probe", "inspect", "inspect-uninstall"]
                } else {
                    &[]
                }
            } else {
                wait_forgotten(&harness, &service, host).await;
                assert_eq!(harness.fleet.host_requests(host), list_requests + 2);
                let options = std::fs::read_to_string(&receipt).unwrap();
                for option in confirmed.options() {
                    assert!(
                        options.lines().any(|line| line == option),
                        "missing {option}"
                    );
                }
                // The pin options above are the same for both pins of one peer; only the setup master's socket
                // tells the confirmation's pin from the planning pin, so the check must name the confirmation's.
                let socket = confirmed_access
                    .control_socket(root.path(), crate::ssh::SharedConnection::Provisioning)
                    .expect("the confirmed pin has a setup master");
                let control_path = format!("ControlPath=\"{}\"", socket.display());
                assert!(
                    options.lines().any(|line| line == control_path),
                    "the setup check must use the confirmed pin's master {control_path}: {options}"
                );
                &[
                    "probe",
                    "inspect",
                    "inspect-uninstall",
                    "disable-supervisor",
                    "remove-unit",
                    "daemon-reload",
                    "stop-supervisor",
                    "remove-directory",
                ]
            };
            let mut expected = vec![("resolve", None)];
            expected.extend(
                steps
                    .iter()
                    .map(|&step| (step, Some(confirmed_access.clone()))),
            );
            let peers = backend.tailscale_peers.lock().unwrap();
            let peers = peers.as_ref().unwrap();
            assert_eq!(peers.requests, expected);
            assert_eq!(peers.available, [changed]);
        }

        let root = tempfile::tempdir().unwrap();
        let original = uninstall_peer(root.path(), "100.100.1.11", "ssh-ed25519 AAAA", true).await;
        let changed = uninstall_peer(root.path(), "100.100.1.12", "ssh-ed25519 AAAA", true).await;
        let (harness, host, root, backend, service) =
            uninstall_fixture_with_peer(Vec::new(), false, root, Some(original.clone())).await;
        let row = stored_row(&harness.store, host).await;
        harness.fleet.take_down(host);
        harness
            .await_state(host, |state| matches!(state, HostState::Unreachable { .. }))
            .await;
        *backend.repeat_probe.lock().unwrap() = None;
        *backend.present.lock().unwrap() = Some(vec![root.path().join("lib")]);
        *backend.unit_state.lock().unwrap() = "inactive".to_string();
        *backend.tailscale_peers.lock().unwrap() = Some(TailscalePeers {
            available: VecDeque::from([original.clone(), changed]),
            requests: Vec::new(),
        });
        let proposal = service.plan_uninstall(host).await.unwrap();
        let planning = std::mem::take(
            &mut backend
                .tailscale_peers
                .lock()
                .unwrap()
                .as_mut()
                .unwrap()
                .requests,
        );
        let pinned = Some(crate::ssh::SshAccess::Tailscale(original));
        assert_eq!(
            planning,
            [
                ("resolve", None),
                ("probe", pinned.clone()),
                ("inspect", pinned.clone()),
                ("inspect-uninstall", pinned),
            ],
            "premise: an unconnected plan is made through the first peer"
        );
        service
            .start_uninstall(
                host,
                ProvisionRequest {
                    probe_id: proposal.probe_id,
                },
            )
            .await
            .unwrap();
        let view = wait_finished(&service, host).await;
        assert_eq!(view.status, RunStatus::Failed, "{view:?}");
        let message = view.message.as_deref().expect("a refusal in words");
        assert!(message.contains("The Tailscale peer changed"), "{message}");
        assert_eq!(
            backend
                .tailscale_peers
                .lock()
                .unwrap()
                .as_ref()
                .unwrap()
                .requests,
            [("resolve", None)],
            "the machine now behind the name was neither probed nor inspected"
        );
        assert_eq!(
            *backend.operations.lock().unwrap(),
            ["inspect-uninstall"],
            "only planning looked at the host"
        );
        assert_eq!(
            stored_row(&harness.store, host).await.entry_uuid,
            row.entry_uuid
        );
    }

    /// Setup, Update and an automatic Update do all their work on the Tailscale peer that was checked, or none.
    ///
    /// Why it matters: a name can move to another machine between the plan and the run. Each step used to look the name
    /// up again, so a run could check one machine, copy files to a second and start the service on a third. A first
    /// setup has no recorded identity that would catch it.
    ///
    /// Specified (R-HG9BC): planning uses one pin for every request. Confirmation prepares one more, and every step of
    /// the run uses that one, never the planning pin, which may name another setup connection. Another address, key or
    /// network path at confirmation fails the run with no action run and the host still listed. A sessions connection
    /// that reaches another peer afterwards fails the run too, with that as the reason even when an older Farhelm
    /// answers there, or refuses the connection over its protocol.
    #[farhelm_testtrace::test]
    async fn tailscale_setup_and_update_stay_on_the_checked_peer() {
        for operation in ["setup", "update", "automatic"] {
            for change in [
                "none",
                "address",
                "key",
                "policy",
                "sessions-peer",
                "refused-peer",
            ] {
                let case = format!("{operation}, {change}");
                let root = tempfile::tempdir().unwrap();
                let original =
                    uninstall_peer(root.path(), "100.100.1.11", "ssh-ed25519 AAAA", true).await;
                let (address, key, direct) = match change {
                    "key" => ("100.100.1.11", "ssh-ed25519 BBBB", true),
                    "policy" => ("100.100.1.11", "ssh-ed25519 AAAA", false),
                    _ => ("100.100.1.12", "ssh-ed25519 AAAA", true),
                };
                let changed = uninstall_peer(root.path(), address, key, direct).await;
                assert!(!original.same_peer(&changed));
                // The same peer under another socket directory, which tells the confirmation's pin from the plan's.
                let runtime = root.path().join("r");
                std::fs::create_dir(&runtime).unwrap();
                let relocated = uninstall_peer_in(
                    root.path(),
                    &runtime,
                    "100.100.1.11",
                    "ssh-ed25519 AAAA",
                    true,
                )
                .await;
                assert!(relocated.same_peer(&original) && relocated != original);
                let drifted = matches!(change, "address" | "key" | "policy");
                let confirmed = if drifted { &changed } else { &relocated };

                let (harness, host, root, _, _) =
                    uninstall_fixture_with_peer(Vec::new(), false, root, Some(original.clone()))
                        .await;
                harness.state._automatic_updates.stop();
                // An older build is what an automatic Update looks for.
                let previous = harness.manager.status(host).unwrap().incarnation;
                harness
                    .fleet
                    .edit(host, |script| script.build = "1.0.0".into());
                assert!(harness.manager.retry_now(host).await.unwrap());
                harness.await_refreshed_after(host, previous).await;

                let backend = FakeBackend::absent(root.path().to_path_buf());
                script_peers(&backend, [original.clone(), confirmed.clone()]);
                let fleet = Arc::clone(&harness.fleet);
                let refuses = change == "refused-peer";
                let sessions_peer = (refuses || change == "sessions-peer").then(|| changed.clone());
                *backend.on_operation.lock().unwrap() = Some((
                    "install-farhelm",
                    Box::new(move || {
                        fleet.edit(host, |script| match sessions_peer {
                            // It keeps the older build, which must not become the reason.
                            Some(peer) => {
                                script.tailscale_peer = Some(peer);
                                if refuses {
                                    script.protocol = farhelm_proto::PROTOCOL_VERSION - 1;
                                }
                            }
                            None => script.build = "2.0.0".into(),
                        });
                    }),
                ));
                let (service, payloads) =
                    service_with_held_payloads(&harness, backend.clone(), root.path());
                payloads
                    .own_release
                    .store(true, std::sync::atomic::Ordering::SeqCst);
                *service.helm_build_override.lock().unwrap() = Some("2.0.0".into());

                let again = match operation {
                    "setup" => {
                        let mut request = new_entry_probe("uninstall.example", None);
                        request.new_entry = None;
                        let response = service.probe(request).await.unwrap();
                        let ProbeResponse::Provisionable { probe_id, .. } = response else {
                            panic!("{case}: an absent supervisor is offered setup: {response:?}");
                        };
                        // Accepting a setup saves the host's settings, which makes the helm dial it again. That dial
                        // still reaches the checked peer, and the run would take it for the connection it waits for
                        // if the installation were over first, as it can be in this fixture. So hold the first step
                        // until the dial is over.
                        backend
                            .block_first
                            .store(true, std::sync::atomic::Ordering::SeqCst);
                        let previous = harness.manager.status(host).unwrap().incarnation;
                        service.start_add(ordinary_add(probe_id)).await.unwrap();
                        if !drifted {
                            backend.entered.notified().await;
                            harness.await_refreshed_after(host, previous).await;
                            backend.release.notify_one();
                        }
                        "Choose Re-run to run setup again."
                    }
                    "update" => {
                        let planned = service.plan_update(host).await.unwrap();
                        let request = ProvisionRequest {
                            probe_id: planned.probe_id,
                        };
                        service.start_update(host, request).await.unwrap();
                        "Choose Update to try again."
                    }
                    _ => {
                        service
                            .scan_automatic_updates(&mut HashMap::new())
                            .await
                            .unwrap();
                        "Choose Update to try again."
                    }
                };
                let view = wait_finished(&service, host).await;
                let message = if matches!(change, "sessions-peer" | "refused-peer") {
                    view.steps
                        .iter()
                        .find(|s| s.status == StepStatus::Failed)
                        .unwrap()
                        .message
                        .as_deref()
                        .unwrap()
                } else {
                    view.message.as_deref().unwrap_or_default()
                };
                let refusal = match change {
                    "none" => None,
                    "sessions-peer" | "refused-peer" => Some(
                        "The connection for sessions doesn't match the Tailscale address"
                            .to_string(),
                    ),
                    _ => Some(format!("so it may be another machine. {again}")),
                };
                if let Some(refusal) = refusal {
                    assert_eq!(view.status, RunStatus::Failed, "{case}: {message}");
                    assert!(message.contains(&refusal), "{case}: {message}");
                    assert!(!message.contains("host stderr"), "{case}: {message}");
                } else {
                    assert_eq!(view.status, RunStatus::Completed, "{case}: {message}");
                }
                stored_row(&harness.store, host).await;

                let peers = backend.tailscale_peers.lock().unwrap();
                let peers = peers.as_ref().unwrap();
                let resolutions: Vec<_> = (0..peers.requests.len())
                    .filter(|&index| peers.requests[index].0 == "resolve")
                    .collect();
                let &[0, second] = &resolutions[..] else {
                    panic!("{case}: one pin for the plan and one for the run: {resolutions:?}");
                };
                let used = |requests: &[(&'static str, Option<crate::ssh::SshAccess>)], pin| {
                    let pin = Some(crate::ssh::SshAccess::Tailscale(Clone::clone(pin)));
                    for (step, access) in requests {
                        assert!(*access == pin, "{case}: {step} used another access");
                    }
                    requests.iter().map(|(step, _)| *step).collect::<Vec<_>>()
                };
                let planned = used(&peers.requests[1..second], &original);
                assert!(planned.contains(&"probe") && planned.contains(&"inspect"));
                let run = used(&peers.requests[second + 1..], confirmed);
                if drifted {
                    assert!(run.is_empty(), "{case}: {run:?}");
                    assert!(backend.operations.lock().unwrap().is_empty(), "{case}");
                } else {
                    for step in ["probe", "upload-farhelm", "install-farhelm"] {
                        assert!(run.contains(&step), "{case}: {run:?}");
                    }
                }
            }
        }
    }

    /// A setup that finds Farhelm already running still ends by checking which machine the sessions connection reached.
    ///
    /// Why it matters: such a run installs nothing, so it used to end without that check. If the supervisor it found
    /// reported no identity, a name that moved in between then left the host on another machine without a word.
    ///
    /// Specified (R-HG9BC): the run fails with that reason when the sessions connection reaches another peer, whether
    /// the supervisor there accepts or refuses it. On the checked peer it completes, also when the supervisor speaks
    /// another protocol version, which Hosts offers to update. Either way nothing is done on the host.
    #[farhelm_testtrace::test]
    async fn a_tailscale_setup_that_finds_farhelm_running_checks_the_sessions_peer() {
        for skewed in [false, true] {
            for (moved, timeout) in [(false, false), (true, false), (false, true)] {
                let case = format!("skewed {skewed}, moved {moved}, timeout {timeout}");
                let root = tempfile::tempdir().unwrap();
                let checked =
                    uninstall_peer(root.path(), "100.100.1.11", "ssh-ed25519 AAAA", true).await;
                let other =
                    uninstall_peer(root.path(), "100.100.1.12", "ssh-ed25519 BBBB", true).await;
                let (harness, host, root, _, _) =
                    uninstall_fixture_with_peer(Vec::new(), false, root, Some(checked.clone()))
                        .await;
                harness.state._automatic_updates.stop();
                let backend = FakeBackend::absent(root.path().to_path_buf());
                script_peers(&backend, [checked.clone(), checked]);
                let service = service(&harness, backend.clone(), root.path());
                let mut request = new_entry_probe("uninstall.example", None);
                request.new_entry = None;
                let response = service.probe(request).await.unwrap();
                let ProbeResponse::Provisionable { probe_id, .. } = response else {
                    panic!("{case}: an absent supervisor is offered setup: {response:?}");
                };

                // Between the plan and the run, a supervisor without an identity comes up.
                let dial_farhelm = root.path().join("farhelm");
                let dial_state_dir = Some(root.path().join("state"));
                *backend.probe.lock().unwrap() = Some(Ok(if skewed {
                    ProbeObservation::SkewedSupervisor {
                        database_schema: None,
                        peer_build: "0.1.1-old".to_string(),
                        dial_farhelm,
                        dial_state_dir,
                    }
                } else {
                    ProbeObservation::Supervisor {
                        database_schema: None,
                        build_version: "1.0.0".into(),
                        host_identity: None,
                        dial_farhelm,
                        dial_state_dir,
                    }
                }));
                harness.fleet.edit(host, |script| {
                    if skewed {
                        script.protocol = farhelm_proto::PROTOCOL_VERSION - 1;
                    }
                    if moved {
                        script.tailscale_peer = Some(other);
                    }
                });
                if timeout {
                    *backend.fail.lock().unwrap() = Some("attach-supervisor".into());
                }
                service.start_add(ordinary_add(probe_id)).await.unwrap();
                let view = wait_finished(&service, host).await;
                let message = view.message.unwrap_or_default();
                if timeout {
                    assert_eq!(view.status, RunStatus::Failed, "{case}: {message}");
                    assert!(message.contains("timed out waiting"), "{message}");
                    assert_eq!(message.matches("Re-run").count(), 1);
                    assert!(
                        view.steps.iter().all(
                            |step| step.status == StepStatus::Pending && step.message.is_none()
                        )
                    );
                } else if moved {
                    assert_eq!(view.status, RunStatus::Failed, "{case}: {message}");
                    assert!(
                        message.contains(
                            "The connection for sessions doesn't match the Tailscale address"
                        ),
                        "{case}: {message}"
                    );
                } else {
                    assert_eq!(view.status, RunStatus::Completed, "{case}: {message}");
                    assert!(
                        message.contains(if skewed {
                            "Choose Update"
                        } else {
                            "Farhelm found a running supervisor"
                        }),
                        "{case}: {message}"
                    );
                }
                assert!(backend.operations.lock().unwrap().is_empty(), "{case}");
            }
        }
    }

    /// A new host whose name moved to another machine before its setup ran stays in the list, where Re-run starts its
    /// setup again (R-HG9BC). Nothing was done on either machine.
    #[farhelm_testtrace::test]
    async fn a_new_host_whose_tailscale_peer_changed_stays_listed() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let planned = uninstall_peer(root.path(), "100.100.1.11", "ssh-ed25519 AAAA", true).await;
        let moved = uninstall_peer(root.path(), "100.100.1.12", "ssh-ed25519 BBBB", true).await;
        script_peers(&backend, [planned, moved]);
        let service = service(&harness, backend.clone(), root.path());
        let mut request = new_entry_probe("user@tailnode.example", Some("Build box"));
        request.target = ProbeDestination::Ssh {
            destination: "user@tailnode.example".into(),
            tailscale: Some(true),
        };
        let response = service.probe(request).await.unwrap();
        let ProbeResponse::Provisionable { probe_id, .. } = response else {
            panic!("an absent supervisor must be offered setup: {response:?}");
        };
        let host = service
            .start_add(ordinary_add(probe_id))
            .await
            .unwrap()
            .host_id;
        let view = wait_finished(&service, host).await;
        let message = view.message.unwrap_or_default();
        assert_eq!(view.status, RunStatus::Failed, "{message}");
        assert!(
            message.contains("Choose Re-run to run setup again."),
            "{message}"
        );
        assert!(backend.operations.lock().unwrap().is_empty());
        let row = stored_row(&harness.store, host).await;
        assert_eq!(row.alias.as_deref(), Some("Build box"));
    }

    /// Record every ssh command line while its script runs locally.
    #[derive(Default)]
    struct RunningCommandRecorder(Mutex<Vec<Vec<std::ffi::OsString>>>);

    impl CommandLauncher for RunningCommandRecorder {
        fn spawn(
            &self,
            command: &mut tokio::process::Command,
        ) -> std::io::Result<tokio::process::Child> {
            assert_eq!(command.as_std().get_program(), "ssh");
            self.0
                .lock()
                .unwrap()
                .push(command.as_std().get_args().map(ToOwned::to_owned).collect());
            super::ssh_stand_in::LyingSsh { omit_record: false }.spawn(command)
        }
    }

    /// Copying a file to the host builds its own ssh command, and was the one step that ignored the pin: the bytes could
    /// go to another machine than the checks before and after them (R-HG9BC). Specified: every command of a payload
    /// upload and of a small file's install carries the pinned peer's options.
    #[farhelm_testtrace::test]
    async fn uploads_reach_the_pinned_tailscale_peer() {
        let root = super::ssh_stand_in::control_root();
        let peer = uninstall_peer(root.path(), "100.100.1.11", "ssh-ed25519 AAAA", true).await;
        let target = ProvisioningTarget::Remote {
            route: crate::access::RemoteRoute::Ssh {
                destination: "uninstall.example".into(),
                access: crate::ssh::SshAccessKind::Tailscale,
            },
            prepared: Some(Box::new(crate::ssh::SshAccess::Tailscale(peer.clone()))),
        };
        let recorder = Arc::new(RunningCommandRecorder::default());
        let mut backend = SystemBackend::new(root.path().join("state"));
        backend.launcher = recorder.clone();
        let source = root.path().join("source");
        std::fs::write(&source, "payload").unwrap();
        let payload = super::backend::stage_payload(&source).await.unwrap();
        let uploaded = root.path().join("farhelm.new");
        backend
            .upload_path(&target, &payload, &root.path().join("farhelm"), &uploaded)
            .await
            .unwrap();
        assert_eq!(std::fs::read(&uploaded).unwrap(), b"payload");
        let uploads = recorder.0.lock().unwrap().len();
        let unit = root.path().join("unit");
        backend
            .install_bytes(
                &target,
                b"unit",
                &unit,
                &root.path().join("unit.new"),
                0o600,
            )
            .await
            .unwrap();
        assert_eq!(std::fs::read(&unit).unwrap(), b"unit");

        let commands = recorder.0.lock().unwrap();
        assert!(uploads > 1 && commands.len() > uploads + 1);
        for args in commands.iter() {
            for option in peer.options() {
                assert!(
                    args.iter()
                        .any(|arg| arg.as_os_str() == std::ffi::OsStr::new(&option)),
                    "missing {option}"
                );
            }
        }
    }

    /// Live sessions and tabs refuse uninstall before confirmation, so the
    /// user needs to know which ones to end. A session started during removal
    /// may still be ended with the private server; this check is sufficient.
    ///
    /// Why the failed direct agents matter: a directly integrated agent that
    /// failed keeps showing Error after it is stopped, so before its listing
    /// reported whether the agent ended, uninstall refused it forever and the
    /// only way out was to delete the session. The listing now says so, and a
    /// stopped failed agent with no tabs must clear uninstall like any other
    /// ended session, while one whose agent may still run must not.
    ///
    /// Spec: planning refuses with a 409 naming, by title, every session
    /// that has not ended (an unknown status counts, the final one of an
    /// agent host refused for good included, and so does a directly
    /// integrated agent's Error unless the listing says its agent ended) and
    /// every session with a live terminal tab, even if its agent ended; an
    /// ended session with no tabs (a terminal agent's Error, and a direct
    /// agent's Error whose agent ended, included) is not named. The refusal
    /// comes before any host inspection, and it no longer tells the user to
    /// delete failed sessions instead.
    #[farhelm_testtrace::test]
    async fn uninstall_refuses_running_sessions_and_live_tabs_by_name() {
        use farhelm_proto::SessionStatus;
        let failed = |agent_ended| SessionStatus::Error {
            detail: "the agent ended before its session opened".into(),
            failed_run: None,
            agent_ended,
        };
        let direct = |title: &str, status, tabs| {
            let mut session = uninstall_session(title, status, tabs);
            session.agent_kind = farhelm_proto::AgentKind::AntigravityAcp;
            session
        };
        // Premise: the fixture's agent kind decides which Error rows the
        // listing may vouch for, so pin the kinds this test relies on.
        assert_eq!(
            farhelm_proto::AgentKind::AntigravityAcp.stream_kind(),
            farhelm_proto::StreamKind::DirectAgent
        );
        assert_eq!(
            farhelm_proto::AgentKind::Claude.stream_kind(),
            farhelm_proto::StreamKind::Grid
        );
        let (_harness, host, _root, backend, service) = uninstall_fixture(
            vec![
                uninstall_session("alpha", SessionStatus::Running, 0),
                uninstall_session("beta", SessionStatus::Unknown, 0),
                uninstall_session("gamma", SessionStatus::Exited { exit_code: Some(0) }, 1),
                uninstall_session("delta", SessionStatus::Exited { exit_code: Some(0) }, 0),
                // A failed direct agent the supervisor cannot vouch for.
                direct("epsilon", failed(false), 0),
                {
                    let mut failed = uninstall_session("zeta", failed(false), 0);
                    failed.agent_kind = farhelm_proto::AgentKind::Claude;
                    failed
                },
                // A failed direct agent whose agent ended, with and without
                // a tab still open.
                direct("eta", failed(true), 0),
                direct("theta", failed(true), 1),
                // A direct agent whose host was refused for good. It listed
                // as Exited until its Unknown was made final, and uninstall
                // passed over an agent that may still run.
                {
                    let mut refused = direct("iota", SessionStatus::Unknown, 0);
                    refused.unknown_authoritative = true;
                    refused
                },
            ],
            false,
        )
        .await;

        let refusal = refusal_text(service.plan_uninstall(host).await.unwrap_err());

        for counted in [
            "\"alpha\"",
            "\"beta\"",
            "\"gamma\"",
            "\"epsilon\"",
            "\"theta\"",
            "\"iota\"",
        ] {
            assert!(refusal.contains(counted), "{refusal}");
            assert!(!refusal.contains(&format!("\"{counted}\"")), "{refusal}");
        }
        for cleared in ["delta", "zeta", "\"eta\""] {
            assert!(!refusal.contains(cleared), "{refusal}");
        }
        assert!(
            refusal.contains("Stop any session that hasn't ended and close all terminal tabs"),
            "{refusal}"
        );
        assert!(!refusal.contains("delete such sessions"), "{refusal}");
        // "beta" is a session nobody could check yet. It may show as exited
        // in the list, where "stop it" is no advice.
        assert!(
            refusal.contains("hasn't finished checking")
                && refusal.contains("wait a moment, then choose uninstall again"),
            "{refusal}"
        );
        assert!(backend.operations.lock().unwrap().is_empty());

        // Waiting settles neither a running session nor a host refused for
        // good, so without an unchecked one the refusal does not suggest it.
        let (_harness, host, _root, _backend, service) = uninstall_fixture(
            vec![uninstall_session("alpha", SessionStatus::Running, 0), {
                let mut refused = direct("iota", SessionStatus::Unknown, 0);
                refused.unknown_authoritative = true;
                refused
            }],
            false,
        )
        .await;
        let refusal = refusal_text(service.plan_uninstall(host).await.unwrap_err());
        assert!(
            refusal.contains("alpha") && refusal.contains("iota"),
            "{refusal}"
        );
        assert!(
            refusal
                .contains("Stop those sessions and close their tabs, then choose uninstall again"),
            "{refusal}"
        );
        assert!(!refusal.contains("wait a moment"), "{refusal}");

        // With only ended sessions left, the ended failed agent among them,
        // planning succeeds.
        let (_harness, host, _root, _backend, service) = uninstall_fixture(
            vec![
                direct("eta", failed(true), 0),
                uninstall_session("delta", SessionStatus::Exited { exit_code: Some(0) }, 0),
            ],
            false,
        )
        .await;
        let preview = service.plan_uninstall(host).await.unwrap();
        assert_eq!(preview.plan.operation, ProvisioningOperation::Uninstall);
    }

    /// Why this matters: a list the supervisor cut at its cap leaves
    /// sessions unchecked, and "none of the ones I saw are running" is not
    /// the promise uninstall makes.
    ///
    /// Spec: a truncated session list refuses planning even when every
    /// listed session has ended.
    #[farhelm_testtrace::test]
    async fn uninstall_refuses_a_truncated_session_list() {
        let (_harness, host, _root, _backend, service) = uninstall_fixture(
            vec![uninstall_session(
                "ended",
                farhelm_proto::SessionStatus::Exited { exit_code: None },
                0,
            )],
            true,
        )
        .await;

        let refusal = refusal_text(service.plan_uninstall(host).await.unwrap_err());

        assert!(
            refusal.contains("cannot check that none are running"),
            "{refusal}"
        );
    }

    /// Why this matters: only a connected host can show that nothing is
    /// running on it, but a run that failed after removing the unit file
    /// has stopped the supervisor's way back, and refusing to finish then
    /// would strand a half-removed host.
    ///
    /// Spec: an unconnected host whose unit file is still there is refused
    /// with advice to reconnect if running, or start the stopped service
    /// through Update or Re-run. With the unit file gone
    /// but systemd still running the unit, it is refused too, naming the
    /// unit: a failed run can leave the supervisor running past the file's
    /// removal, and a custom command name that no longer resolves makes the
    /// probe report no supervisor although one runs, so its sessions would be
    /// ended unchecked. That refusal says how to go on without a connection,
    /// that stopping the unit may end its sessions (it doesn't until systemd
    /// has reloaded without the unit file) and that the uninstall ends the
    /// rest. Once the unit has stopped as well, and the probe shows no
    /// supervisor answering, the same host plans only what is left: reload,
    /// stop, remove the lib directory if it is still there, and forget the
    /// host. Sessions can outlive the supervisor and nothing here could list
    /// them, so the plan's steps and its copied text both warn that any still
    /// running will end (R-C8FF5). Confirming that plan runs it to the end.
    #[farhelm_testtrace::test]
    async fn an_unconnected_host_is_refused_unless_its_unit_file_is_gone() {
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh(
                "down.example",
                HostScript {
                    reachable: false,
                    ..HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness
            .await_state(host, |state| !state.is_connected())
            .await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());

        let refusal = refusal_text(service.plan_uninstall(host).await.unwrap_err());
        use super::uninstall_refusal::REMOVE_INSTEAD;
        let saved = backend.reach.lock().unwrap().clone();
        *backend.reach.lock().unwrap() = ReachOutcome::MacDesktopApp;
        let mac = refusal_text(service.plan_uninstall(host).await.unwrap_err());
        assert!(
            mac.contains("Uninstall Farhelm on that Mac") && mac.ends_with(REMOVE_INSTEAD),
            "{mac}"
        );
        *backend.reach.lock().unwrap() = saved;
        assert!(
            refusal.contains("still running") && !refusal.contains("systemctl"),
            "{refusal}"
        );
        assert!(refusal.ends_with(REMOVE_INSTEAD));

        *backend.unit_state.lock().unwrap() = "inactive".into();
        let stopped = refusal_text(service.plan_uninstall(host).await.unwrap_err());
        for words in [
            "service isn't running",
            "Choose Update",
            "Re-run",
            "Uninstall again",
            REMOVE_INSTEAD,
        ] {
            assert!(stopped.contains(words), "{stopped}");
        }
        *backend.unit_state.lock().unwrap() = "active".into();

        *backend.present.lock().unwrap() = Some(vec![root.path().join("lib")]);
        assert_eq!(
            *backend.unit_state.lock().unwrap(),
            "active",
            "the fake's default unit is running, the premise of this refusal"
        );
        let running = refusal_text(service.plan_uninstall(host).await.unwrap_err());
        assert!(
            running.ends_with(REMOVE_INSTEAD) && running.contains("systemctl --user stop"),
            "{running}"
        );
        assert!(running.contains("is still running there"), "{running}");
        assert!(running.contains("farhelm-provisioning-test-"), "{running}");
        assert!(
            running.contains("Stopping it may end its sessions, and the uninstall ends any that are still running"),
            "{running}"
        );
        assert!(!running.contains("which ends its sessions"), "{running}");

        *backend.unit_state.lock().unwrap() = "inactive".to_string();
        let retry = service.plan_uninstall(host).await.unwrap();
        assert_eq!(
            step_labels(&retry.plan),
            [
                "daemon-reload",
                "stop-supervisor",
                "remove-directory",
                "forget-host"
            ]
        );
        let warning = "Farhelm couldn't check this host for running sessions. Any still running there will end.";
        assert_eq!(retry.steps.warning.as_deref(), Some(warning));
        assert_eq!(
            retry.confirmation.lines().nth(1),
            Some(warning),
            "right after the first line: {}",
            retry.confirmation
        );
        // Confirming replans while still disconnected, requires the same
        // plan, and finishes the job.
        service
            .start_uninstall(
                host,
                ProvisionRequest {
                    probe_id: retry.probe_id,
                },
            )
            .await
            .unwrap();
        wait_forgotten(&harness, &service, host).await;
        assert!(backend.operations.lock().unwrap().ends_with(&[
            "daemon-reload".to_string(),
            "stop-supervisor".to_string(),
            "remove-directory".to_string()
        ]));
    }

    /// Why this matters: each of these is a host whose removal Farhelm does
    /// not own or could not do safely, and the user needs a clear reason
    /// rather than a partial removal.
    ///
    /// Spec: planning refuses, with a 409 and before any host action,
    /// the helm's own machine (pointing at `farhelm uninstall`), a
    /// supervisor running from outside Farhelm's lib directory, a state
    /// directory that really lies inside the lib directory that would be
    /// removed (through a symlink, so spelling alone would not show it), a
    /// mount point on or inside the lib directory (a home bind there would
    /// be deleted through it, while a mount beside it is fine), a connected
    /// supervisor that its unit is not running (one started by hand), also
    /// when the unit runs another one: its folder differs from the connected
    /// one's, or cannot be read or resolved (R-Y1A56). Two spellings of one
    /// folder are the same supervisor and plan.
    #[farhelm_testtrace::test]
    async fn uninstall_refuses_hosts_whose_removal_farhelm_does_not_own() {
        let (harness, host, root, backend, service) = uninstall_fixture(Vec::new(), false).await;

        let local = refusal_text(
            service
                .plan_uninstall(local_row(&harness).await)
                .await
                .unwrap_err(),
        );
        assert!(local.contains("farhelm uninstall"), "{local}");

        let elsewhere = root.path().join("bin/farhelm");
        backend
            .repeat_probe
            .lock()
            .unwrap()
            .as_mut()
            .unwrap()
            .dial_farhelm = elsewhere.clone();
        let outside = refusal_text(service.plan_uninstall(host).await.unwrap_err());
        assert!(
            outside.contains(&elsewhere.display().to_string()),
            "{outside}"
        );
        assert!(
            outside.contains("outside Farhelm's own directory"),
            "{outside}"
        );

        if let Some(repeat) = backend.repeat_probe.lock().unwrap().as_mut() {
            repeat.dial_farhelm = root.path().join("lib/farhelm");
        }
        backend
            .canonical
            .lock()
            .unwrap()
            .insert(root.path().join("state"), root.path().join("lib/data"));
        let data_inside = refusal_text(service.plan_uninstall(host).await.unwrap_err());
        assert!(data_inside.contains("keeps the data"), "{data_inside}");
        backend.canonical.lock().unwrap().clear();

        *backend.mounts.lock().unwrap() = vec![PathBuf::from("/"), root.path().join("lib-cache")];
        service.plan_uninstall(host).await.unwrap();
        for mount in ["lib/home", "lib"] {
            *backend.mounts.lock().unwrap() = vec![root.path().join(mount)];
            let text = refusal_text(service.plan_uninstall(host).await.unwrap_err());
            assert!(text.contains(&format!("{mount} is mounted on")), "{text}");
        }
        backend.mounts.lock().unwrap().clear();

        *backend.unit_state.lock().unwrap() = "inactive".to_string();
        let hand_started = refusal_text(service.plan_uninstall(host).await.unwrap_err());
        assert!(
            hand_started.contains("Stop and remove")
                && hand_started.ends_with(super::uninstall_refusal::REMOVE_INSTEAD)
        );
        assert!(hand_started.contains("not running under"), "{hand_started}");
        *backend.unit_state.lock().unwrap() = "active".to_string();

        // From here on a supervisor does run under the service, and the
        // question is whether it is the connected one.
        let connected = root.path().join("state");
        let running = root.path().join("other-state");
        *backend.running_state_dir.lock().unwrap() = Some(Some(running.clone()));
        let other = refusal_text(service.plan_uninstall(host).await.unwrap_err());
        assert!(other.contains("would stop the wrong supervisor"), "{other}");
        assert!(other.contains(&running.display().to_string()), "{other}");
        assert!(other.contains(&connected.display().to_string()), "{other}");
        assert!(
            other.ends_with("choose Remove in this host's menu instead."),
            "{other}"
        );

        backend
            .canonical
            .lock()
            .unwrap()
            .insert(running.clone(), connected.clone());
        service.plan_uninstall(host).await.unwrap();
        backend.canonical.lock().unwrap().clear();

        backend
            .symlinks
            .lock()
            .unwrap()
            .insert(running.clone(), None);
        let unresolved = refusal_text(service.plan_uninstall(host).await.unwrap_err());
        backend.symlinks.lock().unwrap().clear();
        *backend.running_state_dir.lock().unwrap() = Some(None);
        let unknown = refusal_text(service.plan_uninstall(host).await.unwrap_err());
        assert!(
            unresolved.starts_with("The supervisor running under ")
                && unresolved.contains("can't tell where that folder leads")
                && unresolved.contains(" Fix that folder on the host, then choose Uninstall"),
            "{unresolved}"
        );
        assert!(
            unresolved.contains(&running.display().to_string()),
            "{unresolved}"
        );
        assert!(
            unknown.starts_with("Farhelm can't tell which data folder "),
            "{unknown}"
        );
        for text in [unresolved, unknown] {
            assert!(
                text.contains(&format!(
                    "it can't confirm it is the connected supervisor (using {}). ",
                    connected.display()
                )),
                "{text}"
            );
            assert!(text.contains("hoose Uninstall again. "), "{text}");
            assert!(
                text.ends_with("choose Remove in this host's menu instead."),
                "{text}"
            );
        }

        assert_eq!(
            backend
                .operations
                .lock()
                .unwrap()
                .iter()
                .filter(|operation| *operation != "inspect-uninstall")
                .count(),
            0,
            "a refused uninstall acted on the host"
        );
    }

    /// Why this matters: only the stop step's script checked the default
    /// state path the host reports, so such a path with a line break
    /// planned, was confirmed, and failed the run after the unit was already
    /// disabled and removed. Registered and overridden state paths never got
    /// that far: the inspection's command-line encoding rejects them, which
    /// is why this test must take the host-reported default route.
    ///
    /// Spec: with no registered or overridden state path, a host-reported
    /// default that fails the remote path text check (here a newline)
    /// refuses planning with a 409 saying the path contains a control
    /// character, and nothing beyond the inspection runs on the host; the
    /// same host reporting an ordinary default still plans.
    #[farhelm_testtrace::test]
    async fn uninstall_refuses_a_kept_state_path_with_a_control_character() {
        let (harness, host, root, backend, _) = uninstall_fixture(Vec::new(), false).await;
        let mut layout = layout(root.path());
        layout.override_state_dir = None;
        let service = ProvisioningService::injected(
            harness.store.clone(),
            Arc::clone(&harness.manager),
            backend.clone(),
            Arc::new(FixedPayloads(root.path().join("payload"))),
            layout,
            PathBuf::from("/test/farhelm"),
        );
        backend
            .repeat_probe
            .lock()
            .unwrap()
            .as_mut()
            .unwrap()
            .dial_state_dir = None;
        let broken = root.path().join("state\nnext");
        assert!(crate::units::path_text(&broken).is_err());
        *backend.default_state_dir.lock().unwrap() = broken;

        let refusal = refusal_text(service.plan_uninstall(host).await.unwrap_err());
        assert!(refusal.contains("data directory"), "{refusal}");
        assert!(refusal.contains("control character"), "{refusal}");
        assert_eq!(*backend.operations.lock().unwrap(), ["inspect-uninstall"]);

        // A default distinct from the layout's state path shows the plan
        // really kept the host-reported one.
        let ordinary_default = root.path().join("default-state");
        *backend.default_state_dir.lock().unwrap() = ordinary_default.clone();
        let ordinary = service.plan_uninstall(host).await.unwrap();
        assert_eq!(ordinary.plan.state_dir, ordinary_default);
    }

    /// Why this matters: the stop step ends the terminal hosts kept in the
    /// state directory with `farhelm internal stop-terminal-hosts`, which
    /// refuses a relative `--state-dir`. A relative path would plan, be
    /// confirmed, and fail the run after the unit was already disabled and
    /// removed.
    ///
    /// Spec: with no registered or overridden state path, a host-reported
    /// default that is relative refuses planning with a 409 naming the path
    /// and saying it is not absolute, and nothing beyond the inspection runs
    /// on the host.
    #[farhelm_testtrace::test]
    async fn uninstall_refuses_a_kept_state_path_that_is_not_absolute() {
        let (harness, host, root, backend, _) = uninstall_fixture(Vec::new(), false).await;
        let mut layout = layout(root.path());
        layout.override_state_dir = None;
        let service = ProvisioningService::injected(
            harness.store.clone(),
            Arc::clone(&harness.manager),
            backend.clone(),
            Arc::new(FixedPayloads(root.path().join("payload"))),
            layout,
            PathBuf::from("/test/farhelm"),
        );
        backend
            .repeat_probe
            .lock()
            .unwrap()
            .as_mut()
            .unwrap()
            .dial_state_dir = None;
        *backend.default_state_dir.lock().unwrap() = PathBuf::from("relative/state");

        let refusal = refusal_text(service.plan_uninstall(host).await.unwrap_err());
        assert!(
            refusal.contains("data directory relative/state"),
            "{refusal}"
        );
        assert!(refusal.contains("not an absolute path"), "{refusal}");
        assert_eq!(*backend.operations.lock().unwrap(), ["inspect-uninstall"]);
    }

    /// Why this matters: with Farhelm's lib directory replaced by a
    /// symlink, every canonical check passes (the binary resolves inside the
    /// link's target), and `rm -rf` of the link removes only the link:
    /// uninstall used to report success and forget the host while the
    /// installation stayed on it. The refusal also has to tell the user that
    /// removing the host from the list remains open to them.
    ///
    /// Spec: a lib directory that is itself a symlink refuses planning with a
    /// 409 that names the lib directory and the target the host resolves it
    /// to, says uninstall does not run on this layout, and points to
    /// removing the host from the list. A dangling link gets the same
    /// refusal, saying the target cannot be resolved, rather than the
    /// generic "cannot tell where it leads". A link that appears between
    /// planning and confirmation fails the run at confirmation with no host
    /// action, and the host stays listed.
    #[farhelm_testtrace::test]
    async fn uninstall_refuses_a_lib_directory_that_is_a_symlink() {
        let (harness, host, root, backend, service) = uninstall_fixture(Vec::new(), false).await;
        let lib = root.path().join("lib");
        let target = root.path().join("elsewhere/farhelm");
        backend
            .symlinks
            .lock()
            .unwrap()
            .insert(lib.clone(), Some(target.clone()));
        // The running binary resolves into the link's target, as it would
        // on such a host, so the binary-inside-lib check alone passes.
        backend
            .canonical
            .lock()
            .unwrap()
            .insert(lib.join("farhelm"), target.join("farhelm"));

        let linked_error = service.plan_uninstall(host).await.unwrap_err();
        assert!(matches!(
            linked_error.downcast_ref::<ProvisioningRequestError>(),
            Some(ProvisioningRequestError::RemoveInstead(_, None))
        ));
        let linked = refusal_text(linked_error);
        assert!(linked.contains(&lib.display().to_string()), "{linked}");
        assert!(linked.contains(&target.display().to_string()), "{linked}");
        assert!(linked.contains("does not run on this layout"), "{linked}");
        assert!(linked.contains("remove it from the list"), "{linked}");

        backend.symlinks.lock().unwrap().insert(lib.clone(), None);
        let dangling_error = service.plan_uninstall(host).await.unwrap_err();
        assert!(matches!(
            dangling_error.downcast_ref::<ProvisioningRequestError>(),
            Some(ProvisioningRequestError::RemoveInstead(_, None))
        ));
        let dangling = refusal_text(dangling_error);
        assert!(dangling.contains("cannot resolve"), "{dangling}");
        assert!(!dangling.contains("cannot tell where"), "{dangling}");
        assert!(dangling.contains("remove it from the list"), "{dangling}");

        backend.symlinks.lock().unwrap().clear();
        backend.canonical.lock().unwrap().clear();
        let preview = service.plan_uninstall(host).await.unwrap();
        // The realistic layout again, binary inside the link's target, so
        // only the symlink check can stop the run at confirmation.
        backend
            .symlinks
            .lock()
            .unwrap()
            .insert(lib.clone(), Some(target.clone()));
        backend
            .canonical
            .lock()
            .unwrap()
            .insert(lib.join("farhelm"), target.join("farhelm"));
        backend.operations.lock().unwrap().clear();
        service
            .start_uninstall(
                host,
                ProvisionRequest {
                    probe_id: preview.probe_id,
                },
            )
            .await
            .unwrap();
        let view = wait_finished(&service, host).await;

        assert_eq!(view.status, RunStatus::Failed, "{view:?}");
        assert!(
            view.message
                .as_deref()
                .is_some_and(|message| message.contains("symbolic link")),
            "{view:?}"
        );
        assert_eq!(
            backend
                .operations
                .lock()
                .unwrap()
                .iter()
                .filter(|operation| *operation != "inspect-uninstall")
                .count(),
            0,
            "a refused uninstall acted on the host"
        );
        assert!(
            harness
                .store
                .list_hosts()
                .await
                .unwrap()
                .iter()
                .any(|row| row.id == host)
        );
    }

    /// Why this matters: a host whose supervisor answers but cannot be used
    /// has something running that uninstall cannot check, and an identity
    /// problem means the destination may now reach a different machine;
    /// removing files there because its unit file happens to be gone would
    /// act on a host the user never inspected.
    ///
    /// Spec: a host frozen in identity mismatch is refused even when its
    /// unit file is absent, the case that otherwise lets an unconnected
    /// host continue. The typed refusal offers Remove without acting on the host
    /// and points to the host list instead of quoting ambiguous identities. It
    /// stays that refusal when a container refers to the host, because a
    /// reinstalled machine's containers may be gone, and Remove is where the
    /// user finds out what is left to do.
    #[farhelm_testtrace::test]
    async fn uninstall_refuses_a_host_with_an_identity_problem() {
        let recorded = "identity  old";
        let reported = "identity new";
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh(
                "moved.example",
                HostScript {
                    identity: Some(recorded.to_string()),
                    ..HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness.await_refreshed_as(host, recorded, 0).await;
        let harness = harness
            .restart_with(|fleet| {
                fleet.edit(host, |script| {
                    script.identity = Some(reported.to_string());
                });
            })
            .await;
        let state = harness
            .await_state(host, |state| {
                matches!(state, HostState::IdentityMismatch { .. })
            })
            .await;
        assert!(
            matches!(state, HostState::IdentityMismatch { recorded: old, reported: new }
            if old == recorded && new == reported)
        );
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        *backend.present.lock().unwrap() = Some(vec![root.path().join("lib")]);
        let service = service(&harness, backend.clone(), root.path());

        let error = service.plan_uninstall(host).await.unwrap_err();
        assert!(matches!(
            error.downcast_ref::<ProvisioningRequestError>(),
            Some(ProvisioningRequestError::RemoveInstead(_, None))
        ));
        let refusal = refusal_text(error);
        assert!(refusal.contains("choose adopt"), "{refusal}");
        for identity in [recorded, reported] {
            assert!(!refusal.contains(identity), "{refusal}");
            assert!(!refusal.contains(&format!("{identity:?}")), "{refusal}");
        }
        assert!(refusal.contains("host list shows the recorded and reported identities"));
        assert!(refusal.ends_with(super::uninstall_refusal::REMOVE_INSTEAD));
        assert!(!refusal.contains("identity-mismatch"), "{refusal}");

        register_container_on(&harness, host).await;
        let with_container = service.plan_uninstall(host).await.unwrap_err();
        assert!(matches!(
            with_container.downcast_ref::<ProvisioningRequestError>(),
            Some(ProvisioningRequestError::RemoveInstead(_, None))
        ));
        assert_eq!(refusal_text(with_container), refusal);
        assert!(backend.operations.lock().unwrap().is_empty());
    }

    /// The refusal can outlive the original holder's claim. A stale alias
    /// could direct the user to the wrong host. Exercise both the HTTP text
    /// and the raw GUI fields while the frozen connection stays unchanged.
    #[farhelm_testtrace::test]
    async fn uninstall_duplicate_refusal_follows_the_current_holder() {
        use farhelm_proto::ui_channel::{DuplicateIdentityRefusal, DuplicateIdentitySurface};
        const ID: &str = "prod 1";
        let shared = || HostScript {
            identity: Some(ID.into()),
            ..HostScript::default()
        };
        let (builder, first) = FleetBuilder::new()
            .await
            .ssh("first.example", shared())
            .await;
        let (builder, duplicate) = builder.ssh("second.example", shared()).await;
        // Seed the claim before either actor starts, so the frozen entry
        // doesn't depend on which connection completes first.
        let row = stored_row(builder.store(), first).await;
        assert_eq!(
            builder
                .store()
                .record_first_contact(first, &DialedAs::of(&row), ID)
                .await
                .unwrap(),
            crate::store::FirstContactOutcome::Recorded
        );
        let harness = builder.start().await;
        harness.await_refreshed_as(first, ID, 0).await;
        harness
            .await_state(
                duplicate,
                |state| matches!(state, HostState::Duplicate { twin, .. } if *twin == first),
            )
            .await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());

        // A broken connection takes precedence over a container cleanup refusal.
        register_container_on(&harness, duplicate).await;
        assert!(
            harness
                .store
                .referenced_place_reason(duplicate)
                .await
                .unwrap()
                .is_some()
        );
        let check = async |holder: Option<&str>| {
            assert!(
                matches!(harness.manager.state(duplicate), Some(HostState::Duplicate { twin, ref identity }) if twin == first && identity == ID)
            );
            let response = provisioning_error(service.plan_uninstall(duplicate).await.unwrap_err());
            assert_eq!(response.status(), StatusCode::CONFLICT);
            assert_eq!(
                response.headers()[farhelm_proto::http::UNINSTALL_REMEDY_HEADER],
                farhelm_proto::http::UNINSTALL_REMEDY_REMOVE
            );
            assert_eq!(
                response.extensions().get::<DuplicateIdentityRefusal>(),
                Some(&DuplicateIdentityRefusal {
                    identity: ID.into(),
                    holder_name: holder.map(str::to_owned),
                    surface: DuplicateIdentitySurface::Uninstall,
                })
            );
            let body = to_bytes(response.into_body(), 8192).await.unwrap();
            let text = std::str::from_utf8(&body).unwrap();
            let shown = holder.map_or_else(
                || "matched another entry's ID".to_string(),
                |name| format!("matches the ID of {name:?}"),
            );
            assert!(
                text.contains(&format!("Farhelm ID \"prod<U+0020>1\", which {shown}.")),
                "{text}"
            );
            assert!(
                text.ends_with(super::uninstall_refusal::REMOVE_INSTEAD),
                "{text}"
            );
            assert!(backend.operations.lock().unwrap().is_empty());
        };
        harness
            .store
            .update_alias(first, Some("build box"))
            .await
            .unwrap();
        check(Some("build box")).await;

        // Leave the first row in place so looking up the old numeric ID
        // would still find a plausible name even after it lost the claim.
        harness
            .store
            .adopt_identity(first, &DialedAs::of(&row), ID, "replacement")
            .await
            .unwrap();
        check(None).await;
        let third = harness
            .store
            .add_ssh_host("third.example", None, None)
            .await
            .unwrap();
        let row = service.host_row(third).await.unwrap();
        assert_eq!(
            harness
                .store
                .record_first_contact(third, &DialedAs::of(&row), ID)
                .await
                .unwrap(),
            crate::store::FirstContactOutcome::Recorded
        );
        check(Some("third.example")).await;
        harness.store.remove_ssh_host(third).await.unwrap();
        check(None).await;
    }

    /// A collision first seen after the plan must stop the confirmed run
    /// before any removal. Progress keeps the raw values from the recheck
    /// so a later change in the registry cannot rewrite that failure.
    #[farhelm_testtrace::test]
    async fn uninstall_duplicate_at_confirmation_stops_before_removal() {
        let (harness, host, _root, backend, service) = uninstall_fixture(Vec::new(), false).await;
        let preview = service.plan_uninstall(host).await.unwrap();
        backend.operations.lock().unwrap().clear();
        let holder = harness
            .store
            .add_ssh_host("holder.example", None, None)
            .await
            .unwrap();
        let row = stored_row(&harness.store, holder).await;
        assert_eq!(
            harness
                .store
                .record_first_contact(holder, &DialedAs::of(&row), "prod 1")
                .await
                .unwrap(),
            crate::store::FirstContactOutcome::Recorded
        );
        harness
            .fleet
            .edit(host, |script| script.identity = Some("prod 1".into()));
        harness.fleet.kill_connection(host);
        harness
            .await_state(
                host,
                |state| matches!(state, HostState::Duplicate { twin, .. } if *twin == holder),
            )
            .await;

        service
            .start_uninstall(
                host,
                ProvisionRequest {
                    probe_id: preview.probe_id,
                },
            )
            .await
            .unwrap();
        let view = wait_finished(&service, host).await;
        assert_eq!(view.status, RunStatus::Failed, "{view:?}");
        let duplicate = view.duplicate_identity.as_ref().unwrap();
        assert_eq!(duplicate.identity, "prod 1");
        assert_eq!(duplicate.holder_name.as_deref(), Some("holder.example"));
        let text = view.message.as_deref().unwrap();
        assert!(
            text.contains("prod<U+0020>1") && text.contains("holder.example"),
            "{text}"
        );
        assert!(
            text.ends_with(super::uninstall_refusal::REMOVE_INSTEAD),
            "{text}"
        );
        assert!(backend.operations.lock().unwrap().is_empty());
    }

    /// Local has no panel Uninstall. Preserve its default label or user
    /// alias and defer resolution to Hosts, just as for other holders.
    #[farhelm_testtrace::test]
    async fn uninstall_duplicate_of_the_local_host_uses_its_display_name() {
        let shared_identity = "local-uninstall-identity";
        let builder = FleetBuilder::new()
            .await
            .local(HostScript {
                identity: Some(shared_identity.into()),
                ..HostScript::default()
            })
            .await;
        let (builder, remote) = builder
            .ssh("same-machine.example", HostScript::default())
            .await;
        let harness = builder.start().await;
        let local = local_row(&harness).await;
        harness.await_state(local, HostState::is_connected).await;
        harness.await_state(remote, HostState::is_connected).await;
        // Establish the local identity claim before the SSH destination changes,
        // so the fixture does not depend on which actor wins first contact.
        harness.fleet.edit(remote, |script| {
            script.identity = Some(shared_identity.into());
        });
        harness.fleet.kill_connection(remote);
        let state = harness
            .await_state(remote, |state| matches!(state, HostState::Duplicate { .. }))
            .await;
        assert!(matches!(state, HostState::Duplicate { twin, .. } if twin == local));
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        for (alias, shown) in [(None, "Local (this machine)"), (Some("desk"), "desk")] {
            harness.store.update_alias(local, alias).await.unwrap();
            let error = service.plan_uninstall(remote).await.unwrap_err();
            let Some(ProvisioningRequestError::RemoveInstead(text, Some(duplicate))) =
                error.downcast_ref()
            else {
                panic!("expected a duplicate refusal, got {error:#}");
            };
            assert_eq!(duplicate.holder_name.as_deref(), Some(shown));
            assert!(
                text.contains(&format!("matches the ID of \"{shown}\"")),
                "{text}"
            );
            assert!(text.contains("Hosts panel in the main window"), "{text}");
            assert!(!text.contains("run farhelm uninstall"), "{text}");
            assert!(backend.operations.lock().unwrap().is_empty());
        }
    }

    /// Why this matters: the probe dials the destination afresh, and a
    /// machine that answers with another identity than the one on record, or
    /// with none, may not be the one whose sessions were just checked;
    /// uninstall removes files, so an unverified peer is not good enough.
    /// Likewise a unit systemd loads from somewhere other than the planned
    /// path is not the one uninstall would remove, and could start the
    /// supervisor again afterwards.
    ///
    /// Spec (R-G0382): with a recorded identity, a probe reporting no identity
    /// or a different one is refused before uninstall looks at the installed
    /// files; a unit whose loaded fragment is not the planned unit file is
    /// refused (R-ESM6M); none of them acts on the host. The identity refusal
    /// points to Retry and the host list, which can explain the state after
    /// reconnecting.
    #[farhelm_testtrace::test]
    async fn uninstall_refuses_an_unverified_peer_and_a_foreign_unit() {
        let (_harness, host, root, backend, service) = uninstall_fixture(Vec::new(), false).await;

        for reported in [None, Some("another-installation")] {
            if let Some(repeat) = backend.repeat_probe.lock().unwrap().as_mut() {
                repeat.identity = reported.map(str::to_string);
            }
            let unverified = refusal_text(service.plan_uninstall(host).await.unwrap_err());
            assert!(
                unverified.contains("Choose retry") && unverified.contains("host list"),
                "{reported:?}: {unverified}"
            );
            assert!(
                !unverified.contains("no identity"),
                "{reported:?}: {unverified}"
            );
            assert!(
                backend.operations.lock().unwrap().is_empty(),
                "{reported:?}: the refusal comes before the installed files are looked at"
            );
        }
        if let Some(repeat) = backend.repeat_probe.lock().unwrap().as_mut() {
            repeat.identity = Some(UNINSTALL_IDENTITY.to_string());
        }

        *backend.unit_fragment.lock().unwrap() =
            Some(root.path().join("etc/farhelm-supervisor.service"));
        let foreign = refusal_text(service.plan_uninstall(host).await.unwrap_err());
        assert!(
            foreign.contains("Stop and remove")
                && foreign.ends_with(super::uninstall_refusal::REMOVE_INSTEAD)
        );
        assert!(foreign.contains("is loaded from"), "{foreign}");

        assert!(
            backend
                .operations
                .lock()
                .unwrap()
                .iter()
                .all(|operation| operation == "inspect-uninstall"),
            "a refused uninstall acted on the host"
        );
    }

    /// Why this matters: the helm serves supervisors that report no identity,
    /// so a host can be connected with none on record. If the destination
    /// then answers uninstall's fresh probe with an identity, the machine
    /// answering may not be the one whose sessions were just checked, and
    /// uninstall removes files.
    ///
    /// Spec (R-G0382): the probe must report exactly the recorded
    /// identity, a missing one included. A connected identityless host whose
    /// probe reports an identity is refused without acting on the host; the
    /// same host whose probe also reports none plans as before. The refusal
    /// points to Retry and the host list without quoting identities that the
    /// dialog could render ambiguously.
    #[farhelm_testtrace::test]
    async fn uninstall_refuses_an_identity_reported_for_a_host_with_none_on_record() {
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh(
                "identityless.example",
                HostScript {
                    identity: None,
                    ..HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness.await_refreshed(host).await;
        assert_eq!(
            harness
                .store
                .list_hosts()
                .await
                .unwrap()
                .into_iter()
                .find(|row| row.id == host)
                .and_then(|row| row.host_identity),
            None,
            "fixture premise: the connected host has no identity on record"
        );
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        *backend.probe.lock().unwrap() = None;
        *backend.repeat_probe.lock().unwrap() = Some(RepeatProbe {
            identity: Some("someone  else".to_string()),
            dial_farhelm: root.path().join("lib/farhelm"),
            dial_state_dir: Some(root.path().join("state")),
        });
        let service = service(&harness, backend.clone(), root.path());

        let refused = refusal_text(service.plan_uninstall(host).await.unwrap_err());
        assert!(
            refused.contains("Choose retry") && refused.contains("host list"),
            "{refused}"
        );
        assert!(!refused.contains("no identity"), "{refused}");
        assert!(!refused.contains("someone  else"), "{refused}");
        assert!(!refused.contains(r#""someone  else""#), "{refused}");
        assert!(
            backend.operations.lock().unwrap().is_empty(),
            "the refusal comes before uninstall inspects or changes anything on the host"
        );

        if let Some(repeat) = backend.repeat_probe.lock().unwrap().as_mut() {
            repeat.identity = None;
        }
        service
            .plan_uninstall(host)
            .await
            .expect("a probe that also reports no identity matches the record");
    }

    /// Why this matters: a run can remove the lib directory and still fail
    /// to forget the host (the helm exits, the last step fails, the ssh exit
    /// status is lost), and a user may have deleted the directory by hand as
    /// the old docs told them to. Choosing uninstall again must finish the
    /// job rather than refusing over a binary whose directory is gone.
    ///
    /// Spec: an unconnected host whose row records an absolute binary inside
    /// the lib directory, with neither the unit file nor the lib directory
    /// left, plans reload, stop and forget, and confirming that plan forgets
    /// the host.
    #[farhelm_testtrace::test]
    async fn a_retry_after_the_lib_directory_is_gone_still_finishes() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let farhelm = root.path().join("lib/farhelm");
        let state = root.path().join("state");
        let host = harness
            .store
            .add_ssh_host("half-removed.example", farhelm.to_str(), state.to_str())
            .await
            .unwrap();
        harness.fleet.edit(host, |script| script.reachable = false);
        harness.manager.sync_registry().await.unwrap();
        harness
            .await_state(host, |state| !state.is_connected())
            .await;
        let backend = FakeBackend::absent(root.path().to_path_buf());
        *backend.present.lock().unwrap() = Some(vec![state.clone()]);
        // An unconnected retry also needs systemd to have stopped the unit.
        *backend.unit_state.lock().unwrap() = "inactive".to_string();
        let service = service(&harness, backend.clone(), root.path());

        let retry = service.plan_uninstall(host).await.unwrap();
        assert_eq!(
            step_labels(&retry.plan),
            ["daemon-reload", "stop-supervisor", "forget-host"]
        );
        assert_eq!(retry.plan.state_dir, state);
        service
            .start_uninstall(
                host,
                ProvisionRequest {
                    probe_id: retry.probe_id,
                },
            )
            .await
            .unwrap();
        wait_forgotten(&harness, &service, host).await;
    }

    /// Why this matters: the session check at planning can go stale while
    /// the confirmation sits on screen, and R-SJSYW requires it to hold at
    /// confirmation, before anything is removed.
    ///
    /// Spec: a session that starts between planning and confirmation fails
    /// the run at its first step with the refusal naming it; no host action
    /// runs, the host stays registered, and its busy marker is released so
    /// the user can plan again.
    #[farhelm_testtrace::test]
    async fn a_session_started_after_planning_fails_the_run_before_any_change() {
        let (harness, host, _root, backend, service) = uninstall_fixture(Vec::new(), false).await;
        let preview = service.plan_uninstall(host).await.unwrap();
        harness.fleet.edit(host, |script| {
            script.sessions = vec![uninstall_session(
                "late",
                farhelm_proto::SessionStatus::Running,
                0,
            )];
        });
        backend.operations.lock().unwrap().clear();

        service
            .start_uninstall(
                host,
                ProvisionRequest {
                    probe_id: preview.probe_id,
                },
            )
            .await
            .unwrap();
        let view = wait_finished(&service, host).await;

        assert_eq!(view.status, RunStatus::Failed, "{view:?}");
        assert!(
            view.message
                .as_deref()
                .is_some_and(|message| message.contains("\"late\"")),
            "{view:?}"
        );
        assert!(backend.operations.lock().unwrap().is_empty());
        assert!(
            harness
                .store
                .list_hosts()
                .await
                .unwrap()
                .iter()
                .any(|row| row.id == host)
        );
        assert!(!service.memory.lock().await.busy.contains(&host));
    }

    /// Register a container on `place`, as a launch does before the container
    /// exists. One row is enough to keep the host from being forgotten.
    async fn register_container_on(harness: &Harness, place: HostId) {
        harness
            .store
            .register_pending_session_container(
                "farhelm-sess-kept".into(),
                "dev".into(),
                place,
                None,
            )
            .await
            .unwrap();
    }

    /// Why this matters: a container host cannot be forgotten while something
    /// refers to it, which is uninstall's last step. Finding that out there
    /// leaves the host listed with Farhelm already deleted from it, and trying
    /// again fails the same way.
    ///
    /// Spec: choosing uninstall on a container host that a container refers to
    /// is refused in the words Remove uses, and the host is not asked anything,
    /// not even for the session running there, which would refuse uninstall as
    /// well. While it is connected there is no offer to Remove, which would
    /// refuse too. Once it is not connected its machine may be gone, so the
    /// refusal says so and offers Remove, which can lead to forgetting the host
    /// (R-RZVT2).
    #[farhelm_testtrace::test]
    async fn uninstall_refuses_a_host_that_containers_refer_to() {
        let running = uninstall_session("busy", farhelm_proto::SessionStatus::Running, 0);
        let (harness, host, _root, backend, service) =
            uninstall_fixture(vec![running], false).await;
        register_container_on(&harness, host).await;
        let remove = harness
            .store
            .remove_ssh_host(host)
            .await
            .unwrap_err()
            .to_string();
        assert!(remove.contains("farhelm-sess-kept"), "{remove}");
        for connected in [true, false] {
            if !connected {
                harness.fleet.edit(host, |script| script.reachable = false);
                harness.fleet.kill_connection(host);
                harness
                    .await_state(host, |state| matches!(state, HostState::Unreachable { .. }))
                    .await;
            }
            let asked = harness.fleet.host_requests(host);
            let error = service.plan_uninstall(host).await.unwrap_err();
            assert_eq!(harness.fleet.host_requests(host), asked);
            match error.downcast_ref::<ProvisioningRequestError>() {
                Some(ProvisioningRequestError::Refused(text)) if connected => {
                    assert_eq!(*text, remove);
                }
                Some(ProvisioningRequestError::RemoveInstead(text, None)) if !connected => {
                    let gone = "If that machine is gone, remove the host to forget it.";
                    assert_eq!(*text, format!("{remove} {gone}"));
                }
                _ => panic!("connected: {connected}: unexpected refusal {error:#}"),
            }
        }
        assert!(backend.operations.lock().unwrap().is_empty());
    }

    /// Why this matters: a launch can put a container on the host while the
    /// confirmation sits on screen, and the plan it was made from no longer
    /// holds.
    ///
    /// Spec: a container registered between planning and confirmation fails the
    /// run at its first step with the refusal naming it. No host action runs
    /// and the host stays registered.
    #[farhelm_testtrace::test]
    async fn a_container_registered_after_planning_fails_the_run_before_any_change() {
        let (harness, host, _root, backend, service) = uninstall_fixture(Vec::new(), false).await;
        let preview = service.plan_uninstall(host).await.unwrap();
        register_container_on(&harness, host).await;
        backend.operations.lock().unwrap().clear();

        service
            .start_uninstall(
                host,
                ProvisionRequest {
                    probe_id: preview.probe_id,
                },
            )
            .await
            .unwrap();
        let view = wait_finished(&service, host).await;

        assert_eq!(view.status, RunStatus::Failed, "{view:?}");
        assert!(
            view.message
                .as_deref()
                .is_some_and(|message| message.contains("farhelm-sess-kept")),
            "{view:?}"
        );
        assert!(backend.operations.lock().unwrap().is_empty());
        assert!(
            harness
                .store
                .list_hosts()
                .await
                .unwrap()
                .iter()
                .any(|row| row.id == host)
        );
    }

    /// Why this matters: a run can fail partway (an ssh drop, a host
    /// command refused), and the user must be able to see what is left and
    /// finish the job by choosing uninstall again.
    ///
    /// Spec: a step failure leaves the host registered with the run marked
    /// failed and every completed step recorded. A failed stop after reload
    /// must still be retryable, even though the loaded unit has lost its
    /// process-only policy: planning omits the already removed unit file,
    /// repeats reload before stop, and running that plan forgets the host.
    /// Keep the retry advice off the last line of the host's own output.
    #[farhelm_testtrace::test]
    async fn a_failed_uninstall_keeps_the_host_and_a_retry_finishes_it() {
        let (harness, host, root, backend, service) = uninstall_fixture(Vec::new(), false).await;
        // Removing the host would drop the warning along with the row.
        // An interrupted removal leaves both in place.
        harness
            .store
            .save_provisioning_warning(
                host,
                ProvisioningOperation::Update,
                vec!["old command".into()],
            )
            .await
            .unwrap();
        let warnings = harness.store.provisioning_warnings().await.unwrap();
        assert!(warnings.contains_key(&host));
        *backend.fail.lock().unwrap() = Some("stop-supervisor".to_string());
        let preview = service.plan_uninstall(host).await.unwrap();
        service
            .start_uninstall(
                host,
                ProvisionRequest {
                    probe_id: preview.probe_id,
                },
            )
            .await
            .unwrap();
        let failed = wait_finished(&service, host).await;
        assert_eq!(failed.status, RunStatus::Failed, "{failed:?}");
        assert_eq!(
            harness.store.provisioning_warnings().await.unwrap(),
            warnings
        );
        let statuses = failed
            .steps
            .iter()
            .map(|step| (step.step.as_str(), step.status.clone()))
            .collect::<Vec<_>>();
        assert_eq!(
            statuses[..4],
            [
                ("disable-supervisor", StepStatus::Completed),
                ("remove-unit", StepStatus::Completed),
                ("daemon-reload", StepStatus::Completed),
                ("stop-supervisor", StepStatus::Failed),
            ]
        );
        assert!(
            failed.steps[3]
                .message
                .as_deref()
                .unwrap()
                .ends_with("next")
        );
        assert!(
            failed
                .message
                .as_deref()
                .is_some_and(|message| message
                    .ends_with("Choose Uninstall in this host's menu to try again.")),
            "{failed:?}"
        );
        assert!(
            harness
                .store
                .list_hosts()
                .await
                .unwrap()
                .iter()
                .any(|row| row.id == host)
        );

        *backend.fail.lock().unwrap() = None;
        *backend.present.lock().unwrap() = Some(vec![root.path().join("lib")]);
        let retry = service.plan_uninstall(host).await.unwrap();
        assert_eq!(
            step_labels(&retry.plan),
            [
                "daemon-reload",
                "stop-supervisor",
                "remove-directory",
                "forget-host"
            ]
        );
        service
            .start_uninstall(
                host,
                ProvisionRequest {
                    probe_id: retry.probe_id,
                },
            )
            .await
            .unwrap();
        wait_forgotten(&harness, &service, host).await;
    }

    /// The reconnect after Adopt can finish while the pause still holds.
    /// Removing that pause must wake a second scan, while leaving a failed
    /// Update in place must publish nothing.
    #[farhelm_testtrace::test]
    async fn ending_the_failed_uninstall_pause_wakes_a_scan() {
        let (harness, host, _root, _backend, service) = uninstall_fixture(Vec::new(), false).await;
        // Isolate the progress change from any feed bumps by the reconnect itself.
        harness.state._automatic_updates.stop();
        harness.manager.shutdown_and_wait().await;
        let feed = harness.manager.events().subscribe();
        for operation in [
            ProvisioningOperation::Update,
            ProvisioningOperation::Uninstall,
        ] {
            service
                .insert_run_for_test(ProvisioningView {
                    run_id: Some("previous".into()),
                    operation: Some(operation),
                    status: RunStatus::Failed,
                    ..ProvisioningView::idle(host)
                })
                .await;
            let before = *feed.borrow();
            service
                .clear_on_adopt(host, "previous", "replacement")
                .await;
            assert_eq!(
                *feed.borrow(),
                before + u64::from(operation == ProvisioningOperation::Uninstall)
            );
        }
    }

    /// Subscribers need one invalidation for all the retired advice.
    /// Repeating cleanup has no visible effect and must leave the feed quiet.
    #[farhelm_testtrace::test]
    async fn adopt_publishes_failed_update_advice_removal_once() {
        use farhelm_proto::provisioning::StepView;

        let (harness, host, _root, _backend, service) = uninstall_fixture(Vec::new(), false).await;
        harness.state._automatic_updates.stop();
        harness.manager.shutdown_and_wait().await;
        let feed = harness.manager.events().subscribe();
        let mut run = ProvisioningView {
            run_id: Some("previous".into()),
            operation: Some(ProvisioningOperation::Update),
            status: RunStatus::Failed,
            // Equal text still represents different evidence in the failure field.
            message: Some("Check permissions".into()),
            ..ProvisioningView::idle(host)
        };
        for name in ["linger", "credentials"] {
            run.steps.push(StepView {
                step: name.into(),
                name: name.into(),
                paths: Vec::new(),
                explanation: None,
                status: StepStatus::Degraded,
                message: run.message.clone(),
            });
        }
        service.insert_run_for_test(run.clone()).await;
        let before = *feed.borrow();
        for step in &mut run.steps {
            step.message = None;
        }
        for _ in 0..2 {
            service
                .clear_on_adopt(host, "previous", "replacement")
                .await;
            assert_eq!(*feed.borrow(), before + 1);
            assert_eq!(service.view(host).await.unwrap(), run);
        }
    }

    /// Drive the identity mismatch and the real Adopt handler together.
    /// The handler owns the progress cleanup after the identity commits.
    async fn adopt_replacement(harness: &Harness, state: Arc<AppState>, host: HostId) {
        harness.fleet.edit(host, |script| {
            script.identity = Some("replacement".into());
            script.build = "1.0.0".into();
        });
        harness.fleet.kill_connection(host);
        harness
            .await_state(host, |state| {
                matches!(state, HostState::IdentityMismatch { .. })
            })
            .await;
        accept_replacement(harness, state, host).await;
    }

    /// A refused attach can already have put the host at the adoption
    /// question. Accept that exact offer without forcing another dial.
    async fn accept_replacement(harness: &Harness, state: Arc<AppState>, host: HostId) {
        let response = crate::hosts::adopt_host(
            State(state),
            AxPath(host),
            axum::Json(crate::hosts::AdoptReq {
                reported: "replacement".into(),
            }),
        )
        .await
        .into_response();
        assert_eq!(response.status(), StatusCode::OK);
        harness.await_refreshed_as(host, "replacement", 0).await;
    }

    /// Update can install on a silent replacement before discovering
    /// its identity. In that case the failed run is the only place to
    /// find the replacement's own logout warning after Adopt. A dial
    /// that missed the pinned peer cannot tie the warning to that host.
    #[farhelm_testtrace::test]
    async fn adopt_keeps_advice_from_the_replacement_that_refused_attach() {
        use farhelm_proto::provisioning::StepView;

        for missed_peer in [false, true] {
            let (harness, host, root, _backend, service) =
                uninstall_fixture(Vec::new(), false).await;
            harness.state._automatic_updates.stop();
            let state = Arc::new(AppState::with_provisioning(
                Arc::clone(&harness.manager),
                harness.store.clone(),
                Arc::clone(&service),
            ));
            state._automatic_updates.stop();
            let mut run = ProvisioningView {
                run_id: Some("install".into()),
                operation: Some(ProvisioningOperation::Update),
                status: RunStatus::Running,
                steps: vec![StepView {
                    step: "enable-linger".into(),
                    name: "Enable lingering".into(),
                    paths: Vec::new(),
                    explanation: None,
                    status: StepStatus::Degraded,
                    message: Some("sudo loginctl enable-linger current".into()),
                }],
                ..ProvisioningView::idle(host)
            };
            service.insert_run_for_test(run.clone()).await;
            harness
                .fleet
                .edit(host, |script| script.identity = Some("replacement".into()));
            harness.fleet.kill_connection(host);
            harness
                .await_state(host, |state| {
                    matches!(state, HostState::IdentityMismatch { .. })
                })
                .await;
            let target = if missed_peer {
                // The run was pinned but the sessions connection has no pin.
                let peer =
                    uninstall_peer(root.path(), "100.100.1.11", "ssh-ed25519 AAAA", true).await;
                ProvisioningTarget::Remote {
                    route: crate::access::RemoteRoute::Ssh {
                        destination: "uninstall.example".into(),
                        access: crate::ssh::SshAccessKind::Tailscale,
                    },
                    prepared: Some(Box::new(crate::ssh::SshAccess::Tailscale(peer))),
                }
            } else {
                ProvisioningTarget::ssh("uninstall.example")
            };
            let failure = service.attach_supervisor(host, &target).await.unwrap_err();
            let reason = if missed_peer {
                "doesn't match the Tailscale address"
            } else {
                "replacement"
            };
            assert!(failure.rendered().contains(reason));
            run.status = RunStatus::Failed;
            run.message = Some(failure.rendered());
            service.insert_run_for_test(run.clone()).await;
            accept_replacement(&harness, state, host).await;
            if missed_peer {
                run.steps[0].message = None;
            }
            assert_eq!(service.view(host).await.unwrap(), run);

            // The same run becomes stale on a subsequent identity change.
            service.clear_on_adopt(host, "install", "another").await;
            run.steps[0].message = None;
            assert_eq!(service.view(host).await.unwrap(), run);
        }
    }

    /// Details can still show an old command after Dismiss or when a
    /// later failure prevented saving the warning. Adopt retires both
    /// copies but keeps the step results and the reason the run failed.
    #[farhelm_testtrace::test]
    async fn adopt_retires_old_commands_but_keeps_completed_and_failed_runs() {
        use farhelm_proto::provisioning::StepView;

        for (operation, status, dismissed) in [
            (ProvisioningOperation::Add, RunStatus::Completed, Some(true)),
            (
                ProvisioningOperation::Update,
                RunStatus::Completed,
                Some(false),
            ),
            (ProvisioningOperation::Add, RunStatus::Failed, None),
            (
                ProvisioningOperation::Update,
                RunStatus::Failed,
                Some(false),
            ),
        ] {
            let (harness, host, _root, _backend, service) =
                uninstall_fixture(Vec::new(), false).await;
            harness.state._automatic_updates.stop();
            let state = Arc::new(AppState::with_provisioning(
                Arc::clone(&harness.manager),
                harness.store.clone(),
                Arc::clone(&service),
            ));
            state._automatic_updates.stop();
            let advice = "sudo loginctl enable-linger previous".to_string();
            let step = |name: &str, status, message| StepView {
                step: name.into(),
                name: name.into(),
                paths: Vec::new(),
                explanation: None,
                status,
                message: Some(message),
            };
            let mut run = ProvisioningView {
                run_id: Some("previous".into()),
                operation: Some(operation),
                status,
                steps: vec![
                    step("enable-linger", StepStatus::Degraded, advice.clone()),
                    step("credentials", StepStatus::Skipped, "No credentials".into()),
                ],
                message: Some(advice.clone()),
                ..ProvisioningView::idle(host)
            };
            if run.status == RunStatus::Failed {
                run.steps
                    .push(step("start", StepStatus::Failed, "Start failed".into()));
                run.message = Some("Supervisor did not start".into());
            }
            service.insert_run_for_test(run.clone()).await;
            if let Some(dismissed) = dismissed {
                harness
                    .store
                    .save_provisioning_warning(host, operation, vec![advice.clone()])
                    .await
                    .unwrap();
                if dismissed {
                    assert!(
                        harness
                            .store
                            .dismiss_provisioning_warning(host, vec![advice])
                            .await
                            .unwrap()
                    );
                }
                assert_eq!(
                    harness.store.provisioning_warnings().await.unwrap()[&host].dismissed,
                    dismissed
                );
            }
            // Cleanup arriving late for an older run must leave this one alone.
            service.clear_on_adopt(host, "older", "replacement").await;
            assert_eq!(service.view(host).await.unwrap(), run);
            adopt_replacement(&harness, state, host).await;
            assert!(
                !harness
                    .store
                    .provisioning_warnings()
                    .await
                    .unwrap()
                    .contains_key(&host)
            );
            run.steps[0].message = None;
            if run.status == RunStatus::Completed {
                run.message = None;
            }
            assert_eq!(service.view(host).await.unwrap(), run);
        }
    }

    /// The user may still be trying to remove the old installation after a
    /// discovery, Retry or edit. Only accepting its replacement should end the
    /// pause. Adopt must leave unrelated failures visible for diagnosis.
    #[farhelm_testtrace::test]
    async fn adopt_ends_only_the_failed_uninstall_pause() {
        for operation in [
            ProvisioningOperation::Uninstall,
            ProvisioningOperation::Update,
            ProvisioningOperation::Add,
        ] {
            let (harness, host, root, backend, service) =
                uninstall_fixture(Vec::new(), false).await;
            harness.state._automatic_updates.stop();
            let state = Arc::new(AppState::with_provisioning(
                Arc::clone(&harness.manager),
                harness.store.clone(),
                Arc::clone(&service),
            ));
            state._automatic_updates.stop();
            service
                .insert_run_for_test(ProvisioningView {
                    run_id: Some("previous".into()),
                    operation: Some(operation),
                    status: RunStatus::Failed,
                    ..ProvisioningView::idle(host)
                })
                .await;
            if operation == ProvisioningOperation::Uninstall {
                let incarnation = || harness.manager.status(host).unwrap().incarnation;
                let before = incarnation();
                let result = service
                    .probe(known_ssh_probe("uninstall.example"))
                    .await
                    .unwrap();
                assert!(matches!(result, ProbeResponse::Discovered{host_id,..} if host_id == host));
                harness.await_refreshed_after(host, before).await;
                assert!(service.memory.lock().await.yields_to_user(host));

                let before = incarnation();
                assert!(harness.manager.retry_now(host).await.unwrap());
                harness.await_refreshed_after(host, before).await;
                assert!(service.memory.lock().await.yields_to_user(host));

                let before = incarnation();
                let response = crate::hosts::set_destination(
                    State(Arc::clone(&state)),
                    AxPath(host),
                    axum::Json(
                        serde_json::from_value(serde_json::json!({"ssh":"edited.example"}))
                            .unwrap(),
                    ),
                )
                .await;
                assert_eq!(response.status(), StatusCode::OK);
                harness.await_refreshed_after(host, before).await;
                assert!(service.memory.lock().await.yields_to_user(host));
            }
            assert_eq!(
                service.view(host).await.unwrap().run_id.as_deref(),
                Some("previous")
            );
            adopt_replacement(&harness, state, host).await;
            let retained = service.view(host).await.unwrap();
            if operation == ProvisioningOperation::Uninstall {
                assert!(retained.run_id.is_none());
                // Stop the scan at planning so admission is visible without
                // installing anything or changing the connection a second time.
                *service.helm_build_override.lock().unwrap() = Some("2.0.0".into());
                report_supervisor_owner(&backend, root.path(), None);
                service
                    .scan_automatic_updates(&mut HashMap::new())
                    .await
                    .unwrap();
                assert!(
                    !probe_unused(&backend),
                    "the replacement is eligible for automatic Update"
                );
            } else {
                assert_eq!(retained.run_id.as_deref(), Some("previous"));
                assert_eq!(retained.operation, Some(operation));
                assert_eq!(retained.status, RunStatus::Failed);
            }
        }
    }

    /// On the same installation, automatic updates leave a host alone after
    /// a failed Uninstall until the user starts something else there.
    ///
    /// Why it matters: a failed Uninstall has often removed part of the
    /// installation already. The host still answers with its old build, so the
    /// next scan updated it, which put everything back that the user had asked
    /// to remove. Specified: after the failure a scan plans nothing, also on a
    /// new connection, and keeps the failed run on show; an automatic update
    /// planned before the failure is declined; and the user's own Update,
    /// even one that fails, makes the host eligible again.
    #[farhelm_testtrace::test]
    async fn automatic_updates_leave_a_host_alone_after_a_failed_uninstall() {
        let (harness, host, _root, backend, service) = uninstall_fixture(Vec::new(), false).await;
        harness.state._automatic_updates.stop();
        *service.helm_build_override.lock().unwrap() = Some("2.0.0".into());
        let connect = async || {
            let previous = harness.manager.status(host).unwrap().incarnation;
            harness
                .fleet
                .edit(host, |script| script.build = "1.0.0".into());
            harness.fleet.kill_connection(host);
            harness.await_refreshed_after(host, previous).await;
            harness.manager.status(host).unwrap()
        };
        let connected = connect().await;
        let planned = service.plan_update(host).await.unwrap();

        *backend.fail.lock().unwrap() = Some("stop-supervisor".to_string());
        let uninstall = service.plan_uninstall(host).await.unwrap();
        service
            .start_uninstall(
                host,
                ProvisionRequest {
                    probe_id: uninstall.probe_id,
                },
            )
            .await
            .unwrap();
        let failed = wait_finished(&service, host).await;
        assert_eq!(failed.status, RunStatus::Failed, "{failed:?}");
        assert!(
            service.automatic_connection_matches(
                host,
                &connected.entry_uuid,
                connected.incarnation
            ),
            "premise: the old build is still connected, so only the failure can decline the update"
        );
        assert!(
            service
                .start_automatic_update(
                    host,
                    connected.entry_uuid,
                    connected.incarnation,
                    ProvisionRequest {
                        probe_id: planned.probe_id,
                    },
                    AutomaticAdmission::Scan,
                )
                .await
                .unwrap()
                .is_none(),
            "an update planned before the failure is declined"
        );

        let probes = || backend.probes.load(std::sync::atomic::Ordering::SeqCst);
        let scan = async || {
            let before = probes();
            service
                .scan_automatic_updates(&mut HashMap::new())
                .await
                .unwrap();
            probes() - before
        };
        assert_eq!(scan().await, 0);
        connect().await;
        assert_eq!(scan().await, 0, "a new connection doesn't end the skip");
        assert_eq!(service.view(host).await.unwrap().run_id, failed.run_id);

        *backend.fail.lock().unwrap() = Some("create-directories".to_string());
        let previous = harness.manager.status(host).unwrap().incarnation;
        let planned = service.plan_update(host).await.unwrap();
        service
            .start_update(
                host,
                ProvisionRequest {
                    probe_id: planned.probe_id,
                },
            )
            .await
            .unwrap();
        let updated = wait_finished(&service, host).await;
        assert_eq!(updated.status, RunStatus::Failed, "{updated:?}");
        // The run recorded where it found the host's Farhelm, which reconnects
        // the host, and a scan only looks at connected hosts.
        harness.await_refreshed_after(host, previous).await;
        assert!(scan().await > 0, "the user's own Update ended the skip");
        assert_ne!(
            wait_finished(&service, host).await.run_id,
            updated.run_id,
            "the scan started an update of its own"
        );
    }

    /// Why this matters: the client speaks to uninstall over HTTP, and its
    /// two halves (show the plan, then confirm it) must keep the update
    /// route's shape and status codes so the client can treat them alike.
    ///
    /// Spec: `POST /api/hosts/{id}/uninstall` without a body answers 200
    /// with a probe id and the rendered confirmation; posting that id back
    /// answers 202 with the run's identity; a spent id is a 409; the local
    /// row is a 409.
    #[farhelm_testtrace::test]
    async fn uninstall_route_plans_confirms_and_refuses() {
        let (mut harness, host, _root, _backend, service) =
            uninstall_fixture(Vec::new(), false).await;
        let state = Arc::new(AppState::with_provisioning(
            Arc::clone(&harness.manager),
            harness.store.clone(),
            Arc::clone(&service),
        ));
        harness.state = Arc::clone(&state);
        let router = harness.router();
        let request = |host: HostId, body: Option<serde_json::Value>| {
            let builder = axum::http::Request::builder()
                .method("POST")
                .uri(format!("/api/hosts/{host}/uninstall"))
                .header("host", "127.0.0.1:7433");
            match body {
                Some(body) => builder
                    .header("content-type", "application/json")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
                None => builder.body(Body::empty()).unwrap(),
            }
        };
        let json = |bytes: axum::body::Bytes| -> serde_json::Value {
            serde_json::from_slice(&bytes).unwrap()
        };

        let planned = router.clone().oneshot(request(host, None)).await.unwrap();
        assert_eq!(planned.status(), StatusCode::OK);
        let planned = json(to_bytes(planned.into_body(), usize::MAX).await.unwrap());
        assert!(
            planned["confirmation"]
                .as_str()
                .unwrap()
                .starts_with("Farhelm will uninstall from")
        );
        assert_eq!(planned["plan"]["operation"], "uninstall");
        let probe_id = planned["probe_id"].as_str().unwrap().to_string();

        let confirm = || request(host, Some(serde_json::json!({ "probe_id": probe_id })));
        let accepted = router.clone().oneshot(confirm()).await.unwrap();
        assert_eq!(accepted.status(), StatusCode::ACCEPTED);
        let accepted = json(to_bytes(accepted.into_body(), usize::MAX).await.unwrap());
        assert_eq!(accepted["host_id"], host);
        let spent = router.clone().oneshot(confirm()).await.unwrap();
        assert_eq!(spent.status(), StatusCode::CONFLICT);
        wait_forgotten(&harness, &service, host).await;

        let local = local_row(&harness).await;
        let refused = router.oneshot(request(local, None)).await.unwrap();
        assert_eq!(refused.status(), StatusCode::CONFLICT);
    }

    /// Typed provisioning failures keep their router-level status mapping:
    /// invalid input 400, consumed plans and busy hosts 409, backend failures
    /// 502, and missing hosts 404.
    #[farhelm_testtrace::test]
    async fn router_maps_all_provisioning_error_classes() {
        let mut harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::failing_probe(root.path().to_path_buf(), "denied");
        let service = service(&harness, backend, root.path());
        let state = Arc::new(AppState::with_provisioning(
            Arc::clone(&harness.manager),
            harness.store.clone(),
            service,
        ));
        harness.state = Arc::clone(&state);
        let router = harness.router();
        let post_probe = |body: serde_json::Value| {
            axum::http::Request::builder()
                .method("POST")
                .uri("/api/hosts/probe")
                .header("host", "127.0.0.1:7433")
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap()
        };
        let invalid = router
            .clone()
            .oneshot(post_probe(serde_json::json!({
                "target": { "kind": "ssh", "destination": "-bad" }
            })))
            .await
            .unwrap();
        assert_eq!(invalid.status(), StatusCode::BAD_REQUEST);
        let backend = router
            .clone()
            .oneshot(post_probe(serde_json::json!({
                "target": { "kind": "ssh", "destination": "host" }
            })))
            .await
            .unwrap();
        assert_eq!(backend.status(), StatusCode::BAD_GATEWAY);
        let unknown = router
            .clone()
            .oneshot(
                axum::http::Request::builder()
                    .method("POST")
                    .uri("/api/hosts/provision")
                    .header("host", "127.0.0.1:7433")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"probe_id":"unknown"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(unknown.status(), StatusCode::CONFLICT);
        let missing = router
            .oneshot(
                axum::http::Request::builder()
                    .method("POST")
                    .uri("/api/hosts/999999/update")
                    .header("host", "127.0.0.1:7433")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(missing.status(), StatusCode::NOT_FOUND);
    }

    /// The production classifier requires both the private marker and exit
    /// 75; authentication failure, unmarked 75, and malformed hello remain
    /// errors even when process creation itself succeeds. The final skew
    /// case stays an ERROR here only because its script prints no resolved
    /// marker: skew per se is a positive observation now (see
    /// `a_skewed_hello_is_a_positive_supervisor_observation`), but a remote
    /// answer that never named its binary has nothing to dial. Which error
    /// arm catches it can vary — the script exits without reading stdin, so
    /// the helm's own hello write can EPIPE before the frame is read — and
    /// the assertion is deliberately indifferent: both arms error.
    #[farhelm_testtrace::test]
    async fn production_probe_classifier_distinguishes_positive_absence() {
        let root = tempfile::tempdir().unwrap();
        let local_target = ProbeTarget {
            transport: ProvisioningTarget::Local,
            probe_farhelm: PathBuf::from("scripted-local"),
            probe_state_dir: None,
        };
        let mut local_backend = test_system_backend(root.path());
        local_backend.launcher = ScriptLauncher::new(["exit 75".to_string()]);
        assert!(matches!(
            local_backend.probe(&local_target).await,
            Ok(ProbeObservation::Absent)
        ));

        let target = ProbeTarget {
            transport: ProvisioningTarget::ssh("scripted.example"),
            probe_farhelm: PathBuf::from("farhelm"),
            probe_state_dir: None,
        };
        let malformed = farhelm_proto::Frame {
            kind: farhelm_proto::FrameKind::Control,
            channel: 0,
            body: br#"{"not":"hello"}"#.to_vec(),
        };
        let skew = farhelm_proto::Frame::control(&ControlMsg::Hello {
            database_schema: None,
            protocol_version: farhelm_proto::PROTOCOL_VERSION + 1,
            build_version: "future".to_string(),
            role: "supervisor".to_string(),
            host_identity: None,
            auth: None,
            helm: None,
            helm_owner_refusal: None,
            claude_direct_supported: false,
        });
        let cases = [
            (
                format!("printf '%s\\n' '{REMOTE_PROBE_MARKER}' >&2; exit 75"),
                true,
            ),
            (
                "printf 'Permission denied\\n' >&2; exit 255".to_string(),
                false,
            ),
            (
                format!(
                    "head -c {} /dev/zero | tr '\\0' x >&2; \
                     printf '\\n%s\\n' '{REMOTE_PROBE_MARKER}' >&2; exit 75",
                    MAX_CHILD_STREAM_BYTES + 4096
                ),
                true,
            ),
            ("exit 75".to_string(), false),
            (
                format!(
                    "printf '%s\\n' '{REMOTE_PROBE_MARKER}' >&2; {}; exit 75",
                    frame_script(malformed)
                ),
                false,
            ),
            (frame_script(skew), false),
        ];
        for (script, absent) in cases {
            let launcher = ScriptLauncher::new([script]);
            let backend = SystemBackend {
                control_dir: root.path().to_path_buf(),
                linger: LingerBehavior::Simulated(Ok(())),
                launcher,
                runtime_units: false,
                one_shot: false,
                helm_store: None,
                fail_before_rename: false,
            };
            let result = backend.probe(&target).await;
            assert_eq!(
                matches!(result, Ok(ProbeObservation::Absent)),
                absent,
                "unexpected classifier result: {result:?}"
            );
            if !absent {
                assert!(result.is_err());
            }
        }
    }

    /// An answer the hello reader can't understand is reported with the
    /// reader's own reason, bounded and escaped, rather than as a connection
    /// that closed.
    ///
    /// Why it matters: a login script that prints a banner on stdout can make
    /// setup fail, and "closed before hello completion" sent the user looking
    /// for a connection problem. The reason can repeat
    /// what the host sent, which must not reach the screen raw or at any
    /// length. Specified: text in place of a frame, and a control message of
    /// an unknown type, each fail with the reader's message. The scripts keep
    /// stdin open afterwards, so the helm's own hello can't fail first with a
    /// broken pipe, which would really be a closed connection.
    #[farhelm_testtrace::test]
    async fn an_answer_that_is_not_a_hello_is_reported_with_the_readers_reason() {
        let root = tempfile::tempdir().unwrap();
        let target = ProbeTarget {
            transport: ProvisioningTarget::Local,
            probe_farhelm: PathBuf::from("scripted-local"),
            probe_state_dir: None,
        };
        let probe = async |script: String| {
            let mut backend = test_system_backend(root.path());
            backend.launcher = ScriptLauncher::new([format!("{script}; cat >/dev/null")]);
            backend.probe(&target).await.unwrap_err().rendered()
        };

        let banner = b"Welcome to the machine room\n";
        let expected = farhelm_proto::Frame::decode(banner)
            .expect_err("premise: the banner is not a frame")
            .to_string();
        let message = probe("printf 'Welcome to the machine room\\n'".into()).await;
        assert!(message.contains(&expected), "{message}");
        assert!(!message.contains("closed"), "{message}");

        let kind = format!("\\u001b[31m{}", "x".repeat(4096));
        let message = probe(frame_script(farhelm_proto::Frame {
            kind: farhelm_proto::FrameKind::Control,
            channel: 0,
            body: format!(r#"{{"type":"{kind}"}}"#).into_bytes(),
        }))
        .await;
        assert!(message.contains("unknown variant"), "{message}");
        assert!(message.contains("(truncated)"), "{message}");
        assert!(message.contains("\\u{1b}[31m"), "{message}");
        assert!(!message.contains('\u{1b}'), "{message}");
        assert!(message.len() < 2048, "{message}");
    }

    /// A peer that answers the hello with a DIFFERENT protocol version is a
    /// POSITIVE presence observation, not a probe failure: only a live
    /// supervisor sends a hello at all, and the skew payload names its
    /// build. This is the probe-level half of making UPDATE work on skewed
    /// hosts — the exact hosts the update action exists for. Pinned because
    /// the original implementation classified the skew refusal as a
    /// transport failure ("the supervisor probe closed before hello
    /// completion with exit status 0"), which made a skewed host
    /// un-updatable; found 2026-09-01 on the first real cross-protocol
    /// update attempt (protocol-12 host, protocol-14 helm).
    ///
    /// Both transports, because they resolve the dial binary differently:
    /// local names it directly, remote reads the resolved marker the probe
    /// script printed before exec — and a remote answer WITHOUT that marker
    /// stays an error even under skew (the classifier test above keeps that
    /// case), since presence alone names no binary to dial.
    #[farhelm_testtrace::test]
    async fn a_skewed_hello_is_a_positive_supervisor_observation() {
        let root = tempfile::tempdir().unwrap();
        let old_hello = || {
            farhelm_proto::Frame::control(&ControlMsg::Hello {
                database_schema: None,
                protocol_version: farhelm_proto::PROTOCOL_VERSION - 1,
                build_version: "0.1.1-old".to_string(),
                role: "supervisor".to_string(),
                host_identity: Some("identity-the-refusal-never-conveys".to_string()),
                auth: None,
                helm: None,
                helm_owner_refusal: None,
                claude_direct_supported: false,
            })
        };

        let local_target = ProbeTarget {
            transport: ProvisioningTarget::Local,
            probe_farhelm: PathBuf::from("scripted-local"),
            probe_state_dir: Some(PathBuf::from("/probe/state")),
        };
        let mut local_backend = test_system_backend(root.path());
        // `cat >/dev/null` keeps the scripted peer's stdin OPEN after it
        // writes its hello (stop_probe kills it later): a peer that exits
        // without reading races the helm's own hello write into an EPIPE
        // before the buffered skew frame is ever read — a fixture-only
        // shape (a real supervisor consumes the hello before refusing)
        // that made this test flaky under full-suite load.
        local_backend.launcher =
            ScriptLauncher::new([format!("{}; cat >/dev/null", frame_script(old_hello()))]);
        match local_backend.probe(&local_target).await {
            Ok(ProbeObservation::SkewedSupervisor {
                peer_build,
                dial_farhelm,
                dial_state_dir,
                ..
            }) => {
                assert_eq!(peer_build, "0.1.1-old");
                assert_eq!(dial_farhelm, PathBuf::from("scripted-local"));
                assert_eq!(dial_state_dir, Some(PathBuf::from("/probe/state")));
            }
            other => panic!("expected a skewed-supervisor observation, got {other:?}"),
        }

        let remote_target = ProbeTarget {
            transport: ProvisioningTarget::ssh("scripted.example"),
            probe_farhelm: PathBuf::from("farhelm"),
            probe_state_dir: None,
        };
        // Same stdin-open tail (`cat >/dev/null`) as the local case above, same
        // reason.
        let script = format!(
            "printf '%s\\n' '{REMOTE_PROBE_MARKER}' >&2; \
             printf '%s%s\\n' '{REMOTE_RESOLVED_PREFIX}' '/resolved/lib/farhelm' >&2; \
             {}; cat >/dev/null",
            frame_script(old_hello())
        );
        let remote_backend = SystemBackend {
            control_dir: root.path().to_path_buf(),
            linger: LingerBehavior::Simulated(Ok(())),
            launcher: ScriptLauncher::new([script]),
            runtime_units: false,
            one_shot: false,
            helm_store: None,
            fail_before_rename: false,
        };
        match remote_backend.probe(&remote_target).await {
            Ok(ProbeObservation::SkewedSupervisor {
                peer_build,
                dial_farhelm,
                dial_state_dir,
                ..
            }) => {
                assert_eq!(peer_build, "0.1.1-old");
                assert_eq!(dial_farhelm, PathBuf::from("/resolved/lib/farhelm"));
                assert_eq!(dial_state_dir, None);
            }
            other => panic!("expected a skewed-supervisor observation, got {other:?}"),
        }
    }

    /// Why: remote uninstall and Update planning dial the binary the probe's
    /// remote side reports on stderr before the hello. Over the shared ssh
    /// connection that every provisioning command uses, stopping the probe's
    /// ssh process does not close that stderr: the connection's master holds
    /// it until the remote side is done, and a remote side can take longer
    /// than the helm's two-second wait (a slow host or link). The helm used to
    /// throw away everything it had read when that wait expired, so remote
    /// uninstall was refused with "answered without reporting its resolved
    /// binary" (#3005).
    ///
    /// Spec: a probe over a shared connection whose remote side, after the
    /// hello and the end of its input, still holds stderr when the helm's wait
    /// expires reports a present supervisor that dials the resolved binary.
    /// The remote marks reaching its wait before the probe returns and
    /// leaving it only after the test releases it, so it was alive, holding
    /// stderr, throughout: a pass cannot come from an early EOF instead.
    #[farhelm_testtrace::test]
    async fn a_shared_connection_probe_keeps_records_its_remote_still_holds() {
        let root = super::ssh_stand_in::control_root();
        let lingering = root.path().join("lingering");
        let release = root.path().join("release");
        let done = root.path().join("done");
        let hello = farhelm_proto::Frame::control(&ControlMsg::Hello {
            database_schema: None,
            protocol_version: farhelm_proto::PROTOCOL_VERSION,
            build_version: "0.9.9-fixture".to_string(),
            role: "supervisor".to_string(),
            host_identity: Some("fixture-identity".to_string()),
            auth: None,
            helm: None,
            helm_owner_refusal: None,
            claude_direct_supported: false,
        });
        // `cat` consumes the helm's hello and returns at the end of input;
        // the loop then keeps the remote, and so its stderr, alive until the
        // test releases it after the probe has returned. `done` is created
        // only on the way out of that loop.
        let script = format!(
            "printf '%s\\n' '{REMOTE_PROBE_MARKER}' >&2; \
             printf '%s%s\\n' '{REMOTE_RESOLVED_PREFIX}' '/resolved/lib/farhelm' >&2; \
             {}; cat >/dev/null; : > {lingering}; \
             while [ ! -e {release} ]; do sleep 0.05; done; : > {done}",
            frame_script(hello),
            lingering = shell_words::quote(lingering.to_str().unwrap()),
            release = shell_words::quote(release.to_str().unwrap()),
            done = shell_words::quote(done.to_str().unwrap()),
        );
        let launcher = ScriptLauncher::new([script]);
        let backend = SystemBackend {
            control_dir: root.path().to_path_buf(),
            linger: LingerBehavior::Simulated(Ok(())),
            launcher: launcher.clone(),
            runtime_units: false,
            one_shot: false,
            helm_store: None,
            fail_before_rename: false,
        };
        let target = ProbeTarget {
            transport: ProvisioningTarget::ssh("scripted.example"),
            probe_farhelm: PathBuf::from("farhelm"),
            probe_state_dir: None,
        };
        let started = tokio::time::Instant::now();
        let observation = backend.probe(&target).await;
        let elapsed = started.elapsed();
        let waiting = lingering.exists();
        std::fs::write(&release, b"").unwrap();
        assert_eq!(
            *launcher.shared.lock().unwrap(),
            [true],
            "premise: the probe rode a shared connection"
        );
        assert!(
            waiting,
            "premise: the remote side was in its wait when the probe returned"
        );
        assert!(
            wait_for_fixture_file(&done, Duration::from_secs(10)).await,
            "premise: the remote side stayed alive until the test released it"
        );
        assert!(
            elapsed >= Duration::from_secs(2),
            "premise: the helm's stderr wait expired rather than seeing EOF: {elapsed:?}"
        );
        match observation {
            Ok(ProbeObservation::Supervisor {
                build_version,
                dial_farhelm,
                ..
            }) => {
                assert_eq!(build_version, "0.9.9-fixture");
                assert_eq!(dial_farhelm, PathBuf::from("/resolved/lib/farhelm"));
            }
            other => panic!("expected a present supervisor, got {other:?}"),
        }
    }

    /// The desktop-startup classifier must treat a skewed local supervisor
    /// as ANSWERING: it owns the socket and the state directory, so
    /// starting a rival because we cannot talk to it would be strictly
    /// worse than reusing it and letting the manager's version-skew state
    /// say what is wrong. Driven through the public entry point with a real
    /// on-disk script, because this is the path `farhelm-desktop` calls at
    /// startup.
    #[farhelm_testtrace::test]
    async fn discover_local_treats_a_skewed_supervisor_as_answering() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let hello = farhelm_proto::Frame::control(&ControlMsg::Hello {
            database_schema: None,
            protocol_version: farhelm_proto::PROTOCOL_VERSION + 1,
            build_version: "9.9.9-future".to_string(),
            role: "supervisor".to_string(),
            host_identity: None,
            auth: None,
            helm: None,
            helm_owner_refusal: None,
            claude_direct_supported: false,
        });
        let script_path = root.path().join("fake-farhelm");
        std::fs::write(
            &script_path,
            // The stdin-open tail again — see the skewed-observation test.
            format!("#!/bin/sh\n{}\ncat >/dev/null\n", frame_script(hello)),
        )
        .unwrap();
        std::fs::set_permissions(&script_path, std::fs::Permissions::from_mode(0o755)).unwrap();
        let discovery = discover_local_supervisor(&script_path, root.path())
            .await
            .unwrap();
        assert_eq!(discovery, LocalSupervisorDiscovery::Answering);
    }

    /// Child capture fails closed on either unbounded peer output or a
    /// deadline, returning only after the offending process has been killed
    /// and reaped. What it started in the background is killed with it.
    ///
    /// Why the background helper matters: a setup command is often a shell
    /// that starts others, and one left running could go on changing the host
    /// after the step was reported as failed. The helper holds none of the
    /// captured streams, so only ending the whole process group stops it. The
    /// marker shows that it was started before the capture could end anything.
    #[farhelm_testtrace::test]
    async fn child_capture_bounds_output_and_reaps_timeouts() {
        let root = tempfile::tempdir().unwrap();
        for (case, then, deadline, reason) in [
            (
                "overflow",
                "head -c 70000 /dev/zero; wait",
                Duration::from_secs(30),
                "exceeded",
            ),
            ("timeout", "wait", Duration::from_millis(20), "timed out"),
        ] {
            let marker = root.path().join(case);
            let mut command = tokio::process::Command::new("sh");
            command
                .arg("-c")
                .arg(format!(
                    "sleep 300 >/dev/null 2>&1 & : > {}; {then}",
                    shell_words::quote(marker.to_str().unwrap())
                ))
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .kill_on_drop(true);
            isolate_process_group(&mut command);
            let child = command.spawn().unwrap();
            let group = child.id().unwrap() as i32;
            let cleanup = KillGroupOnDrop(group);
            assert!(
                wait_for_fixture_file(&marker, Duration::from_secs(10)).await,
                "{case}: fixture premise: the helper was started"
            );
            assert!(
                alive(-group),
                "{case}: fixture premise: the group is running"
            );

            let failure = capture_child(child, deadline, case)
                .await
                .expect_err("a child beyond its bounds must be terminated");
            assert!(failure.context.contains(reason), "{case}: {failure}");
            wait_for_exit(
                -group,
                &format!("{case}: the background helper outlived its command"),
            )
            .await;
            std::mem::forget(cleanup);
        }
    }

    /// Set up, Update and Remove planning each hold one of the helm's few
    /// planning slots across a captured command, so a process that inherits
    /// the command's output and outlives it (a local ssh helper, say) must not
    /// hold the call. Specified: the capture ends shortly after the child
    /// exits, while the holder is still alive, and fails naming the stream and
    /// the grace. The 30 s guard sits between the 10 s capture grace and the
    /// holder's 60 s, so without the bound the capture waits and trips it.
    #[farhelm_testtrace::test]
    async fn child_capture_does_not_wait_for_a_lingering_pipe_holder() {
        // Only stderr is inherited, so the failure must come from the bound on
        // that stream, not from the stdout the shell itself closed.
        let mut command = tokio::process::Command::new("sh");
        command
            .args(["-c", "sleep 60 >/dev/null & echo done"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        isolate_process_group(&mut command);
        let child = command.spawn().unwrap();
        let group = child.id().unwrap() as i32;
        let capture = tokio::time::timeout(
            Duration::from_secs(30),
            capture_child(child, Duration::from_secs(5), "lingering fixture"),
        )
        .await;
        // SAFETY: signals only this test's isolated group; the shell has been
        // reaped, so a live member can only be the backgrounded holder.
        let holder_alive = unsafe {
            let alive = libc::kill(-group, 0) == 0;
            libc::kill(-group, libc::SIGKILL);
            alive
        };
        assert!(holder_alive, "the holder must outlive the capture");
        let failure = capture
            .expect("a lingering pipe holder must not keep the capture waiting")
            .expect_err("an output stream still open after exit is not a finished result");
        let grace = "stderr (still open after the command exited";
        assert!(failure.context.contains(grace), "{failure}");
    }

    /// Keep the same SSH route through discovery, inspection and setup.
    /// The stand-in runs the replacement scripts locally.
    fn scripted_ssh_target() -> ProbeTarget {
        ProbeTarget {
            transport: ProvisioningTarget::ssh("scripted.example"),
            probe_farhelm: "farhelm".into(),
            probe_state_dir: None,
        }
    }

    /// A login greeting without a newline must leave both a framed hello
    /// and an empty absence reply intact. The same is true of the OS check,
    /// the Mac inspection record, and arbitrary binary file contents.
    #[farhelm_testtrace::test]
    async fn setup_ignores_a_banner_before_hello_absence_and_command_output() {
        let root = tempfile::tempdir().unwrap();
        let mut backend = test_system_backend(root.path());
        let target = scripted_ssh_target();
        let hello = frame_script(farhelm_proto::Frame::control(&ControlMsg::Hello {
            database_schema: None,
            protocol_version: farhelm_proto::PROTOCOL_VERSION,
            build_version: "1.0.0".into(),
            role: "supervisor".into(),
            host_identity: Some("fixture".into()),
            auth: None,
            helm: None,
            helm_owner_refusal: None,
            claude_direct_supported: false,
        }));
        backend.launcher = ScriptLauncher::with_startup(
            "printf '123\\nWelcome'",
            [
                format!(
                    "echo '{REMOTE_PROBE_MARKER}' >&2; echo '{REMOTE_RESOLVED_PREFIX}/app/farhelm' >&2; {hello}; cat >/dev/null"
                ),
                format!("echo '{REMOTE_PROBE_MARKER}' >&2; exit 75"),
                "echo Darwin".into(),
                "printf '%s\\000' farhelm-reach-macos-v1 /Users/host arm64 501 '' ''".into(),
                "printf 'a\\000b'".into(),
            ],
        );
        assert!(
            matches!(backend.probe(&target).await.unwrap(), ProbeObservation::Supervisor { build_version, .. } if build_version == "1.0.0")
        );
        assert!(matches!(
            backend.probe(&target).await.unwrap(),
            ProbeObservation::Absent
        ));
        let ReachOutcome::Supported(host) = backend.inspect(&target).await.unwrap() else {
            panic!("the Mac is supported");
        };
        assert_eq!(host.arch, PayloadTarget::MacosAarch64);
        assert_eq!(
            backend
                .require_shell(&target.transport, "true", "fixture")
                .await
                .unwrap()
                .stdout,
            b"a\0b"
        );
    }

    /// A startup file can exit with the same status as an absent supervisor.
    /// Its output explains the missing record. Neither discovery nor the
    /// installed-version check may then let Update proceed (R-V0PFN).
    #[farhelm_testtrace::test]
    async fn a_startup_exit_is_neither_absence_nor_an_unreadable_version() {
        use crate::ssh::startup_banner::StartupBannerError;
        let root = tempfile::tempdir().unwrap();
        let mut backend = test_system_backend(root.path());
        let target = scripted_ssh_target();
        for (startup, code) in [
            ("printf welcome; echo diagnostic >&2; exit 75", 75),
            ("printf welcome; echo diagnostic >&2; exit 3", 3),
            ("printf welcome; echo diagnostic. >&2; exit 255", 255),
        ] {
            backend.launcher =
                ScriptLauncher::with_startup(startup, ["exit 0".into(), "exit 0".into()]);
            // Only discovery can explain shell output alongside a transport failure.
            // A version query still leaves 255 to the command's own retry policy.
            for (error, explain) in [
                (backend.probe(&target).await.unwrap_err(), true),
                (
                    backend.installed_version(&target).await.unwrap_err(),
                    code != 255,
                ),
            ] {
                let public = error.to_string();
                assert!(public.contains(&format!("exit status {code}")), "{public}");
                assert!(!public.contains(".: host stderr"), "{public}");
                assert!(!public.contains("diagnostic.."), "{public}");
                assert!(
                    public.contains("diagnostic") && !public.contains("welcome"),
                    "{public}"
                );
                assert_eq!(
                    public.contains(&StartupBannerError::Ended.to_string()),
                    explain,
                    "{public}"
                );
                assert_eq!(error.rendered_for_app().contains("welcome"), explain);
                assert!(!error.rendered_for_app().contains(".;"));
                assert!(!format!("{error:?}").contains("welcome"));
            }
        }
    }

    /// A prepared Tailscale connection has the same reporting boundary as ordinary SSH.
    /// Neither a binary reply nor a fragment of Farhelm's own marker is a printable greeting.
    #[farhelm_testtrace::test]
    async fn tailscale_probe_quotes_only_startup_text_on_ssh_failure() {
        let root = super::ssh_stand_in::control_root();
        let peer = uninstall_peer(root.path(), "100.100.1.11", "ssh-ed25519 AAAA", true).await;
        let target = ProbeTarget {
            transport: ProvisioningTarget::Remote {
                route: crate::access::RemoteRoute::Ssh {
                    destination: "uninstall.example".into(),
                    access: crate::ssh::SshAccessKind::Tailscale,
                },
                prepared: Some(Box::new(crate::ssh::SshAccess::Tailscale(peer))),
            },
            ..scripted_ssh_target()
        };
        let mut backend = test_system_backend(root.path());
        backend.launcher = ScriptLauncher::with_startup(
            "printf 'private-greeting\\033\\000binary'; echo diagnostic >&2; exit 255",
            ["exit 0".into()],
        );
        let failure = backend.probe(&target).await.unwrap_err();
        assert!(failure.is_startup_failure());
        let public = failure.to_string();
        assert!(
            public.contains("exit status 255") && public.contains("diagnostic"),
            "{public}"
        );
        assert!(!public.contains("private-greeting") && !public.contains("could not connect"));
        let app = failure.rendered_for_app();
        assert!(
            app.contains("private-greeting\\u{1b}") && !app.contains("binary"),
            "{app}"
        );
        assert!(!app.contains("farhelm-stdout-start") && !app.contains("SSH socket needs"));

        for startup in [
            "printf 'farhelm-stdout-start'; exit 255",
            "printf ' '; exit 255",
            "printf '\\000binary'; exit 255",
        ] {
            backend.launcher = ScriptLauncher::with_startup(startup, ["exit 0".into()]);
            let failure = backend.probe(&target).await.unwrap_err();
            let app = failure.rendered_for_app();
            assert!(
                app.contains("exit status 255") && !app.contains("shell startup"),
                "{app}"
            );
            assert!(
                !app.to_lowercase().contains("host stdout")
                    && !app.contains("binary")
                    && !app.contains("farhelm-stdout"),
                "{app}"
            );
            assert!(!failure.is_startup_failure(), "{app}");
        }
    }

    /// Only the text corrupting the frame belongs in the app. The greeting
    /// was skipped, and the probe's own stderr lines aren't host diagnostics.
    /// Four bytes suffice to reject the frame while stdout is still open,
    /// so even this short excerpt has to be marked as cut.
    #[farhelm_testtrace::test]
    async fn a_noisy_hello_omits_the_banner_and_probe_records() {
        let root = tempfile::tempdir().unwrap();
        let mut backend = test_system_backend(root.path());
        // The probe kills the client as soon as the bad frame arrives.
        // Use direct pipes so the fixture's earlier stderr write is already
        // in the pipe even if the stderr task hasn't run yet.
        backend.one_shot = true;
        backend.launcher = ScriptLauncher::with_startup(
            "printf skipped",
            [format!(
                "printf '%s\\n' '{REMOTE_PROBE_MARKER}' '{REMOTE_RESOLVED_PREFIX}/app/farhelm' '{}' 'diagnostic' >&2; printf oops; cat >/dev/null",
                farhelm_proto::io::SUPERVISOR_CONNECTED_MARKER
            )],
        );
        let error = backend.probe(&scripted_ssh_target()).await.unwrap_err();
        assert!(
            error
                .to_string()
                .contains(&crate::ssh::startup_banner::StartupBannerError::Unexpected.to_string()),
            "{error}"
        );
        let app = error.rendered_for_app();
        assert!(app.contains("oops") && app.contains("diagnostic"), "{app}");
        assert!(app.contains("(truncated)"), "{app}");
        for omitted in [
            "skipped",
            REMOTE_PROBE_MARKER,
            REMOTE_RESOLVED_PREFIX,
            farhelm_proto::io::SUPERVISOR_CONNECTED_MARKER,
            "farhelm-command-status-v1",
        ] {
            assert!(!app.contains(omitted), "{app}");
        }
    }

    /// Setup and the last uninstall guard need a positive OS identification.
    /// Extra text can hide a supported OS. Silence gives no basis for advice
    /// about startup files. Neither result permits a removal.
    #[farhelm_testtrace::test]
    async fn setup_and_uninstall_refuse_noisy_or_empty_os_replies() {
        let root = tempfile::tempdir().unwrap();
        let mut backend = test_system_backend(root.path());
        let target = scripted_ssh_target();
        for script in [
            "printf 'welcome\\nLinux\\n'",
            "printf 'welcomeDarwin\\n'",
            "true",
        ] {
            backend.launcher = ScriptLauncher::new([script.into(), script.into()]);
            for error in [
                backend.inspect(&target).await.unwrap_err(),
                backend
                    .remove_directory(&target.transport, &root.path().join("unused"))
                    .await
                    .unwrap_err(),
            ] {
                let app = error.rendered_for_app();
                assert!(
                    !app.contains("unsupported") && !error.to_string().contains("welcome"),
                    "{app}"
                );
                if script == "true" {
                    assert!(
                        app.contains("did not report its operating system")
                            && !app.contains("startup"),
                        "{app}"
                    );
                } else {
                    assert!(
                        app.contains("welcome")
                            && app.contains(
                                &crate::ssh::startup_banner::StartupBannerError::Unexpected
                                    .to_string()
                            ),
                        "{app}"
                    );
                }
            }
        }
    }

    /// Remote byte growth keeps a transfer alive beyond one idle interval,
    /// while slow control setup cannot time out before a remote file exists.
    /// A numeric banner before the marker must not start the stall clock.
    /// The fixture emits its known one-byte write count with shell builtins;
    /// external stat launches would add scheduling noise to these short intervals.
    #[farhelm_testtrace::test]
    async fn transfer_capture_uses_remote_bytes_after_slow_setup() {
        let root = tempfile::tempdir().unwrap();
        let remote = root.path().join("upload");
        let marker = crate::ssh::startup_banner::StdoutStartMarker::new();
        // Setup and total growth each exceed the idle budget, so premature
        // arming or failure to renew still fails. Individual reports have enough
        // headroom for real shell processes under the four-slot test runner.
        let script = format!(
            "printf '0\\n'; sleep 2.25; printf '%s' '{marker}'; for i in 1 2 3 4 5 6 7 8 9 10; do printf x >> {path} || exit 1; printf '%s\\n' \"$i\"; sleep 0.3; done",
            marker = std::str::from_utf8(marker.expected()).unwrap(),
            path = shell_words::quote(remote.to_str().unwrap())
        );
        let mut command = tokio::process::Command::new("sh");
        command.args(["-c", &script]);
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        isolate_process_group(&mut command);
        let child = command.spawn().unwrap();

        let markers = CommandMarkers {
            tag: super::command_status::Tag::new(),
            stdout: Some(marker),
        };
        let (result, startup) = capture_transfer_child(child, 10, Duration::from_secs(2), None, Some(&markers), None)
            .await
            .unwrap_or_else(|failure| panic!(
                "verified remote growth must renew the idle deadline; {failure:?}; remote bytes: {:?}",
                std::fs::read(&remote),
            ));
        assert!(startup.matched());
        assert_eq!(result.code, Some(0));
        assert_eq!(tokio::fs::read(&remote).await.unwrap(), b"xxxxxxxxxx");
    }

    /// The production POSIX script must consume byte-exact stdin and close its
    /// channel before the reporter's two-second sleep ends. This catches both
    /// background-cat stdin loss on dash and inherited output pipes on small uploads.
    /// Linux-only: the production command targets Linux hosts and uses GNU stat.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn remote_upload_script_preserves_stdin_and_closes_without_poll_delay() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let remote = root.path().join("payload's bytes");
        let sleeper = root.path().join("sleeper-started");
        let bin = root.path().join("bin");
        std::fs::create_dir(&bin).unwrap();
        let shim = bin.join("sleep");
        // A child-only PATH shim establishes the inherited-pipe boundary before
        // EOF. The long owned sleep cannot finish naturally during the capture
        // bound, and is killed below on both success and failure.
        std::fs::write(&shim, format!(
            "#!/bin/sh\nprintf '%s' $$ > {marker}.pending && mv {marker}.pending {marker} || exit 1\nexec /bin/sleep 30\n",
            marker = shell_path(&sleeper).unwrap(),
        )).unwrap();
        std::fs::set_permissions(&shim, std::fs::Permissions::from_mode(0o755)).unwrap();
        let payload = b"binary\0payload\xff\n";
        let mut command = tokio::process::Command::new("sh");
        command.args(["-c", &upload_script(&remote).unwrap()]);
        command.env("PATH", format!("{}:/usr/bin:/bin", bin.display()));
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        isolate_process_group(&mut command);
        let mut child = command.spawn().unwrap();
        if !wait_for_fixture_file(&sleeper, Duration::from_secs(5)).await {
            let exited = child.try_wait().unwrap();
            terminate_child(&mut child).await;
            panic!("reporter never entered its sleep; upload exit: {exited:?}");
        }
        let sleeper_pid: i32 = std::fs::read_to_string(&sleeper).unwrap().parse().unwrap();
        // SAFETY: signal zero observes the shim's owned, deliberately long sleep.
        if unsafe { libc::kill(sleeper_pid, 0) } != 0 || child.try_wait().unwrap().is_some() {
            terminate_child(&mut child).await;
            panic!("the upload and its sleeper must be alive before feeder EOF");
        }
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = child.stdout.take().unwrap();
        let mut stderr = child.stderr.take().unwrap();
        let result = tokio::time::timeout(Duration::from_millis(1500), async {
            stdin.write_all(payload).await?;
            stdin.shutdown().await?;
            drop(stdin);
            let status = child.wait().await?;
            let mut output = Vec::new();
            let mut diagnostic = Vec::new();
            stdout.read_to_end(&mut output).await?;
            stderr.read_to_end(&mut diagnostic).await?;
            Ok::<_, std::io::Error>((status, output, diagnostic))
        })
        .await;
        // SAFETY: the readiness marker names our 30-second sleeper, which cannot
        // have ended naturally within the bounded observation above.
        unsafe {
            libc::kill(sleeper_pid, libc::SIGKILL);
        }
        terminate_child(&mut child).await;
        let (status, output, diagnostic) = result
            .expect("small uploads must close both output pipes without waiting for reporter sleep")
            .expect("the owned script and its pipes must complete successfully");
        assert!(status.success(), "{status:?}: {diagnostic:?}");
        assert_eq!(tokio::fs::read(&remote).await.unwrap(), payload);
        assert!(
            String::from_utf8(output)
                .unwrap()
                .lines()
                .any(|line| line.parse::<usize>() == Ok(payload.len())),
            "the final report must describe the bytes cat actually received"
        );
    }

    /// Failure to open the destination must retain cat's nonzero status even
    /// though the final stat succeeds. Provisioning must not call that an upload.
    /// This runs the Linux remote command, whose GNU stat is not local macOS stat.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn remote_upload_script_preserves_cat_failure() {
        let root = tempfile::tempdir().unwrap();
        let mut command = tokio::process::Command::new("sh");
        command.args(["-c", &upload_script(root.path()).unwrap()]);
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        isolate_process_group(&mut command);
        let result = capture_child(
            command.spawn().unwrap(),
            Duration::from_millis(1500),
            "failed upload script",
        )
        .await
        .unwrap();
        assert_ne!(
            result.code,
            Some(0),
            "a directory cannot receive cat's bytes"
        );
        assert!(
            !result.stderr.is_empty(),
            "the failed redirection must remain visible"
        );
    }

    /// An upload must occupy only its own command, including the interval after
    /// local EOF. Holding it across the former polling interval distinguishes
    /// same-session reports from launching a separate remote-size probe. The fixture
    /// executes the Linux remote command locally, so it requires GNU stat.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn remote_upload_launches_no_other_command_until_transfer_exits() {
        let root = tempfile::tempdir().unwrap();
        let temporary = root.path().join(".farhelm.nonce");
        let source = root.path().join("source");
        tokio::fs::write(&source, b"payload").await.unwrap();
        let prepared = stage_payload(&source).await.unwrap();
        let launcher = Arc::new(GatedUploadLauncher {
            temporary: temporary.clone(),
            started: root.path().join("upload-started"),
            release: root.path().join("release-upload"),
            launches: Mutex::new(0),
        });
        let backend = SystemBackend {
            control_dir: root.path().to_path_buf(),
            linger: LingerBehavior::Simulated(Ok(())),
            launcher: launcher.clone(),
            runtime_units: false,
            one_shot: false,
            helm_store: None,
            fail_before_rename: false,
        };
        let destination = root.path().join("farhelm");
        let upload_temporary = temporary.clone();
        let task = tokio::spawn(async move {
            backend
                .upload_path(
                    &ProvisioningTarget::ssh("scripted.example"),
                    &prepared,
                    &destination,
                    &upload_temporary,
                )
                .await
        });
        let started = wait_for_fixture_file(&launcher.started, Duration::from_secs(5)).await;
        if !started {
            tokio::fs::write(&launcher.release, b"").await.unwrap();
            let outcome = tokio::time::timeout(Duration::from_secs(5), task).await;
            panic!("upload gate never became ready: {outcome:?}");
        }
        let received = tokio::fs::read(&temporary).await.unwrap();
        let pid = tokio::fs::read_to_string(&launcher.started)
            .await
            .unwrap()
            .parse::<i32>()
            .unwrap();
        // SAFETY: signal zero only observes the owned fixture's process.
        let alive = unsafe { libc::kill(pid, 0) } == 0;
        if !alive || received != b"payload" {
            tokio::fs::write(&launcher.release, b"").await.unwrap();
            let outcome = tokio::time::timeout(Duration::from_secs(5), task).await;
            panic!(
                "held-open upload premise failed: alive={alive}, bytes={received:?}, outcome={outcome:?}"
            );
        }
        let before = *launcher.launches.lock().unwrap();
        // sleep-ok: observe the held-open upload across the former two-second probe interval.
        tokio::time::sleep(Duration::from_millis(2200)).await;
        let after = *launcher.launches.lock().unwrap();
        // SAFETY: the same owned peer must still be alive at the observed boundary.
        let still_held = !task.is_finished() && unsafe { libc::kill(pid, 0) } == 0;
        tokio::fs::write(&launcher.release, b"").await.unwrap();
        let result = tokio::time::timeout(Duration::from_secs(5), task)
            .await
            .expect("releasing the upload must let digest verification finish")
            .unwrap();
        assert!(
            alive && still_held,
            "the upload peer must stay alive throughout the observation"
        );
        assert_eq!(
            before, after,
            "a size probe launched another command during the upload"
        );
        assert!(matches!(result.unwrap(), ActionOutcome::Completed));
        assert!(
            *launcher.launches.lock().unwrap() > after,
            "digest verification must resume command launches after the upload exits"
        );
    }

    /// Token-bearing uploads must be unreadable to other users before the
    /// finishing chmod/rename, even in an existing traversable agent directory.
    /// The launcher sets only the child's umask, leaving the test process alone.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn agent_upload_temporary_is_private_before_finishing() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let agent_dir = root.path().join(".claude");
        std::fs::create_dir(&agent_dir).unwrap();
        std::fs::set_permissions(&agent_dir, std::fs::Permissions::from_mode(0o755)).unwrap();
        let temporary = agent_dir.join(".settings.nonce");
        let destination = agent_dir.join("settings.json");
        let launcher = Arc::new(GatedUploadLauncher {
            temporary: temporary.clone(),
            started: root.path().join("started"),
            release: root.path().join("release"),
            launches: Mutex::new(0),
        });
        let backend = SystemBackend {
            control_dir: root.path().to_path_buf(),
            linger: LingerBehavior::Simulated(Ok(())),
            launcher: launcher.clone(),
            runtime_units: false,
            one_shot: false,
            helm_store: None,
            fail_before_rename: false,
        };
        let task_temporary = temporary.clone();
        let task_destination = destination.clone();
        let task = tokio::spawn(async move {
            backend
                .install_bytes(
                    &ProvisioningTarget::ssh("scripted.example"),
                    b"private endpoint token",
                    &task_destination,
                    &task_temporary,
                    0o600,
                )
                .await
        });
        let ready = wait_for_fixture_file(&launcher.started, Duration::from_secs(5)).await;
        if !ready {
            tokio::fs::write(&launcher.release, b"").await.unwrap();
            let result = tokio::time::timeout(Duration::from_secs(5), task).await;
            panic!("upload did not reach its pre-finish gate: {result:?}");
        }
        assert!(!task.is_finished(), "premise: finishing has not run");
        assert!(!destination.exists());
        assert_eq!(
            std::fs::metadata(&agent_dir).unwrap().permissions().mode() & 0o777,
            0o755
        );
        assert_eq!(
            std::fs::read(&temporary).unwrap(),
            b"private endpoint token"
        );
        let mode = std::fs::metadata(&temporary).unwrap().permissions().mode() & 0o777;
        tokio::fs::write(&launcher.release, b"").await.unwrap();
        tokio::time::timeout(Duration::from_secs(5), task)
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        assert_eq!(mode, 0o600, "temporary must be private before chmod");
        assert_eq!(
            std::fs::metadata(destination).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }

    /// The idle deadline still runs after local input reaches EOF and after
    /// stdout closes. Pipe completion alone cannot prove that the remote upload
    /// has completed, so a stuck SSH process must be killed in this boundary too.
    /// Even a report of all four bytes is progress, not success.
    #[farhelm_testtrace::test]
    async fn transfer_capture_stalls_after_input_and_progress_stream_close() {
        let root = tempfile::tempdir().unwrap();
        let remote = root.path().join("drained-input");
        let script = format!(
            "cat > {}; printf '4\\n'; exec 1>/dev/null; exec sleep 60",
            shell_words::quote(remote.to_str().unwrap())
        );
        let mut command = tokio::process::Command::new("sh");
        command.args(["-c", &script]);
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        isolate_process_group(&mut command);
        let mut child = command.spawn().unwrap();
        assert!(
            child.try_wait().unwrap().is_none(),
            "the transfer peer exited before input"
        );
        let mut stdin = child.stdin.take().unwrap();
        stdin.write_all(b"data").await.unwrap();
        stdin.shutdown().await.unwrap();
        drop(stdin);
        let (progress, reports) = tokio::sync::watch::channel(None);
        let failure = capture_transfer_child(
            child,
            4,
            Duration::from_millis(200),
            None,
            None,
            Some(progress),
        )
        .await
        .expect_err("the deadline must survive both feeder EOF and stdout EOF");
        assert_eq!(*reports.borrow(), Some((4, 4)));
        assert!(failure.context.contains("stalled"), "{failure:?}");
        assert_eq!(
            tokio::fs::read(&remote).await.unwrap(),
            b"data",
            "the peer must have consumed all input before its stall"
        );
    }

    /// Why: a stalled upload over a shared ssh connection must still fail.
    /// When the helm kills the transfer's ssh process, the connection's master
    /// closes the transfer's stdin and stdout but holds its stderr until the
    /// remote side ends, and a stalled remote side (a hung link or host) does
    /// not end. A stall failure that waited for both output pipes without a
    /// bound never returned, leaving the install or update hung and its host
    /// blocked for other setup actions (#3006).
    ///
    /// Spec: over the shared-connection stand-in, a transfer whose remote
    /// side reports one size, then neither reads its input nor ends, fails as
    /// stalled within the reader grace plus a margin, and the failure cancels
    /// the feeder that holds the transfer's stdin. The remote leaves its wait
    /// only once the test releases it, marking that with `done`, so it was
    /// alive, holding stderr, when the failure returned; and the failure took
    /// at least the reader grace, so that bound, not an EOF, ended the wait.
    #[farhelm_testtrace::test]
    async fn a_stalled_transfer_fails_while_a_shared_session_holds_stderr() {
        let root = super::ssh_stand_in::control_root();
        let release = root.path().join("release");
        let done = root.path().join("done");
        let ssh = SystemBackend::new(root.path().to_path_buf())
            .ssh_command(
                "stalled.example",
                crate::ssh::SshAccessKind::UserConfig,
                "true".to_string(),
            )
            .await
            .unwrap();
        assert!(
            super::ssh_stand_in::shares_connection(&ssh),
            "premise: the transfer rides a shared connection"
        );
        let mut remote = tokio::process::Command::new("sh");
        remote.args([
            "-c",
            &format!(
                "printf '0\\n'; while [ ! -e {release} ]; do sleep 0.05; done; : > {done}",
                release = shell_words::quote(release.to_str().unwrap()),
                done = shell_words::quote(done.to_str().unwrap()),
            ),
        ]);
        let mut child = super::ssh_stand_in::spawn_remote(&ssh, remote).unwrap();
        let stdin = child.stdin.take().unwrap();
        // The feeder of a stalled upload: it owns stdin and never finishes.
        let feeder = tokio::spawn(async move {
            let _stdin = stdin;
            std::future::pending::<()>().await
        });
        let started = tokio::time::Instant::now();
        let failure = tokio::time::timeout(
            CAPTURE_PIPE_GRACE + Duration::from_secs(10),
            capture_transfer_child(
                child,
                10,
                Duration::from_millis(300),
                Some(feeder.abort_handle()),
                None,
                None,
            ),
        )
        .await;
        let elapsed = started.elapsed();
        std::fs::write(&release, b"").unwrap();
        assert!(
            wait_for_fixture_file(&done, Duration::from_secs(10)).await,
            "premise: the remote side stayed alive until the test released it"
        );
        let failure = failure
            .expect("a stalled transfer must fail even while its session holds stderr")
            .expect_err("no growth after the first report is a stall");
        assert!(failure.context.contains("stalled"), "{failure:?}");
        assert!(
            elapsed >= CAPTURE_PIPE_GRACE,
            "the reader grace, not an EOF, ended the wait: {elapsed:?}"
        );
        assert!(
            tokio::time::timeout(Duration::from_secs(5), feeder)
                .await
                .expect("the failure must cancel the feeder that holds stdin")
                .unwrap_err()
                .is_cancelled()
        );
    }

    /// An unbounded stdout line must neither accumulate forever nor prevent
    /// later valid reports. Retaining only the last size also avoids a queue
    /// proportional to the number of samples a peer writes.
    #[farhelm_testtrace::test]
    async fn transfer_size_reader_recovers_after_overlong_and_invalid_lines() {
        let (mut producer, consumer) = tokio::io::duplex(1024);
        let (sizes, observed) = tokio::sync::watch::channel(None);
        let (signal, mut failures) = tokio::sync::mpsc::unbounded_channel();
        let writer = tokio::spawn(async move {
            producer
                .write_all(&vec![b'0'; MAX_CHILD_STREAM_BYTES + 4096])
                .await
                .unwrap();
            producer
                .write_all(b"\nnoise\n-1\n18446744073709551616\n12\n99\n")
                .await
                .unwrap();
            producer.shutdown().await.unwrap();
        });
        let drained = tokio::time::timeout(
            Duration::from_secs(2),
            drain_transfer_sizes(consumer, sizes, signal),
        )
        .await
        .expect("oversized lines must keep draining to EOF");
        writer.await.unwrap();
        assert!(
            drained.is_empty(),
            "progress lines are not retained command output"
        );
        assert_eq!(*observed.borrow(), Some(99));
        assert!(
            failures.try_recv().is_err(),
            "invalid size reports are not transport failures"
        );
    }

    /// Wait for a child-created file without assuming that spawn implies
    /// readiness. This keeps process-cleanup assertions tied to a descendant
    /// known to have started, and returns false within the fixture bound.
    pub(super) async fn wait_for_fixture_file(path: &Path, within: Duration) -> bool {
        let deadline = tokio::time::Instant::now() + within;
        loop {
            if path.exists() {
                return true;
            }
            if tokio::time::Instant::now() >= deadline {
                return false;
            }
            // sleep-ok: poll the child-owned startup marker until readiness or the fixture bound.
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    /// Output activity without remote bytes cannot keep a transfer alive;
    /// the stalled child's process group must stop before it can mutate the
    /// remote path after the timeout has been reported.
    #[farhelm_testtrace::test]
    async fn transfer_capture_stall_kills_descendants_despite_output() {
        let root = tempfile::tempdir().unwrap();
        let marker = root.path().join("late-marker");
        let started = root.path().join("descendant-started");
        let script = format!(
            "sh -c 'sleep 1.2; touch {}' & echo $! > {}; printf '0\\n'; while :; do printf noise; sleep 0.02; done",
            shell_words::quote(marker.to_str().unwrap()),
            shell_words::quote(started.to_str().unwrap())
        );
        let mut command = tokio::process::Command::new("sh");
        command.args(["-c", &script]);
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        isolate_process_group(&mut command);
        let mut child = command.spawn().unwrap();
        if !wait_for_fixture_file(&started, Duration::from_secs(2)).await {
            terminate_child(&mut child).await;
            panic!("descendant startup marker was absent before the fixture deadline");
        }
        let descendant_pid: i32 = std::fs::read_to_string(&started)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        // SAFETY: kill(pid, 0) only checks whether the fixture's child exists.
        if unsafe { libc::kill(descendant_pid, 0) } != 0 {
            terminate_child(&mut child).await;
            panic!("the descendant exited before the stall observation");
        }
        let failure =
            capture_transfer_child(child, 10, Duration::from_millis(300), None, None, None)
                .await
                .expect_err("pipe noise cannot renew a stalled transfer");
        assert!(failure.context.contains("stalled"), "{failure:?}");
        // sleep-ok: let a surviving descendant reach its delayed marker write.
        tokio::time::sleep(Duration::from_millis(1300)).await;
        assert!(
            !marker.exists(),
            "the timed-out child left a mutating descendant"
        );
    }

    /// Probe diagnostics stop retaining bytes at the cap but keep draining,
    /// so an oversized producer reaches EOF and a later marker is observed.
    #[farhelm_testtrace::test]
    async fn oversized_probe_stderr_never_blocks_its_producer() {
        let (mut producer, consumer) = tokio::io::duplex(1024);
        let bytes = vec![b'x'; MAX_CHILD_STREAM_BYTES + 4096];
        let writer = tokio::spawn(async move {
            producer.write_all(&bytes).await.unwrap();
            producer.write_all(b"\n").await.unwrap();
            producer
                .write_all(REMOTE_PROBE_MARKER.as_bytes())
                .await
                .unwrap();
            producer.write_all(b"\n").await.unwrap();
            producer.shutdown().await.unwrap();
        });
        let (signal, mut failures) = tokio::sync::mpsc::unbounded_channel();
        let drained =
            tokio::time::timeout(Duration::from_secs(2), drain_probe_stderr(consumer, signal))
                .await
                .expect("the bounded reader must continue draining to EOF");
        tokio::time::timeout(Duration::from_secs(2), writer)
            .await
            .expect("the oversized producer must finish")
            .unwrap();
        assert_eq!(drained.prefix.len(), MAX_CHILD_STREAM_BYTES);
        assert!(drained.command_started);
        assert!(failures.try_recv().is_err());
    }

    /// Silent command failures still identify whether the host returned an
    /// exit code or was terminated by a signal.
    #[farhelm_testtrace::test]
    async fn required_shell_diagnostics_always_include_termination_status() {
        let root = tempfile::tempdir().unwrap();
        let backend = test_system_backend(root.path());
        let exited = backend
            .require_shell(&ProvisioningTarget::Local, "exit 7", "silent failure")
            .await
            .expect_err("the nonzero shell must fail");
        assert!(exited.rendered().contains("exit status 7"));

        #[cfg(unix)]
        {
            let signalled = backend
                .require_shell(
                    &ProvisioningTarget::Local,
                    "kill -TERM $$",
                    "signal failure",
                )
                .await
                .expect_err("the signalled shell must fail");
            assert!(signalled.rendered().contains("terminated by signal 15"));
        }
    }

    /// Reach parsing does NOT gate on the distro ID: it refuses only the
    /// capabilities that actually matter (malformed fields, an
    /// unsupported architecture, an unusable systemd user manager), and
    /// carries whatever ID it saw — including none at all — into `Reach`
    /// for the confirmation plan to name. Distros other than Ubuntu used
    /// to be sent to the manual path outright; this test used to assert
    /// that for `debian` and now asserts the opposite, which is the point
    /// of this change (see the workspace's centos-gate task).
    ///
    /// Every refusal except the one for a missing user manager still says to
    /// run the supervisor by hand. There that advice would lead to a host
    /// that refuses every session (R-5TGQN), so it says what to fix instead.
    #[farhelm_testtrace::test]
    fn reach_output_parser_covers_platform_and_tool_boundaries() {
        let supported = |os: &str, arch: &str, manager: &str| {
            format!(
                "{REACH_RECORD_MARKER}\0{os}\0/home/test\0{arch}\0{manager}\0/home/test/.config/systemd/user\0"
            )
        };
        // A non-Ubuntu ID with every real capability present is supported,
        // and the ID it reported rides along unchanged for the plan to
        // display — this is the behavior the ubuntu-only gate used to
        // block.
        let ReachOutcome::Supported(debian) =
            parse_reach_output(supported("debian", "x86_64", "usable").as_bytes()).unwrap()
        else {
            panic!("a usable manager is supported regardless of distro ID")
        };
        assert_eq!(debian.distro_id, "debian");
        let ReachOutcome::Supported(centos) =
            parse_reach_output(supported("centos", "x86_64", "usable").as_bytes()).unwrap()
        else {
            panic!("a usable manager is supported regardless of distro ID")
        };
        assert_eq!(centos.distro_id, "centos");
        // No /etc/os-release at all reports an empty ID over the wire; the
        // manager check is the real requirement, so an empty ID is still
        // supported rather than refused for lack of a name to show.
        let ReachOutcome::Supported(unknown) =
            parse_reach_output(supported("", "x86_64", "usable").as_bytes()).unwrap()
        else {
            panic!("an empty distro ID is not a reason to refuse an otherwise usable host")
        };
        assert_eq!(unknown.distro_id, "");
        let refusal = |record: String| match parse_reach_output(record.as_bytes()).unwrap() {
            ReachOutcome::MacDesktopApp => panic!("Linux inspection returned desktop ownership"),
            ReachOutcome::Manual(reason) => reason,
            ReachOutcome::Supported(_) => panic!("a host this setup cannot serve was accepted"),
        };
        let no_payload = refusal(supported("ubuntu", "riscv64", "usable"));
        assert!(
            no_payload.contains("riscv64") && no_payload.contains("Run the supervisor manually"),
            "{no_payload}"
        );
        assert!(parse_reach_output(b"too\0short\0").is_err());
        let clean = supported("ubuntu", "x86_64", "usable");
        assert!(parse_reach_output(format!("shell banner{clean}").as_bytes()).is_err());
        assert!(parse_reach_output(format!("{clean}trailing output").as_bytes()).is_err());
        assert_eq!(
            refusal(supported("ubuntu", "x86_64", "unavailable")),
            "Farhelm needs a working systemd user manager on a Linux host, but this account's \
             manager didn't answer. Once `systemctl --user status` works on the host, try again."
        );
        let ReachOutcome::Supported(ubuntu) =
            parse_reach_output(supported("ubuntu", "x86_64", "usable").as_bytes()).unwrap()
        else {
            panic!("x86_64 Ubuntu with a user manager is supported")
        };
        assert_eq!(ubuntu.distro_id, "ubuntu");
        let newline_id = supported("ubuntu\nplan-step", "x86_64", "usable");
        assert!(
            parse_reach_output(newline_id.as_bytes()).is_err(),
            "a control character in the host claim must remain malformed output"
        );
        let oversized_id = supported(&"x".repeat(65), "x86_64", "usable");
        assert!(
            parse_reach_output(oversized_id.as_bytes()).is_err(),
            "an oversized host claim must remain malformed output"
        );
        let ReachOutcome::Supported(aarch64) =
            parse_reach_output(supported("ubuntu", "aarch64", "usable").as_bytes()).unwrap()
        else {
            panic!("aarch64 Ubuntu with a user manager is supported")
        };
        assert_eq!(aarch64.arch, PayloadTarget::LinuxAarch64);
        assert_eq!(
            aarch64.user_unit_dir,
            PathBuf::from("/home/test/.config/systemd/user")
        );
        let relative_config = refusal(supported("ubuntu", "x86_64", "unsupported-xdg"));
        assert!(
            relative_config.contains("XDG_CONFIG_HOME")
                && relative_config.contains("run the supervisor manually"),
            "{relative_config}"
        );
        #[cfg(unix)]
        {
            let mut non_utf8_home = format!("{REACH_RECORD_MARKER}\0ubuntu\0/home/").into_bytes();
            non_utf8_home.push(0xff);
            non_utf8_home.extend_from_slice(b"\0x86_64\0usable\0/home/test/.config/systemd/user\0");
            assert!(matches!(
                parse_reach_output(&non_utf8_home).unwrap(),
                ReachOutcome::Manual(reason)
                    if reason.contains("HOME") && reason.contains("explicit paths")
            ));
        }
    }

    /// Why this matters: GNU `install -d -m` chmods a directory that already
    /// exists, and provisioning used to run it on the user's shared
    /// directories (the systemd user-unit directory, a registered binary's
    /// bin directory, possibly `$HOME`), turning a private `0700` directory
    /// world-readable. R-AQTS5 lets provisioning enforce modes only on
    /// directories dedicated to Farhelm. For both executor branches (the
    /// remote one's shell command runs locally here): an existing shared
    /// directory keeps its mode, a missing one is created with the plan's
    /// mode, and a dedicated directory is still repaired to its mode.
    #[farhelm_testtrace::test]
    async fn ensure_directories_leaves_existing_shared_directories_alone() {
        use std::os::unix::fs::PermissionsExt;
        let mode_of = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o7777;
        let local = ProvisioningTarget::Local;
        let remote = ProvisioningTarget::ssh("scripted.example");
        for target in [local, remote] {
            let root = tempfile::tempdir().unwrap();
            let backend = SystemBackend {
                control_dir: root.path().to_path_buf(),
                linger: LingerBehavior::Simulated(Ok(())),
                launcher: Arc::new(ScriptedTransferLauncher {
                    temporary: root.path().join("unused"),
                    bytes: "",
                    exit_status: 0,
                    edit: None,
                }),
                runtime_units: false,
                one_shot: false,
                helm_store: None,
                fail_before_rename: false,
            };
            let shared_existing = root.path().join("home");
            let shared_missing = root.path().join("units/systemd/user");
            let dedicated = root.path().join("lib");
            std::fs::create_dir(&shared_existing).unwrap();
            std::fs::set_permissions(&shared_existing, std::fs::Permissions::from_mode(0o700))
                .unwrap();
            std::fs::create_dir(&dedicated).unwrap();
            std::fs::set_permissions(&dedicated, std::fs::Permissions::from_mode(0o700)).unwrap();
            // Premises: a restrictive shared directory, a dedicated one whose
            // mode is wrong, and a shared one that does not exist yet.
            assert_eq!(mode_of(&shared_existing), 0o700);
            assert_eq!(mode_of(&dedicated), 0o700);
            assert!(!shared_missing.exists());
            backend
                .ensure_directories(
                    &target,
                    &[
                        DirectorySpec {
                            path: dedicated.clone(),
                            mode: 0o755,
                            shared: false,
                        },
                        DirectorySpec {
                            path: shared_existing.clone(),
                            mode: 0o755,
                            shared: true,
                        },
                        DirectorySpec {
                            path: shared_missing.clone(),
                            mode: 0o755,
                            shared: true,
                        },
                    ],
                )
                .await
                .unwrap();
            assert_eq!(mode_of(&shared_existing), 0o700, "{target:?}: shared kept");
            assert_eq!(mode_of(&shared_missing), 0o755, "{target:?}: created");
            assert_eq!(mode_of(&dedicated), 0o755, "{target:?}: dedicated repaired");
        }
    }

    /// The reach check finds the user unit directory under an
    /// `XDG_CONFIG_HOME` whose path contains a space, reading it from
    /// `busctl`, and refuses clearly when only `show-environment`'s escaped
    /// form is available.
    ///
    /// Why it matters: systemd 255 prints such a value as `$'…'`, and the
    /// check used to read it with `sed`, so the host was refused with a false
    /// "relative XDG_CONFIG_HOME" reason, or its units looked for in the
    /// wrong place. Specified: with busctl answering, a supported host
    /// reports the spaced unit directory; with busctl failing, the refusal
    /// names the escaped form instead of calling the path relative.
    #[farhelm_testtrace::test]
    async fn reach_check_reads_a_spaced_config_dir_through_busctl() {
        let root = tempfile::tempdir().unwrap();
        let home = root.path().join("home");
        let bin = root.path().join("bin");
        let config = root.path().join("my config");
        let unit_dir = config.join("systemd/user");
        tokio::fs::create_dir_all(&home).await.unwrap();
        tokio::fs::create_dir_all(&unit_dir).await.unwrap();
        tokio::fs::create_dir_all(&bin).await.unwrap();
        let config_text = config.to_str().unwrap();
        write_fake_tool(
            &bin,
            "systemctl",
            &format!("printf '%s\\n' \"XDG_CONFIG_HOME=$'{config_text}'\" PATH=/usr/bin"),
        )
        .await;
        // Pretty JSON as busctl prints it, with an unrelated secret and a
        // value far past the 64 KiB host-output cap ahead of the one entry
        // the check needs: only that entry may leave the host.
        let environment = tempfile::NamedTempFile::new_in(root.path()).unwrap();
        std::fs::write(
            environment.path(),
            serde_json::to_string_pretty(&serde_json::json!({
                "type": "as",
                "data": [
                    "API_TOKEN=sentinel-secret-value",
                    format!("BIG={}", "x".repeat(70 * 1024)),
                    format!("XDG_CONFIG_HOME={config_text}"),
                ],
            }))
            .unwrap(),
        )
        .unwrap();
        write_fake_tool(
            &bin,
            "busctl",
            &format!("cat '{}'", environment.path().display()),
        )
        .await;
        let backend = SystemBackend {
            control_dir: root.path().to_path_buf(),
            linger: LingerBehavior::Simulated(Ok(())),
            launcher: Arc::new(FixtureHomeLauncher {
                home,
                bin: bin.clone(),
            }),
            runtime_units: false,
            one_shot: false,
            helm_store: None,
            fail_before_rename: false,
        };
        let target = ProbeTarget {
            transport: ProvisioningTarget::ssh("scripted.example"),
            probe_farhelm: PathBuf::from("farhelm"),
            probe_state_dir: None,
        };

        let ReachOutcome::Supported(reach) = backend.inspect(&target).await.unwrap() else {
            panic!("a spaced config directory read through busctl must be supported");
        };
        assert_eq!(reach.user_unit_dir, unit_dir);

        write_fake_tool(&bin, "busctl", "exit 1").await;
        let ReachOutcome::Manual(reason) = backend.inspect(&target).await.unwrap() else {
            panic!("an escaped value with no busctl must fall back to manual setup");
        };
        assert!(reason.contains("escaped form"), "{reason}");
    }

    /// A malformed environment record is reported without its contents.
    ///
    /// Why it matters: the record is host output drawn from the systemd user
    /// manager's environment, which can hold credentials, and this failure
    /// is rendered into the hosts panel. Specified: an unknown source tag
    /// and an unparsable value line, each carrying a sentinel, fail with a
    /// diagnostic that does not contain it.
    #[farhelm_testtrace::test]
    fn a_malformed_environment_record_does_not_echo_its_contents() {
        for record in [
            b"banner sentinel-secret-value\0\0".as_slice(),
            b"busctl\0API_TOKEN=sentinel-secret-value\0".as_slice(),
        ] {
            let error = manager_unit_dir_from_probe(record).expect_err("malformed");
            assert!(
                !error.rendered().contains("sentinel-secret-value"),
                "{}",
                error.rendered()
            );
        }
    }

    /// Why this matters: every uninstall guard reads its facts from this
    /// parser, and a field read out of step would hand one path's flags to
    /// the next: a symlinked lib directory could pass as a plain one, and
    /// `rm -rf` would remove only the link.
    ///
    /// Spec: per asked path, then for the default state directory and the
    /// unit's fragment, the output carries an existence flag, a symlink
    /// flag, a real-directory flag, a canonical path (empty when unresolved),
    /// that path before home normalization, and an inside-the-removed-folder
    /// flag, NUL-terminated. A dangling
    /// link parses as existing, a symlink, and unresolved; an empty fragment
    /// parses as no fragment, and an empty folder of the running supervisor
    /// as an unknown one. Mount points follow, ended by an empty field.
    /// A flag other than `0` or `1`, a missing field, or a field left over is
    /// malformed, which is how output in the older two-field shape is
    /// rejected rather than misread.
    #[test]
    fn uninstall_inspection_parses_symlink_flags_per_path() {
        let unit = Path::new("/h/.config/systemd/user/farhelm-supervisor.service");
        let lib = Path::new("/h/.local/lib/farhelm");
        let encode = |fields: &[&str]| {
            fields
                .iter()
                .map(|field| format!("{field}\0"))
                .collect::<String>()
        };
        let mut fields = vec![
            // The unit file: present, not a link, resolved to itself
            // after its alias spelling was respelled to the home.
            "1",
            "0",
            "0",
            "/h/.config/systemd/user/farhelm-supervisor.service",
            "/a/.config/systemd/user/farhelm-supervisor.service",
            // Not inside the folder uninstall would remove.
            "0",
            // The lib directory: a dangling link the host cannot resolve.
            "1",
            "1",
            "0",
            "",
            "",
            "0",
            // The default state directory's name, then its six fields,
            // the last saying the host found it inside the removed folder.
            "/h/.local/state/farhelm",
            "1",
            "0",
            "1",
            "/h/.local/state/farhelm",
            "/h/.local/state/farhelm",
            "1",
            // The unit's state and (empty) fragment path, then
            // the placeholder fields for no fragment.
            "active",
            "",
            "0",
            "0",
            "0",
            "",
            "",
            "0",
            // The folder of the service's running supervisor, reached
            // through the home's other name.
            "/a/.local/state/farhelm",
            "1",
            "0",
            "1",
            "/h/.local/state/farhelm",
            "/a/.local/state/farhelm",
            "0",
            // The mount points, then the empty field ending them.
            "/",
            "/h/.local/lib/farhelm/home",
            "",
        ];
        let output = encode(&fields);

        let inspection = parse_uninstall_inspection(output.as_bytes(), &[unit, lib])
            .expect("well-formed output");
        assert_eq!(
            inspection.paths[0],
            HostPath {
                path: unit.to_path_buf(),
                exists: true,
                symlink: false,
                dir: false,
                canonical: Some(unit.to_path_buf()),
                raw: Some(PathBuf::from(
                    "/a/.config/systemd/user/farhelm-supervisor.service"
                )),
                under_removed: false,
            }
        );
        assert_eq!(
            inspection.paths[1],
            HostPath {
                path: lib.to_path_buf(),
                exists: true,
                symlink: true,
                dir: false,
                canonical: None,
                raw: None,
                under_removed: false,
            }
        );
        assert!(!inspection.default_state_dir.symlink);
        assert!(inspection.default_state_dir.under_removed);
        assert_eq!(inspection.unit_fragment, None);
        assert_eq!(
            inspection.running_state_dir,
            Some(HostPath {
                path: PathBuf::from("/a/.local/state/farhelm"),
                exists: true,
                symlink: false,
                dir: true,
                canonical: Some(PathBuf::from("/h/.local/state/farhelm")),
                raw: Some(PathBuf::from("/a/.local/state/farhelm")),
                under_removed: false,
            })
        );
        assert_eq!(
            inspection.mounts,
            [Path::new("/"), Path::new("/h/.local/lib/farhelm/home")]
        );

        // A service without a running supervisor, or one whose folder the
        // host could not read.
        let mut unknown = fields.clone();
        let folder = unknown
            .iter()
            .position(|field| *field == "/a/.local/state/farhelm")
            .unwrap();
        unknown.splice(folder..folder + 7, ["", "0", "0", "0", "", "", "0"]);
        let unknown = parse_uninstall_inspection(encode(&unknown).as_bytes(), &[unit, lib])
            .expect("well-formed output");
        assert_eq!(unknown.running_state_dir, None);

        // Reject a malformed unit file directory flag, then a malformed
        // lib directory symlink flag. Each has its own position on the wire.
        fields[2] = "2";
        assert!(parse_uninstall_inspection(encode(&fields).as_bytes(), &[unit, lib]).is_none());
        fields[2] = "0";
        fields[7] = "2";
        assert_eq!(
            parse_uninstall_inspection(encode(&fields).as_bytes(), &[unit, lib]),
            None
        );
        let two_fields = encode(&[
            "1",
            "/h/.config/systemd/user/farhelm-supervisor.service",
            "1",
            "",
            "/h/.local/state/farhelm",
            "1",
            "/h/.local/state/farhelm",
            "active",
            "",
            "0",
            "",
        ]);
        assert_eq!(
            parse_uninstall_inspection(two_fields.as_bytes(), &[unit, lib]),
            None
        );
        let trailing = format!("{output}extra\0");
        assert_eq!(
            parse_uninstall_inspection(trailing.as_bytes(), &[unit, lib]),
            None
        );
    }

    /// A state directory with no terminal hosts must let uninstall finish
    /// without a `farhelm`, regardless of the host's supported stat
    /// implementation. Permission and I/O diagnostics must still retain the
    /// host: a failed lookup does not establish that its hosts are gone.
    /// Execute the real stop script with controlled stat output and a
    /// deliberately absent `farhelm`, so neither a real `hosts` directory nor
    /// an installed program can hide a mistaken refusal or an overly broad
    /// absence match.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn uninstall_stop_accepts_only_known_missing_hosts_diagnostics() {
        let root = tempfile::tempdir().unwrap();
        let home = root.path().join("home");
        let bin = root.path().join("bin");
        tokio::fs::create_dir_all(&home).await.unwrap();
        tokio::fs::create_dir_all(&bin).await.unwrap();
        write_fake_tool(&bin, "systemctl", "printf 'inactive\\n'").await;
        let system = SystemBackend {
            control_dir: root.path().to_path_buf(),
            linger: LingerBehavior::Simulated(Ok(())),
            launcher: Arc::new(FixtureHomeLauncher {
                home,
                bin: bin.clone(),
            }),
            runtime_units: false,
            one_shot: false,
            helm_store: None,
            fail_before_rename: false,
        };
        let target = ProvisioningTarget::ssh("scripted.example");
        let state = root.path().join("missing-state");
        let farhelm = root.path().join("removed-farhelm");
        assert!(
            !state.exists() && !farhelm.exists(),
            "fixture starts without state or farhelm"
        );
        for (diagnostic, absent) in [
            ("stat: cannot stat 'hosts': No such file or directory", true),
            (
                "stat: cannot stat 'hosts': No such file or directory (os error 2)",
                true,
            ),
            ("stat: can't stat 'hosts': No such file or directory", true),
            (
                "stat: cannot stat 'No such file or directory': Permission denied (os error 13)",
                false,
            ),
            (
                "stat: cannot stat 'hosts': Input/output error (os error 5)",
                false,
            ),
        ] {
            write_fake_tool(&bin, "stat", &fake_stat(diagnostic)).await;
            let result = system
                .stop(&target, "farhelm-supervisor.service", &farhelm, &state)
                .await;
            if absent {
                assert!(
                    matches!(result.unwrap(), ActionOutcome::Skipped(_)),
                    "{diagnostic}"
                );
            } else {
                let failure = result.expect_err("non-absence lookup failure must refuse");
                assert!(
                    failure.rendered().contains(diagnostic),
                    "{}",
                    failure.rendered()
                );
            }
        }
    }

    /// A failed lookup of `agents` that is not its absence fails the step
    /// before `stop-terminal-hosts` runs, even with `hosts` present.
    ///
    /// Why: the stop's exit status 0 is the only proof that every host
    /// ended, and the step decides which directories the command covers from
    /// these lookups. A lookup that failed for another reason (permission,
    /// I/O) says nothing about whether agent hosts run there, so the step
    /// must refuse rather than run the command on a partial picture and then
    /// clean up as if it had covered everything (R-D5CQS). Spec, on the real
    /// stop script with stand-in `systemctl`, `stat` and `farhelm`: with
    /// `stat` answering "directory" for `hosts` and a permission error for
    /// `agents`, the step fails with that diagnostic and the stand-in
    /// `farhelm` never runs.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn a_failed_agents_lookup_fails_before_the_host_stop_runs() {
        let root = tempfile::tempdir().unwrap();
        let home = root.path().join("home");
        let bin = root.path().join("bin");
        let lib = root.path().join("lib");
        for dir in [&home, &bin, &lib] {
            tokio::fs::create_dir_all(dir).await.unwrap();
        }
        let log = root.path().join("calls.log");
        write_fake_tool(&bin, "systemctl", "printf 'inactive\\n'").await;
        let denied = "stat: cannot stat 'agents': Permission denied";
        write_fake_tool(
            &bin,
            "stat",
            &format!(
                "case \"$*\" in */agents) printf '%s\\n' {denied} >&2; exit 1 ;; \
                 *) printf 'directory\\n' ;; esac",
                denied = shell_words::quote(denied),
            ),
        )
        .await;
        write_fake_tool(
            &lib,
            "farhelm",
            &format!(
                "printf 'farhelm %s\\n' \"$*\" >> {log}",
                log = shell_words::quote(log.to_str().unwrap()),
            ),
        )
        .await;
        let system = SystemBackend {
            control_dir: root.path().to_path_buf(),
            linger: LingerBehavior::Simulated(Ok(())),
            launcher: Arc::new(FixtureHomeLauncher { home, bin }),
            runtime_units: false,
            one_shot: false,
            helm_store: None,
            fail_before_rename: false,
        };
        let target = ProvisioningTarget::ssh("scripted.example");
        let result = system
            .stop(
                &target,
                "farhelm-supervisor.service",
                &lib.join("farhelm"),
                &root.path().join("state"),
            )
            .await;
        let failure = result.expect_err("a denied agents lookup must refuse");
        assert!(
            failure.rendered().contains(denied),
            "{}",
            failure.rendered()
        );
        let calls = tokio::fs::read_to_string(&log).await.unwrap_or_default();
        assert!(calls.is_empty(), "the host stop ran: {calls}");
    }

    /// A stand-in `stat` for the stop script, whose only lookups with no
    /// socket directory present are the state directory's `hosts` and
    /// `agents`. Every lookup fails with `answer`.
    #[cfg(target_os = "linux")]
    fn fake_stat(answer: &str) -> String {
        format!(
            "printf '%s\\n' {answer} >&2\n\
             exit 1",
            answer = shell_words::quote(answer),
        )
    }

    /// Why this matters: terminal and agent hosts outlive their supervisor
    /// by design, so a remote uninstall must end them itself. It must never
    /// pass over hosts it could not confirm stopped, and a retry after the
    /// lib removal, which deletes the `farhelm` that stops them, must still
    /// finish. The step runs the installed `farhelm`'s stop command, whose
    /// exit status 0 is the only proof (R-MAH6H); an older `farhelm` that
    /// lacks the command answers 2, which must not read as success. An empty
    /// `hosts` still runs the command: the command's contract has callers
    /// decide by whether `hosts` or `agents` exists and judges their
    /// contents itself. A state directory that only ever held agent hosts
    /// has no `hosts`, which is why `agents` alone must trigger the stop.
    ///
    /// Spec, on the real stop script with stand-in `systemctl` and
    /// `farhelm`:
    /// - With no `hosts` in the state directory, `farhelm` never runs.
    /// - Whenever `hosts` exists, empty included,
    ///   `farhelm internal stop-terminal-hosts --state-dir <state>` runs,
    ///   after the unit stop.
    /// - After its exit status 0 the step removes the socket files left in
    ///   `hosts` and then `hosts`, so a retry, with or without the `farhelm`,
    ///   finds nothing and skips.
    /// - Any other status (1, 2) fails the step with the command's own
    ///   lines and a summary naming the socket directory.
    /// - After a 0, an entry in `hosts` that is not a socket (a file, a
    ///   symlink), a socket that cannot be removed, or a `hosts` that cannot
    ///   be listed fails the step, naming what is left, with `hosts` kept.
    /// - A `hosts` whose `farhelm` is gone fails with a way to end the hosts
    ///   by hand, and a `hosts` that is not a directory (a symlink) is left
    ///   to the command to judge.
    /// - An `agents` directory alone (no `hosts`), which holds agent hosts,
    ///   runs the same command, its failure names `agents` as where agent
    ///   hosts may still run, after its 0 the step removes its leftover
    ///   socket and `agents` itself, and with the `farhelm` gone it fails
    ///   saying agent hosts may still be running there (R-D9RM5, R-8TA7N).
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn uninstall_stop_runs_the_host_stop_whenever_a_host_directory_exists() {
        let root = tempfile::tempdir().unwrap();
        let home = root.path().join("home");
        let bin = root.path().join("bin");
        let lib = root.path().join("lib");
        let state = root.path().join("state");
        for dir in [&home, &bin, &lib, &state] {
            tokio::fs::create_dir_all(dir).await.unwrap();
        }
        let log = root.path().join("calls.log");
        let quoted_log = shell_words::quote(log.to_str().unwrap()).into_owned();
        // The stand-in systemctl reports the unit's state from a file, and a
        // stop logs itself and makes the unit inactive, so the log shows
        // whether the hosts were stopped after the unit.
        let unit_state = root.path().join("unit-state");
        write_fake_tool(
            &bin,
            "systemctl",
            &format!(
                "case \"$*\" in *'show -p ActiveState'*) cat {unit_state} ;; \
                 *' stop '*) printf 'systemctl stop\\n' >> {quoted_log}; \
                 printf 'inactive\\n' > {unit_state} ;; esac",
                unit_state = shell_words::quote(unit_state.to_str().unwrap()),
            ),
        )
        .await;
        tokio::fs::write(&unit_state, "inactive\n").await.unwrap();
        // The stand-in farhelm logs its arguments, prints what the fixture
        // gives it on stderr, and exits with the fixture's status.
        let answer = root.path().join("farhelm-answer");
        let status = root.path().join("farhelm-status");
        write_fake_tool(
            &lib,
            "farhelm",
            &format!(
                "printf 'farhelm %s\\n' \"$*\" >> {quoted_log}\n\
                 cat {answer} >&2\n\
                 exit \"$(cat {status})\"",
                answer = shell_words::quote(answer.to_str().unwrap()),
                status = shell_words::quote(status.to_str().unwrap()),
            ),
        )
        .await;
        let farhelm = lib.join("farhelm");
        let removed_farhelm = root.path().join("removed-farhelm");
        let system = SystemBackend {
            control_dir: root.path().to_path_buf(),
            linger: LingerBehavior::Simulated(Ok(())),
            launcher: Arc::new(FixtureHomeLauncher { home, bin }),
            runtime_units: false,
            one_shot: false,
            helm_store: None,
            fail_before_rename: false,
        };
        let target = ProvisioningTarget::ssh("scripted.example");
        let stop = |farhelm: &Path| {
            let (system, target, state) = (&system, &target, &state);
            let farhelm = farhelm.to_path_buf();
            async move {
                system
                    .stop(target, "farhelm-supervisor.service", &farhelm, state)
                    .await
            }
        };
        let calls = || async {
            let calls = tokio::fs::read_to_string(&log).await.unwrap_or_default();
            tokio::fs::remove_file(&log).await.ok();
            calls
        };
        let answer_with = |code: i32, stderr: &'static str| {
            let (answer, status) = (&answer, &status);
            async move {
                tokio::fs::write(status, code.to_string()).await.unwrap();
                tokio::fs::write(answer, stderr).await.unwrap();
            }
        };
        let hosts = state.join("hosts");
        let dead_socket = hosts.join("a1b2c3d4");
        // A socket file nothing serves, as a host that is gone leaves.
        let bind_dead_socket = || {
            drop(std::os::unix::net::UnixListener::bind(&dead_socket).unwrap());
        };
        let host_stop = format!(
            "farhelm internal stop-terminal-hosts --state-dir {}\n",
            state.display()
        );
        // Root reads and writes directories whatever their mode, so the
        // permission cases cannot establish their premise there.
        // SAFETY: geteuid has no preconditions and cannot fail.
        let root_user = unsafe { libc::geteuid() } == 0;

        // No `hosts`: nothing runs and the step is already done.
        answer_with(0, "").await;
        assert!(matches!(
            stop(&farhelm).await.unwrap(),
            ActionOutcome::Skipped(_)
        ));
        assert_eq!(calls().await, "", "no hosts directory runs no farhelm");

        // An empty `hosts` under a running unit: the unit stops first, then
        // the command runs, and `hosts` is gone afterwards.
        tokio::fs::create_dir(&hosts).await.unwrap();
        tokio::fs::write(&unit_state, "active\n").await.unwrap();
        assert!(matches!(
            stop(&farhelm).await.unwrap(),
            ActionOutcome::Completed
        ));
        assert_eq!(
            calls().await,
            format!("systemctl stop\n{host_stop}"),
            "the hosts are stopped after the unit"
        );
        assert!(!hosts.exists(), "a confirmed stop removes the empty hosts");
        // The retry after the lib removal, and one before it, find nothing.
        for retry in [&farhelm, &removed_farhelm] {
            assert!(matches!(
                stop(retry).await.unwrap(),
                ActionOutcome::Skipped(_)
            ));
        }
        assert_eq!(calls().await, "", "a retry with no hosts runs nothing");

        // A socket file the command left: removed after its 0, with `hosts`.
        tokio::fs::create_dir(&hosts).await.unwrap();
        bind_dead_socket();
        assert!(matches!(
            stop(&farhelm).await.unwrap(),
            ActionOutcome::Completed
        ));
        assert_eq!(calls().await, host_stop);
        assert!(!hosts.exists(), "the leftover socket and hosts are removed");

        // Only 0 counts: 1 and 2 fail the step, keeping `hosts`.
        tokio::fs::create_dir(&hosts).await.unwrap();
        bind_dead_socket();
        for code in [1, 2] {
            answer_with(
                code,
                "farhelm internal stop-terminal-hosts: terminal host a1b2c3d4: could not confirm it stopped\n",
            )
            .await;
            let failure = stop(&farhelm)
                .await
                .expect_err("only exit status 0 confirms the hosts stopped");
            let rendered = failure.rendered();
            assert!(
                rendered.contains("could not confirm it stopped"),
                "{rendered}"
            );
            assert!(
                rendered.contains(&format!(
                    "exited with status {code}; terminal hosts in {} may still be running",
                    hosts.display()
                )),
                "{rendered}"
            );
            assert_eq!(calls().await, host_stop, "a failed host stop ends the step");
            assert!(dead_socket.exists(), "a failed stop leaves hosts as it was");
        }
        answer_with(0, "").await;

        // After a 0, what is not a socket is not removed, and fails the step
        // naming it, while the farhelm is still there for the retry.
        let stray_file = hosts.join("not-a-socket");
        let stray_link = hosts.join("a-link");
        tokio::fs::write(&stray_file, b"").await.unwrap();
        tokio::fs::symlink(&state, &stray_link).await.unwrap();
        let failure = stop(&farhelm)
            .await
            .expect_err("entries that are not sockets keep hosts");
        let rendered = failure.rendered();
        assert!(rendered.contains("not terminal host sockets"), "{rendered}");
        assert!(
            rendered.contains(stray_file.to_str().unwrap())
                && rendered.contains(stray_link.to_str().unwrap()),
            "{rendered}"
        );
        assert_eq!(calls().await, host_stop);
        assert!(stray_file.exists() && dead_socket.exists());
        tokio::fs::remove_file(&stray_file).await.unwrap();
        tokio::fs::remove_file(&stray_link).await.unwrap();

        if root_user {
            eprintln!(
                "SKIPPED unremovable and unreadable hosts subcases: root bypasses directory modes"
            );
        } else {
            // A socket that cannot be removed fails the step, naming it.
            set_mode(&hosts, 0o500).await.unwrap();
            let failure = stop(&farhelm)
                .await
                .expect_err("a socket that cannot be removed keeps hosts");
            set_mode(&hosts, 0o700).await.unwrap();
            let rendered = failure.rendered();
            assert!(rendered.contains("could not be removed"), "{rendered}");
            assert!(rendered.contains("a1b2c3d4"), "{rendered}");
            assert_eq!(calls().await, host_stop);
            assert!(dead_socket.exists());

            // A `hosts` that cannot be listed is never read as empty.
            set_mode(&hosts, 0o000).await.unwrap();
            let result = stop(&farhelm).await;
            set_mode(&hosts, 0o700).await.unwrap();
            let failure = result.expect_err("an unreadable hosts keeps the host listed");
            assert!(
                failure.rendered().contains("Permission denied"),
                "{}",
                failure.rendered()
            );
            assert_eq!(calls().await, host_stop);
            assert!(dead_socket.exists());
        }

        // `hosts` with its farhelm gone: hosts may run, and the step says how
        // to end them by hand.
        let failure = stop(&removed_farhelm)
            .await
            .expect_err("a missing farhelm cannot confirm a host stopped");
        let rendered = failure.rendered();
        assert!(
            rendered.contains("terminal hosts may still be running")
                && rendered.contains("end every process whose command line names a socket in")
                && rendered.contains(hosts.to_str().unwrap()),
            "{rendered}"
        );
        assert_eq!(calls().await, "", "the missing farhelm is not run");

        // A `hosts` that is a symlink is not judged here: the command, which
        // refuses one, is asked.
        tokio::fs::remove_dir_all(&hosts).await.unwrap();
        let elsewhere = root.path().join("elsewhere");
        tokio::fs::create_dir(&elsewhere).await.unwrap();
        tokio::fs::symlink(&elsewhere, &hosts).await.unwrap();
        answer_with(1, "farhelm internal stop-terminal-hosts: not a directory\n").await;
        stop(&farhelm)
            .await
            .expect_err("the command's refusal fails the step");
        assert_eq!(calls().await, host_stop);
        tokio::fs::remove_file(&hosts).await.unwrap();

        // An `agents` alone runs the command too: agent hosts with no
        // terminal host beside them must not be left running.
        let agents = state.join("agents");
        tokio::fs::create_dir(&agents).await.unwrap();
        drop(std::os::unix::net::UnixListener::bind(agents.join("e5f6g7h2")).unwrap());
        answer_with(1, "").await;
        let failure = stop(&farhelm)
            .await
            .expect_err("only exit status 0 confirms the agent hosts stopped");
        let rendered = failure.rendered();
        assert!(
            rendered.contains(&format!(
                "exited with status 1; agent hosts in {} may still be running",
                agents.display()
            )),
            "{rendered}"
        );
        assert_eq!(calls().await, host_stop);
        let failure = stop(&removed_farhelm)
            .await
            .expect_err("a missing farhelm cannot confirm an agent host stopped");
        let rendered = failure.rendered();
        assert!(
            rendered.contains(&format!(
                "agent hosts may still be running: {} exists",
                agents.display()
            )),
            "{rendered}"
        );
        assert_eq!(calls().await, "", "the missing farhelm is not run");
        answer_with(0, "").await;
        assert!(matches!(
            stop(&farhelm).await.unwrap(),
            ActionOutcome::Completed
        ));
        assert_eq!(calls().await, host_stop);
        assert!(
            !agents.exists(),
            "the leftover socket and agents are removed"
        );
        assert!(matches!(
            stop(&removed_farhelm).await.unwrap(),
            ActionOutcome::Skipped(_)
        ));
    }

    /// A second spelling of a fixture home that `readlink -f` deliberately
    /// leaves intact, while the shell's `-ef` still observes real identity.
    ///
    /// The layout follows the fictional `/home/alex` and `/srv/accounts/a1`
    /// example under a private root. A symlink plus the fake readlink models
    /// the two spellings of a bind mount without requiring mount privileges.
    /// It does not model divergent child mounts under a non-recursive bind.
    #[cfg(target_os = "linux")]
    struct UninstallAliasFixture {
        root: tempfile::TempDir,
        home: PathBuf,
        alias: PathBuf,
        bin: PathBuf,
        unit: PathBuf,
        lib: PathBuf,
        state: PathBuf,
        fragment: PathBuf,
        /// The process number the fake systemctl gives as the unit's main
        /// process.
        main_pid: PathBuf,
        /// Stands for the running supervisor: its command line names the
        /// state directory in the alias spelling, until a test puts another
        /// in its place ([`Self::run_supervisor_on`]). Dropping it ends it.
        supervisor: StandInSupervisor,
        system: Arc<SystemBackend>,
    }

    /// A live process whose command line reads like the supervisor's. It
    /// waits on its input, so it stays until the test drops it, however long
    /// the test takes.
    #[cfg(target_os = "linux")]
    struct StandInSupervisor(std::process::Child);

    #[cfg(target_os = "linux")]
    impl StandInSupervisor {
        /// `arguments` follow the program's name, as in the unit's
        /// `ExecStart`.
        fn start(arguments: &[&std::ffi::OsStr]) -> Self {
            // The shell waits in its own builtin, so the process keeps this
            // command line.
            Self(
                std::process::Command::new("/bin/sh")
                    .args(["-c", "read -r _", "farhelm"])
                    .args(arguments)
                    .stdin(std::process::Stdio::piped())
                    .spawn()
                    .expect("start the stand-in supervisor"),
            )
        }

        /// A supervisor running on `state`, spelled exactly so.
        fn on(state: &Path) -> Self {
            Self::start(&[
                "supervisor".as_ref(),
                "run".as_ref(),
                "--state-dir".as_ref(),
                state.as_os_str(),
            ])
        }

        /// Whether the process still runs. An inspection of one that exited
        /// reports an unknown folder, whatever its command line said.
        fn alive(&mut self) -> bool {
            self.0.try_wait().unwrap().is_none()
        }
    }

    #[cfg(target_os = "linux")]
    impl Drop for StandInSupervisor {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    #[cfg(target_os = "linux")]
    impl UninstallAliasFixture {
        /// Keep every real shell command inside this fixture: systemctl is
        /// strict about inspection requests, and all paths live under root.
        async fn new() -> Self {
            let root = tempfile::tempdir().unwrap();
            let home = root.path().join("home/alex");
            let alias = root.path().join("srv/accounts/a1");
            let bin = root.path().join("bin");
            let unit = home.join(".config/systemd/user/farhelm-supervisor.service");
            let lib = home.join(".local/lib/farhelm");
            let state = home.join(".local/state/farhelm");
            for directory in [
                unit.parent().unwrap(),
                &lib,
                &state,
                &bin,
                alias.parent().unwrap(),
            ] {
                tokio::fs::create_dir_all(directory).await.unwrap();
            }
            tokio::fs::write(&unit, "[Unit]\n# fixture installation\n")
                .await
                .unwrap();
            tokio::fs::write(lib.join("farhelm"), b"fixture binary")
                .await
                .unwrap();
            tokio::fs::write(state.join("kept"), b"fixture data")
                .await
                .unwrap();
            tokio::fs::symlink(&home, &alias).await.unwrap();
            assert_same_fixture_file(&home, &alias);
            assert_ne!(home, alias);
            write_fake_tool(&bin, "readlink", "[ \"$#\" = 3 ] && [ \"$1\" = -f ] && [ \"$2\" = -- ] || exit 91\nprintf '%s\\n' \"$3\"").await;
            let fragment = root.path().join("fragment");
            tokio::fs::write(
                &fragment,
                alias
                    .join(unit.strip_prefix(&home).unwrap())
                    .as_os_str()
                    .as_encoded_bytes(),
            )
            .await
            .unwrap();
            let aliased_state = alias.join(state.strip_prefix(&home).unwrap());
            let supervisor = StandInSupervisor::on(&aliased_state);
            let main_pid = root.path().join("main-pid");
            tokio::fs::write(&main_pid, supervisor.0.id().to_string())
                .await
                .unwrap();
            write_fake_tool(&bin, "systemctl", &format!(
                "case \"$*\" in\n'--user show -p ActiveState --value -- farhelm-supervisor.service') printf 'active\\n' ;;\n'--user show -p FragmentPath --value -- farhelm-supervisor.service') cat {} ;;\n'--user show -p MainPID --value -- farhelm-supervisor.service') cat {} ;;\n*) exit 92 ;;\nesac",
                shell_path(&fragment).unwrap(),
                shell_path(&main_pid).unwrap(),
            )).await;
            let system = Arc::new(SystemBackend {
                control_dir: root.path().to_path_buf(),
                linger: LingerBehavior::Simulated(Ok(())),
                launcher: Arc::new(FixtureHomeLauncher {
                    home: home.clone(),
                    bin: bin.clone(),
                }),
                runtime_units: false,
                one_shot: false,
                helm_store: None,
                fail_before_rename: false,
            });
            Self {
                root,
                home,
                alias,
                bin,
                unit,
                lib,
                state,
                fragment,
                main_pid,
                supervisor,
                system,
            }
        }

        /// Use the production script's answer for every planning inspection.
        /// Only the peer connection and its discovery answer are simulated;
        /// they name this fixture's binary and state, never the local install.
        async fn planning_service(
            &self,
            binary: PathBuf,
            state: Option<PathBuf>,
        ) -> (Harness, HostId, Arc<FakeBackend>, Arc<ProvisioningService>) {
            let (builder, host) = FleetBuilder::new()
                .await
                .ssh(
                    "uninstall.example",
                    HostScript {
                        identity: Some(UNINSTALL_IDENTITY.to_string()),
                        ..HostScript::default()
                    },
                )
                .await;
            let harness = builder.start().await;
            harness
                .await_refreshed_as(host, UNINSTALL_IDENTITY, 0)
                .await;
            let backend = FakeBackend::absent(self.home.clone());
            *backend.probe.lock().unwrap() = None;
            *backend.repeat_probe.lock().unwrap() = Some(RepeatProbe {
                identity: Some(UNINSTALL_IDENTITY.to_string()),
                dial_farhelm: binary,
                dial_state_dir: state,
            });
            *backend.uninstall_script.lock().unwrap() = Some(Arc::clone(&self.system));
            let service = ProvisioningService::injected(
                harness.store.clone(),
                Arc::clone(&harness.manager),
                backend.clone(),
                Arc::new(FixedPayloads(self.lib.join("farhelm"))),
                PlanLayout::production(self.root.path().join("unused-local-state")),
                PathBuf::from("/test/farhelm"),
            );
            (harness, host, backend, service)
        }

        /// Query the actual inspection script under the fixture login, with
        /// no real SSH connection or user manager involved. The folder to
        /// remove is the fixture's lib, as planning would ask.
        async fn inspect(&self, paths: &[&Path]) -> UninstallInspection {
            self.system
                .inspect_uninstall(
                    &ProvisioningTarget::ssh("scripted.example"),
                    "farhelm-supervisor.service",
                    None,
                    paths,
                    &self.lib,
                )
                .await
                .unwrap()
        }

        /// Make the service's supervisor run on `state`. A test that plans
        /// for a connected supervisor on another folder than the fixture's
        /// needs this: planning refuses a service whose supervisor is not the
        /// connected one (R-Y1A56) before it checks whether that folder lies
        /// inside the lib directory, which is what such a test is about.
        async fn run_supervisor_on(&mut self, state: &Path) {
            self.supervisor = StandInSupervisor::on(state);
            tokio::fs::write(&self.main_pid, self.supervisor.0.id().to_string())
                .await
                .unwrap();
        }

        /// Change only systemd's reported spelling, preserving the unit itself.
        async fn report_fragment(&self, path: &Path) {
            tokio::fs::write(&self.fragment, path.as_os_str().as_encoded_bytes())
                .await
                .unwrap();
        }
    }

    /// Assert the identity premise that text equality cannot establish.
    /// Canonicalizing alone would conceal precisely the second spelling the
    /// fake readlink leaves visible to the production script.
    #[cfg(target_os = "linux")]
    fn assert_same_fixture_file(left: &Path, right: &Path) {
        use std::os::unix::fs::MetadataExt;
        let left_metadata = std::fs::metadata(left).unwrap();
        let right_metadata = std::fs::metadata(right).unwrap();
        assert_eq!(
            (left_metadata.dev(), left_metadata.ino()),
            (right_metadata.dev(), right_metadata.ino()),
            "{} and {} must name the same fixture object",
            left.display(),
            right.display()
        );
    }

    /// Uninstall tells the service's supervisor from the connected one by the
    /// folder on the running process's command line, so the real script must
    /// find it there.
    ///
    /// Spec: the folder after `--state-dir` is reported and resolved like any
    /// other path, the home's second name included. A unit with no main
    /// process, a process that is gone, one that names no folder and one that
    /// names a relative one all give an unknown folder in an inspection that
    /// still succeeds (R-Y1A56).
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn uninstall_inspection_reads_the_running_supervisors_folder() {
        let fixture = UninstallAliasFixture::new().await;
        let running = fixture
            .inspect(&[&fixture.unit])
            .await
            .running_state_dir
            .expect("the service's process names its folder");
        assert_eq!(running.path, fixture.alias.join(".local/state/farhelm"));
        assert_eq!(running.canonical.as_ref(), Some(&fixture.state));

        let mut unnamed = StandInSupervisor::start(&["supervisor".as_ref(), "run".as_ref()]);
        let mut relative = StandInSupervisor::start(&["--state-dir".as_ref(), "state".as_ref()]);
        for (what, pid) in [
            ("no main process", 0),
            // Linux gives no process a number above 4194304.
            ("a process that is gone", 4_194_305),
            ("a process that names no folder", unnamed.0.id()),
            ("a relative folder", relative.0.id()),
        ] {
            tokio::fs::write(&fixture.main_pid, pid.to_string())
                .await
                .unwrap();
            let inspection = fixture.inspect(&[&fixture.unit]).await;
            assert_eq!(inspection.running_state_dir, None, "{what}");
            assert_eq!(inspection.unit_active_state, "active", "{what}");
        }
        // A process that had exited would give the same answer.
        assert!(unnamed.alive() && relative.alive());
    }

    /// The remote preview tells the user to delete a whole folder. Exercise
    /// the actual shell probe through planning so a link to a directory
    /// cannot qualify just because the shell follows it for `-d`.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn uninstall_only_names_real_remote_hook_folders() {
        let fixture = UninstallAliasFixture::new().await;
        let (_harness, host, _backend, service) = fixture
            .planning_service(fixture.lib.join("farhelm"), Some(fixture.state.clone()))
            .await;
        let plugin = fixture.home.join(".gemini/config/plugins/farhelm");
        let file = fixture.home.join(".grok/hooks/farhelm.json");
        std::fs::create_dir_all(plugin.parent().unwrap()).unwrap();
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, b"{}").unwrap();
        let grok = vec![(farhelm_proto::AgentKind::Grok, file)];
        std::fs::write(&plugin, b"personal").unwrap();
        assert_eq!(
            service.plan_uninstall(host).await.unwrap().plan.kept_hooks,
            grok
        );
        std::fs::remove_file(&plugin).unwrap();
        let target = fixture.home.join("another-folder");
        std::os::unix::fs::symlink(&target, &plugin).unwrap();
        assert_eq!(
            service.plan_uninstall(host).await.unwrap().plan.kept_hooks,
            grok
        );
        std::fs::create_dir(&target).unwrap();
        assert_eq!(
            service.plan_uninstall(host).await.unwrap().plan.kept_hooks,
            grok
        );
        std::fs::remove_file(&plugin).unwrap();
        std::fs::create_dir(&plugin).unwrap();
        let preview = service.plan_uninstall(host).await.unwrap();
        assert!(
            preview
                .plan
                .kept_hooks
                .contains(&(farhelm_proto::AgentKind::Antigravity, plugin))
        );
        assert!(preview.plan.kept_hooks.contains(&grok[0]));
    }

    /// A manager using the other home spelling must not strand an otherwise
    /// owned install. The real inspection normalizes the fragment, binary,
    /// explicit state, and default state; ordinary planning then accepts both
    /// unit spellings, and real removal scripts leave the data intact.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn uninstall_inspection_accepts_home_alias_for_unit_binary_and_state() {
        let fixture = UninstallAliasFixture::new().await;
        let binary = fixture.alias.join(".local/lib/farhelm/farhelm");
        let state = fixture.alias.join(".local/state/farhelm");
        let aliased_lib = fixture.alias.join(".local/lib/farhelm");
        assert_same_fixture_file(&binary, &fixture.lib.join("farhelm"));
        assert_same_fixture_file(&state, &fixture.state);
        for fragment in [
            &fixture.unit,
            &fixture
                .alias
                .join(".config/systemd/user/farhelm-supervisor.service"),
        ] {
            assert_same_fixture_file(fragment, &fixture.unit);
            fixture.report_fragment(fragment).await;
            let inspection = fixture
                .inspect(&[&fixture.unit, &fixture.lib, &state, &binary, &aliased_lib])
                .await;
            assert_eq!(
                inspection
                    .unit_fragment
                    .as_ref()
                    .unwrap()
                    .canonical
                    .as_ref(),
                Some(&fixture.unit)
            );
            assert_eq!(inspection.paths[2].canonical.as_ref(), Some(&fixture.state));
            assert_eq!(
                inspection.paths[3].canonical,
                Some(fixture.lib.join("farhelm"))
            );
            assert_eq!(inspection.paths[4].canonical.as_ref(), Some(&fixture.lib));
            // Only mounts under the asked paths are listed; the fixture has none.
            assert!(inspection.mounts.is_empty(), "{:?}", inspection.mounts);
            assert_eq!(
                inspection.default_state_dir.canonical.as_ref(),
                Some(&fixture.state)
            );
            let (_harness, host, backend, service) = fixture
                .planning_service(binary.clone(), Some(state.clone()))
                .await;
            let preview = service.plan_uninstall(host).await.unwrap();
            assert_eq!(
                step_labels(&preview.plan),
                [
                    "disable-supervisor",
                    "remove-unit",
                    "daemon-reload",
                    "stop-supervisor",
                    "remove-directory",
                    "forget-host"
                ]
            );
            assert_eq!(preview.plan.state_dir, state);
            assert_eq!(*backend.operations.lock().unwrap(), ["inspect-uninstall"]);
        }
        let (_harness, host, _backend, service) = fixture.planning_service(binary, None).await;
        assert_eq!(
            service.plan_uninstall(host).await.unwrap().plan.state_dir,
            fixture.state
        );
        let target = ProvisioningTarget::ssh("scripted.example");
        fixture
            .system
            .remove_unit(&target, &fixture.unit)
            .await
            .unwrap();
        fixture
            .system
            .remove_directory(&target, &fixture.lib)
            .await
            .unwrap();
        assert!(!fixture.unit.exists() && !fixture.lib.exists());
        assert_eq!(
            tokio::fs::read(fixture.state.join("kept")).await.unwrap(),
            b"fixture data"
        );
    }

    /// Matching a shared unit folder by identity would authorize deleting a
    /// unit other accounts use. Only a home alias may be respelled: even when
    /// both fragments are the same file, the external fragment stays external
    /// and planning retains its unit-origin refusal.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn uninstall_inspection_refuses_shared_unit_directory_alias() {
        let fixture = UninstallAliasFixture::new().await;
        let shared = fixture.root.path().join("srv/shared-units");
        tokio::fs::rename(fixture.unit.parent().unwrap(), &shared)
            .await
            .unwrap();
        tokio::fs::symlink(&shared, fixture.unit.parent().unwrap())
            .await
            .unwrap();
        let fragment = shared.join("farhelm-supervisor.service");
        assert_same_fixture_file(&fragment, &fixture.unit);
        assert_same_fixture_file(&shared, fixture.unit.parent().unwrap());
        assert!(
            !std::fs::symlink_metadata(&fixture.unit)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        fixture.report_fragment(&fragment).await;
        let inspection = fixture.inspect(&[&fixture.unit]).await;
        assert_eq!(
            inspection.unit_fragment.unwrap().canonical,
            Some(fragment.clone())
        );
        let (_harness, host, backend, service) = fixture
            .planning_service(fixture.lib.join("farhelm"), None)
            .await;
        let refusal = refusal_text(service.plan_uninstall(host).await.unwrap_err());
        assert!(
            refusal.contains(&format!(
                "is loaded from {}, not from {}",
                fragment.display(),
                fixture.unit.display()
            )),
            "{refusal}"
        );
        assert_eq!(*backend.operations.lock().unwrap(), ["inspect-uninstall"]);
        assert!(fragment.exists() && fixture.lib.exists());
    }

    /// A shared install reached through a parent link is not the lib-directory
    /// symlink case. The binary really is the planned binary by identity, but
    /// its external spelling must keep failing the binary-inside-lib check.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn uninstall_inspection_refuses_shared_install_alias() {
        let fixture = UninstallAliasFixture::new().await;
        let shared = fixture.root.path().join("opt");
        tokio::fs::rename(fixture.lib.parent().unwrap(), &shared)
            .await
            .unwrap();
        tokio::fs::symlink(&shared, fixture.lib.parent().unwrap())
            .await
            .unwrap();
        let binary = shared.join("farhelm/farhelm");
        assert_same_fixture_file(&binary, &fixture.lib.join("farhelm"));
        assert!(
            !std::fs::symlink_metadata(&fixture.lib)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        fixture.report_fragment(&fixture.unit).await;
        let inspection = fixture.inspect(&[&fixture.lib, &binary]).await;
        assert!(!inspection.paths[0].symlink);
        assert_eq!(inspection.paths[1].canonical.as_ref(), Some(&binary));
        let (_harness, host, backend, service) =
            fixture.planning_service(binary.clone(), None).await;
        let refusal = refusal_text(service.plan_uninstall(host).await.unwrap_err());
        assert!(
            refusal.contains(&format!(
                "runs {}, outside Farhelm's own directory {}",
                binary.display(),
                fixture.lib.display()
            )),
            "{refusal}"
        );
        assert_eq!(*backend.operations.lock().unwrap(), ["inspect-uninstall"]);
        assert!(binary.exists() && fixture.state.join("kept").exists());
    }

    /// Removing the planned unit leaves a hard link elsewhere loadable.
    /// Home respelling must preserve the rest of the path, so equal file
    /// identity does not turn that other unit location into an owned origin.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn uninstall_inspection_refuses_hard_linked_unit_elsewhere_in_home() {
        let fixture = UninstallAliasFixture::new().await;
        let other = fixture
            .home
            .join(".local/share/systemd/user/farhelm-supervisor.service");
        tokio::fs::create_dir_all(other.parent().unwrap())
            .await
            .unwrap();
        tokio::fs::hard_link(&fixture.unit, &other).await.unwrap();
        let fragment = fixture
            .alias
            .join(other.strip_prefix(&fixture.home).unwrap());
        assert_same_fixture_file(&fragment, &fixture.unit);
        assert_ne!(other, fixture.unit);
        fixture.report_fragment(&fragment).await;
        let inspection = fixture.inspect(&[&fixture.unit]).await;
        assert_eq!(
            inspection.unit_fragment.unwrap().canonical,
            Some(other.clone())
        );
        let (_harness, host, backend, service) = fixture
            .planning_service(fixture.lib.join("farhelm"), None)
            .await;
        let refusal = refusal_text(service.plan_uninstall(host).await.unwrap_err());
        assert!(
            refusal.contains(&format!(
                "is loaded from {}, not from {}",
                fragment.display(),
                fixture.unit.display()
            )),
            "{refusal}"
        );
        assert_eq!(*backend.operations.lock().unwrap(), ["inspect-uninstall"]);
        assert!(other.exists() && fixture.unit.exists());
    }

    /// A second spelling used to hide state inside the removable lib tree.
    /// The real script must expose that containment before planning can
    /// authorize any removal, with the ordinary data-preservation refusal.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn uninstall_inspection_refuses_home_aliased_state_inside_lib() {
        let mut fixture = UninstallAliasFixture::new().await;
        let data = fixture.lib.join("data");
        tokio::fs::create_dir(&data).await.unwrap();
        tokio::fs::write(data.join("kept"), b"nested data")
            .await
            .unwrap();
        let state = fixture.alias.join(".local/lib/farhelm/data");
        assert_same_fixture_file(&state, &data);
        assert!(!state.starts_with(&fixture.lib));
        fixture.report_fragment(&fixture.unit).await;
        fixture.run_supervisor_on(&state).await;
        let inspection = fixture.inspect(&[&fixture.lib, &state]).await;
        assert_eq!(inspection.paths[1].canonical, Some(data.clone()));
        let (_harness, host, backend, service) = fixture
            .planning_service(fixture.lib.join("farhelm"), Some(state.clone()))
            .await;
        let refusal = refusal_text(service.plan_uninstall(host).await.unwrap_err());
        assert!(
            refusal.contains(&format!(
                "data directory {} is inside {}",
                state.display(),
                fixture.lib.display()
            )),
            "{refusal}"
        );
        assert!(refusal.contains("uninstall keeps the data"), "{refusal}");
        assert_eq!(*backend.operations.lock().unwrap(), ["inspect-uninstall"]);
        assert_eq!(
            tokio::fs::read(data.join("kept")).await.unwrap(),
            b"nested data"
        );
    }

    /// Respelling one path at a time must not hide state inside the lib.
    /// Here `~/.local/lib` resolves into the alias, as a symlink into a
    /// non-recursive home bind does, so the lib is respelled to the home
    /// while a state path `-ef` cannot confirm keeps the alias spelling. A
    /// missing state stands in for the real trigger, a nested mount the bind
    /// lacks, which this fixture cannot build. The normalized spellings miss
    /// the containment; the unnormalized ones the script also reports must
    /// still make planning refuse before anything is removed.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn uninstall_inspection_refuses_state_inside_lib_in_mixed_spellings() {
        let mut fixture = UninstallAliasFixture::new().await;
        let aliased_lib = fixture
            .alias
            .join(fixture.lib.strip_prefix(&fixture.home).unwrap());
        let lib = shell_path(&fixture.lib).unwrap();
        write_fake_tool(&fixture.bin, "readlink", &format!(
            "[ \"$#\" = 3 ] && [ \"$1\" = -f ] && [ \"$2\" = -- ] || exit 91\ncase \"$3\" in\n{lib}|{lib}/*) printf '%s\\n' {alias}\"${{3#{lib}}}\" ;;\n*) printf '%s\\n' \"$3\" ;;\nesac",
            alias = shell_path(&aliased_lib).unwrap(),
        )).await;
        let state = fixture.lib.join("data");
        let aliased_state = aliased_lib.join("data");
        assert_same_fixture_file(&aliased_lib, &fixture.lib);
        assert!(!state.exists());
        fixture.report_fragment(&fixture.unit).await;
        fixture.run_supervisor_on(&state).await;
        let inspection = fixture.inspect(&[&fixture.lib, &state]).await;
        let [lib_path, state_path] = inspection.paths.as_slice() else {
            panic!("two paths asked: {inspection:?}");
        };
        assert_eq!(lib_path.canonical.as_ref(), Some(&fixture.lib));
        assert_eq!(lib_path.raw.as_ref(), Some(&aliased_lib));
        assert_eq!(state_path.canonical.as_ref(), Some(&aliased_state));
        assert_eq!(state_path.raw.as_ref(), Some(&aliased_state));
        assert!(!aliased_state.starts_with(&fixture.lib));
        let (_harness, host, backend, service) = fixture
            .planning_service(fixture.lib.join("farhelm"), Some(state.clone()))
            .await;
        let refusal = refusal_text(service.plan_uninstall(host).await.unwrap_err());
        assert!(
            refusal.contains(&format!(
                "data directory {} is inside {}",
                state.display(),
                fixture.lib.display()
            )),
            "{refusal}"
        );
        assert_eq!(*backend.operations.lock().unwrap(), ["inspect-uninstall"]);
        assert!(fixture.lib.join("farhelm").exists());
    }

    /// A home alias can hide state inside the lib from every spelling, and
    /// uninstall then deletes data it promised to keep. Here the state is
    /// registered through the alias and the lib through the home, and the
    /// state's own -ef cannot confirm the home spelling, so neither of its
    /// spellings starts with either of the lib's. A missing state stands in
    /// for the layout only this check closes, which this fixture cannot
    /// build: two binds of the home and a mount over a folder ABOVE the
    /// install folder visible through only one home path. No mount then
    /// lies under either spelling of the lib, so the mount guard (its cases
    /// in `uninstall_refuses_hosts_whose_removal_farhelm_does_not_own`)
    /// cannot see it, and the identity refusal is not redundant with it.
    /// Planning must refuse on the script's -ef walk over the state's
    /// folders, before anything is removed. An ordinary aliased state still
    /// plans, as
    /// `uninstall_inspection_accepts_home_alias_for_unit_binary_and_state`
    /// shows.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn uninstall_inspection_refuses_state_reaching_lib_through_home_alias() {
        let mut fixture = UninstallAliasFixture::new().await;
        let state = fixture.alias.join(".local/lib/farhelm/data");
        assert_same_fixture_file(&fixture.alias, &fixture.home);
        assert!(!state.exists());
        fixture.report_fragment(&fixture.unit).await;
        fixture.run_supervisor_on(&state).await;
        let inspection = fixture.inspect(&[&fixture.lib, &state]).await;
        let [lib_path, state_path] = inspection.paths.as_slice() else {
            panic!("two paths asked: {inspection:?}");
        };
        // The premise: no spelling of the state shows the containment, so
        // only the identity flag can.
        assert_eq!(lib_path.canonical.as_ref(), Some(&fixture.lib));
        assert_eq!(lib_path.raw.as_ref(), Some(&fixture.lib));
        assert_eq!(state_path.canonical.as_ref(), Some(&state));
        assert_eq!(state_path.raw.as_ref(), Some(&state));
        assert!(!state.starts_with(&fixture.lib));
        assert!(state_path.under_removed);
        let (_harness, host, backend, service) = fixture
            .planning_service(fixture.lib.join("farhelm"), Some(state.clone()))
            .await;
        let refusal = refusal_text(service.plan_uninstall(host).await.unwrap_err());
        assert!(
            refusal.contains(&format!(
                "data directory {} may be inside {}, which uninstall would remove: the data \
                 folder, or a folder above it, is that folder under another path",
                state.display(),
                fixture.lib.display()
            )),
            "{refusal}"
        );
        assert_eq!(*backend.operations.lock().unwrap(), ["inspect-uninstall"]);
        assert!(fixture.lib.join("farhelm").exists());
    }

    /// Failing to resolve HOME must disable only respelling, not inspection.
    /// Both a failing readlink and an empty answer keep the old canonical
    /// spellings and unit-origin refusal; a normal home-spelled unit still
    /// plans through the same fallback.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn uninstall_inspection_keeps_old_behavior_when_home_is_unresolvable() {
        let mut fixture = UninstallAliasFixture::new().await;
        // Without the home, the alias spelling stays another folder.
        let state = fixture.state.clone();
        fixture.run_supervisor_on(&state).await;
        let fragment = fixture
            .alias
            .join(".config/systemd/user/farhelm-supervisor.service");
        assert_same_fixture_file(&fragment, &fixture.unit);
        for failure in ["exit 1", "exit 0"] {
            write_fake_tool(
                &fixture.bin,
                "readlink",
                &format!("if [ \"$3\" = \"$HOME\" ]; then {failure}; fi\nprintf '%s\\n' \"$3\""),
            )
            .await;
            fixture.report_fragment(&fragment).await;
            let inspection = fixture.inspect(&[&fixture.unit]).await;
            assert_eq!(inspection.paths[0].canonical.as_ref(), Some(&fixture.unit));
            assert_eq!(
                inspection.unit_fragment.unwrap().canonical.as_ref(),
                Some(&fragment)
            );
            let (_harness, host, backend, service) = fixture
                .planning_service(fixture.lib.join("farhelm"), None)
                .await;
            let refusal = refusal_text(service.plan_uninstall(host).await.unwrap_err());
            assert!(refusal.contains("is loaded from"), "{failure}: {refusal}");
            fixture.report_fragment(&fixture.unit).await;
            service.plan_uninstall(host).await.unwrap();
            assert_eq!(
                *backend.operations.lock().unwrap(),
                ["inspect-uninstall", "inspect-uninstall"]
            );
        }
    }

    /// An identical ancestor is insufficient when the full rewritten path
    /// cannot be proved identical. A missing leaf directly exercises the
    /// full-path guard's rejection branch, though it cannot simulate the
    /// divergent mounted children of a real non-recursive bind.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn uninstall_inspection_does_not_respell_an_unverifiable_leaf() {
        let fixture = UninstallAliasFixture::new().await;
        let missing = fixture.alias.join("missing");
        assert_same_fixture_file(&fixture.alias, &fixture.home);
        assert!(!missing.exists() && !fixture.home.join("missing").exists());
        let inspection = fixture.inspect(&[&missing]).await;
        assert!(!inspection.paths[0].exists);
        assert_eq!(inspection.paths[0].canonical.as_ref(), Some(&missing));
    }

    /// Why this matters: UNINSTALL's host commands delete files and stop a
    /// service on someone's machine, and a retry reruns them over whatever
    /// an earlier run left. They must treat work already done as done
    /// rather than as a failure, and never run on the helm's own machine.
    ///
    /// Spec, for the real shell scripts run against fixture paths with a
    /// fake `systemctl`: `inspect_uninstall` reports each path's existence,
    /// whether the path itself is a symlink (dangling included; a path under
    /// a symlinked parent is not), and its canonical location in order (a
    /// symlink resolved to its target, with a second home spelling normalized
    /// only when the complete paths are the same file, none for one the host
    /// cannot resolve), the default state directory under the host's HOME,
    /// and the unit's run state; `remove_unit` removes a unit and skips an
    /// absent one; `stop` stops a running unit and skips an inactive one
    /// with nothing left to end; `disable` passes `--runtime` exactly when
    /// the backend links units for this boot only; `remove_directory`
    /// refuses a path that is itself a symlink and leaves both the link and
    /// its target, removes the real tree under a symlinked parent, and
    /// removes a tree and then skips it; every mutator refuses the local
    /// transport.
    ///
    /// Linux-only: this fixture executes the remote Linux scripts locally,
    /// including stat's GNU-compatible `-c` interface; macOS stat cannot run it.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn uninstall_host_commands_skip_finished_work() {
        let root = tempfile::tempdir().unwrap();
        let home = root.path().join("home");
        let bin = root.path().join("bin");
        tokio::fs::create_dir_all(&home).await.unwrap();
        tokio::fs::create_dir_all(&bin).await.unwrap();
        let log = root.path().join("systemctl.log");
        let active = root.path().join("active-state");
        write_fake_tool(
            &bin,
            "systemctl",
            &format!(
                "printf '%s\\n' \"$*\" >> {log}\n\
                 case \"$*\" in *'show -p ActiveState'*) cat {active} ;; \
                 esac",
                log = shell_words::quote(&log.display().to_string()),
                active = shell_words::quote(&active.display().to_string()),
            ),
        )
        .await;
        let backend = |runtime_units| SystemBackend {
            control_dir: root.path().to_path_buf(),
            linger: LingerBehavior::Simulated(Ok(())),
            launcher: Arc::new(FixtureHomeLauncher {
                home: home.clone(),
                bin: bin.clone(),
            }),
            runtime_units,
            one_shot: false,
            helm_store: None,
            fail_before_rename: false,
        };
        // The stop step's state directory is the fixture root, which has no
        // `hosts`, and its farhelm does not exist: this test's stops have no
        // terminal hosts to end, and running that farhelm would fail them.
        let no_farhelm = root.path().join("no-farhelm");
        let system = backend(false);
        let target = ProvisioningTarget::ssh("scripted.example");
        let unit = root.path().join("farhelm-supervisor.service");
        let lib = root.path().join("lib");
        tokio::fs::create_dir_all(&lib).await.unwrap();
        tokio::fs::write(lib.join("farhelm"), b"binary")
            .await
            .unwrap();

        // The inspection reports existence and the host's canonical path
        // for each asked path: a state directory reached through a symlink
        // into the lib directory resolves to its real place inside it. It
        // also reports the supervisor's default state directory as the
        // host's environment resolves it, and the unit's run state.
        tokio::fs::write(&unit, "[Unit]\n").await.unwrap();
        tokio::fs::create_dir_all(lib.join("data")).await.unwrap();
        let linked_state = root.path().join("state-link");
        tokio::fs::symlink(lib.join("data"), &linked_state)
            .await
            .unwrap();
        let missing = root.path().join("missing");
        tokio::fs::write(&active, "active\n").await.unwrap();
        let inspection = system
            .inspect_uninstall(
                &target,
                "farhelm-supervisor.service",
                None,
                &[&unit, &lib, &missing, &linked_state],
                &lib,
            )
            .await
            .unwrap();
        let canonical = |path: &Path| std::fs::canonicalize(path).unwrap();
        assert_eq!(
            inspection
                .paths
                .iter()
                .map(|host_path| host_path.exists)
                .collect::<Vec<_>>(),
            [true, true, false, true]
        );
        assert_eq!(inspection.paths[1].canonical, Some(canonical(&lib)));
        assert_eq!(
            inspection.paths[3].canonical,
            Some(canonical(&lib).join("data"))
        );
        assert_eq!(
            inspection.default_state_dir.path,
            home.join(".local/state/farhelm")
        );
        assert_eq!(inspection.unit_active_state, "active");
        // The fake systemctl reports no fragment, which is systemd's answer
        // for a unit it knows no file for.
        assert_eq!(inspection.unit_fragment, None);
        // Only a path that is itself a link counts as a symlink: the state
        // link does, the lib directory it leads into does not.
        assert_eq!(
            inspection
                .paths
                .iter()
                .map(|host_path| host_path.symlink)
                .collect::<Vec<_>>(),
            [false, false, false, true]
        );
        // The identity walk counts the removed folder itself and a link
        // resolving into it, and terminates at `/` with no match for a
        // missing path and an unrelated file beside the lib.
        assert_eq!(
            inspection
                .paths
                .iter()
                .map(|host_path| host_path.under_removed)
                .collect::<Vec<_>>(),
            [false, true, false, true]
        );

        // A lib directory that is itself a symlink is reported as one with
        // the target the host resolves, and a dangling one as a symlink the
        // host cannot resolve. A lib directory under a symlinked parent (a
        // linked `~/.local`, say) is not one, because removing it reaches
        // the real directory; this is the only level at which that rule is
        // tested against a real shell.
        let real_lib = root.path().join("real-lib");
        tokio::fs::create_dir_all(&real_lib).await.unwrap();
        tokio::fs::write(real_lib.join("farhelm"), b"binary")
            .await
            .unwrap();
        let linked_lib = root.path().join("linked-lib");
        tokio::fs::symlink(&real_lib, &linked_lib).await.unwrap();
        let dangling_lib = root.path().join("dangling-lib");
        tokio::fs::symlink(root.path().join("gone/lib"), &dangling_lib)
            .await
            .unwrap();
        let real_local = root.path().join("real-local");
        tokio::fs::create_dir_all(real_local.join("lib/farhelm"))
            .await
            .unwrap();
        let linked_local = root.path().join("linked-local");
        tokio::fs::symlink(&real_local, &linked_local)
            .await
            .unwrap();
        let under_linked_parent = linked_local.join("lib/farhelm");
        let inspection = system
            .inspect_uninstall(
                &target,
                "farhelm-supervisor.service",
                None,
                &[&linked_lib, &dangling_lib, &under_linked_parent],
                &linked_lib,
            )
            .await
            .unwrap();
        assert_eq!(
            inspection
                .paths
                .iter()
                .map(|host_path| (host_path.exists, host_path.symlink))
                .collect::<Vec<_>>(),
            [(true, true), (true, true), (true, false)]
        );
        assert_eq!(inspection.paths[0].canonical, Some(canonical(&real_lib)));
        assert_eq!(inspection.paths[1].canonical, None);
        assert_eq!(
            inspection.paths[2].canonical,
            Some(canonical(&real_local).join("lib/farhelm"))
        );
        tokio::fs::remove_file(&linked_state).await.unwrap();
        tokio::fs::remove_dir(lib.join("data")).await.unwrap();
        tokio::fs::write(&log, "").await.unwrap();

        tokio::fs::write(&unit, "[Unit]\n# written by provisioning\n")
            .await
            .unwrap();
        assert!(matches!(
            system.remove_unit(&target, &unit).await.unwrap(),
            ActionOutcome::Completed
        ));
        assert!(!unit.exists());
        assert!(matches!(
            system.remove_unit(&target, &unit).await.unwrap(),
            ActionOutcome::Skipped(_)
        ));

        // Reload deliberately removes process-only policy. The command must
        // stop a running unit without that obsolete prerequisite.
        assert!(matches!(
            system
                .stop(
                    &target,
                    "farhelm-supervisor.service",
                    &no_farhelm,
                    root.path(),
                )
                .await
                .unwrap(),
            ActionOutcome::Completed
        ));
        tokio::fs::write(&active, "inactive\n").await.unwrap();
        assert!(matches!(
            system
                .stop(
                    &target,
                    "farhelm-supervisor.service",
                    &no_farhelm,
                    root.path(),
                )
                .await
                .unwrap(),
            ActionOutcome::Skipped(_)
        ));
        system
            .disable(&target, "farhelm-supervisor.service")
            .await
            .unwrap();
        backend(true)
            .disable(&target, "farhelm-supervisor.service")
            .await
            .unwrap();
        let calls = tokio::fs::read_to_string(&log).await.unwrap();
        let calls = calls.lines().collect::<Vec<_>>();
        assert_eq!(
            calls,
            [
                "--user show -p ActiveState --value -- farhelm-supervisor.service",
                "--user stop -- farhelm-supervisor.service",
                "--user show -p ActiveState --value -- farhelm-supervisor.service",
                "--user disable -- farhelm-supervisor.service",
                "--user --runtime disable -- farhelm-supervisor.service",
            ]
        );

        // A lib directory that became a symlink after planning is refused by
        // the removal command itself, dangling or not, and neither the link
        // nor its target is touched. Under a symlinked parent, the real
        // directory goes and the parent's link stays.
        for link in [&linked_lib, &dangling_lib] {
            let refusal = system
                .remove_directory(&target, link)
                .await
                .expect_err("a lib directory that is a symlink must not be removed");
            assert!(
                refusal.rendered().contains("has become a symbolic link"),
                "{}",
                refusal.rendered()
            );
            assert!(
                tokio::fs::symlink_metadata(link)
                    .await
                    .unwrap()
                    .file_type()
                    .is_symlink()
            );
        }
        assert!(real_lib.join("farhelm").exists());
        assert!(matches!(
            system
                .remove_directory(&target, &under_linked_parent)
                .await
                .unwrap(),
            ActionOutcome::Completed
        ));
        assert!(!real_local.join("lib/farhelm").exists());
        assert!(real_local.join("lib").exists());
        assert!(
            tokio::fs::symlink_metadata(&linked_local)
                .await
                .unwrap()
                .file_type()
                .is_symlink()
        );

        assert!(matches!(
            system.remove_directory(&target, &lib).await.unwrap(),
            ActionOutcome::Completed
        ));
        assert!(!lib.exists());
        assert!(matches!(
            system.remove_directory(&target, &lib).await.unwrap(),
            ActionOutcome::Skipped(_)
        ));

        let local = ProvisioningTarget::Local;
        assert!(
            system
                .disable(&local, "farhelm-supervisor.service")
                .await
                .is_err()
        );
        assert!(system.remove_unit(&local, &unit).await.is_err());
        assert!(
            system
                .stop(
                    &local,
                    "farhelm-supervisor.service",
                    &no_farhelm,
                    root.path(),
                )
                .await
                .is_err()
        );
        assert!(system.remove_directory(&local, &lib).await.is_err());
    }

    /// Planning and confirmation share an inspection. Final removal checks
    /// again after the job is gone. Neither may let a failed listing clear
    /// the directory for removal. Even a listing that names other volumes
    /// might have missed one whose files would be deleted. An unrelated
    /// ambiguous name on a successful listing must still allow uninstall.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn mac_uninstall_checks_mounts_at_inspection_and_removal() {
        let root = tempfile::tempdir().unwrap();
        let bin = root.path().join("bin");
        let lib = root.path().join("lib");
        tokio::fs::create_dir(&bin).await.unwrap();
        tokio::fs::create_dir(&lib).await.unwrap();
        let kept = lib.join("kept");
        tokio::fs::write(&kept, b"owned installation")
            .await
            .unwrap();
        write_fake_tool(&bin, "uname", "printf '%s\\n' Darwin").await;
        write_fake_tool(
            &bin,
            "launchctl",
            "printf '\\tpath = %s/job.plist\\n' \"$HOME\"",
        )
        .await;
        let system = SystemBackend {
            launcher: Arc::new(FixtureHomeLauncher {
                home: root.path().to_path_buf(),
                bin: bin.clone(),
            }),
            ..test_system_backend(root.path())
        };
        let target = ProvisioningTarget::ssh("scripted.example");
        let asked = [lib.as_path()];
        let inspect =
            || system.inspect_uninstall(&target, "io.farhelm.test", Some("user/501"), &asked, &lib);

        // Establish that both scripts see the fixture's mount table.
        let nested = format!("disk on {}/nested (apfs)", lib.display());
        write_fake_tool(
            &bin,
            "mount",
            &format!("printf '%s\\n' {}", shell_words::quote(&nested)),
        )
        .await;
        let inspection = inspect().await.unwrap();
        assert!(inspection.mounts.contains(&lib.join("nested")));
        let failure = system.remove_directory(&target, &lib).await.unwrap_err();
        assert!(
            failure
                .rendered()
                .contains("something is mounted on or inside")
        );
        assert_eq!(tokio::fs::read(&kept).await.unwrap(), b"owned installation");

        for script in ["exit 1", "printf '%s\\n' 'disk on / (apfs)'; exit 1"] {
            write_fake_tool(&bin, "mount", script).await;
            let inspection = inspect().await.unwrap_err();
            let removal = system.remove_directory(&target, &lib).await.unwrap_err();
            for failure in [inspection, removal] {
                let error = failure.rendered();
                assert!(error.contains("cannot list mounted volumes"), "{error}");
                assert!(error.contains("Remove in Hosts"), "{error}");
            }
            assert_eq!(tokio::fs::read(&kept).await.unwrap(), b"owned installation");
        }

        write_fake_tool(
            &bin,
            "mount",
            "printf '%s\\n' 'disk on /Volumes/Backup (old) (apfs)' 'disk on /Volumes/Backup on old (apfs)'",
        )
        .await;
        assert!(inspect().await.unwrap().mounts.is_empty());
        assert!(matches!(
            system.remove_directory(&target, &lib).await.unwrap(),
            ActionOutcome::Completed
        ));
        assert!(!lib.exists());
        assert!(bin.exists(), "only the installation tree should be removed");
    }

    /// Exercise the real finishing command, with a save planted during upload:
    /// checking before upload would miss both a changed file and newly created one.
    #[farhelm_testtrace::test]
    async fn conditional_settings_install_preserves_a_concurrent_save() {
        for existing in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let path = root.path().join("settings.json");
            let temporary = root.path().join(".settings.json.farhelm-tmp-run");
            if existing {
                tokio::fs::write(&path, "old").await.unwrap();
            }
            assert_eq!(path.exists(), existing);
            let expected = existing.then(|| hex_sha256(b"old"));
            let backend = SystemBackend {
                control_dir: root.path().to_path_buf(),
                linger: LingerBehavior::Simulated(Ok(())),
                launcher: Arc::new(ScriptedTransferLauncher {
                    temporary: temporary.clone(),
                    bytes: "new",
                    exit_status: 0,
                    edit: Some((path.clone(), "editor")),
                }),
                runtime_units: false,
                one_shot: false,
                helm_store: None,
                fail_before_rename: false,
            };
            let remote = ProvisioningTarget::ssh("scripted.example");
            for target in [&remote, &ProvisioningTarget::Local] {
                let error = backend
                    .install_bytes_checked(
                        target,
                        b"new",
                        &path,
                        &temporary,
                        0o600,
                        Some(ExpectedSettings {
                            hash: expected.as_deref(),
                            regular_only: false,
                        }),
                    )
                    .await
                    .unwrap_err();
                assert_eq!(error.context, super::backend::DESTINATION_CHANGED);
                assert_eq!(tokio::fs::read_to_string(&path).await.unwrap(), "editor");
                assert!(!temporary.exists());
            }
            let current = hex_sha256(b"editor");
            backend
                .install_bytes_checked(
                    &remote,
                    b"new",
                    &path,
                    &temporary,
                    0o600,
                    Some(ExpectedSettings {
                        hash: Some(&current),
                        regular_only: false,
                    }),
                )
                .await
                .unwrap();
            assert_eq!(tokio::fs::read_to_string(&path).await.unwrap(), "new");
        }
    }

    /// Checking the linked bytes would let a replacement destroy the image's
    /// settings alias even when those bytes match. Both transports must keep
    /// the alias and its target together and distinguish this refusal from
    /// a concurrent edit, which delivery would retry immediately.
    #[cfg(unix)]
    #[farhelm_testtrace::test]
    async fn conditional_settings_install_preserves_a_matching_symlink() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("image-settings.json");
        let path = root.path().join("settings.json");
        let temporary = root.path().join(".settings.json.farhelm-tmp-run");
        tokio::fs::write(&source, "old").await.unwrap();
        std::os::unix::fs::symlink(&source, &path).unwrap();
        let expected = hex_sha256(b"old");
        let backend = SystemBackend {
            control_dir: root.path().to_path_buf(),
            linger: LingerBehavior::Simulated(Ok(())),
            launcher: Arc::new(ScriptedTransferLauncher {
                temporary: temporary.clone(),
                bytes: "new",
                exit_status: 0,
                edit: None,
            }),
            runtime_units: false,
            one_shot: false,
            helm_store: None,
            fail_before_rename: false,
        };
        let remote = ProvisioningTarget::ssh("scripted.example");
        for target in [&remote, &ProvisioningTarget::Local] {
            assert_eq!(tokio::fs::read_link(&path).await.unwrap(), source);
            assert_eq!(tokio::fs::read_to_string(&path).await.unwrap(), "old");
            let error = backend
                .install_bytes_checked(
                    target,
                    b"new",
                    &path,
                    &temporary,
                    0o600,
                    Some(ExpectedSettings {
                        hash: Some(&expected),
                        regular_only: true,
                    }),
                )
                .await
                .unwrap_err();
            assert_eq!(error.context, super::backend::NOT_REGULAR);
            assert_eq!(tokio::fs::read_link(&path).await.unwrap(), source);
            assert_eq!(tokio::fs::read_to_string(&source).await.unwrap(), "old");
            assert!(!temporary.exists());
        }
    }

    /// The confirmation's host line names whichever distro the reach probe
    /// saw, verbatim, and falls back to "unknown distribution" only when
    /// the host had no `/etc/os-release` at all — the one case
    /// `parse_reach_output` still lets through with an empty ID. Neither
    /// branch depends on ANY particular distro being present: the whole
    /// point of gating on capabilities is that this line is free to name
    /// whatever it saw.
    #[farhelm_testtrace::test]
    fn confirmation_host_line_names_the_distro_or_says_unknown() {
        let root = tempfile::tempdir().unwrap();
        let reach = |distro_id: &str| Reach {
            home: root.path().join("home"),
            user_unit_dir: root.path().join("home/.config/systemd/user"),
            arch: PayloadTarget::LinuxAarch64,
            distro_id: distro_id.to_string(),
            launchd_domain: None,
        };
        let named = layout(root.path())
            .plan(
                ProvisioningOperation::Add,
                ProvisioningTarget::ssh("host"),
                &reach("centos"),
                "nonce",
            )
            .unwrap();
        assert!(
            named
                .confirmation()
                .contains("Farhelm will set up host (centos, aarch64):\n")
        );
        let unknown = layout(root.path())
            .plan(
                ProvisioningOperation::Add,
                ProvisioningTarget::ssh("host"),
                &reach(""),
                "nonce",
            )
            .unwrap();
        assert!(
            unknown
                .confirmation()
                .contains("Farhelm will set up host (unknown distribution, aarch64):\n")
        );
    }

    /// Production layout has no test overrides: local and SSH plans use the
    /// documented library, state, unit, and nonce-scoped temporary paths.
    #[farhelm_testtrace::test]
    fn production_layout_uses_the_exact_deployment_paths() {
        let home = PathBuf::from("/home/provisioned");
        let user_units = PathBuf::from("/xdg/systemd/user");
        let local_state = PathBuf::from("/helm/state");
        let reach = Reach {
            home: home.clone(),
            user_unit_dir: user_units.clone(),
            arch: PayloadTarget::LinuxX86_64,
            distro_id: "ubuntu".to_string(),
            launchd_domain: None,
        };
        let layout = PlanLayout::production(local_state.clone());

        for (target, expected_state) in [
            (ProvisioningTarget::Local, local_state),
            (
                ProvisioningTarget::ssh("host.example"),
                home.join(".local/state/farhelm"),
            ),
        ] {
            let plan = layout
                .plan(ProvisioningOperation::Add, target, &reach, "nonce")
                .unwrap();
            let lib = home.join(".local/lib/farhelm");
            let farhelm = lib.join("farhelm");
            let unit = user_units.join("farhelm-supervisor.service");
            assert_eq!(plan.farhelm_path, farhelm);
            assert_eq!(plan.state_dir, expected_state);
            let ProvisioningAction::EnsureDirectories { directories } = &plan.actions[0] else {
                panic!("production plan must begin with directories")
            };
            assert_eq!(directories[0].path, lib);
            assert_eq!(directories[1].path, expected_state);
            assert_eq!(directories[2].path, user_units);
            let install_index = if plan.target.route().is_some() {
                assert!(matches!(
                    &plan.actions[1],
                    ProvisioningAction::UploadPayload { destination, temporary, .. }
                        if destination == &farhelm
                            && temporary == &lib.join(".farhelm.farhelm-tmp-nonce")
                ));
                2
            } else {
                1
            };
            assert!(matches!(
                &plan.actions[install_index],
                ProvisioningAction::InstallPayload { destination, temporary, .. }
                    if destination == &farhelm
                        && temporary == &lib.join(".farhelm.farhelm-tmp-nonce")
            ));
            assert!(matches!(
                &plan.actions[install_index + 1],
                ProvisioningAction::WriteUnit { unit: name, destination, temporary, .. }
                    if name == "farhelm-supervisor.service"
                        && destination == &unit
                        && temporary == &user_units.join(
                            ".farhelm-supervisor.service.farhelm-tmp-nonce"
                        )
            ));
        }
    }

    /// Pending plans retain exactly the newest 64 opaque tokens.
    #[farhelm_testtrace::test]
    async fn pending_plan_cache_evicts_only_the_oldest_at_65() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let service = service(
            &harness,
            FakeBackend::absent(root.path().to_path_buf()),
            root.path(),
        );
        let mut ids = Vec::new();
        for index in 0..65 {
            let response = service
                .probe(ProbeRequest {
                    target: ProbeDestination::Ssh {
                        destination: format!("host-{index}.example"),
                        tailscale: None,
                    },
                    remote_farhelm: None,
                    remote_state_dir: None,
                    new_entry: None,
                })
                .await
                .unwrap();
            let ProbeResponse::Provisionable { probe_id, .. } = response else {
                panic!("absence must retain a plan")
            };
            ids.push(probe_id);
        }
        assert!(service.consume_plan(&ids[0]).await.is_err());
        assert!(service.consume_plan(&ids[1]).await.is_ok());
        assert!(service.consume_plan(ids.last().unwrap()).await.is_ok());
    }

    /// A stand-in for the `farhelm` a local probe runs: a shell script that
    /// records its own pid (the id of the process group the probe isolates
    /// it in), starts a five-minute helper in that group and records the
    /// helper's pid, then runs `tail`. The helper's stdin and stdout are
    /// detached and its stderr is kept, as a lingering ssh `ProxyCommand`
    /// would keep the probe's stderr pipe.
    #[cfg(unix)]
    fn stand_in_farhelm(root: &Path, tail: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = root.display().to_string();
        let script = root.join("farhelm");
        std::fs::write(
            &script,
            format!(
                "#!/bin/sh\n\
                 echo $$ > '{dir}/group.tmp' && mv '{dir}/group.tmp' '{dir}/group.pid'\n\
                 sleep 300 </dev/null >/dev/null &\n\
                 echo $! > '{dir}/helper.tmp' && mv '{dir}/helper.tmp' '{dir}/helper.pid'\n\
                 {tail}\n"
            ),
        )
        .unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        script
    }

    /// Kills a stand-in's whole process group when dropped, so a failing run
    /// leaves none of its five-minute sleeps behind. Forgotten once a test
    /// has seen the group die, since its id may then belong to someone else.
    #[cfg(unix)]
    struct KillGroupOnDrop(i32);

    #[cfg(unix)]
    impl Drop for KillGroupOnDrop {
        fn drop(&mut self) {
            // SAFETY: signal delivery to a process group this test started.
            unsafe {
                libc::kill(-self.0, libc::SIGKILL);
            }
        }
    }

    /// Read one pid the stand-in recorded, once it exists.
    #[cfg(unix)]
    async fn stand_in_pid(path: &Path, what: &str) -> i32 {
        assert!(
            wait_for_fixture_file(path, Duration::from_secs(10)).await,
            "fixture premise: the stand-in recorded {what}"
        );
        std::fs::read_to_string(path)
            .unwrap()
            .trim()
            .parse::<i32>()
            .unwrap_or_else(|_| panic!("{what} is a pid"))
    }

    /// Spec: a probe whose HTTP request is dropped mid-probe still runs to its
    /// end, including the backend's cleanup of the probe's process group, so
    /// a helper the probed program started does not outlive the probe.
    ///
    /// Why: the backend starts the probe in its own process group and kills
    /// that group only on its own exit paths. Run on the request's task, a
    /// request dropped during a probe dropped those paths; only the
    /// direct child was killed, and a helper it started (an ssh
    /// `ProxyCommand`, say) kept running. The stand-in waits until the test
    /// has dropped the request, then closes its output without exiting: the
    /// backend's path for a probe that went quiet without a hello, which
    /// kills the group about two seconds later. The helper is checked alive
    /// before the drop and the whole group checked gone after, so the test
    /// cannot pass on a helper that never ran.
    #[cfg(unix)]
    #[farhelm_testtrace::test]
    async fn a_dropped_probe_request_still_reaps_its_process_group() {
        dropped_planning_reaps_group(false).await;
    }

    /// UPDATE planning must own the same bounded probe cleanup as discovery.
    /// The existing local-executor entry bypasses only the panel refusal, so
    /// this exercises the production planner's ownership boundary without SSH.
    #[cfg(unix)]
    #[farhelm_testtrace::test]
    async fn a_dropped_update_plan_still_reaps_its_process_group() {
        dropped_planning_reaps_group(true).await;
    }

    /// Drop one accepted planner while its real child and helper are alive.
    /// Both entry points share the process fixture and the group-exit oracle;
    /// cancellation must not substitute killing only the direct child.
    #[cfg(unix)]
    async fn dropped_planning_reaps_group(update: bool) {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let go = root.path().join("go");
        let farhelm = stand_in_farhelm(
            root.path(),
            &format!(
                "while [ ! -e '{}' ]; do sleep 0.02; done\nexec >&-\nsleep 300",
                go.display()
            ),
        );
        let service = ProvisioningService::injected(
            harness.store.clone(),
            Arc::clone(&harness.manager),
            Arc::new(test_system_backend(root.path())),
            Arc::new(NoPayloads),
            layout(root.path()),
            farhelm,
        );
        let host = local_row(&harness).await;
        let request = tokio::spawn(async move {
            if update {
                service
                    .plan_update_for_local_executor_tests(host)
                    .await
                    .map(|_| ())
            } else {
                service
                    .probe(ProbeRequest {
                        target: ProbeDestination::Local,
                        remote_farhelm: None,
                        remote_state_dir: None,
                        new_entry: None,
                    })
                    .await
                    .map(|_| ())
            }
        });
        let group =
            KillGroupOnDrop(stand_in_pid(&root.path().join("group.pid"), "its group").await);
        let helper = stand_in_pid(&root.path().join("helper.pid"), "its helper").await;
        assert!(alive(helper), "fixture premise: the helper is running");
        assert!(
            !request.is_finished(),
            "fixture premise: the probe is still waiting on the stand-in when its request is dropped"
        );

        // What axum does to a handler whose client went away.
        request.abort();
        let _ = request.await;
        std::fs::write(&go, b"").unwrap();

        wait_for_exit(
            -group.0,
            "the probe's process group must be reaped even though its request was dropped",
        )
        .await;
        std::mem::forget(group);
    }

    /// Spec: a probe whose program exits without a hello returns within its
    /// stderr bound even when a helper outside its process group holds the
    /// probe's stderr open.
    ///
    /// Why: the group kill cannot reach a helper that started its own session,
    /// and the probe runs on a helm-owned task that nothing cancels, so an
    /// unbounded wait on stderr there would hold a planning slot until the
    /// helm restarted. Linux only: the fixture leaves the group with util-linux
    /// `setsid`. The helper is checked still alive afterwards, which is what
    /// shows it held stderr past the bound rather than dying with the group.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn a_helper_outside_the_group_cannot_hold_an_exited_probe() {
        /// Kills the outside helper whatever the outcome; it outlives the
        /// probe by design, so it is still this test's process when dropped.
        struct KillOnDrop(i32);
        impl Drop for KillOnDrop {
            fn drop(&mut self) {
                // SAFETY: signal delivery to a pid this test started.
                unsafe {
                    libc::kill(self.0, libc::SIGKILL);
                }
            }
        }

        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let go = root.path().join("go");
        let farhelm = stand_in_farhelm(
            root.path(),
            &format!(
                "while [ ! -e '{}' ]; do sleep 0.02; done\nexit 3",
                go.display()
            ),
        );
        // Replace the in-group helper with one in its own session that keeps
        // stderr; its pid is what `$!` names, since `setsid` execs `sleep`.
        let script = std::fs::read_to_string(&farhelm).unwrap().replace(
            "sleep 300 </dev/null >/dev/null &",
            "setsid sleep 300 </dev/null >/dev/null &",
        );
        assert!(
            script.contains("setsid sleep 300"),
            "fixture premise: the helper is started in its own session"
        );
        std::fs::write(&farhelm, script).unwrap();
        let service = ProvisioningService::injected(
            harness.store.clone(),
            Arc::clone(&harness.manager),
            Arc::new(test_system_backend(root.path())),
            Arc::new(NoPayloads),
            layout(root.path()),
            farhelm,
        );
        let probe = tokio::spawn(async move {
            service
                .probe(ProbeRequest {
                    target: ProbeDestination::Local,
                    remote_farhelm: None,
                    remote_state_dir: None,
                    new_entry: None,
                })
                .await
        });
        let group = stand_in_pid(&root.path().join("group.pid"), "its group").await;
        let helper = KillOnDrop(stand_in_pid(&root.path().join("helper.pid"), "its helper").await);
        // `setsid` runs after the fork that `$!` names, so wait until the
        // helper has really left the group before letting the stand-in exit.
        tokio::time::timeout(Duration::from_secs(10), async {
            // SAFETY: getpgid only reads the target's process-group id.
            while unsafe { libc::getpgid(helper.0) } == group {
                // sleep-ok: polling pace behind the helper's process group, which alone decides readiness
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("fixture premise: the helper left the probe's process group");
        assert!(
            alive(helper.0),
            "fixture premise: the outside helper is running"
        );
        std::fs::write(&go, b"").unwrap();

        let outcome = tokio::time::timeout(Duration::from_secs(10), probe)
            .await
            .expect("a helper outside the group must not hold the probe past its bound")
            .expect("the probe task does not panic");
        assert!(
            outcome.is_err(),
            "a child that exits without a hello is a failed probe"
        );
        assert!(
            alive(helper.0),
            "fixture premise: the outside helper survived the group kill and so held stderr"
        );
    }

    /// Spec: when the probed program exits without a hello while a helper it
    /// started lives on, the probe kills the helper's process group and still
    /// returns promptly.
    ///
    /// Why: that exit path only reaped the child and then waited, without a
    /// limit, for the child's stderr to close, which the surviving helper (an
    /// ssh `ProxyCommand`, say) held open. Since the probe runs on a
    /// helm-owned task that nothing cancels, such a probe would hold one of
    /// the four planning slots until the helm restarted. The stand-in exits
    /// only once the test has seen its helper alive, and the whole group is
    /// checked gone afterwards.
    #[cfg(unix)]
    #[farhelm_testtrace::test]
    async fn a_probe_child_that_exits_takes_its_helpers_with_it() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let go = root.path().join("go");
        let farhelm = stand_in_farhelm(
            root.path(),
            &format!(
                "while [ ! -e '{}' ]; do sleep 0.02; done\nexit 3",
                go.display()
            ),
        );
        let service = ProvisioningService::injected(
            harness.store.clone(),
            Arc::clone(&harness.manager),
            Arc::new(test_system_backend(root.path())),
            Arc::new(NoPayloads),
            layout(root.path()),
            farhelm,
        );
        let probe = tokio::spawn(async move {
            service
                .probe(ProbeRequest {
                    target: ProbeDestination::Local,
                    remote_farhelm: None,
                    remote_state_dir: None,
                    new_entry: None,
                })
                .await
        });
        let group =
            KillGroupOnDrop(stand_in_pid(&root.path().join("group.pid"), "its group").await);
        let helper = stand_in_pid(&root.path().join("helper.pid"), "its helper").await;
        assert!(alive(helper), "fixture premise: the helper is running");
        std::fs::write(&go, b"").unwrap();

        let outcome = tokio::time::timeout(Duration::from_secs(10), probe)
            .await
            .expect("a probe whose child exited must not wait on a helper's stderr")
            .expect("the probe task does not panic");
        assert!(
            outcome.is_err(),
            "a child that exits without a hello is a failed probe"
        );
        wait_for_exit(
            -group.0,
            "the exited probe child's helper must be killed with its group",
        )
        .await;
        std::mem::forget(group);
    }

    /// With nothing answering on the helm's own machine, the panel stops
    /// offering to install a supervisor and tells the user to reopen the
    /// Farhelm app, which starts that machine's supervisor when it opens (D1),
    /// on the ADD path AFTER discovery has found nothing (UPDATE: see
    /// `an_absent_local_supervisor_cannot_be_installed_through_update`).
    /// This is what an ordinary first-time helm machine sees, so the
    /// wording is asserted whole.
    #[farhelm_testtrace::test]
    async fn an_absent_local_supervisor_is_answered_with_reopen_the_app() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        let response = service
            .probe(ProbeRequest {
                target: ProbeDestination::Local,
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            })
            .await
            .unwrap();
        let ProbeResponse::Manual { reason } = response else {
            panic!("the local row no longer installs a supervisor")
        };
        assert_eq!(
            reason,
            "this is the helm's own machine: the Farhelm app starts its supervisor here when it \
             opens; quit Farhelm and open it again to start it"
        );
        // Discovery ran first: this answer reports what the probe found,
        // and a supervisor that ANSWERS is registered instead.
        assert!(backend.probe.lock().unwrap().is_none());
    }

    /// A local supervisor reporting a different identity must leave the
    /// stored identity alone and tell the panel that it needs resolution.
    ///
    /// Discovery is still allowed to observe a local supervisor after setup.
    /// What it must not do is turn an adopt-or-fix conflict into an internal
    /// failure, because the panel then loses the state it needs to recover.
    /// The first probe can already disagree with the saved ID. Explain the
    /// mismatch without claiming it changed during the action or printing
    /// the store's raw identity fields.
    #[farhelm_testtrace::test]
    async fn local_probe_identity_conflict_is_reported_without_replacing_the_identity() {
        let mut harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let local = local_row(&harness).await;
        let row = harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == local)
            .expect("the local row remains in the registry");
        let recorded = harness
            .store
            .record_first_contact(local, &DialedAs::of(&row), "recorded-identity")
            .await
            .expect("the conflict fixture must establish the recorded identity");
        assert_eq!(
            recorded,
            crate::store::FirstContactOutcome::Recorded,
            "the fixture must store its original identity before discovery"
        );
        let backend = FakeBackend::supervisor(root.path().to_path_buf());
        let service = service(&harness, backend, root.path());
        let state = Arc::new(AppState::with_provisioning(
            Arc::clone(&harness.manager),
            harness.store.clone(),
            service,
        ));
        harness.state = Arc::clone(&state);
        let response = harness
            .router()
            .oneshot(
                axum::http::Request::builder()
                    .method("POST")
                    .uri("/api/hosts/probe")
                    .header("host", "127.0.0.1:7433")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"target":{"kind":"local"}}"#))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::CONFLICT);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let body = String::from_utf8(body.to_vec()).unwrap();
        assert!(
            body.contains("This host's ID doesn't match the one Farhelm has on record, so nothing was changed. Check this host in Hosts."),
            "{body}"
        );
        assert!(
            !body.contains("recorded-identity") && !body.contains("test-identity"),
            "{body}"
        );
        let after = harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == local)
            .expect("the refused discovery must retain the local row");
        assert_eq!(after.host_identity.as_deref(), Some("recorded-identity"));
    }

    /// UPDATE planning refuses a host whose supervisor now reports a different
    /// identity, also when its own check is the first to notice.
    ///
    /// Why: this refusal and the local-probe one above both used to put the
    /// identities in each other's slots, telling an operator deciding whether
    /// to adopt the new identity which one was on record backwards.
    /// Specified: the same sentence as when the connection noticed first.
    #[farhelm_testtrace::test]
    async fn update_planning_names_the_recorded_identity_as_the_hosts() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let host = harness
            .store
            .add_ssh_host("renamed.example", None, None)
            .await
            .unwrap();
        let row = harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        assert_eq!(
            harness
                .store
                .record_first_contact(host, &DialedAs::of(&row), "recorded-identity")
                .await
                .unwrap(),
            crate::store::FirstContactOutcome::Recorded,
            "the fixture must store its original identity before planning"
        );
        harness.fleet.edit(host, |script| {
            script.identity = Some("recorded-identity".into())
        });
        harness.manager.sync_registry().await.unwrap();
        harness
            .await_refreshed_as(host, "recorded-identity", 0)
            .await;
        // Only the next hello sees the change. The refusal must prompt
        // that hello without a manual Retry or a broken connection.
        harness.fleet.edit(host, |script| {
            script.identity = Some("reported-identity".into())
        });
        let before = harness.manager.nudge_revision(host);
        let backend = FakeBackend::supervisor(root.path().to_path_buf());
        *backend.probe.lock().unwrap() = Some(Ok(ProbeObservation::Supervisor {
            database_schema: None,
            build_version: "planned".to_string(),
            host_identity: Some("reported-identity".to_string()),
            dial_farhelm: root.path().join("lib/farhelm"),
            dial_state_dir: Some(root.path().join("state")),
        }));
        let service = service(&harness, backend, root.path());
        let error = service
            .plan_update(host)
            .await
            .expect_err("a changed identity must refuse the plan");
        assert_eq!(
            refused_update(error),
            "Farhelm can't update this host because it now reports host ID \"reported-identity\" \
             instead of the expected \"recorded-identity\". Choose Adopt or fix this host's \
             destination first."
        );
        assert_eq!(harness.manager.nudge_revision(host), before + 1);
        harness
            .await_state(host, |state| {
                matches!(state, HostState::IdentityMismatch { .. })
            })
            .await;
    }

    /// UPDATE on the local row is refused for EVERY local row, before any
    /// transport work — the alternate route to the install the ADD path
    /// stopped offering.
    ///
    /// This is the regression the narrower rule missed: a local row whose
    /// supervisor unit was absent (or unrecognizable) went straight on to
    /// the ordinary UPDATE planner, which installs the binary and the unit
    /// from nothing. That is precisely what D1 removed from the panel.
    #[farhelm_testtrace::test]
    async fn an_absent_local_supervisor_cannot_be_installed_through_update() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend.clone(), root.path());
        let error = service
            .plan_update(local_row(&harness).await)
            .await
            .expect_err("UPDATE must not install a supervisor on the helm's own machine");
        assert_eq!(
            error.to_string(),
            "this is the helm's own machine: the Farhelm app starts its supervisor here when it \
             opens; quit Farhelm and open it again to start it"
        );
        // Refused before probing: the transport is never touched, and no
        // plan is retained for a later confirmation to execute.
        assert!(backend.probe.lock().unwrap().is_some());
        assert!(backend.operations.lock().unwrap().is_empty());
        assert!(service.memory.lock().await.plans.is_empty());
    }

    /// The local UPDATE handoff is a conflict response, not a server fault.
    ///
    /// The route must not return an update plan for the helm's own machine:
    /// the panel never updates that installation, and a client needs a
    /// recoverable status rather than a 500 that suggests the panel failed
    /// unexpectedly.
    #[farhelm_testtrace::test]
    async fn local_update_handoff_is_an_http_conflict_without_a_plan() {
        let mut harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let local = local_row(&harness).await;
        let backend = FakeBackend::absent(root.path().to_path_buf());
        let service = service(&harness, backend, root.path());
        let state = Arc::new(AppState::with_provisioning(
            Arc::clone(&harness.manager),
            harness.store.clone(),
            Arc::clone(&service),
        ));
        harness.state = Arc::clone(&state);
        let response = harness
            .router()
            .oneshot(
                axum::http::Request::builder()
                    .method("POST")
                    .uri(format!("/api/hosts/{local}/update"))
                    .header("host", "127.0.0.1:7433")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::CONFLICT);
        assert!(service.memory.lock().await.plans.is_empty());
    }

    /// A supervisor that is actually running on the helm's machine is
    /// discovered and registered. The rule against installing here (D1)
    /// must never stop the panel from adopting what is already running.
    #[farhelm_testtrace::test]
    async fn a_running_local_supervisor_is_still_discovered() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::supervisor(root.path().to_path_buf());
        let service = service(&harness, backend, root.path());
        let response = service
            .probe(ProbeRequest {
                target: ProbeDestination::Local,
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            })
            .await
            .unwrap();
        assert!(matches!(response, ProbeResponse::Discovered { .. }));
    }

    /// The unit provisioning pushes to a host carries the reviewed
    /// lifecycle policy and refuses a path it cannot represent before any
    /// plan is offered.
    ///
    /// The escaping and PATH-composition rules themselves are exercised in
    /// `crate::units`, which owns them.
    #[farhelm_testtrace::test]
    fn the_provisioned_unit_carries_policy() {
        let unit = supervisor_unit(Path::new("/tmp/%h/farhelm"), Path::new("/tmp/state")).unwrap();
        assert!(unit.contains("/tmp/%%h/farhelm"));
        assert!(unit.contains("PATH=/tmp/%%h:"));
        assert!(unit.contains("KillMode=process"));
        assert!(!unit.contains("After=default.target"));
        assert!(!unit.contains('@'), "{unit}");
        assert!(
            supervisor_unit(Path::new("/tmp/farhelm"), Path::new("/tmp/state\nother")).is_err()
        );
    }

    /// Remote shell words round-trip hostile but representable paths and
    /// reject bytes that cannot cross the text command boundary unchanged.
    #[farhelm_testtrace::test]
    fn remote_shell_path_encoding_round_trips_and_rejects_text_hazards() {
        for path in [
            "/tmp/a b",
            "/tmp/it's-here",
            "/tmp/{a,b}/$value",
            "-leading-dash",
        ] {
            let encoded = shell_path(Path::new(path)).unwrap();
            let output = std::process::Command::new("sh")
                .args(["-c", &format!("set -- {encoded}; printf '%s' \"$1\"")])
                .output()
                .unwrap();
            assert!(output.status.success());
            assert_eq!(output.stdout, path.as_bytes());
        }
        assert!(shell_path(Path::new("/tmp/line\nbreak")).is_err());
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStringExt;
            let path = PathBuf::from(std::ffi::OsString::from_vec(vec![b'/', 0xff]));
            assert!(shell_path(&path).is_err());
        }
    }

    /// The locale-stable production linger classifier degrades only known
    /// authorization refusals; unrelated command failures remain fatal.
    #[farhelm_testtrace::test]
    fn linger_classifier_separates_refusal_from_failure() {
        assert!(linger_was_refused(
            Some(1),
            "loginctl: Access denied while enabling linger"
        ));
        assert!(linger_was_refused(
            Some(1),
            "loginctl: Interactive authentication required for linger"
        ));
        assert!(!linger_was_refused(Some(1), "Failed to connect to bus"));
        assert!(!linger_was_refused(Some(0), "Access denied"));
        assert!(!linger_was_refused(
            Some(255),
            "Permission denied (publickey)"
        ));
        assert!(!linger_was_refused(Some(1), "Access denied"));
    }

    /// Any failure of the remote loginctl command degrades the optional
    /// linger step; only a failure to reach the host stays fatal.
    ///
    /// Why it matters: linger runs before an Update restarts the supervisor
    /// onto its new binary, and a host whose loginctl fails in a way the
    /// refusal classifier does not recognize (not installed, no system bus)
    /// failed every Update there, stranding it on the old version with the
    /// new files already installed. Specified: a recognized refusal, a
    /// missing loginctl (127) and an unreachable bus (1) are `Degraded`
    /// with a message that names the possible loss of sessions and the
    /// administrator's command, and quotes nothing of the host's stderr;
    /// ssh's own failure (255) and a missing status are errors.
    #[farhelm_testtrace::test]
    fn any_remote_linger_failure_degrades_instead_of_failing_the_run() {
        for (code, stderr) in [
            (Some(1), "loginctl: Access denied while enabling linger"),
            (Some(127), "sh: 1: loginctl: not found"),
            (
                Some(1),
                "Failed to connect to bus: No such file or directory",
            ),
        ] {
            match linger_failure_outcome(code, "dev\n", stderr) {
                Ok(ActionOutcome::Degraded(message)) => {
                    assert!(message.contains("starts at login"), "{message}");
                    assert!(message.contains("Sessions may end"), "{message}");
                    assert!(
                        message.ends_with("sudo loginctl enable-linger dev"),
                        "{message}"
                    );
                    assert!(!message.contains(stderr), "no remote text: {message}");
                }
                other => panic!("{code:?} {stderr}: {other:?}"),
            }
        }
        for code in [Some(255), None] {
            assert!(
                linger_failure_outcome(code, "", "Permission denied (publickey)").is_err(),
                "{code:?}"
            );
        }
    }

    /// The administrator's command names the account only when the name is a
    /// plain one; every other name becomes `<account>`.
    ///
    /// Why it matters: the name comes from the host, which is untrusted
    /// (R-BN9KY), and people paste this command after `sudo`. A name carrying
    /// shell syntax, a second line, an option or a look-alike letter must not
    /// be able to change what they run.
    #[farhelm_testtrace::test]
    fn the_linger_command_names_only_a_plain_account() {
        let longest = "a".repeat(64);
        for plain in ["dev", "dev\n", "a.b_c-9", "_svc", longest.as_str()] {
            assert_eq!(
                linger_admin_command(plain),
                format!("sudo loginctl enable-linger {}", plain.trim_end())
            );
        }
        let too_long = "a".repeat(65);
        for odd in [
            "",
            "\n",
            "-h",
            "dev; reboot",
            "$(reboot)",
            "dev\nreboot",
            "dev\n\n",
            "d\u{435}v",
            "dev\u{202e}",
            "DOMAIN\\dev",
            too_long.as_str(),
        ] {
            assert_eq!(
                linger_admin_command(odd),
                "sudo loginctl enable-linger <account>",
                "{odd:?}"
            );
        }
    }

    /// The real enable-linger script, run by a shell with stand-ins for
    /// `loginctl` and `id`, reports the account's name and loginctl's own exit
    /// status when the request fails and lingering is not known to be on. It
    /// succeeds and prints nothing when the request succeeds, and also when
    /// the request is refused but the setting reads `yes`.
    ///
    /// Why it matters: the failure's status decides between a skipped step and
    /// a failed run, and the name is what makes the administrator's command
    /// ready to use. Both would silently be lost if a later line replaced the
    /// status. And a user whose administrator already ran that command must
    /// not be told at every Update that sessions may end.
    #[farhelm_testtrace::test]
    fn the_linger_script_keeps_the_status_and_names_the_account() {
        // The request's status, what reading the setting prints, and the exit.
        for (request, setting, exit) in [
            (0, "no", 0),
            (1, "yes", 0),
            (1, "no", 1),
            (1, "", 1),
            (127, "", 127),
        ] {
            let output = std::process::Command::new("sh")
                .arg("-c")
                .arg(format!(
                    "id() {{ echo dev; }}\n\
                     loginctl() {{ case \"$*\" in \
                     '--no-ask-password enable-linger dev') return {request} ;; \
                     'show-user -p Linger --value -- dev') echo '{setting}' ;; \
                     *) exit 99 ;; esac; }}\n{ENABLE_LINGER_SCRIPT}"
                ))
                .output()
                .unwrap();
            let case = format!("request {request}, setting {setting:?}");
            assert_eq!(output.status.code(), Some(exit), "{case}");
            let printed: &[u8] = if exit == 0 { b"" } else { b"dev\n" };
            assert_eq!(output.stdout, printed, "{case}");
        }
    }

    /// The production linger step passes what the host printed and what it
    /// complained about to the right places: the account's name into the
    /// command, and the complaint only into the choice of reason.
    ///
    /// Why it matters: the script, the name check and the outcome have tests
    /// of their own, and every other backend test simulates this step. Both
    /// values are plain text, so exchanging them would compile, show
    /// `<account>` on every host and no longer recognize a refusal.
    #[farhelm_testtrace::test]
    async fn the_real_linger_step_names_the_account_the_host_printed() {
        let root = tempfile::tempdir().unwrap();
        let mut backend = test_system_backend(root.path());
        backend.linger = LingerBehavior::Real;
        // The scripted child stands in for the whole remote side, so nothing
        // here reaches this machine's loginctl.
        backend.launcher = ScriptLauncher::new([
            "echo dev; echo 'Could not enable linger: Access denied' >&2; exit 1".to_string(),
        ]);
        let outcome = backend
            .enable_linger(&ProvisioningTarget::ssh("scripted.example"))
            .await
            .expect("a refusal does not fail the run");
        let ActionOutcome::Degraded(message) = outcome else {
            panic!("a refusal degrades the step: {outcome:?}");
        };
        assert_eq!(
            message,
            linger_degraded_message("Lingering was refused", "dev")
        );
    }

    /// The text the degraded-linger log line carries for a remote host's
    /// stderr has its terminal controls escaped: a screen clear, an OSC 52
    /// clipboard write and an 8-bit CSI come out as visible escape text
    /// rather than as bytes a terminal would act on. The log line writes
    /// exactly this text (`linger_log_stderr`); the log itself is not
    /// captured here.
    ///
    /// Why it matters: the remote host is untrusted, and its stderr is logged
    /// through the Display formatter, which writes control bytes as they are.
    #[farhelm_testtrace::test]
    fn linger_stderr_is_logged_with_its_controls_escaped() {
        let stderr = "  denied\x1b[2J\x1b]52;c;aGk=\x07\u{9b}2J\n";
        let logged = linger_log_stderr(stderr);
        assert!(
            !logged.chars().any(|c| c.is_control()),
            "no raw control character reaches the log: {logged:?}"
        );
        assert!(logged.contains("denied"), "{logged}");
        assert!(logged.contains("\\u{1b}[2J"), "{logged}");
        assert!(logged.contains("\\u{7}"), "{logged}");
    }

    /// Remote absence has a dedicated exit while inspection failures retain
    /// stderr instead of being collapsed into `None`.
    #[farhelm_testtrace::test]
    async fn remote_metadata_distinguishes_absence_from_hash_failure() {
        let root = tempfile::tempdir().unwrap();
        let target = ProvisioningTarget::ssh("scripted.example");
        let digest = "a".repeat(64);
        let passing = ScriptLauncher::new([format!("printf '{digest}  -\\n755\\n'")]);
        let mut backend = test_system_backend(root.path());
        backend.launcher = passing;
        let metadata = backend
            .metadata_on_target(&target, Path::new("/home/a\\b payload"))
            .await
            .expect("stdin-form checksum output should parse")
            .expect("the scripted file should exist");
        assert_eq!(metadata.hash, digest);

        let absent = ScriptLauncher::new(["exit 44".to_string()]);
        backend = test_system_backend(root.path());
        backend.launcher = absent;
        assert!(
            backend
                .metadata_on_target(&target, Path::new("/missing"))
                .await
                .unwrap()
                .is_none()
        );

        let broken =
            ScriptLauncher::new(["printf 'sha256sum missing\\n' >&2; exit 127".to_string()]);
        backend.launcher = broken;
        let error = backend
            .metadata_on_target(&target, Path::new("/unreadable"))
            .await
            .expect_err("hash failures are not absence");
        assert!(error.rendered().contains("sha256sum missing"));
    }

    /// A GNU-first Darwin PATH must still publish received upload sizes.
    /// Linux substitutes only the absolute BSD executable; a bare stat would
    /// reach real GNU stat and fail to produce the final byte count.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn darwin_upload_ignores_path_stat() {
        let root = tempfile::tempdir().unwrap();
        let bin = root.path();
        write_fake_tool(bin, "uname", "printf '%s\\n' Darwin").await;
        write_fake_tool(bin, "stat", "exec /usr/bin/stat \"$@\"").await;
        write_fake_tool(
            bin,
            "native-stat",
            "[ \"$1 $2 $3\" = '-f %z --' ] || exit 91\nexec /usr/bin/stat -c %s -- \"$4\"",
        )
        .await;
        let input = root.path().join("input");
        tokio::fs::write(&input, b"upload bytes").await.unwrap();
        let remote = root.path().join("uploaded bytes");
        let script = upload_script(&remote).unwrap().replace(
            "/usr/bin/stat",
            &shell_path(&bin.join("native-stat")).unwrap(),
        );
        let output = tokio::process::Command::new("sh")
            .args(["-c", &script])
            .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
            .stdin(std::fs::File::open(&input).unwrap())
            .output()
            .await
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        assert_eq!(tokio::fs::read(remote).await.unwrap(), b"upload bytes");
        assert!(
            String::from_utf8(output.stdout)
                .unwrap()
                .lines()
                .any(|line| line == "12")
        );
    }

    /// Update and credential delivery read the target file's mode, including
    /// through a symlink. Darwin's stat uses different flags from GNU stat;
    /// executing both branches prevents a Mac-only repair failure from hiding
    /// behind a fake metadata response. A GNU stat first on PATH must not win
    /// over the system BSD stat on Darwin; the fixture substitutes that path.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn remote_metadata_uses_the_hosts_native_stat() {
        use std::os::unix::fs::PermissionsExt as _;
        let root = tempfile::tempdir().unwrap();
        let bin = root.path().join("bin");
        tokio::fs::create_dir(&bin).await.unwrap();
        let artifact = root.path().join("artifact with spaces");
        tokio::fs::write(&artifact, b"native metadata")
            .await
            .unwrap();
        tokio::fs::set_permissions(&artifact, std::fs::Permissions::from_mode(0o640))
            .await
            .unwrap();
        let link = root.path().join("artifact link");
        std::os::unix::fs::symlink(&artifact, &link).unwrap();
        let expected_hash = hex_sha256(b"native metadata");
        let mut backend = test_system_backend(root.path());
        backend.launcher = Arc::new(FixtureHomeLauncher {
            home: root.path().to_path_buf(),
            bin: bin.clone(),
        });
        for os in ["Darwin", "Linux"] {
            write_fake_tool(&bin, "uname", &format!("printf '%s\\n' {os}")).await;
            let flags = if os == "Darwin" { "-f %Lp" } else { "-c %a" };
            write_fake_tool(
                &bin,
                if os == "Darwin" { "native-stat" } else { "stat" },
                &format!(
                    "[ \"$1 $2 $3 $4\" = {} ] && [ \"$5\" = {} ] || exit 91\nexec /usr/bin/stat -L -c '%a' -- \"$5\"",
                    crate::ssh::shell_quote(&format!("-L {flags} --")),
                    shell_path(&link).unwrap(),
                ),
            )
            .await;
            if os == "Darwin" {
                write_fake_tool(&bin, "stat", "exec /usr/bin/stat \"$@\"").await;
            }
            let metadata = backend
                .metadata_on_target(&ProvisioningTarget::ssh("fixture.example"), &link)
                .await
                .expect("native mode inspection succeeds")
                .expect("the symlink target exists");
            assert_eq!(metadata.hash, expected_hash);
            assert!(matches!(
                backend
                    .install_bytes(
                        &ProvisioningTarget::ssh("fixture.example"),
                        b"native metadata",
                        &link,
                        &root.path().join("unused staging"),
                        0o640,
                    )
                    .await
                    .expect("unchanged artifact inspection succeeds"),
                ActionOutcome::Skipped(_)
            ));
        }
    }

    /// Remote checksum commands keep filenames out of `sha256sum`'s output,
    /// because GNU coreutils escapes backslashes in argument-based output.
    /// The redirection operand still needs shell quoting for spaces and
    /// backslashes, so both forms are part of this command contract.
    #[farhelm_testtrace::test]
    fn remote_sha256sum_uses_quoted_stdin_redirection() {
        for (path, quoted) in [("/tmp/a b", "'/tmp/a b'"), ("/tmp/a\\b", "'/tmp/a\\b'")] {
            assert_eq!(
                remote_sha256sum(&shell_path(Path::new(path)).unwrap()),
                format!("sha256sum < {quoted}")
            );
        }
    }

    /// Run each ssh command's remote shell locally, except that the first
    /// ssh launch fails the way a dropped connection does (exit 255, remote
    /// command never run). Counts ssh launches so a test can see the cleanup
    /// attempt that follows.
    struct FirstSshDropsLauncher {
        ssh_launches: Mutex<usize>,
    }

    impl CommandLauncher for FirstSshDropsLauncher {
        fn spawn(
            &self,
            command: &mut tokio::process::Command,
        ) -> std::io::Result<tokio::process::Child> {
            assert_eq!(command.as_std().get_program().to_string_lossy(), "ssh");
            let launch = {
                let mut launches = self.ssh_launches.lock().unwrap();
                *launches += 1;
                *launches
            };
            let mut child = tokio::process::Command::new("sh");
            if launch == 1 {
                child
                    .arg("-c")
                    .arg("printf '%s\\n' 'Connection closed by remote host' >&2; exit 255");
            } else {
                child
                    .arg("-c")
                    .arg(command.as_std().get_args().last().unwrap());
            }
            super::ssh_stand_in::spawn_remote(command, child)
        }
    }

    /// A dropped connection at the very start of the install step still
    /// removes the uploaded temporary.
    ///
    /// Why: the install step first reads the installed file's metadata, and a
    /// failure there used to return at once, leaving the complete uploaded
    /// payload (tens of megabytes) behind in the host's farhelm or bin
    /// directory; only a failed final verify-and-move cleaned up. Spec: the
    /// metadata read fails, the next ssh command removes the temporary, the
    /// installed file is untouched, and the error still names the original
    /// failure.
    #[farhelm_testtrace::test]
    async fn install_step_failure_before_verification_removes_the_temporary() {
        let root = tempfile::tempdir().unwrap();
        let destination = root.path().join("farhelm");
        let temporary = root.path().join(".farhelm.farhelm-tmp-nonce");
        tokio::fs::write(&destination, b"installed bytes")
            .await
            .unwrap();
        tokio::fs::write(&temporary, b"uploaded payload bytes")
            .await
            .unwrap();
        let launcher = Arc::new(FirstSshDropsLauncher {
            ssh_launches: Mutex::new(0),
        });
        let backend = SystemBackend {
            control_dir: root.path().to_path_buf(),
            linger: LingerBehavior::Simulated(Ok(())),
            launcher: Arc::clone(&launcher) as Arc<dyn CommandLauncher>,
            runtime_units: false,
            one_shot: false,
            helm_store: None,
            fail_before_rename: false,
        };
        let error = backend
            .install_uploaded_source(
                &ProvisioningTarget::ssh("scripted.example"),
                "0000000000000000000000000000000000000000000000000000000000000000",
                &destination,
                &temporary,
                0o755,
            )
            .await
            .expect_err("a dropped connection must fail the install step");
        assert!(
            error.rendered().contains("Connection closed"),
            "the original failure must stay visible: {error:?}"
        );
        assert!(
            *launcher.ssh_launches.lock().unwrap() >= 2,
            "a cleanup command must follow the failure"
        );
        assert!(
            !tokio::fs::try_exists(&temporary).await.unwrap(),
            "the uploaded temporary must not be left behind"
        );
        assert_eq!(
            tokio::fs::read(&destination).await.unwrap(),
            b"installed bytes"
        );
    }

    /// A failed transfer and a successful transfer with the wrong digest both
    /// remove the nonce temporary without replacing the installed binary.
    /// The second case proves that a zero transfer exit is not proof of
    /// payload integrity.
    /// This local remote-shell stand-in executes GNU metadata commands;
    /// native macOS tools cannot establish its upload fixture.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn failed_remote_upload_removes_partial_temporary() {
        let root = tempfile::tempdir().unwrap();
        let destination = root.path().join("farhelm");
        let temporary = root.path().join(".farhelm.nonce");
        let source = root.path().join("source");
        tokio::fs::write(&destination, b"installed bytes")
            .await
            .unwrap();
        tokio::fs::write(&source, b"new bytes").await.unwrap();
        let target = ProvisioningTarget::ssh("scripted.example");
        let prepared = stage_payload(&source).await.unwrap();
        for (bytes, exit_status, diagnostic) in [
            ("partial", 23, "transferring"),
            ("wrong", 0, "uploaded payload digest mismatch"),
        ] {
            let backend = SystemBackend {
                control_dir: root.path().to_path_buf(),
                linger: LingerBehavior::Simulated(Ok(())),
                launcher: Arc::new(ScriptedTransferLauncher {
                    temporary: temporary.clone(),
                    bytes,
                    exit_status,
                    edit: None,
                }),
                runtime_units: false,
                one_shot: false,
                helm_store: None,
                fail_before_rename: false,
            };
            let error = backend
                .upload_path(&target, &prepared, &destination, &temporary)
                .await
                .expect_err("a failed or corrupt transfer must fail its own action");
            assert!(error.rendered().contains(diagnostic), "{error:?}");
            assert_eq!(
                tokio::fs::read(&destination).await.unwrap(),
                b"installed bytes"
            );
            assert!(
                !temporary.exists(),
                "the failed upload must remove its partial file"
            );
        }
    }

    /// Remote cleanup runs before the split upload action creates its current
    /// nonce. An older Farhelm nonce is removed, while the new upload remains
    /// available for the following install action to consume.
    /// The local remote-shell stand-in needs Linux's GNU metadata tools to
    /// reach the cleanup and install boundaries this test observes.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn remote_upload_sweeps_orphaned_temporary_before_creating_nonce() {
        let root = tempfile::tempdir().unwrap();
        let destination = root.path().join("farhelm");
        let temporary = root
            .path()
            .join(".farhelm.farhelm-tmp-550e8400-e29b-41d4-a716-446655440000");
        let orphan = root
            .path()
            .join(".farhelm.farhelm-tmp-123e4567-e89b-12d3-a456-426614174000");
        let source = root.path().join("source");
        tokio::fs::write(&destination, b"installed bytes")
            .await
            .unwrap();
        tokio::fs::write(&orphan, b"orphaned bytes").await.unwrap();
        tokio::fs::write(&source, b"new bytes").await.unwrap();
        let backend = SystemBackend {
            control_dir: root.path().to_path_buf(),
            linger: LingerBehavior::Simulated(Ok(())),
            launcher: Arc::new(ScriptedTransferLauncher {
                temporary: temporary.clone(),
                bytes: "new bytes",
                exit_status: 0,
                edit: None,
            }),
            runtime_units: false,
            one_shot: false,
            helm_store: None,
            fail_before_rename: false,
        };
        let target = ProvisioningTarget::ssh("scripted.example");
        let prepared = stage_payload(&source).await.unwrap();

        backend
            .upload_path(&target, &prepared, &destination, &temporary)
            .await
            .expect("remote upload should complete after orphan cleanup");
        assert!(
            !orphan.exists(),
            "the old nonce must be swept before upload"
        );
        assert!(
            temporary.exists(),
            "the current upload must remain for install"
        );

        backend
            .install_path(&target, &prepared, &destination, &temporary, 0o755)
            .await
            .expect("the verified upload should be installable");
        assert_eq!(tokio::fs::read(&destination).await.unwrap(), b"new bytes");
        assert!(!temporary.exists(), "install consumes the current nonce");
    }

    /// The install step cannot trust the upload step's earlier digest: bytes
    /// at the nonce path may change between separately reported actions.
    /// A mismatch must preserve the installed binary and clean the nonce, even
    /// when the SSH client reports zero for the failed digest check.
    /// The local remote-shell stand-in uses GNU metadata tools, so this
    /// fixture must run on Linux to reach the tampering boundary.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn remote_install_rejects_tampering_after_upload() {
        let root = tempfile::tempdir().unwrap();
        let destination = root.path().join("farhelm");
        let temporary = root.path().join(".farhelm.nonce");
        let source = root.path().join("source");
        tokio::fs::write(&destination, b"installed bytes")
            .await
            .unwrap();
        tokio::fs::write(&source, b"new bytes").await.unwrap();
        let backend = SystemBackend {
            control_dir: root.path().to_path_buf(),
            linger: LingerBehavior::Simulated(Ok(())),
            launcher: Arc::new(super::ssh_stand_in::LyingSsh { omit_record: false }),
            runtime_units: false,
            one_shot: false,
            helm_store: None,
            fail_before_rename: false,
        };
        let target = ProvisioningTarget::ssh("scripted.example");
        let prepared = stage_payload(&source).await.unwrap();
        assert!(matches!(
            backend
                .upload_path(&target, &prepared, &destination, &temporary)
                .await
                .unwrap(),
            ActionOutcome::Completed
        ));
        assert_eq!(tokio::fs::read(&temporary).await.unwrap(), b"new bytes");
        tokio::fs::write(&temporary, b"tampered bytes")
            .await
            .unwrap();
        assert_eq!(
            tokio::fs::read(&temporary).await.unwrap(),
            b"tampered bytes"
        );

        let error = backend
            .install_path(&target, &prepared, &destination, &temporary, 0o755)
            .await
            .expect_err("install must recheck bytes at the nonce path");
        assert!(error.rendered().contains("exit status 76"), "{error:?}");
        assert!(
            error
                .rendered()
                .contains("uploaded payload digest mismatch"),
            "{error:?}"
        );
        assert_eq!(
            tokio::fs::read(&destination).await.unwrap(),
            b"installed bytes"
        );
        assert!(
            !temporary.exists(),
            "failed install must remove the nonce temporary"
        );
    }

    /// Remote orphan cleanup quotes the directory and prefix while retaining
    /// a nonrecursive exact-file and canonical-UUID filter.
    #[farhelm_testtrace::test]
    fn remote_orphan_cleanup_script_is_narrow_and_quoted() {
        let script = orphan_cleanup_script(
            Path::new("/home/user/.local/lib/far helm"),
            ".far helm.farhelm-tmp-",
        )
        .unwrap();
        assert!(script.contains("for path in '/home/user/.local/lib/far helm'/\"$prefix\"*"));
        assert!(script.contains("[ ! -L \"$path\" ]"));
        assert!(
            script.contains(
                "grep -Eq '^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$'"
            )
        );
        assert!(!script.contains("find "));
        assert!(!script.contains("rm -rf"));
    }

    /// Why it matters: withdrawing a credential runs this sweep in the
    /// supervisor's state directory, beside other files, and reports the
    /// credential gone on its word.
    ///
    /// Specified, running the real script: only regular files named with the
    /// given prefix and a canonical UUID go; another file's copy, a near match
    /// and a symlink stay. In a directory that refuses unlinks, or one that
    /// cannot be listed, the failure is returned, and a directory that does not
    /// exist has nothing to remove.
    #[cfg(unix)]
    #[farhelm_testtrace::test]
    async fn removing_temporary_copies_is_narrow_and_reports_failure() {
        const PREFIX: &str = ".github-token.farhelm-tmp-";
        let root = tempfile::tempdir().unwrap();
        let backend = test_system_backend(root.path());
        let target = ProvisioningTarget::Local;
        let state = root.path().join("far helm's state");
        ProvisioningBackend::remove_temporary_copies(&backend, &target, &state, PREFIX)
            .await
            .expect("nothing to remove");

        std::fs::create_dir(&state).unwrap();
        let named = |prefix: &str| state.join(format!("{prefix}{}", uuid::Uuid::new_v4()));
        let copies = [named(PREFIX), named(PREFIX)];
        let keep = [
            state.join("github-token"),
            named(".agent-credentials.farhelm-tmp-"),
            state.join(format!("{PREFIX}not-a-uuid")),
        ];
        for path in copies.iter().chain(&keep) {
            std::fs::write(path, b"fictional").unwrap();
        }
        let link = named(PREFIX);
        std::os::unix::fs::symlink(&keep[0], &link).unwrap();

        set_mode(&state, 0o500).await.unwrap();
        assert!(
            std::fs::remove_file(&copies[0]).is_err(),
            "premise: the directory refuses unlinks (not running as root)"
        );
        // 0o300 allows the unlink but hides the names the sweep looks for.
        for mode in [0o500, 0o300] {
            set_mode(&state, mode).await.unwrap();
            let failed =
                ProvisioningBackend::remove_temporary_copies(&backend, &target, &state, PREFIX)
                    .await;
            set_mode(&state, 0o700).await.unwrap();
            assert!(
                failed
                    .expect_err("a copy is still there")
                    .rendered()
                    .contains("removing temporary copies on the host"),
                "{mode:o}"
            );
            assert!(copies.iter().all(|copy| copy.exists()), "{mode:o}");
        }

        ProvisioningBackend::remove_temporary_copies(&backend, &target, &state, PREFIX)
            .await
            .unwrap();
        for copy in &copies {
            assert!(!copy.exists(), "{} stayed", copy.display());
        }
        for path in &keep {
            assert!(path.is_file(), "{} was removed", path.display());
        }
        assert!(
            std::fs::symlink_metadata(&link).is_ok(),
            "the symlink stays"
        );
    }

    /// Why it matters: a credential is recorded as withdrawn when this script
    /// succeeds, and never looked for again. A host where the name check itself
    /// cannot run must not read as a host without copies.
    ///
    /// Specified, running the real script with only `rm` on the child's
    /// `PATH`: a leftover copy stays and the script fails.
    #[cfg(unix)]
    #[farhelm_testtrace::test]
    fn an_orphan_cleanup_that_cannot_check_names_fails() {
        const PREFIX: &str = ".github-token.farhelm-tmp-";
        let root = tempfile::tempdir().unwrap();
        let (bin, state) = (root.path().join("bin"), root.path().join("state"));
        std::fs::create_dir(&bin).unwrap();
        std::fs::create_dir(&state).unwrap();
        std::os::unix::fs::symlink("/bin/rm", bin.join("rm")).unwrap();
        let copy = state.join(format!("{PREFIX}{}", uuid::Uuid::new_v4()));
        std::fs::write(&copy, b"fictional").unwrap();
        let script = orphan_cleanup_script(&state, PREFIX).unwrap();
        let run = |path: &Path| {
            std::process::Command::new("/bin/sh")
                .args(["-c", &script])
                .env("PATH", path)
                .output()
                .unwrap()
                .status
        };

        assert!(!run(&bin).success(), "grep is missing");
        assert!(copy.exists(), "premise: nothing removed the copy");
        assert!(run(Path::new("/usr/bin:/bin")).success());
        assert!(!copy.exists(), "premise: the script works with grep");
    }

    /// Local convergence streams hashes, installs one immutable payload
    /// snapshot, refuses unsafe temporary state, and preserves installed
    /// bytes across every pre-rename failure.
    #[farhelm_testtrace::test]
    async fn local_atomic_install_converges_binary_and_unit_content() {
        let root = tempfile::tempdir().unwrap();
        let mut backend = test_system_backend(root.path());
        let target = ProvisioningTarget::Local;
        for (name, mode) in [("farhelm", 0o755), ("unit.service", 0o644)] {
            let destination = root.path().join(name);
            let temporary = root.path().join(format!(".{name}.tmp"));
            let source = root.path().join(format!("{name}.source"));
            tokio::fs::write(&source, b"first").await.unwrap();
            install_test_payload(&backend, &target, &source, &destination, &temporary, mode)
                .await
                .unwrap();
            let orphan = root.path().join(format!(
                ".{name}.farhelm-tmp-550e8400-e29b-41d4-a716-446655440000"
            ));
            tokio::fs::write(&orphan, b"orphaned payload")
                .await
                .unwrap();
            let near_match = root.path().join(format!(".{name}.farhelm-tmp-not-a-uuid"));
            tokio::fs::write(&near_match, b"keep me").await.unwrap();
            #[cfg(unix)]
            {
                let victim = root.path().join(format!("{name}-orphan-victim"));
                let symlink = root.path().join(format!(
                    ".{name}.farhelm-tmp-123e4567-e89b-12d3-a456-426614174000"
                ));
                tokio::fs::write(&victim, b"keep me too").await.unwrap();
                std::os::unix::fs::symlink(&victim, &symlink).unwrap();
            }
            install_test_payload(&backend, &target, &source, &destination, &temporary, mode)
                .await
                .unwrap();
            assert!(!orphan.exists(), "a later install removes an owned orphan");
            assert!(near_match.exists(), "a near-match remains untouched");
            #[cfg(unix)]
            assert!(
                tokio::fs::symlink_metadata(root.path().join(format!(
                    ".{name}.farhelm-tmp-123e4567-e89b-12d3-a456-426614174000"
                )))
                .await
                .is_ok(),
                "symlink candidates are not removed"
            );
            set_mode(&destination, 0o600).await.unwrap();
            assert!(matches!(
                install_test_payload(&backend, &target, &source, &destination, &temporary, mode)
                    .await
                    .unwrap(),
                ActionOutcome::Skipped(_)
            ));
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                tokio::fs::metadata(&destination)
                    .await
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o7777,
                mode
            );
            tokio::fs::write(&source, b"second").await.unwrap();
            install_test_payload(&backend, &target, &source, &destination, &temporary, mode)
                .await
                .unwrap();
            assert_eq!(tokio::fs::read(&destination).await.unwrap(), b"second");
            tokio::fs::write(&source, b"third").await.unwrap();
            backend.fail_before_rename = true;
            assert!(
                install_test_payload(&backend, &target, &source, &destination, &temporary, mode)
                    .await
                    .is_err()
            );
            backend.fail_before_rename = false;
            assert_eq!(tokio::fs::read(&destination).await.unwrap(), b"second");
            assert!(!temporary.exists());
        }

        let source = root.path().join("snapshot-source");
        let destination = root.path().join("snapshot-destination");
        let temporary = root.path().join(".snapshot-destination.tmp");
        tokio::fs::write(&source, b"validated bytes").await.unwrap();
        let prepared = stage_payload(&source).await.unwrap();
        tokio::fs::write(&source, b"replacement bytes")
            .await
            .unwrap();
        backend
            .install_path(&target, &prepared, &destination, &temporary, 0o755)
            .await
            .unwrap();
        assert_eq!(
            tokio::fs::read(&destination).await.unwrap(),
            b"validated bytes"
        );

        #[cfg(unix)]
        {
            let victim = root.path().join("symlink-victim");
            let destination = root.path().join("symlink-destination");
            let temporary = root.path().join(".symlink-destination.tmp");
            let source = root.path().join("symlink-source");
            tokio::fs::write(&victim, b"victim").await.unwrap();
            tokio::fs::write(&source, b"installed").await.unwrap();
            std::os::unix::fs::symlink(&victim, &temporary).unwrap();
            install_test_payload(&backend, &target, &source, &destination, &temporary, 0o755)
                .await
                .unwrap();
            assert_eq!(tokio::fs::read(&victim).await.unwrap(), b"victim");
            assert_eq!(tokio::fs::read(&destination).await.unwrap(), b"installed");
        }

        let blocked_temporary = root.path().join("blocked-temporary");
        let blocked_destination = root.path().join("blocked-destination");
        let blocked_source = root.path().join("blocked-source");
        tokio::fs::create_dir(&blocked_temporary).await.unwrap();
        tokio::fs::write(&blocked_destination, b"preserved")
            .await
            .unwrap();
        tokio::fs::write(&blocked_source, b"replacement")
            .await
            .unwrap();
        let error = install_test_payload(
            &backend,
            &target,
            &blocked_source,
            &blocked_destination,
            &blocked_temporary,
            0o755,
        )
        .await
        .expect_err("a non-file temporary cannot be ignored as absent");
        assert!(error.context.contains("removing file"));
        assert_eq!(
            tokio::fs::read(&blocked_destination).await.unwrap(),
            b"preserved"
        );

        let large = root.path().join("large-installed-artifact");
        let large_bytes = vec![b'x'; PAYLOAD_COPY_BUFFER * 3 + 17];
        tokio::fs::write(&large, &large_bytes).await.unwrap();
        let metadata = backend
            .metadata_on_target(&target, &large)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(metadata.hash, hex_sha256(&large_bytes));

        let unit = root.path().join("content.service");
        let unit_temporary = root.path().join(".content.service.tmp");
        backend
            .install_bytes(&target, b"first unit", &unit, &unit_temporary, 0o644)
            .await
            .unwrap();
        assert!(matches!(
            backend
                .install_bytes(&target, b"first unit", &unit, &unit_temporary, 0o644,)
                .await
                .unwrap(),
            ActionOutcome::Skipped(_)
        ));
        backend
            .install_bytes(&target, b"second unit", &unit, &unit_temporary, 0o644)
            .await
            .unwrap();
        backend.fail_before_rename = true;
        assert!(
            backend
                .install_bytes(&target, b"third unit", &unit, &unit_temporary, 0o644,)
                .await
                .is_err()
        );
        assert_eq!(tokio::fs::read(&unit).await.unwrap(), b"second unit");
        assert!(!unit_temporary.exists());
    }

    /// Step transitions publish feed revisions and retain running/pending,
    /// completed/skipped/degraded, and failed states for rereads.
    ///
    /// Why the revision is measured between the first step and the second: a
    /// screen rereads the run only when the feed moves, and registering and
    /// connecting the host move it too. Between these two points, with the
    /// connection settled, the steps' own changes are the only cause this test
    /// adds, so a run that stopped announcing them would leave the screen on a
    /// step long finished, and fails here.
    #[farhelm_testtrace::test]
    async fn per_step_progress_and_feed_transitions_are_observable() {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        *backend.skip.lock().unwrap() = Some("install-farhelm".to_string());
        *backend.linger.lock().unwrap() = Some(Err("Lingering was refused".to_string()));
        backend
            .block_first
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let provisioner = service(&harness, backend.clone(), root.path());
        let mut revisions = harness.manager.events().subscribe();
        let initial_revision = *revisions.borrow_and_update();
        let response = provisioner
            .probe(ProbeRequest {
                target: ProbeDestination::Ssh {
                    destination: "per-step.example".to_string(),
                    tailscale: None,
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            })
            .await
            .unwrap();
        let ProbeResponse::Provisionable { probe_id, .. } = response else {
            panic!("expected plan")
        };
        let accepted = provisioner.start_add(ordinary_add(probe_id)).await.unwrap();
        backend.entered.notified().await;
        let running = provisioner.view(accepted.host_id).await.unwrap();
        assert_eq!(running.steps[0].status, StepStatus::Running);
        assert!(
            running.steps[1..]
                .iter()
                .all(|step| step.status == StepStatus::Pending)
        );
        revisions.changed().await.unwrap();
        assert!(*revisions.borrow_and_update() > initial_revision);
        harness.await_refreshed(accepted.host_id).await;
        let at_second_step = Arc::new(Mutex::new(None));
        *backend.on_operation.lock().unwrap() = Some(("upload-farhelm", {
            let feed = harness.manager.events().subscribe();
            let at_second_step = Arc::clone(&at_second_step);
            Box::new(move || *at_second_step.lock().unwrap() = Some(*feed.borrow()))
        }));
        let during_first_step = *revisions.borrow_and_update();
        backend.release.notify_one();
        let completed = wait_finished(&provisioner, accepted.host_id).await;
        let at_second_step = at_second_step
            .lock()
            .unwrap()
            .expect("the upload is the second step");
        // Two changes lie between the samples, and each moves the feed by one.
        assert!(
            at_second_step >= during_first_step + 2,
            "the end of one step and the start of the next must both reach the feed: \
             {during_first_step} to {at_second_step}"
        );
        assert!(
            completed
                .steps
                .iter()
                .any(|step| step.status == StepStatus::Completed)
        );
        assert!(
            completed
                .steps
                .iter()
                .any(|step| step.status == StepStatus::Skipped)
        );
        assert!(
            completed
                .steps
                .iter()
                .any(|step| step.status == StepStatus::Degraded)
        );

        let failing = FakeBackend::absent(root.path().to_path_buf());
        *failing.fail.lock().unwrap() = Some("daemon-reload".to_string());
        let failing_service = service(&harness, failing, root.path());
        let response = failing_service
            .probe(ProbeRequest {
                target: ProbeDestination::Ssh {
                    destination: "per-step-failing.example".to_string(),
                    tailscale: None,
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            })
            .await
            .unwrap();
        let ProbeResponse::Provisionable { probe_id, .. } = response else {
            panic!("expected plan")
        };
        let accepted = failing_service
            .start_add(ordinary_add(probe_id))
            .await
            .unwrap();
        let failed = wait_finished(&failing_service, accepted.host_id).await;
        assert!(
            failed
                .steps
                .iter()
                .any(|step| step.status == StepStatus::Failed)
        );
    }

    /// Build a tiny but real `.tar.gz` archive at `<dir>/<package>-<target>.tar.gz`,
    /// nesting one member under `<package>-<target>/` — the dist archive
    /// layout both `DirectoryPayloads` and `ReleasePayloadSource` must
    /// locate `member` inside by basename rather than by an exact path.
    fn write_release_archive(
        dir: &Path,
        package: &str,
        target: &str,
        member: &str,
        contents: &[u8],
    ) {
        let archive_path = dir.join(format!("{package}-{target}.tar.gz"));
        let file = std::fs::File::create(&archive_path).unwrap();
        let encoder = flate2::write::GzEncoder::new(file, flate2::Compression::default());
        let mut builder = tar::Builder::new(encoder);
        let mut header = tar::Header::new_gnu();
        header.set_size(contents.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        builder
            .append_data(
                &mut header,
                format!("{package}-{target}/{member}"),
                contents,
            )
            .unwrap();
        builder.into_inner().unwrap().finish().unwrap();
    }

    /// Append one bare member (no nesting) directly at `path` inside a tar
    /// builder — used to construct archives with zero or several members
    /// sharing `path`'s basename, which [`write_release_archive`]'s
    /// one-member-per-call shape cannot produce.
    fn append_tar_member(
        builder: &mut tar::Builder<flate2::write::GzEncoder<std::fs::File>>,
        path: &str,
        contents: &[u8],
    ) {
        let mut header = tar::Header::new_gnu();
        header.set_size(contents.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        builder.append_data(&mut header, path, contents).unwrap();
    }

    /// Build a release archive whose one entry named `member` is NOT a
    /// regular file — a directory, symlink, or hard link — the shape F3
    /// (review round 1) rejects outright rather than silently excluding
    /// from the exactly-one count or, worse, staging as if it were the
    /// binary.
    fn write_archive_with_non_regular_member(
        dir: &Path,
        package: &str,
        target: &str,
        member: &str,
        entry_type: tar::EntryType,
    ) {
        let archive_path = dir.join(format!("{package}-{target}.tar.gz"));
        let file = std::fs::File::create(&archive_path).unwrap();
        let encoder = flate2::write::GzEncoder::new(file, flate2::Compression::default());
        let mut builder = tar::Builder::new(encoder);
        let mut header = tar::Header::new_gnu();
        header.set_entry_type(entry_type);
        header.set_size(0);
        let entry_path = format!("{package}-{target}/{member}");
        match entry_type {
            tar::EntryType::Symlink | tar::EntryType::Link => {
                builder
                    .append_link(&mut header, &entry_path, "elsewhere-in-the-archive")
                    .unwrap();
            }
            _ => {
                header.set_cksum();
                builder
                    .append_data(&mut header, &entry_path, std::io::empty())
                    .unwrap();
            }
        }
        builder.into_inner().unwrap().finish().unwrap();
    }

    /// List `<cache>/<asset>.*.bin` snapshot files for `asset` inside `dir`.
    /// `DirectoryPayloads`' per-call snapshots are uniquely named
    /// (F2, review round 2), so there is no single fixed destination path
    /// left to assert about — tests instead assert about the whole
    /// matching SET. Built on `read_dir`, which enumerates directory
    /// entries without following them, so a hypothetical dangling symlink
    /// left by a broken implementation would still show up here — unlike
    /// `Path::exists()`, which follows symlinks and would report `false`
    /// for exactly that broken case (F11, review round 2).
    fn extracted_snapshot_files(dir: &Path, asset: &str) -> Vec<PathBuf> {
        let Ok(entries) = std::fs::read_dir(dir.join(DIRECTORY_PAYLOAD_CACHE)) else {
            return Vec::new();
        };
        let prefix = format!("{asset}.");
        entries
            .flatten()
            .filter(|entry| {
                entry
                    .file_name()
                    .to_str()
                    .is_some_and(|name| name.starts_with(&prefix) && name.ends_with(".bin"))
            })
            .map(|entry| entry.path())
            .collect()
    }

    /// Spec: `DirectoryPayloads` extracts the `farhelm` binary out of the
    /// published archive, for both Linux provisioning architectures, landing
    /// under the Farhelm-owned cache with mode 0755 — the happy path plan
    /// lines 467–475 ask for, run against tiny real archives built in-test
    /// rather than committed binary fixtures (3b commits the signed release
    /// fixture set).
    ///
    /// F12 (review round 1) pins the RETURNED PATH's shape — inside
    /// `.farhelm_extract_tmp/`, named after the published asset — without
    /// pinning an exact filename, since F2 (review round 2) makes every
    /// call's destination a uniquely named private snapshot rather than a
    /// name shared across calls. F9 (review round 2) also assigns the SOURCE
    /// files distinct, non-executable modes before materializing, and
    /// requires those modes — not just their bytes — to survive unchanged:
    /// a regression that `chmod 0755`d the operator's own archive instead
    /// of only the extracted output would satisfy every earlier assertion
    /// here and still be a real bug.
    #[farhelm_testtrace::test]
    async fn directory_payloads_extracts_farhelm_for_both_arches() {
        use std::os::unix::fs::PermissionsExt as _;

        let dir = tempfile::tempdir().unwrap();
        let mut original_archives = std::collections::HashMap::new();
        for arch in [PayloadTarget::LinuxX86_64, PayloadTarget::LinuxAarch64] {
            let archive = farhelm_archive_for(arch);
            write_release_archive(
                dir.path(),
                archive.package,
                archive.target,
                archive.member,
                format!("farhelm-bytes-{arch:?}").as_bytes(),
            );
            // A non-executable mode so a regression that chmods the SOURCE
            // instead of only its extracted output cannot hide behind a
            // content-only comparison (F9, review round 2).
            std::fs::set_permissions(
                dir.path().join(archive_name(archive)),
                std::fs::Permissions::from_mode(0o640),
            )
            .unwrap();
            original_archives.insert(
                arch,
                std::fs::read(dir.path().join(archive_name(archive))).unwrap(),
            );
        }
        let payloads = DirectoryPayloads::new(
            dir.path().to_path_buf(),
            dir.path().join(DIRECTORY_PAYLOAD_CACHE),
        );
        for arch in [PayloadTarget::LinuxX86_64, PayloadTarget::LinuxAarch64] {
            let archive = farhelm_archive_for(arch);
            let extracted_dir = dir.path().join(DIRECTORY_PAYLOAD_CACHE);
            let farhelm_asset = archive_name(archive);

            let farhelm_path = payloads.path(arch).await.unwrap();
            assert_eq!(
                farhelm_path.parent(),
                Some(extracted_dir.as_path()),
                "the returned path must live in the Farhelm-owned materialization cache"
            );
            assert!(
                farhelm_path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with(&format!("{farhelm_asset}."))
                        && name.ends_with(".bin")),
                "the returned filename must be {farhelm_asset}.<unique>.bin, got {farhelm_path:?}"
            );
            assert_eq!(
                std::fs::read(&farhelm_path).unwrap(),
                format!("farhelm-bytes-{arch:?}").as_bytes()
            );
            assert_eq!(
                std::fs::metadata(&farhelm_path)
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o777,
                0o755,
                "extracted farhelm binary must be executable"
            );

            assert_eq!(
                std::fs::read(dir.path().join(archive_name(archive))).unwrap(),
                original_archives[&arch],
                "materialization must never mutate the operator's staged archive"
            );
            assert_eq!(
                std::fs::metadata(dir.path().join(archive_name(archive)))
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o777,
                0o640,
                "materialization must never change the operator's staged archive's mode"
            );
        }
    }

    /// Spec: an absent source asset names the exact path `DirectoryPayloads`
    /// expected to find it at, so an operator staging the directory gets a
    /// specific, actionable path rather than a generic "not found".
    #[farhelm_testtrace::test]
    async fn directory_payloads_missing_file_names_the_expected_path() {
        let dir = tempfile::tempdir().unwrap();
        let payloads = DirectoryPayloads::new(
            dir.path().to_path_buf(),
            dir.path().join(DIRECTORY_PAYLOAD_CACHE),
        );
        let error = payloads.path(PayloadTarget::LinuxX86_64).await.unwrap_err();
        let expected = dir.path().join(archive_name(farhelm_archive_for(
            PayloadTarget::LinuxX86_64,
        )));
        assert!(
            format!("{error:#}").contains(&expected.display().to_string()),
            "error must name {}: {error:#}",
            expected.display()
        );
    }

    /// Spec (F10, review round 2): `require_regular_file`'s non-regular
    /// branch is reachable at the published SOURCE path, not only inside a
    /// tar archive (a different code path entirely) — here the expected
    /// archive path is itself a directory.
    #[farhelm_testtrace::test]
    async fn directory_payloads_reports_a_directory_at_the_source_path_as_non_regular() {
        let dir = tempfile::tempdir().unwrap();
        let archive = farhelm_archive_for(PayloadTarget::LinuxX86_64);
        std::fs::create_dir_all(dir.path().join(archive_name(archive))).unwrap();
        let payloads = DirectoryPayloads::new(
            dir.path().to_path_buf(),
            dir.path().join(DIRECTORY_PAYLOAD_CACHE),
        );
        let error = payloads.path(PayloadTarget::LinuxX86_64).await.unwrap_err();
        let message = format!("{error:#}");
        assert!(
            message.contains("is not a regular file"),
            "a directory at the source path must be reported as present but non-regular: \
             {message}"
        );
        assert!(
            !message.contains("does not exist"),
            "a directory at the source path must not be reported as absent: {message}"
        );
    }

    /// Spec (F10, review round 2): a metadata failure that is NOT
    /// `NotFound` — a symlink loop, deterministically — must retain its
    /// underlying filesystem error rather than being folded into either
    /// the "missing asset" or the "not a regular file" message. Without
    /// this, swapping `std::fs::metadata` back for `Path::is_file()` could
    /// collapse this case into "missing asset" and the suite would stay
    /// green.
    #[farhelm_testtrace::test]
    async fn directory_payloads_reports_a_symlink_loop_as_an_inspection_failure_not_absence() {
        let dir = tempfile::tempdir().unwrap();
        let archive = farhelm_archive_for(PayloadTarget::LinuxX86_64);
        let looped_path = dir.path().join(archive_name(archive));
        std::os::unix::fs::symlink(&looped_path, &looped_path).unwrap();
        let payloads = DirectoryPayloads::new(
            dir.path().to_path_buf(),
            dir.path().join(DIRECTORY_PAYLOAD_CACHE),
        );
        let error = payloads.path(PayloadTarget::LinuxX86_64).await.unwrap_err();
        let message = format!("{error:#}");
        assert!(
            !message.contains("does not exist"),
            "a symlink loop must not be reported as absence: {message}"
        );
        assert!(
            !message.contains("is not a regular file"),
            "a symlink loop is a metadata failure, not a present-but-wrong-type object: {message}"
        );
        assert!(
            message.contains("inspecting"),
            "a symlink loop must retain the underlying inspection failure: {message}"
        );
    }

    /// Spec: zero members named `member` refuses with the exact wording
    /// plan line 460 specifies — an archive whose one file happens not to
    /// be called `farhelm` must not be silently accepted as if it were.
    /// F13 (review round 1) / F11 (review round 2): also proves no
    /// destination is EVER created — checked by listing the Farhelm cache for
    /// this asset rather than a single fixed path, per F2's per-call
    /// unique naming.
    #[farhelm_testtrace::test]
    async fn directory_payloads_refuses_an_archive_with_no_matching_member() {
        let dir = tempfile::tempdir().unwrap();
        let archive = farhelm_archive_for(PayloadTarget::LinuxX86_64);
        write_release_archive(
            dir.path(),
            archive.package,
            archive.target,
            "not-farhelm",
            b"nope",
        );
        let payloads = DirectoryPayloads::new(
            dir.path().to_path_buf(),
            dir.path().join(DIRECTORY_PAYLOAD_CACHE),
        );
        let error = payloads.path(PayloadTarget::LinuxX86_64).await.unwrap_err();
        assert_eq!(
            format!("{error:#}"),
            format!(
                "{} contains 0 members named farhelm; expected exactly one",
                archive_name(archive)
            )
        );
        assert!(
            extracted_snapshot_files(dir.path(), &archive_name(archive)).is_empty(),
            "a refused archive must never produce a staged destination"
        );
    }

    /// Spec: several members sharing the same basename refuse the same way
    /// zero does — the extractor must not silently pick one of two
    /// candidates, since a dist archive that ever carried two `farhelm`
    /// entries would mean the release build itself went wrong. F13 (review
    /// round 1) / F11 (review round 2): also proves no destination is
    /// created — see the sibling zero-match test's docstring.
    #[farhelm_testtrace::test]
    async fn directory_payloads_refuses_an_archive_with_several_matching_members() {
        let dir = tempfile::tempdir().unwrap();
        let archive = farhelm_archive_for(PayloadTarget::LinuxX86_64);
        let archive_path = dir.path().join(archive_name(archive));
        let file = std::fs::File::create(&archive_path).unwrap();
        let encoder = flate2::write::GzEncoder::new(file, flate2::Compression::default());
        let mut builder = tar::Builder::new(encoder);
        append_tar_member(&mut builder, "a/farhelm", b"one");
        append_tar_member(&mut builder, "b/farhelm", b"two");
        builder.into_inner().unwrap().finish().unwrap();
        let payloads = DirectoryPayloads::new(
            dir.path().to_path_buf(),
            dir.path().join(DIRECTORY_PAYLOAD_CACHE),
        );
        let error = payloads.path(PayloadTarget::LinuxX86_64).await.unwrap_err();
        assert_eq!(
            format!("{error:#}"),
            format!(
                "{} contains 2 members named farhelm; expected exactly one",
                archive_name(archive)
            )
        );
        assert!(
            extracted_snapshot_files(dir.path(), &archive_name(archive)).is_empty(),
            "a refused archive must never produce a staged destination"
        );
    }

    /// Spec (F3, review round 1, SHOULD-FIX): a same-named directory,
    /// symlink, or hard link entry makes the archive malformed rather than
    /// silently dropping out of the count or becoming staged content —
    /// refused for each shape. F11 (review round 2): the cleanup assertion
    /// lists the Farhelm cache for this asset rather than checking a single
    /// fixed path with `Path::exists()`, which follows symlinks and would
    /// have reported `false` for a dangling one left behind by a broken
    /// implementation even though a real entry remained.
    #[farhelm_testtrace::test]
    async fn directory_payloads_refuses_a_non_regular_entry_sharing_the_members_name() {
        for entry_type in [
            tar::EntryType::Directory,
            tar::EntryType::Symlink,
            tar::EntryType::Link,
        ] {
            let dir = tempfile::tempdir().unwrap();
            let archive = farhelm_archive_for(PayloadTarget::LinuxX86_64);
            write_archive_with_non_regular_member(
                dir.path(),
                archive.package,
                archive.target,
                archive.member,
                entry_type,
            );
            let payloads = DirectoryPayloads::new(
                dir.path().to_path_buf(),
                dir.path().join(DIRECTORY_PAYLOAD_CACHE),
            );
            let error = payloads.path(PayloadTarget::LinuxX86_64).await.unwrap_err();
            assert!(
                format!("{error:#}").contains("not a regular file"),
                "{entry_type:?} entry must be refused as malformed: {error:#}"
            );
            assert!(
                extracted_snapshot_files(dir.path(), &archive_name(archive)).is_empty(),
                "{entry_type:?} entry must never produce a staged destination"
            );
        }
    }

    /// Spec (F13, review round 1) / F2 (review round 2): a malformed
    /// archive must never disturb an existing snapshot that legitimately
    /// belongs to an earlier generation, and must never add a new one of
    /// its own. Seeds `<cache>/<asset>.sentinel.bin` — the shape a real
    /// earlier successful call would have left, since F2 makes every
    /// destination a private per-call snapshot rather than a name shared
    /// across calls — with sentinel bytes and a distinct mode, then
    /// attempts extraction from a several-members archive and requires the
    /// sentinel untouched and no additional snapshot present.
    #[farhelm_testtrace::test]
    async fn directory_payloads_preserves_existing_snapshots_when_extraction_fails() {
        use std::os::unix::fs::PermissionsExt as _;

        let dir = tempfile::tempdir().unwrap();
        let archive = farhelm_archive_for(PayloadTarget::LinuxX86_64);
        let archive_path = dir.path().join(archive_name(archive));
        let file = std::fs::File::create(&archive_path).unwrap();
        let encoder = flate2::write::GzEncoder::new(file, flate2::Compression::default());
        let mut builder = tar::Builder::new(encoder);
        append_tar_member(&mut builder, "a/farhelm", b"one");
        append_tar_member(&mut builder, "b/farhelm", b"two");
        builder.into_inner().unwrap().finish().unwrap();

        let extracted_dir = dir.path().join(DIRECTORY_PAYLOAD_CACHE);
        std::fs::create_dir_all(&extracted_dir).unwrap();
        let sentinel = extracted_dir.join(format!("{}.sentinel.bin", archive_name(archive)));
        std::fs::write(&sentinel, b"sentinel").unwrap();
        std::fs::set_permissions(&sentinel, std::fs::Permissions::from_mode(0o600)).unwrap();

        let payloads = DirectoryPayloads::new(
            dir.path().to_path_buf(),
            dir.path().join(DIRECTORY_PAYLOAD_CACHE),
        );
        payloads.path(PayloadTarget::LinuxX86_64).await.unwrap_err();

        assert_eq!(
            std::fs::read(&sentinel).unwrap(),
            b"sentinel",
            "a failed extraction must not touch an existing snapshot's bytes"
        );
        assert_eq!(
            std::fs::metadata(&sentinel).unwrap().permissions().mode() & 0o777,
            0o600,
            "a failed extraction must not touch an existing snapshot's mode"
        );
        assert_eq!(
            extracted_snapshot_files(dir.path(), &archive_name(archive)),
            vec![sentinel],
            "a failed extraction must not add any new snapshot"
        );
    }

    /// Spec (F2, review round 2, DECISION: per-call private snapshot):
    /// `DirectoryPayloads::path` materializes into a UNIQUE file on every
    /// call and never overwrites a name shared with another call. Two
    /// calls straddling a source refresh must return DISTINCT paths, and
    /// each must keep returning the bytes it was actually built from — the
    /// first caller's snapshot surviving the second caller's own
    /// materialization is exactly the generation-handoff safety a shared
    /// destination name did not, by itself, provide.
    #[farhelm_testtrace::test]
    async fn directory_payloads_snapshots_are_private_and_survive_a_later_refresh() {
        let dir = tempfile::tempdir().unwrap();
        let archive = farhelm_archive_for(PayloadTarget::LinuxX86_64);
        write_release_archive(
            dir.path(),
            archive.package,
            archive.target,
            archive.member,
            b"generation-one",
        );

        let payloads = DirectoryPayloads::new(
            dir.path().to_path_buf(),
            dir.path().join(DIRECTORY_PAYLOAD_CACHE),
        );
        let farhelm_path_one = payloads.path(PayloadTarget::LinuxX86_64).await.unwrap();

        // Replace the staged asset under the SAME published name.
        write_release_archive(
            dir.path(),
            archive.package,
            archive.target,
            archive.member,
            b"generation-two",
        );

        let farhelm_path_two = payloads.path(PayloadTarget::LinuxX86_64).await.unwrap();

        assert_ne!(
            farhelm_path_one, farhelm_path_two,
            "each call must get its own private snapshot file"
        );
        assert_eq!(std::fs::read(&farhelm_path_two).unwrap(), b"generation-two");
        // The FIRST caller's snapshot must remain exactly what it was
        // handed — the second call's materialization is not permitted to
        // reach back and disturb it.
        assert_eq!(
            std::fs::read(&farhelm_path_one).unwrap(),
            b"generation-one",
            "an earlier caller's snapshot must survive a later materialization"
        );
    }

    /// Crash recovery may remove only old staging files owned by this source.
    ///
    /// The active guard is part of the behavior under test: a second caller
    /// must leave an old-looking file alone while the first materialization
    /// is active, then the next idle use may remove it. The same fixture pins
    /// the filename, symlink, hard link, directory, and legacy-cache boundaries
    /// so a broader cleanup cannot silently consume operator state. Everything
    /// planted in the cache is old except the one file that must survive for
    /// being young, so age is never what spares the others.
    #[farhelm_testtrace::test]
    fn directory_payloads_sweeps_only_idle_farhelm_staging_files() {
        /// Give `path` itself, never what it links to, an ancient
        /// modification time.
        fn age(path: &Path) {
            use std::os::unix::ffi::OsStrExt as _;
            use std::os::unix::fs::MetadataExt as _;

            let name = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
            let ancient = libc::timespec {
                tv_sec: 1,
                tv_nsec: 0,
            };
            // SAFETY: `name` is a live C string and both timespec values are
            // valid for the duration of the call.
            let aged = unsafe {
                libc::utimensat(
                    libc::AT_FDCWD,
                    name.as_ptr(),
                    [ancient, ancient].as_ptr(),
                    libc::AT_SYMLINK_NOFOLLOW,
                )
            };
            assert_eq!(aged, 0, "{}", std::io::Error::last_os_error());
            assert!(std::fs::symlink_metadata(path).unwrap().mtime() < 3600);
        }

        let dir = tempfile::tempdir().unwrap();
        let cache = dir.path().join(DIRECTORY_PAYLOAD_CACHE);
        ensure_private_extracted_dir(&cache).unwrap();
        // Hold the cache active before planting the old-looking candidate;
        // otherwise the first registration would correctly sweep it as an
        // orphan before the liveness boundary can be exercised.
        let active = begin_materialization(&cache);

        let stale = cache.join(format!(
            "{DIRECTORY_PAYLOAD_STAGE_PREFIX}550e8400-e29b-41d4-a716-446655440000{DIRECTORY_PAYLOAD_STAGE_SUFFIX}"
        ));
        std::fs::write(&stale, b"abandoned staging bytes").unwrap();

        let young = cache.join(format!(
            "{DIRECTORY_PAYLOAD_STAGE_PREFIX}young{DIRECTORY_PAYLOAD_STAGE_SUFFIX}"
        ));
        std::fs::write(&young, b"active-looking staging").unwrap();
        let unrelated = cache.join(".tmp-unrelated");
        std::fs::write(&unrelated, b"operator file").unwrap();
        let matching_directory = cache.join(format!(
            "{DIRECTORY_PAYLOAD_STAGE_PREFIX}directory{DIRECTORY_PAYLOAD_STAGE_SUFFIX}"
        ));
        std::fs::create_dir(&matching_directory).unwrap();
        let victim = dir.path().join("outside-victim");
        std::fs::write(&victim, b"outside").unwrap();
        let matching_link = cache.join(format!(
            "{DIRECTORY_PAYLOAD_STAGE_PREFIX}link{DIRECTORY_PAYLOAD_STAGE_SUFFIX}"
        ));
        std::os::unix::fs::symlink(&victim, &matching_link).unwrap();
        let hardlink_source = dir.path().join("hardlink-source");
        std::fs::write(&hardlink_source, b"shared ownership").unwrap();
        let matching_hardlink = cache.join(format!(
            "{DIRECTORY_PAYLOAD_STAGE_PREFIX}hardlink{DIRECTORY_PAYLOAD_STAGE_SUFFIX}"
        ));
        std::fs::hard_link(&hardlink_source, &matching_hardlink).unwrap();
        let legacy = dir.path().join(".extracted");
        std::fs::create_dir(&legacy).unwrap();
        std::fs::write(legacy.join("legacy-snapshot"), b"leave untouched").unwrap();
        for old in [
            &stale,
            &unrelated,
            &matching_directory,
            &matching_link,
            &matching_hardlink,
        ] {
            age(old);
        }

        assert!(
            stale.exists(),
            "another active call protects old-looking candidates"
        );
        let overlapping = begin_materialization(&cache);
        drop(overlapping);
        assert!(
            stale.exists(),
            "an overlapping use does not sweep active cache state"
        );
        drop(active);

        let _idle = begin_materialization(&cache);
        assert!(
            !stale.exists(),
            "the next idle use removes an old owned orphan"
        );
        assert!(
            young.exists(),
            "a fresh Farhelm candidate remains below the age floor"
        );
        assert!(
            unrelated.exists(),
            "a different temporary-file namespace is not owned"
        );
        assert!(
            matching_directory.is_dir(),
            "a matching directory is not a staging file"
        );
        assert!(
            matching_link.is_symlink(),
            "a matching symlink is not followed or removed"
        );
        assert!(
            matching_hardlink.exists(),
            "a matching hard link is not removed as if it were exclusively owned"
        );
        assert_eq!(
            std::fs::read(&hardlink_source).unwrap(),
            b"shared ownership"
        );
        assert_eq!(std::fs::read(&victim).unwrap(), b"outside");
        assert_eq!(
            std::fs::read(legacy.join("legacy-snapshot")).unwrap(),
            b"leave untouched",
            "the legacy .extracted directory is outside Farhelm cleanup"
        );
    }

    /// Marker set only in the child process
    /// [`directory_payloads_extracted_dir_is_mode_0700_under_a_permissive_umask`]
    /// re-execs itself as.
    const EXTRACTED_MODE_CHILD: &str = "FARHELM_HELM_EXTRACTED_MODE_TEST_CHILD";

    /// Spec (F6, review round 2, security): the materialization cache must end up mode
    /// 0700 regardless of the helm process's umask — proven here under
    /// umask 000, the most permissive real-world case. `umask` is
    /// process-wide state, so this MUST run in a genuinely separate child
    /// process, never merely a different thread of this shared test
    /// binary (which every OTHER concurrently running test also creates
    /// files in) — the same isolation shape `lib.rs`'s env-wiring child
    /// tests use, applied here to a different piece of ambient process
    /// state.
    #[farhelm_testtrace::test]
    fn directory_payloads_extracted_dir_is_mode_0700_under_a_permissive_umask() {
        if std::env::var_os(EXTRACTED_MODE_CHILD).is_some() {
            // SAFETY: this process exists only to run this one test in
            // isolation (see the parent branch below), so mutating
            // process-wide umask here can never race or leak into any
            // other test.
            unsafe {
                libc::umask(0o000);
            }
            use std::os::unix::fs::PermissionsExt as _;
            let payload_dir =
                PathBuf::from(std::env::var("FARHELM_HELM_EXTRACTED_MODE_TEST_DIR").unwrap());
            let archive = farhelm_archive_for(PayloadTarget::LinuxX86_64);
            write_release_archive(
                &payload_dir,
                archive.package,
                archive.target,
                archive.member,
                b"bytes",
            );
            let payloads = DirectoryPayloads::new(
                payload_dir.clone(),
                payload_dir.join(DIRECTORY_PAYLOAD_CACHE),
            );
            // The child still needs its own capture: runtime workers and
            // teardown belong to this re-executed libtest invocation.
            let context = farhelm_testtrace::current_thread_context().expect("test trace context");
            context
                .with_runtime(
                    farhelm_testtrace::RuntimeConfig {
                        flavor: farhelm_testtrace::RuntimeFlavor::MultiThread,
                        worker_threads: None,
                        start_paused: false,
                    },
                    |runtime| {
                        runtime
                            .block_on(payloads.path(PayloadTarget::LinuxX86_64))
                            .unwrap();
                        let mode = std::fs::metadata(payload_dir.join(DIRECTORY_PAYLOAD_CACHE))
                            .unwrap()
                            .permissions()
                            .mode()
                            & 0o777;
                        println!("MODE={mode:o}");
                    },
                )
                .unwrap();
            return;
        }

        let dir = tempfile::tempdir().unwrap();
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "provisioning::tests::directory_payloads_extracted_dir_is_mode_0700_under_a_permissive_umask",
                "--nocapture",
            ])
            .env(EXTRACTED_MODE_CHILD, "1")
            .env("FARHELM_HELM_EXTRACTED_MODE_TEST_DIR", dir.path())
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "extracted-mode child failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8_lossy(&output.stdout);
        let mode = stdout
            .lines()
            .find_map(|line| line.strip_prefix("MODE="))
            .expect("child printed no MODE= line");
        assert_eq!(
            mode, "700",
            "under umask 000 the Farhelm materialization cache must still end up mode 0700"
        );
    }

    /// Spec (F9, review round 1, SHOULD-FIX): the exact settled recovery
    /// text (README, "Install") is a user-facing contract — pinned here
    /// with a direct equality assertion so it cannot silently drift while
    /// the broader provisioning-flow test below (which only checks a
    /// substring, because its point is proving the failure happens before
    /// host mutation) stays green regardless.
    #[farhelm_testtrace::test]
    async fn no_payloads_message_is_exactly_the_settled_recovery_text() {
        let error = NoPayloads
            .path(PayloadTarget::LinuxX86_64)
            .await
            .unwrap_err();
        assert_eq!(
            format!("{error:#}"),
            "this farhelm was built from source and carries no provisioning payloads; start the \
             app with FARHELM_HELM_PAYLOAD_DIR naming a directory that holds the release files, \
             or install a release build (see README, \"Install\")"
        );
    }

    /// A `--payload-dir` is only read: payloads come from it even when it is
    /// read-only, and their materialized copies land in the helm's own state
    /// directory.
    ///
    /// Why it matters: the directory is operator input, staged for air-gapped
    /// installs and mirrors, and may sit on read-only media, in a root-owned
    /// or Nix-store path, or in a mirror shared by several users. The helm
    /// used to create its extraction cache inside it, so every host setup and
    /// update failed there before touching any host. Specified: through the
    /// production wiring, a payload lookup against a mode-0555 payload
    /// directory succeeds, returns a file under the state directory's cache,
    /// and leaves the payload directory's entries unchanged.
    #[farhelm_testtrace::test]
    async fn a_read_only_payload_dir_is_only_read() {
        use std::os::unix::fs::PermissionsExt as _;
        let state_dir = tempfile::tempdir().unwrap();
        let payload_dir = tempfile::tempdir().unwrap();
        let archive = farhelm_archive_for(PayloadTarget::LinuxX86_64);
        write_release_archive(
            payload_dir.path(),
            archive.package,
            archive.target,
            archive.member,
            b"bytes",
        );
        let before: Vec<_> = std::fs::read_dir(payload_dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        std::fs::set_permissions(payload_dir.path(), std::fs::Permissions::from_mode(0o555))
            .unwrap();

        let payloads = production_payloads(
            PayloadSelection::Directory(payload_dir.path().to_path_buf()),
            state_dir.path(),
            true,
            state_dir.path(),
        )
        .unwrap();
        let result = payloads.path(PayloadTarget::LinuxX86_64).await;
        let after: Vec<_> = std::fs::read_dir(payload_dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        // Restore write access so the tempdir can clean itself up.
        std::fs::set_permissions(payload_dir.path(), std::fs::Permissions::from_mode(0o755))
            .unwrap();

        let path = result.expect("a read-only payload directory must still serve payloads");
        assert_eq!(
            path.parent(),
            Some(state_dir.path().join(DIRECTORY_PAYLOAD_CACHE).as_path()),
            "the materialized copy belongs in the helm's state directory"
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"bytes");
        assert_eq!(before, after, "the payload directory must not change");
    }

    /// Spec: `production_payloads` resolves every `PayloadSelection` ×
    /// `release_build` combination the way D13 and plan lines 418–433
    /// describe — `Directory` always yields a working `DirectoryPayloads`;
    /// `Release` always yields a `ReleasePayloadSource` at the given URL,
    /// on a developer build as much as on a release build; `Default` splits
    /// on `release_build`, downloading from this build's own get.farhelm.io release
    /// when it is set and refusing with the `NoPayloads` message when it is
    /// not, except that a release-shaped development build (version `0.0.0`
    /// with a prerelease) refuses with the `UnreleasedPayloads` message,
    /// since no release will ever carry its version.
    ///
    /// The `Default` × release-shaped leg is driven through
    /// `production_payloads_with_key` with explicit versions, because its
    /// outcome depends on the version and every test build carries the
    /// development sentinel while the release gate runs on a real version.
    /// One more leg drives `production_payloads` itself and expects
    /// whichever outcome this build's own version calls for.
    ///
    /// Only a source that downloads a release says that it installs this
    /// helm's own one (`installs_own_release`), which is what shows the
    /// download to the user (R-CTVMY).
    ///
    /// This wiring is the one place D13's policy is expressed, and getting
    /// it wrong is silent: a release build that fell back to `NoPayloads`
    /// would look like a working helm right up until somebody added a host.
    ///
    /// `Directory` is exercised under BOTH values of `release_build` (F8,
    /// review round 1: an earlier version tried `release_build == false`
    /// only, which would have missed a regression letting the release-build
    /// download default override an explicitly selected local directory —
    /// exactly the case an air-gapped operator depends on).
    ///
    /// The concrete source is identified through `PayloadSource`'s `Debug`
    /// supertrait — an erased `Arc<dyn PayloadSource>` offers nothing else
    /// to match on, and the alternative (a `source_kind()` method that only
    /// tests call) would be production surface existing solely for this
    /// assertion. Nothing here performs a request: the `Release` arms are
    /// only inspected, never driven.
    #[farhelm_testtrace::test]
    async fn production_payloads_selects_by_payload_selection_and_release_build() {
        let state_dir = tempfile::tempdir().unwrap();
        let payloads = production_payloads(
            PayloadSelection::Default,
            state_dir.path(),
            false,
            state_dir.path(),
        )
        .unwrap();
        let error = payloads.path(PayloadTarget::LinuxX86_64).await.unwrap_err();
        assert!(
            format!("{error:#}").contains("this farhelm was built from source"),
            "a developer build must refuse rather than download: {error:#}"
        );

        // A release-shaped build's default depends on its version, so the
        // version is named explicitly: every test build carries the
        // development sentinel, while the release gate runs on a real one.
        let release_default = |version: &'static str| {
            let state_dir = tempfile::tempdir().unwrap();
            let payloads = production_payloads_with_key(
                PayloadSelection::Default,
                state_dir.path(),
                true,
                state_dir.path(),
                version,
                super::release_payloads::test_support::test_ring(),
                || Ok(super::release_payloads::test_support::test_client()),
            )
            .unwrap();
            (state_dir, payloads)
        };
        let real = super::release_payloads::test_support::FIXTURE_VERSION;
        // Premise: the fixture version is a real one, not a development build.
        assert!(!crate::hosts::is_development_build(real), "{real}");
        let (_state, payloads) = release_default(real);
        let described = format!("{payloads:?}");
        assert!(
            described.starts_with("ReleasePayloadSource"),
            "a release build must download by default: {described}"
        );
        assert!(
            described.contains(&format!("https://get.farhelm.io/v{real}/")),
            "the default source must name THIS build's release: {described}"
        );
        assert!(payloads.installs_own_release());

        // A release-shaped build of main has no release to download: it
        // refuses before any request, naming FARHELM_HELM_PAYLOAD_DIR and payloads
        // from the same commit rather than a release's files.
        let (_state, payloads) = release_default("0.0.0-unreleased");
        assert!(
            format!("{payloads:?}").starts_with("UnreleasedPayloads"),
            "{payloads:?}"
        );
        // The production wiring itself, on whatever version this build
        // carries: the sentinel in an ordinary test build, a real version
        // on the release gate.
        let production_state = tempfile::tempdir().unwrap();
        let production = production_payloads(
            PayloadSelection::Default,
            production_state.path(),
            true,
            production_state.path(),
        )
        .unwrap();
        let expected = if crate::hosts::is_development_build(super::release_payloads::VERSION) {
            "UnreleasedPayloads"
        } else {
            "ReleasePayloadSource"
        };
        assert!(
            format!("{production:?}").starts_with(expected),
            "{production:?}"
        );

        let error = payloads.path(PayloadTarget::LinuxX86_64).await.unwrap_err();
        assert_eq!(
            format!("{error:#}"),
            "this farhelm is an unreleased build (version 0.0.0-unreleased), so no published \
             release carries its provisioning payloads; start the app with FARHELM_HELM_PAYLOAD_DIR \
             naming a directory of payloads built from the same commit"
        );

        // Both `release_build` values for `Directory`, because the case that
        // matters is the release-shaped one: `--payload-dir` has to keep
        // overriding download-by-default, which is the whole point of the
        // flag for an air-gapped operator.
        for release_build in [false, true] {
            let dir_state = tempfile::tempdir().unwrap();
            let payload_dir = tempfile::tempdir().unwrap();
            let archive = farhelm_archive_for(PayloadTarget::LinuxX86_64);
            write_release_archive(
                payload_dir.path(),
                archive.package,
                archive.target,
                archive.member,
                b"directory-selection-bytes",
            );
            let payloads = production_payloads(
                PayloadSelection::Directory(payload_dir.path().to_path_buf()),
                dir_state.path(),
                release_build,
                dir_state.path(),
            )
            .unwrap();
            let path = payloads.path(PayloadTarget::LinuxX86_64).await.unwrap();
            assert_eq!(
                std::fs::read(path).unwrap(),
                b"directory-selection-bytes",
                "an explicit Directory selection must win regardless of \
                 release_build={release_build}"
            );
            assert!(!payloads.installs_own_release());
        }

        for release_build in [false, true] {
            let state_dir = tempfile::tempdir().unwrap();
            let payloads = production_payloads(
                PayloadSelection::Release {
                    base_url: url::Url::parse("http://127.0.0.1:1/").unwrap(),
                },
                state_dir.path(),
                release_build,
                state_dir.path(),
            )
            .unwrap();
            let described = format!("{payloads:?}");
            assert!(
                described.starts_with("ReleasePayloadSource"),
                "an explicit base URL must select a download source on any build: {described}"
            );
            assert!(
                described.contains("http://127.0.0.1:1/"),
                "the explicit base URL must win over the default: {described}"
            );
            assert!(payloads.installs_own_release());
        }
    }

    /// Spec: the ONE production call site really does pass
    /// `env!("CARGO_PKG_VERSION")` into `ReleasePayloadSource`, not some
    /// other value a future refactor could substitute by accident.
    ///
    /// `release_payloads::VERSION`'s docstring names the incident this
    /// guards against: every method on that type used to read a
    /// module-level constant directly, so bumping the workspace version
    /// broke every fixture-backed test in the module at once — the
    /// committed fixtures are permanently signed for
    /// `test_support::FIXTURE_VERSION`, not whatever the crate version
    /// happens to be. The fix makes the version a constructor argument
    /// threaded all the way from `production_payloads`; this test is the
    /// oracle that PRODUCTION still threads through the real crate version.
    /// The version is part of the cache directory's name, so its presence
    /// in the `Debug` rendering is enough to check without a real download.
    #[farhelm_testtrace::test]
    fn production_wiring_binds_the_cache_to_the_crate_version() {
        let state_dir = tempfile::tempdir().unwrap();
        let payloads = production_payloads(
            PayloadSelection::Release {
                base_url: url::Url::parse("http://127.0.0.1:1/").unwrap(),
            },
            state_dir.path(),
            true,
            state_dir.path(),
        )
        .unwrap();
        let described = format!("{payloads:?}");
        assert!(
            described.contains(&format!("v{}-", env!("CARGO_PKG_VERSION"))),
            "the cache directory must be keyed by exactly CARGO_PKG_VERSION: {described}"
        );
    }

    /// Spec: pointing the helm at a release URL provisions a host with the
    /// VERIFIED downloaded bytes — the acceptance condition plan Step 3
    /// names, end to end.
    ///
    /// Everything above and below the download is real: production source
    /// selection resolves the URL, `ProvisioningService` runs a real plan,
    /// and the executor installs whatever the source handed it. The seams
    /// this covers are the ones unit tests structurally cannot — selection
    /// dropping the URL, payload preparation staging the wrong file or
    /// another target's archive — each of which would leave the downloader
    /// and the executor both passing their own tests while "add host"
    /// installed the wrong thing.
    ///
    /// The fixture's `farhelm` bytes differ per target, so a crossed target
    /// fails loudly rather than installing a plausible file. Everything is
    /// injected: a loopback fixture server, a temporary state directory, and
    /// the recording backend — no environment variable is read or written.
    #[farhelm_testtrace::test]
    async fn a_release_url_provisions_a_host_with_verified_downloaded_payloads() {
        let release = FixtureRelease::start(Vec::new()).await;
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let state_dir = tempfile::tempdir().unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        backend
            .stateful
            .store(true, std::sync::atomic::Ordering::SeqCst);
        *backend.reach.lock().unwrap() = ReachOutcome::Supported(Reach {
            user_unit_dir: root.path().join(".config/systemd/user"),
            home: root.path().to_path_buf(),
            arch: PayloadTarget::LinuxX86_64,
            distro_id: "ubuntu".to_string(),
            launchd_domain: None,
        });

        // The fixture release is signed with the throwaway test key for
        // FIXTURE_VERSION, so this names both that trust anchor and that
        // version explicitly; everything else — the arms, the cache root,
        // the HTTP client — is the production policy.
        let payloads = production_payloads_with_key(
            PayloadSelection::Release {
                base_url: release.base_url.clone(),
            },
            state_dir.path(),
            false,
            state_dir.path(),
            super::release_payloads::test_support::FIXTURE_VERSION,
            super::release_payloads::test_support::test_ring(),
            // Production settings plus `no_proxy()`: without it an ambient
            // proxy variable would route this loopback fixture request off
            // the machine, which no test here may do.
            || Ok(super::release_payloads::test_support::test_client()),
        )
        .unwrap();
        let service = service_with_payloads(&harness, backend.clone(), root.path(), payloads);

        let response = service
            .probe(ProbeRequest {
                target: ProbeDestination::Ssh {
                    destination: "downloads.example".to_string(),
                    tailscale: None,
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            })
            .await
            .unwrap();
        let ProbeResponse::Provisionable { probe_id, .. } = response else {
            panic!("expected a plan")
        };
        let accepted = service.start_add(ordinary_add(probe_id)).await.unwrap();
        let view = wait_finished(&service, accepted.host_id).await;
        assert_eq!(view.status, RunStatus::Completed, "{:?}", view.message);

        let operations = backend.operations.lock().unwrap().clone();
        assert!(
            operations.contains(&"install-farhelm".to_string()),
            "the payload must have been installed: {operations:?}"
        );
        assert_eq!(
            std::fs::read(root.path().join("lib/farhelm")).unwrap(),
            expected_member("farhelm", "x86_64-unknown-linux-musl"),
            "the host must receive the verified farhelm from the release"
        );
    }

    /// A retired embedded-payloads cache the cleanup cannot judge is left in
    /// place and the payload source is still built.
    ///
    /// Why it matters: the cleanup is disk-space housekeeping, but its errors
    /// used to propagate out of helm startup, so an unreadable or undeletable
    /// leftover (a root-owned file from an old `sudo` run, say) kept the web
    /// UI and every session unreachable. Its caution must survive the change:
    /// when it cannot decide, it must not delete. Specified: with a
    /// `--payload-dir` that cannot be resolved (a symlink loop, so the alias
    /// check fails the same way for every user, root included), building the
    /// production payload source succeeds and the leftover cache and its
    /// contents are untouched.
    #[farhelm_testtrace::test]
    fn an_undecidable_embedded_payloads_cleanup_does_not_block_startup() {
        let state_dir = tempfile::tempdir().unwrap();
        let leftover = state_dir.path().join("embedded-payloads");
        std::fs::create_dir(&leftover).unwrap();
        std::fs::write(leftover.join("farhelm"), b"old payload").unwrap();
        let elsewhere = tempfile::tempdir().unwrap();
        let looping = elsewhere.path().join("loop");
        std::os::unix::fs::symlink(&looping, &looping).unwrap();
        let selected = looping.join("payloads");
        assert!(
            selected
                .canonicalize()
                .is_err_and(|error| error.kind() != std::io::ErrorKind::NotFound),
            "fixture premise: the payload dir fails to resolve with something other than NotFound"
        );

        production_payloads(
            PayloadSelection::Directory(selected),
            state_dir.path(),
            true,
            elsewhere.path(),
        )
        .expect("an undecidable cleanup must not stop the helm from starting");
        assert_eq!(
            std::fs::read(leftover.join("farhelm")).unwrap(),
            b"old payload",
            "a cleanup that cannot decide must not delete"
        );
    }

    /// Spec: a leftover `<state_dir>/embedded-payloads/` cache from a
    /// pre-D2 install is removed the first time `production_payloads` runs,
    /// regardless of which source is selected — this proves it for
    /// `Directory`, the selection least likely to accidentally exercise the
    /// same code path `Default` would.
    ///
    /// F11 (review round 1): also seeds sibling state — `helm.db` and a
    /// live `payloads/current` cache — and requires both untouched. The
    /// destructive boundary is the property actually worth protecting: a
    /// future cleanup that widened its blast radius to the whole state
    /// directory, or damaged an unrelated sibling, would still pass a test
    /// that checked only `embedded-payloads` itself was gone.
    #[farhelm_testtrace::test]
    fn production_payloads_removes_a_leftover_embedded_payloads_directory() {
        let state_dir = tempfile::tempdir().unwrap();
        let leftover = state_dir.path().join("embedded-payloads");
        std::fs::create_dir_all(leftover.join("stale-generation")).unwrap();
        std::fs::write(leftover.join("stale-generation").join("farhelm"), b"old").unwrap();

        std::fs::write(state_dir.path().join("helm.db"), b"durable registry").unwrap();
        std::fs::create_dir_all(state_dir.path().join("payloads")).unwrap();
        std::fs::write(
            state_dir.path().join("payloads").join("current"),
            b"live cache",
        )
        .unwrap();

        production_payloads(
            PayloadSelection::Directory(state_dir.path().join("staged")),
            state_dir.path(),
            false,
            state_dir.path(),
        )
        .unwrap();

        assert!(
            !leftover.exists(),
            "a leftover pre-D2 embedded payload cache must be removed"
        );
        assert_eq!(
            std::fs::read(state_dir.path().join("helm.db")).unwrap(),
            b"durable registry",
            "cleanup must never touch the durable registry"
        );
        assert_eq!(
            std::fs::read(state_dir.path().join("payloads").join("current")).unwrap(),
            b"live cache",
            "cleanup must never touch an unrelated live payload cache"
        );
    }

    /// Assert that `events` contains a legacy-cache-alias warning naming
    /// EXACTLY `expected_payload_dir`/`expected_legacy_cache` in its
    /// structured fields (F12, review round 2). Checking the FIELDS,
    /// rather than only counting messages matching the static text, is
    /// what catches a warning whose fields were dropped, swapped, or left
    /// over from a previous case — those are exactly the paths an operator
    /// reads to learn which selected directory was protected and which
    /// retired cache still needs to be moved before cleanup can proceed.
    fn assert_legacy_cache_alias_warning(
        events: &farhelm_testtrace::CaptureHandle,
        expected_payload_dir: &Path,
        expected_legacy_cache: &Path,
    ) {
        let expected_dir = expected_payload_dir.display().to_string();
        let expected_legacy = expected_legacy_cache.display().to_string();
        let matches = crate::test_capture::matching(
            events,
            "the payload directory points at (or inside) the retired embedded-payloads cache",
        );
        assert!(
            matches.iter().any(|event| {
                event.field("payload_dir") == Some(expected_dir.as_str())
                    && event.field("legacy_cache") == Some(expected_legacy.as_str())
            }),
            "expected a warning naming payload_dir={expected_dir} legacy_cache={expected_legacy}, \
             got {matches:?}"
        );
    }

    /// Spec (F1, review round 1, BLOCKING; round 2 adds the per-case field
    /// check): an operator's explicitly selected `--payload-dir` must
    /// never be deleted as if it were the retired `embedded-payloads`
    /// cache — even when it happens to alias that location exactly, sit
    /// beneath it, or reach it through a symlink. Three setups share the
    /// assertion: the legacy directory (and the file staged inside it)
    /// survive `production_payloads`, and a `warn!` names EXACTLY that
    /// case's two paths, checked immediately after the case runs rather
    /// than only totalled at the end (F12, review round 2) — a total count
    /// would not notice fields that were absent, swapped, or stale from an
    /// earlier case.
    #[farhelm_testtrace::test]
    fn production_payloads_preserves_a_payload_dir_that_aliases_the_legacy_cache() {
        let events = crate::test_capture::current();

        // Case 1: --payload-dir names the legacy cache directly.
        let state_dir = tempfile::tempdir().unwrap();
        let legacy = state_dir.path().join("embedded-payloads");
        std::fs::create_dir_all(&legacy).unwrap();
        std::fs::write(
            legacy.join("farhelm-x86_64-unknown-linux-musl.tar.gz"),
            b"staged",
        )
        .unwrap();
        production_payloads(
            PayloadSelection::Directory(legacy.clone()),
            state_dir.path(),
            false,
            state_dir.path(),
        )
        .unwrap();
        assert_eq!(
            std::fs::read(legacy.join("farhelm-x86_64-unknown-linux-musl.tar.gz")).unwrap(),
            b"staged",
            "selecting the legacy directory itself must not delete it"
        );
        assert_legacy_cache_alias_warning(&events, &legacy, &legacy);

        // Case 2: --payload-dir names a directory nested beneath it.
        let state_dir = tempfile::tempdir().unwrap();
        let legacy = state_dir.path().join("embedded-payloads");
        let nested = legacy.join("staged-by-hand");
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::write(
            nested.join("farhelm-x86_64-unknown-linux-musl.tar.gz"),
            b"staged",
        )
        .unwrap();
        production_payloads(
            PayloadSelection::Directory(nested.clone()),
            state_dir.path(),
            false,
            state_dir.path(),
        )
        .unwrap();
        assert_eq!(
            std::fs::read(nested.join("farhelm-x86_64-unknown-linux-musl.tar.gz")).unwrap(),
            b"staged",
            "selecting a directory beneath the legacy cache must not delete it"
        );
        assert_legacy_cache_alias_warning(&events, &nested, &legacy);

        // Case 3: --payload-dir is a symlink resolving into it.
        use std::os::unix::fs::symlink;
        let state_dir = tempfile::tempdir().unwrap();
        let legacy = state_dir.path().join("embedded-payloads");
        std::fs::create_dir_all(&legacy).unwrap();
        std::fs::write(
            legacy.join("farhelm-x86_64-unknown-linux-musl.tar.gz"),
            b"staged",
        )
        .unwrap();
        let alias = state_dir.path().join("payload-dir-alias");
        symlink(&legacy, &alias).unwrap();
        production_payloads(
            PayloadSelection::Directory(alias.clone()),
            state_dir.path(),
            false,
            state_dir.path(),
        )
        .unwrap();
        assert_eq!(
            std::fs::read(legacy.join("farhelm-x86_64-unknown-linux-musl.tar.gz")).unwrap(),
            b"staged",
            "a symlink alias of the legacy cache must not be deleted through either path"
        );
        assert_legacy_cache_alias_warning(&events, &alias, &legacy);
    }

    /// Spec (F1, review round 2, BLOCKING): a symlink INSIDE the legacy
    /// cache that points OUTWARD to a different, populated directory must
    /// still be preserved when the operator selects that symlink's
    /// PATHNAME (not its resolved target) as `--payload-dir`. The
    /// canonical-only check round 1 shipped would resolve the symlink away
    /// from the legacy tree and conclude the two paths were unrelated,
    /// missing exactly this case; the lexical check added in round 2
    /// catches it because the SELECTED PATHNAME itself sits beneath
    /// `embedded-payloads/`.
    #[farhelm_testtrace::test]
    fn production_payloads_preserves_an_outward_symlink_selected_inside_the_legacy_cache() {
        use std::os::unix::fs::symlink;

        let events = crate::test_capture::current();
        let state_dir = tempfile::tempdir().unwrap();
        let legacy = state_dir.path().join("embedded-payloads");
        std::fs::create_dir_all(&legacy).unwrap();
        let external = state_dir.path().join("external-staging");
        std::fs::create_dir_all(&external).unwrap();
        std::fs::write(
            external.join("farhelm-x86_64-unknown-linux-musl.tar.gz"),
            b"staged",
        )
        .unwrap();
        let inward_name = legacy.join("alias");
        symlink(&external, &inward_name).unwrap();

        production_payloads(
            PayloadSelection::Directory(inward_name.clone()),
            state_dir.path(),
            false,
            state_dir.path(),
        )
        .unwrap();

        assert_eq!(
            std::fs::read(inward_name.join("farhelm-x86_64-unknown-linux-musl.tar.gz")).unwrap(),
            b"staged",
            "an outward-pointing symlink selected by its pathname inside the legacy cache must \
             not be broken by deleting the cache around it"
        );
        assert_legacy_cache_alias_warning(&events, &inward_name, &legacy);
    }

    /// Spec (F1, review round 2, BLOCKING): a dangling symlink AT the
    /// legacy `embedded-payloads` pathname — not a real directory at all —
    /// must never be passed to `remove_dir_all`, which would delete
    /// whatever the link points at (nothing, here) rather than the link
    /// itself. `production_payloads` still succeeds for an UNRELATED
    /// selection; only the legacy cleanup step is skipped.
    #[farhelm_testtrace::test]
    fn production_payloads_leaves_a_dangling_legacy_symlink_alone() {
        use std::os::unix::fs::symlink;

        let state_dir = tempfile::tempdir().unwrap();
        let legacy = state_dir.path().join("embedded-payloads");
        symlink(state_dir.path().join("nonexistent-target"), &legacy).unwrap();

        production_payloads(
            PayloadSelection::Directory(state_dir.path().join("unrelated-payloads")),
            state_dir.path(),
            false,
            state_dir.path(),
        )
        .unwrap();

        let metadata = std::fs::symlink_metadata(&legacy)
            .expect("the dangling symlink itself must still be present");
        assert!(
            metadata.file_type().is_symlink(),
            "the legacy path must remain exactly the symlink it was, not be replaced or removed"
        );
    }

    /// Build a RELATIVE path from `base` to the absolute `target`, by text
    /// only: enough `..` segments to walk from `base` up to the shared
    /// root, then `target`'s own components back down.
    ///
    /// Exists so the relative-`--payload-dir` regression below can
    /// construct a genuinely relative selection without ever calling
    /// `std::env::set_current_dir` — mutating this test process's actual
    /// working directory would race every other test in the same binary,
    /// and .agents/test-authoring.md rules that out for the equivalent case of environment
    /// variables for the same reason. Anchoring the returned path at
    /// `base` — which the caller always passes as the REAL, unmodified
    /// `std::env::current_dir()` — means ordinary filesystem calls made by
    /// this same process resolve it correctly with no process-wide state
    /// changed at all.
    fn relative_from(base: &Path, target: &Path) -> PathBuf {
        let ups = base
            .components()
            .filter(|component| !matches!(component, Component::RootDir | Component::Prefix(_)))
            .count();
        let mut relative = PathBuf::new();
        for _ in 0..ups {
            relative.push("..");
        }
        for component in target.components() {
            if !matches!(component, Component::RootDir | Component::Prefix(_)) {
                relative.push(component.as_os_str());
            }
        }
        relative
    }

    /// Spec (F1, review round 3, BLOCKING): a `--payload-dir` selection
    /// spelled as a RELATIVE path evades the round-2 alias guard exactly
    /// like an outward symlink did — clap accepts a relative spelling
    /// unchanged, but the guard's lexical check compared it directly
    /// against the always-absolute legacy path (never equal, never a
    /// prefix, no matter how the two relate), and canonicalizing the
    /// selection followed the inward symlink straight out of the legacy
    /// tree before the two sides were ever compared. Both gaps close only
    /// once the selection is made absolute against `cwd` first.
    #[farhelm_testtrace::test]
    fn production_payloads_preserves_an_outward_symlink_selected_via_a_relative_path() {
        use std::os::unix::fs::symlink;

        let events = crate::test_capture::current();
        let state_dir = tempfile::tempdir().unwrap();
        let legacy = state_dir.path().join("embedded-payloads");
        std::fs::create_dir_all(&legacy).unwrap();
        let external = state_dir.path().join("external-staging");
        std::fs::create_dir_all(&external).unwrap();
        std::fs::write(
            external.join("farhelm-x86_64-unknown-linux-musl.tar.gz"),
            b"staged",
        )
        .unwrap();
        let inward_name = legacy.join("alias");
        symlink(&external, &inward_name).unwrap();

        // A relative spelling of `inward_name`, anchored at the test
        // process's REAL cwd — see `relative_from`'s docs for why this
        // never touches `std::env::set_current_dir`.
        let cwd = std::env::current_dir().unwrap();
        let selected = relative_from(&cwd, &inward_name);

        production_payloads(
            PayloadSelection::Directory(selected.clone()),
            state_dir.path(),
            false,
            &cwd,
        )
        .unwrap();

        assert_eq!(
            std::fs::read(inward_name.join("farhelm-x86_64-unknown-linux-musl.tar.gz")).unwrap(),
            b"staged",
            "a RELATIVE selection of an outward-pointing symlink inside the legacy cache must not \
             be broken by deleting the cache around it"
        );
        assert_legacy_cache_alias_warning(&events, &selected, &legacy);
    }

    /// Spec (F1, review round 3, BLOCKING): an absolute `--payload-dir`
    /// beginning with `/..` evades the guard for a different textual
    /// reason than the relative case above — `normalize_lexical` used to
    /// preserve a leading `..` past the root instead of clamping it there
    /// the way the kernel's own path resolution does, so `/..<legacy
    /// path>` compared unequal (and not-a-prefix) to `<legacy path>`'s own
    /// lexical form, even though both name the identical filesystem
    /// location.
    #[farhelm_testtrace::test]
    fn production_payloads_preserves_an_outward_symlink_selected_via_an_absolute_dot_dot_spelling()
    {
        use std::os::unix::fs::symlink;

        let events = crate::test_capture::current();
        let state_dir = tempfile::tempdir().unwrap();
        let legacy = state_dir.path().join("embedded-payloads");
        std::fs::create_dir_all(&legacy).unwrap();
        let external = state_dir.path().join("external-staging");
        std::fs::create_dir_all(&external).unwrap();
        std::fs::write(
            external.join("farhelm-x86_64-unknown-linux-musl.tar.gz"),
            b"staged",
        )
        .unwrap();
        let inward_name = legacy.join("alias");
        symlink(&external, &inward_name).unwrap();

        // Clamps right back to `inward_name`, exactly like the kernel's own
        // path resolution treats `/..` above the root as a no-op rather
        // than an escape to a parent that does not exist.
        let selected = PathBuf::from(format!("/..{}", inward_name.display()));
        let cwd = std::env::current_dir().unwrap();

        production_payloads(
            PayloadSelection::Directory(selected.clone()),
            state_dir.path(),
            false,
            &cwd,
        )
        .unwrap();

        assert_eq!(
            std::fs::read(inward_name.join("farhelm-x86_64-unknown-linux-musl.tar.gz")).unwrap(),
            b"staged",
            "an absolute /.. spelling of an outward-pointing symlink inside the legacy cache must \
             not be broken by deleting the cache around it"
        );
        assert_legacy_cache_alias_warning(&events, &selected, &legacy);
    }

    /// Spec (F2, review round 3, BLOCKING): the provisioning service runs
    /// up to four host installs at once, all sharing one
    /// `DirectoryPayloads`, so the very first two "add host" runs against a
    /// freshly staged directory can both observe the cache absent
    /// before either creates it. A prior version turned the loser's
    /// harmless `AlreadyExists` from `DirBuilder::create` into a hard
    /// provisioning error; this proves both concurrent first calls now
    /// succeed and leave behind an ordinary mode-0700 directory rather than
    /// a spurious failure or a permissions mismatch.
    #[farhelm_testtrace::test]
    fn directory_payloads_concurrent_first_use_both_succeed() {
        use std::os::unix::fs::PermissionsExt as _;

        let dir = tempfile::tempdir().unwrap();
        let archive = farhelm_archive_for(PayloadTarget::LinuxX86_64);
        write_release_archive(
            dir.path(),
            archive.package,
            archive.target,
            archive.member,
            b"race-bytes",
        );
        let payloads = Arc::new(DirectoryPayloads::new(
            dir.path().to_path_buf(),
            dir.path().join(DIRECTORY_PAYLOAD_CACHE),
        ));
        // The two tasks share a fixture-owned multithread runtime; carrying
        // the context through its drop keeps workers and teardown attributed.
        let context = farhelm_testtrace::current_thread_context().expect("test trace context");
        context
            .with_runtime(
                farhelm_testtrace::RuntimeConfig {
                    flavor: farhelm_testtrace::RuntimeFlavor::MultiThread,
                    worker_threads: None,
                    start_paused: false,
                },
                |runtime| {
                    // Both tasks await the SAME barrier immediately before their first
                    // call, so neither task's `.extracted`-absent observation can be
                    // sequenced strictly after the other task has already finished
                    // creating the directory — the exact interleaving this fix must
                    // survive.
                    let barrier = Arc::new(tokio::sync::Barrier::new(2));
                    let tasks: Vec<_> = (0..2)
                        .map(|_| {
                            let payloads = Arc::clone(&payloads);
                            let barrier = Arc::clone(&barrier);
                            runtime.spawn(async move {
                                barrier.wait().await;
                                payloads
                                    .path(PayloadTarget::LinuxX86_64)
                                    .await
                            })
                        })
                        .collect();

                    for task in tasks {
                        runtime.block_on(task).unwrap().expect(
                            "both concurrent first calls must succeed; a loser observing AlreadyExists must \
                             not turn a harmless race into a provisioning failure",
                        );
                    }

                    let metadata =
                        std::fs::symlink_metadata(dir.path().join(DIRECTORY_PAYLOAD_CACHE)).unwrap();
                    assert!(
                        metadata.file_type().is_dir(),
                        "the Farhelm materialization cache must end up a plain directory, not a symlink or other object"
                    );
                    assert_eq!(
                        metadata.permissions().mode() & 0o777,
                        0o700,
                        "the Farhelm materialization cache must end up mode 0700 regardless of which call actually \
                         created it"
                    );
                },
            )
            .unwrap();
    }
}

/// The uninstall script runs against a fake systemctl in the fixture's
/// HOME, both here and in the backend unit tests.
#[cfg(any(test, all(feature = "test-seams", target_os = "linux")))]
mod stop_fixture {
    use super::backend::{CommandLauncher, shell_path};
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    /// Execute each remote shell command locally under a fixture HOME and a
    /// PATH that starts with a fixture `bin` directory, so real reach-check
    /// and uninstall scripts run against a scratch user-unit directory and a fake
    /// `systemctl` instead of this machine's own user manager and units.
    /// XDG overrides are removed from the child so config and state both
    /// belong to that HOME. The test process's environment is untouched.
    pub(super) struct FixtureHomeLauncher {
        pub(super) home: PathBuf,
        pub(super) bin: PathBuf,
    }

    impl CommandLauncher for FixtureHomeLauncher {
        fn spawn(
            &self,
            command: &mut tokio::process::Command,
        ) -> std::io::Result<tokio::process::Child> {
            assert_eq!(command.as_std().get_program().to_string_lossy(), "ssh");
            // Substitute the system BSD stat in Linux Darwin fixtures only.
            // Leave bare stat untouched so PATH precedence remains observable.
            let remote = super::ssh_stand_in::provisioning_script(command).replace(
                "/usr/bin/stat",
                &shell_path(&self.bin.join("native-stat")).unwrap(),
            );
            let mut child = tokio::process::Command::new("sh");
            child
                .arg("-c")
                .arg(super::ssh_stand_in::replacement_script(command, &remote))
                .env("HOME", &self.home)
                .env("PATH", format!("{}:/usr/bin:/bin", self.bin.display()))
                .env_remove("XDG_CONFIG_HOME")
                .env_remove("XDG_STATE_HOME");
            super::ssh_stand_in::spawn_remote(command, child)
        }
    }

    /// Install an executable `name` in `bin` whose body is `script`.
    pub(super) async fn write_fake_tool(bin: &Path, name: &str, script: &str) {
        use std::os::unix::fs::PermissionsExt;
        let path = bin.join(name);
        tokio::fs::write(&path, format!("#!/bin/sh\n{script}\n"))
            .await
            .unwrap();
        tokio::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
            .await
            .unwrap();
    }

    /// Whether `target` (a pid, or a negated process-group id) still names
    /// a live process.
    #[cfg(unix)]
    pub(super) fn alive(target: i32) -> bool {
        // SAFETY: signal 0 only checks that the target exists.
        unsafe { libc::kill(target, 0) == 0 }
    }

    /// Wait until `target` (a pid, or a negated process-group id) no longer
    /// names any process, or fail with `why`.
    #[cfg(unix)]
    pub async fn wait_for_exit(target: i32, why: &str) {
        tokio::time::timeout(Duration::from_secs(10), async {
            while alive(target) {
                // sleep-ok: polling pace behind the pid's liveness, which alone decides the outcome
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap_or_else(|_| panic!("{why}"));
    }
}

/// Real systemd and launchd installs share the same progress and
/// reconnection semantics, including what counts as a stalled install.
#[cfg(any(test, feature = "test-seams"))]
mod real_runs {
    use super::ProvisioningService;
    use super::http::{ProvisioningView, RunStatus, StepStatus};
    use crate::manager::ConnectionManager;
    use crate::store::HostId;
    use anyhow::{Context as _, bail};
    use std::sync::Arc;
    use std::time::Duration;

    /// How long [`wait_real_run`] tolerates seeing the SAME step list
    /// (no step's status changed) before declaring a run wedged.
    ///
    /// Bug history: this test used to poll under a single 60s
    /// `tokio::time::timeout` covering the whole run, which conflated "no
    /// progress" with "real work, summed across every step, took a while".
    /// On 2026-08-18 the real ADD-or-UPDATE run lost that budget during a
    /// heavily loaded full-suite run and passed in isolation right after;
    /// the shape is consistent with a contention-slowed run that was still
    /// advancing, though the original failure kept no progress trace to
    /// prove it. Either way a flat per-run deadline cannot tell that apart
    /// from an actually stuck run: it must be widened past whatever
    /// contention needs (a moving target with no honest ceiling) or replaced
    /// with a progress-rearmed one. This is that replacement, mirroring the
    /// stall-timeout shape `uploads.rs`'s `CLIENT_UPLOAD_STALL_TIMEOUT`
    /// already uses for the same reason.
    ///
    /// This is a bound on the test's wait for a step transition, not the
    /// transfer. An SSH payload install can remain `Running` while remote
    /// bytes advance because the step view reports action transitions, not
    /// byte counts. Transfers longer than this test window need their own
    /// focused observation instead of treating this wait as a product limit.
    pub const STEP_STALL_TIMEOUT: Duration = Duration::from_secs(240);

    /// Absolute bound on how long [`wait_real_run`] keeps polling, on top
    /// of the stall detector.
    ///
    /// This bounds the WAIT, not the run: it exists so a bug in the
    /// progress bookkeeping (or a run whose steps keep flipping without
    /// ever reaching a terminal status) cannot hang the suite, and it is
    /// deliberately above the worst legitimate run. A full SSH update can
    /// perform three compound installs plus reload, enable, restart, and
    /// attach, whose per-operation budgets sum to roughly ten minutes
    /// before preflight, payload staging, and contention are counted — so
    /// the cap sits well past that rather than being tuned to typical
    /// runs. Expiry is reported neutrally: it says the wait ran out, not
    /// which side is at fault.
    const OVERALL_RUN_DEADLINE: Duration = Duration::from_secs(1200);

    /// One observation of a run's step list, as [`RunProgressWatch`] sees
    /// it: each step's name paired with its status, in plan order.
    type StepSnapshot = Vec<(String, StepStatus)>;

    /// The stall-versus-slow decision behind [`wait_real_run`], kept apart
    /// from the polling loop so it can be driven with chosen instants.
    ///
    /// The contract: a snapshot that differs from the previous one (any
    /// step's status changed, or a step appeared) rearms the stall window;
    /// an identical snapshot — including one that is merely an equal clone
    /// — does not; the stall window and the overall bound are judged at the
    /// instant the caller passes, never from a clock read inside. Terminal
    /// statuses are the caller's business: this type only answers "is
    /// waiting still justified at `now`", and the error it returns carries
    /// the last snapshot so a timeout report is self-describing.
    ///
    /// Exists because the previous version of this logic lived inline in
    /// the poll loop and had no deterministic test at all — its only
    /// exercise was the real provisioning runs, which use the host clock
    /// and cannot reach either timeout on purpose.
    struct RunProgressWatch {
        stall_window: Duration,
        last_steps: Option<StepSnapshot>,
        stall_deadline: tokio::time::Instant,
        overall_deadline: tokio::time::Instant,
    }

    impl RunProgressWatch {
        fn new(
            started: tokio::time::Instant,
            stall_window: Duration,
            overall: Duration,
        ) -> RunProgressWatch {
            RunProgressWatch {
                stall_window,
                last_steps: None,
                stall_deadline: started + stall_window,
                overall_deadline: started + overall,
            }
        }

        /// The earliest instant at which the next observation could fail,
        /// which is what a caller should race its blocking reads against:
        /// a read that outlives this instant has itself become the stall.
        fn next_deadline(&self) -> tokio::time::Instant {
            self.stall_deadline.min(self.overall_deadline)
        }

        /// Record `steps` as seen at `now`; `Err` means waiting is no longer
        /// justified, with the reason and the last snapshot spelled out.
        fn observe(
            &mut self,
            steps: StepSnapshot,
            now: tokio::time::Instant,
        ) -> Result<(), String> {
            if self.last_steps.as_ref() != Some(&steps) {
                self.last_steps = Some(steps);
                self.stall_deadline = now + self.stall_window;
            } else if now >= self.stall_deadline {
                return Err(format!(
                    "no step progress in {:?} (looks wedged, not merely slow); last observed steps: {:?}",
                    self.stall_window, self.last_steps
                ));
            }
            if now >= self.overall_deadline {
                return Err(format!(
                    "the overall wait bound elapsed while steps were still changing; last observed \
                     steps: {:?}",
                    self.last_steps
                ));
            }
            Ok(())
        }
    }

    /// Poll a real (non-simulated) provisioning run to completion.
    ///
    /// Progress is judged from the step list [`ProvisioningView`] already
    /// exposes, not from wall clock alone: every poll that observes a
    /// step's status change rearms [`STEP_STALL_TIMEOUT`], so a run that is
    /// merely slow under contention keeps getting fresh budget for as long
    /// as it keeps moving, while one that truly wedges is caught within
    /// that window regardless of how long the run has been alive overall.
    /// [`OVERALL_RUN_DEADLINE`] bounds the wait as a whole.
    ///
    /// Each progress read is raced against the watch's next deadline, so a
    /// `view` that blocks (it takes a semaphore, the store, and a mutex)
    /// trips the timeout instead of silently suspending both bounds. A
    /// terminal status is accepted whenever it is observed, even on a read
    /// that completes after the overall bound — the bound limits waiting,
    /// and an answer that arrived is not a wait.
    pub async fn wait_real_run(
        service: &ProvisioningService,
        host: HostId,
    ) -> anyhow::Result<ProvisioningView> {
        let mut watch = RunProgressWatch::new(
            tokio::time::Instant::now(),
            STEP_STALL_TIMEOUT,
            OVERALL_RUN_DEADLINE,
        );
        loop {
            let view = tokio::time::timeout_at(watch.next_deadline(), service.view(host))
                .await
                .with_context(|| {
                    format!(
                        "real provisioning run did not finish: reading its progress blocked past the \
                         wait's deadline; last observed steps: {:?}",
                        watch.last_steps
                    )
                })??;
            if matches!(view.status, RunStatus::Completed | RunStatus::Failed) {
                return Ok(view);
            }
            let steps: StepSnapshot = view
                .steps
                .iter()
                .map(|step| (step.step.clone(), step.status.clone()))
                .collect();
            if let Err(reason) = watch.observe(steps, tokio::time::Instant::now()) {
                bail!("real provisioning run did not finish: {reason}");
            }
            // sleep-ok: poll provisioning progress while the watch enforces stall and overall bounds.
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    /// The stall-versus-slow rules of [`RunProgressWatch`], pinned with
    /// chosen instants rather than a ticking clock.
    ///
    /// Matters because the watch is the only thing standing between "a
    /// loaded box" and a red suite: a rule that rearmed on an equal clone
    /// would never time out, and one that judged silence from its own
    /// clock reads could not be tested at all. What is pinned: equal
    /// snapshots do not rearm; a status change rearms so silence shorter
    /// than the window after each change is tolerated indefinitely;
    /// silence of exactly the window fails; the overall bound fails even
    /// while steps keep changing; the failure text carries the snapshot.
    #[cfg(test)]
    #[farhelm_testtrace::test]
    fn run_progress_watch_rearms_only_on_real_change_and_bounds_the_whole_wait() {
        let t0 = tokio::time::Instant::now();
        let at = |secs: u64| t0 + Duration::from_secs(secs);
        let snap = |status: StepStatus| vec![("install".to_string(), status)];
        let stall = Duration::from_secs(10);
        let overall = Duration::from_secs(35);

        let mut watch = RunProgressWatch::new(t0, stall, overall);
        assert!(watch.observe(snap(StepStatus::Running), at(1)).is_ok());
        // A value-equal clone is not progress: the deadline set at t=1 holds.
        assert!(watch.observe(snap(StepStatus::Running), at(10)).is_ok());
        let err = watch
            .observe(snap(StepStatus::Running), at(11))
            .expect_err("silence of a full window must fail");
        assert!(err.contains("no step progress in 10s"), "{err}");
        assert!(
            err.contains("install"),
            "the snapshot must ride along: {err}"
        );

        // Each status change buys a fresh window, so a slow run that keeps
        // moving never trips the stall rule...
        let mut watch = RunProgressWatch::new(t0, stall, overall);
        assert!(watch.observe(snap(StepStatus::Pending), at(0)).is_ok());
        assert!(watch.observe(snap(StepStatus::Running), at(9)).is_ok());
        assert!(watch.observe(snap(StepStatus::Running), at(18)).is_ok());
        assert!(watch.observe(snap(StepStatus::Completed), at(27)).is_ok());
        // ...until the overall bound, which holds even with fresh changes.
        let mut flipped = snap(StepStatus::Completed);
        flipped.push(("reload".to_string(), StepStatus::Running));
        let err = watch
            .observe(flipped, at(35))
            .expect_err("the overall bound must hold despite continual change");
        assert!(err.contains("overall wait bound"), "{err}");
        assert_eq!(watch.next_deadline(), at(35).min(at(35 + 10)));
    }

    /// Wait through the manager's intentional disconnect/retry window until
    /// the host publishes a connected client.
    ///
    /// What it returns is a SNAPSHOT, not a lease. The manager may withdraw
    /// and retire that connection at any moment — see
    /// [`through_the_current_connection`], which is what a call issued on
    /// the result has to be wrapped in.
    pub async fn wait_real_client(
        manager: &ConnectionManager,
        host: HostId,
    ) -> Arc<crate::client::SupervisorClient> {
        tokio::time::timeout(Duration::from_secs(30), async {
            loop {
                if let Some(client) = manager.status(host).and_then(|status| status.client) {
                    return client;
                }
                // sleep-ok: poll the published client snapshot within the outer connection timeout.
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await
        .expect("the supervisor did not expose a connected client")
    }

    /// Issue one supervisor call on whatever connection the host has RIGHT
    /// NOW, retrying it across a reconnect the manager decides to make in
    /// the middle.
    ///
    /// A published `Arc<SupervisorClient>` is a snapshot of a connection the
    /// manager owns and may end at any moment. The manager's nudge methods
    /// ([`ConnectionManager::retry_now`] — which every rediscovery `probe`
    /// of an already-registered host calls — and the fresh-window sibling
    /// `AttachSupervisor` calls) drop the live connection and return as
    /// soon as the nudge is SENT, without waiting for the actor to act on
    /// it. So there is always an interval in
    /// which [`wait_real_client`] hands back a client the actor is about to
    /// withdraw, and `manager::retire_withdrawn` then fails everything that
    /// connection was carrying. A test that sampled a client and issued one
    /// request on it was racing that interval with no recovery: on a loaded
    /// machine the request lands on the wrong side and comes back
    /// `SupervisorTransportError::SentUnanswered`, which is how this failed
    /// on CI (the ssh leg against the CentOS container) while passing on
    /// every developer machine. Retiring used to leave such a request parked
    /// forever instead of failing it, so the same race was a hang nobody had
    /// hit rather than an error.
    ///
    /// Only the two CONNECTION-LOSS phases are retried. A refusal from the
    /// supervisor, a wrong reply, or any other error is the failure the test
    /// exists to catch and is reported as one.
    ///
    /// The caller owes idempotence across the retry: this helper cannot know
    /// whether a `SentUnanswered` request was performed before its answer was
    /// lost, so a MUTATION driven through here must carry whatever key makes
    /// a repeat harmless (the provisioning tests use an intent key, which the
    /// supervisor keeps in its own store and therefore honours on a fresh
    /// connection).
    pub async fn through_the_current_connection<T, F, Fut>(
        manager: &ConnectionManager,
        host: HostId,
        what: &str,
        mut call: F,
    ) -> T
    where
        F: FnMut(Arc<crate::client::SupervisorClient>) -> Fut,
        Fut: std::future::Future<Output = anyhow::Result<T>>,
    {
        let deadline = tokio::time::Instant::now() + Duration::from_secs(60);
        loop {
            let client = wait_real_client(manager, host).await;
            let error = match call(client).await {
                Ok(value) => return value,
                Err(error) => error,
            };
            let lost = matches!(
                error.downcast_ref::<crate::client::SupervisorTransportError>(),
                Some(
                    crate::client::SupervisorTransportError::NotSent
                        | crate::client::SupervisorTransportError::SentUnanswered
                )
            );
            assert!(lost, "{what}: {error:#}");
            assert!(
                tokio::time::Instant::now() < deadline,
                "{what}: the host never held a connection long enough to answer; last ending: \
                 {error:#}"
            );
            // sleep-ok: pace connection-loss retries; the deadline is checked after each failed call.
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }
}

/// Only the integration target in the binary package needs to reach
/// these fixtures from outside the helm.
#[cfg(feature = "test-seams")]
#[doc(hidden)]
pub mod provisioning_test_seams {
    #[cfg(target_os = "linux")]
    pub use super::backend::ActionOutcome;
    pub use super::backend::{CommandLauncher, SystemBackend};
    pub use super::http::{ProbeDestination, ProbeRequest, ProbeResponse, ProvisionRequest};
    pub use super::payloads::PayloadSource;
    pub use super::plan::{PayloadTarget, PlanLayout, ProvisioningAction};
    pub use super::real_runs::{
        STEP_STALL_TIMEOUT, through_the_current_connection, wait_real_client, wait_real_run,
    };
    #[cfg(target_os = "linux")]
    pub use super::stop_fixture::wait_for_exit;
    use super::{ProvisioningBackend, ProvisioningService};
    use crate::manager::ConnectionManager;
    use crate::store::HelmStore;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;

    /// Use the same installer as the unit tests without exposing the
    /// backend trait or the rest of its operations to the binary package.
    pub fn injected_service(
        store: HelmStore,
        manager: Arc<ConnectionManager>,
        backend: SystemBackend,
        payloads: Arc<dyn PayloadSource>,
        layout: PlanLayout,
        local_farhelm: PathBuf,
    ) -> Arc<ProvisioningService> {
        ProvisioningService::injected(
            store,
            manager,
            Arc::new(backend),
            payloads,
            layout,
            local_farhelm,
        )
    }

    /// Exercise the real host stop while keeping systemd operations
    /// inside the caller's scratch directory. Reuse that directory for
    /// retries so they observe the state left by the first stop.
    #[cfg(target_os = "linux")]
    pub async fn run_stop_step_in_fixture_home(
        root: &Path,
        farhelm: &Path,
        state: &Path,
    ) -> Result<ActionOutcome, super::backend::BackendFailure> {
        use super::stop_fixture::{FixtureHomeLauncher, write_fake_tool};
        let home = root.join("home");
        let bin = root.join("bin");
        tokio::fs::create_dir_all(&home).await.unwrap();
        tokio::fs::create_dir_all(&bin).await.unwrap();
        write_fake_tool(&bin, "systemctl", "printf 'inactive\\n'").await;
        let system = SystemBackend::with_simulated_linger(root.to_path_buf(), Ok(()), false)
            .with_launcher(Arc::new(FixtureHomeLauncher { home, bin }));
        let target = super::ProvisioningTarget::ssh("scripted.example");
        system
            .stop(&target, "farhelm-supervisor.service", farhelm, state)
            .await
    }

    impl super::plan::ProvisioningPlan {
        /// Distinguish direct execution from ssh to localhost without
        /// exposing any of the route's access settings.
        pub fn is_remote(&self) -> bool {
            self.target.is_remote()
        }

        /// Check the effect on the target through the plan's original
        /// route. A container's paths aren't visible to the test process.
        pub async fn assert_uninstalled(
            &self,
            inspector: &SystemBackend,
            unit: &str,
            removed_unit: &Path,
            removed_lib: &Path,
        ) {
            let after = inspector
                .inspect_uninstall(
                    &self.target,
                    unit,
                    None,
                    &[removed_unit, removed_lib, &self.state_dir],
                    removed_lib,
                )
                .await
                .unwrap();
            assert!(!after.paths[0].exists, "uninstall left the unit file");
            assert!(!after.paths[1].exists, "uninstall left the lib directory");
            assert!(
                after.paths[2].exists,
                "uninstall removed the data directory"
            );
            assert!(
                !after.unit_running(),
                "uninstall left the supervisor running"
            );
        }
    }
}
