//! Restart of a Claude session, including launches without tracking. When a report named a transcript, Restart
//! resumes if Claude saved the conversation or finished a turn in it. Otherwise it starts fresh (R-KFY26),
//! clears the capture (R-XV9Y4) and tells the user which conversation was dropped (R-NEB0H).
//!
//! Each test drives the public Restart path on a supervisor with real terminal hosts. For a relaunch we read
//! the published launch spec, which is what the launch shim would execute. The shim itself is a stand-in that
//! never consumes the spec. It runs `sleep` to keep the old agent alive so Restart takes its ordinary
//! stop path. A save made after the stop is placed through the supervisor's `restart_stopped` seam, which runs once the
//! old agent is gone and before the check.

use super::*;
use crate::agent_kind::AgentHooks;
use crate::launch::LaunchSpec;
use crate::store::StoredSessionNotification;
use farhelm_proto::TrackingSkip;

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

/// Reopen the same state with a new host policy. A second supervisor that missed the state directory claim
/// would run read-only and never take over the live terminal.
async fn with_hooks(state: &StateDir, shim: &Path, agent_hooks: AgentHooks) -> Arc<Supervisor> {
    let sup = Supervisor::new_with_seams(
        state.path(),
        shim.to_owned(),
        SupervisorTimeouts::default(),
        SupervisorSeams {
            agent_hooks,
            launch_shell: Some("/bin/sh".into()),
            ..host_seams()
        },
    )
    .await
    .unwrap();
    assert!(sup.owns_state_dir());
    sup
}

/// Check the actual list projection, since a usable capture can hide a skip that remains on disk.
async fn listed_session(sup: &Supervisor, id: &str) -> SessionInfo {
    crate::service::listing::list_all(sup)
        .await
        .unwrap()
        .sessions
        .into_iter()
        .find(|info| info.id == id)
        .expect("the supervisor lists this session")
}

/// The listing and both unnamed restarts must agree about the launch that actually ran. In particular, an
/// upgraded row has no skip evidence even if today's policy and the saved command both suggest an explanation.
/// An agent request supplies the expected launch. Restart with supplies a valid replacement with Resume enabled.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn restart_explains_the_launch_policy_after_the_host_policy_changes() {
    let settings = "claude --settings strict.json {farhelm_args}";
    let resume = "claude --resume {conversation} {farhelm_args}";
    for (command, resume, skip, old_row) in [
        (
            "claude {farhelm_args}",
            Some(resume),
            TrackingSkip::HostPolicy,
            false,
        ),
        (
            settings,
            Some(resume),
            TrackingSkip::UserSettingsFlag,
            false,
        ),
        (settings, None, TrackingSkip::UserSettingsFlag, false),
        (settings, Some(resume), TrackingSkip::UserSettingsFlag, true),
    ] {
        let state = StateDir::new();
        let shim = long_lived_launcher(&state);
        let (first, next) = if skip == TrackingSkip::HostPolicy {
            (AgentHooks::None, AgentHooks::All)
        } else {
            (AgentHooks::All, AgentHooks::None)
        };
        let sup = with_hooks(&state, &shim, first).await;
        let launch = declared_command(command, LaunchHarness::Claude, resume);
        let created = sup
            .create_session(
                CreateInputs {
                    cwd: state.path().to_str().unwrap(),
                    launch: launch.clone(),
                    title: None,
                    cols: 80,
                    rows: 24,
                    github_checkout: None,
                    named_start: None,
                    synthetic_prompt: false,
                    prompt: None,
                    setup_persistent_hooks: false,
                    extra_instructions: None,
                },
                None,
            )
            .await
            .unwrap();
        let id = &created.id;
        let row = sup.store.session(id).await.unwrap().unwrap();
        assert!(!row.launch_hooked);
        assert_eq!(row.tracking_skip, Some(skip));
        assert_eq!(created.tracking_skip, resume.is_some().then_some(skip));
        if old_row {
            // Match the result of migrating a row from before skip reasons. The store tests exercise the migration.
            sup.store
                .record_persistent_hook_setup(
                    id,
                    row.generation,
                    false,
                    &row.persistent_hook_setup,
                    None,
                )
                .await
                .unwrap();
        }
        sup.stop_in_order().await;
        drop(sup);

        let sup = with_hooks(&state, &shim, next).await;
        let host = own_agent_host(&sup, id, row.generation).await;
        let pid = host
            .probe()
            .unwrap()
            .live_pid()
            .expect("the original agent runs after takeover");
        let listed = listed_session(&sup, id).await;
        let blocker = (resume.is_some() && !old_row).then_some(skip);
        let offer = if resume.is_some() {
            RestartOffer::NotCaptured
        } else {
            RestartOffer::NoResumeCommand
        };
        assert_eq!(listed.restart_offer, offer);
        assert_eq!(listed.tracking_skip, blocker);
        for (replacement, expected) in [
            (None, Some(launch)),
            (Some(claude_launch(Launch::Command)), None),
        ] {
            let error = sup
                .restart_session(id, true, replacement, expected)
                .await
                .unwrap_err();
            assert_eq!(error_kind(&error), ErrorKind::Conflict, "{error:#}");
            let message = format!("{error:#}");
            if blocker.is_some() {
                assert!(message.contains("Claude"), "{message}");
            }
            assert_eq!(
                message.contains("FARHELM_AGENT_HOOKS"),
                blocker == Some(TrackingSkip::HostPolicy),
                "{message}"
            );
            assert_eq!(
                message.contains("--settings"),
                blocker == Some(TrackingSkip::UserSettingsFlag),
                "{message}"
            );
            assert_eq!(
                message.contains("isn't configured for Resume"),
                resume.is_none(),
                "{message}"
            );
            assert_eq!(
                message.contains("normally becomes available"),
                old_row,
                "{message}"
            );
            assert!(!message.contains("feedback"), "{message}");
            assert_eq!(
                host.probe().unwrap().live_pid(),
                Some(pid),
                "a refusal must leave the agent running"
            );
        }
    }
}

/// A resume command can have its own settings even though the start command took Farhelm's hooks. The
/// replacement must record the actual skip but still advertise and accept Restart on the saved conversation.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_skip_on_resume_keeps_the_saved_conversation_resumable() {
    let state = StateDir::new();
    let replacement = declared_command(
        "echo ran-start {farhelm_args}",
        LaunchHarness::Claude,
        Some("echo ran-resume --settings strict.json {conversation} {farhelm_args}"),
    );
    let (sup, id, spec) = restart_claude(
        &state,
        Transcript::Saved,
        Launch::Command,
        How::With(Box::new(replacement)),
        None,
    )
    .await;
    assert!(!ran_start(&spec));
    let row = sup.store.session(&id).await.unwrap().unwrap();
    assert_eq!(row.tracking_skip, Some(TrackingSkip::UserSettingsFlag));
    let listed = listed_session(&sup, &id).await;
    assert_eq!(listed.restart_offer, RestartOffer::Resume);
    assert_eq!(listed.tracking_skip, None);
    let again = sup.restart_session(&id, true, None, None).await.unwrap();
    assert_eq!(again.restart_offer, RestartOffer::Resume);
    assert_eq!(again.tracking_skip, None);
    assert!(!ran_start(&spec_of(&state, &id, row.generation + 1)));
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
                guarded_reviewer: None,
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
    claude_session_with(state, transcript, launch, prompt, host_seams()).await
}

/// [`claude_session`] on a supervisor with `seams`, for a Restart that has to fail or pause at a chosen point.
async fn claude_session_with(
    state: &StateDir,
    transcript: Transcript,
    launch: Launch,
    prompt: Option<&str>,
    mut seams: SupervisorSeams,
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
                synthetic_prompt: false,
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
                None,
                id,
                None,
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
        assert_eq!(
            notices(&session.sup, &session.id).await,
            [],
            "{transcript:?}: a Restart that resumed dropped nothing, so it says nothing"
        );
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

/// Session `id`'s stored notifications, newest first, checked against what the published entry shows clients.
async fn notices(sup: &Arc<Supervisor>, id: &str) -> Vec<StoredSessionNotification> {
    let stored = sup.store.session_notification_records(id).await.unwrap();
    let entry = sup.sessions.lock().await[id].clone();
    assert_eq!(
        *entry.session.notifications.lock().unwrap(),
        stored,
        "clients see what is stored"
    );
    stored
}

/// Require exactly one notification on session `id`: the unresolved one on launch `generation` that names [`ID`] and
/// tells the user how to reopen it from a session with this kind of `launch`. The bell needs the same ID separately
/// for Copy, since it cannot recover it from the prose.
///
/// The two ways are told apart by what each alone names: Restart with can name a conversation only for an agent launch
/// (R-ANCKG, R-EY4Z6). Both must name the limit in a session's own sandbox or container, which the supervisor cannot
/// know it runs in (R-PHRDP).
async fn assert_dropped_notice(
    sup: &Arc<Supervisor>,
    id: &str,
    generation: i64,
    launch: &SessionLaunch,
) {
    let notices = notices(sup, id).await;
    let [notice] = notices.as_slice() else {
        panic!("one notification for the one dropped conversation: {notices:?}");
    };
    assert_eq!(
        (notice.kind.as_str(), notice.generation),
        ("conversation_dropped", generation)
    );
    assert!(!notice.notification.resolved, "{notice:?}");
    assert_eq!(
        notice.notification.dropped_conversation_id.as_deref(),
        Some(ID)
    );
    let text = &notice.notification.text;
    assert!(
        text.contains("didn't resume") && text.contains(&format!("conversation ({ID})")),
        "it says what happened and names the conversation: {text}"
    );
    let (this_way, other_way) = match launch {
        SessionLaunch::Agent { .. } => ("try Restart with…", "use Replace with…"),
        SessionLaunch::Command(_) | SessionLaunch::Legacy { .. } => {
            ("use Replace with…", "try Restart with…")
        }
    };
    assert!(
        text.contains(this_way) && !text.contains(other_way),
        "{launch:?}: {text}"
    );
    assert!(text.contains("In a sandbox or container session"), "{text}");
}

/// The bug this fixes: Claude reports its id at launch but saves nothing until the first prompt, so resuming before
/// that fails with "No conversation found" and leaves an empty terminal. Specified, for a command launch and an agent
/// launch: with the reported transcript missing, a plain Restart runs the session's start command and clears the
/// capture (R-XV9Y4), so the session offers no Restart until the new run reports (R-S249S). A kept capture would let a
/// new run that never reports be abandoned by the next Restart, which would find the same missing file and start over.
/// The agent launch is created with an initial prompt, which the fresh start must not send again: a prompt is never
/// stored, and a Restart passes none. The session's notification names the dropped conversation (R-NEB0H), since the
/// session no longer does.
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
        assert_dropped_notice(&sup, &id, 1, &claude_launch(launch)).await;
    }
}

/// The notification is the only place left where the user finds the old conversation's ID, so nothing the new run does
/// may close it. Specified, on a session from before launch kinds: the reply to the Restart already carries the
/// notification, with the way to reopen that such a session has; and after the new run reports its own conversation,
/// which makes Restart available again, a capture pass (which resolves the warnings that condition ends) leaves the
/// notification unresolved.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn the_new_runs_report_does_not_resolve_the_dropped_conversation() {
    let state = StateDir::new();
    let session = claude_session(&state, Transcript::Missing, Launch::Command, None).await;
    let (sup, id) = (&session.sup, &session.id);
    let legacy = SessionLaunch::Legacy {
        invocation: "echo ran-start".into(),
        agent_kind: AgentKind::Claude,
        resume_template: Some(vec![
            "echo".into(),
            "ran-resume".into(),
            crate::agent_kind::CONVERSATION_PLACEHOLDER.into(),
        ]),
    };
    with_stored_launch(sup, id, legacy.clone()).await;
    let reply = restart(&session, Launch::Command, How::Plain)
        .await
        .expect("the Restart");
    assert!(ran_start(&spec_of(&state, id, 1)), "the fixture premise");
    assert_dropped_notice(sup, id, 1, &legacy).await;
    assert_eq!(reply.notifications.len(), 1, "{:?}", reply.notifications);

    sup.record_conversation_for_test(id, "conv-of-the-new-run")
        .await;
    assert_eq!(
        crate::service::status::session_restart_offer(&sup.sessions.lock().await[id]),
        RestartOffer::Resume,
        "the fixture premise: the condition that resolves other warnings holds"
    );
    sup.capture_pass(true).await;
    assert_dropped_notice(sup, id, 1, &legacy).await;
}

/// Put `session` through reports of `events` from the Claude of its current launch, each an event name and a
/// conversation, all naming a transcript file that does not exist. They carry the launch's own generation, as the hook
/// of a restarted Claude does: a report for an earlier launch is refused.
async fn report_turns(session: &ClaudeSession, events: &[(&str, &str)]) {
    for (event, conversation) in events {
        let transcript = session
            .transcript_path
            .with_file_name(format!("{conversation}.jsonl"));
        assert!(
            transcript.symlink_metadata().is_err(),
            "the fixture premise: Farhelm finds no file at {}",
            transcript.display()
        );
        let mut report = claude_pin::claude_report(event, conversation, &transcript);
        let row = session.sup.store.session(&session.id).await.unwrap();
        report.launch_generation = Some(row.unwrap().generation);
        session
            .sup
            .report_conversation(&session.id, report)
            .await
            .expect("the session's own Claude reports");
    }
}

/// The loss this guards: `/cd` moves Claude's file, or a wrapper hides it, and Restart of a session with real work in
/// it started a new conversation, although Claude would have found the old one by its ID. Specified, for both launch
/// kinds: once Claude has finished a turn in the conversation, a Restart that finds no file runs the resume command,
/// keeps the capture and the Resume offer, and posts nothing. The resumed Claude then names a file under the session's
/// folder, where a moved conversation has none, and the next Restart must still resume.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_finished_turn_resumes_a_conversation_whose_file_is_missing() {
    for launch in [Launch::Command, Launch::Agent] {
        let state = StateDir::new();
        let session = claude_session(&state, Transcript::Missing, launch, None).await;
        let (sup, id) = (&session.sup, &session.id);
        report_turns(&session, &[("Stop", ID)]).await;
        for generation in 1..=2 {
            restart(&session, launch, How::Plain)
                .await
                .expect("the Restart");
            let spec = spec_of(&state, id, generation);
            assert!(!ran_start(&spec), "{launch:?}: {:?}", spec.argv);
            let row = sup.store.session(id).await.unwrap().unwrap();
            assert_eq!(
                row.captured_conversation.as_deref(),
                Some(ID),
                "{launch:?}: the session keeps its conversation"
            );
            assert_eq!(
                sup.session_snapshot(id)
                    .await
                    .unwrap()
                    .unwrap()
                    .restart_offer,
                RestartOffer::Resume,
                "{launch:?}"
            );
            assert_eq!(
                notices(sup, id).await,
                [],
                "{launch:?}: nothing was dropped"
            );
            report_turns(&session, &[("SessionStart", ID)]).await;
        }
    }
}

/// The user can press Restart while Claude works, and the turn can finish while Farhelm stops it. Claude's report then
/// changes how the conversation is stored after the Restart has read it, and a Restart that took that for another
/// conversation would refuse with the agent already stopped. Specified, for both launch kinds and with no file: when the
/// first finished turn is reported once the old agent is gone, the Restart resumes the conversation, keeps it, and posts
/// nothing; when the report names another conversation instead, the Restart still refuses, because the user was not
/// offered that one. The refusal must make clear that the stop already
/// happened and no new agent started.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_turn_finished_while_the_old_agent_stops_is_resumed() {
    for launch in [Launch::Command, Launch::Agent] {
        for (event, conversation) in [("Stop", ID), ("SessionStart", "conv-other")] {
            let state = StateDir::new();
            // Filled once the session exists. Weak, since the supervisor owns the seam that holds it.
            let late: Arc<std::sync::OnceLock<(std::sync::Weak<Supervisor>, String)>> =
                Arc::default();
            let transcript = state
                .path()
                .join("projects")
                .join(format!("{conversation}.jsonl"));
            let mut seams = host_seams();
            let reporting = late.clone();
            seams.faults.restart_stopped = Some(Arc::new(move || {
                let (sup, id) = reporting.get().expect("the session exists by now");
                let sup = sup.upgrade().expect("the supervisor runs this Restart");
                let report = claude_pin::claude_report(event, conversation, &transcript);
                // The seam is synchronous. The Restart holds nothing that admission waits for.
                tokio::task::block_in_place(|| {
                    tokio::runtime::Handle::current().block_on(sup.report_conversation(id, report))
                })
                .expect("the late report is admitted");
            }));
            let session =
                claude_session_with(&state, Transcript::Missing, launch, None, seams).await;
            let (sup, id) = (&session.sup, &session.id);
            late.set((Arc::downgrade(sup), id.clone()))
                .expect("set only here");
            let outcome = restart(&session, launch, How::Plain).await;
            let row = sup.store.session(id).await.unwrap().unwrap();
            assert_eq!(
                row.captured_conversation
                    .as_deref()
                    .and_then(crate::agent_kind::claude::session_id)
                    .as_deref(),
                Some(conversation),
                "{launch:?}: the late report was recorded, and the Restart kept it"
            );
            assert_eq!(
                notices(sup, id).await,
                [],
                "{launch:?}: nothing was dropped"
            );
            if conversation == ID {
                outcome.expect("the Restart");
                let spec = spec_of(&state, id, 1);
                assert!(!ran_start(&spec), "{launch:?}: {:?}", spec.argv);
            } else {
                let error = outcome.expect_err("the user was not offered this conversation");
                let message = format!("{error:#}");
                for expected in [
                    "conversation changed",
                    "The old agent was stopped",
                    "no new one started",
                    "Try Restart again",
                ] {
                    assert!(message.contains(expected), "{launch:?}: {error:#}");
                }
            }
        }
    }
}

/// A Claude session with no transcript, on a supervisor where the report of a finished turn in `conversation` appears on
/// disk during the next Restart, once the old agent is gone. It is written in the seam right before the Restart decides
/// what to run, so the file watch has no time to apply it first.
async fn session_with_waiting_turn(
    state: &StateDir,
    launch: Launch,
    conversation: &str,
) -> ClaudeSession {
    use crate::hook_report::{self, HookReport, RecordedLink};
    // Filled in below, since the report's ancestry names the old agent's process.
    let waiting: Arc<std::sync::OnceLock<(String, HookReport)>> = Arc::default();
    let mut seams = host_seams();
    let (reporting, state_dir) = (waiting.clone(), state.path().to_path_buf());
    seams.faults.restart_stopped = Some(Arc::new(move || {
        let (id, report) = reporting.get().expect("the session exists by now");
        hook_report::write_report(&state_dir, id, report).expect("leave the report on disk");
    }));
    let session = claude_session_with(state, Transcript::Missing, launch, None, seams).await;
    let agent = session.sup.sessions.lock().await[&session.id]
        .terminal
        .as_ref()
        .expect("an agent terminal")
        .probe()
        .expect("the agent probe")
        .live_pid()
        .expect("the fixture premise: the old agent runs");
    let agent = crate::procs::ProcessIdentity::read(agent).expect("the old agent's identity");
    let link = |pid, ppid, start, argv: &[&str]| crate::procs::ChainLink {
        pid,
        ppid,
        start,
        exe: format!("/opt/test/{}", argv[0]).into_bytes(),
        argv: Some(argv.iter().map(|word| word.as_bytes().to_vec()).collect()),
        cwd: None,
    };
    // Only the hook command's own words are accepted as a reporter.
    let hook = link(900_110, agent.pid, 2, &["farhelm", "internal", "hook"]);
    let transcript = session
        .transcript_path
        .with_file_name(format!("{conversation}.jsonl"));
    let report = HookReport {
        version: hook_report::FORMAT_VERSION,
        vendor: farhelm_proto::ReportVendor::Claude,
        conversation: conversation.to_string(),
        source: String::new(),
        transcript_path: Some(serde_json::json!(transcript)),
        hook_event_name: Some(serde_json::json!("Stop")),
        agent_id: None,
        ancestry: Some(vec![
            RecordedLink::from(&hook),
            RecordedLink::from(&link(agent.pid, 1, agent.start, &["claude"])),
        ]),
        ancestry_ended: None,
    };
    assert!(
        waiting.set((session.id.clone(), report)).is_ok(),
        "set only here"
    );
    session
}

/// Claude's hook leaves its report as a file, and the supervisor may not have picked that file up yet when the Restart
/// looks for a finished turn. A Restart that missed it would drop a conversation with a finished turn in it, since the
/// relaunch discards the old run's reports. Specified, for both launch kinds and with no transcript: when the first
/// finished turn's report is on disk once the old agent is gone, the Restart resumes the conversation, stores it as a
/// plain ID and posts nothing.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_finished_turn_still_waiting_on_disk_is_resumed() {
    for launch in [Launch::Command, Launch::Agent] {
        let state = StateDir::new();
        let session = session_with_waiting_turn(&state, launch, ID).await;
        let (sup, id) = (&session.sup, &session.id);
        restart(&session, launch, How::Plain)
            .await
            .expect("the Restart");
        let spec = spec_of(&state, id, 1);
        assert!(!ran_start(&spec), "{launch:?}: {:?}", spec.argv);
        let row = sup.store.session(id).await.unwrap().unwrap();
        assert_eq!(row.captured_conversation.as_deref(), Some(ID), "{launch:?}");
        assert_eq!(
            notices(sup, id).await,
            [],
            "{launch:?}: nothing was dropped"
        );
    }
}

/// A Restart that names its conversation doesn't care which one the old agent was in last. Applying a waiting report of
/// another conversation would only make the relaunch refuse, with the old agent already stopped. Specified: with such a
/// report on disk once the old agent is gone, the Restart runs the conversation it names.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_waiting_report_does_not_stop_a_restart_that_names_its_conversation() {
    let state = StateDir::new();
    let session = session_with_waiting_turn(&state, Launch::Agent, "conv-other").await;
    restart(&session, Launch::Agent, How::Named)
        .await
        .expect("the Restart");
    let spec = spec_of(&state, &session.id, 1);
    assert!(
        spec.argv.iter().any(|word| word == "named-target"),
        "{:?}",
        spec.argv
    );
}

/// A finished turn says nothing about another conversation, which Claude may never have saved: resuming that one would
/// fail and leave the session without a running agent. Specified, with no file for either conversation: after a
/// finished turn in one, a Restart before the next one's first prompt starts fresh and names the next one; and a
/// session that left a conversation with a finished turn and came back starts fresh and names that conversation,
/// because the capture holds one conversation and remembers nothing of the ones before it (R-KFY26's accepted gap).
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn leaving_a_conversation_forgets_its_finished_turn() {
    for events in [
        [("Stop", "conv-other"), ("SessionStart", ID)].as_slice(),
        [
            ("Stop", ID),
            ("SessionStart", "conv-other"),
            ("SessionStart", ID),
        ]
        .as_slice(),
    ] {
        let state = StateDir::new();
        let session = claude_session(&state, Transcript::Missing, Launch::Agent, None).await;
        let (sup, id) = (&session.sup, &session.id);
        report_turns(&session, events).await;
        restart(&session, Launch::Agent, How::Plain)
            .await
            .expect("the Restart");
        let spec = spec_of(&state, id, 1);
        assert!(ran_start(&spec), "{events:?}: {:?}", spec.argv);
        assert_dropped_notice(sup, id, 1, &claude_launch(Launch::Agent)).await;
    }
}

/// If the database rejects the undo, Restart with leaves its new settings
/// in force even though the new program never ran (R-C0AHZ). The old terminal
/// stays attached to the session. A plain retry must use the edited command.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_restart_with_whose_undo_fails_keeps_the_edit_for_retry() {
    let state = StateDir::new();
    let database = state.path().join("supervisor.db");
    let mut seams = host_seams();
    let collision = obstruct_next_spec(&mut seams);
    let inject = std::sync::atomic::AtomicBool::new(true);
    seams.faults.host_restart_fault = Some(Arc::new(move |stage| {
        // The replacement launch is already stored. Only the undo writes it again.
        if stage == HostRestartStage::GenerationClaimed
            && inject.swap(false, std::sync::atomic::Ordering::SeqCst)
        {
            rusqlite::Connection::open(&database)?.execute_batch(
                "CREATE TRIGGER refuse_undo BEFORE UPDATE OF session_launch ON sessions
                 BEGIN SELECT RAISE(ABORT, 'refuse undo'); END;",
            )?;
        }
        Ok(())
    }));
    let session =
        claude_session_with(&state, Transcript::Saved, Launch::Command, None, seams).await;
    let (sup, id) = (&session.sup, &session.id);
    let old = sup.agent_host_for_test(id).await.unwrap();
    let replacement = declared_command(
        "echo ran-start {farhelm_args}",
        LaunchHarness::Claude,
        Some("echo edited-resume {conversation} {farhelm_args}"),
    );
    let before = sup.store.session(id).await.unwrap().unwrap();
    assert_ne!(before.launch, replacement);
    let obstruction = crate::launch::spec_path_for_launch(state.path(), id, before.generation + 1);
    *collision.lock().unwrap() = Some(obstruction.clone());
    let error = restart(
        &session,
        Launch::Command,
        How::With(Box::new(replacement.clone())),
    )
    .await
    .expect_err("the occupied spec prevents a start");
    assert!(
        format!("{error:#}").contains("publishing this restart's launch spec"),
        "{error:#}"
    );
    let row = sup.store.session(id).await.unwrap().unwrap();
    assert_eq!(row.generation, before.generation + 1);
    assert_eq!(row.outcome, LastOutcome::Launching);
    assert_eq!(row.launch, replacement);
    assert_eq!(listed_session(sup, id).await.launch, replacement);
    assert_eq!(
        sup.agent_host_for_test(id).await.unwrap().socket(),
        old.socket()
    );

    std::fs::remove_file(obstruction).unwrap();
    rusqlite::Connection::open(state.path().join("supervisor.db"))
        .unwrap()
        .execute_batch("DROP TRIGGER refuse_undo")
        .unwrap();
    let retry = restart(&session, Launch::Command, How::Plain)
        .await
        .expect("retry");
    assert_eq!(retry.launch, replacement);
    assert!(
        spec_of(&state, id, row.generation + 1)
            .argv
            .join(" ")
            .contains("edited-resume")
    );
}

/// Restart with can fail to describe a launch that already succeeded. Undoing it
/// would send the viewer back to the old terminal while the new agent runs.
/// Hide the checkout registry only after publication. The error must warn against
/// retrying, and the next listing and the database must agree on the replacement.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_restart_with_keeps_the_published_terminal_when_the_reply_fails() {
    let state = StateDir::new();
    let database = state.path().join("supervisor.db");
    let mut seams = host_seams();
    seams.faults.host_restart_fault = Some(Arc::new(move |stage| {
        if stage == HostRestartStage::BeforeOldHostEnded {
            rusqlite::Connection::open(&database)?
                .execute_batch("ALTER TABLE working_copies RENAME TO hidden_working_copies")?;
        }
        Ok(())
    }));
    let session =
        claude_session_with(&state, Transcript::Saved, Launch::Command, None, seams).await;
    let (sup, id) = (&session.sup, &session.id);
    let old = sup.agent_host_for_test(id).await.unwrap();
    let replacement = declared_command(
        "echo ran-start {farhelm_args}",
        LaunchHarness::Claude,
        Some("echo edited-resume {conversation} {farhelm_args}"),
    );
    assert_ne!(listed_session(sup, id).await.launch, replacement);
    let error = restart(
        &session,
        Launch::Command,
        How::With(Box::new(replacement.clone())),
    )
    .await
    .expect_err("the reply cannot describe the checkout");
    let message = format!("{error:#}");
    assert!(
        message.contains("SUCCEEDED") && message.contains("restarting again would kill"),
        "{message}"
    );
    rusqlite::Connection::open(state.path().join("supervisor.db"))
        .unwrap()
        .execute_batch("ALTER TABLE hidden_working_copies RENAME TO working_copies")
        .unwrap();

    let new = sup.agent_host_for_test(id).await.unwrap();
    assert_ne!(new.socket(), old.socket());
    let row = sup.store.session(id).await.unwrap().unwrap();
    assert_eq!(row.outcome, LastOutcome::Running);
    assert_eq!(row.launch, replacement);
    assert!(
        spec_of(&state, id, row.generation)
            .argv
            .join(" ")
            .contains("edited-resume")
    );
    let listed = listed_session(sup, id).await;
    assert_eq!(listed.launch, replacement);
    assert!(!listed.terminal_missing);
}

/// Where a fresh start's relaunch goes wrong in [`a_fresh_start_that_goes_wrong_still_names_the_conversation`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Wrong {
    /// The supervisor loses track of the new launch: it cannot tell whether the agent started.
    Ambiguous,
    /// The new run is up and published, and a later step fails.
    Published,
    /// Nothing started, and restoring the old capture fails.
    AbortFails,
    /// Nothing started, and restoring the old capture finds no row to restore it to.
    AbortRestoresNothing,
}

/// A failed Restart can give up the old conversation just as a successful one does, and its error says nothing about
/// it. Specified: with the transcript missing, a Restart that fails after its new launch may have started, after that
/// launch was published, or before anything started but with the old capture not restored, posts the one notification
/// that names the conversation. (A failure that does restore it posts nothing:
/// [`a_fresh_start_that_fails_before_spawning_keeps_the_old_capture`].)
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_fresh_start_that_goes_wrong_still_names_the_conversation() {
    for wrong in [
        Wrong::Ambiguous,
        Wrong::Published,
        Wrong::AbortFails,
        Wrong::AbortRestoresNothing,
    ] {
        let state = StateDir::new();
        let database = state.path().join("supervisor.db");
        let mut seams = host_seams();
        seams.faults.host_restart_fault = Some(Arc::new(move |stage| match (wrong, stage) {
            (Wrong::Ambiguous, HostRestartStage::ReplacementStarted)
            | (Wrong::Published, HostRestartStage::BeforeOldHostEnded) => {
                Err(anyhow::anyhow!("the injected failure"))
            }
            // The generation transaction has cleared the capture by now, so only the abort's restore still sets one.
            (
                Wrong::AbortFails | Wrong::AbortRestoresNothing,
                HostRestartStage::GenerationClaimed,
            ) => {
                let refusal = if wrong == Wrong::AbortFails {
                    "RAISE(ABORT, 'refused by the test')"
                } else {
                    "RAISE(IGNORE)"
                };
                rusqlite::Connection::open(&database)
                    .and_then(|conn| {
                        conn.execute_batch(&format!(
                            "CREATE TRIGGER refuse_restore BEFORE UPDATE ON sessions \
                             WHEN NEW.captured_conversation IS NOT NULL \
                             BEGIN SELECT {refusal}; END;"
                        ))
                    })
                    .expect("refuse the abort's restore");
                Ok(())
            }
            _ => Ok(()),
        }));
        let collision = obstruct_next_spec(&mut seams);
        let session =
            claude_session_with(&state, Transcript::Missing, Launch::Agent, None, seams).await;
        let (sup, id) = (&session.sup, &session.id);
        let nothing_starts = matches!(wrong, Wrong::AbortFails | Wrong::AbortRestoresNothing);
        if nothing_starts {
            let obstruction = crate::launch::spec_path_for_launch(state.path(), id, 1);
            *collision.lock().unwrap() = Some(obstruction);
        }
        let error = restart(&session, Launch::Agent, How::Plain)
            .await
            .expect_err("the Restart fails as arranged");
        assert!(
            format!("{error:#}").contains(if nothing_starts {
                "publishing this restart's launch spec"
            } else {
                "the injected failure"
            }),
            "{wrong:?}: {error:#}"
        );
        assert_eq!(
            sup.store
                .session(id)
                .await
                .unwrap()
                .unwrap()
                .captured_conversation,
            None,
            "{wrong:?}: the premise: the old conversation stays given up"
        );
        assert_dropped_notice(sup, id, 1, &claude_launch(Launch::Agent)).await;
    }
}

/// The user may close the app while a Restart runs, and the supervisor may be stopped then too, which ends the relaunch
/// where it stands. The notification must survive both, since the capture is already cleared. Specified: with the
/// Restart held after it cleared the capture and before it launched anything, the notification is already stored. Its
/// request is then dropped, as a disconnect drops it; released, the relaunch finishes on its own and publishes the
/// notification.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_client_that_disconnects_still_gets_the_dropped_conversations_notice() {
    let (reached, release) = (
        Arc::new(tokio::sync::Notify::new()),
        Arc::new(tokio::sync::Notify::new()),
    );
    let mut seams = host_seams();
    seams.faults.restart_window_gate = Some(Arc::new({
        let (reached, release) = (reached.clone(), release.clone());
        move || {
            let (reached, release) = (reached.clone(), release.clone());
            Box::pin(async move {
                reached.notify_one();
                release.notified().await;
            })
        }
    }));
    let state = StateDir::new();
    let session =
        claude_session_with(&state, Transcript::Missing, Launch::Agent, None, seams).await;
    let (sup, id) = (&session.sup, &session.id);
    {
        let request = restart(&session, Launch::Agent, How::Plain);
        tokio::pin!(request);
        tokio::time::timeout(std::time::Duration::from_secs(30), async {
            tokio::select! {
                () = reached.notified() => {}
                done = &mut request => panic!("the Restart ended before its window: {done:?}"),
            }
        })
        .await
        .expect("the Restart reaches its window");
    }
    assert!(
        !sup.sessions.lock().await.contains_key(id),
        "the premise: the request is gone and the relaunch is still held"
    );
    let row = sup.store.session(id).await.unwrap().unwrap();
    assert_eq!(
        row.captured_conversation, None,
        "the premise: the session no longer has the conversation"
    );
    assert!(
        sup.store
            .has_session_notification(id, 1, "conversation_dropped")
            .await
            .unwrap(),
        "a supervisor stopped here has already saved which conversation was dropped"
    );
    release.notify_one();
    // The relaunch holds the session's lifecycle claim until it is done, notification included.
    let claimed = tokio::time::timeout(
        std::time::Duration::from_secs(30),
        sup.lifecycle_locks.claim(id),
    )
    .await
    .expect("the relaunch finishes without its client");
    drop(claimed);
    assert_dropped_notice(sup, id, 1, &claude_launch(Launch::Agent)).await;
}

/// Clearing the capture is part of the relaunch, so a fresh start that fails before anything spawned must leave the
/// session as it was rather than strand it without the Restart it had. Specified: with the transcript missing and the
/// next launch spec's path occupied, a plain Restart fails at publication, and the stored capture, its source and
/// ownership version, the in-memory mirror and the listed Resume offer all come back as they were, and nothing tells the
/// user that the conversation was dropped. The error still has to say the old agent was stopped.
/// Once the obstruction is gone, the same Restart runs the start command and
/// clears the capture, so the clear is undone only by the abort.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_fresh_start_that_fails_before_spawning_keeps_the_old_capture() {
    let state = StateDir::new();
    let mut seams = host_seams();
    let collision = obstruct_next_spec(&mut seams);
    let session =
        claude_session_with(&state, Transcript::Missing, Launch::Command, None, seams).await;
    let (sup, id) = (&session.sup, &session.id);
    let before = sup.store.session(id).await.unwrap().unwrap();
    assert!(
        before.captured_conversation.is_some(),
        "the fixture premise: the session has a capture to keep"
    );
    // A launch-spec collision fails the relaunch after the generation transaction cleared the capture and before the
    // new terminal can start: the definitive pre-spawn failure whose abort restores what the transaction cleared.
    let obstruction = crate::launch::spec_path_for_launch(state.path(), id, before.generation + 1);
    *collision.lock().unwrap() = Some(obstruction.clone());
    let error = restart(&session, Launch::Command, How::Plain)
        .await
        .expect_err("the launch-spec collision aborts the Restart");
    assert!(
        format!("{error:#}").contains("publishing this restart's launch spec"),
        "the failure comes from the definitive pre-spawn step: {error:#}"
    );
    let message = format!("{error:#}");
    assert!(message.contains("The old agent was stopped"), "{message}");
    assert!(message.contains("kept the terminal"), "{message}");
    assert!(message.contains("Try Restart again"), "{message}");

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
    assert_eq!(
        notices(sup, id).await,
        [],
        "the conversation came back, so there is nothing to tell"
    );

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
        agent_instance: entry.agent_instance.clone(),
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
            expected_agent_instance: None,
            bulk: false,
            setup_persistent_hooks: Default::default(),
            extra_instructions: extra_instructions.map(str::to_string),
            req_id,
            named_start: None,
            goal_consent: None,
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
