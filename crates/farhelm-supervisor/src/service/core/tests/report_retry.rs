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

    /// What the session's row holds now.
    async fn captured(&self) -> Option<String> {
        self.sup
            .store
            .session("s1")
            .await
            .expect("read the row")
            .expect("the session exists")
            .captured_conversation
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
    let grok = |id: &str, path: Option<&Path>, at: &str| {
        crate::agent_kind::grok::GrokLocator::reported(
            id.to_string(),
            path.map(|path| path.to_str().unwrap().to_string()),
            Some(at),
        )
        .expect("a well-formed Grok locator")
        .for_launch(true)
        .expect("a Grok Build locator")
        .encode()
        .expect("encode")
    };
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
                grok(PREVIOUS, None, "2026-12-01T10:00:00Z"),
                grok(REPORTED, Some(&record), "2026-12-01T11:00:00Z"),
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
            chain(case.vendor, root)
                .iter()
                .map(RecordedLink::from)
                .collect(),
        ),
        ancestry_ended: None,
    };
    hook_report::write_report(state.path(), "s1", &report).expect("drop the report");
    let waiting = Waiting {
        sup,
        entry,
        unreadable,
        record,
        _host: test_host,
        state,
    };
    assert!(waiting.report_waits(), "the premise: one report is waiting");
    waiting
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
