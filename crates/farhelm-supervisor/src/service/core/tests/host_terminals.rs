//! The supervisor's lifecycle verbs with a host terminal behind a session,
//! usually against a stand-in host in this test process
//! (`hosts::terminal::test_host`): status and exit recording, the
//! never-started excerpt, an unreadable host, the ticker's wake on a host
//! exit, the hook anchor, the hold wait, prompt delivery, Stop of a child
//! whose host has not yet reported its exit, and grid viewers attached over
//! the supervisor's own connection handling (takeover, pause and stall, and
//! which attachment a pause, a detach, typed input or a resize may act on once a
//! takeover replaced it). Re-adoption tests keep retry timing separate from the action: they
//! assert the real due time, then force only the test-owned schedule due,
//! so the reconnect window needs no minute-long test sleep.
//!
//! The stand-in's child is a `sleep` the stand-in owns, so a verb that
//! kills from the terminal's root reaches only that. The full lifecycle
//! against real hosts, started from the real `farhelm` binary, is in the
//! e2e suite (`crates/farhelm/tests/e2e/host_terminals.rs`). A unit test
//! that needs to confirm a real host's exit starts a separate process
//! from the test binary, since a host forks.

use super::*;
use crate::hosts::terminal::test_host::{
    TestHost, TestHostSpec, adopt_test_host, adopt_test_host_at, adopt_test_host_recovering,
    adopt_test_host_with, start_test_host, start_test_host_at, test_host_options,
};
use crate::hosts::{HostTerminal, Liveness};
use crate::procs::{Ancestry, ChainLink, ProcessIdentity};
use crate::service::report_files::Disposition;
use farhelm_proto::io::parse_control;
use farhelm_proto::{DeleteGuard, FrameKind, TerminalSelector, TrackingSkip};
use std::sync::atomic::Ordering;

/// How long any wait in these tests may take before it fails.
const WAIT: Duration = Duration::from_secs(10);

/// A session entry `s1` whose agent terminal is a fresh test host, running.
async fn host_entry() -> (Arc<SessionEntry>, HostTerminal, TestHost) {
    let (host, test_host) = adopt_test_host(None).await;
    let entry = Arc::new(entry_with(Some(host.clone()), LastOutcome::Running));
    (entry, host, test_host)
}

/// Delete counts a session with an agent terminal as listing its tabs
/// completely at every launch generation, so a restarted session whose agent
/// scope is recorded can skip the machine-wide sweep just as a first launch
/// can; a session with no terminal still keeps the sweep.
///
/// Why: until the upgrade floor reached v0.39.0, a later generation kept the
/// sweep, because an earlier release's Restart could have moved the session
/// out of an old tmux terminal whose tabs nothing lists. The maintainer
/// dropped that exception (R-V41AF, R-GVF5A); falling back to it would cost
/// every Delete of a restarted session a scan of every process on the host.
/// Spec: for generations 0, 1 and 3, an entry with a terminal, a recorded
/// agent scope and no tabs starts Delete's selection with the sweep not
/// required; the same entry without a terminal starts it with the sweep
/// required.
#[farhelm_testtrace::test]
async fn a_later_host_generation_keeps_tab_discovery_complete() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let (host, _test_host) = adopt_test_host(None).await;
    let id = uuid::Uuid::new_v4().to_string();
    for generation in [0, 1, 3] {
        let unit = crate::scope::unit_name(&id, generation);
        assert!(unit.is_some(), "premise: the session id names a scope unit");
        let mut entry = entry_with(Some(host.clone()), LastOutcome::Running);
        entry.generation = generation;
        entry.scope = unit;
        assert!(
            sup.session_tabs_including_dead(&entry).is_empty(),
            "fixture has no tabs"
        );
        assert!(
            !sup.delete_scope_selection(&entry, &id).needs_sweep(),
            "generation {generation} with a terminal lists every tab"
        );
        entry.terminal = None;
        assert!(
            sup.delete_scope_selection(&entry, &id).needs_sweep(),
            "generation {generation} without a terminal has no tab inventory"
        );
    }
}

/// Wait until `condition` holds for `host`, re-checking on every change of
/// its status, for at most [`WAIT`]; shared with the other unit tests of
/// host terminals in `service::core::tests`.
pub(crate) async fn wait_for(
    host: &HostTerminal,
    what: &str,
    condition: impl Fn(&HostTerminal) -> bool,
) {
    let mut status = host.subscribe();
    let waited = tokio::time::timeout(WAIT, async {
        while !condition(host) {
            if status.changed().await.is_err() {
                return condition(host);
            }
        }
        true
    })
    .await;
    assert_eq!(
        waited,
        Ok(true),
        "{what} did not happen; status {:?}",
        host.status()
    );
}

/// The row of a session whose agent terminal is the host at `socket`, as
/// the store keeps it: kind `host`, and the socket's name in `terminal_address`.
pub(crate) fn host_row(id: &str, socket: &Path) -> StoredSession {
    let now = now_unix();
    StoredSession {
        persistent_hook_setup: Default::default(),
        setup_persistent_hooks_on_create: false,
        conversation_source: None,
        capture_ownership_version: 0,
        omp_reporter_asset: None,
        omp_launch_program: None,
        launch_hooked: false,
        tracking_skip: None,
        handoff_marker_expected: false,
        launch_boot_ended: false,
        failed_before_host: false,
        id: id.to_string(),
        title: id.to_string(),
        created_at: now,
        last_activity_at: now,
        last_work_started_at: 0,
        creation_seq: 0,
        cwd: "/tmp".to_string(),
        launch: farhelm_proto::SessionLaunch::Legacy {
            invocation: "agent".to_string(),
            agent_kind: AgentKind::Generic,
            resume_template: None,
        },
        terminal_address: socket.file_name().unwrap().to_str().unwrap().to_string(),
        terminal_kind: crate::store::TerminalKind::Host,
        outcome: LastOutcome::Running,
        canonical_cwd: None,
        captured_conversation: None,
        generation: 0,
        agent_instance: None,
        launch_scoped: false,
    }
}

/// A host terminal's status follows its runtime: running until the child's
/// exit record, then exited with the code the host reported.
///
/// Why: the ticker's observer commits what this evidence says, durably and
/// every tick; a host-backed agent read as absent would be recorded as
/// exited within a tick of its launch (the inventory's top risk 1). Spec:
/// while the child runs, the session lists as live and an observation
/// offers the store nothing; once the host reports exit status 7, the
/// session lists as exited with code 7 and the observation offers that
/// exit; neither needs a listing of terminals.
#[farhelm_testtrace::test]
async fn a_host_terminals_status_follows_its_runtime_and_records_the_exit_code() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let (entry, host, test_host) = host_entry().await;

    let (status, _) = session_status(&entry);
    assert!(
        status.is_live(),
        "a running child lists as live: {status:?}"
    );
    let observed = crate::service::status::observe_entry(&sup, &entry)
        .await
        .expect("observe");
    assert_eq!(observed.transition, None, "nothing to record while it runs");

    test_host.output(b"done\r\n");
    test_host.exit(7);
    wait_for(&host, "the exit", |host| {
        matches!(host.liveness(), Liveness::Exited { .. })
    })
    .await;
    assert_eq!(
        session_status(&entry).0,
        SessionStatus::Exited { exit_code: Some(7) }
    );
    let observed = crate::service::status::observe_entry(&sup, &entry)
        .await
        .expect("observe");
    assert_eq!(
        observed.transition,
        Some(Transition::ObservedExit {
            stopped_before_start: false,
            exit_code: Some(7)
        })
    );
    assert_eq!(observed.sentinel, None);
}

/// A host launch that never reached the agent is classified as never
/// started, quoting the final screen from the emulator.
///
/// Why: the never-started classification needs a terminal that exists and
/// is dead, which a host reports from its exit record; and the excerpt is
/// what tells the user why (a startup file that exits the shell). Spec: with the launch's spec still unconsumed and the child
/// having printed a complaint and exited 1, the observation reports the
/// login shell's failure with exit code 1 and the complaint as the last
/// terminal output, and records it as an error.
#[farhelm_testtrace::test]
async fn a_never_started_host_launch_quotes_the_emulators_screen() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let (entry, host, test_host) = host_entry().await;
    let spec = crate::launch::LaunchArtifacts::for_launch(state.path(), "s1", 0)
        .spec()
        .to_path_buf();
    std::fs::create_dir_all(spec.parent().unwrap()).expect("launch dir");
    std::fs::write(&spec, b"{}").expect("an unconsumed launch spec");

    test_host.output(b"bash: .bashrc: line 3: oops\r\n");
    test_host.exit(1);
    wait_for(&host, "the exit", |host| {
        matches!(host.liveness(), Liveness::Exited { .. })
    })
    .await;
    let observed = crate::service::status::observe_entry(&sup, &entry)
        .await
        .expect("observe");
    let detail = observed.sentinel.expect("a never-started classification");
    assert!(
        detail.contains("your login shell exited (code 1)"),
        "{detail}"
    );
    assert!(
        detail.ends_with("; last terminal output: bash: .bashrc: line 3: oops"),
        "{detail}"
    );
    assert!(matches!(
        observed.transition,
        Some(Transition::SentinelError { .. })
    ));
}

/// An unreadable main terminal proves no exit. Only a Delete with
/// permission to end it can still prepare to sweep its child.
///
/// Why: the host may run a live agent that a newer supervisor, or a
/// recovering one, can still read; recording an exit, or killing nothing
/// and reporting it stopped, would be a lie the user acts on (the plan's
/// D-16). Spec: with the child alive and a valid sentinel for the current
/// launch on disk, a probe sees the child live; once the runtime finds its
/// host speaking a protocol it does not know, the root that probe would
/// authorize cannot be taken (an error, not "no root"), the session lists
/// as unknown, an observation offers nothing (no transition and no
/// sentinel), the process probe and Deletes requiring agent exit fail,
/// and a prompt is refused for the host's unavailability. A Delete
/// requiring only an empty tab list can still prepare for teardown
/// if it loses contact after checking tabs.
#[farhelm_testtrace::test]
async fn an_unreadable_host_records_nothing_and_its_verbs_refuse() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        SupervisorTimeouts::default(),
        scopeless_seams(),
    )
    .await
    .expect("supervisor");
    let (host, test_host) = adopt_test_host(None).await;
    assert!(host.adopted_process().is_some(), "premise: a pinned host");
    let mut entry = entry_with(Some(host.clone()), LastOutcome::Running);
    entry.snapshot.kind = AgentKind::Claude;
    entry.info.agent_kind = AgentKind::Claude;
    let entry = Arc::new(entry);
    sup.sessions
        .lock()
        .await
        .insert(entry.info.id.clone(), Arc::clone(&entry));

    let status = state.path().to_path_buf();
    let sentinel = crate::launch::LaunchArtifacts::for_launch(&status, "s1", 0)
        .status()
        .to_path_buf();
    std::fs::create_dir_all(sentinel.parent().unwrap()).expect("launch dir");
    std::fs::write(&sentinel, "exec failed: no such file").expect("a current sentinel");
    let terminal = entry.terminal.as_ref().unwrap();
    let crate::terminal_process::TerminalProbe::Running(live) = terminal.probe().unwrap() else {
        panic!("premise: the child runs");
    };
    let admission = sup.working_copy_operations.lock().await;
    let lifecycle = sup.lifecycle_locks.claim("s1").await;
    let (refused, hosts) = sup
        .still_alive_for_delete(
            &entry,
            farhelm_proto::DeleteGuard::NoTabs,
            crate::service::core::DeleteMode::Ordinary,
        )
        .await
        .expect("the host answers");
    assert_eq!(refused, None);
    assert!(hosts.is_some(), "the guarded Delete settled its hosts");

    test_host.become_unreadable();
    wait_for(&host, "the host becoming unreadable", |host| {
        matches!(host.liveness(), Liveness::Unavailable { .. })
    })
    .await;
    assert_eq!(session_status(&entry).0, SessionStatus::Unknown);
    assert!(
        terminal.sweep_root(live).is_err(),
        "a root the earlier probe authorized cannot be taken from an unreadable host"
    );
    assert!(
        sup.prepare_teardown(&entry, "s1", hosts).await.is_ok(),
        "a Delete allowed to end this adopted host can still proceed"
    );
    drop(lifecycle);
    drop(admission);
    let observed = crate::service::status::observe_entry(&sup, &entry)
        .await
        .expect("observe");
    assert_eq!(observed.transition, None, "not even the sentinel");
    assert_eq!(observed.sentinel, None);
    assert!(terminal.probe().is_err());
    for guard in [
        farhelm_proto::DeleteGuard::AgentEnded,
        farhelm_proto::DeleteGuard::NothingAlive,
    ] {
        assert!(
            sup.still_alive_for_delete(&entry, guard, crate::service::core::DeleteMode::Ordinary)
                .await
                .is_err(),
            "{guard:?} cannot tell, so it refuses"
        );
    }
    let refused = sup
        .prompt_session("s1", None, "hello")
        .await
        .expect_err("an unreadable host takes no prompt");
    assert!(
        format!("{refused:#}").contains("the terminal host is unavailable"),
        "refused for the host, not for its status or paste mode: {refused:#}"
    );
    assert_eq!(test_host.received(), b"");
}

/// A Delete requiring agent exit still refuses a main host lost after
/// its first probe. Even finding the child gone cannot substitute for a
/// readable host when the guard didn't authorize stopping the agent.
#[farhelm_testtrace::test]
async fn an_ended_agent_guard_refuses_a_host_lost_before_taking_its_root() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let (entry, host, peer) = host_entry().await;
    peer.kill_child();
    assert!(matches!(
        host.probe(),
        Ok(crate::terminal_process::TerminalProbe::Dead)
    ));
    let _admission = sup.working_copy_operations.lock().await;
    let _lifecycle = sup.lifecycle_locks.claim("s1").await;
    let (refused, hosts) = sup
        .still_alive_for_delete(
            &entry,
            farhelm_proto::DeleteGuard::AgentEnded,
            crate::service::core::DeleteMode::Ordinary,
        )
        .await
        .expect("the host answers");
    assert_eq!(refused, None);
    assert!(hosts.is_some(), "the guarded Delete settled its hosts");
    peer.become_unreadable();
    wait_for(&host, "main terminal becoming unreadable", |host| {
        matches!(host.liveness(), Liveness::Unavailable { .. })
    })
    .await;
    assert!(matches!(
        sup.prepare_teardown(&entry, "s1", hosts).await,
        Err(crate::service::teardown::TeardownError::HostDiscovery(why))
            if why.to_string().contains("main terminal is unavailable")
    ));
}

/// When the screen showed no tabs, losing contact with a tab while
/// counting it must refuse Delete, regardless of the agent warning.
#[farhelm_testtrace::test]
async fn delete_refuses_a_tab_that_becomes_unreadable_between_its_checks() {
    for guard in [
        farhelm_proto::DeleteGuard::NothingAlive,
        farhelm_proto::DeleteGuard::NoTabs,
    ] {
        check_tab_becoming_unreadable(guard).await;
    }
}

/// Force a fresh tab from running to unavailable after the first
/// uncertainty check, just before the count would miss it.
async fn check_tab_becoming_unreadable(guard: farhelm_proto::DeleteGuard) {
    let state = StateDir::new();
    let (host, peer) = adopt_test_host(None).await;
    let peer = Arc::new(peer);
    let mut seams = SupervisorSeams::default();
    let changing_host = host.clone();
    seams.faults.delete_tab_count_gate = Some(Arc::new(move || {
        let peer = Arc::clone(&peer);
        let host = changing_host.clone();
        Box::pin(async move {
            assert!(matches!(host.liveness(), Liveness::Running { .. }));
            peer.become_unreadable();
            wait_for(&host, "tab becoming unreadable", |host| {
                matches!(host.liveness(), Liveness::Unavailable { .. })
            })
            .await;
        })
    }));
    let sup = Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        SupervisorTimeouts::default(),
        seams,
    )
    .await
    .expect("supervisor");
    let entry = ended_agent_with_tab(host);
    let refusal = sup
        .still_alive_for_delete(&entry, guard, crate::service::core::DeleteMode::Ordinary)
        .await
        .err()
        .expect("a lost tab needs renewed consent");
    let error = refusal.downcast_ref::<RequestError>().unwrap();
    assert_eq!(error.kind, ErrorKind::DeleteNeedsUnconditional);
    assert!(error.message.contains("cannot be read"), "{error:?}");
}

/// Why: a Delete that was shown no tabs has nobody's consent to close one.
/// A tab whose shell had ended is no reason to refuse, until its host goes
/// silent, because then nobody can say what runs there any more. The
/// guard's own check has passed by that point, so teardown must check again
/// on the snapshot it takes its roots from (R-NNGTQ).
///
/// Specified: a session with an ended agent and one tab whose shell has
/// exited passes a guard that allows neither. The tab's host then becomes
/// unreadable, and teardown refuses. No stable number identifies the
/// tab, so the refusal must say which kind of terminal it lost.
#[farhelm_testtrace::test]
async fn guarded_delete_refuses_a_tab_lost_before_taking_its_root() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let (host, peer) = adopt_test_host(None).await;
    let entry = ended_agent_with_tab(host.clone());
    peer.kill_child();
    peer.exit(0);
    wait_for(&host, "the tab's shell exiting", |host| {
        matches!(host.liveness(), Liveness::Exited { .. })
    })
    .await;
    let _admission = sup.working_copy_operations.lock().await;
    let _lifecycle = sup.lifecycle_locks.claim("s1").await;
    let (refused, hosts) = sup
        .still_alive_for_delete(
            &entry,
            farhelm_proto::DeleteGuard::NothingAlive,
            crate::service::core::DeleteMode::Ordinary,
        )
        .await
        .expect("the tab answers");
    assert_eq!(refused, None);
    assert!(hosts.is_some(), "the guarded Delete settled its hosts");
    peer.become_unreadable();
    wait_for(&host, "tab becoming unreadable", |host| {
        matches!(host.liveness(), Liveness::Unavailable { .. })
    })
    .await;
    assert!(matches!(
        sup.prepare_teardown(&entry, "s1", hosts).await,
        Err(crate::service::teardown::TeardownError::HostDiscovery(error))
            if error.to_string().contains("a terminal tab cannot be read")
    ));
}

/// Why: a user who agreed to close the session's tabs was refused when one
/// of them stopped answering, with nothing they could do about it. The tab
/// may do so before the guard looks or just after, and either way the
/// consent covers it and Farhelm knows which process to end (R-9BG71,
/// R-NNGTQ).
///
/// Specified: a session with an ended agent and one open tab, under a guard
/// whose warning covered the tabs. Whether the tab's host becomes unreadable
/// before the guard's check or between that check and teardown, neither
/// refuses, and the tab's running shell is still a root of the process
/// sweep.
#[farhelm_testtrace::test]
async fn a_covered_delete_goes_on_over_a_tab_that_stopped_answering() {
    for lost_first in [true, false] {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let (host, peer) = adopt_test_host(None).await;
        let entry = ended_agent_with_tab(host.clone());
        let lose_tab = || async {
            peer.become_unreadable();
            wait_for(&host, "tab becoming unreadable", |host| {
                matches!(host.liveness(), Liveness::Unavailable { .. })
            })
            .await;
        };
        let _admission = sup.working_copy_operations.lock().await;
        let _lifecycle = sup.lifecycle_locks.claim("s1").await;
        if lost_first {
            lose_tab().await;
        }
        let (refused, hosts) = sup
            .still_alive_for_delete(
                &entry,
                farhelm_proto::DeleteGuard::AgentEnded,
                crate::service::core::DeleteMode::Ordinary,
            )
            .await
            .expect("the check itself succeeds");
        assert_eq!(refused, None, "lost_first={lost_first}");
        assert!(hosts.is_some(), "the guarded Delete settled its hosts");
        if !lost_first {
            lose_tab().await;
        }
        let Ok(prepared) = sup.prepare_teardown(&entry, "s1", hosts).await else {
            panic!("the user agreed to close this tab (lost_first={lost_first})");
        };
        let roots: Vec<u32> = prepared.tab_roots().iter().map(|root| root.pid).collect();
        assert_eq!(roots, [peer.child_pid()], "lost_first={lost_first}");
    }
}

/// A warning about a listed tab cannot authorize ending a hidden
/// shell. Catch the moment its socket answers again but the reap
/// hasn't restored it to the list yet (R-JTD92).
#[farhelm_testtrace::test]
async fn guarded_delete_spares_a_hidden_tab_that_answers_again() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    let socket = socket_in_state(&state);
    let tag = crate::hosts::HostTag {
        session_id: "s1".into(),
        created_ns: 1,
        role: crate::hosts::HostRole::Tab {
            number: None,
            tab_id: "t1".into(),
            scoped: false,
        },
    };
    let peer = start_test_host_at(&socket, tag.encode().unwrap(), false);
    let entry = ended_agent_with_tab(HostTerminal::gone(&socket, None));
    let (sibling, other) = adopt_test_host(None).await;
    {
        let mut tabs = entry.session.host_tabs.lock().unwrap();
        let mut listed = tabs[0].clone();
        listed.tab_id = "t2".into();
        listed.host = sibling.clone();
        tabs.push(listed);
        // Even an earlier checked exit loses to the live reply.
        tabs[0].shell_reaped = true;
    }
    let path = crate::launch::tab_host_record_path(state.path(), "s1", "t1");
    let record = super::super::host_launch::LaunchHostRecord {
        socket: crate::hosts::HostName::parse(socket.file_name().unwrap().to_str().unwrap())
            .unwrap(),
        starter: ended_starter(),
    };
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, record.encode()).unwrap();
    let _admission = sup.working_copy_operations.lock().await;
    let _lifecycle = sup.lifecycle_locks.claim("s1").await;
    let listed = sup.session_tabs(&entry);
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, "t2");
    assert!(runs(peer.child_pid()) && runs(other.child_pid()));
    let (reason, prepared) = sup
        .still_alive_for_delete(
            &entry,
            farhelm_proto::DeleteGuard::AgentEnded,
            crate::service::core::DeleteMode::Ordinary,
        )
        .await
        .unwrap();
    assert!(
        reason
            .as_deref()
            .is_some_and(|why| why.contains("running shell")),
        "{reason:?}"
    );
    assert!(prepared.is_none() && path.exists());
    assert_eq!(peer.connections(), 1);
    assert!(runs(peer.child_pid()) && !peer.shutdown_seen());
    assert!(runs(other.child_pid()) && !other.shutdown_seen());
    sibling.abort();
    other.close().await;
    peer.close().await;
}

/// An unconfirmed restart can leave a tab alive. Even though settling
/// the launch could abort it, the held runtime proves that a tabless
/// Delete needs a fresh action instead of an override offer.
#[farhelm_testtrace::test]
async fn an_unconfirmed_launch_with_a_live_tab_refuses_a_tabless_delete() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    let (host, peer) = adopt_test_host(None).await;
    let entry = entry_with(None, LastOutcome::Launching);
    add_test_tab(&entry, host.clone());
    assert!(matches!(host.liveness(), Liveness::Running { .. }));
    let (reason, prepared) = sup
        .still_alive_for_delete(
            &entry,
            farhelm_proto::DeleteGuard::NothingAlive,
            crate::service::core::DeleteMode::Ordinary,
        )
        .await
        .expect("a known tab needs no override");
    assert_eq!(
        reason.as_deref(),
        Some("this session has 1 terminal tab open")
    );
    assert!(prepared.is_none());
    assert!(runs(peer.child_pid()) && !peer.shutdown_seen());
    host.abort();
    peer.close().await;
}

/// An override cannot bypass the manager timeout that prevents enumeration.
/// A session with a real scope name must get the same refusal even when
/// checking its launch is restricted to read-only evidence.
#[farhelm_testtrace::test]
async fn an_unconfirmed_launch_offers_no_delete_override_during_a_manager_timeout() {
    use crate::scope::{FakeProbe, NoManager, ScopeManager};
    let state = StateDir::new();
    let scopes = ScopeManager::fake_probing(vec![FakeProbe::TimedOut], Arc::new(|_| {}));
    let sup = Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        SupervisorTimeouts::default(),
        SupervisorSeams {
            scopes: Arc::new(scopes),
            ..SupervisorSeams::default()
        },
    )
    .await
    .unwrap();
    let mut entry = entry_with(None, LastOutcome::Launching);
    entry.info.id = "7d2e9f40-1c3b-4a5d-8e6f-0a1b2c3d4e5f".into();
    assert!(matches!(
        sup.seams.scopes.reprobe().await,
        Err(NoManager::TimedOut)
    ));
    let failure = sup
        .still_alive_for_delete(
            &entry,
            farhelm_proto::DeleteGuard::NothingAlive,
            crate::service::core::DeleteMode::Ordinary,
        )
        .await
        .err()
        .expect("the manager timeout blocks any Delete");
    let refusal = failure.downcast_ref::<RequestError>().unwrap();
    assert_eq!(refusal.kind, ErrorKind::Conflict);
    assert!(refusal.message.contains("in a minute"), "{refusal}");
}

/// Keep the tab as the only possible reason to refuse a guarded Delete.
fn ended_agent_with_tab(host: HostTerminal) -> SessionEntry {
    let entry = entry_with(
        None,
        LastOutcome::Exited {
            exit_code: Some(0),
            annotation: None,
        },
    );
    add_test_tab(&entry, host);
    entry
}

/// Give a session a live tab named `t1` without running the tab launcher.
/// The caller keeps the stand-in host alive for the duration of the test.
fn add_test_tab(entry: &SessionEntry, host: HostTerminal) {
    entry
        .session
        .host_tabs
        .lock()
        .unwrap()
        .push(super::super::host_tabs::HostTab {
            number: None,
            tab_id: "t1".into(),
            created_ns: 1,
            scoped: false,
            host,
            shell_reaped: false,
            end_failed: false,
            host_ended: false,
            failed_ends: 0,
            retry_at: None,
        });
}

/// A job starting in an extra shell leaves the listed tab and session status
/// unchanged. Neither listing should trigger another refresh, but closing
/// the tab must still tell the helm to refresh.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_shell_job_changes_no_row_and_earns_no_hint() {
    let state = StateDir::new();
    let launcher = state.path().join("launcher");
    // The tab shell blocks in a builtin until we have the first listing.
    // Its child announces itself only after the fork, then stays alive.
    std::fs::write(
        &launcher,
        r#"#!/bin/sh
if [ "$2" = tab-shell ]; then
    echo ready
    read -r line
    sh -c 'echo child-started; exec sleep 300'
    exit
fi
exec sleep 300
"#,
    )
    .unwrap();
    std::fs::set_permissions(
        &launcher,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .unwrap();
    let sup = Supervisor::new_with_seams(
        state.path(),
        launcher,
        SupervisorTimeouts::default(),
        scopeless_seams(),
    )
    .await
    .unwrap();
    let id = sup
        .create_session_without_overrides(
            state.path().to_str().unwrap(),
            "agent",
            None,
            80,
            24,
            None,
        )
        .await
        .unwrap()
        .id;
    let tab = sup.open_tab(&id).await.unwrap();
    // The sender starts here. Drain the coalesced create and open marks
    // before checking the reads in isolation (no ticker in this fixture).
    let mut hints = crate::service::hints::test_support::HintProbe::attach(&sup).await;
    hints.expect_hint("session and tab created").await;
    let host = sup.tab_host_for_test(&id, &tab.id).await.unwrap();
    wait_for(&host, "shell ready", |host| {
        host.screen_tail(4096).contains("ready")
    })
    .await;
    let list = async || {
        let reply = crate::service::listing::list_all(&sup).await.unwrap();
        assert_eq!(reply.sessions.len(), 1);
        let row = &reply.sessions[0];
        assert_eq!(row.id, id);
        assert_eq!(row.tabs.as_slice(), std::slice::from_ref(&tab));
        row.clone()
    };
    let before = list().await;
    assert!(matches!(host.liveness(), Liveness::Running { .. }));
    host.send_input(b"go\r").await.unwrap();
    wait_for(&host, "child running", |host| {
        host.screen_tail(4096).contains("child-started")
    })
    .await;
    assert!(matches!(host.liveness(), Liveness::Running { .. }));
    assert_eq!(list().await, before);
    hints
        .expect_no_hint(farhelm_proto::SESSIONS_CHANGED_MIN_GAP * 3, "listing a tab")
        .await;
    let entry = sup.sessions.lock().await[&id].clone();
    sup.close_tab(&id, &tab.id).await.unwrap();
    hints.expect_hint("tab closed").await;
    assert!(
        sup.teardown_session(&entry, &id, test_admission(&sup).await)
            .await
            .is_ok()
    );
}

/// An unreadable tab still needs an ID for the open-tab guards. Its
/// placeholder must leave the main terminal's recorded exit intact.
#[farhelm_testtrace::test]
async fn listing_keeps_an_unavailable_tab_beside_an_exited_agent() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    let host = HostTerminal::unavailable(
        &state.path().join("unavailable"),
        crate::hosts::Unavailability::Busy,
        None,
    );
    assert!(host.status().anchor().is_none());
    let entry = Arc::new(ended_agent_with_tab(host));
    sup.sessions
        .lock()
        .await
        .insert(entry.info.id.clone(), entry);
    let reply = crate::service::listing::list_all(&sup).await.unwrap();
    let row = &reply.sessions[0];
    assert_eq!(row.tabs.len(), 1);
    assert_eq!(row.tabs[0].id, "t1");
    assert_eq!(row.status, SessionStatus::Exited { exit_code: Some(0) });
}

/// A host agent's exit is recorded as soon as its runtime announces it,
/// without waiting for a tick.
///
/// Why: without the liveness notifier's wake a host agent's exit would
/// wait for the next tick. Spec: with the tick interval far beyond
/// the wait, a running session whose host reports exit status 5 has
/// `Exited` with code 5 in its durable row well before any tick.
#[farhelm_testtrace::test]
async fn the_ticker_records_a_host_agents_exit_on_its_announcement() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        SupervisorTimeouts::default(),
        SupervisorSeams {
            ticker_interval: Duration::from_secs(600),
            ..SupervisorSeams::default()
        },
    )
    .await
    .expect("supervisor");
    let (host, test_host) = adopt_test_host(Some(sup.host_liveness.clone())).await;
    sup.store
        .insert_session(host_row("s1", test_host.socket()), None)
        .await
        .expect("insert the row the ticker must update");
    let entry = Arc::new(entry_with(Some(host.clone()), LastOutcome::Running));
    sup.sessions
        .lock()
        .await
        .insert("s1".to_string(), Arc::clone(&entry));
    let _ticker = start_ticker(&sup);

    test_host.exit(5);
    let deadline = tokio::time::Instant::now() + WAIT;
    loop {
        let row = sup.store.session("s1").await.expect("read").expect("row");
        if row.outcome
            == (LastOutcome::Exited {
                exit_code: Some(5),
                annotation: None,
            })
        {
            break;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "the exit was not recorded; row {:?}, host {:?}",
            row.outcome,
            host.status()
        );
        // sleep-ok: polling the durable row, the oracle for the recorded exit, until the deadline.
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// A hook report from a host-backed session is anchored at the host's
/// child, with its start identity, and waits rather than being refused
/// while the session's entry is not published.
///
/// Why: the anchor is what ties a report to this launch; without it every
/// report from a host agent is refused, the conversation identity is never
/// captured, and Restart cannot offer resume (the inventory's top risk 10).
/// Spec: for a host row of generation 0 whose entry holds that host, the
/// anchor is the host's child with its start identity, whatever the report's
/// chain says; with no entry, or an entry of another generation, the anchor
/// is a transient `Internal`; for a directly integrated agent's row (an agent
/// host, where no hook runs), a definitive `Conflict`. Once the entry holds
/// no terminal, the same child is the anchor if the report's chain has the
/// host above it, and a chain without the host is a `Conflict`.
/// An unreadable later launch does not defer this decision. A chat
/// launch record can never supply the missing terminal address.
#[farhelm_testtrace::test]
async fn a_host_agents_hook_anchor_is_its_child() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let (entry, _host, test_host) = host_entry().await;
    let row = host_row("s1", test_host.socket());
    let child = ProcessIdentity::read(test_host.child_pid()).expect("the host's child");
    let no_chain = Ancestry {
        links: Vec::new(),
        ended: None,
    };

    let gap = sup
        .owned_terminal_anchor(&row, &no_chain)
        .await
        .expect_err("no entry yet");
    assert_eq!(gap.kind, ErrorKind::Internal, "{}", gap.message);

    sup.sessions
        .lock()
        .await
        .insert("s1".to_string(), Arc::clone(&entry));
    let anchor = crate::procs::TerminalAnchor {
        pid: child.pid,
        start: Some(child.start),
    };
    assert_eq!(
        sup.owned_terminal_anchor(&row, &no_chain)
            .await
            .expect("the anchor"),
        anchor
    );

    let later = StoredSession {
        generation: 1,
        ..row.clone()
    };
    let other = sup
        .owned_terminal_anchor(&later, &no_chain)
        .await
        .expect_err("another generation's entry");
    assert_eq!(other.kind, ErrorKind::Internal, "{}", other.message);

    let agent_host = StoredSession {
        terminal_kind: crate::store::TerminalKind::AgentHost,
        ..row.clone()
    };
    let direct = sup
        .owned_terminal_anchor(&agent_host, &no_chain)
        .await
        .expect_err("an agent host's row");
    assert_eq!(direct.kind, ErrorKind::Conflict, "{}", direct.message);

    sup.sessions.lock().await.insert(
        "s1".to_string(),
        Arc::new(entry_with(None, LastOutcome::Running)),
    );
    let with_host = Ancestry {
        links: chain_below_host(child, test_host.socket()),
        ended: None,
    };
    assert_eq!(
        sup.owned_terminal_anchor(&row, &with_host)
            .await
            .expect("the anchor below the recorded host"),
        anchor
    );
    let lost = sup
        .owned_terminal_anchor(&row, &no_chain)
        .await
        .expect_err("no terminal, and no host in the chain");
    assert_eq!(lost.kind, ErrorKind::Conflict, "{}", lost.message);

    // A retry that found the later host gone can leave the session
    // without a terminal and the launch still unreadable. No further
    // retry can supply an anchor. Decide by the row's own socket now.
    let mut unread = entry_with(None, LastOutcome::Launching);
    unread.run.recovery = super::super::LaunchRecovery::Unreadable;
    sup.sessions
        .lock()
        .await
        .insert("s1".into(), Arc::new(unread));
    assert_eq!(
        sup.owned_terminal_anchor(&row, &with_host).await.unwrap(),
        anchor
    );
    let lost = sup
        .owned_terminal_anchor(&row, &no_chain)
        .await
        .unwrap_err();
    assert_eq!(lost.kind, ErrorKind::Conflict, "{}", lost.message);

    // The chat and terminal socket directories can have a name in
    // common. A chat record at that name can never tie a hook to the
    // terminal launch, even with a matching name in the chain.
    let mut unconfirmed = row;
    unconfirmed.terminal_address.clear();
    let socket = socket_in_state(&state);
    let record = super::super::direct_agents::AgentLaunchRecord {
        socket: crate::hosts::HostName::parse(socket.file_name().unwrap().to_str().unwrap())
            .unwrap(),
        starter: ended_starter(),
    };
    let artifacts = LaunchArtifacts::for_launch(state.path(), "s1", 0);
    std::fs::create_dir_all(artifacts.host().parent().unwrap()).unwrap();
    std::fs::write(artifacts.host(), record.encode()).unwrap();
    let matching = Ancestry {
        links: chain_below_host(child, &socket),
        ended: None,
    };
    let wrong_kind = sup
        .owned_terminal_anchor(&unconfirmed, &matching)
        .await
        .unwrap_err();
    assert_eq!(
        wrong_kind.kind,
        ErrorKind::Conflict,
        "{}",
        wrong_kind.message
    );
}

/// The ancestry a hook of the agent `root` records when the agent's host
/// serves `socket`: the hook, the agent, and the host above it. The hook and
/// the host are made up, since collecting real ones needs a real host.
pub(super) fn chain_below_host(root: ProcessIdentity, socket: &Path) -> Vec<ChainLink> {
    const HOOK: u32 = 900_110;
    const HOST: u32 = 900_111;
    let link = |pid: u32, ppid: u32, start: u64, argv: &[&str]| ChainLink {
        pid,
        ppid,
        start,
        exe: format!("/opt/test/{}", argv[0]).into_bytes(),
        argv: Some(argv.iter().map(|word| word.as_bytes().to_vec()).collect()),
        cwd: None,
    };
    let socket = socket.to_str().expect("a printable socket path");
    vec![
        link(HOOK, root.pid, 2, &["farhelm", "internal", "hook"]),
        link(root.pid, HOST, root.start, &["agent"]),
        link(
            HOST,
            1,
            1,
            &["farhelm", "internal", "terminal-host", "--socket", socket],
        ),
    ]
}

/// A session that can resume as soon as the supervisor drains its first
/// report. Record the ancestry while the host's child still runs, so the
/// ordinary admission path can verify it even after the exit.
async fn reporting_host(sup: &Arc<Supervisor>) -> (Arc<SessionEntry>, TestHost) {
    let (host, test_host) = adopt_test_host(None).await;
    let mut row = host_row("s1", test_host.socket());
    row.launch = declared_command(
        "goose {farhelm_args}",
        LaunchHarness::Goose,
        Some("goose session --resume --session-id {conversation} {farhelm_args}"),
    );
    let mut entry = entry_with(Some(host), LastOutcome::Running);
    entry.snapshot = IntegrationSnapshot::of(&row.launch);
    entry.info.launch = row.launch.clone();
    entry.info.agent_kind = entry.snapshot.kind;
    let entry = Arc::new(entry);
    sup.store.insert_session(row, None).await.unwrap();
    sup.sessions
        .lock()
        .await
        .insert("s1".into(), Arc::clone(&entry));
    let child = ProcessIdentity::read(test_host.child_pid()).expect("live host child");
    let report = recorded_report(
        farhelm_proto::ReportVendor::Goose,
        TEST_CONVERSATION.into(),
        "startup",
        Some(child),
    );
    crate::hook_report::write_report(&sup.state_dir, "s1", &report).expect("drop first report");
    (entry, test_host)
}

/// A report that arrived after create admission must still save the
/// source. Fail its first write to distinguish a failed drain from an
/// empty one, then check that the next Delete finds the report intact,
/// commits Resume and refuses again.
#[farhelm_testtrace::test]
async fn bulk_replace_keeps_the_source_on_a_retry_and_on_a_late_resume() {
    use crate::service::status::entry_info;
    use std::sync::atomic::AtomicBool;

    let state = StateDir::new();
    let fail = Arc::new(AtomicBool::new(true));
    let first = Arc::clone(&fail);
    let mut seams = SupervisorSeams::default();
    seams.faults.capture_store_fault = Some(Arc::new(move |_, _| {
        anyhow::ensure!(!first.swap(false, Ordering::SeqCst), "first write fails");
        Ok(())
    }));
    let sup = Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        SupervisorTimeouts::default(),
        seams,
    )
    .await
    .expect("supervisor");
    let (entry, test_host) = reporting_host(&sup).await;
    test_host.exit(0);
    wait_for(entry.terminal.as_ref().unwrap(), "the agent exit", |host| {
        matches!(host.liveness(), Liveness::Exited { .. })
    })
    .await;
    let shown = entry_info(&entry);
    let guard = farhelm_proto::DeleteGuard::NothingAlive;
    assert_eq!(shown.restart_offer, RestartOffer::NotCaptured);
    assert_eq!(shown.bulk_replace_refusal(Some(guard)), None);
    let delete = || {
        control_reply(
            &sup,
            ControlMsg::DeleteSession {
                expected_agent_instance: None,
                force_damaged_records: false,
                req_id: 1,
                session_id: "s1".into(),
                bulk_replace: true,
                guard,
                refuse_if_agent_request_in_flight: false,
            },
        )
    };
    let first = refusal(delete().await, "could not commit the report");
    assert!(!fail.load(Ordering::SeqCst), "Delete did try the write");
    assert!(
        first.contains("couldn't check whether you can resume the original session")
            && first.contains("Check the session list for a replacement")
            && first.contains("start over and discard the conversation"),
        "{first}"
    );
    assert_eq!(entry_info(&entry).restart_offer, RestartOffer::NotCaptured);

    let second = refusal(delete().await, "the original session can resume");
    let kept = sup.sessions.lock().await["s1"].clone();
    let now = entry_info(&kept);
    assert_eq!(now.restart_offer, RestartOffer::Resume);
    assert_eq!(Some(second.as_str()), now.bulk_replace_refusal(None));
    let row = sup.store.session("s1").await.unwrap().unwrap();
    assert_eq!(
        row.captured_conversation.as_deref(),
        Some(TEST_CONVERSATION)
    );
}

/// A conversation the agent reported last is recorded although its terminal
/// is gone by then, and Restart resumes that one.
///
/// Why: the last report of an agent can still wait on disk when the machine
/// goes down. After the reload the session has no terminal, and a report that
/// waited for one would never be applied: Restart would resume the
/// conversation before it, or start over. This is the whole path with real
/// processes for an agent whose admission checks no reporting process;
/// [`a_pinned_agents_report_needs_no_terminal`] covers one that does.
/// Spec: a session that can resume [`TEST_CONVERSATION`] and whose agent runs
/// in a real host, with a report of another conversation recorded from that
/// agent's own process. The host ends and the session is reloaded: it has no
/// terminal. A pass settles the report, the row holds the reported
/// conversation, and the launch that a Restart then publishes names it.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_report_waiting_across_a_reload_is_what_restart_resumes() {
    const REPORTED: &str = "conv-reported-last";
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
    let host = own_agent_host(&sup, &id, 0).await;
    let agent = host.anchor().expect("the running agent");
    let agent = ProcessIdentity {
        pid: agent.pid,
        start: agent.start.expect("pinned while it runs"),
    };
    // The launcher is a script that execs `sleep`. An exec keeps the process,
    // so the anchor above doesn't show that it is over, and one in the middle
    // of recording the ancestry would fail that.
    poll_until("the launcher's exec", || {
        crate::procs::read_process_argv(agent.pid)
            .is_some_and(|argv| argv.first().is_some_and(|word| word.ends_with(b"sleep")))
    })
    .await;
    let report = recorded_report(
        farhelm_proto::ReportVendor::Goose,
        REPORTED.into(),
        "startup",
        Some(agent),
    );
    crate::hook_report::write_report(state.path(), &id, &report).expect("drop the report");
    let ended = host.shutdown().await;
    assert!(
        ended.as_ref().is_ok_and(|report| report.ended),
        "premise: the host ended: {ended:?}"
    );

    let (mut reloaded, _) =
        Supervisor::reload_sessions(state.path(), &sup.store, &scopeless_seams(), true)
            .await
            .expect("reload");
    let entry = reloaded.remove(&id).expect("the session");
    assert!(
        entry.terminal.is_none(),
        "premise: the reloaded session has no terminal"
    );
    sup.sessions
        .lock()
        .await
        .insert(id.clone(), Arc::clone(&entry));
    let before = sup.store.session(&id).await.unwrap().unwrap();
    assert_eq!(
        before.captured_conversation.as_deref(),
        Some(TEST_CONVERSATION),
        "premise: the report is not applied yet"
    );

    assert_eq!(
        sup.apply_report_files(&[entry], true).await,
        Disposition::Settled
    );
    let row = sup.store.session(&id).await.unwrap().unwrap();
    assert_eq!(row.captured_conversation.as_deref(), Some(REPORTED));

    let reply = sup
        .restart_session(&id, true, None, None)
        .await
        .expect("Restart");
    // The reply cannot know whether the new process is running yet.
    // The first listing that can must know it is a restart.
    assert_eq!(reply.status, farhelm_proto::SessionStatus::Unknown);
    assert!(!reply.restart_settling);
    let restarted = sup.sessions.lock().await[&id].clone();
    assert!(restarted.run.activity.lock().unwrap().restart_settling);
    let spec = crate::launch::spec_path_for_launch(state.path(), &id, before.generation + 1);
    let spec: crate::launch::LaunchSpec =
        serde_json::from_slice(&std::fs::read(spec).expect("the relaunch's spec"))
            .expect("the spec parses");
    assert!(
        spec.argv.iter().any(|word| word.contains(REPORTED)),
        "the relaunch must name the reported conversation: {:?}",
        spec.argv
    );
}

/// What the session's launch recorded about its host, for
/// [`launched_without_terminal`].
#[derive(Debug, Clone, Copy, PartialEq)]
enum RecordedSocket {
    /// The row holds the socket's name.
    InRow,
    /// The launch was never confirmed, and its launch record holds the name.
    InLaunchRecord,
    /// Neither does: no host was started, or it ran before launches recorded
    /// one.
    Nowhere,
    /// The row has no name and the launch record can't be read.
    Unreadable,
}

/// [`launched_without_terminal`] with Goose, whose reports carry only the
/// conversation, so a test sees the terminal's part of admission alone.
async fn session_without_terminal(
    state: &StateDir,
    recorded: RecordedSocket,
) -> (Arc<Supervisor>, Arc<SessionEntry>, std::path::PathBuf) {
    let launch = declared_command(
        "goose {farhelm_args}",
        LaunchHarness::Goose,
        Some("goose session --resume --session-id {conversation} {farhelm_args}"),
    );
    launched_without_terminal(state, recorded, launch).await
}

/// A supervisor whose session `s1` ran `launch` in a host that served the
/// returned socket, is published without a terminal, and holds `recorded`
/// about that socket. No conversation is recorded yet.
async fn launched_without_terminal(
    state: &StateDir,
    recorded: RecordedSocket,
    launch: farhelm_proto::SessionLaunch,
) -> (Arc<Supervisor>, Arc<SessionEntry>, std::path::PathBuf) {
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let socket = socket_in_state(state);
    let mut row = host_row("s1", &socket);
    row.launch = launch;
    row.outcome = LastOutcome::Exited {
        exit_code: None,
        annotation: None,
    };
    if recorded != RecordedSocket::InRow {
        row.terminal_address = String::new();
    }
    if matches!(
        recorded,
        RecordedSocket::InLaunchRecord | RecordedSocket::Unreadable
    ) {
        record_s1(state, &socket);
    }
    if recorded == RecordedSocket::Unreadable {
        let record = crate::launch::LaunchArtifacts::for_launch(state.path(), "s1", 0);
        std::fs::write(record.host(), b"not a launch record").expect("spoil the launch record");
    }
    let mut entry = entry_with(None, row.outcome.clone());
    entry.snapshot = IntegrationSnapshot::of(&row.launch);
    entry.info.launch = row.launch.clone();
    entry.info.agent_kind = entry.snapshot.kind;
    let entry = Arc::new(entry);
    sup.store.insert_session(row, None).await.unwrap();
    sup.sessions
        .lock()
        .await
        .insert("s1".into(), Arc::clone(&entry));
    (sup, entry, socket)
}

/// Leave a Goose report of [`TEST_CONVERSATION`] in `s1`'s slot whose
/// recorded ancestry is `chain`.
fn drop_goose_report(state: &StateDir, chain: &[ChainLink]) {
    drop_report_from(farhelm_proto::ReportVendor::Goose, state, chain);
}

/// Leave `vendor`'s report of [`TEST_CONVERSATION`] in `s1`'s slot whose
/// recorded ancestry is `chain`.
fn drop_report_from(vendor: farhelm_proto::ReportVendor, state: &StateDir, chain: &[ChainLink]) {
    let mut report = recorded_report(vendor, TEST_CONVERSATION.into(), "startup", None);
    report.ancestry = Some(
        chain
            .iter()
            .map(crate::hook_report::RecordedLink::from)
            .collect(),
    );
    crate::hook_report::write_report(state.path(), "s1", &report).expect("drop the report");
}

/// Whether a report still waits in `s1`'s drop directory.
async fn report_waits(state: &StateDir) -> bool {
    let dir = crate::hook_report::session_dir(state.path(), "s1").expect("a session directory");
    !crate::service::report_files::reports_settled(&dir).await
}

/// A report of a session without a terminal is judged once, by the socket its
/// launch recorded, and waits only while that record can't be read.
///
/// Why: such a report used to wait for a terminal that never came, ten passes
/// a second. Nothing but the socket name says which launch it is from, so a
/// report without that proof has to go, also one that names the right agent
/// process: that process can be compared with nothing any more. An unreadable
/// record is no verdict on the report, so there it must stay.
/// Spec: `s1` has no terminal and one waiting report. With the recorded host
/// in the report's chain, the conversation is recorded, whether the row or the
/// launch record names the socket. With a host of another socket, with a chain
/// that stops at the agent, and with no recorded socket at all, nothing is
/// recorded. In all these cases the pass settles and the report is gone. With
/// an unreadable launch record the pass says it put a report back, the report
/// waits, and nothing is recorded.
#[farhelm_testtrace::test]
async fn a_report_without_a_terminal_is_judged_by_the_recorded_socket() {
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Chain {
        ReachesHost,
        ReachesOtherHost,
        StopsAtAgent,
    }
    use Disposition::{Retry, Settled};
    let agent = ProcessIdentity {
        pid: 900_120,
        start: 7,
    };
    for (recorded, chain, pass, captured) in [
        (RecordedSocket::InRow, Chain::ReachesHost, Settled, true),
        (
            RecordedSocket::InLaunchRecord,
            Chain::ReachesHost,
            Settled,
            true,
        ),
        (
            RecordedSocket::InRow,
            Chain::ReachesOtherHost,
            Settled,
            false,
        ),
        (RecordedSocket::InRow, Chain::StopsAtAgent, Settled, false),
        (RecordedSocket::Nowhere, Chain::ReachesHost, Settled, false),
        (RecordedSocket::Unreadable, Chain::ReachesHost, Retry, false),
    ] {
        let what = format!("{recorded:?}, {chain:?}");
        let state = StateDir::new();
        let (sup, entry, socket) = session_without_terminal(&state, recorded).await;
        let mut links = match chain {
            Chain::ReachesOtherHost => chain_below_host(agent, &socket_in_state(&state)),
            _ => chain_below_host(agent, &socket),
        };
        if chain == Chain::StopsAtAgent {
            links.pop();
        }
        drop_goose_report(&state, &links);

        assert_eq!(sup.apply_report_files(&[entry], true).await, pass, "{what}");
        assert_eq!(report_waits(&state).await, pass == Retry, "{what}");
        let row = sup.store.session("s1").await.unwrap().unwrap();
        assert_eq!(
            row.captured_conversation.as_deref(),
            captured.then_some(TEST_CONVERSATION),
            "{what}"
        );
    }
}

/// An agent that is tied to the process its earlier reports came from gets a
/// report without a terminal recorded too, once that process is gone.
///
/// Why: for such an agent the terminal is only the first check. The next one
/// compares the reporting process with the pinned one and asks the process
/// table whether that still runs. A step there that needed the terminal would
/// lose the last conversation of every Claude, Codex or Grok session, while
/// [`a_report_without_a_terminal_is_judged_by_the_recorded_socket`] still
/// passes.
/// Spec: `s1` ran Claude, has no terminal, and holds the conversation `before`
/// pinned to a process that no longer runs. A report from its recorded host's
/// agent waits. A pass settles it, the row holds the reported conversation,
/// and the pin names that agent.
#[farhelm_testtrace::test]
async fn a_pinned_agents_report_needs_no_terminal() {
    use crate::agent_kind::report_pin::ReportPin;

    let state = StateDir::new();
    let launch = declared_command(
        "claude {farhelm_args}",
        LaunchHarness::Claude,
        Some("claude --resume {conversation} {farhelm_args}"),
    );
    let (sup, entry, socket) =
        launched_without_terminal(&state, RecordedSocket::InRow, launch).await;
    // This process's id with another start identity: a process that ended and
    // whose id was reused, without guessing at an id that nobody has.
    let live = ProcessIdentity::read(std::process::id()).expect("this process");
    let ended = ReportPin {
        process: ProcessIdentity {
            start: live.start.wrapping_add(1),
            ..live
        },
        ancestors: vec![],
    };
    let ended = serde_json::to_string(&ended).expect("encode the pin");
    let row = sup.store.session("s1").await.unwrap().unwrap();
    assert!(
        sup.store
            .admit_pinned_conversation(&row, None, "before", &ended, 0, None)
            .await
            .unwrap(),
        "premise: the earlier conversation and its pin are recorded"
    );
    let agent = ProcessIdentity {
        pid: 900_120,
        start: 7,
    };
    let mut chain = chain_below_host(agent, &socket);
    chain[0].argv = Some(
        ["farhelm", "internal", "hook", "--vendor", "claude"]
            .map(|word| word.as_bytes().to_vec())
            .into(),
    );
    drop_report_from(farhelm_proto::ReportVendor::Claude, &state, &chain);

    assert_eq!(
        sup.apply_report_files(&[entry], true).await,
        Disposition::Settled
    );
    assert!(!report_waits(&state).await);
    let row = sup.store.session("s1").await.unwrap().unwrap();
    assert_eq!(
        row.captured_conversation.as_deref(),
        Some(TEST_CONVERSATION)
    );
    let pin = sup.store.report_pin("s1").await.unwrap().expect("a pin");
    let pin: ReportPin = serde_json::from_str(&pin).expect("decode the pin");
    assert_eq!(pin.process, agent);
}

/// A chain that stops at the agent is enough while the session still has its
/// terminal, which knows the agent's process itself.
///
/// Why: refusing such a chain is a loss accepted only for a session that lost
/// its terminal. Requiring the host in every chain would extend it to every
/// session whose hook could not see that far up.
/// Spec: `s1` is published with its host, and a report's chain ends at the
/// host's child. A pass settles it and the conversation is recorded.
#[farhelm_testtrace::test]
async fn a_chain_without_the_host_is_enough_while_the_terminal_is_published() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let (entry, test_host) = reporting_host(&sup).await;
    let agent = ProcessIdentity::read(test_host.child_pid()).expect("the running agent");
    let mut links = chain_below_host(agent, test_host.socket());
    links.pop();
    drop_goose_report(&state, &links);

    assert_eq!(
        sup.apply_report_files(&[entry], true).await,
        Disposition::Settled
    );
    assert!(!report_waits(&state).await);
    let row = sup.store.session("s1").await.unwrap().unwrap();
    assert_eq!(
        row.captured_conversation.as_deref(),
        Some(TEST_CONVERSATION)
    );
}

/// Replacing several sessions no longer refuses one that lost its terminal
/// because of a report that can't be tied to its launch.
///
/// Why: Replace deletes the original only once all its reports are settled. A
/// report that waited for a terminal that never came therefore blocked it for
/// as long as the session existed, with an answer that told the user to try
/// again.
/// Spec: `s1` has no terminal, ended, and holds a report from another host's
/// agent. The Delete that Replace of several sends for it succeeds, and the
/// session is gone.
#[farhelm_testtrace::test]
async fn bulk_replace_takes_a_session_whose_report_lost_its_terminal() {
    let state = StateDir::new();
    let (sup, _entry, _socket) = session_without_terminal(&state, RecordedSocket::InRow).await;
    let agent = ProcessIdentity {
        pid: 900_120,
        start: 7,
    };
    drop_goose_report(&state, &chain_below_host(agent, &socket_in_state(&state)));
    assert!(report_waits(&state).await, "premise: the report waits");
    let reply = control_reply(
        &sup,
        ControlMsg::DeleteSession {
            expected_agent_instance: None,
            force_damaged_records: false,
            req_id: 1,
            session_id: "s1".into(),
            bulk_replace: true,
            guard: farhelm_proto::DeleteGuard::NothingAlive,
            refuse_if_agent_request_in_flight: false,
        },
    )
    .await;
    assert!(
        matches!(reply, ControlMsg::SessionDeleted { .. }),
        "{reply:?}"
    );
    assert!(sup.store.session("s1").await.unwrap().is_none());
}

// ---- An agent's Replace, before launch and at removal (R-0RPAD) ----

/// Isolate the source's refusal from the machine's user manager.
/// These cases must refuse before they even get to the dummy launcher.
async fn replacement_supervisor(state: &StateDir) -> Arc<Supervisor> {
    Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        SupervisorTimeouts::default(),
        scopeless_seams(),
    )
    .await
    .unwrap()
}

/// Exercise admission through dispatch. Calling the guard directly
/// would bypass the source fence and the create's own error mapping.
fn replacement(id: &str, cwd: &str, guard: DeleteGuard) -> ControlMsg {
    ControlMsg::CreateSession {
        agent_replace: Some(farhelm_proto::AgentReplace {
            session_id: id.into(),
            guard,
            expected_launch: None,
        }),
        bulk_replace: None,
        extra_instructions: None,
        setup_persistent_hooks: false,
        synthetic_prompt: false,
        prompt: None,
        named_start: None,
        goal_consent: None,
        req_id: 1,
        inherit_agent: false,
        cwd: cwd.into(),
        launch: Some(farhelm_proto::SessionLaunch::plain_command("agent")),
        title: None,
        cols: 80,
        rows: 24,
        intent_key: None,
        confirm_yolo: false,
        github_checkout: None,
        key_lives_with_session: false,
        request_fingerprint: None,
    }
}

/// Reject mixed create requests before checking the source. The missing
/// source would give Conflict, which a keyed create would save for replay.
/// None of these malformed requests may spend a key or start a session.
#[farhelm_testtrace::test]
async fn agent_replace_refuses_incompatible_create_fields_before_admission() {
    let state = StateDir::new();
    let sup = replacement_supervisor(&state).await;
    let guard = DeleteGuard::Unconditional;
    let bulk = farhelm_proto::BulkReplace {
        session_id: "missing".into(),
        guard,
    };
    let checkout = checkout_fixture(state.path());
    let agent = named_test_launch();
    let named = farhelm_proto::NamedConversationStart {
        conversation: "target".into(),
        argv: IntegrationSnapshot::of(&agent)
            .filled_named_resume_argv("target")
            .unwrap(),
    };
    for (field, batch, key, fresh, resume) in [
        ("bulk_replace", Some(bulk), None, None, None),
        ("intent_key", None, Some("retry".into()), None, None),
        ("github_checkout", None, None, Some(checkout), None),
        ("named_start", None, None, None, Some(named)),
    ] {
        let mut request = replacement("missing", state.path().to_str().unwrap(), guard);
        let ControlMsg::CreateSession {
            bulk_replace,
            intent_key,
            github_checkout,
            named_start,
            launch,
            ..
        } = &mut request
        else {
            unreachable!()
        };
        *bulk_replace = batch;
        *intent_key = key;
        *github_checkout = fresh;
        *named_start = resume;
        *launch = Some(agent.clone());
        let reply = control_reply(&sup, request).await;
        let ControlMsg::Error { kind, message, .. } = reply else {
            panic!("{field}: {reply:?}");
        };
        assert_eq!(kind, ErrorKind::InvalidRequest, "{field}: {message}");
        assert!(message.contains("An agent's Replace"), "{field}: {message}");
        assert!(sup.sessions.lock().await.is_empty(), "{field}");
        assert!(
            sup.store.known_session_ids().await.unwrap().is_empty(),
            "{field}"
        );
        assert!(
            sup.store.reservation("retry").await.unwrap().is_none(),
            "{field}"
        );
    }
}

/// A refusal that still published a session, or kept a new row for
/// cleanup, would leave two agents sharing a checkout. Check both maps
/// and the original row, even where the original has no live program.
async fn replacement_refused(
    sup: &Arc<Supervisor>,
    id: &str,
    guard: DeleteGuard,
    kind: ErrorKind,
    why: &str,
) {
    let before = sup.store.known_session_ids().await.unwrap();
    let row = sup.store.session(id).await.unwrap().unwrap();
    let entry = sup.sessions.lock().await[id].clone();
    let reply = control_reply(sup, replacement(id, &row.cwd, guard)).await;
    assert!(
        matches!(&reply, ControlMsg::Error { kind: actual, message, .. }
        if *actual == kind && message.contains("No replacement was started.") && message.contains(why)),
        "{guard:?}: {reply:?}"
    );
    assert_eq!(sup.store.known_session_ids().await.unwrap(), before);
    assert_eq!(sup.store.session(id).await.unwrap().unwrap(), row);
    let sessions = sup.sessions.lock().await;
    assert_eq!(sessions.len(), before.len());
    assert!(Arc::ptr_eq(&entry, &sessions[id]));
}

/// Publish an old session as a reload would. Only its outcome and
/// terminal matter to these preflights. No ticker updates the row.
async fn publish_source(sup: &Supervisor, id: &str, socket: &Path, mut entry: SessionEntry) {
    entry.info.id = id.into();
    let mut row = host_row(id, socket);
    row.outcome = entry.run.outcome.lock().unwrap().clone();
    if row.outcome == LastOutcome::Launching {
        row.terminal_address.clear();
    }
    sup.store.insert_session(row, None).await.unwrap();
    sup.sessions.lock().await.insert(id.into(), Arc::new(entry));
}

/// Launching remains inconclusive with a startup placeholder. A guard
/// covering everything still cannot authorize settling the old launch
/// before a replacement exists. Check this before even the run-id guard.
#[farhelm_testtrace::test]
async fn agent_replace_refuses_an_unconfirmed_launch_under_every_guard() {
    for placeholder in [false, true] {
        let state = StateDir::new();
        let sup = replacement_supervisor(&state).await;
        let socket = socket_in_state(&state);
        let host = placeholder
            .then(|| HostTerminal::unavailable(&socket, crate::hosts::Unavailability::Busy, None));
        assert_eq!(
            host.as_ref()
                .is_some_and(HostTerminal::is_startup_placeholder),
            placeholder
        );
        let (_child, starter) = super::direct_agents::running_first_stage();
        record_s1_at(&state, 0, &socket, starter);
        publish_source(
            &sup,
            "s1",
            &socket,
            entry_with(host, LastOutcome::Launching),
        )
        .await;
        for guard in [
            DeleteGuard::Unconditional,
            DeleteGuard::NoTabs,
            DeleteGuard::AgentEnded,
            DeleteGuard::NothingAlive,
            DeleteGuard::FailedRun {
                run: farhelm_proto::FailedRun::Unknown,
                refuse_if_tabs_open: false,
            },
        ] {
            assert_eq!(starter.is_running(), Ok(true));
            replacement_refused(&sup, "s1", guard, ErrorKind::Conflict, "never confirmed").await;
            assert_eq!(starter.is_running(), Ok(true));
        }
    }
}

/// A tab can still be starting after the main program ended. Delete
/// would fence its starter. Even explicit stop consent on Replace must
/// leave the starter and its record for the original session.
#[farhelm_testtrace::test]
async fn agent_replace_leaves_a_running_tab_starter_alone() {
    let state = StateDir::new();
    let sup = replacement_supervisor(&state).await;
    let (_child, starter) = super::direct_agents::running_first_stage();
    let record = super::super::host_launch::LaunchHostRecord {
        socket: crate::hosts::HostName::random().unwrap(),
        starter,
    }
    .encode();
    let path = crate::launch::tab_host_record_path(state.path(), "s1", "t1");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, &record).unwrap();
    publish_source(
        &sup,
        "s1",
        &socket_in_state(&state),
        entry_with(
            None,
            LastOutcome::Exited {
                exit_code: Some(0),
                annotation: None,
            },
        ),
    )
    .await;
    for guard in [DeleteGuard::NothingAlive, DeleteGuard::Unconditional] {
        assert_eq!(starter.is_running(), Ok(true));
        // A failed attempt to terminate the starter also mentions a startup
        // process. Require the refusal that precedes any attempt to signal it.
        replacement_refused(
            &sup,
            "s1",
            guard,
            ErrorKind::Conflict,
            "A startup process for the original session is still running.",
        )
        .await;
        assert_eq!(starter.is_running(), Ok(true));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), record);
    }
}

/// With both requests still waiting for their answers, neither may
/// wait for the other to give up its fence or start a second session.
#[farhelm_testtrace::test]
async fn crossed_agent_replacements_start_nothing() {
    let state = StateDir::new();
    let sup = replacement_supervisor(&state).await;
    for id in ["s1", "s2"] {
        publish_source(
            &sup,
            id,
            &socket_in_state(&state),
            entry_with(None, LastOutcome::Running),
        )
        .await;
    }
    let _first = sup.agent_request_locks.claim("s1").await;
    let _second = sup.agent_request_locks.claim("s2").await;
    let check = |id| {
        replacement_refused(
            &sup,
            id,
            DeleteGuard::Unconditional,
            ErrorKind::Conflict,
            "command in flight",
        )
    };
    tokio::join!(check("s2"), check("s1"));
}

/// Direct agents use a separate record format and settlement path.
/// Neither can bypass the check for a running first stage.
#[farhelm_testtrace::test]
async fn agent_replace_leaves_a_direct_agents_starter_alone() {
    let state = StateDir::new();
    let sup = replacement_supervisor(&state).await;
    let (_child, starter) = super::direct_agents::running_first_stage();
    let record = super::super::direct_agents::AgentLaunchRecord {
        socket: crate::hosts::HostName::random().unwrap(),
        starter,
    }
    .encode();
    let artifacts = LaunchArtifacts::for_launch(state.path(), "s1", 1);
    std::fs::create_dir_all(artifacts.host().parent().unwrap()).unwrap();
    std::fs::write(artifacts.host(), &record).unwrap();
    publish_source(
        &sup,
        "s1",
        &socket_in_state(&state),
        entry_with(None, LastOutcome::Running),
    )
    .await;
    assert_eq!(starter.is_running(), Ok(true));
    replacement_refused(
        &sup,
        "s1",
        DeleteGuard::Unconditional,
        ErrorKind::Conflict,
        "A startup process for the original session is still running.",
    )
    .await;
    assert_eq!(starter.is_running(), Ok(true));
    assert_eq!(std::fs::read_to_string(artifacts.host()).unwrap(), record);
}

/// A tab opened since the card needs new consent. Refusing only at
/// removal would strand the new agent alongside the user's shell.
#[farhelm_testtrace::test]
async fn agent_replace_checks_tabs_before_creating() {
    let state = StateDir::new();
    let sup = replacement_supervisor(&state).await;
    let entry = entry_with(
        None,
        LastOutcome::Exited {
            exit_code: Some(0),
            annotation: None,
        },
    );
    let guard = DeleteGuard::for_session(&crate::service::status::entry_info(&entry));
    assert_eq!(guard, DeleteGuard::NothingAlive);
    let (host, tab) = adopt_test_host(None).await;
    add_test_tab(&entry, host);
    publish_source(&sup, "s1", &socket_in_state(&state), entry).await;
    assert!(runs(tab.child_pid()));
    replacement_refused(&sup, "s1", guard, ErrorKind::Conflict, "terminal tab open").await;
    assert!(runs(tab.child_pid()));
}

/// Stop consent grants neither force-delete nor permission to ignore
/// a formerly adopted terminal whose process can no longer be found.
#[farhelm_testtrace::test]
async fn agent_replace_requires_readable_records_and_identifiable_processes() {
    let state = StateDir::new();
    let sup = replacement_supervisor(&state).await;
    let socket = socket_in_state(&state);
    publish_source(&sup, "s1", &socket, entry_with(None, LastOutcome::Running)).await;
    let path = crate::launch::tab_host_record_path(state.path(), "s1", "t1");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "damaged").unwrap();
    replacement_refused(
        &sup,
        "s1",
        DeleteGuard::Unconditional,
        ErrorKind::DeleteNeedsForce,
        "saved launch record",
    )
    .await;
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "damaged");
    std::fs::remove_file(path).unwrap();
    let lost = HostTerminal::unnamed_at_for_test(&socket, crate::hosts::Unavailability::Busy);
    assert!(!lost.is_startup_placeholder() && lost.adopted_process().is_none());
    sup.sessions.lock().await.insert(
        "s1".into(),
        Arc::new(entry_with(Some(lost), LastOutcome::Running)),
    );
    replacement_refused(
        &sup,
        "s1",
        DeleteGuard::Unconditional,
        ErrorKind::Conflict,
        "main terminal cannot be read",
    )
    .await;
}

/// The launch check can pass on a cached answer after the manager
/// dies. Even unconditional Replace needs Delete's later scope listing,
/// and viewers must not wait for a deletion during that listing.
#[farhelm_testtrace::test]
async fn agent_replace_checks_scopes_without_marking_the_session_for_deletion() {
    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let source = id.clone();
    // The listing runs inside prepare_teardown. Once the reply arrives
    // the guards and any mistaken deletion mark would already be gone.
    let owner = Arc::new(std::sync::OnceLock::<std::sync::Weak<Supervisor>>::new());
    let at_list = owner.clone();
    let scopes = crate::scope::ScopeManager::fake_dead_after_probe(Arc::new(move |op| {
        if matches!(op, crate::scope::ScopeOp::List(_)) {
            let sup = at_list.get().unwrap().upgrade().unwrap();
            assert!(sup.agent_request_locks.claimed_for_test(&source));
            assert!(sup.lifecycle_locks.claimed_for_test(&source));
            assert!(sup.deletes_in_progress.lock().unwrap().is_empty());
        }
    }));
    let sup = Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        SupervisorTimeouts::default(),
        SupervisorSeams {
            scopes: Arc::new(scopes),
            ..host_seams()
        },
    )
    .await
    .unwrap();
    owner.set(Arc::downgrade(&sup)).unwrap();
    publish_source(
        &sup,
        &id,
        &socket_in_state(&state),
        entry_with(None, LastOutcome::Running),
    )
    .await;
    assert_eq!(sup.seams.scopes.require().await, Ok(true));
    replacement_refused(
        &sup,
        &id,
        DeleteGuard::Unconditional,
        ErrorKind::Conflict,
        "couldn't list the groups",
    )
    .await;
    assert!(!sup.agent_request_locks.claimed_for_test(&id));
    assert!(!sup.lifecycle_locks.claimed_for_test(&id));
}

/// Restart with can invalidate a copy independently of what Delete may
/// stop. Send a stale launch at each boundary, then the current one to
/// prove the unconditional guard would otherwise let both requests pass.
/// Even a matching launch must still pass the agent fence at removal.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn agent_replace_checks_the_copied_launch_before_creation_and_removal() {
    let state = StateDir::new();
    let (sup, id, original) = session_for_stop(&state).await;
    let row = sup.store.session(&id).await.unwrap().unwrap();
    let stale = SessionLaunch::plain_command("earlier command");
    assert_ne!(stale, row.launch);
    let source = |expected: &SessionLaunch| farhelm_proto::AgentReplace {
        session_id: id.clone(),
        guard: DeleteGuard::Unconditional,
        expected_launch: Some(Box::new(expected.clone())),
    };
    let create = |expected: &SessionLaunch| {
        let mut request = replacement(&id, &row.cwd, DeleteGuard::Unconditional);
        let ControlMsg::CreateSession {
            agent_replace,
            launch,
            ..
        } = &mut request
        else {
            unreachable!()
        };
        *agent_replace = Some(source(expected));
        *launch = Some(expected.clone());
        request
    };
    let remove = |expected: &SessionLaunch| ControlMsg::DeleteReplacedSession {
        req_id: 2,
        source: source(expected),
    };
    let changed = |reply: ControlMsg| {
        let ControlMsg::Error { kind, message, .. } = reply else {
            panic!("{reply:?}")
        };
        assert_eq!(kind, ErrorKind::Conflict, "{message}");
        assert!(message.contains("launch changed"), "{message}");
        message
    };

    let before = sup.store.known_session_ids().await.unwrap();
    let message = changed(control_reply(&sup, create(&stale)).await);
    assert!(message.contains("No replacement was started."), "{message}");
    assert_eq!(sup.store.known_session_ids().await.unwrap(), before);
    assert_eq!(sup.sessions.lock().await.len(), 1);
    assert_eq!(sup.store.session(&id).await.unwrap().unwrap(), row);
    assert!(matches!(original.liveness(), Liveness::Running { .. }));

    let reply = control_reply(&sup, create(&row.launch)).await;
    let ControlMsg::SessionCreated { session, .. } = reply else {
        panic!("{reply:?}")
    };
    assert_ne!(session.id, id);
    let new_host = own_agent_host(&sup, &session.id, 0).await;
    assert!(matches!(new_host.liveness(), Liveness::Running { .. }));
    let message = changed(control_reply(&sup, remove(&stale)).await);
    assert!(
        !message.contains("No replacement was started."),
        "{message}"
    );
    assert_eq!(sup.store.session(&id).await.unwrap().unwrap(), row);
    assert!(sup.store.session(&session.id).await.unwrap().is_some());
    assert!(matches!(original.liveness(), Liveness::Running { .. }));
    assert!(matches!(new_host.liveness(), Liveness::Running { .. }));

    let fence = sup.agent_request_locks.claim(&id).await;
    let busy = control_reply(&sup, remove(&row.launch)).await;
    assert!(
        matches!(&busy, ControlMsg::Error { kind: ErrorKind::Conflict, message, .. }
            if message.contains("command in flight")),
        "{busy:?}"
    );
    drop(fence);
    let deleted = control_reply(&sup, remove(&row.launch)).await;
    assert!(
        matches!(deleted, ControlMsg::SessionDeleted { .. }),
        "{deleted:?}"
    );
    assert!(sup.store.session(&id).await.unwrap().is_none());
    assert!(matches!(new_host.liveness(), Liveness::Running { .. }));
}

/// A live host with a pinned identity can still be ended after losing
/// its connection. Exercise the two requests separately so the create
/// cannot quietly stop it, and the removal has to reclaim the fence.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn agent_replace_can_remove_an_unresponsive_adopted_host() {
    let state = StateDir::new();
    let (sup, id, host) = session_for_stop(&state).await;
    let adopted = host.adopted_process().unwrap();
    assert_ne!(adopted.pid, std::process::id());
    let _cleanup = KillHostOnDrop(adopted);
    host.abort();
    let lost = host.unavailable_again(crate::hosts::Unavailability::Busy, None);
    assert_eq!(lost.adopted_process(), Some(adopted));
    assert!(matches!(lost.liveness(), Liveness::Unavailable { .. }));
    let child = lost.leftover_child_root().unwrap().unwrap();
    assert!(runs(child.0));
    let entry = sup.sessions.lock().await[&id].clone();
    let source = Arc::new(with_terminal(&entry, Some(lost)));
    sup.sessions.lock().await.insert(id.clone(), source.clone());
    assert_eq!(adopted.is_running(), Ok(true));
    let guard = DeleteGuard::Unconditional;
    let reply = control_reply(&sup, replacement(&id, &entry.info.cwd, guard)).await;
    let ControlMsg::SessionCreated { session, .. } = reply else {
        panic!("{reply:?}")
    };
    assert_ne!(session.id, id);
    assert!(Arc::ptr_eq(&source, &sup.sessions.lock().await[&id]));
    assert_eq!(adopted.is_running(), Ok(true));
    assert!(runs(child.0));
    let new_host = own_agent_host(&sup, &session.id, 0).await;
    let deleted = control_reply(
        &sup,
        ControlMsg::DeleteReplacedSession {
            req_id: 2,
            source: farhelm_proto::AgentReplace {
                session_id: id.clone(),
                guard,
                expected_launch: None,
            },
        },
    )
    .await;
    assert!(
        matches!(deleted, ControlMsg::SessionDeleted { .. }),
        "{deleted:?}"
    );
    assert_eq!(adopted.is_running(), Ok(false));
    assert!(!runs(child.0));
    assert!(sup.store.session(&id).await.unwrap().is_none());
    assert!(matches!(new_host.liveness(), Liveness::Running { .. }));
}

/// A live main terminal for tests that stop it and close real tabs. A real
/// host can confirm its own shutdown. The stand-ins have the test runner's
/// process identity.
async fn session_for_stop(state: &StateDir) -> (Arc<Supervisor>, String, HostTerminal) {
    let sup = Supervisor::new_with_seams(
        state.path(),
        long_lived_launcher(state),
        SupervisorTimeouts::default(),
        scopeless_seams(),
    )
    .await
    .unwrap();
    let session = sup
        .create_session_without_overrides(
            state.path().to_str().unwrap(),
            "agent",
            None,
            80,
            24,
            None,
        )
        .await
        .unwrap();
    let id = session.id;
    let host = own_agent_host(&sup, &id, 0).await;
    assert!(matches!(host.liveness(), Liveness::Running { .. }));
    (sup, id, host)
}

/// The replacement already exists by the time Delete runs. Closing the
/// tab shown at admission must not strand the source beside it. A tab
/// the user didn't agree to stop must still block that same Delete.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn bulk_replace_finishes_when_the_last_tab_closed_after_admission() {
    use crate::service::status::entry_info;
    use farhelm_proto::DeleteGuard;

    let state = StateDir::new();
    let (sup, id, host) = session_for_stop(&state).await;
    let stopped = control_reply(
        &sup,
        ControlMsg::StopSession {
            expected_agent: farhelm_proto::AgentTarget::Exact(None),
            failed_run: None,
            req_id: 1,
            session_id: id.clone(),
            refuse_if_tabs_open: true,
            refuse_if_agent_running: false,
            refuse_if_working: false,
        },
    )
    .await;
    assert!(
        matches!(stopped, ControlMsg::SessionStopped { .. }),
        "{stopped:?}"
    );
    wait_for(&host, "the agent exit", |host| {
        matches!(host.liveness(), Liveness::Exited { .. })
    })
    .await;
    let entry = sup.sessions.lock().await[&id].clone();
    let before_tab = DeleteGuard::for_session(&entry_info(&entry));
    assert_eq!(before_tab, DeleteGuard::NothingAlive);
    let tab = sup.open_tab(&id).await.unwrap();
    let shown = entry_info(&entry);
    let with_tab = DeleteGuard::for_session(&shown);
    assert_eq!(with_tab, DeleteGuard::AgentEnded);
    assert_eq!(shown.bulk_replace_refusal(Some(with_tab)), None);
    {
        let _lifecycle = sup.lifecycle_locks.claim(&id).await;
        sup.check_bulk_replace(&entry, Some(with_tab))
            .await
            .expect("eligible at admission");
    }
    let delete = |guard: DeleteGuard| {
        control_reply(
            &sup,
            ControlMsg::DeleteSession {
                expected_agent_instance: None,
                force_damaged_records: false,
                req_id: 2,
                session_id: id.clone(),
                bulk_replace: true,
                guard,
                refuse_if_agent_request_in_flight: false,
            },
        )
    };
    let blocked = refusal(delete(before_tab).await, "the tab opened after the press");
    assert!(blocked.contains("1 terminal tab open"), "{blocked}");

    sup.close_tab(&id, &tab.id).await.unwrap();
    let now = entry_info(&entry);
    assert_eq!(DeleteGuard::for_session(&now), before_tab);
    assert!(
        now.bulk_replace_refusal(Some(with_tab)).is_some(),
        "a new create would be refused"
    );
    let deleted = delete(with_tab).await;
    assert!(
        matches!(deleted, ControlMsg::SessionDeleted { .. }),
        "{deleted:?}"
    );
    assert!(sup.store.session(&id).await.unwrap().is_none());
    assert!(!sup.sessions.lock().await.contains_key(&id));
}

/// A Stop sent from an idle row can reach the host after the agent starts
/// working. Refuse before recording intent or signalling it, even when
/// closing tabs was authorized. The working check is independent of that
/// consent and of the stricter check for an agent shown as ended. Once
/// idle, the same request must stop the agent and close the tab.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn unconfirmed_stop_rechecks_terminal_work() {
    use crate::agent_kind::screen_reader::ScreenState;
    use crate::service::status::entry_info;

    let state = StateDir::new();
    let (sup, id, host) = session_for_stop(&state).await;
    let entry = sup.sessions.lock().await[&id].clone();
    let tab = sup.open_tab(&id).await.unwrap();
    let shell = sup.tab_host_for_test(&id, &tab.id).await.unwrap();
    assert!(matches!(shell.liveness(), Liveness::Running { .. }));
    // No sampler runs in this fixture. Supply the settled screen reading
    // the user saw, then the one the host sees when Stop arrives.
    {
        let mut activity = entry.run.activity.lock().unwrap();
        activity.startup_provisional = false;
        activity.reading.state = ScreenState::Idle;
    }
    let shown = entry_info(&entry);
    assert_eq!(shown.status, SessionStatus::Idle);
    assert!(shown.tabs.iter().any(|shown| shown.id == tab.id));
    let stop = |req_id| ControlMsg::StopSession {
        expected_agent: farhelm_proto::AgentTarget::Exact(None),
        req_id,
        session_id: shown.id.clone(),
        failed_run: None,
        refuse_if_tabs_open: false,
        refuse_if_agent_running: false,
        refuse_if_working: true,
    };

    entry.run.activity.lock().unwrap().reading.state = ScreenState::Working;
    assert_eq!(entry_info(&entry).status, SessionStatus::Running);
    let reply = control_reply(&sup, stop(1)).await;
    assert!(
        matches!(&reply, ControlMsg::Error { kind: ErrorKind::Conflict, message, .. }
            if message.contains("working")),
        "{reply:?}"
    );
    assert!(matches!(host.liveness(), Liveness::Running { .. }));
    assert!(matches!(shell.liveness(), Liveness::Running { .. }));
    assert!(
        entry_info(&entry)
            .tabs
            .iter()
            .any(|shown| shown.id == tab.id)
    );
    assert_eq!(
        sup.store.session(&id).await.unwrap().unwrap().outcome,
        LastOutcome::Running,
        "no stop intent was recorded"
    );

    entry.run.activity.lock().unwrap().reading.state = ScreenState::Idle;
    assert_eq!(entry_info(&entry).status, SessionStatus::Idle);
    let reply = control_reply(&sup, stop(2)).await;
    assert!(
        matches!(reply, ControlMsg::SessionStopped { notice: None, .. }),
        "{reply:?}"
    );
    wait_for(&host, "the agent exit", |host| {
        matches!(host.liveness(), Liveness::Exited { .. })
    })
    .await;
    assert!(entry_info(&entry).tabs.is_empty());
    // Stop retains the main host to serve its last screen.
    let ended = host.shutdown().await;
    assert!(ended.as_ref().is_ok_and(|report| report.ended), "{ended:?}");
}

/// An idle agent can be restarted individually without a question. If it
/// came back while waiting for a bulk Restart, it must keep running even
/// with the originally requested conversation still resumable.
#[farhelm_testtrace::test]
async fn bulk_restart_refuses_a_live_idle_agent() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    let (entry, _test_host) = reporting_host(&sup).await;
    sup.capture_pass(true).await;
    entry.run.activity.lock().unwrap().reading.state =
        crate::agent_kind::screen_reader::ScreenState::Idle;
    let info = crate::service::status::entry_info(&entry);
    assert_eq!(info.status, SessionStatus::Idle);
    assert_eq!(info.restart_offer, RestartOffer::Resume);
    let reply = control_reply(
        &sup,
        ControlMsg::RestartSession {
            expected_agent_instance: None,
            req_id: 1,
            session_id: "s1".into(),
            bulk: true,
            stop_if_running: false,
            with: None,
            named_start: None,
            goal_consent: None,
            extra_instructions: None,
            expected_launch: None,
            setup_persistent_hooks: Default::default(),
        },
    )
    .await;
    let message = refusal(reply, "the agent came back");
    assert!(message.contains("changed while it waited"), "{message}");
    assert_eq!(session_status(&entry).0, SessionStatus::Idle);
    assert_eq!(
        sup.store.session("s1").await.unwrap().unwrap().generation,
        0
    );
}

/// An orderly stop waits for a new host-backed session to hold its version,
/// by its child's pid, and not for one whose child has exited.
///
/// Why: a host-backed session's probe must not read as gone while its
/// child starts, or the wait ends early and an install can remove the
/// version the starting session needs. Spec: with the supervisor in the
/// versioned layout and a launch tracked against a running test host, the
/// wait runs out without a mark, runs out with a mark naming another
/// process, and settles with a mark naming the host's child; after the
/// child's exit, a launch with no mark settles at once.
#[farhelm_testtrace::test]
async fn the_hold_wait_waits_for_a_host_agents_child() {
    let state = StateDir::new();
    let program = state
        .path()
        .join("Farhelm.app/Contents/Versions/9.9.9/farhelm");
    let sup = Supervisor::new_with_exe(state.path(), program)
        .await
        .expect("supervisor");
    let (host, test_host) = adopt_test_host(None).await;
    let child = test_host.child_pid();
    let spec = crate::launch::spec_path_for_launch(state.path(), "s", 0);
    let held = crate::session_hold::held_mark_path(&spec);
    std::fs::create_dir_all(spec.parent().unwrap()).expect("launch dir");
    let short = Duration::from_millis(300);

    sup.track_pending_hold("s", 0, &spec, host.clone());
    assert!(
        !sup.wait_for_pending_holds(short).await,
        "no mark yet: the wait runs out"
    );
    std::fs::write(&held, format!("{}\n", child + 1)).expect("a stale mark");
    sup.track_pending_hold("s", 0, &spec, host.clone());
    assert!(
        !sup.wait_for_pending_holds(short).await,
        "a mark naming another process does not count"
    );
    std::fs::write(&held, format!("{child}\n")).expect("the child's mark");
    sup.track_pending_hold("s", 0, &spec, host.clone());
    assert!(
        sup.wait_for_pending_holds(PENDING_HOLD_WAIT).await,
        "the child's own mark settles it"
    );

    std::fs::remove_file(&held).expect("clear the mark");
    test_host.exit(0);
    wait_for(&host, "the exit", |host| host.child_root().is_none()).await;
    sup.track_pending_hold("s", 0, &spec, host.clone());
    assert!(
        sup.wait_for_pending_holds(PENDING_HOLD_WAIT).await,
        "an exited child needs no wait"
    );
}

/// A prompt to a host-backed agent is gated on the emulator's bracketed
/// paste mode and arrives as one bracketed paste followed by the submit.
///
/// Why: without paste mode the program would read the prompt's newlines as
/// submits; and the program reads its own terminal modes from the
/// supervisor's emulator. Spec: with paste mode off, the
/// prompt is refused and nothing reaches the host; once the program has
/// turned paste mode on, the host receives exactly the opening marker, the
/// prompt, the closing marker and Claude's submit key, in that order, for a
/// prompt whose paste fits one input and for one at the prompt cap, whose
/// paste is sent in two parts with the submit only after both.
#[farhelm_testtrace::test]
async fn a_prompt_to_a_host_agent_is_gated_on_its_paste_mode() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let (host, test_host) = adopt_test_host(None).await;
    let mut entry = entry_with(Some(host.clone()), LastOutcome::Running);
    entry.snapshot.kind = AgentKind::Claude;
    entry.info.agent_kind = AgentKind::Claude;
    entry.run.activity.lock().unwrap().reading.state =
        crate::agent_kind::screen_reader::ScreenState::Idle;
    sup.sessions
        .lock()
        .await
        .insert("s1".to_string(), Arc::new(entry));

    let refused = sup
        .prompt_session("s1", None, "first\nsecond")
        .await
        .expect_err("paste mode is off");
    assert!(
        format!("{refused:#}").contains("bracketed paste mode is off"),
        "{refused:#}"
    );
    assert_eq!(test_host.received(), b"");

    test_host.output(b"\x1b[?2004h");
    wait_for(&host, "paste mode", |host| host.modes().bracketed_paste).await;
    let mut expected = Vec::new();
    // One prompt whose paste fits one input, and one at the prompt cap,
    // whose paste (the markers included) takes two.
    let small = format!("first\n\t{}\nlast λ", "chunk ".repeat(100));
    let large = format!(
        "{}λ",
        "x".repeat(farhelm_proto::launcher::TEMPLATE_FIELDS_CAP - "λ".len())
    );
    assert!(
        large.len() + 12 > terminal_host::protocol::MAX_INPUT,
        "premise: the large paste does not fit one input"
    );
    for prompt in [small, large] {
        sup.prompt_session("s1", None, &prompt)
            .await
            .expect("the prompt is delivered");
        expected.extend_from_slice(b"\x1b[200~");
        expected.extend_from_slice(prompt.as_bytes());
        expected.extend_from_slice(b"\x1b[201~\r");
        assert_eq!(test_host.received(), expected);
    }
}

/// Send `message` through the control dispatcher and return its reply.
pub(super) async fn control_reply(sup: &Arc<Supervisor>, message: ControlMsg) -> ControlMsg {
    control_reply_within(sup, message, WAIT).await
}

/// [`control_reply`] for a request that may take up to `wait`, such as a
/// create whose cleanup runs out a bound of its own.
pub(super) async fn control_reply_within(
    sup: &Arc<Supervisor>,
    message: ControlMsg,
    wait: Duration,
) -> ControlMsg {
    let (tx, mut rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);
    let mut channels = ConnectionChannels::default();
    let mut tasks = tokio::task::JoinSet::new();
    handle_control(
        sup,
        message,
        ConnectionCtx {
            panics: &mpsc::channel(1).0,
            tx: &tx,
            priority: &tx,
            channels: &mut channels,
            tasks: &mut tasks,
        },
    )
    .await;
    let reply = tokio::time::timeout(wait, rx.recv())
        .await
        .expect("a reply in time")
        .expect("the reply channel is open");
    serde_json::from_slice(&reply.body).expect("a control reply")
}

/// A session `s1` whose agent terminal is a fresh test host, published and
/// stored as a host row, with its launch spec still unconsumed: the shape
/// of a launch whose login shell exited before it reached the agent.
async fn never_started_host_session(
    sup: &Arc<Supervisor>,
    state: &StateDir,
) -> (Arc<SessionEntry>, HostTerminal, TestHost) {
    let (entry, host, test_host) = host_entry().await;
    sup.store
        .insert_session(host_row("s1", test_host.socket()), None)
        .await
        .expect("insert the session's row");
    sup.sessions
        .lock()
        .await
        .insert("s1".to_string(), Arc::clone(&entry));
    let spec = crate::launch::LaunchArtifacts::for_launch(state.path(), "s1", 0)
        .spec()
        .to_path_buf();
    std::fs::create_dir_all(spec.parent().unwrap()).expect("launch dir");
    std::fs::write(&spec, b"{}").expect("an unconsumed launch spec");
    (entry, host, test_host)
}

/// A Stop that finds a host's child gone before the host has reported its
/// exit records a plain exit rather than a launch failure from a partial
/// screen, and the failure is classified once the record arrives.
///
/// Why: a host's probe says dead as soon as its child is reaped, while the
/// child's last output and its exit code arrive with the exit record. A
/// launch failure is durable and never revised, so one recorded from the
/// early probe would keep a screen missing the line that explains the
/// failure, and no code. Spec: with the child killed and nothing reported,
/// Stop succeeds after its bounded wait and stores a plain exit with no
/// code; once the host sends the complaint and exit status 1, an
/// observation offers the never-started error quoting the complaint and
/// the code, and the store takes it over the plain exit.
#[farhelm_testtrace::test]
async fn a_stop_before_the_exit_record_records_no_launch_failure() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let (entry, host, test_host) = never_started_host_session(&sup, &state).await;
    test_host.kill_child();
    assert!(
        host.child_root().is_none(),
        "premise: the root is withdrawn"
    );
    assert_eq!(
        host.evidence(),
        crate::hosts::HostEvidence::Owned {
            dead: false,
            exit_code: None
        },
        "premise: no exit record yet"
    );

    let reply = control_reply(
        &sup,
        ControlMsg::StopSession {
            expected_agent: farhelm_proto::AgentTarget::Exact(None),
            failed_run: None,
            req_id: 1,
            session_id: "s1".to_string(),
            refuse_if_tabs_open: false,
            refuse_if_agent_running: false,
            refuse_if_working: false,
        },
    )
    .await;
    assert!(
        matches!(reply, ControlMsg::SessionStopped { .. }),
        "{reply:?}"
    );
    let row = sup.store.session("s1").await.expect("read").expect("row");
    assert_eq!(
        row.outcome,
        LastOutcome::Exited {
            exit_code: None,
            annotation: None
        }
    );

    test_host.output(b"bash: .bashrc: line 3: oops\r\n");
    test_host.exit(1);
    wait_for(&host, "the exit record", |host| {
        matches!(host.liveness(), Liveness::Exited { .. })
    })
    .await;
    let observed = crate::service::status::observe_entry(&sup, &entry)
        .await
        .expect("observe");
    let transition = observed.transition.expect("the launch failure");
    sup.record("s1", &entry, transition)
        .await
        .expect("record the failure");
    let row = sup.store.session("s1").await.expect("read").expect("row");
    let LastOutcome::Error { detail } = row.outcome else {
        panic!(
            "the launch failure replaces the plain exit: {:?}",
            row.outcome
        );
    };
    assert!(detail.contains("exited (code 1)"), "{detail}");
    assert!(detail.ends_with("bash: .bashrc: line 3: oops"), "{detail}");
}

/// A Stop that finds a host's child gone classifies the launch from the
/// final screen and code when the host's exit record arrives while it runs.
///
/// Why: when the record arrives in time, Stop must record the launch
/// failure itself, complete. Whether Stop's probe saw the child before or
/// after the record depends on scheduling; either way the outcome must be
/// the complete error. That the wait itself holds until the record arrives
/// is pinned by
/// `a_host_terminal_holds_its_final_state_only_once_its_exit_record_arrives`.
/// Spec: with the child killed and the host then sending the complaint and
/// exit status 1 while Stop runs, Stop stores the never-started error
/// quoting the complaint, with the code.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_stop_classifies_a_host_launch_from_its_exit_record() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let (_entry, _host, test_host) = never_started_host_session(&sup, &state).await;
    test_host.kill_child();

    let stop = tokio::spawn({
        let sup = Arc::clone(&sup);
        async move {
            control_reply(
                &sup,
                ControlMsg::StopSession {
                    expected_agent: farhelm_proto::AgentTarget::Exact(None),
                    failed_run: None,
                    req_id: 1,
                    session_id: "s1".to_string(),
                    refuse_if_tabs_open: false,
                    refuse_if_agent_running: false,
                    refuse_if_working: false,
                },
            )
            .await
        }
    });
    test_host.output(b"bash: .bashrc: line 3: oops\r\n");
    test_host.exit(1);
    let reply = stop.await.expect("the stop task");
    assert!(
        matches!(reply, ControlMsg::SessionStopped { .. }),
        "{reply:?}"
    );
    let row = sup.store.session("s1").await.expect("read").expect("row");
    let LastOutcome::Error { detail } = row.outcome else {
        panic!("Stop records the launch failure: {:?}", row.outcome);
    };
    assert!(detail.contains("exited (code 1)"), "{detail}");
    assert!(detail.ends_with("bash: .bashrc: line 3: oops"), "{detail}");
}

/// Poll `future` once, saying whether it is still pending, so that a test
/// can show a wait is waiting without a delay to wait it out. The test
/// task's waker is registered, so awaiting the future later goes on from
/// there.
async fn pending_once<F: std::future::Future + Unpin>(future: &mut F) -> bool {
    std::future::poll_fn(|cx| {
        std::task::Poll::Ready(std::pin::Pin::new(&mut *future).poll(cx).is_pending())
    })
    .await
}

/// A host terminal holds its final state only once the host's exit record
/// has arrived, and a wait for it waits until then.
///
/// Why: Stop classifies a launch that never started only from a terminal
/// holding its final state (`HostTerminal::holds_final_state`); a host's probe
/// says dead as soon as the child is gone, before the output it left and
/// its exit code have arrived. Spec: with the child killed and nothing
/// reported, the probe says dead; a short wait ends without the final
/// state; a longer one is still pending, and completes holding it once the
/// host sends the child's last words and its exit status, which the screen
/// then shows.
#[farhelm_testtrace::test]
async fn a_host_terminal_holds_its_final_state_only_once_its_exit_record_arrives() {
    let (host, test_host) = adopt_test_host(None).await;
    test_host.kill_child();
    let terminal = host.clone();
    assert!(
        matches!(
            host.probe(),
            Ok(crate::terminal_process::TerminalProbe::Dead)
        ),
        "premise: the probe says dead"
    );
    assert!(
        !terminal.holds_final_state(Duration::from_millis(200)).await,
        "no record: the bound passes without the final state"
    );

    let mut wait = Box::pin(terminal.holds_final_state(WAIT));
    assert!(pending_once(&mut wait).await, "waiting for the record");
    test_host.output(b"bash: .bashrc: line 3: oops\r\n");
    test_host.exit(1);
    assert!(
        tokio::time::timeout(WAIT, wait)
            .await
            .expect("the wait ends once the record arrives"),
        "the record gives the final state"
    );
    assert!(host.screen_tail(4096).contains("oops"));
}

/// A Stop that finds a host's child gone records the launch shim's own
/// failure report at once, without waiting for the host's exit record.
///
/// Why: the shim writes its report before the child ends and the report
/// quotes no screen, so nothing about it needs the record; and if the host
/// became unreadable while Stop waited, nothing would ever read the report
/// for this launch again (an unreadable host is not observed). Spec: with
/// the shim's report on disk, the child killed and no exit record, Stop
/// stores the launch's error with the report's text. (Not asserted, since
/// it is a timing on a shared machine: Stop reads the report before it
/// would wait for the record, so it returns without the wait.)
#[farhelm_testtrace::test]
async fn a_stop_before_the_exit_record_still_records_the_shims_report() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let (_entry, host, test_host) = never_started_host_session(&sup, &state).await;
    let report = crate::launch::LaunchArtifacts::for_launch(state.path(), "s1", 0)
        .status()
        .to_path_buf();
    std::fs::write(&report, "exec failed: no such file").expect("the shim's report");
    test_host.kill_child();
    assert!(
        host.child_root().is_none(),
        "premise: the root is withdrawn"
    );
    assert_eq!(
        host.evidence(),
        crate::hosts::HostEvidence::Owned {
            dead: false,
            exit_code: None
        },
        "premise: no exit record yet"
    );

    let reply = control_reply(
        &sup,
        ControlMsg::StopSession {
            expected_agent: farhelm_proto::AgentTarget::Exact(None),
            failed_run: None,
            req_id: 1,
            session_id: "s1".to_string(),
            refuse_if_tabs_open: false,
            refuse_if_agent_running: false,
            refuse_if_working: false,
        },
    )
    .await;
    assert!(
        matches!(reply, ControlMsg::SessionStopped { .. }),
        "{reply:?}"
    );
    let row = sup.store.session("s1").await.expect("read").expect("row");
    assert_eq!(
        row.outcome,
        LastOutcome::Error {
            detail: "exec failed: no such file".to_string()
        }
    );
}

/// A Restart of a session with no terminal whose row says its agent was
/// started in a host relaunches it in a new host.
///
/// Why: a relaunch keeps the row's kind, and a host row with no terminal
/// (its host was found gone, or a create was kept as a launching record)
/// must come back from a failed relaunch as the host row it was, its
/// address still read as a host's socket. Spec: with a
/// resumable session's row turned into a host row naming socket `ABCDEFGH`
/// and its entry holding no terminal (the host its create started ended,
/// no socket left), under a supervisor whose host starts
/// are refused from then on, a consented Restart fails starting the
/// session's terminal host definitively: the row is still a host
/// row with `terminal_address` `ABCDEFGH` and its earlier outcome, at the next
/// generation, and the failed launch left no launch spec or host record
/// behind.
#[farhelm_testtrace::test]
async fn a_terminal_less_host_row_restarts_in_a_new_host() {
    let state = StateDir::new();
    let (program, starts) = refusable_host_program(&state);
    let sup = Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        SupervisorTimeouts::default(),
        SupervisorSeams {
            host_program: Some(program),
            ..host_seams()
        },
    )
    .await
    .expect("supervisor");
    let created = create_resumable_session(&sup, "/tmp", "sleep 300").await;
    starts.refuse();
    let id = created.id.clone();
    // End the host the create started, so that the session really has no
    // terminal, rather than a live host of its own beside the Restart.
    let Some(created_host) = sup
        .sessions
        .lock()
        .await
        .get(&id)
        .and_then(|entry| entry.terminal.clone())
    else {
        panic!("premise: the create started its agent in a host");
    };
    let ended = created_host.shutdown().await;
    assert!(
        ended.as_ref().is_ok_and(|report| report.ended) && host_sockets(state.path()).is_empty(),
        "premise: the created host ended and left no socket: {ended:?}"
    );
    sup.store
        .set_terminal_for_test(&id, crate::store::TerminalKind::Host, "ABCDEFGH")
        .await
        .expect("make the row a host row");
    sup.forget_agent_terminal_for_test(&id)
        .await
        .expect("leave the session with no terminal");
    let before = sup.store.session(&id).await.expect("read").expect("row");

    let failed = sup
        .restart_session(&id, true, None, None)
        .await
        .expect_err("no host can start once the program refuses");
    let failed = format!("{failed:#}");
    assert!(failed.contains("terminal host"), "{failed}");
    let after = sup.store.session(&id).await.expect("read").expect("row");
    // Recovery rebuilds the old run. It has no startup to silence.
    let restored = sup.sessions.lock().await[&id].clone();
    assert!(!restored.run.activity.lock().unwrap().restart_settling);
    assert_eq!(
        (
            after.terminal_kind,
            after.terminal_address.as_str(),
            &after.outcome,
            after.generation
        ),
        (
            crate::store::TerminalKind::Host,
            "ABCDEFGH",
            &before.outcome,
            before.generation + 1
        )
    );
    let artifacts = LaunchArtifacts::for_launch(state.path(), &id, after.generation);
    assert!(
        !artifacts.spec().exists(),
        "the failed launch's spec is gone"
    );
    let record = crate::launch::host_record_path(artifacts.host(), sup.boot_tag());
    assert!(!record.try_exists().unwrap(), "no host record is left");
}

/// A retried create whose launch kept and published its host, with no
/// other evidence of the launch, replays the session and starts nothing.
///
/// Why: both reviews' finding. A create whose confirmation failed and
/// whose host could not be confirmed ended keeps its launching row (with no
/// `terminal_address`) and publishes that host; nothing else may show the launch (no
/// scope on a platform without them, no sentinel, no report). A
/// retry that looked only at hosts it does not drive would find nothing
/// and relaunch beside the running agent. The published host settles the
/// retry too where the user manager does not work and the launch's scope
/// cannot be asked about. Spec, in both cases: with a pending reservation
/// for `s1`, its launching host row with an empty `terminal_address`, a published entry
/// holding a stand-in host, and no sentinel, a create with
/// the same key answers with `s1`; the reservation is settled as created;
/// the entry still holds the same host, and the host was sent nothing.
#[farhelm_testtrace::test]
async fn a_retry_finds_the_sessions_own_published_host() {
    for scopes in [
        crate::scope::ScopeManager::disabled(),
        crate::scope::ScopeManager::fake(false, Arc::new(|_| {})),
    ] {
        retry_finds_its_published_host(scopes).await;
    }
}

/// One pass of the test above, on a supervisor with `scopes`.
async fn retry_finds_its_published_host(scopes: crate::scope::ScopeManager) {
    let state = StateDir::new();
    let sup = Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        SupervisorTimeouts::default(),
        SupervisorSeams {
            scopes: Arc::new(scopes),
            ..SupervisorSeams::default()
        },
    )
    .await
    .expect("supervisor");
    let (host, test_host) = adopt_test_host(Some(sup.host_liveness.clone())).await;
    let claim = IntentClaim {
        intent_key: "kept".to_string(),
        fingerprint: command_fingerprint("/tmp", "agent", None),
        dedup_scope: DedupScope::SessionLifetime,
    };
    let mut row = host_row("s1", test_host.socket());
    row.terminal_address = String::new();
    row.outcome = LastOutcome::Launching;
    sup.store
        .insert_session(row, Some(claim.clone()))
        .await
        .expect("the launching row and its reservation");
    sup.sessions.lock().await.insert(
        "s1".to_string(),
        Arc::new(entry_with(Some(host.clone()), LastOutcome::Launching)),
    );

    let replayed = sup
        .create_session_without_overrides("/tmp", "agent", None, 80, 24, Some(claim))
        .await
        .expect("the retry answers");
    assert_eq!(replayed.id, "s1");
    let reservation = sup
        .store
        .reservation("kept")
        .await
        .expect("read")
        .expect("the reservation");
    assert_eq!(reservation.outcome, ReservationOutcome::Created);
    let entry = sup.sessions.lock().await.get("s1").cloned().expect("entry");
    assert_eq!(entry.terminal, Some(host));
    assert_eq!(test_host.received(), b"");
}

// ---- Delete with hosts it cannot read, cannot end, or that are not its own ----------

/// Ask `sup` to delete `s1` under `guard`, through the control dispatcher.
async fn delete_s1(sup: &Arc<Supervisor>, guard: farhelm_proto::DeleteGuard) -> ControlMsg {
    delete_with_force(sup, "s1", guard, false).await
}

/// Exercise the same dispatch as the helm. Force is independent of the
/// guard on the wire, so tests can also send combinations the app never does.
pub(super) async fn delete_with_force(
    sup: &Arc<Supervisor>,
    id: &str,
    guard: farhelm_proto::DeleteGuard,
    force_damaged_records: bool,
) -> ControlMsg {
    control_reply(
        sup,
        ControlMsg::DeleteSession {
            expected_agent_instance: sup.current_agent_for_test(id).await,
            force_damaged_records,
            bulk_replace: false,
            req_id: 1,
            session_id: id.to_owned(),
            guard,
            refuse_if_agent_request_in_flight: false,
        },
    )
    .await
}

/// Check both routes together when this refusal can suggest Delete
/// (R-PHRDP, R-M9NRD). The cause alone must contain neither hint.
pub(super) fn assert_delete_advice(message: &str, expected: bool) {
    let mut rest = message;
    if expected {
        let loss = "Delete removes the session and its Farhelm history.";
        assert_eq!(message.matches(loss).count(), 1, "{message}");
        rest = message.split_once(loss).unwrap().1;
        assert!(!message.to_lowercase().contains("try again"), "{message}");
    }
    for hint in [
        "on its own in the Farhelm app",
        "sandbox or container",
        "all its sessions, their Farhelm history and all its files",
        "from Hosts",
    ] {
        if expected {
            rest = rest
                .split_once(hint)
                .unwrap_or_else(|| panic!("out of order: {hint:?} in {message}"))
                .1;
        } else {
            assert!(!message.contains(hint), "{hint:?} in {message}");
        }
    }
}

/// The message of a refused reply, failing the test on anything else.
fn refusal(reply: ControlMsg, what: &str) -> String {
    match reply {
        ControlMsg::Error { message, .. } => message,
        other => panic!("{what}: expected a refusal, got {other:?}"),
    }
}

/// A socket path in `state`'s socket directory, where launch records name
/// hosts.
fn socket_in_state(state: &StateDir) -> std::path::PathBuf {
    let hosts = crate::hosts::ensure_hosts_dir(state.path()).expect("the socket directory");
    crate::hosts::HostName::random()
        .expect("a socket name")
        .socket_in(&hosts)
}

/// A tag naming `session_id`'s agent of launch generation 0.
fn agent_tag(session_id: &str) -> Vec<u8> {
    agent_tag_at(session_id, 0)
}

/// A tag naming `session_id`'s agent of launch `generation`.
fn agent_tag_at(session_id: &str, generation: i64) -> Vec<u8> {
    crate::hosts::HostTag {
        session_id: session_id.to_string(),
        created_ns: 1,
        role: crate::hosts::HostRole::Agent {
            generation,
            agent_instance: None,
        },
    }
    .encode()
    .expect("encode the tag")
}

/// Write `s1`'s launch record for generation 0, naming `socket` and a first
/// stage that has already ended, as a create leaves it once its host
/// started.
fn record_s1(state: &StateDir, socket: &Path) {
    record_s1_at(state, 0, socket, ended_starter());
}

/// The identity of a first stage that has already ended.
pub(super) fn ended_starter() -> crate::hosts::HostProcess {
    let mut ended = std::process::Command::new("true")
        .spawn()
        .expect("start a process to end");
    let pid = ended.id();
    ended.wait().expect("reap it");
    crate::hosts::HostProcess { pid, start: 0 }
}

/// Write `s1`'s launch record for `generation`, naming `socket` and the first
/// stage `starter`.
fn record_s1_at(
    state: &StateDir,
    generation: i64,
    socket: &Path,
    starter: crate::hosts::HostProcess,
) {
    let record = super::super::host_launch::LaunchHostRecord {
        socket: crate::hosts::HostName::parse(socket.file_name().unwrap().to_str().unwrap())
            .expect("a socket name this supervisor makes"),
        starter,
    };
    let artifacts = crate::launch::LaunchArtifacts::for_launch(state.path(), "s1", generation);
    std::fs::create_dir_all(artifacts.host().parent().unwrap()).expect("launch dir");
    std::fs::write(artifacts.host(), record.encode()).expect("write the launch record");
}

/// Publish `s1` with no agent terminal, as a reload that has not found it
/// leaves a session, over a host row whose launch was never confirmed (no
/// address), so that only its launch records name a terminal host.
async fn terminal_less_unconfirmed_s1(sup: &Arc<Supervisor>) {
    let mut row = host_row("s1", Path::new("/nonexistent/hosts/ABCDEFGH"));
    row.terminal_address = String::new();
    sup.store
        .insert_session(row, None)
        .await
        .expect("insert the session's row");
    sup.sessions.lock().await.insert(
        "s1".to_string(),
        Arc::new(entry_with(None, LastOutcome::Running)),
    );
}

/// A flag acknowledging lost records can't lift a liveness precondition.
/// Reject even the guards that would pass for this session.
#[farhelm_testtrace::test]
async fn force_requires_unconditional_consent() {
    use farhelm_proto::{DeleteGuard, FailedRun};
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    terminal_less_unconfirmed_s1(&sup).await;
    for guard in [
        DeleteGuard::NothingAlive,
        DeleteGuard::NoTabs,
        DeleteGuard::AgentEnded,
        DeleteGuard::FailedRun {
            run: FailedRun::Unknown,
            refuse_if_tabs_open: false,
        },
        DeleteGuard::FailedRun {
            run: FailedRun::Id([1; 16]),
            refuse_if_tabs_open: true,
        },
    ] {
        let reply = delete_with_force(&sup, "s1", guard, true).await;
        assert!(
            matches!(
                reply,
                ControlMsg::Error {
                    kind: ErrorKind::InvalidRequest,
                    ..
                }
            ),
            "{guard:?}: {reply:?}"
        );
        assert!(sup.store.session("s1").await.unwrap().is_some());
    }
}

/// A symlink cannot vouch for a host even if its target decodes. Only
/// force-delete may remove the link, and the target must survive.
#[farhelm_testtrace::test]
async fn force_delete_unlinks_a_tagged_symlink_without_following_it() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        SupervisorTimeouts::default(),
        scopeless_seams(),
    )
    .await
    .unwrap();
    terminal_less_unconfirmed_s1(&sup).await;
    let target = state.path().join("other-record");
    let bytes = super::super::host_launch::LaunchHostRecord {
        socket: crate::hosts::HostName::random().unwrap(),
        starter: ended_starter(),
    }
    .encode();
    std::fs::write(&target, &bytes).unwrap();
    let link = state
        .path()
        .join("launch/s1.0.boot-0123456789abcdef0123456789abcdef.host");
    std::fs::create_dir_all(link.parent().unwrap()).unwrap();
    let guard = farhelm_proto::DeleteGuard::Unconditional;
    // Force cannot unlink a directory. Check that the session survives
    // this refusal before trying a link at the same path.
    std::fs::create_dir(&link).unwrap();
    let blocked = delete_with_force(&sup, "s1", guard, true).await;
    assert!(
        matches!(&blocked, ControlMsg::Error { kind: ErrorKind::Conflict, message, .. }
        if message.contains("is a folder")),
        "{blocked:?}"
    );
    assert!(link.is_dir());
    assert!(sup.store.session("s1").await.unwrap().is_some());
    std::fs::remove_dir(&link).unwrap();
    std::os::unix::fs::symlink(&target, &link).unwrap();
    assert_eq!(std::fs::read_to_string(&link).unwrap(), bytes);
    let refusal = delete_s1(&sup, guard).await;
    assert!(
        matches!(&refusal, ControlMsg::Error { kind: ErrorKind::DeleteNeedsForce, message, .. }
        if !message.to_lowercase().contains("reboot")),
        "{refusal:?}"
    );
    assert!(link.is_symlink());
    let reply = delete_with_force(&sup, "s1", guard, true).await;
    assert!(
        matches!(reply, ControlMsg::SessionDeleted { .. }),
        "{reply:?}"
    );
    assert!(!link.try_exists().unwrap());
    assert_eq!(std::fs::read_to_string(target).unwrap(), bytes);
}

/// A launch record can be all that names a host. Even an unconditional
/// Delete needs separate consent to lose it (R-M9NRD). Either kind of
/// record blocks both Delete routes. Only the ordinary one suggests the
/// app, and only a boot tag makes a reboot useful.
#[farhelm_testtrace::test]
async fn delete_refuses_an_unreadable_launch_record_and_keeps_the_session() {
    const DAMAGED: &[u8] = b"not a launch record\n";
    for (tab, tagged) in [(false, false), (true, false), (false, true), (true, true)] {
        let state = StateDir::new();
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            scopeless_seams(),
        )
        .await
        .expect("supervisor");
        terminal_less_unconfirmed_s1(&sup).await;
        let record = if tab {
            crate::launch::tab_host_record_path(state.path(), "s1", "t1")
        } else {
            LaunchArtifacts::for_launch(state.path(), "s1", 0)
                .host()
                .to_path_buf()
        };
        let record = if tagged {
            record.with_extension("boot-0123456789abcdef0123456789abcdef.host")
        } else {
            record
        };
        std::fs::create_dir_all(record.parent().expect("the launch directory"))
            .expect("launch dir");
        std::fs::write(&record, DAMAGED).expect("write the damaged record");

        for guard in [
            Some(farhelm_proto::DeleteGuard::AgentEnded),
            Some(farhelm_proto::DeleteGuard::Unconditional),
            None,
        ] {
            let reply = match guard {
                Some(guard) => delete_s1(&sup, guard).await,
                None => {
                    control_reply(
                        &sup,
                        ControlMsg::DeleteSessionOrSeal {
                            expected_agent_instance: None,
                            req_id: 1,
                            session_id: "s1".into(),
                            failed_run: None,
                        },
                    )
                    .await
                }
            };
            let ControlMsg::Error { kind, message, .. } = &reply else {
                panic!("damage must refuse {guard:?}: {reply:?}");
            };
            assert_eq!(*kind, ErrorKind::DeleteNeedsForce, "{message}");
            assert!(
                message.contains(record.to_str().unwrap())
                    && message.contains("still running")
                    && message.contains("update Farhelm"),
                "{message}"
            );
            assert_delete_advice(message, guard.is_some());
            assert_eq!(
                message.to_lowercase().contains("reboot"),
                tagged && guard.is_some(),
                "{message}"
            );
            if tagged && guard.is_some() {
                assert!(
                    message.contains("except for sessions in containers"),
                    "{message}"
                );
            }
            assert!(!sup.store.is_sealed().await.unwrap());
        }
        assert!(
            sup.store.session("s1").await.expect("read").is_some(),
            "the row is kept (tab: {tab})"
        );
        assert!(
            sup.sessions.lock().await.contains_key("s1"),
            "the session stays listed (tab: {tab})"
        );
        assert_eq!(
            std::fs::read(&record).expect("the record is kept"),
            DAMAGED,
            "the record is untouched (tab: {tab})"
        );
        let reply =
            delete_with_force(&sup, "s1", farhelm_proto::DeleteGuard::Unconditional, true).await;
        assert!(
            matches!(reply, ControlMsg::SessionDeleted { .. }),
            "{reply:?}"
        );
        assert!(!record.try_exists().unwrap());
        assert!(sup.store.session("s1").await.unwrap().is_none());
    }
}

/// Whether process `pid` runs: it exists and is not a zombie. A stopped
/// process runs, for this purpose. A stand-in host's child, killed, stays a
/// zombie until the stand-in reaps it, which is why a zombie must not count.
///
/// It asks the sweep's own process reads (`crate::procs`) rather than
/// reading `/proc/<pid>/stat`, because macOS has no `/proc` and these tests
/// run there too. A failed read fails the test rather than reading as "not
/// running", so that neither a premise nor an "it is gone" check passes on a
/// process it could not see. The one exception is Linux's: a `/proc` entry
/// hidden by `hidepid` (a pid reused by another user's process) reads as no
/// process. A pid reused by another process of this user is not detected: it
/// reads as the same process.
fn runs(pid: u32) -> bool {
    let process = crate::procs::read_process(pid)
        .unwrap_or_else(|error| panic!("fixture: reading process {pid}: {error}"));
    matches!(process, Some((_, _, crate::procs::ProcessState::Running)))
}

/// An unconditional Delete of a session whose agent host cannot be read
/// still kills the agent's child from the identity pinned at adoption, and
/// keeps the session when the host itself cannot be confirmed ended.
///
/// Why: an unreadable host says nothing about its child (the plan's D-16),
/// but Delete ends the terminal for good, and refusing outright would leave
/// a session nobody can delete whose host runs on. So Delete roots its
/// sweep at the pinned child, which needs nothing from the host, and ends
/// the host by the verified signal; and when even that cannot confirm the
/// host ended, it must not report the session deleted while the host may
/// still run. The stand-in's process is this test runner, which the
/// verified signal never signals (its command line names no host socket),
/// so this reaches the refusal deliberately. Spec: with the host made
/// unreadable and its child running (premises checked), an unconditional
/// Delete fails saying the session's terminal hosts could not be confirmed
/// ended and the session was kept; the child is gone; the row and the
/// session's entry remain.
#[farhelm_testtrace::test]
async fn delete_roots_an_unreadable_hosts_child_and_keeps_the_session_if_the_host_may_run() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let (entry, host, test_host) = host_entry().await;
    sup.store
        .insert_session(host_row("s1", test_host.socket()), None)
        .await
        .expect("insert the session's row");
    sup.sessions
        .lock()
        .await
        .insert("s1".to_string(), Arc::clone(&entry));
    test_host.become_unreadable();
    wait_for(&host, "the host becoming unreadable", |host| {
        matches!(host.liveness(), Liveness::Unavailable { .. })
    })
    .await;
    let child = test_host.child_pid();
    assert!(runs(child), "premise: the host's child {child} runs");

    let message = refusal(
        delete_s1(&sup, farhelm_proto::DeleteGuard::Unconditional).await,
        "a host that may still run keeps the session",
    );
    assert!(
        message.contains("could not confirm that this session's terminal hosts ended"),
        "{message}"
    );
    assert!(message.contains("kept for a retry"), "{message}");
    assert!(
        !runs(child),
        "the child was killed from its pinned identity"
    );
    assert!(
        sup.store.session("s1").await.expect("read").is_some(),
        "the row is kept"
    );
    assert!(
        sup.sessions.lock().await.contains_key("s1"),
        "the session stays listed"
    );
}

/// A recorded host of the session that cannot be read makes a guarded
/// Delete refuse, and an unconditional one signal its process and keep the
/// session when that cannot confirm the end.
///
/// Why: a launch record names a host of the session that may still run its
/// agent; one that answers nothing usable cannot say whether it does (a
/// guarded Delete must not kill what nobody agreed to), and an
/// unconditional Delete must end it or keep the session. It ends the
/// process the connection named, with the verified signal, and never
/// whatever answers the socket on a new connection. The stand-in's process
/// is this test runner, which the verified signal never signals (its
/// command line names no host socket). Spec: with `s1` terminal-less over an
/// unconfirmed host row and a launch record naming a stand-in in the socket directory
/// that answers only with a protocol no supervisor speaks (premise: its
/// child runs), either an agent-exit or a no-tabs guard refuses
/// because the recorded host cannot be read, and the child still runs; an
/// unconditional Delete fails naming the socket and saying the process is
/// not the host there, having connected to the stand-in only to settle the
/// record (two connections in all, one per Delete), and the row is kept.
#[farhelm_testtrace::test]
async fn a_recorded_host_that_cannot_be_read_is_guarded_and_signalled() {
    for guard in [
        farhelm_proto::DeleteGuard::AgentEnded,
        farhelm_proto::DeleteGuard::NoTabs,
    ] {
        check_unreadable_recorded_host(guard).await;
    }
}

/// A recorded socket alone cannot tell a guard what program it would
/// end. The exception for an adopted main terminal does not apply.
async fn check_unreadable_recorded_host(guard: farhelm_proto::DeleteGuard) {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    terminal_less_unconfirmed_s1(&sup).await;
    let socket = socket_in_state(&state);
    let test_host = start_test_host_at(&socket, Vec::new(), true);
    record_s1(&state, &socket);
    let child = test_host.child_pid();
    assert!(runs(child), "premise: the host's child {child} runs");

    let refused = refusal(
        delete_s1(&sup, guard).await,
        "the guard cannot tell whether the recorded host's program runs",
    );
    assert!(refused.contains("cannot be read"), "{refused}");
    assert!(runs(child), "a refused delete kills nothing");

    let unconfirmed = refusal(
        delete_s1(&sup, farhelm_proto::DeleteGuard::Unconditional).await,
        "the host cannot be confirmed ended",
    );
    assert!(
        unconfirmed.contains(&socket.display().to_string()),
        "{unconfirmed}"
    );
    assert!(
        unconfirmed.contains("is not the terminal host"),
        "{unconfirmed}"
    );
    assert_eq!(
        test_host.connections(),
        2,
        "each Delete connected once, to settle the record; the signal reconnected to nothing"
    );
    assert!(
        sup.store.session("s1").await.expect("read").is_some(),
        "the row is kept"
    );
}

/// A launch record whose socket now serves another session's host makes
/// Delete refuse and touch nothing.
///
/// Why: Delete acts only on what the session records, and a record is only
/// as good as the socket still being the session's; a host whose tag names
/// another session is someone else's terminal, which no Delete of this
/// session may sweep, shut down or signal. Spec: with `s1` terminal-less
/// over an unconfirmed host row and its launch record naming a stand-in tagged as `s2`'s
/// agent (premise: its child runs), even a force-delete fails saying
/// the socket serves a host for another terminal. A damaged record or
/// unresponsive host beside it must never trigger an offer. The stand-in's child
/// still runs, the stand-in received neither input nor Shutdown, and the
/// row is kept.
#[farhelm_testtrace::test]
async fn a_record_naming_another_sessions_host_refuses_and_touches_nothing() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    terminal_less_unconfirmed_s1(&sup).await;
    let socket = socket_in_state(&state);
    let other = start_test_host_at(&socket, agent_tag("s2"), false);
    record_s1(&state, &socket);
    let child = other.child_pid();
    assert!(runs(child), "premise: the other host's child {child} runs");

    let assert_foreign = |reply: ControlMsg| {
        let ControlMsg::Error {
            kind: ErrorKind::Conflict,
            message,
            ..
        } = &reply
        else {
            panic!("a foreign host must block every Delete: {reply:?}");
        };
        assert!(message.contains("belongs to another terminal"), "{message}");
        assert_delete_advice(message, false);
    };
    use farhelm_proto::DeleteGuard;
    assert_foreign(delete_s1(&sup, DeleteGuard::Unconditional).await);
    let socket = socket_in_state(&state);
    let unreadable = start_test_host_at(&socket, Vec::new(), true);
    record_s1_at(&state, 1, &socket, ended_starter());
    assert!(runs(unreadable.child_pid()));
    assert_foreign(delete_s1(&sup, DeleteGuard::NoTabs).await);
    unreadable.close().await;
    let damaged = crate::launch::tab_host_record_path(state.path(), "s1", "t1");
    std::fs::write(&damaged, b"").unwrap();
    for force in [false, true] {
        assert_foreign(delete_with_force(&sup, "s1", DeleteGuard::Unconditional, force).await);
        assert!(damaged.exists());
    }
    assert!(runs(child), "the other session's program was not swept");
    assert_eq!(other.received(), b"", "nothing was written to it");
    assert!(!other.shutdown_seen(), "the foreign host received Shutdown");
    assert!(
        sup.store.session("s1").await.expect("read").is_some(),
        "the row is kept"
    );
    // The host must stay live through the refusal assertions, then release
    // its listener before StateDir checks for any surviving hosts.
    other.close().await;
    let path = state.path().to_path_buf();
    drop(sup);
    drop(state);
    assert!(
        !path.try_exists().expect("check fixture directory removal"),
        "the fixture state directory was retained"
    );
}

/// Ending a session's hosts is bounded as a whole: a host whose end does
/// not finish in time is reported, the session is kept, and the delete
/// lets go of everything it held.
///
/// Why: Delete holds the session's lifecycle claim and the supervisor-wide
/// directory admission while it ends hosts; without an overall deadline one
/// host whose end does not finish would hold every create and delete on the
/// machine. The gate holds each end before it starts, standing in for an
/// end that does not finish; it does not reproduce a process read stuck in
/// the kernel, which no test can arrange (`hosts::process`, where such a
/// read runs off the async workers behind the walk gate, says what then
/// happens). Spec: with `s1` terminal-less over an unconfirmed host row, a launch record
/// naming a stand-in tagged as `s1`'s agent, a gate that holds every host's
/// end for good and a budget of one second, an unconditional Delete returns
/// within ten seconds, failing with the host not confirmed ended within the
/// budget; the row is kept; and afterwards both the directory admission and
/// `s1`'s lifecycle claim can be taken at once.
#[farhelm_testtrace::test]
async fn deleting_a_sessions_hosts_gives_up_at_its_deadline_and_keeps_the_session() {
    let state = StateDir::new();
    let mut seams = SupervisorSeams::default();
    let held: BoundaryGate = Arc::new(|| Box::pin(std::future::pending()));
    seams.faults.delete_host_end_gate = Some(held);
    let sup = Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        SupervisorTimeouts {
            delete_host_end: Duration::from_secs(1),
            ..SupervisorTimeouts::default()
        },
        seams,
    )
    .await
    .expect("supervisor");
    terminal_less_unconfirmed_s1(&sup).await;
    let socket = socket_in_state(&state);
    let _test_host = start_test_host_at(&socket, agent_tag("s1"), false);
    record_s1(&state, &socket);

    let started = std::time::Instant::now();
    let message = refusal(
        tokio::time::timeout(
            Duration::from_secs(10),
            delete_s1(&sup, farhelm_proto::DeleteGuard::Unconditional),
        )
        .await
        .expect("the delete returns within its budget"),
        "a host whose end does not finish keeps the session",
    );
    assert!(started.elapsed() < Duration::from_secs(10));
    assert!(
        message.contains("was not confirmed ended within"),
        "{message}"
    );
    assert!(
        sup.store.session("s1").await.expect("read").is_some(),
        "the row is kept"
    );
    assert!(
        Arc::clone(&sup.working_copy_operations)
            .try_lock_owned()
            .is_ok(),
        "the directory admission was released"
    );
    tokio::time::timeout(Duration::from_secs(1), sup.lifecycle_locks.claim("s1"))
        .await
        .expect("the lifecycle claim was released");
}

/// Delete leaves the launch record of the host its agent runtime holds to
/// that runtime, and never connects to that host itself.
///
/// Why: every connection to a host takes it over, so one made to settle
/// the record of the host a runtime holds would cut that runtime off,
/// mid-shutdown at worst, and both would then fight for the host. A create
/// leaves exactly such a record for every host it starts. The gate holds
/// every end, so the only connections are the adoption's and any settling
/// would make. Spec: with `s1`'s agent a stand-in host adopted from the
/// state directory's socket directory, a launch record naming it, a gate
/// that holds every host's end and a one-second budget, an unconditional
/// Delete fails with the host not confirmed ended within the budget, and
/// the stand-in has accepted exactly one connection, the adoption's.
#[farhelm_testtrace::test]
async fn delete_leaves_the_record_of_the_runtimes_host_to_the_runtime() {
    let state = StateDir::new();
    let mut seams = SupervisorSeams::default();
    let held: BoundaryGate = Arc::new(|| Box::pin(std::future::pending()));
    seams.faults.delete_host_end_gate = Some(held);
    let sup = Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        SupervisorTimeouts {
            delete_host_end: Duration::from_secs(1),
            ..SupervisorTimeouts::default()
        },
        seams,
    )
    .await
    .expect("supervisor");
    let socket = socket_in_state(&state);
    let (host, test_host) = adopt_test_host_at(&socket, agent_tag("s1"), None).await;
    sup.store
        .insert_session(host_row("s1", &socket), None)
        .await
        .expect("insert the session's row");
    sup.sessions.lock().await.insert(
        "s1".to_string(),
        Arc::new(entry_with(Some(host), LastOutcome::Running)),
    );
    record_s1(&state, &socket);
    assert_eq!(
        test_host.connections(),
        1,
        "premise: the adoption connected"
    );

    let message = refusal(
        delete_s1(&sup, farhelm_proto::DeleteGuard::Unconditional).await,
        "the held end keeps the session",
    );
    assert!(
        message.contains("was not confirmed ended within"),
        "{message}"
    );
    assert_eq!(
        test_host.connections(),
        1,
        "Delete connected to the host its runtime holds"
    );
}

/// Delete removes the socket file a host killed outright left behind, once
/// its record's socket is found gone.
///
/// Why: a host killed with SIGKILL leaves its socket file, and every later
/// look at that socket costs the refusal window before it reads as gone;
/// Delete is the last moment anything comes back for this session's host.
/// The removal judges the socket gone again first. Spec: with `s1`
/// terminal-less over an unconfirmed host row and its launch record naming a socket file
/// nothing listens on any more (premise: the file is there), an
/// unconditional Delete succeeds, the socket file is gone, and so is the
/// row.
#[farhelm_testtrace::test]
async fn delete_removes_the_socket_file_a_killed_recorded_host_left() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    terminal_less_unconfirmed_s1(&sup).await;
    let socket = socket_in_state(&state);
    drop(std::os::unix::net::UnixListener::bind(&socket).expect("bind, then leave the file"));
    record_s1(&state, &socket);
    assert!(
        socket.exists(),
        "premise: the dead host's socket file is there"
    );

    let reply = delete_s1(&sup, farhelm_proto::DeleteGuard::Unconditional).await;
    assert!(
        matches!(reply, ControlMsg::SessionDeleted { .. }),
        "{reply:?}"
    );
    assert!(!socket.exists(), "the leftover socket file was removed");
    assert!(
        sup.store.session("s1").await.expect("read").is_none(),
        "the row is gone"
    );
}

// ---- Across supervisor restarts ---------------------------------------------------

/// A prompt to a host agent whose runtime is still replaying its host's
/// journal after a restart is refused, even with paste mode on, and is
/// delivered once the runtime has caught up.
///
/// Why: the prompt's bracketed-paste check reads the emulator's modes, and
/// after a recovered adoption those are a past screen's until the replay
/// ends (PR 15's review, tracked for this change): a program that has
/// since turned paste mode off would read the prompt's newlines as submits.
/// The status sampler waits for the same. Spec: a stand-in host that
/// journaled paste mode on and more output before its recovered adoption
/// streams only the first part; the runtime shows paste mode on and is not
/// caught up; a prompt is refused as still being restored and nothing
/// reaches the host. Once the rest is streamed and the runtime has caught
/// up, the same prompt reaches the host whole, with Claude's submit key.
#[farhelm_testtrace::test]
async fn a_prompt_waits_for_a_recovered_host_terminal_to_catch_up() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let paste_on = b"\x1b[?2004h";
    let mut journaled = paste_on.to_vec();
    journaled.extend_from_slice(b"output from before the restart\r\n");
    let (host, test_host) = adopt_test_host_recovering(None, journaled.clone()).await;
    let mut entry = entry_with(Some(host.clone()), LastOutcome::Running);
    entry.snapshot.kind = AgentKind::Claude;
    entry.info.agent_kind = AgentKind::Claude;
    entry.run.activity.lock().unwrap().reading.state =
        crate::agent_kind::screen_reader::ScreenState::Idle;
    sup.sessions
        .lock()
        .await
        .insert("s1".to_string(), Arc::new(entry));

    test_host.replay_journaled(paste_on.len());
    wait_for(&host, "paste mode from the replay", |host| {
        host.modes().bracketed_paste
    })
    .await;
    assert!(
        !host.status().caught_up,
        "premise: the runtime has not caught up with the journal: {:?}",
        host.status()
    );
    let refused = sup
        .prompt_session("s1", None, "hello")
        .await
        .expect_err("a terminal still replaying takes no prompt");
    assert!(
        format!("{refused:#}").contains("still being restored"),
        "refused for the replay, not for its status or paste mode: {refused:#}"
    );
    assert_eq!(test_host.received(), b"");

    test_host.replay_journaled(journaled.len());
    wait_for(&host, "the runtime catching up", |host| {
        host.status().caught_up
    })
    .await;
    assert!(
        host.modes().bracketed_paste,
        "premise: paste mode is still on"
    );
    sup.prompt_session("s1", None, "hello")
        .await
        .expect("the prompt is delivered once caught up");
    assert_eq!(test_host.received(), b"\x1b[200~hello\x1b[201~\r");
}

/// `entry` with its agent terminal replaced by `terminal`, everything else
/// shared.
fn with_terminal(entry: &SessionEntry, terminal: Option<HostTerminal>) -> SessionEntry {
    SessionEntry {
        info: entry.info.clone(),
        terminal,
        direct: None,
        run: entry.run.clone(),
        session: entry.session.clone(),
        snapshot: entry.snapshot.clone(),
        canonical_cwd: entry.canonical_cwd.clone(),
        generation: entry.generation,
        agent_instance: entry.agent_instance.clone(),
        scope: entry.scope.clone(),
    }
}

/// The spare-checkout claims at startup protect a host session's clone
/// while its launch's host may still run, read from the host itself.
///
/// Why: the inventory's top risk 3. A clone claim that reads as abandoned
/// is reclaimed by the repository-cache sweep at startup, deleting a
/// checkout an agent is still filling. Spec: for a session whose clone is
/// in progress and whose row is a host row naming its host's socket, the
/// claim is protected while its runtime runs and while its runtime cannot
/// read the host (unavailable is never gone); for the same session with no
/// terminal on its entry, the claim is released only while no socket file
/// is at the path its row names, and protected once one is there; and a
/// host whose child has exited releases it, as any dead terminal does.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn spare_claims_read_a_host_rows_own_host() {
    let state = StateDir::new();
    let root = state.path().join("checkouts");
    std::fs::create_dir(&root).unwrap();
    let sup = Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        SupervisorTimeouts::default(),
        scopeless_seams(),
    )
    .await
    .unwrap();
    let origin = fresh_create(&sup, &checkout_fixture(&root), None)
        .await
        .unwrap();
    let generation = sup
        .store
        .session(&origin.id)
        .await
        .unwrap()
        .unwrap()
        .generation;
    let plan = sup
        .store
        .preparation_origin(&origin.id, generation)
        .await
        .unwrap()
        .expect("the create's preparation");
    crate::launch::write_preparation_state(
        &crate::launch::preparation_state_path(state.path(), &plan.id),
        &plan.id,
        &crate::launch::PreparationState::CloneStarted,
        &crate::files::RealFs,
    )
    .unwrap();
    let claim = (origin.id.clone(), generation);
    let protected = || async { sup.spare_claims_at_startup().await.protected };

    // The runtime of a host that runs: live, protected.
    let (_, test_host) = adopt_test_host(None).await;
    let host = sup
        .install_host_agent_for_test(&origin.id, test_host.socket())
        .await
        .expect("the session's agent moves into the stand-in host");
    let row = sup.store.session(&origin.id).await.unwrap().unwrap();
    assert_eq!(row.terminal_kind, crate::store::TerminalKind::Host);
    assert_eq!(
        row.terminal_address, "h",
        "premise: the row names the stand-in's socket"
    );
    assert!(
        protected().await.contains(&claim),
        "a running host protects"
    );

    // No terminal on the entry: the socket the row names decides.
    let entry = sup.sessions.lock().await.get(&origin.id).cloned().unwrap();
    sup.sessions
        .lock()
        .await
        .insert(origin.id.clone(), Arc::new(with_terminal(&entry, None)));
    let named = crate::hosts::hosts_dir(state.path()).join(&row.terminal_address);
    assert!(
        !named.exists(),
        "premise: nothing at the named socket's path"
    );
    assert!(
        !protected().await.contains(&claim),
        "no host at the row's socket releases the claim"
    );
    std::fs::create_dir_all(named.parent().unwrap()).unwrap();
    std::fs::write(&named, b"").unwrap();
    assert!(
        protected().await.contains(&claim),
        "something at the row's socket may be its host"
    );
    std::fs::remove_file(&named).unwrap();

    // A runtime that cannot read its host: unavailable, never gone.
    sup.sessions.lock().await.insert(
        origin.id.clone(),
        Arc::new(with_terminal(&entry, Some(host.clone()))),
    );
    test_host.become_unreadable();
    wait_for(&host, "the host becoming unreadable", |host| {
        matches!(host.liveness(), Liveness::Unavailable { .. })
    })
    .await;
    assert!(
        protected().await.contains(&claim),
        "an unreadable host protects"
    );

    // A host whose child exited: a dead terminal.
    let (exited, exiting_host) = adopt_test_host(None).await;
    sup.sessions.lock().await.insert(
        origin.id.clone(),
        Arc::new(with_terminal(&entry, Some(exited.clone()))),
    );
    exiting_host.exit(0);
    wait_for(&exited, "the child's exit", |host| {
        matches!(host.liveness(), Liveness::Exited { .. })
    })
    .await;
    assert!(
        !protected().await.contains(&claim),
        "a host whose child exited releases the claim"
    );
}

/// A stand-in host for `id`'s agent, launch generation 0, bound in
/// `state`'s socket directory where a reload's scan finds it, with `spec`
/// otherwise; and the socket's name.
fn discoverable_host(state: &StateDir, id: &str, spec: TestHostSpec) -> (TestHost, String) {
    let dir = crate::hosts::ensure_hosts_dir(state.path()).expect("the socket directory");
    let name = crate::hosts::HostName::random().expect("a socket name");
    let tag = crate::hosts::HostTag {
        session_id: id.to_string(),
        created_ns: crate::hosts::tag::creation_stamp(),
        role: crate::hosts::HostRole::Agent {
            generation: 0,
            agent_instance: None,
        },
    }
    .encode()
    .expect("a tag");
    let host = start_test_host(TestHostSpec {
        socket: Some(name.socket_in(&dir)),
        tag: if spec.tag.is_empty() { tag } else { spec.tag },
        ..spec
    });
    (host, name.to_string())
}

/// End a stand-in host started in a state directory's socket directory and
/// remove its socket file, which a stand-in leaves behind, so that the
/// state directory's own cleanup does not wait out the refusal window for
/// it.
fn end_discoverable(host: TestHost) {
    let socket = host.socket().to_path_buf();
    drop(host);
    let _ = std::fs::remove_file(socket);
}

/// A durable Stop request survives a restart whose replay of the host's
/// journal has not reached the child's exit record yet, and becomes an exit
/// annotated as stopped once it has.
///
/// Why: a recovered host whose child the host already reaped reads as
/// running until its runtime replays the exit record, and reload does not
/// wait for the replay; if reload took that for proof that the stop's kill
/// missed, it would clear the stop intent, and the exit would then be
/// recorded as a plain exit, losing "stopped by user" (the review's
/// finding on provisional replay liveness). Spec: a host row `s1` at
/// `StopRequested` whose stand-in host reports its child reaped with
/// status 3 and holds its journal and exit record back: after a reload the
/// session's terminal is that host, running with no child to root, and
/// the row is still `StopRequested`, also after an observation pass; once
/// the journal and the exit record are streamed and processed, an
/// observation records `Exited` with code 3 and the stop annotation.
#[farhelm_testtrace::test]
async fn a_stop_request_survives_a_restart_whose_replay_has_not_reached_the_exit() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let (test_host, name) = discoverable_host(
        &state,
        "s1",
        TestHostSpec {
            journaled: b"bye\r\n".to_vec(),
            exited: Some(3),
            ..TestHostSpec::default()
        },
    );
    let mut row = host_row("s1", test_host.socket());
    row.terminal_address = name;
    row.outcome = LastOutcome::StopRequested;
    sup.store.insert_session(row, None).await.expect("the row");

    let seams = SupervisorSeams::default();
    let (mut sessions, _) = Supervisor::reload_sessions(state.path(), &sup.store, &seams, true)
        .await
        .expect("reload");
    let entry = sessions.remove("s1").expect("the session");
    let Some(host) = entry.terminal.clone() else {
        panic!("the session's terminal is its host: {:?}", entry.terminal);
    };
    assert_eq!(host.liveness(), Liveness::Running { child: None });
    let stored = || async { sup.store.session("s1").await.unwrap().unwrap().outcome };
    assert_eq!(stored().await, LastOutcome::StopRequested);
    sup.sessions.lock().await.insert("s1".to_string(), entry);
    sup.reconcile_for_test().await;
    assert_eq!(stored().await, LastOutcome::StopRequested);

    test_host.replay_journaled(5);
    test_host.exit(3);
    wait_for(&host, "the exit record", |host| {
        matches!(host.liveness(), Liveness::Exited { .. })
    })
    .await;
    sup.reconcile_for_test().await;
    assert_eq!(
        stored().await,
        LastOutcome::Exited {
            exit_code: Some(3),
            annotation: Some(farhelm_proto::STOP_ANNOTATION.to_string()),
        }
    );
    drop(host);
    end_discoverable(test_host);
}

/// A durable Stop request whose host's child is still alive at a reload is
/// cleared, and the session is running again.
///
/// Why: PLAN_M3.md item 4's crash boundary, live edge. The stop intent is
/// written before any signal is sent, so a crash can leave it over an agent
/// the kill never reached; annotating that agent's later exit "stopped by
/// user" would be a claim about an ending that did not happen. (The dead
/// edge, an annotated exit, is
/// `pending_stop_reload_keeps_startup_annotation_with_and_without_terminal`.)
/// Spec: a host row `s1` at `StopRequested` at its host's socket, whose
/// stand-in host's child runs: after a reload the row is `Running` and the
/// session's terminal is that host.
#[farhelm_testtrace::test]
async fn a_stop_request_over_a_live_host_child_is_cleared_by_reload() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let (test_host, name) = discoverable_host(&state, "s1", TestHostSpec::default());
    let mut row = host_row("s1", test_host.socket());
    row.terminal_address = name;
    row.outcome = LastOutcome::StopRequested;
    sup.store.insert_session(row, None).await.expect("the row");

    let seams = SupervisorSeams::default();
    let (mut sessions, _) = Supervisor::reload_sessions(state.path(), &sup.store, &seams, true)
        .await
        .expect("reload");
    let entry = sessions.remove("s1").expect("the session");
    assert!(
        entry.terminal.is_some(),
        "the session's terminal is its host: {:?}",
        entry.terminal
    );
    assert_eq!(
        sup.store.session("s1").await.unwrap().unwrap().outcome,
        LastOutcome::Running
    );
    drop(entry);
    end_discoverable(test_host);
}

/// A host session whose launch record cannot be read, beside a host whose
/// tag cannot be read, keeps an unavailable terminal through reload and
/// later observations, which record nothing and remove nothing, its launch
/// sentinel included.
///
/// Why: the plan's D-16. The unreadable record may name a host that still
/// runs (here, perhaps the one with the unreadable tag), so the session
/// must not read as having no terminal: no terminal reads as gone, and an
/// observation would then record the sentinel's launch error and clean the
/// launch's artifacts up, the very inference reload refused to draw.
/// Spec: a launching host row `s1` with an empty `terminal_address`, a launch record
/// that is not one, a launch sentinel, and a stand-in host in the socket
/// directory with a tag no build reads: after a reload the session holds a
/// host terminal that is unavailable; after an observation pass the row is
/// still `Launching`, the session lists as unknown, and the sentinel and
/// the launch record are still there. The failed probe must not hide
/// the damage. Force skips the placeholder without guessing which
/// process the lost record named.
#[farhelm_testtrace::test]
async fn an_unreadable_launch_record_leaves_its_session_unavailable() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        SupervisorTimeouts::default(),
        scopeless_seams(),
    )
    .await
    .expect("supervisor");
    let (stranger, _) = discoverable_host(
        &state,
        "s1",
        TestHostSpec {
            tag: b"not a tag any build reads".to_vec(),
            ..TestHostSpec::default()
        },
    );
    let mut row = host_row("s1", stranger.socket());
    row.terminal_address = String::new();
    row.outcome = LastOutcome::Launching;
    sup.store.insert_session(row, None).await.expect("the row");
    let artifacts = crate::launch::LaunchArtifacts::for_launch(state.path(), "s1", 0);
    std::fs::create_dir_all(artifacts.host().parent().unwrap()).unwrap();
    std::fs::write(artifacts.host(), b"not a launch record").unwrap();
    std::fs::write(artifacts.status(), "exec failed: no such file").unwrap();

    let seams = SupervisorSeams::default();
    let (mut sessions, _) = Supervisor::reload_sessions(state.path(), &sup.store, &seams, true)
        .await
        .expect("reload");
    let entry = sessions.remove("s1").expect("the session");
    let Some(host) = entry.terminal.clone() else {
        panic!("the session holds a host terminal: {:?}", entry.terminal);
    };
    assert!(
        matches!(host.liveness(), Liveness::Unavailable { .. }),
        "{:?}",
        host.liveness()
    );
    sup.sessions
        .lock()
        .await
        .insert("s1".to_string(), Arc::clone(&entry));
    sup.reconcile_for_test().await;
    assert_eq!(
        sup.store.session("s1").await.unwrap().unwrap().outcome,
        LastOutcome::Launching
    );
    assert_eq!(session_status(&entry).0, SessionStatus::Unknown);
    assert!(artifacts.status().exists(), "the sentinel is left alone");
    assert!(artifacts.host().exists(), "the launch record is left alone");
    assert!(host.is_startup_placeholder() && host.probe().is_err());
    assert!(runs(stranger.child_pid()));
    let reply = delete_s1(&sup, farhelm_proto::DeleteGuard::NothingAlive).await;
    assert!(
        matches!(
            reply,
            ControlMsg::Error {
                kind: ErrorKind::DeleteNeedsForce,
                ..
            }
        ),
        "{reply:?}"
    );
    let reply =
        delete_with_force(&sup, "s1", farhelm_proto::DeleteGuard::Unconditional, true).await;
    assert!(
        matches!(reply, ControlMsg::SessionDeleted { .. }),
        "{reply:?}"
    );
    assert!(!artifacts.host().try_exists().unwrap());
    assert!(runs(stranger.child_pid()) && !stranger.shutdown_seen());
    end_discoverable(stranger);
}

/// Start on the named boot, independent of the test machine's uptime.
/// The second start needs the state directory lock to do the real reload.
async fn start_on_boot(
    state: &StateDir,
    boot: &'static str,
    scopes: crate::scope::ScopeManager,
) -> Arc<Supervisor> {
    let sup = Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        SupervisorTimeouts::default(),
        SupervisorSeams {
            boot_id: Arc::new(move || Ok(Some(boot.into()))),
            scopes: Arc::new(scopes),
            ..SupervisorSeams::default()
        },
    )
    .await
    .unwrap();
    assert!(sup.owns_state_dir());
    assert_eq!(sup.store.boot_id().await.unwrap().as_deref(), Some(boot));
    sup
}

/// A damaged later launch would hide the row's Interrupted status, and a
/// damaged tab would leave a placeholder. Neither may reach the reload,
/// even if the last supervisor died just after recording the new boot.
/// Only regular records positively identified as belonging to another
/// boot can go. A restored database can be older than a live host.
#[farhelm_testtrace::test]
async fn startup_clears_earlier_boot_records_before_reloading_sessions() {
    use super::super::direct_agents::AgentLaunchRecord;
    use super::super::host_launch::LaunchHostRecord;
    use crate::launch::{boot_tag, host_record_path, tab_host_record_path};
    use crate::scope::ScopeManager;

    for already_recorded in [false, true] {
        let state = StateDir::new();
        let first = start_on_boot(&state, "before", ScopeManager::disabled()).await;
        let socket = crate::hosts::HostName::random().unwrap();
        let row = host_row("terminal", Path::new(socket.as_str()));
        let starter = ended_starter();
        let terminal = LaunchHostRecord { socket, starter }.encode();
        let tab = LaunchHostRecord {
            socket: crate::hosts::HostName::random().unwrap(),
            starter,
        }
        .encode();
        let direct = AgentLaunchRecord {
            socket: crate::hosts::HostName::random().unwrap(),
            starter,
        }
        .encode();
        for row in [row, super::direct_agents::direct_row("direct", 0)] {
            first.store.insert_session(row, None).await.unwrap();
        }
        let launch = |id, generation| {
            LaunchArtifacts::for_launch(state.path(), id, generation)
                .host()
                .to_path_buf()
        };
        let tag = boot_tag("before");
        let stale = [
            (launch("terminal", 0), terminal.as_str()),
            (launch("terminal", 1), ""),
            (launch("direct", 0), direct.as_str()),
            (launch("direct", 1), "farhelm launch agent-host 1\n"),
            (
                tab_host_record_path(state.path(), "terminal", "t1"),
                tab.as_str(),
            ),
            (tab_host_record_path(state.path(), "terminal", "t2"), ""),
        ]
        .map(|(path, bytes)| {
            let tagged = host_record_path(&path, Some(&tag));
            std::fs::write(&tagged, bytes).unwrap();
            tagged
        });
        let kept = [
            launch("legacy", 0),
            host_record_path(&launch("current", 0), Some(&boot_tag("after"))),
            state.path().join("launch/other.0.boot-invalid.host"),
            state
                .path()
                .join(format!("launch/temp.0.boot-{tag}.host.tmp-stage")),
        ];
        for path in &kept {
            std::fs::write(path, "damaged").unwrap();
        }
        let link = host_record_path(&launch("link", 0), Some(&tag));
        std::os::unix::fs::symlink(&kept[0], &link).unwrap();
        if already_recorded {
            first
                .store
                .record_boot("after", true, HashMap::new(), None)
                .await
                .unwrap();
            assert_eq!(
                first.store.boot_id().await.unwrap().as_deref(),
                Some("after")
            );
        }
        // A handoff candidate can already see the new boot but cannot
        // touch any of the current owner's launch records.
        let candidate = SupervisorSeams {
            boot_id: Arc::new(|| Ok(Some("after".into()))),
            ..scopeless_seams()
        };
        Supervisor::reload_sessions(state.path(), &first.store, &candidate, false)
            .await
            .unwrap();
        assert!(stale.iter().all(|path| path.is_file()));
        drop(first);

        let next = start_on_boot(&state, "after", ScopeManager::disabled()).await;
        for path in stale {
            assert!(!path.try_exists().unwrap(), "stale record {path:?}");
        }
        for path in kept {
            assert_eq!(std::fs::read_to_string(path).unwrap(), "damaged");
        }
        assert!(link.is_symlink());
        let sessions = next.sessions.lock().await;
        for id in ["terminal", "direct"] {
            let entry = &sessions[id];
            assert!(!entry.run.recovery.unreadable(), "{id}");
            assert!(entry.session.host_tabs.lock().unwrap().is_empty(), "{id}");
            assert_eq!(session_status(entry).0, SessionStatus::Interrupted, "{id}");
        }
    }
}

/// A deleted session leaves no row to say which kind of host its failed
/// Restart used. Once the reboot clears its record, either kind must still
/// get a scope sweep and retire the obligation before serving.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn a_reboot_leaves_only_the_scope_to_retry_after_a_failed_restart() {
    use super::super::direct_agents::AgentLaunchRecord;
    use super::super::host_launch::LaunchHostRecord;
    use crate::scope::{ScopeManager, ScopeOp};

    for direct in [false, true] {
        let state = StateDir::new();
        let first = start_on_boot(&state, "before", ScopeManager::disabled()).await;
        let id = uuid::Uuid::new_v4().to_string();
        let unit = crate::scope::unit_name(&id, 1).unwrap();
        let artifacts = LaunchArtifacts::for_launch(state.path(), &id, 1);
        let path = crate::launch::host_record_path(
            artifacts.host(),
            Some(&crate::launch::boot_tag("before")),
        );
        let socket = crate::hosts::HostName::random().unwrap();
        let starter = ended_starter();
        let record = if direct {
            AgentLaunchRecord { socket, starter }.encode()
        } else {
            LaunchHostRecord { socket, starter }.encode()
        };
        std::fs::write(&path, record).unwrap();
        first
            .store
            .record_pending_scope_cleanup(&id, 1)
            .await
            .unwrap();
        drop(first);
        assert!(path.is_file());

        let observed = Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = Arc::clone(&observed);
        let scopes = ScopeManager::fake_vanishing_after_signal(
            "SIGTERM",
            Arc::new(move |op| sink.lock().unwrap().push(op.clone())),
        );
        let sup = start_on_boot(&state, "after", scopes).await;
        assert!(
            !path.try_exists().unwrap(),
            "the reload cleared the record before retry"
        );
        assert_eq!(sup.store.pending_scope_cleanups().await.unwrap(), [(id, 1)]);
        let serving = serve_until_answering(&sup).await;
        assert!(sup.store.pending_scope_cleanups().await.unwrap().is_empty());
        serving.abort();
        let operations = observed.lock().unwrap();
        assert!(
            operations
                .iter()
                .any(|op| matches!(op, ScopeOp::Kill { unit: killed, .. } if killed == &unit)),
            "{operations:?}"
        );
    }
}

/// Checkpoints at a stop are admitted by tail size, even when the session
/// map offers them in exactly the opposite order, and a held encode keeps
/// the only slot until it settles.
///
/// Why: sorting before spawning is insufficient when the spawned tasks
/// race to acquire their permits. The map's actual order establishes a
/// deliberately wrong admission order here; each terminal has a distinct
/// tail and its own encode gate. The largest gate must be reached first,
/// while smaller runtimes still process new output with their gates
/// untouched. Opening it admits the next
/// largest, and then the smallest, before the stop succeeds. No output is
/// enough to trigger an automatic checkpoint, so every encode observed
/// belongs to the stop.
#[farhelm_testtrace::test]
async fn an_orderly_stop_admits_largest_tails_first_with_one_slot() {
    use crate::hosts::terminal::EncodeGate;

    /// Release every gate during an assertion unwind too, so a failed
    /// admission check does not leave blocking encoders held until their
    /// independent safety timeout.
    struct ReleaseEncodes(Vec<EncodeGate>);
    impl Drop for ReleaseEncodes {
        fn drop(&mut self) {
            for gate in &self.0 {
                gate.open();
            }
        }
    }

    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let mut fixtures = HashMap::new();
    let mut release = ReleaseEncodes(Vec::new());
    for id in ["s1", "s2", "s3"] {
        let gate = EncodeGate::closed();
        release.0.push(gate.clone());
        let (host, test_host) = adopt_test_host_with(
            TestHostSpec {
                options: Some(crate::hosts::HostTerminalOptions {
                    encode_gate: Some(gate.clone()),
                    // The ordering proof needs every tiny tail encoded;
                    // automatic checkpoints keep their ordinary threshold.
                    checkpoints: crate::hosts::CheckpointPolicy {
                        stop_min_bytes: 0,
                        ..Default::default()
                    },
                    ..test_host_options(None)
                }),
                ..TestHostSpec::default()
            },
            crate::hosts::Adoption::Fresh,
        )
        .await;
        sup.sessions.lock().await.insert(
            id.to_string(),
            Arc::new(entry_with(Some(host.clone()), LastOutcome::Running)),
        );
        fixtures.insert(id.to_string(), (host, test_host, gate));
    }
    // No map mutation follows: the gather will see this same order. Give
    // its first entry the smallest tail and its last entry the largest.
    let map_order: Vec<_> = sup.sessions.lock().await.keys().cloned().collect();
    for (index, id) in map_order.iter().enumerate() {
        let (host, test_host, gate) = &fixtures[id];
        let output = vec![b'x'; (index + 1) * 128];
        test_host.output(&output);
        wait_for(host, "the complete tail before stopping", |host| {
            host.status().position.offset == output.len() as u64
        })
        .await;
        assert_eq!(host.status().checkpoint, None);
        assert!(!gate.wait_entered(Duration::ZERO), "no automatic encode");
    }

    let inspect = async {
        for (admitted, id) in map_order.iter().rev().enumerate() {
            let gate = fixtures[id].2.clone();
            assert!(
                tokio::task::spawn_blocking(move || gate.wait_entered(WAIT))
                    .await
                    .expect("wait for the admitted encode"),
                "the next-largest tail {id} reached its encode gate"
            );
            for queued in map_order.iter().take(map_order.len() - admitted - 1) {
                let (host, test_host, gate) = &fixtures[queued];
                let before = host.status().position.offset;
                test_host.output(b"y");
                wait_for(host, "a queued runtime still processing output", |host| {
                    host.status().position.offset > before
                })
                .await;
                assert!(
                    !gate.wait_entered(Duration::ZERO),
                    "smaller tail {queued} entered while {id} held the only slot"
                );
            }
            fixtures[id].2.open();
        }
    };
    let (current, ()) = tokio::join!(sup.checkpoint_hosts_for_exit_with_slots(WAIT, 1), inspect,);
    assert!(current, "every ordered checkpoint was accepted");
    for (_, (_, _, gate)) in fixtures {
        assert!(gate.passed());
        assert!(!gate.expired());
        assert!(!gate.cancelled());
    }
}

/// An orderly stop's checkpoints end within its budget even when an encode
/// would run far longer, and leave no encode behind on the blocking pool,
/// so the runtime that owns the supervisor drops at once and its state
/// directory's claim comes free.
///
/// Why: the review's finding on the bounded stop. An encode runs on the
/// blocking pool, which nothing interrupts from outside, and the runtime
/// `farhelm supervisor run` owns waits for it as it drops, holding the
/// state directory's claim: an encode left running past the stop's deadline
/// held up the exit, and a successor's start, for as long as it took.
/// Spec: on a runtime the test owns, a supervisor whose host terminal's
/// every encode is held by a closed gate (as a very long encode would hold
/// it) is checkpointed for exit with a 500 ms budget: that returns within
/// 1.5 s, reports a host left without a fresh snapshot, and the held encode
/// was released by its cancel, not by the gate's own time limit; dropping
/// the runtime then takes under 2 s (the gate's limit is 30 s), and the
/// state directory can be claimed again.
#[farhelm_testtrace::test]
fn an_orderly_stop_ends_its_encodes_before_its_runtime_drops() {
    let state = StateDir::new();
    let gate = crate::hosts::terminal::EncodeGate::closed();
    let runtime = tokio::runtime::Runtime::new().expect("a runtime");
    let budget = Duration::from_millis(500);
    runtime.block_on(async {
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let (host, test_host) = adopt_test_host_with(
            TestHostSpec {
                options: Some(crate::hosts::HostTerminalOptions {
                    encode_gate: Some(gate.clone()),
                    // Force the stop to reach the cancellation gate even
                    // though the fixture writes only a few bytes.
                    checkpoints: crate::hosts::CheckpointPolicy {
                        stop_min_bytes: 0,
                        ..Default::default()
                    },
                    ..test_host_options(None)
                }),
                ..TestHostSpec::default()
            },
            crate::hosts::Adoption::Fresh,
        )
        .await;
        test_host.output(b"some output\r\n");
        wait_for(&host, "the output", |host| {
            host.screen_tail(4096).contains("some output")
        })
        .await;
        sup.sessions.lock().await.insert(
            "s1".to_string(),
            Arc::new(entry_with(Some(host.clone()), LastOutcome::Running)),
        );
        let started = std::time::Instant::now();
        let current = sup.checkpoint_hosts_for_exit(budget).await;
        let took = started.elapsed();
        assert!(!current, "the held encode left the host no fresh snapshot");
        assert!(
            took < budget + Duration::from_secs(1),
            "the stop kept its budget: {took:?}"
        );
        assert!(gate.passed(), "premise: an encode reached the gate");
        assert!(gate.cancelled(), "the encode was released by its cancel");
        assert!(!gate.expired(), "not by the gate's own limit");
        drop(test_host);
    });
    let dropping = std::time::Instant::now();
    drop(runtime);
    assert!(
        dropping.elapsed() < Duration::from_secs(2),
        "no encode outlived the stop: the runtime took {:?} to drop",
        dropping.elapsed()
    );
    assert!(
        StateDirOwnership::claim(state.path())
            .expect("claim")
            .is_some(),
        "the state directory's claim came free"
    );
}

/// A placeholder in session `s1`'s entry for the stand-in host `test_host`
/// (a startup that timed out), with `s1`'s row naming its socket.
async fn placeholder_session(sup: &Supervisor, test_host: &TestHost, name: &str) -> HostTerminal {
    let placeholder = HostTerminal::unavailable(
        test_host.socket(),
        crate::hosts::Unavailability::Connect(crate::hosts::Unavailable::Timeout),
        None,
    );
    let mut row = host_row("s1", test_host.socket());
    row.terminal_address = name.to_string();
    sup.store.insert_session(row, None).await.expect("the row");
    sup.sessions.lock().await.insert(
        "s1".to_string(),
        Arc::new(entry_with(Some(placeholder.clone()), LastOutcome::Running)),
    );
    placeholder
}

/// The terminal session `s1`'s entry holds.
async fn s1_terminal(sup: &Supervisor) -> Option<HostTerminal> {
    sup.sessions
        .lock()
        .await
        .get("s1")
        .and_then(|entry| entry.terminal.clone())
}

/// Wait until `host`'s runtime has ended (its status channel closes).
async fn wait_until_ended(host: &HostTerminal) {
    let mut status = host.subscribe();
    let ended = tokio::time::timeout(WAIT, async { while status.changed().await.is_ok() {} }).await;
    assert!(ended.is_ok(), "the runtime still runs: {:?}", host.status());
}

/// A re-adoption whose session's entry changed while it reached the host,
/// or during which an orderly stop began, installs nothing and stops the
/// runtime it made.
///
/// Why: the re-adoption fence. A retry connects to the host before it
/// swaps; a Restart, Delete or a newer handle that replaced the entry
/// meanwhile must win, and a runtime installed after the orderly stop
/// gathered its hosts would never be checkpointed, closed or have its
/// encodes cancelled, holding the process's exit (the review's finding on
/// re-adoption through a stop). Spec: with session `s1` holding a
/// placeholder for a stand-in host whose tag names its launch, a probe of
/// the placeholder adopts the host; with the entry then replaced by
/// another handle, installing the outcome is refused, the entry still holds
/// that other handle and the probe's runtime ends. With the placeholder put
/// back and probed again, an orderly stop that runs before the install
/// makes the install refuse as well: the entry keeps the placeholder, the
/// runtime ends, and a re-adoption pass then does nothing.
#[farhelm_testtrace::test]
async fn a_readoption_that_loses_its_fence_installs_nothing() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let (test_host, name) = discoverable_host(&state, "s1", TestHostSpec::default());
    let placeholder = placeholder_session(&sup, &test_host, &name).await;
    // The session's claim keeps the supervisor's own re-adoption task away.
    let _claim = sup.lifecycle_locks.claim("s1").await;

    let outcome = sup.probe_placeholder("s1", 0, None, &placeholder).await;
    let RowHost::Adopted(adopted) = &outcome else {
        panic!("premise: the probe adopts the host");
    };
    let adopted = adopted.clone();
    let other =
        HostTerminal::unavailable(test_host.socket(), crate::hosts::Unavailability::Busy, None);
    sup.sessions.lock().await.insert(
        "s1".to_string(),
        Arc::new(entry_with(Some(other.clone()), LastOutcome::Running)),
    );
    assert!(
        !sup.install_readopted("s1", 0, &placeholder, outcome).await,
        "a changed entry refuses the swap"
    );
    assert_eq!(s1_terminal(&sup).await, Some(other));
    wait_until_ended(&adopted).await;

    sup.sessions.lock().await.insert(
        "s1".to_string(),
        Arc::new(entry_with(Some(placeholder.clone()), LastOutcome::Running)),
    );
    let outcome = sup.probe_placeholder("s1", 0, None, &placeholder).await;
    let RowHost::Adopted(adopted) = &outcome else {
        panic!("premise: the probe adopts the host again");
    };
    let adopted = adopted.clone();
    sup.checkpoint_hosts_for_exit(Duration::from_secs(2)).await;
    assert!(
        !sup.install_readopted("s1", 0, &placeholder, outcome).await,
        "a stop that has begun refuses the swap"
    );
    assert_eq!(s1_terminal(&sup).await, Some(placeholder.clone()));
    wait_until_ended(&adopted).await;
    let mut schedule = super::super::host_handover::ReadoptSchedule::default();
    assert_eq!(sup.readopt_pass(&mut schedule).await, None);
    end_discoverable(test_host);
}

/// A retry that brings a session's terminal back, or finds it gone, tells
/// connected helms at once; one that changes nothing tells them nothing.
///
/// Why: a host that cannot be read lists the session's status as unknown,
/// and one found gone lists its terminal as missing. The helm asks again on
/// its own only every thirty seconds, so without a hint the recovered status,
/// or the recovery card, comes that much late (R-MQYER, R-9HWHF).
/// A hint for every failed retry would instead refresh every list for as
/// long as a host stays away. Spec: with session `s1` holding a
/// placeholder, installing an outcome that is still unavailable sends no
/// hint; adopting its live host sends one; and installing "nothing there"
/// over a placeholder, which leaves the session without a terminal, sends
/// one.
#[farhelm_testtrace::test]
async fn a_readoption_hints_only_when_the_terminal_returns_or_is_gone() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let (test_host, name) = discoverable_host(&state, "s1", TestHostSpec::default());
    let placeholder = placeholder_session(&sup, &test_host, &name).await;
    // The session's claim keeps the supervisor's own re-adoption task away.
    let _claim = sup.lifecycle_locks.claim("s1").await;
    let mut hints = crate::service::hints::test_support::HintProbe::attach(&sup).await;
    let quiet = farhelm_proto::SESSIONS_CHANGED_MIN_GAP * 3;
    hints.expect_no_hint(quiet, "premise: nothing owed").await;

    let busy =
        HostTerminal::unavailable(test_host.socket(), crate::hosts::Unavailability::Busy, None);
    let failed = RowHost::Unavailable(busy);
    assert!(sup.install_readopted("s1", 0, &placeholder, failed).await);
    hints.expect_no_hint(quiet, "a retry that failed").await;

    let held = s1_terminal(&sup).await.expect("a terminal");
    assert!(held.is_placeholder(), "premise: still unavailable");
    let outcome = sup.probe_placeholder("s1", 0, None, &held).await;
    assert!(matches!(&outcome, RowHost::Adopted(_)), "premise: adopted");
    assert!(sup.install_readopted("s1", 0, &held, outcome).await);
    hints.expect_hint("the terminal came back").await;
    hints.expect_no_hint(quiet, "one hint per change").await;

    sup.sessions.lock().await.insert(
        "s1".to_string(),
        Arc::new(entry_with(Some(placeholder.clone()), LastOutcome::Running)),
    );
    let gone = RowHost::Absent;
    assert!(sup.install_readopted("s1", 0, &placeholder, gone).await);
    assert_eq!(s1_terminal(&sup).await, None, "premise: no terminal left");
    hints.expect_hint("the terminal was found gone").await;
    end_discoverable(test_host);
}

/// Until its exit record is replayed, an adopted host that has reaped its
/// agent reads as running. A hint then would have every client list an ended
/// session as live, and the exit sends one anyway (R-MQYER). Spec: adopting
/// such a host over a placeholder sends no hint.
#[farhelm_testtrace::test]
async fn adopting_an_agent_that_already_ended_leaves_the_hint_to_its_exit() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let ended = TestHostSpec {
        exited: Some(3),
        ..TestHostSpec::default()
    };
    let (test_host, name) = discoverable_host(&state, "s1", ended);
    let placeholder = placeholder_session(&sup, &test_host, &name).await;
    let _claim = sup.lifecycle_locks.claim("s1").await;
    let mut hints = crate::service::hints::test_support::HintProbe::attach(&sup).await;
    let outcome = sup.probe_placeholder("s1", 0, None, &placeholder).await;
    assert!(sup.install_readopted("s1", 0, &placeholder, outcome).await);
    let host = s1_terminal(&sup).await.expect("a terminal");
    assert_eq!(host.liveness(), Liveness::Running { child: None });
    let quiet = farhelm_proto::SESSIONS_CHANGED_MIN_GAP * 3;
    hints.expect_no_hint(quiet, "left to the exit").await;
    end_discoverable(test_host);
}

/// Re-adoption backs off: a placeholder is first tried a second after it is
/// seen, every try schedules the next one later before it is made, and a
/// try that cannot be made (the session is busy) is not repeated before
/// then.
///
/// Why: the review found re-adoption spinning: a retry that produced no
/// outcome stayed due at once, so the task went round without pause,
/// rereading the store and taking locks for as long as the cause lasted.
/// Spec: with session `s1` holding a placeholder and its lifecycle claim
/// held by the test, a pass schedules it (no try) and says the next is
/// due in the future; a second pass at once makes no try; once that time
/// has passed, a pass makes one try (busy, so the entry keeps its
/// placeholder) and says the next is due later; a pass straight after
/// makes no further try.
#[farhelm_testtrace::test]
async fn readoption_backs_off_without_spinning() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let (test_host, name) = discoverable_host(&state, "s1", TestHostSpec::default());
    let placeholder = placeholder_session(&sup, &test_host, &name).await;
    let _busy = sup.lifecycle_locks.claim("s1").await;
    let mut schedule = super::super::host_handover::ReadoptSchedule::default();

    let first = sup
        .readopt_pass(&mut schedule)
        .await
        .expect("the placeholder is scheduled");
    assert!(first > tokio::time::Instant::now(), "not due at once");
    assert_eq!(schedule.attempts("s1", 0), Some(0));
    assert_eq!(sup.readopt_pass(&mut schedule).await, Some(first));
    assert_eq!(
        schedule.attempts("s1", 0),
        Some(0),
        "no try before it is due"
    );

    // sleep-ok: waits out the first backoff, the boundary this test is about.
    tokio::time::sleep_until(first).await;
    let second = sup
        .readopt_pass(&mut schedule)
        .await
        .expect("still scheduled");
    assert_eq!(schedule.attempts("s1", 0), Some(1), "one try once due");
    assert!(
        second > tokio::time::Instant::now() + Duration::from_secs(1),
        "the next try is later than the first was"
    );
    assert_eq!(sup.readopt_pass(&mut schedule).await, Some(second));
    assert_eq!(schedule.attempts("s1", 0), Some(1), "no spin");
    assert_eq!(s1_terminal(&sup).await, Some(placeholder));
    end_discoverable(test_host);
}

// ---- Recovery after a runtime ran ----------------------------------------------------

/// A failed reconnect must preserve the agent's or tab's root through Delete.
/// The unmarked child must be swept even though the unreadable stand-in's
/// peer is this test runner, whose identity deliberately refuses host teardown.
/// The tab's root must keep its role so Delete knows to hang up the shell.
#[farhelm_testtrace::test]
async fn delete_roots_children_after_failed_agent_and_tab_reconnects() {
    for agent in [true, false] {
        let state = StateDir::new();
        let (sup, old, test_host) = if agent {
            let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
                .await
                .unwrap();
            let (host, test_host) = readoption_runtime(&sup, &state).await;
            (sup, host, test_host)
        } else {
            let (sup, test_host) = readoption_tab_fixture(&state).await;
            let tab = readoption_tab(&sup).await;
            let host = tab.host.clone();
            // The fixture's starter is its live child; Delete needs a finished starter.
            let record = crate::launch::tab_host_record_path(state.path(), "s1", "t1");
            std::fs::remove_file(record).unwrap();
            {
                let _admission = sup.working_copy_operations.lock().await;
                let _claim = sup.lifecycle_locks.claim("s1").await;
                let mut hosts = sup
                    .session_hosts(
                        "s1",
                        None,
                        None,
                        vec![tab],
                        WAIT,
                        super::super::DeleteMode::Ordinary,
                    )
                    .await
                    .unwrap();
                let root = host.status().pinned_child_root().unwrap().unwrap();
                assert_eq!(root.pid, test_host.child_pid());
                let roots = hosts.sweep_roots(UnreadTabs::End).await.unwrap();
                assert_eq!(roots.tabs, [root], "Delete's shell hangup needs this root");
                assert!(roots.agents.is_empty());
            }
            (sup, host, test_host)
        };
        record_s1(&state, old.socket());
        let child = test_host.child_pid();
        assert_eq!(old.status().child_pid, child);
        assert!(old.status().child_start.is_some());
        readoption_make_unstable(&old, &test_host).await;
        test_host.set_answering(false);
        let recovered = if agent {
            sup.readopt_one("s1", 0, &old).await
        } else {
            sup.readopt_tab_one("s1", "t1", &old).await
        };
        assert!(!recovered);
        assert!(if agent {
            matches!(s1_terminal(&sup).await, Some(host) if host.is_placeholder())
        } else {
            readoption_tab(&sup).await.host.is_placeholder()
        });
        assert!(
            runs(child),
            "premise: failed recovery left the child running"
        );
        let message = refusal(
            delete_s1(&sup, farhelm_proto::DeleteGuard::Unconditional).await,
            "the stand-in peer cannot be ended",
        );
        assert!(
            message.contains("could not confirm that this session's terminal hosts ended"),
            "{message}"
        );
        assert!(!runs(child), "Delete lost the child root (agent={agent})");
        end_discoverable(test_host);
    }
}

/// After a failed re-adoption, Delete ends the host process the lost runtime
/// adopted, and leaves alone whatever serves the terminal's socket by then.
///
/// Why: a failed re-adoption leaves a placeholder that still knows its
/// adopted process. Delete used to treat it like a startup placeholder,
/// which knows none, and settled whatever it found at the socket: a
/// replacement was asked to shut down when its tag named the session, or
/// kept the session undeletable, while the adopted host ran on (R-FYA95,
/// R-MARCS). Spec: a session's real host loses its socket to a stand-in and
/// its connection with it, and a re-adoption finds only the stand-in. The
/// placeholder keeps the adopted process. The guard for an ended agent
/// or no tabs must ask for fresh consent. With it Delete succeeds, that
/// process has ended, and the stand-in still runs, was never asked to shut
/// down and still answers at the socket. This holds for the main terminal,
/// whether the user agreed to everything or only to losing the agent, and
/// even where the stand-in is one of the session's own shell tabs (the gap
/// R-NNGTQ accepts). It also holds for a shell tab, once a Delete whose user
/// saw no tabs has refused because that tab cannot be read.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn delete_after_a_failed_readoption_ends_the_adopted_host_and_no_replacement() {
    use farhelm_proto::DeleteGuard;
    // Side by side, since each creates a session of its own and most of a
    // case is waiting for that.
    tokio::join!(
        delete_after_a_failed_readoption(false, false, DeleteGuard::Unconditional),
        delete_after_a_failed_readoption(false, true, DeleteGuard::NoTabs),
        delete_after_a_failed_readoption(true, false, DeleteGuard::Unconditional),
    );
}

/// One case of the test above: a session loses its main terminal's host, or
/// with `lost_tab` a shell tab's, to a stand-in tagged as another session's
/// agent, or with `stand_in_is_own_tab` as a shell tab of the same session.
/// `guard` is what the Delete that must succeed allows.
async fn delete_after_a_failed_readoption(
    lost_tab: bool,
    stand_in_is_own_tab: bool,
    guard: farhelm_proto::DeleteGuard,
) {
    let case = format!("lost_tab={lost_tab} own_tab={stand_in_is_own_tab} {guard:?}");
    let state = StateDir::new();
    let sup = host_supervisor(state.path(), long_lived_launcher(&state))
        .await
        .expect("supervisor");
    let id = sup
        .create_session_without_overrides("/tmp", "sleep 300", None, 80, 24, None)
        .await
        .expect("create")
        .id;
    let tab = match lost_tab {
        true => Some(sup.open_tab(&id).await.expect("open a tab").id),
        false => None,
    };
    let terminal = async || match &tab {
        Some(tab) => sup.tab_host_for_test(&id, tab).await,
        None => sup.agent_host_for_test(&id).await,
    };
    let old = terminal().await.expect("the terminal runs in a host");
    let adopted = old.adopted_process().expect("a pinned host process");
    assert_ne!(adopted.pid, std::process::id(), "premise: a real host");
    let _host_guard = KillHostOnDrop(adopted);

    // Put the stand-in in the host's place, then take the host over at
    // its old address: the runtime loses its connection and finds the
    // stand-in when it reconnects.
    let tag = match stand_in_is_own_tab {
        true => crate::hosts::HostTag {
            session_id: id.clone(),
            created_ns: 1,
            role: crate::hosts::HostRole::Tab {
                number: None,
                tab_id: "t1".into(),
                scoped: false,
            },
        }
        .encode()
        .expect("tab tag"),
        false => agent_tag("another-session"),
    };
    let stand_in = start_test_host_at(&socket_in_state(&state), tag.clone(), false);
    let aside = state.path().join("aside");
    std::fs::rename(old.socket(), &aside).expect("move the host's socket aside");
    std::fs::rename(stand_in.socket(), old.socket()).expect("replace the host's socket");
    drop(
        crate::hosts::HostConnection::connect(&aside)
            .await
            .expect("take the host over"),
    );
    wait_for(&old, "the runtime finding its host replaced", |host| {
        matches!(host.liveness(), Liveness::Unavailable { .. })
    })
    .await;
    let recovered = match &tab {
        Some(tab) => sup.readopt_tab_one(&id, tab, &old).await,
        None => sup.readopt_one(&id, 0, &old).await,
    };
    assert!(!recovered, "premise: re-adoption failed ({case})");
    let failed = terminal().await.expect("the terminal is kept");
    assert!(
        matches!(
            failed.liveness(),
            Liveness::Unavailable {
                reason: crate::hosts::Unavailability::Unidentified(_),
                ..
            }
        ) && failed.is_placeholder(),
        "premise: a placeholder left by finding the stand-in ({case}): {:?}",
        failed.liveness()
    );
    assert_eq!(failed.adopted_process(), Some(adopted), "{case}");
    assert!(runs(adopted.pid), "premise: the adopted host runs ({case})");

    let delete = async |guard| {
        let request = ControlMsg::DeleteSession {
            expected_agent_instance: None,
            force_damaged_records: false,
            bulk_replace: false,
            req_id: 1,
            session_id: id.clone(),
            guard,
            refuse_if_agent_request_in_flight: false,
        };
        control_reply(&sup, request).await
    };
    let stale = if lost_tab {
        farhelm_proto::DeleteGuard::NoTabs
    } else {
        farhelm_proto::DeleteGuard::AgentEnded
    };
    let refused = delete(stale).await;
    let ControlMsg::Error {
        kind: ErrorKind::DeleteNeedsUnconditional,
        message,
        ..
    } = &refused
    else {
        panic!("an unreadable terminal needs renewed consent: {refused:?}");
    };
    if lost_tab {
        assert!(message.contains("cannot be read"), "{message}");
    } else {
        assert!(message.contains("agent is still running"), "{message}");
    }
    assert_delete_advice(message, true);
    assert!(runs(adopted.pid), "a refused Delete ends nothing");
    let reply = delete(guard).await;
    assert!(
        matches!(reply, ControlMsg::SessionDeleted { .. }),
        "{case}: {reply:?}"
    );
    assert!(!runs(adopted.pid), "the adopted host ended ({case})");
    assert!(!stand_in.shutdown_seen(), "{case}");
    assert!(runs(stand_in.child_pid()), "{case}");
    let mut answering = crate::hosts::HostConnection::connect(old.socket())
        .await
        .expect("the stand-in still serves the socket");
    assert_eq!(answering.info().await.expect("its state").tag, tag);
    drop(answering);
    end_discoverable(stand_in);
}

/// Kills a real host process when dropped, for a test that moves the host's
/// socket away: the state directory's own cleanup finds hosts by their
/// sockets, so a failing test would otherwise leave this one running.
struct KillHostOnDrop(crate::hosts::HostProcess);

impl Drop for KillHostOnDrop {
    fn drop(&mut self) {
        if crate::hosts::HostProcess::current(self.0.pid) == Some(self.0) {
            // SAFETY: `kill` takes no pointers; the pid was just checked to
            // be this test's own host under its start identity.
            unsafe {
                libc::kill(self.0.pid as libc::pid_t, libc::SIGKILL);
            }
        }
    }
}

/// Losing the socket name does not establish that the adopted host or its
/// pinned child ended. Keep both identities for Delete while Stop still
/// sees an unreadable terminal, and send no hint: the list shows what it
/// showed, and the retry comes back for as long as this lasts (R-MQYER).
#[farhelm_testtrace::test]
async fn readoption_keeps_agent_process_pins_when_its_socket_disappears() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    let (old, test_host) = readoption_runtime(&sup, &state).await;
    let peer = old.adopted_process().expect("the host's pinned process");
    let child = old.status().pinned_child_root().unwrap().unwrap();
    readoption_make_unstable(&old, &test_host).await;
    std::fs::remove_file(old.socket()).expect("remove the owned socket name");
    assert!(
        runs(peer.pid) && runs(child.pid),
        "the host and child still run"
    );

    let _claim = sup.lifecycle_locks.claim("s1").await;
    let outcome = sup.probe_placeholder("s1", 0, None, &old).await;
    assert!(matches!(&outcome, RowHost::Absent), "the socket is missing");
    let mut hints = crate::service::hints::test_support::HintProbe::attach(&sup).await;
    let quiet = farhelm_proto::SESSIONS_CHANGED_MIN_GAP * 3;
    hints.expect_no_hint(quiet, "premise: nothing owed").await;
    assert!(sup.install_readopted("s1", 0, &old, outcome).await);
    hints.expect_no_hint(quiet, "the old handle was kept").await;
    let retained = s1_terminal(&sup).await.expect("retained terminal");
    assert_eq!(retained.adopted_process(), Some(peer));
    assert_eq!(retained.status().pinned_child_root(), Ok(Some(child)));
    assert!(retained.probe().is_err(), "the terminal stays unreadable");
    end_discoverable(test_host);
}

/// Install an adopted agent at a socket the one-socket retry can discover.
/// An ordinary temporary socket would look absent to that scan and would
/// let a test pass through the wrong recovery path.
async fn readoption_runtime(sup: &Supervisor, state: &StateDir) -> (HostTerminal, TestHost) {
    let socket = socket_in_state(state);
    let (host, test_host) =
        adopt_test_host_at(&socket, agent_tag("s1"), Some(sup.host_liveness.clone())).await;
    sup.store
        .insert_session(host_row("s1", &socket), None)
        .await
        .expect("row");
    sup.sessions.lock().await.insert(
        "s1".into(),
        Arc::new(entry_with(Some(host.clone()), LastOutcome::Running)),
    );
    assert!(matches!(
        host.liveness(),
        Liveness::Running { child: Some(_) }
    ));
    assert!(
        runs(test_host.child_pid()),
        "premise: the host's child runs"
    );
    (host, test_host)
}

/// End four distinct connections, waiting for each reconnect to finish.
/// Dropping twice before a reconnect lands would test fewer failures than
/// the reconnect limit requires; an accepted socket alone is not ready.
async fn readoption_make_unstable(host: &HostTerminal, test_host: &TestHost) {
    for reconnect in 1..=3 {
        test_host.drop_connection();
        let deadline = tokio::time::Instant::now() + WAIT;
        while host.reconnects() < reconnect {
            assert!(
                tokio::time::Instant::now() < deadline,
                "reconnect {reconnect} never landed: {:?}; connections {}",
                host.status(),
                test_host.connections()
            );
            // sleep-ok: the reconnect counter has no notification; poll until the new connection resumed.
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }
    test_host.drop_connection();
    wait_for(host, "the reconnect limit", |host| {
        matches!(
            host.liveness(),
            Liveness::Unavailable {
                reason: crate::hosts::Unavailability::Unstable,
                ..
            }
        )
    })
    .await;
    assert!(
        runs(test_host.child_pid()),
        "premise: unavailability did not kill the child"
    );
    assert!(
        !host.is_placeholder(),
        "premise: this runtime ran before it failed"
    );
}

/// A recovered terminal has the same child and version mark even after its
/// original handle stops answering. A supervisor replacement can settle the
/// launch from the recovered runtime without waiting out its shutdown budget.
#[farhelm_testtrace::test]
async fn the_hold_wait_uses_the_recovered_agent_terminal() {
    let state = StateDir::new();
    let program = state
        .path()
        .join("Farhelm.app/Contents/Versions/9.9.9/farhelm");
    let sup = Supervisor::new_with_exe(state.path(), program)
        .await
        .unwrap();
    let (old, test_host) = readoption_runtime(&sup, &state).await;
    let child = test_host.child_pid();
    let spec = crate::launch::spec_path_for_launch(state.path(), "s1", 0);
    std::fs::create_dir_all(spec.parent().unwrap()).unwrap();
    sup.track_pending_hold("s1", 0, &spec, old.clone());
    std::fs::write(
        crate::session_hold::held_mark_path(&spec),
        format!("{child}\n"),
    )
    .unwrap();

    readoption_make_unstable(&old, &test_host).await;
    assert!(old.probe().is_err(), "the old handle cannot prove the mark");
    assert!(sup.readopt_one("s1", 0, &old).await);
    let recovered = s1_terminal(&sup).await.expect("recovered runtime");
    assert!(matches!(recovered.probe(), Ok(TerminalProbe::Running(pid)) if pid == child));
    assert!(sup.wait_for_pending_holds(PENDING_HOLD_WAIT).await);
    end_discoverable(test_host);
}

/// A recovered runtime replaces the failed handle without resetting retry
/// history. Every later unstable episode still waits a full reconnect
/// window, even when the successful runtime failed before another pass.
/// This pins both the anti-fight policy and the absence of a healthy-key spin.
#[farhelm_testtrace::test]
async fn readoption_keeps_attempts_and_waits_out_each_unstable_episode() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let (old, test_host) = readoption_runtime(&sup, &state).await;
    readoption_make_unstable(&old, &test_host).await;
    let mut schedule = super::super::host_handover::ReadoptSchedule::default();
    let began = tokio::time::Instant::now();
    let due = sup.readopt_pass(&mut schedule).await.expect("scheduled");
    assert!(due >= began + crate::hosts::terminal::RECONNECT_WINDOW);
    assert_eq!(schedule.attempts("s1", 0), Some(0));
    schedule.make_due("s1", 0);
    sup.readopt_pass(&mut schedule).await;
    let Some(recovered) = s1_terminal(&sup).await else {
        panic!("recovered host")
    };
    assert_ne!(recovered, old);
    assert!(matches!(
        recovered.liveness(),
        Liveness::Running { child: Some(_) }
    ));
    assert_eq!(schedule.attempts("s1", 0), Some(1));
    assert!(
        runs(test_host.child_pid()),
        "re-adoption left the child running"
    );

    // No intervening healthy pass: the successful try itself must finish
    // the old episode, or this second loss would reuse its short due time.
    readoption_make_unstable(&recovered, &test_host).await;
    let began = tokio::time::Instant::now();
    let due = sup.readopt_pass(&mut schedule).await.expect("new episode");
    assert!(due >= began + crate::hosts::terminal::RECONNECT_WINDOW);
    assert_eq!(schedule.attempts("s1", 0), Some(1));
    schedule.make_due("s1", 0);
    sup.readopt_pass(&mut schedule).await;
    assert_eq!(schedule.attempts("s1", 0), Some(2));
    assert_eq!(
        sup.readopt_pass(&mut schedule).await,
        None,
        "healthy keys never keep the task spinning"
    );
    assert_eq!(
        schedule.attempts("s1", 0),
        Some(2),
        "success keeps the count"
    );
    end_discoverable(test_host);
}

/// A timeout after an established connection wakes recovery through the
/// ticker's liveness branch, without a reload or the ordinary tick. The
/// same child remains usable through a real grid attachment afterwards.
#[farhelm_testtrace::test]
async fn readoption_recovers_a_midlife_timeout_on_the_liveness_wake() {
    let state = StateDir::new();
    let passes = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let sup = Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        SupervisorTimeouts::default(),
        SupervisorSeams {
            ticker_interval: Duration::from_secs(600),
            readoption_passes: Some(Arc::clone(&passes)),
            ..SupervisorSeams::default()
        },
    )
    .await
    .expect("supervisor");
    let (old, test_host) = readoption_runtime(&sup, &state).await;
    // The constructor's pass must have finished before the failure: an
    // overdue initial pass could otherwise masquerade as the notifier wake.
    let deadline = tokio::time::Instant::now() + WAIT;
    while passes.load(std::sync::atomic::Ordering::SeqCst) == 0 {
        assert!(
            tokio::time::Instant::now() < deadline,
            "initial readoption pass never parked; host {:?}",
            old.status()
        );
        // sleep-ok: the test-only pass counter is the retry task's parked-readiness oracle.
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert!(matches!(
        old.liveness(),
        Liveness::Running { child: Some(_) }
    ));
    let _ticker = start_ticker(&sup);
    test_host.set_answering(false);
    test_host.drop_connection();
    wait_for(&old, "a timed-out reconnect", |host| {
        matches!(
            host.liveness(),
            Liveness::Unavailable {
                reason: crate::hosts::Unavailability::Connect(crate::hosts::Unavailable::Timeout),
                ..
            }
        )
    })
    .await;
    assert!(
        runs(test_host.child_pid()),
        "premise: the child still runs at the timeout"
    );
    assert!(
        test_host.connections() >= 2,
        "premise: the reconnect reached the silent host"
    );
    test_host.set_answering(true);
    let deadline = tokio::time::Instant::now() + WAIT;
    let recovered = loop {
        if let Some(host) = s1_terminal(&sup).await
            && host != old
            && matches!(host.liveness(), Liveness::Running { child: Some(_) })
        {
            break host;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "no recovery before the tick; old {:?}, child alive {}, connections {}",
            old.status(),
            runs(test_host.child_pid()),
            test_host.connections()
        );
        // sleep-ok: polls the session's handle replacement, for which there is no test subscription.
        tokio::time::sleep(Duration::from_millis(10)).await;
    };
    let entry = sup.sessions.lock().await.get("s1").unwrap().clone();
    assert!(session_status(&entry).0.is_live());
    let mut viewer = GridPeer::connect(&sup).await;
    assert!(matches!(
        viewer.attach(1, 1, "recovered-viewer").await,
        ControlMsg::Attached { .. }
    ));
    viewer
        .until("the recovered catch-up", |peer| peer.replayed.contains(&1))
        .await;
    viewer
        .writer
        .write_frame(&Frame::data(
            1,
            br#"{"t":"text","data":"recovered input"}"#.to_vec(),
        ))
        .await
        .expect("input");
    assert!(
        test_host.received_becomes(b"recovered input", WAIT).await,
        "recovered attachment delivers input"
    );
    assert!(recovered.status().caught_up);
    drop(viewer);
    end_discoverable(test_host);
}

/// An unsupported host stays final even though ordinary connection losses
/// now recover. Attach may give qualified Delete advice for a previously
/// identified terminal. Neither attach nor a retry pass may contact it.
#[farhelm_testtrace::test]
async fn readoption_leaves_a_nonpassing_midlife_reason_alone() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let (old, test_host) = readoption_runtime(&sup, &state).await;
    test_host.become_unreadable();
    wait_for(&old, "the permanent refusal", |host| {
        matches!(
            host.liveness(),
            Liveness::Unavailable {
                reason: crate::hosts::Unavailability::Connect(
                    crate::hosts::Unavailable::UnsupportedVersion(_)
                ),
                ..
            }
        )
    })
    .await;
    let connections = test_host.connections();
    // A failed reconnect can keep the original program's identity.
    // Delete still has to verify it and cover all the session's tabs.
    let mut viewer = GridPeer::connect(&sup).await;
    let reply = viewer.attach(1, 1, "viewer").await;
    let ControlMsg::Error {
        kind: ErrorKind::Unavailable,
        lasting_refusal: true,
        message,
        ..
    } = reply
    else {
        panic!("expected a lasting refusal, got {reply:?}");
    };
    assert!(message.contains("delete"), "{message}");
    let mut schedule = super::super::host_handover::ReadoptSchedule::default();
    assert_eq!(sup.readopt_pass(&mut schedule).await, None);
    assert_eq!(s1_terminal(&sup).await, Some(old));
    assert_eq!(test_host.connections(), connections);
    assert!(
        runs(test_host.child_pid()),
        "the final refusal left the child alone"
    );
    end_discoverable(test_host);
}

/// A retry of a runtime that already reported exit rebuilds its final
/// evidence without recording another exit. Lost connections must not turn
/// an exited session back into a live one or duplicate its transition.
#[farhelm_testtrace::test]
async fn readoption_replays_an_exited_runtime_without_recording_twice() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let (old, test_host) = readoption_runtime(&sup, &state).await;
    test_host.exit(7);
    wait_for(&old, "the first exit", |host| {
        matches!(host.liveness(), Liveness::Exited { .. })
    })
    .await;
    sup.reconcile_for_test().await;
    let recorded = sup.store.session("s1").await.unwrap().unwrap().outcome;
    assert!(matches!(
        recorded,
        LastOutcome::Exited {
            exit_code: Some(7),
            ..
        }
    ));
    readoption_make_unstable(&old, &test_host).await;
    assert!(sup.readopt_one("s1", 0, &old).await);
    let Some(recovered) = s1_terminal(&sup).await else {
        panic!("recovered host")
    };
    // The stand-in streams its durable exit record on this cue, as a real
    // host's Read would. Info alone withdraws the root, never records exit.
    test_host.exit(7);
    wait_for(&recovered, "the replayed exit", |host| {
        matches!(host.liveness(), Liveness::Exited { .. })
    })
    .await;
    let entry = sup.sessions.lock().await.get("s1").unwrap().clone();
    let observed = crate::service::status::observe_entry(&sup, &entry)
        .await
        .expect("observe");
    assert_eq!(observed.transition, None);
    assert_eq!(
        sup.store.session("s1").await.unwrap().unwrap().outcome,
        recorded
    );
    end_discoverable(test_host);
}

/// A runtime that failed after startup obeys the same final stop fence as
/// a placeholder. A retry that already adopted a replacement must abort it
/// if orderly shutdown gathered the old handle before installation.
#[farhelm_testtrace::test]
async fn readoption_of_a_midlife_runtime_cannot_install_after_a_stop() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let (old, test_host) = readoption_runtime(&sup, &state).await;
    readoption_make_unstable(&old, &test_host).await;
    let outcome = sup.probe_placeholder("s1", 0, None, &old).await;
    let RowHost::Adopted(adopted) = &outcome else {
        panic!("premise: the retry adopted a runtime")
    };
    let adopted = adopted.clone();
    sup.checkpoint_hosts_for_exit(Duration::from_secs(2)).await;
    assert!(!sup.install_readopted("s1", 0, &old, outcome).await);
    assert_eq!(s1_terminal(&sup).await, Some(old));
    wait_until_ended(&adopted).await;
    assert!(
        runs(test_host.child_pid()),
        "refusing an install never stops the host's child"
    );
    end_discoverable(test_host);
}

// ---- Recovering terminal tabs --------------------------------------------------------

/// A tab with a discoverable host and a durable launch record. The
/// constructor's initial retry pass has parked while the tab is healthy,
/// so later manual passes cannot race a startup retry of the same handle.
async fn readoption_tab_fixture(state: &StateDir) -> (Arc<Supervisor>, TestHost) {
    use super::super::host_tabs::HostTab;
    let passes = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let sup = Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        SupervisorTimeouts::default(),
        SupervisorSeams {
            // A placeholder that disappears before its tag was read
            // would otherwise need the machine's manager for cleanup.
            scopes: Arc::new(crate::scope::ScopeManager::disabled()),
            readoption_passes: Some(Arc::clone(&passes)),
            ..SupervisorSeams::default()
        },
    )
    .await
    .expect("supervisor");
    let socket = socket_in_state(state);
    let tag = crate::hosts::HostTag {
        session_id: "s1".into(),
        created_ns: 42,
        role: crate::hosts::HostRole::Tab {
            number: std::num::NonZeroU32::new(7),
            tab_id: "t1".into(),
            scoped: true,
        },
    }
    .encode()
    .expect("tab tag");
    let (host, test_host) = adopt_test_host_at(&socket, tag, None).await;
    let mut row = host_row("s1", &socket);
    row.terminal_address.clear(); // No agent host: this fixture isolates tab attribution.
    sup.store.insert_session(row, None).await.expect("row");
    let entry = Arc::new(entry_with(None, LastOutcome::Running));
    entry.session.host_tabs.lock().unwrap().push(HostTab {
        number: std::num::NonZeroU32::new(7),
        tab_id: "t1".into(),
        created_ns: 42,
        scoped: true,
        host,
        shell_reaped: false,
        end_failed: false,
        host_ended: false,
        failed_ends: 0,
        retry_at: None,
    });
    sup.sessions.lock().await.insert("s1".into(), entry);
    let starter = ProcessIdentity::read(test_host.child_pid()).expect("owned child's identity");
    let record = super::super::host_launch::LaunchHostRecord {
        socket: crate::hosts::HostName::parse(socket.file_name().unwrap().to_str().unwrap())
            .expect("host name"),
        starter: crate::hosts::HostProcess {
            pid: starter.pid,
            start: starter.start,
        },
    };
    let path = crate::launch::tab_host_record_path(state.path(), "s1", "t1");
    std::fs::create_dir_all(path.parent().unwrap()).expect("launch directory");
    std::fs::write(path, record.encode()).expect("tab record");
    let deadline = tokio::time::Instant::now() + WAIT;
    while passes.load(std::sync::atomic::Ordering::SeqCst) == 0 {
        assert!(
            tokio::time::Instant::now() < deadline,
            "initial retry pass never completed"
        );
        // sleep-ok: the pass counter establishes retry-task readiness before the test changes the tab.
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert!(runs(test_host.child_pid()), "premise: the tab's child runs");
    (sup, test_host)
}

/// Read the tab from its current session cell rather than a stale entry:
/// successful recovery must replace the cell's handle, not only make a
/// usable runtime elsewhere.
async fn readoption_tab(sup: &Supervisor) -> super::super::host_tabs::HostTab {
    let entry = sup
        .sessions
        .lock()
        .await
        .get("s1")
        .expect("session")
        .clone();
    super::super::host_tabs::find_host_tab(&entry.session.host_tabs, "t1").expect("tab")
}

/// A tab runtime recovers in place, keeping its identity, order, scope and
/// retry history. Restarting the agent must not reset that tab's backoff:
/// tabs belong to the session, rather than its agent's launch generation.
#[farhelm_testtrace::test]
async fn readoption_recovers_a_tab_without_resetting_its_metadata_or_count() {
    let state = StateDir::new();
    let (sup, test_host) = readoption_tab_fixture(&state).await;
    let old = readoption_tab(&sup).await;
    readoption_make_unstable(&old.host, &test_host).await;
    let mut schedule = super::super::host_handover::ReadoptSchedule::default();
    let now = tokio::time::Instant::now();
    assert!(
        sup.readopt_pass(&mut schedule).await.unwrap()
            >= now + crate::hosts::terminal::RECONNECT_WINDOW
    );
    schedule.make_tab_due("s1", "t1");
    sup.readopt_pass(&mut schedule).await;
    let recovered = readoption_tab(&sup).await;
    assert_ne!(recovered.host, old.host);
    assert!(matches!(
        recovered.host.liveness(),
        Liveness::Running { child: Some(_) }
    ));
    assert_eq!(
        (
            recovered.tab_id.as_str(),
            recovered.created_ns,
            recovered.scoped
        ),
        ("t1", 42, true)
    );
    assert_eq!(schedule.tab_attempts("s1", "t1"), Some(1));
    assert_eq!(sup.readopt_pass(&mut schedule).await, None);

    let current = sup.sessions.lock().await.get("s1").unwrap().clone();
    // Agent Restart temporarily hides the session entry but keeps its tab
    // cell in restarting_tabs. That phase must not erase the tab's history.
    sup.restarting_tabs
        .lock()
        .unwrap()
        .insert("s1".into(), Arc::clone(&current.session.host_tabs));
    sup.sessions.lock().await.remove("s1");
    assert_eq!(sup.readopt_pass(&mut schedule).await, None);
    assert_eq!(schedule.tab_attempts("s1", "t1"), Some(1));
    sup.sessions.lock().await.insert("s1".into(), current);
    sup.restarting_tabs.lock().unwrap().remove("s1");
    assert!(
        runs(test_host.child_pid()),
        "recovery left the same tab program running"
    );
    end_discoverable(test_host);
}

/// Startup placeholders learn ordering, number and scope from the recovered tag.
/// An ordinary runtime's failed retry must instead keep the metadata it
/// already knew. A permanent refusal stops the latter's retries.
#[farhelm_testtrace::test]
async fn readoption_learns_a_tab_placeholders_tag_and_keeps_known_metadata_on_failure() {
    let state = StateDir::new();
    let (sup, test_host) = readoption_tab_fixture(&state).await;
    let old = readoption_tab(&sup).await;
    old.host.abort();
    wait_until_ended(&old.host).await;
    let placeholder =
        HostTerminal::unavailable(test_host.socket(), crate::hosts::Unavailability::Busy, None);
    let entry = sup.sessions.lock().await.get("s1").unwrap().clone();
    {
        let mut tabs = entry.session.host_tabs.lock().unwrap();
        tabs[0].host = placeholder.clone();
        tabs[0].created_ns = u64::MAX;
        tabs[0].number = None;
        tabs[0].scoped = false;
    }
    assert!(sup.readopt_tab_one("s1", "t1", &placeholder).await);
    let recovered = readoption_tab(&sup).await;
    assert_eq!((recovered.created_ns, recovered.scoped), (42, true));
    assert_eq!(recovered.tab_info().number, Some(7));
    readoption_make_unstable(&recovered.host, &test_host).await;
    test_host.become_unreadable();
    assert!(!sup.readopt_tab_one("s1", "t1", &recovered.host).await);
    let failed = readoption_tab(&sup).await;
    assert!(failed.host.is_placeholder());
    assert!(!failed.host.liveness().may_readopt());
    assert_eq!((failed.created_ns, failed.scoped), (42, true));
    assert_eq!(failed.tab_info().number, Some(7));
    let connections = test_host.connections();
    let mut schedule = super::super::host_handover::ReadoptSchedule::default();
    assert_eq!(sup.readopt_pass(&mut schedule).await, None);
    assert_eq!(test_host.connections(), connections);
    end_discoverable(test_host);
}

/// A failed close belongs to the reap, even if its frozen status would
/// otherwise qualify for recovery. Installing a new runtime would undo
/// the close's deliberate abort and restart a fight with shutdown.
#[farhelm_testtrace::test]
async fn readoption_leaves_an_end_failed_tab_to_the_reap() {
    let state = StateDir::new();
    let (sup, test_host) = readoption_tab_fixture(&state).await;
    let old = readoption_tab(&sup).await;
    readoption_make_unstable(&old.host, &test_host).await;
    let entry = sup.sessions.lock().await.get("s1").unwrap().clone();
    entry.session.host_tabs.lock().unwrap()[0].end_failed = true;
    let connections = test_host.connections();
    let mut schedule = super::super::host_handover::ReadoptSchedule::default();
    assert_eq!(sup.readopt_pass(&mut schedule).await, None);
    assert!(!sup.readopt_tab_one("s1", "t1", &old.host).await);
    assert_eq!(readoption_tab(&sup).await.host, old.host);
    assert_eq!(test_host.connections(), connections);
    end_discoverable(test_host);
}

/// A checked exit awaiting another sweep has no failed-end mark.
/// Reconnecting before the next check could put the shell back on
/// screen and lose the deadline. Even an already queued adoption
/// must leave the check to the reap (R-NN9S9).
#[farhelm_testtrace::test]
async fn readoption_leaves_a_tab_with_a_checked_exit_to_the_reap() {
    let state = StateDir::new();
    let (sup, peer) = readoption_tab_fixture(&state).await;
    let old = readoption_tab(&sup).await;
    old.host.abort();
    wait_until_ended(&old.host).await;
    let host = HostTerminal::unavailable(peer.socket(), crate::hosts::Unavailability::Busy, None);
    let entry = sup.sessions.lock().await.get("s1").unwrap().clone();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(60);
    {
        let mut tabs = entry.session.host_tabs.lock().unwrap();
        tabs[0].host = host.clone();
        tabs[0].shell_reaped = true;
        tabs[0].retry_at = Some(deadline);
    }
    assert!(host.liveness().may_readopt() && !readoption_tab(&sup).await.end_failed);
    assert!(sup.session_tabs(&entry).is_empty() && runs(peer.child_pid()));
    let connections = peer.connections();
    let mut schedule = super::super::host_handover::ReadoptSchedule::default();
    assert_eq!(sup.readopt_pass(&mut schedule).await, None);
    assert!(!sup.readopt_tab_one("s1", "t1", &host).await);
    assert!(
        !sup.install_readopted_tab("s1", &entry.session.host_tabs, &host, old)
            .await
    );
    assert_eq!(peer.connections(), connections);
    assert!(sup.session_tabs(&entry).is_empty());
    assert_eq!(readoption_tab(&sup).await.retry_at, Some(deadline));
    end_discoverable(peer);
}

/// A vanished placeholder becomes a finished tab that the normal close
/// can remove with its record. Merely forgetting it during the retry
/// would bypass that cleanup and leave the launch record behind.
#[farhelm_testtrace::test]
async fn readoption_of_a_gone_tab_leaves_its_record_for_the_reaps_close() {
    let state = StateDir::new();
    let (sup, test_host) = readoption_tab_fixture(&state).await;
    let old = readoption_tab(&sup).await;
    old.host.abort();
    wait_until_ended(&old.host).await;
    let placeholder =
        HostTerminal::unavailable(test_host.socket(), crate::hosts::Unavailability::Busy, None);
    let entry = sup.sessions.lock().await.get("s1").unwrap().clone();
    {
        let mut tabs = entry.session.host_tabs.lock().unwrap();
        tabs[0].host = placeholder.clone();
        tabs[0].created_ns = u64::MAX;
        tabs[0].number = None;
        tabs[0].scoped = false;
    }
    end_discoverable(test_host);
    let record = crate::launch::tab_host_record_path(state.path(), "s1", "t1");
    assert!(
        record.exists(),
        "premise: the tab still has its launch record"
    );
    assert!(!sup.readopt_tab_one("s1", "t1", &placeholder).await);
    let gone = readoption_tab(&sup).await;
    assert_eq!(gone.host.liveness(), Liveness::Gone);
    assert!(gone.reap_due());
    assert!(
        record.exists(),
        "re-adoption leaves record removal to close"
    );
    let lifecycle = sup.lifecycle_locks.claim("s1").await;
    sup.close_host_tab_under_claim(
        &lifecycle,
        &entry,
        "t1",
        gone.host,
        super::super::host_tabs::CloseSource::Ticker,
    )
    .await
    .expect("reap closes the gone tab");
    assert!(entry.session.host_tabs.lock().unwrap().is_empty());
    assert!(!record.exists(), "close removed the record");
}

/// Gone evidence from a retry must keep the process pinned by the old
/// runtime: removing a socket alone cannot authorize forgetting a host
/// whose process still exists. The stand-in's peer is this test process,
/// so this test checks the identity without trying to end that peer.
#[farhelm_testtrace::test]
async fn readoption_of_a_gone_tab_keeps_its_adopted_process() {
    let state = StateDir::new();
    let (sup, test_host) = readoption_tab_fixture(&state).await;
    let old = readoption_tab(&sup).await;
    readoption_make_unstable(&old.host, &test_host).await;
    let adopted = old
        .host
        .adopted_process()
        .expect("premise: runtime pinned its host");
    assert_eq!(adopted.pid, std::process::id());
    end_discoverable(test_host);
    assert!(!sup.readopt_tab_one("s1", "t1", &old.host).await);
    let gone = readoption_tab(&sup).await;
    assert_eq!(gone.host.liveness(), Liveness::Gone);
    assert_eq!(gone.host.adopted_process(), Some(adopted));
}

/// A tab probe cannot resurrect a cell replaced by another session entry,
/// or install after orderly stop. Both refusals must stop the runtime the
/// probe made, while leaving the tab's host and program alive.
#[farhelm_testtrace::test]
async fn readoption_of_a_tab_obeys_the_cell_and_stop_fences() {
    let state = StateDir::new();
    let (sup, test_host) = readoption_tab_fixture(&state).await;
    let old = readoption_tab(&sup).await;
    readoption_make_unstable(&old.host, &test_host).await;
    let entry = sup.sessions.lock().await.get("s1").unwrap().clone();
    let made = sup.probe_readopted_tab("s1", &old).await;
    assert!(matches!(made.host.liveness(), Liveness::Running { .. }));
    let made_host = made.host.clone();
    let replacement = Arc::new(entry_with(None, LastOutcome::Running));
    sup.sessions
        .lock()
        .await
        .insert("s1".into(), Arc::clone(&replacement));
    assert!(
        !sup.install_readopted_tab("s1", &entry.session.host_tabs, &old.host, made)
            .await
    );
    assert!(replacement.session.host_tabs.lock().unwrap().is_empty());
    wait_until_ended(&made_host).await;
    sup.sessions
        .lock()
        .await
        .insert("s1".into(), Arc::clone(&entry));
    let made = sup.probe_readopted_tab("s1", &old).await;
    let made_host = made.host.clone();
    sup.checkpoint_hosts_for_exit(Duration::from_secs(2)).await;
    assert!(
        !sup.install_readopted_tab("s1", &entry.session.host_tabs, &old.host, made)
            .await
    );
    assert_eq!(readoption_tab(&sup).await.host, old.host);
    wait_until_ended(&made_host).await;
    assert!(
        runs(test_host.child_pid()),
        "fence refusals leave the tab's child alone"
    );
    end_discoverable(test_host);
}

/// Restart republication must wake a retry task that already observed the
/// session off-map. No new liveness event follows publication, and the
/// task has no due retry while it cannot act on that session's tabs.
#[farhelm_testtrace::test]
async fn readoption_republication_wakes_a_tab_after_the_restart_window() {
    let state = StateDir::new();
    let (sup, test_host) = readoption_tab_fixture(&state).await;
    let old = readoption_tab(&sup).await;
    old.host.abort();
    wait_until_ended(&old.host).await;
    let placeholder =
        HostTerminal::unavailable(test_host.socket(), crate::hosts::Unavailability::Busy, None);
    let entry = sup.sessions.lock().await.get("s1").unwrap().clone();
    entry.session.host_tabs.lock().unwrap()[0].host = placeholder.clone();
    {
        let mut sessions = sup.sessions.lock().await;
        sup.restarting_tabs
            .lock()
            .unwrap()
            .insert("s1".into(), Arc::clone(&entry.session.host_tabs));
        sessions.remove("s1");
    }
    let passes = sup
        .seams
        .readoption_passes
        .as_ref()
        .expect("fixture pass counter");
    let before = passes.load(std::sync::atomic::Ordering::SeqCst);
    sup.readoption_wake.notify_one();
    let deadline = tokio::time::Instant::now() + WAIT;
    while passes.load(std::sync::atomic::Ordering::SeqCst) == before {
        assert!(
            tokio::time::Instant::now() < deadline,
            "retry task never observed the off-map window"
        );
        // sleep-ok: verifies the background retry pass finished while the session was hidden.
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert!(
        !sup.sessions.lock().await.contains_key("s1"),
        "premise: pass completed with the session hidden"
    );
    {
        let mut sessions = sup.sessions.lock().await;
        sessions.insert("s1".into(), entry.clone());
        sup.restarting_tabs.lock().unwrap().remove("s1");
        // Both successful and failed Restart publications use this fence
        // while holding the map. Its wake is the only event after the
        // retry task was shown to have parked above.
        sup.fence_republished_tabs(&entry.session.host_tabs);
    }
    let deadline = tokio::time::Instant::now() + WAIT;
    loop {
        let tab = readoption_tab(&sup).await;
        if tab.host != placeholder
            && matches!(tab.host.liveness(), Liveness::Running { child: Some(_) })
        {
            break;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "no recovery after republication; status {:?}, child alive {}",
            tab.host.status(),
            runs(test_host.child_pid())
        );
        // sleep-ok: the session cell's replaced tab handle is the recovery oracle.
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(
        runs(test_host.child_pid()),
        "recovery preserved the tab program"
    );
    end_discoverable(test_host);
}

/// Failed retry placeholders must keep the previously adopted process
/// until a later gone outcome's cleanup can confirm it ended. Otherwise
/// a transient timeout followed by a missing socket can leak that host.
/// The child pinned with it is kept too: a Delete that ends the adopted
/// host needs it as a sweep root (R-KQHJK), or an unscoped program that
/// lost its marker could outlive the session.
///
/// While that host still runs, a Delete whose user saw no tabs refuses, even
/// though the tab strip hides a tab that reads gone: only its socket file is
/// known to be missing, so its shell may still be at work (R-9BG71).
#[farhelm_testtrace::test]
async fn readoption_keeps_a_tabs_adopted_process_through_a_failed_retry_then_gone() {
    let state = StateDir::new();
    let (sup, test_host) = readoption_tab_fixture(&state).await;
    let old = readoption_tab(&sup).await;
    readoption_make_unstable(&old.host, &test_host).await;
    let adopted = old
        .host
        .adopted_process()
        .expect("premise: the running tab pinned its host");
    let pinned = old.host.status();
    let child = (pinned.child_pid, pinned.child_start);
    assert!(
        child.0 > 1 && child.1.is_some(),
        "premise: the running tab pinned its child"
    );
    test_host.set_answering(false);
    assert!(!sup.readopt_tab_one("s1", "t1", &old.host).await);
    let failed = readoption_tab(&sup).await;
    assert!(
        matches!(
            failed.host.liveness(),
            Liveness::Unavailable {
                reason: crate::hosts::Unavailability::Connect(crate::hosts::Unavailable::Timeout),
                ..
            }
        ),
        "premise: a passing retry failure, got {:?}",
        failed.host.liveness()
    );
    assert!(failed.host.is_placeholder());
    assert_eq!(failed.host.adopted_process(), Some(adopted));
    end_discoverable(test_host);
    assert!(!sup.readopt_tab_one("s1", "t1", &failed.host).await);
    let gone = readoption_tab(&sup).await;
    assert_eq!(gone.host.liveness(), Liveness::Gone);
    assert_eq!(gone.host.adopted_process(), Some(adopted));
    let kept = gone.host.status();
    assert_eq!(
        (kept.child_pid, kept.child_start),
        child,
        "the child stays pinned as a sweep root"
    );
    // The peer is this test process, still alive: do not ask close to end
    // it. Keeping its identity is what makes close refuse to forget it.
    assert_eq!(adopted.pid, std::process::id());
    let request = ControlMsg::DeleteSession {
        expected_agent_instance: None,
        force_damaged_records: false,
        bulk_replace: false,
        req_id: 1,
        session_id: "s1".into(),
        guard: farhelm_proto::DeleteGuard::NoTabs,
        refuse_if_agent_request_in_flight: false,
    };
    let refused = refusal(
        control_reply(&sup, request).await,
        "a gone tab whose host still runs",
    );
    assert!(
        refused.contains("lost its connection to a terminal tab"),
        "{refused}"
    );
}

/// Adoption can succeed and its runtime fail before the probe installs it.
/// That result is still the new runtime, with its own pinned host process,
/// rather than a failed-adoption placeholder inheriting the old peer.
/// Exercising the post-probe policy directly makes this race deterministic.
#[farhelm_testtrace::test]
async fn readoption_keeps_a_new_runtime_that_became_unavailable_before_install() {
    let state = StateDir::new();
    let (sup, test_host) = readoption_tab_fixture(&state).await;
    let adopted = readoption_tab(&sup).await;
    let peer = adopted
        .host
        .adopted_process()
        .expect("the new runtime pinned its host");
    readoption_make_unstable(&adopted.host, &test_host).await;
    let old = super::super::host_tabs::HostTab {
        host: HostTerminal::unavailable(
            test_host.socket(),
            crate::hosts::Unavailability::Busy,
            None,
        ),
        created_ns: u64::MAX,
        number: None,
        scoped: false,
        ..adopted.clone()
    };
    assert_eq!(
        old.host.adopted_process(),
        None,
        "premise: old startup placeholder pinned no process"
    );
    let result = adopted.clone().after_retry(&old);
    assert_eq!(
        result.host, adopted.host,
        "keep the exact successfully adopted runtime"
    );
    assert!(!result.host.is_placeholder());
    assert_eq!(result.host.adopted_process(), Some(peer));
    assert_eq!((result.created_ns, result.scoped), (42, true));
    end_discoverable(test_host);
}

/// A host runtime that nothing stops explicitly still cancels its encode
/// when the tokio runtime that owns it drops, so that drop finishes at once.
///
/// Why: a runtime no stop reaches (one a re-adoption made and had not yet
/// installed when the process stopped, or every runtime when the stop could
/// not take the session map's lock in time) is ended only by the process's
/// tokio runtime dropping its task, and that drop waits for the blocking
/// pool: an encode the runtime started would otherwise hold the exit, and
/// the state directory's claim, for as long as it takes. Spec: on a runtime
/// the test owns, a stand-in host's runtime whose every encode is held at a
/// closed gate, with a checkpoint due after any output, starts an encode
/// once it is sent output (premise: the encode reached the gate); with the
/// terminal's handle still held and no abort, dropping the tokio runtime
/// takes under 2 s (the gate's own limit is 30 s), and the encode left the
/// gate by its cancel.
#[farhelm_testtrace::test]
fn a_runtime_dropped_with_its_tokio_runtime_cancels_its_encode() {
    let gate = crate::hosts::terminal::EncodeGate::closed();
    let runtime = tokio::runtime::Runtime::new().expect("a runtime");
    let (host, test_host) = runtime.block_on(async {
        let (host, test_host) = adopt_test_host_with(
            TestHostSpec {
                options: Some(crate::hosts::HostTerminalOptions {
                    encode_gate: Some(gate.clone()),
                    checkpoints: crate::hosts::CheckpointPolicy {
                        min_bytes: 1,
                        max_bytes: 1,
                        stop_min_bytes: 0,
                    },
                    ..test_host_options(None)
                }),
                ..TestHostSpec::default()
            },
            crate::hosts::Adoption::Fresh,
        )
        .await;
        test_host.output(b"output for a checkpoint\r\n");
        let held = gate.clone();
        let entered = tokio::task::spawn_blocking(move || held.wait_entered(WAIT))
            .await
            .expect("the wait");
        assert!(entered, "premise: an encode reached the gate");
        (host, test_host)
    });
    let dropping = std::time::Instant::now();
    drop(runtime);
    assert!(
        dropping.elapsed() < Duration::from_secs(2),
        "the encode held the runtime's drop for {:?}",
        dropping.elapsed()
    );
    assert!(gate.cancelled(), "the encode left the gate by its cancel");
    assert!(!gate.expired());
    drop(host);
    drop(test_host);
}

/// A platform that didn't report the peer at adoption can still
/// support Delete. The host must identify itself on the new connection
/// before Delete can end it (R-1THJK). Use a real host so the test
/// checks its process and unmarked child as well as the session row.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn unconditional_delete_rechecks_a_tab_adopted_without_a_peer_identity() {
    let f = ClosingTab::scopeless().await;
    let (host, child) = f.start(Some(false)).await;
    let unnamed = HostTerminal::unnamed_at_for_test(&f.socket, crate::hosts::Unavailability::Busy);
    assert!(!unnamed.is_startup_placeholder() && unnamed.adopted_process().is_none());
    f.entry.session.host_tabs.lock().unwrap()[0].host = unnamed;
    assert_eq!(host.is_running(), Ok(true));
    assert_eq!(child.is_running(), Ok(true));

    let reply = delete_with_force(
        &f.sup,
        &f.id,
        farhelm_proto::DeleteGuard::Unconditional,
        false,
    )
    .await;
    assert!(
        matches!(reply, ControlMsg::SessionDeleted { .. }),
        "{reply:?}"
    );
    assert_eq!(host.is_running(), Ok(false));
    assert_eq!(child.is_running(), Ok(false));
    assert!(!f.record.try_exists().unwrap());
    assert!(f.sup.store.session(&f.id).await.unwrap().is_none());
}

/// Losing the record after reload must not turn a named tab into an
/// unknown process. Force checks its tag and ends both the host and
/// its unmarked shell over the verified connection (R-DMQQK).
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn force_delete_checks_a_tab_placeholder_after_record_damage() {
    let f = ClosingTab::scopeless().await;
    let (host, child) = f.start(Some(false)).await;
    let _guard = KillHostOnDrop(host);
    std::fs::write(&f.record, b"").unwrap();
    assert!(f.tab().host.is_startup_placeholder());
    assert_eq!(host.is_running(), Ok(true));
    assert_eq!(child.is_running(), Ok(true));
    let reply = delete_with_force(
        &f.sup,
        &f.id,
        farhelm_proto::DeleteGuard::Unconditional,
        true,
    )
    .await;
    assert!(
        matches!(reply, ControlMsg::SessionDeleted { .. }),
        "{reply:?}"
    );
    assert_eq!(host.is_running(), Ok(false));
    assert_eq!(child.is_running(), Ok(false));
}

/// A stale socket name alone cannot prove ownership. Even with a damaged
/// record, an answering host for another session rules out the offer and
/// must also defeat a previously confirmed force-delete.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn a_foreign_tab_placeholder_blocks_delete_after_record_damage() {
    let f = ClosingTab::scopeless().await;
    std::fs::write(&f.record, b"").unwrap();
    let peer = start_test_host_at(&f.socket, agent_tag("other"), false);
    for force in [false, true] {
        assert!(runs(peer.child_pid()));
        let reply = delete_with_force(
            &f.sup,
            &f.id,
            farhelm_proto::DeleteGuard::Unconditional,
            force,
        )
        .await;
        assert!(
            matches!(&reply, ControlMsg::Error { kind: ErrorKind::Conflict, message, .. } if message.contains("another terminal")),
            "{reply:?}"
        );
        assert!(!peer.shutdown_seen() && runs(peer.child_pid()));
        assert!(f.sup.store.session(&f.id).await.unwrap().is_some());
    }
    peer.close().await;
}

/// A startup placeholder never learns whether the agent exited. An
/// ended-agent Delete has to use the fresh answer at its socket. A live
/// agent needs consent unless its launch record establishes a run the
/// session no longer holds (R-9BG71, R-QNMRT). A gone host and a host
/// reporting an exit both satisfy the guard even without that record.
#[farhelm_testtrace::test]
async fn an_ended_agent_delete_uses_the_settled_main_placeholder() {
    use crate::service::core::DeleteMode;
    use crate::service::handlers::prepare_session_delete;
    use farhelm_proto::DeleteGuard;

    for recorded in [false, true] {
        let state = StateDir::new();
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            scopeless_seams(),
        )
        .await
        .unwrap();
        let socket = socket_in_state(&state);
        if recorded {
            record_s1(&state, &socket);
        }
        let placeholder =
            HostTerminal::unavailable(&socket, crate::hosts::Unavailability::Busy, None);
        assert!(placeholder.is_startup_placeholder() && placeholder.probe().is_err());
        let entry = entry_with(Some(placeholder), LastOutcome::Running);
        let _admission = sup.working_copy_operations.lock().await;
        let _lifecycle = sup.lifecycle_locks.claim("s1").await;
        let prepare =
            |guard| prepare_session_delete(&sup, &entry, "s1", guard, DeleteMode::Ordinary);

        let live = start_test_host_at(&socket, agent_tag("s1"), false);
        assert!(runs(live.child_pid()));
        let result = prepare(DeleteGuard::AgentEnded).await;
        if recorded {
            result.expect("a verified leftover run");
        } else {
            let refusal = result.err().expect("the live agent needs consent");
            assert_eq!(refusal.kind, ErrorKind::Conflict);
            assert!(
                refusal.message.contains("agent is still running"),
                "{refusal:?}"
            );
            assert_delete_advice(&refusal.message, false);
        }
        assert_eq!(live.connections(), 1);
        assert!(runs(live.child_pid()) && !live.shutdown_seen());
        live.close().await;

        let exited = start_test_host(TestHostSpec {
            socket: Some(socket.clone()),
            tag: agent_tag("s1"),
            exited: Some(0),
            ..TestHostSpec::default()
        });
        exited.kill_child();
        assert!(!runs(exited.child_pid()));
        prepare(DeleteGuard::NothingAlive)
            .await
            .expect("the host reported an exit");
        assert_eq!(exited.connections(), 1);
        exited.close().await;
        assert!(!socket.try_exists().unwrap());
        prepare(DeleteGuard::AgentEnded)
            .await
            .expect("the host is gone");
    }
}

/// A main placeholder can outlast the problem that prevented adoption.
/// With consent to end the agent, a no-tabs Delete can prepare teardown
/// if the host now identifies itself as this session's agent. Even at
/// the agent's recorded socket a live tab counts, and an unreadable tag
/// leaves the role uncertain. Both must refuse before teardown. Only the
/// open tab can be covered by a fresh question. The unreadable host has
/// to be named as a possible tab even though the record is the agent's.
#[farhelm_testtrace::test]
async fn no_tabs_delete_checks_the_host_at_a_main_placeholders_socket() {
    let tab_tag = crate::hosts::HostTag {
        session_id: "s1".into(),
        created_ns: 1,
        role: crate::hosts::HostRole::Tab {
            number: None,
            tab_id: "t1".into(),
            scoped: false,
        },
    }
    .encode()
    .expect("encode the tab's tag");
    for (tag, reason) in [
        (agent_tag("s1"), None),
        (tab_tag, Some("1 terminal tab open")),
        (Vec::new(), Some("cannot be read")),
    ] {
        let state = StateDir::new();
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            scopeless_seams(),
        )
        .await
        .expect("supervisor");
        let socket = socket_in_state(&state);
        let test_host = start_test_host_at(&socket, tag, false);
        record_s1(&state, &socket);
        let placeholder =
            HostTerminal::unavailable(&socket, crate::hosts::Unavailability::Busy, None);
        assert!(placeholder.is_placeholder() && placeholder.probe().is_err());
        let entry = entry_with(Some(placeholder), LastOutcome::Running);
        let _admission = sup.working_copy_operations.lock().await;
        let _lifecycle = sup.lifecycle_locks.claim("s1").await;
        assert!(runs(test_host.child_pid()), "premise: the child runs");

        let result = sup
            .still_alive_for_delete(
                &entry,
                farhelm_proto::DeleteGuard::NoTabs,
                crate::service::core::DeleteMode::Ordinary,
            )
            .await;
        match reason {
            Some("cannot be read") => {
                let refusal = result.err().expect("standing refusal");
                let error = refusal
                    .downcast_ref::<RequestError>()
                    .expect("whole refusal");
                assert_eq!(error.kind, ErrorKind::DeleteNeedsUnconditional);
                assert!(
                    error.message.contains("main program or a terminal tab"),
                    "{error:?}"
                );
                assert!(!error.message.contains("try again"), "{error:?}");
            }
            Some(open) => {
                let (refused, checked) = result.expect("retryable refusal");
                let refused = refused.expect("an open tab refuses Delete");
                assert!(refused.contains(open), "{refused}");
                assert!(checked.is_none());
            }
            None => {
                let (refused, checked) = result.expect("settle the main terminal's record");
                assert_eq!(refused, None);
                assert!(checked.is_some(), "the guard kept the settled host");
                assert!(sup.prepare_teardown(&entry, "s1", checked).await.is_ok());
            }
        }
        assert_eq!(test_host.connections(), 1, "settle the socket once");
        assert!(runs(test_host.child_pid()));
        assert!(!test_host.shutdown_seen());
        test_host.close().await;
    }
}

/// Delete of a session whose agent terminal is a startup placeholder settles
/// the launch record naming its socket, as for a session with no runtime,
/// rather than taking the placeholder for a runtime that holds the host.
///
/// Why: a placeholder (a host a restarted supervisor could not adopt) holds
/// no connection and adopted no process. Delete leaves the record of a
/// socket a runtime holds to that runtime; doing so for a placeholder would
/// skip the record's settling, whose first-stage fence keeps a recorded
/// start from binding the socket after Delete looked, and would reach the
/// host over a new connection instead. Spec: with `s1`'s entry holding a
/// placeholder for a socket served by a stand-in tagged as `s1`'s agent, and
/// a launch record naming that socket whose recorded first stage is a live
/// process that is not a host (a `sleep`, which the verified signal never
/// signals), a no-tabs Delete and an unconditional Delete both refuse
/// for the recorded start (naming its process) without connecting to
/// the stand-in. The recorded process still runs and the row is kept.
#[farhelm_testtrace::test]
async fn delete_settles_the_record_of_a_startup_placeholders_socket() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let socket = socket_in_state(&state);
    let test_host = start_test_host_at(&socket, agent_tag("s1"), false);
    let placeholder = HostTerminal::unavailable(
        &socket,
        crate::hosts::Unavailability::Connect(crate::hosts::Unavailable::Timeout),
        None,
    );
    sup.store
        .insert_session(host_row("s1", &socket), None)
        .await
        .expect("insert the session's row");
    sup.sessions.lock().await.insert(
        "s1".to_string(),
        Arc::new(entry_with(Some(placeholder), LastOutcome::Running)),
    );
    let starter = OwnedChild(
        std::process::Command::new("sleep")
            .arg("60")
            .spawn()
            .expect("start a stand-in first stage"),
    );
    let identity =
        ProcessIdentity::read(starter.0.id()).expect("the stand-in first stage's identity");
    assert!(
        runs(identity.pid),
        "premise: the stand-in first stage runs before Delete"
    );
    let record = super::super::host_launch::LaunchHostRecord {
        socket: crate::hosts::HostName::parse(socket.file_name().unwrap().to_str().unwrap())
            .expect("a socket name this supervisor makes"),
        starter: crate::hosts::HostProcess {
            pid: identity.pid,
            start: identity.start,
        },
    };
    let artifacts = crate::launch::LaunchArtifacts::for_launch(state.path(), "s1", 0);
    std::fs::create_dir_all(artifacts.host().parent().unwrap()).expect("launch dir");
    std::fs::write(artifacts.host(), record.encode()).expect("write the launch record");

    for guard in [
        farhelm_proto::DeleteGuard::NoTabs,
        farhelm_proto::DeleteGuard::Unconditional,
    ] {
        let refused = refusal(
            delete_s1(&sup, guard).await,
            "a recorded start that cannot be fenced keeps the session",
        );
        assert!(
            refused.contains(&format!("process {}", identity.pid)),
            "{guard:?} refused for the recorded start: {refused}"
        );
    }
    assert_eq!(
        test_host.connections(),
        0,
        "the placeholder's host was reached only through its record"
    );
    assert!(runs(identity.pid), "the recorded process was not signalled");
    assert!(
        sup.store.session("s1").await.expect("read").is_some(),
        "the row is kept"
    );
    drop(starter);
    drop(test_host);
    let _ = std::fs::remove_file(&socket);
}

// ---- Attaching a host terminal as a grid --------------------------------------------

/// A viewer connected to the supervisor the way the helm is, over the
/// supervisor's own connection handler, applying each grid channel's
/// messages to a test client of its own.
struct GridPeer {
    reader: farhelm_proto::io::FrameReader<tokio::io::ReadHalf<tokio::io::DuplexStream>>,
    writer: farhelm_proto::io::FrameWriter<tokio::io::WriteHalf<tokio::io::DuplexStream>>,
    server: tokio::task::JoinHandle<anyhow::Result<()>>,
    /// Each grid channel's client.
    clients: HashMap<u32, crate::grid_output::test_client::TestClient>,
    /// Channels whose `ReplayComplete` arrived.
    replayed: std::collections::HashSet<u32>,
    /// Every `Detached` that arrived, by channel.
    detached: HashMap<u32, farhelm_proto::DetachCode>,
    /// Check what the viewer can display independently of what it does with the code.
    detach_reasons: HashMap<u32, String>,
    /// Every `Detached` that arrived, in order: what shows a channel was
    /// told twice, which `detached` (one code per channel) would hide.
    detach_log: Vec<(u32, farhelm_proto::DetachCode)>,
    /// Replies to requests, by request id.
    replies: HashMap<u64, ControlMsg>,
}

impl Drop for GridPeer {
    fn drop(&mut self) {
        self.server.abort();
    }
}

impl GridPeer {
    /// Connect to `sup` and complete the handshake.
    async fn connect(sup: &Arc<Supervisor>) -> GridPeer {
        let (client_side, server_side) = tokio::io::duplex(1 << 20);
        let server = tokio::spawn(crate::service::connection::handle_connection(
            Arc::clone(sup),
            server_side,
        ));
        let (read_half, write_half) = tokio::io::split(client_side);
        let mut peer = GridPeer {
            reader: farhelm_proto::io::FrameReader::new(read_half),
            writer: farhelm_proto::io::FrameWriter::new(write_half),
            server,
            clients: HashMap::new(),
            replayed: Default::default(),
            detached: HashMap::new(),
            detach_reasons: HashMap::new(),
            detach_log: Vec::new(),
            replies: HashMap::new(),
        };
        tokio::time::timeout(
            WAIT,
            farhelm_proto::io::handshake(&mut peer.reader, &mut peer.writer, "helm"),
        )
        .await
        .expect("the supervisor answers the handshake")
        .expect("handshake");
        peer
    }

    async fn send(&mut self, message: &ControlMsg) {
        self.writer
            .write_control(message)
            .await
            .expect("write a control frame");
    }

    /// Attach `s1`'s agent on `channel` under `lease`, and return the reply.
    async fn attach(&mut self, req_id: u64, channel: u32, lease: &str) -> ControlMsg {
        self.attach_session(req_id, "s1", channel, lease).await
    }

    /// Attach `session`'s agent on `channel` under `lease`, and return the
    /// reply.
    async fn attach_session(
        &mut self,
        req_id: u64,
        session: &str,
        channel: u32,
        lease: &str,
    ) -> ControlMsg {
        self.send_attach(req_id, session, channel, lease).await;
        self.attach_reply(req_id, channel).await
    }

    /// Send an attach of `session`'s agent without waiting for its reply,
    /// for a test that must do something while the attach is in flight;
    /// [`Self::attach_reply`] collects the reply.
    async fn send_attach(&mut self, req_id: u64, session: &str, channel: u32, lease: &str) {
        self.send(&ControlMsg::Attach {
            req_id,
            session_id: session.to_string(),
            channel,
            cols: 80,
            rows: 24,
            terminal: TerminalSelector::default(),
            lease: lease.to_string(),
            if_unowned: false,
            stream: farhelm_proto::StreamKind::Grid,
        })
        .await;
    }

    /// The reply to the attach [`Self::send_attach`] sent as `req_id` on
    /// `channel`, setting up the channel's client when it was attached.
    async fn attach_reply(&mut self, req_id: u64, channel: u32) -> ControlMsg {
        self.until("the attach's reply", |peer| {
            peer.replies.contains_key(&req_id)
        })
        .await;
        let reply = self.replies.remove(&req_id).expect("the reply");
        if matches!(reply, ControlMsg::Attached { .. }) {
            self.clients
                .insert(channel, crate::grid_output::test_client::TestClient::new());
        }
        reply
    }

    /// Read and file one frame.
    async fn read_one(&mut self) {
        let frame = self
            .reader
            .read_frame()
            .await
            .expect("read a frame")
            .expect("the connection stays open");
        match frame.kind {
            FrameKind::Data => {
                self.clients
                    .get_mut(&frame.channel)
                    .expect("data only on an attached channel")
                    .apply(&frame.body);
            }
            FrameKind::Control => match parse_control(&frame).expect("a control frame") {
                ControlMsg::ReplayComplete { channel } => {
                    self.replayed.insert(channel);
                }
                ControlMsg::Detached {
                    channel,
                    code,
                    reason,
                } => {
                    self.detached.insert(channel, code);
                    self.detach_reasons.insert(channel, reason);
                    self.detach_log.push((channel, code));
                }
                ControlMsg::SessionsChanged => {}
                reply => {
                    let req_id = reply.reply_req_id().expect("a reply to a request");
                    self.replies.insert(req_id, reply);
                }
            },
        }
    }

    /// Type `text` into the terminal attached on `channel`, as the grid's
    /// `text` input message. Unlike the helm's client, this sends it whatever
    /// the supervisor said about the channel before.
    async fn type_text(&mut self, channel: u32, text: &str) {
        let message = serde_json::json!({ "t": "text", "data": text });
        self.writer
            .write_frame(&Frame::data(channel, message.to_string().into_bytes()))
            .await
            .expect("write input");
    }

    /// A round trip on this connection: a `ListSessions` sent as `req_id`,
    /// and every frame up to its reply read and filed.
    ///
    /// The connection handles input, `Resize`, `PauseOutput` and
    /// `ResumeOutput` inline, in the order its frames arrive, and sends no
    /// reply to any of them; the reply to a request sent after one is
    /// therefore what shows it was applied or dropped. It also files any
    /// `Detached` the supervisor queued before the reply.
    async fn round_trip(&mut self, req_id: u64) {
        self.send(&ControlMsg::ListSessions { req_id }).await;
        self.until("the round trip's reply", |peer| {
            peer.replies.contains_key(&req_id)
        })
        .await;
        self.replies.remove(&req_id);
    }

    /// Whether `channel`'s screen shows a row reading exactly `text`.
    fn shows(&self, channel: u32, text: &str) -> bool {
        self.clients.get(&channel).is_some_and(|client| {
            client
                .screen
                .iter()
                .any(|row| crate::grid_output::test_client::row_text(row) == text)
        })
    }

    /// Read frames until `done` holds; fails after [`WAIT`].
    async fn until(&mut self, what: &str, done: impl Fn(&GridPeer) -> bool) {
        let reached = tokio::time::timeout(WAIT, async {
            while !done(self) {
                self.read_one().await;
            }
        })
        .await;
        assert!(
            reached.is_ok(),
            "{what} did not happen; replayed {:?}, detached {:?}",
            self.replayed,
            self.detached
        );
    }
}

/// A supervisor whose session `s1` has a fresh test host as its agent
/// terminal, and that host's handles.
async fn grid_fixture(
    timeouts: SupervisorTimeouts,
) -> (StateDir, Arc<Supervisor>, HostTerminal, TestHost) {
    let state = StateDir::new();
    let sup = Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        timeouts,
        SupervisorSeams::default(),
    )
    .await
    .expect("supervisor");
    let (entry, host, test_host) = host_entry().await;
    sup.sessions.lock().await.insert("s1".to_string(), entry);
    (state, sup, host, test_host)
}

/// A client attaches a host agent as a grid stream, sees its screen, and
/// types into it.
///
/// Why: this is the path a viewer of a host terminal takes end to end
/// through the supervisor's own connection handling: the attach sequence
/// ending in `ReplayComplete`, and input routed through the attachment's
/// grid input side. Spec: the attach is answered `Attached`, then the
/// client's screen shows `hello from the host` and `ReplayComplete` arrives;
/// a `text` input of `typed` then reaches the host's child. A line submitted
/// during preparation is still sent. A later line starts the hooked launch's
/// warning clock after the same terminal reaches agent handoff. The
/// first key already ends a Restart's silence and hints, even before
/// the user submits a line or the sampler sees any output.
#[farhelm_testtrace::test]
async fn a_grid_client_attaches_a_host_agent_and_types_into_it() {
    let (state, sup, host, test_host) = grid_fixture(SupervisorTimeouts::default()).await;
    let entry = sup.sessions.lock().await["s1"].clone();
    entry.run.activity.lock().unwrap().restart_settling = true;
    entry.run.hooked.store(true, Ordering::Relaxed);
    entry.run.handoff_seen.store(false, Ordering::Relaxed);
    let launch = LaunchArtifacts::for_launch(state.path(), &entry.info.id, entry.generation);
    assert!(!launch.handoff().exists());
    assert!(entry.run.first_input.lock().unwrap().is_none());
    test_host.output(b"hello from the host\r\n");
    let mut peer = GridPeer::connect(&sup).await;

    let attached = peer.attach(2, 2, "viewer").await;
    assert!(
        matches!(attached, ControlMsg::Attached { channel: 2, .. }),
        "{attached:?}"
    );
    peer.until("the screen and the end of the catch-up", |peer| {
        peer.replayed.contains(&2)
            && peer.clients[&2].screen.first().is_some_and(|row| {
                crate::grid_output::test_client::row_text(row) == "hello from the host"
            })
    })
    .await;

    let mut hints = crate::service::hints::test_support::HintProbe::attach(&sup).await;
    assert!(crate::service::status::entry_info(&entry).restart_settling);
    peer.writer
        .write_frame(&Frame::data(2, br#"{"t":"text","data":"typed"}"#.to_vec()))
        .await
        .expect("write input");
    assert!(
        test_host.received_becomes(b"typed", WAIT).await,
        "the host received {:?}",
        test_host.received()
    );
    assert!(host.status().caught_up);
    hints.expect_hint("input ended restart startup").await;
    let row = crate::service::status::entry_info(&entry);
    assert_eq!(row.status, farhelm_proto::SessionStatus::Running);
    assert!(!row.restart_settling);

    let enter = br#"{"t":"key","key":"Enter","code":"Enter","kc":13,"mods":0}"#.to_vec();
    peer.writer
        .write_frame(&Frame::data(2, enter.clone()))
        .await
        .expect("write the preparation Enter");
    assert!(test_host.received_becomes(b"typed\r", WAIT).await);
    {
        // The pump can write before the connection accounts for the line.
        // Input does that accounting before releasing the attachment lock.
        let _attachments = sup.attachments.lock().await;
        assert!(entry.run.first_input.lock().unwrap().is_none());
    }
    std::fs::create_dir_all(launch.spec().parent().unwrap()).unwrap();
    std::fs::write(launch.handoff(), []).unwrap();
    peer.writer
        .write_frame(&Frame::data(2, enter))
        .await
        .expect("write the agent Enter");
    assert!(test_host.received_becomes(b"typed\r\r", WAIT).await);
    let _attachments = sup.attachments.lock().await;
    assert!(entry.run.first_input.lock().unwrap().is_some());
}

/// Only the main terminal's attach and resize start a redraw window,
/// and only typing into that terminal clears it. A shell tab shares the
/// session entry and lease, so misrouting either event would change what
/// the next sample of the agent counts as work.
///
/// The connection runs without a ticker. Supply the sampled text and
/// size here to exercise input arriving before a size change is sampled.
/// The wide samples report the first request (the attach) as complete,
/// independently of how fast the emulator resizes.
#[farhelm_testtrace::test]
async fn only_the_agent_attachment_changes_the_resize_window() {
    use terminal_host::protocol::Size;

    let (_state, sup, _host, agent) = grid_fixture(SupervisorTimeouts::default()).await;
    let entry = sup.sessions.lock().await["s1"].clone();
    let (tab, shell) = adopt_test_host(None).await;
    add_test_tab(&entry, tab);
    let mut peer = GridPeer::connect(&sup).await;
    let narrow = Size { cols: 40, rows: 24 };
    let wide = Size { cols: 80, rows: 24 };
    let observe = |size, text: &str| {
        let mut sample = entry.run.activity.lock().unwrap();
        let applied = u64::from(size == wide);
        sample.note_size(size, applied, applied);
        sample.observe(text.to_owned())
    };
    assert!(!observe(narrow, "baseline"));
    assert!(matches!(
        peer.attach(1, 1, "viewer").await,
        ControlMsg::Attached { .. }
    ));
    peer.until("agent replay", |peer| peer.replayed.contains(&1))
        .await;
    assert!(!observe(narrow, "redraw"), "attach armed the window");
    peer.type_text(1, "typed").await;
    peer.round_trip(2).await;
    assert!(agent.received_becomes(b"typed", WAIT).await);
    assert!(observe(wide, "output"), "typing cleared the attach resize");

    peer.send(&ControlMsg::Attach {
        req_id: 3,
        session_id: "s1".into(),
        channel: 2,
        cols: narrow.cols,
        rows: narrow.rows,
        terminal: TerminalSelector::Tab { id: "t1".into() },
        lease: "viewer".into(),
        if_unowned: false,
        stream: farhelm_proto::StreamKind::Grid,
    })
    .await;
    assert!(matches!(
        peer.attach_reply(3, 2).await,
        ControlMsg::Attached { .. }
    ));
    peer.until("tab replay", |peer| peer.replayed.contains(&2))
        .await;
    assert!(observe(wide, "more output"), "a tab attach must not arm it");

    peer.send(&ControlMsg::Resize {
        session_id: "s1".into(),
        channel: 1,
        cols: narrow.cols,
        rows: narrow.rows,
    })
    .await;
    peer.type_text(2, "tab").await;
    peer.round_trip(4).await;
    assert!(shell.received_becomes(b"tab", WAIT).await);
    assert!(
        !observe(wide, "another redraw"),
        "the agent resize armed the window and tab input left it alone"
    );
}

/// A re-adopted terminal can restore the same prompt from a checkpoint
/// without replaying a single resize. Keep the run's comparison so a
/// command typed before the next sample counts, even though the new
/// emulator reports fewer reflows than its predecessor.
#[farhelm_testtrace::test]
async fn reattaching_after_readoption_counts_the_first_commands_output() {
    use crate::agent_kind::screen_reader::{QUIET_SAMPLES_BEFORE_IDLE, ScreenState};
    use crate::hosts::terminal::test_host::TEST_HOST_SIZE;

    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    let (host, name) = discoverable_host(&state, "s1", TestHostSpec::default());
    let old = placeholder_session(&sup, &host, &name).await;
    let entry = sup.sessions.lock().await["s1"].clone();
    {
        // Supply the sample retained from before the runtime failed.
        let mut sample = entry.run.activity.lock().unwrap();
        sample.note_size(TEST_HOST_SIZE, 1, 1);
        for _ in 0..=QUIET_SAMPLES_BEFORE_IDLE {
            assert!(!sample.observe("$ ".to_owned()));
        }
        assert_eq!(sample.reading.state, ScreenState::Idle);
    }
    {
        let _claim = sup.lifecycle_locks.claim("s1").await;
        let outcome = sup.probe_placeholder("s1", 0, None, &old).await;
        assert!(sup.install_readopted("s1", 0, &old, outcome).await);
    }
    let new = s1_terminal(&sup).await.unwrap();
    wait_for(&new, "replay", |host| host.status().caught_up).await;
    assert_eq!(new.sampled_size(), (TEST_HOST_SIZE, 0, 0));
    let mut peer = GridPeer::connect(&sup).await;
    assert!(matches!(
        peer.attach(1, 1, "viewer").await,
        ControlMsg::Attached { .. }
    ));
    peer.until("agent replay", |peer| peer.replayed.contains(&1))
        .await;
    peer.type_text(1, "typed").await;
    peer.round_trip(2).await;
    assert!(host.received_becomes(b"typed", WAIT).await);
    let (size, completed, resizes) = new.sampled_size();
    assert_eq!((size, resizes), (TEST_HOST_SIZE, 0));
    {
        let current = sup.sessions.lock().await["s1"].clone();
        let mut sample = current.run.activity.lock().unwrap();
        assert_eq!(sample.reading.state, ScreenState::Idle);
        sample.note_size(size, completed, resizes);
        assert!(sample.observe("$ typed".to_owned()));
    }
    end_discoverable(host);
}

/// With manual retry (R-2VD3M), the reason alone must tell the user
/// whether waiting can help (R-YP71A).
#[farhelm_testtrace::test]
async fn a_shell_tab_refusal_explains_when_to_retry() {
    use crate::hosts::Unavailability;
    let state = StateDir::new();
    let (sup, shell) = readoption_tab_fixture(&state).await;
    let old = readoption_tab(&sup).await;
    old.host.abort();
    wait_until_ended(&old.host).await;
    let mut viewer = GridPeer::connect(&sup).await;
    for (req_id, reason, lasting, advice) in [
        (1, Unavailability::Busy, false, "Reconnect"),
        (2, Unavailability::Replaced, true, "Waiting won't fix this"),
    ] {
        let entry = sup.sessions.lock().await["s1"].clone();
        entry.session.host_tabs.lock().unwrap()[0].host =
            HostTerminal::unavailable(shell.socket(), reason, None);
        viewer
            .send(&ControlMsg::Attach {
                req_id,
                session_id: "s1".into(),
                channel: 1,
                cols: 80,
                rows: 24,
                terminal: TerminalSelector::Tab { id: "t1".into() },
                lease: "viewer".into(),
                if_unowned: false,
                stream: farhelm_proto::StreamKind::Grid,
            })
            .await;
        let reply = viewer.attach_reply(req_id, 1).await;
        assert!(
            matches!(&reply, ControlMsg::Error {
            kind:ErrorKind::Unavailable, lasting_refusal,message,..
        } if *lasting_refusal==lasting && message.contains(advice) && !message.contains("delete")),
            "{reply:?}"
        );
    }
    end_discoverable(shell);
}

/// A session with no terminal and one whose terminal can't be read need
/// different advice. Exercise the actual New terminal gate with startup
/// placeholders, including an unsafe folder during an incomplete listing.
/// A shell can be running in this terminal, so don't call it an agent.
#[farhelm_testtrace::test]
async fn opening_a_tab_explains_an_unreadable_main_terminal() {
    use crate::hosts::{Unavailability, registry::ScanFailure};
    use farhelm_terminal_emulator::SnapshotError;
    let state = StateDir::new();
    let sup = Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        SupervisorTimeouts::default(),
        scopeless_seams(),
    )
    .await
    .unwrap();
    let missing = sup.open_tab("s1").await.unwrap_err();
    assert_eq!(missing.kind, ErrorKind::NotFound);
    assert_eq!(missing.message, "This session no longer exists.");

    // Keep a passing failure from being replaced between insertion and
    // the open. The fixture has no live host to rediscover.
    let _adoption = sup.host_adoption.lock().await;
    let socket = socket_in_state(&state);
    for (reason, recovery, expected) in [
        (
            Unavailability::NotScanned(ScanFailure::UnsafeFolder("Repair the folder.".into())),
            LaunchRecovery::FolderUnreadable,
            "Farhelm can't open a new terminal tab. Repair the folder.",
        ),
        (
            Unavailability::Busy,
            LaunchRecovery::FolderUnreadable,
            "Farhelm is still checking which terminal belongs to this session.",
        ),
        (
            Unavailability::Busy,
            LaunchRecovery::Ordinary,
            "Farhelm can't open a new terminal tab because the terminal is busy. Try again shortly.",
        ),
        (
            Unavailability::Snapshot(SnapshotError::UnknownVersion(
                farhelm_terminal_emulator::FORMAT_VERSION + 1,
            )),
            LaunchRecovery::Ordinary,
            "Farhelm can't open a new terminal tab because the saved screen uses an unsupported format. \
             Update Farhelm on this host.",
        ),
        (
            Unavailability::Snapshot(SnapshotError::Malformed("private".into())),
            LaunchRecovery::Ordinary,
            "Farhelm can't open a new terminal tab because the saved screen appears damaged. \
             The session's main program may still be running. You can delete the session if Farhelm can verify \
             the terminal and all open tabs. This ends the program and any open tabs.",
        ),
        (
            Unavailability::Unidentified("private".into()),
            LaunchRecovery::Ordinary,
            "Farhelm can't open a new terminal tab because the terminal couldn't be identified. \
             The session's main program may still be running. Farhelm can't confirm this terminal belongs to the session.",
        ),
    ] {
        let host = HostTerminal::unavailable(&socket, reason, None);
        let mut entry = entry_with(Some(host), LastOutcome::Running);
        entry.run.recovery = recovery;
        sup.sessions
            .lock()
            .await
            .insert("s1".into(), Arc::new(entry));
        let error = sup.open_tab("s1").await.unwrap_err();
        assert_eq!(error.kind, ErrorKind::Conflict);
        assert_eq!(error.message, expected);
    }
}

/// The main terminal can still be readable when the socket folder becomes
/// unsafe. After repair, credential readers must keep their safe reasons
/// without quoting the file. Once both files are gone the open reaches
/// adoption, where the private socket diagnostic must stay out of the refusal.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn opening_a_tab_explains_a_refused_folder_and_failed_adoption() {
    use crate::hosts::{AdoptError, Unavailability};
    use std::os::unix::fs::PermissionsExt;
    let state = StateDir::new();
    let mut seams = scopeless_seams();
    seams.faults.tab_open_fault = Some(Arc::new(|stage| {
        assert_eq!(stage, TabOpenStage::BeforeAdoption);
        Err(AdoptError::Unavailable {
            reason: Unavailability::Unidentified("private socket path".into()),
            peer: None,
        }
        .into())
    }));
    let sup = Supervisor::new_with_seams(
        state.path(),
        long_lived_launcher(&state),
        SupervisorTimeouts::default(),
        seams,
    )
    .await
    .unwrap();
    let id = uuid::Uuid::new_v4().to_string();
    let socket = socket_in_state(&state);
    sup.store
        .insert_session(host_row(&id, &socket), None)
        .await
        .unwrap();
    let main = HostTerminal::fixed_for_test(Liveness::Running { child: None });
    let mut entry = entry_with(Some(main), LastOutcome::Running);
    entry.info.id = id.clone();
    entry.info.cwd = state.path().to_str().unwrap().to_owned();
    sup.sessions
        .lock()
        .await
        .insert(id.clone(), Arc::new(entry));

    let folder = crate::hosts::hosts_dir(state.path());
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755)).unwrap();
    let repair = crate::hosts::ensure_hosts_dir(state.path())
        .unwrap_err()
        .unsafe_folder()
        .unwrap();
    let refused = sup.open_tab(&id).await.unwrap_err();
    assert_eq!(refused.message, repair);

    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(
        crate::hosts::ensure_hosts_dir(state.path()).unwrap(),
        folder
    );
    let token = crate::github_token::host_file(state.path());
    std::fs::write(&token, b"private\0value").unwrap();
    let refused = sup.open_tab(&id).await.unwrap_err();
    assert_eq!(refused.message, "GitHub token file contains NUL");
    std::fs::remove_file(token).unwrap();

    let credentials = crate::recipe_credentials::host_file(state.path());
    std::fs::write(&credentials, b"private").unwrap();
    let refused = sup.open_tab(&id).await.unwrap_err();
    assert_eq!(refused.message, "the recipe credentials file is invalid");
    std::fs::remove_file(credentials).unwrap();

    let refused = sup.open_tab(&id).await.unwrap_err();
    assert_eq!(
        refused.message,
        "Farhelm couldn't connect to the new terminal because the terminal couldn't be identified."
    );
}

/// A failed post-start probe leaves the tree unverified, and a replacement
/// at the socket prevents confirming shutdown. Neither the placeholder's
/// diagnostic nor the replacement's tag belongs in the refusal. Delete
/// can still try again because the record survives.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn discarding_a_failed_tab_names_both_leftovers_without_internal_addresses() {
    let f = ClosingTab::scopeless().await;
    let mut foreign = f.tag(false);
    foreign.session_id = uuid::Uuid::new_v4().to_string();
    let peer = start_test_host_at(&f.socket, foreign.encode().unwrap(), false);
    let tab = f.tab();
    assert!(matches!(tab.host.liveness(), Liveness::Unavailable { .. }));
    assert!(f.record.exists() && runs(peer.child_pid()));
    let error = f
        .sup
        .discard_failed_host_tab(&f.id, &tab, &f.record, "The shell failed.".into())
        .await;
    assert_eq!(error.kind, ErrorKind::Internal);
    assert_eq!(
        error.message,
        "The shell failed. The new terminal and its processes may still be running. \
        Deleting the session may end them."
    );
    assert!(f.record.exists());
    assert!(!peer.shutdown_seen() && runs(peer.child_pid()));
    peer.close().await;
}

/// A private folder becoming accessible to others needs repair even
/// though both retry schedules keep running. Exercise the real scans
/// behind both attachments, then retry against the same programs and
/// require both viewers to catch up after repair.
#[farhelm_testtrace::test]
async fn an_unsafe_folder_marks_main_and_tab_refusals_until_repair() {
    use std::os::unix::fs::PermissionsExt;
    let state = StateDir::new();
    let (sup, shell) = readoption_tab_fixture(&state).await;
    let old = readoption_tab(&sup).await;
    old.host.abort();
    wait_until_ended(&old.host).await;
    let (agent, _) = discoverable_host(&state, "s1", TestHostSpec::default());
    let placeholder = |host: &TestHost| {
        HostTerminal::unavailable(host.socket(), crate::hosts::Unavailability::Busy, None)
    };
    let main = placeholder(&agent);
    let tab = placeholder(&shell);
    let entry = entry_with(Some(main.clone()), LastOutcome::Running);
    entry
        .session
        .host_tabs
        .lock()
        .unwrap()
        .push(super::super::host_tabs::HostTab {
            host: tab.clone(),
            ..old
        });
    sup.sessions
        .lock()
        .await
        .insert("s1".into(), Arc::new(entry));
    let folder = crate::hosts::hosts_dir(state.path());
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(!sup.readopt_one("s1", 0, &main).await);
    assert!(!sup.readopt_tab_one("s1", "t1", &tab).await);
    let main = s1_terminal(&sup).await.unwrap();
    let tab = readoption_tab(&sup).await.host;
    assert!(main.liveness().may_readopt() && tab.liveness().may_readopt());

    let mut viewer = GridPeer::connect(&sup).await;
    let request = |req_id, channel, terminal| ControlMsg::Attach {
        req_id,
        session_id: "s1".into(),
        channel,
        cols: 80,
        rows: 24,
        terminal,
        lease: "viewer".into(),
        if_unowned: false,
        stream: farhelm_proto::StreamKind::Grid,
    };
    let surfaces = || {
        [
            (1, TerminalSelector::default(), "this terminal"),
            (
                2,
                TerminalSelector::Tab { id: "t1".into() },
                "this shell tab",
            ),
        ]
    };
    for (channel, terminal, name) in surfaces() {
        let id = u64::from(channel);
        viewer.send(&request(id, channel, terminal)).await;
        let reply = viewer.attach_reply(id, channel).await;
        let ControlMsg::Error {
            kind: ErrorKind::Unavailable,
            lasting_refusal: true,
            message,
            ..
        } = reply
        else {
            panic!("{name} should need a folder repair: {reply:?}");
        };
        for detail in [name, folder.to_str().unwrap(), "0755", "0700"] {
            assert!(message.contains(detail), "{message}");
        }
        for wrong in ["socket", "supervisor", "delete", "update"] {
            assert!(!message.contains(wrong), "{message}");
        }
    }

    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o700)).unwrap();
    assert!(sup.readopt_one("s1", 0, &main).await);
    assert!(sup.readopt_tab_one("s1", "t1", &tab).await);
    for (channel, terminal, name) in surfaces() {
        let id = u64::from(channel) + 2;
        viewer.send(&request(id, channel, terminal)).await;
        let reply = viewer.attach_reply(id, channel).await;
        assert!(
            matches!(reply, ControlMsg::Attached { .. }),
            "{name}: {reply:?}"
        );
        viewer
            .until(name, |peer| peer.replayed.contains(&channel))
            .await;
    }
    end_discoverable(agent);
    end_discoverable(shell);
}

/// An attach to a startup placeholder is refused as unavailable before
/// anything is taken over, so the session's current viewer keeps its
/// attachment, and the same attach works once a runtime replaces the
/// placeholder.
///
/// Why: a placeholder has no runtime: a stream of it would show a blank
/// screen that is not the program's, and a refusal after the takeover would
/// cost the current viewer its attachment for nothing. A placeholder never
/// has an attachment of its own, so after re-adoption swaps in a runtime
/// the viewer attaches again. Spec: viewer `a` attaches `s1`'s running
/// host agent and catches up; with the entry's terminal then a placeholder
/// for that host (unavailable as busy, a reason that may pass), viewer
/// `b`'s attach is refused with `Unavailable` and a message saying the
/// supervisor keeps trying. Lasting refusals give advice only for a
/// verified identity or a known newer version. Neither refusal detaches
/// `a`, which still shows the host's next output. With the entry's terminal a
/// runtime again, as re-adoption leaves it, `b`'s attach is answered
/// `Attached` and catches up, taking over from `a`.
#[farhelm_testtrace::test]
async fn a_grid_attach_to_a_placeholder_is_refused_until_a_runtime_replaces_it() {
    let (_state, sup, host, test_host) = grid_fixture(SupervisorTimeouts::default()).await;
    let mut incumbent = GridPeer::connect(&sup).await;
    assert!(matches!(
        incumbent.attach(1, 1, "a").await,
        ControlMsg::Attached { .. }
    ));
    incumbent
        .until("the incumbent's catch-up", |peer| {
            peer.replayed.contains(&1)
        })
        .await;

    // Put in by hand, the placeholder is not scheduled for re-adoption,
    // whose task waits for a reload's or a stop's wake: nothing replaces
    // it behind the test's back.
    let placeholder =
        HostTerminal::unavailable(test_host.socket(), crate::hosts::Unavailability::Busy, None);
    assert!(placeholder.is_placeholder(), "premise: a placeholder");
    sup.sessions.lock().await.insert(
        "s1".to_string(),
        Arc::new(entry_with(Some(placeholder), LastOutcome::Running)),
    );
    let mut viewer = GridPeer::connect(&sup).await;
    let refused = viewer.attach(1, 1, "b").await;
    let ControlMsg::Error {
        kind,
        message,
        lasting_refusal: false,
        ..
    } = refused
    else {
        panic!("an attach to a placeholder is refused, got {refused:?}");
    };
    assert_eq!(kind, ErrorKind::Unavailable);
    assert!(message.contains("keeps trying"), "{message}");
    use crate::hosts::{Unavailability, UnreadableTag};
    use farhelm_terminal_emulator::SnapshotError;
    // Startup can verify a tag but fail to restore the screen. Its
    // placeholder has no prior runtime to supply a process pin.
    for (id, reason, update, delete) in [
        (
            3,
            Unavailability::Snapshot(SnapshotError::UnknownVersion(
                farhelm_terminal_emulator::FORMAT_VERSION + 1,
            )),
            true,
            true,
        ),
        (
            4,
            Unavailability::Snapshot(SnapshotError::Malformed("private".into())),
            false,
            true,
        ),
        (
            5,
            Unavailability::UnreadableTag(UnreadableTag::UnknownVersion(0)),
            false,
            false,
        ),
        (
            6,
            Unavailability::UnreadableTag(UnreadableTag::UnknownVersion(
                crate::hosts::tag::TAG_VERSION + 1,
            )),
            true,
            false,
        ),
        (
            7,
            Unavailability::Unidentified("private".into()),
            false,
            false,
        ),
    ] {
        let placeholder = HostTerminal::unavailable(test_host.socket(), reason, None);
        sup.sessions.lock().await.insert(
            "s1".into(),
            Arc::new(entry_with(Some(placeholder), LastOutcome::Running)),
        );
        let reply = viewer.attach(id, 1, "b").await;
        let ControlMsg::Error {
            kind: ErrorKind::Unavailable,
            message,
            lasting_refusal: true,
            ..
        } = reply
        else {
            panic!("expected a lasting refusal, got {reply:?}");
        };
        assert_eq!(
            message.contains("Update Farhelm on this host"),
            update,
            "{message}"
        );
        assert_eq!(message.contains("delete"), delete, "{message}");
        assert_eq!(message.contains("tabs"), delete, "{message}");
        for wrong in ["private", "supervisor", "restart", "keeps trying"] {
            assert!(!message.contains(wrong), "{message}");
        }
    }
    test_host.output(b"still attached\r\n");
    incumbent
        .until("the incumbent's next output", |peer| {
            peer.clients[&1]
                .screen
                .iter()
                .any(|row| crate::grid_output::test_client::row_text(row) == "still attached")
        })
        .await;
    assert!(
        incumbent.detached.is_empty(),
        "the incumbent kept its attachment"
    );

    sup.sessions.lock().await.insert(
        "s1".to_string(),
        Arc::new(entry_with(Some(host), LastOutcome::Running)),
    );
    let attached = viewer.attach(2, 1, "b").await;
    assert!(
        matches!(attached, ControlMsg::Attached { channel: 1, .. }),
        "{attached:?}"
    );
    viewer
        .until("the catch-up", |peer| peer.replayed.contains(&1))
        .await;
    incumbent
        .until("the takeover notice", |peer| peer.detached.contains_key(&1))
        .await;
}

/// A takeover displaces a host agent's grid attachment like any other.
///
/// Why: R-CQ5K5's one-viewer-per-session rule holds; a second view's attach to a host agent
/// must take it from the first, which is told so. Spec: a grid attach under lease `a` and
/// then one under lease `b` ends the first channel with a takeover detach, while the second
/// catches up as usual. (A session whose tabs are hosts as well, which the takeover must
/// displace together with the agent, needs host tabs, a later change.)
#[farhelm_testtrace::test]
async fn a_takeover_displaces_a_host_agents_grid_attachment() {
    let (_state, sup, _host, _test_host) = grid_fixture(SupervisorTimeouts::default()).await;
    let mut first = GridPeer::connect(&sup).await;
    assert!(matches!(
        first.attach(1, 1, "a").await,
        ControlMsg::Attached { .. }
    ));
    first
        .until("the first catch-up", |peer| peer.replayed.contains(&1))
        .await;
    let mut second = GridPeer::connect(&sup).await;
    assert!(matches!(
        second.attach(1, 1, "b").await,
        ControlMsg::Attached { .. }
    ));
    first
        .until("the takeover notice", |peer| peer.detached.contains_key(&1))
        .await;
    assert_eq!(first.detached[&1], farhelm_proto::DetachCode::TakenOver);
    second
        .until("the second catch-up", |peer| peer.replayed.contains(&1))
        .await;
    assert!(second.detached.is_empty());
}

/// A grid viewer that stays paused past the stall timeout is detached as
/// stalled.
///
/// Why: the helm relies on the stall detach to end the attachment of a
/// client that stops reading without closing its socket. Spec: with a
/// 300 ms stall timeout, a grid viewer that pauses its channel after the
/// catch-up is sent a `Detached` with the stalled code.
#[farhelm_testtrace::test]
async fn a_stalled_grid_viewer_is_detached() {
    let (_state, sup, _host, test_host) = grid_fixture(SupervisorTimeouts {
        stall_detach: Duration::from_millis(300),
        ..SupervisorTimeouts::default()
    })
    .await;
    let mut peer = GridPeer::connect(&sup).await;
    assert!(matches!(
        peer.attach(1, 1, "viewer").await,
        ControlMsg::Attached { .. }
    ));
    peer.until("the catch-up", |peer| peer.replayed.contains(&1))
        .await;
    peer.send(&ControlMsg::PauseOutput { channel: 1 }).await;
    test_host.output(b"output nobody reads\r\n");
    peer.until("the stall detach", |peer| peer.detached.contains_key(&1))
        .await;
    assert_eq!(peer.detached[&1], farhelm_proto::DetachCode::Stalled);
}

// ---- Who may pause, detach or send input after a takeover ---------------------------
//
// Channel ids are unique only within a connection (every helm numbers its
// channels from 1), and a takeover installs a different attachment under the
// same key while the loser's output task may still be on its way out. These
// tests pin that a pause, a stall teardown and a natural detach each act only
// on the attachment that issued them, that the stall bound applies to one
// continuous pause rather than to their sum, and that a viewer that lost its
// attachment can no longer act on the terminal.

/// The key of `s1`'s agent attachment, the one these tests attach.
fn s1_agent() -> AttachmentKey {
    AttachmentKey::new("s1", TerminalId::Agent)
}

/// Whether the output task of the attachment at `key` has finished while
/// the attachment is still in the map: the task has reported its verdict
/// (`connection::report_forwarder_end` runs on the task itself, so the
/// detach it asks for is spawned by then), and nothing has removed the
/// attachment yet.
fn verdict_reported(
    attachments: &HashMap<AttachmentKey, ActiveAttach>,
    key: &AttachmentKey,
) -> bool {
    attachments
        .get(key)
        .is_some_and(|attachment| attachment.forwarder.is_finished())
}

/// Re-check `done` until it holds; fails after [`WAIT`]. For conditions
/// that nothing announces, such as a spawned task's end.
pub(crate) async fn poll_until(what: &str, mut done: impl FnMut() -> bool) {
    let reached = tokio::time::timeout(WAIT, async {
        while !done() {
            // sleep-ok: the polling interval of this shared helper; a task's end has no notifier to wait on.
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await;
    assert!(reached.is_ok(), "{what} did not happen within {WAIT:?}");
}

/// A `PauseOutput` from a client that lost a takeover does not pause the
/// winner's attachment, though both use the same channel id.
///
/// Why: a pause names only a channel, and the winner's connection numbers
/// its channels from 1 like the loser's. Without the connection half of
/// the ownership check (`connection::set_attachment_paused`), one client's
/// stale pause would silence the terminal another client now holds.
/// Spec: viewer `a` attaches `s1` on channel 1 and viewer `b`, on its own
/// connection, takes it over on channel 1 (premise: `a` is told it was
/// taken over); `a` then pauses channel 1, and once a round trip on `a`'s
/// connection shows the pause was handled, output the host prints next
/// reaches `b`'s screen and `b` is not detached.
#[farhelm_testtrace::test]
async fn a_pause_from_a_client_that_lost_a_takeover_cannot_silence_the_winner() {
    let (_state, sup, _host, test_host) = grid_fixture(SupervisorTimeouts::default()).await;
    let mut loser = GridPeer::connect(&sup).await;
    assert!(matches!(
        loser.attach(1, 1, "a").await,
        ControlMsg::Attached { .. }
    ));
    loser
        .until("the loser's catch-up", |peer| peer.replayed.contains(&1))
        .await;
    let mut winner = GridPeer::connect(&sup).await;
    assert!(matches!(
        winner.attach(1, 1, "b").await,
        ControlMsg::Attached { channel: 1, .. }
    ));
    loser
        .until("the takeover notice", |peer| peer.detached.contains_key(&1))
        .await;
    assert_eq!(
        loser.detached[&1],
        farhelm_proto::DetachCode::TakenOver,
        "premise: the loser lost channel 1 to a takeover"
    );
    winner
        .until("the winner's catch-up", |peer| peer.replayed.contains(&1))
        .await;

    loser.send(&ControlMsg::PauseOutput { channel: 1 }).await;
    loser.round_trip(2).await;
    test_host.output(b"after the losing pause\r\n");
    winner
        .until("the winner's output after the losing pause", |peer| {
            peer.shows(1, "after the losing pause") || peer.detached.contains_key(&1)
        })
        .await;
    assert!(
        winner.detached.is_empty(),
        "the winner was detached: {:?}",
        winner.detach_log
    );
}

/// Which of the two things that identify an attachment, its connection and
/// its channel, tells the loser of a takeover from the winner.
///
/// The supervisor's ownership check compares both, and each case leaves only
/// one of them able to see the difference, so a check that lost one half
/// fails one of the cases.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TakenOverFrom {
    /// Both viewers use channel 1, each on its own connection, as a helm's
    /// old and new connections do when a reconnect leaves the old one
    /// half-open (R-QRXHP).
    AnotherConnection,
    /// Both viewers share one connection, as every viewer of one helm does,
    /// on channels 1 and 2.
    TheSameConnection,
}

impl TakenOverFrom {
    pub(super) const BOTH: [TakenOverFrom; 2] = [
        TakenOverFrom::AnotherConnection,
        TakenOverFrom::TheSameConnection,
    ];

    /// The winner's channel. The loser's is always 1.
    pub(super) fn winner_channel(self) -> u32 {
        match self {
            TakenOverFrom::AnotherConnection => 1,
            TakenOverFrom::TheSameConnection => 2,
        }
    }
}

/// A host terminal that viewer `b` just took over from viewer `a`, with the
/// loser's connection still open and able to send whatever a test wants.
struct TakenOver {
    _state: StateDir,
    _sup: Arc<Supervisor>,
    host: HostTerminal,
    test_host: TestHost,
    /// The loser's connection first; the winner's after it, when it has one
    /// of its own.
    peers: Vec<GridPeer>,
    winner_channel: u32,
}

impl TakenOver {
    /// Attach `a` on channel 1, take it over as `b`, and wait until `a` was
    /// told so and `b` is caught up.
    async fn from(case: TakenOverFrom) -> TakenOver {
        let (state, sup, host, test_host) = grid_fixture(SupervisorTimeouts::default()).await;
        let mut peers = vec![GridPeer::connect(&sup).await];
        assert!(matches!(
            peers[0].attach(1, 1, "a").await,
            ControlMsg::Attached { .. }
        ));
        peers[0]
            .until("the loser's catch-up", |peer| peer.replayed.contains(&1))
            .await;
        if case == TakenOverFrom::AnotherConnection {
            peers.push(GridPeer::connect(&sup).await);
        }
        let winner_channel = case.winner_channel();
        let mut takeover = TakenOver {
            _state: state,
            _sup: sup,
            host,
            test_host,
            peers,
            winner_channel,
        };
        let attached = takeover.winner().attach(2, winner_channel, "b").await;
        assert!(
            matches!(attached, ControlMsg::Attached { channel, .. } if channel == winner_channel),
            "{case:?}: {attached:?}"
        );
        takeover
            .loser()
            .until("the takeover notice", |peer| peer.detached.contains_key(&1))
            .await;
        assert_eq!(
            takeover.loser().detached[&1],
            farhelm_proto::DetachCode::TakenOver,
            "{case:?}: premise: the loser lost channel 1 to a takeover"
        );
        takeover
            .winner()
            .until("the winner's catch-up", |peer| {
                peer.replayed.contains(&winner_channel)
            })
            .await;
        takeover
    }

    fn loser(&mut self) -> &mut GridPeer {
        &mut self.peers[0]
    }

    /// The winner's connection, which is the loser's too when they share one.
    fn winner(&mut self) -> &mut GridPeer {
        self.peers.last_mut().expect("a connection")
    }

    /// Have the winner type `text` and require that this is exactly what the
    /// host has received in all. A host writes its input in the order the
    /// supervisor passed it on, so anything of the loser's that was let
    /// through before would stand in front of it.
    async fn winner_types_alone(&mut self, text: &str, case: TakenOverFrom) {
        let channel = self.winner_channel;
        self.winner().type_text(channel, text).await;
        assert!(
            self.test_host.received_becomes(text.as_bytes(), WAIT).await,
            "{case:?}: the host received {:?}",
            String::from_utf8_lossy(&self.test_host.received())
        );
    }
}

/// What a viewer types after it lost the terminal to a takeover never reaches
/// the terminal.
///
/// Why: two viewers' typing mixed into one command line can run something
/// nobody typed, so the supervisor enforces this whatever a client does
/// (R-CQ5K5, R-0BN45). The helm's own client stops sending once it was told
/// about the takeover, so the end-to-end tests of a displaced viewer never
/// send the late frame; only a raw peer does.
///
/// Spec: for a loser on another connection and for one on the winner's
/// connection ([`TakenOverFrom`]): once the loser was told it was taken over,
/// it types on its old channel, and a round trip on its connection shows the
/// supervisor dealt with that; the winner then types, and that is all the
/// terminal ever receives.
#[farhelm_testtrace::test]
async fn typing_from_a_client_that_lost_a_takeover_never_reaches_the_terminal() {
    for case in TakenOverFrom::BOTH {
        let mut takeover = TakenOver::from(case).await;
        takeover.loser().type_text(1, "too late ").await;
        takeover.loser().round_trip(3).await;
        takeover.winner_types_alone("marker", case).await;
    }
}

/// A window size sent by a client after it lost the terminal to a takeover
/// never resizes the terminal the winner now has.
///
/// Why: a resize rewraps the text the winner is reading, and nothing would
/// correct it until the winner's own window changed. The attached client
/// alone owns the size (R-0BN45). The helm's client answers a takeover by
/// detaching, which drops the supervisor's route for the old channel, so the
/// end-to-end tests of this never reach the ownership check; a raw peer that
/// doesn't answer does.
///
/// Spec: for a loser on another connection and for one on the winner's
/// connection ([`TakenOverFrom`]): the loser sends a size of its own, and a
/// round trip on its connection shows the supervisor dealt with that; the
/// winner types, which the host receives; the winner then asks for a third
/// size, and when the terminal has it, its size has changed exactly once
/// since before the loser's message.
///
/// NOTE: sizes asked for close together are merged to the latest one, so a
/// loser's resize that was let through could in rare timing vanish behind
/// the winner's. The typing in between makes that unlikely. It could only
/// hide a regression, never fail a correct supervisor.
#[farhelm_testtrace::test]
async fn a_resize_from_a_client_that_lost_a_takeover_never_reaches_the_terminal() {
    let resize = |channel, cols, rows| ControlMsg::Resize {
        session_id: "s1".to_string(),
        channel,
        cols,
        rows,
    };
    for case in TakenOverFrom::BOTH {
        let mut takeover = TakenOver::from(case).await;
        let host = takeover.host.clone();
        let resizes = async || {
            host.read(|emulator| emulator.resizes())
                .await
                .expect("the emulator")
        };
        let before = resizes().await;
        takeover.loser().send(&resize(1, 111, 33)).await;
        takeover.loser().round_trip(3).await;
        takeover.winner_types_alone("marker", case).await;

        let channel = takeover.winner_channel;
        takeover.winner().send(&resize(channel, 100, 30)).await;
        poll_until(&format!("{case:?}: the winner's size"), || {
            let size = host.size();
            (size.cols, size.rows) == (100, 30)
        })
        .await;
        assert_eq!(
            resizes().await - before,
            1,
            "{case:?}: only the winner's size may reach the terminal"
        );
    }
}

/// A stall teardown that reaches the attachments lock after a takeover
/// leaves the winner's attachment alone.
///
/// Why: a stalled output task hands its teardown to a task of its own
/// (output tasks never take the attachments lock), so between the stall
/// verdict and the teardown a takeover can install a different attachment
/// under the same key, on another connection using the same channel id.
/// Without the identity check in `connection::detach_stalled` the
/// teardown would remove the winner's live attachment and tell the loser
/// it stalled. The old end-to-end test swept takeover timings and could
/// not tell whether it hit the window; here the test holds the lock itself
/// so the order is fixed, and the loser's notice proves it afterwards.
///
/// Spec: with a 3 s stall timeout (room for the takeover's attach to reach
/// the lock first, even under load), viewer `a` attaches `s1` on channel 1
/// and pauses it (a round trip shows the pause handled). Holding the
/// attachments lock, the test sends viewer `b`'s attach of `s1` on channel 1
/// (which queues on the lock) and waits until `a`'s output task has
/// reported its verdict with the attachment still in the map. Once the test
/// lets go, the takeover runs first and the teardown after it (the lock
/// is FIFO); then, under the lock again, the attachment at the key is a
/// live one; `a` was told only that it was taken over, which is what shows
/// the takeover won; `b`'s attach was answered `Attached` and output the
/// host prints next reaches `b`'s screen with `b` not detached.
#[farhelm_testtrace::test]
async fn a_stall_teardown_racing_a_takeover_never_detaches_the_winner() {
    let (_state, sup, _host, test_host) = grid_fixture(SupervisorTimeouts {
        stall_detach: Duration::from_secs(3),
        ..SupervisorTimeouts::default()
    })
    .await;
    let key = s1_agent();
    let mut loser = GridPeer::connect(&sup).await;
    assert!(matches!(
        loser.attach(1, 1, "a").await,
        ControlMsg::Attached { .. }
    ));
    loser
        .until("the loser's catch-up", |peer| peer.replayed.contains(&1))
        .await;
    // Connected before the lock is taken, so that nothing in the handshake
    // can wait on it.
    let mut winner = GridPeer::connect(&sup).await;
    loser.send(&ControlMsg::PauseOutput { channel: 1 }).await;
    loser.round_trip(2).await;

    let attachments = sup.attachments.lock().await;
    // The stall clock started when the pause was handled, and the attach has
    // the rest of those three seconds to reach the lock; whether it did is asserted
    // below from the loser's notice, not assumed.
    winner.send_attach(1, "s1", 1, "b").await;
    poll_until("the stalled attachment's verdict", || {
        verdict_reported(&attachments, &key)
    })
    .await;
    // The teardown task was spawned as the verdict was reported, and may
    // not have run yet; one yield on this single-threaded runtime lets it
    // run up to the lock, so that it queues there before the test does.
    tokio::task::yield_now().await;
    drop(attachments);

    let attachments = sup.attachments.lock().await;
    let current = attachments
        .get(&key)
        .expect("the winner's attachment survived the stall teardown");
    assert!(
        !current.forwarder.is_finished(),
        "the attachment at the key is the winner's live one"
    );
    drop(attachments);

    let attached = winner.attach_reply(1, 1).await;
    assert!(
        matches!(attached, ControlMsg::Attached { channel: 1, .. }),
        "{attached:?}"
    );
    loser.round_trip(3).await;
    assert_eq!(
        loser.detach_log,
        [(1, farhelm_proto::DetachCode::TakenOver)],
        "the takeover reached the lock before the stall teardown, and the teardown told the \
         loser nothing"
    );
    test_host.output(b"after the stall teardown\r\n");
    winner
        .until("the winner's output after the stall teardown", |peer| {
            peer.shows(1, "after the stall teardown") || peer.detached.contains_key(&1)
        })
        .await;
    assert!(
        winner.detached.is_empty(),
        "the winner was detached: {:?}",
        winner.detach_log
    );
}

/// Pauses that each end well inside the stall timeout never detach, though
/// together they last several times longer.
///
/// Why: the stall timeout bounds ONE continuous pause, measured from the
/// instant it started (`connection::apply_pause_transition` clears that
/// instant on resume). An implementation that kept the instant across a
/// resume, or timed a cumulative budget, would detach a slow client that
/// is being served correctly. The complement of
/// `a_stalled_grid_viewer_is_detached`; the unit test
/// `repeated_pause_spam_never_moves_the_stall_anchor` pins the anchor
/// itself under a paused clock.
///
/// Spec: with a 2 s stall timeout, a grid viewer of `s1` pauses for 1.2 s
/// and resumes, five times (6 s paused in all), with a round trip after
/// each resume showing it handled and no `Detached` filed by then; output
/// the host prints afterwards reaches the viewer's screen, still attached.
#[farhelm_testtrace::test]
async fn repeated_short_pauses_never_accumulate_into_a_stall_detach() {
    let stall = Duration::from_secs(2);
    let (_state, sup, _host, test_host) = grid_fixture(SupervisorTimeouts {
        stall_detach: stall,
        ..SupervisorTimeouts::default()
    })
    .await;
    let mut peer = GridPeer::connect(&sup).await;
    assert!(matches!(
        peer.attach(1, 1, "viewer").await,
        ControlMsg::Attached { .. }
    ));
    peer.until("the catch-up", |peer| peer.replayed.contains(&1))
        .await;

    for cycle in 0..5u64 {
        peer.send(&ControlMsg::PauseOutput { channel: 1 }).await;
        // sleep-ok: the stimulus under test is a pause held for 60% of the stall timeout; 0.8 s of margin absorbs the resume's delivery.
        tokio::time::sleep(stall.mul_f64(0.6)).await;
        peer.send(&ControlMsg::ResumeOutput { channel: 1 }).await;
        peer.round_trip(10 + cycle).await;
        assert!(
            peer.detached.is_empty(),
            "cycle {cycle}: a pause shorter than the stall timeout detached: {:?}",
            peer.detach_log
        );
    }

    test_host.output(b"after the pauses\r\n");
    peer.until("the output after the pauses", |peer| {
        peer.shows(1, "after the pauses") || peer.detached.contains_key(&1)
    })
    .await;
    assert!(
        peer.detached.is_empty(),
        "the viewer was detached: {:?}",
        peer.detach_log
    );
}

/// A stall detaches only the stalled attachment, never another attachment
/// on the same connection.
///
/// Why: the stall bound is per terminal (PLAN_M4.md item 3, in lore): a
/// client whose background tab wedged loses that tab, not the terminal
/// the user is looking at, and a client that is wedged everywhere reaches
/// each terminal's bound in turn anyway. A teardown that swept by
/// connection would take down every terminal the helm is showing, since
/// they all ride one connection. The two attachments belong to different
/// sessions under different leases, so neither can displace the other, and
/// losing the survivor could only come from the stall teardown.
///
/// Spec: with a 300 ms stall timeout, one connection attaches `s1` on
/// channel 1 and `s2` (a host of its own) on channel 2, under two leases;
/// once both caught up, channel 1 is paused and is detached as stalled;
/// channel 2 is not detached, output `s2`'s host prints next reaches
/// channel 2's screen, and input typed on channel 2 reaches `s2`'s host.
#[farhelm_testtrace::test]
async fn a_stall_detaches_only_its_own_attachment_not_the_connections_others() {
    let (_state, sup, _host, _test_host) = grid_fixture(SupervisorTimeouts {
        stall_detach: Duration::from_millis(300),
        ..SupervisorTimeouts::default()
    })
    .await;
    let (live_host, live_test_host) = adopt_test_host(None).await;
    let mut live_entry = entry_with(Some(live_host), LastOutcome::Running);
    live_entry.info.id = "s2".to_string();
    sup.sessions
        .lock()
        .await
        .insert("s2".to_string(), Arc::new(live_entry));

    let mut peer = GridPeer::connect(&sup).await;
    assert!(matches!(
        peer.attach_session(1, "s1", 1, "lease-of-the-stalled-view")
            .await,
        ControlMsg::Attached { channel: 1, .. }
    ));
    assert!(matches!(
        peer.attach_session(2, "s2", 2, "lease-of-the-live-view")
            .await,
        ControlMsg::Attached { channel: 2, .. }
    ));
    peer.until("both catch-ups", |peer| {
        peer.replayed.contains(&1) && peer.replayed.contains(&2)
    })
    .await;
    assert!(
        peer.detached.is_empty(),
        "premise: neither attach displaced the other: {:?}",
        peer.detach_log
    );

    peer.send(&ControlMsg::PauseOutput { channel: 1 }).await;
    peer.until("the stall detach", |peer| peer.detached.contains_key(&1))
        .await;
    assert_eq!(peer.detached[&1], farhelm_proto::DetachCode::Stalled);

    live_test_host.output(b"still live\r\n");
    peer.until("the live view's next output", |peer| {
        peer.shows(2, "still live") || peer.detached.contains_key(&2)
    })
    .await;
    assert_eq!(
        peer.detach_log,
        [(1, farhelm_proto::DetachCode::Stalled)],
        "only the stalled attachment was detached"
    );
    peer.writer
        .write_frame(&Frame::data(
            2,
            br#"{"t":"text","data":"still-mine"}"#.to_vec(),
        ))
        .await
        .expect("write input");
    assert!(
        live_test_host.received_becomes(b"still-mine", WAIT).await,
        "the live view's input route survived; the host received {:?}",
        live_test_host.received()
    );
}

/// A rejected grid frame ends the attachment with an input warning. Neither
/// the partial paste nor later input on that channel can become a command.
/// Even malformed frames must not leak input through the decoder's diagnostic.
#[farhelm_testtrace::test]
async fn rejected_grid_input_detaches_without_echoing_or_accepting_more_input() {
    let (_state, sup, _host, test_host) = grid_fixture(SupervisorTimeouts::default()).await;
    let mut peer = GridPeer::connect(&sup).await;
    for (channel, refused, cause) in [
        (
            1,
            br#"{"t":"text","data":"private"}"#.as_slice(),
            "middle of a paste",
        ),
        (2, br#"{"t":"private"}"#.as_slice(), "malformed"),
    ] {
        assert!(matches!(
            peer.attach(u64::from(channel), channel, "a").await,
            ControlMsg::Attached { .. }
        ));
        peer.until("replay before the refusal", |p| {
            p.replayed.contains(&channel)
        })
        .await;
        let start = farhelm_proto::grid::GridInput::Paste {
            data: "private".into(),
            last: false,
        };
        peer.writer
            .write_frame(&Frame::data(channel, start.encode().unwrap()))
            .await
            .unwrap();
        peer.writer
            .write_frame(&Frame::data(channel, refused.to_vec()))
            .await
            .unwrap();
        peer.until("input refusal", |p| p.detached.contains_key(&channel))
            .await;
        assert_eq!(
            peer.detached[&channel],
            farhelm_proto::DetachCode::InputFailed
        );
        let reason = &peer.detach_reasons[&channel];
        assert!(
            reason.contains(cause) && !reason.contains("private"),
            "{reason}"
        );
        peer.type_text(channel, "later").await;
    }

    // An input through the replacement proves the host is still reading.
    // The same connection handles the old frames before the new attach.
    assert!(matches!(
        peer.attach(3, 3, "a").await,
        ControlMsg::Attached { .. }
    ));
    peer.until("the fresh attachment", |p| p.replayed.contains(&3))
        .await;
    peer.type_text(3, "fresh").await;
    assert!(
        test_host.received_becomes(b"fresh", WAIT).await,
        "the host received {:?}",
        test_host.received()
    );
    assert_eq!(peer.detach_log.len(), 2);
}

/// When a host disconnects with an outstanding write, only the pump knows
/// the input is in doubt. The viewer must hear about it even if it never
/// sends another key to the supervisor.
#[farhelm_testtrace::test]
async fn unconfirmed_grid_input_detaches_without_another_key() {
    let (_state, sup, _host, test_host) = grid_fixture(SupervisorTimeouts::default()).await;
    let mut peer = GridPeer::connect(&sup).await;
    assert!(matches!(
        peer.attach(1, 1, "a").await,
        ControlMsg::Attached { .. }
    ));
    peer.until("replay before the lost reply", |p| p.replayed.contains(&1))
        .await;
    test_host.hold_input().await;
    peer.type_text(1, "private").await;
    assert!(
        test_host.holds(1, WAIT).await,
        "the host must hold the write"
    );
    test_host.drop_connection();
    test_host.release_input();
    peer.until("the pump's input failure", |p| p.detached.contains_key(&1))
        .await;
    assert_eq!(peer.detached[&1], farhelm_proto::DetachCode::InputFailed);
    let reason = &peer.detach_reasons[&1];
    assert!(
        reason.contains("before it confirmed the input") && !reason.contains("private"),
        "{reason}"
    );
}

/// A takeover's notice wins over a natural detach that was decided before
/// the takeover and arbitrated after it.
///
/// Why: an output task that ends on its own (its input failed, its stream
/// failed, its terminal ended) hands the detach to a task of its own, which
/// claims the attachment only if it is still the same one
/// (`connection::detach_naturally`). A takeover landing in between owns
/// the only notice; without the identity check the stale verdict would
/// remove the winner's attachment and tell the loser a second, false
/// reason. The removed end-to-end test held the arbiter with a fault seam
/// that no longer exists. A Delete in progress holds every natural detach
/// of its session before it claims anything (`Supervisor::delete_over`),
/// so a Delete's mark, taken by hand, holds the arbiter at the same point
/// without touching the product code.
///
/// Spec: viewer `a` attaches `s1` on channel 1, and a Delete of `s1` is
/// marked in progress. `a` types while the host holds its input, and the
/// host's connection drops, so the input's fate is unknown and `a`'s
/// attachment fails its input: its output task reports the verdict while
/// the attachment stays in the map and `a` is told nothing. Viewer `b`
/// then attaches `s1` on channel 1 of its own connection and `a` is told
/// it was taken over. Once the mark is gone and the arbiter has had its
/// turn at the lock, the attachment at the key is `b`'s live one, `a` was
/// told nothing more, and output the host prints next reaches `b`'s screen
/// with `b` not detached.
#[farhelm_testtrace::test]
async fn takeover_reason_wins_over_a_held_natural_detach() {
    let (_state, sup, _host, test_host) = grid_fixture(SupervisorTimeouts::default()).await;
    let key = s1_agent();
    let mut loser = GridPeer::connect(&sup).await;
    assert!(matches!(
        loser.attach(1, 1, "a").await,
        ControlMsg::Attached { .. }
    ));
    loser
        .until("the loser's catch-up", |peer| peer.replayed.contains(&1))
        .await;

    let delete_mark = sup.mark_delete_in_progress("s1");
    test_host.hold_input().await;
    loser
        .writer
        .write_frame(&Frame::data(1, br#"{"t":"text","data":"lost"}"#.to_vec()))
        .await
        .expect("write input");
    assert!(
        test_host.holds(1, WAIT).await,
        "premise: the host holds the loser's input"
    );
    test_host.drop_connection();
    test_host.release_input();
    poll_until("the loser's natural verdict", || {
        sup.attachments
            .try_lock()
            .is_ok_and(|attachments| verdict_reported(&attachments, &key))
    })
    .await;
    loser.round_trip(2).await;
    assert!(
        loser.detached.is_empty(),
        "premise: the natural detach is held, so the loser was told nothing yet: {:?}",
        loser.detach_log
    );

    let mut winner = GridPeer::connect(&sup).await;
    let attached = winner.attach(1, 1, "b").await;
    assert!(
        matches!(attached, ControlMsg::Attached { channel: 1, .. }),
        "{attached:?}"
    );
    loser
        .until("the takeover notice", |peer| peer.detached.contains_key(&1))
        .await;

    drop(delete_mark);
    // The arbiter wakes as the mark drops; one yield on this
    // single-threaded runtime lets it take the lock and decide before the
    // test looks.
    tokio::task::yield_now().await;
    let attachments = sup.attachments.lock().await;
    let current = attachments
        .get(&key)
        .expect("the winner's attachment survived the natural detach");
    assert!(
        !current.forwarder.is_finished(),
        "the attachment at the key is the winner's live one"
    );
    drop(attachments);

    loser.round_trip(3).await;
    assert_eq!(
        loser.detach_log,
        [(1, farhelm_proto::DetachCode::TakenOver)],
        "the loser hears only the takeover"
    );
    winner
        .until("the winner's catch-up", |peer| peer.replayed.contains(&1))
        .await;
    test_host.output(b"after the natural detach\r\n");
    winner
        .until("the winner's output after the natural detach", |peer| {
            peer.shows(1, "after the natural detach") || peer.detached.contains_key(&1)
        })
        .await;
    assert!(
        winner.detached.is_empty(),
        "the winner was detached: {:?}",
        winner.detach_log
    );
}

/// A child process of this test that is killed and reaped when dropped, so
/// that a failed assertion (which unwinds past the test's own cleanup)
/// leaves no stray process behind.
struct OwnedChild(std::process::Child);

impl Drop for OwnedChild {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A live process whose command line ends with `--socket <socket>`, as a
/// host's does, while it serves nothing: a shell waiting on its input,
/// returned once its command line reads that way.
fn process_naming(socket: &Path) -> OwnedChild {
    let child = OwnedChild(
        std::process::Command::new("/bin/sh")
            // `read` waits on the piped input, which stays open until the
            // guard kills the shell.
            .args(["-c", "read line; exit 0"])
            .arg("--socket")
            .arg(socket)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("fixture: starting a process that names the socket"),
    );
    let deadline = std::time::Instant::now() + WAIT;
    loop {
        let argv = crate::procs::read_process_argv(child.0.id()).unwrap_or_default();
        if argv.last().map(Vec::as_slice)
            == Some(std::os::unix::ffi::OsStrExt::as_bytes(socket.as_os_str()))
        {
            return child;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "fixture: the process never ran its own command line"
        );
        // sleep-ok: polling interval for the shell's exec.
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Delete of a session whose startup placeholder no launch record names
/// refuses, and signals nothing, when the placeholder's socket is served by
/// a process that cannot be read as a host tagged for the session.
///
/// Why: with no record there is nothing to tie the socket to the session
/// but the host's own tag. A process that merely names the socket on its
/// command line (which is all the verified signal checks) may be anyone's,
/// renamed over the path, so ending it on the strength of the placeholder
/// would kill a process Delete has no claim to (the port review's finding
/// on unrecorded placeholders). Spec: with `s1`'s entry holding a
/// placeholder for a socket in the state's socket directory, no launch
/// record for `s1`, the socket file left by a listener that is gone, and a
/// live process whose command line ends with `--socket` and that socket's
/// path (premise: it runs), an unconditional Delete is refused saying the
/// host has no launch record; that process still runs, and the row is kept.
#[farhelm_testtrace::test]
async fn delete_never_signals_an_unrecorded_placeholders_unreadable_socket() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let socket = socket_in_state(&state);
    // A socket file nothing listens on: connecting to it is refused, and
    // the process naming it is the connection's only candidate peer.
    drop(std::os::unix::net::UnixListener::bind(&socket).expect("bind the socket file"));
    let foreign = process_naming(&socket);
    let pid = foreign.0.id();
    assert!(runs(pid), "premise: the process naming the socket runs");
    let placeholder = HostTerminal::unavailable(
        &socket,
        crate::hosts::Unavailability::Connect(crate::hosts::Unavailable::Timeout),
        None,
    );
    sup.store
        .insert_session(host_row("s1", &socket), None)
        .await
        .expect("insert the session's row");
    sup.sessions.lock().await.insert(
        "s1".to_string(),
        Arc::new(entry_with(Some(placeholder), LastOutcome::Running)),
    );

    let refused = refusal(
        delete_s1(&sup, farhelm_proto::DeleteGuard::Unconditional).await,
        "an unrecorded placeholder over an unreadable socket keeps the session",
    );
    assert!(
        refused.contains("has no launch record"),
        "refused for the unproven host: {refused}"
    );
    assert!(runs(pid), "the process naming the socket was not signalled");
    assert!(
        sup.store.session("s1").await.expect("read").is_some(),
        "the row is kept"
    );
    drop(foreign);
    let _ = std::fs::remove_file(&socket);
}

// ---- Tabs in terminal hosts ---------------------------------------------------------

/// Closing a host tab whose runtime reads its host gone, while the process
/// the runtime adopted still runs, keeps the tab, its record and the mark
/// for the reap to try again, rather than forgetting a host that may run.
///
/// Why: a runtime judges its host gone from the socket alone (a missing
/// file), which is not proof the host process ended; a close that trusted
/// it would remove the record and forget the tab, leaving a running host
/// that nothing lists, closes, reaps or deletes (the round-1 review's
/// finding). The close must confirm the adopted process gone first, by the
/// verified signal, which here (the stand-in's process is the test runner,
/// whose command line names no socket) refuses. Spec: with `s1` holding a
/// host tab whose stand-in host was adopted (premise: its adopted process is
/// this test process) and whose launch record names its socket, the socket
/// file is removed and the connection dropped, so the runtime reads the
/// host gone; shared shutdown checks the adopted process so Delete cannot
/// treat the lost socket as confirmation. Closing the tab fails saying
/// the host could not be confirmed
/// ended; the tab is still in the session's cell, marked as a failed end
/// with a retry time; and its record is still there. An unconditional
/// Delete also refuses and keeps the row, entry and record.
#[farhelm_testtrace::test]
async fn closing_a_tab_whose_runtime_reads_gone_confirms_its_process_first() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    terminal_less_unconfirmed_s1(&sup).await;
    let tab_id = "7d2e9f40-1c3b-4a5d-8e6f-0a1b2c3d4e5f";
    let socket = socket_in_state(&state);
    let tag = crate::hosts::HostTag {
        session_id: "s1".to_string(),
        created_ns: 1,
        role: crate::hosts::HostRole::Tab {
            number: None,
            tab_id: tab_id.to_string(),
            scoped: false,
        },
    }
    .encode()
    .expect("encode the tag");
    let (host, test_host) = adopt_test_host_at(&socket, tag, None).await;
    let adopted = host
        .adopted_process()
        .expect("premise: the runtime knows the process it adopted");
    assert_eq!(
        adopted.pid,
        std::process::id(),
        "premise: the stand-in's process"
    );
    let mut ended = std::process::Command::new("true")
        .spawn()
        .expect("start a process to end");
    let starter = ended.id();
    ended.wait().expect("reap it");
    let record = crate::launch::tab_host_record_path(state.path(), "s1", tab_id);
    std::fs::write(
        &record,
        super::super::host_launch::LaunchHostRecord {
            socket: crate::hosts::HostName::parse(socket.file_name().unwrap().to_str().unwrap())
                .expect("a socket name this supervisor makes"),
            starter: crate::hosts::HostProcess {
                pid: starter,
                start: 0,
            },
        }
        .encode(),
    )
    .expect("write the tab's record");
    let entry = sup.sessions.lock().await.get("s1").cloned().expect("s1");
    entry.session.host_tabs.lock().unwrap().push(HostTab {
        number: None,
        tab_id: tab_id.to_string(),
        created_ns: 1,
        scoped: false,
        host: host.clone(),
        shell_reaped: false,
        end_failed: false,
        host_ended: false,
        failed_ends: 0,
        retry_at: None,
    });

    std::fs::remove_file(&socket).expect("remove the socket file");
    test_host.drop_connection();
    wait_for(&host, "the runtime reading its host gone", |host| {
        matches!(host.liveness(), Liveness::Gone)
    })
    .await;
    let error = sup
        .end_launch_host(Some(&host), &socket, "s1")
        .await
        .expect_err("shared shutdown must confirm the process, even without a socket");
    assert!(error.contains("could not be ended"), "{error}");
    let refused = sup
        .close_tab("s1", tab_id)
        .await
        .expect_err("a host whose process may run is not taken for ended");
    assert!(
        refused
            .message
            .contains("couldn't confirm that the terminal ended")
            && refused.message.contains("Farhelm will keep trying"),
        "{}",
        refused.message
    );
    let kept = super::super::host_tabs::host_tabs_of(&entry.session.host_tabs);
    assert!(
        matches!(kept.as_slice(), [tab] if tab.tab_id == tab_id && tab.end_failed && tab.retry_at.is_some()),
        "the tab is kept and marked for a retry: {kept:?}"
    );
    assert!(record.exists(), "the tab's record is kept");
    // Delete must make the same host-end check through the retained tab,
    // and leave the session and record available when that check fails.
    let refused = refusal(
        delete_s1(&sup, farhelm_proto::DeleteGuard::Unconditional).await,
        "a Gone tab host's adopted process still runs",
    );
    assert!(
        refused.contains("could not confirm that this session's terminal hosts ended"),
        "{refused}"
    );
    assert!(sup.store.session("s1").await.unwrap().is_some());
    assert!(sup.sessions.lock().await.contains_key("s1"));
    assert!(record.exists(), "Delete keeps the record on refusal");
}

// ---- Restart seeds -------------------------------------------------------------------

/// The text of `emulator`'s history (above its screen), oldest first.
fn history_text(emulator: &farhelm_terminal_emulator::Emulator) -> String {
    use farhelm_terminal_emulator::alacritty_terminal::grid::Dimensions as _;
    use farhelm_terminal_emulator::alacritty_terminal::index::{Column, Line};
    let grid = emulator.term().grid();
    let mut text = String::new();
    for back in (1..=grid.history_size()).rev() {
        let row = &grid[Line(-(back as i32))];
        for column in 0..grid.columns() {
            text.push(row[Column(column)].c);
        }
        text.push('\n');
    }
    text
}

/// A host terminal that has printed 60 numbered lines on a 24-row screen,
/// once its screen shows the last one.
async fn host_with_history() -> (HostTerminal, TestHost) {
    let (host, test_host) = adopt_test_host(None).await;
    let mut output = Vec::new();
    for n in 1..=60 {
        output.extend_from_slice(format!("seed line {n:02}\r\n").as_bytes());
    }
    test_host.output(&output);
    wait_for(&host, "the output", |host| {
        host.screen_tail(4096).contains("seed line 60")
    })
    .await;
    (host, test_host)
}

/// A Restart seed of a running host terminal holds its history, and the
/// runtime goes on driving the host afterwards.
///
/// Why: the seed is encoded on the blocking pool with the emulator taken
/// out of its slot (the reviews' finding against encoding under the
/// emulator's lock on an async worker); the emulator must come back, or
/// every later read and the runtime's own feed would find it away. Spec:
/// after 60 lines, `history_seed` gives a seed whose restored emulator's
/// history holds `seed line 01` and not `seed line 60` (on the screen); the
/// runtime is still running, a `read` answers, and output after the seed
/// reaches the screen.
#[farhelm_testtrace::test]
async fn a_restart_seed_holds_the_history_and_gives_the_emulator_back() {
    let (host, test_host) = host_with_history().await;
    let seed = host
        .history_seed(terminal_host::protocol::MAX_SNAPSHOT)
        .await
        .expect("a running runtime gives a seed");
    let restored = farhelm_terminal_emulator::Emulator::restore(&seed.blob, 1000)
        .expect("the seed restores")
        .emulator;
    let history = history_text(&restored);
    assert!(history.contains("seed line 01"), "{history}");
    assert!(!history.contains("seed line 60"), "{history}");
    assert!(restored.screen_text().trim().is_empty(), "a blank screen");
    assert!(matches!(host.liveness(), Liveness::Running { .. }));
    assert!(host.read(|_| ()).await.is_ok(), "the emulator came home");
    test_host.output(b"after the seed\r\n");
    wait_for(&host, "output after the seed", |host| {
        host.screen_tail(4096).contains("after the seed")
    })
    .await;
}

/// A tokio runtime with one blocking thread, for the tests that hold a seed's
/// encode between the emulator leaving its slot and the encode starting, by
/// keeping that one thread busy: the in-flight boundary at which a caller or
/// a runtime that goes away must not strand the emulator.
fn one_blocking_thread() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(1)
        .build()
        .expect("a test runtime")
}

/// Keep the runtime's one blocking thread busy until the returned sender is
/// used (or dropped), and return once it is.
async fn occupy_the_blocking_thread() -> (std::sync::mpsc::Sender<()>, tokio::task::JoinHandle<()>)
{
    let (release, released) = std::sync::mpsc::channel::<()>();
    let (busy_tx, busy) = tokio::sync::oneshot::channel();
    let occupier = tokio::task::spawn_blocking(move || {
        let _ = busy_tx.send(());
        let _ = released.recv_timeout(Duration::from_secs(60));
    });
    busy.await.expect("the blocking thread is taken");
    (release, occupier)
}

/// Wait until the emulator is away (`try_read` finds nothing) or `done`
/// holds, whichever comes first.
async fn wait_away_or(host: &HostTerminal, done: impl Fn() -> bool) {
    let waited = tokio::time::timeout(WAIT, async {
        while host.try_read(|_| ()).is_some() && !done() {
            // sleep-ok: polls the emulator's slot, which no event announces when it leaves.
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await;
    assert!(
        waited.is_ok(),
        "the seed neither took the emulator nor answered"
    );
}

/// A seed whose runtime is stopped while its encode is in flight answers at
/// once, and the encode ends.
///
/// Why: the sol review's first reproduced stranding. An orderly stop aborts
/// every runtime, also one whose task is waiting for a seed's encode; the
/// Restart waiting for the seed must get its answer (and so the "supervisor
/// is stopping" refusal) rather than wait for an emulator nothing will bring
/// back, and the stop must not wait for the encode longer than its cancel
/// takes. Spec: on a runtime with one blocking thread, held busy, a seed is
/// asked for; once the emulator has left its slot (the encode queued), the
/// runtime is stopped (`abort`) and the thread released; the seed's request
/// returns within the test's bound, and the runtime's encodes end.
#[test]
fn a_seed_whose_runtime_is_stopped_mid_encode_answers_and_ends() {
    one_blocking_thread().block_on(async {
        let (host, _test_host) = host_with_history().await;
        let (release, occupier) = occupy_the_blocking_thread().await;
        let seeding = tokio::spawn({
            let host = host.clone();
            async move {
                let _ = host
                    .history_seed(terminal_host::protocol::MAX_SNAPSHOT)
                    .await;
            }
        });
        wait_away_or(&host, || seeding.is_finished()).await;
        assert!(!seeding.is_finished(), "premise: the seed is in flight");
        host.abort();
        let _ = release.send(());
        tokio::time::timeout(WAIT, seeding)
            .await
            .expect("the seed answers once its runtime is stopped")
            .expect("the seed task");
        tokio::time::timeout(WAIT, host.encodes_ended())
            .await
            .expect("the cancelled encode ends");
        occupier.await.expect("the occupier");
    });
}

/// A caller that stops waiting for a seed of a runtime that has ended leaves
/// the emulator readable.
///
/// Why: the sol review's second reproduced stranding: an encode the caller
/// owned (of a runtime already ended) lost the emulator when the caller was
/// cancelled, and every later read waited for good. Only a running runtime's
/// task encodes a seed now; an ended one gives none. Spec: on a runtime with
/// one blocking thread, for a stand-in host that went away (its runtime
/// ended), with the thread held busy, a seed is asked for and its caller is
/// cancelled once the emulator is away or the request answered; once the
/// thread is released and every encode ended, a `read` succeeds within the
/// bound. A lost emulator also answers promptly, with an error.
#[test]
fn a_cancelled_seed_of_an_ended_runtime_leaves_the_emulator_readable() {
    one_blocking_thread().block_on(async {
        let (host, test_host) = host_with_history().await;
        drop(test_host);
        wait_for(&host, "the runtime's end", |host| {
            matches!(
                host.liveness(),
                Liveness::Gone | Liveness::Unavailable { .. }
            )
        })
        .await;
        let (release, occupier) = occupy_the_blocking_thread().await;
        let seeding = tokio::spawn({
            let host = host.clone();
            async move {
                let _ = host
                    .history_seed(terminal_host::protocol::MAX_SNAPSHOT)
                    .await;
            }
        });
        wait_away_or(&host, || seeding.is_finished()).await;
        seeding.abort();
        let _ = release.send(());
        occupier.await.expect("the occupier");
        tokio::time::timeout(WAIT, host.encodes_ended())
            .await
            .expect("no encode runs");
        tokio::time::timeout(WAIT, host.read(|_| ()))
            .await
            .expect("the read finishes")
            .expect("the emulator is still readable");
    });
}

/// A caller that stops waiting for a seed of a running runtime leaves the
/// emulator to come back, and the runtime driving its host.
///
/// Why: a Restart's request handler can be cancelled while the seed is
/// encoded (its client went away); the runtime's task owns the encode, so
/// the emulator must come back and later reads and seeds work. Spec: with
/// the runtime's encodes held at an encode gate, a seed is asked for; once
/// the encode reaches the gate, its caller must finish cancelling before
/// the encoder is released. The next read must find the original screen
/// within the bound. A later seed and new output must still work.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_cancelled_seed_of_a_running_runtime_gives_the_emulator_back() {
    let gate = crate::hosts::terminal::EncodeGate::closed();
    let (host, test_host) = adopt_test_host_with(
        TestHostSpec {
            options: Some(crate::hosts::HostTerminalOptions {
                encode_gate: Some(gate.clone()),
                ..test_host_options(None)
            }),
            ..TestHostSpec::default()
        },
        crate::hosts::Adoption::Fresh,
    )
    .await;
    test_host.output(b"seed line 01\r\n");
    wait_for(&host, "the output", |host| {
        host.screen_tail(4096).contains("seed line 01")
    })
    .await;
    let seeding = tokio::spawn({
        let host = host.clone();
        async move {
            host.history_seed(terminal_host::protocol::MAX_SNAPSHOT)
                .await
        }
    });
    let entered = {
        let gate = gate.clone();
        tokio::task::spawn_blocking(move || gate.wait_entered(WAIT))
            .await
            .expect("the wait")
    };
    assert!(entered, "premise: the seed's encode reached the gate");
    seeding.abort();
    let cancelled = tokio::time::timeout(WAIT, seeding).await;
    let encoder_held = !gate.passed();
    gate.open();
    assert!(
        matches!(&cancelled, Ok(Err(error)) if error.is_cancelled()),
        "the caller must cancel with the encoder still held: {cancelled:?}"
    );
    assert!(
        encoder_held,
        "the encoder passed the gate before cancellation"
    );
    let screen = tokio::time::timeout(WAIT, host.read(|emu| emu.screen_tail(4096)))
        .await
        .expect("the read finishes")
        .expect("the emulator came back");
    assert!(screen.contains("seed line 01"), "retained screen: {screen}");
    assert!(
        host.history_seed(terminal_host::protocol::MAX_SNAPSHOT)
            .await
            .is_some(),
        "a later seed is given"
    );
    test_host.output(b"after the seed\r\n");
    wait_for(&host, "output after the seed", |host| {
        host.screen_tail(4096).contains("after the seed")
    })
    .await;
}

/// A supervisor with dummy launches, whose host starts fail once the
/// session exists and whose Restart can be held at its window by `window`,
/// and a resumable session of it made a host session: its agent terminal is
/// a stand-in host, adopted with `options`, whose child has exited (so a
/// Restart stops nothing and needs no consent). Returns the supervisor, the
/// session's id, the stand-in's runtime and the stand-in, and the state
/// directory.
///
/// The session is created in a real host ([`refusable_host_program`]) and
/// then given the stand-in, with the created host ended; every host start
/// after the create is refused, so a Restart fails definitively when it
/// starts its new host.
///
/// With `stopped` the Restart is one that stops a running agent and goes
/// through: the stand-in's child is left running, host starts are not
/// refused, and `stopped` is called once the Restart has ended that child,
/// just before it reads the old terminal's history.
async fn host_session_with(
    options: crate::hosts::HostTerminalOptions,
    window: Option<RestartWindowGate>,
    stopped: Option<Arc<dyn Fn() + Send + Sync>>,
) -> (Arc<Supervisor>, String, HostTerminal, TestHost, StateDir) {
    let restarts_a_running_agent = stopped.is_some();
    let state = StateDir::new();
    let (program, starts) = refusable_host_program(&state);
    let mut seams = SupervisorSeams {
        host_program: Some(program),
        ..host_seams()
    };
    seams.faults.restart_window_gate = window;
    seams.faults.restart_stopped = stopped;
    let sup = Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        SupervisorTimeouts::default(),
        seams,
    )
    .await
    .expect("supervisor");
    let created = create_resumable_session(&sup, "/tmp", "sleep 300").await;
    if !restarts_a_running_agent {
        starts.refuse();
    }
    let id = created.id.clone();
    let (old, test_host) = adopt_test_host_with(
        TestHostSpec {
            options: Some(options),
            ..TestHostSpec::default()
        },
        crate::hosts::Adoption::Fresh,
    )
    .await;
    test_host.output(b"seed line 01\r\n");
    if !restarts_a_running_agent {
        test_host.exit(0);
        wait_for(&old, "the stand-in's exit", |host| {
            matches!(host.liveness(), Liveness::Exited { .. })
        })
        .await;
    }
    sup.store
        .set_terminal_for_test(
            &id,
            crate::store::TerminalKind::Host,
            old.clone().recorded_address(),
        )
        .await
        .expect("make the row a host row");
    let created_host = {
        let mut sessions = sup.sessions.lock().await;
        let entry = sessions.get(&id).cloned().expect("the created session");
        sessions.insert(
            id.clone(),
            Arc::new(SessionEntry {
                terminal: Some(old.clone()),
                direct: None,
                info: entry.info.clone(),
                run: entry.run.clone(),
                session: entry.session.clone(),
                snapshot: entry.snapshot.clone(),
                canonical_cwd: entry.canonical_cwd.clone(),
                generation: entry.generation,
                agent_instance: entry.agent_instance.clone(),
                scope: entry.scope.clone(),
            }),
        );
        entry.terminal.clone()
    };
    // The host the create started is off the entry now; end it, so the
    // only host the session has is the stand-in.
    let Some(created_host) = created_host else {
        panic!("premise: the create started its agent in a host");
    };
    let ended = created_host.shutdown().await;
    assert!(
        ended.as_ref().is_ok_and(|report| report.ended),
        "premise: the created host ended: {ended:?}"
    );
    (sup, id, old, test_host, state)
}

/// An orderly stop that begins while a Restart's seed is encoded refuses
/// the Restart promptly, with the generation unclaimed, and the stop does not
/// hang.
///
/// Why: the seed is read before the generation is claimed so that a stop
/// meanwhile leaves the session as it was; the stop cancels the encode as it
/// closes the old runtime (still on the session map then), and the Restart
/// must turn the missing seed into the "supervisor is stopping" refusal
/// rather than wait or start an empty terminal. Spec: with the old runtime's
/// encodes held at an encode gate, a consented Restart's seed reaches the
/// gate; the host side of an orderly stop (one-second budget) returns within
/// the test's bound; the Restart fails within it saying the supervisor is
/// stopping; the gate saw the encode cancelled; the runtime's encodes ended;
/// the row is still at generation 0.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_stop_during_a_restarts_seed_refuses_it_promptly() {
    let gate = crate::hosts::terminal::EncodeGate::closed();
    let (sup, id, old, _test_host, _state) = host_session_with(
        crate::hosts::HostTerminalOptions {
            encode_gate: Some(gate.clone()),
            ..test_host_options(None)
        },
        None,
        None,
    )
    .await;
    let restart = tokio::spawn({
        let sup = Arc::clone(&sup);
        let id = id.clone();
        async move { sup.restart_session(&id, true, None, None).await }
    });
    let entered = {
        let gate = gate.clone();
        tokio::task::spawn_blocking(move || gate.wait_entered(WAIT))
            .await
            .expect("the wait")
    };
    assert!(entered, "premise: the seed's encode reached the gate");
    tokio::time::timeout(WAIT, sup.checkpoint_hosts_for_test(Duration::from_secs(1)))
        .await
        .expect("the stop's host side does not hang");
    let refused = tokio::time::timeout(WAIT, restart)
        .await
        .expect("the restart answers")
        .expect("the restart task")
        .expect_err("a stop during the seed refuses the restart");
    assert!(
        format!("{refused:#}").contains("supervisor is stopping"),
        "{refused:#}"
    );
    assert!(gate.cancelled(), "the stop cancelled the seed's encode");
    tokio::time::timeout(WAIT, old.encodes_ended())
        .await
        .expect("the encode ended");
    let row = sup.store.session(&id).await.expect("read").expect("row");
    assert_eq!(row.generation, 0, "no generation was claimed");
}

/// A Restart reads the old terminal's history only once the stopped
/// program's last output and its exit record have arrived.
///
/// Why: a real host can report its program dead before the output it drained
/// and the exit record reach the supervisor (`crates/terminal-host/SPEC.md`,
/// the `InfoReply` fields and "Child exit and end of output"). A Restart that read the history when the
/// program died would lose what the agent printed while it was being stopped
/// (R-E956A). Spec: a consented Restart stops the stand-in's running program,
/// and the stand-in reports nothing. No encode of the old history starts
/// during a short observation. The stand-in then sends the last words, enough
/// lines to push them into history, and the exit record; the Restart
/// succeeds, and the new terminal's history holds the last words.
///
/// Everything up to the read has to fit in the five seconds the wait is
/// allowed, so only a machine stalled for about four seconds can fail a
/// correct build; the failure messages give the time that had passed.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_restart_waits_for_the_stopped_programs_last_output() {
    let gate = crate::hosts::terminal::EncodeGate::closed();
    let stopped = Arc::new(tokio::sync::Notify::new());
    // The stand-in's host process is this test runner, which does not end when
    // told to shut down, so the Restart waits out this deadline when it ends
    // the old host. Only the test's length depends on it.
    let mut options = test_host_options(None);
    options.deadlines.shutdown = Duration::from_millis(200);
    options.encode_gate = Some(gate.clone());
    let (sup, id, old, test_host, _state) = host_session_with(
        options,
        None,
        Some(Arc::new({
            let stopped = Arc::clone(&stopped);
            move || stopped.notify_one()
        })),
    )
    .await;
    let child = test_host.child_pid();
    assert!(runs(child), "premise: the stand-in's program {child} runs");
    let mut restart = tokio::spawn({
        let sup = Arc::clone(&sup);
        let id = id.clone();
        async move { sup.restart_session(&id, true, None, None).await }
    });
    tokio::time::timeout(WAIT, async {
        tokio::select! {
            () = stopped.notified() => {}
            done = &mut restart => panic!("the restart ended before its stop: {done:?}"),
        }
    })
    .await
    .expect("the restart stops the program");
    let since_stop = tokio::time::Instant::now();
    assert!(!runs(child), "premise: the stop ended the program");
    assert!(
        matches!(old.liveness(), Liveness::Running { .. }),
        "premise: no exit record has arrived: {:?}",
        old.liveness()
    );

    // Whether the history's encode reaches the gate within `within`.
    let encode_starts = async |within: Duration| {
        let gate = gate.clone();
        tokio::task::spawn_blocking(move || gate.wait_entered(within))
            .await
            .expect("the observation")
    };
    let early = encode_starts(Duration::from_millis(300)).await;
    if early {
        // Release the encode, so that the failure is not held up by the gate.
        gate.open();
    }
    assert!(
        !early,
        "the history was read {:?} after the stop, before the program's last output",
        since_stop.elapsed()
    );

    test_host.output(b"LAST WORDS\r\n");
    for n in 1..=60 {
        test_host.output(format!("closing line {n:02}\r\n").as_bytes());
    }
    test_host.exit(0);
    // Shorter than what is left of the Restart's own five seconds, so that
    // running into that limit does not pass for the exit record's doing.
    assert!(
        encode_starts(Duration::from_secs(4)).await,
        "the exit record did not let the Restart read the history; {:?} after the stop",
        since_stop.elapsed()
    );
    let read_after = since_stop.elapsed();
    gate.open();
    tokio::time::timeout(WAIT, restart)
        .await
        .expect("the restart answers")
        .expect("the restart task")
        .expect("the restart succeeds");

    let new = sup
        .sessions
        .lock()
        .await
        .get(&id)
        .and_then(|entry| entry.terminal.clone())
        .expect("the restarted session's terminal");
    assert_ne!(new, old, "the restart started a new host");
    wait_for(&new, "the new terminal's history", |host| {
        host.status().caught_up
    })
    .await;
    let history = new
        .read(|emulator| history_text(emulator))
        .await
        .expect("the new emulator");
    assert!(
        history.contains("LAST WORDS"),
        "read {read_after:?} after the stop: {history}"
    );
    let ended = new.shutdown().await;
    assert!(
        ended.as_ref().is_ok_and(|report| report.ended),
        "the new host ended: {ended:?}"
    );
}

/// A host restart that fails definitively after an orderly stop gathered the
/// host terminals puts back a placeholder, never the old runtime, whose
/// encode in progress the stop then cancels.
///
/// Why: the reviews' finding against the failure path's republication: the
/// old runtime is off the session map while the restart runs, so the stop's
/// gather misses it, and restoring it afterwards would leave a connected
/// runtime and its encodes running past the stop that should have closed
/// them. Spec: a host session (its stand-in's child has exited, so nothing
/// is stopped), restarted under a supervisor whose host program does not
/// exist, with the restart held at its window (the session off the map); a
/// checkpoint of the old runtime started there is held at its encode gate
/// (the emulator away); the host side of an orderly stop runs, and the
/// restart is released: it fails; the session's terminal is a host
/// placeholder; the old runtime has ended (its status channel closed), the
/// gate saw the held encode cancelled, and the runtime's encodes ended.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_failed_host_restart_after_a_stop_began_restores_a_placeholder() {
    let (reached_tx, reached_rx) = tokio::sync::oneshot::channel::<()>();
    let (release_tx, release_rx) = tokio::sync::oneshot::channel::<()>();
    let reached = Arc::new(std::sync::Mutex::new(Some(reached_tx)));
    let release = Arc::new(tokio::sync::Mutex::new(Some(release_rx)));
    let window: RestartWindowGate = Arc::new(move || {
        let reached = Arc::clone(&reached);
        let release = Arc::clone(&release);
        Box::pin(async move {
            if let Some(tx) = reached.lock().expect("gate mutex").take() {
                let _ = tx.send(());
            }
            if let Some(rx) = release.lock().await.take() {
                let _ = rx.await;
            }
        })
    });
    let encodes = crate::hosts::terminal::EncodeGate::closed();
    encodes.open();
    let (sup, id, old, test_host, _state) = host_session_with(
        crate::hosts::HostTerminalOptions {
            encode_gate: Some(encodes.clone()),
            // This test deliberately leaves a stop checkpoint encoding
            // for the failed Restart to cancel; a skip would remove that premise.
            checkpoints: crate::hosts::CheckpointPolicy {
                stop_min_bytes: 0,
                ..Default::default()
            },
            ..test_host_options(None)
        },
        Some(window),
        None,
    )
    .await;

    let mut restart = tokio::spawn({
        let sup = Arc::clone(&sup);
        let id = id.clone();
        async move { sup.restart_session(&id, true, None, None).await }
    });
    tokio::time::timeout(WAIT, async {
        tokio::select! {
            reached = reached_rx => reached.expect("the gate reports arrival"),
            done = &mut restart => panic!("the restart ended before its window: {done:?}"),
        }
    })
    .await
    .expect("the restart reaches its window");
    // An encode the stop will have to cancel: a checkpoint of the old
    // runtime, of output it has not checkpointed, held at the gate.
    encodes.close();
    test_host.output(b"more output\r\n");
    wait_for(&old, "the new output", |host| {
        host.screen_tail(4096).contains("more output")
    })
    .await;
    let checkpoint = tokio::spawn({
        let old = old.clone();
        async move { old.checkpoint_now(tokio::time::Instant::now() + WAIT).await }
    });
    wait_away_or(&old, || checkpoint.is_finished()).await;
    assert!(
        old.try_read(|_| ()).is_none(),
        "premise: the checkpoint's encode holds the emulator"
    );
    sup.checkpoint_hosts_for_test(Duration::from_secs(1)).await;
    let _ = release_tx.send(());
    let restarted = tokio::time::timeout(WAIT, restart)
        .await
        .expect("the restart finishes")
        .expect("the restart task");
    restarted.expect_err("no host can start from a program that does not exist");

    let entry = sup
        .sessions
        .lock()
        .await
        .get(&id)
        .cloned()
        .expect("the entry");
    match &entry.terminal {
        Some(host) => assert!(host.is_placeholder(), "a placeholder"),
        other => panic!("not a host placeholder: {other:?}"),
    }
    let mut status = old.subscribe();
    let ended = tokio::time::timeout(WAIT, async { while status.changed().await.is_ok() {} }).await;
    assert!(ended.is_ok(), "the old runtime was stopped");
    tokio::time::timeout(WAIT, old.encodes_ended())
        .await
        .expect("no encode of the old runtime runs");
    assert!(
        encodes.cancelled() && !encodes.expired(),
        "the held encode was cancelled, not let through"
    );
    drop(checkpoint);
}

/// A host agent session with an earlier host start outstanding, as
/// [`host_agent_with_an_earlier_start`] makes it.
struct HostAgentWithEarlierStart {
    id: String,
    /// The session's entry as installed, whose activity reading a test
    /// can change while a Restart runs.
    entry: Arc<SessionEntry>,
    /// The session's agent terminal: the stand-in host tagged as its
    /// generation-0 agent, its program running.
    current_host: TestHost,
    /// The stand-in host tagged as its generation-1 agent, named by a
    /// launch record, its program running.
    earlier_host: TestHost,
    _current: HostTerminal,
}

/// Make a resumable session of `sup` (on `state`) a host agent session
/// whose agent terminal is a stand-in host tagged as its generation-0 agent
/// with its program running and the session reading `reading`, beside a
/// second stand-in host tagged as its generation-1 agent with its program
/// running, which a launch record names with `starter` as its first stage:
/// a Restart has a launch to settle after the held host's, whose program it
/// would root into its stop.
async fn host_agent_with_an_earlier_start(
    sup: &Arc<Supervisor>,
    state: &StateDir,
    starter: crate::hosts::HostProcess,
    reading: crate::agent_kind::screen_reader::ScreenState,
) -> HostAgentWithEarlierStart {
    let created = create_resumable_session(sup, "/tmp", "sleep 300").await;
    let id = created.id.clone();
    let hosts = crate::hosts::ensure_hosts_dir(&std::path::absolute(state.path()).unwrap())
        .expect("the socket directory");
    let tag = |generation| {
        crate::hosts::HostTag {
            session_id: id.clone(),
            created_ns: 1,
            role: crate::hosts::HostRole::Agent {
                generation,
                agent_instance: None,
            },
        }
        .encode()
        .expect("a tag")
    };
    let current_name = crate::hosts::free_host_name(state.path()).expect("a name");
    let (current, current_host) =
        adopt_test_host_at(&current_name.socket_in(&hosts), tag(0), None).await;
    let earlier_name = crate::hosts::free_host_name(state.path()).expect("a name");
    let earlier_host = start_test_host_at(&earlier_name.socket_in(&hosts), tag(1), false);
    let record = super::host_launch::LaunchHostRecord {
        socket: earlier_name,
        starter,
    };
    std::fs::write(
        LaunchArtifacts::for_launch(state.path(), &id, 1).host(),
        record.encode(),
    )
    .expect("write the launch record");
    sup.store
        .set_terminal_for_test(
            &id,
            crate::store::TerminalKind::Host,
            current.clone().recorded_address(),
        )
        .await
        .expect("make the row a host row");
    let installed = {
        let mut sessions = sup.sessions.lock().await;
        let entry = sessions.get(&id).cloned().expect("the created session");
        let installed = Arc::new(SessionEntry {
            terminal: Some(current.clone()),
            direct: None,
            info: entry.info.clone(),
            run: entry.run.clone(),
            session: entry.session.clone(),
            snapshot: entry.snapshot.clone(),
            canonical_cwd: entry.canonical_cwd.clone(),
            generation: entry.generation,
            agent_instance: entry.agent_instance.clone(),
            scope: entry.scope.clone(),
        });
        {
            let mut activity = installed.run.activity.lock().unwrap();
            activity.reading.state = reading;
            activity.startup_provisional = false;
        }
        sessions.insert(id.clone(), Arc::clone(&installed));
        installed
    };
    assert!(
        runs(current_host.child_pid()) && runs(earlier_host.child_pid()),
        "premise: both programs run"
    );
    HostAgentWithEarlierStart {
        id,
        entry: installed,
        current_host,
        earlier_host,
        _current: current,
    }
}

/// Restart can't risk starting a second agent when an earlier launch
/// can't be accounted for. As with a chat agent, the user needs the
/// record's path and both ways to delete the session.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_terminal_restart_names_the_damaged_record_and_both_delete_routes() {
    let state = StateDir::new();
    let sup = host_supervisor(state.path(), dummy_exe()).await.unwrap();
    let session = host_agent_with_an_earlier_start(
        &sup,
        &state,
        ended_starter(),
        crate::agent_kind::screen_reader::ScreenState::Idle,
    )
    .await;
    let earlier = LaunchArtifacts::for_launch(state.path(), &session.id, 1);
    assert!(earlier.host().exists());
    std::fs::write(earlier.host(), "damaged").unwrap();
    let refused = sup
        .restart_session(&session.id, false, None, None)
        .await
        .unwrap_err();
    assert_eq!(error_kind(&refused), ErrorKind::Conflict);
    let message = format!("{refused:#}");
    assert!(
        message.contains(earlier.host().to_str().unwrap()),
        "{message}"
    );
    assert_delete_advice(&message, true);
    assert!(runs(session.current_host.child_pid()) && runs(session.earlier_host.child_pid()));
}

/// A Restart without consent of a working host agent is refused before
/// anything is touched, also a program an earlier host start of the session
/// left running.
///
/// Why: the sol review's second-round finding. Settling the session's
/// earlier host starts roots their running programs into a sweep that also
/// takes every process carrying the session's marker, so a sweep run before
/// the consent check stopped the working agent the check exists to protect,
/// and the refusal came after the damage. Spec: a session whose agent
/// terminal is a stand-in host tagged as its generation-0 agent, with its
/// program running and the session reading as working, and a second
/// stand-in host tagged as its generation-1 agent, named by a launch record
/// whose first stage has ended, with its program running: a Restart without
/// consent returns `RestartNeedsStopConsent` and both programs still run.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_restart_without_consent_touches_no_program_of_a_working_host_agent() {
    let state = StateDir::new();
    let sup = host_supervisor(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let mut ended = std::process::Command::new("true")
        .spawn()
        .expect("a process");
    let starter = crate::hosts::HostProcess {
        pid: ended.id(),
        start: 0,
    };
    ended.wait().expect("reap it");
    let session = host_agent_with_an_earlier_start(
        &sup,
        &state,
        starter,
        crate::agent_kind::screen_reader::ScreenState::Working,
    )
    .await;

    let refused = sup
        .restart_session(&session.id, false, None, None)
        .await
        .expect_err("a working agent is not restarted without consent");
    assert_eq!(
        error_kind(&refused),
        ErrorKind::RestartNeedsStopConsent,
        "{refused:#}"
    );
    assert!(
        runs(session.current_host.child_pid()),
        "the working agent's program still runs"
    );
    assert!(
        runs(session.earlier_host.child_pid()),
        "the earlier start's program still runs"
    );
}

/// A Restart without consent asks again after it settled the session's
/// earlier host starts, and refuses an agent that started working while it
/// waited.
///
/// Why: the reviews' third-round finding. The consent check moved before
/// the settle so that a refusal touches nothing, but the settle can wait
/// seconds on an earlier start's first stage, and the agent's input is not
/// held by the lifecycle claim: an agent idle at the first reading and
/// working by the stop would be stopped without the consent R-ZHVGQ
/// requires. Spec: the session of [`host_agent_with_an_earlier_start`],
/// reading idle, whose earlier launch record names a first stage that
/// still runs; while the settle waits for that first stage (its waiting
/// seam), the session's reading turns to working and the first stage ends;
/// the Restart returns `RestartNeedsStopConsent`, the seam fired, and
/// both programs still run.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_restart_asks_again_for_consent_after_settling_earlier_starts() {
    use crate::agent_kind::screen_reader::ScreenState;
    let entry: Arc<std::sync::OnceLock<Arc<SessionEntry>>> = Arc::default();
    let first_stage = std::process::Command::new("sleep")
        .arg("300")
        .spawn()
        .expect("a stand-in first stage");
    let starter =
        crate::hosts::HostProcess::current(first_stage.id()).expect("the first stage runs");
    let first_stage = Arc::new(std::sync::Mutex::new(Some(first_stage)));
    let _first_stage_ends = EndsChildOnDrop(Arc::clone(&first_stage));
    let waited = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let mut seams = host_seams();
    seams.faults.launch_starter_waiting = Some(Arc::new({
        let entry = Arc::clone(&entry);
        let first_stage = Arc::clone(&first_stage);
        let waited = Arc::clone(&waited);
        move || {
            waited.store(true, std::sync::atomic::Ordering::SeqCst);
            if let Some(entry) = entry.get() {
                entry.run.activity.lock().unwrap().reading.state = ScreenState::Working;
            }
            end_child(&first_stage);
        }
    }));
    let state = StateDir::new();
    let sup = Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        SupervisorTimeouts::default(),
        seams,
    )
    .await
    .expect("supervisor");
    let session = host_agent_with_an_earlier_start(&sup, &state, starter, ScreenState::Idle).await;
    let _ = entry.set(Arc::clone(&session.entry));
    assert_eq!(
        crate::service::status::live_status(&session.entry),
        SessionStatus::Idle,
        "premise: the agent reads idle at the first check"
    );

    let refused = sup
        .restart_session(&session.id, false, None, None)
        .await
        .expect_err("an agent working by the stop is not restarted without consent");
    assert!(
        waited.load(std::sync::atomic::Ordering::SeqCst),
        "premise: the settle waited for the first stage"
    );
    assert_eq!(
        error_kind(&refused),
        ErrorKind::RestartNeedsStopConsent,
        "{refused:#}"
    );
    assert!(
        runs(session.current_host.child_pid()),
        "the working agent's program still runs"
    );
    assert!(
        runs(session.earlier_host.child_pid()),
        "the earlier start's program still runs"
    );
}

/// Kill and reap the child in `slot`, if it is still there. Shared with
/// the direct-agent Restart tests (`tests::direct_agents`), whose settle
/// waits on a stand-in first stage the same way.
pub(super) fn end_child(slot: &std::sync::Mutex<Option<std::process::Child>>) {
    if let Some(mut child) = slot.lock().unwrap_or_else(|e| e.into_inner()).take() {
        let _ = child.kill();
        let _ = child.wait();
    }
}

/// Ends the stand-in child in its slot when dropped, so a test that fails
/// before its seam ended the child leaves no process behind.
pub(super) struct EndsChildOnDrop(pub(super) Arc<std::sync::Mutex<Option<std::process::Child>>>);

impl Drop for EndsChildOnDrop {
    fn drop(&mut self) {
        end_child(&self.0);
    }
}
/// A short tail takes no stop slot and its runtime closes while a host at
/// the threshold still occupies the only slot. Leaving the old snapshot
/// and tail deliberately counts as success, rather than a timed-out save.
/// The held large encode makes this boundary observable before final close.
#[farhelm_testtrace::test]
async fn an_orderly_stop_skips_small_tails_before_waiting_for_a_slot() {
    use crate::hosts::terminal::EncodeGate;

    /// Keep an assertion failure from holding a blocking encoder until its
    /// independent safety timeout.
    struct ReleaseEncode(EncodeGate);
    impl Drop for ReleaseEncode {
        fn drop(&mut self) {
            self.0.open();
        }
    }

    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let small_gate = EncodeGate::closed();
    let large_gate = EncodeGate::closed();
    let _release = (
        ReleaseEncode(large_gate.clone()),
        ReleaseEncode(small_gate.clone()),
    );
    let mut hosts = Vec::new();
    let mut peers = Vec::new();
    for (id, tail, gate) in [
        ("small", 127, small_gate.clone()),
        ("threshold", 128, large_gate.clone()),
    ] {
        let mut options = test_host_options(None);
        options.checkpoints.stop_min_bytes = 128;
        options.encode_gate = Some(gate);
        assert!(
            (tail as u64)
                < options
                    .checkpoints
                    .min_bytes
                    .min(options.checkpoints.max_bytes),
            "no automatic checkpoint is due"
        );
        let (host, peer) = adopt_test_host_with(
            TestHostSpec {
                options: Some(options),
                ..TestHostSpec::default()
            },
            crate::hosts::Adoption::Fresh,
        )
        .await;
        peer.output(&vec![b'x'; tail]);
        wait_for(&host, "the fully processed tail", |host| {
            host.status().position.offset == tail as u64
        })
        .await;
        assert_eq!(host.status().checkpoint, None);
        sup.sessions.lock().await.insert(
            id.to_string(),
            Arc::new(entry_with(Some(host.clone()), LastOutcome::Running)),
        );
        hosts.push(host);
        peers.push(peer);
    }
    let inspect = async {
        let gate = large_gate.clone();
        assert!(
            tokio::task::spawn_blocking(move || gate.wait_entered(WAIT))
                .await
                .expect("wait for the threshold encode")
        );
        let mut status = hosts[0].subscribe();
        tokio::time::timeout(WAIT, async { while status.changed().await.is_ok() {} })
            .await
            .expect("the skipped runtime closes before the held checkpoint finishes");
        assert!(!small_gate.passed(), "the short tail was never encoded");
        assert_eq!(
            hosts[0].status().checkpoint,
            None,
            "the previous snapshot is kept"
        );
        assert!(
            hosts[1].status().checkpoint.is_none(),
            "the threshold encode is still held"
        );
        large_gate.open();
    };
    let (current, ()) = tokio::join!(sup.checkpoint_hosts_for_exit_with_slots(WAIT, 1), inspect);
    assert!(current, "a deliberate skip is a successful stop");
    assert!(
        hosts[1].status().checkpoint.is_some(),
        "the threshold tail was saved"
    );
    assert!(!small_gate.passed());
    assert!(!large_gate.expired());
    drop(peers);
}

// ---- Rows an older database left behind ------------------------------------------

/// What a backup can have recorded for the session of `confirmed`, a row
/// running at its host's address: that row, and the ones that say in each way
/// a row can that no agent runs. A session restarted after the backup was
/// taken may run whatever its row here says.
pub(super) fn backup_rows(confirmed: &StoredSession) -> Vec<(&'static str, StoredSession)> {
    let running = confirmed.clone();
    let exited = StoredSession {
        outcome: LastOutcome::Exited {
            exit_code: Some(0),
            annotation: None,
        },
        ..confirmed.clone()
    };
    let interrupted = StoredSession {
        outcome: LastOutcome::Interrupted,
        launch_boot_ended: true,
        ..confirmed.clone()
    };
    let failed = StoredSession {
        outcome: LastOutcome::Error {
            detail: "the launch failed".into(),
        },
        terminal_address: String::new(),
        failed_before_host: true,
        ..confirmed.clone()
    };
    vec![
        ("running", running),
        ("exited", exited),
        ("interrupted by a reboot", interrupted),
        ("failed to start", failed),
    ]
}

/// Store `row` through a supervisor that is gone again before this returns, so
/// that the next one to open `state` finds it, and return it as stored.
pub(super) async fn store_row(state: &StateDir, row: StoredSession) -> StoredSession {
    let id = row.id.clone();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    sup.store
        .insert_session(row, None)
        .await
        .expect("insert the session's row");
    sup.store
        .session(&id)
        .await
        .expect("read the row back")
        .expect("the row exists")
}

/// Assert that `stored`'s session on `sup` shows a later launch than the row's
/// that may run and could not be read: it lists as unknown, marked as the
/// supervisor's answer so that no app keeps showing an older status; a pass of
/// the ticker's observer records nothing; and the Delete an app would send for
/// a session it shows as ended, without a warning about a running agent, is
/// refused. Target the agent the listing shows, even when the backup
/// already records a replacement. Naming the first agent in that case
/// would make Stop and Delete refuse before checking the launch.
/// Restart needs a resumable conversation for the same reason.
/// The row stays unchanged through all three requests.
pub(super) async fn assert_shows_unread_launch(
    sup: &Arc<Supervisor>,
    stored: &StoredSession,
    what: &str,
    restart_reason: &str,
) {
    let row = async || sup.store.session(&stored.id).await.unwrap();
    let entry = sup.sessions.lock().await[&stored.id].clone();
    let shown = crate::service::status::entry_info(&entry);
    assert_eq!(shown.status, SessionStatus::Unknown, "{what}");
    assert!(shown.unknown_authoritative, "{what}");
    assert_eq!(shown.agent_instance, stored.agent_instance, "{what}");
    assert_eq!(row().await.as_ref(), Some(stored), "{what}: the reload");
    sup.reconcile_for_test().await;
    assert_eq!(row().await.as_ref(), Some(stored), "{what}: an observation");

    let stopped = refusal(
        control_reply(
            sup,
            ControlMsg::StopSession {
                expected_agent: farhelm_proto::AgentTarget::Exact(shown.agent_instance.clone()),
                failed_run: None,
                req_id: 1,
                session_id: stored.id.clone(),
                refuse_if_tabs_open: true,
                refuse_if_agent_running: false,
                refuse_if_working: false,
            },
        )
        .await,
        what,
    );
    let cause = if entry.terminal.is_some() {
        "terminal host is unavailable"
    } else {
        "latest launch was never confirmed"
    };
    assert!(stopped.contains(cause), "{what}: {stopped}");
    assert_eq!(row().await.as_ref(), Some(stored), "{what}: Stop");
    let restart = sup
        .restart_session(&stored.id, false, None, None)
        .await
        .expect_err("unsettled launch");
    assert!(
        format!("{restart:#}").contains(restart_reason),
        "{what}: {restart:#}"
    );
    assert_eq!(row().await.as_ref(), Some(stored), "{what}: Restart");
    let shown_ended = farhelm_proto::SessionInfo {
        status: SessionStatus::Exited { exit_code: Some(0) },
        unknown_authoritative: false,
        ..shown
    };
    let refused = refusal(
        control_reply(
            sup,
            ControlMsg::DeleteSession {
                expected_agent_instance: shown_ended.agent_instance.clone(),
                force_damaged_records: false,
                bulk_replace: false,
                req_id: 1,
                session_id: stored.id.clone(),
                guard: farhelm_proto::DeleteGuard::for_session(&shown_ended),
                refuse_if_agent_request_in_flight: false,
            },
        )
        .await,
        what,
    );
    assert!(!refused.is_empty(), "{what}");
    assert_eq!(row().await.as_ref(), Some(stored), "{what}: a Delete");
}

/// A missing command or conversation would refuse Restart before the
/// unread host could exercise the safety check.
fn make_resumable(row: &mut StoredSession) {
    row.captured_conversation = Some("s1".into());
    if let farhelm_proto::SessionLaunch::Legacy {
        resume_template,
        agent_kind,
        ..
    } = &mut row.launch
    {
        *agent_kind = AgentKind::Claude;
        *resume_template = Some(vec!["agent".into(), "{conversation}".into()]);
    }
}

/// A real terminal host with no supervisor connected. Keep both process
/// identities so a refusal that killed the child but kept the host fails too.
/// A second connection to check would take the host away from a reload.
#[cfg(target_os = "linux")]
pub(super) struct AgentTerminal {
    pub(super) socket: PathBuf,
    pub(super) host: crate::hosts::HostProcess,
    pub(super) child: Option<crate::hosts::ProcessRoot>,
}

#[cfg(target_os = "linux")]
impl AgentTerminal {
    /// Make the state a restored database can meet. No production operation
    /// changes agents yet, so give the host its ID directly. The caller
    /// decides whether the launch record survived the restore too.
    pub(super) async fn start(
        state: &StateDir,
        generation: i64,
        agent: &str,
        exited: bool,
    ) -> Self {
        Self::for_session(state, "s1", generation, agent, exited).await
    }

    /// A test that checks scope operations needs a UUID for its session.
    pub(super) async fn for_session(
        state: &StateDir,
        id: &str,
        generation: i64,
        agent: &str,
        exited: bool,
    ) -> Self {
        use crate::hosts;
        let tag = hosts::HostTag {
            session_id: id.into(),
            created_ns: 1,
            role: hosts::HostRole::Agent {
                generation,
                agent_instance: Some(agent.into()),
            },
        };
        let child = hosts::ChildSpec {
            argv: if exited {
                vec!["/bin/true".into()]
            } else {
                vec!["/bin/sleep".into(), "600".into()]
            },
            cwd: state.path().into(),
            env: Vec::new(),
            size: terminal_host::protocol::Size { cols: 80, rows: 24 },
            journal_cap: hosts::DEFAULT_JOURNAL_CAP,
            initial_snapshot: None,
        };
        let socket = hosts::spawn_host(
            &hosts::test_program::unit_test_host_program(),
            state.path(),
            child,
            &tag,
        )
        .await
        .unwrap()
        .socket;
        let terminal = HostTerminal::adopt(&socket, hosts::Adoption::Recovered, Default::default())
            .await
            .unwrap();
        assert_eq!(terminal.tag(), Some(&tag));
        let host = terminal.adopted_process().unwrap();
        let child = if exited {
            wait_for_host_exit(&terminal, "the later agent").await;
            None
        } else {
            Some(terminal.live_root().unwrap().expect("live agent"))
        };
        terminal.abort();
        wait_until_ended(&terminal).await;
        let started = Self {
            socket,
            host,
            child,
        };
        started.assert_running(true);
        started
    }

    /// Only a host that originally reported a running child owes a child
    /// liveness check. An exited agent's host still owns its history.
    pub(super) fn assert_running(&self, running: bool) {
        assert_eq!(self.host.is_running(), Ok(running), "{:?}", self.socket);
        if let Some(child) = self.child {
            assert_eq!(child.recheck().unwrap().is_some(), running, "{child:?}");
        }
    }
}

/// Losing the later host leaves the backup's outcome in force. Its record
/// still consumes a launch number. Sweeping leftovers must not claim to
/// have stopped the agent that had already exited. Neither a failed
/// Restart nor retrying it can change which agent the session and the
/// next host belong to.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn terminal_restart_keeps_the_agent_across_undo() {
    let state = StateDir::new();
    let mut row = host_row("s1", &socket_in_state(&state));
    make_resumable(&mut row);
    row.agent_instance = Some("saved".into());
    row.generation = 1;
    row.outcome = LastOutcome::Exited {
        exit_code: Some(7),
        annotation: None,
    };
    let stored = store_row(&state, row).await;
    let later = AgentTerminal::start(&state, 2, "other", true).await;
    record_s1_at(&state, 2, &later.socket, ended_starter());
    let terminal = adopt_exited_launch_host(&later.socket, "the later host").await;
    assert!(terminal.shutdown().await.unwrap().ended);
    later.assert_running(false);
    let mut seams = scopeless_seams();
    let collision = obstruct_next_spec(&mut seams);
    let sup = Supervisor::new_with_seams(
        state.path(),
        long_lived_launcher(&state),
        SupervisorTimeouts::default(),
        seams,
    )
    .await
    .unwrap();
    let entry = sup.sessions.lock().await["s1"].clone();
    let info = crate::service::status::entry_info(&entry);
    assert_eq!(info.status, SessionStatus::Exited { exit_code: Some(7) });
    assert_eq!(sup.store.session("s1").await.unwrap(), Some(stored.clone()));
    *collision.lock().unwrap() = Some(crate::launch::spec_path_for_launch(state.path(), "s1", 3));
    let error = sup
        .restart_session("s1", true, None, None)
        .await
        .unwrap_err();
    assert!(
        format!("{error:#}").contains("publishing this restart's launch spec"),
        "{error:#}"
    );
    assert!(
        !format!("{error:#}").contains("The old agent was stopped"),
        "{error:#}"
    );
    let restored = sup.store.session("s1").await.unwrap().unwrap();
    assert_eq!(restored.generation, 3);
    assert_eq!(restored.outcome, stored.outcome);
    assert_eq!(restored.agent_instance, stored.agent_instance);
    assert_eq!(
        sup.sessions.lock().await["s1"].agent_instance,
        stored.agent_instance
    );

    sup.restart_session("s1", true, None, None).await.unwrap();
    let restarted = sup.store.session("s1").await.unwrap().unwrap();
    assert_eq!(restarted.generation, 4);
    assert_eq!(restarted.agent_instance, stored.agent_instance);
    let entry = sup.sessions.lock().await["s1"].clone();
    assert_eq!(entry.agent_instance, stored.agent_instance);
    let terminal = entry.terminal.as_ref().unwrap();
    assert_eq!(terminal.recorded_address(), restarted.terminal_address);
    assert_eq!(
        terminal.tag().unwrap().role,
        crate::hosts::HostRole::Agent {
            generation: 4,
            agent_instance: Some("saved".into())
        }
    );
}

/// Both reloads must keep the backup's row intact and remember the exact
/// socket for Delete. In particular the second one reads the old row again.
#[cfg(target_os = "linux")]
async fn assert_other_agent(sup: &Supervisor, stored: &StoredSession, socket: &Path) {
    let entry = sup.sessions.lock().await["s1"].clone();
    let info = crate::service::status::entry_info(&entry);
    assert_eq!(info.status, SessionStatus::Unknown);
    assert!(info.unknown_authoritative, "{info:?}");
    assert_eq!(info.restart_offer, RestartOffer::Resume);
    assert_eq!(entry.agent_instance, stored.agent_instance);
    assert_eq!(*entry.run.outcome.lock().unwrap(), LastOutcome::Launching);
    let terminal = entry.terminal.as_ref().unwrap();
    assert!(terminal.is_startup_placeholder());
    assert_eq!(terminal.socket(), socket);
    assert_eq!(
        sup.store.session("s1").await.unwrap().as_ref(),
        Some(stored)
    );
}

/// A host can outlive both its agent and the record that started it. Even
/// with a usable older terminal, keep the session unknown and refuse Restart.
/// Delete can end both hosts with consent, and without consent to stop the
/// agent only when the newer host reports that its child exited.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn another_terminal_agent_blocks_recovery_until_its_host_is_gone() {
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Launch {
        OwnWithoutRecord,
        LaterWithoutRecord,
        Later,
        LaterExited,
    }
    for launch in [
        Launch::OwnWithoutRecord,
        Launch::LaterWithoutRecord,
        Launch::Later,
        Launch::LaterExited,
    ] {
        let state = StateDir::new();
        let older = AgentTerminal::start(&state, 1, "saved", false).await;
        record_s1_at(&state, 1, &older.socket, ended_starter());
        let newer = AgentTerminal::start(&state, 2, "other", launch == Launch::LaterExited).await;
        if matches!(launch, Launch::Later | Launch::LaterExited) {
            record_s1_at(&state, 2, &newer.socket, ended_starter());
        }
        let mut row = host_row("s1", &older.socket);
        make_resumable(&mut row);
        row.agent_instance = Some("saved".into());
        row.generation = 1;
        row.outcome = LastOutcome::Exited {
            exit_code: Some(0),
            annotation: None,
        };
        if launch == Launch::OwnWithoutRecord {
            // With no address or record the older host would normally
            // supply the terminal after an interrupted Restart.
            row.generation = 2;
            row.terminal_address.clear();
            row.outcome = LastOutcome::Launching;
        }
        let stored = store_row(&state, row).await;
        let sup = replacement_supervisor(&state).await;
        assert_other_agent(&sup, &stored, &newer.socket).await;
        let served = serve_until_answering(&sup).await;
        assert_other_agent(&sup, &stored, &newer.socket).await;
        let refused = sup
            .restart_session("s1", true, None, None)
            .await
            .unwrap_err();
        assert!(
            format!("{refused:#}").contains("terminal host is unavailable"),
            "{launch:?}: {refused:#}"
        );
        older.assert_running(true);
        newer.assert_running(true);

        let guarded = delete_s1(&sup, DeleteGuard::AgentEnded).await;
        let deleted = if launch == Launch::LaterExited {
            guarded
        } else {
            let message = refusal(guarded, "the other agent still runs");
            assert!(
                message.contains("is still running"),
                "{launch:?}: {message}"
            );
            older.assert_running(true);
            newer.assert_running(true);
            assert_other_agent(&sup, &stored, &newer.socket).await;
            delete_s1(&sup, DeleteGuard::Unconditional).await
        };
        assert!(
            matches!(deleted, ControlMsg::SessionDeleted { .. }),
            "{launch:?}: {deleted:?}"
        );
        older.assert_running(false);
        newer.assert_running(false);
        served.abort();
    }
}

/// After an undo the recorded address can name an earlier launch. The
/// address and session ID alone mustn't let a different agent supply
/// this session's terminal, even on the second reload.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn reload_rejects_another_agent_at_the_saved_terminal_address() {
    let state = StateDir::new();
    let other = AgentTerminal::start(&state, 1, "other", false).await;
    let mut row = host_row("s1", &other.socket);
    row.generation = 2;
    row.agent_instance = Some("saved".into());
    let stored = store_row(&state, row).await;
    let sup = replacement_supervisor(&state).await;
    let check = async || {
        let held = s1_terminal(&sup).await.unwrap();
        assert!(held.is_startup_placeholder());
        assert_eq!(held.socket(), other.socket.as_path());
        assert_eq!(
            sup.store.session("s1").await.unwrap().as_ref(),
            Some(&stored)
        );
        other.assert_running(true);
    };
    check().await;
    let serving = serve_until_answering(&sup).await;
    check().await;
    serving.abort();
}

/// An undo can put the held terminal two launches behind the row.
/// Restart may sweep the agent in between. Its child has no markers
/// so only pinning it at settlement gives the sweep a root.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn terminal_restart_sweeps_another_agent_from_before_the_rows_launch() {
    let state = StateDir::new();
    let current = AgentTerminal::start(&state, 1, "saved", false).await;
    let mut row = host_row("s1", &current.socket);
    row.generation = 3;
    row.agent_instance = Some("saved".into());
    make_resumable(&mut row);
    store_row(&state, row).await;
    let sup = Supervisor::new_with_seams(
        state.path(),
        long_lived_launcher(&state),
        SupervisorTimeouts::default(),
        scopeless_seams(),
    )
    .await
    .unwrap();
    assert_eq!(
        s1_terminal(&sup).await.unwrap().adopted_process(),
        Some(current.host)
    );

    // Make the record visible only now. Startup would otherwise
    // already have ended this superseded host.
    let other = AgentTerminal::start(&state, 2, "other", false).await;
    record_s1_at(&state, 2, &other.socket, ended_starter());
    sup.restart_session("s1", true, None, None).await.unwrap();
    assert_eq!(
        sup.store.session("s1").await.unwrap().unwrap().generation,
        4
    );
    assert!(other.child.unwrap().recheck().unwrap().is_none());
}

/// A record can become visible after reload. Use real terminals for
/// the viewer and tab close, and a counting stand-in for the leftover
/// whose first connection would already be too much.
#[cfg(target_os = "linux")]
mod wrong_terminal {
    use super::super::direct_agents::{running_first_stage, write_terminal_launch_record};
    use super::super::replace::{Surface::Terminal, agent, create, ready, request, supervisor};
    use super::*;
    use crate::service::core::host_restart::restart_records;
    use crate::service::core::host_tabs::{CloseSource, HostTab, HostTabs};
    use crate::service::core::relaunch::ReplaceFailure;

    /// The stand-in starter exits as soon as settlement waits for it.
    /// That lets a regression reach the socket, and makes a premature
    /// attempt to fence the starter observable even if no signal is sent.
    async fn with_starter(
        state: &StateDir,
        when_waiting: impl Fn() + Send + Sync + 'static,
    ) -> (Arc<Supervisor>, crate::hosts::HostProcess) {
        let (stage, starter) = running_first_stage();
        let slot = std::sync::Mutex::new(Some(stage));
        let mut seams = scopeless_seams();
        seams.faults.launch_starter_waiting = Some(Arc::new(move || {
            when_waiting();
            drop(slot.lock().unwrap().take());
        }));
        (supervisor(state, seams).await, starter)
    }

    /// Check the actual settlement input. A file that the parser skipped
    /// or the generation cutoff excluded couldn't displace this terminal.
    async fn checked_records(sup: &Supervisor, id: &str, replace: bool) -> Vec<PathBuf> {
        let cutoff = if replace {
            None
        } else {
            Some(
                sup.sessions.lock().await[id]
                    .held_terminal_generation()
                    .unwrap(),
            )
        };
        let files = sup.launch_files_of(id).await.unwrap();
        restart_records(files.records, cutoff)
            .await
            .into_iter()
            .map(|(_, path, record)| {
                record.unwrap();
                path
            })
            .collect()
    }

    /// Both sessions start with the same title. Give the owner a
    /// distinct one so quoting the wrong session fails the test.
    async fn neighbor(sup: &Arc<Supervisor>) -> String {
        let id = create(sup, Terminal).await;
        let permit = Arc::clone(&sup.admission).acquire_owned().await.unwrap();
        let (renamed, _) = sup
            .rename_session(&id, "neighbor".into(), None, permit)
            .await;
        assert_eq!(renamed.unwrap().info.title, "neighbor");
        id
    }

    /// Finish replay before Restart. A viewer still attaching might
    /// instead attach to a replacement after the operation.
    async fn viewer(sup: &Arc<Supervisor>, id: &str, terminal: TerminalSelector) -> GridPeer {
        let mut peer = GridPeer::connect(sup).await;
        peer.send(&ControlMsg::Attach {
            req_id: 1,
            session_id: id.into(),
            channel: 1,
            cols: 80,
            rows: 24,
            terminal,
            lease: "viewer".into(),
            if_unowned: false,
            stream: farhelm_proto::StreamKind::Grid,
        })
        .await;
        let reply = peer.attach_reply(1, 1).await;
        assert!(matches!(reply, ControlMsg::Attached { .. }), "{reply:?}");
        peer.until("viewer replay", |peer| peer.replayed.contains(&1))
            .await;
        peer
    }

    /// The size changes on the host's reply. This proves the attachment
    /// still works and gives the runtime a round trip before we count
    /// reconnects. A takeover could otherwise go unnoticed until later.
    async fn assert_still_attached(peer: &mut GridPeer, id: &str, host: &HostTerminal) {
        assert_ne!(host.size().cols, 95);
        peer.send(&ControlMsg::Resize {
            session_id: id.into(),
            channel: 1,
            cols: 95,
            rows: 24,
        })
        .await;
        peer.round_trip(2).await;
        assert!(peer.detached.is_empty(), "{:?}", peer.detached);
        wait_for(host, "resize through the original viewer", |h| {
            h.size().cols == 95
        })
        .await;
        assert_eq!(host.reconnects(), 0);
    }

    /// Finding the wrong terminal after settling a valid leftover would
    /// already have cost that start its first stage and connection. Neither
    /// may be touched. Closing the named tab must suffice to retry.
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn terminal_restart_checks_all_held_terminals_before_contact() {
        for tab in [true, false] {
            let state = StateDir::new();
            let (sup, starter) = with_starter(&state, || {}).await;
            let id = create(&sup, Terminal).await;
            let root = agent(&sup, &id).await;
            let (owner, selector, held) = if tab {
                let (tab_id, host) = shell(&sup, &id).await;
                (id.clone(), TerminalSelector::Tab { id: tab_id }, host)
            } else {
                let other = neighbor(&sup).await;
                let host = sup.agent_host_for_test(&other).await.unwrap();
                (other, TerminalSelector::default(), host)
            };
            let mut peer = viewer(&sup, &owner, selector.clone()).await;
            let child = held.live_root().unwrap().unwrap();
            let leftover =
                start_test_host_at(&socket_in_state(&state), agent_tag_at(&id, 1), false);
            let first = write_terminal_launch_record(&state, &id, 1, leftover.socket(), starter);
            let wrong =
                write_terminal_launch_record(&state, &id, 2, held.socket(), ended_starter());
            assert_eq!(
                checked_records(&sup, &id, false).await,
                [first.clone(), wrong.clone()]
            );
            let records = || [&first, &wrong].map(|path| std::fs::read(path).unwrap());
            let original = records();
            let before = sup.store.session(&id).await.unwrap().unwrap();
            assert_eq!(before.agent_instance, None);
            let sockets = sup.held_terminals().await.sockets;
            assert!(sockets.contains(held.socket().file_name().unwrap()));
            assert!(!sockets.contains(leftover.socket().file_name().unwrap()));
            assert_eq!(held.reconnects(), 0);
            assert_eq!(child.recheck(), Ok(Some(child)));
            assert_eq!(starter.is_running(), Ok(true));
            assert!(runs(leftover.child_pid()));
            assert_eq!(leftover.connections(), 0);

            let result = sup.restart_session(&id, true, None, None).await;
            assert_eq!(
                leftover.connections(),
                0,
                "Restart contacted the valid leftover"
            );
            let error = result.unwrap_err();
            assert_eq!(error_kind(&error), ErrorKind::Conflict);
            let message = format!("{error:#}");
            assert!(message.contains(wrong.to_str().unwrap()), "{message}");
            assert!(
                message.contains("Nothing was stopped or restarted"),
                "{message}"
            );
            assert_eq!(starter.is_running(), Ok(true));
            assert!(runs(leftover.child_pid()));
            assert_eq!(child.recheck(), Ok(Some(child)));
            assert_eq!(root.recheck(), Ok(Some(root)));
            assert_eq!(sup.store.session(&id).await.unwrap(), Some(before));
            assert_eq!(records(), original);
            assert_still_attached(&mut peer, &owner, &held).await;

            if let TerminalSelector::Tab { id: tab_id } = selector {
                assert!(
                    message.contains("Close that tab") && message.contains("Terminal 1"),
                    "{message}"
                );
                sup.close_tab(&id, &tab_id).await.unwrap();
                sup.restart_session(&id, true, None, None).await.unwrap();
                assert_eq!(leftover.connections(), 1);
                assert_eq!(starter.is_running(), Ok(false));
            } else {
                assert!(
                    message.contains("neighbor")
                        && message.contains("Restart or delete that session"),
                    "{message}"
                );
                assert!(
                    !message.to_lowercase().contains("delete this session"),
                    "{message}"
                );
            }
            leftover.close().await;
        }
    }

    /// The tab shim prints its greeting only after it has taken over
    /// the terminal. A host that merely started could still lose its shell.
    async fn shell(sup: &Arc<Supervisor>, id: &str) -> (String, HostTerminal) {
        let tab = sup.open_tab(id).await.unwrap();
        let host = sup.tab_host_for_test(id, &tab.id).await.unwrap();
        wait_for(&host, "tab shell", |h| h.screen_tail(1024).contains("tab-")).await;
        assert_eq!(host.reconnects(), 0);
        assert!(host.live_root().unwrap().is_some());
        (tab.id, host)
    }

    /// Every case here needs a conflict about this record. A refusal
    /// about the session's ability to resume proves nothing about it.
    async fn restart_conflict(sup: &Arc<Supervisor>, id: &str, path: &Path) -> String {
        assert_eq!(checked_records(sup, id, false).await, [path.to_owned()]);
        let error = sup.restart_session(id, true, None, None).await.unwrap_err();
        assert_eq!(error_kind(&error), ErrorKind::Conflict);
        let message = format!("{error:#}");
        assert!(message.contains(path.to_str().unwrap()), "{message}");
        assert!(
            message.contains("Nothing was stopped or restarted"),
            "{message}"
        );
        message
    }

    /// Between shell exit and the ticker's cleanup the host is still
    /// held, but there is no tab left for the user to close. A retry
    /// after the automatic close needs no other intervention.
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn terminal_restart_waits_for_a_hidden_tabs_cleanup() {
        let state = StateDir::new();
        let sup = supervisor(&state, scopeless_seams()).await;
        let id = create(&sup, Terminal).await;
        let (tab, host) = shell(&sup, &id).await;
        let entry = sup.sessions.lock().await[&id].clone();
        // EOF at the tab shim's empty read lets its shell exit normally.
        host.send_input(b"\x04").await.unwrap();
        wait_for_host_exit(&host, "the hidden tab").await;
        assert!(sup.session_tabs(&entry).is_empty());
        assert!(
            sup.held_terminals()
                .await
                .sockets
                .contains(host.socket().file_name().unwrap())
        );
        let wrong = write_terminal_launch_record(&state, &id, 1, host.socket(), ended_starter());
        let message = restart_conflict(&sup, &id, &wrong).await;
        assert!(
            message.contains("Wait a moment") && message.contains("clean"),
            "{message}"
        );
        assert!(
            !message.contains("Terminal 1") && !message.contains("Close"),
            "{message}"
        );
        assert_eq!(host.reconnects(), 0);
        let claim = sup.lifecycle_locks.claim(&id).await;
        sup.close_tab_claimed(claim, &id, &tab, CloseSource::Ticker)
            .await
            .unwrap();
        assert!(entry.session.host_tabs.lock().unwrap().is_empty());
        sup.restart_session(&id, true, None, None).await.unwrap();
    }

    /// An unreadable number recovered after a second tab opened can
    /// leave both claiming it. Closing the tab with the stored number
    /// would then close the wrong shell.
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn terminal_restart_names_a_duplicate_tab_as_shown() {
        let state = StateDir::new();
        let sup = supervisor(&state, scopeless_seams()).await;
        let id = create(&sup, Terminal).await;
        let (older, _) = shell(&sup, &id).await;
        let (later, host) = shell(&sup, &id).await;
        let entry = sup.sessions.lock().await[&id].clone();
        entry.session.host_tabs.lock().unwrap()[0].number = std::num::NonZeroU32::new(2);
        let listed = sup.session_tabs(&entry);
        assert_eq!(listed[0].id, older);
        assert_eq!(listed[1].id, later);
        assert_eq!([listed[0].number, listed[1].number], [Some(2), Some(2)]);
        assert_eq!(farhelm_proto::tab_numbers(&listed), [2, 3]);
        assert!(
            sup.held_terminals()
                .await
                .sockets
                .contains(host.socket().file_name().unwrap())
        );
        let wrong = write_terminal_launch_record(&state, &id, 1, host.socket(), ended_starter());
        let mut peer = viewer(&sup, &id, TerminalSelector::Tab { id: later }).await;
        let message = restart_conflict(&sup, &id, &wrong).await;
        assert!(
            message.contains("Terminal 3") && !message.contains("Terminal 2"),
            "{message}"
        );
        assert_still_attached(&mut peer, &id, &host).await;
    }

    /// With no runtime to identify the socket, only the tag can tell
    /// us the record is wrong. Leave both programs running, and suggest
    /// Delete only when the session actually owns the other program.
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn terminal_restart_refuses_an_unheld_terminal_with_the_wrong_tag() {
        let state = StateDir::new();
        let sup = supervisor(&state, scopeless_seams()).await;
        let id = create(&sup, Terminal).await;
        let root = agent(&sup, &id).await;
        let tab = crate::hosts::HostTag {
            session_id: id.clone(),
            created_ns: 1,
            role: crate::hosts::HostRole::Tab {
                tab_id: "t1".into(),
                scoped: false,
                number: None,
            },
        }
        .encode()
        .unwrap();
        for (tag, own) in [
            (tab, true),
            (agent_tag_at(&id, 2), true),
            (agent_tag_at("other", 1), false),
        ] {
            let host = start_test_host_at(&socket_in_state(&state), tag, false);
            let wrong =
                write_terminal_launch_record(&state, &id, 1, host.socket(), ended_starter());
            assert!(
                !sup.held_terminals()
                    .await
                    .sockets
                    .contains(host.socket().file_name().unwrap())
            );
            assert!(runs(host.child_pid()));
            assert_eq!(host.connections(), 0);
            // Hold the reply until we have observed that directory
            // recovery can't take the socket during the exchange.
            host.set_answering(false);
            let (message, ()) = tokio::join!(restart_conflict(&sup, &id, &wrong), async {
                poll_until("the recorded terminal to accept Restart", || {
                    host.connections() == 1
                })
                .await;
                assert!(sup.host_scan.try_write().is_err());
                assert!(sup.host_scan.try_read().is_ok());
                host.set_answering(true);
            });
            assert!(message.contains("Rebooting"), "{message}");
            assert_eq!(message.to_lowercase().contains("delete"), own, "{message}");
            assert_eq!(host.connections(), 1);
            // With an unavailable agent Replace uses Delete's host
            // discovery. Its narrower tag check must survive that route.
            let entry = sup.sessions.lock().await[&id].clone();
            let files = sup.launch_files_of(&id).await.unwrap();
            assert!(files.records.contains(&wrong));
            let Err(error) = sup.replacement_hosts(&entry, files, true).await else {
                panic!("replacement accepted the wrong terminal");
            };
            assert_eq!(error_kind(&error), ErrorKind::Conflict);
            assert!(format!("{error:#}").contains(wrong.to_str().unwrap()));
            assert_eq!(host.connections(), 2);
            assert!(!host.shutdown_seen() && runs(host.child_pid()));
            assert_eq!(root.recheck(), Ok(Some(root)));
            assert!(wrong.is_file());
            host.close().await;
        }
    }

    /// A superseded record can name a tab too. Restart has no reason
    /// to check that record, so it must neither block nor touch the tab.
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn terminal_restart_skips_an_older_record_naming_a_tab() {
        let state = StateDir::new();
        let sup = supervisor(&state, scopeless_seams()).await;
        let id = create(&sup, Terminal).await;
        sup.restart_session(&id, true, None, None).await.unwrap();
        ready(&sup, &id, Terminal).await;
        let (tab, host) = shell(&sup, &id).await;
        let mut peer = viewer(&sup, &id, TerminalSelector::Tab { id: tab }).await;
        let wrong = write_terminal_launch_record(&state, &id, 0, host.socket(), ended_starter());
        assert!(
            sup.held_terminals()
                .await
                .sockets
                .contains(host.socket().file_name().unwrap())
        );
        assert!(checked_records(&sup, &id, true).await.contains(&wrong));
        assert!(checked_records(&sup, &id, false).await.is_empty());
        sup.restart_session(&id, true, None, None).await.unwrap();
        assert_still_attached(&mut peer, &id, &host).await;
    }

    /// Replace checks records on both sides of the held launch. Even
    /// the current main terminal is off limits when a second record
    /// names it, and an older record can point at a neighbor's tab.
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn replace_checks_held_terminals_before_settling_a_valid_leftover() {
        for own in [true, false] {
            let state = StateDir::new();
            let (sup, starter) = with_starter(&state, || {}).await;
            let id = create(&sup, Terminal).await;
            // Listing sorts file names lexically. With 10 held, launch
            // 11 needs settlement but sorts before both 12 and 2.
            write_terminal_launch_record(&state, &id, 9, &socket_in_state(&state), ended_starter());
            sup.restart_session(&id, true, None, None).await.unwrap();
            ready(&sup, &id, Terminal).await;
            let before = sup.store.session(&id).await.unwrap().unwrap();
            assert_eq!(before.generation, 10);
            let root = agent(&sup, &id).await;
            let (owner, selector, held) = if own {
                (
                    id.clone(),
                    TerminalSelector::Agent,
                    sup.agent_host_for_test(&id).await.unwrap(),
                )
            } else {
                let other = neighbor(&sup).await;
                let (tab, host) = shell(&sup, &other).await;
                (other, TerminalSelector::Tab { id: tab }, host)
            };
            let mut peer = viewer(&sup, &owner, selector).await;
            let child = held.live_root().unwrap().unwrap();
            let leftover =
                start_test_host_at(&socket_in_state(&state), agent_tag_at(&id, 11), false);
            let first = write_terminal_launch_record(&state, &id, 11, leftover.socket(), starter);
            let wrong = write_terminal_launch_record(
                &state,
                &id,
                if own { 12 } else { 2 },
                held.socket(),
                ended_starter(),
            );
            let paths = checked_records(&sup, &id, true).await;
            assert!(
                paths.ends_with(&[first.clone(), wrong.clone()]),
                "{paths:?}"
            );
            let sockets = sup.held_terminals().await.sockets;
            assert!(sockets.contains(held.socket().file_name().unwrap()));
            assert!(!sockets.contains(leftover.socket().file_name().unwrap()));
            assert_eq!(held.reconnects(), 0);
            assert_eq!(starter.is_running(), Ok(true));
            assert!(runs(leftover.child_pid()));
            assert_eq!(leftover.connections(), 0);

            let error = sup
                .replace_agent(request(&sup, &id, Terminal).await)
                .await
                .unwrap_err();
            let ReplaceFailure::Refused(error) = error else {
                panic!("{error:?}")
            };
            assert_eq!(error_kind(&error), ErrorKind::Conflict);
            let message = format!("{error:#}");
            assert!(
                message.contains("No agent was replaced")
                    && message.contains(wrong.to_str().unwrap()),
                "{message}"
            );
            if own {
                assert!(
                    message.contains("Restart this session") && message.contains("rebooting"),
                    "{message}"
                );
            } else {
                assert!(
                    message.contains("neighbor")
                        && message.contains("Terminal 1")
                        && message.contains("Close that tab"),
                    "{message}"
                );
            }
            assert_eq!(starter.is_running(), Ok(true));
            assert_eq!(leftover.connections(), 0);
            assert!(runs(leftover.child_pid()));
            assert_eq!(root.recheck(), Ok(Some(root)));
            assert_eq!(child.recheck(), Ok(Some(child)));
            assert_eq!(sup.store.session(&id).await.unwrap(), Some(before));
            assert!(first.is_file() && wrong.is_file());
            assert_still_attached(&mut peer, &owner, &held).await;
            leftover.close().await;
        }
    }

    /// Lost-agent teardown skips records by socket alone. Catch a
    /// wrong launch both before and after failed re-adoption, even
    /// when the wrong record is the only one naming this terminal.
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn replace_checks_a_lost_terminals_launch_before_settlement() {
        check_lost_launch(false).await;
        check_lost_launch(true).await;
    }

    /// A failed retry leaves a process pin but no current tag. Use
    /// a separate process there since teardown can signal that pin.
    async fn check_lost_launch(retried: bool) {
        use crate::service::status::{TerminalEvidence, entry_evidence};
        let state = StateDir::new();
        let (sup, starter) = with_starter(&state, || panic!("Replace began settlement")).await;
        let id = create(&sup, Terminal).await;
        let original = sup.sessions.lock().await[&id].clone();
        assert_eq!(original.generation, 0);
        let stand_in;
        let host = if retried {
            let main = original.terminal.as_ref().unwrap();
            let pin = main.adopted_process().unwrap();
            assert_ne!(pin.pid, std::process::id());
            main.abort();
            let busy = crate::hosts::Unavailability::Busy;
            let retry = main
                .unavailable_again(busy, None)
                .unavailable_again(crate::hosts::Unavailability::Busy, None);
            assert!(retry.is_placeholder() && !retry.is_startup_placeholder());
            assert_eq!(retry.adopted_process(), Some(pin));
            assert_eq!(pin.is_running(), Ok(true));
            retry
        } else {
            let socket = socket_in_state(&state);
            let (host, peer) = adopt_test_host_at(&socket, agent_tag_at(&id, 0), None).await;
            stand_in = peer;
            stand_in.become_unreadable();
            wait_for(&host, "adopted main terminal to become unreadable", |h| {
                matches!(h.liveness(), Liveness::Unavailable { .. })
            })
            .await;
            host
        };
        let socket = host.socket().to_owned();
        assert!(host.adopted_process().is_some());
        let lost = Arc::new(with_terminal(&original, Some(host)));
        assert_eq!(lost.held_terminal_generation(), (!retried).then_some(0));
        assert!(matches!(
            entry_evidence(&lost),
            TerminalEvidence::Unattributed
        ));
        sup.sessions.lock().await.insert(id.clone(), lost);
        // Create can leave a boot-tagged record for the real terminal.
        // Writing the untagged fixture alongside it would make two
        // terminals claim launch zero before we even reach launch two.
        for path in checked_records(&sup, &id, true).await {
            std::fs::remove_file(path).unwrap();
        }
        if !retried {
            write_terminal_launch_record(&state, &id, 0, &socket, ended_starter());
        }
        let leftover = start_test_host_at(&socket_in_state(&state), agent_tag_at(&id, 1), false);
        let first = write_terminal_launch_record(&state, &id, 1, leftover.socket(), starter);
        let wrong = write_terminal_launch_record(&state, &id, 2, &socket, ended_starter());
        let paths = checked_records(&sup, &id, true).await;
        assert_eq!(paths.len(), if retried { 2 } else { 3 });
        assert!(paths.ends_with(&[first, wrong.clone()]));
        assert!(
            sup.held_terminals()
                .await
                .sockets
                .contains(socket.file_name().unwrap())
        );
        assert_eq!(starter.is_running(), Ok(true));
        assert_eq!(leftover.connections(), 0);
        let ReplaceFailure::Refused(error) = sup
            .replace_agent(request(&sup, &id, Terminal).await)
            .await
            .unwrap_err()
        else {
            panic!("Replace got past admission");
        };
        assert_eq!(error_kind(&error), ErrorKind::Conflict, "{error:#}");
        let message = format!("{error:#}");
        assert!(
            message.contains(wrong.to_str().unwrap())
                && message.contains("Restart this session")
                && message.contains("rebooting"),
            "{message}"
        );
        assert_eq!(starter.is_running(), Ok(true));
        assert_eq!(leftover.connections(), 0);
        assert!(runs(leftover.child_pid()));
        leftover.close().await;
    }

    /// The duplicate check at the held generation runs before either
    /// stop path. A tab is a known holder, and closing it still leaves
    /// a conflicting launch number. Explain both steps.
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn replace_names_a_tab_recorded_at_the_held_launch() {
        let state = StateDir::new();
        let sup = supervisor(&state, scopeless_seams()).await;
        let id = create(&sup, Terminal).await;
        let (tab, host) = shell(&sup, &id).await;
        let mut peer = viewer(&sup, &id, TerminalSelector::Tab { id: tab }).await;
        let generation = sup.sessions.lock().await[&id]
            .held_terminal_generation()
            .unwrap();
        let path =
            write_terminal_launch_record(&state, &id, generation, host.socket(), ended_starter());
        assert!(checked_records(&sup, &id, true).await.contains(&path));
        assert!(
            sup.held_terminals()
                .await
                .sockets
                .contains(host.socket().file_name().unwrap())
        );
        let ReplaceFailure::Refused(error) = sup
            .replace_agent(request(&sup, &id, Terminal).await)
            .await
            .unwrap_err()
        else {
            panic!("Replace got past admission");
        };
        assert_eq!(error_kind(&error), ErrorKind::Conflict);
        let message = format!("{error:#}");
        assert!(
            message.contains(path.to_str().unwrap())
                && message.contains("Terminal 1")
                && message.contains("Close that tab")
                && message.contains("restart this session"),
            "{message}"
        );
        assert_still_attached(&mut peer, &id, &host).await;
    }

    /// Recovery can publish a neighbor's tab while Restart waits for
    /// a starter. Publish it at that boundary so checking only the
    /// initial set of held sockets would displace the tab's connection.
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn terminal_restart_rechecks_a_tab_published_during_settlement() {
        let state = StateDir::new();
        let pending: Arc<std::sync::OnceLock<(HostTabs, HostTab)>> = Arc::default();
        let publish = Arc::clone(&pending);
        let (sup, starter) = with_starter(&state, move || {
            let (tabs, tab) = publish.get().unwrap();
            tabs.lock().unwrap().push(tab.clone());
        })
        .await;
        let id = create(&sup, Terminal).await;
        let other = create(&sup, Terminal).await;
        let (tab_id, host) = shell(&sup, &other).await;
        let mut peer = viewer(&sup, &other, TerminalSelector::Tab { id: tab_id.clone() }).await;
        // Only publication is delayed. Keep the runtime driving the
        // host so a takeover is observable even during this window.
        let tabs = sup.sessions.lock().await[&other].session.host_tabs.clone();
        let tab = tabs.lock().unwrap().pop().unwrap();
        assert_eq!(tab.tab_id, tab_id);
        pending.set((tabs, tab)).unwrap();
        let wrong = write_terminal_launch_record(&state, &id, 1, host.socket(), starter);
        assert_eq!(
            checked_records(&sup, &id, false).await,
            std::slice::from_ref(&wrong)
        );
        let name = host.socket().file_name().unwrap();
        assert!(!sup.held_terminals().await.sockets.contains(name));
        assert_eq!(starter.is_running(), Ok(true));
        let error = sup
            .restart_session(&id, true, None, None)
            .await
            .unwrap_err();
        assert_eq!(error_kind(&error), ErrorKind::Conflict);
        let message = format!("{error:#}");
        assert!(
            message.contains(wrong.to_str().unwrap()) && message.contains("Terminal 1"),
            "{message}"
        );
        assert_eq!(starter.is_running(), Ok(false));
        assert!(sup.held_terminals().await.sockets.contains(name));
        assert_still_attached(&mut peer, &other, &host).await;
    }
}

/// Simulate a launch record becoming visible after startup. Restart must
/// check identity again while settling it, before it stops the agent in
/// the held terminal. Another agent at the row's own generation is
/// protected too. A child exit changes the explanation only.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn terminal_restart_refuses_another_agent_found_during_settlement() {
    for (generation, exited) in [(1, false), (1, true), (2, false)] {
        let state = StateDir::new();
        let current = AgentTerminal::start(&state, 1, "saved", false).await;
        let mut row = host_row("s1", &current.socket);
        row.generation = generation;
        row.agent_instance = Some("saved".into());
        make_resumable(&mut row);
        store_row(&state, row).await;
        let sup = replacement_supervisor(&state).await;
        let held = s1_terminal(&sup).await.unwrap();
        assert_eq!(held.adopted_process(), Some(current.host));
        let other = AgentTerminal::start(&state, 2, "other", exited).await;
        record_s1_at(&state, 2, &other.socket, ended_starter());
        let before = sup.store.session("s1").await.unwrap().unwrap();
        let refusal = sup
            .restart_session("s1", true, None, None)
            .await
            .unwrap_err();
        let message = format!("{refusal:#}");
        assert!(
            message.contains("Another agent started")
                && message.contains("Replace")
                && message.to_lowercase().contains("delete"),
            "{message}"
        );
        assert_eq!(
            message.contains("may still be running"),
            !exited,
            "{message}"
        );
        assert_eq!(sup.store.session("s1").await.unwrap(), Some(before));
        assert_eq!(s1_terminal(&sup).await, Some(held));
        current.assert_running(true);
        other.assert_running(true);
    }
}

/// A matching launch below another agent's must never win a search.
/// Conversely, a still newer matching launch moves the row and supersedes
/// the other agent's host, just as it would an old host of its own.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn the_newest_surviving_terminal_decides_whose_agent_runs() {
    for (first, second) in [("saved", "other"), ("other", "saved")] {
        let state = StateDir::new();
        let mut row = host_row("s1", &socket_in_state(&state));
        row.generation = 1;
        row.agent_instance = Some("saved".into());
        make_resumable(&mut row);
        let stored = store_row(&state, row).await;
        let older = AgentTerminal::start(&state, 2, first, true).await;
        let newer = AgentTerminal::start(&state, 3, second, false).await;
        record_s1_at(&state, 2, &older.socket, ended_starter());
        record_s1_at(&state, 3, &newer.socket, ended_starter());
        let sup = replacement_supervisor(&state).await;
        if second == "saved" {
            let moved = sup.store.session("s1").await.unwrap().unwrap();
            assert_eq!(moved.generation, 3);
            assert_eq!(moved.agent_instance, stored.agent_instance);
            let held = s1_terminal(&sup).await.unwrap();
            assert_eq!(held.adopted_process(), Some(newer.host));
            assert!(!held.is_placeholder());
            assert_eq!(held.recorded_address(), moved.terminal_address);
            older.assert_running(false);
        } else {
            assert_other_agent(&sup, &stored, &newer.socket).await;
            older.assert_running(true);
        }
        newer.assert_running(true);
    }
}

/// Before a new launch has a record, only a gone host can be passed
/// over. Taking the older terminal while another agent's still answers
/// could make startup end the latter as superseded. The scan can
/// find that host even when the newer record was lost.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn earlier_terminal_recovery_stops_at_another_agents_host() {
    // In the lost-record case the child itself still runs. With
    // a record, test that its host alone suffices even after exit.
    for (recorded, gone) in [(true, false), (true, true), (false, false)] {
        let state = StateDir::new();
        let mut row = host_row("s1", &socket_in_state(&state));
        row.generation = 3;
        row.agent_instance = Some("saved".into());
        row.terminal_address.clear();
        row.outcome = LastOutcome::Launching;
        store_row(&state, row).await;
        let older = AgentTerminal::start(&state, 1, "saved", false).await;
        let other = AgentTerminal::start(&state, 2, "other", recorded).await;
        record_s1_at(&state, 1, &older.socket, ended_starter());
        if recorded {
            record_s1_at(&state, 2, &other.socket, ended_starter());
        } else {
            assert!(
                !LaunchArtifacts::for_launch(state.path(), "s1", 2)
                    .host()
                    .exists()
            );
        }
        if gone {
            let terminal = adopt_exited_launch_host(&other.socket, "the other agent").await;
            assert!(terminal.shutdown().await.unwrap().ended);
            // The scan recognizes a dead socket. A missing name alone
            // doesn't establish that a starter can't bind it yet.
            drop(std::os::unix::net::UnixListener::bind(&other.socket).unwrap());
        }
        other.assert_running(!gone);
        let sup = replacement_supervisor(&state).await;
        let after = sup.store.session("s1").await.unwrap().unwrap();
        if gone {
            let held = s1_terminal(&sup).await.unwrap();
            assert_eq!(held.adopted_process(), Some(older.host));
            assert!(!held.is_placeholder());
            assert_eq!(held.recorded_address(), after.terminal_address);
        } else {
            assert!(s1_terminal(&sup).await.is_none());
            assert!(after.terminal_address.is_empty());
        }
        other.assert_running(!gone);
        older.assert_running(true);
    }
}

/// An unreadable launch folder makes a live current terminal usable only
/// if it belongs to this agent and the scan found no newer launch.
/// Repairing the folder identifies the other host for Delete.
/// It still cannot supply this agent's terminal.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn unlisted_launches_do_not_hide_a_newer_terminal_agent() {
    for generation in [1, 2] {
        let state = StateDir::new();
        let sup = replacement_supervisor(&state).await;
        let own = AgentTerminal::start(&state, 1, "saved", false).await;
        let other = AgentTerminal::start(&state, 2, "other", false).await;
        let mut row = host_row("s1", &own.socket);
        row.generation = generation;
        row.agent_instance = Some("saved".into());
        make_resumable(&mut row);
        sup.store.insert_session(row, None).await.unwrap();
        let stored = sup.store.session("s1").await.unwrap().unwrap();
        record_s1_at(&state, 1, &own.socket, ended_starter());
        record_s1_at(&state, 2, &other.socket, ended_starter());
        let repair = hide_launch_folder(&state, &sup).await;
        let entry = sup.sessions.lock().await["s1"].clone();
        let info = crate::service::status::entry_info(&entry);
        assert_eq!(info.status, SessionStatus::Unknown);
        assert!(info.unknown_authoritative);
        assert!(entry.terminal.as_ref().unwrap().is_placeholder());
        assert_eq!(
            sup.store.session("s1").await.unwrap().as_ref(),
            Some(&stored)
        );
        repair();
        assert!(sup.recover_launch_directory().await);
        assert_other_agent(&sup, &stored, &other.socket).await;
        own.assert_running(true);
        other.assert_running(true);
    }
}

/// A retry of a temporary failure gets one socket to check. Matching
/// the session and generation, even an earlier one at that address
/// after an undo, doesn't make it this agent's terminal.
/// A host claiming this very launch for a different agent invalidates
/// even a saved exit. Connected helms need to discard it immediately.
#[farhelm_testtrace::test]
async fn readoption_never_takes_another_agents_terminal() {
    for (generation, exited) in [(1, false), (2, false), (2, true)] {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let socket = socket_in_state(&state);
        let placeholder =
            HostTerminal::unavailable(&socket, crate::hosts::Unavailability::Busy, None);
        let mut row = host_row("s1", &socket);
        row.generation = 2;
        row.agent_instance = Some("saved".into());
        if exited {
            row.outcome = LastOutcome::Exited {
                exit_code: Some(3),
                annotation: None,
            };
        }
        sup.store.insert_session(row, None).await.unwrap();
        let stored = sup.store.session("s1").await.unwrap().unwrap();
        let mut entry = entry_with(Some(placeholder.clone()), stored.outcome.clone());
        entry.generation = stored.generation;
        entry.agent_instance = stored.agent_instance.clone();
        let before = crate::service::status::entry_info(&entry);
        assert!(!before.unknown_authoritative);
        assert_eq!(
            matches!(before.status, SessionStatus::Exited { .. }),
            exited
        );
        // Keep the background retry out until the host and the hint
        // receiver are ready for this attempt.
        let claim = sup.lifecycle_locks.claim("s1").await;
        sup.sessions
            .lock()
            .await
            .insert("s1".into(), Arc::new(entry));
        let mut hints = crate::service::hints::test_support::HintProbe::attach(&sup).await;
        let peer = start_test_host_at(&socket, agent_tag_at("s1", generation), false);
        assert!(runs(peer.child_pid()));
        drop(claim);
        assert!(!sup.readopt_one("s1", 2, &placeholder).await);
        assert!(peer.connections() > 0);
        let refused = s1_terminal(&sup).await.unwrap();
        assert!(refused.is_placeholder() && !refused.liveness().may_readopt());
        assert_eq!(refused.socket(), socket);
        if generation == 2 {
            let after = sup.sessions.lock().await["s1"].clone();
            let shown = crate::service::status::entry_info(&after);
            assert_eq!(shown.status, SessionStatus::Unknown);
            assert!(shown.unknown_authoritative);
            hints
                .expect_hint("a different agent claimed the current launch")
                .await;
        }
        assert_eq!(sup.store.session("s1").await.unwrap(), Some(stored));
        assert!(runs(peer.child_pid()) && !peer.shutdown_seen());
        peer.close().await;
    }
}

/// A Delete based on a saved exit can reach a busy terminal before
/// re-adoption does, or arrive after the retry disproved that exit.
/// The record makes a matching host an ordinary leftover. Another agent
/// claiming the same launch needs consent while running and rules out
/// creating a replacement even after exit. A refused Delete must
/// withdraw that exit for the next click, even when a different record
/// caused the refusal. Replacement preflight alone must leave the
/// original session untouched and report the same bad record first.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn readoption_and_delete_check_the_recorded_placeholders_agent() {
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum First {
        Delete,
        Preflight,
        Retry,
        ForeignRecord,
        ForeignRecordWithoutMainRecord,
    }
    for (agent, exited, first) in [
        ("saved", false, First::Delete),
        ("other", false, First::Delete),
        ("other", false, First::Preflight),
        ("other", false, First::Retry),
        ("other", true, First::Preflight),
        ("other", true, First::Retry),
        ("other", true, First::ForeignRecord),
        ("other", false, First::ForeignRecordWithoutMainRecord),
    ] {
        // Leave the ticker off. The request and the retry each need
        // a turn as the first reader of the host's tag.
        let state = StateDir::new();
        let sup = replacement_supervisor(&state).await;
        let peer = AgentTerminal::start(&state, 2, agent, exited).await;
        if first != First::ForeignRecordWithoutMainRecord {
            record_s1_at(&state, 2, &peer.socket, ended_starter());
        }
        // A readable sibling record forces settlement to fail after
        // the replies are in. A malformed file would only mark damage.
        let sibling = matches!(
            first,
            First::ForeignRecord | First::ForeignRecordWithoutMainRecord
        )
        .then(|| {
            let socket = socket_in_state(&state);
            let host = start_test_host_at(&socket, agent_tag("s2"), false);
            record_s1_at(&state, 1, &socket, ended_starter());
            assert!(runs(host.child_pid()));
            host
        });
        let mut row = host_row("s1", &peer.socket);
        row.generation = 2;
        row.agent_instance = Some("saved".into());
        row.outcome = LastOutcome::Exited {
            exit_code: Some(3),
            annotation: None,
        };
        sup.store.insert_session(row, None).await.unwrap();
        let stored = sup.store.session("s1").await.unwrap().unwrap();
        let placeholder =
            HostTerminal::unavailable(&peer.socket, crate::hosts::Unavailability::Busy, None);
        assert!(placeholder.is_startup_placeholder());
        let mut entry = entry_with(Some(placeholder.clone()), stored.outcome.clone());
        entry.generation = stored.generation;
        entry.agent_instance = stored.agent_instance.clone();
        let entry = Arc::new(entry);
        sup.sessions.lock().await.insert("s1".into(), entry.clone());
        assert_eq!(
            crate::service::status::entry_info(&entry).status,
            SessionStatus::Exited { exit_code: Some(3) }
        );
        let mut hints = crate::service::hints::test_support::HintProbe::attach(&sup).await;
        if first == First::Retry {
            assert!(!sup.readopt_one("s1", 2, &placeholder).await);
            let current = sup.sessions.lock().await["s1"].clone();
            assert_eq!(*current.run.outcome.lock().unwrap(), LastOutcome::Launching);
            assert_eq!(*entry.run.outcome.lock().unwrap(), stored.outcome);
        }

        peer.assert_running(true);
        let foreign = "belongs to another terminal";
        if first != First::Delete {
            replacement_refused(
                &sup,
                "s1",
                DeleteGuard::Unconditional,
                ErrorKind::Conflict,
                if sibling.is_some() {
                    foreign
                } else {
                    "never confirmed"
                },
            )
            .await;
            peer.assert_running(true);
            if first != First::Retry {
                hints
                    .expect_no_hint(
                        farhelm_proto::SESSIONS_CHANGED_MIN_GAP * 3,
                        "replacement preflight cannot change the original session",
                    )
                    .await;
            }
        }
        let guarded = delete_s1(&sup, DeleteGuard::NothingAlive).await;
        let deleted = if sibling.is_some() || (agent != "saved" && !exited) {
            let message = refusal(guarded, "the session is unsafe to delete");
            if let Some(host) = sibling {
                assert!(message.contains(foreign), "{message}");
                assert!(runs(host.child_pid()) && !host.shutdown_seen());
                // Repair only the sibling record before the next Delete.
                let record = crate::launch::LaunchArtifacts::for_launch(state.path(), "s1", 1);
                std::fs::remove_file(record.host()).unwrap();
                host.close().await;
            } else {
                assert!(message.contains("is still running"), "{message}");
            }
            hints.expect_hint("the saved exit no longer applies").await;
            let current = sup.sessions.lock().await["s1"].clone();
            let shown = crate::service::status::entry_info(&current);
            assert_eq!(shown.status, SessionStatus::Unknown);
            assert!(shown.unknown_authoritative);
            assert_eq!(*current.run.outcome.lock().unwrap(), LastOutcome::Launching);
            assert_eq!(*entry.run.outcome.lock().unwrap(), stored.outcome);
            let terminal = current.terminal.as_ref().unwrap();
            assert_eq!(terminal.socket(), peer.socket);
            assert!(terminal.is_startup_placeholder() && !terminal.liveness().may_readopt());
            peer.assert_running(true);
            assert_eq!(sup.store.session("s1").await.unwrap(), Some(stored));
            delete_s1(&sup, DeleteGuard::Unconditional).await
        } else {
            guarded
        };
        assert!(
            matches!(deleted, ControlMsg::SessionDeleted { .. }),
            "{agent} exited={exited} first={first:?}: {deleted:?}"
        );
        peer.assert_running(false);
    }
}

/// A terminal session restarted after its database's backup was taken, whose
/// newer host cannot be read, lists as unknown whatever the backup says of it,
/// and nothing acts on it as if its agent had ended.
///
/// Why: the backup's record describes an earlier launch. An exit, a failure or
/// a reboot in it says nothing about the agent that may be running now, and
/// showing one would let Delete, Replace and Restart end that agent without
/// asking (R-9BG71, R-6EKEX). Taking the older host that still runs would be
/// as wrong: the next start that could read the newer one would end it as
/// replaced, with whatever the user did in it since. The supervisor loads its
/// sessions twice on the way to serving, and the second load finds the row as
/// the backup has it again, so it is what is checked here.
///
/// Spec: `s1` at launch 0 in each state of [`backup_rows`], with a readable
/// stand-in host of launch 0 at its address, and launch 1's record naming a
/// host whose tag no build reads. The supervisor serves; `s1`'s terminal is
/// launch 1's socket, unavailable, and [`assert_shows_unread_launch`] holds.
#[farhelm_testtrace::test]
async fn an_unreadable_later_terminal_launch_is_unknown_whatever_the_backup_says() {
    let mut confirmed = host_row("s1", Path::new("/unused/filled-in-below"));
    make_resumable(&mut confirmed);
    for (what, mut row) in backup_rows(&confirmed) {
        let state = StateDir::new();
        let (older, older_name) = discoverable_host(&state, "s1", TestHostSpec::default());
        if !row.terminal_address.is_empty() {
            row.terminal_address = older_name;
        }
        let (later, _) = discoverable_host(
            &state,
            "s1",
            TestHostSpec {
                tag: b"not a tag any build reads".to_vec(),
                ..TestHostSpec::default()
            },
        );
        record_s1_at(&state, 1, later.socket(), ended_starter());
        let stored = store_row(&state, row).await;

        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let served = serve_until_answering(&sup).await;
        let entry = sup.sessions.lock().await["s1"].clone();
        let terminal = entry.terminal.as_ref().expect("a handle on the later host");
        assert_eq!(terminal.socket().file_name(), later.socket().file_name());
        assert!(
            matches!(terminal.liveness(), Liveness::Unavailable { .. }),
            "{what}: {:?}",
            terminal.liveness()
        );
        assert_shows_unread_launch(&sup, &stored, what, "terminal host is unavailable").await;
        served.abort();
        end_discoverable(older);
        end_discoverable(later);
    }
}

/// What `s1` is after a reload over `row`, an older database's record of it:
/// its entry, and the row as the reload left it. Check the stored skip
/// first so a missing write can't pass for a successful clear on adoption.
async fn reload_s1(
    state: &StateDir,
    sup: &Supervisor,
    row: StoredSession,
) -> (Arc<SessionEntry>, StoredSession) {
    let skip = row.tracking_skip;
    sup.store.insert_session(row, None).await.expect("the row");
    let stored = sup.store.session("s1").await.unwrap().unwrap();
    assert_eq!(stored.tracking_skip, skip);
    let seams = SupervisorSeams::default();
    let (mut sessions, _) = Supervisor::reload_sessions(state.path(), &sup.store, &seams, true)
        .await
        .expect("reload");
    let entry = sessions.remove("s1").expect("the session");
    let row = sup.store.session("s1").await.unwrap().unwrap();
    (entry, row)
}

/// Of the launches later than the row's, the newest one that is not gone
/// decides what a terminal session is.
///
/// Why: a database can be several Restarts behind. A host that is gone leaves
/// nothing to adopt or to wait for, so it must not hide an older one that
/// still runs; but one that may run and cannot be read must stop the search,
/// or an older host would be adopted in its place and the newer one ended as
/// replaced at a later start (R-6EKEX, R-SC37A). A first stage that still runs
/// can start its host yet, and a listing that failed may have missed any
/// record, so both count as such a host. So does a host whose tag reads but
/// which cannot be adopted: moving the row to it would leave a session that no
/// later start treats as unread again, showing whatever the app last knew.
///
/// Spec: `s1` recorded as exited at launch 0, its own host gone, and beside it
/// launch 1's stand-in host, tagged for launch 1 and named by its record.
/// With launch 2's record naming a socket nothing serves, the reload moves the
/// row to launch 1, running at that host's address and recorded as scoped
/// where launches are, the session's terminal is that host, and its status
/// waits for the first sample, as after any start. The row stays exactly as it
/// was, and `s1` lists as an authoritative unknown, when launch 2's host cannot
/// be read, when it is tagged for launch 2 but its running child has no process
/// (`s1`'s terminal is then a placeholder at that host), when launch 2's first
/// stage still runs, and when the launch directory cannot be listed. With no
/// launch 1 host either, `s1` is judged from its row, and lists as exited.
/// Only this last case can explain missing capture with launch 0's host
/// policy. Keep that evidence on disk until a newer launch takes its place.
#[farhelm_testtrace::test]
async fn the_newest_later_terminal_launch_that_is_not_gone_decides() {
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Newest {
        Gone,
        Unreadable,
        Unusable,
        Starting,
        NotListed,
        AllGone,
    }
    let (_starting, live_starter) = super::direct_agents::running_first_stage();
    for newest in [
        Newest::Gone,
        Newest::Unreadable,
        Newest::Unusable,
        Newest::Starting,
        Newest::NotListed,
        Newest::AllGone,
    ] {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let (first, first_name) = discoverable_host(
            &state,
            "s1",
            TestHostSpec {
                tag: agent_tag_at("s1", 1),
                ..TestHostSpec::default()
            },
        );
        let (unreadable, _) = discoverable_host(
            &state,
            "s1",
            TestHostSpec {
                tag: b"not a tag any build reads".to_vec(),
                ..TestHostSpec::default()
            },
        );
        record_s1_at(&state, 1, first.socket(), ended_starter());
        // Its tag reads and names launch 2, but the child it says is running
        // is gone, so an adoption finds no process to root the terminal by.
        let unusable = (newest == Newest::Unusable).then(|| {
            let (host, _) = discoverable_host(
                &state,
                "s1",
                TestHostSpec {
                    tag: agent_tag_at("s1", 2),
                    ..TestHostSpec::default()
                },
            );
            host.kill_child();
            host
        });
        let nothing_there = socket_in_state(&state);
        let (first, second, starter) = match newest {
            Newest::Gone | Newest::NotListed => (Some(first), nothing_there, ended_starter()),
            Newest::Starting => (Some(first), nothing_there, live_starter),
            Newest::Unreadable => (
                Some(first),
                unreadable.socket().to_path_buf(),
                ended_starter(),
            ),
            Newest::Unusable => {
                let host = unusable.as_ref().expect("launch 2's host");
                (Some(first), host.socket().to_path_buf(), ended_starter())
            }
            Newest::AllGone => {
                end_discoverable(first);
                (None, nothing_there, ended_starter())
            }
        };
        record_s1_at(&state, 2, &second, starter);
        if newest == Newest::NotListed {
            let launches = state.path().join("launch");
            std::fs::remove_dir_all(&launches).expect("take the launch directory away");
            std::fs::write(&launches, b"").expect("put a file there");
        }

        let mut before = host_row("s1", &socket_in_state(&state));
        before.launch = named_test_launch();
        before.tracking_skip = Some(TrackingSkip::HostPolicy);
        before.outcome = LastOutcome::Exited {
            exit_code: Some(0),
            annotation: None,
        };
        let (entry, row) = reload_s1(&state, &sup, before.clone()).await;
        let shown = crate::service::status::entry_info(&entry);
        assert_eq!(shown.restart_offer, RestartOffer::NotCaptured, "{newest:?}");
        match newest {
            Newest::Gone => {
                assert_eq!(shown.tracking_skip, None);
                assert_eq!(row.tracking_skip, None);
                assert_eq!(
                    (row.generation, &row.outcome, row.terminal_address.as_str()),
                    (1, &LastOutcome::Running, first_name.as_str())
                );
                assert_eq!(
                    row.launch_scoped,
                    !SupervisorSeams::default().scopes.is_disabled()
                );
                assert_eq!(entry.generation, 1);
                let first = first.as_ref().expect("launch 1's host");
                let terminal = entry.terminal.as_ref().expect("launch 1's terminal");
                assert_eq!(terminal.socket().file_name(), first.socket().file_name());
                // Provisional, as for any terminal a start takes over: the
                // first look at its screen settles it.
                assert!(shown.has_provisional_unknown_status(), "{shown:?}");
            }
            Newest::Unreadable | Newest::Unusable | Newest::Starting | Newest::NotListed => {
                assert_eq!(shown.tracking_skip, None, "{newest:?}");
                assert_eq!(row.tracking_skip, before.tracking_skip, "{newest:?}");
                assert_eq!(shown.status, SessionStatus::Unknown, "{newest:?}");
                assert!(shown.unknown_authoritative, "{newest:?}");
                assert_eq!((row.generation, &row.outcome), (0, &before.outcome));
                assert_eq!(row.terminal_address, before.terminal_address);
                if let Some(host) = &unusable {
                    let terminal = entry.terminal.as_ref().expect("a placeholder");
                    assert_eq!(terminal.socket().file_name(), host.socket().file_name());
                }
            }
            Newest::AllGone => {
                assert_eq!(shown.tracking_skip, before.tracking_skip);
                assert_eq!(row.tracking_skip, before.tracking_skip);
                assert!(
                    matches!(shown.status, SessionStatus::Exited { .. }),
                    "{:?}",
                    shown.status
                );
                assert!(entry.terminal.is_none());
                assert_eq!((row.generation, &row.outcome), (0, &before.outcome));
            }
        }
        drop(entry);
        if let Some(first) = first {
            end_discoverable(first);
        }
        end_discoverable(unreadable);
        if let Some(host) = unusable {
            end_discoverable(host);
        }
    }
}

/// A later terminal launch that runs but cannot be recorded is shown as one
/// that cannot be read, and the next start moves the row to it.
///
/// Why: publishing the host over a row that still describes the backup's
/// launch would have every later write aimed at the wrong launch, and showing
/// the backup's record would call a running agent ended (R-6EKEX). Leaving the
/// session unknown loses nothing, since the next start looks again.
///
/// Spec: `s1` recorded as exited at launch 0, launch 1's stand-in host running
/// with its record, and a database that refuses to change a row's launch
/// generation. The supervisor serves and [`assert_shows_unread_launch`] holds.
/// With the refusal lifted, a reload moves the row to launch 1, running, on
/// that host.
#[farhelm_testtrace::test]
async fn a_later_terminal_launch_that_cannot_be_recorded_is_found_at_the_next_start() {
    let state = StateDir::new();
    let (later, later_name) = discoverable_host(
        &state,
        "s1",
        TestHostSpec {
            tag: agent_tag_at("s1", 1),
            ..TestHostSpec::default()
        },
    );
    record_s1_at(&state, 1, later.socket(), ended_starter());
    let mut row = host_row("s1", &socket_in_state(&state));
    row.outcome = LastOutcome::Exited {
        exit_code: Some(0),
        annotation: None,
    };
    make_resumable(&mut row);
    let stored = store_row(&state, row).await;
    let db = || rusqlite::Connection::open(state.path().join("supervisor.db")).unwrap();
    db().execute_batch(
        "CREATE TRIGGER refuse_generation BEFORE UPDATE OF generation ON sessions \
         BEGIN SELECT RAISE(ABORT, 'refused generation'); END;",
    )
    .unwrap();

    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let served = serve_until_answering(&sup).await;
    assert_shows_unread_launch(
        &sup,
        &stored,
        "a refused write",
        "terminal host is unavailable",
    )
    .await;
    // A refusal during teardown would be too late. The newer agent
    // must survive the stale Delete so the next reload can adopt it.
    assert!(runs(later.child_pid()) && !later.shutdown_seen());
    served.abort();

    db().execute_batch("DROP TRIGGER refuse_generation")
        .unwrap();
    let seams = SupervisorSeams::default();
    let (mut sessions, _) = Supervisor::reload_sessions(state.path(), &sup.store, &seams, true)
        .await
        .expect("reload");
    let entry = sessions.remove("s1").expect("the session");
    let row = sup.store.session("s1").await.unwrap().unwrap();
    assert_eq!(
        (row.generation, &row.outcome, row.terminal_address.as_str()),
        (1, &LastOutcome::Running, later_name.as_str())
    );
    assert_eq!(
        entry
            .terminal
            .as_ref()
            .expect("the later host")
            .socket()
            .file_name(),
        later.socket().file_name()
    );
    drop(entry);
    end_discoverable(later);
}

/// A pending create is settled by the record of a later launch, and not by a
/// launch directory that could not be listed.
///
/// Why: such a listing makes every session count as one whose later launch may
/// run, with a placeholder for a terminal. Taking that for a trace of the
/// create would settle one that crashed before it started anything, and its
/// retry would then answer with a session that never ran. A later launch's
/// record is different, since only a created session can be restarted.
///
/// Spec: a launching row at launch 0 with no address and no trace of its
/// launch, for a terminal agent and a directly integrated one, and its create
/// pending. With a file in the launch directory's place, the reload shows the
/// session as one whose later launch cannot be read, and the create stays
/// pending. With the directory back and a record of launch 1, whose first stage
/// still runs, the terminal session's create is settled as created.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn only_a_later_launchs_record_settles_a_pending_create() {
    use super::direct_agents::{
        create_claim, direct_row, plant_row, reservation_outcome, running_first_stage,
    };
    use crate::store::ReservationOutcome;

    let (_starting, live_starter) = running_first_stage();
    let terminal = StoredSession {
        terminal_address: String::new(),
        outcome: LastOutcome::Launching,
        ..host_row("s1", Path::new("/unused"))
    };
    for (kind, row) in [("terminal", terminal), ("direct", direct_row("s1", 0))] {
        assert_eq!(
            (&row.outcome, row.terminal_address.as_str()),
            (&LastOutcome::Launching, ""),
            "premise: a {kind} launch nobody confirmed"
        );
        let state = StateDir::new();
        let claim = create_claim("never-started");
        plant_row(&state, row, Some(claim.clone())).await;
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let unread_after_reload = async || {
            let seams = SupervisorSeams::default();
            let (sessions, _) = Supervisor::reload_sessions(state.path(), &sup.store, &seams, true)
                .await
                .expect("reload");
            sessions["s1"].run.recovery.unreadable()
        };

        let launches = state.path().join("launch");
        if launches.exists() {
            std::fs::remove_dir_all(&launches).expect("take the launch directory away");
        }
        std::fs::write(&launches, b"").expect("put a file there");
        assert!(unread_after_reload().await, "{kind}");
        assert_eq!(
            reservation_outcome(&sup, &claim).await,
            ReservationOutcome::Pending,
            "{kind}"
        );

        if kind == "terminal" {
            std::fs::remove_file(&launches).expect("take the file away");
            record_s1_at(&state, 1, &socket_in_state(&state), live_starter);
            assert!(unread_after_reload().await);
            assert_eq!(
                reservation_outcome(&sup, &claim).await,
                ReservationOutcome::Created
            );
        }
    }
}

/// A gone chat leaves no agent to protect. Its later launch record
/// must not hide the terminal the restored row still names.
#[farhelm_testtrace::test]
async fn a_gone_later_chat_leaves_the_terminal_session_as_it_is() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let (own, _) = discoverable_host(&state, "s1", TestHostSpec::default());
    let artifacts = crate::launch::LaunchArtifacts::for_launch(state.path(), "s1", 1);
    std::fs::create_dir_all(artifacts.host().parent().unwrap()).unwrap();
    let record = super::super::direct_agents::AgentLaunchRecord {
        socket: crate::hosts::HostName::random().unwrap(),
        starter: ended_starter(),
    };
    std::fs::write(artifacts.host(), record.encode()).unwrap();

    let (entry, row) = reload_s1(&state, &sup, host_row("s1", own.socket())).await;
    let terminal = entry.terminal.as_ref().expect("its own host");
    assert_eq!(terminal.socket().file_name(), own.socket().file_name());
    assert_eq!((row.generation, &row.outcome), (0, &LastOutcome::Running));
    assert!(!crate::service::status::entry_info(&entry).unknown_authoritative);
    drop(entry);
    end_discoverable(own);
}

// ---- A terminal session with a chat's launch records ------------------------

/// Keep the identities of the chat's host and agent separately. The host
/// can stay up after its agent has exited, so a socket alone can't tell
/// whether a refused Restart spared the agent.
#[cfg(target_os = "linux")]
struct RecordedChat {
    socket: PathBuf,
    record: PathBuf,
    host: crate::hosts::HostProcess,
    child: crate::hosts::HostProcess,
}

#[cfg(target_os = "linux")]
impl RecordedChat {
    /// Leave a live host whose record is the only way a terminal session
    /// can learn of its existence. The shell has no session markers.
    async fn start(state: &StateDir, id: &str, generation: i64) -> Self {
        use crate::direct_agent::runtime::tests::{
            SH_AGENT, agent_host_in, agent_host_info, launch,
        };
        use crate::hosts::HostProcess;
        let socket = agent_host_in(state.path(), id, generation, SH_AGENT, launch(None)).await;
        let info = agent_host_info(&socket).await;
        assert!(info.child_exit.is_none());
        let chat = Self {
            record: super::direct_agents::write_agent_launch_record(state, id, generation, &socket),
            socket,
            host: HostProcess::current(info.host_pid).unwrap(),
            child: HostProcess::current(info.child_pid).unwrap(),
        };
        chat.assert_running();
        chat
    }

    /// Don't reconnect to a host to check it. That would displace any
    /// connection the supervisor made in error.
    fn assert_running(&self) {
        assert_eq!(self.host.is_running(), Ok(true));
        assert_eq!(self.child.is_running(), Ok(true));
        assert!(self.record.exists());
    }

    /// A successful cleanup has to retire the record too. Otherwise
    /// every later Restart still has to account for this launch.
    async fn assert_ended(&self) {
        assert!(crate::direct_agent::runtime::tests::agent_host_ended(&self.socket).await);
        assert_eq!(self.child.is_running(), Ok(false));
        assert!(!self.record.exists());
    }
}

/// A launch whose host is gone and whose starter can't publish it again.
/// Neither a missing socket nor an ended starter alone suffices.
#[cfg(target_os = "linux")]
fn gone_chat_record(state: &StateDir, id: &str, generation: i64) -> PathBuf {
    use super::direct_agents::{unserved_agent_socket, write_agent_launch_record};
    let socket = unserved_agent_socket(state);
    assert!(!socket.exists());
    write_agent_launch_record(state, id, generation, &socket)
}

/// An interrupted terminal launch, eligible for Restart. Without an
/// address or a terminal launch record the reload can look for an earlier host.
#[cfg(target_os = "linux")]
fn interrupted_terminal(state: &StateDir, id: &str, generation: i64) -> StoredSession {
    let mut row = host_row(id, &socket_in_state(state));
    make_resumable(&mut row);
    row.generation = generation;
    row.agent_instance = Some("saved".into());
    row.terminal_address.clear();
    row.outcome = LastOutcome::Launching;
    row
}

/// A reload mustn't supply a terminal placeholder for a chat. Guarded
/// Delete would otherwise ask only about the terminal, missing the chat.
#[cfg(target_os = "linux")]
async fn assert_unadopted_chat(sup: &Supervisor, stored: &StoredSession) {
    let entry = sup.sessions.lock().await[&stored.id].clone();
    assert!(entry.terminal.is_none() && entry.direct.is_none());
    let shown = crate::service::status::entry_info(&entry);
    assert_eq!(shown.status, SessionStatus::Unknown);
    assert!(shown.unknown_authoritative);
    assert_eq!(
        sup.store.session(&stored.id).await.unwrap().as_ref(),
        Some(stored)
    );
}

/// A backup's failed launch and an even later, gone chat mustn't hide
/// a running chat in between. Both reloads must leave the row intact.
/// Even a Restart allowed to stop the displayed agent can't stop the
/// other one. Only an unconditional Delete here can stop either one.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_later_chat_keeps_a_terminal_session_unknown() {
    for failed in [false, true] {
        let state = StateDir::new();
        let own = AgentTerminal::start(&state, 1, "saved", false).await;
        let mut row = interrupted_terminal(&state, "s1", 1);
        if !failed {
            row.terminal_address = own.socket.file_name().unwrap().to_str().unwrap().into();
            row.outcome = LastOutcome::Running;
        }
        let stored = store_row(&state, row).await;
        record_s1_at(&state, 1, &own.socket, ended_starter());
        let artifacts = LaunchArtifacts::for_launch(state.path(), "s1", 1);
        if failed {
            std::fs::write(artifacts.status(), "the launch failed").unwrap();
        }
        let chat = RecordedChat::start(&state, "s1", 2).await;
        gone_chat_record(&state, "s1", 3);
        let sup = replacement_supervisor(&state).await;
        assert_unadopted_chat(&sup, &stored).await;
        let serving = serve_until_answering(&sup).await;
        assert_unadopted_chat(&sup, &stored).await;
        assert_shows_unread_launch(&sup, &stored, "later chat", "Another agent").await;
        if failed {
            assert!(artifacts.status().exists());
        }
        assert_restart_spares_chat(&sup, &chat).await;
        own.assert_running(true);
        let refused = refusal(
            delete_s1(&sup, DeleteGuard::AgentEnded).await,
            "the chat still runs",
        );
        assert!(refused.contains("never confirmed"), "{refused}");
        own.assert_running(true);
        chat.assert_running();
        assert_unadopted_chat(&sup, &stored).await;
        let deleted = delete_s1(&sup, DeleteGuard::Unconditional).await;
        assert!(
            matches!(deleted, ControlMsg::SessionDeleted { .. }),
            "{deleted:?}"
        );
        chat.assert_ended().await;
        own.assert_running(false);
        serving.abort();
    }
}

/// Restoring a backup twice can leave two agents claiming the same
/// launch. Here the scan alone finds the terminal and the record alone
/// finds the chat. Even an exited terminal child can't authorize Delete
/// while that chat runs. Once the chat is gone its record mustn't hide
/// a usable terminal either. Include the same collision after an undo
/// left the row at that generation without an address.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_later_terminal_cannot_hide_a_chat_at_the_same_launch() {
    for (row_generation, agent, chat_gone) in [
        (1, "saved", false),
        (1, "other", false),
        (1, "saved", true),
        (2, "saved", false),
    ] {
        let state = StateDir::new();
        let stored = store_row(&state, interrupted_terminal(&state, "s1", row_generation)).await;
        let terminal = AgentTerminal::start(&state, 2, agent, true).await;
        if chat_gone {
            gone_chat_record(&state, "s1", 2);
            let sup = replacement_supervisor(&state).await;
            let held = s1_terminal(&sup).await.unwrap();
            assert_eq!(held.adopted_process(), Some(terminal.host));
            assert_eq!(
                sup.store.session("s1").await.unwrap().unwrap().generation,
                2
            );
            continue;
        }
        let chat = RecordedChat::start(&state, "s1", 2).await;
        let sup = replacement_supervisor(&state).await;
        let check = async || {
            let entry = sup.sessions.lock().await["s1"].clone();
            let info = crate::service::status::entry_info(&entry);
            assert_eq!(info.status, SessionStatus::Unknown);
            assert!(info.unknown_authoritative);
            assert_eq!(
                sup.store.session("s1").await.unwrap().as_ref(),
                Some(&stored)
            );
            terminal.assert_running(true);
            chat.assert_running();
        };
        check().await;
        let serving = serve_until_answering(&sup).await;
        check().await;
        let error = sup
            .restart_session("s1", true, None, None)
            .await
            .unwrap_err();
        // Either refusal protects the chat, whether the supervisor
        // stopped at the unavailable terminal or settled the record.
        let message = format!("{error:#}");
        assert!(
            message.contains("terminal host is unavailable")
                || message.contains("Another agent started"),
            "{message}"
        );
        check().await;
        for guard in [DeleteGuard::AgentEnded, DeleteGuard::NothingAlive] {
            let refused = refusal(delete_s1(&sup, guard).await, "the chat runs");
            assert!(refused.contains("nothing was deleted"), "{refused}");
            check().await;
        }
        let deleted = delete_s1(&sup, DeleteGuard::Unconditional).await;
        assert!(
            matches!(deleted, ControlMsg::SessionDeleted { .. }),
            "{deleted:?}"
        );
        terminal.assert_running(false);
        chat.assert_ended().await;
        serving.abort();
    }
}

/// A terminal Restart can proceed after sweeping the chat even if
/// shutdown of its host failed. Delete still needs that launch record
/// to find the surviving host.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn terminal_restart_keeps_a_swept_chats_record_until_its_host_ends() {
    let state = StateDir::new();
    store_row(&state, interrupted_terminal(&state, "s1", 3)).await;
    let chat = RecordedChat::start(&state, "s1", 2).await;
    let armed = Arc::new(std::sync::atomic::AtomicBool::new(true));
    let fail_once = Arc::clone(&armed);
    let mut seams = scopeless_seams();
    seams.faults = FaultHooks {
        agent_host_shutdown_fault: Some(Arc::new(move || {
            if fail_once.swap(false, Ordering::SeqCst) {
                Err("injected shutdown failure".into())
            } else {
                Ok(())
            }
        })),
        ..Default::default()
    };
    let sup = reloaded_terminal(&state, seams).await;
    chat.assert_running();
    assert!(armed.load(Ordering::SeqCst));
    sup.restart_session("s1", true, None, None).await.unwrap();
    assert!(!armed.load(Ordering::SeqCst));
    assert_eq!(chat.child.is_running(), Ok(false));
    assert_eq!(chat.host.is_running(), Ok(true));
    assert!(chat.record.exists());
    let deleted = delete_s1(&sup, DeleteGuard::Unconditional).await;
    assert!(
        matches!(deleted, ControlMsg::SessionDeleted { .. }),
        "{deleted:?}"
    );
    chat.assert_ended().await;
}

/// The session has neither a terminal nor a socket at its address to
/// protect the checkout. Only the later chat can still be using it.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_later_chat_protects_the_terminal_sessions_checkout() {
    let state = StateDir::new();
    let root = state.path().join("checkouts");
    std::fs::create_dir(&root).unwrap();
    let sup = reloaded_terminal(&state, scopeless_seams()).await;
    let id = fresh_create(&sup, &checkout_fixture(&root), None)
        .await
        .unwrap()
        .id;
    let row = sup.store.session(&id).await.unwrap().unwrap();
    let plan = sup
        .store
        .preparation_origin(&id, row.generation)
        .await
        .unwrap()
        .unwrap();
    let host = own_agent_host(&sup, &id, row.generation).await;
    assert!(host.shutdown().await.unwrap().ended);
    drop(host);
    drop(sup);

    // The test launcher never runs the clone. Give the checkout
    // the same state as one interrupted during preparation.
    crate::launch::write_preparation_state(
        &crate::launch::preparation_state_path(state.path(), &plan.id),
        &plan.id,
        &crate::launch::PreparationState::CloneStarted,
        &crate::files::RealFs,
    )
    .unwrap();
    let chat = RecordedChat::start(&state, &id, row.generation + 1).await;
    let sup = replacement_supervisor(&state).await;
    assert_unadopted_chat(&sup, &row).await;
    assert!(
        !crate::hosts::hosts_dir(state.path())
            .join(&row.terminal_address)
            .exists()
    );
    assert!(
        sup.spare_claims_at_startup()
            .await
            .protected
            .contains(&(id, row.generation))
    );
    chat.assert_running();
}

/// A first stage could still publish a host, but a refused socket folder
/// doesn't authorize even fencing it. Keep a connection open so that a
/// probe followed by a refusal would be visible as a takeover.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn a_refused_agent_folder_blocks_terminal_recovery_and_restart() {
    use super::direct_agents::{
        running_first_stage, set_agents_mode, write_agent_launch_record_from,
    };
    use crate::hosts::{agent_client::AgentConnection, client::ClientDeadlines};
    let state = StateDir::new();
    let stored = store_row(&state, interrupted_terminal(&state, "s1", 1)).await;
    let chat = RecordedChat::start(&state, "s1", 2).await;
    let (mut connection, _) =
        AgentConnection::connect_with(&chat.socket, ClientDeadlines::default())
            .await
            .unwrap();
    set_agents_mode(&state, 0o755);
    assert!(crate::hosts::existing_agents_dir(state.path()).is_err());
    // The initial record has an ended starter. Only the refused
    // directory keeps startup from contacting the host.
    let mut seams = scopeless_seams();
    seams.faults = FaultHooks {
        launch_starter_waiting: Some(Arc::new(|| panic!("tried to fence the starter"))),
        ..Default::default()
    };
    let sup = reloaded_terminal(&state, seams).await;
    assert_unadopted_chat(&sup, &stored).await;
    connection.info(&mut |_| {}).await.unwrap();
    // Give Restart a live starter to fence. Its command line would
    // fail verification anyway, so detect even entering the wait.
    let (stage, starter) = running_first_stage();
    write_agent_launch_record_from(&state, "s1", 2, &chat.socket, starter);
    assert_eq!(starter.is_running(), Ok(true));
    let error = sup
        .restart_session("s1", true, None, None)
        .await
        .unwrap_err();
    assert!(format!("{error:#}").contains("0700"), "{error:#}");
    assert_eq!(starter.is_running(), Ok(true));
    connection.info(&mut |_| {}).await.unwrap();
    chat.assert_running();
    set_agents_mode(&state, 0o700);
    drop(connection);
    drop(stage);
    assert_restart_spares_chat(&sup, &chat).await;
}

/// The terminal agent can resume in a new host. A dummy launcher would
/// let a test mistake a late start failure for a refusal to settle.
#[cfg(target_os = "linux")]
async fn reloaded_terminal(state: &StateDir, seams: SupervisorSeams) -> Arc<Supervisor> {
    Supervisor::new_with_seams(
        state.path(),
        long_lived_launcher(state),
        SupervisorTimeouts::default(),
        seams,
    )
    .await
    .unwrap()
}

/// A failed change of agent can leave its record at the generation an
/// undo kept. A gone chat there permits the same fallback as one at an
/// earlier generation. A running one must stop that search in either
/// place, even though a perfectly good terminal waits behind it.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn terminal_recovery_looks_past_only_gone_chats() {
    for generation in [2, 3] {
        for gone in [false, true] {
            let state = StateDir::new();
            let stored = store_row(&state, interrupted_terminal(&state, "s1", 3)).await;
            let older = AgentTerminal::start(&state, 1, "saved", false).await;
            record_s1_at(&state, 1, &older.socket, ended_starter());
            let chat = if gone {
                gone_chat_record(&state, "s1", generation);
                None
            } else {
                Some(RecordedChat::start(&state, "s1", generation).await)
            };
            let sup = replacement_supervisor(&state).await;
            if let Some(chat) = chat {
                assert!(s1_terminal(&sup).await.is_none());
                if generation == 3 {
                    assert_unadopted_chat(&sup, &stored).await;
                    assert_restart_spares_chat(&sup, &chat).await;
                }
                chat.assert_running();
            } else {
                let held = s1_terminal(&sup).await.unwrap();
                assert_eq!(held.adopted_process(), Some(older.host));
                assert!(!held.is_placeholder());
            }
            older.assert_running(true);
        }
    }
}

/// Permission to stop the terminal agent never authorizes stopping a
/// chat at the row's own generation or later.
#[cfg(target_os = "linux")]
async fn assert_restart_spares_chat(sup: &Arc<Supervisor>, chat: &RecordedChat) {
    let error = sup
        .restart_session("s1", true, None, None)
        .await
        .unwrap_err();
    let message = format!("{error:#}");
    assert!(
        message.contains("Another agent started")
            && message.contains("may still be running")
            && message.contains("Replace")
            && message.to_lowercase().contains("delete"),
        "{message}"
    );
    chat.assert_running();
}

/// A chat's launch record can't override the terminal address restored
/// by an undo. The terminal is still usable, but Restart would stop the
/// other agent and has to refuse.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn a_terminal_address_takes_precedence_over_the_chat_record_an_undo_kept() {
    let state = StateDir::new();
    let older = AgentTerminal::start(&state, 1, "saved", false).await;
    let mut row = interrupted_terminal(&state, "s1", 2);
    row.terminal_address = older.socket.file_name().unwrap().to_str().unwrap().into();
    row.outcome = LastOutcome::Running;
    store_row(&state, row).await;
    let chat = RecordedChat::start(&state, "s1", 2).await;
    let sup = replacement_supervisor(&state).await;
    let held = s1_terminal(&sup).await.unwrap();
    assert_eq!(held.adopted_process(), Some(older.host));
    assert_restart_spares_chat(&sup, &chat).await;
    older.assert_running(true);
    assert_eq!(held, s1_terminal(&sup).await.unwrap());
}

/// A gone chat at or after the row's generation consumes a launch number
/// but can't strand the session. Exercise Delete independently of Restart
/// so that it meets the original record, even when no address was saved.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_gone_chat_record_allows_terminal_restart_and_delete() {
    for (address, generation, restart) in [
        (false, 2, false),
        (true, 2, false),
        (false, 2, true),
        (true, 2, true),
        (true, 3, true),
    ] {
        let state = StateDir::new();
        let mut row = interrupted_terminal(&state, "s1", 2);
        if address {
            row.terminal_address = "ABCDEFGH".into();
            row.outcome = LastOutcome::Exited {
                exit_code: Some(4),
                annotation: None,
            };
        }
        let stored = store_row(&state, row).await;
        let record = gone_chat_record(&state, "s1", generation);
        let sup = reloaded_terminal(&state, scopeless_seams()).await;
        assert!(record.exists());
        if address {
            assert_eq!(sup.store.session("s1").await.unwrap(), Some(stored));
        }
        if restart {
            sup.restart_session("s1", true, None, None).await.unwrap();
            assert_eq!(
                sup.store.session("s1").await.unwrap().unwrap().generation,
                generation + 1
            );
            assert!(
                s1_terminal(&sup)
                    .await
                    .unwrap()
                    .live_root()
                    .unwrap()
                    .is_some()
            );
        } else {
            let deleted = delete_s1(&sup, DeleteGuard::Unconditional).await;
            assert!(
                matches!(deleted, ControlMsg::SessionDeleted { .. }),
                "{deleted:?}"
            );
        }
        assert!(!record.exists());
    }
}

/// A process started by a chat can outlive its host in that launch's
/// scope. Only the record points Restart at that scope. An unsuccessful
/// sweep has to leave the record for the next attempt.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn terminal_restart_sweeps_a_gone_chats_scope_before_retiring_its_record() {
    use crate::scope::{ScopeManager, ScopeOp, ScopeOpSink, unit_name};
    for failure in [false, true] {
        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        store_row(&state, interrupted_terminal(&state, &id, 3)).await;
        let record = gone_chat_record(&state, &id, 2);
        let target = unit_name(&id, 2).unwrap();
        let swept = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let observed = swept.clone();
        let path = record.clone();
        let sink: ScopeOpSink = Arc::new(move |op| {
            if let ScopeOp::Kill { unit, .. } = op
                && unit == &target
            {
                assert!(path.exists(), "retired the record before sweeping {unit}");
                observed.store(true, Ordering::SeqCst);
            }
        });
        let scopes = if failure {
            ScopeManager::fake_failing_kills(sink)
        } else {
            ScopeManager::fake_vanishing_after_signal("SIGTERM", sink)
        };
        let mut seams = scopeless_seams();
        seams.scopes = Arc::new(scopes);
        let sup = reloaded_terminal(&state, seams).await;
        assert!(record.exists() && !swept.load(Ordering::SeqCst));
        let result = sup.restart_session(&id, true, None, None).await;
        assert!(swept.load(Ordering::SeqCst), "{result:?}");
        assert_eq!(record.exists(), failure);
        if failure {
            assert!(result.is_err());
            assert_eq!(sup.store.session(&id).await.unwrap().unwrap().generation, 3);
        } else {
            result.unwrap();
        }
    }
}

/// After an undo, the row can be several launches ahead of the terminal
/// it holds. Settle every chat after that terminal (all chats if there's
/// no terminal), leaving older ones for Delete. A tab is never part of
/// the agent sweep, even when it carries the session's marker.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn terminal_restart_ends_only_chats_newer_than_its_held_terminal() {
    use super::direct_agents::recorded_shell;
    for held in [false, true] {
        let state = StateDir::new();
        // The shell's session marker is visible to other tests' sweeps.
        // Give it a private session and a tab ID the agent sweep recognizes.
        let id = uuid::Uuid::new_v4().to_string();
        let tab_id = uuid::Uuid::new_v4().to_string();
        let mut row = interrupted_terminal(&state, &id, 4);
        let terminal = if held {
            let terminal = AgentTerminal::for_session(&state, &id, 2, "saved", false).await;
            row.terminal_address = terminal
                .socket
                .file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .into();
            row.outcome = LastOutcome::Running;
            Some(terminal)
        } else {
            None
        };
        store_row(&state, row).await;
        let older = RecordedChat::start(&state, &id, 1).await;
        let newer = RecordedChat::start(&state, &id, 3).await;
        let (tab, shell) = recorded_shell(&state, &id, &tab_id).await;
        let sup = reloaded_terminal(&state, scopeless_seams()).await;
        assert_eq!(
            sup.agent_host_for_test(&id)
                .await
                .and_then(|t| t.adopted_process()),
            terminal.as_ref().map(|t| t.host)
        );
        let tab_host = sup.tab_host_for_test(&id, &tab_id).await.unwrap();
        assert_eq!(tab_host.adopted_process(), Some(tab));
        assert_eq!(shell.is_running(), Ok(true));
        older.assert_running();
        newer.assert_running();

        sup.restart_session(&id, true, None, None).await.unwrap();
        newer.assert_ended().await;
        assert_eq!(sup.tab_host_for_test(&id, &tab_id).await, Some(tab_host));
        assert_eq!(tab.is_running(), Ok(true));
        assert_eq!(shell.is_running(), Ok(true));
        if held {
            older.assert_running();
            let deleted = delete_with_force(&sup, &id, DeleteGuard::Unconditional, false).await;
            assert!(
                matches!(deleted, ControlMsg::SessionDeleted { .. }),
                "{deleted:?}"
            );
        }
        older.assert_ended().await;
    }
}

/// The right session alone doesn't authorize ending a chat. The record
/// must name the launch that its host's tag identifies.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn terminal_restart_refuses_a_chat_record_naming_another_launch() {
    let state = StateDir::new();
    store_row(&state, interrupted_terminal(&state, "s1", 4)).await;
    let mut chat = RecordedChat::start(&state, "s1", 1).await;
    let wrong = super::direct_agents::write_agent_launch_record(&state, "s1", 2, &chat.socket);
    std::fs::remove_file(&chat.record).unwrap();
    chat.record = wrong;
    let sup = reloaded_terminal(&state, scopeless_seams()).await;
    let error = sup
        .restart_session("s1", true, None, None)
        .await
        .unwrap_err();
    assert_eq!(error_kind(&error), ErrorKind::Conflict);
    assert!(
        format!("{error:#}").contains("another process from this session"),
        "{error:#}"
    );
    chat.assert_running();
}

/// A launch report can become visible at the same time as the record
/// that makes it stale. Directory recovery owes the same protection
/// as startup before reconciling the terminal's outcome.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn repairing_the_launch_folder_reveals_a_chat_and_an_old_terminal_failure() {
    let state = StateDir::new();
    let sup = replacement_supervisor(&state).await;
    sup.store
        .insert_session(interrupted_terminal(&state, "s1", 1), None)
        .await
        .unwrap();
    let stored = sup.store.session("s1").await.unwrap().unwrap();
    let chat = RecordedChat::start(&state, "s1", 2).await;
    let artifacts = LaunchArtifacts::for_launch(state.path(), "s1", 1);
    std::fs::write(artifacts.status(), "the launch failed").unwrap();
    let repair = hide_launch_folder(&state, &sup).await;
    assert!(sup.sessions.lock().await["s1"].run.recovery.unreadable());
    repair();
    assert!(sup.recover_launch_directory().await);
    sup.reconcile_for_test().await;
    assert_unadopted_chat(&sup, &stored).await;
    assert!(artifacts.status().exists());
    chat.assert_running();
}

/// A damaged chat record is still a damaged launch record. A reader
/// that just skips a header it doesn't expect could abandon the host.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn a_terminal_restart_names_a_damaged_chat_record() {
    let state = StateDir::new();
    store_row(&state, interrupted_terminal(&state, "s1", 3)).await;
    let chat = RecordedChat::start(&state, "s1", 2).await;
    let record = std::fs::read_to_string(&chat.record).unwrap();
    let header = record.lines().next().unwrap();
    std::fs::write(&chat.record, header).unwrap();
    let sup = reloaded_terminal(&state, scopeless_seams()).await;
    let error = sup
        .restart_session("s1", true, None, None)
        .await
        .unwrap_err();
    assert_eq!(error_kind(&error), ErrorKind::Conflict);
    let message = format!("{error:#}");
    assert!(message.contains(chat.record.to_str().unwrap()), "{message}");
    assert_delete_advice(&message, true);
    chat.assert_running();
}

// ---- Closing a tab after losing its host -----------------------------------

/// The state left by a reload that could not identify a tab. Publish the
/// placeholder before putting a listener at its socket so Close has to
/// establish ownership for itself. The session and tab IDs have to name
/// a real scope even in tests where the manager is a fake.
#[cfg(target_os = "linux")]
pub(super) struct ClosingTab {
    pub(super) sup: Arc<Supervisor>,
    pub(super) entry: Arc<SessionEntry>,
    pub(super) id: String,
    pub(super) tab_id: String,
    pub(super) socket: PathBuf,
    pub(super) record: PathBuf,
    state: StateDir,
}

#[cfg(target_os = "linux")]
impl ClosingTab {
    /// Keep the background retries out of the fixture. An unidentified
    /// host is one the supervisor won't try again on its own, but Close
    /// still has to read its tag afresh.
    pub(super) async fn new(scopes: crate::scope::ScopeManager, faults: FaultHooks) -> Self {
        let state = StateDir::new();
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            SupervisorSeams {
                scopes: Arc::new(scopes),
                readoption_passes: Some(Arc::default()),
                faults,
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert!(sup.owns_state_dir());
        let id = uuid::Uuid::new_v4().to_string();
        let tab_id = uuid::Uuid::new_v4().to_string();
        let socket = socket_in_state(&state);
        let record = crate::launch::tab_host_record_path(state.path(), &id, &tab_id);
        let name =
            crate::hosts::HostName::parse(socket.file_name().unwrap().to_str().unwrap()).unwrap();
        let launch = super::super::host_launch::LaunchHostRecord {
            socket: name,
            starter: ended_starter(),
        };
        std::fs::create_dir_all(record.parent().unwrap()).unwrap();
        std::fs::write(&record, launch.encode()).unwrap();
        let host = HostTerminal::unavailable(
            &socket,
            crate::hosts::Unavailability::Unidentified("not identified at reload".into()),
            None,
        );
        assert!(host.is_startup_placeholder() && !host.liveness().may_readopt());
        let mut row = host_row(&id, &socket);
        row.terminal_address.clear();
        sup.store.insert_session(row, None).await.unwrap();
        let mut entry = entry_with(None, LastOutcome::Running);
        entry.info.id = id.clone();
        entry.session.host_tabs.lock().unwrap().push(HostTab {
            number: None,
            tab_id: tab_id.clone(),
            created_ns: u64::MAX,
            scoped: false,
            host,
            shell_reaped: false,
            end_failed: false,
            host_ended: false,
            failed_ends: 0,
            retry_at: None,
        });
        let entry = Arc::new(entry);
        sup.sessions.lock().await.insert(id.clone(), entry.clone());
        assert_eq!(sup.session_tabs(&entry).len(), 1);
        Self {
            sup,
            entry,
            id,
            tab_id,
            socket,
            record,
            state,
        }
    }

    /// Keep the manager out of tests of host identity alone.
    async fn scopeless() -> Self {
        Self::new(
            crate::scope::ScopeManager::disabled(),
            FaultHooks::default(),
        )
        .await
    }

    /// A tag whose stamp is distinguishable from the unknown one and
    /// whose scope selection can outlive the connection it came from.
    pub(super) fn tag(&self, scoped: bool) -> crate::hosts::HostTag {
        crate::hosts::HostTag {
            session_id: self.id.clone(),
            created_ns: 42,
            role: crate::hosts::HostRole::Tab {
                number: None,
                tab_id: self.tab_id.clone(),
                scoped,
            },
        }
    }

    /// A real host is necessary for the verified signal and for cases
    /// that have to confirm its exit. Leave the child unmarked so the
    /// sweep can reach it only through a pin. `None` gives the host a
    /// tag this build can't read, with no scope evidence either way.
    pub(super) async fn start(
        &self,
        scoped: Option<bool>,
    ) -> (crate::hosts::HostProcess, crate::hosts::HostProcess) {
        use crate::hosts::{self, HostProcess};
        let child = hosts::ChildSpec {
            argv: vec!["/bin/sleep".into(), "600".into()],
            cwd: self.state.path().into(),
            env: Vec::new(),
            size: terminal_host::protocol::Size { cols: 80, rows: 24 },
            journal_cap: hosts::DEFAULT_JOURNAL_CAP,
            initial_snapshot: None,
        };
        let name =
            hosts::HostName::parse(self.socket.file_name().unwrap().to_str().unwrap()).unwrap();
        let start = match scoped {
            Some(scoped) => hosts::start_host(
                &hosts::test_program::unit_test_host_program(),
                self.state.path(),
                name,
                child,
                &self.tag(scoped),
            ),
            None => hosts::spawn::start_with_unreadable_tag(self.state.path(), name, child),
        }
        .unwrap();
        let launch = super::super::host_launch::LaunchHostRecord {
            socket: start.name().clone(),
            starter: start.starter().unwrap(),
        };
        std::fs::write(&self.record, launch.encode()).unwrap();
        assert_eq!(start.finish().await.unwrap().socket, self.socket);
        let mut conn = hosts::HostConnection::connect(&self.socket).await.unwrap();
        let info = conn.info().await.unwrap();
        assert!(info.child_exit.is_none());
        assert_eq!(
            hosts::HostTag::decode(&info.tag).ok(),
            scoped.map(|value| self.tag(value))
        );
        (
            conn.peer().unwrap(),
            HostProcess::current(info.child_pid).unwrap(),
        )
    }

    /// Read the cell even when a failed sweep has hidden the tab from
    /// the session listing.
    pub(super) fn tab(&self) -> HostTab {
        find_host_tab(&self.entry.session.host_tabs, &self.tab_id).expect("tab still in the cell")
    }

    /// A user's Close can act on a live tab the reap must leave alone.
    pub(super) async fn close(&self) -> Result<(), RequestError> {
        self.sup.close_tab(&self.id, &self.tab_id).await
    }

    /// Enter through the ticker's guard and wait for its actual result.
    /// Advance only this fixture's deadline, after checking the backoff.
    pub(super) async fn reap(&self) -> Result<(), RequestError> {
        let claim = self.sup.lifecycle_locks.claim(&self.id).await;
        {
            let mut tabs = self.entry.session.host_tabs.lock().unwrap();
            if tabs[0].end_failed {
                assert!(tabs[0].retry_at.is_some());
                tabs[0].retry_at = Some(tokio::time::Instant::now());
            }
        }
        self.sup
            .close_tab_claimed(
                claim,
                &self.id,
                &self.tab_id,
                super::super::host_tabs::CloseSource::Ticker,
            )
            .await
    }

    /// A refusal before teardown cannot authorize the reap to take over
    /// a live shell, even long after the failure.
    pub(super) fn assert_unmarked(&self) {
        let tab = self.tab();
        assert!(!tab.end_failed && !tab.host_ended && tab.retry_at.is_none());
        assert_eq!(self.sup.session_tabs(&self.entry).len(), 1);
        assert!(self.record.exists());
    }

    /// A retry keeps the record, and only proof of a host's end hides
    /// the tab. Measure from before the attempt, so scheduling pauses
    /// after a reply cannot make a correct deadline look too short.
    pub(super) fn assert_retry(&self, before: tokio::time::Instant, failures: u32, ended: bool) {
        let tab = self.tab();
        assert!(tab.end_failed);
        assert_eq!(tab.host_ended, ended);
        assert_eq!(tab.failed_ends, failures);
        assert!(tab.retry_at.unwrap() >= before + Duration::from_secs(1 << (failures - 1)));
        assert_eq!(self.sup.session_tabs(&self.entry).is_empty(), ended);
        assert!(self.record.exists());
    }
}

/// A tab record can lead to a real, answering host without authorizing
/// its shutdown. Even a host of the right session must name the exact
/// tab (R-W9XEF). Neither a failed pin nor a failed end would establish
/// that Close checked the tag first.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn closing_a_placeholder_refuses_agent_and_sibling_tags() {
    let f = ClosingTab::scopeless().await;
    let sibling = crate::hosts::HostTag {
        role: crate::hosts::HostRole::Tab {
            number: None,
            tab_id: uuid::Uuid::new_v4().to_string(),
            scoped: false,
        },
        ..f.tag(false)
    };
    for tag in [agent_tag(&f.id), sibling.encode().unwrap()] {
        let peer = start_test_host_at(&f.socket, tag, false);
        assert!(runs(peer.child_pid()));
        let refusal = f.close().await.unwrap_err();
        assert_eq!(refusal.kind, ErrorKind::Conflict);
        assert!(refusal.message.contains("another terminal"), "{refusal:?}");
        assert_eq!(peer.connections(), 1);
        assert!(!peer.shutdown_seen() && runs(peer.child_pid()));
        f.assert_unmarked();
        peer.close().await;
    }
}

/// A directory others can access invalidates even a record for an
/// answering host. No connection may displace its viewer (R-9K9QQ).
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn closing_a_placeholder_checks_the_directory_before_contact() {
    use std::os::unix::fs::PermissionsExt;
    let f = ClosingTab::scopeless().await;
    let peer = start_test_host_at(&f.socket, f.tag(false).encode().unwrap(), false);
    let dir = f.socket.parent().unwrap();
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o750)).unwrap();
    assert_eq!(dir.metadata().unwrap().permissions().mode() & 0o777, 0o750);
    assert!(runs(peer.child_pid()));
    let refusal = f.close().await.unwrap_err();
    assert!(refusal.message.contains("0700"), "{refusal:?}");
    assert_eq!(peer.connections(), 0);
    assert!(!peer.shutdown_seen() && runs(peer.child_pid()));
    f.assert_unmarked();
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700)).unwrap();
    peer.close().await;
}

/// The first Info authorizes the host, but does not pin its child.
/// Its tag still gives the listed tab its number if Close fails.
/// Withhold the next reply and leave an attachment in the map to catch
/// a premature detach even though a placeholder accepts no new viewers.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn closing_a_placeholder_requires_a_pinned_child() {
    use crate::service::{grid_stream::HostAttach, terminals::AttachInput};
    let f = ClosingTab::scopeless().await;
    // Keep the tab eligible for re-adoption. A failed attempt to
    // verify its shell should explain how to retry while it reconnects.
    f.entry.session.host_tabs.lock().unwrap()[0].host =
        HostTerminal::unavailable(&f.socket, crate::hosts::Unavailability::Busy, None);
    assert!(f.tab().host.liveness().may_readopt());
    let mut tag = f.tag(false);
    let crate::hosts::HostRole::Tab { number, .. } = &mut tag.role else {
        unreachable!()
    };
    *number = std::num::NonZeroU32::new(9);
    let peer = start_test_host_at(&f.socket, tag.encode().unwrap(), false);
    peer.answer_one_info();
    let key = AttachmentKey::new(&f.id, TerminalId::Tab(f.tab_id.clone()));
    let (input, _errors) = HostAttach::new(f.tab().host);
    let (notify, _rx) = mpsc::channel(1);
    let (forwarder_shutdown, mut shutdown) = tokio::sync::watch::channel(false);
    f.sup.attachments.lock().await.insert(
        key.clone(),
        ActiveAttach {
            channel: 1,
            lease: "viewer".into(),
            notify,
            input: AttachInput::Grid(input),
            forwarder_shutdown,
            pause: tokio::sync::watch::channel(None).0,
            forwarder: tokio::spawn(async move {
                let _ = shutdown.changed().await;
            }),
        },
    );
    assert!(runs(peer.child_pid()));
    assert_eq!(f.tab().number, None);
    let refusal = f.close().await.unwrap_err();
    assert_eq!(f.tab().tab_info().number, Some(9));
    assert!(
        refusal.message.contains("keep trying to reconnect"),
        "{refusal:?}"
    );
    assert!(
        refusal.message.contains("close the tab again"),
        "{refusal:?}"
    );
    assert!(
        refusal
            .message
            .contains("couldn't verify its shell process"),
        "{refusal:?}"
    );
    assert!(f.sup.attachments.lock().await.contains_key(&key));
    assert_eq!(peer.connections(), 1);
    assert!(!peer.shutdown_seen() && runs(peer.child_pid()));
    f.assert_unmarked();
    peer.close().await;
}

/// Stop can beat the reap to a hidden tab. A click that showed no
/// tabs must leave both the agent and the live shell alone even in
/// that window (R-JGQCF). Report the risk even when the tab is missing
/// from the list. The caller may be an agent with no window to reload.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn closing_a_gone_placeholder_needs_tab_consent_before_stop() {
    let f = ClosingTab::scopeless().await;
    let (host, shell) = f.start(Some(false)).await;
    let _guard = KillHostOnDrop(host);
    std::fs::remove_file(&f.socket).unwrap();
    f.entry.session.host_tabs.lock().unwrap()[0].host = HostTerminal::gone(&f.socket, None);
    let (agent, peer) = adopt_test_host(None).await;
    let mut entry = entry_with(Some(agent.clone()), LastOutcome::Running);
    entry.info.id = f.id.clone();
    entry.session.host_tabs = Arc::clone(&f.entry.session.host_tabs);
    assert!(f.sup.session_tabs(&entry).is_empty());
    f.sup
        .sessions
        .lock()
        .await
        .insert(f.id.clone(), Arc::new(entry));
    assert!(runs(peer.child_pid()));
    assert_eq!(shell.is_running(), Ok(true));
    let reply = control_reply(
        &f.sup,
        ControlMsg::StopSession {
            expected_agent: farhelm_proto::AgentTarget::Exact(None),
            req_id: 1,
            session_id: f.id.clone(),
            failed_run: None,
            refuse_if_tabs_open: true,
            refuse_if_agent_running: false,
            refuse_if_working: false,
        },
    )
    .await;
    assert!(
        matches!(&reply, ControlMsg::Error { kind: ErrorKind::Conflict, message, .. }
        if message == "This request didn't allow closing tabs. This session has terminal tabs open \
            or Farhelm can't confirm they've closed. Nothing in this session was stopped. \
            Check its tabs before trying again."),
        "{reply:?}"
    );
    assert!(runs(peer.child_pid()) && !peer.shutdown_seen());
    assert_eq!(host.is_running(), Ok(true));
    assert_eq!(shell.is_running(), Ok(true));
    assert!(f.record.exists() && !f.tab().end_failed && f.tab().retry_at.is_none());
    f.close().await.unwrap();
    agent.abort();
    peer.close().await;
}

/// A missing socket alone can hide a tab at re-adoption. When the
/// reap finds its host alive, with or without a useful answer, the
/// shell must survive and the user must have a tab to close (R-7FHN1).
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn closing_a_gone_placeholder_automatically_restores_a_live_tab() {
    for missing in [false, true] {
        let f = ClosingTab::scopeless().await;
        let (host, shell) = f.start(Some(false)).await;
        if missing {
            std::fs::remove_file(&f.socket).expect("unlink the live host's socket");
        }
        f.entry.session.host_tabs.lock().unwrap()[0].host = HostTerminal::gone(&f.socket, None);
        assert!(f.tab().reap_due() && f.sup.session_tabs(&f.entry).is_empty());
        assert_eq!(host.is_running(), Ok(true));
        assert_eq!(shell.is_running(), Ok(true));
        let refused = f.reap().await.expect_err("the shell still runs");
        assert!(
            refused.message.contains("may still be running"),
            "{refused:?}"
        );
        f.assert_unmarked();
        assert!(!f.tab().reap_due());
        assert_eq!(host.is_running(), Ok(true));
        assert_eq!(shell.is_running(), Ok(true));
        f.close().await.expect("a user can close the restored tab");
        assert_eq!(host.is_running(), Ok(false));
        assert!(!f.record.exists());
    }
}

/// A placeholder has no runtime to announce a shell exit. Close learns
/// it from the checked host. A failed sweep must schedule another check,
/// but a later answer reporting a live shell must stop the reap and
/// wake the parked worker to reconnect (R-7FHN1, R-WQRM7). While the hidden
/// tab waits, it must not hold Stop's open-tab guard (R-JGQCF).
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn closing_a_placeholder_rechecks_an_exit_after_a_failed_sweep() {
    use tokio::time::Instant;
    let f = ClosingTab::new(
        crate::scope::ScopeManager::disabled(),
        FaultHooks {
            tab_close_sweep_fault: Some(Arc::new(|stage| {
                assert_eq!(stage, TabCloseSweep::BeforeEnd);
                Err("first sweep failed".into())
            })),
            ..Default::default()
        },
    )
    .await;
    let tag = f.tag(false).encode().unwrap();
    // Wait out the constructor's scan so only the reap can have
    // prompted the worker to connect at the end of the test.
    let passes = f.sup.seams.readoption_passes.as_ref().unwrap();
    poll_until("the initial re-adoption pass", || {
        passes.load(Ordering::SeqCst) > 0
    })
    .await;
    // A damaged record left the placeholder holding the record path.
    // A successful repair must survive every later recheck.
    f.entry.session.host_tabs.lock().unwrap()[0].host = HostTerminal::unavailable(
        &f.record,
        crate::hosts::Unavailability::UnreadableTabRecord("damaged".into()),
        None,
    );
    let peer = start_test_host(TestHostSpec {
        socket: Some(f.socket.clone()),
        tag: tag.clone(),
        exited: Some(0),
        ..Default::default()
    });
    assert!(!f.tab().reap_due() && f.record.exists());
    for attempt in 0..2 {
        let before = Instant::now();
        let error = if attempt == 0 {
            f.close().await
        } else {
            f.reap().await
        }
        .unwrap_err();
        assert!(
            error
                .message
                .contains("couldn't clean up the shell's processes")
                && error.message.contains("Farhelm will keep trying")
                && !error.message.contains("closing the tab again"),
            "{error:?}"
        );
        let tab = f.tab();
        assert!(!tab.host_ended && !tab.end_failed && !peer.shutdown_seen());
        assert!(tab.shell_reaped && f.sup.session_tabs(&f.entry).is_empty());
        // The strip shows no tab, so a Stop that named none goes through.
        assert!(!f.sup.has_open_tabs_for_stop(&f.entry));
        assert!(tab.retry_at.unwrap() >= before + Duration::from_secs(1 << attempt));
        assert!(f.record.exists());
        f.entry.session.host_tabs.lock().unwrap()[0].retry_at = Some(Instant::now());
        assert!(f.tab().reap_due());
    }
    peer.close().await;
    // A verified process with an unreadable tag must neither be
    // signalled nor cancel the pending check. Use a real host because
    // a stand-in would fail the command-line check first.
    let (host, shell) = f.start(None).await;
    let _guard = KillHostOnDrop(host);
    let before = Instant::now();
    let refusal = f.reap().await.unwrap_err();
    assert!(
        refusal.message.contains("confirm its shell exited"),
        "{refusal:?}"
    );
    assert_eq!(shell.is_running(), Ok(true));
    assert!(f.tab().shell_reaped && !f.tab().end_failed);
    assert!(f.tab().retry_at.unwrap() >= before + Duration::from_secs(4));
    assert!(f.sup.session_tabs(&f.entry).is_empty());
    let conn = crate::hosts::HostConnection::connect(&f.socket)
        .await
        .unwrap();
    assert_eq!(conn.peer(), Some(host));
    conn.shutdown().await.unwrap();
    tokio::time::timeout(WAIT, async {
        while host.is_running().unwrap() {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("the unreadable host to end");
    f.entry.session.host_tabs.lock().unwrap()[0].retry_at = Some(Instant::now());
    let live = start_test_host_at(&f.socket, tag, false);
    assert!(runs(live.child_pid()));
    let refusal = f.reap().await.unwrap_err();
    assert!(
        refusal.message.contains("may still be running"),
        "{refusal:?}"
    );
    f.assert_unmarked();
    assert_eq!(f.tab().host.socket(), f.socket);
    poll_until("the relisted tab to reconnect", || {
        assert!(runs(live.child_pid()) && !live.shutdown_seen());
        !f.tab().host.is_placeholder()
    })
    .await;
    assert!(matches!(
        f.tab().host.liveness(),
        Liveness::Running { child: Some(_) }
    ));
    assert!(runs(live.child_pid()) && !live.shutdown_seen());
    f.tab().host.abort();
    live.close().await;
}

/// Close saw the shell exit, but couldn't sweep its processes. Losing
/// contact with the very same helper must leave Delete guarded without
/// calling the shell's exit into question. A live sibling still wins.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn delete_explains_a_hidden_shells_exit_after_a_failed_sweep() {
    use farhelm_proto::DeleteGuard;
    let f = ClosingTab::new(
        crate::scope::ScopeManager::disabled(),
        FaultHooks {
            tab_close_sweep_fault: Some(Arc::new(|stage| {
                assert_eq!(stage, TabCloseSweep::BeforeEnd);
                Err("first sweep failed".into())
            })),
            ..Default::default()
        },
    )
    .await;
    let (host, child) = f.start(Some(false)).await;
    let _guard = KillHostOnDrop(host);
    let mut conn = crate::hosts::HostConnection::connect(&f.socket)
        .await
        .unwrap();
    assert_eq!(conn.peer(), Some(host));
    assert_eq!(child.is_running(), Ok(true));
    conn.start_read(Default::default()).await.unwrap();
    conn.send_input(b"\x03").await.unwrap();
    tokio::time::timeout(WAIT, async {
        while !matches!(
            conn.next_event().await.unwrap(),
            crate::hosts::HostEvent::Exited { .. }
        ) {}
    })
    .await
    .unwrap_or_else(|_| {
        panic!(
            "waiting for shell exit, host {:?}, child {:?}",
            host.is_running(),
            child.is_running()
        )
    });
    assert!(conn.info().await.unwrap().child_exit.is_some());
    drop(conn);
    let error = f.close().await.unwrap_err();
    assert!(error.message.contains("couldn't clean up"), "{error:?}");
    let tab = f.tab();
    assert!(tab.shell_reaped && !tab.host_ended && tab.retry_at.is_some());
    assert!(f.sup.session_tabs(&f.entry).is_empty());
    assert!(!f.sup.has_open_tabs_for_stop(&f.entry));
    std::fs::remove_file(&f.socket).unwrap();
    assert_eq!(host.is_running(), Ok(true));
    let reply = delete_with_force(&f.sup, &f.id, DeleteGuard::NoTabs, false).await;
    let ControlMsg::Error {
        kind: ErrorKind::DeleteNeedsUnconditional,
        message,
        ..
    } = &reply
    else {
        panic!("{reply:?}");
    };
    assert!(
        message.contains("shell in a terminal tab exited")
            && message.contains("couldn't confirm that cleanup finished")
            && message.contains("helper process appeared to be running")
            && !message.contains("whether the shell")
            && message.contains("nothing was deleted"),
        "{message}"
    );
    assert_delete_advice(message, true);
    assert_eq!(f.tab().retry_at, tab.retry_at);
    assert!(f.record.exists() && f.sup.store.session(&f.id).await.unwrap().is_some());

    let (sibling, peer) = adopt_test_host(None).await;
    f.entry.session.host_tabs.lock().unwrap().push(HostTab {
        tab_id: uuid::Uuid::new_v4().to_string(),
        host: sibling.clone(),
        shell_reaped: false,
        failed_ends: 0,
        retry_at: None,
        ..tab
    });
    assert_eq!(f.sup.session_tabs(&f.entry).len(), 1);
    assert!(runs(peer.child_pid()));
    let reply = delete_with_force(&f.sup, &f.id, DeleteGuard::NoTabs, false).await;
    assert!(
        matches!(&reply, ControlMsg::Error { kind: ErrorKind::Conflict, message, .. }
        if message.contains("1 terminal tab open") && !message.contains("cleanup")),
        "{reply:?}"
    );
    assert!(runs(peer.child_pid()) && !peer.shutdown_seen());
    assert_eq!(host.is_running(), Ok(true));
    sibling.abort();
    peer.close().await;
}

/// A runtime that never learned its peer can still get a checked
/// answer at Delete. Only that tab's answer can explain its exit.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn delete_uses_only_the_held_tabs_own_exit() {
    for same in [true, false] {
        let f = ClosingTab::scopeless().await;
        let mut tag = f.tag(false);
        if !same && let crate::hosts::HostRole::Tab { tab_id, .. } = &mut tag.role {
            *tab_id = uuid::Uuid::new_v4().to_string();
        }
        let peer = start_test_host(TestHostSpec {
            socket: Some(f.socket.clone()),
            tag: tag.encode().unwrap(),
            exited: Some(0),
            ..Default::default()
        });
        peer.kill_child();
        let unnamed = HostTerminal::unnamed_at_for_test(
            &f.socket,
            crate::hosts::Unavailability::Unidentified("unknown".into()),
        );
        assert!(!unnamed.is_startup_placeholder() && unnamed.adopted_process().is_none());
        f.entry.session.host_tabs.lock().unwrap()[0].host = unnamed;
        let reply =
            delete_with_force(&f.sup, &f.id, farhelm_proto::DeleteGuard::NoTabs, false).await;
        let ControlMsg::Error {
            kind: ErrorKind::DeleteNeedsUnconditional,
            message,
            ..
        } = &reply
        else {
            panic!("{reply:?}");
        };
        assert_eq!(
            message.contains("shell in a terminal tab exited"),
            same,
            "{message}"
        );
        assert_eq!(
            message.contains("whether the shell is still running"),
            !same,
            "{message}"
        );
        if same {
            assert!(!message.contains("couldn't be identified"), "{message}");
        }
        assert_delete_advice(message, true);
        assert!(peer.connections() > 0 && !peer.shutdown_seen() && f.record.exists());
        peer.close().await;
    }
}

/// A failed first sweep of a live tab leaves the next attempt to the
/// user. Once the host's end fails the reap takes over, but must still
/// settle the record and verify the listener on each try (R-P4JPM).
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn closing_a_placeholder_retries_only_an_unconfirmed_end() {
    use std::sync::atomic::AtomicBool;
    use tokio::time::Instant;
    let fail_first = AtomicBool::new(true);
    let f = ClosingTab::new(
        crate::scope::ScopeManager::disabled(),
        FaultHooks {
            tab_close_sweep_fault: Some(Arc::new(move |stage| {
                if stage == TabCloseSweep::BeforeEnd && fail_first.swap(false, Ordering::SeqCst) {
                    return Err("first sweep failed".into());
                }
                Ok(())
            })),
            tab_host_end_fault: Some(Arc::new(|| Err("end failed".into()))),
            ..Default::default()
        },
    )
    .await;
    let peer = start_test_host_at(&f.socket, f.tag(false).encode().unwrap(), false);
    assert!(runs(peer.child_pid()));
    let refused = f.close().await.unwrap_err();
    assert!(
        refused.message.contains("Try closing the tab again")
            && !refused.message.contains("keep trying"),
        "{refused:?}"
    );
    f.assert_unmarked();
    assert!(runs(peer.child_pid()) && !peer.shutdown_seen());

    let before = Instant::now();
    let failed = f.close().await.unwrap_err();
    assert!(
        failed
            .message
            .contains("couldn't confirm that the terminal ended")
            && failed.message.contains("Farhelm will keep trying"),
        "{failed:?}"
    );
    f.assert_retry(before, 1, false);
    assert!(
        !runs(peer.child_pid()),
        "the checked connection gave the sweep its root"
    );
    peer.close().await;

    let replacement = start_test_host_at(&f.socket, agent_tag(&f.id), false);
    assert!(runs(replacement.child_pid()));
    let before = Instant::now();
    let refused = f.reap().await.unwrap_err();
    assert!(refused.message.contains("another terminal"), "{refused:?}");
    f.assert_retry(before, 2, false);
    assert_eq!(replacement.connections(), 1);
    assert!(runs(replacement.child_pid()) && !replacement.shutdown_seen());

    std::fs::remove_file(&f.record).unwrap();
    let before = Instant::now();
    let refused = f.reap().await.unwrap_err();
    assert!(refused.message.contains("missing"), "{refused:?}");
    assert_eq!(replacement.connections(), 1);
    assert_eq!(f.tab().failed_ends, 3);
    assert!(f.tab().retry_at.unwrap() >= before + Duration::from_secs(4));
    replacement.close().await;
}

/// A damaged record leaves the handle pointing at the record itself.
/// Once repaired, the new contents alone give Close the host address.
/// No second restart is necessary.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn closing_a_placeholder_checks_a_repaired_record() {
    let f = ClosingTab::scopeless().await;
    let (host, _) = f.start(Some(false)).await;
    let contents = std::fs::read(&f.record).unwrap();
    std::fs::write(&f.record, b"broken").unwrap();
    f.entry.session.host_tabs.lock().unwrap()[0].host = HostTerminal::unavailable(
        &f.record,
        crate::hosts::Unavailability::UnreadableTabRecord("broken".into()),
        None,
    );
    assert_eq!(f.tab().host.socket(), f.record);
    let refused = f.close().await.unwrap_err();
    assert!(
        refused.message.contains(f.record.to_str().unwrap()),
        "{refused:?}"
    );
    assert_delete_advice(&refused.message, true);
    assert_eq!(host.is_running(), Ok(true));
    f.assert_unmarked();
    std::fs::write(&f.record, contents).unwrap();
    f.close().await.unwrap();
    assert_eq!(host.is_running(), Ok(false));
    assert!(!f.record.exists() && f.entry.session.host_tabs.lock().unwrap().is_empty());
}

/// No record can stand in for a runtime that failed to learn its peer.
/// A valid listener at the recorded address must stay untouched.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn closing_an_unreadable_tab_requires_an_adopted_process() {
    let f = ClosingTab::scopeless().await;
    let peer = start_test_host_at(&f.socket, f.tag(false).encode().unwrap(), false);
    let unnamed = HostTerminal::unnamed_for_test(crate::hosts::Unavailability::Busy);
    assert!(!unnamed.is_startup_placeholder() && unnamed.adopted_process().is_none());
    f.entry.session.host_tabs.lock().unwrap()[0].host = unnamed;
    assert!(runs(peer.child_pid()));
    let refused = f.close().await.unwrap_err();
    assert_eq!(refused.kind, ErrorKind::Conflict);
    assert!(
        refused.message.contains("can't be read")
            && refused.message.contains("keep trying to reconnect")
            && refused.message.contains("close the tab again")
            && !refused.message.contains("deleting"),
        "{refused:?}"
    );
    f.assert_unmarked();
    assert_eq!(peer.connections(), 0);
    assert!(runs(peer.child_pid()));
    peer.close().await;
}

/// After the first sweep an aborted runtime can leave a retry mark
/// but no host identity. The mark cannot authorize a fresh connection
/// to the session's agent in place of that tab (R-W9XEF).
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn closing_an_unreadable_tab_on_retry_spares_a_replacement() {
    let f = ClosingTab::scopeless().await;
    let peer = start_test_host_at(&f.socket, agent_tag(&f.id), false);
    {
        let mut tabs = f.entry.session.host_tabs.lock().unwrap();
        tabs[0].host = HostTerminal::unnamed_at_for_test(
            &f.socket,
            crate::hosts::Unavailability::ShutdownUnconfirmed,
        );
        tabs[0].end_failed = true;
        tabs[0].retry_at = Some(tokio::time::Instant::now());
    }
    assert!(f.tab().reap_due() && runs(peer.child_pid()));
    let refused = f.reap().await.unwrap_err();
    assert!(
        refused.message.contains("process is unknown"),
        "{refused:?}"
    );
    assert_eq!(peer.connections(), 0);
    assert!(!peer.shutdown_seen() && runs(peer.child_pid()));
    assert!(f.record.exists() && f.tab().end_failed && !f.tab().host_ended);
    peer.close().await;
}

/// Losing a runtime changes neither which process was adopted nor
/// which child it pinned. The reap cannot act on the loss alone. A
/// failed first sweep still needs a user's second click, and only that
/// click may kill the unmarked child and original host (R-KQHJK).
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn closing_an_unreadable_tab_sweeps_the_pinned_child_and_spares_a_replacement() {
    use std::sync::atomic::AtomicBool;
    let fail = AtomicBool::new(true);
    let pinned = Arc::new(std::sync::OnceLock::<crate::hosts::HostProcess>::new());
    let child_at_end = Arc::clone(&pinned);
    let f = ClosingTab::new(
        crate::scope::ScopeManager::disabled(),
        FaultHooks {
            // Ending the host could itself kill the child by hangup. Check
            // the effect of the sweep while the host is still there.
            tab_host_end_fault: Some(Arc::new(move || {
                assert_eq!(child_at_end.get().unwrap().is_running(), Ok(false));
                Ok(())
            })),
            tab_close_sweep_fault: Some(Arc::new(move |_| {
                if fail.swap(false, Ordering::SeqCst) {
                    Err("injected sweep failure".into())
                } else {
                    Ok(())
                }
            })),
            ..Default::default()
        },
    )
    .await;
    let (adopted, child) = f.start(Some(false)).await;
    pinned.set(child).unwrap();
    let _guard = KillHostOnDrop(adopted);
    let terminal = HostTerminal::adopt(
        &f.socket,
        crate::hosts::Adoption::Fresh,
        test_host_options(None),
    )
    .await
    .unwrap();
    assert_eq!(terminal.adopted_process(), Some(adopted));
    terminal.abort();
    let lost = terminal.unavailable_again(
        crate::hosts::Unavailability::Unidentified("replaced".into()),
        None,
    );
    assert_eq!(
        lost.leftover_child_root().unwrap(),
        Some((child.pid, child.start))
    );
    {
        let mut tabs = f.entry.session.host_tabs.lock().unwrap();
        tabs[0].created_ns = 42;
        tabs[0].host = lost;
    }
    std::fs::remove_file(&f.socket).unwrap();
    let replacement = start_test_host_at(&f.socket, f.tag(false).encode().unwrap(), false);
    assert!(runs(replacement.child_pid()));
    assert!(!f.tab().reap_due());
    f.reap()
        .await
        .expect_err("the reap must skip an unavailable tab");
    let refused = f.close().await.unwrap_err();
    assert!(
        refused.message.contains("Try closing the tab again")
            && !refused.message.contains("keep trying"),
        "{refused:?}"
    );
    f.assert_unmarked();
    assert_eq!(child.is_running(), Ok(true));
    assert_eq!(adopted.is_running(), Ok(true));
    f.close().await.unwrap();
    assert_eq!(child.is_running(), Ok(false));
    assert_eq!(adopted.is_running(), Ok(false));
    // Socket cleanup may probe the listener without sending Hello.
    assert!(f.socket.exists());
    assert!(runs(replacement.child_pid()) && !replacement.shutdown_seen());
    assert!(!f.record.exists());
    replacement.close().await;
}

/// Hide the entire listing without losing records. A file at the directory
/// path fails even for a test running as root. Restoring it models a repair
/// while the same supervisor is still serving requests.
pub(super) async fn hide_launch_folder(state: &StateDir, sup: &Supervisor) -> impl FnOnce() {
    let dir = state.path().join("launch");
    let saved = state.path().join("saved-launch");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::rename(&dir, &saved).unwrap();
    std::fs::write(&dir, b"").unwrap();
    // Fail the listing after startup has secured the private directory.
    // A file there before that separate check would prevent startup itself.
    assert!(sup.sessions.lock().await.is_empty());
    let (sessions, _) =
        Supervisor::reload_sessions(state.path(), &sup.store, &scopeless_seams(), true)
            .await
            .unwrap();
    *sup.sessions.lock().await = sessions;
    let _adoption = sup.host_adoption.lock().await;
    let (again, _, _) = sup.reload_for_serve().await.unwrap();
    let mut first = sup.sessions.lock().await;
    for (id, entry) in &again {
        assert_eq!(entry.run.recovery, first[id].run.recovery);
        assert_eq!(
            crate::service::status::entry_info(entry).tracking_skip,
            crate::service::status::entry_info(&first[id]).tracking_skip
        );
        assert!(
            entry
                .session
                .unread_tabs
                .load(std::sync::atomic::Ordering::Acquire)
        );
        assert_eq!(entry.terminal, first[id].terminal);
    }
    *first = again;
    move || {
        std::fs::remove_file(&dir).unwrap();
        std::fs::rename(saved, dir).unwrap();
    }
}

/// A failed listing must not leave a superseded host running. The confirmed
/// address alone proves which host Restart replaced (R-SC37A).
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn a_superseded_host_ends_even_when_launch_records_cannot_be_listed() {
    use crate::hosts;
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    // The sweep can signal the peer. Give the old host its own process
    // so that fallback can never target the test runner.
    let socket = socket_in_state(&state);
    let name = hosts::HostName::parse(socket.file_name().unwrap().to_str().unwrap()).unwrap();
    let child = hosts::ChildSpec {
        argv: vec!["/bin/sleep".into(), "600".into()],
        cwd: state.path().into(),
        env: Vec::new(),
        size: terminal_host::protocol::Size { cols: 80, rows: 24 },
        journal_cap: hosts::DEFAULT_JOURNAL_CAP,
        initial_snapshot: None,
    };
    let tag = hosts::HostTag {
        session_id: "s1".into(),
        created_ns: 1,
        role: hosts::HostRole::Agent {
            generation: 0,
            agent_instance: None,
        },
    };
    hosts::start_host(
        &hosts::test_program::unit_test_host_program(),
        state.path(),
        name,
        child,
        &tag,
    )
    .unwrap()
    .finish()
    .await
    .unwrap();
    let conn = hosts::HostConnection::connect(&socket).await.unwrap();
    let process = conn.peer().unwrap();
    let _guard = KillHostOnDrop(process);
    drop(conn);
    let (current, _) = discoverable_host(
        &state,
        "s1",
        TestHostSpec {
            tag: agent_tag_at("s1", 1),
            ..TestHostSpec::default()
        },
    );
    let mut row = host_row("s1", current.socket());
    row.generation = 1;
    sup.store.insert_session(row, None).await.unwrap();
    assert_eq!(process.is_running(), Ok(true));
    let repair = hide_launch_folder(&state, &sup).await;
    assert_eq!(process.is_running(), Ok(false));
    assert!(!current.shutdown_seen());
    repair();
    end_discoverable(current);
}

/// An inaccessible index cannot prove which backup outcome is current.
/// Keep the terminal placeholder and a provisional refusal until repair, then consult the durable
/// row again, including an Error with no terminal. Both startup reloads
/// must hide any tracking skip until repair confirms the original launch.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn unlisted_launch_records_defer_the_stored_outcome() {
    for index in 0..4 {
        let state = StateDir::new();
        let (_, mut row) = backup_rows(&host_row("s1", &socket_in_state(&state))).remove(index);
        row.launch = named_test_launch();
        let skip = (!row.failed_before_host).then_some(TrackingSkip::HostPolicy);
        row.tracking_skip = skip;
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        sup.store.insert_session(row, None).await.unwrap();
        let before = sup.store.session("s1").await.unwrap().unwrap();
        assert_eq!(before.tracking_skip, skip);
        let repair = hide_launch_folder(&state, &sup).await;
        let entry = sup.sessions.lock().await["s1"].clone();
        let info = crate::service::status::entry_info(&entry);
        assert_eq!(info.tracking_skip, None);
        assert!(
            info.unknown_authoritative && !info.terminal_missing,
            "{info:?}"
        );
        assert_eq!(sup.store.session("s1").await.unwrap().unwrap(), before);
        assert!(!sup.recover_launch_directory().await);
        let mut viewer = GridPeer::connect(&sup).await;
        let reply = viewer.attach(1, 1, "viewer").await;
        assert!(
            matches!(
                reply,
                ControlMsg::Error {
                    kind: ErrorKind::Unavailable,
                    lasting_refusal: false,
                    ..
                }
            ),
            "the launch is still unresolved: {reply:?}"
        );
        repair();
        assert!(sup.recover_launch_directory().await);
        let entry = sup.sessions.lock().await["s1"].clone();
        let info = crate::service::status::entry_info(&entry);
        assert_eq!(info.tracking_skip, skip);
        assert!(info.status.has_ended(), "{index} {info:?}");
        if index == 3 {
            assert!(matches!(
                info.status,
                SessionStatus::Error {
                    agent_ended: false,
                    ..
                }
            ))
        }
    }
}

/// A running terminal is safe to keep only when no newer host answered.
/// Repair must find the later launch without a restart and leave the
/// older host alone, since the retry has no startup cleanup authority.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn launch_directory_recovery_moves_only_the_unknown_terminal() {
    let state = StateDir::new();
    let (own, _) = discoverable_host(&state, "s1", TestHostSpec::default());
    let (other, _) = discoverable_host(&state, "s2", TestHostSpec::default());
    let (later, _) = discoverable_host(
        &state,
        "s1",
        TestHostSpec {
            tag: agent_tag_at("s1", 1),
            ..TestHostSpec::default()
        },
    );
    let sup = Supervisor::new_with_seams(
        state.path(),
        long_lived_launcher(&state),
        SupervisorTimeouts::default(),
        scopeless_seams(),
    )
    .await
    .unwrap();
    for (id, host) in [("s1", &own), ("s2", &other)] {
        sup.store
            .insert_session(host_row(id, host.socket()), None)
            .await
            .unwrap();
    }
    record_s1_at(&state, 1, later.socket(), ended_starter());
    let tag = crate::hosts::HostTag {
        session_id: "s2".into(),
        created_ns: 42,
        role: crate::hosts::HostRole::Tab {
            number: std::num::NonZeroU32::new(7),
            tab_id: "t1".into(),
            scoped: false,
        },
    }
    .encode()
    .unwrap();
    let (tab, name) = discoverable_host(
        &state,
        "s2",
        TestHostSpec {
            tag,
            ..TestHostSpec::default()
        },
    );
    let record = super::super::host_launch::LaunchHostRecord {
        socket: crate::hosts::HostName::parse(&name).unwrap(),
        starter: ended_starter(),
    };
    std::fs::write(
        crate::launch::tab_host_record_path(state.path(), "s2", "t1"),
        record.encode(),
    )
    .unwrap();
    let repair = hide_launch_folder(&state, &sup).await;
    let kept = sup.sessions.lock().await["s2"].clone();
    assert!(crate::service::status::entry_info(&kept).has_provisional_unknown_status());
    let terminal = kept.terminal.as_ref().unwrap();
    assert!(matches!(terminal.liveness(), Liveness::Running { .. }));
    assert!(sup.session_tabs(&kept).is_empty());
    assert!(
        crate::service::status::entry_info(&sup.sessions.lock().await["s1"]).unknown_authoritative
    );
    let guarded = || {
        control_reply(
            &sup,
            ControlMsg::StopSession {
                expected_agent: farhelm_proto::AgentTarget::Exact(None),
                req_id: 1,
                session_id: "s2".into(),
                failed_run: None,
                refuse_if_tabs_open: true,
                refuse_if_agent_running: false,
                refuse_if_working: false,
            },
        )
    };
    assert!(
        matches!(guarded().await, ControlMsg::Error { kind: ErrorKind::Conflict, message, .. }
            if message.contains("folder of past launches")
                && message.contains("Nothing in this session was stopped.")
                && message.contains("Once the folder can be read, check its tabs before trying again"))
    );
    assert!(runs(other.child_pid()));
    let mut schedule = super::super::host_handover::ReadoptSchedule::default();
    let due = sup
        .readopt_pass(&mut schedule)
        .await
        .expect("incomplete listing gets a retry");
    assert!(due > tokio::time::Instant::now());
    repair();
    // The live session leaves the map with its terminal still connected.
    let restart = sup.lifecycle_locks.claim("s2").await;
    sup.sessions.lock().await.remove("s2");
    // The other session's launch must wait until the gap closes.
    sup.restarting_rows.lock().unwrap().insert(
        "s2".into(),
        crate::service::listing::RestartRow {
            info: kept.info.clone(),
            activity: Arc::clone(&kept.run.activity),
            old_socket: terminal.socket().file_name().map(ToOwned::to_owned),
        },
    );
    schedule.make_directory_due();
    assert!(sup.readopt_pass(&mut schedule).await.is_some());
    assert!(sup.session_tabs(&kept).is_empty());
    assert_eq!(
        sup.store.session("s1").await.unwrap().unwrap().generation,
        0
    );
    assert!(matches!(terminal.liveness(), Liveness::Running { .. }));
    sup.restarting_rows.lock().unwrap().remove("s2");
    sup.sessions.lock().await.insert("s2".into(), kept.clone());
    drop(restart);
    // The old shell remains hidden. The exit is real evidence for the
    // agent, but must not make the whole session look safe to uninstall.
    let dir = state.path().join("launch");
    // Deny listing but keep lookup by name. A second fault reading the
    // launch sentinel would rightly defer the ticker's durable write.
    use std::os::unix::fs::PermissionsExt;
    let permissions = std::fs::metadata(&dir).unwrap().permissions();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o300)).unwrap();
    other.exit(7);
    wait_for(terminal, "kept terminal exit", |host| {
        matches!(host.liveness(), Liveness::Exited { .. })
    })
    .await;
    crate::service::ticker::observe_for_test(&sup).await;
    assert!(matches!(
        sup.store.session("s2").await.unwrap().unwrap().outcome,
        LastOutcome::Exited {
            exit_code: Some(7),
            ..
        }
    ));
    assert!(crate::service::status::entry_info(&kept).unknown_authoritative);
    std::fs::set_permissions(&dir, permissions).unwrap();
    let busy = sup.lifecycle_locks.claim("s1").await;
    schedule.make_directory_due();
    assert!(sup.readopt_pass(&mut schedule).await.is_some());
    assert_eq!(sup.session_tabs(&kept).len(), 1);
    assert_eq!(
        crate::service::status::entry_info(&kept).status,
        SessionStatus::Exited { exit_code: Some(7) }
    );
    assert!(
        matches!(guarded().await,ControlMsg::Error{kind:ErrorKind::Conflict,message,..} if message.contains("terminal tabs open"))
    );
    let held = kept.session.host_tabs.lock().unwrap()[0].host.clone();
    drop(busy);
    schedule.make_directory_due();
    assert!(sup.readopt_pass(&mut schedule).await.is_none());
    let moved = sup.sessions.lock().await["s1"].clone();
    assert_eq!(moved.generation, 1);
    assert_eq!(moved.terminal.as_ref().unwrap().socket(), later.socket());
    assert_eq!(sup.sessions.lock().await["s2"].terminal, kept.terminal);
    assert_eq!(kept.session.host_tabs.lock().unwrap()[0].host, held);
    assert!(runs(own.child_pid()) && runs(tab.child_pid()));
    for host in [own, other, later, tab] {
        end_discoverable(host)
    }
}

/// Stop may close a tab opened after startup even though the old tabs
/// remain unaccounted for. Keep the exit durable but out of the ended
/// list until recovery can check for those other shells.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn unread_tabs_keep_a_stopped_agent_unknown_until_checked() {
    use crate::service::status::entry_info;
    let state = StateDir::new();
    let sup = Supervisor::new_with_seams(
        state.path(),
        long_lived_launcher(&state),
        SupervisorTimeouts::default(),
        scopeless_seams(),
    )
    .await
    .unwrap();
    let id = sup
        .create_session_without_overrides(
            state.path().to_str().unwrap(),
            "agent",
            None,
            80,
            24,
            None,
        )
        .await
        .unwrap()
        .id;
    let entry = sup.sessions.lock().await[&id].clone();
    // Model the interval after the folder is repaired but before the
    // next retry. A fresh open can now write a record.
    let blocker = sup.host_adoption.lock().await;
    entry
        .session
        .unread_tabs
        .store(true, std::sync::atomic::Ordering::Release);
    let tab = sup.open_tab(&id).await.unwrap();
    let reply = control_reply(
        &sup,
        ControlMsg::StopSession {
            expected_agent: farhelm_proto::AgentTarget::Exact(None),
            req_id: 2,
            session_id: id.clone(),
            failed_run: None,
            refuse_if_tabs_open: false,
            refuse_if_agent_running: false,
            refuse_if_working: false,
        },
    )
    .await;
    assert!(
        matches!(&reply,ControlMsg::SessionStopped{notice:Some(message),..} if message=="The session stopped, but Farhelm couldn't read this host's folder of past launches to check for other open terminal tabs. Any unchecked tabs may still be running."),
        "{reply:?}"
    );
    assert!(!crate::launch::tab_host_record_path(state.path(), &id, &tab.id).exists());
    assert!(matches!(
        sup.store.session(&id).await.unwrap().unwrap().outcome,
        LastOutcome::Exited { .. }
    ));
    assert!(entry_info(&entry).unknown_authoritative);
    drop(blocker);
    assert!(sup.recover_launch_directory().await);
    assert!(entry_info(&entry).status.has_ended());
    assert!(entry_info(&entry).tabs.is_empty());
}

/// A repair cannot start another runtime after the stop checkpoint has
/// gathered the hosts it owns. The next supervisor must find the original
/// launch and its host still intact.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn launch_directory_recovery_leaves_a_repaired_host_after_stop() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    let (later, _) = discoverable_host(
        &state,
        "s1",
        TestHostSpec {
            tag: agent_tag_at("s1", 1),
            ..TestHostSpec::default()
        },
    );
    record_s1_at(&state, 1, later.socket(), ended_starter());
    sup.store
        .insert_session(host_row("s1", &socket_in_state(&state)), None)
        .await
        .unwrap();
    let repair = hide_launch_folder(&state, &sup).await;
    let before = sup.sessions.lock().await["s1"].clone();
    sup.checkpoint_hosts_for_exit(Duration::from_secs(2)).await;
    repair();
    assert!(!sup.recover_launch_directory().await);
    assert!(Arc::ptr_eq(&before, &sup.sessions.lock().await["s1"]));
    assert!(runs(later.child_pid()));
    end_discoverable(later);
}

/// A tab opened after the repair belongs to a running session even if
/// other rows recover first. Work on another session must not detach it,
/// duplicate it on the next pass, or resurrect a tab closed meanwhile.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn unread_tabs_preserve_opens_and_closes_across_busy_retries() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_seams(
        state.path(),
        long_lived_launcher(&state),
        SupervisorTimeouts::default(),
        scopeless_seams(),
    )
    .await
    .unwrap();
    let mut ids = Vec::new();
    for _ in 0..2 {
        ids.push(
            sup.create_session_without_overrides(
                state.path().to_str().unwrap(),
                "agent",
                None,
                80,
                24,
                None,
            )
            .await
            .unwrap()
            .id,
        );
    }
    let id = &ids[0];
    let entry = sup.sessions.lock().await[id].clone();
    let tab = sup.open_tab(id).await.unwrap();
    let closed = sup.open_tab(id).await.unwrap();
    let kept = entry.session.host_tabs.lock().unwrap()[0].host.clone();
    // These are new, known tabs. Force the same outstanding tab-only
    // retry a kept session has before its first successful listing.
    let busy = sup.lifecycle_locks.claim(id).await;
    for entry in sup.sessions.lock().await.values() {
        entry
            .session
            .unread_tabs
            .store(true, std::sync::atomic::Ordering::Release);
    }
    assert!(!sup.recover_launch_directory().await);
    assert!(!sup.sessions.lock().await[&ids[1]].needs_launch_directory());
    assert!(entry.needs_launch_directory());
    drop(busy);
    sup.close_tab(id, &closed.id).await.unwrap();
    assert!(sup.recover_launch_directory().await);
    let tabs = super::super::host_tabs::host_tabs_of(&entry.session.host_tabs);
    assert_eq!(tabs.len(), 1);
    assert_eq!(tabs[0].tab_id, tab.id);
    assert_eq!(tabs[0].host, kept);
    assert!(matches!(kept.liveness(), Liveness::Running { .. }));
    sup.close_tab(id, &tab.id).await.unwrap();
    for id in ids {
        let reply = control_reply(
            &sup,
            ControlMsg::StopSession {
                expected_agent: farhelm_proto::AgentTarget::Exact(None),
                req_id: 3,
                session_id: id,
                failed_run: None,
                refuse_if_tabs_open: true,
                refuse_if_agent_running: false,
                refuse_if_working: false,
            },
        )
        .await;
        assert!(
            matches!(reply, ControlMsg::SessionStopped { notice: None, .. }),
            "{reply:?}"
        );
    }
}

/// A supervisor that missed boot identity must not turn a pre-reboot
/// running row into a durable exit just because launch records came back.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn launch_directory_recovery_respects_read_only_boot_classification() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    let row = host_row("s1", &socket_in_state(&state));
    sup.store.insert_session(row, None).await.unwrap();
    let repair = hide_launch_folder(&state, &sup).await;
    sup.may_record
        .store(false, std::sync::atomic::Ordering::SeqCst);
    repair();
    assert!(sup.recover_launch_directory().await);
    assert_eq!(
        sup.store.session("s1").await.unwrap().unwrap().outcome,
        LastOutcome::Running
    );
}
