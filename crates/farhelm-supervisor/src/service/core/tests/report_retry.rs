//! Conversation reports whose evidence cannot be read for a moment, followed
//! through the real pickup: the drop file, admission, and the file put back or
//! removed.
//!
//! Admission's own verdicts are tested per vendor (`claude_pin`, and the Codex
//! and Grok tests in `service::core`). What only a pickup can show is that the
//! report survives on disk until the read works, and that it does not wait for
//! good (R-ARERC). A lost report has no replacement: after the last turn, no
//! other one comes.

use super::host_terminals::host_row;
use super::*;
use crate::agent_kind::report_pin::ReportPin;
use crate::hook_report::{self, HookReport, RecordedLink};
use crate::hosts::HostTerminal;
use crate::hosts::terminal::test_host::{TestHost, adopt_test_host};
use crate::procs::{ChainLink, ProcessIdentity};
use farhelm_proto::ReportVendor;
use std::sync::atomic::{AtomicBool, Ordering};

/// The process the session's stored pin names. It ran once and is gone: its
/// start token belongs to no process, whatever now has the PID. A readable
/// process table therefore releases the pin for the reporting agent, and an
/// unreadable one cannot say.
const GONE: ProcessIdentity = ProcessIdentity {
    pid: 900_100,
    start: 1,
};

/// The conversation the session holds before the report arrives.
const PREVIOUS: &str = "0d9a4f0e-7a52-4a0a-b6a5-5f8f7f0a1c01";
/// The conversation the waiting report names.
const REPORTED: &str = "7be0a3f4-9c1d-4a56-8a70-2d2f3e8d9b02";
/// A conversation the agent moves to after [`REPORTED`].
const NEXT: &str = "3c5d1e80-6f2b-4b7e-9a14-8e6c0f7a2d03";

/// One vendor's report, as its hook writes it for a session whose agent
/// moved on to [`REPORTED`].
#[derive(Debug, Clone, Copy)]
struct Case {
    vendor: ReportVendor,
    harness: LaunchHarness,
    start: &'static str,
    resume: &'static str,
    event: &'static str,
}

const CLAUDE: Case = Case {
    vendor: ReportVendor::Claude,
    harness: LaunchHarness::Claude,
    start: "claude {farhelm_args}",
    resume: "claude {farhelm_args} --resume {conversation}",
    event: "SessionStart",
};
const CODEX: Case = Case {
    vendor: ReportVendor::Codex,
    harness: LaunchHarness::Codex,
    start: "codex {farhelm_args}",
    resume: "codex {farhelm_args} resume {conversation}",
    event: "SessionStart",
};
const GROK: Case = Case {
    vendor: ReportVendor::Grok,
    harness: LaunchHarness::GrokBuild,
    start: "grok --no-leader {farhelm_args}",
    resume: "grok --no-leader {farhelm_args} --resume {conversation}",
    event: "SessionStart",
};

/// A running session with one report waiting on disk, and the switch that
/// makes the pinned process unreadable.
struct Waiting {
    sup: Arc<Supervisor>,
    entry: Arc<SessionEntry>,
    /// The agent process every report comes from, the terminal's child.
    root: ProcessIdentity,
    unreadable: Arc<AtomicBool>,
    /// The conversation file the report names, for a vendor that has one.
    record: std::path::PathBuf,
    _host: TestHost,
    state: StateDir,
}

impl Waiting {
    /// Run one pickup pass, as a file event or the ticker does.
    async fn pick_up(&self) {
        self.sup
            .apply_report_files(std::slice::from_ref(&self.entry), true)
            .await;
    }

    /// Whether the report is still in its slot for a later pass.
    fn report_waits(&self) -> bool {
        let dir = hook_report::session_dir(self.state.path(), "s1").expect("valid id");
        std::fs::read_dir(dir)
            .expect("the session's drop directory")
            .map(|entry| entry.expect("entry").file_name().into_string().unwrap())
            .any(|name| !name.starts_with('.'))
    }

    /// Leave a report of the session's agent in its slot, as its hook does.
    fn drop_report(
        &self,
        case: Case,
        conversation: String,
        transcript_path: Option<serde_json::Value>,
    ) {
        let report = HookReport {
            version: hook_report::FORMAT_VERSION,
            vendor: case.vendor,
            conversation,
            source: match (case.vendor, case.event) {
                (_, "Stop") => String::new(),
                (ReportVendor::Grok, _) => "new".to_string(),
                _ => "startup".to_string(),
            },
            transcript_path,
            hook_event_name: Some(serde_json::json!(case.event)),
            agent_id: None,
            ancestry: Some(
                chain(case.vendor, self.root)
                    .iter()
                    .map(RecordedLink::from)
                    .collect(),
            ),
            ancestry_ended: None,
        };
        hook_report::write_report(self.state.path(), "s1", &report).expect("drop the report");
        assert!(self.report_waits(), "the premise: one report is waiting");
    }

    /// The session's row.
    async fn row(&self) -> crate::store::StoredSession {
        self.sup
            .store
            .session("s1")
            .await
            .expect("read the row")
            .expect("the session exists")
    }

    /// What the session's row holds now.
    async fn captured(&self) -> Option<String> {
        self.row().await.captured_conversation
    }

    /// The verdict lines the supervisor left in the session's hook log.
    fn verdicts(&self) -> String {
        std::fs::read_to_string(super::super::hook_log_path(self.state.path(), "s1"))
            .unwrap_or_default()
    }
}

/// The recorded ancestry of a hook run by the agent at `root`, the terminal's
/// child. For Grok that is the private backend chain its admission asks for,
/// with the Grok invocation as the root.
fn chain(vendor: ReportVendor, root: ProcessIdentity) -> Vec<ChainLink> {
    let link = |pid: u32, ppid: u32, start: u64, argv: &[&str]| ChainLink {
        pid,
        ppid,
        start,
        exe: format!("/opt/test/{}", argv[0]).into_bytes(),
        argv: Some(argv.iter().map(|word| word.as_bytes().to_vec()).collect()),
        cwd: None,
    };
    const HOOK: u32 = 900_110;
    const NODE: u32 = 900_111;
    const SHELL: u32 = 900_112;
    let hook = |parent| link(HOOK, parent, 2, &["farhelm", "internal", "hook"]);
    if vendor != ReportVendor::Grok {
        return vec![hook(root.pid), link(root.pid, 1, root.start, &["agent"])];
    }
    let socket = format!("unix:///home/u/.grok/agent-host/daemon-{}.sock", root.pid);
    vec![
        hook(NODE),
        link(
            NODE,
            SHELL,
            3,
            &[
                "node",
                "--listen",
                &socket,
                "--stop-on-stdin-close",
                "--local-loop",
                "--grok-host-server",
                "x",
                "--grok-client-hooks",
            ],
        ),
        link(
            SHELL,
            root.pid,
            4,
            &["sh", "-c", "exec node", "grok-agent-host-supervisor"],
        ),
        link(root.pid, 1, root.start, &["grok", "--no-leader"]),
    ]
}

/// Start a session of `case`'s agent that holds [`PREVIOUS`] under a pin
/// naming [`GONE`], and drop a report of [`REPORTED`] from its agent.
async fn waiting_report(case: Case) -> Waiting {
    let state = StateDir::new();
    let unreadable = Arc::new(AtomicBool::new(false));
    let mut seams = SupervisorSeams::default();
    seams.faults.pin_process_fault = Some(Arc::new({
        let unreadable = Arc::clone(&unreadable);
        move |_| {
            unreadable
                .load(Ordering::SeqCst)
                .then(|| "the process table could not be read".to_string())
        }
    }));
    let sup = Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        SupervisorTimeouts::default(),
        seams,
    )
    .await
    .expect("supervisor");

    let (host, test_host): (HostTerminal, TestHost) = adopt_test_host(None).await;
    let mut row = host_row("s1", test_host.socket());
    row.launch = declared_command(case.start, case.harness, Some(case.resume));
    row.launch.validate_new().expect("a launch Farhelm accepts");
    let mut entry = entry_with(Some(host), LastOutcome::Running);
    entry.snapshot = IntegrationSnapshot::of(&row.launch);
    entry.info.launch = row.launch.clone();
    entry.info.agent_kind = entry.snapshot.kind;
    let entry = Arc::new(entry);
    sup.store.insert_session(row.clone(), None).await.unwrap();
    sup.sessions
        .lock()
        .await
        .insert("s1".into(), Arc::clone(&entry));

    // Each vendor's own spelling of the two conversations.
    let mut transcript_path = None;
    let (previous, conversation, record, version) = match case.vendor {
        ReportVendor::Codex => {
            let record = state.path().join("rollout.jsonl");
            std::fs::write(&record, codex_header(REPORTED)).expect("write the Codex record");
            transcript_path = Some(serde_json::json!(record));
            let previous = crate::agent_kind::codex::CodexLocator::reported(
                PREVIOUS.into(),
                None,
                Some(serde_json::json!("SessionStart")),
            )
            .expect("a well-formed Codex locator")
            .encode()
            .expect("encode");
            (previous, REPORTED.to_string(), record, 1)
        }
        ReportVendor::Grok => {
            let record = crate::agent_kind::grok::test_helper(state.path(), REPORTED);
            (
                grok(PREVIOUS, None, Some("2026-12-01T10:00:00Z")),
                grok(REPORTED, Some(&record), Some("2026-12-01T11:00:00Z")),
                record,
                1,
            )
        }
        _ => (
            PREVIOUS.to_string(),
            REPORTED.to_string(),
            state.path().join("unused"),
            0,
        ),
    };
    let pin = serde_json::to_string(&ReportPin {
        process: GONE,
        ancestors: vec![],
    })
    .unwrap();
    assert!(
        sup.store
            .admit_pinned_conversation(&row, None, &previous, &pin, version, None)
            .await
            .expect("store the previous conversation"),
        "the premise: the session holds the previous conversation under the pin"
    );

    let root = ProcessIdentity::read(test_host.child_pid()).expect("the running agent");
    let waiting = Waiting {
        sup,
        entry,
        root,
        unreadable,
        record,
        _host: test_host,
        state,
    };
    waiting.drop_report(case, conversation, transcript_path);
    waiting
}

/// A Grok Build report's conversation: a selection when it has a time, a turn
/// report without one.
fn grok(id: &str, path: Option<&Path>, at: Option<&str>) -> String {
    crate::agent_kind::grok::GrokLocator::reported(
        id.to_string(),
        path.map(|path| path.to_str().unwrap().to_string()),
        at,
    )
    .expect("a well-formed Grok locator")
    .for_launch(true)
    .expect("a Grok Build locator")
    .encode()
    .expect("encode")
}

/// A Codex transcript's first record for the conversation `runtime`.
fn codex_header(runtime: &str) -> String {
    let record = serde_json::json!({
        "type": "session_meta",
        "timestamp": "2026-12-01T11:00:00Z",
        "payload": {"id": runtime, "session_id": runtime, "source": "cli", "cwd": "/tmp"},
    });
    format!("{record}\n")
}

/// Change a file's permissions, the way a test makes a real read fail and
/// work again.
fn set_mode(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
}

/// A process that cannot be read for a moment must not cost the session the
/// conversation its agent moved to.
///
/// Specified, for each kind of handler (Claude's shared one with a start
/// report and with a quiet `Stop`, Codex, Grok): while the pinned process is
/// unreadable, a pass leaves the report in its slot, the stored conversation
/// alone, and no verdict; the first pass after it is readable stores the
/// reported conversation and removes the report.
#[farhelm_testtrace::test]
async fn a_report_waits_while_the_pinned_process_cannot_be_read() {
    let stop = Case {
        event: "Stop",
        ..CLAUDE
    };
    for case in [CLAUDE, stop, CODEX, GROK] {
        let waiting = waiting_report(case).await;
        let before = waiting.captured().await;
        assert!(
            before
                .as_deref()
                .is_some_and(|kept| kept.contains(PREVIOUS))
        );

        waiting.unreadable.store(true, Ordering::SeqCst);
        for _ in 0..2 {
            waiting.pick_up().await;
            assert!(waiting.report_waits(), "{case:?}: the report was dropped");
            assert_eq!(waiting.captured().await, before, "{case:?}");
            assert_eq!(waiting.verdicts(), "", "{case:?}: no verdict yet");
        }

        waiting.unreadable.store(false, Ordering::SeqCst);
        waiting.pick_up().await;
        assert!(!waiting.report_waits(), "{case:?}: the report is settled");
        let captured = waiting.captured().await.expect("a conversation");
        assert!(captured.contains(REPORTED), "{case:?}: {captured}");
        assert!(waiting.verdicts().contains("acked"), "{case:?}");
    }
}

/// A process that never becomes readable must not hold a report for good:
/// bulk Replace refuses a session while one waits.
///
/// Specified, once the window is over: a start report is refused with the
/// failed read as its reason, and a quiet `Stop` is acknowledged as ignored.
/// Both leave the slot empty and the stored conversation as it was.
#[farhelm_testtrace::test]
async fn an_unreadable_process_settles_the_report_after_the_window() {
    let stop = Case {
        event: "Stop",
        ..CLAUDE
    };
    let refusal = "the process table could not be read";
    for (case, verdict) in [
        (CLAUDE, refusal),
        (stop, "ignored"),
        (CODEX, refusal),
        (GROK, refusal),
    ] {
        let waiting = waiting_report(case).await;
        let before = waiting.captured().await;
        waiting.unreadable.store(true, Ordering::SeqCst);
        waiting.pick_up().await;
        assert!(waiting.report_waits(), "{case:?}: the premise, a retry");

        waiting.sup.expire_report_read_retries("s1");
        waiting.pick_up().await;
        assert!(!waiting.report_waits(), "{case:?}: the report still waits");
        assert_eq!(waiting.captured().await, before, "{case:?}");
        let verdicts = waiting.verdicts();
        assert!(verdicts.contains(verdict), "{case:?}: {verdicts}");
    }
}

/// The same for a Codex transcript that cannot be opened, through a real
/// failed open: the report waits, is admitted once the file opens, and is
/// refused and removed when it stays closed past the window.
#[farhelm_testtrace::test]
async fn an_unreadable_codex_transcript_is_tried_again_for_a_while() {
    for recovers in [true, false] {
        let waiting = waiting_report(CODEX).await;
        let before = waiting.captured().await;
        set_mode(&waiting.record, 0o000);
        assert!(
            std::fs::read(&waiting.record).is_err(),
            "the premise: the transcript cannot be read (not running as root)"
        );
        waiting.pick_up().await;
        assert!(waiting.report_waits(), "the report was dropped");
        assert_eq!(waiting.captured().await, before);

        if recovers {
            set_mode(&waiting.record, 0o600);
        } else {
            waiting.sup.expire_report_read_retries("s1");
        }
        waiting.pick_up().await;
        assert!(!waiting.report_waits(), "recovers={recovers}");
        if recovers {
            let captured = waiting.captured().await.expect("a conversation");
            assert!(captured.contains(REPORTED), "{captured}");
        } else {
            assert_eq!(waiting.captured().await, before);
            let verdicts = waiting.verdicts();
            assert!(
                verdicts.contains("could not be verified: opening"),
                "{verdicts}"
            );
        }
    }
}

/// Waiting is only for reads that failed. A transcript that could be read and
/// is not a Codex record says something about the report, so the first pass
/// refuses and removes it.
#[farhelm_testtrace::test]
async fn a_malformed_codex_transcript_is_refused_at_once() {
    let waiting = waiting_report(CODEX).await;
    let before = waiting.captured().await;
    std::fs::write(&waiting.record, "not a record\n").unwrap();
    waiting.pick_up().await;
    assert!(!waiting.report_waits());
    assert_eq!(waiting.captured().await, before);
    let verdicts = waiting.verdicts();
    assert!(
        verdicts.contains("malformed Codex record header"),
        "{verdicts}"
    );
}

/// Which conversation a Grok session holds, and whether Restart may resume it.
async fn grok_selection(waiting: &Waiting) -> (String, bool) {
    let captured = waiting.captured().await.expect("a conversation");
    let locator = crate::agent_kind::grok::GrokLocator::parse(&captured).expect("a Grok locator");
    (locator.session_id, locator.resumable)
}

/// How many reports the session's hook log says were admitted and stored,
/// rather than ignored or refused.
fn acknowledged(waiting: &Waiting) -> usize {
    waiting.verdicts().matches("committed gen=").count()
}

/// A Grok session that holds [`REPORTED`] ready for Restart, verified by its
/// agent's own report.
async fn ready_grok() -> Waiting {
    let waiting = waiting_report(GROK).await;
    waiting.pick_up().await;
    assert_eq!(
        grok_selection(&waiting).await,
        (REPORTED.to_string(), true),
        "the premise: Restart is ready"
    );
    assert!(!waiting.report_waits());
    waiting
}

/// Make a Grok conversation file unreadable, for real.
fn block(record: &Path) {
    set_mode(record, 0o000);
    assert!(
        std::fs::read(record).is_err(),
        "the premise: the file cannot be read (not running as root)"
    );
}

const GROK_STOP: Case = Case {
    event: "Stop",
    ..GROK
};

/// The last turn's report must not cost a verified conversation its Restart
/// because of a failed read: no other report repairs it once Grok has exited.
///
/// Specified: a `Stop` for the same conversation, with the same file or
/// without naming one, settles at once and leaves Restart ready, although the
/// file cannot be read.
#[farhelm_testtrace::test]
async fn a_failed_read_keeps_a_verified_grok_conversation_ready() {
    for names_file in [true, false] {
        let waiting = ready_grok().await;
        block(&waiting.record);
        let path = names_file.then_some(waiting.record.as_path());
        waiting.drop_report(GROK_STOP, grok(REPORTED, path, None), None);
        waiting.pick_up().await;
        assert_eq!(
            grok_selection(&waiting).await,
            (REPORTED.to_string(), true),
            "names_file={names_file}"
        );
        assert!(!waiting.report_waits(), "names_file={names_file}");
        // The row would look the same after a refusal.
        assert_eq!(
            acknowledged(&waiting),
            2,
            "names_file={names_file}: {}",
            waiting.verdicts()
        );
    }
}

/// Keeping readiness is only for a conversation whose files were proven, and
/// only while nothing says otherwise. Each case here would offer Restart
/// without a proof if it were kept.
///
/// Specified, for a session that was ready: a `Stop` that names another file
/// that cannot be read, and one on a row whose ownership was never proven,
/// store the conversation as not ready and wait for the read. A `Stop` that
/// finds the file missing or malformed stores it as not ready and settles.
#[farhelm_testtrace::test]
async fn a_grok_report_without_an_earlier_proof_is_not_ready() {
    #[derive(Debug, Clone, Copy)]
    enum Doubt {
        OtherFile,
        UnprovenOwner,
        Missing,
        Malformed,
    }
    for (doubt, waits) in [
        (Doubt::OtherFile, true),
        (Doubt::UnprovenOwner, true),
        (Doubt::Missing, false),
        (Doubt::Malformed, false),
    ] {
        let waiting = ready_grok().await;
        let mut path = waiting.record.clone();
        match doubt {
            Doubt::OtherFile => {
                path = crate::agent_kind::grok::test_helper(
                    &waiting.state.path().join("elsewhere"),
                    REPORTED,
                );
                block(&path);
            }
            Doubt::UnprovenOwner => {
                let row = waiting.row().await;
                let pin = waiting.sup.store.report_pin("s1").await.unwrap().unwrap();
                let held = row.captured_conversation.clone().unwrap();
                assert!(
                    waiting
                        .sup
                        .store
                        .admit_pinned_conversation(&row, Some(&pin), &held, &pin, 0, None)
                        .await
                        .unwrap()
                );
                block(&path);
            }
            Doubt::Missing => std::fs::remove_file(&path).unwrap(),
            Doubt::Malformed => std::fs::write(&path, "not a record\n").unwrap(),
        }
        waiting.drop_report(GROK_STOP, grok(REPORTED, Some(&path), None), None);
        waiting.pick_up().await;
        assert_eq!(
            grok_selection(&waiting).await,
            (REPORTED.to_string(), false),
            "{doubt:?}"
        );
        assert_eq!(waiting.report_waits(), waits, "{doubt:?}");
    }
}

/// A conversation whose first check could not read its files must not stay
/// without Restart for good, and must not wait for good either.
///
/// Specified: the report is stored as not ready and kept. The next pass after
/// the file is readable makes it ready. When it stays unreadable past the
/// window, the report settles and the conversation stays recorded, not ready.
/// Only the first and the last pass store and log the conversation: passes
/// can follow each other quickly, and the ones between change nothing.
#[farhelm_testtrace::test]
async fn an_unreadable_new_grok_conversation_becomes_ready_when_the_read_works() {
    let capture = farhelm_testtrace::current_capture().expect("annotated test has a trace capture");
    let recorded = || {
        let trace = capture.snapshot().expect("a complete trace");
        let recorded = |event: &&farhelm_testtrace::EventSnapshot| {
            event.fields.values().any(|text| {
                text.contains("recorded the conversation identity this session's agent reported")
            })
        };
        trace.events().iter().filter(recorded).count()
    };
    for recovers in [true, false] {
        let waiting = waiting_report(GROK).await;
        let earlier = recorded();
        block(&waiting.record);
        waiting.pick_up().await;
        let not_ready = (REPORTED.to_string(), false);
        for _ in 0..2 {
            assert_eq!(grok_selection(&waiting).await, not_ready);
            assert!(waiting.report_waits(), "the report was dropped");
            assert_eq!(waiting.verdicts(), "", "no verdict yet");
            waiting.pick_up().await;
        }
        assert_eq!(recorded(), earlier + 1, "a repeat stored the same thing");

        if recovers {
            set_mode(&waiting.record, 0o600);
        } else {
            waiting.sup.expire_report_read_retries("s1");
        }
        waiting.pick_up().await;
        assert!(!waiting.report_waits(), "recovers={recovers}");
        assert_eq!(
            grok_selection(&waiting).await,
            (REPORTED.to_string(), recovers)
        );
        assert_eq!(acknowledged(&waiting), 1, "{}", waiting.verdicts());
    }
}

/// When the session moves on, a failed read must not leave the conversation
/// it left on offer: Restart would reopen the wrong one.
///
/// Specified, with [`REPORTED`] ready: a new selection, and a correction by
/// the pinned process's recorded ancestor (also one that names the same
/// conversation), withdraw the old offer in the first pass although the new
/// files cannot be read. The report waits, and the new selection becomes
/// ready once they can. The correction notifies once, not once per pass.
#[farhelm_testtrace::test]
async fn an_unreadable_replacement_withdraws_the_old_grok_offer_at_once() {
    for (corrects, target) in [(false, NEXT), (true, NEXT), (true, REPORTED)] {
        let waiting = ready_grok().await;
        if corrects {
            // Move the pin to a nested agent that reported first. The process
            // it names now, the one every report here comes from, becomes that
            // agent's recorded ancestor.
            let row = waiting.row().await;
            let held = row.captured_conversation.clone().unwrap();
            let stored = waiting.sup.store.report_pin("s1").await.unwrap().unwrap();
            let reporter: ReportPin = serde_json::from_str(&stored).unwrap();
            let pin = serde_json::to_string(&ReportPin {
                process: GONE,
                ancestors: vec![reporter.process],
            })
            .unwrap();
            assert!(
                waiting
                    .sup
                    .store
                    .admit_pinned_conversation(&row, Some(&stored), &held, &pin, 1, None)
                    .await
                    .unwrap()
            );
        }
        let record = if target == REPORTED {
            waiting.record.clone()
        } else {
            crate::agent_kind::grok::test_helper(waiting.state.path(), target)
        };
        block(&record);
        let at = Some("2026-12-01T12:00:00Z");
        waiting.drop_report(GROK, grok(target, Some(&record), at), None);
        for _ in 0..2 {
            waiting.pick_up().await;
            assert_eq!(
                grok_selection(&waiting).await,
                (target.to_string(), false),
                "corrects={corrects} target={target}"
            );
            assert!(waiting.report_waits(), "corrects={corrects}");
        }

        set_mode(&record, 0o600);
        waiting.pick_up().await;
        assert_eq!(
            grok_selection(&waiting).await,
            (target.to_string(), true),
            "corrects={corrects} target={target}"
        );
        assert!(!waiting.report_waits(), "corrects={corrects}");
        let notes = waiting.sup.store.session_notifications("s1").await.unwrap();
        assert_eq!(notes.len(), usize::from(corrects), "{notes:?}");
    }
}
