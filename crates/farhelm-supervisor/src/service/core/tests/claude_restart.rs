//! Restart of a Claude session whose report named a transcript: the resume command when Claude saved the
//! conversation, the start command when it saved nothing (R-KFY26), which also clears the capture (R-XV9Y4).
//!
//! Each test drives the public Restart path on a supervisor with real terminal hosts and reads the launch spec the
//! supervisor published for the relaunched generation, which is what the launch shim would execute. The shim itself is
//! a stand-in that never consumes the spec: a `sleep` that keeps the old agent alive, so Restart takes its ordinary
//! stop path. A save made after the stop is placed through the supervisor's `restart_stopped` seam, which runs once the
//! old agent is gone and before the check.

use super::*;
use crate::launch::LaunchSpec;

/// How the transcript Claude reported stands when the Restart runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Transcript {
    /// Never written: Claude got no prompt before the Restart.
    Missing,
    /// A regular file: Claude saved the conversation.
    Saved,
    /// A directory where the file should be: neither missing nor a transcript.
    NotAFile,
    /// A symlink to nothing where the file should be: missing only to a check that follows links.
    DanglingSymlink,
    /// Missing when the Restart begins, and written once the old agent has stopped.
    SavedWhileStopping,
    /// None recorded: a bare id, as an older build stored it.
    NotRecorded,
}

/// The kind of launch the session was created with.
#[derive(Clone, Copy, Debug)]
enum Launch {
    /// A command launch declaring Claude, whose start and resume command texts differ.
    Command,
    /// An agent launch, whose start and resume argv differ.
    Agent,
}

/// The conversation id the fixture's Claude reported.
const ID: &str = "conv-1";

/// An initial prompt word the session is created with, which a Restart must never send again.
const PROMPT: &str = "initial-prompt-marker";

/// Which Restart the fixture runs.
enum How {
    /// A plain Restart.
    Plain,
    /// Restart with this replacement launch.
    With(Box<SessionLaunch>),
    /// Restart with the same launch and a named conversation, `named-target`.
    Named,
}

/// The launch spec the supervisor published for `generation` of session `id`.
fn spec_of(state: &StateDir, id: &str, generation: i64) -> LaunchSpec {
    let spec_path = crate::launch::spec_path_for_launch(state.path(), id, generation);
    serde_json::from_slice(&std::fs::read(&spec_path).expect("the spec is still on disk"))
        .expect("the spec parses")
}

/// The session's launch: start and resume commands that say which one ran, as literal words the spec carries.
fn claude_launch(launch: Launch) -> SessionLaunch {
    match launch {
        Launch::Command => declared_command(
            "echo ran-start {farhelm_args}",
            LaunchHarness::Claude,
            Some("echo ran-resume {conversation} {farhelm_args}"),
        ),
        Launch::Agent => SessionLaunch::Agent {
            custom_reporting: None,
            selection: farhelm_proto::LaunchSelection {
                custom_agent: None,
                harness: LaunchHarness::Claude,
                model: None,
                effort: None,
                permissions: None,
                wrapper_prefix: None,
                container: None,
                workspace_trust: None,
                permission_flags: None,
            },
            start: vec!["ran-start".into(), "{farhelm_args}".into()],
            resume: Some(vec![
                "ran-resume".into(),
                "--resume".into(),
                "{conversation}".into(),
                "{farhelm_args}".into(),
            ]),
        },
    }
}

/// Whether the published spec runs the start command (`true`) or the resume command of [`ID`] (`false`). Panics on
/// anything else, so a spec that runs neither cannot pass as either.
fn ran_start(spec: &LaunchSpec) -> bool {
    let words = spec.argv.join(" ");
    let start = words.contains("ran-start");
    let resume = words.contains("ran-resume") && words.contains(ID);
    assert!(
        start != resume,
        "the spec runs exactly one of the commands: {:?}",
        spec.argv
    );
    start
}

/// A Claude session ready to be restarted: its old agent runs and its capture of [`ID`] is recorded.
struct ClaudeSession {
    sup: Arc<Supervisor>,
    id: String,
    /// Where the capture says Claude's transcript is (or would be).
    transcript_path: std::path::PathBuf,
    /// Set by the `restart_stopped` seam for [`Transcript::SavedWhileStopping`] when it ran with the old agent's process
    /// already gone; false otherwise.
    stopped: Arc<std::sync::atomic::AtomicBool>,
}

/// Create a Claude session whose old agent is alive (with `prompt` as its initial prompt, if any) and record a capture
/// of [`ID`] for it as `transcript` says, checking each fixture premise before any Restart runs.
async fn claude_session(
    state: &StateDir,
    transcript: Transcript,
    launch: Launch,
    prompt: Option<&str>,
) -> ClaudeSession {
    let path = state.path().join("projects").join(format!("{ID}.jsonl"));
    std::fs::create_dir_all(path.parent().unwrap()).expect("the transcript's directory");
    match transcript {
        Transcript::Saved => std::fs::write(&path, b"{}\n").expect("write the transcript"),
        Transcript::NotAFile => {
            std::fs::create_dir(&path).expect("a directory where the file goes")
        }
        Transcript::DanglingSymlink => {
            std::os::unix::fs::symlink(path.with_extension("nowhere"), &path)
                .expect("a symlink to nothing where the file goes")
        }
        Transcript::Missing | Transcript::SavedWhileStopping | Transcript::NotRecorded => {}
    }
    // The old agent: alive until stopped, so Restart stops it the ordinary way.
    let shim = state.path().join("old-agent");
    std::fs::write(&shim, "#!/bin/sh\nexec sleep 300\n").expect("write the old agent stand-in");
    std::fs::set_permissions(&shim, std::os::unix::fs::PermissionsExt::from_mode(0o755))
        .expect("make the old agent stand-in executable");
    let mut seams = host_seams();
    // For a save after the stop, the transcript appears once the old agent is gone: only a check made after the stop
    // can see it. The seam also records whether the old agent's process is really gone when it runs, so the test pins
    // the seam's place, not only the order of seam and check.
    let stopped = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let old_agent = Arc::new(std::sync::atomic::AtomicU32::new(0));
    if transcript == Transcript::SavedWhileStopping {
        let (path, stopped, old_agent) = (path.clone(), stopped.clone(), old_agent.clone());
        seams.faults.restart_stopped = Some(Arc::new(move || {
            let pid = old_agent.load(std::sync::atomic::Ordering::SeqCst);
            // An exited process its host has not reaped yet counts as gone, as it does for the stop's own sweep
            // (`ProcessState::Zombie`). A check that the pid exists would race the reap.
            let gone = pid != 0
                && matches!(
                    crate::procs::read_process(pid),
                    Ok(None | Some((_, _, crate::procs::ProcessState::Zombie)))
                );
            std::fs::write(&path, b"{}\n").expect("save the transcript after the stop");
            stopped.store(gone, std::sync::atomic::Ordering::SeqCst);
        }));
    }
    let sup = Supervisor::new_with_seams(state.path(), shim, SupervisorTimeouts::default(), seams)
        .await
        .expect("supervisor");
    let work = state.path().join("work");
    std::fs::create_dir(&work).expect("the session's directory");
    let created = sup
        .create_session(
            CreateInputs {
                setup_persistent_hooks: false,
                prompt: prompt.map(str::to_string),
                named_start: None,
                github_checkout: None,
                cwd: work.to_str().expect("UTF-8 fixture path"),
                launch: claude_launch(launch),
                title: None,
                cols: 80,
                rows: 24,
                extra_instructions: None,
            },
            None,
        )
        .await
        .expect("create the Claude session");
    let captured = match transcript {
        Transcript::NotRecorded => ID.to_string(),
        _ => crate::agent_kind::claude::stored_conversation(
            ID,
            Some(&serde_json::json!(
                path.to_str().expect("UTF-8 fixture path")
            )),
        ),
    };
    assert_eq!(
        captured.starts_with(farhelm_proto::conversation::CLAUDE_LOCATOR_PREFIX),
        transcript != Transcript::NotRecorded,
        "the fixture premise: the capture carries a transcript exactly when one was recorded"
    );
    sup.record_conversation_for_test(&created.id, &captured)
        .await;
    let ready = sup.session_snapshot(&created.id).await.unwrap().unwrap();
    assert_eq!(ready.restart_offer, RestartOffer::Resume);
    let entry = sup.sessions.lock().await[&created.id].clone();
    let live = entry
        .terminal
        .as_ref()
        .expect("an agent terminal")
        .probe()
        .expect("the agent probe")
        .live_pid()
        .expect("the fixture premise: the old agent runs, so Restart has to stop it");
    old_agent.store(live, std::sync::atomic::Ordering::SeqCst);
    if let Some(prompt) = prompt {
        assert!(
            spec_of(state, &created.id, 0)
                .argv
                .iter()
                .any(|word| word == prompt),
            "the fixture premise: the first launch carried the initial prompt"
        );
    }
    // `symlink_metadata`, not `exists`: a dangling symlink is something at the path, which `exists` (following it) would
    // report as missing.
    assert_eq!(
        path.symlink_metadata().is_ok(),
        matches!(
            transcript,
            Transcript::Saved | Transcript::NotAFile | Transcript::DanglingSymlink
        ),
        "the fixture premise: the transcript's state before the Restart"
    );
    if transcript == Transcript::DanglingSymlink {
        assert!(
            !path.exists(),
            "the fixture premise: following the link finds nothing"
        );
    }
    ClaudeSession {
        sup,
        id: created.id,
        transcript_path: path,
        stopped,
    }
}

/// Run the Restart `how` says on `session`, whose launch was created from `launch`, and return its outcome unchecked.
async fn restart(session: &ClaudeSession, launch: Launch, how: How) -> anyhow::Result<SessionInfo> {
    let (sup, id) = (&session.sup, &session.id);
    match how {
        How::Plain => sup.restart_session(id, true, None, None).await,
        How::With(replacement) => {
            sup.restart_session(id, true, Some(*replacement), None)
                .await
        }
        How::Named => {
            let launch = claude_launch(launch);
            let named = farhelm_proto::NamedConversationStart {
                conversation: "named-target".into(),
                argv: IntegrationSnapshot::of(&launch)
                    .filled_named_resume_argv("named-target")
                    .expect("the named resume argv"),
            };
            sup.restart_session_named(
                id,
                false,
                true,
                Some(launch),
                None,
                Some(named),
                Default::default(),
                None,
            )
            .await
        }
    }
}

/// Create the session [`claude_session`] describes, run the Restart `how` says, which must succeed, and return the spec
/// the relaunched generation published, with the session's id.
///
/// For a plain Restart or Restart with that resumed, it also checks that the capture survived unchanged and Resume is
/// still offered: the fresh-start clear (R-XV9Y4) must follow the check's "start" answer, never a Restart as such. A
/// named Restart is left out, since its capture follows the named-start rules (R-K9YVJ, R-7ST9B).
async fn restart_claude(
    state: &StateDir,
    transcript: Transcript,
    launch: Launch,
    how: How,
    prompt: Option<&str>,
) -> (Arc<Supervisor>, String, LaunchSpec) {
    let session = claude_session(state, transcript, launch, prompt).await;
    let named = matches!(how, How::Named);
    let before = session
        .sup
        .store
        .session(&session.id)
        .await
        .unwrap()
        .unwrap();
    restart(&session, launch, how).await.expect("the Restart");
    if transcript == Transcript::SavedWhileStopping {
        assert!(
            session.stopped.load(std::sync::atomic::Ordering::SeqCst)
                && session.transcript_path.is_file(),
            "the fixture premise: the transcript was saved after the old agent's process was gone"
        );
    }
    let generation = session
        .sup
        .store
        .session(&session.id)
        .await
        .unwrap()
        .unwrap()
        .generation;
    assert_eq!(generation, 1, "the Restart relaunched once");
    let spec = spec_of(state, &session.id, generation);
    if !named && !ran_start(&spec) {
        let after = session
            .sup
            .store
            .session(&session.id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            (&after.captured_conversation, &after.conversation_source),
            (&before.captured_conversation, &before.conversation_source),
            "{transcript:?}: a Restart that resumed keeps its capture"
        );
        assert_eq!(
            session
                .sup
                .session_snapshot(&session.id)
                .await
                .unwrap()
                .unwrap()
                .restart_offer,
            RestartOffer::Resume,
            "{transcript:?}: a Restart that resumed still offers Resume"
        );
    }
    (session.sup, session.id, spec)
}

/// The bug this fixes: Claude reports its id at launch but saves nothing until the first prompt, so resuming before
/// that fails with "No conversation found" and leaves an empty terminal. Specified, for a command launch and an agent
/// launch: with the reported transcript missing, a plain Restart runs the session's start command and clears the
/// capture (R-XV9Y4), so the session offers no Restart until the new run reports (R-S249S). A kept capture would let a
/// new run that never reports be abandoned by the next Restart, which would find the same missing file and start over.
/// The agent launch is created with an initial prompt, which the fresh start must not send again: a prompt is never
/// stored, and a Restart passes none.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_restart_before_claude_saved_anything_runs_the_start_command() {
    for (launch, prompt) in [(Launch::Command, None), (Launch::Agent, Some(PROMPT))] {
        let state = StateDir::new();
        let (sup, id, spec) =
            restart_claude(&state, Transcript::Missing, launch, How::Plain, prompt).await;
        assert!(ran_start(&spec), "{launch:?}: {:?}", spec.argv);
        assert!(
            !spec.argv.iter().any(|word| word.contains(PROMPT)),
            "{launch:?}: the fresh start sends no initial prompt: {:?}",
            spec.argv
        );
        let row = sup.store.session(&id).await.unwrap().unwrap();
        assert_eq!(
            (
                row.captured_conversation.as_deref(),
                row.conversation_source.as_deref()
            ),
            (None, None),
            "{launch:?}: the fresh start clears the capture and its source"
        );
        let entry = sup.sessions.lock().await[&id].clone();
        assert_eq!(
            entry.run.capture.lock().unwrap().committed_conversation(),
            None,
            "{launch:?}: the published mirror is cleared too"
        );
        assert_eq!(
            sup.session_snapshot(&id)
                .await
                .unwrap()
                .unwrap()
                .restart_offer,
            RestartOffer::NotCaptured,
            "{launch:?}"
        );
    }
}

/// Clearing the capture is part of the relaunch, so a fresh start that fails before anything spawned must leave the
/// session as it was rather than strand it without the Restart it had. Specified: with the transcript missing and the
/// next launch spec's path occupied, a plain Restart fails at publication, and the stored capture, its source and
/// ownership version, the in-memory mirror and the listed Resume offer all come back as they were. Once the obstruction
/// is gone, the same Restart runs the start command and clears the capture, so the clear is undone only by the abort.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_fresh_start_that_fails_before_spawning_keeps_the_old_capture() {
    let state = StateDir::new();
    let session = claude_session(&state, Transcript::Missing, Launch::Command, None).await;
    let (sup, id) = (&session.sup, &session.id);
    let before = sup.store.session(id).await.unwrap().unwrap();
    assert!(
        before.captured_conversation.is_some(),
        "the fixture premise: the session has a capture to keep"
    );
    // A launch-spec collision fails the relaunch after the generation transaction cleared the capture and before the
    // new terminal can start: the definitive pre-spawn failure whose abort restores what the transaction cleared.
    let obstruction = crate::launch::spec_path_for_launch(state.path(), id, before.generation + 1);
    drop(std::fs::File::create_new(&obstruction).expect("occupy the next launch spec"));
    let error = restart(&session, Launch::Command, How::Plain)
        .await
        .expect_err("the launch-spec collision aborts the Restart");
    assert!(
        format!("{error:#}").contains("publishing this restart's launch spec"),
        "the failure comes from the definitive pre-spawn step: {error:#}"
    );

    let restored = sup.store.session(id).await.unwrap().unwrap();
    assert_eq!(
        restored.generation,
        before.generation + 1,
        "the generation was opened, so the capture was restored by the abort, not left untouched by a refusal"
    );
    assert_ne!(restored.outcome, LastOutcome::Launching);
    assert_eq!(restored.captured_conversation, before.captured_conversation);
    assert_eq!(restored.conversation_source, before.conversation_source);
    assert_eq!(
        restored.capture_ownership_version,
        before.capture_ownership_version
    );
    let entry = sup.sessions.lock().await[id].clone();
    assert_eq!(
        entry.run.capture.lock().unwrap().committed_conversation(),
        before.captured_conversation.as_deref(),
        "the in-memory mirror is restored with the row"
    );
    let listed = crate::service::listing::list_all(sup)
        .await
        .expect("list after the failed Restart")
        .sessions
        .into_iter()
        .find(|row| &row.id == id)
        .expect("the failed Restart republishes the session");
    assert_eq!(listed.restart_offer, RestartOffer::Resume);

    std::fs::remove_file(&obstruction).expect("remove the deliberate collision");
    restart(&session, Launch::Command, How::Plain)
        .await
        .expect("the Restart succeeds once the obstruction is gone");
    let relaunched = sup.store.session(id).await.unwrap().unwrap();
    assert_eq!(relaunched.generation, restored.generation + 1);
    assert!(
        ran_start(&spec_of(&state, id, relaunched.generation)),
        "the retry starts fresh: the transcript is still missing"
    );
    assert_eq!(relaunched.captured_conversation, None);
    assert_eq!(
        sup.session_snapshot(id)
            .await
            .unwrap()
            .unwrap()
            .restart_offer,
        RestartOffer::NotCaptured
    );
}

/// A saved conversation must resume exactly as before; the check may only ever add a fresh start where resuming
/// would have failed. Specified: with the transcript a regular file, the resume command of the reported id runs, and
/// the capture and the Resume offer stay (checked in [`restart_claude`]).
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_restart_after_claude_saved_its_conversation_resumes_it() {
    let state = StateDir::new();
    let (_, _, spec) =
        restart_claude(&state, Transcript::Saved, Launch::Command, How::Plain, None).await;
    assert!(!ran_start(&spec), "{:?}", spec.argv);
}

/// Only a missing file means "nothing saved": an unreadable answer is not evidence that the conversation is gone, and
/// starting over on one would lose a conversation a resume could still reopen. The check opens the transcript without
/// following a symlink (R-K0Y45), so a link to nothing is something at the path rather than a missing file. Specified:
/// with a directory, or a symlink to nothing, where the transcript should be, the resume command runs.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_transcript_that_is_not_a_file_still_resumes() {
    for transcript in [Transcript::NotAFile, Transcript::DanglingSymlink] {
        let state = StateDir::new();
        let (_, _, spec) =
            restart_claude(&state, transcript, Launch::Command, How::Plain, None).await;
        assert!(!ran_start(&spec), "{transcript:?}: {:?}", spec.argv);
    }
}

/// Give a live session's entry another stored launch and the integration snapshot that launch resolves to, sharing
/// everything else with the entry it replaces, as a rename does (`renamed_entry`). It stands in for a session whose stored start command an older build accepted and this one
/// refuses: no create path can make one now, since a create checks the start command the same way.
async fn with_stored_launch(sup: &Supervisor, id: &str, launch: SessionLaunch) {
    let mut sessions = sup.sessions.lock().await;
    let entry = &sessions[id];
    let mut info = entry.info.clone();
    let snapshot = IntegrationSnapshot::of(&launch);
    info.launch = launch;
    let replaced = Arc::new(SessionEntry {
        info,
        terminal: entry.terminal.clone(),
        direct: entry.direct.clone(),
        run: entry.run.clone(),
        session: entry.session.clone(),
        snapshot,
        canonical_cwd: entry.canonical_cwd.clone(),
        generation: entry.generation,
        scope: entry.scope.clone(),
    });
    sessions.insert(id.to_string(), replaced);
}

/// The check may add a fresh start where resuming would fail, but must never refuse a Restart that resumed before the
/// check existed (R-3NW63). A start command this build refuses only loses the fresh option: the Restart resumes without
/// checking the transcript and says so in the supervisor log. Specified: with the transcript missing and a stored start
/// command that fails its placeholder check, a plain Restart succeeds, logs the warning, runs the resume command of the
/// reported id, and keeps the capture and the Resume offer (checked as in [`restart_claude`]).
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_start_command_that_fails_its_checks_resumes_unchecked() {
    let state = StateDir::new();
    let session = claude_session(&state, Transcript::Missing, Launch::Command, None).await;
    let (sup, id) = (&session.sup, &session.id);
    let refused = declared_command(
        "echo ran-start {farhelm_args};",
        LaunchHarness::Claude,
        Some("echo ran-resume {conversation} {farhelm_args}"),
    );
    let refusal = format!(
        "{:#}",
        sup.fresh_restart_argv(&refused)
            .expect_err("the fixture premise: this build refuses the start command")
    );
    assert!(
        refusal.contains("unquoted as its own word"),
        "the fixture premise: the placeholder check refuses it: {refusal}"
    );
    with_stored_launch(sup, id, refused).await;
    let before = sup.store.session(id).await.unwrap().unwrap();
    let capture = farhelm_testtrace::current_capture().expect("annotated test has a trace capture");

    restart(&session, Launch::Command, How::Plain)
        .await
        .expect("the Restart resumes rather than refusing");
    // The warning is also the evidence that the Restart took the refused-start branch, rather than resuming because
    // the transcript check somehow found a file.
    let warned = capture
        .matching("this session's start command fails its checks")
        .expect("a complete trace window");
    assert_eq!(
        warned.len(),
        1,
        "one warning for the one Restart: {warned:?}"
    );
    assert_eq!(warned[0].level, "WARN");
    let after = sup.store.session(id).await.unwrap().unwrap();
    assert_eq!(
        after.generation,
        before.generation + 1,
        "the Restart relaunched once"
    );
    let spec = spec_of(&state, id, after.generation);
    assert!(
        !ran_start(&spec),
        "the resume command runs: {:?}",
        spec.argv
    );
    assert_eq!(
        (&after.captured_conversation, &after.conversation_source),
        (&before.captured_conversation, &before.conversation_source),
        "a Restart that resumed keeps its capture"
    );
    assert_eq!(
        sup.session_snapshot(id)
            .await
            .unwrap()
            .unwrap()
            .restart_offer,
        RestartOffer::Resume
    );
}

/// The choice is made once the old agent has stopped, so a prompt Claude saved at the last moment is resumed rather
/// than lost to a check made too early. Specified: with the transcript missing when the Restart begins and written
/// only once the old agent is gone (before the check), the resume command runs, and the capture and the Resume offer
/// stay (checked in [`restart_claude`]).
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_transcript_saved_while_the_old_agent_stops_is_resumed() {
    let state = StateDir::new();
    let (_, _, spec) = restart_claude(
        &state,
        Transcript::SavedWhileStopping,
        Launch::Command,
        How::Plain,
        None,
    )
    .await;
    assert!(!ran_start(&spec), "{:?}", spec.argv);
}

/// A capture an older build stored has no transcript to check, and must keep resuming as it always did. Specified:
/// with a bare id and no file anywhere, the resume command runs.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_bare_id_from_an_older_build_resumes_unchecked() {
    let state = StateDir::new();
    let (_, _, spec) = restart_claude(
        &state,
        Transcript::NotRecorded,
        Launch::Command,
        How::Plain,
        None,
    )
    .await;
    assert!(!ran_start(&spec), "{:?}", spec.argv);
}

/// Restart with runs the replacement launch, so a fresh start must run the replacement's start command, not the old
/// launch's. Specified: with the transcript missing, Restart with a command launch whose start command differs runs
/// that new start command.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn restart_with_starts_the_replacement_when_nothing_was_saved() {
    let state = StateDir::new();
    let replacement = declared_command(
        "echo ran-start-replacement {farhelm_args}",
        LaunchHarness::Claude,
        Some("echo ran-resume {conversation} {farhelm_args}"),
    );
    let (_, _, spec) = restart_claude(
        &state,
        Transcript::Missing,
        Launch::Command,
        How::With(Box::new(replacement)),
        None,
    )
    .await;
    assert!(ran_start(&spec), "{:?}", spec.argv);
    assert!(
        spec.argv.join(" ").contains("ran-start-replacement"),
        "the replacement's start command runs: {:?}",
        spec.argv
    );
}

/// A named Restart runs the conversation the user chose, so whether Claude saved the old one is beside the point and
/// must not turn it into a fresh start. Specified: with the transcript of the old capture missing, a Restart with a
/// named conversation runs the resume command of that named conversation.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_named_restart_runs_its_conversation_whatever_was_saved() {
    let state = StateDir::new();
    let (_, _, spec) =
        restart_claude(&state, Transcript::Missing, Launch::Agent, How::Named, None).await;
    let words = spec.argv.join(" ");
    assert!(
        words.contains("ran-resume")
            && words.contains("named-target")
            && !words.contains("ran-start"),
        "the named conversation's resume runs: {:?}",
        spec.argv
    );
}

/// Restart `id` through the control dispatcher, as the helm sends it, with `extra_instructions` for the relaunch, and
/// require the success reply.
///
/// The extra instructions travel from the request through the handler, the Restart's relaunch plan and the spawn into
/// `{farhelm_args}`, and only the control path covers the first of those handoffs: [`restart`] calls the supervisor
/// directly, which starts below the handler.
async fn restart_over_control(
    sup: &Arc<Supervisor>,
    id: &str,
    req_id: u64,
    extra_instructions: Option<&str>,
) {
    let reply = super::host_terminals::control_reply(
        sup,
        ControlMsg::RestartSession {
            bulk: false,
            setup_persistent_hooks: Default::default(),
            extra_instructions: extra_instructions.map(str::to_string),
            req_id,
            named_start: None,
            session_id: id.to_string(),
            stop_if_running: true,
            with: None,
            expected_launch: None,
        },
    )
    .await;
    assert!(
        matches!(reply, ControlMsg::SessionRestarted { req_id: got, .. } if got == req_id),
        "the Restart succeeds: {reply:?}"
    );
}

/// A Restart while the blocked-agent instruction setting is on must hand the relaunched agent the request's extra
/// instructions (R-WZ1M0, R-6K6BY). Nothing else notices if they are dropped on the way: the agent simply starts
/// without them. Specified: with instructions on (the supervisor's default), a Restart request carrying extra
/// instructions relaunches Claude with a start hook that has `--extra-instructions` and that text right after its
/// `--announce`, whether the Restart resumed the saved conversation or started fresh because nothing was saved. The
/// text is the request's alone, never stored on the session: the launch before it carried none, and a later Restart
/// that sends none relaunches without it.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_restart_hands_its_extra_instructions_to_the_relaunched_start_hook() {
    const EXTRA: &str = "restart extra instructions mark";
    let flag = format!(
        "--announce --extra-instructions {}",
        farhelm_proto::text::shell_quote(EXTRA)
    );
    for transcript in [Transcript::Saved, Transcript::Missing] {
        let state = StateDir::new();
        let session = claude_session(&state, transcript, Launch::Agent, None).await;
        let (sup, id) = (&session.sup, session.id.as_str());
        let words = |generation| spec_of(&state, id, generation).argv.join(" ");
        let created = words(0);
        assert!(
            created.contains("--announce") && !created.contains("--extra-instructions"),
            "the fixture premise: instructions are on, and the create sent no extra instructions: {created}"
        );

        restart_over_control(sup, id, 1, Some(EXTRA)).await;
        let relaunched = spec_of(&state, id, 1);
        assert_eq!(
            ran_start(&relaunched),
            transcript == Transcript::Missing,
            "{transcript:?}: the fixture premise: the Restart took the resume or fresh path it was set up for"
        );
        assert!(
            words(1).contains(&flag),
            "{transcript:?}: the relaunched start hook carries the extra instructions: {:?}",
            relaunched.argv
        );

        // A fresh start clears the capture, so only the resumed session offers another Restart to check this on.
        if transcript == Transcript::Saved {
            restart_over_control(sup, id, 2, None).await;
            let again = words(2);
            assert!(
                again.contains("--announce") && !again.contains("--extra-instructions"),
                "a later Restart without extra instructions relaunches without them: {again}"
            );
        }
    }
}
