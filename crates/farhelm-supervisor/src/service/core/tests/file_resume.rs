//! Pi and OMP report an exact session file. The file can change between
//! the report and Restart, so these tests exercise both the saved locator
//! and the offer the user sees after the supervisor checks the file again.

use super::*;

/// A real durable locator and a published session, without a terminal.
/// Both agents accept the same version-3 header. Prove the file passes
/// the check before replacing it, so a bad fixture can't pass a test
/// that expects a withdrawal.
async fn seed_file_resume(
    sup: &Arc<Supervisor>,
    file: &Path,
    harness: LaunchHarness,
) -> (String, SessionLaunch, SessionSnapshot) {
    std::fs::write(file, r#"{"type":"session","version":3,"id":"saved"}"#).unwrap();
    let mut launch = named_test_launch();
    let SessionLaunch::Agent { selection, .. } = &mut launch else {
        unreachable!()
    };
    selection.harness = harness;
    let id = uuid::Uuid::new_v4().to_string();
    let token = file_locator(harness, file);
    seed_reported_row(sup, &id, launch.clone(), &token).await;
    let mut entry = entry_with(
        None,
        LastOutcome::Exited {
            exit_code: Some(0),
            annotation: None,
        },
    );
    entry.info.id = id.clone();
    entry.info.launch = launch.clone();
    entry.info.agent_kind = launch.agent_kind();
    entry.snapshot = IntegrationSnapshot::of(&launch);
    sup.sessions
        .lock()
        .await
        .insert(id.clone(), Arc::new(entry));
    sup.capture_now().await;
    let ready = sup.session_snapshot(&id).await.unwrap().unwrap();
    assert_eq!(ready.restart_offer, RestartOffer::Resume, "{harness:?}");
    assert_eq!(ready.captured_conversation.as_deref(), Some(token.as_str()));
    sup.verify_report_only_resume(&id, &ready, &launch)
        .await
        .unwrap();
    assert!(
        sup.store
            .session_notifications(&id)
            .await
            .unwrap()
            .is_empty()
    );
    (id, launch, ready)
}

/// Two reports can keep the same ID while changing the path. A stale
/// withdrawal must compare the complete locator in that case.
fn file_locator(harness: LaunchHarness, file: &Path) -> String {
    crate::agent_kind::encode_locator(
        crate::agent_kind::locator_vendor(harness.agent_kind()).unwrap(),
        crate::agent_kind::SessionLocator {
            version: 1,
            session_id: "saved".into(),
            session_file: Some(file.to_str().unwrap().to_owned()),
        },
    )
    .unwrap()
}

/// Only the Restart that actually removed Resume may leave a warning.
/// Install the newer report between the snapshot and the file check
/// to exercise a lost comparison without relying on task scheduling.
#[farhelm_testtrace::test]
async fn pi_and_omp_notify_only_when_withdrawing_a_missing_file() {
    use crate::service::notifications::{NotificationKind, resume_withdrawn_text};
    for harness in [LaunchHarness::Pi, LaunchHarness::Omp] {
        for newer in [false, true] {
            let state = StateDir::new();
            let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
                .await
                .unwrap();
            let file = state.path().join("old.jsonl");
            let (id, launch, ready) = seed_file_resume(&sup, &file, harness).await;
            let moved = state.path().join("new.jsonl");
            std::fs::rename(&file, &moved).unwrap();
            assert!(!file.try_exists().unwrap());
            let replacement = file_locator(harness, &moved);
            if newer {
                assert!(
                    sup.store
                        .replace_reported_conversation_if_current(
                            &id,
                            ready.generation,
                            ready.captured_conversation.as_deref(),
                            &replacement
                        )
                        .await
                        .unwrap()
                );
            }
            let refusal = sup
                .verify_report_only_resume(&id, &ready, &launch)
                .await
                .unwrap_err();
            assert_eq!(error_kind(&refusal), ErrorKind::Conflict, "{refusal:#}");
            let after = sup.session_snapshot(&id).await.unwrap().unwrap();
            let warnings = sup.store.session_notification_records(&id).await.unwrap();
            assert_eq!(after.generation, ready.generation);
            if newer {
                assert_eq!(
                    after.captured_conversation.as_deref(),
                    Some(replacement.as_str())
                );
                assert_eq!(after.restart_offer, RestartOffer::Resume);
                assert!(warnings.is_empty());
                assert!(
                    refusal.to_string().contains("Try Restart again"),
                    "{refusal:#}"
                );
            } else {
                assert_eq!(after.restart_offer, RestartOffer::NotCaptured);
                let message = refusal.to_string();
                assert!(
                    message.contains(file.to_str().unwrap()) && message.contains("was missing"),
                    "{message}"
                );
                assert!(message.contains("Restart with… in the app"), "{message}");
                assert!(message.contains("session file path"), "{message}");
                assert_eq!(warnings.len(), 1);
                assert_eq!(warnings[0].kind, NotificationKind::ResumeWithdrawn.as_str());
                assert_eq!(
                    warnings[0].notification.text,
                    resume_withdrawn_text(&launch)
                );
                assert!(!warnings[0].notification.resolved);
            }
        }
    }
}

/// A bad header or a non-regular target rules out resumption but
/// doesn't mean the conversation disappeared. In particular, a socket
/// may fail at open with different errors on macOS and Linux.
#[farhelm_testtrace::test]
async fn pi_and_omp_withdraw_invalid_targets_silently() {
    use std::os::unix::fs::{FileTypeExt, symlink};
    for harness in [LaunchHarness::Pi, LaunchHarness::Omp] {
        for target in [
            "other ID",
            "bad header",
            "symlink",
            "fifo",
            "socket",
            "directory",
        ] {
            let state = StateDir::new();
            let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
                .await
                .unwrap();
            let file = state.path().join("s");
            let (id, launch, ready) = seed_file_resume(&sup, &file, harness).await;
            let original = state.path().join("real");
            std::fs::rename(&file, &original).unwrap();
            match target {
                "other ID" => {
                    std::fs::write(&file, r#"{"type":"session","version":3,"id":"other"}"#).unwrap()
                }
                "bad header" => std::fs::write(&file, b"not JSON").unwrap(),
                "symlink" => symlink(&original, &file).unwrap(),
                "fifo" => {
                    let name = std::ffi::CString::new(file.as_os_str().as_encoded_bytes()).unwrap();
                    assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
                    assert!(file.symlink_metadata().unwrap().file_type().is_fifo());
                }
                "socket" => {
                    drop(std::os::unix::net::UnixListener::bind(&file).unwrap());
                    assert!(file.symlink_metadata().unwrap().file_type().is_socket());
                }
                "directory" => std::fs::create_dir(&file).unwrap(),
                _ => unreachable!(),
            }
            assert!(file.symlink_metadata().is_ok(), "{target}");
            let refusal = sup
                .verify_report_only_resume(&id, &ready, &launch)
                .await
                .unwrap_err();
            assert_eq!(
                error_kind(&refusal),
                ErrorKind::Conflict,
                "{target}: {refusal:#}"
            );
            let after = sup.session_snapshot(&id).await.unwrap().unwrap();
            assert_eq!(
                after.restart_offer,
                RestartOffer::NotCaptured,
                "{harness:?} {target}"
            );
            let locator = crate::agent_kind::parse_locator(
                crate::agent_kind::locator_vendor(after.kind).unwrap(),
                after.captured_conversation.as_deref().unwrap(),
            )
            .unwrap();
            assert_eq!(locator.session_id, "saved");
            assert!(locator.session_file.is_none());
            assert!(
                sup.store
                    .session_notifications(&id)
                    .await
                    .unwrap()
                    .is_empty(),
                "{harness:?} {target}"
            );
        }
    }
}

/// No background scan restores a withdrawn target. A temporary I/O
/// error must leave the same file available to the next Restart.
#[farhelm_testtrace::test]
async fn pi_and_omp_keep_resume_on_read_errors() {
    for harness in [LaunchHarness::Pi, LaunchHarness::Omp] {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let records = state.path().join("records");
        std::fs::create_dir(&records).unwrap();
        let file = records.join("session.jsonl");
        let (id, _, _) = seed_file_resume(&sup, &file, harness).await;
        assert_resume_read_failure_is_retryable(&sup, &id, &records, &file).await;
    }
}

/// A report before publication and a later file withdrawal must both reach
/// the offer users see. Neither transition can rely on a vendor scan for Pi.
/// The fixture has no terminal: the store, capture pass, verifier, and reply
/// builder are the real boundaries under test, without launching a model.
#[farhelm_testtrace::test]
async fn pi_report_before_publication_and_missing_file_refresh_the_offer() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    let id = uuid::Uuid::new_v4().to_string();
    let file = state.path().join("pi session.jsonl");
    std::fs::write(&file, "{\"type\":\"session\",\"id\":\"pi-exact\"}\n").unwrap();
    let token = crate::agent_kind::encode_locator(
        crate::agent_kind::LocatorVendor::Pi,
        crate::agent_kind::SessionLocator {
            version: 1,
            session_id: "pi-exact".into(),
            session_file: Some(file.to_str().unwrap().to_owned()),
        },
    )
    .unwrap();
    let integration = program_snapshot("pi");
    sup.store
        .insert_session(
            StoredSession {
                tracking_skip: None,
                persistent_hook_setup: Default::default(),
                setup_persistent_hooks_on_create: false,
                id: id.clone(),
                title: "Pi".into(),
                created_at: now_unix(),
                last_activity_at: now_unix(),
                last_work_started_at: 0,
                creation_seq: 0,
                cwd: state.path().to_str().unwrap().into(),
                launch: farhelm_proto::SessionLaunch::Legacy {
                    invocation: "pi".into(),
                    agent_kind: AgentKind::Pi,
                    resume_template: integration.resume_template.clone(),
                },
                terminal_address: String::new(),
                terminal_kind: crate::store::TerminalKind::Host,
                outcome: LastOutcome::Exited {
                    exit_code: Some(0),
                    annotation: None,
                },
                canonical_cwd: None,
                captured_conversation: None,
                generation: 0,
                agent_instance: None,
                launch_scoped: false,
                conversation_source: None,
                capture_ownership_version: 0,
                omp_reporter_asset: None,
                omp_launch_program: None,
                launch_hooked: false,
                handoff_marker_expected: false,
                launch_boot_ended: false,
                failed_before_host: false,
            },
            None,
        )
        .await
        .unwrap();
    assert!(!sup.sessions.lock().await.contains_key(&id));
    sup.report_conversation(
        &id,
        reported(farhelm_proto::ReportVendor::Pi, token.clone(), "startup"),
    )
    .await
    .unwrap();
    let mut entry = entry_with(
        None,
        LastOutcome::Exited {
            exit_code: Some(0),
            annotation: None,
        },
    );
    entry.info.id = id.clone();
    entry.snapshot = integration;
    let entry = Arc::new(entry);
    assert_eq!(
        entry.run.capture.lock().unwrap().committed_conversation(),
        None
    );
    sup.sessions
        .lock()
        .await
        .insert(id.clone(), Arc::clone(&entry));
    sup.capture_now().await;
    assert_eq!(
        crate::service::status::entry_info(&entry).restart_offer,
        RestartOffer::Resume
    );
    let snapshot = sup.session_snapshot(&id).await.unwrap().unwrap();
    let launch = sup.store.session(&id).await.unwrap().unwrap().launch;
    sup.verify_report_only_resume(&id, &snapshot, &launch)
        .await
        .expect("matching exact file");

    std::fs::remove_file(&file).unwrap();
    let error = sup
        .verify_report_only_resume(&id, &snapshot, &launch)
        .await
        .expect_err("missing file cannot resume");
    assert_eq!(error_kind(&error), ErrorKind::Conflict);
    sup.capture_now().await;
    assert_eq!(
        crate::service::status::entry_info(&entry).restart_offer,
        RestartOffer::NotCaptured
    );
    let withdrawn = sup.session_snapshot(&id).await.unwrap().unwrap();
    assert_eq!(
        error_kind(&relaunch_argv(&withdrawn).expect_err("a withdrawn resume relaunches nothing")),
        ErrorKind::Conflict,
        "a failed file check makes Restart unavailable rather than starting Pi fresh"
    );
}
