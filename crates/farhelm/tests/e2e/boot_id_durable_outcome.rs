//! Boot-id classification, the durable last-known outcome, and the
//! durable stop annotation across simulated reboots.
//!
//! A reboot is simulated by ending every terminal host of the state
//! directory (`end_all_terminals`), and an exit while no supervisor watches
//! is read from the host runtime's own record of its child. Each restart drains the previous supervisor first
//! (`Harness::restart_supervisor`), since a host serves one supervisor at a
//! time.

use crate::harness::*;

// ---------------------------------------------------------------------
// PLAN_M3.md item 2/4: boot-id classification, the durable last-known
// outcome, and the durable stop annotation.
//
// "Simulated reboot" throughout means two things together, because a real
// reboot does both: the boot id the supervisor reads changes (injected
// through `SupervisorSeams`), and every terminal host is gone. Tests that
// changed only the boot id would leave live terminals behind for the
// reload to find, which is not a reboot at all.
// ---------------------------------------------------------------------

/// A create-lifecycle seam that fails at exactly one stage and lets every
/// other one through (PLAN_M3.md items 2 and 6).
///
/// One stage at a time is the point: each of `CreateStage`'s boundaries
/// leaves durable state in a different shape, and a test that crashed at
/// several of them at once could not tell which shape its assertions were
/// actually about.
pub(crate) fn crash_at(stage: CreateStage) -> CreateCrashSeam {
    Arc::new(move |reached| {
        if reached == stage {
            anyhow::bail!("simulated crash at {stage:?}");
        }
        Ok(())
    })
}

/// A supervisor on an existing state dir whose boot-id source answers
/// `boot` — the stand-in for a machine that has (or has not) rebooted
/// since the last supervisor ran.
///
/// The three answers are deliberately distinct, because M3 treats them
/// differently: `Ok(Some(id))` is a positive identification, `Ok(None)` is
/// a host that publishes no boot id at all (permanently evidence-free),
/// and `Err` is a host that HAS one this read could not get — which must
/// not be allowed to produce the irreversible answers a successful read
/// would.
pub(crate) async fn supervisor_reading_boot(
    state: &std::path::Path,
    boot: Result<Option<&str>, &str>,
) -> Arc<Supervisor> {
    let boot = boot
        .map(|id| id.map(str::to_string))
        .map_err(str::to_string);
    crate::harness::new_supervisor(
        state,
        farhelm_bin().into(),
        SupervisorTimeouts::default(),
        SupervisorSeams {
            boot_id: Arc::new(move || match &boot {
                Ok(id) => Ok(id.clone()),
                Err(e) => Err(anyhow::anyhow!("{e}")),
            }),
            ..scopeless_seams()
        },
    )
    .await
    .expect("supervisor construction on an existing state dir")
}

/// The common case of [`supervisor_reading_boot`]: a host that reports
/// exactly this boot id.
pub(crate) async fn supervisor_believing_boot(
    state: &std::path::Path,
    boot: Option<&str>,
) -> Arc<Supervisor> {
    supervisor_reading_boot(state, Ok(boot)).await
}

/// Like [`harness`], but the supervisor reads `boot` as the host's boot
/// id, so a later supervisor can be told a different one without the test
/// depending on whether this host publishes a real boot id at all.
pub(crate) async fn harness_believing_boot(boot: &str) -> Harness {
    let slot = SLOTS.acquire().await.expect("semaphore is never closed");
    let state = farhelm_teststate::tempdir().expect("tempdir");
    let boot = boot.to_string();
    let sup = crate::harness::new_supervisor(
        state.path(),
        farhelm_bin().into(),
        SupervisorTimeouts::default(),
        SupervisorSeams {
            boot_id: Arc::new(move || Ok(Some(boot.clone()))),
            ..scopeless_seams()
        },
    )
    .await
    .expect("supervisor construction on an existing state dir");
    let client = connect_client(&sup).await;
    Harness {
        client,
        sup,
        state,
        _slot: slot,
    }
}

/// One session out of a listing, by id.
pub(crate) async fn listed(client: &SupervisorClient, id: &str) -> SessionInfo {
    client
        .list_sessions()
        .await
        .expect("list")
        .sessions
        .into_iter()
        .find(|s| s.id == id)
        .unwrap_or_else(|| panic!("session {id} must still be listed"))
}

/// M3 acceptance 2: on the SAME boot, classification is per session and
/// stays M2's live probing — nothing is interrupted, because nothing
/// happened to the host.
///
/// Three sessions, three different fates while no supervisor is watching:
/// one agent exits on its own (its terminal survives holding the code: a
/// terminal host keeps its exited child's status), one has its terminal ended outright (nothing survives to ask),
/// and one is simply left alone. The reloading supervisor must report
/// exactly those three answers — including the true exit code from the
/// surviving terminal, which is the "retained knowledge is not a guess" half
/// of the contract, and exited-UNKNOWN where nothing retained anything.
///
/// The exits deliberately happen without any intervening `list_sessions`:
/// a list is how this supervisor witnesses an exit, so listing first would
/// test the recording path rather than the reload path this test is about.
/// The original runtime therefore observes the exit without recording it,
/// and the replacement must process its own retained exit before the test
/// checks the listing.
#[farhelm_testtrace::test]
async fn same_boot_classification_is_per_session_and_never_interrupted() {
    let h = harness().await;
    let work = farhelm_teststate::tempdir().expect("workdir");

    let exiting = h
        .client
        .create_session(
            &work.path().to_string_lossy(),
            "sh -c 'exit 3'",
            None,
            80,
            24,
        )
        .await
        .expect("create the self-exiting session");
    let (killed, _killed_work) = basic_session(&h).await;
    let (untouched, _untouched_work) = basic_session(&h).await;

    wait_for_dead_agent(&h.sup, h.state.path(), &exiting.id).await;
    end_agent_terminal(Some(&h.sup), h.state.path(), &killed.id).await;

    let h = h
        .restart_supervisor(|state| async move {
            supervisor_on(&state)
                .await
                .expect("second supervisor on the same boot")
        })
        .await;
    let client2 = Arc::clone(&h.client);

    // Asserted against what the terminal ACTUALLY retains: a terminal host
    // keeps its exited child's code, `3`, and the supervisor must report
    // exactly that. A supervisor that fabricated a code, or dropped the one
    // the terminal still had, fails this.
    // Adoption can return before replay delivers the replacement runtime's retained exit.
    wait_for_dead_agent(&h.sup, h.state.path(), &exiting.id).await;
    let retained = agent_exit_code(&h, &exiting.id).await;
    assert_eq!(
        retained,
        Some(3),
        "the terminal host must have kept its child's exit code"
    );
    let exited = listed(&client2, &exiting.id).await;
    assert_eq!(
        exited.status,
        SessionStatus::Exited {
            exit_code: retained
        },
        "the supervisor must report exactly the code the surviving terminal retains — \
         retained knowledge, never a guess and never a loss"
    );
    assert_eq!(
        listed(&client2, &killed.id).await.status,
        SessionStatus::Exited { exit_code: None },
        "nothing survived this session to hold a code, and none may be invented"
    );
    // An untouched session continues live across a supervisor restart.
    // This in-process supervisor has no serve-loop sampler; inspect the
    // terminal directly rather than waiting for a cached live status.
    wait_for_live_agent(&h.sup, h.state.path(), &untouched.id, 30).await;
}

/// M3 acceptance 3 and 5: after a reboot, sessions that were live become
/// **interrupted** — an explicit lost-track state — while sessions that
/// had already ended keep their status, their codes, and their stop
/// annotations. Interrupted then persists: opening it (attach) fails
/// without changing anything, and further supervisor restarts on the same
/// boot leave it exactly as it was.
///
/// The stop annotation riding through this is the durable half of
/// PLAN_M3.md item 4: it was written when the user stopped the session,
/// and the terminal host that stop happened in no longer exists by the time it
/// is read back here — so this proves the annotation comes from the
/// supervisor's own durable record and nowhere else.
#[farhelm_testtrace::test]
async fn a_reboot_interrupts_live_sessions_and_preserves_ended_ones() {
    let h = harness_believing_boot("boot-a").await;
    let (live, _live_work) = basic_session(&h).await;
    let (stopped, _stopped_work) = basic_session(&h).await;
    // Reconcile an ended session before reboot ends its terminal host. The
    // surviving code must be durable knowledge, rather than a reconstruction
    // from a terminal that no longer exists. Liveness polling alone does not
    // establish that recording boundary in this timer-free fixture.
    let work = farhelm_teststate::tempdir().expect("workdir");
    let ended = h
        .client
        .create_session(
            &work.path().to_string_lossy(),
            "sh -c 'exit 3'",
            None,
            80,
            24,
        )
        .await
        .expect("create the self-exiting session");
    let ended_settled = wait_for_exit_code(&h.client, &ended.id, 3, 30).await;
    h.sup.reconcile_for_test().await;

    h.client
        .stop_session(&stopped.id)
        .await
        .expect("stop the session the user ends deliberately");
    let before = listed(&h.client, &stopped.id).await;
    assert_eq!(
        before.annotation.as_deref(),
        Some("stopped by user"),
        "a user-initiated stop annotates the session immediately, not only after a restart"
    );

    // A plain supervisor restart first — same boot, terminals still up, so
    // the stopped session's terminal is still there to be probed. This is
    // the path where a live probe and the durable record BOTH have something
    // to say, and the annotation has to come from the record even though the
    // status comes from the terminal.
    let h = h
        .restart_supervisor(|state| async move {
            supervisor_believing_boot(&state, Some("boot-a")).await
        })
        .await;
    assert_eq!(
        listed(&h.client, &stopped.id).await.annotation.as_deref(),
        Some("stopped by user"),
        "the annotation survives a supervisor restart, not merely a reboot"
    );
    // No reboot happened yet, so the live session's terminal must remain:
    // read without any supervisor, then as the reloaded one holds it (it
    // has no serve-loop sampler to refresh its status).
    assert!(
        RecordedTerminal::of(h.state.path(), &live.id)
            .await
            .exists()
            .await,
        "a same-boot supervisor restart leaves the live session's terminal running"
    );
    wait_for_live_agent(&h.sup, h.state.path(), &live.id, 30).await;

    let ended_before_reboot = listed(&h.client, &ended.id).await.status;
    assert_eq!(
        ended_before_reboot, ended_settled.status,
        "an ended session's status must not change across a same-boot supervisor restart"
    );

    // The reboot: every terminal dies with the host, and the next
    // supervisor reads a different boot id.
    end_all_terminals(h.state.path()).await;
    let h = h
        .restart_supervisor(|state| async move {
            supervisor_believing_boot(&state, Some("boot-b")).await
        })
        .await;
    let client2 = Arc::clone(&h.client);

    let interrupted = listed(&client2, &live.id).await;
    assert_eq!(
        interrupted.status,
        SessionStatus::Interrupted,
        "a session that was running when the host rebooted lost its terminal to that \
         reboot; that is knowable, unlike how (or whether) its agent ended"
    );
    let after = listed(&client2, &stopped.id).await;
    assert!(
        matches!(after.status, SessionStatus::Exited { .. }),
        "an already-ended session keeps its status across a reboot: {after:?}"
    );
    assert_eq!(
        after.annotation.as_deref(),
        Some("stopped by user"),
        "the stop annotation is durable session metadata (R-PWQWX), so it survives the \
         terminal it was recorded against"
    );

    let ended_after = listed(&client2, &ended.id).await;
    assert_eq!(
        ended_after.status, ended_before_reboot,
        "an exit keeps the final status observed before the reboot, even though the terminal that \
         held it is gone"
    );
    assert_eq!(
        ended_after.annotation, None,
        "an agent that ended on its own is never credited to the user"
    );

    // Attaching to an interrupted session fails, and — the part that
    // matters — leaves the classification exactly as it was: nothing
    // relaunches, and nothing gets downgraded to exited-unknown by the
    // attempt. This is R-DYVAN (an interrupted session the user opens and
    // declines to resume stays Interrupted) as far as this PR can go; the
    // resume OFFER itself is item 9.
    // This is intentionally the raw form: the refusal is the premise, so
    // there can be no stream or replay boundary for the ready helper to own.
    let refusal = client2
        .attach_at_boundary(&live.id, 80, 24)
        .await
        .expect_err("an interrupted session has no terminal to attach to")
        .to_string();
    // The helm relays the refusal verbatim as the `detached` reason (the old
    // browser client painted it when it opened the session; the desktop app
    // shows its interrupted card and only logs this text), so its wording is
    // part of the contract: it names the reboot and the way forward, and
    // never claims to know that the agent ended BEFORE the restart — the
    // ordering R-RATX7's "interrupted" exists to leave open.
    // The way forward is worded per the session's restart offer, and this
    // plain-shell session cannot resume anything, so what it is promised is
    // Replace starting it over — never a resume it would not get.
    assert!(
        refusal.contains("host reboot")
            && refusal.contains("Use Replace to start a fresh session."),
        "the refusal must name the reboot and the way forward: {refusal}"
    );
    assert!(
        !refusal.contains("Use Restart"),
        "a session with no captured conversation must not be promised a resume: {refusal}"
    );
    assert!(
        !refusal.contains("after the agent ended"),
        "the refusal must not order the agent's end against the restart: {refusal}"
    );
    assert_eq!(
        listed(&client2, &live.id).await.status,
        SessionStatus::Interrupted,
        "declining the offer changes nothing"
    );

    // A further restart on the SAME boot must not reclassify either.
    let sup3 = supervisor_believing_boot(h.state.path(), Some("boot-b")).await;
    let client3 = connect_client(&sup3).await;
    assert_eq!(
        listed(&client3, &live.id).await.status,
        SessionStatus::Interrupted,
        "interrupted is a durable outcome, not a per-startup inference"
    );
    assert_eq!(
        listed(&client3, &stopped.id).await.annotation.as_deref(),
        Some("stopped by user")
    );
}

/// M3 acceptance 3's pre-M3 clause: a database with no stored boot id
/// (every database written before this milestone) must NOT be read as a
/// reboot on its first M3 startup. There is no evidence either way, and
/// the no-guessing rule cuts both ways — so the same-boot path runs and a
/// still-live session keeps listing as alive.
///
/// Modelled by a first supervisor that reads no boot id at all, which
/// stores nothing, leaving the database in exactly the state a pre-M3 one
/// is in. The second half proves the id really is adopted from then on:
/// once a boot id HAS been stored, a later differing one does interrupt.
#[farhelm_testtrace::test]
async fn a_database_without_a_stored_boot_id_does_not_claim_a_reboot() {
    let slot = SLOTS.acquire().await.expect("semaphore is never closed");
    let state = farhelm_teststate::tempdir().expect("tempdir");
    let sup1 = supervisor_believing_boot(state.path(), None).await;
    let client1 = connect_client(&sup1).await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let session = client1
        .create_session(
            &work.path().to_string_lossy(),
            &fixture_cmd("fake-agent --script basic"),
            None,
            80,
            24,
        )
        .await
        .expect("create");
    // Hand-built rather than through `basic_session`, because this
    // test owns two supervisors over one state dir; the barrier is the
    // same one for the same reason — the live-status check below must be
    // about an agent that execed, not a login shell holding a terminal.
    wait_for_agent_ready_on(&sup1, state.path(), &session.id).await;

    retire_supervisor(state.path(), sup1, client1).await;
    let sup2 = supervisor_believing_boot(state.path(), Some("boot-b")).await;
    let client2 = connect_client(&sup2).await;
    // With nothing stored to compare against, a differing boot id is not
    // evidence of a reboot — and the live terminal proves the point
    // independently of cached status, which has no sampler in this fixture.
    wait_for_live_agent(&sup2, state.path(), &session.id, 30).await;

    // `boot-b` is stored now, so a THIRD boot id is a real reboot.
    end_all_terminals(state.path()).await;
    retire_supervisor(state.path(), sup2, client2).await;
    let sup3 = supervisor_believing_boot(state.path(), Some("boot-c")).await;
    let client3 = connect_client(&sup3).await;
    assert_eq!(
        listed(&client3, &session.id).await.status,
        SessionStatus::Interrupted,
        "once a boot id has been adopted, a change in it is the reboot evidence this \
         classification runs on"
    );
    drop(slot);
}

/// PLAN_M3.md item 2's ordering rule, pinned at the boundary it exists
/// for: the durable **launching** record must be committed BEFORE any
/// external side effect of the launch.
///
/// A crash injected immediately after that commit (the create seam skips
/// every cleanup path a graceful failure would run — a real crash gets no
/// cleanup either) must leave evidence that a launch was attempted. Under
/// M2's ordering there would be nothing at all: the row was written only
/// after the terminal existed, so this crash would have left silence.
///
/// What the next startup does with that evidence is the second half, and
/// it is deliberately NOT "exited": R-158VX's exited means the agent RAN,
/// and a launch whose side effects were never found has not established
/// that. The row stays pending and lists as **unknown** — the honest
/// not-yet-classified answer — until PLAN_M3.md item 3's sentinel can call
/// it an error or item 6's reservation can retry it. Never alive (nothing
/// is running), never interrupted (no reboot happened), and never exited
/// (nothing was observed to run).
#[farhelm_testtrace::test]
async fn a_crash_after_the_launching_record_leaves_evidence_and_stays_pending() {
    let slot = SLOTS.acquire().await.expect("semaphore is never closed");
    let state = farhelm_teststate::tempdir().expect("tempdir");
    let sup1 = crate::harness::new_supervisor(
        state.path(),
        farhelm_bin().into(),
        SupervisorTimeouts::default(),
        SupervisorSeams {
            faults: FaultHooks {
                create_crash: Some(crash_at(CreateStage::AfterRecord)),
                ..FaultHooks::default()
            },
            ..scopeless_seams()
        },
    )
    .await
    .expect("supervisor");
    let client1 = connect_client(&sup1).await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    client1
        .create_session(
            &work.path().to_string_lossy(),
            &fixture_cmd("fake-agent --script basic"),
            None,
            80,
            24,
        )
        .await
        .expect_err("the injected crash must fail the create");

    // Nothing external happened: no terminal host was ever started.
    let hosts = std::fs::read_dir(farhelm_supervisor::hosts::hosts_dir(state.path()))
        .map(|entries| entries.count())
        .unwrap_or(0);
    assert_eq!(
        hosts, 0,
        "the crash landed before the terminal's start, so no host may exist"
    );

    let sup2 = supervisor_on(state.path()).await.expect("the next startup");
    let client2 = connect_client(&sup2).await;
    let listing = client2.list_sessions().await.expect("list");
    assert_eq!(
        listing.sessions.len(),
        1,
        "the launching record is the evidence the crash left behind: {:?}",
        listing.sessions
    );
    assert_eq!(
        listing.sessions[0].status,
        SessionStatus::Unknown,
        "a launch whose side effects were never found has not been shown to have run, so \
         it stays pending rather than claiming an exit"
    );

    // And it stays pending across further restarts — nothing degrades it
    // into a fabricated exit later.
    let sup3 = supervisor_on(state.path())
        .await
        .expect("a further startup");
    let client3 = connect_client(&sup3).await;
    assert_eq!(
        client3.list_sessions().await.expect("list").sessions[0].status,
        SessionStatus::Unknown
    );
    drop(slot);
}

/// PLAN_M3.md item 4 end to end: a stop's annotation is written where the
/// stop happens and read back by a supervisor that never saw it.
///
/// The two sessions are the contrast that gives the assertion meaning: one
/// ends because the user stopped it, the other because its terminal was
/// ended out from under it (a stand-in for any ending the user had nothing
/// to do with). Both come back exited from the fresh supervisor —
/// only one of them says who did it. Without that contrast, an annotation
/// applied to every ended session would pass just as well.
///
/// The reconciliation of a stop INTERRUPTED mid-sweep is a different edge
/// and is pinned where it can be provoked deterministically, against the
/// reload itself, for both of its edges
/// (`service::core::tests::host_terminals::a_stop_request_over_a_live_host_child_is_cleared_by_reload`
/// and `service::core::tests::pending_stop_reload_keeps_startup_annotation_with_and_without_terminal`).
#[farhelm_testtrace::test]
async fn a_stop_annotation_is_written_where_it_happens_and_read_back_elsewhere() {
    let h = harness().await;
    let (stopped, _stopped_work) = basic_session(&h).await;
    let (killed, _killed_work) = basic_session(&h).await;

    h.client.stop_session(&stopped.id).await.expect("stop");
    end_agent_terminal(Some(&h.sup), h.state.path(), &killed.id).await;

    let h = h
        .restart_supervisor(|state| async move {
            supervisor_on(&state).await.expect("the next startup")
        })
        .await;
    let client2 = Arc::clone(&h.client);

    let after = listed(&client2, &stopped.id).await;
    assert!(
        matches!(after.status, SessionStatus::Exited { .. }),
        "the stopped session ended: {after:?}"
    );
    assert_eq!(
        after.annotation.as_deref(),
        Some("stopped by user"),
        "the annotation is durable session metadata, not something the stopping process \
         merely held in memory"
    );

    let other = listed(&client2, &killed.id).await;
    assert!(
        matches!(other.status, SessionStatus::Exited { .. }),
        "the other session ended too: {other:?}"
    );
    assert_eq!(
        other.annotation, None,
        "an ending the user did not cause must never be credited to them"
    );
}

/// The exit-versus-stop race, driven through the REAL handlers rather than
/// the store: exit processing that runs while a `StopSession` is in progress
/// must not leave a session that lists as a plain exit.
///
/// This is the concrete loss seven review lenses converged on. The window
/// is not exotic: the stop's sweep goes on after the agent dies (it waits,
/// looks again and kills what is left), and the supervisor records an exit as
/// soon as the host reports it, so an exit recorded mid-sweep is the ORDINARY
/// case, not a corner one. A listing can show the exit early too, but it
/// never commits an outcome (R-FGV3A), so listing alone cannot lose the
/// annotation.
///
/// Two rules of the store protect the annotation: an exit observed under a
/// pending stop is recorded as stopped, and the stop's own completion adds
/// the annotation to an exit recorded plain. This test sees the combined
/// result, so it can pass while one of them is broken; the store's
/// `transition_policy_covers_every_state_and_transition` checks each alone.
/// An annotation already committed also stays (R-V9P78).
///
/// In-process tests run no periodic pass. The loop below runs one before
/// each listing, all through the stop, to be the observer that
/// gets there first. That makes the overlap likely, not certain: nothing
/// holds the stop open at the moment the agent dies.
///
/// The setup waits for the agent to have actually STARTED
/// (`basic_session`) rather than only for `create` to have replied,
/// and that is not a timing tweak: the subject of this test is a stop of a
/// RUNNING agent, and a launch that died before the exec shim classifies
/// as `Error` — the assertion below then reports the annotation as lost
/// when the session never ran at all (observed 2026-08-18 under
/// full-suite load; see `wait_for_agent_ready`). The barrier turns that
/// upstream failure into a setup failure with its own name.
#[farhelm_testtrace::test]
async fn a_list_polling_through_a_stop_never_erases_the_annotation() {
    // The first pass and listing are the readiness oracle; all later listing
    // errors remain test failures rather than quietly removing the concurrent
    // participant. A pass that fails is only logged, so it would not show here.
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    let poller = h.second_client().await;
    let id = session.id.clone();
    let sup = Arc::clone(&h.sup);
    let (ready, started) = tokio::sync::oneshot::channel();
    let polling = tokio::spawn(async move {
        sup.reconcile_for_test().await;
        poller
            .list_sessions()
            .await
            .expect("the concurrent observer must list successfully");
        ready.send(()).expect("the test must await the observer");
        for _ in 1..500 {
            sup.reconcile_for_test().await;
            poller
                .list_sessions()
                .await
                .expect("concurrent listing must not fail during stop");
            // Short, because the stop goes on for only tens of milliseconds
            // after the agent dies.
            // sleep-ok: pace the finite series of exit passes and listings that races the stop operation.
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
        500
    });
    // A failed or never-scheduled participant cannot count as race coverage.
    tokio::time::timeout(Duration::from_secs(20), started)
        .await
        .expect("the observer never started")
        .expect("the observer failed before its first successful list");
    h.client.stop_session(&session.id).await.expect("stop");
    assert_eq!(polling.await.expect("the poller must not panic"), 500);

    let stopped = listed(&h.client, &id).await;
    assert!(
        matches!(stopped.status, SessionStatus::Exited { .. }),
        "the stop ended the session: {stopped:?}"
    );
    assert_eq!(
        stopped.annotation.as_deref(),
        Some("stopped by user"),
        "no concurrent exit processing may erase who ended this session"
    );

    // And it is DURABLE, not just what this supervisor happens to hold.
    let h = h
        .restart_supervisor(|state| async move {
            supervisor_on(&state).await.expect("the next startup")
        })
        .await;
    let client2 = Arc::clone(&h.client);
    assert_eq!(
        listed(&client2, &id).await.annotation.as_deref(),
        Some("stopped by user")
    );
}

/// Stopping a session whose agent had ALREADY exited on its own must
/// record a plain exit, never the stop annotation: the user pressed stop,
/// but they did not end this run, and R-ZKTPS's annotation says who did.
///
/// Read back through a fresh supervisor because the claim is about the
/// durable record, not about what one process happens to be holding.
#[farhelm_testtrace::test]
async fn stopping_an_already_exited_session_records_no_annotation() {
    let h = harness().await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let session = h
        .client
        .create_session(
            &work.path().to_string_lossy(),
            "sh -c 'exit 5'",
            None,
            80,
            24,
        )
        .await
        .expect("create");
    wait_for_dead_agent(&h.sup, h.state.path(), &session.id).await;

    h.client
        .stop_session(&session.id)
        .await
        .expect("stopping an already-dead session still succeeds");

    let h = h
        .restart_supervisor(|state| async move {
            supervisor_on(&state).await.expect("the next startup")
        })
        .await;
    let client2 = Arc::clone(&h.client);
    let after = listed(&client2, &session.id).await;
    assert!(
        matches!(after.status, SessionStatus::Exited { .. }),
        "the agent had already ended: {after:?}"
    );
    assert_eq!(
        after.annotation, None,
        "the user did not end this run, so nothing may say they did"
    );
}

/// PLAN_M3.md item 2's read-failure clause: a boot id that cannot be READ
/// is not the same as a host that HAS none, and treating it as such would
/// let a transient `/proc` failure produce an irreversible answer — every
/// still-live session durably recorded as exited, on evidence that never
/// arrived.
///
/// The sequence pins both halves: the failed read must neither clear nor
/// replace the stored id (so nothing is reclassified on it), and the
/// LATER successful read of a different id must still see the original
/// stored value and interrupt exactly as it would have without the
/// failure in between.
#[farhelm_testtrace::test]
async fn an_unreadable_boot_id_defers_rather_than_deciding() {
    let h = harness_believing_boot("boot-a").await;
    let (session, _work) = basic_session(&h).await;

    // The reboot happens; the next supervisor cannot read the boot id.
    end_all_terminals(h.state.path()).await;
    let degraded = supervisor_reading_boot(h.state.path(), Err("/proc is unavailable")).await;
    let degraded_client = connect_client(&degraded).await;
    assert_eq!(
        listed(&degraded_client, &session.id).await.status,
        SessionStatus::Exited { exit_code: None },
        "with no boot id to compare, this pass can only report what it can see — and it \
         must not durably decide anything on that"
    );

    // The read succeeds on the next startup: the stored id is still
    // `boot-a`, so the reboot IS detected, and the session that the
    // degraded pass could have written off as a plain exit is correctly
    // interrupted instead.
    let recovered = supervisor_believing_boot(h.state.path(), Some("boot-b")).await;
    let recovered_client = connect_client(&recovered).await;
    assert_eq!(
        listed(&recovered_client, &session.id).await.status,
        SessionStatus::Interrupted,
        "the deferred classification must still be reachable once the read works"
    );
}
