//! What Restart resumes, what Restart with changes and when Restart/Replace
//! must keep a session. The tests use a real supervisor and terminal hosts.
//! Ending every terminal host (`end_all_terminals`) simulates a reboot.

use crate::harness::*;

use crate::boot_id_durable_outcome::listed;
use crate::create_idempotency::handoff_to_new_supervisor;
use crate::hook_identity::{
    ServeTask, attach_ready, hook_log, hook_log_at, report as report_conversation, report_client,
    wait_for_hook_log_words, write_hook_report_client,
};
use crate::structured_launches::{
    FakeHarness, fake_agent_launch, fake_harness, fake_harness_with_script, observed_argv,
};

/// Give compiled vendor names an owned executable and a private fixture home.
///
/// Restart-with compiles `claude` rather than the absolute fixture path used
/// at create. The owned login profile makes that name resolve inside the
/// launch shell without changing this test process's environment or reaching
/// any installed vendor agent. The returned [`ServeTask`] owns the socket
/// accept loop needed by the hook-reporting fixture; callers must keep it
/// alive for hook reports and stop it before handing the supervisor to a
/// successor.
async fn restart_with_harness() -> (Harness, FakeHarness, ServeTask) {
    restart_with_fixture(fake_harness()).await
}

/// Keep the supervisor setup identical while choosing a report-driven wrapper.
/// The fixture must outlive every restarted vendor process it supplies.
async fn restart_with_fixture(fixture: FakeHarness) -> (Harness, FakeHarness, ServeTask) {
    let shell = fixture.bash_shell().to_string_lossy().into_owned();
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            launch_env: vec![
                (
                    "HOME".to_string(),
                    fixture
                        .login_home_with_fake_path()
                        .to_string_lossy()
                        .into_owned(),
                ),
                ("SHELL".to_string(), shell.clone()),
            ],
            launch_shell: Some(shell),
            scopes: Arc::new(farhelm_supervisor::scope::ScopeManager::disabled()),
            ..scopeless_seams()
        },
    )
    .await;
    let accepting = ServeTask::spawn(&h.sup, h.state.path()).await;
    (h, fixture, accepting)
}

/// Create a Claude agent launch whose choices can be changed on resume.
///
/// The executable wrapper carries real argv through the launch path; the launch is the
/// shape the helm's compiler composes, around the fixture's program.
async fn structured_claude_session(h: &Harness, fixture: &FakeHarness) -> SessionInfo {
    let selection = farhelm_proto::LaunchSelection {
        custom_agent: None,
        guarded_reviewer: None,
        permission_flags: None,
        harness: farhelm_proto::LaunchHarness::Claude,
        model: None,
        effort: None,
        permissions: None,
        wrapper_prefix: None,
        container: None,
        workspace_trust: None,
    };
    h.client
        .create_session_with_extras(
            &fixture.work().to_string_lossy(),
            fake_agent_launch(&fixture.hook_invocation(&selection), selection),
            None,
            WIDE_COLS,
            ROWS,
            farhelm_helm::CreateExtras::default(),
        )
        .await
        .expect("create structured Claude session")
}

/// Read the launch settings a later supervisor or restart will actually use.
///
/// A visible reply alone cannot prove a refusal left SQLite untouched, and
/// the live entry can differ from the row while a relaunch is in progress.
async fn durable_launch_bundle(h: &Harness, id: &str) -> farhelm_proto::SessionLaunch {
    SessionStore::open(&h.state.path().join("supervisor.db"), false)
        .await
        .expect("open durable store")
        .session(id)
        .await
        .expect("read durable session")
        .expect("session remains stored")
        .launch
}

/// The agent launch the helm composes for `selection`, as Restart with
/// sends it.
fn composed(selection: farhelm_proto::LaunchSelection) -> farhelm_proto::SessionLaunch {
    farhelm_helm::compile_agent_launch(selection).expect("the catalog composes the selection")
}

/// Malformed transient commands must be refused before the old agent is stopped.
/// A live echo on the original attachment and an unchanged generation distinguish
/// admission refusal from stopping and then failing to launch a replacement.
#[farhelm_testtrace::test]
async fn named_restart_with_refuses_malformed_argv_without_stopping_the_old_run() {
    let (h, fixture, _accepting) = restart_with_harness().await;
    let session = structured_claude_session(&h, &fixture).await;
    let ordinary = composed(session.launch.agent_selection().unwrap().clone());
    let generation = snapshot_of(&h, &session.id).await.generation;
    let (channel, mut stream, mut seen) = attach_ready(&h, &session).await;
    for (index, argv) in [
        vec!["claude", "--resume", "{conversation}", "{farhelm_args}"],
        vec!["claude", "--resume", "target"],
        vec!["claude", "{farhelm_args}", "{farhelm_args}"],
        vec!["{farhelm_args}", "target"],
    ]
    .into_iter()
    .enumerate()
    {
        let error = h
            .client
            .restart_session_named(
                &session.id,
                true,
                Some(ordinary.clone()),
                None,
                Some(farhelm_proto::NamedConversationStart {
                    conversation: "target".into(),
                    argv: argv.into_iter().map(str::to_owned).collect(),
                }),
            )
            .await
            .expect_err("malformed argv must be refused at admission");
        assert_eq!(
            error.downcast_ref::<SupervisorError>().unwrap().kind(),
            ErrorKind::InvalidRequest
        );
        assert_eq!(snapshot_of(&h, &session.id).await.generation, generation);
        let from = seen.len();
        let marker = format!("named-refusal-live-{index}");
        h.client
            .send_keys(channel, format!("{marker}\r").into_bytes())
            .await;
        crate::hook_identity::wait_for_after_from(
            &mut stream,
            &mut seen,
            from,
            "echo:",
            &marker,
            10,
        )
        .await;
    }
}

/// A supplied conversation must work even when reporting never captured one.
/// It changes only this start; reports still establish identity, an existing
/// capture survives until that report, and a later clone uses the ordinary
/// fresh command. Real launched argv distinguishes a literal selector from shell
/// interpretation and the store checks distinguish capture from request data.
///
/// The test finds the restart's argv by the wrapper's generation number, and
/// the wrapper bumps that counter only once it runs. A create returns while
/// the first launch can still be inside `farhelm internal launch`, so a
/// restart sent straight away may stop that launch before the wrapper ever
/// counts it. The relaunch is then generation one, and waiting for generation
/// two times out even though the restart itself worked. That race failed most
/// runs on a cloud sandbox (FLAKES.md, 2026-11-02), so both premises must see
/// generation one before restarting.
#[farhelm_testtrace::test]
async fn named_restart_with_uses_the_requested_target_and_only_reports_capture_it() {
    for captured in [false, true] {
        // The wrapper's counter spans sessions, so each capture premise gets
        // its own fixture. Generation two identifies this exact restart only
        // once generation one has run, which each branch below establishes
        // before the restart is sent.
        let (h, fixture, _accepting) =
            restart_with_fixture(fake_harness_with_script("hook-report")).await;
        let session = structured_claude_session(&h, &fixture).await;
        let old = if captured {
            // A conversation report comes from the running fake agent, so a
            // capture already implies the wrapper counted generation one.
            Some(captured_claude_conversation(&h, &session).await)
        } else {
            // Nothing else here waits for the first launch to reach the
            // wrapper; see the docstring for what goes wrong without this.
            observed_argv(&h, &session.id, 1).await;
            None
        };
        let before = snapshot_of(&h, &session.id).await;
        assert_eq!(before.captured_conversation, old, "fixture capture premise");
        let ordinary = composed(session.launch.agent_selection().unwrap().clone());
        let value = "named;literal$id";
        let named = farhelm_proto::NamedConversationStart {
            conversation: value.into(),
            argv: farhelm_supervisor::agent_kind::IntegrationSnapshot::of(&ordinary)
                .filled_named_resume_argv(value)
                .unwrap(),
        };
        let restarted = h
            .client
            .restart_session_named(&session.id, true, Some(ordinary.clone()), None, Some(named))
            .await
            .unwrap();
        let words = shell_words::split(&observed_argv(&h, &session.id, 2).await).unwrap();
        assert!(
            words.windows(2).any(|pair| pair == ["--resume", value]),
            "one literal argv: {words:?}"
        );
        assert_eq!(durable_launch_bundle(&h, &session.id).await, ordinary);
        assert_eq!(
            snapshot_of(&h, &session.id).await.captured_conversation,
            old,
            "request text never establishes capture"
        );
        let (channel, mut stream, mut seen) = attach_ready(&h, &restarted).await;
        report_conversation(&h, channel, &mut stream, &mut seen, "new-report").await;
        assert_eq!(
            snapshot_of(&h, &session.id)
                .await
                .captured_conversation
                .as_deref(),
            Some("new-report")
        );
        let cloned = h
            .client
            .create_session_with_extras(
                &fixture.work().to_string_lossy(),
                ordinary.clone(),
                None,
                WIDE_COLS,
                ROWS,
                farhelm_helm::CreateExtras::default(),
            )
            .await
            .unwrap();
        // The same wrapper has served the original start and named restart;
        // its third post-exec witness belongs to this independent clone.
        let clone_words = shell_words::split(&observed_argv(&h, &cloned.id, 3).await).unwrap();
        assert!(
            !clone_words
                .iter()
                .any(|word| word == "--resume" || word == value),
            "clone must start fresh: {clone_words:?}"
        );
    }
}

/// A named create runs its resume-shaped command once while recording the
/// ordinary launch. Its key must replay that same process and refuse a changed
/// target, and only a later report may create the captured identity.
#[farhelm_testtrace::test]
async fn named_create_runs_once_and_reports_identity_without_changing_saved_launch() {
    let (h, fixture, _accepting) = restart_with_harness().await;
    let selection = farhelm_proto::LaunchSelection {
        custom_agent: None,
        harness: farhelm_proto::LaunchHarness::Claude,
        model: None,
        effort: None,
        permissions: None,
        wrapper_prefix: None,
        container: None,
        workspace_trust: None,
        guarded_reviewer: None,
        permission_flags: None,
    };
    let ordinary = fake_agent_launch(&fixture.hook_invocation(&selection), selection);
    let named = |target: &str| farhelm_proto::NamedConversationStart {
        conversation: target.into(),
        argv: farhelm_supervisor::agent_kind::IntegrationSnapshot::of(&ordinary)
            .filled_named_resume_argv(target)
            .unwrap(),
    };
    let create = async |target: &str| {
        h.client
            .create_session_with_extras(
                &fixture.work().to_string_lossy(),
                ordinary.clone(),
                None,
                WIDE_COLS,
                ROWS,
                farhelm_helm::CreateExtras {
                    named_start: Some(named(target)),
                    intent_key: Some("named-create-key".into()),
                    ..Default::default()
                },
            )
            .await
    };
    let created = create("requested-target").await.unwrap();
    let words = shell_words::split(&observed_argv(&h, &created.id, 1).await).unwrap();
    assert!(
        words
            .windows(2)
            .any(|pair| pair == ["--resume", "requested-target"])
    );
    assert_eq!(durable_launch_bundle(&h, &created.id).await, ordinary);
    assert_eq!(
        snapshot_of(&h, &created.id).await.captured_conversation,
        None,
        "a named start is not a report"
    );
    assert_eq!(create("requested-target").await.unwrap().id, created.id);
    let changed = create("other-target").await.unwrap_err();
    assert_eq!(
        changed.downcast_ref::<SupervisorError>().unwrap().kind(),
        ErrorKind::Conflict
    );
    let (channel, mut stream, mut seen) = attach_ready(&h, &created).await;
    report_conversation(&h, channel, &mut stream, &mut seen, "reported-target").await;
    assert_eq!(
        snapshot_of(&h, &created.id)
            .await
            .captured_conversation
            .as_deref(),
        Some("reported-target")
    );
}

/// Establish the reported identity before any restart-with assertion uses it.
///
/// The test chooses an id no record carries and reports it through the hook,
/// so only an accepted report can make the session resumable.
async fn captured_claude_conversation(h: &Harness, session: &SessionInfo) -> String {
    let (channel, mut stream, mut seen) = attach_ready(h, session).await;
    let conversation = "restart-report";
    report_conversation(h, channel, &mut stream, &mut seen, conversation).await;
    let snapshot = snapshot_of(h, &session.id).await;
    assert_eq!(
        snapshot.captured_conversation.as_deref(),
        Some(conversation),
        "the explicit report must supply the identity; {}",
        hook_log(h, &session.id)
    );
    assert_eq!(snapshot.restart_offer, farhelm_proto::RestartOffer::Resume);
    conversation.to_string()
}

/// An exit can reach the list while the first conversation report is still on disk.
/// A marked Replace must pick up that report and leave the resumable session and
/// its terminal intact. Choosing Replace on the same row still starts over.
#[farhelm_testtrace::test]
async fn bulk_replace_keeps_a_session_whose_first_report_is_waiting_at_exit() {
    use crate::agent_listing_real_stack::{await_local_host, bare_session_id};
    use crate::hook_identity::hook_session;
    use farhelm_proto::{RestartOffer, ui_channel::SessionList};
    use serde_json::json;

    // A failed watch leaves periodic reconciliation as the backstop. Keep
    // that first tick out of the test so the request has to drain the report.
    let interval = Duration::from_secs(600);
    let (h, fixtures) = fixture_harness_with_seams(|seams| {
        seams.ticker_interval = interval;
        seams.faults.report_watch_creation = Some(Arc::new(|| anyhow::bail!("watch unavailable")));
    })
    .await;
    let started = tokio::time::Instant::now();
    let serving = ServeTask::spawn(&h.sup, h.state.path()).await;
    let helm = start_helm(h.state.path()).await;
    let client = helm.client();
    await_local_host(&client, &helm.base).await;
    let work = farhelm_teststate::tempdir().unwrap();
    let source = hook_session(&h, &fixtures, work.path()).await;
    let (channel, mut stream, mut seen) = attach_ready(&h, &source).await;
    let conversation = "conv-bulk-replace";
    // The usual report helper would reconcile before the agent exits.
    write_hook_report_client(
        &h.client,
        channel,
        &mut stream,
        &mut seen,
        "report",
        conversation,
    )
    .await;
    h.client.send_keys(channel, b"quit\r".to_vec()).await;

    let sessions = format!("{}/api/sessions", helm.base);
    let listing = wait_for_listing_with(
        || async { Ok(serde_json::from_value(get_json(&client, &sessions).await)?) },
        45,
        "the helm lists the hook-reporting agent's clean exit",
        |list: &SessionList| {
            list.sessions.len() == 1
                && list.sessions[0].info.status == SessionStatus::Exited { exit_code: Some(0) }
        },
    )
    .await;
    let shown = &listing.sessions[0].info;
    assert_eq!(bare_session_id(&shown.id), source.id);
    assert_eq!(shown.restart_offer, RestartOffer::NotCaptured);
    assert!(shown.tabs.is_empty());
    let terminal = agent_terminal_identity(&h, &source.id).await;
    let pending = farhelm_supervisor::hook_report::session_dir(h.state.path(), &source.id)
        .unwrap()
        .join("latest.json");
    assert!(pending.is_file(), "{}", hook_log(&h, &source.id));
    let before = snapshot_of(&h, &source.id).await;
    assert_eq!(before.captured_conversation, None);
    assert_eq!(before.restart_offer, RestartOffer::NotCaptured);

    let url = format!("{sessions}/{}/replace", shown.id);
    let (status, body) = post(
        &client,
        &url,
        json!({"bulk": true, "only_if_nothing_alive": true}),
    )
    .await;
    assert!(
        started.elapsed() < interval,
        "a periodic tick could have drained the report"
    );
    assert_eq!(
        status,
        reqwest::StatusCode::CONFLICT,
        "{body}, {}",
        hook_log(&h, &source.id)
    );
    assert!(body.contains("Use Restart"), "{body}");
    let kept = h.client.list_sessions().await.unwrap().sessions;
    assert_eq!(kept.len(), 1, "refuse before creating a replacement");
    assert_eq!(kept[0].id, source.id);
    assert_eq!(kept[0].status, shown.status);
    assert_eq!(kept[0].restart_offer, RestartOffer::Resume);
    assert_eq!(agent_terminal_identity(&h, &source.id).await, terminal);
    assert_eq!(
        snapshot_of(&h, &source.id)
            .await
            .captured_conversation
            .as_deref(),
        Some(conversation),
        "{}",
        hook_log(&h, &source.id)
    );

    // Repeat with the same Delete guard and the user's explicit choice to start over.
    let (status, body) = post(&client, &url, json!({"only_if_nothing_alive": true})).await;
    assert!(status.is_success(), "{body}");
    let replacement: SessionInfo = serde_json::from_str(&body).unwrap();
    assert_ne!(replacement.id, shown.id);
    let remaining = h.client.list_sessions().await.unwrap().sessions;
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].id, bare_session_id(&replacement.id));
    helm.stop().await;
    serving.stop().await;
}

/// The user-visible bug this guards: Claude reports its conversation as it starts but saves it only once a prompt is
/// submitted, so a Restart before that ran `claude --resume` for a conversation that did not exist, which failed and
/// left an empty terminal. Specified, end to end through the injected hook with a `transcript_path` as real Claude
/// sends it: a reported conversation whose transcript does not exist is stored with its transcript, and Restart runs
/// the session's start command (no `--resume` in the relaunched argv) and clears that capture, so until the new Claude
/// reports, the session offers no Restart and a Restart is refused; once the new Claude has written its record and
/// reported it the same way, the next Restart resumes exactly that conversation. The refusal matters because a kept
/// capture would send that Restart to the same missing file and start over, abandoning a new run that never reported.
#[farhelm_testtrace::test]
async fn a_claude_restart_starts_fresh_until_claude_saves_then_resumes() {
    let (h, fixture, _accepting) = restart_with_harness().await;
    let session = structured_claude_session(&h, &fixture).await;
    let (chan, mut rx, mut seen) = attach_ready(&h, &session).await;
    write_hook_report_client(
        &h.client,
        chan,
        &mut rx,
        &mut seen,
        "report-transcript",
        "never-saved",
    )
    .await;
    h.sup.reconcile_for_test().await;
    let snapshot = snapshot_of(&h, &session.id).await;
    let stored = snapshot
        .captured_conversation
        .clone()
        .expect("the report was captured");
    let transcript = |stored: &str| {
        farhelm_supervisor::agent_kind::parse_locator(
            farhelm_supervisor::agent_kind::LocatorVendor::Claude,
            stored,
        )
        .ok()
        .and_then(|locator| locator.session_file)
        .map(std::path::PathBuf::from)
    };
    let unsaved = transcript(&stored).unwrap_or_else(|| {
        panic!(
            "the premise: the capture carries the reported transcript: {stored}; {}",
            hook_log(&h, &session.id)
        )
    });
    assert!(
        !unsaved.exists(),
        "the premise: nothing was saved at {}",
        unsaved.display()
    );
    assert_eq!(snapshot.restart_offer, farhelm_proto::RestartOffer::Resume);

    h.client
        .restart_session(&session.id, true)
        .await
        .expect("restart before the first prompt");
    let fresh = shell_words::split(&observed_argv(&h, &session.id, 2).await).expect("fresh argv");
    assert!(
        !fresh.iter().any(|word| word == "--resume"),
        "nothing was saved, so the start command runs: {fresh:?}"
    );
    // The fresh start cleared the never-saved conversation (R-XV9Y4), and the new run has not reported yet: the
    // fixture writes its record on the liveness token but reports only when told to below. Until it does, Restart is
    // unavailable rather than another fresh start (R-S249S).
    let unreported = snapshot_of(&h, &session.id).await;
    assert_eq!(
        unreported.captured_conversation, None,
        "the fresh start clears the old capture"
    );
    assert_eq!(
        unreported.restart_offer,
        farhelm_proto::RestartOffer::NotCaptured
    );
    let refused = h
        .client
        .restart_session(&session.id, true)
        .await
        .expect_err("a fresh run that has not reported cannot be restarted");
    let refused = refused
        .downcast_ref::<SupervisorError>()
        .expect("the refusal carries its classification");
    assert_eq!(refused.kind(), ErrorKind::Conflict, "{}", refused.message());

    // The new Claude writes its record on its first input and is then reported with its transcript. That input was
    // already typed: `observed_argv`'s liveness exchange above sends this generation a token, which the fixture takes
    // as its first prompt. The marker is read from this attachment's replay, where it last appears (grid text redraws
    // whole rows); this generation is the only one that received input, so only it can have written a record.
    let (chan, mut rx, mut seen) = attach_ready(&h, &session).await;
    wait_for(&mut rx, &mut seen, "RECORD-WRITTEN:", 20).await;
    let written = String::from_utf8_lossy(&seen).into_owned();
    let saved: String = written
        .rsplit("RECORD-WRITTEN:")
        .next()
        .expect("the first prompt wrote the fixture's record")
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect();
    assert!(!saved.is_empty(), "the record's id: {written}");
    write_hook_report_client(
        &h.client,
        chan,
        &mut rx,
        &mut seen,
        "report-transcript",
        &saved,
    )
    .await;
    h.sup.reconcile_for_test().await;
    let stored = snapshot_of(&h, &session.id)
        .await
        .captured_conversation
        .expect("the second report was captured");
    let saved_at =
        transcript(&stored).unwrap_or_else(|| panic!("the second capture's transcript: {stored}"));
    assert!(
        stored.contains(&saved) && saved_at.is_file(),
        "the premise: the new conversation is captured with the record it wrote: {stored}"
    );

    h.client
        .restart_session(&session.id, true)
        .await
        .expect("restart after the first prompt");
    let resumed =
        shell_words::split(&observed_argv(&h, &session.id, 3).await).expect("resumed argv");
    assert!(
        resumed
            .windows(2)
            .any(|pair| pair == ["--resume", saved.as_str()]),
        "the saved conversation resumes: {resumed:?}"
    );
}

/// A refused override changes neither the running agent nor the launch
/// settings later restarts use.
///
/// Every refusal checked here is decided before Restart with stops anything
/// (R-8J5JV, R-VE4WN, R-19H3A), so the agent must still be the same process
/// of the same launch generation afterwards. A refusal that came after the
/// stop would read the same to the caller and cost the user their running
/// agent. The conflict classification and the durable row are checked too,
/// so a plausible error message cannot hide an accidental store write.
async fn assert_restart_with_refused(
    h: &Harness,
    session: &SessionInfo,
    launch: farhelm_proto::SessionLaunch,
    says: &str,
) {
    let before = durable_launch_bundle(h, &session.id).await;
    assert!(
        listed(&h.client, &session.id).await.status.is_live(),
        "premise: the agent runs, so a refusal has something to spare"
    );
    let pid = agent_pid(h, &session.id).await;
    let generation = snapshot_of(h, &session.id).await.generation;
    let error = h
        .client
        .restart_session_with(&session.id, true, Some(launch), None)
        .await
        .expect_err("invalid restart-with must be refused");
    assert_eq!(
        error
            .downcast_ref::<SupervisorError>()
            .expect("supervisor classifies the refusal")
            .kind(),
        ErrorKind::Conflict
    );
    // Every refusal here is a Conflict, so the message is what tells WHICH
    // rule refused: a kind change, a type change, or the offer.
    assert!(
        error.to_string().contains(says),
        "the refusal must be the one this case is about ({says:?}): {error:#}"
    );
    assert_eq!(durable_launch_bundle(h, &session.id).await, before);
    let live = listed(&h.client, &session.id).await;
    assert_eq!(live.launch, before);
    assert!(
        live.status.is_live(),
        "the agent outlives the refusal: {live:?}"
    );
    // The process itself is asked too: a stop confirms the death before the
    // exit record that the listing and `agent_has_exited` go by has arrived.
    assert!(
        !process_is_gone(pid)
            && !agent_has_exited(h, &session.id).await
            && agent_pid(h, &session.id).await == pid,
        "the refusal must leave the agent's own process {pid} running"
    );
    assert_eq!(
        snapshot_of(h, &session.id).await.generation,
        generation,
        "a refused restart opens no launch generation"
    );
}

/// A successful override must become both this run's metadata and the next run's default.
///
/// This catches a store-only update whose live `Arc` stays stale: the first
/// reply, a fresh list, and a second plain restart must all name YOLO, while
/// the two relaunched processes receive the flag and captured resume selector.
#[farhelm_testtrace::test]
async fn restart_with_claude_yolo_updates_live_and_future_restarts() {
    let (h, fixture, _accepting) = restart_with_harness().await;
    let session = structured_claude_session(&h, &fixture).await;
    let conversation = captured_claude_conversation(&h, &session).await;
    let mut yolo = session
        .launch
        .agent_selection()
        .cloned()
        .expect("agent launch premise");
    yolo.permissions = Some(farhelm_proto::LaunchPermission::Yolo);

    let restarted = h
        .client
        .restart_session_with(&session.id, true, Some(composed(yolo.clone())), None)
        .await
        .expect("restart with new permissions");
    assert_eq!(restarted.launch.agent_selection(), Some(&yolo));
    assert_eq!(
        restarted.invocation,
        "claude --dangerously-skip-permissions"
    );
    let first_argv = observed_argv(&h, &session.id, 2).await;
    let first_words = shell_words::split(&first_argv).expect("first resumed argv");
    assert!(first_words.contains(&"--dangerously-skip-permissions".to_string()));
    assert!(
        first_words
            .windows(2)
            .any(|pair| pair == ["--resume", &conversation])
    );

    let listed = listed(&h.client, &session.id).await;
    assert_eq!(listed.launch.agent_selection(), Some(&yolo));
    assert_eq!(listed.invocation, restarted.invocation);
    let stored = durable_launch_bundle(&h, &session.id).await;
    assert_eq!(stored.display_command(), restarted.invocation);
    assert_eq!(stored.agent_selection(), Some(&yolo));

    let second = h
        .client
        .restart_session(&session.id, true)
        .await
        .expect("plain restart uses saved settings");
    assert_eq!(second.launch.agent_selection(), Some(&yolo));
    assert_eq!(second.invocation, restarted.invocation);
    let second_words =
        shell_words::split(&observed_argv(&h, &session.id, 3).await).expect("second resumed argv");
    assert!(second_words.contains(&"--dangerously-skip-permissions".to_string()));
    assert!(
        second_words
            .windows(2)
            .any(|pair| pair == ["--resume", &conversation])
    );
}

/// Restart with keeps the launch kind: a command launch that can resume is
/// refused an agent launch, and its stored launch is left alone.
///
/// Why: R-2S4A6 keeps the launch kind, agent type, host and folder fixed
/// across Restart with; Replace with is how a session changes kind. The
/// refusal must leave the durable row untouched even after the captured
/// conversation makes a normal Resume legal.
#[farhelm_testtrace::test]
async fn restart_with_refuses_a_launch_kind_change_without_changing_settings() {
    let (h, fixture, _accepting) = restart_with_harness().await;
    let work = farhelm_teststate::tempdir().expect("command workdir");
    let selection = farhelm_proto::LaunchSelection {
        custom_agent: None,
        guarded_reviewer: None,
        permission_flags: None,
        harness: farhelm_proto::LaunchHarness::Claude,
        model: None,
        effort: None,
        permissions: None,
        wrapper_prefix: None,
        container: None,
        workspace_trust: None,
    };
    let invocation = fixture.hook_invocation(&selection);
    let session = h
        .client
        .create_session_with_extras(
            &work.path().to_string_lossy(),
            declared_command(
                &format!("{invocation} {{farhelm_args}}"),
                farhelm_proto::LaunchHarness::Claude,
                Some(&format!(
                    "{invocation} --resume {{conversation}} {{farhelm_args}}"
                )),
            ),
            None,
            WIDE_COLS,
            ROWS,
            farhelm_helm::CreateExtras::default(),
        )
        .await
        .expect("create a Claude command launch");
    assert_eq!(
        session.launch.launch_kind(),
        farhelm_proto::LaunchKind::Command,
        "premise: the session is a command launch"
    );
    captured_claude_conversation(&h, &session).await;
    assert_restart_with_refused(
        &h,
        &session,
        composed(farhelm_proto::LaunchSelection {
            permissions: Some(farhelm_proto::LaunchPermission::Yolo),
            ..selection
        }),
        "can't switch between Agent and Command",
    )
    .await;
}

/// Captured identity does not permit a harness swap.
///
/// The conflict must leave the saved bundle alone, so the session can still
/// resume with its original Claude settings afterwards.
#[farhelm_testtrace::test]
async fn restart_with_refuses_a_harness_mismatch() {
    let (h, fixture, _accepting) = restart_with_harness().await;
    let session = structured_claude_session(&h, &fixture).await;
    captured_claude_conversation(&h, &session).await;
    let mut wrong_harness = session
        .launch
        .agent_selection()
        .cloned()
        .expect("agent launch premise");
    wrong_harness.harness = farhelm_proto::LaunchHarness::Codex;
    assert_restart_with_refused(
        &h,
        &session,
        composed(wrong_harness),
        "can't change the agent or shell selection",
    )
    .await;
}

/// Restart-with needs an actual captured conversation, not merely a structured launch.
///
/// A ready process that has reported nothing cannot resume, so Restart with
/// is unavailable; its stored selection and invocation must survive a
/// refused override.
#[farhelm_testtrace::test]
async fn restart_with_refuses_a_non_resume_offer_without_changing_settings() {
    let (h, fixture, _accepting) = restart_with_harness().await;
    let session = structured_claude_session(&h, &fixture).await;
    observed_argv(&h, &session.id, 1).await;
    assert_eq!(
        listed(&h.client, &session.id).await.restart_offer,
        farhelm_proto::RestartOffer::NotCaptured
    );
    let mut yolo = session
        .launch
        .agent_selection()
        .cloned()
        .expect("agent launch premise");
    yolo.permissions = Some(farhelm_proto::LaunchPermission::Yolo);
    assert_restart_with_refused(&h, &session, composed(yolo), "cannot be restarted").await;
}

/// Send one Restart with launch exactly as given, over a connection of its
/// own, and return the supervisor's answer.
///
/// The helm composes every agent launch it sends from a catalog selection,
/// so it cannot produce the malformed launches a broken or hostile client
/// could; this writes the `RestartSession` frame directly, the way the
/// rename tests drive their verb.
/// Unsolicited session notifications can precede the answer on this connection;
/// only a reply to request 1 answers the restart. All frames share one deadline.
async fn raw_restart_with(
    sup: &Arc<Supervisor>,
    session: &SessionInfo,
    launch: farhelm_proto::SessionLaunch,
) -> ControlMsg {
    let (client_side, server_side) = tokio::io::duplex(1 << 20);
    let sup = Arc::clone(sup);
    tokio::spawn(async move {
        let _ = handle_connection(sup, server_side).await;
    });
    let (read_half, write_half) = tokio::io::split(client_side);
    let mut reader = FrameReader::new(read_half);
    let mut writer = FrameWriter::new(write_half);
    handshake(&mut reader, &mut writer, "helm")
        .await
        .expect("handshake");
    writer
        .write_control(&ControlMsg::RestartSession {
            goal_consent: None,
            bulk: false,
            extra_instructions: None,
            setup_persistent_hooks: Default::default(),
            named_start: None,
            req_id: 1,
            session_id: session.id.clone(),
            stop_if_running: true,
            with: Some(launch),
            expected_launch: None,
            expected_agent_instance: session.agent_instance.clone(),
        })
        .await
        .expect("write restart-with");
    let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
    loop {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        let frame = tokio::time::timeout(remaining, reader.read_frame())
            .await
            .expect("timed out waiting for the restart-with reply")
            .expect("read frame")
            .expect("connection closed before the restart-with was answered");
        if frame.kind == FrameKind::Control {
            let message = parse_control(&frame).expect("parse control");
            if message.reply_req_id() == Some(1) {
                return message;
            }
        }
    }
}

/// Why: Restart with stores its new launch, and loading refuses a row that
/// fails create's checks, so one bad launch would have left the supervisor
/// unable to load its sessions after its next restart. Spec (R-19H3A:
/// "Restart with validates the edited launch as a create would before
/// stopping anything"): on a session where Restart with is otherwise
/// allowed (an agent launch, same agent type, Resume offer with a captured
/// conversation), a launch whose resume or start command has
/// `{conversation}` as its program is refused as `InvalidRequest`; the
/// running agent is not stopped, the stored launch is unchanged, and a
/// fresh supervisor over the same state loads the session.
#[farhelm_testtrace::test]
async fn restart_with_refuses_a_bundle_loading_would_refuse_and_stops_nothing() {
    let (h, fixture, accepting) = restart_with_harness().await;
    let session = structured_claude_session(&h, &fixture).await;
    captured_claude_conversation(&h, &session).await;
    let before = durable_launch_bundle(&h, &session.id).await;
    let selection = session
        .launch
        .agent_selection()
        .cloned()
        .expect("agent launch premise");
    let conversation = farhelm_supervisor::agent_kind::CONVERSATION_PLACEHOLDER;
    let argv = |words: &[&str]| {
        words
            .iter()
            .map(|word| word.to_string())
            .collect::<Vec<_>>()
    };
    for (label, start, resume) in [
        (
            "resume program",
            argv(&["claude", "{farhelm_args}"]),
            argv(&[conversation, "--resume", "{farhelm_args}"]),
        ),
        (
            "start program",
            argv(&[conversation, "{farhelm_args}"]),
            argv(&["claude", "--resume", conversation, "{farhelm_args}"]),
        ),
    ] {
        let launch = farhelm_proto::SessionLaunch::Agent {
            custom_reporting: None,
            selection: selection.clone(),
            start,
            resume: Some(resume),
        };
        match raw_restart_with(&h.sup, &session, launch).await {
            ControlMsg::Error { kind, message, .. } => {
                assert_eq!(kind, ErrorKind::InvalidRequest, "{label}: {message}");
                assert!(
                    message.contains(conversation),
                    "{label}: the refusal names the placeholder: {message}"
                );
            }
            other => panic!("{label}: expected a refusal, got {other:?}"),
        }
        assert_eq!(
            durable_launch_bundle(&h, &session.id).await,
            before,
            "{label}: the stored launch is unchanged"
        );
        let live = listed(&h.client, &session.id).await;
        assert!(live.status.is_live(), "{label}: nothing was stopped");
        assert_eq!(live.restart_offer, farhelm_proto::RestartOffer::Resume);
    }

    accepting.stop().await;
    let Harness {
        client,
        sup,
        state,
        _slot,
    } = h;
    let replacement = handoff_to_new_supervisor(state.path(), sup, client).await;
    let reopened = connect_client(&replacement).await;
    assert!(
        reopened
            .list_sessions()
            .await
            .expect("the fresh supervisor lists its sessions")
            .sessions
            .iter()
            .any(|listed| listed.id == session.id),
        "the fresh supervisor loads the session"
    );
}

/// Release connection-owned supervisor references before reopening its durable state.
///
/// The caller must first stop any accept loop and drop its clients, leaving
/// only the supervisor reference borrowed here. This observes connection
/// cleanup; the caller still owns dropping the supervisor and ending the
/// terminals when the scenario models a reboot.
async fn wait_for_resume_connections_to_drain(sup: &Arc<Supervisor>) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    while Arc::strong_count(sup) > 1 {
        assert!(tokio::time::Instant::now() < deadline, "connection drain");
        // sleep-ok: clients and accept loops have stopped; wait for their asynchronous connection tasks to release this supervisor.
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

// ---------------------------------------------------------------------
// Restart with resume (PLAN_M3.md item 9; M3 acceptance 9, plus the
// restart clauses of acceptance 4 and 5)
//
// Every test below drives the real `RestartSession` handler through the
// real client, against real terminal hosts.
// ---------------------------------------------------------------------

/// The other half of the confirm contract: without `stop_if_running`, a
/// restart against an agent the supervisor finds WORKING is refused with
/// `RestartNeedsStopConsent` and kills nothing. This harness runs no activity
/// sampler, so a freshly launched agent reads working for the whole test;
/// the idle and waiting cases, which restart without consent, are covered
/// by the supervisor's own unit test, where the reading can be set.
///
/// This is the TOCTOU guard, not a redundancy: a client's cached status can
/// say "idle" or "exited" while the agent is working (an agent or the
/// command line relaunched it, or the status was simply stale), and the flag is what
/// tells the supervisor "the user was actually asked". So the assertion that matters
/// is the process still being alive afterwards, not just the error.
#[farhelm_testtrace::test]
async fn restarting_a_working_session_without_consent_is_refused_and_kills_nothing() {
    let h = harness().await;
    let work = farhelm_teststate::tempdir().unwrap();
    let session = create_resumable_session(
        &h,
        &work.path().to_string_lossy(),
        &fixture_cmd("fake-agent --script spawner"),
        80,
        24,
    )
    .await;
    let _cleanup = MarkerCleanupGuard::new(session.id.clone());

    let (_chan, initial_replay, mut rx) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach");
    let mut seen = initial_replay;
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;
    let self_pid = extract_pid(&seen, "SELF-PID:");
    let child_pid = extract_pid(&seen, "CHILD-PID:");

    let err = h
        .client
        .restart_session(&session.id, false)
        .await
        .expect_err("a working agent may not be restarted without consent to stop it");
    let err = err
        .downcast_ref::<SupervisorError>()
        .expect("a refusal carries the supervisor's own classification");
    assert_eq!(err.kind(), ErrorKind::RestartNeedsStopConsent);
    assert!(
        err.message().contains("is working"),
        "the refusal must say why, so a client can ask the user: {}",
        err.message()
    );

    assert!(
        !process_is_gone(self_pid) && !process_is_gone(child_pid),
        "a refused restart must not have killed anything"
    );
    assert!(
        listed(&h.client, &session.id).await.status.is_live(),
        "and must leave the session exactly as it was"
    );
}

/// M3 acceptance 9: leftover descendants of a prior run are reaped BEFORE
/// the relaunch, never left running alongside it — including a daemon left
/// behind by an agent that exited on its own, which R-KSHJ6 says only the
/// session's next restart (or teardown) goes hunting for.
///
/// The agent is killed directly rather than stopped, for the same reason
/// `stop_kills_a_reparented_daemon_with_no_live_root_to_walk_from` does it:
/// a stop would already have reaped the daemon through the live-root path,
/// proving nothing about the restart's own sweep. The daemon has fully
/// reparented to init by then, so only the environment-marker scan can
/// find it at all.
#[farhelm_testtrace::test]
async fn a_restart_reaps_a_daemon_left_by_a_self_exited_agent() {
    let h = harness().await;
    let work = farhelm_teststate::tempdir().unwrap();
    let session = create_resumable_session(
        &h,
        &work.path().to_string_lossy(),
        &fixture_cmd("fake-agent --script spawner-reparent"),
        80,
        24,
    )
    .await;
    let _cleanup = MarkerCleanupGuard::new(session.id.clone());

    let (_chan, initial_replay, mut rx) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach");
    let mut seen = initial_replay;
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;
    let self_pid = extract_pid(&seen, "SELF-PID:");
    let daemon_pid = wait_for_pid_file(&work.path().join("reparented.pid"), 10).await;

    // SAFETY: `self_pid` is a real, currently-live pid this test just read
    // out of the fake agent's own output.
    unsafe {
        libc::kill(self_pid as libc::pid_t, libc::SIGKILL);
    }
    wait_until_pid_gone(self_pid, 10).await;
    wait_for_non_live_status(&h.client, &session.id, 20).await;
    assert!(
        !process_is_gone(daemon_pid),
        "the daemon must outlive its parent, or this test proves nothing"
    );

    h.client
        .restart_session(&session.id, false)
        .await
        .expect("an agent that already exited needs no stop consent");

    // Again the end state rather than the interleaving: the daemon is gone
    // and a new run is up. The "before, not alongside" ordering is a
    // property of the handler (the sweep completes before the generation is
    // opened), not something this vantage point can witness.
    wait_until_pid_gone(daemon_pid, 15).await;
    wait_for_live_status(&h.client, &session.id, 30).await;
}

/// M3 acceptance 9: a vanished working directory fails the restart with an
/// error NAMING the directory, and the session survives untouched — its
/// stop annotation included, which is PLAN_M3.md item 4's "only a
/// SUCCESSFUL restart clears it".
///
/// The annotation is what makes this more than an error-message test: the
/// clear commits with the new launch generation, so a restart that never
/// gets a generation must leave the stopped outcome exactly as it was.
/// Wait for the fake agent's post-exec marker before Stop so the preserved
/// outcome is an ordinary user stop. A create reply alone also permits a
/// stop of the startup wrapper, which correctly gets a different annotation.
#[farhelm_testtrace::test]
async fn a_vanished_working_directory_refuses_the_restart_and_keeps_the_annotation() {
    let h = harness().await;
    let work = farhelm_teststate::tempdir().unwrap();
    let cwd = work.path().to_string_lossy().into_owned();
    let session =
        create_resumable_session(&h, &cwd, &fixture_cmd("fake-agent --script basic"), 80, 24).await;

    wait_for_agent_ready(&h, &session.id).await;
    h.client.stop_session(&session.id).await.expect("stop");
    // The annotation arrives with the host's exit record,
    // which a listing right after Stop can still precede.
    wait_for_reconciled_listing(&h.sup, &h.client, 20, "the stop annotation", |rows| {
        rows.iter()
            .any(|row| row.id == session.id && row.annotation.as_deref() == Some("stopped by user"))
    })
    .await;

    // The directory goes away under the session, exactly as a user
    // deleting a worktree would leave it.
    work.close().expect("remove the working directory");

    let err = h
        .client
        .restart_session(&session.id, false)
        .await
        .expect_err("a session whose working directory is gone cannot be relaunched");
    let err = err
        .downcast_ref::<SupervisorError>()
        .expect("a precondition failure carries its classification");
    assert_eq!(err.kind(), ErrorKind::InvalidRequest);
    assert!(
        err.message().contains(&cwd),
        "the error must name the directory (R-2S528): {}",
        err.message()
    );

    let after = listed(&h.client, &session.id).await;
    assert!(
        matches!(after.status, SessionStatus::Exited { .. }),
        "the session itself survives a refused restart: {after:?}"
    );
    assert_eq!(
        after.annotation.as_deref(),
        Some("stopped by user"),
        "a restart that never opened a launch generation cannot have cleared the annotation"
    );
}

/// A Restart whose folder is gone, or whose path now leads to another
/// folder, is refused before the running agent is touched.
///
/// The user has consented to stopping the agent, so nothing but the order of
/// the checks protects it: a refusal that came after the stop would end their
/// work and start nothing. The neighbors that stop the agent first
/// ([`a_vanished_working_directory_refuses_the_restart_and_keeps_the_annotation`]
/// and `restart_under_concurrency::a_repointed_working_directory_refuses_the_restart`)
/// cannot see that. Specified for both cases, over a live agent and with
/// consent: the refusal is an invalid request naming the folder (R-2S528) or,
/// for a moved path, where the path leads now, and nothing starts there
/// (R-VFWW4); the agent is the same process of the same launch generation and
/// is listed live; and Delete still works.
#[farhelm_testtrace::test]
async fn a_missing_or_repointed_folder_refuses_the_restart_and_leaves_the_agent_alone() {
    for repointed in [false, true] {
        let h = harness().await;
        let parent = farhelm_teststate::tempdir().expect("the folder's parent");
        let real = parent.path().join("real");
        let decoy = parent.path().join("decoy");
        let link = parent.path().join("link");
        std::fs::create_dir(&real).expect("the session's folder");
        std::fs::create_dir(&decoy).expect("the folder the link moves to");
        std::os::unix::fs::symlink(&real, &link).expect("link to the session's folder");
        let cwd = if repointed { &link } else { &real };
        let session = create_resumable_session(
            &h,
            &cwd.to_string_lossy(),
            &fixture_cmd("fake-agent --script basic"),
            80,
            24,
        )
        .await;
        wait_for_agent_ready(&h, &session.id).await;
        let pid = agent_pid(&h, &session.id).await;
        let generation = snapshot_of(&h, &session.id).await.generation;

        // The text the refusal has to carry beside the session's own path: the
        // missing folder itself, or the folder that path leads to now.
        let named = if repointed {
            std::fs::remove_file(&link).expect("drop the old link");
            std::os::unix::fs::symlink(&decoy, &link).expect("repoint the link");
            std::fs::canonicalize(&decoy).expect("resolve the new folder")
        } else {
            std::fs::remove_dir(&real).expect("remove the session's folder");
            real.clone()
        };

        let err = h
            .client
            .restart_session(&session.id, true)
            .await
            .expect_err("the session's folder is not where the session was created");
        let err = err
            .downcast_ref::<SupervisorError>()
            .expect("a precondition failure carries its classification");
        assert_eq!(err.kind(), ErrorKind::InvalidRequest, "{}", err.message());
        assert!(
            err.message().contains(&*cwd.to_string_lossy())
                && err.message().contains(&*named.to_string_lossy()),
            "the refusal must name {} and {} (repointed: {repointed}): {}",
            cwd.display(),
            named.display(),
            err.message()
        );

        // The process itself is asked too: a stop confirms the death before
        // the exit record that the other checks go by has arrived.
        assert!(
            !process_is_gone(pid)
                && !agent_has_exited(&h, &session.id).await
                && agent_pid(&h, &session.id).await == pid,
            "the refusal must leave the agent's own process {pid} running (repointed: {repointed})"
        );
        assert_eq!(
            snapshot_of(&h, &session.id).await.generation,
            generation,
            "a refused restart opens no launch generation (repointed: {repointed})"
        );
        let live = listed(&h.client, &session.id).await;
        assert!(
            live.status.is_live(),
            "the agent outlives the refusal (repointed: {repointed}): {live:?}"
        );
        h.client
            .delete_session(&session.id)
            .await
            .expect("a session whose folder is gone or moved can still be deleted");
    }
}

/// The environment variable the record-writing fixture reads a resumed
/// conversation id from (`fake_agent::RESUME_ENV_VAR`).
///
/// Duplicated rather than imported because this crate has no library
/// target — an integration test cannot reach `fake_agent`'s items at all
/// (the same duplication `FLOOD_RECORDS` accepts, for the same reason).
/// Drift is loud rather than silent: the fixture would report no resume at
/// all and the test below would fail waiting for its marker.
const FAKE_AGENT_RESUME_ENV: &str = "FARHELM_FAKE_AGENT_RESUME";

/// A resume template that runs the record-writing fixture and hands it the
/// substituted conversation id.
///
/// The `sh -c` wrapper exists for one mundane reason with a real payoff:
/// this binary's argument parser lives in `main.rs`, so the fixture cannot
/// grow a `--resume` flag from the test side — the wrapper moves the
/// substituted argv element into the environment variable the fixture reads
/// instead (`fake_agent::RESUME_ENV_VAR`). What it does NOT change is the
/// property under test: `{conversation}` is still its OWN argv element,
/// substituted slot-for-slot by the supervisor rather than spliced into any
/// string, which is exactly what keeps an id from ever becoming part of a
/// different command.
///
/// `argv0` is the kind-named symlink so the resumed process reports as the
/// same agent the session declared.
fn fixture_resume_template(
    argv0: &std::path::Path,
    kind: &str,
    record_home: &std::path::Path,
) -> Vec<String> {
    vec![
        "sh".to_string(),
        "-c".to_string(),
        format!(
            "{}=\"$2\" exec \"$0\" fake-agent --script {kind}-record --record-home \"$1\"",
            FAKE_AGENT_RESUME_ENV
        ),
        argv0.to_string_lossy().into_owned(),
        record_home.to_string_lossy().into_owned(),
        farhelm_supervisor::agent_kind::CONVERSATION_PLACEHOLDER.to_string(),
    ]
}

/// Find the Claude record the resumed fixture appended to. This is an actual
/// conversation effect, rather than an assertion about the stored capture
/// value, so a broken resume can neither pass on a substituted argv alone nor
/// hide behind the removed Codex directory-scan fixture.
fn resumed_record_file(
    home: &std::path::Path,
    work: &std::path::Path,
    conversation: &str,
) -> std::path::PathBuf {
    let canonical = std::fs::canonicalize(work).expect("canonicalize the workdir");
    std::fs::read_dir(
        home.join(".claude")
            .join("projects")
            .join(canonical.to_string_lossy().replace(['/', '.', '_'], "-")),
    )
    .expect("project dir")
    .map(|entry| entry.expect("dir entry").path())
    .find(|path| path.to_string_lossy().contains(conversation))
    .expect("the captured record still exists")
}
/// M3 acceptance 9 and 8 together: a session INTERRUPTED by a (simulated)
/// reboot restarts into a FRESH terminal — there is none left to reuse —
/// and `Resume` mode fills the snapshot's template with the identity that
/// was reported before the reboot, so the relaunched agent picks up the
/// same conversation.
///
/// The unstructured branch proves record adoption and append behavior. The
/// structured branch instead isolates integration-derived resume argv and
/// frozen launch metadata: its admission template is deliberately absent, so
/// the test must not claim the wrapper-supplied record behavior it does not
/// exercise.
///
/// This fixture keeps its scope to Claude's report-and-record path. Codex needs
/// a foreground-attributed locator, and that behavior belongs to the dedicated
/// fixture.
async fn interrupted_session_resumes_its_conversation(structured: bool) {
    let kind = "claude";
    // The structured branch extracts argv from terminal output. Use the wide
    // grid for creation and both attachments, and wait for READY before parsing;
    // an 80-column replay or a partial output frame can truncate that witness.
    let cols = if structured { WIDE_COLS } else { 80 };
    let home = farhelm_teststate::tempdir().expect("agent home");
    let bin = farhelm_teststate::tempdir().expect("agent bin");
    std::os::unix::fs::symlink(fixtures_bin(), bin.path().join(kind))
        .expect("symlink the farhelm binary under the agent's own name");
    let state = farhelm_teststate::tempdir().expect("state dir");
    let slot = SLOTS.acquire().await.expect("semaphore is never closed");

    let seams = |boot: &str| SupervisorSeams {
        boot_id: {
            let boot = boot.to_string();
            Arc::new(move || Ok(Some(boot.clone())))
        },

        ..scopeless_seams()
    };

    let work = farhelm_teststate::tempdir().expect("workdir");
    let resume_template =
        (!structured).then(|| fixture_resume_template(&bin.path().join(kind), kind, home.path()));
    let selection = structured.then(|| farhelm_proto::LaunchSelection {
        custom_agent: None,
        guarded_reviewer: None,
        permission_flags: None,
        harness: farhelm_proto::LaunchHarness::Claude,
        model: Some("claude-fable-5".to_string()),
        effort: Some(farhelm_proto::LaunchEffort::High.into()),
        permissions: Some(farhelm_proto::LaunchPermission::Yolo),
        wrapper_prefix: None,
        container: None,
        workspace_trust: None,
    });
    let structured_options = structured
        .then(|| "--model claude-fable-5 --effort high --dangerously-skip-permissions".to_string());
    let conversation = {
        let sup = crate::harness::new_supervisor(
            state.path(),
            farhelm_bin().into(),
            // Built by hand (not `harness()`) for the boot-id seam below.
            SupervisorTimeouts::default(),
            seams("boot-a"),
        )
        .await
        .expect("first supervisor");
        let accepting = ServeTask::spawn(&sup, state.path()).await;
        let client = connect_client(&sup).await;
        let invocation = format!(
            "{} fake-agent --script hook-report --record-home {} {}",
            shell_words::quote(&bin.path().join(kind).to_string_lossy()),
            shell_words::quote(&home.path().to_string_lossy()),
            structured_options.as_deref().unwrap_or("")
        );
        // The structured branch is an agent launch; the other a command
        // launch declaring Claude with the fixture's own resume command.
        let launch = match &selection {
            Some(selection) => fake_agent_launch(&invocation, selection.clone()),
            None => declared_command(
                &format!("{invocation} {{farhelm_args}}"),
                farhelm_proto::LaunchHarness::Claude,
                Some(&format!(
                    "{} {{farhelm_args}}",
                    shell_words::join(resume_template.as_ref().expect("command branch"))
                )),
            ),
        };
        let session = client
            .create_session_with_extras(
                &work.path().to_string_lossy(),
                launch,
                None,
                cols,
                ROWS,
                farhelm_helm::CreateExtras::default(),
            )
            .await
            .expect("create the hook-reporting session");

        let (chan, initial_replay, mut rx) = client
            .attach_live(&session.id, cols, ROWS)
            .await
            .expect("attach");
        let mut seen = initial_replay;
        wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;
        if let Some(options) = &structured_options {
            wait_for(&mut rx, &mut seen, ARGV_MARKER, 20).await;
            let argv = argv_marker(&seen);
            // The fixture shell-quotes its argv; decode it before comparing
            // adjacent flag/value pairs, including values that require quotes.
            let words = shell_words::split(&argv).expect("structured boot-A argv");
            let options = shell_words::split(options).expect("structured boot-A options");
            assert!(
                words.windows(options.len()).any(|window| window == options),
                "boot-A {kind} argv lost selected options {options:?}: {argv}"
            );
        }
        client.send_keys(chan, b"first prompt\r".to_vec()).await;
        wait_for(&mut rx, &mut seen, "RECORD-WRITTEN:", 20).await;
        let conversation = marker_value(&seen, "RECORD-WRITTEN:");
        report_client(&sup, &client, chan, &mut rx, &mut seen, &conversation).await;

        // The report helper crosses the explicit reconciliation boundary.
        // Check both identity and source so a scan cannot satisfy this premise.
        let snapshot = sup
            .session_snapshot(&session.id)
            .await
            .expect("snapshot")
            .expect("session exists");
        assert_eq!(
            snapshot.captured_conversation.as_deref(),
            Some(conversation.as_str()),
            "the explicit report must be durable before reconstruction; {}",
            hook_log_at(state.path(), &session.id)
        );
        let stored = SessionStore::open(&state.path().join("supervisor.db"), false)
            .await
            .expect("open durable store")
            .session(&session.id)
            .await
            .expect("read reported session")
            .expect("reported session stored");
        assert_eq!(
            stored.conversation_source.as_deref(),
            Some("hook"),
            "the identity must come from the accepted report, not a scan claim"
        );
        assert_eq!(snapshot.restart_offer, farhelm_proto::RestartOffer::Resume);
        if let Some(template) = &resume_template {
            // The declared resume command is the fixture's template with
            // `{farhelm_args}` appended, exactly as created.
            let declared: Vec<String> = template
                .iter()
                .cloned()
                .chain([farhelm_proto::session_launch::FARHELM_ARGS_PLACEHOLDER.to_string()])
                .collect();
            assert_eq!(
                snapshot.resume_template.as_deref(),
                Some(declared.as_slice()),
                "the resume template stored at creation must survive until reconstruction"
            );
        } else {
            let template = snapshot
                .resume_template
                .as_ref()
                .expect("structured restart stores its integration default");
            assert!(
                template.iter().any(|word| word == "--resume")
                    && template.iter().any(|word| word == "{conversation}"),
                "structured restart stores the Claude integration default, not a catalog-derived template: {template:?}"
            );
            let stored = SessionStore::open(&state.path().join("supervisor.db"), false)
                .await
                .expect("open durable store")
                .session(&session.id)
                .await
                .expect("read structured session")
                .expect("structured session stored");
            assert_eq!(
                stored.launch.agent_selection().cloned(),
                selection,
                "the nondefault structured selection is durable before reconstruction"
            );
        }
        accepting.stop().await;
        drop(client);
        wait_for_resume_connections_to_drain(&sup).await;
        drop(sup);
        (conversation, session)
    };
    let (conversation, session) = conversation;

    // The reboot: the terminal hosts die with the machine, and the next supervisor reads a
    // different boot id.
    end_all_terminals(state.path()).await;
    let sup = crate::harness::new_supervisor(
        state.path(),
        farhelm_bin().into(),
        SupervisorTimeouts::default(),
        seams("boot-b"),
    )
    .await
    .expect("post-reboot supervisor");
    assert!(sup.owns_state_dir(), "the predecessor must be gone");
    let client = connect_client(&sup).await;
    let interrupted = listed(&client, &session.id).await;
    assert_eq!(interrupted.status, SessionStatus::Interrupted);
    assert_eq!(
        interrupted.restart_offer,
        farhelm_proto::RestartOffer::Resume,
        "the captured identity survived the reboot, so opening this session offers a resume"
    );

    let restarted = client
        .restart_session(&session.id, false)
        .await
        .expect("an interrupted session has nothing running to consent about");
    assert_eq!(
        restarted.restart_offer,
        farhelm_proto::RestartOffer::Resume,
        "the identity is the conversation's, not the run's — it survives the relaunch too"
    );
    assert_eq!(
        restarted.launch.agent_selection().cloned(),
        selection,
        "restart response retains the frozen structured selection"
    );

    let (chan, initial_replay, mut rx) = client
        .attach_live(&session.id, cols, ROWS)
        .await
        .expect("the relaunch built a fresh terminal to attach to");
    let mut seen = initial_replay;
    if structured {
        // READY follows the complete argv line; the marker alone could be
        // only the first chunk of live output.
        wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 30).await;
        let argv = crate::harness::argv_marker(&seen);
        let expected = format!("--resume {conversation}");
        assert!(
            argv.contains(&expected),
            "the reconstructed Claude successor must use its default resume form: {argv}"
        );
        let words = shell_words::split(&argv).expect("structured successor argv");
        let options =
            shell_words::split(structured_options.as_deref().expect("structured options"))
                .expect("structured successor options");
        assert!(
            words.windows(options.len()).any(|window| window == options),
            "reconstructed Claude argv lost selected options {options:?}: {argv}"
        );
        crate::structured_launches::assert_live_exchange(&client, chan, &mut rx, &session.id).await;
        let live = listed(&client, &session.id).await;
        assert_eq!(
            live.launch.agent_selection().cloned(),
            selection,
            "live reconstruction projection retains the selected structured fields"
        );
        let stored = SessionStore::open(&state.path().join("supervisor.db"), false)
            .await
            .expect("open reconstructed durable store")
            .session(&session.id)
            .await
            .expect("read reconstructed session")
            .expect("session stored");
        assert_eq!(
            stored.launch.agent_selection().cloned(),
            selection,
            "stored reconstruction projection retains the selected structured fields"
        );
        return;
    }
    wait_for(
        &mut rx,
        &mut seen,
        &format!("RECORD-RESUMED:{conversation}"),
        30,
    )
    .await;
    // Do not infer launch-versus-resume from the echoed argv. Both commands
    // carry `--record-home`, and the replayed screen text ends a row that
    // soft-wraps on screen with a real newline (the harness's `grid_text`).
    // `RECORD-RESUMED:<id>` is the discriminating fact: the fixture prints it
    // only after the template-supplied id locates an existing record.

    // The resumed conversation genuinely continues: the fixture's
    // `append` command is its stand-in for a real agent writing more of
    // the SAME conversation (see `record_agent`'s docs), and it can only
    // do that because the relaunch handed it the id it was resuming.
    client.send_keys(chan, b"append\r".to_vec()).await;
    wait_for(
        &mut rx,
        &mut seen,
        &format!("RECORD-APPENDED:{conversation}"),
        20,
    )
    .await;
    let record = String::from_utf8(
        std::fs::read(resumed_record_file(home.path(), work.path(), &conversation))
            .expect("read the record"),
    )
    .expect("the fixture writes UTF-8");
    assert!(
        record.lines().count() >= 2,
        "the resumed run must append to the captured conversation, not replace it: {record}"
    );
    drop(slot);
}

/// Thin wrapper around [`interrupted_session_resumes_its_conversation`] for
/// the Claude-shaped fixture. Kept as its own `#[tokio::test]` (rather than
/// folded into a loop) so a failure names the agent kind directly in the
/// test binary's output.
#[farhelm_testtrace::test]
async fn an_interrupted_session_resumes_its_conversation_in_a_fresh_terminal() {
    interrupted_session_resumes_its_conversation(false).await;
}

/// Structured selections survive boot-A/boot-B reconstruction without asking
/// today's catalog how an already accepted session should resume.
#[farhelm_testtrace::test]
async fn structured_claude_resume_survives_supervisor_reconstruction() {
    interrupted_session_resumes_its_conversation(true).await;
}

/// The same interrupted-then-resumed journey as
/// [`an_interrupted_session_resumes_its_conversation_in_a_fresh_terminal`],
/// but for a reported identity with no backing record. A supervisor restart
/// must preserve that identity without asking the record scanner to find it.
///
/// The reported id is deliberately one no record on disk carries. That is
/// the whole point of the mechanism (`/clear` mints an id the scan can
/// never correlate), and it also means nothing but the report could have
/// put this value in the resume argv.
///
/// It also bounds what the relaunched fixture can be asked to prove. A
/// real resume ADOPTS an existing record, and this conversation has none
/// to adopt — so the fixture's honest answer is
/// `RECORD-RESUME-MISSING:conv-h`, which is still the fixture naming the
/// id it was told to resume, from inside the relaunched process. That,
/// plus the substituted id in its echoed argv, is the whole proof
/// available here: the resumed run cannot be shown to continue a
/// conversation that never existed on disk.
///
/// This sibling reports an id no record carries and checks the fixture's
/// missing-record resume witness. The preceding tests report a record-backed
/// id and check adoption plus append behavior; all of them serve the hook over
/// the supervisor's unix socket.
#[farhelm_testtrace::test]
async fn an_interrupted_hook_reported_session_resumes_its_conversation() {
    let home = farhelm_teststate::tempdir().expect("agent home");
    let bin = farhelm_teststate::tempdir().expect("agent bin");
    std::os::unix::fs::symlink(fixtures_bin(), bin.path().join("claude"))
        .expect("symlink the farhelm binary under the agent's own name");
    let state = farhelm_teststate::tempdir().expect("state dir");
    let slot = SLOTS.acquire().await.expect("semaphore is never closed");

    let seams = |boot: &str| SupervisorSeams {
        boot_id: {
            let boot = boot.to_string();
            Arc::new(move || Ok(Some(boot.clone())))
        },

        ..scopeless_seams()
    };
    let claude = bin.path().join("claude");
    let invocation = format!(
        "{} fake-agent --script hook-report --record-home {}",
        shell_words::quote(&claude.to_string_lossy()),
        shell_words::quote(&home.path().to_string_lossy())
    );
    // A template that makes the substituted id do BOTH jobs, which
    // neither of the two existing shapes does alone. `fixture_resume_template`
    // moves the id into `FAKE_AGENT_RESUME_ENV` (so the fixture adopts it)
    // but leaves it invisible in the argv; a bare `--resume <id>` argv
    // shows it (the fixture's `extra` catch-all lets clap accept the flag)
    // but the fixture never reads it. Here the id is the only evidence
    // there is — no record exists for it — so it is passed both ways: the
    // argv echo proves the supervisor substituted it, and the fixture's
    // own resume marker proves the relaunched process took it as the
    // conversation it was resuming.
    let template = vec![
        "sh".to_string(),
        "-c".to_string(),
        format!(
            "{FAKE_AGENT_RESUME_ENV}=\"$3\" exec \"$0\" fake-agent --script hook-report \
             --record-home \"$1\" \"$2\" \"$3\""
        ),
        claude.to_string_lossy().into_owned(),
        home.path().to_string_lossy().into_owned(),
        "--resume".to_string(),
        farhelm_supervisor::agent_kind::CONVERSATION_PLACEHOLDER.to_string(),
    ];

    let work = farhelm_teststate::tempdir().expect("workdir");
    let session = {
        let sup = crate::harness::new_supervisor(
            state.path(),
            farhelm_bin().into(),
            SupervisorTimeouts::default(),
            seams("boot-a"),
        )
        .await
        .expect("first supervisor");
        // The accept loop as a guard rather than a bare handle: the
        // assertions below it would otherwise leak a running loop (and the
        // `Arc<Supervisor>` it holds) on the way out of a panic, and this
        // test's whole premise is that the predecessor is gone before the
        // successor is built. See `hook_identity::ServeTask`.
        let accepting = crate::hook_identity::ServeTask::spawn(&sup, state.path()).await;
        let client = connect_client(&sup).await;
        let session = client
            .create_session_with_extras(
                &work.path().to_string_lossy(),
                declared_command(
                    &format!("{invocation} {{farhelm_args}}"),
                    farhelm_proto::LaunchHarness::Claude,
                    Some(&format!(
                        "{} {{farhelm_args}}",
                        shell_words::join(&template)
                    )),
                ),
                None,
                200,
                24,
                farhelm_helm::CreateExtras::default(),
            )
            .await
            .expect("create the hook-reporting session");

        let (chan, initial_replay, mut rx) = client
            .attach_live(&session.id, 200, 24)
            .await
            .expect("attach");
        let mut seen = initial_replay;
        wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;
        client.send_keys(chan, b"report conv-h\r".to_vec()).await;
        wait_for(&mut rx, &mut seen, "HOOK-REPORTED:conv-h", 30).await;
        // The hook has dropped its report; apply it now rather than waiting
        // for the ticker's pass.
        sup.reconcile_for_test().await;
        assert_eq!(
            sup.session_snapshot(&session.id)
                .await
                .expect("snapshot")
                .expect("present")
                .captured_conversation
                .as_deref(),
            Some("conv-h"),
            "the report must be durable before the reboot, or this proves nothing about \
             reload"
        );

        // Stop accepting BEFORE the drain: the accept loop holds a
        // supervisor reference of its own, so a drain that only dropped the
        // client would spin until its deadline.
        accepting.stop().await;
        drop(client);
        wait_for_resume_connections_to_drain(&sup).await;
        drop(sup);
        session
    };

    // The reboot: the terminal hosts die with the machine, and the next supervisor reads a
    // different boot id.
    end_all_terminals(state.path()).await;
    let sup = crate::harness::new_supervisor(
        state.path(),
        farhelm_bin().into(),
        SupervisorTimeouts::default(),
        seams("boot-b"),
    )
    .await
    .expect("post-reboot supervisor");
    assert!(sup.owns_state_dir(), "the predecessor must be gone");
    let client = connect_client(&sup).await;
    let interrupted = listed(&client, &session.id).await;
    assert_eq!(interrupted.status, SessionStatus::Interrupted);
    assert_eq!(
        interrupted.restart_offer,
        farhelm_proto::RestartOffer::Resume,
        "a reported identity survives the supervisor that recorded it, so opening this \
         session offers a resume"
    );

    client
        .restart_session(&session.id, false)
        .await
        .expect("an interrupted session has nothing running to consent about");
    let (_chan, initial_replay, mut rx) = client
        .attach_live(&session.id, 200, 24)
        .await
        .expect("the relaunch built a fresh terminal to attach to");
    let mut seen = initial_replay;
    // Anchored on the substituted id rather than on the argv marker: the
    // relaunch is what has to produce it, and no earlier generation's
    // output contains it.
    wait_for(&mut rx, &mut seen, "--resume conv-h", 30).await;
    // And the fixture's own verdict on the id it was handed. It cannot
    // adopt a record for a conversation that only ever existed as a report
    // (see this test's docs), so "missing" IS the expected answer — what
    // matters is that it names conv-h, which only the relaunched process
    // could have read out of its own environment.
    wait_for(&mut rx, &mut seen, "RECORD-RESUME-MISSING:conv-h", 30).await;

    // The permit goes back only once the successor is gone: `SLOTS` bounds
    // concurrent supervisors and their terminals, and releasing it here —
    // before the implicit drops at the end of scope — would admit the next
    // harness onto a machine still carrying this one.
    drop(client);
    drop(sup);
    drop(slot);
}

/// The variable the `env-echo` fixture reports (`fake_agent::RC_MARKER_VAR`),
/// duplicated for the same reason [`FAKE_AGENT_RESUME_ENV`] is: this crate
/// has no library target for a test to import from. Drift fails the test
/// rather than weakening it — the fixture would report an empty value and
/// the assertions below would not find the one they wait for.
pub(crate) const RC_MARKER_VAR: &str = "FARHELM_RC_MARKER";

/// Write rc files exporting [`RC_MARKER_VAR`] as `value` into a private
/// HOME, covering every shell family this launch chain might resolve to.
///
/// The launch shell is whatever the supervisor's own `$SHELL`/passwd entry
/// says (`launch::resolve_shell`), which no test may change — so instead of
/// guessing one, this writes the file each family reads for an INTERACTIVE
/// LOGIN shell (`-l -i`, the shape `window_command` uses): bash reads
/// `.bash_profile` (and `.bashrc` when a profile sources it, as this one
/// does), zsh reads `.zshenv`/`.zprofile`/`.zshrc` under `ZDOTDIR`, and a
/// POSIX `sh` reads `$ENV`. Whichever one the host uses, the value arrives
/// by the route a user's own rc file would take.
pub(crate) fn write_rc_files(home: &std::path::Path, value: &str) {
    let export = format!("export {RC_MARKER_VAR}={value}\n");
    std::fs::write(home.join(".bashrc"), &export).expect("write .bashrc");
    std::fs::write(
        home.join(".bash_profile"),
        format!(". \"$HOME/.bashrc\"\n{export}"),
    )
    .expect("write .bash_profile");
    for name in [".zshenv", ".zprofile", ".zshrc", ".profile", ".shinit"] {
        std::fs::write(home.join(name), &export).unwrap_or_else(|e| panic!("write {name}: {e}"));
    }
}

/// M3 acceptance 9's last clause, and R-G7PC5's environment contract: "the
/// environment is evaluated at each launch: edit your rc files and the next
/// launch or restart sees the change".
///
/// The rc files live in a private HOME injected through
/// `SupervisorSeams::launch_env` — never by mutating this process's
/// environment, which this repo forbids and which every concurrently
/// running harness would share anyway.
///
/// If the host's login shell reads none of the files this test can write,
/// it says so loudly and stops rather than asserting something it cannot
/// observe: a silent pass would be worse than an honest skip, and a
/// failure would blame the product for the harness's blind spot.
/// Wait for the fixture's READY line before parsing its preceding
/// environment line, which may arrive across several frames. After
/// restart, require the complete new value independently: Restart clears
/// the visible grid, so the first run's line need not be replayed.
#[farhelm_testtrace::test]
async fn an_rc_file_change_between_launches_reaches_the_relaunched_agent() {
    let home = farhelm_teststate::tempdir().expect("fixture home");
    write_rc_files(home.path(), "first");
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            launch_env: vec![
                (
                    "HOME".to_string(),
                    home.path().to_string_lossy().into_owned(),
                ),
                (
                    "ZDOTDIR".to_string(),
                    home.path().to_string_lossy().into_owned(),
                ),
                (
                    "ENV".to_string(),
                    home.path().join(".shinit").to_string_lossy().into_owned(),
                ),
            ],
            ..scopeless_seams()
        },
    )
    .await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let session = create_resumable_session(
        &h,
        &work.path().to_string_lossy(),
        &fixture_cmd("fake-agent --script env-echo"),
        80,
        24,
    )
    .await;

    let (chan, initial_replay, mut rx) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach");
    let mut seen = initial_replay;
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;
    let observed = marker_value(&seen, &format!("ENV:{RC_MARKER_VAR}="));
    if observed != "first" {
        // Deterministic, not a shrug: the rc files this test writes cover
        // the shell families this launch chain can resolve to (see
        // `write_rc_files`), so for any of them the value MUST have
        // arrived. Anything else is a host whose login shell this harness
        // genuinely cannot reach, which is a skip — and one that names the
        // shell, so the gap is diagnosable rather than mysterious.
        let shell = farhelm_supervisor::launch::resolve_shell().await;
        let family = std::path::Path::new(&shell)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| shell.clone());
        assert!(
            !["bash", "zsh", "sh", "dash", "ksh"].contains(&family.as_str()),
            "the launch shell is {shell}, which sources one of the rc files this test writes, \
             so the relaunched agent should have seen the value; it reported {observed:?} \
             instead"
        );
        eprintln!(
            "SKIPPED an_rc_file_change_between_launches_reaches_the_relaunched_agent: this \
             host launches sessions through {shell}, which sources none of the rc files this \
             test knows how to write"
        );
        return;
    }

    // The edit a user would make between launches.
    write_rc_files(home.path(), "second");
    h.client
        .restart_session(&session.id, true)
        .await
        .expect("restart");
    wait_for_live_status(&h.client, &session.id, 30).await;

    // A restart detaches whatever was attached to the previous run (the
    // supervisor's `detach_for_restart`), so the client reattaches — which
    // is also how it observes the relaunched agent's output. The reused
    // terminal keeps history but clears the old visible grid.
    h.client.detach(chan).await;
    let (_chan2, initial_replay, mut rx2) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach after restart");
    // The complete second value cannot match the first run's output and
    // does not require the cleared first line to survive in replay.
    let mut replay = initial_replay;
    wait_for(
        &mut rx2,
        &mut replay,
        &format!("ENV:{RC_MARKER_VAR}=second"),
        30,
    )
    .await;
}

/// M3 acceptance 4's restart clause: after a successful restart, the
/// previous launch's `error` is gone — status, detail, and the sentinel
/// file that produced it.
///
/// The session is created with an invocation that cannot exec plus a
/// resume command that can, and a conversation recorded through the test
/// seam, which gives one session both a failing launch and a working
/// relaunch (restart only resumes). What that combination really exercises is the per-launch
/// sentinel lifecycle: the failed launch's sentinel sits at the very path
/// this relaunch's own would use, and a build that left it there would
/// classify a perfectly good agent as `error` forever.
/// The unwrapped agent launch is deliberate: a custom command's missing
/// inner program is Bash's ordinary exit 127, rather than a shim failure.
#[farhelm_testtrace::test]
async fn a_restart_clears_a_previous_launch_error() {
    let h = harness().await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let missing_binary = work.path().join("no-such-farhelm-agent");
    let session = h
        .client
        .create_session_with_extras(
            &work.path().to_string_lossy(),
            farhelm_proto::SessionLaunch::Agent {
                custom_reporting: None,
                // Goose, for the reasons `create_resumable_session` gives.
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
                    missing_binary.to_string_lossy().into_owned(),
                    "{farhelm_args}".to_string(),
                ],
                resume: Some(
                    shell_words::split(
                        "sh -c 'echo RELAUNCHED-OK; sleep 300' farhelm-test-resume {conversation} \
                     {farhelm_args}",
                    )
                    .expect("literal resume argv"),
                ),
            },
            None,
            80,
            24,
            farhelm_helm::CreateExtras::default(),
        )
        .await
        .expect("create a session whose invocation cannot exec");
    h.sup
        .record_conversation_for_test(&session.id, RESUMABLE_TEST_CONVERSATION)
        .await;

    wait_for_dead_agent(&h.sup, h.state.path(), &session.id).await;
    h.sup.reconcile_for_test().await;
    let errored = wait_for_non_live_status(&h.client, &session.id, 30).await;
    assert!(
        matches!(errored.status, SessionStatus::Error { .. }),
        "a launch that never execed is an error, not an exit: {errored:?}"
    );

    h.client
        .restart_session(&session.id, false)
        .await
        .expect("restart through the resume command");

    let alive = wait_for_live_status(&h.client, &session.id, 30).await;
    assert!(
        !matches!(alive.status, SessionStatus::Error { .. }),
        "the previous launch's error describes a run this session no longer has"
    );
    // Sentinel paths are generation-scoped, so even a surviving gen-0 file
    // could never describe the relaunch's generation. What this pins is the
    // cleanup half: the consumed sentinel is removed rather than left as an
    // orphan for every future reload to re-read and re-classify.
    let sentinel = status_path_for_spec(&spec_path_for_launch(h.state.path(), &session.id, 0));
    assert!(
        !sentinel.exists(),
        "the failed launch's sentinel must not outlive the launch it described: {}",
        sentinel.display()
    );
}

// ---------------------------------------------------------------------
// Restart with changing whether conversation reporting is on
// ---------------------------------------------------------------------

/// The conversation a [`startup_reporting_agent`]'s first run reports.
const STARTUP_CONVERSATION: &str = "conv-first";

/// Write a custom agent into `dir` that reports a conversation the moment it
/// starts, as a custom agent's startup hook does, then prints
/// `STARTUP-REPORTED:<id>` and waits. A first run (`start <id>`) reports
/// `<id>`; a resume (`resume <conversation>`) reports `after-<conversation>`,
/// so the report a restart's program made is told apart from the first run's.
///
/// Reporting at startup is the point: it is the first thing the restarted
/// program does, so the tests see how the very first report under the new
/// launch is judged. Whether it reaches the supervisor before or after the
/// restart finishes publishing depends on timing here; the supervisor's
/// `a_report_during_a_restart_with_is_judged_by_the_new_reporting_setting`
/// holds the restart open to pin the in-progress case.
fn startup_reporting_agent(dir: &std::path::Path) -> std::path::PathBuf {
    use std::os::unix::fs::PermissionsExt as _;
    let path = dir.join("startup-reporter");
    std::fs::write(
        &path,
        r#"#!/bin/sh
case "$1" in
    start) id="$2" ;;
    resume) id="after-$2" ;;
    *) exit 91 ;;
esac
farhelm custom-agent report-conversation --id "$id" || exit 92
printf 'STARTUP-REPORTED:%s\n' "$id"
read -r finish
"#,
    )
    .expect("write the startup-reporting agent");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700))
        .expect("make the startup-reporting agent executable");
    path
}

/// A custom-agent launch of [`startup_reporting_agent`]'s `program` with
/// conversation reporting set to `reporting`. Every other field is the same
/// whichever way `reporting` goes, so Restart with between two of these
/// changes the reporting setting and nothing else.
fn startup_reporting_launch(
    program: &std::path::Path,
    reporting: bool,
) -> farhelm_proto::SessionLaunch {
    let program = program.to_string_lossy().into_owned();
    let words = |words: &[&str]| {
        words
            .iter()
            .map(|word| word.to_string())
            .collect::<Vec<_>>()
    };
    farhelm_proto::SessionLaunch::Agent {
        selection: farhelm_proto::LaunchSelection {
            harness: farhelm_proto::LaunchHarness::Custom,
            custom_agent: Some("startup-reporter".into()),
            model: None,
            effort: None,
            permissions: Some(farhelm_proto::LaunchPermission::Yolo),
            guarded_reviewer: None,
            permission_flags: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        },
        start: words(&[&program, "start", STARTUP_CONVERSATION, "{farhelm_args}"]),
        resume: Some(words(&[
            &program,
            "resume",
            farhelm_supervisor::agent_kind::CONVERSATION_PLACEHOLDER,
            "{farhelm_args}",
        ])),
        custom_reporting: Some(reporting),
    }
}

/// Attach to `session` and wait until its program has made its startup
/// report of `conversation`, then apply waiting reports and wait for the
/// hook log's `count`th `word` line: the report's outcome, whichever way it
/// went.
async fn startup_report_settles(
    h: &Harness,
    session: &str,
    conversation: &str,
    word: &str,
    count: usize,
) {
    let (_, mut seen, mut rx) = h
        .client
        .attach_live(session, WIDE_COLS, ROWS)
        .await
        .expect("attach to the startup-reporting agent");
    wait_for(
        &mut rx,
        &mut seen,
        &format!("STARTUP-REPORTED:{conversation}"),
        20,
    )
    .await;
    h.sup.reconcile_for_test().await;
    wait_for_hook_log_words(h.state.path(), session, word, count).await;
}

/// A Restart with that turns conversation reporting off refuses the startup
/// report of the program it starts, and its reply offers what the new launch
/// allows.
///
/// Why: Restart with's launch used to reach the database and the session
/// only after its program was published, so the reply's restart offer was
/// computed from the previous launch, and a report the program made as it
/// started could be judged under the previous setting. The reply's offer is
/// what this end-to-end test pins; the report half it checks only as an
/// outcome, since the timing that exposed it is not under its control.
/// Spec: a custom agent created
/// with reporting on, whose first report was accepted (offer Resume), is
/// restarted with the same launch with reporting off; the reply and the
/// listing offer `NoConversationReporting`; the stored launch is the new one;
/// the restarted program's startup report is refused as disabled for this
/// launch, and the captured conversation stays the first run's.
#[farhelm_testtrace::test]
async fn a_restart_with_turning_reporting_off_refuses_its_programs_startup_report() {
    let work = farhelm_teststate::tempdir().expect("agent working directory");
    let program = startup_reporting_agent(work.path());
    let (h, _fixtures) = fixture_harness_with_seams(|_| {}).await;
    let serving = ServeTask::spawn(&h.sup, h.state.path()).await;
    let session = h
        .client
        .create_session_with_extras(
            &work.path().to_string_lossy(),
            startup_reporting_launch(&program, true),
            None,
            WIDE_COLS,
            ROWS,
            farhelm_helm::CreateExtras::default(),
        )
        .await
        .expect("create the reporting custom agent");
    startup_report_settles(&h, &session.id, STARTUP_CONVERSATION, "acked", 1).await;
    assert_eq!(
        snapshot_of(&h, &session.id)
            .await
            .captured_conversation
            .as_deref(),
        Some(STARTUP_CONVERSATION),
        "premise: the first run's report was accepted: {}",
        hook_log(&h, &session.id)
    );
    assert_eq!(
        listed(&h.client, &session.id).await.restart_offer,
        farhelm_proto::RestartOffer::Resume,
        "premise: Restart with is offered"
    );

    let off = startup_reporting_launch(&program, false);
    let restarted = h
        .client
        .restart_session_with(&session.id, true, Some(off.clone()), None)
        .await
        .expect("restart with reporting off");
    assert_eq!(
        restarted.restart_offer,
        farhelm_proto::RestartOffer::NoConversationReporting,
        "the reply's offer is the new launch's"
    );
    assert_eq!(restarted.launch, off);
    assert_eq!(durable_launch_bundle(&h, &session.id).await, off);
    let after = format!("after-{STARTUP_CONVERSATION}");
    startup_report_settles(&h, &session.id, &after, "refused", 1).await;
    let log = hook_log(&h, &session.id);
    assert!(
        log.contains("conversation reporting is disabled for this launch"),
        "{log}"
    );
    assert_eq!(
        snapshot_of(&h, &session.id)
            .await
            .captured_conversation
            .as_deref(),
        Some(STARTUP_CONVERSATION),
        "the refused report captured nothing: {log}"
    );
    assert_eq!(
        listed(&h.client, &session.id).await.restart_offer,
        farhelm_proto::RestartOffer::NoConversationReporting
    );
    serving.stop().await;
}

/// A named Restart with that turns conversation reporting on accepts the
/// startup report of the program it starts, and its reply does not offer
/// what the previous launch allowed.
///
/// Why: the other direction of the reporting-off test above. With the
/// launch applied after publication, the reply described the session as one
/// without conversation reporting, and the new program's startup report
/// could be refused under the previous "reporting off", losing the
/// conversation the user just named. As above, the reply is what this test
/// pins and the report it checks as an outcome. Spec: a custom agent created with
/// reporting off has its first report refused (offer
/// `NoConversationReporting`); a named Restart with of the same launch with
/// reporting on replies with an offer other than `NoConversationReporting`
/// and stores the new launch; the restarted program's startup report is
/// accepted, and the session offers Resume of that conversation.
#[farhelm_testtrace::test]
async fn a_named_restart_with_turning_reporting_on_accepts_its_programs_startup_report() {
    let work = farhelm_teststate::tempdir().expect("agent working directory");
    let program = startup_reporting_agent(work.path());
    let (h, _fixtures) = fixture_harness_with_seams(|_| {}).await;
    let serving = ServeTask::spawn(&h.sup, h.state.path()).await;
    let session = h
        .client
        .create_session_with_extras(
            &work.path().to_string_lossy(),
            startup_reporting_launch(&program, false),
            None,
            WIDE_COLS,
            ROWS,
            farhelm_helm::CreateExtras::default(),
        )
        .await
        .expect("create the non-reporting custom agent");
    startup_report_settles(&h, &session.id, STARTUP_CONVERSATION, "refused", 1).await;
    assert_eq!(
        listed(&h.client, &session.id).await.restart_offer,
        farhelm_proto::RestartOffer::NoConversationReporting,
        "premise: reporting is off: {}",
        hook_log(&h, &session.id)
    );

    let on = startup_reporting_launch(&program, true);
    let named_conversation = "conv-named";
    let named = farhelm_proto::NamedConversationStart {
        conversation: named_conversation.into(),
        argv: farhelm_supervisor::agent_kind::IntegrationSnapshot::of(&on)
            .filled_named_resume_argv(named_conversation)
            .expect("the resume command fills with a named conversation"),
    };
    let restarted = h
        .client
        .restart_session_named(&session.id, true, Some(on.clone()), None, Some(named))
        .await
        .expect("named restart with reporting on");
    // Not compared with one value: the startup report may already have been
    // accepted when the reply is built (Resume), or not yet (NotCaptured).
    assert_ne!(
        restarted.restart_offer,
        farhelm_proto::RestartOffer::NoConversationReporting,
        "the reply's offer is the new launch's"
    );
    assert_eq!(restarted.launch, on);
    assert_eq!(durable_launch_bundle(&h, &session.id).await, on);
    let after = format!("after-{named_conversation}");
    startup_report_settles(&h, &session.id, &after, "acked", 1).await;
    assert_eq!(
        snapshot_of(&h, &session.id)
            .await
            .captured_conversation
            .as_deref(),
        Some(after.as_str()),
        "{}",
        hook_log(&h, &session.id)
    );
    assert_eq!(
        listed(&h.client, &session.id).await.restart_offer,
        farhelm_proto::RestartOffer::Resume
    );
    serving.stop().await;
}
