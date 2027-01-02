//! Agent-reported conversation identity through SessionStart and Stop hooks,
//! end to end against a real supervisor.
//!
//! The agent reports its own identity, including a conversation created by
//! `/clear` or `/new` inside an existing process. These tests exercise that
//! report through the real launch environment, the report file the hook
//! drops, the supervisor's reconciliation pass, and the store.
//!
//! ## What is real here, and the one thing that is not
//!
//! Everything downstream of the vendor is genuine: the `farhelm internal
//! hook` binary runs as a real child of the supervised process, finds the
//! supervisor's state directory from the environment the launch injected,
//! records its own process ancestry, and drops a real report file, which
//! the supervisor attributes and applies on a real reconciliation pass.
//! Only the TRIGGER is faked — `Script::HookReport` fires the hook when a
//! test types `report <id>` or `stop-report <id>` instead of when a vendor
//! starts a conversation or finishes a turn. The `#[ignore]`d tests in
//! `real_agent_capture` are what keep
//! that last step honest across vendor versions.
//!
//! ## When a report is applied
//!
//! The hook only drops its report; the supervisor applies it on watch events,
//! with the two-second reconciliation ticker as its backstop. Most tests do
//! not depend on asynchronous pickup: [`report`] runs a pass explicitly once the hook
//! has exited, so "the report was accepted or refused" holds when it
//! returns. [`hook_harness`] still starts the real accept loop, so these
//! sessions run under a supervisor that is serving the way production's
//! does, ticker included.

use crate::boot_id_durable_outcome::listed;
use crate::harness::*;
use farhelm_supervisor::hook_report::{ReportAdmission, parse_log_line};

// ---------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------

/// A capture harness whose supervisor is genuinely serving: listening on
/// its unix socket and running its ticker, as production's does.
///
/// The accept loop is started before any session exists, and this returns
/// only once startup reconciliation has finished. See [`ServeTask::spawn`]
/// for the orderings this fixture must preserve.
///
/// Returns the [`ServeTask`] the caller must keep alive for as long as it
/// expects hooks to work.
pub(crate) async fn hook_harness() -> (Harness, CaptureFixtures, ServeTask) {
    let (h, fixtures) = fixture_harness_with_seams(|_| {}).await;
    let task = ServeTask::spawn(&h.sup, h.state.path()).await;
    (h, fixtures, task)
}

/// Start a long-ticker supervisor and wait for the watch's initial empty scan.
/// A report written after this boundary cannot be picked up by startup catchup;
/// only a later filesystem event may drive its drain before the first tick.
async fn watched_hook_harness() -> (Harness, CaptureFixtures, ServeTask) {
    let scanned = Arc::new(tokio::sync::Notify::new());
    let (h, fixtures) = fixture_harness_with_seams(|seams| {
        seams.ticker_interval = Duration::from_secs(600);
        seams.faults.report_drain_listed = Some(Arc::new({
            let scanned = Arc::clone(&scanned);
            move || {
                scanned.notify_one();
                Box::pin(async {})
            }
        }));
    })
    .await;
    let serving = ServeTask::spawn(&h.sup, h.state.path()).await;
    tokio::time::timeout(Duration::from_secs(5), scanned.notified())
        .await
        .expect("initial empty watch scan");
    (h, fixtures, serving)
}

/// Wait for an accepted identity without a reconciliation call. Listings and
/// snapshots only read state, so this observes what the watcher actually applied.
/// Timeout diagnostics retain the live supervisor and its session's hook log.
async fn wait_for_watched_identity(h: &Harness, id: &str, conversation: &str) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    loop {
        let snapshot = snapshot_of(h, id).await;
        if snapshot.captured_conversation.as_deref() == Some(conversation) {
            return;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "watch never accepted {conversation}; status={:?}; {}",
            snapshot.restart_offer,
            hook_log(h, id)
        );
        // sleep-ok: polling accepted identity without driving reconciliation.
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

/// The first report creates a new session directory after watcher startup.
/// A ten-minute ticker cannot explain acceptance within this five-second budget;
/// the real hook, ancestry admission and durable identity must all succeed.
#[farhelm_testtrace::test]
async fn watch_applies_first_report_before_a_long_ticker_interval() {
    let started = tokio::time::Instant::now();
    let (h, fixtures, serving) = watched_hook_harness().await;
    let work = farhelm_teststate::tempdir().unwrap();
    let session = hook_session(&h, &fixtures, work.path()).await;
    let (chan, mut rx, mut seen) = attach_ready(&h, &session).await;
    let report_dir =
        farhelm_supervisor::hook_report::session_dir(h.state.path(), &session.id).unwrap();
    assert!(
        !report_dir.exists(),
        "first report must create a fresh watched directory"
    );
    assert!(
        snapshot_of(&h, &session.id)
            .await
            .captured_conversation
            .is_none()
    );
    write_report_client(&h.client, chan, &mut rx, &mut seen, "conv-watched-first").await;
    wait_for_watched_identity(&h, &session.id, "conv-watched-first").await;
    assert!(
        started.elapsed() < Duration::from_secs(30),
        "no ten-minute tick may explain pickup"
    );
    wait_for_hook_log_words(h.state.path(), &session.id, "acked", 1).await;
    assert!(
        !report_dir.join("latest.json").exists(),
        "accepted report is settled"
    );
    drop(rx);
    serving.stop().await;
}

/// Several first reports in newly created directories may arrive as one backend
/// burst. Every session must gain its own identity without an explicit drain or
/// a tick; the assertion is correctness, not how many drains the backend chose.
#[farhelm_testtrace::test]
async fn watch_applies_a_burst_of_reports_from_several_sessions() {
    let started = tokio::time::Instant::now();
    let (h, fixtures, serving) = watched_hook_harness().await;
    let work = farhelm_teststate::tempdir().unwrap();
    let mut peers = Vec::new();
    for n in 0..3 {
        let session = hook_session(&h, &fixtures, work.path()).await;
        let (chan, rx, seen) = attach_ready(&h, &session).await;
        assert!(
            snapshot_of(&h, &session.id)
                .await
                .captured_conversation
                .is_none()
        );
        peers.push((session, chan, rx, seen, format!("conv-watched-burst-{n}")));
    }
    for (_, chan, _, _, conversation) in &peers {
        h.client
            .send_keys(*chan, format!("report {conversation}\r").into_bytes())
            .await;
    }
    for (session, _, rx, seen, conversation) in &mut peers {
        wait_for_after_from(
            rx,
            seen,
            0,
            &format!("HOOK-REPORTED:{conversation}"),
            "HOOK-STDOUT-EMPTY",
            30,
        )
        .await;
        wait_for_watched_identity(&h, &session.id, conversation).await;
        wait_for_hook_log_words(h.state.path(), &session.id, "acked", 1).await;
    }
    assert!(
        started.elapsed() < Duration::from_secs(600),
        "no tick may explain burst pickup"
    );
    drop(peers);
    serving.stop().await;
}

/// The supervisor's accept loop, stopped on drop and never silent about a
/// failure.
///
/// Drop-based because an assertion failure never reaches an explicit
/// teardown, and a leaked accept loop keeps an `Arc<Supervisor>` alive —
/// which matters beyond tidiness for the restart tests, where the whole
/// point is that the predecessor is genuinely gone before the successor is
/// constructed. Those tests call [`ServeTask::stop`] instead, because
/// `abort()` alone only REQUESTS cancellation: the task may still hold its
/// `Arc` when `drop` returns, and the drain loop would then spin forever.
///
/// The handle is held directly rather than in an `Option`: [`Self::stop`]
/// awaits it through `&mut` instead of moving it out, so there is no
/// "already taken" state for a reader to reason about.
pub(crate) struct ServeTask(tokio::task::JoinHandle<anyhow::Result<()>>);

impl ServeTask {
    /// Spawn `sup`'s accept loop and return once it is genuinely
    /// accepting protocol clients after startup reconciliation on `state`'s socket.
    ///
    /// Three orderings are load-bearing:
    ///
    /// 1. The caller must not have created any session yet. `serve()`
    ///    reloads the session map wholesale and replaces it, which is only
    ///    safe while no connection holds an attachment against an entry.
    /// 2. Readiness is raced against the TASK, not merely polled. A
    ///    `serve()` that fails to bind returns immediately, and a plain
    ///    poll would then spend its whole 20 s budget before reporting a
    ///    socket that was never going to appear — with the actual error
    ///    discarded. Racing turns that into the bind error itself.
    /// 3. A socket connection alone proves only bind, which precedes startup
    ///    cleanup. A real handshake proves the accept loop has started; without
    ///    it, the caller's duplex client can create a launch file mid-sweep.
    pub(crate) async fn spawn(sup: &Arc<Supervisor>, state: &std::path::Path) -> ServeTask {
        let serving = Arc::clone(sup);
        let mut task = tokio::spawn(async move { serving.serve().await });
        tokio::select! {
            finished = &mut task => panic!(
                "the supervisor's accept loop ended before it was ready to accept: {finished:?}"
            ),
            () = async {
                wait_for_supervisor_ready(state).await;
                tokio::time::timeout(Duration::from_secs(20), async {
                    let stream = farhelm_supervisor::service::connect(state)
                        .await
                        .expect("connect for startup handshake");
                    let (read, write) = tokio::io::split(stream);
                    let client = SupervisorClient::start(read, write)
                        .await
                        .expect("startup handshake");
                    drop(client);
                })
                .await
                .expect("startup reconciliation must finish before fixture returns");
            } => {}
        }
        ServeTask(task)
    }

    /// Stop accepting and wait until the task has actually released its
    /// supervisor reference, failing the test if it ended in any way other
    /// than the cancellation this asked for.
    pub(crate) async fn stop(self) {
        self.stop_checked()
            .await
            .expect("the supervisor's accept loop failed");
    }

    /// Report an accept-loop failure to a caller that must still clean up its other resources.
    pub(crate) async fn stop_checked(mut self) -> anyhow::Result<()> {
        self.0.abort();
        // Awaited through `&mut` so `self` is still whole for `Drop`,
        // whose second `abort()` on a finished task is a no-op.
        let outcome = (&mut self.0).await;
        match outcome {
            // The expected end: the abort above landed.
            Err(joined) if joined.is_cancelled() => Ok(()),
            Err(joined) => {
                Err(anyhow::Error::new(joined).context("the supervisor's accept loop panicked"))
            }
            // `serve()` returning at all means it stopped accepting on its
            // own — a bind or accept failure the tests would otherwise see
            // only as hooks mysteriously failing to connect.
            Ok(result) => result,
        }
    }
}

impl Drop for ServeTask {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// An invocation string running `script` through the kind-named symlink, so
/// the process looks like a real `claude` (or `codex`) on the user's PATH.
fn fixture_invocation(fixtures: &CaptureFixtures, kind: &str, script: &str) -> String {
    format!(
        "{} fake-agent --script {script} --record-home {}",
        shell_words::quote(&fixtures.bin().join(kind).to_string_lossy()),
        shell_words::quote(&fixtures.home().to_string_lossy())
    )
}

/// A command launch running `script` through the `kind` symlink and
/// declaring that agent type, with `{farhelm_args}` last and the resume
/// command the agent type's own resume selector would give (Claude's
/// `--resume`, Codex's and Muse's `resume` subcommand): the declared-type launch a
/// user would write for this program.
fn hook_launch(
    fixtures: &CaptureFixtures,
    kind: farhelm_proto::LaunchHarness,
    script: &str,
) -> farhelm_proto::SessionLaunch {
    let (name, selector) = match kind {
        farhelm_proto::LaunchHarness::Codex => ("codex", "resume"),
        farhelm_proto::LaunchHarness::Claude => ("claude", "--resume"),
        farhelm_proto::LaunchHarness::Muse => ("muse", "resume"),
        other => panic!("the hook fixtures stand in for Claude, Codex and Muse, not {other:?}"),
    };
    let invocation = fixture_invocation(fixtures, name, script);
    declared_command(
        &format!("{invocation} {{farhelm_args}}"),
        kind,
        Some(&format!(
            "{invocation} {selector} {{conversation}} {{farhelm_args}}"
        )),
    )
}

/// Create a Claude command launch running the hook-reporting fixture.
pub(crate) async fn hook_session(
    h: &Harness,
    fixtures: &CaptureFixtures,
    cwd: &std::path::Path,
) -> SessionInfo {
    h.client
        .create_session_with_extras(
            &cwd.to_string_lossy(),
            hook_launch(
                fixtures,
                farhelm_proto::LaunchHarness::Claude,
                "hook-report",
            ),
            None,
            WIDE_COLS,
            ROWS,
            farhelm_helm::CreateExtras::default(),
        )
        .await
        .expect("create a hook-reporting session")
}

/// Attach to a session and wait until its fixture is listening.
///
/// The returned transcript includes initial replay and the fixture's readiness
/// witness. Its stream has already consumed those setup reads and the replay
/// marker, so callers retain startup evidence without waiting for that marker
/// again.
pub(crate) async fn attach_ready(h: &Harness, session: &SessionInfo) -> (u32, TermStream, Vec<u8>) {
    let (chan, mut seen, mut rx) = h
        .client
        .attach_live(&session.id, WIDE_COLS, ROWS)
        .await
        .expect("attach");
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;
    (chan, rx, seen)
}

/// Type one `report <conversation>` at the fixture, wait until the hook
/// child it spawned has exited, then run the supervisor's reconciliation
/// pass so the report it dropped has been judged.
///
/// Asserts the silence contract on every single report rather than only in
/// the test that is nominally about it: a hook that starts printing is a
/// user-visible defect in EVERY test's scenario, and the marginal cost of
/// checking here is one substring scan.
///
/// Every wait is anchored at the transcript length observed BEFORE the
/// input went out, and that is what makes a second report observable at
/// all. Two reports can legitimately name the same conversation (the
/// repeated-report test below, and a real vendor firing `SessionStart`
/// twice for an unchanged id), so a scan over the whole transcript would be
/// satisfied by the FIRST run's marker pair and return before the second
/// hook process had started — leaving the caller to assert against a
/// supervisor that had not yet been told anything.
///
/// The hook only drops its report; the supervisor applies it on its next
/// reconciliation pass, which the ticker would run within two seconds. The
/// explicit pass here makes "the report has been accepted or refused" true
/// when this returns, without a timed wait. Whether it was accepted is the
/// caller's assertion on the stored identity — which is why every failure
/// message below quotes the hook's own log.
pub(crate) async fn report(
    h: &Harness,
    chan: u32,
    rx: &mut TermStream,
    seen: &mut Vec<u8>,
    conversation: &str,
) {
    report_client(&h.sup, &h.client, chan, rx, seen, conversation).await;
}

/// Send an explicit identity report through an already connected client and
/// let `sup` apply it.
///
/// This variant keeps report-driven restart tests that construct supervisors
/// by hand on the same acceptance and silence checks as the shared harness.
pub(crate) async fn report_client(
    sup: &Supervisor,
    client: &SupervisorClient,
    chan: u32,
    rx: &mut TermStream,
    seen: &mut Vec<u8>,
    conversation: &str,
) {
    write_report_client(client, chan, rx, seen, conversation).await;
    sup.reconcile_for_test().await;
}

/// Run the real hook to completion without causing a supervisor drain.
/// Watch pickup tests use this boundary so a timer or explicit reconciliation
/// cannot explain their result. The transcript still proves silence and success.
async fn write_report_client(
    client: &SupervisorClient,
    chan: u32,
    rx: &mut TermStream,
    seen: &mut Vec<u8>,
    conversation: &str,
) {
    write_hook_report_client(client, chan, rx, seen, "report", conversation).await;
}

/// Run this launch's injected Stop callback and judge its report before return.
/// The fixture reads the command from its own settings and omits SessionStart's
/// `source`, so this crosses injection and parsing as well as pin admission.
async fn stop_report(
    h: &Harness,
    chan: u32,
    rx: &mut TermStream,
    seen: &mut Vec<u8>,
    conversation: &str,
) {
    write_hook_report_client(&h.client, chan, rx, seen, "stop-report", conversation).await;
    h.sup.reconcile_for_test().await;
}

/// Run one shelled-out child's SessionStart and judge it before returning.
/// The shell witness distinguishes this child from the foreground's own hook
/// trampoline, and silence does not imply admission: callers assert the stored
/// identity or refusal after this boundary.
async fn nested_report(
    h: &Harness,
    chan: u32,
    rx: &mut TermStream,
    seen: &mut Vec<u8>,
    conversation: &str,
) {
    let from = seen.len();
    h.client
        .send_keys(chan, format!("nested-report {conversation}\r").into_bytes())
        .await;
    wait_for_after_from(
        rx,
        seen,
        from,
        "NESTED-PARENT:",
        &format!("NESTED-REPORT-DONE:{conversation}"),
        30,
    )
    .await;
    let text = String::from_utf8_lossy(&seen[from..]);
    // `ps -o comm=` prints the bare name on Linux and argv[0] with its
    // path on macOS (`/bin/sh`), so only the basename is compared.
    let parent = marker_value(&seen[from..], "NESTED-PARENT:");
    assert_eq!(
        parent.rsplit('/').next(),
        Some("sh"),
        "a live shell must run the child (parent {parent:?}); transcript:\n{text}"
    );
    assert!(
        text.contains(&format!("HOOK-REPORTED:{conversation}"))
            && text.contains("HOOK-STDOUT-EMPTY")
            && !text.contains("HOOK-STDOUT-DIRTY")
            && !text.contains("HOOK-EXIT:"),
        "the nested hook must finish silently; transcript:\n{text}"
    );
    h.sup.reconcile_for_test().await;
}

/// Observe one callback's own completion and silence markers before any drain.
/// A transcript offset distinguishes a repeated callback from the same markers
/// left by an earlier turn; both callback types have the same output contract.
///
/// On a grid stream an offset alone does not: a scroll can send every screen
/// row again, an earlier turn's markers included (`harness::grid_text`), so
/// a repeated callback's markers can be found before it ran. A test that
/// repeats a callback for one id therefore also waits on the hook log, which
/// gains one line per run.
pub(crate) async fn write_hook_report_client(
    client: &SupervisorClient,
    chan: u32,
    rx: &mut TermStream,
    seen: &mut Vec<u8>,
    command: &str,
    conversation: &str,
) {
    let from = seen.len();
    client
        .send_keys(chan, format!("{command} {conversation}\r").into_bytes())
        .await;
    wait_for_after_from(
        rx,
        seen,
        from,
        &format!("HOOK-REPORTED:{conversation}"),
        "HOOK-STDOUT-EMPTY",
        30,
    )
    .await;
    let text = String::from_utf8_lossy(&seen[from..]);
    assert!(
        !text.contains("HOOK-STDOUT-DIRTY"),
        "the hook wrote to a descriptor the vendor surfaces; transcript:\n{text}"
    );
    assert!(
        !text.contains("HOOK-EXIT:"),
        "the hook exited non-zero, which Claude shows the user as a hook error; \
         transcript:\n{text}"
    );
}

/// [`wait_for_after`], restricted to the transcript received from `from`
/// onwards.
///
/// The harness's own version scans everything accumulated so far, which is
/// right for a marker that can only appear once and wrong for the hook
/// markers: they repeat, by design, once per `report` line typed. `from` is
/// the caller's record of how much transcript existed before it sent the
/// input that should produce the next pair, so anchoring there is what
/// distinguishes "this run said so" from "a previous run did".
///
/// A `Detached` event ends the stream but is not itself a failure, for the
/// same reason [`wait_for`] tolerates it: the last output and the
/// terminal-ended detach race, so the needles are re-checked after the stream
/// ends and only then reported missing.
pub(crate) async fn wait_for_after_from(
    rx: &mut TermStream,
    seen: &mut Vec<u8>,
    from: usize,
    first: &str,
    then: &str,
    secs: u64,
) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(secs);
    let mut ended: Option<String> = None;
    loop {
        // Lossy, and sliced at a byte offset that may land mid-character:
        // this is a raw terminal stream, so it is not guaranteed to be
        // valid UTF-8 anywhere, and the markers under test are ASCII.
        let text = String::from_utf8_lossy(&seen[from.min(seen.len())..]).into_owned();
        if let Some(idx) = text.find(first)
            && text[idx + first.len()..].contains(then)
        {
            return;
        }
        if let Some(reason) = ended {
            panic!(
                "stream ended ({reason}) without {then:?} after {first:?}; transcript since the \
                 triggering input:\n{text}"
            );
        }
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        match tokio::time::timeout(remaining, rx.recv()).await {
            Ok(Some(TermEvent::Data(bytes))) => append_transcript(rx.is_grid(), seen, &bytes),
            // Presentation-only metadata, carrying no bytes for a text
            // scan to consider (see `wait_for`'s twin arm).
            Ok(Some(TermEvent::ReplayComplete)) => {}
            Ok(Some(TermEvent::Detached(detach))) => {
                while let Ok(TermEvent::Data(bytes)) = rx.try_recv() {
                    append_transcript(rx.is_grid(), seen, &bytes);
                }
                ended = Some(detach.reason);
            }
            Ok(None) => ended = Some("closed".to_string()),
            Err(_) => panic!(
                "timed out waiting for {then:?} after {first:?}; transcript since the \
                 triggering input:\n{text}"
            ),
        }
    }
}

/// This session's hook-log file contents, or a note saying it is absent.
///
/// Quoted into the failure message of every assertion about a report that
/// should have landed. The hook is silent by contract, so when a report
/// does not arrive this file is the ONLY evidence of why — whether it never
/// ran, could not connect, or was refused and by whom.
pub(crate) fn hook_log(h: &Harness, session_id: &str) -> String {
    hook_log_at(h.state.path(), session_id)
}

/// Read a hook log when a test owns a hand-built supervisor state directory.
pub(crate) fn hook_log_at(state: &std::path::Path, session_id: &str) -> String {
    let path = state.join("hook-log").join(format!("{session_id}.log"));
    match std::fs::read_to_string(&path) {
        Ok(text) => format!("hook log ({}):\n{text}", path.display()),
        Err(e) => format!("no hook log at {}: {e}", path.display()),
    }
}

/// One line per hook run, in the order the runs happened.
///
/// The log's whole contract is one line per run (`crate::hook`'s module
/// docs), which is what makes counting lines a way to count RUNS — the
/// only evidence a test has that a second `report` really started a second
/// hook process rather than being answered by the first one's markers.
fn hook_log_lines(h: &Harness, session_id: &str) -> Vec<String> {
    let path = h
        .state
        .path()
        .join("hook-log")
        .join(format!("{session_id}.log"));
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("the hook must leave a trace at {}: {e}", path.display()));
    text.lines().map(str::to_string).collect()
}

/// Check the outcome of one hook run after proving the diagnostic has exactly one line for it.
///
/// Used by the silence tests, which have no `Harness` — only the state
/// directory they pointed the hook's environment at. Asserting the line COUNT
/// here rather than in each caller is deliberate: every one of those tests
/// runs the binary exactly once, so a second line would mean the log had
/// stopped being one-line-per-run and every other assertion about it would
/// quietly start meaning something else.
fn assert_sole_hook_log_outcome(
    state: &std::path::Path,
    session_id: &str,
    word: &str,
    detail: Option<&str>,
    about: Option<(&str, &str)>,
) {
    let path = state.join("hook-log").join(format!("{session_id}.log"));
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("no hook log at {}: {e}", path.display()));
    assert_eq!(
        text.lines().count(),
        1,
        "exactly one line per run is what makes this file readable at all: {text}"
    );
    let line = text.lines().next().expect("just counted one line");
    let entry = parse_log_line(line).expect("the hook emitted a structured outcome");
    assert_eq!(entry.word, word, "{line}");
    if let Some(detail) = detail {
        assert_eq!(entry.detail, detail, "{line}");
    } else {
        assert!(
            !entry.detail.is_empty(),
            "the hook must report its error: {line}"
        );
    }
    assert_eq!(entry.about, about, "{line}");
}

/// The value of every `--settings` flag in an argv marker line, in order.
///
/// Decode the fixture's shell-word serialization before looking for flags:
/// JSON values can contain spaces and their quoting is not part of argv.
/// What this exists for is COUNTING and IDENTITY together: a
/// count alone cannot tell "the user's own flag survived" from "ours
/// replaced theirs", and those are opposite outcomes.
fn settings_values(argv: &str) -> Vec<String> {
    let words = shell_words::split(argv).expect("fake agent printed shell-safe argv");
    words
        .iter()
        .enumerate()
        .filter(|(_, word)| **word == "--settings")
        .map(|(i, _)| words.get(i + 1).expect("--settings has a value").clone())
        .collect()
}

/// The conversation a restart would resume, read from a snapshot's filled
/// resume command.
///
/// A declared Claude command's resume command ends `--resume
/// {conversation} {farhelm_args}`: the snapshot fills the conversation and
/// leaves `{farhelm_args}` for the spawn to expand, so the id sits in the
/// second-to-last slot. Asserting that the last slot is still the
/// placeholder is what proves the id landed in the conversation's own slot
/// rather than merely somewhere in the command.
fn resumed_conversation(argv: &Option<Vec<String>>) -> &str {
    let argv = argv
        .as_deref()
        .expect("a resumable session has a filled resume command");
    match argv {
        [.., conversation, last]
            if last == farhelm_proto::session_launch::FARHELM_ARGS_PLACEHOLDER =>
        {
            conversation
        }
        _ => panic!(
            "the resume command must end with the conversation and {{farhelm_args}}: {argv:?}"
        ),
    }
}

/// The injected `--settings` JSON, parsed out of an argv marker line.
///
/// The marker preserves real argv boundaries with shell-word quoting.
/// Decode those boundaries first, then parse the entire settings argument;
/// trailing malformed bytes must not be accepted as a valid hook document.
///
/// Asserting on the parsed value rather than on the flag's presence is what
/// makes an injection test mean something: a launch carrying `--settings`
/// with a value Claude cannot read as a hook block is indistinguishable
/// from no injection at all, and fails the same silent way.
fn injected_settings(argv: &str) -> serde_json::Value {
    let values = settings_values(argv);
    let value = values
        .first()
        .unwrap_or_else(|| panic!("no injected --settings in: {argv}"));
    serde_json::from_str(value)
        .unwrap_or_else(|e| panic!("the injected --settings value must be JSON ({e}): {argv}"))
}

/// Assert `settings` is a Claude settings document whose first
/// `SessionStart` hook runs farhelm's own hook command.
///
/// The command is checked for its `internal hook` subcommand rather than
/// by an exact string: the executable path is the test binary's, quoting is
/// the supervisor's business (`ClaudeIntegration::hook_argv` shell-quotes
/// it because Claude runs the command through a shell), and the tail may
/// carry `--announce` depending on the supervisor's instructions setting.
/// What matters here is that a launch which claims to be hooked really
/// would run the hook.
fn assert_declares_session_start_hook(settings: &serde_json::Value) {
    let hooks = &settings["hooks"]["SessionStart"];
    assert!(
        hooks.is_array() && !hooks.as_array().expect("just checked").is_empty(),
        "the injected settings must declare a SessionStart hook: {settings}"
    );
    let command = hooks[0]["hooks"][0]["command"]
        .as_str()
        .unwrap_or_else(|| panic!("the declared hook must carry a command string: {settings}"));
    assert!(
        command.contains("internal hook"),
        "the declared hook must run farhelm's own hook command: {command}"
    );
}

/// The vendor facts that differ between the two positional capture fixtures.
/// Scenario bodies share the same ancestry and durable-state assertions;
/// only callback configuration, payload dialect and resume vocabulary differ.
#[derive(Clone, Copy)]
struct PositionalFixture {
    harness: farhelm_proto::LaunchHarness,
    name: &'static str,
    display_name: &'static str,
    script: &'static str,
    resume_selector: &'static str,
    resume_marker: Option<&'static str>,
    scrubs_hook_environment: bool,
    read_hooks: fn(&str) -> serde_json::Value,
}

const CLAUDE_FIXTURE: PositionalFixture = PositionalFixture {
    harness: farhelm_proto::LaunchHarness::Claude,
    name: "claude",
    display_name: "Claude",
    script: "hook-report",
    resume_selector: "--resume",
    resume_marker: None,
    scrubs_hook_environment: false,
    read_hooks: |argv| injected_settings(argv)["hooks"].clone(),
};

const MUSE_FIXTURE: PositionalFixture = PositionalFixture {
    harness: farhelm_proto::LaunchHarness::Muse,
    name: "muse",
    display_name: "Muse",
    script: "muse-hook-report",
    resume_selector: "resume",
    resume_marker: Some("MUSE-RESUMED:"),
    scrubs_hook_environment: true,
    read_hooks: |argv| {
        let words = shell_words::split(argv).expect("Muse argv boundaries");
        let hooks = words
            .windows(2)
            .find_map(|pair| match pair[0].as_str() {
                "-c" => pair[1].strip_prefix("hooks="),
                _ => None,
            })
            .expect("actual -c hooks table");
        serde_json::from_str(hooks).expect("Muse hook table is JSON")
    },
};

/// Keep these identity scenarios on the existing silence oracle. The
/// announcement has separate hook/injection coverage; disabling it through
/// the constructor seam leaves both vendors' actual callbacks unchanged.
async fn positional_hook_harness() -> (Harness, CaptureFixtures, ServeTask) {
    let (h, fixtures) = fixture_harness_with_seams(|seams| {
        seams.agent_instructions = farhelm_supervisor::agent_kind::AgentInstructions::Off;
    })
    .await;
    let serving = ServeTask::spawn(&h.sup, h.state.path()).await;
    (h, fixtures, serving)
}

/// Create the declared launch with the vendor's own callback and resume grammar.
/// A declared command keeps the reporting process beneath real resident
/// wrappers without depending on any vendor executable-name heuristic.
async fn positional_hook_session(
    h: &Harness,
    fixtures: &CaptureFixtures,
    cwd: &std::path::Path,
    vendor: PositionalFixture,
) -> SessionInfo {
    h.client
        .create_session_with_extras(
            &cwd.to_string_lossy(),
            hook_launch(fixtures, vendor.harness, vendor.script),
            None,
            WIDE_COLS,
            ROWS,
            farhelm_helm::CreateExtras::default(),
        )
        .await
        .expect("create a positional hook fixture")
}

/// Inspect the actual injected table before asking the fixture to run it.
/// Vendor spelling and silent Stop are independent of whether a callback
/// merely exists, so both are asserted instead of relying on launch success.
fn assert_positional_hook(vendor: PositionalFixture, argv: &str, event: &str) {
    let hooks = (vendor.read_hooks)(argv);
    let command = hooks[event][0]["hooks"][0]["command"]
        .as_str()
        .expect("injected callback command");
    let words = shell_words::split(command).expect("shell-safe hook command");
    assert!(
        words
            .windows(4)
            .any(|words| words == ["internal", "hook", "--vendor", vendor.name]),
        "{event} must use {}: {command}",
        vendor.name
    );
    assert!(
        !words.iter().any(|word| word == "--announce"),
        "these scenarios disable announcements: {command}"
    );
}

/// A stale fixture also reports successfully using the explicit flags. Require a fresh witness after this
/// callback so the receipt of a report proves capture in the presence of the scrub.
fn assert_hook_environment_scrubbed(vendor: PositionalFixture, fresh: &[u8], event: &str) {
    if vendor.scrubs_hook_environment {
        assert!(
            String::from_utf8_lossy(fresh).contains(&format!("MUSE-HOOK-ENV-SCRUBBED: {event}")),
            "the Muse fixture must remove Farhelm's variables for {event}"
        );
    }
}

/// Check the actual launcher output as well as the generated flags. The supervisor's synthetic token should
/// reach the terminal child only in its environment. Avoid including argv or the token in the assertion output.
async fn assert_launch_keeps_token_off_argv(h: &Harness, session: &str, argv: &str) {
    // The live attachment proves Create has already stored the credential under this supervisor-local id.
    let token = SessionStore::open(&h.state.path().join("supervisor.db"), false)
        .await
        .expect("open the running supervisor's store")
        .session_token(session)
        .await
        .expect("read the launch credential")
        .expect("the launched session has a credential");
    assert!(!token.is_empty(), "the fixture session has a token");
    assert!(
        !argv.contains(&token),
        "the actual launch arguments must not contain the session token"
    );
}

// ---------------------------------------------------------------------
// The report as an identity
// ---------------------------------------------------------------------

/// The whole feature in one test: an agent that reports its conversation
/// id gets a working resume offer, with no record on disk and no scan
/// involved at all.
///
/// Specifies that a single `SessionStart` report is enough to move a
/// session from "no identity" to `RestartOffer::Resume` with the reported
/// id substituted into its resume argv — and that the hook process that
/// did it said nothing on stdout or stderr and exited 0, which is the
/// non-negotiable half of the contract (Claude feeds a `SessionStart`
/// hook's stdout to the model and shows its stderr to the user).
///
/// This session never writes a record, so nothing here could have come
/// from the scan: the identity is the agent's own answer or it is nothing.
#[farhelm_testtrace::test]
async fn a_reported_identity_is_offered_for_resume() {
    let (h, fixtures, serving) = hook_harness().await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let session = hook_session(&h, &fixtures, work.path()).await;
    let (chan, mut rx, mut seen) = attach_ready(&h, &session).await;

    report(&h, chan, &mut rx, &mut seen, "conv-1").await;

    let snapshot = snapshot_of(&h, &session.id).await;
    assert_eq!(
        snapshot.captured_conversation.as_deref(),
        Some("conv-1"),
        "the reported identity must be durable before the hook is answered; {}",
        hook_log(&h, &session.id)
    );
    assert_eq!(snapshot.restart_offer, farhelm_proto::RestartOffer::Resume);
    assert_eq!(
        resumed_conversation(&snapshot.resume_argv),
        "conv-1",
        "the offer is only real if the id reaches the argv a restart would run"
    );
    serving.stop().await;
}

/// A second report REPLACES the first, and the replacement is what a
/// restart actually runs.
///
/// This is the case the whole feature exists for: `/clear` inside a running
/// Claude mints a new conversation in the same process, and the old
/// identity is precisely the one that must never be resumed again. Every
/// other capture state in this codebase is write-once for good reason, so
/// "a report may overwrite a report" is a deliberate exception worth
/// pinning.
///
/// The relaunch half proves two things a snapshot assertion cannot:
/// `--resume conv-2` shows the REPLACEMENT id was substituted into the
/// template, and the injected `--settings` element shows the restart path
/// hooks its launches too — so the resumed process can report again. A
/// resume that arrived unhooked would work exactly once and then go blind
/// at the next `/clear`.
///
/// The resume template here is this test's own rather than
/// `restart_with_resume::fixture_resume_template`: that one wraps the
/// fixture in `sh -c` and moves the substituted id into an environment
/// variable, which is what makes the id invisible in the argv marker. This
/// test needs it visible, and the fixture's `extra` catch-all is what makes
/// a bare `--resume <id>` acceptable to clap.
#[farhelm_testtrace::test]
async fn a_second_report_replaces_the_first() {
    let (h, fixtures, serving) = hook_harness().await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let claude = fixtures.bin().join("claude").to_string_lossy().into_owned();
    let template = vec![
        claude,
        "fake-agent".to_string(),
        "--script".to_string(),
        "hook-report".to_string(),
        "--record-home".to_string(),
        fixtures.home().to_string_lossy().into_owned(),
        "--resume".to_string(),
        farhelm_supervisor::agent_kind::CONVERSATION_PLACEHOLDER.to_string(),
    ];
    let session = h
        .client
        .create_session_with_extras(
            &work.path().to_string_lossy(),
            declared_command(
                &format!(
                    "{} {{farhelm_args}}",
                    fixture_invocation(&fixtures, "claude", "hook-report")
                ),
                farhelm_proto::LaunchHarness::Claude,
                Some(&format!(
                    "{} {{farhelm_args}}",
                    shell_words::join(&template)
                )),
            ),
            None,
            WIDE_COLS,
            ROWS,
            farhelm_helm::CreateExtras::default(),
        )
        .await
        .expect("create a hook-reporting session with an echoing resume template");

    let (chan, mut rx, mut seen) = attach_ready(&h, &session).await;
    report(&h, chan, &mut rx, &mut seen, "conv-1").await;
    report(&h, chan, &mut rx, &mut seen, "conv-2").await;

    let snapshot = snapshot_of(&h, &session.id).await;
    assert_eq!(
        snapshot.captured_conversation.as_deref(),
        Some("conv-2"),
        "the newer report is the one a resume must land in; {}",
        hook_log(&h, &session.id)
    );
    assert_eq!(resumed_conversation(&snapshot.resume_argv), "conv-2");

    h.client
        .restart_session(&session.id, true)
        .await
        .expect("resume the running session");
    let (_chan, mut rx, mut seen) = attach_ready(&h, &session).await;
    // Anchored on `--resume `, not on the argv marker: a reattach replays
    // the terminal's history, so the PREVIOUS generation's `FAKE-AGENT
    // ARGV:` line is already in this buffer before the relaunched fixture
    // has printed a byte. Waiting for the marker would therefore return
    // instantly and read the wrong launch. `--resume ` appears only in the
    // resume template, so it is the one token that cannot be satisfied by
    // the replay of the create-time invocation.
    wait_for(&mut rx, &mut seen, "--resume ", 30).await;
    let argv = argv_marker(&seen);
    assert!(
        argv.contains("--resume conv-2"),
        "the resume must run the REPLACEMENT identity: {argv}"
    );
    // Parsed, not merely present: a `--settings` the vendor cannot read as
    // a hook block leaves the resumed process exactly as blind as no
    // injection would, and looks identical from a substring scan.
    assert_declares_session_start_hook(&injected_settings(&argv));
    serving.stop().await;
}

/// Surround the reporting fixture with two resident shells and an exec-only
/// witness. Each prints its PID before invoking the next command. The final
/// shell replaces itself with the fixture, so its witness names the emitter
/// without adding a third resident level or changing the fixture's protocol.
///
/// Commands after the resident shells' child calls prevent shell tail-exec
/// optimizations. Phase-specific markers keep restart assertions from matching
/// the original launch's terminal replay.
fn two_level_hook_wrapper(
    fixtures: &CaptureFixtures,
    phase: &str,
    vendor: PositionalFixture,
) -> Vec<String> {
    let mut argv = Vec::new();
    for role in ["OUTER", "INNER", "EMITTER"] {
        argv.extend([
            "/bin/sh".to_string(),
            "-c".to_string(),
            if role == "EMITTER" {
                r#"printf '%s:%s\n' "$0" "$$"; exec "$@""#.to_string()
            } else {
                r#"printf '%s:%s\n' "$0" "$$"; "$@"; exit $?"#.to_string()
            },
            format!(
                "{}-WRAPPER-{phase}-{role}",
                vendor.name.to_ascii_uppercase()
            ),
        ]);
    }
    argv.extend([
        fixtures
            .bin()
            .join(vendor.name)
            .to_string_lossy()
            .into_owned(),
        "fake-agent".to_string(),
        "--script".to_string(),
        vendor.script.to_string(),
        "--record-home".to_string(),
        fixtures.home().to_string_lossy().into_owned(),
    ]);
    argv
}

/// Prove that both wrappers remain alive between the current root process and emitter.
/// Startup text alone would also pass if a shell later exec'd its child. Live
/// parent relationships and the root PID distinguish that weaker fixture from
/// the two resident levels this test needs. Both external probes use the shared
/// bounded runner, with diagnostics collected while the harness is still alive.
async fn assert_two_resident_wrappers(
    h: &Harness,
    id: &str,
    transcript: &[u8],
    phase: &str,
    vendor: PositionalFixture,
) -> [u32; 3] {
    let pids = ["OUTER", "INNER", "EMITTER"].map(|role| {
        marker_value(
            transcript,
            &format!(
                "{}-WRAPPER-{phase}-{role}:",
                vendor.name.to_ascii_uppercase()
            ),
        )
        .parse::<u32>()
        .expect("wrapper witness PID")
    });
    let [outer, inner, emitter] = pids;
    assert!(outer != inner && inner != emitter && outer != emitter);
    assert_eq!(
        agent_pid(h, id).await,
        outer,
        "the outer resident wrapper must be the terminal's own process"
    );
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    let mut command = std::process::Command::new("ps");
    command.args([
        "-o",
        "pid=,ppid=",
        "-p",
        &format!("{outer},{inner},{emitter}"),
    ]);
    let processes = command_output_before_deadline(command, deadline)
        .await
        .expect("resident ancestry probe budget");
    assert!(processes.status.success(), "process probe: {processes:?}");
    let text = String::from_utf8_lossy(&processes.stdout);
    let relationships: Vec<Vec<u32>> = text
        .lines()
        .map(|line| {
            line.split_whitespace()
                .map(|field| field.parse().expect("ps PID field"))
                .collect()
        })
        .collect();
    assert_eq!(
        relationships.len(),
        3,
        "all three must remain alive: {text}"
    );
    assert!(
        relationships.iter().any(|row| row == &[inner, outer])
            && relationships.iter().any(|row| row == &[emitter, inner]),
        "two resident wrappers must precede the emitter: {text}"
    );
    pids
}

/// A Claude below two resident wrapper levels captures and actually restarts
/// through both wrappers with the reported conversation in its resume argv.
/// Observing live ancestry before the report prevents an exec-only fixture from
/// passing the old one-level rule. A fresh post-restart report also proves the
/// new launch acquired its own emitter pin and retained its injected hook.
#[farhelm_testtrace::test]
async fn a_two_level_resident_wrapper_captures_and_resumes_claude() {
    two_level_resident_wrapper_captures_and_resumes(CLAUDE_FIXTURE).await;
}

/// Muse reports below two resident wrappers even when the hook child loses every injected Farhelm variable.
/// The exact conversation id must still reach its resume selector on replacement.
#[farhelm_testtrace::test]
async fn a_two_level_resident_wrapper_captures_and_resumes_muse() {
    two_level_resident_wrapper_captures_and_resumes(MUSE_FIXTURE).await;
}

/// Run the same live ancestry and replacement contract through each positional
/// vendor's own callback configuration and payload adapter.
async fn two_level_resident_wrapper_captures_and_resumes(vendor: PositionalFixture) {
    let (h, fixtures, serving) = positional_hook_harness().await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let mut start = two_level_hook_wrapper(&fixtures, "start", vendor);
    start.push(farhelm_proto::session_launch::FARHELM_ARGS_PLACEHOLDER.into());
    let mut resume = two_level_hook_wrapper(&fixtures, "resume", vendor);
    resume.extend([
        vendor.resume_selector.into(),
        farhelm_supervisor::agent_kind::CONVERSATION_PLACEHOLDER.into(),
        farhelm_proto::session_launch::FARHELM_ARGS_PLACEHOLDER.into(),
    ]);
    let session = h
        .client
        .create_session_with_extras(
            &work.path().to_string_lossy(),
            declared_command(
                &shell_words::join(&start),
                vendor.harness,
                Some(&shell_words::join(&resume)),
            ),
            None,
            WIDE_COLS,
            ROWS,
            farhelm_helm::CreateExtras::default(),
        )
        .await
        .expect("create two-level wrapper launch");
    let (chan, mut rx, mut seen) = attach_ready(&h, &session).await;
    assert_launch_keeps_token_off_argv(&h, &session.id, &argv_marker(&seen)).await;
    let before_pids = assert_two_resident_wrappers(&h, &session.id, &seen, "start", vendor).await;
    let before_report = seen.len();
    report(&h, chan, &mut rx, &mut seen, "conv-deep-wrapper").await;
    assert_hook_environment_scrubbed(vendor, &seen[before_report..], "SessionStart");
    let before = snapshot_of(&h, &session.id).await;
    assert_eq!(
        before.captured_conversation.as_deref(),
        Some("conv-deep-wrapper"),
        "the two-level launch's report must be admitted; {}",
        hook_log(&h, &session.id)
    );
    assert_eq!(before.restart_offer, farhelm_proto::RestartOffer::Resume);
    assert_eq!(before.capture_ownership_version, 0);
    assert_eq!(
        resumed_conversation(&before.resume_argv),
        "conv-deep-wrapper"
    );
    h.client
        .restart_session(&session.id, true)
        .await
        .expect("resume through two resident wrappers");
    drop(rx);
    let (chan, mut rx, mut seen) = attach_ready(&h, &session).await;
    // The original READY may be in replay. Require the new emitter's
    // phase-specific witness followed by its own READY before reading argv.
    wait_for_after(
        &mut rx,
        &mut seen,
        &format!(
            "{}-WRAPPER-resume-EMITTER:",
            vendor.name.to_ascii_uppercase()
        ),
        "FAKE-AGENT READY",
        30,
    )
    .await;
    let argv = argv_marker(&seen);
    assert_launch_keeps_token_off_argv(&h, &session.id, &argv).await;
    let resumed = shell_words::split(&argv).expect("resumed fixture argv");
    assert!(
        resumed
            .windows(2)
            .any(|words| words == [vendor.resume_selector, "conv-deep-wrapper"]),
        "the real replacement must receive the captured identity: {resumed:?}"
    );
    if let Some(marker) = vendor.resume_marker {
        assert!(
            String::from_utf8_lossy(&seen).contains(&format!("{marker}conv-deep-wrapper")),
            "the replacement must consume its native resume selector"
        );
    }
    let after_pids = assert_two_resident_wrappers(&h, &session.id, &seen, "resume", vendor).await;
    assert_ne!(
        before_pids[2], after_pids[2],
        "Restart must replace the emitter"
    );
    assert_positional_hook(vendor, &argv, "SessionStart");
    let before_report = seen.len();
    report(&h, chan, &mut rx, &mut seen, "conv-after-deep-resume").await;
    assert_hook_environment_scrubbed(vendor, &seen[before_report..], "SessionStart");
    let after = snapshot_of(&h, &session.id).await;
    assert!(after.generation > before.generation);
    assert_eq!(
        after.captured_conversation.as_deref(),
        Some("conv-after-deep-resume"),
        "the restarted emitter must acquire its own pin; {}",
        hook_log(&h, &session.id)
    );
    serving.stop().await;
}

/// A verified Antigravity Stop can supply the first identity via the real
/// manual hook. Reports from the same emitter need their own transcript
/// evidence before they can replace it. Restart consumes the winning ID
/// through agy's selector.
#[farhelm_testtrace::test]
async fn antigravity_manual_hook_captures_and_restart_passes_the_conversation() {
    use farhelm_proto::{LaunchHarness, RestartOffer};
    let (h, _, serving) = hook_harness().await;
    let work = farhelm_teststate::tempdir().unwrap();
    let invocation = format!(
        "{} fake-agent --script antigravity-hook-report",
        shell_words::quote(fixtures_bin())
    );
    let session = h
        .client
        .create_session_with_extras(
            &work.path().to_string_lossy(),
            declared_command(
                &format!("{invocation} {{farhelm_args}}"),
                LaunchHarness::Antigravity,
                Some(&format!(
                    "{invocation} --conversation {{conversation}} {{farhelm_args}}"
                )),
            ),
            None,
            WIDE_COLS,
            ROWS,
            farhelm_helm::CreateExtras::default(),
        )
        .await
        .expect("create Antigravity command launch");
    let (chan, mut rx, mut seen) = attach_ready(&h, &session).await;
    assert_eq!(
        snapshot_of(&h, &session.id).await.restart_offer,
        RestartOffer::NotCaptured
    );
    h.client
        .send_keys(chan, b"PreToolUse wrong-conversation\r".to_vec())
        .await;
    wait_for(
        &mut rx,
        &mut seen,
        "ANTIGRAVITY-REPORTED:PreToolUse:wrong-conversation",
        15,
    )
    .await;
    assert!(
        hook_log(&h, &session.id)
            .lines()
            .filter_map(parse_log_line)
            .any(|entry| entry.word == "bad-payload" && entry.detail == "unsupported-hook-event"),
        "{}",
        hook_log(&h, &session.id)
    );
    assert_eq!(
        snapshot_of(&h, &session.id).await.restart_offer,
        RestartOffer::NotCaptured
    );
    let id = "019a0000-0000-7000-8000-00000000c0de";
    let main = work.path().join("main.jsonl");
    let child = work.path().join("child.jsonl");
    let array = work.path().join("array.jsonl");
    let oversized = work.path().join("oversized.jsonl");
    let missing = work.path().join("missing.jsonl");
    let user_header = r#"{"source":"USER_EXPLICIT","type":"USER_INPUT"}"#;
    std::fs::write(&main, format!("{user_header}\n")).unwrap();
    std::fs::write(&array, "[\"USER_EXPLICIT\",\"USER_INPUT\"]\n").unwrap();
    std::fs::write(
        &child,
        "{\"source\":\"SYSTEM\",\"type\":\"SYSTEM_MESSAGE\"}\n",
    )
    .unwrap();
    // Valid JSON before the cap would look like a complete record unless
    // admission checked that the first line actually ended.
    std::fs::write(
        &oversized,
        format!("{user_header}{}\n", " ".repeat(64 * 1024)),
    )
    .unwrap();
    assert!(!missing.exists());
    h.client
        .send_keys(chan, format!("Stop {id} {}\r", main.display()).into_bytes())
        .await;
    wait_for(
        &mut rx,
        &mut seen,
        &format!("ANTIGRAVITY-REPORTED:Stop:{id}"),
        15,
    )
    .await;
    wait_for_watched_identity(&h, &session.id, id).await;
    let before = snapshot_of(&h, &session.id).await;
    assert_eq!(before.restart_offer, RestartOffer::Resume);
    assert_eq!(before.capture_ownership_version, 0);

    for (index, (rival, transcript)) in [
        ("child-conversation", &child),
        ("array-conversation", &array),
        ("missing-conversation", &missing),
        ("oversized-conversation", &oversized),
    ]
    .into_iter()
    .enumerate()
    {
        h.client
            .send_keys(
                chan,
                format!("SessionStart {rival} {}\r", transcript.display()).into_bytes(),
            )
            .await;
        wait_for(
            &mut rx,
            &mut seen,
            &format!("ANTIGRAVITY-REPORTED:SessionStart:{rival}"),
            15,
        )
        .await;
        wait_for_hook_log_words(h.state.path(), &session.id, "refused", index + 1).await;
        let log = hook_log(&h, &session.id);
        assert!(
            log.lines().filter_map(parse_log_line).any(|entry| {
                entry.word == "refused"
                    && entry.detail
                        == "conflict the Antigravity transcript does not verify a main conversation"
                    && entry.about == Some((rival, "-"))
            }),
            "{log}"
        );
        assert_eq!(
            snapshot_of(&h, &session.id)
                .await
                .captured_conversation
                .as_deref(),
            Some(id)
        );
    }

    // A child Stop reaches the same check but leaves no refusal warning.
    h.client
        .send_keys(
            chan,
            format!("Stop child-conversation {}\r", child.display()).into_bytes(),
        )
        .await;
    wait_for(
        &mut rx,
        &mut seen,
        "ANTIGRAVITY-REPORTED:Stop:child-conversation",
        15,
    )
    .await;
    wait_for_hook_log_words(h.state.path(), &session.id, "acked", 2).await;
    assert!(
        hook_log(&h, &session.id)
            .lines()
            .filter_map(parse_log_line)
            .any(|entry| {
                entry.admission == Some(ReportAdmission::Ignored)
                    && entry.about == Some(("child-conversation", "-"))
            })
    );
    assert_eq!(
        snapshot_of(&h, &session.id)
            .await
            .captured_conversation
            .as_deref(),
        Some(id)
    );

    h.client
        .restart_session(&session.id, true)
        .await
        .expect("restart Antigravity");
    drop(rx);
    let (_, mut seen, mut rx) = h
        .client
        .attach_live(&session.id, WIDE_COLS, ROWS)
        .await
        .expect("attach replacement");
    wait_for(&mut rx, &mut seen, &format!("ANTIGRAVITY-RESUMED:{id}"), 20).await;
    assert!(snapshot_of(&h, &session.id).await.generation > before.generation);
    serving.stop().await;
}

/// A shelled-out child that inherited the session credential and fires its
/// own reporting hook cannot replace the foreground's conversation: the
/// supervisor refuses it, and the foreground's report stays the restart
/// target.
///
/// Why this test matters: this is the overwrite Claude's emitter pin
/// exists to stop. A `claude` run from the foreground's Bash
/// tool inherits `FARHELM_SESSION_TOKEN` along with the rest of the
/// environment, and if it picks up a reporting hook (a user- or
/// project-level settings hook, say) its `SessionStart` names a different
/// conversation. Before ancestry admission, credential and id shape were all
/// admission asked for, so the child's id silently became what a restart
/// would resume.
///
/// The fixture's nested shape is pinned rather than assumed: the child's
/// parent is a live `sh` (it printed so), which puts the child two links
/// below the root process. The refusal is read from the hook log, not inferred from
/// the unchanged identity alone, because the hook is silent either way and
/// "not stored" would also pass if the child had never reached the
/// supervisor at all.
#[farhelm_testtrace::test]
async fn a_shelled_out_child_cannot_replace_the_foreground_report() {
    shelled_out_child_cannot_replace_foreground(CLAUDE_FIXTURE).await;
}

/// A separate Muse process that inherits credentials and hooks must be
/// refused by the foreground pin, with positive refusal evidence in its log.
#[farhelm_testtrace::test]
async fn a_shelled_out_muse_child_cannot_replace_the_foreground_report() {
    shelled_out_child_cannot_replace_foreground(MUSE_FIXTURE).await;
}

/// Prove the child ran through a live resident shell, reached admission and
/// was refused, while the selected parent identity and offer stay unchanged.
async fn shelled_out_child_cannot_replace_foreground(vendor: PositionalFixture) {
    let (h, fixtures, serving) = positional_hook_harness().await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let session = positional_hook_session(&h, &fixtures, work.path(), vendor).await;
    let (chan, mut rx, mut seen) = attach_ready(&h, &session).await;

    report(&h, chan, &mut rx, &mut seen, "conv-parent").await;
    assert_eq!(
        snapshot_of(&h, &session.id)
            .await
            .captured_conversation
            .as_deref(),
        Some("conv-parent"),
        "the foreground must be pinned before its child reports; {}",
        hook_log(&h, &session.id)
    );

    nested_report(&h, chan, &mut rx, &mut seen, "conv-child").await;
    let log = hook_log_lines(&h, &session.id);
    let child = log
        .iter()
        .find(|line| {
            parse_log_line(line).is_some_and(|entry| {
                matches!(entry.word, "acked" | "refused") && entry.identity() == Some("conv-child")
            })
        })
        .unwrap_or_else(|| panic!("the supervisor must have judged the child's report: {log:?}"));
    assert!(
        parse_log_line(child).is_some_and(|entry| {
            entry.word == "refused" && entry.detail == format!(
                "conflict the {} report came from a process other than this launch's pinned emitter",
                vendor.display_name
            )
        }),
        "the supervisor must have refused the child for its emitter pin: {child}"
    );
    assert!(
        log.iter()
            .filter_map(|line| parse_log_line(line))
            .any(|entry| entry.word == "written" && entry.identity() == Some("conv-parent")),
        "the foreground's own report must have been written: {log:?}"
    );

    let snapshot = snapshot_of(&h, &session.id).await;
    assert_eq!(
        snapshot.captured_conversation.as_deref(),
        Some("conv-parent"),
        "the refused child must not replace the foreground's identity; {}",
        hook_log(&h, &session.id)
    );
    assert_eq!(snapshot.restart_offer, farhelm_proto::RestartOffer::Resume);
    assert_eq!(snapshot.capture_ownership_version, 0);
    serving.stop().await;
}

/// A parent's Stop corrects a child-first capture and Restart uses the parent.
/// This is the accepted outage/upgrade ordering: the parent has not reported
/// when its child wins the pin. Observe that intermediate selection before
/// sending Stop, since Claude's single report slot could otherwise discard the
/// child's report and make a broken correction path appear to pass.
///
/// Both turns run the actual injected Stop command and assert silence. The
/// restart's fresh argv and callback prove the replacement received Stop too,
/// rather than testing only a command retained by the original process.
#[farhelm_testtrace::test]
async fn child_first_claude_capture_is_corrected_by_stop_and_resumes_parent() {
    child_first_capture_is_corrected_by_stop_and_resumes_parent(CLAUDE_FIXTURE).await;
}

/// Muse's parent's source-less Stop corrects an already-applied child pin
/// once, and the actual replacement receives the parent's resume selector.
#[farhelm_testtrace::test]
async fn child_first_muse_capture_is_corrected_by_stop_and_resumes_parent() {
    child_first_capture_is_corrected_by_stop_and_resumes_parent(MUSE_FIXTURE).await;
}

/// Observe the child-first intermediate selection before sending the
/// ancestor's Stop, then check one correction notice and the replacement's
/// fresh callback. Otherwise a Latest-slot overwrite could disguise a bug.
async fn child_first_capture_is_corrected_by_stop_and_resumes_parent(vendor: PositionalFixture) {
    let (h, fixtures, serving) = positional_hook_harness().await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let session = positional_hook_session(&h, &fixtures, work.path(), vendor).await;
    let (chan, mut rx, mut seen) = attach_ready(&h, &session).await;
    assert_positional_hook(vendor, &argv_marker(&seen), "Stop");
    let initial = snapshot_of(&h, &session.id).await;
    assert_eq!(
        initial.captured_conversation, None,
        "the foreground must not select before its child reports"
    );
    assert!(
        listed(&h.client, &session.id)
            .await
            .notifications
            .is_empty()
    );

    nested_report(&h, chan, &mut rx, &mut seen, "conv-child-first").await;
    let child = snapshot_of(&h, &session.id).await;
    assert_eq!(
        child.captured_conversation.as_deref(),
        Some("conv-child-first"),
        "the child's selection must be applied before the parent's Stop; {}",
        hook_log(&h, &session.id)
    );
    assert_eq!(child.restart_offer, farhelm_proto::RestartOffer::Resume);
    assert_eq!(resumed_conversation(&child.resume_argv), "conv-child-first");
    assert!(
        listed(&h.client, &session.id)
            .await
            .notifications
            .is_empty()
    );

    let before_report = seen.len();
    stop_report(&h, chan, &mut rx, &mut seen, "conv-parent-stop").await;
    assert_hook_environment_scrubbed(vendor, &seen[before_report..], "Stop");
    let parent = snapshot_of(&h, &session.id).await;
    assert_eq!(
        parent.captured_conversation.as_deref(),
        Some("conv-parent-stop"),
        "the ancestor's Stop must correct the child's pin; {}",
        hook_log(&h, &session.id)
    );
    assert_eq!(parent.restart_offer, farhelm_proto::RestartOffer::Resume);
    assert_eq!(parent.capture_ownership_version, 0);
    assert_eq!(
        resumed_conversation(&parent.resume_argv),
        "conv-parent-stop"
    );
    let notifications = listed(&h.client, &session.id).await.notifications;
    assert_eq!(notifications.len(), 1, "{notifications:?}");
    assert!(notifications[0].text.contains("A Restart before now"));
    assert!(notifications[0].text.contains(vendor.display_name));
    assert!(!notifications[0].resolved);

    // A repeated end of turn is accepted from the corrected emitter, with
    // no second correction notice for the same launch.
    stop_report(&h, chan, &mut rx, &mut seen, "conv-parent-stop").await;
    assert_eq!(
        listed(&h.client, &session.id).await.notifications,
        notifications
    );
    assert_eq!(
        snapshot_of(&h, &session.id)
            .await
            .captured_conversation
            .as_deref(),
        Some("conv-parent-stop")
    );

    h.client
        .restart_session(&session.id, true)
        .await
        .expect("resume the corrected foreground conversation");
    drop(rx);
    let (chan, mut rx, mut seen) = attach_ready(&h, &session).await;
    // Original READY is in replay. Only the replacement's argv can contain
    // --resume, and its following READY establishes that it accepts input.
    wait_for_after(
        &mut rx,
        &mut seen,
        &format!("{} conv-parent-stop", vendor.resume_selector),
        "FAKE-AGENT READY",
        30,
    )
    .await;
    let argv = argv_marker(&seen);
    let words = shell_words::split(&argv).expect("replacement argv boundaries");
    assert!(
        words
            .windows(2)
            .any(|words| words == [vendor.resume_selector, "conv-parent-stop"]),
        "Restart must run the corrected parent's identity: {words:?}"
    );
    assert_positional_hook(vendor, &argv, "Stop");
    assert!(snapshot_of(&h, &session.id).await.generation > parent.generation);
    let before_report = seen.len();
    stop_report(&h, chan, &mut rx, &mut seen, "conv-resumed-turn").await;
    assert_hook_environment_scrubbed(vendor, &seen[before_report..], "Stop");
    let resumed = snapshot_of(&h, &session.id).await;
    assert_eq!(
        resumed.captured_conversation.as_deref(),
        Some("conv-resumed-turn"),
        "the replacement's fresh Stop must select its current conversation; {}",
        hook_log(&h, &session.id)
    );
    assert_eq!(
        resumed_conversation(&resumed.resume_argv),
        "conv-resumed-turn"
    );
    serving.stop().await;
}

/// The SAME conversation reported twice is two hook runs, and the second
/// one is genuinely observed as the second.
///
/// This is a test about the test harness as much as the product, and it
/// earns its place because the failure it guards is invisible: every
/// assertion in this file is made after a [`report`] call returns, so a
/// wait that could be satisfied by a PREVIOUS run's markers would quietly
/// let those assertions run against a supervisor that had not been told
/// anything yet. A repeated id is the shape that exposes it — the marker
/// text is identical, so only position separates the two runs — and it is
/// not a contrived one: a vendor is free to fire `SessionStart` again for
/// an unchanged conversation, and the report has to remain a no-op rather
/// than a confusion.
///
/// The hook log is the second, independent witness: the hook writes one
/// line per run, so two `written` lines for one id mean two hook processes
/// really did write a report, and the supervisor's two `acked` lines mean
/// both were judged and accepted.
#[farhelm_testtrace::test]
async fn a_repeated_report_of_one_id_is_two_hook_runs() {
    let (h, fixtures, serving) = hook_harness().await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let session = hook_session(&h, &fixtures, work.path()).await;
    let (chan, mut rx, mut seen) = attach_ready(&h, &session).await;

    report(&h, chan, &mut rx, &mut seen, "conv-1").await;
    report(&h, chan, &mut rx, &mut seen, "conv-1").await;

    // On a grid stream the second report's transcript markers can be the
    // first one's rows sent again, so its completion is read from the log:
    // two `written` lines, then a drain, then the supervisor's two verdicts.
    let word = |line: &String| parse_log_line(line).map(|entry| entry.word.to_string());
    let count = |log: &[String], what: &str| {
        log.iter()
            .filter(|line| word(line).as_deref() == Some(what))
            .count()
    };
    let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
    loop {
        let log = hook_log_lines(&h, &session.id);
        if count(&log, "written") >= 2 && count(&log, "acked") >= 2 {
            break;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "the second hook run never completed and was judged: {log:?}"
        );
        h.sup.reconcile_for_test().await;
        // sleep-ok: poll the hook log, which gains a line per hook run and per verdict, within its deadline.
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    let log = hook_log_lines(&h, &session.id);
    let runs: Vec<_> = log
        .iter()
        .filter(|line| word(line).as_deref() == Some("written"))
        .collect();
    assert_eq!(
        runs.len(),
        2,
        "one hook line per run is the log's contract, and two runs happened: {log:?}"
    );
    let verdicts: Vec<_> = log
        .iter()
        .filter(|line| word(line).as_deref() != Some("written"))
        .collect();
    assert!(
        verdicts.len() == 2
            && verdicts
                .iter()
                .all(|line| word(line).as_deref() == Some("acked")),
        "reporting an identity a session already holds is a no-op, not a refusal: {log:?}"
    );

    assert_eq!(
        snapshot_of(&h, &session.id)
            .await
            .captured_conversation
            .as_deref(),
        Some("conv-1"),
        "and the identity is unchanged by having been said twice; {}",
        hook_log(&h, &session.id)
    );
    serving.stop().await;
}

/// A reported identity survives the supervisor that recorded it.
///
/// The whole reason capture is worth doing is the session that outlives its
/// supervisor — that is when a resume offer is the only way back into a
/// conversation. A report is held in memory as `CaptureState::Reported`,
/// and a successor rebuilds capture state from stored columns alone, so a
/// report that was never written down would simply be gone here.
///
/// The identity, offer, filled Resume argv, and stored report provenance must
/// all survive reconstruction. The row is also read directly because the
/// public snapshot deliberately omits where an identity originally came from.
///
/// The successor is deliberately built only after the predecessor has been
/// dropped and its accept loop stopped: an overlapping successor starts
/// read-only and reconciles nothing, so a test that skipped the drain would
/// exercise a path production never takes.
#[farhelm_testtrace::test]
async fn a_report_survives_a_supervisor_restart() {
    let (h, fixtures, serving) = hook_harness().await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let session = hook_session(&h, &fixtures, work.path()).await;
    let (chan, mut rx, mut seen) = attach_ready(&h, &session).await;
    report(&h, chan, &mut rx, &mut seen, "conv-durable").await;
    assert_eq!(
        snapshot_of(&h, &session.id)
            .await
            .captured_conversation
            .as_deref(),
        Some("conv-durable"),
        "{}",
        hook_log(&h, &session.id)
    );

    let Harness {
        client,
        sup,
        state,
        _slot,
    } = h;
    serving.stop().await;
    drop(client);
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    while Arc::strong_count(&sup) > 1 {
        assert!(tokio::time::Instant::now() < deadline, "connection drain");
        // sleep-ok: observe connection-reference drain before dropping the old supervisor.
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    drop(sup);

    let restarted = crate::harness::new_supervisor(
        state.path(),
        farhelm_bin().into(),
        SupervisorTimeouts::default(),
        scopeless_seams(),
    )
    .await
    .expect("restarted supervisor");
    assert!(
        restarted.owns_state_dir(),
        "the predecessor must be gone, or this proves nothing"
    );

    let after = restarted
        .session_snapshot(&session.id)
        .await
        .expect("snapshot")
        .expect("present");
    assert_eq!(
        after.captured_conversation.as_deref(),
        Some("conv-durable"),
        "the successor reloaded the reported identity from the store alone"
    );
    assert_eq!(after.restart_offer, farhelm_proto::RestartOffer::Resume);
    assert_eq!(resumed_conversation(&after.resume_argv), "conv-durable");
    // The provenance the successor reloads FROM, read back after it did:
    // it is not on the wire, so inspect the stored source directly.
    let store = SessionStore::open(&state.path().join("supervisor.db"), false)
        .await
        .expect("open the store directly");
    assert_eq!(
        store
            .session(&session.id)
            .await
            .expect("read the session row")
            .expect("the session exists")
            .conversation_source,
        Some("hook".to_string()),
        "a restart must preserve the stored report source"
    );
}

/// A generic session gets no hook flags at all.
///
/// Generic means the supervisor recognises no agent: no record location, no
/// resume template, and therefore no hook either — there is nothing to
/// report an identity TO. Injecting anyway would append vendor-specific
/// flags to an arbitrary command the user asked to run, which at best fails
/// to start and at worst does something else entirely.
///
/// The whole argv is compared against the request rather than checked for
/// the absence of `--settings`: the flags that would be wrong here are not
/// only Claude's, and a tail of Codex's shape (or any future kind's) would
/// pass an absence check while being exactly the defect. "Launched exactly
/// as asked" is the claim, so exactly-as-asked is what is asserted.
#[farhelm_testtrace::test]
async fn generic_sessions_get_no_hook_flags() {
    let (h, fixtures) = fixture_harness_with_seams(|_| {}).await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    // Launched under the binary's OWN name rather than through a
    // kind-named symlink, which is exactly what makes derivation call it
    // generic.
    let requested = [
        fixtures_bin().to_string(),
        "fake-agent".to_string(),
        "--script".to_string(),
        "hook-report".to_string(),
        "--record-home".to_string(),
        fixtures.home().to_string_lossy().into_owned(),
    ];
    let session = h
        .client
        .create_session(
            &work.path().to_string_lossy(),
            &requested
                .iter()
                .map(|word| shell_words::quote(word).into_owned())
                .collect::<Vec<_>>()
                .join(" "),
            None,
            WIDE_COLS,
            ROWS,
        )
        .await
        .expect("create a generic session");
    let (_chan, _rx, seen) = attach_ready(&h, &session).await;

    // The fixture shell-quotes its real argv, preserving word boundaries.
    // Use the same encoding so paths containing spaces or quotes cannot
    // make an unchanged launch look like hook injection.
    assert_eq!(
        argv_marker(&seen),
        shell_words::join(&requested),
        "a generic session has no integration and must be launched exactly as asked"
    );
    assert_eq!(
        snapshot_of(&h, &session.id).await.kind,
        farhelm_proto::AgentKind::Generic,
        "if this session were derived as Claude the assertion above would prove nothing"
    );
}

/// The per-kind opt-out is honoured at the point of injection.
///
/// Codex's hook needs `--dangerously-bypass-hook-trust`, which makes its
/// TUI print a warning line on every launch; a user who would rather run
/// without that hook needs a way to say so per kind, and that switch has to be
/// consulted where the flags are appended rather than anywhere they might
/// later be filtered.
///
/// Both halves run under ONE `Only(vec![Codex])` supervisor, and that is
/// what makes this a test of an allow-list rather than of an off switch: a
/// build that read the setting as "hooks are disabled" would pass the
/// claude half on its own. The codex session is the control — same
/// supervisor, same launch path, opposite outcome.
///
/// The hooked codex launch carries Farhelm's per-session profile. It is a
/// custom command, so it is never probed for Codex's home (R-3E2NR): the shim
/// writes the profile into the login shell's `$CODEX_HOME`. The supervisor
/// launches through the structured-launch fixture's login shell
/// (`FakeHarness::login_shell_seams`), so the developer's own startup files
/// cannot point that home at their real one, and its fake `codex` logs any
/// probe that does run; the session's own program is still this file's
/// `codex` symlink.
#[farhelm_testtrace::test]
async fn hooks_can_be_disabled_by_kind() {
    let probe_answerer = crate::structured_launches::fake_harness();
    let (h, fixtures) = fixture_harness_with_seams(|seams| {
        *seams = probe_answerer.login_shell_seams(std::mem::take(seams));
        seams.agent_hooks =
            farhelm_supervisor::agent_kind::AgentHooks::Only(vec![farhelm_proto::AgentKind::Codex]);
    })
    .await;
    let work = farhelm_teststate::tempdir().expect("workdir");

    let excluded = hook_session(&h, &fixtures, work.path()).await;
    let (_chan, _rx, seen) = attach_ready(&h, &excluded).await;
    let argv = argv_marker(&seen);
    assert!(
        !argv.contains("--settings"),
        "claude is not in the allow-list, so its launch must be left alone: {argv}"
    );
    assert_eq!(
        snapshot_of(&h, &excluded.id).await.kind,
        farhelm_proto::AgentKind::Claude,
        "this must be the kind that was excluded, not an accidentally generic session"
    );

    // The allowed kind, through the `codex` symlink. The script it runs is
    // still the claude-shaped one — nothing here reads a record — because
    // what is under test is which flags the LAUNCH appended.
    let allowed = h
        .client
        .create_session_with_extras(
            &work.path().to_string_lossy(),
            hook_launch(
                &fixtures,
                farhelm_proto::LaunchHarness::Codex,
                "hook-report",
            ),
            None,
            WIDE_COLS,
            ROWS,
            farhelm_helm::CreateExtras::default(),
        )
        .await
        .expect("create a codex-kind session");
    let (_chan, _rx, seen) = attach_ready(&h, &allowed).await;
    let argv = argv_marker(&seen);
    assert!(
        shell_words::split(&argv)
            .expect("fixture argv")
            .windows(2)
            .any(|pair| pair == ["--no-daemon", "--dangerously-bypass-hook-trust"]),
        "codex must keep commands in its session and carry the allowed hook flags: {argv}"
    );
    assert_eq!(
        snapshot_of(&h, &allowed.id).await.kind,
        farhelm_proto::AgentKind::Codex,
        "and it must have derived as codex, or the assertion above proves nothing"
    );
    assert_eq!(
        probe_answerer.codex_home_probes(),
        0,
        "a custom command is never probed for Codex's home"
    );
}

// ---------------------------------------------------------------------
// The silence contract, asserted against the real binary
// ---------------------------------------------------------------------
//
// These run the built `farhelm internal hook` as a CHILD process, which is
// the only place the contract can be checked at all: the rules are about a
// process's stdout, stderr and exit status, and `src/` unit tests have
// neither a built binary nor descriptors of their own to inspect.
//
// The three environment values are set ON THE COMMAND, never on the test
// process. That is not merely this repo's rule about tests and the
// environment — a suite run from inside a real farhelm session already
// carries all three, so a test that exported its own would either dial a
// live supervisor or corrupt every sibling test's view of one.
// ---------------------------------------------------------------------

/// Longest any hook run may take before the test calls it hung.
///
/// The child-only stdin budget is 5 s, which only the held-stdin case
/// spends. Keep two seconds of margin here for spawning a debug binary
/// under a loaded runner; the margin, rather than the hook budget, absorbs
/// that scheduling cost.
const SILENCE_DEADLINE: Duration = Duration::from_secs(7);

/// Keep real-binary hook cases bounded without changing the test runner's
/// environment. The override is placed on each spawned hook command below.
const TEST_HOOK_BUDGET_MS: &str = "5000";

/// Kills and reaps the hook child on the way out, however the test leaves.
///
/// The whole point of the tests below is that the hook might NOT exit —
/// hung on a stdin nobody closes — and a failing deadline assertion unwinds
/// past any explicit cleanup. A leaked hook child would then hold its own
/// pipes open for as long as the test binary runs, with nothing left to
/// reap it. Killing an already-exited child is a harmless error,
/// which is why this makes no attempt to track whether the wait already
/// happened.
struct ChildGuard(std::process::Child);

impl Drop for ChildGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Build a `farhelm internal hook` command carrying a session credential.
///
/// `.env` on the command, not `std::env::set_var`: see the section note
/// above for why that distinction is load-bearing here specifically.
fn hook_command(socket: &std::path::Path, session_id: &str) -> std::process::Command {
    hook_command_for("claude", socket, session_id)
}

/// Select a real CLI adapter with an isolated credential and piped output.
fn hook_command_for(
    vendor: &str,
    socket: &std::path::Path,
    session_id: &str,
) -> std::process::Command {
    let mut cmd = std::process::Command::new(farhelm_bin());
    // The silence tests exercise the Claude entry point; the flag is
    // required since the envelope migration, and an invocation without it
    // fails closed at CLI parse rather than reporting untagged.
    cmd.args(["internal", "hook", "--vendor", vendor])
        .env("FARHELM_TEST_HOOK_BUDGET_MS", TEST_HOOK_BUDGET_MS)
        .env(farhelm_supervisor::launch::SESSION_ID_ENV_VAR, session_id)
        .env(
            farhelm_supervisor::launch::SESSION_TOKEN_ENV_VAR,
            "not-a-real-token",
        )
        .env(farhelm_supervisor::launch::SUPERVISOR_SOCK_ENV_VAR, socket)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    cmd
}

/// Spawn `cmd`, write `payload` to its stdin, and assert it finished
/// silently and successfully inside [`SILENCE_DEADLINE`].
///
/// `hold_stdin` keeps the write end OPEN for the whole wait, standing in
/// for a vendor that hands the hook a pipe and forgets about it. That is
/// not a hypothetical: the budget has to cover reading stdin precisely
/// because a blocking read cannot be cancelled, and this is the only way to
/// exercise that from outside.
///
/// Polled with `try_wait` rather than `wait` because the deadline is the
/// assertion: a blocking wait on a hung child would hang the test instead
/// of failing it.
fn assert_silent(cmd: std::process::Command, payload: &[u8], hold_stdin: bool) -> Duration {
    assert_hook_response(cmd, payload, hold_stdin, b"")
}

/// Assert the binary reaches its callback response even if reporting fails.
fn assert_hook_response(
    mut cmd: std::process::Command,
    payload: &[u8],
    hold_stdin: bool,
    expected_stdout: &[u8],
) -> Duration {
    use std::io::Write;
    let started = std::time::Instant::now();
    let mut child = ChildGuard(cmd.spawn().expect("spawn the hook binary"));
    // Kept in an `Option` so the write end can be released either here or
    // only after the wait: closing it is what gives the hook its EOF, and
    // `hold_stdin` is precisely the case where it must NOT get one.
    let mut stdin = Some(child.0.stdin.take().expect("piped stdin"));
    {
        let pipe = stdin.as_mut().expect("just installed");
        // A hook with nothing to do exits without reading its stdin, and on a
        // loaded box it can be gone before this write lands: the read end is
        // closed and the write fails with EPIPE (observable as an error rather
        // than a signal, since Rust ignores SIGPIPE). That is the silent early
        // exit the callers are asserting on, not a failed write, so it is
        // tolerated here and the exit status and captured output below decide
        // the test. Seen twice in six loaded full-binary runs on a 4-vCPU
        // sandbox on 2026-09-03; never on a developer machine, where the
        // write always wins.
        match pipe.write_all(payload).and_then(|()| pipe.flush()) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => {}
            Err(error) => panic!("write the payload: {error}"),
        }
    }
    if !hold_stdin {
        stdin = None;
    }

    let status = loop {
        match child.0.try_wait().expect("poll the hook child") {
            Some(status) => break status,
            None => {
                assert!(
                    started.elapsed() < SILENCE_DEADLINE,
                    "the hook did not finish within {SILENCE_DEADLINE:?}; it overran its test budget"
                );
                // sleep-ok: poll child exit while respecting the caller's chosen stdin lifetime.
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    };
    // Only now: reading the pipes before the child exits could block, and
    // the descriptors are still open until `child` drops.
    drop(stdin);
    let mut out = Vec::new();
    let mut err = Vec::new();
    std::io::Read::read_to_end(&mut child.0.stdout.take().expect("piped stdout"), &mut out)
        .expect("read stdout");
    std::io::Read::read_to_end(&mut child.0.stderr.take().expect("piped stderr"), &mut err)
        .expect("read stderr");

    assert_eq!(
        status.code(),
        Some(0),
        "the hook must always exit 0; a non-zero status is what makes the vendor show the \
         user a hook error"
    );
    assert_eq!(
        out,
        expected_stdout,
        "the hook must write only its adapter's response; got {:?}",
        String::from_utf8_lossy(&out)
    );
    assert!(
        err.is_empty(),
        "stderr is the agent's own terminal; got {:?}",
        String::from_utf8_lossy(&err)
    );
    started.elapsed()
}

/// A hook with no supervisor running says nothing, exits 0 at once, and
/// leaves its report waiting on disk with a `written` line in its log.
///
/// This is the case the file drop exists for: on the Mac the supervisor is
/// not running whenever the desktop app is closed, and the agents keep
/// running and keep firing hooks. Nothing about the hook may depend on a
/// supervisor being there — no wait, no retry, no lost report — and the
/// report must be in its slot for the supervisor that starts next.
///
/// The payload is deliberately WELL-FORMED: a bad one is rejected before
/// any report is written, so garbage here would pass without exercising
/// the write at all. The elapsed bound pins that nothing waits on an absent
/// supervisor any more; it is far below the old reconnect window and far
/// above process start-up.
#[farhelm_testtrace::test]
fn a_hook_with_no_supervisor_is_silent_and_leaves_its_report() {
    let state = farhelm_teststate::tempdir().expect("state dir");
    let socket = state.path().join("supervisor.sock");
    let payload =
        br#"{"session_id":"conv-missing","hook_event_name":"SessionStart","source":"startup"}"#;
    let elapsed = assert_silent(hook_command(&socket, "sess-missing"), payload, false);
    assert!(
        elapsed < Duration::from_secs(3),
        "a hook must not wait for a supervisor that is not there: {elapsed:?}"
    );

    assert_sole_hook_log_outcome(
        state.path(),
        "sess-missing",
        "written",
        Some(""),
        Some(("conv-missing", "startup")),
    );
    let slot = farhelm_supervisor::hook_report::session_dir(state.path(), "sess-missing")
        .expect("a valid session id")
        .join(farhelm_supervisor::hook_report::Slot::Latest.file_name());
    let report: farhelm_supervisor::hook_report::HookReport =
        serde_json::from_slice(&std::fs::read(&slot).expect("the report waits in its slot"))
            .expect("the waiting report parses");
    assert_eq!(report.conversation, "conv-missing");
    assert!(
        report.ancestry.is_some_and(|links| !links.is_empty()),
        "the report carries the hook's recorded ancestry"
    );
}

/// A custom agent's public reporter must work without a running supervisor or a readable stdin.
/// Invalid arguments keep the last valid report in its slot.
#[farhelm_testtrace::test]
fn custom_agent_report_is_silent_and_preserves_the_last_valid_id() {
    const CONTRACT: &str =
        "website/src/content/docs/docs/agents/custom-agent-contract.md, Contract changelog";
    let state = farhelm_teststate::tempdir().expect("state dir");
    let socket = state.path().join("supervisor.sock");
    let command = |args: &[&str]| {
        let mut cmd = std::process::Command::new(farhelm_bin());
        cmd.args(["custom-agent", "report-conversation"])
            .args(args)
            .env(
                farhelm_supervisor::launch::SESSION_ID_ENV_VAR,
                "custom-fixture",
            )
            .env(
                farhelm_supervisor::launch::SESSION_TOKEN_ENV_VAR,
                "not-a-real-token",
            )
            .env(farhelm_supervisor::launch::SUPERVISOR_SOCK_ENV_VAR, &socket)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        cmd
    };
    assert!(!socket.exists(), "premise: the reporter has no supervisor");
    assert_silent(command(&["--id", "conv-custom"]), b"", true);
    let slot = farhelm_supervisor::hook_report::session_dir(state.path(), "custom-fixture")
        .expect("valid fixture session id")
        .join(farhelm_supervisor::hook_report::Slot::Latest.file_name());
    let original = std::fs::read(&slot).expect(CONTRACT);
    let report: farhelm_supervisor::hook_report::HookReport =
        serde_json::from_slice(&original).expect(CONTRACT);
    assert_eq!(
        report.vendor,
        farhelm_proto::ReportVendor::Custom,
        "{CONTRACT}"
    );
    assert_eq!(report.conversation, "conv-custom", "{CONTRACT}");
    assert!(
        report.ancestry.is_some_and(|links| !links.is_empty()),
        "{CONTRACT}"
    );
    assert_sole_hook_log_outcome(
        state.path(),
        "custom-fixture",
        "written",
        Some(""),
        Some(("conv-custom", "-")),
    );

    for args in [
        &[][..],
        &["--id", "pi:reserved"][..],
        &["--bad-flag"][..],
        &["--id=other-conversation"][..],
    ] {
        assert_silent(command(args), b"", true);
        assert_eq!(std::fs::read(&slot).unwrap(), original, "{CONTRACT}");
    }
    let log = hook_log_at(state.path(), "custom-fixture");
    assert_eq!(
        log.lines()
            .filter_map(parse_log_line)
            .filter(|entry| entry.word == "bad-payload")
            .count(),
        4,
        "{CONTRACT}: {log}"
    );
}

/// The same wrapper can run outside Farhelm without leaving files in its environment.
#[farhelm_testtrace::test]
fn public_custom_reporter_is_a_silent_noop_without_session_environment() {
    let outside = farhelm_teststate::tempdir().expect("outside dir");
    let mut cmd = std::process::Command::new(farhelm_bin());
    cmd.env_clear()
        .env("HOME", outside.path())
        .current_dir(outside.path())
        .args(["custom-agent", "report-conversation", "--id", "outside"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    assert_silent(cmd, b"", true);
    assert!(
        std::fs::read_dir(outside.path()).unwrap().next().is_none(),
        "the public reporter writes no files outside a session"
    );
}

/// An actual custom wrapper exercises the public reporter, shell trampoline, and current launch's authority.
/// A child-first report initially resumes the child, the parent corrects it through the documented shell grammar,
/// and subsequent nested reports leave the parent's Restart target alone.
#[farhelm_testtrace::test]
async fn custom_agent_positional_report_corrects_to_the_parent_and_restarts_it() {
    use farhelm_proto::{CommandLaunch, LaunchHarness, SessionLaunch};
    let (h, _fixtures, serving) = hook_harness().await;
    let work = farhelm_teststate::tempdir().expect("custom agent working directory");
    let script = work.path().join("custom-fixture.sh");
    std::fs::write(
        &script,
        r#"if [ "$#" -gt 0 ]; then printf 'CUSTOM-RESUMED:%s\n' "$1"; fi
printf 'CUSTOM-READY\n'
while IFS=' ' read -r action id; do
    case "$action" in
        parent)
            /bin/sh -c 'farhelm custom-agent report-conversation --id "$1"' _ "$id"
            ;;
        child)
            /bin/sh -c '
                farhelm custom-agent report-conversation --id "$1" &&
                printf "CUSTOM-CHILD:%s\n" "$1"
            ' _ "$id"
            ;;
        *) exit 91 ;;
    esac
    [ "$?" -eq 0 ] || exit 92
    printf 'CUSTOM-REPORTED:%s\n' "$id"
done
"#,
    )
    .expect("write controlled custom wrapper");
    let script = script.to_string_lossy();
    let invoke = format!("exec /bin/sh {}", shell_words::quote(&script));
    let launch = SessionLaunch::Command(CommandLaunch {
        command: format!("{invoke} {{farhelm_args}}"),
        yolo: true,
        agent: Some(LaunchHarness::Custom),
        custom_agent: None,
        resume: Some(format!("{invoke} {{conversation}} {{farhelm_args}}")),
    });
    let session = h
        .client
        .create_session_with_extras(
            &work.path().to_string_lossy(),
            launch,
            None,
            WIDE_COLS,
            ROWS,
            farhelm_helm::CreateExtras::default(),
        )
        .await
        .expect("launch a custom command using the public reporter contract");
    let (chan, mut seen, mut rx) = h
        .client
        .attach_live(&session.id, WIDE_COLS, ROWS)
        .await
        .expect("attach to the custom agent");
    wait_for(&mut rx, &mut seen, "CUSTOM-READY", 20).await;
    assert!(
        snapshot_of(&h, &session.id)
            .await
            .captured_conversation
            .is_none(),
        "the agent has not reported a conversation yet"
    );

    for (action, id, outcome, count, expected) in [
        ("child", "conv-child-first", "acked", 1, "conv-child-first"),
        ("parent", "conv-parent", "acked", 2, "conv-parent"),
        ("child", "conv-child-later", "refused", 1, "conv-parent"),
    ] {
        let from = seen.len();
        h.client
            .send_keys(chan, format!("{action} {id}\r").into_bytes())
            .await;
        let complete = format!("CUSTOM-REPORTED:{id}");
        if action == "child" {
            wait_for_after_from(
                &mut rx,
                &mut seen,
                from,
                &format!("CUSTOM-CHILD:{id}"),
                &complete,
                20,
            )
            .await;
        } else {
            wait_for(&mut rx, &mut seen, &complete, 20).await;
        }
        h.sup.reconcile_for_test().await;
        wait_for_hook_log_words(h.state.path(), &session.id, outcome, count).await;
        let snapshot = snapshot_of(&h, &session.id).await;
        assert_eq!(
            snapshot.captured_conversation.as_deref(),
            Some(expected),
            "custom-agent-contract.md, Contract changelog: {}",
            hook_log(&h, &session.id),
        );
    }
    let before = snapshot_of(&h, &session.id).await;
    let notices = listed(&h.client, &session.id).await.notifications;
    assert_eq!(notices.len(), 1, "{notices:?}");
    assert!(
        notices[0]
            .text
            .contains("could have resumed that conversation")
    );
    assert!(notices[0].text.contains("one of that process's ancestors"));
    h.client
        .restart_session(&session.id, true)
        .await
        .expect("restart the custom command");
    drop(rx);
    let (_, mut seen, mut rx) = h
        .client
        .attach_live(&session.id, WIDE_COLS, ROWS)
        .await
        .expect("attach to the restarted custom command");
    wait_for(&mut rx, &mut seen, "CUSTOM-RESUMED:conv-parent", 20).await;
    assert!(snapshot_of(&h, &session.id).await.generation > before.generation);
    serving.stop().await;
}

/// A catalog executable's tilde is resolved on the launch host even when the resulting
/// path contains a space and a wrapper receives the executable as quoted argv.
/// With reporting turned off, a valid report cannot supply an identity even though a resume command is present.
#[farhelm_testtrace::test]
async fn custom_agent_resolves_home_relative_command_with_and_without_a_wrapper() {
    use farhelm_proto::{LaunchHarness, LaunchPermission, LaunchSelection, SessionLaunch};
    use std::os::unix::fs::PermissionsExt as _;

    let work = farhelm_teststate::tempdir().expect("custom agent working directory");
    let home = work.path().join("custom agent home");
    std::fs::create_dir(&home).expect("isolated home with a space");
    let executable = home.join("custom-fixture");
    std::fs::write(
        &executable,
        r#"#!/bin/sh
if [ "$1" = wrapped ]; then
    farhelm custom-agent report-conversation --id conv-disabled || exit 93
fi
printf 'CUSTOM-EXECUTED:%s\n' "$1"
read -r finish
"#,
    )
    .expect("write fixture program");
    std::fs::set_permissions(&executable, std::fs::Permissions::from_mode(0o700))
        .expect("enable execution of the fixture");
    let (h, _fixtures) = fixture_harness_with_seams(|seams| {
        seams.user_home = Some(home.clone());
    })
    .await;
    let serving = ServeTask::spawn(&h.sup, h.state.path()).await;

    for (wrapper_prefix, arg) in [(None, "plain"), (Some(vec!["exec".to_owned()]), "wrapped")] {
        let mut start = wrapper_prefix.clone().unwrap_or_default();
        start.extend([
            "~/custom-fixture".to_owned(),
            arg.to_owned(),
            "{farhelm_args}".to_owned(),
        ]);
        let mut resume = start.clone();
        resume.insert(resume.len() - 1, "{conversation}".to_owned());
        let launch = SessionLaunch::Agent {
            selection: LaunchSelection {
                harness: LaunchHarness::Custom,
                custom_agent: Some("tilde-fixture".into()),
                model: None,
                effort: None,
                permissions: Some(LaunchPermission::Yolo),
                guarded_reviewer: None,
                permission_flags: None,
                wrapper_prefix,
                container: None,
                workspace_trust: None,
            },
            start,
            resume: Some(resume),
            custom_reporting: Some(false),
        };
        let session = h
            .client
            .create_session_with_extras(
                &work.path().to_string_lossy(),
                launch,
                None,
                WIDE_COLS,
                ROWS,
                farhelm_helm::CreateExtras::default(),
            )
            .await
            .expect("start using the custom-agent contract");
        let (_, mut seen, mut rx) = h
            .client
            .attach_live(&session.id, WIDE_COLS, ROWS)
            .await
            .expect("attach to the custom program");
        wait_for(&mut rx, &mut seen, &format!("CUSTOM-EXECUTED:{arg}"), 20).await;
        if arg == "wrapped" {
            h.sup.reconcile_for_test().await;
            wait_for_hook_log_words(h.state.path(), &session.id, "refused", 1).await;
            let log = hook_log(&h, &session.id);
            assert!(
                log.contains("conversation reporting is disabled for this launch"),
                "{log}"
            );
        }
        let snapshot = snapshot_of(&h, &session.id).await;
        assert!(snapshot.captured_conversation.is_none());
        assert_eq!(
            snapshot.restart_offer,
            farhelm_proto::RestartOffer::NoConversationReporting,
            "custom-agent-contract.md, Contract changelog",
        );
    }
    serving.stop().await;
}

/// A vendor that never closes the hook's stdin cannot hold it past its
/// budget either.
///
/// The budget deliberately covers READING the payload, and this is the
/// reason: a blocking read cannot be interrupted by any timeout, so an
/// implementation that bounded anything but the read itself would hang here
/// forever while every diagnostic said it had a timeout. The test holds the
/// write end open for the whole wait, which is the only way to reproduce
/// that from outside the process.
///
/// The logged phase is asserted, not just the exit: the payload here is a
/// fragment, so a hook that gave up for any OTHER reason would also finish
/// silently and in budget. `timeout stdin` is what says the budget stopped
/// a read that was still blocked, which is the whole claim.
///
/// The seven-second observer relies on the child's debug-only five-second
/// budget override. Cargo builds the test and its CLI in the same profile;
/// release keeps the production thirty-second budget and reports this ignored
/// rather than timing out a correctly waiting child or weakening the proof.
#[cfg_attr(
    not(debug_assertions),
    ignore = "requires the debug-only hook budget override"
)]
#[farhelm_testtrace::test]
fn a_hook_whose_stdin_is_never_closed_still_finishes_in_budget() {
    let state = farhelm_teststate::tempdir().expect("state dir");
    let socket = state.path().join("supervisor.sock");
    assert_silent(hook_command(&socket, "sess-open"), b"partial", true);

    assert_sole_hook_log_outcome(state.path(), "sess-open", "timeout", Some("stdin"), None);
}

/// Run outside farhelm entirely, the hook does nothing at all — silently.
///
/// The reachable shape is a user who copied a hooked invocation out of
/// their profile, or a `--settings` file that outlived the launch that
/// wrote it. There is no supervisor to report to and no session to report
/// about, so the only acceptable behaviour is to leave no trace on any
/// descriptor and get out of the agent's way.
#[farhelm_testtrace::test]
fn a_hook_outside_a_farhelm_session_does_nothing_silently() {
    let mut cmd = std::process::Command::new(farhelm_bin());
    // A fully-formed vendor invocation: the flag has been required since
    // the envelope migration, and the silence contract below is about a
    // sessionless launch, not a vendorless one (which fails closed at
    // parse — see the next test).
    cmd.args(["internal", "hook", "--vendor", "claude"])
        // Removed on the COMMAND, because the test process may itself be
        // running inside a farhelm session and would otherwise pass a live
        // credential down to the child.
        .env_remove(farhelm_supervisor::launch::SESSION_ID_ENV_VAR)
        .env_remove(farhelm_supervisor::launch::SESSION_TOKEN_ENV_VAR)
        .env_remove(farhelm_supervisor::launch::SUPERVISOR_SOCK_ENV_VAR)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    assert_silent(
        cmd,
        br#"{"session_id":"conv-x","hook_event_name":"SessionStart"}"#,
        false,
    );
}

/// A half-specified launch-local destination must reach the hook's quiet handling. If the flags required each
/// other at parse time, the same input would print an error on the vendor's terminal and fail the hook.
#[farhelm_testtrace::test]
fn an_incomplete_explicit_hook_destination_is_silent() {
    let state = farhelm_teststate::tempdir().expect("isolated state");
    let socket = state.path().join("supervisor.sock");
    for flag in ["--session-id", "--supervisor-socket"] {
        let mut cmd = hook_command_for("muse", &socket, "muse-launch");
        cmd.env_remove(farhelm_supervisor::launch::SESSION_ID_ENV_VAR)
            .env_remove(farhelm_supervisor::launch::SESSION_TOKEN_ENV_VAR)
            .env_remove(farhelm_supervisor::launch::SUPERVISOR_SOCK_ENV_VAR)
            .arg(flag)
            .arg(if flag == "--session-id" {
                "muse-launch".as_ref()
            } else {
                socket.as_os_str()
            });
        assert_silent(
            cmd,
            br#"{"session_id":"conv-x","hook_event_name":"SessionStart"}"#,
            false,
        );
    }
    assert_eq!(std::fs::read_dir(state.path()).unwrap().count(), 0);
}

/// Antigravity parses stdout as JSON even with no session credential or
/// when the report cannot be saved. An accidental announce stays harmless.
#[farhelm_testtrace::test]
fn antigravity_hook_writes_json_on_early_exit_and_write_failure() {
    use farhelm_supervisor::launch::SESSION_TOKEN_ENV_VAR;
    let state = farhelm_teststate::tempdir().unwrap();
    let socket = state.path().join("supervisor.sock");
    let payload = br#"{"conversationId":"conv-x","hookEventName":"SessionStart"}"#;
    let mut outside = hook_command_for("antigravity", &socket, "sess-outside");
    outside.arg("--announce").env_remove(SESSION_TOKEN_ENV_VAR);
    assert_hook_response(outside, payload, false, b"{}\n");
    assert_sole_hook_log_outcome(
        state.path(),
        "sess-outside",
        "no-credential",
        Some(""),
        None,
    );

    let report_dir =
        farhelm_supervisor::hook_report::session_dir(state.path(), "sess-blocked").unwrap();
    std::fs::create_dir_all(report_dir.parent().unwrap()).unwrap();
    std::fs::write(report_dir, b"not a directory").unwrap();
    assert_hook_response(
        hook_command_for("antigravity", &socket, "sess-blocked"),
        payload,
        false,
        b"{}\n",
    );
    // The payload parsed before the write failed, so the line names the conversation it was for. Antigravity sends no
    // `source`, which the log renders as `-`.
    assert_sole_hook_log_outcome(
        state.path(),
        "sess-blocked",
        "write-failed",
        None,
        Some(("conv-x", "-")),
    );
}

/// A held stdin exhausts the shared read budget before the Antigravity JSON
/// response. A short observed response must still follow the timeout path.
#[cfg_attr(
    not(debug_assertions),
    ignore = "requires the debug-only hook budget override"
)]
#[farhelm_testtrace::test]
fn antigravity_hook_writes_json_after_a_stdin_timeout() {
    let state = farhelm_teststate::tempdir().unwrap();
    let socket = state.path().join("supervisor.sock");
    let command = hook_command_for("antigravity", &socket, "sess-open");
    assert_hook_response(command, b"partial", true, b"{}\n");
    assert_sole_hook_log_outcome(state.path(), "sess-open", "timeout", Some("stdin"), None);
}

/// A hook invocation without `--vendor` never runs: clap refuses the argv
/// before anything reads stdin or dials, so no untagged report can reach
/// a supervisor. The exit code and stderr wording are deliberately clap's
/// rather than farhelm's — only a hand-typed argv can produce this shape,
/// since every vendor hook command embeds its flag — which is why this
/// test pins refusal and the flag's naming, not an exact status or text.
#[farhelm_testtrace::test]
fn a_hook_without_a_vendor_flag_fails_closed_at_parse() {
    use std::io::Read;
    let mut child = ChildGuard(
        std::process::Command::new(farhelm_bin())
            .args(["internal", "hook"])
            .env_remove(farhelm_supervisor::launch::SESSION_ID_ENV_VAR)
            .env_remove(farhelm_supervisor::launch::SESSION_TOKEN_ENV_VAR)
            .env_remove(farhelm_supervisor::launch::SUPERVISOR_SOCK_ENV_VAR)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("spawn the hook binary"),
    );
    let started = std::time::Instant::now();
    let status = loop {
        match child.0.try_wait().expect("poll the hook child") {
            Some(status) => break status,
            None => {
                assert!(
                    started.elapsed() < SILENCE_DEADLINE,
                    "a parse refusal must not hang; the hook overran its test budget"
                );
                // sleep-ok: poll child exit while a parse refusal settles.
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    };
    assert!(
        !status.success(),
        "a vendorless hook argv must be refused, not run untagged"
    );
    let mut err = Vec::new();
    child
        .0
        .stderr
        .take()
        .expect("piped stderr")
        .read_to_end(&mut err)
        .expect("read stderr");
    let err = String::from_utf8_lossy(&err);
    assert!(
        err.contains("--vendor"),
        "the refusal must name the missing flag; got {err:?}"
    );
}

/// The exact bytes an announcing hook must produce, newline included.
///
/// Spelled out here rather than imported, and the duplication is the
/// point twice over. `farhelm` is a binary crate with no library target,
/// so `hook::POINTER_LINE` is not reachable from a test process at all —
/// but even if it were, importing it would turn this assertion into "the
/// binary printed whatever the binary says", which proves nothing about
/// the contract. What a vendor splices into a model's context is a
/// sequence of bytes, and this is the test that reads them from outside
/// the process that wrote them. A change to the line must be made in both
/// places, on purpose.
const EXPECTED_POINTER: &str = "farhelm: when the user writes \"$farhelm ...\", run `farhelm agent instructions` and \
     follow its output.\n";

/// With `--announce`, the hook prints exactly the pointer line on stdout,
/// nothing on stderr, and still exits 0 inside the budget.
///
/// The pointer is the only thing farhelm deliberately makes visible from
/// inside a session, and every property asserted here is one the vendors
/// key on. Both Claude Code and Codex feed a `SessionStart` hook's
/// plain-text stdout into the model's context, so a stray second line is
/// text the model reads at the top of every session; both surface stderr
/// on failure, so a byte there is the user's problem; and both bound the
/// hook with a timeout of their own, so a run that slows down to say
/// something is a run they report as broken.
///
/// No supervisor is running, which is the point: the pointer is not
/// conditional on a report ever being applied, because a session whose
/// supervisor is down is exactly a session whose agent may need to ask
/// farhelm what is going on. The log line is read to prove the identity
/// half really ran (and wrote its report) rather than being skipped.
#[farhelm_testtrace::test]
fn an_announcing_hook_prints_exactly_the_pointer_line() {
    let state = farhelm_teststate::tempdir().expect("state dir");
    let socket = state.path().join("supervisor.sock");
    let mut cmd = hook_command(&socket, "sess-announce");
    cmd.arg("--announce");

    let started = std::time::Instant::now();
    let output = run_hook(cmd, br#"{"session_id":"conv-a","source":"startup"}"#);
    assert!(
        started.elapsed() < SILENCE_DEADLINE,
        "an announcing hook took {:?}; the pointer must not cost the budget",
        started.elapsed()
    );

    assert_eq!(output.status.code(), Some(0), "the hook must always exit 0");
    assert!(
        output.stderr.is_empty(),
        "stderr is the agent's own terminal; got {:?}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("the pointer is ASCII");
    assert_eq!(
        stdout, EXPECTED_POINTER,
        "stdout must be the pointer and nothing else"
    );

    assert_sole_hook_log_outcome(
        state.path(),
        "sess-announce",
        "written",
        Some(""),
        Some(("conv-a", "startup")),
    );
}

/// Spawn `cmd`, feed it `payload`, close stdin, and collect what it said.
///
/// [`assert_silent`]'s sibling for the cases where output is the point
/// rather than the defect: it cannot be reused, because it asserts
/// emptiness. Stdin is closed immediately (no `hold_stdin` equivalent)
/// because these cases are about the pointer, and a hook that never gets
/// EOF spends its budget in the read — which is covered by its own test
/// above.
///
/// Polls with `try_wait` under [`SILENCE_DEADLINE`] and reads stdout/stderr
/// only once a status is in hand — the same two-step [`assert_silent`]
/// uses, and for the same reason this now shares [`ChildGuard`] with it:
/// wrapping the `Child` there is what makes a wedged hook (this test's own
/// failure mode) get killed and reaped on the way out instead of leaking
/// for the rest of the suite, whether this function returns normally or
/// panics.
fn run_hook(mut cmd: std::process::Command, payload: &[u8]) -> std::process::Output {
    use std::io::{Read, Write};
    let mut child = ChildGuard(cmd.spawn().expect("spawn the hook binary"));
    {
        // Dropped at the end of this block, which is what gives the hook
        // its EOF. Holding it open is a different test (see
        // `a_hook_whose_stdin_is_never_closed_still_finishes_in_budget`).
        let mut pipe = child.0.stdin.take().expect("piped stdin");
        pipe.write_all(payload).expect("write the payload");
    }
    let deadline = std::time::Instant::now() + SILENCE_DEADLINE;
    let status = loop {
        match child.0.try_wait().expect("poll the hook child") {
            Some(status) => break status,
            None => {
                assert!(
                    std::time::Instant::now() < deadline,
                    "the hook did not finish within {SILENCE_DEADLINE:?}; ChildGuard will kill \
                     and reap it on the way out"
                );
                // sleep-ok: poll hook exit under the helper's deadline before inspecting its output.
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    };
    // Only now, exactly as `assert_silent` does: reading before the child
    // exits could block, and the descriptors stay valid until `child`
    // (the `ChildGuard`) drops at the end of this function.
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    child
        .0
        .stdout
        .take()
        .expect("piped stdout")
        .read_to_end(&mut stdout)
        .expect("read stdout");
    child
        .0
        .stderr
        .take()
        .expect("piped stderr")
        .read_to_end(&mut stderr)
        .expect("read stderr");
    std::process::Output {
        status,
        stdout,
        stderr,
    }
}

// ---------------------------------------------------------------------
// `FARHELM_AGENT_INSTRUCTIONS`, through the REAL supervisor CLI
//
// Every test above builds a `SupervisorStartup` (or a `SupervisorSeams`)
// directly in Rust, which never touches `main.rs`'s own environment reads
// at all — those live one layer up, in the `Cmd::Supervisor::Run` arm that
// every constructor this file otherwise uses skips straight past. The two
// tests below spawn `farhelm supervisor run` as a real child process with
// the variable set on ITS environment (never this test process's own —
// see the section note near the top of this file), so a bug in the CLI's
// own `std::env::var` handling — including its `VarError::NotUnicode`
// fallback — cannot hide behind every other test constructing the parsed
// value by hand.
// ---------------------------------------------------------------------

/// Whether a real, out-of-process supervisor's injected Claude hook command
/// carries `--announce`, for a fresh session created against it over its
/// actual unix socket.
///
/// The session is a command launch declaring Claude, which is what makes
/// the supervisor hook the Claude integration exactly as it would for the
/// genuine CLI; the `claude`-named symlink keeps the process looking like
/// the real one (the same trick [`fixture_invocation`] uses). And
/// dialling through [`farhelm_supervisor::service::connect`] plus
/// [`SupervisorClient::start`] — rather than any in-process duplex pipe —
/// is what makes this a client of the SPAWNED process rather than of a
/// `Supervisor` this test built itself.
async fn claude_hook_command_carries_announce(supervisor: &SupervisorProcess) -> bool {
    claude_start_hook_command(supervisor, farhelm_helm::CreateExtras::default())
        .await
        .contains("--announce")
}

/// The SessionStart hook command a real, out-of-process supervisor injects
/// for a fresh Claude-kind session created with `extras` (see
/// [`claude_hook_command_carries_announce`] for how the session is made).
async fn claude_start_hook_command(
    supervisor: &SupervisorProcess,
    extras: farhelm_helm::CreateExtras,
) -> String {
    let bin = farhelm_teststate::tempdir().expect("bin dir");
    std::os::unix::fs::symlink(fixtures_bin(), bin.path().join("claude"))
        .expect("symlink claude onto the farhelm binary");
    let home = farhelm_teststate::tempdir().expect("record home");
    let work = farhelm_teststate::tempdir().expect("work dir");

    let stream = farhelm_supervisor::service::connect(supervisor.state.path())
        .await
        .expect("dial the real supervisor's socket");
    let (r, w) = tokio::io::split(stream);
    let client = SupervisorClient::start(r, w).await.expect("handshake");

    let invocation = format!(
        "{} fake-agent --script claude-record --record-home {}",
        shell_words::quote(&bin.path().join("claude").to_string_lossy()),
        shell_words::quote(&home.path().to_string_lossy())
    );
    // A declared Claude command: an undeclared one gets no hooks at all,
    // so it could not show whether `--announce` was suppressed.
    let session = client
        .create_session_with_extras(
            &work.path().to_string_lossy(),
            declared_command(
                &format!("{invocation} {{farhelm_args}}"),
                farhelm_proto::LaunchHarness::Claude,
                None,
            ),
            None,
            WIDE_COLS,
            ROWS,
            extras,
        )
        .await
        .expect("create a claude-kind session against the real supervisor");
    let (_chan, mut seen, mut rx) = client
        .attach_live(&session.id, WIDE_COLS, ROWS)
        .await
        .expect("attach");
    wait_for(&mut rx, &mut seen, ARGV_MARKER, 20).await;
    let argv = argv_marker(&seen);
    injected_settings(&argv)["hooks"]["SessionStart"][0]["hooks"][0]["command"]
        .as_str()
        .expect("the injected SessionStart hook command")
        .to_owned()
}

/// Spec (R-WZ1M0, R-ANJE2): with blocked alerts on, the helm sends the blocked-agent instruction with each create, and
/// the agent reads it from its start hook. A real, out-of-process supervisor must put it on the injected Claude
/// SessionStart command, and that command, run, must print it after the pointer, still as plain text Claude does not
/// take for JSON. Specified: a Claude-kind session created with extra instructions gets a SessionStart command carrying
/// `--extra-instructions`; running that command with no stdin and no session credential prints the pointer line and
/// then the instructions, and exits zero.
#[farhelm_testtrace::test]
async fn extra_instructions_reach_the_injected_claude_start_hook_and_print_after_the_pointer() {
    let _slot = SLOTS.acquire().await.expect("semaphore is never closed");
    let supervisor =
        supervisor_process_with_env([("FARHELM_AGENT_HOOKS", std::ffi::OsString::from("all"))])
            .await;
    let extra = "farhelm: tell the user when you are blocked; it's fine to use \"quotes\" here.";
    let command = claude_start_hook_command(
        &supervisor,
        farhelm_helm::CreateExtras {
            extra_instructions: Some(extra.to_string()),
            ..farhelm_helm::CreateExtras::default()
        },
    )
    .await;
    assert!(command.contains("--extra-instructions"), "{command}");
    let output = std::process::Command::new("sh")
        .arg("-c")
        .arg(&command)
        .env_clear()
        .stdin(std::process::Stdio::null())
        .output()
        .expect("run the injected hook command");
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).expect("utf-8 stdout");
    assert_eq!(
        stdout,
        format!(
            "{}\n{extra}\n",
            farhelm_supervisor::agent_kind::INSTRUCTIONS_POINTER
        )
    );
}

/// Spec: `FARHELM_AGENT_INSTRUCTIONS=off` on the spawned `farhelm
/// supervisor run` process suppresses `--announce` on a real launch's
/// injected hook command.
///
/// This is the merged review's D15 (A's F9/F10, B's F7): every other test
/// of this switch (`with_hook_argv_*` in `core.rs`, `agent_instructions.rs`'s
/// own unit tests) exercises the pure parser or the argv builder directly,
/// and none of them would notice a `main.rs` that read the wrong variable
/// name, read it twice, or forgot to pass the parsed value into
/// `SupervisorStartup` at all — only a real process, started the way an
/// operator actually starts one, can catch that class of bug.
#[farhelm_testtrace::test]
async fn farhelm_agent_instructions_off_suppresses_announce_through_the_real_cli() {
    let _slot = SLOTS.acquire().await.expect("semaphore is never closed");
    let supervisor = supervisor_process_with_env([
        (
            "FARHELM_AGENT_INSTRUCTIONS",
            std::ffi::OsString::from("off"),
        ),
        // Pinned rather than inherited: this test's assertion is entirely
        // about `--announce`, and `FARHELM_AGENT_HOOKS` gates whether the
        // hook is injected AT ALL. A suite run under `FARHELM_AGENT_HOOKS=none`
        // must not fail this test for that unrelated reason.
        ("FARHELM_AGENT_HOOKS", std::ffi::OsString::from("all")),
    ])
    .await;
    assert!(
        !claude_hook_command_carries_announce(&supervisor).await,
        "FARHELM_AGENT_INSTRUCTIONS=off must reach the real CLI's injected hook command"
    );
}

/// Spec: a non-UTF-8 `FARHELM_AGENT_INSTRUCTIONS` value on the real CLI
/// falls back to the default (`on`, `--announce` present) rather than
/// silently behaving like `off`.
///
/// This exercises the `VarError::NotUnicode` arm in `main.rs` that nothing
/// else in the suite reaches, because every other test sets the variable
/// (if at all) as an ordinary Rust `&str`. `OsString::from_vec` builds a
/// value `std::env::var` cannot parse as UTF-8 at all, standing in for
/// whatever produces one in a real shell profile (a stray byte from a
/// copy-paste, a locale mismatch) — the CLI's fallback direction matters
/// precisely because this switch's OFF position removes a feature, so a
/// value nobody can even read must not silently become "off".
#[farhelm_testtrace::test]
async fn farhelm_agent_instructions_non_utf8_falls_back_to_default_through_the_real_cli() {
    use std::os::unix::ffi::OsStringExt;

    let _slot = SLOTS.acquire().await.expect("semaphore is never closed");
    let malformed = std::ffi::OsString::from_vec(vec![0xff, 0xfe]);
    let supervisor = supervisor_process_with_env([
        ("FARHELM_AGENT_INSTRUCTIONS", malformed),
        // See the sibling test above: pinned so a suite run under
        // `FARHELM_AGENT_HOOKS=none` cannot fail this assertion for a
        // reason that has nothing to do with the non-UTF-8 fallback under
        // test.
        ("FARHELM_AGENT_HOOKS", std::ffi::OsString::from("all")),
    ])
    .await;
    assert!(
        claude_hook_command_carries_announce(&supervisor).await,
        "a non-UTF-8 FARHELM_AGENT_INSTRUCTIONS must fall back to the default (on), not to off"
    );
}

/// An unhooked Claude launch cannot be restarted, even after input creates
/// an on-disk record, and a restart request launches nothing.
///
/// Why: R-H4XZZ identifies a conversation only from the harness's own
/// report, so a record on disk is not an identity, and Restart always
/// resumes: a session with no captured conversation has Restart
/// unavailable (R-3XDE5: "rather than starting fresh or running some other
/// command"). This used to pin a fresh restart as the fallback; that
/// fallback is the bug the spec now names. Specified: the offer is
/// `NotCaptured` before and after the refused request, the refusal is a
/// `Conflict`, and the agent keeps running in the same terminal.
#[farhelm_testtrace::test]
async fn an_unhooked_claude_session_cannot_be_restarted_after_input() {
    let (h, fixtures) = fixture_harness_with_seams(|seams| {
        seams.agent_hooks = farhelm_supervisor::agent_kind::AgentHooks::Only(vec![]);
    })
    .await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let session = hook_session(&h, &fixtures, work.path()).await;
    let (chan, mut rx, mut seen) = attach_ready(&h, &session).await;
    assert!(
        !argv_marker(&seen).contains("--settings"),
        "fixture must be unhooked"
    );
    assert_eq!(
        snapshot_of(&h, &session.id).await.kind,
        farhelm_proto::AgentKind::Claude
    );
    h.client.send_keys(chan, b"first prompt\r".to_vec()).await;
    wait_for(&mut rx, &mut seen, "RECORD-WRITTEN:", 20).await;
    let before = snapshot_of(&h, &session.id).await;
    assert_eq!(before.captured_conversation, None);
    assert_eq!(
        before.restart_offer,
        farhelm_proto::RestartOffer::NotCaptured
    );
    let terminal = agent_terminal_identity(&h, &session.id).await;

    let err = h
        .client
        .restart_session(&session.id, true)
        .await
        .expect_err("a session with no captured conversation cannot be restarted");
    let err = err
        .downcast_ref::<SupervisorError>()
        .expect("the refusal carries its classification");
    assert_eq!(err.kind(), ErrorKind::Conflict, "{}", err.message());

    let after = snapshot_of(&h, &session.id).await;
    assert_eq!(after.captured_conversation, None);
    assert_eq!(
        after.restart_offer,
        farhelm_proto::RestartOffer::NotCaptured
    );
    assert_eq!(
        after.generation, before.generation,
        "a refused restart must not open a relaunch generation"
    );
    assert_eq!(
        agent_terminal_identity(&h, &session.id).await,
        terminal,
        "the running agent is left where it was"
    );
}
/// Removing heuristic identification must not erase older stored identities.
/// Seed a historical row with no hook provenance, reconstruct the supervisor,
/// then observe the actual replacement process receiving that exact Resume id.
#[farhelm_testtrace::test]
async fn a_historical_identity_survives_restart_and_reaches_resume_argv() {
    let (h, fixtures, serving) = hook_harness().await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let session = hook_session(&h, &fixtures, work.path()).await;
    let (_chan, _rx, _seen) = attach_ready(&h, &session).await;
    let store = SessionStore::open(&h.state.path().join("supervisor.db"), false)
        .await
        .expect("open fixture store");
    let mut legacy = store.session(&session.id).await.unwrap().unwrap();
    legacy.id = uuid::Uuid::new_v4().to_string();
    legacy.terminal_address = String::new();
    legacy.outcome = LastOutcome::Interrupted;
    legacy.captured_conversation = Some("historical-conversation".to_string());
    legacy.conversation_source = None;
    legacy.capture_ownership_version = 0;
    // A session from before launch kinds: its stored command, kind and
    // resume command as that release kept them (R-XAK2B).
    legacy.launch = farhelm_proto::SessionLaunch::Legacy {
        // Without `{farhelm_args}`: no release before launch kinds wrote
        // one, which is why a legacy session gets the old injection.
        invocation: shell_words::join(
            legacy
                .launch
                .start_argv()
                .expect("the hook session's command splits")
                .into_iter()
                .filter(|word| word != farhelm_proto::session_launch::FARHELM_ARGS_PLACEHOLDER),
        ),
        agent_kind: farhelm_proto::AgentKind::Claude,
        resume_template: Some(vec![
            fixtures.bin().join("claude").to_string_lossy().into_owned(),
            "fake-agent".into(),
            "--script".into(),
            "hook-report".into(),
            "--record-home".into(),
            fixtures.home().to_string_lossy().into_owned(),
            "--resume".into(),
            "{conversation}".into(),
        ]),
    };
    store
        .insert_session(legacy.clone(), None)
        .await
        .expect("seed historical identity");
    let seeded = store.session(&legacy.id).await.unwrap().unwrap();
    assert_eq!(seeded.conversation_source, None);
    assert_eq!(
        seeded.captured_conversation.as_deref(),
        Some("historical-conversation")
    );
    drop(store);

    let Harness {
        client,
        sup,
        state,
        _slot,
    } = h;
    serving.stop().await;
    let sup = crate::create_idempotency::handoff_to_new_supervisor(state.path(), sup, client).await;
    let after = sup.session_snapshot(&legacy.id).await.unwrap().unwrap();
    assert_eq!(after.restart_offer, farhelm_proto::RestartOffer::Resume);
    assert_eq!(
        after.captured_conversation.as_deref(),
        Some("historical-conversation")
    );
    let client = connect_client(&sup).await;
    client
        .restart_session(&legacy.id, false)
        .await
        .expect("resume historical conversation");
    let (_chan, mut seen, mut rx) = client
        .attach_live(&legacy.id, WIDE_COLS, ROWS)
        .await
        .unwrap();
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;
    assert!(
        argv_marker(&seen).contains("--resume historical-conversation"),
        "the actual child must receive the historical id: {}",
        argv_marker(&seen)
    );
}

// ---------------------------------------------------------------------
// Reports made while no supervisor is running
// ---------------------------------------------------------------------
//
// On the Mac the supervisor runs inside the desktop app, so closing the app
// stops it while sessions keep running. Hooks keep firing in that window, and
// their reports must wait on disk for the supervisor that starts next rather
// than being lost. These tests stop the supervisor for real, type into the
// still-running agent directly (its terminal host over a connection of the
// test's own; there is no supervisor to attach through),
// and start a successor on the same state directory.
// ---------------------------------------------------------------------

/// Stop `h`'s supervisor for real and wait until nothing holds it, returning
/// what the test needs to keep driving the session and to start a successor.
///
/// Mirrors [`a_report_survives_a_supervisor_restart`]'s teardown: the accept
/// loop stops, the client drops, and the supervisor is dropped only once no
/// connection task still holds a reference, so the successor really is the
/// only supervisor on the state directory.
async fn stop_supervisor(
    h: Harness,
    serving: ServeTask,
) -> (
    farhelm_teststate::TestDir,
    tokio::sync::SemaphorePermit<'static>,
) {
    let Harness {
        client,
        sup,
        state,
        _slot,
    } = h;
    serving.stop().await;
    drop(client);
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    while Arc::strong_count(&sup) > 1 {
        assert!(tokio::time::Instant::now() < deadline, "connection drain");
        // sleep-ok: observe connection-reference drain before dropping the old supervisor.
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    drop(sup);
    (state, _slot)
}

/// Type `line` and Enter into the session's agent while no supervisor
/// runs, the way a person types into a terminal whose supervisor is down:
/// straight to the session's terminal host.
///
/// The input goes over a connection of the test's own, which the host
/// allows since nothing else is connected, and waits for the host to say it
/// wrote every byte to the program, then closes it so that the next
/// supervisor's adoption finds the host free.
pub(crate) async fn type_without_supervisor(state: &std::path::Path, session_id: &str, line: &str) {
    let row = SessionStore::open(&state.join("supervisor.db"), false)
        .await
        .expect("open the store")
        .session(session_id)
        .await
        .expect("read the row")
        .expect("the row exists");
    assert_eq!(
        row.terminal_kind,
        farhelm_supervisor::store::TerminalKind::Host,
        "premise: the session runs in a terminal host"
    );
    let socket = farhelm_supervisor::hosts::hosts_dir(state).join(&row.terminal_address);
    let mut connection = farhelm_supervisor::hosts::HostConnection::connect(&socket)
        .await
        .expect("connect to the session's terminal host");
    let ticket = connection
        .send_input(format!("{line}\r").as_bytes())
        .await
        .expect("type into the session's terminal host");
    tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            match connection.next_event().await.expect("the host answers") {
                farhelm_supervisor::hosts::HostEvent::InputAcknowledged(counts)
                    if counts.written + counts.discarded >= ticket.end =>
                {
                    assert!(
                        counts.written >= ticket.end,
                        "the host discarded the typed line"
                    );
                    return;
                }
                _ => {}
            }
        }
    })
    .await
    .expect("the host acknowledges the typed line");
}

/// Wait until the session's hook log holds `count` lines whose outcome word
/// is `word`. Hook runs fired while no supervisor runs leave no other
/// witness this test can wait on: there is no supervisor to attach a
/// terminal through.
pub(crate) async fn wait_for_hook_log_words(
    state: &std::path::Path,
    session_id: &str,
    word: &str,
    count: usize,
) {
    let path = state.join("hook-log").join(format!("{session_id}.log"));
    let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
    loop {
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        let seen = text
            .lines()
            .filter_map(parse_log_line)
            .filter(|entry| entry.word == word)
            .count();
        if seen >= count {
            return;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "the hook log never reached {count} {word:?} lines:\n{text}"
        );
        // sleep-ok: polling interval for a file another process appends to.
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// A supervisor on `state` with production defaults, constructed after its
/// predecessor is gone.
async fn successor(state: &std::path::Path) -> Arc<Supervisor> {
    let restarted = crate::harness::new_supervisor(
        state,
        farhelm_bin().into(),
        SupervisorTimeouts::default(),
        scopeless_seams(),
    )
    .await
    .expect("successor supervisor");
    assert!(
        restarted.owns_state_dir(),
        "the predecessor must be gone, or this proves nothing"
    );
    restarted
}

/// Spec: a conversation report a hook makes while no supervisor is running
/// waits on disk, and the next supervisor to start applies it — through the
/// same attribution as ever — so Restart resumes the conversation the agent
/// switched to while the supervisor was down.
///
/// Why: this is the Mac case the report files exist for. With the desktop
/// app closed the supervisor is not running, yet the agent keeps running and
/// can start a new conversation (`/clear`). Losing that report would make the
/// next Restart resume the discarded conversation.
#[farhelm_testtrace::test]
async fn a_report_made_while_no_supervisor_runs_is_applied_when_one_starts() {
    let (h, fixtures, serving) = hook_harness().await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let session = hook_session(&h, &fixtures, work.path()).await;
    let (chan, mut rx, mut seen) = attach_ready(&h, &session).await;
    report(&h, chan, &mut rx, &mut seen, "conv-before").await;
    assert_eq!(
        snapshot_of(&h, &session.id)
            .await
            .captured_conversation
            .as_deref(),
        Some("conv-before"),
        "fixture premise: the first report landed; {}",
        hook_log(&h, &session.id)
    );
    drop(rx);

    let (state, _slot) = stop_supervisor(h, serving).await;
    type_without_supervisor(state.path(), &session.id, "report conv-offline").await;
    wait_for_hook_log_words(state.path(), &session.id, "written", 2).await;
    let waiting = farhelm_supervisor::hook_report::session_dir(state.path(), &session.id)
        .expect("a session id names a drop directory")
        .join(farhelm_supervisor::hook_report::Slot::Latest.file_name());
    assert!(
        waiting.exists(),
        "the report waits on disk while no supervisor runs"
    );

    let restarted = successor(state.path()).await;
    let after = restarted
        .session_snapshot(&session.id)
        .await
        .expect("snapshot")
        .expect("present");
    assert_eq!(
        after.captured_conversation.as_deref(),
        Some("conv-offline"),
        "the successor's first pass applied the waiting report; {}",
        hook_log_at(state.path(), &session.id)
    );
    assert_eq!(after.restart_offer, farhelm_proto::RestartOffer::Resume);
    assert_eq!(resumed_conversation(&after.resume_argv), "conv-offline");
    assert!(
        !waiting.exists(),
        "the applied report is settled and removed"
    );
    assert!(
        hook_log_at(state.path(), &session.id)
            .lines()
            .filter_map(parse_log_line)
            .any(|entry| entry.word == "acked" && entry.identity() == Some("conv-offline")),
        "the supervisor's verdict sits beside the hook's line"
    );
}

/// A versioned Grok image reproduces what the kernel sees behind the vendor's
/// launcher symlink. Link or copy the fixture so the image itself has that name.
fn versioned_grok_image(dir: &std::path::Path) -> std::path::PathBuf {
    let image = dir.join("grok-1.0.92-linux-x86_64");
    if std::fs::hard_link(fixtures_bin(), &image).is_err() {
        std::fs::copy(fixtures_bin(), &image).expect("create the versioned Grok image");
    }
    image
}

/// Re-create a command session that declared Grok before the upgrade. A
/// current create must reject that declaration. Start the very same command
/// without it, then put back the saved launch while no supervisor owns the
/// store. The terminal host, launch credentials and reporting process survive.
async fn grok_fixture_session(
    h: Harness,
    cwd: &std::path::Path,
    records: &std::path::Path,
    image: &std::path::Path,
    owned: bool,
) -> (Harness, farhelm_proto::SessionInfo) {
    let invocation = format!(
        "{} fake-agent --script grok-conversation --record-home {} --hook-binary {}",
        shell_words::quote(&image.to_string_lossy()),
        shell_words::quote(&records.to_string_lossy()),
        shell_words::quote(farhelm_bin()),
    );
    let invocation = if owned {
        format!("{invocation} --no-leader")
    } else {
        // Only the resident wrapper has the option. The emitter sees those
        // same bytes as a positional argument, after its option boundary.
        format!(
            r#"/bin/sh -c 'shift; "$@"; exit $?' wrapper --no-leader {invocation} -- --no-leader"#
        )
    };
    let session = h
        .client
        .create_session(&cwd.to_string_lossy(), &invocation, None, WIDE_COLS, ROWS)
        .await
        .expect("start the old agent");
    let old = declared_command(
        &format!("{invocation} {{farhelm_args}}"),
        farhelm_proto::LaunchHarness::Grok,
        Some(&format!(
            "{invocation} --resume {{conversation}} {{farhelm_args}}"
        )),
    );
    let id = session.id;
    let (_, mut seen, mut rx) = h.client.attach_live(&id, WIDE_COLS, ROWS).await.unwrap();
    wait_for(&mut rx, &mut seen, "GROK-CONVERSATION READY", 20).await;
    drop(rx);
    let pid = agent_pid(&h, &id).await;
    let rewritten = [serde_json::to_string(&old).unwrap(), id.clone()];
    let h = h
        .restart_supervisor(|state| async move {
            let conn = farhelm_supervisor::db::open_private_existing(
                &state.join("supervisor.db"),
                "old Grok fixture",
            )
            .expect("open the stopped supervisor's store");
            assert_eq!(
                conn.execute(
                    "UPDATE sessions SET session_launch = ?1 WHERE id = ?2",
                    rewritten,
                )
                .unwrap(),
                1
            );
            drop(conn);
            successor(&state).await
        })
        .await;
    let restored = listed(&h.client, &id).await;
    assert_eq!(restored.launch, old);
    assert_eq!(agent_pid(&h, &id).await, pid);
    assert!(!process_is_gone(pid));
    (h, restored)
}

/// The offer alone can't distinguish a lost selection from a verified
/// old conversation whose saved command Farhelm cannot safely run.
fn grok_locator(snapshot: &SessionSnapshot) -> serde_json::Value {
    serde_json::from_str(
        snapshot
            .captured_conversation
            .as_deref()
            .expect("selected conversation")
            .strip_prefix(farhelm_proto::conversation::GROK_LOCATOR_PREFIX)
            .expect("Grok locator"),
    )
    .expect("Grok locator JSON")
}

/// An old Grok selection and its last enrichment survive an outage. The
/// successor verifies the record pair even though compatibility of the
/// saved command with Grok Build 2.x remains unproven.
///
/// Enrichment is refused unless the selection came first. A drop directory
/// that kept only the latest report would lose that selection to the very
/// next prompt.
#[farhelm_testtrace::test]
async fn grok_selection_survives_enrichments_made_while_no_supervisor_runs() {
    let (h, _fixtures) = fixture_harness_with_seams(|_| {}).await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let records = farhelm_teststate::tempdir().expect("private Grok records");
    let images = farhelm_teststate::tempdir().expect("Grok image directory");
    let grok = versioned_grok_image(images.path());
    let (h, session) = grok_fixture_session(h, work.path(), records.path(), &grok, true).await;
    let Harness {
        state,
        _slot,
        sup,
        client,
    } = h;
    retire_supervisor(state.path(), sup, client).await;
    let uuid = "019a0000-0000-7000-8000-00000000c0de";
    type_without_supervisor(state.path(), &session.id, &format!("select {uuid}")).await;
    wait_for_hook_log_words(state.path(), &session.id, "written", 1).await;
    for runs in [2, 3] {
        type_without_supervisor(state.path(), &session.id, &format!("enrich {uuid}")).await;
        wait_for_hook_log_words(state.path(), &session.id, "written", runs).await;
    }
    let drop_dir = farhelm_supervisor::hook_report::session_dir(state.path(), &session.id)
        .expect("a session id names a drop directory");
    let mut waiting: Vec<String> = std::fs::read_dir(&drop_dir)
        .expect("the drop directory exists")
        .map(|entry| entry.expect("entry").file_name().into_string().unwrap())
        .collect();
    waiting.sort();
    assert_eq!(
        waiting,
        ["enrichment.json", "selection.json"],
        "two enrichments did not displace the selection"
    );

    let restarted = successor(state.path()).await;
    let after = restarted
        .session_snapshot(&session.id)
        .await
        .expect("snapshot")
        .expect("present");
    let locator = grok_locator(&after);
    assert_eq!(locator["version"], 1);
    assert_eq!(locator["session_id"], uuid);
    assert_eq!(
        locator["resumable"],
        true,
        "the selection and its enrichment were both applied; {}",
        hook_log_at(state.path(), &session.id)
    );
    assert_eq!(
        after.restart_offer,
        farhelm_proto::RestartOffer::NotCaptured
    );
    assert!(after.resume_argv.is_none());
    let acked = hook_log_at(state.path(), &session.id)
        .lines()
        .filter_map(parse_log_line)
        .filter(|entry| entry.word == "acked")
        .count();
    assert_eq!(
        acked, 2,
        "the selection and the latest enrichment were each accepted"
    );
    assert!(
        std::fs::read_dir(&drop_dir)
            .expect("drop dir")
            .next()
            .is_none(),
        "both reports are settled and removed"
    );
}

/// Reports written during an outage carry their own proof of ownership.
/// A wrapper's option and an emitter's positional argument cannot combine
/// to turn a delayed old Grok callback into proof of a private backend.
#[farhelm_testtrace::test]
async fn grok_delayed_selection_requires_the_emitters_own_option() {
    let (h, _fixtures) = fixture_harness_with_seams(|_| {}).await;
    let work = farhelm_teststate::tempdir().unwrap();
    let grok = versioned_grok_image(work.path());
    let (h, session) = grok_fixture_session(h, work.path(), work.path(), &grok, false).await;
    let Harness {
        state,
        _slot,
        sup,
        client,
    } = h;
    retire_supervisor(state.path(), sup, client).await;
    type_without_supervisor(
        state.path(),
        &session.id,
        "select-ready 019a0000-0000-7000-8000-00000000c0de",
    )
    .await;
    wait_for_hook_log_words(state.path(), &session.id, "written", 1).await;
    let restarted = successor(state.path()).await;
    let after = restarted
        .session_snapshot(&session.id)
        .await
        .unwrap()
        .unwrap();
    let log = hook_log_at(state.path(), &session.id);
    assert!(
        log.lines()
            .filter_map(parse_log_line)
            .any(|entry| { entry.word == "refused" && entry.detail.contains("--no-leader") }),
        "{log}"
    );
    assert!(after.captured_conversation.is_none());
}

/// Apply a real Grok hook after its fixture confirms the callback completed.
/// A fresh output boundary keeps a repeated command from matching an earlier marker.
async fn grok_report(
    h: &Harness,
    chan: u32,
    rx: &mut TermStream,
    seen: &mut Vec<u8>,
    command: &str,
    uuid: &str,
    marker: &str,
) {
    let from = seen.len();
    h.client
        .send_keys(chan, format!("{command} {uuid}\r").into_bytes())
        .await;
    wait_for_after_from(rx, seen, from, uuid, &format!("{marker}:{uuid}"), 30).await;
    h.sup.reconcile_for_test().await;
}

/// A nested old Grok can select first, but a recorded parent corrects that choice on SessionStart.
/// The child's timestamp is newer, so correcting the choice and keeping it when a second child
/// reports both depend on the pin. A correction takes the parent's timestamp and record path.
/// Even that verified selection cannot establish that the saved command still works. Restart
/// must explain this before stopping anything and keep both the capture and the correction notice.
#[farhelm_testtrace::test]
async fn grok_parent_corrects_a_child_first_selection() {
    let (h, _fixtures) = fixture_harness_with_seams(|_| {}).await;
    let work = farhelm_teststate::tempdir().expect("working directory");
    let records = farhelm_teststate::tempdir().expect("private Grok records");
    let images = farhelm_teststate::tempdir().expect("Grok image directory");
    let grok = versioned_grok_image(images.path());
    let (h, session) = grok_fixture_session(h, work.path(), records.path(), &grok, true).await;
    let (chan, mut seen, mut rx) = h
        .client
        .attach_live(&session.id, WIDE_COLS, ROWS)
        .await
        .expect("attach");
    wait_for(&mut rx, &mut seen, "GROK-CONVERSATION READY", 20).await;
    assert!(
        snapshot_of(&h, &session.id)
            .await
            .captured_conversation
            .is_none()
    );

    let child = "019a0000-0000-7000-8000-00000000c111";
    let parent = "019a0000-0000-7000-8000-00000000c222";
    // The fixture's first plain select is 2026-10-01T00:00:01Z, one second before its child.
    const PARENT_SELECTED_AT: i64 = 1_790_812_801;
    grok_report(
        &h,
        chan,
        &mut rx,
        &mut seen,
        "select-child",
        child,
        "GROK-CHILD-SELECTED",
    )
    .await;
    let initial = snapshot_of(&h, &session.id).await;
    assert_eq!(
        initial.restart_offer,
        farhelm_proto::RestartOffer::NotCaptured,
        "{}",
        hook_log(&h, &session.id)
    );
    assert_eq!(grok_locator(&initial)["session_id"], child);
    assert_eq!(grok_locator(&initial)["resumable"], true);
    assert_eq!(
        grok_locator(&initial)["selected_at"]["seconds"],
        PARENT_SELECTED_AT + 1
    );
    assert!(
        listed(&h.client, &session.id)
            .await
            .notifications
            .is_empty()
    );

    grok_report(
        &h,
        chan,
        &mut rx,
        &mut seen,
        "enrich",
        parent,
        "GROK-ENRICHED",
    )
    .await;
    assert_eq!(
        snapshot_of(&h, &session.id).await.captured_conversation,
        initial.captured_conversation
    );
    assert_eq!(
        hook_log(&h, &session.id)
            .lines()
            .filter_map(parse_log_line)
            .filter(|entry| entry.word == "acked")
            .count(),
        2,
        "the parent's early Stop is acknowledged without taking over"
    );

    grok_report(
        &h,
        chan,
        &mut rx,
        &mut seen,
        "select",
        parent,
        "GROK-SELECTED",
    )
    .await;
    let corrected = snapshot_of(&h, &session.id).await;
    let locator = grok_locator(&corrected);
    assert_eq!(
        locator["session_id"],
        parent,
        "{}",
        hook_log(&h, &session.id)
    );
    assert!(
        locator["session_file"].is_null(),
        "the parent reported no path"
    );
    assert_eq!(locator["selected_at"]["seconds"], PARENT_SELECTED_AT);
    assert_ne!(corrected.restart_offer, farhelm_proto::RestartOffer::Resume);
    assert_eq!(corrected.capture_ownership_version, 1);
    let notices = listed(&h.client, &session.id).await.notifications;
    assert_eq!(notices.len(), 1, "{notices:?}");
    assert!(
        notices[0]
            .text
            .contains("corrected the Grok (old) conversation")
    );
    assert!(!notices[0].text.contains("could have resumed"));
    assert!(!notices[0].resolved);

    grok_report(
        &h,
        chan,
        &mut rx,
        &mut seen,
        "select-child",
        child,
        "GROK-CHILD-SELECTED",
    )
    .await;
    assert_eq!(
        snapshot_of(&h, &session.id).await.captured_conversation,
        corrected.captured_conversation
    );
    grok_report(
        &h,
        chan,
        &mut rx,
        &mut seen,
        "enrich",
        parent,
        "GROK-ENRICHED",
    )
    .await;
    let ready = snapshot_of(&h, &session.id).await;
    assert_eq!(grok_locator(&ready)["session_id"], parent);
    assert_eq!(grok_locator(&ready)["resumable"], true);
    assert_eq!(
        ready.restart_offer,
        farhelm_proto::RestartOffer::NotCaptured
    );
    assert!(ready.resume_argv.is_none());
    let pid = agent_pid(&h, &session.id).await;
    let error = h
        .client
        .restart_session(&session.id, true)
        .await
        .unwrap_err();
    assert!(error.to_string().contains("Grok Build 2.x"), "{error:#}");
    assert_eq!(agent_pid(&h, &session.id).await, pid);
    assert!(!process_is_gone(pid));
    let after = snapshot_of(&h, &session.id).await;
    assert_eq!(after.generation, ready.generation);
    assert_eq!(after.captured_conversation, ready.captured_conversation);
    assert_eq!(listed(&h.client, &session.id).await.launch, session.launch);
    assert_eq!(listed(&h.client, &session.id).await.notifications, notices);
}

/// Spec: a report made under an earlier launch of a session is discarded
/// when the supervisor reads it after the session has been restarted: it is
/// refused for not reaching the current launch's terminal, removed, and
/// changes nothing about the conversation the restarted launch reported.
///
/// Why: report files outlive the launch that wrote them (a report can wait
/// on disk while the supervisor is down, or race a restart). Applying an old
/// launch's report to the new one would point Resume at a conversation the
/// running agent is not in. The anchor at the session's current root
/// process is what tells the two apart, and this pins it end to end.
#[farhelm_testtrace::test]
async fn a_report_from_an_earlier_launch_is_discarded() {
    // No accept loop and so no ticker: the test copies the first launch's
    // report aside before any pass may take it, and drives every pass
    // itself with `reconcile_for_test`.
    let (h, fixtures) = fixture_harness_with_seams(|_| {}).await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let session = hook_session(&h, &fixtures, work.path()).await;
    let (chan, mut rx, mut seen) = attach_ready(&h, &session).await;
    let slot = farhelm_supervisor::hook_report::session_dir(h.state.path(), &session.id)
        .expect("a session id names a drop directory")
        .join(farhelm_supervisor::hook_report::Slot::Latest.file_name());

    // The first launch's report, kept aside before the supervisor takes it.
    let from = seen.len();
    h.client
        .send_keys(chan, b"report conv-old\r".to_vec())
        .await;
    wait_for_after_from(
        &mut rx,
        &mut seen,
        from,
        "HOOK-REPORTED:conv-old",
        "HOOK-STDOUT-EMPTY",
        30,
    )
    .await;
    let stale = std::fs::read(&slot).expect("the first launch's report is waiting");
    h.sup.reconcile_for_test().await;
    drop(rx);

    h.client
        .restart_session(&session.id, true)
        .await
        .expect("restart the session");
    let (chan, mut rx, mut seen) = attach_ready(&h, &session).await;
    report(&h, chan, &mut rx, &mut seen, "conv-new").await;
    assert_eq!(
        snapshot_of(&h, &session.id)
            .await
            .captured_conversation
            .as_deref(),
        Some("conv-new"),
        "fixture premise: the restarted launch's report landed; {}",
        hook_log(&h, &session.id)
    );

    // Put it back the way a hook writes: a private name, then a rename.
    let temp = slot.with_file_name(".tmp-latest-test");
    std::fs::write(&temp, &stale).expect("stage the old launch's report");
    std::fs::rename(&temp, &slot).expect("put the old launch's report back");
    h.sup.reconcile_for_test().await;
    assert_eq!(
        snapshot_of(&h, &session.id)
            .await
            .captured_conversation
            .as_deref(),
        Some("conv-new"),
        "the old launch's report must not replace the current one; {}",
        hook_log(&h, &session.id)
    );
    assert!(
        !slot.exists(),
        "the old launch's report is settled and removed"
    );
    let log = hook_log(&h, &session.id);
    assert!(
        log.lines().filter_map(parse_log_line).any(|entry| {
            entry.word == "refused"
                && entry.detail.starts_with("conflict ")
                && entry.detail.contains("cannot be attributed")
                && entry.identity() == Some("conv-old")
        }),
        "the refusal names the launch check: {log}"
    );
}

/// Exercise the 2.x process and record layout through a declared command.
/// The process tree and hook are real. Structured launch compilation and the
/// version check have their own tests.
mod grok_build {
    use super::*;
    use farhelm_proto::RestartOffer::{NotCaptured, Resume};
    use farhelm_supervisor::agent_kind::write_grok_build_evidence;
    use serde_json::{Value, json};
    use std::path::Path;

    const FIRST: &str = "019a0000-0000-7000-8000-00000000c111";
    const SECOND: &str = "019a0000-0000-7000-8000-00000000c222";

    /// Bash's exec -a gives the launcher and backend the argv seen by
    /// the real ancestry reader. Keep the intervening sh alive by checking
    /// its child's exit. Each "next" retires a backend under the same
    /// launcher. The middle one names the wrong PID in its socket.
    fn install_fixture(cwd: &Path) -> farhelm_proto::SessionLaunch {
        std::fs::write(
            cwd.join("launcher"),
            r#"
if [[ $* == '--permission-mode auto --no-leader' ]]; then
    initial=fresh
elif [[ $# == 5 && "$1 $2 $3 $4" == '--no-leader --permission-mode auto --resume' ]]; then
    initial=resume-$5
else
    exit 1
fi
export phase
for phase in "$initial" foreign replacement; do
    owner=$$
    if [[ $phase == foreign ]]; then owner=$PPID; fi
    /bin/sh -c '/bin/bash start-node "$@"; exit $?' grok-agent-host-supervisor \
        --listen "unix://$PWD/agent-host/daemon-$owner.sock" --stop-on-stdin-close \
        --local-loop --grok-host-server fixture --grok-client-hooks || exit 1
done
"#,
        )
        .unwrap();
        std::fs::write(
            cwd.join("start-node"),
            r#"exec -a node /bin/bash backend "$@""#,
        )
        .unwrap();
        std::fs::write(
            cwd.join("backend"),
            r#"
printf 'BACKEND-%s:%s READY-%s\n' "$phase" "$$" "$phase"
while read -r token payload; do
    if [[ $token == next ]]; then exit 0; fi
    "$hook" internal hook --vendor grok <<<"$payload" >"output-$$" 2>&1 || exit 1
    [[ ! -s output-$$ ]] || exit 1
    printf 'REPORTED-%s\n' "$token"
done
exit 1
"#,
        )
        .unwrap();
        let launcher = format!(
            "export hook={}; exec -a grok /bin/bash launcher",
            shell_words::quote(farhelm_bin())
        );
        // The start command relies on `{farhelm_args}` for the private
        // backend, as the guide shows. The resume command spells the option
        // itself, as people had to before, and must not get a second one.
        // Reports have to be accepted from both.
        declared_command(
            &format!("{launcher} --permission-mode auto {{farhelm_args}}"),
            farhelm_proto::LaunchHarness::GrokBuild,
            Some(&format!(
                "{launcher} --no-leader --permission-mode auto --resume {{conversation}} {{farhelm_args}}"
            )),
        )
    }

    /// No opt-in, so the only way to get a capture here is a manual hook
    /// using the credentials of the session the host actually started.
    async fn launch(h: &Harness, cwd: &Path, command: &farhelm_proto::SessionLaunch) -> String {
        let session = h
            .client
            .create_session_with_extras(
                &cwd.to_string_lossy(),
                command.clone(),
                None,
                WIDE_COLS,
                ROWS,
                farhelm_helm::CreateExtras::default(),
            )
            .await
            .unwrap();
        assert!(session.persistent_hook_setup.is_not_requested());
        assert_eq!(session.restart_offer, NotCaptured);
        session.id
    }

    /// Distinguish the reporting backend from the terminal's root. A
    /// restart can keep old screen history, so each launch and replacement
    /// has a distinct readiness marker.
    struct Backend {
        channel: u32,
        rx: TermStream,
        pid: u32,
    }

    impl Backend {
        /// Wait for the requested launch, including a resume's exact
        /// selector, before taking the backend PID from the same line.
        async fn attach(h: &Harness, id: &str, phase: &str) -> Self {
            let (channel, mut seen, mut rx) =
                h.client.attach_live(id, WIDE_COLS, ROWS).await.unwrap();
            wait_for(&mut rx, &mut seen, &format!("READY-{phase}"), 20).await;
            let pid = extract_pid(&seen, &format!("BACKEND-{phase}:"));
            assert_ne!(pid, agent_pid(h, id).await);
            assert!(!process_is_gone(pid));
            Self { channel, rx, pid }
        }

        /// Await this callback's exit and require its own log verdict.
        /// A redraw of an earlier marker or a parse error instead of an
        /// ownership refusal would otherwise pass a negative test.
        async fn report(
            &mut self,
            h: &Harness,
            id: &str,
            payload: Value,
            verdict: &str,
        ) -> SessionSnapshot {
            let (word, after) = self.deliver(h, id, &payload).await;
            assert_eq!(word, verdict, "{payload}: {}", hook_log(h, id));
            after
        }

        /// Await this callback's exit and return its own log verdict with
        /// the session's state after the supervisor has judged it.
        async fn deliver(
            &mut self,
            h: &Harness,
            id: &str,
            payload: &Value,
        ) -> (String, SessionSnapshot) {
            let prior = hook_log(h, id).lines().filter_map(parse_log_line).count();
            let token = uuid::Uuid::new_v4();
            assert!(!process_is_gone(self.pid));
            h.client
                .send_keys(self.channel, format!("{token} {payload}\r").into_bytes())
                .await;
            wait_for(
                &mut self.rx,
                &mut Vec::new(),
                &format!("REPORTED-{token}"),
                30,
            )
            .await;
            h.sup.reconcile_for_test().await;
            let log = hook_log(h, id);
            let last = log
                .lines()
                .filter_map(parse_log_line)
                .skip(prior)
                .last()
                .unwrap_or_else(|| panic!("no new hook verdict for {payload}: {log}"));
            (last.word.to_string(), snapshot_of(h, id).await)
        }

        /// Wait for the old emitter to exit before reporting through a
        /// different one. This exercises replacement of a dead pin.
        async fn next(&mut self, h: &Harness, phase: &str) {
            assert!(!process_is_gone(self.pid));
            h.client.send_keys(self.channel, b"next\r".to_vec()).await;
            let mut seen = Vec::new();
            wait_for(&mut self.rx, &mut seen, &format!("READY-{phase}"), 20).await;
            wait_until_pid_gone(self.pid, 5).await;
            self.pid = extract_pid(&seen, &format!("BACKEND-{phase}:"));
            assert!(!process_is_gone(self.pid));
        }
    }

    /// The pin shares its commit with the locator. A refusal must leave
    /// both intact, even if a subsequent report could repair the damage.
    fn pinned_pid(h: &Harness, id: &str) -> Value {
        let conn = farhelm_supervisor::db::open_private_existing(
            &h.state.path().join("supervisor.db"),
            "Grok process pin",
        )
        .unwrap();
        let pin: String = conn
            .query_row(
                "SELECT codex_report_pin FROM sessions WHERE id = ?1",
                [id],
                |row| row.get(0),
            )
            .unwrap();
        serde_json::from_str::<Value>(&pin).unwrap()["process"]["pid"].clone()
    }

    /// A load reports the transcript immediately. A new conversation can
    /// report only its ID until a later turn.
    fn selection(id: &str, second: u8, path: Option<&Path>) -> Value {
        json!({
            "hookEventName": "SessionStart", "sessionId": id,
            "source": if path.is_some() {"load"} else {"new"},
            "timestamp": format!("2026-10-01T00:00:{second:02}Z"),
            "transcriptPath": path
        })
    }

    /// Two sessions share the project and the vendor home. A manual hook
    /// must bind each to its own backend and conversation, even across
    /// reload. Stopping one must leave the other usable for Restart.
    #[farhelm_testtrace::test]
    async fn grok_build_restart_keeps_same_folder_sessions_independent() {
        let (h, _fixtures) = fixture_harness_with_seams(|_| {}).await;
        let work = farhelm_teststate::tempdir().unwrap();
        let cwd = work.path();
        let command = install_fixture(cwd);
        let a = launch(&h, cwd, &command).await;
        let b = launch(&h, cwd, &command).await;
        let mut first = Backend::attach(&h, &a, "fresh").await;
        let mut second = Backend::attach(&h, &b, "fresh").await;
        assert_ne!(first.pid, second.pid);

        let pending = second
            .report(&h, &b, selection(SECOND, 2, None), "acked")
            .await;
        assert_eq!(grok_locator(&pending)["session_id"], SECOND);
        assert_eq!(pending.restart_offer, NotCaptured);
        let prompt = second
            .report(
                &h,
                &b,
                json!({"hookEventName":"UserPromptSubmit","sessionId":SECOND}),
                "acked",
            )
            .await;
        assert_eq!(prompt.captured_conversation, pending.captured_conversation);
        assert_eq!(prompt.restart_offer, NotCaptured);
        let one = write_grok_build_evidence(cwd, FIRST);
        let two = write_grok_build_evidence(cwd, SECOND);
        let loaded = first
            .report(&h, &a, selection(FIRST, 1, Some(&one)), "acked")
            .await;
        assert_eq!(loaded.restart_offer, Resume);
        assert_eq!(resumed_conversation(&loaded.resume_argv), FIRST);
        let ready = second
            .report(
                &h,
                &b,
                json!({"hookEventName":"Stop","sessionId":SECOND,"transcriptPath":two}),
                "acked",
            )
            .await;
        assert_eq!(ready.restart_offer, Resume);
        assert_eq!(ready.capture_ownership_version, 1);
        assert_eq!(grok_locator(&ready)["version"], 2);
        assert_eq!(
            grok_locator(&ready)["selected_at"],
            grok_locator(&pending)["selected_at"]
        );
        assert_eq!(resumed_conversation(&ready.resume_argv), SECOND);
        let (first_pid, second_pid) = (first.pid, second.pid);
        drop((first, second));

        let h = h
            .restart_supervisor(|state| async move { successor(&state).await })
            .await;
        assert_eq!(pinned_pid(&h, &a), first_pid);
        assert_eq!(pinned_pid(&h, &b), second_pid);
        let root = agent_pid(&h, &a).await;
        assert!(!process_is_gone(first_pid) && !process_is_gone(root));
        h.client.stop_session(&a).await.unwrap();
        wait_until_pid_gone(root, 5).await;
        wait_until_pid_gone(first_pid, 5).await;
        let mut second = Backend::attach(&h, &b, "fresh").await;
        assert_eq!(second.pid, second_pid);
        // The late `Stop` comes from this session's own pinned process, so it is
        // admitted, but only as news about a conversation that isn't selected.
        for (delayed, verdict) in [
            (selection(FIRST, 1, Some(&one)), "refused"),
            (
                json!({"hookEventName":"Stop","sessionId":FIRST,"transcriptPath":one}),
                "acked",
            ),
        ] {
            let after = second.report(&h, &b, delayed, verdict).await;
            assert_eq!(after.captured_conversation, ready.captured_conversation);
            assert_eq!(after.restart_offer, Resume);
        }
        assert_eq!(last_admission(&h, &b), Some(ReportAdmission::Noted));
        drop(second);

        // A fresh launch cannot print this marker. The fixture checks the
        // exact argv, including permission flags and a single UUID selector.
        h.client.restart_session(&b, true).await.unwrap();
        wait_until_pid_gone(second_pid, 5).await;
        let mut resumed = Backend::attach(&h, &b, &format!("resume-{SECOND}")).await;
        let again = resumed
            .report(&h, &b, selection(SECOND, 3, Some(&two)), "acked")
            .await;
        assert_eq!(again.generation, ready.generation + 1);
        assert_eq!(again.restart_offer, Resume);
        assert_eq!(pinned_pid(&h, &b), resumed.pid);
        assert_eq!(resumed_conversation(&again.resume_argv), SECOND);
    }

    /// Grok can open a new conversation itself on a failed lookup.
    /// The first report after Restart can therefore be "new". That
    /// selection displaces the previous target immediately. Only its
    /// verified records can make Restart available again.
    #[farhelm_testtrace::test]
    async fn grok_build_follows_a_new_selection_on_the_resumed_launch() {
        let (h, _fixtures) = fixture_harness_with_seams(|_| {}).await;
        let work = farhelm_teststate::tempdir().unwrap();
        let cwd = work.path();
        let id = launch(&h, cwd, &install_fixture(cwd)).await;
        let mut initial = Backend::attach(&h, &id, "fresh").await;
        let path = write_grok_build_evidence(cwd, FIRST);
        let ready = initial
            .report(&h, &id, selection(FIRST, 1, Some(&path)), "acked")
            .await;
        assert_eq!(ready.restart_offer, Resume);
        drop(initial);
        h.client.restart_session(&id, true).await.unwrap();
        let mut resumed = Backend::attach(&h, &id, &format!("resume-{FIRST}")).await;
        let next = resumed
            .report(&h, &id, selection(SECOND, 2, None), "acked")
            .await;
        assert_eq!(next.generation, ready.generation + 1);
        assert_eq!(grok_locator(&next)["session_id"], SECOND);
        assert_eq!(next.restart_offer, NotCaptured);
        let new_path = write_grok_build_evidence(cwd, SECOND);
        let verified = resumed
            .report(
                &h,
                &id,
                json!({
                    "hookEventName":"Stop","sessionId":SECOND,"transcriptPath":new_path,
                }),
                "acked",
            )
            .await;
        assert_eq!(verified.generation, next.generation);
        assert_eq!(verified.restart_offer, Resume);
        assert_eq!(resumed_conversation(&verified.resume_argv), SECOND);
        assert!(path.is_file());
    }

    /// A callback in the shape Grok Build 2.0.31 sends: each field Farhelm
    /// reads in both spellings, a time on every event, and the transcript
    /// only once the conversation has saved records.
    fn recorded(event: &str, id: &str, time: &str, path: Option<&Path>) -> Value {
        let (camel, snake) = match event {
            "SessionStart" => ("session_start", event),
            "UserPromptSubmit" => ("user_prompt_submit", event),
            "Stop" => ("stop", event),
            _ => panic!("no recorded shape for {event}"),
        };
        let mut payload = json!({
            "hookEventName": camel, "hook_event_name": snake,
            "sessionId": id, "session_id": id,
            "timestamp": time,
            "permissionMode": "auto", "permission_mode": "auto",
        });
        match event {
            "SessionStart" => payload["source"] = json!("new"),
            "Stop" => payload["reason"] = json!("end_turn"),
            _ => {}
        }
        if let Some(path) = path {
            payload["transcriptPath"] = json!(path);
            payload["transcript_path"] = json!(path);
        }
        payload
    }

    /// Report a recorded sequence through one backend. After each event, note
    /// the conversation Restart would reopen, or `None` when it offers none.
    ///
    /// Comparing the whole list shows where Restart went wrong and whether a
    /// later event repaired it. This doesn't check the hook's own verdicts: a
    /// refused report matters here only for what it does to Restart.
    async fn restart_targets(
        h: &Harness,
        id: &str,
        events: &[(&'static str, Value)],
    ) -> Vec<(&'static str, Option<String>)> {
        let mut backend = Backend::attach(h, id, "fresh").await;
        let mut targets = Vec::new();
        for (what, payload) in events {
            let (_, after) = backend.deliver(h, id, payload).await;
            let target = match after.restart_offer {
                Resume => Some(resumed_conversation(&after.resume_argv).to_owned()),
                NotCaptured => None,
                other => panic!("unexpected Restart offer after {what}: {other:?}"),
            };
            targets.push((*what, target));
        }
        targets
    }

    /// The supervisor's outcome for the last report it acknowledged.
    fn last_admission(h: &Harness, id: &str) -> Option<ReportAdmission> {
        hook_log(h, id)
            .lines()
            .filter_map(parse_log_line)
            .filter_map(|entry| entry.admission)
            .next_back()
    }

    /// Stop the supervisor, run the hook for each payload, and start the next
    /// supervisor, which applies whatever the report files still hold.
    ///
    /// Waiting for each hook keeps the files' order that of the payloads. Two
    /// hooks at once could leave the older report in place.
    async fn during_outage(h: Harness, id: &str, payloads: &[Value]) -> Harness {
        let h = h
            .restart_supervisor(|state| async move {
                for payload in payloads {
                    let runs = hook_log_at(&state, id)
                        .lines()
                        .filter_map(parse_log_line)
                        .filter(|entry| entry.word == "written")
                        .count()
                        + 1;
                    type_without_supervisor(&state, id, &format!("outage {payload}")).await;
                    wait_for_hook_log_words(&state, id, "written", runs).await;
                }
                successor(&state).await
            })
            .await;
        h.sup.reconcile_for_test().await;
        h
    }

    /// After `/resume` inside Grok, the next prompt makes Restart follow the
    /// resumed conversation, and nothing the left one sends takes it back.
    ///
    /// Grok runs no `SessionStart` for this `/resume`, so the prompt is the
    /// first thing to name the conversation the user is in. Without this,
    /// Restart reopens the wrong conversation for the rest of the process's
    /// life. The events and times are from a real run: a turn in FIRST,
    /// `/new`, a turn in SECOND, `/resume` of FIRST, a turn there, and quit.
    /// At exit Grok sends a `Stop` for every conversation it has loaded.
    #[farhelm_testtrace::test]
    async fn grok_build_restart_follows_a_conversation_resumed_inside_grok() {
        let (h, _fixtures) = fixture_harness_with_seams(|_| {}).await;
        let work = farhelm_teststate::tempdir().unwrap();
        let cwd = work.path();
        let id = launch(&h, cwd, &install_fixture(cwd)).await;
        let first = write_grok_build_evidence(cwd, FIRST);
        let second = write_grok_build_evidence(cwd, SECOND);
        let one = Some(first.as_path());
        let two = Some(second.as_path());
        let mut first_exit = recorded("Stop", FIRST, "2027-01-02T05:34:18.537036596+00:00", one);
        first_exit["reason"] = json!("shutdown");
        let mut second_exit = recorded("Stop", SECOND, "2027-01-02T05:34:18.539434666+00:00", two);
        second_exit["reason"] = json!("shutdown");
        #[rustfmt::skip]
        let events = [
            ("first starts", recorded("SessionStart", FIRST, "2027-01-02T05:32:51.559115847+00:00", None)),
            ("first prompt", recorded("UserPromptSubmit", FIRST, "2027-01-02T05:32:55.561005125+00:00", None)),
            ("first stops", recorded("Stop", FIRST, "2027-01-02T05:33:15.207515249+00:00", one)),
            ("second starts", recorded("SessionStart", SECOND, "2027-01-02T05:33:35.583157460+00:00", None)),
            ("second prompt", recorded("UserPromptSubmit", SECOND, "2027-01-02T05:33:37.819053414+00:00", None)),
            ("second stops", recorded("Stop", SECOND, "2027-01-02T05:33:45.127783036+00:00", two)),
            ("prompt in resumed first", recorded("UserPromptSubmit", FIRST, "2027-01-02T05:34:06.537619281+00:00", one)),
            ("resumed first stops", recorded("Stop", FIRST, "2027-01-02T05:34:11.232584531+00:00", one)),
            ("first stops at exit", first_exit),
            ("second stops at exit", second_exit),
        ];
        let (first, second) = (Some(FIRST.to_owned()), Some(SECOND.to_owned()));
        assert_eq!(
            restart_targets(&h, &id, &events).await,
            [
                ("first starts", None),
                ("first prompt", None),
                ("first stops", first.clone()),
                ("second starts", None),
                ("second prompt", None),
                ("second stops", second),
                ("prompt in resumed first", first.clone()),
                ("resumed first stops", first.clone()),
                ("first stops at exit", first.clone()),
                ("second stops at exit", first),
            ]
        );
    }

    /// A `/resume` straight after `/new` makes Restart available again at the
    /// next prompt, although Grok first reported a new, empty conversation.
    ///
    /// Typing `/resume` on the welcome screen makes Grok start SECOND and then
    /// leave it unused. SECOND never gets saved records, so if it stayed
    /// selected, Restart would stay unavailable while the user works in FIRST.
    /// The events and times are from a real run. The last is the `Stop` SECOND
    /// sends at exit, still without a transcript.
    #[farhelm_testtrace::test]
    async fn grok_build_restart_returns_after_resuming_from_the_welcome_screen() {
        let (h, _fixtures) = fixture_harness_with_seams(|_| {}).await;
        let work = farhelm_teststate::tempdir().unwrap();
        let cwd = work.path();
        let id = launch(&h, cwd, &install_fixture(cwd)).await;
        let first = write_grok_build_evidence(cwd, FIRST);
        let one = Some(first.as_path());
        let mut first_exit = recorded("Stop", FIRST, "2027-01-02T05:33:44.152661470+00:00", one);
        first_exit["reason"] = json!("shutdown");
        let mut empty_exit = recorded("Stop", SECOND, "2027-01-02T05:33:44.158216358+00:00", None);
        empty_exit["reason"] = json!("shutdown");
        #[rustfmt::skip]
        let events = [
            ("first starts", recorded("SessionStart", FIRST, "2027-01-02T05:32:46.699384746+00:00", None)),
            ("first prompt", recorded("UserPromptSubmit", FIRST, "2027-01-02T05:32:49.697183657+00:00", None)),
            ("first stops", recorded("Stop", FIRST, "2027-01-02T05:32:59.914909712+00:00", one)),
            ("empty second starts", recorded("SessionStart", SECOND, "2027-01-02T05:33:19.847471588+00:00", None)),
            ("prompt in resumed first", recorded("UserPromptSubmit", FIRST, "2027-01-02T05:33:29.756851505+00:00", one)),
            ("resumed first stops", recorded("Stop", FIRST, "2027-01-02T05:33:35.456408380+00:00", one)),
            ("first stops at exit", first_exit),
            ("empty second stops at exit", empty_exit),
        ];
        let first = Some(FIRST.to_owned());
        assert_eq!(
            restart_targets(&h, &id, &events).await,
            [
                ("first starts", None),
                ("first prompt", None),
                ("first stops", first.clone()),
                ("empty second starts", None),
                ("prompt in resumed first", first.clone()),
                ("resumed first stops", first.clone()),
                ("first stops at exit", first.clone()),
                ("empty second stops at exit", first),
            ]
        );
    }

    /// A prompt Grok sends by itself in a conversation the user left doesn't
    /// move Restart there. A later prompt the user types there does.
    ///
    /// The user queues a prompt behind a running turn in FIRST, types `/new`
    /// and works in SECOND. When FIRST's turn ends, Grok submits the queued
    /// prompt from the pinned process, newer than anything from SECOND and with
    /// FIRST's transcript. Only the `Stop` just before it gives it away. The
    /// events and times are from a real run up to FIRST's second `Stop`. The
    /// last prompt, the user's own return, is made up in the same shape.
    #[farhelm_testtrace::test]
    async fn grok_build_restart_ignores_a_queued_prompt_in_a_left_conversation() {
        let (h, _fixtures) = fixture_harness_with_seams(|_| {}).await;
        let work = farhelm_teststate::tempdir().unwrap();
        let cwd = work.path();
        let id = launch(&h, cwd, &install_fixture(cwd)).await;
        let first = write_grok_build_evidence(cwd, FIRST);
        let second = write_grok_build_evidence(cwd, SECOND);
        let one = Some(first.as_path());
        let two = Some(second.as_path());
        #[rustfmt::skip]
        let events = [
            ("first starts", recorded("SessionStart", FIRST, "2027-01-02T05:46:00.704531882+00:00", None)),
            ("first prompt", recorded("UserPromptSubmit", FIRST, "2027-01-02T05:46:02.250837674+00:00", None)),
            ("second starts", recorded("SessionStart", SECOND, "2027-01-02T05:46:25.890507282+00:00", None)),
            ("second prompt", recorded("UserPromptSubmit", SECOND, "2027-01-02T05:46:27.151360723+00:00", None)),
            ("second stops", recorded("Stop", SECOND, "2027-01-02T05:46:31.072865034+00:00", two)),
            ("left first stops", recorded("Stop", FIRST, "2027-01-02T05:46:52.514616468+00:00", one)),
            ("queued prompt in first", recorded("UserPromptSubmit", FIRST, "2027-01-02T05:46:53.324553679+00:00", one)),
            ("left first stops again", recorded("Stop", FIRST, "2027-01-02T05:46:58.199560718+00:00", one)),
            ("user returns to first", recorded("UserPromptSubmit", FIRST, "2027-01-02T05:47:20.000000001+00:00", one)),
        ];
        let (first, second) = (Some(FIRST.to_owned()), Some(SECOND.to_owned()));
        assert_eq!(
            restart_targets(&h, &id, &events).await,
            [
                ("first starts", None),
                ("first prompt", None),
                ("second starts", None),
                ("second prompt", None),
                ("second stops", second.clone()),
                ("left first stops", second.clone()),
                ("queued prompt in first", second.clone()),
                ("left first stops again", second),
                ("user returns to first", first),
            ]
        );
    }

    /// A `Stop` that arrives late doesn't let a queued prompt move Restart to
    /// the conversation the user left. Specified: the supervisor applies FIRST's
    /// prompt, then the start of SECOND, and only then the `Stop` from before
    /// that prompt, each in a pass of its own. FIRST still counts as busy, so the
    /// prompt Grok sends there next changes nothing. Its turn's own `Stop` ends
    /// that, and the user's return then counts.
    ///
    /// Why: reports of different kinds wait in different files, so they can be
    /// applied out of order. The late `Stop` is the newest one to arrive but
    /// says nothing about the turn that is running (R-J5WYD).
    #[farhelm_testtrace::test]
    async fn grok_build_restart_ignores_a_stop_that_arrives_after_a_later_prompt() {
        let (h, _fixtures) = fixture_harness_with_seams(|_| {}).await;
        let work = farhelm_teststate::tempdir().unwrap();
        let cwd = work.path();
        let id = launch(&h, cwd, &install_fixture(cwd)).await;
        let first = write_grok_build_evidence(cwd, FIRST);
        let second = write_grok_build_evidence(cwd, SECOND);
        let one = Some(first.as_path());
        let two = Some(second.as_path());
        let at = |event, id, second, path| {
            recorded(event, id, &format!("2027-01-02T05:46:{second}Z"), path)
        };
        let events = [
            ("first starts", at("SessionStart", FIRST, "10", one)),
            ("first prompt", at("UserPromptSubmit", FIRST, "20", one)),
            ("second starts", at("SessionStart", SECOND, "25", two)),
            ("first's late stop", at("Stop", FIRST, "19", one)),
            ("queued prompt", at("UserPromptSubmit", FIRST, "31", one)),
            ("its stop", at("Stop", FIRST, "35", one)),
            ("the user returns", at("UserPromptSubmit", FIRST, "45", one)),
        ];
        let (first, second) = (Some(FIRST.to_owned()), Some(SECOND.to_owned()));
        assert_eq!(
            restart_targets(&h, &id, &events).await,
            [
                ("first starts", first.clone()),
                ("first prompt", first.clone()),
                ("second starts", second.clone()),
                ("first's late stop", second.clone()),
                ("queued prompt", second.clone()),
                ("its stop", second),
                ("the user returns", first),
            ]
        );
    }

    /// A `Stop` without a timestamp doesn't keep Restart from following the user
    /// back to another conversation. Specified: FIRST is at rest, SECOND is
    /// selected and its `Stop` carries no time, and the next prompt in FIRST
    /// still moves Restart there.
    ///
    /// Why: Grok's timestamp is optional. The `Stop` names SECOND, so it says
    /// nothing about FIRST, whose rest must survive it (R-J5WYD).
    #[farhelm_testtrace::test]
    async fn grok_build_an_untimed_stop_leaves_other_conversations_at_rest() {
        let (h, _fixtures) = fixture_harness_with_seams(|_| {}).await;
        let work = farhelm_teststate::tempdir().unwrap();
        let cwd = work.path();
        let id = launch(&h, cwd, &install_fixture(cwd)).await;
        let first = write_grok_build_evidence(cwd, FIRST);
        let second = write_grok_build_evidence(cwd, SECOND);
        let mut untimed = recorded("Stop", SECOND, "", Some(&second));
        untimed.as_object_mut().unwrap().remove("timestamp");
        let back = recorded(
            "UserPromptSubmit",
            FIRST,
            "2026-10-01T00:00:30Z",
            Some(&first),
        );
        let events = [
            ("first starts", selection(FIRST, 1, Some(&first))),
            ("second starts", selection(SECOND, 2, Some(&second))),
            ("second stops", untimed),
            ("the user returns", back),
        ];
        let (first, second) = (Some(FIRST.to_owned()), Some(SECOND.to_owned()));
        assert_eq!(
            restart_targets(&h, &id, &events).await,
            [
                ("first starts", first.clone()),
                ("second starts", second.clone()),
                ("second stops", second),
                ("the user returns", first),
            ]
        );
    }

    /// A report that only updates which conversations are at rest isn't logged
    /// as noted when the update found no row to write.
    ///
    /// A relaunch between the report's checks and its write makes the write
    /// match nothing. The trigger skips the row instead, which the store can't
    /// tell from that. Specified: the verdict is a refusal. After a real relaunch
    /// the pickup then judges the report again instead of deleting it.
    #[farhelm_testtrace::test]
    async fn grok_build_an_unwritten_rest_is_not_reported_as_noted() {
        let (h, _fixtures) = fixture_harness_with_seams(|_| {}).await;
        let work = farhelm_teststate::tempdir().unwrap();
        let cwd = work.path();
        let id = launch(&h, cwd, &install_fixture(cwd)).await;
        let first = write_grok_build_evidence(cwd, FIRST);
        let second = write_grok_build_evidence(cwd, SECOND);
        let mut backend = Backend::attach(&h, &id, "fresh").await;
        for load in [
            selection(FIRST, 1, Some(&first)),
            selection(SECOND, 2, Some(&second)),
        ] {
            backend.report(&h, &id, load, "acked").await;
        }
        let conn = farhelm_supervisor::db::open_private_existing(
            &h.state.path().join("supervisor.db"),
            "Grok rest record",
        )
        .unwrap();
        conn.execute_batch(
            "CREATE TRIGGER rest_finds_no_row BEFORE UPDATE OF grok_at_rest ON sessions
             BEGIN SELECT RAISE(IGNORE); END;",
        )
        .unwrap();
        let stop = |second| {
            let time = format!("2026-10-01T00:00:{second}Z");
            recorded("Stop", FIRST, &time, Some(&first))
        };
        backend.report(&h, &id, stop("10"), "refused").await;
        conn.execute_batch("DROP TRIGGER rest_finds_no_row;")
            .unwrap();
        backend.report(&h, &id, stop("11"), "acked").await;
        assert_eq!(last_admission(&h, &id), Some(ReportAdmission::Noted));
    }

    /// A prompt in the same conversation that lands while Restart is stopping
    /// Grok doesn't cost the user that Restart. Specified: once the old Grok is
    /// gone, the stored time of the last selection moves on as the prompt's report
    /// would move it, and Restart still reopens the conversation.
    ///
    /// Why: Restart compares what is stored with what it read before the stop. A
    /// refusal at that point leaves the session stopped for no reason (R-8G7M0).
    /// The change is made in the database because no hook can run by then. The
    /// real interleaving is a report applied between the read and the stop.
    #[farhelm_testtrace::test]
    async fn grok_build_restart_survives_a_prompt_while_it_stops_grok() {
        let target: std::sync::Arc<std::sync::OnceLock<(std::path::PathBuf, String)>> =
            std::sync::Arc::default();
        let prompted = target.clone();
        let (h, _fixtures) = fixture_harness_with_seams(move |seams| {
            seams.faults.restart_stopped = Some(std::sync::Arc::new(move || {
                let (db, newer) = prompted.get().expect("set before the Restart");
                let conn = farhelm_supervisor::db::open_private_existing(db, "Grok selection time")
                    .unwrap();
                let changed = conn
                    .execute("UPDATE sessions SET captured_conversation = ?1", [newer])
                    .unwrap();
                assert_eq!(changed, 1);
            }));
        })
        .await;
        let work = farhelm_teststate::tempdir().unwrap();
        let cwd = work.path();
        let id = launch(&h, cwd, &install_fixture(cwd)).await;
        let transcript = write_grok_build_evidence(cwd, FIRST);
        let mut backend = Backend::attach(&h, &id, "fresh").await;
        let ready = backend
            .report(&h, &id, selection(FIRST, 1, Some(&transcript)), "acked")
            .await;
        let mut newer = grok_locator(&ready);
        let seconds = newer["selected_at"]["seconds"].as_i64().unwrap();
        newer["selected_at"]["seconds"] = json!(seconds + 1);
        let newer = format!(
            "{}{newer}",
            farhelm_proto::conversation::GROK_LOCATOR_PREFIX
        );
        target
            .set((h.state.path().join("supervisor.db"), newer))
            .unwrap();
        h.client.restart_session(&id, true).await.unwrap();
        let after = snapshot_of(&h, &id).await;
        assert_eq!(after.generation, ready.generation + 1);
        assert_eq!(resumed_conversation(&after.resume_argv), FIRST);
        assert_eq!(
            grok_locator(&after)["selected_at"]["seconds"],
            json!(seconds + 1)
        );
    }

    /// A return to an earlier conversation made while no supervisor runs is
    /// followed when one starts, although that turn's `Stop` came after it.
    ///
    /// On a Mac nothing supervises while the app is closed, and Grok runs on.
    /// The `Stop` can't select, so if it replaced the waiting prompt, Restart
    /// would reopen the conversation the user had left. What was at rest before
    /// the outage has to survive it too, or the prompt could not select.
    #[farhelm_testtrace::test]
    async fn grok_build_restart_follows_a_return_made_while_no_supervisor_runs() {
        let (h, _fixtures) = fixture_harness_with_seams(|_| {}).await;
        let work = farhelm_teststate::tempdir().unwrap();
        let cwd = work.path();
        let id = launch(&h, cwd, &install_fixture(cwd)).await;
        let first = write_grok_build_evidence(cwd, FIRST);
        let second = write_grok_build_evidence(cwd, SECOND);
        let one = Some(first.as_path());
        let two = Some(second.as_path());
        let before = restart_targets(
            &h,
            &id,
            &[
                (
                    "first stops",
                    recorded("SessionStart", FIRST, "2027-01-02T05:33:15Z", one),
                ),
                (
                    "second starts",
                    recorded("SessionStart", SECOND, "2027-01-02T05:33:35Z", two),
                ),
            ],
        )
        .await;
        assert_eq!(before[1].1.as_deref(), Some(SECOND));
        let h = during_outage(
            h,
            &id,
            &[
                recorded("UserPromptSubmit", FIRST, "2027-01-02T05:34:06Z", one),
                recorded("Stop", FIRST, "2027-01-02T05:34:11Z", one),
            ],
        )
        .await;
        let after = snapshot_of(&h, &id).await;
        let log = hook_log(&h, &id);
        assert_eq!(after.restart_offer, Resume, "{log}");
        assert_eq!(resumed_conversation(&after.resume_argv), FIRST, "{log}");
    }

    /// A queued prompt doesn't move Restart to a conversation the user left
    /// when its whole story happened while no supervisor ran.
    ///
    /// FIRST is at rest when the supervisor stops. Then come the recorded events
    /// of `grok_build_restart_ignores_a_queued_prompt_in_a_left_conversation`.
    /// Each report file keeps only its last report, so the queued prompt has
    /// replaced the one before it, and FIRST's last `Stop` the one that gives the
    /// queued prompt away. What is left looks just like the user's return.
    /// Specified: Restart stays on SECOND. Once FIRST has finished another turn,
    /// the user's next prompt there moves it. Those two carry times after the
    /// supervisor learned of the loss, since nothing from before that counts. It
    /// learns of it at the host's current time, so the recorded events are moved
    /// to just before now, with the distances they had.
    #[farhelm_testtrace::test]
    async fn grok_build_restart_ignores_a_queued_prompt_sent_while_no_supervisor_runs() {
        let (h, _fixtures) = fixture_harness_with_seams(|_| {}).await;
        let work = farhelm_teststate::tempdir().unwrap();
        let cwd = work.path();
        let id = launch(&h, cwd, &install_fixture(cwd)).await;
        let first = write_grok_build_evidence(cwd, FIRST);
        let second = write_grok_build_evidence(cwd, SECOND);
        let one = Some(first.as_path());
        let two = Some(second.as_path());
        use farhelm_supervisor::agent_kind::{format_rfc3339, now_unix};
        let minute = now_unix() - 120;
        let at = |event, id, seconds, fraction, path| {
            let whole = format_rfc3339(minute + seconds);
            let time = format!("{}.{fraction}Z", whole.trim_end_matches('Z'));
            recorded(event, id, &time, path)
        };
        let started = at("SessionStart", FIRST, 0, "704531882", one);
        let before = restart_targets(&h, &id, &[("first starts", started)]).await;
        assert_eq!(before[0].1.as_deref(), Some(FIRST));
        let missed = [
            at("UserPromptSubmit", FIRST, 2, "250837674", None),
            at("SessionStart", SECOND, 25, "890507282", None),
            at("UserPromptSubmit", SECOND, 27, "151360723", two),
            at("Stop", SECOND, 31, "072865034", two),
            at("Stop", FIRST, 52, "514616468", one),
            at("UserPromptSubmit", FIRST, 53, "324553679", one),
            at("Stop", FIRST, 58, "199560718", one),
        ];
        let h = during_outage(h, &id, &missed).await;
        // SECOND's own `Stop` was replaced too, so Restart has no path for it yet. The selection is what counts.
        let after = snapshot_of(&h, &id).await;
        let log = hook_log(&h, &id);
        assert_eq!(grok_locator(&after)["session_id"], SECOND, "{log}");

        let mut backend = Backend::attach(&h, &id, "fresh").await;
        let later =
            |event, seconds| recorded(event, FIRST, &format_rfc3339(now_unix() + seconds), one);
        let after = backend.report(&h, &id, later("Stop", 60), "acked").await;
        assert_eq!(grok_locator(&after)["session_id"], SECOND);
        let after = backend
            .report(&h, &id, later("UserPromptSubmit", 90), "acked")
            .await;
        assert_eq!(resumed_conversation(&after.resume_argv), FIRST);
    }

    /// Only the pinned process's own, unmarked prompts can return to a
    /// conversation. FIRST is at rest and its prompt is newer and carries its
    /// transcript, so only who sent it can refuse it. Specified: a prompt with a
    /// child marker, one from a process that isn't the session's backend, and
    /// one from a backend that replaces the dead pinned one each leave Restart
    /// on SECOND.
    ///
    /// Why: a subagent's or a nested Grok's prompt must never decide which
    /// conversation Restart opens. A replacement backend starts with a
    /// `SessionStart` of its own.
    #[farhelm_testtrace::test]
    async fn grok_build_only_the_pinned_process_returns_by_prompt() {
        let (h, _fixtures) = fixture_harness_with_seams(|_| {}).await;
        let work = farhelm_teststate::tempdir().unwrap();
        let cwd = work.path();
        let id = launch(&h, cwd, &install_fixture(cwd)).await;
        let first = write_grok_build_evidence(cwd, FIRST);
        let second = write_grok_build_evidence(cwd, SECOND);
        let mut backend = Backend::attach(&h, &id, "fresh").await;
        for load in [
            selection(FIRST, 1, Some(&first)),
            selection(SECOND, 2, Some(&second)),
        ] {
            backend.report(&h, &id, load, "acked").await;
        }
        let pinned = backend.pid;
        let prompt = recorded(
            "UserPromptSubmit",
            FIRST,
            "2026-10-01T00:01:00Z",
            Some(&first),
        );
        let mut child = prompt.clone();
        child["subagentType"] = json!("general-purpose");
        let after = backend.report(&h, &id, child, "bad-payload").await;
        assert_eq!(resumed_conversation(&after.resume_argv), SECOND);
        for phase in ["foreign", "replacement"] {
            backend.next(&h, phase).await;
            let after = backend.report(&h, &id, prompt.clone(), "refused").await;
            assert_eq!(resumed_conversation(&after.resume_argv), SECOND, "{phase}");
            assert_eq!(pinned_pid(&h, &id), pinned, "{phase}");
        }
    }

    /// A backend that took over the dead one's pin with a `Stop` can't return to
    /// a conversation by prompt until it has sent a `SessionStart`.
    ///
    /// A `Stop` for the selected conversation may pin its process, since a
    /// session carried over an upgrade can have no pin (R-5JY58). It doesn't show that the process has loaded another conversation
    /// for the user, so that conversation's rest must not count. Specified: after
    /// that `Stop`, one for FIRST and a prompt there are refused. After a
    /// `SessionStart` from the same process, the same two events select FIRST.
    #[farhelm_testtrace::test]
    async fn grok_build_a_pin_taken_by_a_stop_allows_no_return_by_prompt() {
        let (h, _fixtures) = fixture_harness_with_seams(|_| {}).await;
        let work = farhelm_teststate::tempdir().unwrap();
        let cwd = work.path();
        let id = launch(&h, cwd, &install_fixture(cwd)).await;
        let first = write_grok_build_evidence(cwd, FIRST);
        let second = write_grok_build_evidence(cwd, SECOND);
        let one = Some(first.as_path());
        let two = Some(second.as_path());
        let at = |event, id, second, path| {
            recorded(event, id, &format!("2026-10-01T00:{second}Z"), path)
        };
        let mut backend = Backend::attach(&h, &id, "fresh").await;
        backend
            .report(&h, &id, selection(SECOND, 2, two), "acked")
            .await;
        backend.next(&h, "foreign").await;
        backend.next(&h, "replacement").await;
        backend
            .report(&h, &id, at("Stop", SECOND, "01:00", two), "acked")
            .await;
        assert_eq!(pinned_pid(&h, &id), backend.pid, "the Stop pins");
        for (event, second) in [("Stop", "01:10"), ("UserPromptSubmit", "01:30")] {
            let after = backend
                .report(&h, &id, at(event, FIRST, second, one), "refused")
                .await;
            assert_eq!(resumed_conversation(&after.resume_argv), SECOND, "{event}");
        }

        backend
            .report(&h, &id, at("SessionStart", SECOND, "02:00", two), "acked")
            .await;
        backend
            .report(&h, &id, at("Stop", FIRST, "02:10", one), "acked")
            .await;
        let after = backend
            .report(
                &h,
                &id,
                at("UserPromptSubmit", FIRST, "02:30", one),
                "acked",
            )
            .await;
        assert_eq!(resumed_conversation(&after.resume_argv), FIRST);
    }

    /// A backend that replaces the dead one never inherits which conversations
    /// that one had at rest, even if the supervisor dies as it takes over.
    ///
    /// The trigger fails any change to that record that doesn't come with the
    /// pin, which is what dying between two writes looks like. If the pin could
    /// commit alone, trying the report again would find the old record under the
    /// new pin. Specified: after the takeover, a prompt from the new backend in
    /// FIRST, which only the old one had loaded, selects nothing.
    #[farhelm_testtrace::test]
    async fn grok_build_a_new_pin_never_keeps_the_old_processes_rest() {
        let (h, _fixtures) = fixture_harness_with_seams(|_| {}).await;
        let work = farhelm_teststate::tempdir().unwrap();
        let cwd = work.path();
        let id = launch(&h, cwd, &install_fixture(cwd)).await;
        let first = write_grok_build_evidence(cwd, FIRST);
        let second = write_grok_build_evidence(cwd, SECOND);
        let mut backend = Backend::attach(&h, &id, "fresh").await;
        for load in [
            selection(FIRST, 1, Some(&first)),
            selection(SECOND, 2, Some(&second)),
        ] {
            backend.report(&h, &id, load, "acked").await;
        }
        backend.next(&h, "foreign").await;
        backend.next(&h, "replacement").await;
        let conn = farhelm_supervisor::db::open_private_existing(
            &h.state.path().join("supervisor.db"),
            "Grok rest record",
        )
        .unwrap();
        conn.execute_batch(
            "CREATE TRIGGER rest_without_pin BEFORE UPDATE OF grok_at_rest ON sessions
             WHEN NEW.codex_report_pin IS OLD.codex_report_pin
             BEGIN SELECT RAISE(ABORT, 'the supervisor died here'); END;",
        )
        .unwrap();
        backend
            .deliver(&h, &id, &selection(SECOND, 3, Some(&second)))
            .await;
        assert_eq!(pinned_pid(&h, &id), backend.pid);
        conn.execute_batch("DROP TRIGGER rest_without_pin;")
            .unwrap();
        h.sup.reconcile_for_test().await;
        let prompt = recorded(
            "UserPromptSubmit",
            FIRST,
            "2026-10-01T00:01:00Z",
            Some(&first),
        );
        let after = backend.report(&h, &id, prompt, "acked").await;
        assert_eq!(resumed_conversation(&after.resume_argv), SECOND);
        assert_eq!(last_admission(&h, &id), Some(ReportAdmission::Noted));
    }

    /// A replacement backend has to prove whose socket it uses, even
    /// when the pinned process is gone and the replacement has a newer
    /// selection. A child marker also vetoes a well-formed selection.
    #[farhelm_testtrace::test]
    async fn grok_build_rechecks_ownership_when_the_pinned_backend_exits() {
        let (h, _fixtures) = fixture_harness_with_seams(|_| {}).await;
        let work = farhelm_teststate::tempdir().unwrap();
        let cwd = work.path();
        let id = launch(&h, cwd, &install_fixture(cwd)).await;
        let mut backend = Backend::attach(&h, &id, "fresh").await;
        let selected = backend
            .report(&h, &id, selection(FIRST, 1, None), "acked")
            .await;
        let original = backend.pid;
        assert_eq!(pinned_pid(&h, &id), original);
        let next = selection(SECOND, 2, None);
        let mut child = next.clone();
        child["subagentType"] = json!("worker");
        let rejected = backend.report(&h, &id, child, "bad-payload").await;
        assert_eq!(
            rejected.captured_conversation,
            selected.captured_conversation
        );
        backend.next(&h, "foreign").await;
        let refused = backend.report(&h, &id, next.clone(), "refused").await;
        assert_eq!(
            refused.captured_conversation,
            selected.captured_conversation
        );
        assert_eq!(pinned_pid(&h, &id), original);
        backend.next(&h, "replacement").await;
        let accepted = backend.report(&h, &id, next, "acked").await;
        assert_eq!(grok_locator(&accepted)["session_id"], SECOND);
        assert_eq!(pinned_pid(&h, &id), backend.pid);
    }

    /// A stored offer survives silent changes to the vendor files. Only
    /// Restart rechecks them. Both mismatched and missing evidence must
    /// stop Restart before teardown. Only missing evidence should notify.
    /// The missing file here is the metadata. The refusal identifies the
    /// associated transcript without claiming that it disappeared.
    #[farhelm_testtrace::test]
    async fn grok_build_rechecks_the_saved_records_before_stopping() {
        let (h, _fixtures) = fixture_harness_with_seams(|_| {}).await;
        let work = farhelm_teststate::tempdir().unwrap();
        let cwd = work.path();
        let id = launch(&h, cwd, &install_fixture(cwd)).await;
        let mut backend = Backend::attach(&h, &id, "fresh").await;
        let transcript = write_grok_build_evidence(cwd, FIRST);
        let metadata = cwd
            .join("agent-host/sessions")
            .join(FIRST)
            .join("meta.json");
        let good = std::fs::read_to_string(&metadata).unwrap();
        assert!(good.contains(FIRST));
        let load = selection(FIRST, 1, Some(&transcript));
        let pid = agent_pid(&h, &id).await;
        // The transcript alone can't establish the UUID. A mismatched
        // metadata record at admission leaves a pending selection.
        std::fs::write(&metadata, good.replace(FIRST, SECOND)).unwrap();
        let pending = backend.report(&h, &id, load.clone(), "acked").await;
        assert_eq!(grok_locator(&pending)["session_id"], FIRST);
        assert_eq!(pending.restart_offer, NotCaptured);
        for missing in [false, true] {
            std::fs::write(&metadata, &good).unwrap();
            let ready = backend.report(&h, &id, load.clone(), "acked").await;
            assert_eq!(ready.restart_offer, Resume);
            if missing {
                std::fs::remove_file(&metadata).unwrap();
            } else {
                std::fs::write(&metadata, good.replace(FIRST, SECOND)).unwrap();
            }
            h.sup.reconcile_for_test().await;
            assert_eq!(listed(&h.client, &id).await.restart_offer, Resume);
            let error = h.client.restart_session(&id, true).await.unwrap_err();
            let message = error.to_string();
            assert!(message.contains("Grok Build 2.x conversation"), "{message}");
            assert!(message.contains(transcript.to_str().unwrap()), "{message}");
            assert_eq!(message.contains("was missing"), missing, "{message}");
            assert!(message.contains("Replace in the app"), "{message}");
            let after = snapshot_of(&h, &id).await;
            assert_eq!(after.restart_offer, NotCaptured);
            assert_eq!(after.generation, ready.generation);
            assert_eq!(grok_locator(&after)["session_id"], FIRST);
            assert_eq!(
                grok_locator(&after)["selected_at"],
                grok_locator(&ready)["selected_at"]
            );
            assert_eq!(agent_pid(&h, &id).await, pid);
            assert!(!process_is_gone(pid) && !process_is_gone(backend.pid));
            let notices = listed(&h.client, &id).await.notifications;
            if missing {
                assert_eq!(notices.len(), 1, "{notices:?}");
                assert!(notices[0].text.contains("Grok Build 2.x"));
                assert!(!notices[0].resolved);
            } else {
                assert!(notices.is_empty(), "{notices:?}");
            }
        }
    }
}
