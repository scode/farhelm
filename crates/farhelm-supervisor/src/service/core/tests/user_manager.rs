//! What a session needs from the host's systemd user manager, checked with
//! fake managers against real terminal and agent hosts.
//!
//! Fakes because the real manager is the whole machine's: no test may stop
//! it, or make it slow, to see what Farhelm does then. The end-to-end suite
//! covers the same actions on a real manager that works.

use super::direct_agents::{
    RestartPrograms, any_kill, direct_row, plant_row, stored_direct_session_shaped,
};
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
