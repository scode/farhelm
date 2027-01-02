//! A lost agent can still be running. Exercise Replace through the supervisor
//! with real hosts and check the processes separately from the session row.

use super::super::relaunch::ReplaceFailure;
use super::super::replace::{Consent, NeedsUnknownConsent};
use super::direct_agents::{
    HeldStopped, KillProcess, direct_row, published_runtime, write_agent_launch_record,
    write_terminal_launch_record,
};
use super::host_terminals::{ended_starter, host_row, poll_until, store_row, wait_for};
use super::replace::{
    Surface,
    Surface::{Chat, Terminal},
    agent, create, fresh, launch, listed, request, supervisor,
};
use super::*;
use crate::direct_agent::runtime::tests::{
    agent_host_ended, agent_host_in, agent_host_info, agent_host_tagged_with, tagged_agent_host,
    until, until_host_info,
};
use crate::direct_agent::runtime::{Link, Stopped};
use crate::hosts::{self, HostConnection, HostProcess, HostTag};

const FUTURE_TAG: &[u8] = b"FHTG\xff\xff";
const FUTURE_HISTORY: &[u8] = b"FHDA\xff\xfffrom the future";

/// Even permission to stop work must leave the launch alone. The
/// refusal tells the caller which additional question to ask.
async fn refuse_limited_consent(sup: &Arc<Supervisor>, id: &str) {
    let before = sup.store.session(id).await.unwrap().unwrap();
    for consent in [Consent::Ended, Consent::Idle, Consent::Always] {
        let mut attempt = request(sup, id, Terminal).await;
        attempt.consent = consent;
        attempt.allow_unknown = false;
        let err = sup.replace_agent(attempt).await.unwrap_err();
        assert!(
            matches!(&err, ReplaceFailure::Refused(reason) if reason.is::<NeedsUnknownConsent>()),
            "{err:?}"
        );
        assert_eq!(sup.store.session(id).await.unwrap().unwrap(), before);
    }
}

/// The production tag encoder won't write a tag from a future build.
/// Give the real host the same spawn frame directly. A session marker
/// lets the sweep reach the child even without a readable tag.
async fn unreadable_terminal(state: &StateDir, id: &str) -> (PathBuf, HostProcess, HostProcess) {
    use std::io::Write;
    use std::process::{Command, Stdio};
    use terminal_host::protocol::{Size, Spawn, encode_spawn};

    let socket = hosts::free_host_name(state.path())
        .unwrap()
        .socket_in(&hosts::hosts_dir(state.path()));
    let frame = encode_spawn(&Spawn {
        argv: vec![b"/bin/sleep".to_vec(), b"600".to_vec()],
        cwd: state.path().as_os_str().as_encoded_bytes().to_vec(),
        env: [
            crate::launch::SESSION_ID_ENV_VAR,
            crate::launch::AGENT_ID_ENV_VAR,
        ]
        .map(|marker| format!("{marker}={id}").into_bytes())
        .to_vec(),
        size: Size { cols: 80, rows: 24 },
        journal_cap: hosts::DEFAULT_JOURNAL_CAP,
        tag: FUTURE_TAG.to_vec(),
        initial_snapshot: None,
    });
    let mut starter = Command::new(hosts::test_program::unit_test_host_program())
        .args(["internal", "terminal-host", "--socket"])
        .arg(&socket)
        .env_clear()
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    let sent = starter.stdin.take().unwrap().write_all(&frame);
    assert!(starter.wait().unwrap().success());
    sent.unwrap();
    let mut connection = HostConnection::connect(&socket).await.unwrap();
    let info = connection.info().await.unwrap();
    assert!(HostTag::decode(&info.tag).is_err());
    assert!(info.child_exit.is_none());
    (
        socket,
        connection.peer().unwrap(),
        HostProcess::current(info.child_pid).unwrap(),
    )
}

/// A silent terminal still has a verified host process. Replace must
/// end it before starting, even when the new agent fails to start.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_ends_a_silent_terminal() {
    replace_unreadable(Terminal, false).await;
}

/// A future terminal tag gives no root for the sweep. The terminal
/// record and peer still identify the host that has to go.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_ends_a_terminal_with_an_unreadable_tag() {
    replace_unreadable(Terminal, true).await;
}

/// A chat that never completed adoption can still have work running.
/// Ending its silent host needs separate permission.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_ends_a_silent_chat_host() {
    replace_unreadable(Chat, false).await;
}

/// The unreadable host must be gone by the time Replace claims the
/// next launch, whether that start succeeds or gets undone. A later
/// adoption pass must not revive the status of an agent we lost.
async fn replace_unreadable(old: Surface, bad_tag: bool) {
    use std::sync::atomic::{AtomicBool, Ordering};

    for fail in [false, true] {
        let state = StateDir::new();
        let (id, host, child, record) = if bad_tag {
            let id = uuid::Uuid::new_v4().to_string();
            let (socket, host, child) = unreadable_terminal(&state, &id).await;
            let mut row = host_row(&id, &socket);
            row.launch = launch(Terminal);
            row.cwd = state.path().to_str().unwrap().into();
            store_row(&state, row).await;
            let record = write_terminal_launch_record(&state, &id, 0, &socket, ended_starter());
            (id, host, child, record)
        } else {
            let first = supervisor(&state, scopeless_seams()).await;
            let id = create(&first, old).await;
            let entry = first.sessions.lock().await[&id].clone();
            let child = HostProcess::current(agent(&first, &id).await.pid).unwrap();
            let host = match old {
                Terminal => entry.terminal.as_ref().unwrap().adopted_process(),
                Chat => entry.direct.as_ref().unwrap().adopted_process(),
            }
            .unwrap();
            let files = LaunchArtifacts::for_launch(state.path(), &id, entry.generation);
            let record = crate::launch::host_record_path(files.host(), first.boot_tag());
            first.stop_in_order_for_test().await;
            (id, host, child, record)
        };
        let _cleanup = KillProcess(hosts::ProcessRoot {
            pid: child.pid,
            start: child.start,
        });
        let _frozen = if bad_tag {
            None
        } else {
            Some(HeldStopped::stop(host.pid).await)
        };
        let (program, starts) = refusable_host_program(&state);
        let mut seams = scopeless_seams();
        seams.host_program = Some(program);
        // A silent host gives the sweep no root. Its child can still
        // be handling the hangup, so check the host itself at the claim.
        let claimed = Arc::new(AtomicBool::new(false));
        let observed = Arc::clone(&claimed);
        seams.faults.host_restart_fault = Some(Arc::new(move |stage| {
            if stage == HostRestartStage::GenerationClaimed {
                assert_eq!(
                    host.is_running(),
                    Ok(false),
                    "{host:?} still alive at claim"
                );
                observed.store(true, Ordering::Relaxed);
            }
            Ok(())
        }));
        let sup = supervisor(&state, seams).await;
        if old == Chat {
            let runtime = published_runtime(&sup, &id).await;
            until(&runtime, "the frozen host to miss adoption", |s| {
                matches!(s.link, Link::Unavailable { .. })
            })
            .await;
            assert!(runtime.adopted_process().is_none());
        }
        assert_eq!(listed(&sup, &id).await.status, SessionStatus::Unknown);
        refuse_limited_consent(&sup, &id).await;
        assert!(record.exists());
        assert_eq!(host.is_running(), Ok(true));
        assert_eq!(child.is_running(), Ok(true));

        let before = sup.store.session(&id).await.unwrap().unwrap();
        if fail {
            starts.refuse();
        }
        let result = sup.replace_agent(request(&sup, &id, old).await).await;
        assert!(
            claimed.load(Ordering::Relaxed),
            "no launch claimed: {result:?}"
        );
        assert_eq!(host.is_running(), Ok(false), "{result:?}");
        poll_until("the unreadable host's agent to end", || {
            child.is_running() == Ok(false)
        })
        .await;
        assert!(!record.exists(), "{result:?}");
        if fail {
            assert!(
                matches!(result, Err(ReplaceFailure::Restored(_))),
                "{result:?}"
            );
            let restored = sup.store.session(&id).await.unwrap().unwrap();
            assert_eq!(restored.agent_instance, before.agent_instance);
            assert_eq!(restored.generation, before.generation + 2);
            assert_eq!(restored.launch, before.launch);
            let mut schedule = super::super::host_handover::ReadoptSchedule::default();
            let due = sup.readopt_pass(&mut schedule).await;
            // sleep-ok: observe the restored listing well past the first readoption delay.
            tokio::time::sleep(Duration::from_secs(3)).await;
            sup.readopt_pass(&mut schedule).await;
            sup.reconcile_for_test().await;
            let shown = listed(&sup, &id).await;
            assert_eq!(shown.status, SessionStatus::Unknown);
            assert!(shown.unknown_authoritative);
            assert!(due.is_none(), "scheduled a retry of a host already ended");
            std::fs::remove_file(starts.flag).unwrap();
            sup.replace_agent(request(&sup, &id, old).await)
                .await
                .unwrap();
        } else {
            result.unwrap();
        }
        fresh(&sup, &id, old).await;
    }
}

/// The host tag identifies the agent even though its saved chat can't
/// be read. On a failed shutdown the record is the only way to find
/// this host again. A retry must finish that work before starting.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn an_unreadable_chat_must_end_before_replacement() {
    use std::sync::atomic::{AtomicBool, Ordering};
    for refuse_once in [false, true] {
        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let socket = agent_host_in(
            state.path(),
            &id,
            1,
            "exec sleep 600",
            FUTURE_HISTORY.to_vec(),
        )
        .await;
        let record = write_agent_launch_record(&state, &id, 1, &socket);
        // A failed Restart left its previous host behind. Nothing
        // holds the connection, so settlement must read the host.
        let mut row = direct_row(&id, 2);
        row.launch_scoped = false;
        row.cwd = state.path().to_str().unwrap().into();
        store_row(&state, row).await;
        let mut seams = scopeless_seams();
        let fail = Arc::new(AtomicBool::new(refuse_once));
        let armed = fail.clone();
        seams.faults.agent_host_shutdown_fault = Some(Arc::new(move || {
            if armed.swap(false, Ordering::SeqCst) {
                Err("injected shutdown failure".into())
            } else {
                Ok(())
            }
        }));
        let sup = supervisor(&state, seams).await;
        assert!(sup.sessions.lock().await[&id].direct.is_none());
        let before = agent_host_info(&socket).await;
        assert!(before.child_exit.is_none());
        assert_eq!(before.checkpoint_seq, 1);
        refuse_limited_consent(&sup, &id).await;
        assert_eq!(agent_host_info(&socket).await, before);
        if refuse_once {
            let err = sup
                .replace_agent(request(&sup, &id, Chat).await)
                .await
                .unwrap_err();
            assert!(matches!(err, ReplaceFailure::Stopped(_)), "{err:?}");
            assert!(!fail.load(Ordering::SeqCst));
            assert_eq!(sup.store.session(&id).await.unwrap().unwrap().generation, 2);
            assert!(record.exists());
            assert_eq!(agent_host_info(&socket).await.host_pid, before.host_pid);
        }
        sup.replace_agent(request(&sup, &id, Chat).await)
            .await
            .unwrap();
        assert!(agent_host_ended(&socket).await);
        assert!(!record.exists());
        fresh(&sup, &id, Chat).await;
    }
}

/// The runtime has given up on a checkpoint after the chat's exit.
/// The saved exit can't license stopping whatever the runtime refused.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_refused_chat_overrides_an_earlier_exit() {
    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let socket = agent_host_in(state.path(), &id, 1, "exit 0", FUTURE_HISTORY.to_vec()).await;
    until_host_info(&socket, "the exit to be recorded", |info| {
        info.child_exit.is_some()
    })
    .await;
    let host = HostProcess::current(agent_host_info(&socket).await.host_pid).unwrap();
    let record = write_agent_launch_record(&state, &id, 1, &socket);
    let mut row = direct_row(&id, 1);
    row.terminal_address = socket.file_name().unwrap().to_str().unwrap().into();
    row.launch_scoped = false;
    row.cwd = state.path().to_str().unwrap().into();
    row.outcome = LastOutcome::Exited {
        exit_code: Some(0),
        annotation: None,
    };
    store_row(&state, row).await;
    let sup = supervisor(&state, scopeless_seams()).await;
    let runtime = published_runtime(&sup, &id).await;
    until(&runtime, "the saved chat to be refused for good", |s| {
        matches!(
            s.link,
            Link::Unavailable {
                stopped: Some(Stopped::NewerCheckpoint),
                ..
            }
        )
    })
    .await;
    assert!(agent_host_info(&socket).await.child_exit.is_some());
    assert!(listed(&sup, &id).await.unknown_authoritative);
    refuse_limited_consent(&sup, &id).await;
    // This failure to read the host isn't a failed run. Even a
    // confirmed request drawn from an unidentified Error must refuse.
    let mut stale = request(&sup, &id, Terminal).await;
    stale.failed_run = Some(farhelm_proto::FailedRun::Unknown);
    let why = farhelm_proto::FailedRun::Unknown.check(None).unwrap_err();
    super::replace_checks::refused(&sup, stale, why).await;
    assert_eq!(host.is_running(), Ok(true));
    sup.replace_agent(request(&sup, &id, Terminal).await)
        .await
        .unwrap();
    assert_eq!(host.is_running(), Ok(false));
    assert!(!record.exists());
    fresh(&sup, &id, Terminal).await;
}

/// A missing checkpoint leaves no identity to compare, even though
/// the launch error still describes a failure. The extra answer must
/// cover that failure at admission and when the runtime closes.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_requires_consent_for_an_unidentified_failure() {
    use farhelm_proto::FailedRun;
    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let socket = agent_host_in(state.path(), &id, 1, "exit 127", None).await;
    let record = write_agent_launch_record(&state, &id, 1, &socket);
    let mut row = direct_row(&id, 1);
    row.terminal_address = socket.file_name().unwrap().to_str().unwrap().into();
    row.launch_scoped = false;
    row.cwd = state.path().to_str().unwrap().into();
    row.outcome = LastOutcome::Error {
        detail: "launch failed".into(),
    };
    store_row(&state, row).await;
    let sup = supervisor(&state, scopeless_seams()).await;
    let runtime = published_runtime(&sup, &id).await;
    until(&runtime, "missing checkpoint", |s| {
        s.stopped_for_good() == Some(Stopped::MissingCheckpoint)
    })
    .await;
    let mut req = request(&sup, &id, Terminal).await;
    req.failed_run = listed(&sup, &id).await.failed_run_guard();
    assert_eq!(req.failed_run, Some(FailedRun::Unknown));
    req.allow_unknown = false;
    let err = sup.replace_agent(req.clone()).await.unwrap_err();
    assert!(
        matches!(&err, ReplaceFailure::Refused(reason) if reason.is::<NeedsUnknownConsent>()),
        "{err:?}"
    );
    assert!(!runtime.is_closed());
    assert!(record.exists());
    req.allow_unknown = true;
    sup.replace_agent(req).await.unwrap();
    assert!(!record.exists());
    fresh(&sup, &id, Terminal).await;
}

/// A lost socket and a refused tag say different things. Once the
/// runtime establishes that the host died, Replace can start clean.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_after_a_chat_host_dies() {
    let state = StateDir::new();
    let sup = supervisor(&state, scopeless_seams()).await;
    let id = create(&sup, Chat).await;
    let runtime = published_runtime(&sup, &id).await;
    let root = KillProcess(agent(&sup, &id).await);
    let host = runtime.adopted_process().unwrap();
    assert_eq!(host.is_running(), Ok(true));
    // SAFETY: the fixture just checked the pinned identity of its own host.
    assert_eq!(
        unsafe { libc::kill(host.pid.try_into().unwrap(), libc::SIGKILL) },
        0
    );
    until(&runtime, "the host to be gone", |s| s.link == Link::Gone).await;
    sup.replace_agent(request(&sup, &id, Chat).await)
        .await
        .unwrap();
    assert_eq!(root.0.recheck(), Ok(None));
    fresh(&sup, &id, Chat).await;
}

/// Return the original tab runtime after the shell has written a
/// greeting. After a refusal, a fresh reply on this same connection
/// distinguishes an untouched tab from one that reconnected.
async fn tab(sup: &Arc<Supervisor>, id: &str) -> (TabInfo, hosts::HostTerminal) {
    let tab = sup.open_tab(id).await.unwrap();
    let shell = sup.tab_host_for_test(id, &tab.id).await.unwrap();
    wait_for(&shell, "the tab shell", |h| {
        h.screen_tail(1024).contains("tab-")
    })
    .await;
    assert_eq!(shell.reconnects(), 0);
    (tab, shell)
}

/// Check the old launch on disk too. A new launch that was undone
/// changes the generation even though the same settings are back.
async fn refuse_always(sup: &Arc<Supervisor>, id: &str) -> String {
    let before = sup.store.session(id).await.unwrap().unwrap();
    let err = sup
        .replace_agent(request(sup, id, Terminal).await)
        .await
        .unwrap_err();
    assert!(matches!(err, ReplaceFailure::Refused(_)), "{err:?}");
    assert_eq!(sup.store.session(id).await.unwrap().unwrap(), before);
    err.to_string()
}

/// Even a successful probe displaces the current connection. Freeze
/// the tab as well to catch the more destructive case of treating its
/// silence as permission to signal the agent's host.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_record_naming_a_held_terminal_refuses_before_contact() {
    for old in [Terminal, Chat] {
        let state = StateDir::new();
        let sup = supervisor(&state, scopeless_seams()).await;
        let id = create(&sup, old).await;
        let root = agent(&sup, &id).await;
        let (_, shell) = tab(&sup, &id).await;
        let neighbor = create(&sup, Terminal).await;
        let other = sup.agent_host_for_test(&neighbor).await.unwrap();
        for (held, freeze) in [(&shell, false), (&shell, true), (&other, false)] {
            let child = held.live_root().unwrap().unwrap();
            let host = held.adopted_process().unwrap();
            let frozen = if freeze {
                Some(HeldStopped::stop(host.pid).await)
            } else {
                None
            };
            let record =
                write_terminal_launch_record(&state, &id, 7, held.socket(), ended_starter());
            let why = refuse_always(&sup, &id).await;
            assert!(record.is_file(), "{why}");
            assert_eq!(host.is_running(), Ok(true));
            assert_eq!(child.recheck(), Ok(Some(child)));
            assert_eq!(root.recheck(), Ok(Some(root)));
            drop(frozen);
            let mut size = held.size();
            size.cols += 1;
            held.resize(size).unwrap();
            wait_for(held, "the original connection to apply a resize", |h| {
                h.size() == size
            })
            .await;
            assert_eq!(held.reconnects(), 0, "{why}");
            std::fs::remove_file(record).unwrap();
        }
    }
}

/// A frozen tab and a damaged tab record belong to the shell. Neither
/// should force the user to close it to replace an agent.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_leaves_a_frozen_tab_and_a_damaged_tab_record_alone() {
    let state = StateDir::new();
    let sup = supervisor(&state, scopeless_seams()).await;
    let id = create(&sup, Terminal).await;
    let (first, shell) = tab(&sup, &id).await;
    let (second, damaged) = tab(&sup, &id).await;
    let host = shell.adopted_process().unwrap();
    let frozen = HeldStopped::stop(host.pid).await;
    let record = crate::launch::host_record_path(
        &crate::launch::tab_host_record_path(state.path(), &id, &second.id),
        sup.boot_tag(),
    );
    assert!(record.is_file());
    std::fs::write(&record, "damaged").unwrap();
    let reply = sup
        .replace_agent(request(&sup, &id, Chat).await)
        .await
        .unwrap();
    assert!(reply.tabs.contains(&first) && reply.tabs.contains(&second));
    assert_eq!(host.is_running(), Ok(true));
    assert_eq!(std::fs::read(record).unwrap(), b"damaged");
    drop(frozen);
    for terminal in [shell, damaged] {
        let pid = terminal.live_root().unwrap().unwrap().pid;
        terminal.send_input(b"after\r").await.unwrap();
        wait_for(&terminal, "the original shell after Replace", |h| {
            h.screen_tail(1024).contains(&format!("tab-{pid}-after"))
        })
        .await;
        assert_eq!(terminal.reconnects(), 0);
    }
}

/// A launch record can point at a healthy host belonging to someone
/// else. A tag the supervisor can't read on a chat is equally unsafe.
/// Neither the agent nor a tab may be stopped while deciding.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_refuses_wrong_or_unverifiable_records_without_stopping_anything() {
    let state = StateDir::new();
    let sup = supervisor(&state, scopeless_seams()).await;
    let id = create(&sup, Terminal).await;
    let old = agent(&sup, &id).await;
    // This shell has a valid tag but no handle in the sessions map.
    // The held-socket check can't protect it.
    let tab_id = uuid::Uuid::new_v4().to_string();
    let (host, child) = super::direct_agents::recorded_shell(&state, &id, &tab_id).await;
    let tab_record = crate::launch::tab_host_record_path(state.path(), &id, &tab_id);
    let socket = super::super::host_launch::read_launch_record(&tab_record)
        .await
        .unwrap()
        .unwrap()
        .socket
        .socket_in(&hosts::hosts_dir(state.path()));
    let record = write_terminal_launch_record(&state, &id, 7, &socket, ended_starter());
    refuse_always(&sup, &id).await;
    assert!(record.is_file());
    assert_eq!(old.recheck(), Ok(Some(old)));
    assert_eq!(host.is_running(), Ok(true));
    assert_eq!(child.is_running(), Ok(true));
    std::fs::remove_file(record).unwrap();

    for socket in [
        tagged_agent_host(state.path(), "another-session", 7).await,
        agent_host_tagged_with(state.path(), FUTURE_TAG.to_vec(), "exec sleep 600", None).await,
    ] {
        let before = agent_host_info(&socket).await;
        assert!(before.child_exit.is_none());
        let record = write_agent_launch_record(&state, &id, 7, &socket);
        refuse_always(&sup, &id).await;
        assert_eq!(agent_host_info(&socket).await, before);
        assert!(record.is_file());
        assert_eq!(old.recheck(), Ok(Some(old)));
        std::fs::remove_file(record).unwrap();
    }

    let record = write_terminal_launch_record(&state, &id, 7, &socket, ended_starter());
    std::fs::write(&record, "damaged").unwrap();
    refuse_always(&sup, &id).await;
    assert_eq!(std::fs::read(&record).unwrap(), b"damaged");
    assert_eq!(old.recheck(), Ok(Some(old)));
    std::fs::remove_file(record).unwrap();
    sup.replace_agent(request(&sup, &id, Terminal).await)
        .await
        .unwrap();
    assert_eq!(old.recheck(), Ok(None));
    assert_eq!(host.is_running(), Ok(true));
    assert_eq!(child.is_running(), Ok(true));
    assert!(tab_record.exists());
}

/// Even unconditional consent requires identifying the process to
/// signal. A socket with no accessible peer and no host process in the
/// process table is still evidence of a potentially live launch.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_silent_host_without_a_known_process_refuses_replace() {
    use std::os::fd::AsRawFd;
    use std::os::unix::net::{UnixListener, UnixStream};
    let state = StateDir::new();
    let sup = supervisor(&state, scopeless_seams()).await;
    let id = create(&sup, Terminal).await;
    let old = agent(&sup, &id).await;
    let (_, shell) = tab(&sup, &id).await;
    let tab_child = shell.live_root().unwrap().unwrap();
    let socket = hosts::free_host_name(state.path())
        .unwrap()
        .socket_in(&hosts::hosts_dir(state.path()));
    let listener = UnixListener::bind(&socket).unwrap();
    // Linux allows one queued connection with a zero backlog. Fill it
    // so the supervisor never gets a process identity from a connection.
    // SAFETY: the listener owns the bound socket throughout listen.
    assert_eq!(unsafe { libc::listen(listener.as_raw_fd(), 0) }, 0);
    let _queued = UnixStream::connect(&socket).unwrap();
    assert!(matches!(
        HostConnection::connect(&socket).await,
        Err(hosts::ConnectError::Unavailable { peer: None, .. })
    ));
    let record = write_terminal_launch_record(&state, &id, 7, &socket, ended_starter());
    refuse_always(&sup, &id).await;
    assert_eq!(old.recheck(), Ok(Some(old)));
    assert_eq!(tab_child.recheck(), Ok(Some(tab_child)));
    assert!(record.exists());
}

/// A chat connection can still reach the right host when its socket
/// name already points to a different one. When settling a later
/// agent's launch, check the tag again after the chat closes. A
/// different peer must survive and prevent the new launch.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_changed_chat_tag_at_shutdown_keeps_the_new_peer_alive() {
    let state = StateDir::new();
    let sup = supervisor(&state, scopeless_seams()).await;
    let id = create(&sup, Chat).await;
    let runtime = published_runtime(&sup, &id).await;
    let old = agent(&sup, &id).await;
    let later =
        super::host_terminals::AgentTerminal::for_session(&state, &id, 7, "different", false).await;
    write_terminal_launch_record(&state, &id, 7, &later.socket, ended_starter());
    assert_eq!(later.host.is_running(), Ok(true));
    let foreign = tagged_agent_host(state.path(), "another-session", 1).await;
    let before = agent_host_info(&foreign).await;
    assert!(before.child_exit.is_none());
    let spare = hosts::free_agent_host_name(state.path())
        .unwrap()
        .socket_in(&hosts::agents_dir(state.path()));
    let attempt = request(&sup, &id, Terminal).await;
    let generation = attempt.expected_generation;
    std::fs::rename(runtime.socket(), &spare).unwrap();
    std::fs::rename(&foreign, runtime.socket()).unwrap();
    assert_eq!(runtime.status().link, Link::Connected);
    let result = sup.replace_agent(attempt).await;
    std::fs::rename(runtime.socket(), &foreign).unwrap();
    std::fs::rename(&spare, runtime.socket()).unwrap();
    assert!(
        matches!(result, Err(ReplaceFailure::Stopped(_))),
        "{result:?}"
    );
    assert_eq!(
        sup.store.session(&id).await.unwrap().unwrap().generation,
        generation
    );
    assert_eq!(old.recheck(), Ok(None));
    assert_eq!(agent_host_info(&foreign).await, before);
    sup.replace_agent(request(&sup, &id, Terminal).await)
        .await
        .unwrap();
    fresh(&sup, &id, Terminal).await;
}

/// Use an unrelated unmarked process so that only the scope can find it.
/// Keep ownership of the child even if the assertion in the test fails.
async fn scoped_sleep(scopes: &crate::scope::ScopeManager, unit: &str) -> tokio::process::Child {
    let prefix = scopes.launch_prefix(unit).await.unwrap().unwrap();
    let mut child = tokio::process::Command::new(&prefix[0])
        .args(&prefix[1..])
        .args(["/bin/sleep", "600"])
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let pid = child.id().unwrap();
    poll_until("the sleeper to join its transient scope", || {
        assert_eq!(child.try_wait().unwrap(), None, "failed to start {unit}");
        // systemd-run joins the scope before it execs sleep. Wait
        // through exec so a wrapper failure cannot pass for a sweep.
        std::fs::read_to_string(format!("/proc/{pid}/comm"))
            .unwrap()
            .trim()
            == "sleep"
            && std::fs::read_to_string(format!("/proc/{pid}/cgroup"))
                .unwrap()
                .contains(unit)
    })
    .await;
    assert!(scopes.exists(unit).await.unwrap(), "{unit} was not loaded");
    child
}

/// A lost terminal can leave processes in its scope after the host
/// dies. Replace must sweep that scope without touching the tab scope
/// even when both contain processes with no session marker.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_sweeps_a_missing_hosts_scope_and_leaves_tab_scopes_alone() {
    // Unit tests disable scopes by default. Probe the manager the
    // supervisor will actually ask to sweep the missing launch.
    let scopes = Arc::new(crate::scope::ScopeManager::for_platform());
    if !scopes.available().await {
        eprintln!(
            "SKIPPED replace_sweeps_a_missing_hosts_scope_and_leaves_tab_scopes_alone: no usable systemd user manager"
        );
        return;
    }
    let state = StateDir::new();
    let seams = SupervisorSeams {
        scopes: scopes.clone(),
        ..host_seams()
    };
    // The matrix shim stands in for the agent itself and skips the
    // launch wrapper. Put both unmarked sleepers in their scopes
    // separately so the only thing tying each to the session is its unit.
    let sup = supervisor(&state, seams).await;
    let id = create(&sup, Chat).await;
    let old = agent(&sup, &id).await;
    let socket = hosts::free_host_name(state.path())
        .unwrap()
        .socket_in(&hosts::hosts_dir(state.path()));
    assert!(!socket.try_exists().unwrap());
    let record = write_terminal_launch_record(&state, &id, 7, &socket, ended_starter());
    let unit = crate::scope::unit_name(&id, 7).unwrap();
    let tab = crate::scope::tab_unit_name(&id, &uuid::Uuid::new_v4().to_string()).unwrap();
    let mut leftover = scoped_sleep(&scopes, &unit).await;
    let mut shell = scoped_sleep(&scopes, &tab).await;
    assert_eq!(leftover.try_wait().unwrap(), None);
    sup.replace_agent(request(&sup, &id, Terminal).await)
        .await
        .unwrap();
    assert_eq!(old.recheck(), Ok(None));
    assert!(!record.exists());
    assert!(leftover.try_wait().unwrap().is_some());
    assert_eq!(shell.try_wait().unwrap(), None);
    shell.kill().await.unwrap();
    fresh(&sup, &id, Terminal).await;
}

/// Probing the other chat before comparing the tags would take over
/// its host. A refusal based on the tag alone would come too late.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_refuses_a_held_chat_before_contact() {
    let state = StateDir::new();
    let sup = supervisor(&state, scopeless_seams()).await;
    let id = create(&sup, Terminal).await;
    let old = agent(&sup, &id).await;
    let neighbor = create(&sup, Chat).await;
    let runtime = published_runtime(&sup, &neighbor).await;
    let child = agent(&sup, &neighbor).await;
    let watch = super::direct_agents::LinkWatch::start(&runtime);
    let record = write_agent_launch_record(&state, &id, 7, runtime.socket());
    refuse_always(&sup, &id).await;
    watch
        .assert_stayed_connected("a record names the neighboring chat")
        .await;
    assert_eq!(old.recheck(), Ok(Some(old)));
    assert_eq!(child.recheck(), Ok(Some(child)));
    assert!(record.exists());
}

/// Even a matching tag can't authorize a connection through an unsafe
/// socket folder. Repairing the permissions must suffice for a retry.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_refused_socket_folder_protects_both_agents() {
    use super::direct_agents::set_agents_mode;
    let state = StateDir::new();
    let sup = supervisor(&state, scopeless_seams()).await;
    let id = create(&sup, Terminal).await;
    let old = agent(&sup, &id).await;
    let socket = tagged_agent_host(state.path(), &id, 7).await;
    let record = write_agent_launch_record(&state, &id, 7, &socket);
    let before = agent_host_info(&socket).await;
    assert!(before.child_exit.is_none());
    set_agents_mode(&state, 0o755);
    assert!(hosts::existing_agents_dir(state.path()).is_err());
    let result = sup.replace_agent(request(&sup, &id, Terminal).await).await;
    set_agents_mode(&state, 0o700);
    assert!(
        matches!(result, Err(ReplaceFailure::Refused(_))),
        "{result:?}"
    );
    assert_eq!(old.recheck(), Ok(Some(old)));
    assert_eq!(agent_host_info(&socket).await, before);
    assert!(record.exists());
    sup.replace_agent(request(&sup, &id, Terminal).await)
        .await
        .unwrap();
    assert!(agent_host_ended(&socket).await);
    assert_eq!(old.recheck(), Ok(None));
}
