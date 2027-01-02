//! What a failed Replace leaves for the current supervisor and its successor.
//! The hosts are real. Interruptions are injected where the relaunch can
//! leave a durable change for the next supervisor to discover.

use super::super::direct_agents::AgentLaunchRecord;
use super::super::host_launch::LaunchHostRecord;
use super::super::relaunch::ReplaceFailure;
use super::super::replace::ReplaceRequest;
use super::host_terminals::{chain_below_host, ended_starter, poll_until};
use super::replace::{
    PAIRS, Surface, agent, assert_resumes, create, end_agent, fresh, launch, leave_profile, listed,
    reload, request, supervisor,
};
use super::*;
use crate::hosts::HostName;
use crate::launch::LaunchArtifacts;
use crate::service::listing::list_all;
use crate::service::report_files::Disposition;
use HostRestartStage::{
    BeforeOldHostEnded, Confirmation, GenerationClaimed, ReplacementStarted, ReplacementUnwound,
};
use Surface::{Chat, Terminal};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

/// Refuse the first replacement host. Once its starter is gone, either
/// let the undo through, interrupt before it, or make SQLite refuse it.
/// A zero-row write is separate because recovery has to check for deletion.
#[derive(Clone, Copy, Debug)]
pub(super) enum Fault {
    Restored,
    Unclear,
    NotRestored,
    IgnoredUndo,
}

impl Fault {
    /// Arm the refusal only after Create. The next attempt on the same
    /// supervisor must be able to run through the ordinary host program.
    pub(super) fn seams(self, state: &StateDir) -> SupervisorSeams {
        let mut seams = scopeless_seams();
        let (program, starts) = refusable_host_program(state);
        seams.host_program = Some(program);
        let db = state.path().join("supervisor.db");
        let armed = AtomicBool::new(true);
        seams.faults.host_restart_fault = Some(Arc::new(move |stage| {
            if stage == GenerationClaimed && armed.swap(false, Ordering::SeqCst) {
                starts.refuse();
            }
            if stage == ReplacementUnwound && starts.flag.exists() {
                std::fs::remove_file(&starts.flag)?;
                let action = match self {
                    Self::Restored => return Ok(()),
                    Self::Unclear => anyhow::bail!("uncertain replacement"),
                    Self::NotRestored => "RAISE(ABORT, 'injected undo failure')",
                    Self::IgnoredUndo => "RAISE(IGNORE)",
                };
                rusqlite::Connection::open(&db)?.execute_batch(&format!(
                    "CREATE TRIGGER refuse_undo BEFORE UPDATE OF session_launch ON sessions
                     BEGIN SELECT {action}; END;"
                ))?;
            }
            Ok(())
        }));
        seams
    }

    /// Check which failure reached the caller and remove any trigger
    /// before the test tries to use the session again.
    pub(super) async fn fail(self, sup: &Arc<Supervisor>, request: ReplaceRequest) {
        let error = sup.replace_agent(request).await.unwrap_err();
        assert!(
            matches!(
                (self, &error),
                (Self::Restored, ReplaceFailure::Restored(_))
                    | (Self::Unclear, ReplaceFailure::Unclear(_, false))
                    | (
                        Self::NotRestored | Self::IgnoredUndo,
                        ReplaceFailure::NotRestored(_, false)
                    )
            ),
            "{self:?}: {error:?}"
        );
        if matches!(self, Self::NotRestored | Self::IgnoredUndo) {
            rusqlite::Connection::open(sup.state_dir.join("supervisor.db"))
                .unwrap()
                .execute_batch("DROP TRIGGER refuse_undo")
                .unwrap();
        }
    }
}

/// Read the socket from the launch record, independently of the session
/// map. A deleted session never publishes the new runtime.
fn socket(path: &Path, state: &Path, surface: Surface) -> PathBuf {
    let text = std::fs::read_to_string(path).unwrap();
    match surface {
        Terminal => LaunchHostRecord::decode(&text)
            .unwrap()
            .socket
            .socket_in(&crate::hosts::hosts_dir(state)),
        Chat => AgentLaunchRecord::decode(&text)
            .unwrap()
            .socket_in(state)
            .unwrap(),
    }
}

/// Resolve the boot-tagged name the supervisor uses for this launch.
fn record(sup: &Supervisor, id: &str, generation: i64) -> PathBuf {
    let files = LaunchArtifacts::for_launch(&sup.state_dir, id, generation);
    crate::launch::host_record_path(files.host(), sup.boot_tag())
}

/// Check the listing as well as the row. Reading the old session's
/// runtime can leak history even when the database looks right.
async fn check_replacement(sup: &Supervisor, old: &StoredSession, next: Surface) -> StoredSession {
    let row = sup.store.session(&old.id).await.unwrap().unwrap();
    assert_eq!(row.generation, old.generation + 1);
    assert!(row.agent_instance.is_some());
    assert_ne!(row.agent_instance, old.agent_instance);
    assert_eq!(row.launch, launch(next));
    assert_eq!(row.title, "new title");
    assert_ne!(row.captured_conversation, old.captured_conversation);
    let entry = sup.sessions.lock().await[&old.id].clone();
    assert_eq!(entry.agent_instance, row.agent_instance);
    assert_eq!(entry.generation, row.generation);
    assert_eq!(entry.run.previous_gone_conversation, None);
    let info = listed(sup, &old.id).await;
    assert_eq!(info.title, row.title);
    assert_eq!(info.launch, row.launch);
    assert!(old.captured_conversation.is_some());
    assert_eq!(
        info.notifications
            .iter()
            .filter(|n| n.dropped_conversation_id == old.captured_conversation)
            .count(),
        1
    );
    row
}

/// When no new host survived, the old host can still answer. It must
/// never become the replacement's terminal or chat, even temporarily.
async fn no_history(sup: &Supervisor, id: &str) {
    let entry = sup.sessions.lock().await[id].clone();
    assert!(entry.terminal.is_none() && entry.direct.is_none());
    assert!(matches!(
        *entry.run.capture.lock().unwrap(),
        CaptureState::Unclaimed
    ));
    assert_eq!(
        listed(sup, id).await.restart_offer,
        RestartOffer::NotCaptured
    );
}

/// The old host can be left for Delete. Verify that it is still reachable
/// through the session's records even when the session changed kind.
async fn delete(sup: &Arc<Supervisor>, id: &str, original: &Path) {
    let entry = sup.sessions.lock().await[id].clone();
    assert!(
        sup.teardown_session(&entry, id, test_admission(sup).await)
            .await
            .is_ok()
    );
    assert!(sup.store.session(id).await.unwrap().is_none());
    assert!(list_all(sup).await.unwrap().sessions.is_empty());
    poll_until("old host to end", || !original.exists()).await;
}

/// Restart can use the previous host after an unsaved undo because it
/// still runs the same agent. Replace must keep the new ID, settings
/// and notice and give no access to the previous host's history.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replacement_keeps_the_new_agent_when_recovery_cannot_restore_the_old_one() {
    for (from, next) in PAIRS {
        for fault in [Fault::NotRestored, Fault::IgnoredUndo, Fault::Unclear] {
            let state = StateDir::new();
            let sup = supervisor(&state, fault.seams(&state)).await;
            let id = create(&sup, from).await;
            let old = sup.store.session(&id).await.unwrap().unwrap();
            let original = socket(&record(&sup, &id, old.generation), state.path(), from);
            assert!(original.exists());
            let root = agent(&sup, &id).await;
            fault.fail(&sup, request(&sup, &id, next).await).await;
            assert_eq!(root.recheck().unwrap(), None);
            let row = check_replacement(&sup, &old, next).await;
            assert_eq!(row.outcome, LastOutcome::Launching);
            assert!(row.terminal_address.is_empty());
            assert_eq!(row.captured_conversation, None);
            no_history(&sup, &id).await;
            delete(&sup, &id, &original).await;
        }
    }
}

/// Ordinary Delete waits for the lifecycle lock. Simulate a writer
/// removing the row at confirmation, just before undo, or on the way
/// into recovery from an unclear start. No listing or held tabs can
/// survive. The reply must identify deletion even if the agent might
/// have started. A stopped chat's old host may stay for fixture teardown.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replacement_does_not_publish_a_deleted_session() {
    for (from, next) in PAIRS {
        for (point, unclear) in [
            (Confirmation, false),
            (ReplacementUnwound, false),
            (ReplacementUnwound, true),
        ] {
            let state = StateDir::new();
            let mut seams = if point == Confirmation {
                scopeless_seams()
            } else {
                Fault::Restored.seams(&state)
            };
            let refusal = seams.faults.host_restart_fault.take();
            let dir = state.path().to_owned();
            let path = Arc::new(OnceLock::<PathBuf>::new());
            let started = Arc::new(OnceLock::new());
            let observed = started.clone();
            let planned = path.clone();
            seams.faults.host_restart_fault = Some(Arc::new(move |stage| {
                if let Some(refusal) = &refusal {
                    refusal(stage)?;
                }
                if stage == point {
                    if point == Confirmation {
                        let new = socket(planned.get().unwrap(), &dir, next);
                        assert!(new.exists());
                        observed.set(new).unwrap();
                    }
                    let db = rusqlite::Connection::open(dir.join("supervisor.db"))?;
                    assert_eq!(
                        db.execute("DELETE FROM sessions WHERE generation = 1", [])?,
                        1
                    );
                    if unclear {
                        anyhow::bail!("interrupted before undo");
                    }
                }
                Ok(())
            }));
            let sup = supervisor(&state, seams).await;
            let id = create(&sup, from).await;
            let original = socket(&record(&sup, &id, 0), state.path(), from);
            assert!(original.exists());
            path.set(record(&sup, &id, 1)).unwrap();
            let root = agent(&sup, &id).await;
            let result = tokio::time::timeout(
                Duration::from_secs(30),
                sup.replace_agent(request(&sup, &id, next).await),
            )
            .await
            .unwrap_or_else(|_| {
                panic!(
                    "{from:?} to {next:?} at {point:?}, old child {:?}, new host {:?}",
                    root.recheck(),
                    started.get()
                )
            });
            let error = result.unwrap_err();
            if point == Confirmation || unclear {
                assert!(matches!(
                    error.into_outcome(),
                    farhelm_proto::ReplaceOutcome::Unclear { deleted: true, .. }
                ));
            } else {
                assert!(matches!(
                    error.into_outcome(),
                    farhelm_proto::ReplaceOutcome::NotRestored { deleted: true, .. }
                ));
            }
            assert_eq!(root.recheck().unwrap(), None);
            assert!(sup.store.session(&id).await.unwrap().is_none());
            assert!(list_all(&sup).await.unwrap().sessions.is_empty());
            assert!(sup.sessions.lock().await.is_empty());
            assert!(sup.restarting_rows.lock().unwrap().is_empty());
            assert!(sup.restarting_tabs.lock().unwrap().is_empty());
            if from == Terminal {
                poll_until("old terminal host to end", || !original.exists()).await;
            }
            if point == Confirmation {
                let new = started.get().unwrap();
                poll_until("new host to end", || !new.exists()).await;
            }
        }
    }
}

/// A durable claim is enough to rule out the previous host, even if no
/// replacement host was ever started. Once one did start, its record
/// must suffice for adoption before or after confirmation. If the supervisor
/// died after publishing the chat but before cleaning up, restarting the
/// chat must remove the previous terminal's profile. A failure here
/// still has to return the published session with a warning.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replacement_survives_a_supervisor_crash() {
    for (from, next) in PAIRS {
        for point in [GenerationClaimed, ReplacementStarted, BeforeOldHostEnded] {
            let state = StateDir::new();
            let mut seams = scopeless_seams();
            let fired = Arc::new(OnceLock::new());
            let reached = fired.clone();
            seams.faults.host_restart_fault = Some(Arc::new(move |stage| {
                if stage == point {
                    reached.set(()).unwrap();
                    anyhow::bail!("interrupted at {stage:?}");
                }
                Ok(())
            }));
            let sup = supervisor(&state, seams).await;
            let id = create(&sup, from).await;
            let old = sup.store.session(&id).await.unwrap().unwrap();
            let original = socket(&record(&sup, &id, old.generation), state.path(), from);
            let root = agent(&sup, &id).await;
            let files = LaunchArtifacts::for_launch(state.path(), &id, old.generation);
            let profile = (from == Terminal && next == Chat && point == BeforeOldHostEnded)
                .then(|| leave_profile(&state, &files));
            let error = sup
                .replace_agent(request(&sup, &id, next).await)
                .await
                .unwrap_err();
            assert!(fired.get().is_some(), "{point:?}: {error:?}");
            if point == BeforeOldHostEnded {
                let outcome = error.into_outcome();
                let farhelm_proto::ReplaceOutcome::Started {
                    session,
                    notice: Some(_),
                } = outcome
                else {
                    panic!("published launch must still succeed: {outcome:?}");
                };
                assert_eq!(session.id, id);
                assert_eq!(session.launch, launch(next));
                assert_eq!(
                    session.launch_order,
                    farhelm_proto::LaunchOrder::Known(old.generation + 1)
                );
                assert_eq!(session.notifications, listed(&sup, &id).await.notifications);
            } else {
                assert!(
                    matches!(error, ReplaceFailure::Unclear(_, false)),
                    "{error:?}"
                );
            }
            assert_eq!(root.recheck().unwrap(), None);
            assert!(original.exists(), "old host still available for recovery");
            let claimed = sup.store.session(&id).await.unwrap().unwrap();
            assert_eq!(
                claimed.terminal_address.is_empty(),
                point != BeforeOldHostEnded
            );
            let path = record(&sup, &id, claimed.generation);
            assert_eq!(path.exists(), point != GenerationClaimed);
            let started = (point != GenerationClaimed).then(|| socket(&path, state.path(), next));
            if let Some(path) = &started {
                assert!(path.exists());
            }

            let sup = reload(&state, sup).await;
            let adopted = check_replacement(&sup, &old, next).await;
            assert_eq!(adopted.agent_instance, claimed.agent_instance);
            if let Some(path) = started {
                assert_eq!(path.file_name().unwrap(), adopted.terminal_address.as_str());
                let entry = sup.sessions.lock().await[&id].clone();
                let live = match next {
                    Chat => entry.direct.as_ref().unwrap().socket(),
                    Terminal => entry.terminal.as_ref().unwrap().socket(),
                };
                assert_eq!(live, path);
                let root = fresh(&sup, &id, next).await;
                if let Some(profile) = profile {
                    sup.commit_direct_conversation(&entry).await;
                    assert!(profile.is_file() && files.profile_record().is_file());
                    assert_resumes(&sup, &id, Chat, &root.pid.to_string()).await;
                    assert!(!profile.try_exists().unwrap());
                    assert!(!files.profile_record().try_exists().unwrap());
                }
            } else {
                assert!(adopted.terminal_address.is_empty());
                no_history(&sup, &id).await;
            }
            delete(&sup, &id, &original).await;
        }
    }
}

/// Model a session whose old terminal has disappeared and whose row
/// names no socket. This makes the current generation's launch record
/// the only possible evidence for a report waiting on disk.
async fn without_address(state: &StateDir, sup: Arc<Supervisor>, id: &str) -> Arc<Supervisor> {
    let host = sup.agent_host_for_test(id).await.unwrap();
    // Persist the exit while the host can still prove it. After removing
    // the address we have to rely on that outcome surviving the reload.
    end_agent(&sup, id, agent(&sup, id).await).await;
    assert!(host.shutdown().await.unwrap().ended);
    drop(host);
    sup.stop_in_order_for_test().await;
    drop(sup);
    assert_eq!(
        rusqlite::Connection::open(state.path().join("supervisor.db"))
            .unwrap()
            .execute(
                "UPDATE sessions SET terminal_address = '' WHERE id = ?1",
                [id]
            )
            .unwrap(),
        1
    );
    let sup = supervisor(state, Fault::Restored.seams(state)).await;
    assert!(sup.sessions.lock().await[id].terminal.is_none());
    let row = sup.store.session(id).await.unwrap().unwrap();
    assert!(matches!(row.outcome, LastOutcome::Exited { .. }), "{row:?}");
    sup
}

/// The failed agent can leave all three kinds of evidence behind.
/// Its report includes a chain that would pass with the socket from its
/// record. Even without an old address, neither that report nor the
/// shim's error may change the restored conversation and exit.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn an_undone_replacement_cannot_report_for_the_restored_agent() {
    for missing in [false, true] {
        let state = StateDir::new();
        let sup = supervisor(&state, Fault::Restored.seams(&state)).await;
        let id = create(&sup, Terminal).await;
        let sup = if missing {
            without_address(&state, sup, &id).await
        } else {
            sup
        };
        let old = sup.store.session(&id).await.unwrap().unwrap();
        assert_eq!(old.terminal_address.is_empty(), missing);
        let failed = old.generation + 1;
        Fault::Restored
            .fail(&sup, request(&sup, &id, Terminal).await)
            .await;
        let restored = sup.store.session(&id).await.unwrap().unwrap();
        assert_eq!(restored.generation, failed + 1);
        assert_eq!(restored.terminal_address, old.terminal_address);
        assert_eq!(restored.captured_conversation, old.captured_conversation);

        // One report was already anchored when Replace failed. Another
        // one first reaches the drain after the supervisor has restarted.
        let vendor = farhelm_proto::ReportVendor::Goose;
        let mut anchored = reported(vendor, "failed-conversation".into(), "startup");
        anchored.launch_generation = Some(failed);
        let refused = sup.report_conversation(&id, anchored).await.unwrap_err();
        assert_eq!(refused.kind, ErrorKind::Conflict);
        assert!(
            refused.message.contains("another launch"),
            "{}",
            refused.message
        );

        let left = LaunchHostRecord {
            socket: HostName::random().unwrap(),
            starter: ended_starter(),
        };
        let socket = sup.recorded_socket(&left).unwrap();
        assert!(!socket.exists());
        let path = record(&sup, &id, failed);
        std::fs::write(&path, left.encode()).unwrap();
        let files = LaunchArtifacts::for_launch(state.path(), &id, failed);
        std::fs::write(files.status(), "exec failed: replacement").unwrap();
        let chain = chain_below_host(
            crate::procs::ProcessIdentity {
                pid: 900_120,
                start: 7,
            },
            &socket,
        );
        crate::procs::anchor_below_host(&chain, None, socket.file_name().unwrap()).unwrap();
        let mut late = recorded_report(vendor, "failed-conversation".into(), "startup", None);
        late.ancestry = Some(
            chain
                .iter()
                .map(crate::hook_report::RecordedLink::from)
                .collect(),
        );
        crate::hook_report::write_report(state.path(), &id, &late).unwrap();
        let dir = crate::hook_report::session_dir(state.path(), &id).unwrap();
        assert!(!crate::service::report_files::reports_settled(&dir).await);
        assert!(path.exists() && files.status().exists());

        let sup = reload(&state, sup).await;
        let entry = sup.sessions.lock().await[&id].clone();
        assert_eq!(entry.terminal.is_none(), missing);
        assert_eq!(
            sup.apply_report_files(&[entry], true).await,
            Disposition::Settled
        );
        assert!(crate::service::report_files::reports_settled(&dir).await);
        let row = sup.store.session(&id).await.unwrap().unwrap();
        assert_eq!(row.agent_instance, old.agent_instance);
        assert_eq!(row.generation, restored.generation);
        assert_eq!(row.terminal_address, old.terminal_address);
        assert_eq!(row.captured_conversation, old.captured_conversation);
        assert!(matches!(row.outcome, LastOutcome::Exited { .. }), "{row:?}");
    }
}

/// Even if no host can confirm the new agent, the next Replace must
/// accept its identity and move forward. Use the same launch again so
/// only the generation and agent ID distinguish the two attempts.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn an_unconfirmed_replacement_can_itself_be_replaced() {
    for (from, next) in PAIRS {
        for fault in [Fault::NotRestored, Fault::Unclear] {
            let state = StateDir::new();
            let sup = supervisor(&state, fault.seams(&state)).await;
            let id = create(&sup, from).await;
            let old = sup.store.session(&id).await.unwrap().unwrap();
            let original = socket(&record(&sup, &id, old.generation), state.path(), from);
            assert!(original.exists());
            fault.fail(&sup, request(&sup, &id, next).await).await;
            let failed = check_replacement(&sup, &old, next).await;
            no_history(&sup, &id).await;

            sup.replace_agent(request(&sup, &id, next).await)
                .await
                .unwrap();
            fresh(&sup, &id, next).await;
            let row = sup.store.session(&id).await.unwrap().unwrap();
            assert_eq!(row.generation, failed.generation + 1);
            assert!(row.agent_instance.is_some());
            assert_ne!(row.agent_instance, failed.agent_instance);
            assert_ne!(row.agent_instance, old.agent_instance);
            assert_eq!(row.launch, failed.launch);
            delete(&sup, &id, &original).await;
        }
    }
}
