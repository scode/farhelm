//! A create that fails after something of it started, and whose cleanup
//! Farhelm cannot confirm, keeps its session as a failed one, so that a
//! later Delete can retry the cleanup (R-A2RY0). Its opposite too: a create
//! whose cleanup is confirmed leaves no session.
//!
//! Each test runs real creates of a terminal agent and, where the rule
//! covers both, a directly integrated agent. The terminal and agent hosts
//! are real processes started through the test host program; the launch shim
//! is a script that hides every Farhelm marker and becomes an agent that
//! ignores the hangup, so that only a sweep rooted at the host's pinned
//! child, or a scope, can reach it. A failed confirmation is an SQLite
//! trigger on the one write that confirms a launch. Tests of an unfinished
//! host start use stand-ins instead, since a real host would obey the
//! spawn's Shutdown before rollback got to its child check.

use super::direct_agents::{KillProcess, UnmarkedTree, executable, tree_dir, unmarked_tree_script};
use super::*;
use crate::scope::ScopeManager;
use crate::service::status::entry_info;
use farhelm_proto::{DeleteGuard, FailedRun};
use std::sync::atomic::{AtomicBool, Ordering};

/// How long any wait here may take before it fails. Longer than the 15 s a
/// create gives a terminal runtime to shut its host down, which one test
/// runs out on purpose.
const WAIT: Duration = Duration::from_secs(60);

/// How long a late adoption ([`Adoption::Late`]) comes after its create went
/// on: far longer than the refused confirmation in between takes, and well
/// within what the rollback waits for an adoption.
const LATE: Duration = Duration::from_millis(500);

/// The title every create here asks for, which the kept session's error
/// must name.
const TITLE: &str = "Kept one";

/// The intent key of every keyed create here.
const KEY: &str = "failed-create";

/// Which kind of agent a create starts. Both roll a failed create back
/// through the same code, but the process each may leave is pinned by a
/// different runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Terminal,
    Direct,
}

impl Kind {
    const BOTH: [Kind; 2] = [Kind::Terminal, Kind::Direct];

    /// A launch the create accepts and a Restart can resume. Its command
    /// never runs: the test's shim stands in for it.
    fn launch(self) -> SessionLaunch {
        match self {
            Kind::Terminal => declared_command(
                "agent {farhelm_args}",
                LaunchHarness::Goose,
                Some("agent {conversation} {farhelm_args}"),
            ),
            Kind::Direct => super::direct_agents::direct_row("unused", 0).launch,
        }
    }
}

/// What the create meets once its host is up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Confirmation {
    /// The database refuses to record the launch as running.
    Refused,
    /// A Delete removed the row meanwhile.
    LostToDelete,
}

/// When a direct agent's runtime adopts its host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Adoption {
    /// Before the create's confirmation fails, so its child is pinned then.
    Early,
    /// While the create rolls back: the runtime has reached its host before
    /// the confirmation, and goes on to adopt it [`LATE`] after.
    Late,
}

/// A supervisor whose creates fail, and what a test reads to judge how it
/// cleaned up. [`Self::heal`] ends every injected fault.
struct Failing {
    state: StateDir,
    sup: Arc<Supervisor>,
    kind: Kind,
    /// Where the agent reports its process tree.
    tree: PathBuf,
    /// While set, a failed create's rollback sweep fails without sweeping.
    sweep_fails: Arc<AtomicBool>,
    /// While set, the next create to reach its confirmation is held until
    /// its agent has reported, and meets [`Confirmation::LostToDelete`].
    armed: Arc<AtomicBool>,
}

impl Failing {
    /// A supervisor on `scopes` whose creates of `kind` fail as
    /// `confirmation` says, with `faults` and the rollback sweep's fault on
    /// top. The create is held until its agent has reported its tree and its
    /// host's child is pinned, so that neither is a race.
    async fn new(
        kind: Kind,
        confirmation: Confirmation,
        scopes: ScopeManager,
        sweep_fails: bool,
        faults: FaultHooks,
    ) -> Self {
        Self::adopted(
            kind,
            confirmation,
            scopes,
            sweep_fails,
            faults,
            Adoption::Early,
        )
        .await
    }

    /// [`Self::new`], with a direct agent's host adopted as `adoption` says.
    /// For a late one the create is held until the runtime has reached its
    /// host, instead of until the child is pinned.
    async fn adopted(
        kind: Kind,
        confirmation: Confirmation,
        scopes: ScopeManager,
        sweep_fails: bool,
        mut faults: FaultHooks,
        adoption: Adoption,
    ) -> Self {
        let state = StateDir::new();
        let tree = tree_dir(&state, "tree");
        // An agent host's runtime writes the agent's first input only after
        // it pinned the child, so a direct agent reports its tree after
        // reading that line, unless its adoption is to come late. A
        // terminal's adoption is over before the create goes on, so its agent
        // can report at once.
        //
        // `reached` says that a late runtime waits at its host, and
        // `went_on` that the create goes on to its confirmation.
        let reached = Arc::new(AtomicBool::new(adoption == Adoption::Early));
        let went_on = Arc::new(AtomicBool::new(false));
        if adoption == Adoption::Late {
            let (reached, went_on) = (Arc::clone(&reached), Arc::clone(&went_on));
            faults.agent_adoption_gate = Some(Arc::new(move || {
                let (reached, went_on) = (Arc::clone(&reached), Arc::clone(&went_on));
                Box::pin(async move {
                    reached.store(true, Ordering::SeqCst);
                    super::host_terminals::poll_until("the create to go on", || {
                        went_on.load(Ordering::SeqCst)
                    })
                    .await;
                    // sleep-ok: nothing announces that a rollback has begun to wait, so the adoption is only made late.
                    tokio::time::sleep(LATE).await;
                })
            }));
        }
        let wait_for_pin = match kind {
            Kind::Direct if adoption == Adoption::Early => "read -r line",
            Kind::Terminal | Kind::Direct => "echo output",
        };
        std::fs::write(
            tree.join("agent.sh"),
            format!(
                "if [ -e {dir}/plain ]; then : > {dir}/ordinary; exec sleep 600; fi\n\
                 {wait_for_pin}\n{}",
                unmarked_tree_script(&tree),
                dir = tree.display(),
            ),
        )
        .unwrap();
        // The shim is also what puts a scoped launch in its scope, by running
        // itself again behind the wrapper it is given: `internal
        // launch-wrapped SPEC --farhelm-exe EXE -- WRAPPER...`. The test host
        // starts its child without the variable that leads `systemd-run` to
        // the user manager, so the script brings it.
        let shim = executable(
            &state,
            "fake-farhelm",
            &format!(
                "if [ \"$2\" = launch-wrapped ]; then\n\
                 \x20 export XDG_RUNTIME_DIR={runtime_dir}\n\
                 \x20 spec=$3; shift 6\n\
                 \x20 exec \"$@\" \"$0\" internal launch \"$spec\"\n\
                 fi\n\
                 exec env -i PATH=/usr/local/bin:/usr/bin:/bin /bin/sh {tree}/agent.sh\n",
                runtime_dir =
                    shell_words::quote(&std::env::var("XDG_RUNTIME_DIR").unwrap_or_default()),
                tree = tree.display(),
            ),
        );
        let sweep_fails = Arc::new(AtomicBool::new(sweep_fails));
        let sweep_fault = Arc::clone(&sweep_fails);
        let armed = Arc::new(AtomicBool::new(true));
        let hold = Arc::clone(&armed);
        let db = state.path().join("supervisor.db");
        let reported = tree.join("agent");
        let during_launch: CreateCrashSeam = Arc::new(move |stage| {
            if stage != CreateStage::DuringLaunch || !hold.swap(false, Ordering::SeqCst) {
                return Ok(());
            }
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    super::host_terminals::poll_until("the agent to report its tree", || {
                        reported.exists()
                    })
                    .await;
                    super::host_terminals::poll_until("the runtime to reach its host", || {
                        reached.load(Ordering::SeqCst)
                    })
                    .await;
                    if confirmation == Confirmation::LostToDelete {
                        let store = SessionStore::open(&db, false).await?;
                        for row in store.load_all().await? {
                            store.delete_session_settling_reservations(&row.id).await?;
                        }
                    }
                    went_on.store(true, Ordering::SeqCst);
                    anyhow::Ok(())
                })
            })
        });
        let sup = Supervisor::new_with_seams(
            state.path(),
            shim,
            SupervisorTimeouts::default(),
            SupervisorSeams {
                scopes: Arc::new(scopes),
                host_program: Some(host_program(&state)),
                faults: FaultHooks {
                    create_crash: Some(during_launch),
                    create_rollback_sweep_fault: Some(Arc::new(move || {
                        if sweep_fault.load(Ordering::SeqCst) {
                            return Err("injected: the sweep was not confirmed".into());
                        }
                        Ok(())
                    })),
                    ..faults
                },
                ..SupervisorSeams::default()
            },
        )
        .await
        .expect("supervisor");
        if confirmation == Confirmation::Refused {
            // Only the confirmation writes a running outcome, so the write
            // that settles the failed session still goes through.
            sql(
                &state,
                "CREATE TRIGGER refuse_confirm BEFORE UPDATE OF outcome_state ON sessions \
                 WHEN NEW.outcome_state = 'running' \
                 BEGIN SELECT RAISE(FAIL, 'injected confirmation failure'); END;",
            );
        }
        Failing {
            state,
            sup,
            kind,
            tree,
            sweep_fails,
            armed,
        }
    }

    /// The plainest failure: the confirmation is refused, on a launch with
    /// no scope, and nothing else is injected but the sweep's fault.
    async fn unscoped(kind: Kind, sweep_fails: bool) -> Self {
        Self::new(
            kind,
            Confirmation::Refused,
            ScopeManager::disabled(),
            sweep_fails,
            FaultHooks::default(),
        )
        .await
    }

    /// End every injected fault, and make later agents ordinary ones that
    /// end with their host.
    fn heal(&self) {
        self.sweep_fails.store(false, Ordering::SeqCst);
        self.armed.store(false, Ordering::SeqCst);
        std::fs::write(self.tree.join("plain"), b"").unwrap();
        for flag in ["refuse-host-starts", "lose-host-starts"] {
            let _ = std::fs::remove_file(self.state.path().join(flag));
        }
        sql(&self.state, "DROP TRIGGER IF EXISTS refuse_confirm;");
    }

    /// Start the next supervisor on this state directory, after a stop of
    /// the current one, with `scopes`. It meets no injected fault.
    async fn restart_supervisor(self, scopes: Arc<ScopeManager>) -> Self {
        self.heal();
        let Failing {
            state,
            sup,
            kind,
            tree,
            sweep_fails,
            armed,
        } = self;
        drop(sup);
        let sup = Supervisor::new_with_seams(
            state.path(),
            state.path().join("fake-farhelm"),
            SupervisorTimeouts::default(),
            SupervisorSeams {
                scopes,
                host_program: Some(state.path().join("counting-host")),
                ..SupervisorSeams::default()
            },
        )
        .await
        .expect("the next supervisor");
        assert!(sup.owns_state_dir(), "premise: the stopped one let go");
        Failing {
            state,
            sup,
            kind,
            tree,
            sweep_fails,
            armed,
        }
    }

    /// Send `message` as the helm would and return the reply.
    async fn send(&self, message: ControlMsg) -> ControlMsg {
        super::host_terminals::control_reply_within(&self.sup, message, WAIT).await
    }

    /// The ordinary keyed request. Replace changes the destination and
    /// drops the key so it cannot replay an earlier attempt.
    fn create_request(&self) -> ControlMsg {
        ControlMsg::CreateSession {
            agent_replace: None,
            bulk_replace: None,
            extra_instructions: None,
            setup_persistent_hooks: false,
            synthetic_prompt: false,
            prompt: None,
            named_start: None,
            goal_consent: None,
            req_id: 1,
            inherit_agent: false,
            cwd: "/".into(),
            launch: Some(self.kind.launch()),
            title: Some(TITLE.into()),
            cols: 80,
            rows: 24,
            intent_key: Some(KEY.into()),
            confirm_yolo: false,
            github_checkout: None,
            key_lives_with_session: true,
            request_fingerprint: None,
        }
    }

    /// Repeating this request tests the keyed create's replay.
    async fn create(&self) -> ControlMsg {
        self.send(self.create_request()).await
    }

    /// Seed an ended source without spending the fault on its launch.
    /// Pin its folder before the test can redirect it during approval.
    async fn replacement_request(&self, folder: &Path) -> (StoredSession, ControlMsg) {
        let pinned = folder.canonicalize().unwrap().to_str().unwrap().to_owned();
        let id = uuid::Uuid::new_v4().to_string();
        let mut row = super::host_terminals::host_row(&id, Path::new("gone"));
        row.terminal_address.clear();
        row.cwd = pinned.clone();
        row.canonical_cwd = Some(pinned.clone());
        row.launch = Kind::Terminal.launch();
        row.outcome = LastOutcome::Exited {
            exit_code: Some(0),
            annotation: None,
        };
        self.sup.store.insert_session(row, None).await.unwrap();
        let row = self.sup.store.session(&id).await.unwrap().unwrap();
        self.sup
            .publish_retained_stored_session(&row, false, None)
            .await;
        assert_eq!(self.listed().await.id, id);
        let mut request = self.create_request();
        let ControlMsg::CreateSession {
            agent_replace,
            cwd,
            intent_key,
            key_lives_with_session,
            ..
        } = &mut request
        else {
            unreachable!()
        };
        *agent_replace = Some(farhelm_proto::AgentReplace {
            session_id: id,
            guard: DeleteGuard::Unconditional,
            expected_launch: None,
        });
        *cwd = pinned;
        *intent_key = None;
        *key_lives_with_session = false;
        (row, request)
    }

    /// [`Self::create`], expected to fail: the message, and whether the
    /// reply proves that a fresh attempt is safe (`create_unaccepted`).
    async fn refused_create(&self) -> (String, bool) {
        match self.create().await {
            ControlMsg::Error {
                message,
                create_unaccepted,
                ..
            } => (message, create_unaccepted),
            other => panic!("{:?}: the create must fail: {other:?}", self.kind),
        }
    }

    /// Delete session `shown` with the guard the list draws for it.
    async fn delete(&self, shown: &SessionInfo) -> ControlMsg {
        self.send(ControlMsg::DeleteSession {
            expected_agent_instance: None,
            force_damaged_records: false,
            req_id: 2,
            session_id: shown.id.clone(),
            guard: DeleteGuard::for_session(shown),
            refuse_if_agent_request_in_flight: false,
            bulk_replace: false,
        })
        .await
    }

    /// The only session, as the list shows it.
    async fn listed(&self) -> SessionInfo {
        let sessions = self.sup.sessions.lock().await;
        assert_eq!(sessions.len(), 1, "{:?}: one session is listed", self.kind);
        entry_info(sessions.values().next().unwrap())
    }

    /// Assert that the create which failed with `message` kept its session:
    /// listed as failed with that message, which says the session was kept,
    /// and stored as failed with no host left, its request settled. An
    /// integrated agent is listed as ended.
    async fn assert_kept(&self, message: &str) -> SessionInfo {
        let kind = self.kind;
        assert!(
            message.contains(&format!(
                "kept the new session \"{TITLE}\". If the new session"
            )),
            "{kind:?}: the error says that the session is kept: {message}"
        );
        let shown = self.listed().await;
        let SessionStatus::Error {
            detail,
            failed_run,
            agent_ended,
        } = &shown.status
        else {
            panic!("{kind:?}: the kept session is failed: {:?}", shown.status);
        };
        assert_eq!(detail, message, "{kind:?}");
        assert_eq!(*failed_run, None::<FailedRun>, "{kind:?}");
        assert_eq!(*agent_ended, kind == Kind::Direct, "{kind:?}");
        assert_eq!(DeleteGuard::for_session(&shown), DeleteGuard::NothingAlive);

        let row = self.sup.store.session(&shown.id).await.unwrap().unwrap();
        assert!(
            matches!(row.outcome, LastOutcome::Error { .. }),
            "{kind:?}: {row:?}"
        );
        assert!(row.failed_before_host, "{kind:?}: no host is left: {row:?}");
        let reservation = self.sup.store.reservation(KEY).await.unwrap().unwrap();
        assert!(
            matches!(reservation.outcome, ReservationOutcome::Failed { .. }),
            "{kind:?}: {reservation:?}"
        );
        shown
    }

    /// Assert that a retry of the failed create gets `message` again, is not
    /// told that a fresh attempt is safe, and starts no host.
    async fn assert_retry_replays(&self, message: &str) {
        let before = self.host_starts();
        assert_eq!(
            self.refused_create().await,
            (message.to_string(), false),
            "{:?}",
            self.kind
        );
        assert_eq!(self.host_starts(), before, "{:?}", self.kind);
    }

    /// Delete the kept session `shown` and assert that it is gone, with the
    /// agent's private profile, and that the same request creates a session
    /// again. The faults must have been healed.
    async fn assert_deletes_and_frees_the_key(&self, shown: &SessionInfo) {
        let kind = self.kind;
        let deleted = self.delete(shown).await;
        assert!(
            matches!(deleted, ControlMsg::SessionDeleted { .. }),
            "{kind:?}: {deleted:?}"
        );
        assert!(
            self.sup.store.session(&shown.id).await.unwrap().is_none(),
            "{kind:?}"
        );
        assert!(!self.profile().exists(), "{kind:?}: Delete removes it");
        let created = self.create().await;
        let ControlMsg::SessionCreated { session, .. } = created else {
            panic!("{kind:?}: the key is free again: {created:?}");
        };
        assert_ne!(session.id, shown.id, "{kind:?}");
    }

    /// The per-launch profile file in the agent's home that every launch
    /// here is recorded to have written ([`host_program`]).
    fn profile(&self) -> PathBuf {
        self.state.path().join("farhelm-test-profile")
    }

    /// How many times a host start was tried.
    fn host_starts(&self) -> usize {
        std::fs::read_to_string(self.state.path().join("host-starts"))
            .unwrap_or_default()
            .lines()
            .count()
    }

    /// Assert that the agent and the child it reported have ended.
    fn assert_tree_ended(&self, what: &str) {
        for name in ["agent", "child"] {
            let pid: u32 = std::fs::read_to_string(self.tree.join(name))
                .expect("premise: the agent reported its tree")
                .trim()
                .parse()
                .unwrap();
            let now = crate::procs::read_process(pid).unwrap();
            assert!(
                now.is_none_or(|(_, _, state)| state != crate::procs::ProcessState::Running),
                "{:?}, {what}: the {name} still runs",
                self.kind
            );
        }
    }

    /// The agent's process tree, with the premise that it still runs and is
    /// unmarked. Take it as soon as the create returned: dropping it ends
    /// what is left.
    async fn left_tree(&self) -> UnmarkedTree {
        UnmarkedTree::read(&self.tree).await
    }
}

/// Run `statement` on the supervisor's database, as a second connection.
fn sql(state: &StateDir, statement: &str) {
    rusqlite::Connection::open(state.path().join("supervisor.db"))
        .unwrap()
        .execute_batch(statement)
        .unwrap();
}

/// The test host program behind a script that counts each start in
/// `host-starts` and records a profile the launch's shim would have written,
/// as a trailing Codex launch's does; while `refuse-host-starts` exists it
/// refuses the start, as a host that cannot start does. While
/// `lose-host-starts` exists it names its socket in `lost-socket`, waits for
/// a [`LostStart`] or [`lost_helper`] to serve it, and dies without reporting
/// readiness.
pub(super) fn host_program(state: &StateDir) -> PathBuf {
    let dir = state.path().display();
    executable(
        state,
        "counting-host",
        &format!(
            "echo start >> {dir}/host-starts\n\
             for spec in {dir}/launch/*.json; do\n\
             \x20 [ -f \"$spec\" ] || continue\n\
             \x20 : > {dir}/farhelm-test-profile\n\
             \x20 printf %s {dir}/farhelm-test-profile > \"${{spec%.json}}.codex-profile\"\n\
             done\n\
             if [ -e {dir}/refuse-host-starts ]; then\n\
             \x20 cat > /dev/null\n\
             \x20 echo 'host: refused by the test' >&2\n\
             \x20 exit 1\n\
             fi\n\
             if [ -e {dir}/lose-host-starts ]; then\n\
             \x20 printf %s \"$4\" > {dir}/lost-socket.tmp\n\
             \x20 /bin/mv {dir}/lost-socket.tmp {dir}/lost-socket\n\
             \x20 while [ ! -S \"$4\" ]; do /bin/sleep 0.01; done\n\
             \x20 kill -9 $$\n\
             fi\n\
             exec {binary} \"$@\"\n",
            binary = shell_words::quote(
                crate::hosts::test_program::unit_test_host_program()
                    .to_str()
                    .unwrap()
            ),
        ),
    )
}

/// A scope manager that has a usable user manager and never confirms that a
/// scope went away, and the log of what it was asked.
fn unconfirming_scopes() -> ScopeManager {
    ScopeManager::fake(true, Arc::new(|_| {}))
}

/// The approved path was canonical when the card opened. If a component
/// has since become a symlink, even an untrusted launch would put the
/// replacement in the wrong folder. Refuse before the host sees a start.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn agent_replace_refuses_a_redirected_pinned_folder() {
    let failing = Failing::unscoped(Kind::Terminal, false).await;
    let folder = failing.state.path().join("approved");
    let other = failing.state.path().join("other");
    std::fs::create_dir(&folder).unwrap();
    std::fs::create_dir(&other).unwrap();
    let (source, request) = failing.replacement_request(&folder).await;
    std::fs::rename(&folder, failing.state.path().join("moved")).unwrap();
    std::os::unix::fs::symlink(&other, &folder).unwrap();
    assert_eq!(
        folder.canonicalize().unwrap(),
        other.canonicalize().unwrap()
    );
    std::fs::write(failing.state.path().join("refuse-host-starts"), b"").unwrap();
    let reply = failing.send(request).await;
    assert!(
        matches!(&reply, ControlMsg::Error {kind: ErrorKind::Conflict, message, ..}
        if message.contains("approved folder")),
        "{reply:?}"
    );
    assert_eq!(failing.host_starts(), 0);
    assert_eq!(failing.listed().await.id, source.id);
    assert_eq!(failing.sup.store.load_all().await.unwrap(), vec![source]);
}

/// The same failed host start can leave either one session or two.
/// Only an unconfirmed sweep leaves the helm a second ID to report, and
/// neither outcome authorizes deleting the source.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn agent_replace_reports_only_a_retained_session() {
    for sweep_fails in [false, true] {
        let failing = Failing::unscoped(Kind::Terminal, sweep_fails).await;
        let (source, request) = failing.replacement_request(failing.state.path()).await;
        std::fs::write(failing.state.path().join("refuse-host-starts"), b"").unwrap();
        let reply = failing.send(request).await;
        assert_eq!(failing.host_starts(), 1, "{reply:?}");
        assert_eq!(
            failing
                .sup
                .store
                .session(&source.id)
                .await
                .unwrap()
                .as_ref(),
            Some(&source)
        );
        if sweep_fails {
            let ControlMsg::AgentReplacementRetained {
                req_id: 1,
                session_id,
            } = reply
            else {
                panic!("{reply:?}");
            };
            assert_ne!(session_id, source.id);
            let kept = failing
                .sup
                .store
                .session(&session_id)
                .await
                .unwrap()
                .unwrap();
            assert!(matches!(kept.outcome, LastOutcome::Error { .. }));
            assert!(kept.failed_before_host);
            let shown = entry_info(&failing.sup.sessions.lock().await[&session_id]);
            assert!(
                matches!(&shown.status, SessionStatus::Error {detail, ..}
                if detail.contains("the sweep was not confirmed")),
                "{shown:?}"
            );
            failing.heal();
            assert!(matches!(
                failing.delete(&shown).await,
                ControlMsg::SessionDeleted { .. }
            ));
        } else {
            assert!(
                matches!(&reply, ControlMsg::Error { message, .. }
                if message.contains("host: refused by the test")),
                "{reply:?}"
            );
        }
        assert_eq!(failing.listed().await.id, source.id);
        assert_eq!(failing.sup.store.load_all().await.unwrap(), vec![source]);
    }
}

/// Why: a create whose host does not start still sweeps, since the launch may
/// have got far enough to leave something running. When that sweep could not
/// be confirmed, the session was kept as a launch that might still be
/// running, with a pending request that a retry could launch again.
///
/// Specified, for both kinds: the host program refuses the start and the
/// rollback sweep fails. The create fails saying that it kept the session.
/// The session is listed as failed with that error, a retry replays the
/// error, starts no host and is not told that a fresh attempt is safe, and
/// the profile stays. A Delete with the guard the list draws removes the
/// session and the profile, and the same request then creates a session.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_create_whose_host_never_started_keeps_its_session_when_its_sweep_cannot_confirm() {
    for kind in Kind::BOTH {
        let failing = Failing::unscoped(kind, true).await;
        std::fs::write(failing.state.path().join("refuse-host-starts"), b"").unwrap();
        let (message, unaccepted) = failing.refused_create().await;
        assert!(
            message.contains("host: refused by the test")
                && message.contains("the sweep was not confirmed"),
            "{kind:?}: both failures are named: {message}"
        );
        assert!(!unaccepted, "{kind:?}: a session survives");
        assert_eq!(failing.host_starts(), 1, "{kind:?}: premise");
        let shown = failing.assert_kept(&message).await;
        assert!(failing.profile().exists(), "{kind:?}: kept for Delete");
        failing.assert_retry_replays(&message).await;

        failing.heal();
        failing.assert_deletes_and_frees_the_key(&shown).await;
    }
}

/// Why: this is the reported bug. The rollback logged a scope kill it could
/// not confirm and dropped the session once the portable sweep came up
/// clean, so a process hidden in the scope ran on with nothing to delete it
/// by (R-A2RY0, R-TMNM3). The private profile must outlive the rollback too,
/// since the survivor may be the agent (R-1C96D).
///
/// Specified, for both kinds: the launch has a scope, the confirmation is
/// refused and the scope never goes away. The create fails saying that it
/// kept the session, which is listed as failed. While the scope stays
/// unconfirmed a Delete refuses and keeps the session. After a supervisor
/// restart the session is still listed the same way, a retry still replays
/// the error and starts nothing, and a Delete signals the scope of that very
/// launch, removes the session and the profile, and frees the request.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_failed_confirmation_with_an_unconfirmed_scope_keeps_its_session_until_its_delete() {
    for kind in Kind::BOTH {
        let failing = Failing::new(
            kind,
            Confirmation::Refused,
            unconfirming_scopes(),
            false,
            FaultHooks::default(),
        )
        .await;
        let (message, unaccepted) = failing.refused_create().await;
        assert!(
            message.contains("injected confirmation failure"),
            "{kind:?}: premise: {message}"
        );
        // The same unwind runs for a shell. Its diagnostic survives in
        // the retained session and in the reply to a repeated create.
        assert!(
            message.contains("the new program's process tree could not be swept"),
            "{message}"
        );
        assert!(
            !message.contains("the new agent's process tree"),
            "{message}"
        );
        assert!(!unaccepted, "{kind:?}: a session survives");
        let shown = failing.assert_kept(&message).await;
        assert!(failing.profile().exists(), "{kind:?}: kept for Delete");
        failing.assert_retry_replays(&message).await;
        let refused = failing.delete(&shown).await;
        assert!(
            matches!(&refused, ControlMsg::Error { message, .. } if message.contains("still reports a group of processes")
                && message.contains("session was kept") && !message.contains("nothing was deleted")),
            "{kind:?}: the scope is still unconfirmed: {refused:?}"
        );
        failing.listed().await;

        let ops = Arc::new(std::sync::Mutex::new(Vec::new()));
        let seen = Arc::clone(&ops);
        let healthy = ScopeManager::fake_vanishing_after_signal(
            "SIGTERM",
            Arc::new(move |op| seen.lock().unwrap().push(op.clone())),
        );
        let failing = failing.restart_supervisor(Arc::new(healthy)).await;
        let reloaded = failing.assert_kept(&message).await;
        assert_eq!(reloaded.status, shown.status, "{kind:?}");
        failing.assert_retry_replays(&message).await;
        assert!(failing.profile().exists(), "{kind:?}: kept for Delete");
        failing.assert_deletes_and_frees_the_key(&reloaded).await;
        let unit = crate::scope::unit_name(&shown.id, 0).unwrap();
        assert!(
            ops.lock().unwrap().iter().any(
                |op| matches!(op, crate::scope::ScopeOp::Kill { unit: killed, .. } if *killed == unit)
            ),
            "{kind:?}: Delete signalled {unit}: {:?}",
            ops.lock().unwrap()
        );
    }
}

/// Why: on a launch with no scope the rollback looked only for processes that
/// show the session's marker. An agent that hides its marker and ignores the
/// hangup outlived its host, and the sweep still reported success (R-VWAAM),
/// so the create dropped its session over a running agent. A create whose
/// cleanup is confirmed must still leave nothing behind.
///
/// Specified, for both kinds: the confirmation is refused with no scope and
/// such an agent running. The create fails; the agent, its child and its host
/// have ended; no session, stored or listed, and no profile remain; and the
/// failure says that no session was accepted, so a fresh attempt is safe.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_failed_confirmation_reaps_the_agent_its_host_pinned_and_leaves_no_session() {
    for kind in Kind::BOTH {
        let failing = Failing::unscoped(kind, false).await;
        let (message, unaccepted) = failing.refused_create().await;
        failing.assert_tree_ended(&message);
        assert!(
            message.contains("injected confirmation failure") && !message.contains(TITLE),
            "{kind:?}: {message}"
        );
        assert!(unaccepted, "{kind:?}: nothing survives");
        assert!(failing.sup.sessions.lock().await.is_empty(), "{kind:?}");
        assert!(
            failing.sup.store.load_all().await.unwrap().is_empty(),
            "{kind:?}"
        );
        assert!(!failing.profile().exists(), "{kind:?}");
        assert_eq!(failing.host_starts(), 1, "{kind:?}: premise");
    }
}

/// How a late adopted host's agent takes the hangup its host's end sends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Hangup {
    /// It and what it started ignore it.
    Ignored,
    /// It ends, and what it started, in a session of its own, runs on.
    EndsAgent,
}

/// Why: an agent host's runtime adopts its host in the background, so a
/// create whose confirmation fails at once can roll back before the agent
/// process was pinned. The sweep then had no root on a launch with no scope,
/// found nothing by marker and counted as confirmed, and the session was
/// dropped over a running agent (R-KQHJK, R-A2RY0). The rollback must wait
/// for the pin, and sweep from it before it ends the host: the hangup that
/// end sends kills an ordinary agent, and nothing leads to what it started
/// after that.
///
/// Specified: a direct agent's runtime has reached its host but adopts it
/// only after the confirmation was refused, and there is no scope. The create
/// ends the agent and its child all the same and leaves no session, whether
/// or not the agent ignores the hangup. With a rollback sweep that fails too,
/// the session is kept, and its Delete ends them.
///
/// NOTE: the adoption is late by a fixed delay, so a create slower than that
/// would pass without having tested the wait. It could fail wrongly only on a
/// machine so slow that the released adoption takes longer than the rollback
/// waits for it (`ROLLBACK_ADOPTION_WAIT`).
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_create_that_fails_before_its_agent_host_is_adopted_still_finds_the_agent() {
    for (hangup, sweep_fails) in [
        (Hangup::Ignored, false),
        (Hangup::EndsAgent, false),
        (Hangup::Ignored, true),
    ] {
        let failing = Failing::adopted(
            Kind::Direct,
            Confirmation::Refused,
            ScopeManager::disabled(),
            sweep_fails,
            FaultHooks::default(),
            Adoption::Late,
        )
        .await;
        if hangup == Hangup::EndsAgent {
            // The child reports from inside its own session, so its report is
            // the evidence that the hangup of the agent's group cannot reach
            // it; the agent reports only after that.
            let dir = failing.tree.display();
            std::fs::write(
                failing.tree.join("agent.sh"),
                format!(
                    "setsid sh -c 'echo $$ > {dir}/child.tmp && mv {dir}/child.tmp {dir}/child; \
                     exec sleep 600' &\n\
                     while [ ! -e {dir}/child ]; do sleep 0.05; done\n\
                     echo $$ > {dir}/agent.tmp && mv {dir}/agent.tmp {dir}/agent\n\
                     exec sleep 600\n"
                ),
            )
            .unwrap();
        }
        let what = format!("{hangup:?}, sweep fails: {sweep_fails}");
        let (message, unaccepted) = failing.refused_create().await;
        assert_eq!(unaccepted, !sweep_fails, "{what}: {message}");
        if sweep_fails {
            let tree = failing.left_tree().await;
            let shown = failing.assert_kept(&message).await;
            tree.assert_running("premise");
            failing.heal();
            let deleted = failing.delete(&shown).await;
            assert!(
                matches!(deleted, ControlMsg::SessionDeleted { .. }),
                "{deleted:?}"
            );
            tree.assert_reaped("Delete");
        } else {
            failing.assert_tree_ended(&format!("{what}: {message}"));
            assert!(
                failing.sup.sessions.lock().await.is_empty(),
                "{what}: {message}"
            );
        }
    }
}

/// Why: a host whose child cannot be read is never adopted, so a failed
/// create's rollback has no root to sweep from and must not call its cleanup
/// confirmed (R-TMNM3). That is no reason to leave the host running, though: a
/// create that lost to a Delete has no session left to end it by (R-3ZX8N).
/// Nor may a runtime that never finishes adopting hold the create for ever.
///
/// Specified: a stand-in agent host says its child runs but names one that
/// cannot be pinned, or its runtime never gets past connecting. Either way the
/// rollback returns, has asked the host to shut down, and reports the cleanup
/// as unconfirmed with the reason. The stand-in is served by this test's own
/// process, which never ends, so the end itself is not confirmed either.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_rollback_ends_an_agent_host_whose_child_it_cannot_read() {
    let stuck: BoundaryGate = Arc::new(|| Box::pin(std::future::pending()));
    // At once, since each waits out real deadlines.
    tokio::join!(
        roll_back_unread_host(
            None,
            "Farhelm couldn't verify whether the agent is still running"
        ),
        roll_back_unread_host(Some(stuck), "did not answer in time"),
    );
}

/// One case of `a_rollback_ends_an_agent_host_whose_child_it_cannot_read`,
/// where the runtime meets `agent_adoption_gate` and the unconfirmed cleanup
/// must name `reason`.
async fn roll_back_unread_host(agent_adoption_gate: Option<BoundaryGate>, reason: &str) {
    use super::super::direct_agents::{DirectHost, LaunchedHost};
    use crate::direct_agent::runtime::tests::StandInAgentHost;
    use crate::hosts::tag::{HostRole, HostTag};

    let state = StateDir::new();
    let sup = Supervisor::new_with_seams(
        state.path(),
        state.path().join("never-run"),
        SupervisorTimeouts::default(),
        SupervisorSeams {
            scopes: Arc::new(ScopeManager::disabled()),
            faults: FaultHooks {
                agent_adoption_gate,
                ..FaultHooks::default()
            },
            ..SupervisorSeams::default()
        },
    )
    .await
    .expect("supervisor");
    let id = uuid::Uuid::new_v4().to_string();
    let name = crate::hosts::HostName::random().unwrap();
    let socket = crate::hosts::ensure_agents_dir(state.path())
        .unwrap()
        .join(name.to_string());
    let tag = HostTag {
        session_id: id.clone(),
        created_ns: crate::hosts::tag::creation_stamp(),
        role: HostRole::Agent {
            generation: 0,
            agent_instance: None,
        },
    };
    let host = StandInAgentHost::unpinnable(&socket, tag.encode().unwrap());
    let launched = LaunchedHost::Direct(DirectHost {
        handle: sup.start_direct_runtime(&id, 0, None, AgentKind::AntigravityAcp, &socket),
        name,
        socket,
    });

    let unwound = tokio::time::timeout(
        WAIT,
        sup.unwind_unpublished_launch(&launched, &id, None, None),
    )
    .await
    .expect("the rollback's wait for an adoption is bounded");
    assert!(
        host.shut_down.load(Ordering::SeqCst),
        "{reason}: the host was asked to end: {:?}",
        unwound.ended
    );
    let swept = format!("{:#}", unwound.swept.unwrap_err());
    assert!(swept.contains(reason), "{swept}");
    assert_eq!(unwound.child, None);
    host.task.abort();
}

/// Which start of a terminal agent a [`LosingHost`] fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Start {
    Create,
    Restart,
}

impl Start {
    const BOTH: [Start; 2] = [Start::Create, Start::Restart];
}

/// The supervisor's own first connection to a new terminal host failing with
/// its agent already running: once armed, the next host's adoption is held
/// until the agent reported its tree and then gets no time for a reply. The
/// host itself is a healthy one, so the rollback's connection reaches it.
/// On a launch with no scope, that agent is unmarked and ignores the hangup.
struct LosingHost {
    failing: Failing,
    /// The agent's report that the next adoption waits for; `None` until
    /// [`Self::arm`].
    lost_after: Arc<std::sync::Mutex<Option<PathBuf>>>,
}

impl LosingHost {
    /// Not armed yet, and with `faults` beside the lost adoption.
    async fn new(faults: FaultHooks) -> Self {
        let lost_after: Arc<std::sync::Mutex<Option<PathBuf>>> = Arc::default();
        let waits_for = Arc::clone(&lost_after);
        let failing = Failing::new(
            Kind::Terminal,
            Confirmation::Refused,
            ScopeManager::disabled(),
            false,
            FaultHooks {
                host_terminal_options: Some(Arc::new(move |options| {
                    let Some(reported) = waits_for.lock().unwrap().clone() else {
                        return;
                    };
                    wait_for_report(&reported);
                    options.deadlines.reply = Duration::ZERO;
                })),
                ..faults
            },
        )
        .await;
        LosingHost {
            failing,
            lost_after,
        }
    }

    /// Make the next host start fail as [`LosingHost`] says.
    fn arm(&self) {
        *self.lost_after.lock().unwrap() = Some(self.failing.tree.join("agent"));
    }

    /// Fail `start` with the agent running. The error, and for a Restart the
    /// session's id with the socket of the run it was to replace.
    async fn fail(&self, start: Start) -> (String, Option<(String, PathBuf)>) {
        match start {
            Start::Create => {
                self.arm();
                (self.failing.refused_create().await.0, None)
            }
            Start::Restart => {
                let (id, socket) = self.failing.ordinary_session().await;
                self.arm();
                let failed = self
                    .failing
                    .sup
                    .restart_session(&id, true, None, None)
                    .await;
                let error = failed.expect_err("the Restart must fail");
                (format!("{error:#}"), Some((id, socket)))
            }
        }
    }
}

/// Block a synchronous test hook until an agent has reported at `reported`.
fn wait_for_report(reported: &Path) {
    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(super::host_terminals::poll_until(
            "the agent to report its tree",
            || reported.exists(),
        ))
    });
}

impl Failing {
    /// Heal the faults and create a session whose agent is an ordinary one,
    /// with a conversation a Restart can resume; the next agent is the
    /// hangup-ignoring one again. Its id and its host's socket.
    async fn ordinary_session(&self) -> (String, PathBuf) {
        self.heal();
        let created = self.create().await;
        let ControlMsg::SessionCreated { session, .. } = created else {
            panic!("premise: an ordinary create succeeds: {created:?}");
        };
        // Only once this agent has read the file. A create does not wait for
        // its agent, which would otherwise be the hangup-ignoring kind too
        // and report its tree in place of the next one's.
        super::host_terminals::poll_until("the ordinary agent to start", || {
            self.tree.join("ordinary").exists()
        })
        .await;
        std::fs::remove_file(self.tree.join("plain")).unwrap();
        self.sup
            .record_conversation_for_test(&session.id, TEST_CONVERSATION)
            .await;
        let entry = self.sup.sessions.lock().await[&session.id].clone();
        let terminal = (entry.terminal.as_ref()).expect("premise: it has a terminal");
        (session.id, terminal.socket().to_path_buf())
    }
}

/// Why: a new terminal host can report ready and then not be usable by the
/// supervisor, with its agent already running. The rollback ended that host,
/// which only hangs the agent up, and then looked for processes by marker
/// alone. On a launch with no scope an agent that ignores the hangup and
/// hides its marker ran on, while the create dropped its session, or the
/// Restart gave the session its previous run back, as if nothing was left
/// (R-KQHJK, R-FPGPW, R-SB991).
///
/// Specified, for a create and for a Restart: the supervisor's connection to
/// the new host fails once such an agent runs. The agent and its child have
/// ended when the request fails. The create leaves no session, and the
/// session a Restart failed on is back on its previous terminal.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_terminal_start_that_fails_with_its_agent_running_ends_that_agent() {
    for start in Start::BOTH {
        let losing = LosingHost::new(FaultHooks::default()).await;
        let (message, replaced) = losing.fail(start).await;
        let failing = &losing.failing;
        failing.assert_tree_ended(&format!("{start:?}: {message}"));
        assert!(
            message.contains("connecting to the session's new terminal host"),
            "{start:?}: premise: {message}"
        );
        assert!(
            !message.contains("may still be running") && !message.contains(TITLE),
            "{start:?}: nothing is left: {message}"
        );
        match replaced {
            None => {
                assert!(failing.sup.sessions.lock().await.is_empty());
                assert!(failing.sup.store.load_all().await.unwrap().is_empty());
                assert!(!failing.profile().exists());
            }
            Some((id, previous)) => {
                let row = failing.sup.store.session(&id).await.unwrap().unwrap();
                assert_ne!(row.outcome, LastOutcome::Launching, "settled");
                let entry = failing.sup.sessions.lock().await[&id].clone();
                let terminal = (entry.terminal.as_ref()).expect("it has its terminal back");
                assert_eq!(terminal.socket(), previous);
            }
        }
    }
}

/// Why: a rollback that cannot read the agent process of its new host has
/// nothing to sweep from, and a sweep that then finds nothing by marker does
/// not show that the agent ended (R-TMNM3). Taking it for a success is what
/// loses a running agent. Leaving the host running until it can be read is no
/// answer either, since a failed start leaves no terminal host (R-FPGPW).
///
/// Specified, for a create and for a Restart: the new host is ended as in
/// `a_terminal_start_that_fails_with_its_agent_running_ends_that_agent`, but
/// its running agent could not be read. The host is ended all the same, and
/// the failure says that the agent could not be checked on. A create keeps
/// its session as a failed one (R-A2RY0, R-3ZX8N), and a Restart leaves its
/// session on the new launch, unsettled (R-ZWW0Y).
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_terminal_start_whose_agent_cannot_be_read_is_not_confirmed_cleaned_up() {
    for start in Start::BOTH {
        let losing = LosingHost::new(FaultHooks {
            failed_start_child_fault: Some(Arc::new(|| Err("injected: unreadable".to_string()))),
            ..FaultHooks::default()
        })
        .await;
        let (message, replaced) = losing.fail(start).await;
        // Ends what is left of the tree, which nothing of the product can
        // reach once its host is gone.
        let _tree = losing.failing.left_tree().await;
        assert!(
            message.contains(
                "could not check whether the new program is still running: injected: unreadable"
            ),
            "{start:?}: {message}"
        );
        assert!(
            !message.contains("may still be running"),
            "{start:?}: the host was ended: {message}"
        );
        match replaced {
            None => {
                losing.failing.assert_kept(&message).await;
            }
            Some((id, _)) => {
                let row = losing.failing.sup.store.session(&id).await.unwrap();
                let row = row.expect("the session is kept");
                assert_eq!(row.outcome, LastOutcome::Launching);
                assert_eq!(row.generation, 1, "on the new launch");
            }
        }
    }
}

/// Why: a Restart that finds its session deleted tears its new launch down.
/// It had adopted the new host, and so knew the agent process, but swept by
/// marker alone, so on a launch with no scope an agent that hides its marker
/// and ignores the hangup ran on with no session left to end it from
/// (R-KQHJK, R-9A5TQ).
///
/// Specified: the row is deleted once the Restart's new agent, such a one,
/// runs. The Restart fails saying that the new agent was torn back down, and
/// that agent and its child have ended.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_terminal_restart_that_loses_to_a_delete_ends_the_agent_it_started() {
    let rows: Arc<std::sync::Mutex<Option<(PathBuf, PathBuf)>>> = Arc::default();
    let lost = Arc::clone(&rows);
    let failing = Failing::new(
        Kind::Terminal,
        Confirmation::Refused,
        ScopeManager::disabled(),
        false,
        FaultHooks {
            host_restart_fault: Some(Arc::new(move |stage| {
                if stage != HostRestartStage::ReplacementStarted {
                    return Ok(());
                }
                let (reported, db) = lost.lock().unwrap().clone().expect("the test set it");
                wait_for_report(&reported);
                rusqlite::Connection::open(db)?.execute("DELETE FROM sessions", [])?;
                Ok(())
            })),
            ..FaultHooks::default()
        },
    )
    .await;
    *rows.lock().unwrap() = Some((
        failing.tree.join("agent"),
        failing.state.path().join("supervisor.db"),
    ));
    let (id, _) = failing.ordinary_session().await;
    let failed = failing.sup.restart_session(&id, true, None, None).await;
    let message = format!("{:#}", failed.expect_err("its session is gone"));
    failing.assert_tree_ended(&message);
    assert!(
        message.contains("the new agent was torn back down"),
        "{message}"
    );
}

/// A create of a directly integrated agent whose agent host never reports
/// ready, though it serves its socket and its agent runs: what a create meets
/// when the start runs out of time. The host is a stand-in, because a real
/// one ends on the shutdown a lost start asks for before the rollback looks.
/// It goes away once the rollback ends it. Its agent is one that only a sweep
/// rooted at it can reach.
struct LostStart {
    failing: Failing,
    reading: Reading,
    /// The launch record, with its text, that the end of the host spoiled.
    spoiled: Arc<std::sync::Mutex<Option<(PathBuf, String)>>>,
    /// The stand-in once it serves, until the rollback ends it.
    host: Arc<std::sync::Mutex<Option<LostHost>>>,
}

/// The stand-in of a [`LostStart`] and its socket.
type LostHost = (
    crate::direct_agent::runtime::tests::StandInAgentHost,
    PathBuf,
);

/// What comes of reading the agent of a [`LostStart`] from its host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reading {
    /// It is pinned.
    Pinned,
    /// The host names a child that cannot be pinned.
    Unpinnable,
    /// The host names its agent, and is gone before the agent is pinned.
    HostGone,
}

impl LostStart {
    /// `sweep_fails` is [`Failing`]'s. With `spoil_record` the launch record
    /// cannot be read once the host has ended, so the end of the start, unlike
    /// the host's, cannot be confirmed.
    async fn new(sweep_fails: bool, reading: Reading, spoil_record: bool) -> Self {
        let spoiled: Arc<std::sync::Mutex<Option<(PathBuf, String)>>> = Arc::default();
        let host: Arc<std::sync::Mutex<Option<LostHost>>> = Arc::default();
        let (spoils, ends) = (Arc::clone(&spoiled), Arc::clone(&host));
        let failing = Failing::new(
            Kind::Direct,
            Confirmation::Refused,
            ScopeManager::disabled(),
            sweep_fails,
            FaultHooks {
                agent_host_shutdown_fault: Some(Arc::new(move || {
                    let Some((host, socket)) = ends.lock().unwrap().take() else {
                        return Ok(());
                    };
                    host.task.abort();
                    std::fs::remove_file(&socket).expect("remove the stand-in's socket");
                    if spoil_record {
                        let state = socket.ancestors().nth(2).expect("the state directory");
                        let record = std::fs::read_dir(state.join("launch"))
                            .expect("the launch directory")
                            .map(|entry| entry.expect("a launch file").path())
                            .find(|path| path.extension().is_some_and(|ext| ext == "host"))
                            .expect("premise: the start was recorded");
                        let text = std::fs::read_to_string(&record).expect("the record");
                        std::fs::write(&record, "spoiled").expect("spoil the record");
                        *spoils.lock().unwrap() = Some((record, text));
                    }
                    Ok(())
                })),

                ..FaultHooks::default()
            },
        )
        .await;
        std::fs::write(failing.state.path().join("lose-host-starts"), b"").unwrap();
        LostStart {
            failing,
            reading,
            spoiled,
            host,
        }
    }

    /// Run the create, expected to fail: its message, and its agent's tree
    /// with whether the agent ran when the create returned. The unconfirmed
    /// start's socket is needed for cleanup but belongs only in the log.
    async fn fail(&self) -> (String, LostAgent) {
        use crate::direct_agent::runtime::tests::StandInAgentHost;

        // In a process group of its own: the test must not share one with a
        // tree that gets killed.
        let process = std::os::unix::process::CommandExt::process_group(
            std::process::Command::new("/bin/sh")
                .arg("-c")
                .arg(unmarked_tree_script(&self.failing.tree))
                .env_clear()
                .env("PATH", "/usr/local/bin:/usr/bin:/bin")
                .stdin(std::process::Stdio::null()),
            0,
        )
        .spawn()
        .expect("start the host's agent");
        let tree = self.failing.left_tree().await;
        let named = self.failing.state.path().join("lost-socket");
        let serve = async {
            super::host_terminals::poll_until("the host's start", || named.exists()).await;
            let socket = PathBuf::from(std::fs::read_to_string(&named).unwrap());
            let rows = self.failing.sup.store.load_all().await.unwrap();
            let [row] = &rows[..] else {
                panic!("premise: only the new session: {rows:?}");
            };
            let tag = crate::hosts::tag::HostTag {
                session_id: row.id.clone(),
                created_ns: crate::hosts::tag::creation_stamp(),
                role: crate::hosts::tag::HostRole::Agent {
                    generation: 0,
                    agent_instance: None,
                },
            };
            let (tag, agent) = (tag.encode().unwrap(), process.id());
            let host = match self.reading {
                Reading::Pinned => StandInAgentHost::serve(&socket, tag, agent),
                Reading::Unpinnable => StandInAgentHost::unpinnable(&socket, tag),
                Reading::HostGone => {
                    StandInAgentHost::dying_before_its_child_is_read(&socket, tag, agent)
                }
            };
            *self.host.lock().unwrap() = Some((host, socket.clone()));
            socket
        };
        let ((message, _), socket) = tokio::join!(self.failing.refused_create(), serve);
        assert!(
            message.contains("starting the session's agent process"),
            "premise: {message}"
        );
        assert!(
            !message.contains(&socket.display().to_string()),
            "the refusal exposed the socket: {message}"
        );
        let host = self.host.lock().unwrap().take();
        assert!(
            host.is_none_or(|(_, socket)| !socket.exists()),
            "no host is left: {message}"
        );
        (message, LostAgent { process, tree })
    }

    /// End every fault, the spoiled launch record included.
    fn heal(&self) {
        self.failing.heal();
        if let Some((record, text)) = self.spoiled.lock().unwrap().take() {
            std::fs::write(record, text).unwrap();
        }
    }
}

/// The agent of a [`LostStart`], which this test started itself and so has to
/// collect once it ended.
struct LostAgent {
    process: std::process::Child,
    tree: UnmarkedTree,
}

impl LostAgent {
    /// Assert that the agent and its child have ended. Never a blocking wait:
    /// an agent the sweep missed must fail the check, not hang the test.
    fn assert_reaped(&mut self, what: &str) {
        let _ = self.process.try_wait();
        self.tree.assert_reaped(what);
    }
}

/// Why: a create whose agent host came up too late for its start ended that
/// host, which only hangs the agent up, and then looked for processes by
/// marker alone. On a launch with no scope an agent that ignores the hangup
/// and hides its marker ran on, with the session dropped as if nothing was
/// left (R-KQHJK, R-FPGPW, R-SB991).
///
/// Specified: a create of a directly integrated agent whose host serves but
/// never reports ready fails with such an agent running. The agent and its
/// child have ended when it fails, and no session is left.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_lost_agent_host_start_ends_the_agent_it_had_running() {
    let lost = LostStart::new(false, Reading::Pinned, false).await;
    let (message, mut agent) = lost.fail().await;
    agent.assert_reaped(&message);
    assert!(
        !message.contains("may still be running") && !message.contains(TITLE),
        "nothing is left: {message}"
    );
    assert!(lost.failing.sup.sessions.lock().await.is_empty());
    assert!(
        (lost.failing.sup.store.load_all().await)
            .unwrap()
            .is_empty()
    );
}

/// Why: once its host has ended, an agent that hides its marker is reached
/// only from the process the failed create had read. A kept session that
/// forgot it would delete as if nothing ran (R-KQHJK, R-SB991).
///
/// Specified: as in `a_lost_agent_host_start_ends_the_agent_it_had_running`,
/// but the sweep fails and the agent runs on. The session is kept as a failed
/// one or, when the end of the start could not be confirmed either, as a
/// launch that may still run, whose Stop is refused and stops nothing
/// (R-Y0HXW, R-2ABHP). In that case the error gives Delete advice before
/// the original failure. Its Delete then succeeds, and the agent and its child
/// have ended when it returns.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_session_kept_after_a_lost_agent_host_start_deletes_its_agent() {
    for start_unconfirmed in [false, true] {
        let what = format!("start unconfirmed: {start_unconfirmed}");
        let lost = LostStart::new(true, Reading::Pinned, start_unconfirmed).await;
        let failing = &lost.failing;
        let (message, mut agent) = lost.fail().await;
        agent.tree.assert_running(&format!("{what}: premise"));
        let shown = if start_unconfirmed {
            super::direct_agents::assert_rollback_delete_advice(&message);
            let shown = failing.listed().await;
            let row = failing.sup.store.session(&shown.id).await.unwrap().unwrap();
            assert_eq!(row.outcome, LastOutcome::Launching, "{what}: {message}");
            let stopped = failing
                .send(ControlMsg::StopSession {
                    expected_agent: farhelm_proto::AgentTarget::Exact(None),
                    req_id: 4,
                    session_id: shown.id.clone(),
                    failed_run: shown.failed_run_guard(),
                    refuse_if_tabs_open: true,
                    refuse_if_agent_running: false,
                    refuse_if_working: false,
                })
                .await;
            assert!(
                matches!(
                    &stopped,
                    ControlMsg::Error { kind: ErrorKind::Conflict, message, .. }
                        if message.contains("This session's latest launch was never confirmed")
                ),
                "{what}: {stopped:?}"
            );
            agent.tree.assert_running(&format!("{what}: after Stop"));
            shown
        } else {
            failing.assert_kept(&message).await
        };
        lost.heal();
        failing.assert_deletes_and_frees_the_key(&shown).await;
        agent.assert_reaped(&what);
    }
}

/// Why: a failed create that cannot read its agent process has nothing to
/// sweep from, and finding nothing by marker does not show that the agent
/// ended (R-TMNM3). A Restart leaves such a host running for its session; a
/// failed create must not, since Delete refuses while the host stays
/// (R-FPGPW, R-1P2ZG).
///
/// Specified: as in `a_lost_agent_host_start_ends_the_agent_it_had_running`,
/// but the agent cannot be read, either because its process cannot be pinned
/// or because the host goes away first, which leaves the agent running. No
/// host is left all the same, the failure says that the agent could not be
/// checked on and why, and the session is kept as a failed one that can be
/// deleted.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_lost_agent_host_start_whose_agent_cannot_be_read_keeps_the_session() {
    for (reading, why) in [
        (Reading::Unpinnable, "could not check the agent (process 1)"),
        (
            Reading::HostGone,
            "Farhelm couldn't tell whether the agent is still running",
        ),
    ] {
        let lost = LostStart::new(false, reading, false).await;
        let (message, agent) = lost.fail().await;
        agent.tree.assert_running(&format!("{reading:?}: premise"));
        assert!(
            message.contains("could not check whether the new program is still running")
                && message.contains(why),
            "{reading:?}: {message}"
        );
        let shown = lost.failing.assert_kept(&message).await;
        lost.heal();
        lost.failing.assert_deletes_and_frees_the_key(&shown).await;
    }
}

/// Where rollback loses the host. Restart needs to tell these apart
/// even when none of them gives it a process to pin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ChildCheck {
    /// Already gone when rollback first tries to read the tag.
    Gone,
    /// Vanishes after reporting a running child.
    Vanish,
    /// Vanishes at the same point, having already reported an exit.
    Reaped,
    /// Stops answering but stays alive after reporting a running child.
    Freeze,
}

/// A stand-in can play either side of a socket replacement. Only the
/// original helper ever answered with this session's tag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum HelperMode {
    /// Fail at the specified point in rollback.
    Check(ChildCheck),
    /// Answer the second tag check only.
    Retry,
    /// Drop the connection once another process holds the socket.
    Replace,
    /// Serve a different session at the same path.
    Foreign,
    /// Answer with a tag the supervisor cannot decode.
    Unreadable,
    /// Hold the replacement socket without answering.
    Silent,
}

impl HelperMode {
    /// Rust builds the Info replies. Cases differing only in the reply
    /// have the same conversation with the supervisor.
    fn argument(self) -> &'static str {
        match self {
            Self::Check(ChildCheck::Gone) => "gone",
            Self::Check(ChildCheck::Vanish | ChildCheck::Reaped) => "vanish",
            Self::Check(ChildCheck::Freeze) => "freeze",
            Self::Retry => "retry",
            Self::Replace => "replace",
            Self::Foreign | Self::Unreadable => "refuse",
            Self::Silent => "silent",
        }
    }
}

/// A lost start as in [`LostStart`], with a separate process serving the
/// socket. An in-process stand-in can't catch a mistaken signal or prove
/// the right one was sent. This one has a host's argv and peer credentials.
///
/// The spawn sends Hello+Shutdown before rollback gets its turn. Leave
/// the socket in place even in the "gone" case, so the spawn reports a
/// possible survivor. The first Info of rollback checks the tag. The
/// second is the first chance to fail the child check. On "vanish", die
/// with the socket still in place too. Unlinking it first would let the
/// client see a missing socket while the process still names it (R-HQRVS).
pub(super) async fn lost_helper(
    state: &StateDir,
    sup: &Supervisor,
    mode: HelperMode,
) -> tokio::process::Child {
    use crate::hosts::{HostRole, HostTag};
    use agent_host::protocol::{HostMessage, Info, StdinState, encode_host};
    use base64::{Engine as _, engine::general_purpose::STANDARD};

    const HELPER: &str = r#"
import base64, os, signal, socket, sys
mode, path = sys.argv[1], sys.argv[-1]
welcome, info = map(base64.b64decode, sys.argv[2:4])
listener = socket.socket(socket.AF_UNIX)
listener.bind(path + '.new')
listener.listen()
os.rename(path + '.new', path)

def frame(conn):
    n = int.from_bytes(conn.recv(4, socket.MSG_WAITALL), 'big')
    return conn.recv(n, socket.MSG_WAITALL)[0]

def answer():
    conn, _ = listener.accept()
    assert frame(conn) == 0x10
    conn.sendall(welcome)
    assert frame(conn) == 0x40
    return conn

if mode in ('refuse', 'silent'):
    print('bound', flush=True)
    if mode == 'silent':
        signal.pause()
    while True:
        with answer() as conn:
            conn.sendall(info)
            assert not conn.recv(1)

with listener.accept()[0] as spawn:
    assert frame(spawn) == 0x10 and frame(spawn) == 0x16
if mode == 'gone':
    sys.exit(0)
if mode == 'retry':
    answer().close()
with answer() as conn:
    conn.sendall(info)
    if mode == 'retry':
        assert frame(conn) == 0x16
        os.unlink(path)
        sys.exit(0)
    assert frame(conn) == 0x40
    print('pin', flush=True)
    if mode == 'vanish':
        os._exit(0)
    if mode == 'freeze':
        signal.pause()
    assert mode == 'replace'
    sys.stdin.read()
signal.pause()
"#;
    let named = state.path().join("lost-socket");
    super::host_terminals::poll_until("the host's start", || named.exists()).await;
    let socket = std::fs::read_to_string(named).unwrap();
    let rows = sup.store.load_all().await.unwrap();
    let [row] = &rows[..] else {
        panic!("expected one session: {rows:?}")
    };
    let tag = HostTag {
        session_id: if mode == HelperMode::Foreign {
            "other".into()
        } else {
            row.id.clone()
        },
        created_ns: crate::hosts::tag::creation_stamp(),
        role: HostRole::Agent {
            generation: row.generation,
            agent_instance: None,
        },
    };
    // Neither pid in the wire sample identifies the peer. That authority
    // comes from the socket, and the child check won't get an answer.
    let info = Info {
        host_pid: 1,
        child_pid: 1,
        child_exit: (mode == HelperMode::Check(ChildCheck::Reaped))
            .then_some(agent_host::protocol::ChildExit::Code(0)),
        checkpoint_seq: 1,
        checkpoint_offset: 0,
        tail_start: 0,
        end: 0,
        input_accepted: 0,
        input_written: 0,
        stdin: StdinState::Open,
        tag: if mode == HelperMode::Unreadable {
            vec![]
        } else {
            tag.encode().unwrap()
        },
    };
    tokio::process::Command::new("/usr/bin/python3")
        .args(["-I", "-c", HELPER, mode.argument()])
        .arg(STANDARD.encode(encode_host(&HostMessage::Welcome { version: 1 })))
        .arg(STANDARD.encode(encode_host(&HostMessage::InfoReply(info))))
        .arg("--socket")
        .arg(socket)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .expect("start the stand-in agent host")
}

/// Check the stand-in reached the intended request. For a replacement,
/// wait for the socket to change hands before releasing the first host.
pub(super) async fn helper_ready(host: &mut tokio::process::Child, expected: &[u8]) {
    use tokio::io::AsyncReadExt as _;
    let mut buf = vec![0; expected.len()];
    tokio::time::timeout(WAIT, host.stdout.as_mut().unwrap().read_exact(&mut buf))
        .await
        .expect("stand-in did not reach its boundary")
        .unwrap();
    assert_eq!(buf.as_slice(), expected);
}

/// A host that goes silent after the tag check can leave a session
/// undeletable. End that very process by signal, but keep the warning and
/// the session because nothing established whether its child ended.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_failed_create_signals_the_host_that_froze_during_the_child_check() {
    use std::os::unix::process::ExitStatusExt as _;
    let failing = Failing::unscoped(Kind::Direct, false).await;
    std::fs::write(failing.state.path().join("lose-host-starts"), b"").unwrap();
    let ((message, _), mut host) = tokio::join!(
        failing.refused_create(),
        lost_helper(
            &failing.state,
            &failing.sup,
            HelperMode::Check(ChildCheck::Freeze)
        )
    );
    helper_ready(&mut host, b"pin\n").await;
    assert_eq!(
        host.try_wait().unwrap().and_then(|status| status.signal()),
        Some(libc::SIGTERM),
        "{message}"
    );
    assert!(
        message.contains("couldn't tell whether the agent is still running"),
        "{message}"
    );
    failing.assert_kept(&message).await;
}

/// A replacement socket must not transfer authority to signal or shut
/// down a host. A refusal at the tag check leaves both processes alone,
/// including when the new host answered with an unreadable tag. Only
/// a positive mismatch can justify naming another session. If it
/// never answers, the verified process alone must receive the signal,
/// even though both processes still name the socket in their argv.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_failed_create_spares_a_replacement_host_it_cannot_verify() {
    use std::os::unix::process::ExitStatusExt as _;
    for (mode, refusal) in [
        (HelperMode::Foreign, Some("belongs to another session")),
        (
            HelperMode::Unreadable,
            Some("couldn't be identified as belonging to this session"),
        ),
        (HelperMode::Silent, None),
    ] {
        let failing = Failing::unscoped(Kind::Direct, false).await;
        std::fs::write(failing.state.path().join("lose-host-starts"), b"").unwrap();
        let replace = async {
            let mut old = lost_helper(&failing.state, &failing.sup, HelperMode::Replace).await;
            helper_ready(&mut old, b"pin\n").await;
            let mut new = lost_helper(&failing.state, &failing.sup, mode).await;
            helper_ready(&mut new, b"bound\n").await;
            drop(old.stdin.take());
            (old, new)
        };
        let ((message, _), (mut old, mut new)) = tokio::join!(failing.refused_create(), replace);
        assert!(new.try_wait().unwrap().is_none(), "{mode:?}: {message}");
        if let Some(refusal) = refusal {
            assert!(message.contains(refusal), "{message}");
            assert_eq!(
                message.contains("belongs to another session"),
                mode == HelperMode::Foreign,
                "{message}"
            );
            assert!(!message.contains("Farhelm tag"), "{message}");
            assert!(!message.contains("try deleting the session"), "{message}");
            assert!(old.try_wait().unwrap().is_none(), "{message}");
            old.kill().await.unwrap();
        } else {
            assert_eq!(
                old.try_wait().unwrap().and_then(|status| status.signal()),
                Some(libc::SIGTERM),
                "{message}"
            );
        }
        new.kill().await.unwrap();
    }
}

/// A transient failure of the first tag read must still get a retry.
/// The second connection verifies the tag and sends Shutdown, but the
/// missing child check still leaves the session listed with a warning.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_failed_create_retries_once_when_the_first_tag_check_fails() {
    let failing = Failing::unscoped(Kind::Direct, false).await;
    std::fs::write(failing.state.path().join("lose-host-starts"), b"").unwrap();
    let ((message, _), mut host) = tokio::join!(
        failing.refused_create(),
        lost_helper(&failing.state, &failing.sup, HelperMode::Retry)
    );
    assert!(
        tokio::time::timeout(WAIT, host.wait())
            .await
            .expect("stand-in never received Shutdown")
            .unwrap()
            .success(),
        "{message}"
    );
    assert!(
        message.contains("couldn't communicate with the agent process"),
        "{message}"
    );
    failing.assert_kept(&message).await;
}

/// What a user does next with a kept session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Next {
    Delete,
    /// Rename it first, which rebuilds the session's entry.
    RenameThenDelete,
    Stop,
    Restart,
}

/// Why: without a scope, the process the ended host's runtime had pinned is
/// the only way to an agent that hides its marker. If the kept session forgot
/// it, its Delete would find nothing, report success and drop the session
/// while the agent runs: the reported bug, one step later (R-KQHJK,
/// R-SB991). Stop of a session that was never confirmed is refused
/// (R-Y0HXW); this one is settled as failed, so it must run.
///
/// Specified, for both kinds: the confirmation is refused with no scope, and
/// the rollback sweep fails, so the session is kept and the agent and its
/// child still run. The next Delete, Delete after a rename, Stop or Restart
/// succeeds, and the agent and its child have ended when it returns.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_kept_sessions_next_operation_reaps_the_agent_its_create_had_pinned() {
    for kind in Kind::BOTH {
        for next in [
            Next::Delete,
            Next::RenameThenDelete,
            Next::Stop,
            Next::Restart,
        ] {
            let what = format!("{kind:?}, {next:?}");
            let failing = Failing::unscoped(kind, true).await;
            let (message, _) = failing.refused_create().await;
            let tree = failing.left_tree().await;
            let mut shown = failing.assert_kept(&message).await;
            tree.assert_running(&format!("{what}: premise"));
            failing.heal();

            if next == Next::RenameThenDelete {
                let renamed = failing
                    .send(ControlMsg::RenameSession {
                        req_id: 3,
                        session_id: shown.id.clone(),
                        title: "Renamed".into(),
                        expected_title: None,
                    })
                    .await;
                let ControlMsg::SessionRenamed { session, .. } = renamed else {
                    panic!("{what}: {renamed:?}");
                };
                assert_eq!(session.title, "Renamed");
                shown = failing.listed().await;
            }
            match next {
                Next::Delete | Next::RenameThenDelete => {
                    failing.assert_deletes_and_frees_the_key(&shown).await;
                }
                Next::Stop => {
                    let stopped = failing
                        .send(ControlMsg::StopSession {
                            expected_agent: farhelm_proto::AgentTarget::Exact(None),
                            req_id: 4,
                            session_id: shown.id.clone(),
                            failed_run: shown.failed_run_guard(),
                            refuse_if_tabs_open: true,
                            refuse_if_agent_running: shown.agent_known_ended(),
                            refuse_if_working: false,
                        })
                        .await;
                    assert!(
                        matches!(stopped, ControlMsg::SessionStopped { .. }),
                        "{what}: {stopped:?}"
                    );
                    assert_eq!(failing.listed().await.status, shown.status, "{what}");
                }
                Next::Restart => {
                    // Restart resumes a conversation, which this agent never
                    // reported.
                    failing
                        .sup
                        .record_conversation_for_test(&shown.id, TEST_CONVERSATION)
                        .await;
                    failing
                        .sup
                        .restart_session(&shown.id, true, None, None)
                        .await
                        .unwrap_or_else(|error| panic!("{what}: {error:#}"));
                }
            }
            tree.assert_reaped(&what);
        }
    }
}

/// Why: the pinned process is remembered only while the supervisor that read
/// it runs, because a bare process number must not be stored (R-AZJV7). What
/// a later supervisor then does is a stated limit (R-VWAAM), and must be the
/// ordinary markers sweep rather than a refusal the user cannot get past.
///
/// Specified, for both kinds: a kept session whose unmarked agent still runs
/// is still listed as failed after a supervisor restart. Its Delete succeeds
/// and leaves that agent running, since nothing leads to it any more.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_later_supervisor_deletes_a_kept_session_by_its_markers_alone() {
    for kind in Kind::BOTH {
        let failing = Failing::unscoped(kind, true).await;
        let (message, _) = failing.refused_create().await;
        let tree = failing.left_tree().await;
        let failing = failing
            .restart_supervisor(Arc::new(ScopeManager::disabled()))
            .await;
        let shown = failing.assert_kept(&message).await;
        failing.assert_deletes_and_frees_the_key(&shown).await;
        tree.assert_running(&format!("{kind:?}: nothing leads to it"));
    }
}

/// Why: a terminal runtime that does not take up the shutdown is stopped, and
/// its host is ended by a signal instead (R-3ZX8N). Such a runtime keeps the
/// last answer it had, a running agent, so a kept session that held on to it
/// would refuse the Delete its own row offers (R-NNGTQ).
///
/// Specified: with the runtime held in a snapshot encode, the confirmation
/// refused and the rollback sweep failing, the create fails no sooner than
/// the runtime's 15 s bound and keeps its session as a failed one. A Delete
/// with the ended-agent guard succeeds and ends the agent.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_kept_session_whose_host_was_ended_by_a_signal_deletes_as_ended() {
    let gate = crate::hosts::terminal::EncodeGate::closed();
    let held = gate.clone();
    let failing = Failing::new(
        Kind::Terminal,
        Confirmation::Refused,
        ScopeManager::disabled(),
        true,
        FaultHooks {
            host_terminal_options: Some(Arc::new(move |options| {
                options.encode_gate = Some(held.clone());
                options.checkpoints = crate::hosts::CheckpointPolicy {
                    min_bytes: 1,
                    max_bytes: 1,
                    ..Default::default()
                };
            })),
            ..FaultHooks::default()
        },
    )
    .await;
    let started = tokio::time::Instant::now();
    let (message, _) = failing.refused_create().await;
    let took = started.elapsed();
    let tree = failing.left_tree().await;
    assert!(
        took >= Duration::from_secs(15),
        "premise: the runtime did not take up the shutdown: {took:?}"
    );
    assert!(
        !gate.expired(),
        "premise: the encode was held throughout: {took:?}"
    );
    let shown = failing.assert_kept(&message).await;
    tree.assert_running("premise");
    failing.heal();
    let deleted = failing.delete(&shown).await;
    assert!(
        matches!(deleted, ControlMsg::SessionDeleted { .. }),
        "{deleted:?}"
    );
    tree.assert_reaped("Delete");
    gate.open();
}

/// Why: a session kept over its managed checkout and one kept over its
/// unconfirmed cleanup are the same failed session, so a create with both
/// must say both, and Delete must handle both. An agent's keyed retry first
/// inspects the recorded attempt, and an answer other than the recorded
/// failure would put a second approval card in front of the user (R-CZKAR).
///
/// Specified: a create with a managed checkout has its confirmation refused
/// and its rollback sweep fail. The error says that the checkout and the
/// session are kept, the session is listed as failed, and the checkout stays
/// recorded as allocated. The retry's inspection answers with that same
/// error. Delete ends the agent, removes the session and takes the checkout
/// out of its place.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_kept_checkout_session_replays_its_failure_and_deletes_with_its_checkout() {
    let failing = Failing::unscoped(Kind::Terminal, true).await;
    let root = failing.state.path().join("checkouts");
    std::fs::create_dir(&root).unwrap();
    let checkout = checkout_fixture(&root);
    let failure = fresh_create(
        &failing.sup,
        &checkout,
        Some(IntentClaim {
            intent_key: KEY.into(),
            fingerprint: checkout_fingerprint(&checkout),
            dedup_scope: DedupScope::SessionLifetime,
        }),
    )
    .await
    .expect_err("the confirmation is refused");
    let tree = failing.left_tree().await;
    let message = format!("{failure:#}");
    assert!(
        message.contains("allocated and is kept for inspection")
            && message.contains("could not confirm that everything it started has stopped"),
        "{message}"
    );
    let shown = failing.listed().await;
    assert!(
        matches!(&shown.status, SessionStatus::Error { detail, .. } if *detail == message),
        "{:?}",
        shown.status
    );
    let plan = failing
        .sup
        .store
        .member_working_copy(&shown.id)
        .await
        .unwrap()
        .expect("the checkout stays recorded");
    assert_eq!(
        plan.allocation_state,
        crate::working_copies::AllocationState::Allocated
    );
    let directory = PathBuf::from(plan.canonical_path.unwrap());
    assert!(directory.is_dir(), "premise: the checkout was made");

    let inspected = failing
        .sup
        .reconcile_github_checkout_checked(
            KEY.into(),
            &checkout.client_identity,
            80,
            24,
            false,
            true,
            None,
            false,
        )
        .await
        .expect_err("the retry gets the recorded failure");
    assert_eq!(format!("{inspected:#}"), message);
    assert_eq!(failing.host_starts(), 1, "and starts nothing");

    failing.heal();
    let deleted = failing.delete(&shown).await;
    assert!(
        matches!(deleted, ControlMsg::SessionDeleted { .. }),
        "{deleted:?}"
    );
    tree.assert_reaped("Delete");
    assert!(!directory.exists(), "Delete took the checkout with it");
    assert!(
        failing
            .sup
            .store
            .session(&shown.id)
            .await
            .unwrap()
            .is_none()
    );
}

/// Keep the agent host alive across rollback. Clear the fault after
/// checking what survived so teardown can shut down the host.
async fn unconfirmed_host() -> (Failing, Arc<AtomicBool>) {
    let host_stays = Arc::new(AtomicBool::new(true));
    let fault = Arc::clone(&host_stays);
    let failing = Failing::new(
        Kind::Direct,
        Confirmation::Refused,
        ScopeManager::disabled(),
        true,
        FaultHooks {
            agent_host_shutdown_fault: Some(Arc::new(move || {
                if fault.load(Ordering::SeqCst) {
                    return Err("injected: the host did not confirm its end".into());
                }
                Ok(())
            })),
            ..FaultHooks::default()
        },
    )
    .await;
    (failing, host_stays)
}

/// When the host may still run, the retained session has no final error
/// to identify it by. The helm still needs its ID to warn about both
/// sessions without treating the replacement as a confirmed launch.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn agent_replace_reports_an_unconfirmed_launch_by_id() {
    let (failing, host_stays) = unconfirmed_host().await;
    let (source, request) = failing.replacement_request(failing.state.path()).await;
    let reply = failing.send(request).await;
    let tree = failing.left_tree().await;
    tree.assert_running("premise");
    host_stays.store(false, Ordering::SeqCst);
    let ControlMsg::AgentReplacementRetained {
        req_id: 1,
        session_id,
    } = reply
    else {
        panic!("{reply:?}");
    };
    assert_ne!(session_id, source.id);
    assert!(failing.sup.sessions.lock().await.contains_key(&session_id));
    let store = &failing.sup.store;
    let kept = store.session(&session_id).await.unwrap().unwrap();
    assert_eq!(kept.outcome, LastOutcome::Launching);
    assert_eq!(store.session(&source.id).await.unwrap().unwrap(), source);
}

/// Why: a host that may still run is a different case. Its agent may be
/// alive and its host may still answer, so the session must stay an
/// unconfirmed launch with a pending request, which a retry can recover
/// (R-SQ25T), and not a failed one that says nothing is left (R-N0C8H).
///
/// Specified: the confirmation is refused, the rollback sweep fails and the
/// agent host does not confirm its end. The session is stored as launching
/// and not as failed, its request stays pending, and the error does not
/// promise that a Delete retries only a cleanup.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_failed_create_whose_host_cannot_be_ended_stays_an_unconfirmed_launch() {
    let (failing, host_stays) = unconfirmed_host().await;
    let (message, unaccepted) = failing.refused_create().await;
    let tree = failing.left_tree().await;
    assert!(
        message.contains("the host did not confirm its end") && !message.contains(TITLE),
        "{message}"
    );
    assert!(!unaccepted);
    let shown = failing.listed().await;
    let row = failing.sup.store.session(&shown.id).await.unwrap().unwrap();
    assert_eq!(row.outcome, LastOutcome::Launching);
    assert!(!row.failed_before_host);
    assert_eq!(
        failing
            .sup
            .store
            .reservation(KEY)
            .await
            .unwrap()
            .unwrap()
            .outcome,
        ReservationOutcome::Pending
    );
    assert!(failing.profile().exists(), "the agent may still use it");
    tree.assert_running("premise");
    host_stays.store(false, Ordering::SeqCst);
}

/// Why: a create that lost to a Delete has no session left to keep, so its
/// error is the only thing that can say what may still run. It used to pass
/// over a scope it could not confirm (R-A2RY0).
///
/// Specified, for both kinds: the row is deleted while the launch is under
/// way and the scope never goes away. The create fails as deleted, its error
/// names the scope, no session remains, and the profile of an agent that may
/// still run is left alone.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_create_lost_to_a_delete_names_the_scope_it_could_not_confirm() {
    for kind in Kind::BOTH {
        let failing = Failing::new(
            kind,
            Confirmation::LostToDelete,
            unconfirming_scopes(),
            false,
            FaultHooks::default(),
        )
        .await;
        let (message, _) = failing.refused_create().await;
        assert!(
            message.contains("deleted while it was being created")
                && message.contains("scope")
                && !message.contains(TITLE),
            "{kind:?}: {message}"
        );
        assert!(failing.sup.sessions.lock().await.is_empty(), "{kind:?}");
        assert!(
            failing.sup.store.load_all().await.unwrap().is_empty(),
            "{kind:?}"
        );
        assert!(failing.profile().exists(), "{kind:?}: it may be in use");
    }
}

/// Why: the scope is what reaches a daemon that hides its marker and left the
/// agent's process tree, so only a real scope proves the reported case end to
/// end: the session is kept, and its Delete kills what the user could not
/// see.
///
/// Specified, with the real user manager (else `SKIPPED`): a terminal
/// agent's launch starts such a daemon in its scope, the confirmation is
/// refused and the rollback sweep fails. The session is kept and the daemon
/// runs on. A Delete under the next supervisor, which has no pinned process
/// to start from, ends the daemon and removes the session.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn deleting_a_kept_session_ends_the_hidden_daemon_in_its_real_scope() {
    let scopes = ScopeManager::for_platform();
    if !scopes.available().await {
        eprintln!(
            "SKIPPED deleting_a_kept_session_ends_the_hidden_daemon_in_its_real_scope: no usable \
             systemd user manager on this host"
        );
        return;
    }
    let failing = Failing::new(
        Kind::Terminal,
        Confirmation::Refused,
        scopes,
        true,
        FaultHooks::default(),
    )
    .await;
    // In a session of its own and, once its parent has gone, nobody's
    // descendant but init's. The report of the agent's tree comes last, so
    // the create goes on only once the daemon's pid is there too.
    let script = failing.tree.join("agent.sh");
    let agent = std::fs::read_to_string(&script).unwrap();
    std::fs::write(
        &script,
        format!(
            "[ -e {dir}/plain ] || (setsid sleep 600 & echo $! > {dir}/daemon)\n{agent}",
            dir = failing.tree.display()
        ),
    )
    .unwrap();

    let (message, _) = failing.refused_create().await;
    let _tree = failing.left_tree().await;
    let pid: u32 = std::fs::read_to_string(failing.tree.join("daemon"))
        .expect("premise: the daemon started")
        .trim()
        .parse()
        .unwrap();
    let (_, start, _) = crate::procs::read_process(pid)
        .unwrap()
        .expect("premise: the daemon runs");
    let daemon = crate::hosts::ProcessRoot { pid, start };
    // Nothing else ends it if this test fails before the Delete does.
    let _killed = KillProcess(daemon);
    assert_eq!(daemon.recheck(), Ok(Some(daemon)), "premise: it runs on");
    let cgroup = std::fs::read_to_string(format!("/proc/{pid}/cgroup")).unwrap();
    assert!(
        cgroup.contains("/farhelm-") && cgroup.contains("-0.scope"),
        "premise: it is in the launch's scope: {cgroup}"
    );

    let failing = failing
        .restart_supervisor(Arc::new(ScopeManager::for_platform()))
        .await;
    let shown = failing.assert_kept(&message).await;
    let deleted = failing.delete(&shown).await;
    assert!(
        matches!(deleted, ControlMsg::SessionDeleted { .. }),
        "{deleted:?}"
    );
    assert_eq!(daemon.recheck(), Ok(None), "Delete ended the daemon");
}
