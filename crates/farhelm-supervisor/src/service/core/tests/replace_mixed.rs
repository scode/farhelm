//! A restored database can disagree with the agents still running in
//! its sessions. Plant the backup's row and start real hosts independently.
//! No ticker runs, so Replace can be the first to read a host's tag.

use super::super::relaunch::ReplaceFailure;
use super::super::replace::{Consent, Source};
use super::direct_agents::{direct_row, write_agent_launch_record, write_terminal_launch_record};
use super::host_terminals::{
    AgentTerminal, delete_with_force, ended_starter, poll_until, store_row,
};
use super::replace::{PAIRS, Surface, fresh, launch, listed, request, supervisor};
use super::replace_failures::Fault;
use super::*;
use crate::direct_agent::runtime::tests::{
    SH_AGENT, agent_host_in, agent_host_info, launch as checkpoint, until_host_info,
};
use crate::hosts::HostProcess;
use Surface::{Chat, Terminal};

/// Give the saved agent an ID. Even a chat with a legacy tag (no
/// agent ID) at this exact generation belongs to a different agent.
fn backup(state: &StateDir, surface: Surface) -> StoredSession {
    let mut row = direct_row(&uuid::Uuid::new_v4().to_string(), 1);
    row.cwd = state.path().to_str().unwrap().into();
    row.launch = launch(surface);
    row.terminal_kind = match surface {
        Terminal => TerminalKind::Host,
        Chat => TerminalKind::AgentHost,
    };
    row.launch_scoped = false;
    row.agent_instance = Some("saved".into());
    row
}

/// Pin both identities before the supervisor can take the socket.
/// Reconnecting to check liveness would take it away again.
struct Other {
    socket: PathBuf,
    host: HostProcess,
    child: Option<HostProcess>,
    record: PathBuf,
}

impl Other {
    /// A host whose child has exited still answers and holds history.
    /// Wait for the host itself to report that exit before testing refusal.
    async fn start(
        state: &StateDir,
        id: &str,
        surface: Surface,
        generation: i64,
        exited: bool,
    ) -> Self {
        match surface {
            Terminal => {
                let peer = AgentTerminal::for_session(state, id, generation, "other", exited).await;
                Self {
                    record: write_terminal_launch_record(
                        state,
                        id,
                        generation,
                        &peer.socket,
                        ended_starter(),
                    ),
                    socket: peer.socket,
                    host: peer.host,
                    child: peer.child.map(|root| HostProcess {
                        pid: root.pid,
                        start: root.start,
                    }),
                }
            }
            Chat => {
                let script = if exited { "exit 0" } else { SH_AGENT };
                let socket = agent_host_in(
                    state.path(),
                    id,
                    generation,
                    script,
                    checkpoint(Some("private")),
                )
                .await;
                if exited {
                    until_host_info(&socket, "other agent to exit", |info| {
                        info.child_exit.is_some()
                    })
                    .await;
                }
                let info = agent_host_info(&socket).await;
                assert_eq!(info.child_exit.is_some(), exited);
                Self {
                    host: HostProcess::current(info.host_pid).unwrap(),
                    child: (!exited).then(|| HostProcess::current(info.child_pid).unwrap()),
                    record: write_agent_launch_record(state, id, generation, &socket),
                    socket,
                }
            }
        }
    }

    /// A refusal may neither stop the child nor lose the record needed
    /// to find this host on the next request.
    fn untouched(&self) {
        assert_eq!(self.host.is_running(), Ok(true), "{:?}", self.socket);
        if let Some(child) = self.child {
            assert_eq!(child.is_running(), Ok(true), "{child:?}");
        }
        assert!(self.record.exists());
    }

    /// Shutdown can acknowledge just before the host exits. The child
    /// and the record must already be gone when Replace answers.
    async fn ended(&self) {
        if let Some(child) = self.child {
            assert_eq!(child.is_running(), Ok(false), "{child:?}");
        }
        assert!(!self.record.try_exists().unwrap());
        poll_until(&format!("host {:?} to exit", self.host), || {
            self.host.is_running() == Ok(false)
        })
        .await;
    }
}

/// Only the app with separate permission may resolve the conflict.
/// Submit the agent request first so a refusal by the app can't make
/// that request fail merely by marking the launch unconfirmed.
async fn refusals(sup: &Arc<Supervisor>, row: &StoredSession, other: &Other, next: Surface) {
    let req = request(sup, &row.id, next).await;
    for (source, consent) in [
        (Source::Agent, Consent::Always),
        (Source::App, Consent::Ended),
        (Source::App, Consent::Idle),
        (Source::App, Consent::Always),
    ] {
        other.untouched();
        let mut attempt = req.clone();
        attempt.source = source;
        attempt.consent = consent;
        attempt.allow_unknown = source == Source::Agent;
        if source == Source::Agent {
            attempt.approved_cwd = Some(
                std::fs::canonicalize(&row.cwd)
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .into(),
            );
        }
        let error = sup.replace_agent(attempt).await.unwrap_err();
        assert!(
            matches!(error, ReplaceFailure::Refused(_)),
            "{source:?} {consent:?}: {error:?}"
        );
        if source == Source::Agent && matches!(row.outcome, LastOutcome::Exited { .. }) {
            // A missing approval or an unconfirmed launch would refuse
            // before reaching the host. Neither would test its identity.
            assert!(
                error.to_string().to_lowercase().contains("another agent"),
                "{error:?}"
            );
        }
        assert_eq!(
            sup.store.session(&row.id).await.unwrap().as_ref(),
            Some(row)
        );
        other.untouched();
    }
}

/// The supervisor has a saved exit and hasn't read the host yet. At
/// its own terminal's address that means an unavailable handle awaiting
/// re-adoption. Otherwise the saved address names a gone host and the
/// record alone reveals the conflict. Publish the entry directly to
/// keep startup from reading the tag first.
async fn publish_exit(
    sup: &Arc<Supervisor>,
    mut row: StoredSession,
    placeholder: Option<&Path>,
) -> StoredSession {
    row.outcome = LastOutcome::Exited {
        exit_code: Some(3),
        annotation: None,
    };
    row.terminal_address = placeholder
        .map(|socket| socket.file_name().unwrap().to_str().unwrap().to_owned())
        .unwrap_or_else(|| crate::hosts::HostName::random().unwrap().to_string());
    sup.store.insert_session(row.clone(), None).await.unwrap();
    let stored = sup.store.session(&row.id).await.unwrap().unwrap();
    let host = placeholder
        .map(|socket| HostTerminal::unavailable(socket, crate::hosts::Unavailability::Busy, None));
    let mut entry = entry_with(host, stored.outcome.clone());
    entry.info.id = row.id.clone();
    entry.info.title = row.title;
    entry.info.cwd = row.cwd;
    entry.info.launch = row.launch;
    entry.info.agent_kind = entry.info.launch.agent_kind();
    entry.snapshot = IntegrationSnapshot::of(&entry.info.launch);
    entry.generation = row.generation;
    entry.agent_instance = row.agent_instance;
    sup.sessions
        .lock()
        .await
        .insert(row.id.clone(), Arc::new(entry));
    assert_eq!(
        listed(sup, &row.id).await.status,
        SessionStatus::Exited { exit_code: Some(3) }
    );
    stored
}

/// The first terminal is already held when a second claims its launch.
/// A missing confirmation can't let the second host displace the first
/// in the launch record and make either program safe to stop.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_refuses_a_duplicate_after_an_unconfirmed_start() {
    let state = StateDir::new();
    let mut seams = scopeless_seams();
    seams.faults.host_restart_fault = Some(Arc::new(|stage| {
        if stage == HostRestartStage::Confirmation {
            anyhow::bail!("injected confirmation failure");
        }
        Ok(())
    }));
    let sup = supervisor(&state, seams).await;
    let id = super::replace::create(&sup, Terminal).await;
    let failure = sup
        .replace_agent(request(&sup, &id, Terminal).await)
        .await
        .unwrap_err();
    assert!(
        matches!(failure, ReplaceFailure::RunningUnsaved(_)),
        "{failure:?}"
    );
    let entry = super::replace::ready(&sup, &id, Terminal).await;
    let first = super::replace::agent(&sup, &id).await;
    assert_eq!(*entry.run.outcome.lock().unwrap(), LastOutcome::Launching);
    let second = Other::start(&state, &id, Terminal, entry.generation, false).await;
    assert_ne!(entry.terminal.as_ref().unwrap().socket(), second.socket);
    second.untouched();
    super::replace_checks::refused(&sup, request(&sup, &id, Chat).await, "two terminals").await;
    assert_eq!(super::replace::agent(&sup, &id).await, first);
    second.untouched();
}

/// A terminal known only by its placeholder and one found by record
/// can both answer for the same launch. The second came along after
/// startup, so only the two tags read during settlement reveal this.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_compares_the_placeholder_and_recorded_terminal_tags() {
    let state = StateDir::new();
    let row = store_row(&state, backup(&state, Terminal)).await;
    let first = AgentTerminal::for_session(&state, &row.id, 1, "other", false).await;
    let sup = supervisor(&state, scopeless_seams()).await;
    let entry = sup.sessions.lock().await[&row.id].clone();
    assert_eq!(entry.terminal.as_ref().unwrap().socket(), first.socket);
    assert!(!entry.has_duplicate_terminals());
    let second = Other::start(&state, &row.id, Terminal, 1, false).await;
    assert_ne!(first.socket, second.socket);
    first.assert_running(true);
    second.untouched();
    super::replace_checks::refused(&sup, request(&sup, &row.id, Chat).await, "two terminals").await;
    first.assert_running(true);
    second.untouched();
}

/// A lost runtime doesn't erase a recorded exit. A matching live
/// host rediscovered at that launch is a verified leftover, so even
/// an ended-only request must sweep its child before starting.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_ends_a_verified_run_after_losing_its_runtime() {
    for surface in [Terminal, Chat] {
        let state = StateDir::new();
        let sup = supervisor(&state, scopeless_seams()).await;
        let mut row = backup(&state, surface);
        row.agent_instance = (surface == Terminal).then(|| "other".into());
        let other = Other::start(&state, &row.id, surface, row.generation, false).await;
        let placeholder = (surface == Terminal).then_some(other.socket.as_path());
        let row = publish_exit(&sup, row, placeholder).await;
        other.untouched();
        let mut req = request(&sup, &row.id, Terminal).await;
        req.consent = Consent::Ended;
        req.allow_unknown = false;
        sup.replace_agent(req).await.unwrap();
        other.ended().await;
        fresh(&sup, &row.id, Terminal).await;
    }
}

/// An exited listing doesn't authorize displacing a different agent,
/// even when that agent has exited too. Run the checks before startup
/// or re-adoption has a chance to discover the mismatch.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_checks_whose_agent_it_finds_during_settlement() {
    for (saved, found) in PAIRS {
        for generation in [1, 2] {
            for exited in [false, true] {
                let state = StateDir::new();
                let sup = supervisor(&state, scopeless_seams()).await;
                let row = backup(&state, saved);
                let other = Other::start(&state, &row.id, found, generation, exited).await;
                let placeholder = (generation == 1 && saved == Terminal && found == Terminal)
                    .then_some(other.socket.as_path());
                let row = publish_exit(&sup, row, placeholder).await;
                refusals(&sup, &row, &other, found).await;
                sup.replace_agent(request(&sup, &row.id, found).await)
                    .await
                    .unwrap();
                other.ended().await;
                fresh(&sup, &row.id, found).await;
            }
        }
    }
}

/// An undo can't make the backup's exit trustworthy again. Test both
/// discovery at startup and first discovery by the failing Replace.
/// In particular a terminal session with only a later chat has no
/// terminal socket to put in a placeholder. Retry must still work.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_failed_replace_leaves_another_agents_session_unknown_and_retryable() {
    for (saved, found) in PAIRS {
        for at_startup in [true, false] {
            let state = StateDir::new();
            let row = backup(&state, saved);
            let other = Other::start(&state, &row.id, found, 2, false).await;
            let seams = Fault::Restored.seams(&state);
            let sup = if at_startup {
                let stored = store_row(&state, row.clone()).await;
                let sup = supervisor(&state, seams).await;
                let shown = listed(&sup, &row.id).await;
                assert_eq!(shown.status, SessionStatus::Unknown);
                assert!(shown.unknown_authoritative);
                refusals(&sup, &stored, &other, found).await;
                sup
            } else {
                let sup = supervisor(&state, seams).await;
                publish_exit(&sup, row.clone(), None).await;
                sup
            };
            other.untouched();
            Fault::Restored
                .fail(&sup, request(&sup, &row.id, found).await)
                .await;
            other.ended().await;
            let restored = sup.store.session(&row.id).await.unwrap().unwrap();
            assert_eq!(restored.agent_instance, row.agent_instance);
            assert_eq!(restored.launch, row.launch);
            let shown = listed(&sup, &row.id).await;
            assert_eq!(shown.status, SessionStatus::Unknown);
            assert!(shown.unknown_authoritative);
            if saved == Terminal && found == Chat {
                assert!(sup.sessions.lock().await[&row.id].terminal.is_none());
            }
            sup.replace_agent(request(&sup, &row.id, found).await)
                .await
                .unwrap();
            fresh(&sup, &row.id, found).await;
        }
    }
}

/// A restored backup can lose the launch record even when its
/// terminal survives. Only the startup placeholder names the host
/// that Replace must end before starting the new agent.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_ends_another_agents_unrecorded_terminal() {
    for generation in [1, 2] {
        let state = StateDir::new();
        let row = store_row(&state, backup(&state, Terminal)).await;
        let terminal =
            AgentTerminal::for_session(&state, &row.id, generation, "other", false).await;
        let sup = supervisor(&state, scopeless_seams()).await;
        let entry = sup.sessions.lock().await[&row.id].clone();
        assert_eq!(entry.terminal.as_ref().unwrap().socket(), terminal.socket);
        assert!(listed(&sup, &row.id).await.unknown_authoritative);
        terminal.assert_running(true);
        sup.replace_agent(request(&sup, &row.id, Chat).await)
            .await
            .unwrap();
        poll_until("unrecorded terminal to exit", || {
            terminal.host.is_running() == Ok(false)
        })
        .await;
        terminal.assert_running(false);
        fresh(&sup, &row.id, Chat).await;
    }
}

/// A single record can name only the chat. The terminal's socket
/// survives in the startup placeholder, and both hosts must end even
/// when the terminal already saw its child exit.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_ends_both_hosts_claiming_one_launch() {
    for generation in [1, 2] {
        for exited in [false, true] {
            let state = StateDir::new();
            let row = store_row(&state, backup(&state, Terminal)).await;
            let terminal =
                AgentTerminal::for_session(&state, &row.id, generation, "saved", exited).await;
            let chat = Other::start(&state, &row.id, Chat, generation, false).await;
            let mut seams = scopeless_seams();
            // A successful reply alone can't tell whether either agent
            // was still alive when the new host started.
            let child = terminal.child;
            let chat_child = chat.child.unwrap();
            seams.faults.host_restart_fault = Some(Arc::new(move |stage| {
                if stage == HostRestartStage::GenerationClaimed {
                    if let Some(child) = child {
                        assert_eq!(child.recheck().unwrap(), None);
                    }
                    assert_eq!(chat_child.is_running(), Ok(false));
                }
                Ok(())
            }));
            let sup = supervisor(&state, seams).await;
            let entry = sup.sessions.lock().await[&row.id].clone();
            assert_eq!(entry.terminal.as_ref().unwrap().socket(), terminal.socket);
            assert!(matches!(entry.run.recovery, LaunchRecovery::Mixed));
            terminal.assert_running(true);
            refusals(&sup, &row, &chat, Terminal).await;
            terminal.assert_running(true);
            sup.replace_agent(request(&sup, &row.id, Terminal).await)
                .await
                .unwrap();
            chat.ended().await;
            poll_until("unrecorded terminal to exit", || {
                terminal.host.is_running() == Ok(false)
            })
            .await;
            terminal.assert_running(false);
            fresh(&sup, &row.id, Terminal).await;
        }
    }
}

/// Two terminals have no equivalent of the chat's independent record.
/// With only the first recorded, even unconditional consent must leave
/// both programs running. A chat record at that number takes startup
/// through a separate check for conflicting terminals.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_refuses_two_terminals_claiming_one_launch() {
    for (saved, generation, with_chat) in [
        (Terminal, 1, false),
        (Terminal, 2, false),
        (Terminal, 2, true),
        (Chat, 1, false),
        (Chat, 2, false),
    ] {
        let state = StateDir::new();
        let row = store_row(&state, backup(&state, saved)).await;
        let first = Other::start(&state, &row.id, Terminal, generation, false).await;
        let second = AgentTerminal::for_session(&state, &row.id, generation, "third", false).await;
        let chat = if with_chat {
            // The restore overwrites the first terminal's record.
            Some(Other::start(&state, &row.id, Chat, generation, false).await)
        } else {
            None
        };
        let record = std::fs::read(&first.record).unwrap();
        let sup = supervisor(&state, scopeless_seams()).await;
        if saved == Chat {
            // A chat-only reload has no terminal to adopt. Run the
            // existing scan that serve performs before accepting work.
            assert!(sup.sessions.lock().await[&row.id].terminal.is_none());
            sup.reclaim_orphaned_hosts(sup.timeouts.orphan_reclaim)
                .await;
        }
        assert!(sup.sessions.lock().await[&row.id].has_duplicate_terminals());
        first.untouched();
        second.assert_running(true);
        if let Some(chat) = &chat {
            chat.untouched();
        }
        if saved == Terminal && generation == row.generation {
            // Delete can replace the unavailable handle after reading
            // another agent's tag. The conflict must survive that change.
            let reply =
                delete_with_force(&sup, &row.id, farhelm_proto::DeleteGuard::AgentEnded, false)
                    .await;
            assert!(matches!(reply, ControlMsg::Error { .. }), "{reply:?}");
            assert!(sup.sessions.lock().await[&row.id].has_duplicate_terminals());
            first.untouched();
            second.assert_running(true);
        }
        for consent in [Consent::Ended, Consent::Idle, Consent::Always] {
            let mut req = request(&sup, &row.id, Chat).await;
            req.consent = consent;
            let error = sup.replace_agent(req).await.unwrap_err();
            assert!(matches!(error, ReplaceFailure::Refused(_)), "{error:?}");
            assert!(
                error.to_string().to_lowercase().contains("two terminals"),
                "{error:?}"
            );
            first.untouched();
            second.assert_running(true);
            if let Some(chat) = &chat {
                chat.untouched();
            }
            assert_eq!(std::fs::read(&first.record).unwrap(), record);
            assert_eq!(sup.store.session(&row.id).await.unwrap().unwrap(), row);
        }
    }
}

/// An unrecorded terminal can belong to another agent, or to the
/// saved agent with a chat claiming the same launch. Either way an
/// undo can restore only the record. Keep the session unknown and
/// allow another Replace without waiting for a supervisor restart.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn undo_keeps_an_unrecorded_terminal_unavailable() {
    for generation in [1, 2] {
        for mixed in [false, true] {
            let state = StateDir::new();
            let row = store_row(&state, backup(&state, Terminal)).await;
            let agent = if mixed { "saved" } else { "other" };
            let terminal =
                AgentTerminal::for_session(&state, &row.id, generation, agent, false).await;
            let chat = if mixed {
                Some(Other::start(&state, &row.id, Chat, generation, false).await)
            } else {
                None
            };
            let sup = supervisor(&state, Fault::Restored.seams(&state)).await;
            let before = sup.sessions.lock().await[&row.id].clone();
            assert_eq!(before.terminal.as_ref().unwrap().socket(), terminal.socket);
            assert_eq!(matches!(before.run.recovery, LaunchRecovery::Mixed), mixed);
            assert!(listed(&sup, &row.id).await.unknown_authoritative);
            terminal.assert_running(true);
            if let Some(chat) = &chat {
                chat.untouched();
            }

            Fault::Restored
                .fail(&sup, request(&sup, &row.id, Chat).await)
                .await;
            if let Some(chat) = chat {
                chat.ended().await;
            }
            poll_until("unrecorded terminal to exit", || {
                terminal.host.is_running() == Ok(false)
            })
            .await;
            terminal.assert_running(false);
            let restored = sup.store.session(&row.id).await.unwrap().unwrap();
            assert_eq!(restored.agent_instance, row.agent_instance);
            assert_eq!(restored.launch, row.launch);
            let entry = sup.sessions.lock().await[&row.id].clone();
            let placeholder = entry.terminal.as_ref().unwrap();
            assert!(placeholder.is_placeholder());
            assert_eq!(placeholder.socket(), terminal.socket);
            let shown = listed(&sup, &row.id).await;
            assert_eq!(shown.status, SessionStatus::Unknown);
            assert!(shown.unknown_authoritative);
            sup.replace_agent(request(&sup, &row.id, Chat).await)
                .await
                .unwrap();
            fresh(&sup, &row.id, Chat).await;
        }
    }
}
