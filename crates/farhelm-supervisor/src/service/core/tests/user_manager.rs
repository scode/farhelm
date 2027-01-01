//! What a session needs from the host's systemd user manager, checked with
//! fake managers against real terminal and agent hosts.
//!
//! Fakes because the real manager is the whole machine's: no test may stop
//! it, or make it slow, to see what Farhelm does then. The end-to-end suite
//! covers the same actions on a real manager that works.

use super::direct_agents::{
    RestartPrograms, any_kill, create_claim, direct_row, plant_row, reservation_outcome,
    restarted_supervisor_with, retry_create, stored_direct_session_shaped,
};
use super::host_terminals::host_row;
use super::*;
use crate::direct_agent::runtime::tests::{SH_AGENT, launch, until};
use crate::direct_agent::runtime::{DirectAgentHandle, Link};
use crate::hosts::HostProcess;
use crate::scope::{FakeProbe, NoManager, ScopeManager, ScopeOp};

type ScopeOps = std::sync::Mutex<Vec<ScopeOp>>;

/// What a refused Restart must leave exactly as it was.
#[derive(Debug, PartialEq)]
struct Untouched {
    generation: i64,
    agent_host: HostProcess,
    /// The agent itself, which a Restart ends before its host.
    agent: u32,
    tab_host: HostProcess,
}

impl Untouched {
    /// Session `id` and its shell tab `tab` as they are now, both running,
    /// and a directly integrated agent idle on an open runtime.
    async fn read(sup: &Supervisor, id: &str, tab: &str) -> Self {
        let entry = sup.sessions.lock().await[id].clone();
        let (agent_host, agent) = match (&entry.terminal, &entry.direct) {
            (Some(terminal), None) => (
                terminal.adopted_process(),
                terminal
                    .probe()
                    .expect("read the agent's terminal")
                    .live_pid()
                    .expect("the agent runs"),
            ),
            (None, Some(direct)) => {
                assert!(!direct.is_closed(), "the runtime is open");
                assert_eq!(direct.status().session_status(), SessionStatus::Idle);
                let agent = direct
                    .pinned_child_root()
                    .expect("read the agent's process")
                    .expect("the agent runs");
                (direct.adopted_process(), agent.pid)
            }
            _ => panic!("a session has a terminal or a direct agent"),
        };
        let tab_terminal = sup
            .tab_host_for_test(id, tab)
            .await
            .expect("the tab is still open");
        tab_terminal
            .probe()
            .expect("read the tab's terminal")
            .live_pid()
            .expect("the tab's shell runs");
        let running = |host: Option<HostProcess>| {
            let host = host.expect("a real host process");
            assert!(host.is_running().expect("read the host process"));
            host
        };
        Untouched {
            generation: entry.generation,
            agent_host: running(agent_host),
            agent,
            tab_host: running(tab_terminal.adopted_process()),
        }
    }
}

/// Wait until `runtime` holds its agent host and the agent has opened its
/// session. A reload and a Restart both hand the runtime out before that.
async fn until_idle(runtime: &DirectAgentHandle) {
    until(runtime, "the agent to open its session", |status| {
        status.link == Link::Connected && status.session_status() == SessionStatus::Idle
    })
    .await;
}

/// Restart session `id`, whose fake manager reports to `ops`, under every
/// kind of unusable manager, then under one that has just recovered.
///
/// Each refusal must say which kind it was, and leave the agent, its
/// terminal and `tab` running at the same launch. A directly integrated
/// agent also keeps the runtime it had: a Restart closes that before it
/// stops anything, which ends every open view. The Restart after the
/// recovery comes right after a time-out, so it also shows that Restart does
/// not wait out the minute teardown waits (R-EJ80N). It gets a scope.
async fn refused_until_the_manager_recovers(
    sup: &Arc<Supervisor>,
    ops: &ScopeOps,
    id: &str,
    tab: &str,
) {
    let scopes = &sup.seams.scopes;
    let before = Untouched::read(sup, id, tab).await;
    let runtime = sup.sessions.lock().await[id].direct.clone();
    let refused = async |case: &str, problem: &str| {
        let error = sup
            .restart_session(id, true, None, None)
            .await
            .expect_err(case);
        assert_eq!(error_kind(&error), ErrorKind::Unavailable, "{case}");
        assert_eq!(
            format!("{error:#}"),
            format!(
                "This host's systemd user manager {problem}, so the session was not restarted, \
                 and nothing was stopped. Farhelm needs it to run sessions on Linux. Check it on \
                 the host with `systemctl --user status`, then try again."
            ),
            "{case}"
        );
        assert_eq!(Untouched::read(sup, id, tab).await, before, "{case}");
        assert!(!any_kill(ops), "{case}: no scope was signalled");
        assert!(
            runtime.as_ref().is_none_or(|runtime| !runtime.is_closed()),
            "{case}: the agent's runtime was closed"
        );
    };
    for (case, probe, questions, problem) in [
        ("missing", FakeProbe::Absent, None, "isn't working"),
        ("silent", FakeProbe::TimedOut, None, "didn't answer in time"),
        (
            "dead since its probe",
            FakeProbe::Usable,
            Some(NoManager::Unusable),
            "isn't working",
        ),
        (
            "silent since its probe",
            FakeProbe::Usable,
            Some(NoManager::TimedOut),
            "didn't answer in time",
        ),
    ] {
        scopes.start_over(vec![probe]);
        scopes.fail_questions(questions);
        refused(case, problem).await;
    }

    scopes.fail_questions(None);
    scopes.start_over(vec![FakeProbe::TimedOut, FakeProbe::Usable]);
    refused("silent just before it recovers", "didn't answer in time").await;
    sup.restart_session(id, true, None, None)
        .await
        .expect("the next try after the recovery restarts");
    let restarted = sup.sessions.lock().await[id].direct.clone();
    if let Some(restarted) = &restarted {
        until_idle(restarted).await;
    }
    let after = Untouched::read(sup, id, tab).await;
    assert_eq!(after.generation, before.generation + 1);
    assert_ne!(after.agent_host, before.agent_host, "in a new host");
    assert_ne!(after.agent, before.agent, "a new agent runs");
    assert_eq!(after.tab_host, before.tab_host, "the tab was left alone");
    let row = sup.store.session(id).await.unwrap().unwrap();
    assert!(row.launch_scoped, "the new launch runs in a scope");
}

/// A Restart that could not start its agent in a scope is refused while the
/// old agent still runs, and works on the next try once the manager does.
///
/// Why: Restart used to stop the agent first and only then find out that
/// nothing could be started, or start the new one outside any scope. The
/// session here was started without a scope, as an earlier Farhelm did on a
/// host with no usable manager, and its Restart is what moves it into one.
///
/// Specified: [`refused_until_the_manager_recovers`], for an agent in a
/// terminal with a shell tab, under a supervisor that found both running.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_terminal_agents_restart_is_refused_before_the_stop_without_a_user_manager() {
    let state = StateDir::new();
    let launcher = long_lived_launcher(&state);
    let (id, tab) = {
        let earlier = Supervisor::new_with_seams(
            state.path(),
            launcher.clone(),
            SupervisorTimeouts::default(),
            scopeless_seams(),
        )
        .await
        .expect("the supervisor that starts the session");
        let id = create_resumable_session(&earlier, "/tmp", "sleep 300")
            .await
            .id;
        let tab = earlier.open_tab(&id).await.expect("open a tab").id;
        (id, tab)
    };
    let ops = Arc::new(ScopeOps::default());
    let sink = Arc::clone(&ops);
    let sup = Supervisor::new_with_seams(
        state.path(),
        launcher,
        SupervisorTimeouts::default(),
        SupervisorSeams {
            scopes: Arc::new(ScopeManager::fake_vanishing_after_signal(
                "SIGTERM",
                Arc::new(move |op| sink.lock().unwrap().push(op.clone())),
            )),
            ..host_seams()
        },
    )
    .await
    .expect("the supervisor that restarts it");
    let row = sup.store.session(&id).await.unwrap().unwrap();
    assert!(!row.launch_scoped, "premise: started without a scope");

    refused_until_the_manager_recovers(&sup, &ops, &id, &tab).await;
}

/// The same for a directly integrated agent, whose Restart is separate code.
///
/// Specified: [`refused_until_the_manager_recovers`], for a reloaded agent
/// that ran in a scope, with a shell tab.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_direct_agents_restart_is_refused_before_the_stop_without_a_user_manager() {
    let state = StateDir::new();
    let stored = stored_direct_session_shaped(
        &state,
        SH_AGENT,
        launch(None),
        Some("s1"),
        FaultHooks::default(),
        true,
        Some(RestartPrograms::running(&state, SH_AGENT)),
        || {},
    )
    .await;
    let runtime = stored.sup.sessions.lock().await[&stored.id]
        .direct
        .clone()
        .expect("premise: the agent was adopted");
    until_idle(&runtime).await;
    let tab = stored
        .sup
        .open_tab(&stored.id)
        .await
        .expect("open a tab")
        .id;

    refused_until_the_manager_recovers(&stored.sup, &stored.scope_ops, &stored.id, &tab).await;
}

/// A session whose ID cannot name a scope is refused before the stop too,
/// for either kind of agent.
///
/// Why: only a damaged or hand-edited database holds such an ID. The Restart
/// used to go on outside any scope. Checked later, the refusal would come
/// after the agent was gone.
///
/// Specified: with a usable manager, a Restart of session `s1` fails saying
/// that nothing was stopped, as an internal error, because trying again does
/// not help. No launch is opened, and a terminal agent's Restart never gets
/// past its stop. A direct agent's has no hook there. For that one the test
/// above shows where the check sits, since one call makes both refusals.
#[farhelm_testtrace::test]
async fn a_restart_of_a_session_whose_id_cannot_name_a_scope_is_refused() {
    let direct = direct_row("s1", 1);
    let terminal = crate::store::StoredSession {
        launch: farhelm_proto::SessionLaunch::Legacy {
            invocation: "agent".to_string(),
            agent_kind: AgentKind::Goose,
            resume_template: Some(vec![
                "agent".to_string(),
                "--resume".to_string(),
                crate::agent_kind::CONVERSATION_PLACEHOLDER.to_string(),
            ]),
        },
        terminal_kind: crate::store::TerminalKind::Host,
        ..direct.clone()
    };
    for (case, row) in [("direct", direct), ("terminal", terminal)] {
        let state = StateDir::new();
        let row = crate::store::StoredSession {
            captured_conversation: Some(TEST_CONVERSATION.to_string()),
            launch_scoped: false,
            ..row
        };
        plant_row(&state, row, None).await;
        let stopped = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let seen = Arc::clone(&stopped);
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            SupervisorSeams {
                scopes: Arc::new(ScopeManager::fake(true, Arc::new(|_| {}))),
                faults: FaultHooks {
                    restart_stopped: Some(Arc::new(move || {
                        seen.store(true, std::sync::atomic::Ordering::SeqCst);
                    })),
                    ..FaultHooks::default()
                },
                ..SupervisorSeams::default()
            },
        )
        .await
        .expect("the supervisor that restarts it");
        let error = sup
            .restart_session("s1", true, None, None)
            .await
            .expect_err(case);
        assert_eq!(error_kind(&error), ErrorKind::Internal, "{case}: {error:#}");
        assert_eq!(
            format!("{error:#}"),
            "This session's ID is damaged, so the session was not restarted, and nothing was \
             stopped.",
            "{case}"
        );
        assert!(
            !stopped.load(std::sync::atomic::Ordering::SeqCst),
            "{case}: refused only after the stop"
        );
        let row = sup.store.session("s1").await.unwrap().unwrap();
        assert_eq!(row.generation, 1, "{case}: no launch was opened");
    }
}

/// On a platform without scopes, Restart asks for no manager and starts the
/// new agent without a scope.
///
/// Why: this is macOS, where requiring systemd would end every Restart. The
/// test stands in for a Mac, which runs in the same mode.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_restart_on_a_platform_without_scopes_needs_no_user_manager() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_seams(
        state.path(),
        long_lived_launcher(&state),
        SupervisorTimeouts::default(),
        scopeless_seams(),
    )
    .await
    .expect("supervisor");
    let id = create_resumable_session(&sup, "/tmp", "sleep 300").await.id;
    sup.restart_session(&id, true, None, None)
        .await
        .expect("restart");
    let row = sup.store.session(&id).await.unwrap().unwrap();
    assert_eq!((row.generation, row.launch_scoped), (1, false));
}

// ---- Creates and terminal tabs --------------------------------------------------

/// A supervisor on `state` whose sessions run in real hosts and whose user
/// manager is `scopes`.
pub(crate) async fn supervisor_on(state: &StateDir, scopes: ScopeManager) -> Arc<Supervisor> {
    Supervisor::new_with_seams(
        state.path(),
        long_lived_launcher(state),
        SupervisorTimeouts::default(),
        SupervisorSeams {
            scopes: Arc::new(scopes),
            ..host_seams()
        },
    )
    .await
    .expect("supervisor")
}

/// The refusal of a create or a tab open whose manager has `problem`.
fn nothing_started(problem: &str) -> String {
    format!(
        "This host's systemd user manager {problem}, so nothing was started. Farhelm needs it to \
         run sessions on Linux. Check it on the host with `systemctl --user status`, then try \
         again."
    )
}

/// Create a session running `launch` in `/tmp` under `claim`, replacing
/// `source` when there is one.
async fn create(
    sup: &Arc<Supervisor>,
    launch: SessionLaunch,
    claim: Option<IntentClaim>,
    source: Option<farhelm_proto::BulkReplace>,
) -> anyhow::Result<SessionInfo> {
    let guards = sup
        .admit_create(claim.as_ref().map(|claim| claim.intent_key.as_str()))
        .await?;
    let inputs = CreateInputs {
        extra_instructions: None,
        setup_persistent_hooks: false,
        synthetic_prompt: false,
        prompt: None,
        named_start: None,
        cwd: "/tmp",
        github_checkout: None,
        launch,
        title: None,
        cols: 80,
        rows: 24,
    };
    sup.create_session_admitted(
        inputs,
        claim,
        guards,
        source.map(super::super::ReplaceSource::Bulk),
    )
    .await
}

/// A create that could not run in a scope is refused with nothing left
/// behind, and the same request works once the manager does.
///
/// Why: on Linux a session outside a scope is no longer an option (R-CEY1Z).
/// The create used to run without one. A refusal that left a row, a checkout,
/// a running host or a spent key would make the user clean up after a broken
/// host machine.
///
/// Specified, for a missing and for a silent manager: a command, a terminal
/// agent, a directly integrated agent and a fresh checkout are each refused
/// as `Unavailable`, in words that name the manager. There is no session,
/// row, reservation, checkout or terminal host afterwards. With the manager back, the same
/// key and request create the session, in a scope.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_create_is_refused_with_nothing_left_without_a_user_manager() {
    let state = StateDir::new();
    let root = state.path().join("checkouts");
    std::fs::create_dir_all(&root).unwrap();
    let checkout = checkout_fixture(&root);
    let checkout_claim = IntentClaim {
        intent_key: "checkout".to_string(),
        fingerprint: checkout_fingerprint(&checkout),
        dedup_scope: DedupScope::SessionLifetime,
    };
    let sup = supervisor_on(&state, ScopeManager::fake(true, Arc::new(|_| {}))).await;
    let launches = [
        ("command", SessionLaunch::plain_command("agent")),
        (
            "terminal agent",
            declared_command("agent {farhelm_args}", LaunchHarness::Claude, None),
        ),
        ("direct agent", direct_row("s1", 0).launch),
    ];
    for (probe, problem) in [
        (FakeProbe::Absent, "isn't working"),
        (FakeProbe::TimedOut, "didn't answer in time"),
    ] {
        sup.seams.scopes.start_over(vec![probe; 4]);
        let mut refusals = Vec::new();
        for (case, launch) in &launches {
            let result = create(&sup, launch.clone(), Some(create_claim(case)), None).await;
            refusals.push((*case, result));
        }
        let result = fresh_create(&sup, &checkout, Some(checkout_claim.clone())).await;
        refusals.push(("checkout", result));
        for (case, result) in refusals {
            let error = result.expect_err(case);
            assert_eq!(error_kind(&error), ErrorKind::Unavailable, "{case}");
            assert_eq!(format!("{error:#}"), nothing_started(problem), "{case}");
            assert!(
                sup.store.reservation(case).await.unwrap().is_none(),
                "{case}: the key is not spent"
            );
        }
        assert!(sup.sessions.lock().await.is_empty());
        assert!(sup.store.load_all().await.unwrap().is_empty());
        assert_eq!(checkout_directories(&root), 0);
        // The directory itself appears only with the first host.
        let hosts = std::fs::read_dir(crate::hosts::hosts_dir(state.path()))
            .map_or(0, |entries| entries.count());
        assert_eq!(hosts, 0, "no host was started");
    }

    sup.seams.scopes.start_over(vec![FakeProbe::Usable]);
    let command = create(
        &sup,
        SessionLaunch::plain_command("agent"),
        Some(create_claim("command")),
        None,
    )
    .await
    .expect("the same command works now");
    let checked_out = fresh_create(&sup, &checkout, Some(checkout_claim))
        .await
        .expect("and so does the checkout");
    assert_eq!(checkout_directories(&root), 1);
    for id in [command.id, checked_out.id] {
        let row = sup.store.session(&id).await.unwrap().unwrap();
        assert!(row.launch_scoped, "a new session runs in a scope");
    }
}

/// Without a usable manager, a repeated create still answers with the session
/// it made, a sealed supervisor still says that it is sealed, and a Replace
/// leaves its original alone.
///
/// Why: the check sits among others, and its place decides these three. A
/// client whose reply was lost must learn what ran (R-KY294). `Sealed` is what
/// tells the helm that the environment is going away. A Replace creates first
/// (R-5ET5A), so its refusal must cost the user nothing.
///
/// Specified: with one session created under a key while the manager worked
/// and no manager since, the same key answers with that session, a Replace of
/// it is refused with the session still running, and after the seal a new
/// create is refused as `Sealed`.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn the_manager_check_of_a_create_yields_to_a_replay_and_to_the_seal() {
    let state = StateDir::new();
    let sup = supervisor_on(&state, ScopeManager::fake(true, Arc::new(|_| {}))).await;
    let command = || SessionLaunch::plain_command("agent");
    let claim = create_claim("replayed");
    let original = create(&sup, command(), Some(claim.clone()), None)
        .await
        .expect("a create while the manager works");
    sup.seams.scopes.start_over(Vec::new());

    let replayed = create(&sup, command(), Some(claim), None)
        .await
        .expect("a replay starts nothing, so it needs no manager");
    assert_eq!(replayed.id, original.id);

    let source = farhelm_proto::BulkReplace {
        session_id: original.id.clone(),
        guard: farhelm_proto::DeleteGuard::for_session(&original),
    };
    let refused = create(&sup, command(), None, Some(source))
        .await
        .expect_err("a Replace needs a new session");
    assert_eq!(error_kind(&refused), ErrorKind::Unavailable, "{refused:#}");
    let kept = sup.sessions.lock().await[&original.id].clone();
    let agent = kept.terminal.as_ref().expect("its terminal");
    agent
        .probe()
        .expect("read the original's terminal")
        .live_pid()
        .expect("the original still runs");
    assert_eq!(sup.sessions.lock().await.len(), 1);

    sup.sealed.store(true, std::sync::atomic::Ordering::SeqCst);
    let sealed = create(&sup, command(), None, None)
        .await
        .expect_err("a sealed supervisor starts nothing");
    assert_eq!(error_kind(&sealed), ErrorKind::Sealed, "{sealed:#}");
}

/// A tab that could not run in a scope is refused before anything starts, and
/// opens on the next try once the manager works.
///
/// Why: a tab used to open without a scope. One whose scope cannot be made
/// after the check dies too late to be reported and closes without a word, so
/// a manager that has died since it was found usable has to be noticed first
/// (R-CEY1Z, R-X6VMT).
///
/// Specified, for a manager that is missing, silent, dead since its probe or
/// silent since its probe: the open is refused as `Unavailable`, naming the
/// problem; the session has no tab, no other host was started, and the agent
/// runs on. With the manager back the next open works.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_tab_is_refused_with_nothing_started_without_a_user_manager() {
    let state = StateDir::new();
    let sup = supervisor_on(&state, ScopeManager::fake(true, Arc::new(|_| {}))).await;
    let id = create(&sup, SessionLaunch::plain_command("agent"), None, None)
        .await
        .expect("a session")
        .id;
    let hosts = || {
        std::fs::read_dir(crate::hosts::hosts_dir(state.path()))
            .expect("the hosts' sockets")
            .count()
    };
    let before = hosts();
    let scopes = &sup.seams.scopes;
    for (probe, questions, problem) in [
        (FakeProbe::Absent, None, "isn't working"),
        (FakeProbe::TimedOut, None, "didn't answer in time"),
        (
            FakeProbe::Usable,
            Some(NoManager::Unusable),
            "isn't working",
        ),
        (
            FakeProbe::Usable,
            Some(NoManager::TimedOut),
            "didn't answer in time",
        ),
    ] {
        scopes.start_over(vec![probe]);
        scopes.fail_questions(questions);
        let refused = sup.open_tab(&id).await.expect_err("no tab without a scope");
        assert_eq!(refused.kind, ErrorKind::Unavailable);
        assert_eq!(refused.to_string(), nothing_started(problem));
        let entry = sup.sessions.lock().await[&id].clone();
        assert!(entry.session.host_tabs.lock().unwrap().is_empty());
        assert_eq!(hosts(), before, "no host was started");
        let agent = entry.terminal.as_ref().expect("its terminal");
        agent.probe().unwrap().live_pid().expect("the agent runs");
    }

    scopes.fail_questions(None);
    scopes.start_over(vec![FakeProbe::Usable]);
    sup.open_tab(&id).await.expect("the next try opens a tab");
    assert_eq!(hosts(), before + 1);
}

/// A create or a tab open for a session whose ID cannot name a scope is
/// refused, as an internal error, since trying again does not help.
///
/// Why: only a damaged or hand-edited database holds such an ID. Both used to
/// go on outside any scope, where a detached process outlives Delete.
///
/// Specified, with a usable manager and session `s1`: the retry of a create
/// that never launched it, and opening a tab once it has a running agent
/// (borrowed from a healthy session), both say what is wrong and that
/// nothing was started.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_session_whose_id_cannot_name_a_scope_starts_nothing() {
    const DAMAGED: &str = "This session's ID is damaged, so nothing was started.";
    let state = StateDir::new();
    let launch = SessionLaunch::plain_command("agent");
    let claim = IntentClaim {
        fingerprint: launch_fingerprint("/tmp", &launch, None),
        ..create_claim("damaged")
    };
    let row = crate::store::StoredSession {
        launch: launch.clone(),
        terminal_address: String::new(),
        outcome: LastOutcome::Launching,
        ..host_row("s1", Path::new("/unused"))
    };
    plant_row(&state, row, Some(claim.clone())).await;
    let sup = supervisor_on(&state, ScopeManager::fake(true, Arc::new(|_| {}))).await;

    let refused = create(&sup, launch.clone(), Some(claim), None)
        .await
        .expect_err("no launch");
    assert_eq!(error_kind(&refused), ErrorKind::Internal);
    assert_eq!(format!("{refused:#}"), DAMAGED);
    assert!(
        sup.agent_host_for_test("s1").await.is_none(),
        "no terminal was started"
    );

    let healthy = create(&sup, launch, None, None).await.expect("a session");
    {
        let mut sessions = sup.sessions.lock().await;
        let entry = &sessions[&healthy.id];
        let borrowed = SessionEntry {
            info: SessionInfo {
                id: "s1".to_owned(),
                ..entry.info.clone()
            },
            terminal: entry.terminal.clone(),
            direct: None,
            run: entry.run.clone(),
            session: entry.session.clone(),
            snapshot: entry.snapshot.clone(),
            canonical_cwd: entry.canonical_cwd.clone(),
            generation: entry.generation,
            agent_instance: entry.agent_instance.clone(),
            scope: None,
        };
        sessions.insert("s1".to_owned(), Arc::new(borrowed));
    }
    let tab = sup.open_tab("s1").await.expect_err("no tab");
    assert_eq!(
        (tab.kind, tab.to_string()),
        (ErrorKind::Internal, DAMAGED.into())
    );
}

/// A create and a tab open that overlap ask the user manager once.
///
/// Why: a check can take 15 seconds and starts a real transient unit. Each
/// action checks for itself after a "no", so without sharing, several tabs
/// opened on a silent host would each add a check of their own.
///
/// Specified: while a tab open's check is held, a create starts; the check
/// then finds the manager usable, both succeed, and there was one check. A
/// create too slow to arrive during the check finds its answer cached, which
/// makes the test prove less, not fail.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_create_and_a_tab_open_that_overlap_share_one_check() {
    let state = StateDir::new();
    let ops = Arc::new(ScopeOps::default());
    let sink = Arc::clone(&ops);
    let gate = Arc::new(tokio::sync::Semaphore::new(1));
    let sup = supervisor_on(
        &state,
        ScopeManager::fake_with_probe_gate(
            vec![true],
            Arc::clone(&gate),
            Arc::new(move |op| sink.lock().unwrap().push(op.clone())),
        ),
    )
    .await;
    let command = || SessionLaunch::plain_command("agent");
    let id = create(&sup, command(), None, None)
        .await
        .expect("a session to open a tab in")
        .id;
    let probes = || {
        let ops = ops.lock().unwrap();
        ops.iter().filter(|op| **op == ScopeOp::Probe).count()
    };
    let before = probes();
    sup.seams.scopes.start_over(vec![FakeProbe::Usable]);

    let release = async {
        super::host_terminals::poll_until("a check to start", || probes() > before).await;
        // sleep-ok: nothing announces a caller that waits for another's check; see the test's docs.
        tokio::time::sleep(Duration::from_millis(200)).await;
        gate.add_permits(1);
    };
    let (tab, created, ()) = tokio::join!(
        sup.open_tab(&id),
        create(&sup, command(), None, None),
        release
    );
    tab.expect("the tab opens");
    created.expect("the session starts");
    assert_eq!(probes(), before + 1);
}

/// A retried create whose first attempt cannot be checked is neither replayed
/// nor started again, and is settled by what turns up.
///
/// Why: the first attempt may have left a process that only its scope shows.
/// The retry used to take a manager that could not be asked for "no scope",
/// and could start a second agent beside the first (R-FHJE0). Nor may it say
/// that nothing was started, which is what it does not know.
///
/// Specified, for a terminal agent and a directly integrated one, each with a
/// launching row, a pending reservation and no trace of its launch: while the
/// manager is missing, silent or dead since its probe, the retry fails,
/// saying which, that the earlier attempt could not be checked, and to send
/// the same request again, and the reservation stays pending. Then either the
/// launch's sentinel turns up, with the manager still missing, or the manager
/// answers that the scope exists, right after a time-out. The next retry
/// answers with the session and settles the reservation.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_retried_create_stays_open_while_its_scope_cannot_be_asked_about() {
    use crate::store::{ReservationOutcome, StoredSession};

    for (kind, by_sentinel) in [
        ("terminal", true),
        ("terminal", false),
        ("direct", true),
        ("direct", false),
    ] {
        let case = format!("{kind}, settled by its sentinel: {by_sentinel}");
        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let claim = create_claim("unchecked");
        let row = match kind {
            "direct" => direct_row(&id, 0),
            _ => StoredSession {
                terminal_address: String::new(),
                outcome: LastOutcome::Launching,
                ..host_row(&id, Path::new("/unused"))
            },
        };
        plant_row(&state, row, Some(claim.clone())).await;
        let sup =
            restarted_supervisor_with(&state, ScopeManager::fake(false, Arc::new(|_| {}))).await;
        let scopes = &sup.seams.scopes;
        for (probe, questions, problem) in [
            (FakeProbe::Absent, None, "isn't working"),
            (
                FakeProbe::Usable,
                Some(NoManager::Unusable),
                "isn't working",
            ),
            (FakeProbe::TimedOut, None, "didn't answer in time"),
        ] {
            scopes.start_over(vec![probe]);
            scopes.fail_questions(questions);
            let unresolved = retry_create(&sup, &claim).await.expect_err(&case);
            assert_eq!(
                format!("{unresolved:#}"),
                format!(
                    "This host's systemd user manager {problem}, so Farhelm can't tell whether \
                     the earlier attempt started. Once `systemctl --user status` works on the \
                     host, send the same request again."
                ),
                "{case}"
            );
            assert_ne!(error_kind(&unresolved), ErrorKind::Unavailable, "{case}");
            assert_eq!(
                reservation_outcome(&sup, &claim).await,
                ReservationOutcome::Pending,
                "{case}"
            );
        }

        scopes.fail_questions(None);
        if by_sentinel {
            scopes.start_over(Vec::new());
            let sentinel = LaunchArtifacts::for_launch(state.path(), &id, 0)
                .status()
                .to_path_buf();
            std::fs::create_dir_all(sentinel.parent().unwrap()).unwrap();
            std::fs::write(sentinel, "the launch failed").unwrap();
        } else {
            scopes.start_over(vec![FakeProbe::TimedOut, FakeProbe::Usable]);
            retry_create(&sup, &claim).await.expect_err(&case);
        }
        let replayed = retry_create(&sup, &claim).await.expect(&case);
        assert_eq!(replayed.id, id, "{case}");
        assert_eq!(
            reservation_outcome(&sup, &claim).await,
            ReservationOutcome::Created,
            "{case}"
        );
    }
}

/// On a platform without scopes, a session and a tab start without one and
/// nothing is asked of a user manager.
///
/// Why: this is macOS, where requiring systemd would end every launch. The
/// test stands in for a Mac, which runs in the same mode.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_platform_without_scopes_starts_sessions_and_tabs_unscoped() {
    let state = StateDir::new();
    let sup = supervisor_on(&state, ScopeManager::disabled()).await;
    let id = create(&sup, SessionLaunch::plain_command("agent"), None, None)
        .await
        .expect("a session")
        .id;
    sup.open_tab(&id).await.expect("a tab");
    let row = sup.store.session(&id).await.unwrap().unwrap();
    assert!(!row.launch_scoped);
    let entry = sup.sessions.lock().await[&id].clone();
    let tabs = entry.session.host_tabs.lock().unwrap();
    assert!(!tabs[0].scoped);
}

// ---- Scope evidence for a tab left unavailable at startup -------------------

/// Both the marked sleeper and the monitor must be reaped even when
/// the assertion that Close did its share of the cleanup fails.
pub(crate) struct TabChild(pub(crate) std::process::Child);

impl Drop for TabChild {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A process outside the tab's tree, reachable only by the pair of
/// environment markers. The fake manager merely logs scope signals.
fn marked_sleeper(tab: &super::host_terminals::ClosingTab) -> TabChild {
    let mut child = TabChild(crate::procs::sleeper::spawn(&[
        (crate::launch::SESSION_ID_ENV_VAR, &tab.id),
        (crate::launch::TAB_ID_ENV_VAR, &tab.tab_id),
    ]));
    assert!(child.0.try_wait().unwrap().is_none());
    child
}

/// The arguments Podman discovery reads from a main conmon. The shell
/// waits on its open stdin, so its argv stays put until the test ends.
/// No real Podman, scope, or container is involved.
pub(crate) fn tab_monitor() -> TabChild {
    use std::os::unix::process::CommandExt;
    let id = "a".repeat(64);
    let mut child = TabChild(
        std::process::Command::new("/bin/sh")
            .arg0("conmon")
            .args([
                "-s",
                "--",
                "--cid",
                &id,
                "--name",
                "tab-container",
                "--exit-command-arg",
                "container",
                "--exit-command-arg",
                "cleanup",
                "--exit-command-arg",
                &id,
            ])
            .env_clear()
            .stdin(std::process::Stdio::piped())
            .spawn()
            .unwrap(),
    );
    assert!(child.0.try_wait().unwrap().is_none());
    child
}

/// With an unreadable tag the unit might hold jobs even if the
/// supervisor last saw no manager. A timeout must delay the next probe,
/// while a definite negative permits immediate recovery. Verify the
/// derived unit's collection, the independent portable sweep and the
/// session's Podman warning (R-EJ80N, R-V4D35, R-1E79V).
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn closing_a_placeholder_with_an_unread_tag_requires_both_sweeps() {
    use super::host_terminals::ClosingTab;

    let ops = Arc::new(ScopeOps::default());
    let sink = Arc::clone(&ops);
    let monitor = tab_monitor();
    // A missing executable fails both stop and the follow-up check for
    // absence. /bin/false would actually confirm absence (exit code 1).
    let scopes = ScopeManager::fake_vanishing_after_signal(
        "SIGTERM",
        Arc::new(move |op| {
            sink.lock().unwrap().push(op.clone());
        }),
    )
    .with_monitor(monitor.0.id(), dummy_exe());
    let f = ClosingTab::new(scopes, FaultHooks::default()).await;
    let (host, shell) = f.start(None).await;
    let mut job = marked_sleeper(&f);
    let manager = &f.sup.seams.scopes;
    manager.start_over(vec![FakeProbe::TimedOut, FakeProbe::Usable]);
    ops.lock().unwrap().clear();
    for _ in 0..2 {
        let refused = f.close().await.unwrap_err();
        assert_eq!(refused.kind, ErrorKind::Conflict);
        assert!(
            refused.message.contains("didn't answer in time")
                && refused
                    .message
                    .contains("Try closing the tab again in a minute")
                && !refused.message.contains("keep trying"),
            "{refused:?}"
        );
        f.assert_unmarked();
        assert_eq!(*ops.lock().unwrap(), [ScopeOp::Probe]);
    }
    manager.start_over(vec![FakeProbe::Absent, FakeProbe::Usable]);
    let refused = f.close().await.unwrap_err();
    assert_eq!(refused.kind, ErrorKind::Conflict);
    assert!(
        refused.message.contains("isn't working")
            && refused.message.contains("systemctl --user status")
            && refused.message.contains("try closing the tab again"),
        "{refused:?}"
    );
    f.assert_unmarked();
    assert!(!any_kill(&ops));
    assert_eq!(host.is_running(), Ok(true));
    assert_eq!(shell.is_running(), Ok(true));
    assert!(job.0.try_wait().unwrap().is_none());

    // Once the positive probe is cached, a dead manager must still
    // prevent the portable sweep from touching the marked job.
    ops.lock().unwrap().clear();
    assert_eq!(manager.reprobe().await, Ok(()));
    for why in [NoManager::Unusable, NoManager::TimedOut] {
        manager.fail_questions(Some(why));
        let refused = f.close().await.unwrap_err();
        assert_eq!(refused.kind, ErrorKind::Conflict);
        // The cached positive probe still holds. A failed unit query
        // cannot delay the next attempt or disclose the private tab ID.
        assert!(
            refused.message.contains("closing the tab again")
                && !refused.message.contains("in a minute")
                && !refused.message.contains(&f.tab_id),
            "{refused:?}"
        );
        f.assert_unmarked();
        assert!(!any_kill(&ops));
        assert!(job.0.try_wait().unwrap().is_none());
        assert_eq!(host.is_running(), Ok(true));
        assert_eq!(shell.is_running(), Ok(true));
    }
    manager.fail_questions(None);
    f.close().await.unwrap();
    let unit = crate::scope::tab_unit_name(&f.id, &f.tab_id).unwrap();
    {
        let ops = ops.lock().unwrap();
        assert_eq!(ops.first(), Some(&ScopeOp::Probe));
        let killed = ops
            .iter()
            .position(|op| matches!(op, ScopeOp::Kill { unit: name, .. } if *name == unit))
            .expect("signal the derived unit");
        assert!(
            ops[killed + 1..].contains(&ScopeOp::Exists(unit)),
            "{ops:?}"
        );
    }
    assert!(
        job.0.try_wait().unwrap().is_some(),
        "the portable sweep must run too"
    );
    assert_eq!(host.is_running(), Ok(false));
    assert!(!f.record.exists());
    {
        let warnings = f.entry.session.notifications.lock().unwrap();
        assert!(
            warnings
                .iter()
                .any(|warning| warning.notification.text.contains("tab-container")),
            "missing warning for the unconfirmed Podman stop"
        );
    }

    // A manager that cannot exist on this platform is different from
    // one that failed to answer. Only the portable sweep applies.
    let f = ClosingTab::new(ScopeManager::disabled(), FaultHooks::default()).await;
    let (host, _) = f.start(None).await;
    let mut job = marked_sleeper(&f);
    f.close().await.unwrap();
    assert_eq!(host.is_running(), Ok(false));
    assert!(job.0.try_wait().unwrap().is_some());
    assert!(!f.record.exists());
}

/// A missing listener confirms the host ended before the first sweep.
/// Even a failure *checking* whether a scope exists must hide the tab,
/// tell the helm and leave the reap a retry. Put a new listener at the
/// socket to catch any retry that settles or shuts it down again.
#[farhelm_testtrace::test]
async fn closing_a_gone_placeholder_hides_it_and_retries_only_the_sweep() {
    use super::host_terminals::ClosingTab;
    use crate::hosts::terminal::test_host::start_test_host_at;
    use crate::service::hints::test_support::HintProbe;
    use std::sync::atomic::{AtomicBool, Ordering};
    use tokio::time::Instant;
    for timeout in [false, true] {
        let fail = AtomicBool::new(!timeout);
        let scopes = ScopeManager::fake_vanishing(0, Arc::new(|_| {}));
        let f = ClosingTab::new(
            scopes,
            FaultHooks {
                tab_close_sweep_fault: Some(Arc::new(move |stage| {
                    assert_eq!(stage, TabCloseSweep::AfterEnd);
                    if fail.swap(false, Ordering::SeqCst) {
                        Err("final sweep failed".into())
                    } else {
                        Ok(())
                    }
                })),
                ..Default::default()
            },
        )
        .await;
        let manager = &f.sup.seams.scopes;
        if timeout {
            manager.start_over(vec![FakeProbe::TimedOut]);
        }
        assert!(!f.socket.exists());
        let mut hint = HintProbe::attach(&f.sup).await;
        let before = Instant::now();
        let failed = f.close().await.unwrap_err();
        let why = if timeout {
            "didn't answer in time"
        } else {
            "couldn't confirm that all the shell's processes ended"
        };
        assert!(
            failed.message.contains(why) && failed.message.contains("Farhelm will keep trying"),
            "{failed:?}"
        );
        f.assert_retry(before, 1, true);
        hint.expect_hint("hiding a tab whose host is gone").await;
        let peer = start_test_host_at(&f.socket, f.tag(false).encode().unwrap(), false);
        let rival = HostProcess::current(peer.child_pid()).unwrap();
        let mut job = marked_sleeper(&f);
        manager.start_over(vec![FakeProbe::Usable]);
        f.reap().await.unwrap();
        assert!(job.0.try_wait().unwrap().is_some());
        assert_eq!(peer.connections(), 0);
        assert_eq!(rival.is_running(), Ok(true));
        assert!(f.entry.session.host_tabs.lock().unwrap().is_empty());
        assert!(!f.record.exists());
        peer.close().await;
    }
}

/// Once Close reads a scope from the tag, the retry must still demand
/// that scope even after the host has ended. A replacement at the old
/// socket must never get a second settle (R-P4JPM).
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn closing_a_placeholder_remembers_its_scope_on_retry() {
    use super::host_terminals::ClosingTab;
    use crate::hosts::terminal::test_host::start_test_host_at;
    use std::sync::atomic::{AtomicBool, Ordering};
    use tokio::time::Instant;

    let fail = AtomicBool::new(true);
    let f = ClosingTab::new(
        ScopeManager::fake_vanishing(0, Arc::new(|_| {})),
        FaultHooks {
            tab_close_sweep_fault: Some(Arc::new(move |stage| {
                if stage == TabCloseSweep::AfterEnd && fail.swap(false, Ordering::SeqCst) {
                    return Err("after the end".into());
                }
                Ok(())
            })),
            ..Default::default()
        },
    )
    .await;
    let (host, _) = f.start(Some(true)).await;
    assert_eq!((f.tab().created_ns, f.tab().scoped), (u64::MAX, false));
    let before = Instant::now();
    let failed = f.close().await.unwrap_err();
    assert!(
        failed
            .message
            .contains("couldn't confirm that all the shell's processes ended"),
        "{failed:?}"
    );
    assert_eq!(host.is_running(), Ok(false));
    f.assert_retry(before, 1, true);
    assert_eq!((f.tab().created_ns, f.tab().scoped), (42, true));

    let peer = start_test_host_at(&f.socket, f.tag(false).encode().unwrap(), false);
    let rival = HostProcess::current(peer.child_pid()).unwrap();
    let manager = &f.sup.seams.scopes;
    manager.start_over(vec![FakeProbe::Absent, FakeProbe::Usable]);
    let before = Instant::now();
    let refused = f.reap().await.unwrap_err();
    assert!(
        refused
            .message
            .contains("couldn't confirm that all the shell's processes ended")
            && refused.message.contains("Farhelm will keep trying")
            && !refused.message.contains(&f.tab_id),
        "{refused:?}"
    );
    f.assert_retry(before, 2, true);
    f.reap().await.unwrap();
    assert_eq!(peer.connections(), 0);
    assert_eq!(rival.is_running(), Ok(true));
    assert!(!f.record.exists());
    peer.close().await;
}

/// On a platform that named no peer, a failed reconnect leaves a
/// placeholder with an earlier child pin. The unmarked child outlives
/// the socket. Even a retry must reach it, and the known unscoped tag
/// must keep an unavailable manager from blocking cleanup (R-KQHJK).
#[farhelm_testtrace::test]
async fn closing_a_placeholder_uses_the_child_and_scope_it_kept() {
    use super::host_terminals::ClosingTab;
    use crate::hosts::terminal::test_host::{adopt_test_host_at, placeholder_without_peer};
    use std::sync::atomic::{AtomicBool, Ordering};
    use tokio::time::Instant;

    let fail = AtomicBool::new(true);
    let f = ClosingTab::new(
        ScopeManager::fake(false, Arc::new(|_| {})),
        FaultHooks {
            tab_close_sweep_fault: Some(Arc::new(move |stage| {
                assert_eq!(stage, TabCloseSweep::AfterEnd);
                if fail.swap(false, Ordering::SeqCst) {
                    Err("sweep failed".into())
                } else {
                    Ok(())
                }
            })),
            ..Default::default()
        },
    )
    .await;
    let (old, peer) = adopt_test_host_at(&f.socket, f.tag(false).encode().unwrap(), None).await;
    let child = HostProcess::current(peer.child_pid()).unwrap();
    old.abort();
    let kept = placeholder_without_peer(&old);
    assert!(kept.is_startup_placeholder());
    assert_eq!(
        kept.leftover_child_root().unwrap(),
        Some((child.pid, child.start))
    );
    {
        let mut tabs = f.entry.session.host_tabs.lock().unwrap();
        tabs[0].created_ns = 42;
        tabs[0].host = kept;
    }
    std::fs::remove_file(&f.socket).unwrap();
    let before = Instant::now();
    let failed = f.close().await.unwrap_err();
    assert!(
        failed
            .message
            .contains("couldn't confirm that all the shell's processes ended")
            && failed.message.contains("Farhelm will keep trying"),
        "{failed:?}"
    );
    f.assert_retry(before, 1, true);
    assert_eq!(child.is_running(), Ok(true));
    f.reap().await.unwrap();
    assert_eq!(child.is_running(), Ok(false));
    assert!(!f.record.exists());
    drop(peer);
}
