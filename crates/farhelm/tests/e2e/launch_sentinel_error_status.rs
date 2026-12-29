//! Error status reported through the launch shim's sentinel, and its
//! durability across restarts and simulated reboots.

use crate::harness::*;
use crate::host_terminals::stored_outcome;

/// Keep an exec-failure fixture below the shim's direct-exec boundary.
///
/// A custom command now starts Bash successfully even when its inner program
/// is missing. These tests exercise the shim's failure sentinel instead, so
/// their deliberately absent program belongs to an unwrapped agent launch.
fn unexecutable_agent(program: &std::path::Path) -> farhelm_proto::SessionLaunch {
    farhelm_proto::SessionLaunch::Agent {
        custom_reporting: None,
        selection: farhelm_proto::LaunchSelection {
            custom_agent: None,
            harness: farhelm_proto::LaunchHarness::Goose,
            model: None,
            effort: None,
            permissions: None,
            guarded_reviewer: None,
            permission_flags: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        },
        start: vec![
            program.to_string_lossy().into_owned(),
            "{farhelm_args}".to_string(),
        ],
        resume: None,
    }
}

use crate::boot_id_durable_outcome::{
    harness_believing_boot, listed, supervisor_believing_boot, supervisor_reading_boot,
};

/// A folder whose metadata is readable can still forbid chdir. The create
/// refusal must name it before there is a session or any agent runs elsewhere.
#[farhelm_testtrace::test]
async fn create_refuses_a_directory_it_cannot_enter() {
    // SAFETY: geteuid has no arguments and cannot fail. Root bypasses this fixture.
    if unsafe { libc::geteuid() } == 0 {
        eprintln!("SKIPPED: root bypasses directory search permissions");
        return;
    }
    let (h, starts) = crate::terminal_tabs::harness_counting_host_starts().await;
    let work = farhelm_teststate::tempdir().unwrap();
    let witness = farhelm_teststate::tempdir().unwrap();
    let marker = witness.path().join("agent-ran");
    let command = format!(
        "printf started > {}",
        farhelm_proto::text::shell_quote(marker.to_str().unwrap())
    );
    let _denied = crate::terminal_tabs::DeniedDirectory::new(work.path());
    let error = h
        .client
        .create_session(work.path().to_str().unwrap(), &command, None, 80, 24)
        .await
        .expect_err("an unenterable working directory must refuse the create");
    let error = error.downcast_ref::<SupervisorError>().unwrap();
    assert_eq!(error.kind(), ErrorKind::InvalidRequest);
    let expected = format!("working directory is not usable: {}", work.path().display());
    assert!(error.message().starts_with(&expected), "{error:#}");
    assert_eq!(starts.load(Ordering::Relaxed), 0, "no agent host started");
    assert!(h.client.list_sessions().await.unwrap().sessions.is_empty());
    assert!(
        !marker.exists(),
        "the requested program must never run in a fallback directory"
    );
}

// ---------------------------------------------------------------------
// PLAN_M3.md item 3: error status via the launch shim's sentinel.
// ---------------------------------------------------------------------

/// M3 acceptance 3/4's core case: an invocation that cannot even `exec`
/// (argv0 names a file that simply does not exist, inside the session's
/// own throwaway tempdir) must list as **error**, carrying the shim's own
/// errno detail, and that classification must be DURABLE — surviving both
/// an ordinary supervisor restart and a simulated reboot, in the latter
/// case landing on error rather than the interrupted a plain reboot
/// conversion would otherwise produce.
///
/// Reconciliation witnesses the sentinel before the reply is inspected.
/// This fixture does not run the timer, so the explicit pass represents
/// the ordinary background observation before a supervisor restarts.
/// [`a_reboot_never_interrupts_a_row_a_sentinel_already_claims_as_error`]
/// below covers the harder case — a reboot landing before anything has read
/// the sentinel, with the row still `Running` in the store.
#[farhelm_testtrace::test]
async fn unexecutable_invocation_lists_as_error_and_outranks_a_reboot() {
    let h = harness_believing_boot("boot-a").await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let missing_binary = work.path().join("no-such-farhelm-agent");
    assert!(!missing_binary.try_exists().unwrap());

    let session = h
        .client
        .create_session_with_extras(
            &work.path().to_string_lossy(),
            unexecutable_agent(&missing_binary),
            None,
            80,
            24,
            farhelm_helm::CreateExtras::default(),
        )
        .await
        .expect("create a session whose invocation cannot exec");

    // The shim's own process — which has already exec'd over the login
    // shell by the time it attempts the REAL agent's exec — dies the
    // moment that second exec fails, so the terminal goes dead almost
    // immediately, well before any list has a chance to observe it.
    wait_for_dead_agent(&h.sup, h.state.path(), &session.id).await;

    h.sup.reconcile_for_test().await;
    let before = wait_for_non_live_status(&h.client, &session.id, 30).await;
    let detail = match before.status {
        SessionStatus::Error { detail, .. } => detail,
        other => panic!("expected Error, an exec failure must never read as {other:?}"),
    };
    assert!(
        detail.contains("Farhelm could not run")
            && detail.contains(missing_binary.to_str().unwrap())
            && detail.contains("Check the path")
            && detail.contains(&std::io::Error::from_raw_os_error(libc::ENOENT).to_string()),
        "the shim's own errno detail must reach the wire verbatim: {detail}"
    );

    // Survives an ordinary supervisor restart on the SAME boot: by now the
    // sentinel FILE is gone (consumed once its Error outcome committed —
    // see `service.rs`'s reload/list sentinel-lifecycle comments), so this
    // proves the classification is durable store state, not a live
    // re-read of a file that no longer exists.
    let h = h
        .restart_supervisor(|state| async move {
            supervisor_believing_boot(&state, Some("boot-a")).await
        })
        .await;
    assert_eq!(
        listed(&h.client, &session.id).await.status,
        SessionStatus::Error {
            failed_run: None,
            detail: detail.clone(),
            agent_ended: false,
        },
        "a durable error outcome survives a supervisor restart"
    );

    // Survives a simulated reboot too, and the sharper claim: as ERROR,
    // not INTERRUPTED. By the time this reboot lands the row was ALREADY
    // terminal (`Error`), so `record_boot`'s blanket interrupt conversion
    // (which only touches launching/running/stop-requested rows) never
    // even considers it — the ordinary terminal-state stickiness already
    // proven by `a_reboot_interrupts_live_sessions_and_preserves_ended_ones`
    // is what protects it here.
    end_all_terminals(h.state.path()).await;
    let h = h
        .restart_supervisor(|state| async move {
            supervisor_believing_boot(&state, Some("boot-b")).await
        })
        .await;
    assert_eq!(
        listed(&h.client, &session.id).await.status,
        SessionStatus::Error {
            detail,
            failed_run: None,
            agent_ended: false,
        },
        "an exec failure must classify error across a reboot, never interrupted"
    );
}

/// Spec: a launch that never started its agent, and whose row still says
/// `Running` when the host reboots because nothing had read its launch
/// sentinel yet, lists as error afterwards and not as interrupted (R-158VX).
///
/// Why: "interrupted" means that the supervisor lost track of a session last
/// known running (R-RATX7). Here it knows better: the sentinel shows that the
/// agent never started.
///
/// This checks the final status only. It would also pass if the reload first
/// converted the row to `Interrupted` and looked for the sentinel after that,
/// because the same reload reads the sentinel of an interrupted row again and
/// corrects it. What the order of the two steps protects is in
/// `SessionStore::record_boot`'s docs.
#[farhelm_testtrace::test]
async fn a_reboot_never_interrupts_a_row_a_sentinel_already_claims_as_error() {
    let h = harness_believing_boot("boot-a").await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let missing_binary = work.path().join("no-such-farhelm-agent");

    let session = h
        .client
        .create_session_with_extras(
            &work.path().to_string_lossy(),
            unexecutable_agent(&missing_binary),
            None,
            80,
            24,
            farhelm_helm::CreateExtras::default(),
        )
        .await
        .expect("create a session whose invocation cannot exec");

    wait_for_dead_agent(&h.sup, h.state.path(), &session.id).await;
    // Deliberately no `reconcile_for_test` here: a background pass is what
    // records the failed launch, and this harness runs none by itself.
    assert_eq!(
        stored_outcome(&h, &session.id).await,
        LastOutcome::Running,
        "premise: nothing has recorded the failed launch when the reboot lands"
    );

    end_all_terminals(h.state.path()).await;
    let h = h
        .restart_supervisor(|state| async move {
            supervisor_believing_boot(&state, Some("boot-b")).await
        })
        .await;
    let status = listed(&h.client, &session.id).await.status;
    assert!(
        matches!(status, SessionStatus::Error { .. }),
        "a sentinel-bearing launch must classify error even though its row was still \
         `Running` at the exact moment a reboot was detected: {status:?}"
    );
}

/// R-158VX's other half of the error/exited split, pinned directly: an
/// agent whose invocation DOES exec successfully, and then exits with 126
/// or 127 (the codes a shell conventionally uses for "found but not
/// executable" and "command not found" — easy to mistake for exec
/// failure since they LOOK like one), must classify exited, never error.
/// Exit codes alone never carry classification weight; only the
/// sentinel's presence does.
///
/// A listing can show the exit before anything has looked for a launch
/// error, and in-process tests run no periodic pass. So the test runs one
/// once the exit is listed. Specified: after that pass, the listing and the
/// stored outcome are both an exit with that code and no annotation.
#[farhelm_testtrace::test]
async fn exec_that_succeeds_and_exits_126_or_127_is_exited_never_error() {
    let h = harness().await;
    for code in [126, 127] {
        let work = farhelm_teststate::tempdir().expect("workdir");
        let session = h
            .client
            .create_session(
                &work.path().to_string_lossy(),
                &format!("sh -c 'exit {code}'"),
                None,
                80,
                24,
            )
            .await
            .expect("create");
        wait_for_exit_code(&h.client, &session.id, code, 30).await;
        h.sup.reconcile_for_test().await;
        let after = listed(&h.client, &session.id).await;
        assert_eq!(
            after.status,
            SessionStatus::Exited {
                exit_code: Some(code)
            },
            "exit code {code} must classify exited, never error"
        );
        assert_eq!(after.annotation, None, "nobody stopped this session");
        assert_eq!(
            crate::host_terminals::stored_outcome(&h, &session.id).await,
            farhelm_supervisor::store::LastOutcome::Exited {
                exit_code: Some(code),
                annotation: None
            },
            "the durable outcome must agree with the listing"
        );
    }
}

/// PLAN_M3.md item 5's other launch-failure class: a spec that never even
/// reached `exec` at all — missing or malformed, in the shim's own
/// vocabulary (pinned at the unit level in `launch.rs`'s
/// `exec_launch_spec_records_a_sentinel_for_a_malformed_spec` and
/// `..._for_a_missing_spec`) — must classify identically to a real exec
/// failure once the supervisor reads whatever sentinel resulted.
///
/// Planted directly at the sentinel's own derived path
/// (`spec_path_for_session`/`status_path_for_spec`, both public exactly so
/// a test can agree with the shim on where its output lives) rather than
/// raced out of a genuine shim run: `create_session` never itself hands
/// the shim a torn or missing spec (the write-then-launch ordering in
/// `service.rs`'s `create_session` guarantees a valid spec exists before
/// the terminal host that would read it is even started), so reaching this
/// failure class end-to-end would mean deliberately corrupting
/// supervisor-internal state anyway. Planting the sentinel directly tests
/// the piece this PR actually owns — the SUPERVISOR's reader and
/// classifier — independent of which shim code path produced the file,
/// and does so deterministically rather than racing a real launch.
///
/// The session's REAL agent is left running throughout: this also proves
/// a sentinel outranks even a genuinely alive terminal (PLAN_M3.md item 3's
/// "outranks every inference"), which only a fresh `reload_sessions`
/// checks unconditionally — the list path only checks a dead-or-absent
/// terminal's sentinel (`service.rs`'s `ListSessions` handler docs) — so a
/// supervisor restart is what exercises the stronger check.
#[farhelm_testtrace::test]
async fn a_planted_malformed_spec_sentinel_classifies_error_with_its_detail() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    wait_for_live_status(&h.client, &session.id, 30).await;

    let detail = format!(
        "launch spec at /state/launch/{}.json is malformed: EOF while parsing a value",
        session.id
    );
    let status_path = status_path_for_spec(&spec_path_for_launch(h.state.path(), &session.id, 0));
    std::fs::write(&status_path, &detail).expect("plant the sentinel");

    let h = h
        .restart_supervisor(|state| async move {
            supervisor_on(&state)
                .await
                .expect("restart to trigger reload's unconditional sentinel check")
        })
        .await;
    assert_eq!(
        listed(&h.client, &session.id).await.status,
        SessionStatus::Error {
            failed_run: None,
            detail: detail.clone(),
            agent_ended: false,
        },
        "a planted sentinel must classify error with its exact detail, even against a terminal \
         that never stopped being genuinely alive"
    );
    assert!(
        !status_path.exists(),
        "a consumed sentinel is deleted once its Error outcome commits durably"
    );
}

/// Review-swarm fix batch item 5/19: a session `reload_sessions` classifies
/// `Error` via its sentinel must NOT lose its terminal in the process — the
/// bug this pins is that the sentinel branch used to `continue` before
/// ever recording the terminal it had already found, leaving `Attach`
/// refusing a session whose terminal (a host keeping its exited child's
/// screen) genuinely still exists, and
/// `DeleteSession`'s kill sweep with nothing to act on at all (a leaked
/// terminal). Attach must succeed (the exited terminal is viewable, exactly
/// like any other exited session), and delete must actually end the real
/// terminal, not merely drop the row.
#[farhelm_testtrace::test]
async fn a_reload_classified_error_session_keeps_its_terminal_for_attach_and_delete() {
    let h = harness().await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let missing_binary = work.path().join("no-such-farhelm-agent");

    let session = h
        .client
        .create_session_with_extras(
            &work.path().to_string_lossy(),
            unexecutable_agent(&missing_binary),
            None,
            80,
            24,
            farhelm_helm::CreateExtras::default(),
        )
        .await
        .expect("create a session whose invocation cannot exec");
    wait_for_dead_agent(&h.sup, h.state.path(), &session.id).await;

    // Reload — not list — is what this test targets: a fresh supervisor's
    // `reload_sessions` reconciliation is where item 5's bug lived,
    // separately from `ListSessions`'s own (already-correct) sentinel
    // branch.
    let h = h
        .restart_supervisor(|state| async move {
            crate::harness::new_supervisor(
                &state,
                farhelm_bin().into(),
                SupervisorTimeouts::default(),
                scopeless_seams(),
            )
            .await
            .expect("reload onto the sentinel-classified row")
        })
        .await;
    assert!(
        matches!(
            listed(&h.client, &session.id).await.status,
            SessionStatus::Error { .. }
        ),
        "sanity: the reload really did classify this session as error"
    );

    let terminal = RecordedTerminal::of(h.state.path(), &session.id).await;
    assert!(
        terminal.exists().await,
        "the real terminal must still exist going into this test's real assertions"
    );

    // Attach succeeds: the exited terminal genuinely exists, so this is
    // exactly like attaching to any other exited session, not a `NotFound`.
    h.client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("an error-classified session with a real dead terminal must still be attachable");

    h.client.delete_session(&session.id).await.expect("delete");
    assert!(
        !terminal.exists().await,
        "delete must tear down the REAL terminal, not merely drop the row — a session \
         reload never recorded a terminal for has nothing for the kill sweep to find"
    );
}

/// Review-swarm fix batch item 2: a launch sentinel this supervisor CANNOT
/// durably record (its boot-id read failed, so `may_record()` is false for
/// this instance's whole lifetime) must still surface as `error` in a
/// `ListSessions` reply — undurably — rather than silently reporting the
/// stale `Exited` a degraded pass used to fall back to by skipping the
/// sentinel read entirely. Once a LATER supervisor's boot id read succeeds,
/// the same classification lands durably, with the file consumed.
#[farhelm_testtrace::test]
async fn a_sentinel_survives_an_unreadable_boot_id_undurably_then_commits_once_readable() {
    let h = harness_believing_boot("boot-a").await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let missing_binary = work.path().join("no-such-farhelm-agent");

    let session = h
        .client
        .create_session_with_extras(
            &work.path().to_string_lossy(),
            unexecutable_agent(&missing_binary),
            None,
            80,
            24,
            farhelm_helm::CreateExtras::default(),
        )
        .await
        .expect("create a session whose invocation cannot exec");
    wait_for_dead_agent(&h.sup, h.state.path(), &session.id).await;

    let status_path = status_path_for_spec(&spec_path_for_launch(h.state.path(), &session.id, 0));
    assert!(
        status_path.exists(),
        "the shim must have left its sentinel behind by now"
    );

    // A supervisor whose boot-id read fails outright: `may_record()` is
    // false for its whole lifetime (no reboot-vs-same-boot decision could
    // even be made), yet this is exactly the "degraded boot-id" case item
    // 2 requires the list path to still READ the sentinel for.
    let h = h
        .restart_supervisor(|state| async move {
            supervisor_reading_boot(&state, Err("/proc is unavailable")).await
        })
        .await;
    let undurable = listed(&h.client, &session.id).await;
    assert!(
        matches!(undurable.status, SessionStatus::Error { .. }),
        "a degraded supervisor must still SURFACE a sentinel it read, even though it cannot \
         record it: {:?}",
        undurable.status
    );
    assert!(
        status_path.exists(),
        "an undurable classification must retain the sentinel file for a later pass to \
         commit against"
    );

    // A later supervisor whose boot-id read succeeds: the same
    // classification now lands durably, and the file is consumed.
    let h = h
        .restart_supervisor(|state| async move {
            supervisor_believing_boot(&state, Some("boot-a")).await
        })
        .await;
    assert!(
        matches!(
            listed(&h.client, &session.id).await.status,
            SessionStatus::Error { .. }
        ),
        "the classification must also land once recording becomes possible"
    );
    assert!(
        !status_path.exists(),
        "once durably committed, the sentinel file must finally be consumed"
    );
}

/// Review-swarm fix batch item 3(a): `StopSession`'s own dead/absent-terminal
/// exit-recording boundary must check the sentinel FIRST — the failure
/// this pins is a stop committing a plain `ObservedExit` before anything
/// ever reads the sentinel, which terminal-stickiness would then protect
/// forever, permanently hiding an `Error` classification the file already
/// had evidence for. Stop is called BEFORE any list, deliberately: a list
/// is how this supervisor would ordinarily witness the sentinel first, and
/// this test is specifically about the row still being `Running` (no
/// intervening observer at all) when the stop lands.
#[farhelm_testtrace::test]
async fn stop_before_any_list_on_an_exec_failed_session_still_ends_error() {
    let h = harness().await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let missing_binary = work.path().join("no-such-farhelm-agent");

    let session = h
        .client
        .create_session_with_extras(
            &work.path().to_string_lossy(),
            unexecutable_agent(&missing_binary),
            None,
            80,
            24,
            farhelm_helm::CreateExtras::default(),
        )
        .await
        .expect("create a session whose invocation cannot exec");
    wait_for_dead_agent(&h.sup, h.state.path(), &session.id).await;

    // No `list_sessions` call anywhere above: `stop_session` is the FIRST
    // and only observer this row ever gets before its own exit-recording
    // boundary runs.
    h.client
        .stop_session(&session.id)
        .await
        .expect("stop a session whose agent already never started");

    let status = listed(&h.client, &session.id).await.status;
    assert!(
        matches!(status, SessionStatus::Error { .. }),
        "a stop landing before any list must still end error, not a plain exit: {status:?}"
    );
}

/// Unreadable launch evidence must defer persistence without breaking lists.
/// The ticker retains the corrupt file and retries; cached replies still show
/// terminal-derived liveness. Repairing the evidence lets a later reconciliation
/// record the exit, rather than silently misclassifying it during the read error.
#[farhelm_testtrace::test]
async fn a_corrupt_sentinel_defers_reconciliation_but_lists_succeed() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    wait_for_live_status(&h.client, &session.id, 30).await;
    // This fixture needs confirmed absence without reconciling the stored row.
    // A separate connection can take over the host and leave its old runtime
    // permanently unavailable instead. Its owning runtime confirms Gone itself;
    // shutting it down does not consume launch evidence or record an outcome.
    let host = h
        .sup
        .agent_host_for_test(&session.id)
        .await
        .expect("the fixture runs its agent in a terminal host");
    let report = tokio::time::timeout(std::time::Duration::from_secs(30), host.shutdown())
        .await
        .expect("the fixture's terminal host shutdown must finish")
        .expect("the fixture still owns a running terminal host");
    assert!(
        report.ended,
        "fixture terminal host must be gone: {report:?}"
    );
    assert_eq!(host.liveness(), farhelm_supervisor::hosts::Liveness::Gone);
    let status_path = status_path_for_spec(&spec_path_for_launch(h.state.path(), &session.id, 0));
    std::fs::create_dir_all(status_path.parent().unwrap()).unwrap();
    std::fs::write(&status_path, [0xff, 0xfe, 0xfd]).expect("plant corrupt sentinel");
    assert_eq!(
        listed(&h.client, &session.id).await.status,
        SessionStatus::Exited { exit_code: None },
        "fixture premise: the terminal is absent before reconciliation"
    );
    h.sup.reconcile_for_test().await;
    assert!(
        status_path.exists(),
        "failed observation must preserve evidence"
    );
    let store =
        farhelm_supervisor::store::SessionStore::open(&h.state.path().join("supervisor.db"), false)
            .await
            .unwrap();
    assert_eq!(
        store.session(&session.id).await.unwrap().unwrap().outcome,
        farhelm_supervisor::store::LastOutcome::Running,
        "unreadable evidence must not commit an exit"
    );
    std::fs::remove_file(&status_path).unwrap();
    h.sup.reconcile_for_test().await;
    assert!(
        matches!(
            store.session(&session.id).await.unwrap().unwrap().outcome,
            farhelm_supervisor::store::LastOutcome::Exited { .. }
        ),
        "repair permits the next observation to commit"
    );
    assert_eq!(
        listed(&h.client, &session.id).await.status,
        SessionStatus::Exited { exit_code: None }
    );
}

/// Review-swarm fix batch item 13: the dead-or-absent gate itself, both
/// directions in one test. A genuinely ALIVE terminal must never have its
/// sentinel even READ (the live status wins outright, and the planted file
/// is left untouched) — planting a sentinel behind a still-running agent is
/// exactly the scenario that must NOT retroactively classify it error.
/// Once the terminal is absent, reconciliation reads the SAME planted file
/// and the subsequent reply shows error.
#[farhelm_testtrace::test]
async fn the_dead_or_absent_gate_ignores_a_sentinel_behind_a_live_terminal_until_it_dies() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    wait_for_live_status(&h.client, &session.id, 30).await;

    let detail = "exec_failed argv0=/nope errno=2".to_string();
    let status_path = status_path_for_spec(&spec_path_for_launch(h.state.path(), &session.id, 0));
    std::fs::write(&status_path, &detail).expect("plant a sentinel behind a live terminal");
    h.sup.reconcile_for_test().await;

    assert!(
        listed(&h.client, &session.id).await.status.is_live(),
        "a live terminal must win outright; its sentinel is not even consulted"
    );
    assert!(
        status_path.exists(),
        "an unconsulted sentinel must be left completely untouched"
    );

    // Remove the terminal; the next reconciliation reads the same file. As in
    // the corrupt-sentinel test above, end it through its owning runtime and
    // require confirmed absence: ending it through another connection takes
    // the runtime's connection over and can leave it unavailable for good,
    // which reconciliation rightly lists as Unknown rather than as the
    // planted error (seen once on a Tensorlake sandbox, 2026-11-11).
    let host = h
        .sup
        .agent_host_for_test(&session.id)
        .await
        .expect("the fixture runs its agent in a terminal host");
    let report = tokio::time::timeout(std::time::Duration::from_secs(30), host.shutdown())
        .await
        .expect("the fixture's terminal host shutdown must finish")
        .expect("the fixture still owns a running terminal host");
    assert!(
        report.ended,
        "fixture terminal host must be gone: {report:?}"
    );
    assert_eq!(host.liveness(), farhelm_supervisor::hosts::Liveness::Gone);

    h.sup.reconcile_for_test().await;
    let status = listed(&h.client, &session.id).await.status;
    assert_eq!(
        status,
        SessionStatus::Error {
            detail,
            failed_run: None,
            agent_ended: false,
        },
        "once the terminal is gone, the planted sentinel classifies error: {status:?}"
    );
}
