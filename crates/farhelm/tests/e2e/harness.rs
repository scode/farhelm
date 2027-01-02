//! Shared test infrastructure for every `e2e` module: connecting a client,
//! booting a `Supervisor`, and polling for the terminal/session-list state a
//! test wants to assert on.
//!
//! Every harness creates its terminals in terminal hosts (each started from
//! the built `farhelm`), as every supervisor does, and every attachment
//! streams a grid: its screen and history arrive in a transcript as text
//! lines ([`grid_text`]), and [`SupervisorClientAttachExt::send_keys`] types
//! into it as grid `text` input.
//!
//! This is the
//! broadly shared layer — everything the pre-split file's shared preamble
//! offered — plus the private helpers those exported items depend on
//! internally (`children_of`, `proc_starttime`), so a reader never has to
//! chase a definition into `session_lifecycle` to understand a harness
//! function's own behavior. Narrowly shared helpers stay section-owned:
//! a module that grew a helper another section later needed exports it
//! directly, and the consumer imports it by name from its owner.
//!
//! Re-exports below are `pub(crate) use` rather than plain `use` so a
//! sibling module can pull the whole set into scope with a single
//! `use crate::harness::*;`, matching what the pre-split file offered
//! implicitly through shared top-of-file imports.

pub(crate) use farhelm_helm::{Detach, SupervisorClient, SupervisorError, TermEvent, TermStream};
pub(crate) use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
pub(crate) use farhelm_proto::{
    ControlMsg, ErrorKind, Frame, FrameKind, SessionInfo, SessionStatus, TerminalSelector,
    UPLOAD_ABORT_REASON_STALLED, UPLOAD_CHUNK_BYTES,
};
pub(crate) use farhelm_supervisor::launch::{spec_path_for_launch, status_path_for_spec};
pub(crate) use farhelm_supervisor::service::{
    CreateCrashSeam, CreateStage, FaultHooks, SessionSnapshot, Supervisor, SupervisorSeams,
    SupervisorTimeouts, handle_connection,
};
pub(crate) use farhelm_supervisor::store::{
    LastOutcome, Reservation, ReservationOutcome, SessionStore, StoredSession,
};
pub(crate) use std::io;
pub(crate) use std::pin::Pin;
pub(crate) use std::sync::Arc;
pub(crate) use std::sync::atomic::{AtomicBool, Ordering};
pub(crate) use std::task::{Context, Poll};
pub(crate) use std::time::Duration;
pub(crate) use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

/// Private files and kind-named entry points shared by tests that need to
/// launch a realistic Claude, Codex or Muse fixture. The directory is deliberately
/// owned by the harness so it outlives every child that uses those paths.
pub(crate) struct CaptureFixtures {
    home: farhelm_teststate::TestDir,
    bin: farhelm_teststate::TestDir,
}

impl CaptureFixtures {
    /// Private agent-home directory used by the fixture and hook process.
    pub(crate) fn home(&self) -> &std::path::Path {
        self.home.path()
    }

    /// Directory containing the kind-named fixture entry points.
    pub(crate) fn bin(&self) -> &std::path::Path {
        self.bin.path()
    }
}

/// Extract the token following a fixture marker from a terminal transcript.
/// Markers are part of the fixture contract, so tests can assert the exact
/// identity reported or resumed rather than merely observing that some output
/// appeared.
pub(crate) fn marker_value(transcript: &[u8], marker: &str) -> String {
    let text = String::from_utf8_lossy(transcript);
    let start = text
        .find(marker)
        .unwrap_or_else(|| panic!("no {marker} in transcript:\n{text}"))
        + marker.len();
    text[start..]
        .chars()
        .take_while(|c| !c.is_whitespace())
        .collect()
}

/// Read the supervisor's current durable session projection for assertions
/// that must model what a restart will reload.
pub(crate) async fn snapshot_of(h: &Harness, session_id: &str) -> SessionSnapshot {
    h.sup
        .session_snapshot(session_id)
        .await
        .expect("reading the snapshot")
        .expect("the session exists")
}

mod raw_peer;
pub(crate) use raw_peer::RawPeer;

/// The receive surface needed by the shared terminal waiters.
///
/// `TermStream` keeps its event queue private and cannot be constructed
/// outside `farhelm-helm`, so the e2e harness uses this crate-private trait to
/// run the same drain logic against scripted event sources in unit tests.
pub(crate) trait TermSource {
    /// Receive the next event, preserving the source's end-of-stream value.
    async fn recv(&mut self) -> Option<TermEvent>;

    /// Receive one event only when it is already queued for draining.
    fn try_recv(&mut self) -> Result<TermEvent, tokio::sync::mpsc::error::TryRecvError>;

    /// Whether this source's data events are grid messages rather than
    /// plain bytes, which decides how a waiter adds them to its transcript
    /// ([`append_transcript`]). Every attachment's are; plain bytes are what
    /// this file's scripted sources feed the waiters' own unit tests.
    fn is_grid(&self) -> bool {
        false
    }
}

impl TermSource for TermStream {
    async fn recv(&mut self) -> Option<TermEvent> {
        TermStream::recv(self).await
    }

    fn try_recv(&mut self) -> Result<TermEvent, tokio::sync::mpsc::error::TryRecvError> {
        TermStream::try_recv(self)
    }

    fn is_grid(&self) -> bool {
        true
    }
}

/// Add one data event's payload to a waiter's transcript: a grid message as
/// the text it carries ([`grid_text`]), and a scripted source's plain bytes
/// as they are ([`TermSource::is_grid`]).
///
/// A grid transcript holds no escape sequences, and its order is the order
/// rows were sent, not printed (see [`grid_text`]).
pub(crate) fn append_transcript(grid: bool, seen: &mut Vec<u8>, bytes: &[u8]) {
    if grid {
        seen.extend_from_slice(&grid_text(bytes));
    } else {
        seen.extend_from_slice(bytes);
    }
}

/// The text one grid message carries, as transcript lines: each screen row
/// it sends and each history line it appends, as the runs' text followed by
/// a newline (none after a history row that wraps onto the next), and
/// nothing for every other message.
///
/// A screen row arrives again each time it changes, and a scroll the
/// stream cannot send as a shift (history owed, a reset, the alternate
/// screen) sends every row again, rows printed long before included. So a
/// transcript holds a row once per version of it, in the order the stream
/// sent them: a test can find what was printed, but not count how often,
/// and text appearing after some offset does not show it was printed after
/// that point. A test that needs "after" waits for a marker unique to the
/// step. A soft-wrapped screen row still ends in a newline (changed rows
/// arrive one by one, so they cannot be joined), so a needle that crosses a
/// wrap on screen is found only in history. The transcript preserves blank
/// columns between styled runs. Trailing blanks omitted by the grid
/// protocol are absent. A message that does not decode fails the test.
pub(crate) fn grid_text(bytes: &[u8]) -> Vec<u8> {
    use farhelm_proto::grid::GridOutput;
    let mut text = String::new();
    match GridOutput::decode(bytes).expect("a grid stream sends only grid messages") {
        GridOutput::Rows { rows, .. } => {
            for row in &rows {
                text.push_str(&grid_row_text(&row.row));
                text.push('\n');
            }
        }
        GridOutput::History { rows, .. } => {
            for row in &rows {
                text.push_str(&grid_row_text(row));
                if !row.wraps {
                    text.push('\n');
                }
            }
        }
        _ => {}
    }
    text.into_bytes()
}

/// Follow the run columns to reconstruct omitted gaps, including after
/// wide characters whose UTF-8 length does not tell us their cell width.
pub(crate) fn grid_row_text(row: &farhelm_proto::grid::Row) -> String {
    let mut text = String::new();
    let mut column = 0;
    for run in &row.runs {
        text.extend(std::iter::repeat_n(
            ' ',
            u32::from(run.col).saturating_sub(column) as usize,
        ));
        text.push_str(&run.text);
        column = run.end();
    }
    text
}

/// Test-only attachment operations with an explicit initial-replay boundary.
///
/// Production attaches return one stream containing the terminal's catch-up,
/// its `ReplayComplete` marker, and later terminal events. A test that needs to
/// act on a settled terminal must consume that marker before it starts any
/// other wait: the ordinary text waiters intentionally swallow marker events.
/// The `*_live` methods make that ordering part of setup and return `(channel,
/// replay_bytes, post_marker_stream)`. `replay_bytes` contains every data byte
/// before the initial marker; `post_marker_stream` has not been read past it. A
/// `history_reset` can send history again later without a second marker, so
/// callers must not treat the returned stream as rows that were necessarily
/// produced after the attach.
///
/// The `*_at_boundary` methods are deliberately raw. They return the original
/// production result without reading its receiver, for tests whose premise is
/// the handoff itself, a refusal, or slow consumption before catch-up.
pub(crate) trait SupervisorClientAttachExt {
    /// Attach and return only after this attachment's initial replay ended.
    async fn attach_live(
        &self,
        session_id: &str,
        cols: u16,
        rows: u16,
    ) -> anyhow::Result<(u32, Vec<u8>, TermStream)>;

    /// Attach without consuming the initial replay boundary.
    async fn attach_at_boundary(
        &self,
        session_id: &str,
        cols: u16,
        rows: u16,
    ) -> anyhow::Result<(u32, TermStream)>;

    /// Attach a named terminal and return after its initial replay ended.
    async fn attach_terminal_live(
        &self,
        session_id: &str,
        cols: u16,
        rows: u16,
        terminal: TerminalSelector,
        lease: &str,
    ) -> anyhow::Result<(u32, Vec<u8>, TermStream)>;

    /// Attach a named terminal without consuming its initial replay boundary.
    async fn attach_terminal_at_boundary(
        &self,
        session_id: &str,
        cols: u16,
        rows: u16,
        terminal: TerminalSelector,
        lease: &str,
    ) -> anyhow::Result<(u32, TermStream)>;

    /// Conditionally attach without consuming its initial replay boundary.
    async fn attach_terminal_if_unowned_at_boundary(
        &self,
        session_id: &str,
        cols: u16,
        rows: u16,
        terminal: TerminalSelector,
        lease: &str,
    ) -> anyhow::Result<(u32, TermStream)>;

    /// Type `bytes` into `channel`, an attachment one of the methods above
    /// made, as `text` input messages, which the supervisor writes to the
    /// program as they are.
    ///
    /// The bytes must be UTF-8, since a grid `text` message carries a
    /// string. Input to an attachment that has ended is dropped without a
    /// word.
    async fn send_keys(&self, channel: u32, bytes: Vec<u8>);
}

/// The common timeout for a harness attach to receive its initial marker.
///
/// This is setup budget rather than an assertion-specific deadline. Keeping it
/// here prevents a test from accidentally making its readiness boundary more
/// fragile than its actual behavior under test.
const ATTACH_LIVE_REPLAY_BUDGET_SECS: u64 = 30;

impl SupervisorClientAttachExt for SupervisorClient {
    async fn attach_live(
        &self,
        session_id: &str,
        cols: u16,
        rows: u16,
    ) -> anyhow::Result<(u32, Vec<u8>, TermStream)> {
        let (channel, mut stream) = self.attach_at_boundary(session_id, cols, rows).await?;
        let mut replay = Vec::new();
        wait_for_replay_complete(&mut stream, &mut replay, ATTACH_LIVE_REPLAY_BUDGET_SECS).await;
        Ok((channel, replay, stream))
    }

    async fn attach_at_boundary(
        &self,
        session_id: &str,
        cols: u16,
        rows: u16,
    ) -> anyhow::Result<(u32, TermStream)> {
        self.attach_terminal_at_boundary(session_id, cols, rows, TerminalSelector::default(), "")
            .await
    }

    async fn attach_terminal_live(
        &self,
        session_id: &str,
        cols: u16,
        rows: u16,
        terminal: TerminalSelector,
        lease: &str,
    ) -> anyhow::Result<(u32, Vec<u8>, TermStream)> {
        let (channel, mut stream) = self
            .attach_terminal_at_boundary(session_id, cols, rows, terminal, lease)
            .await?;
        let mut replay = Vec::new();
        wait_for_replay_complete(&mut stream, &mut replay, ATTACH_LIVE_REPLAY_BUDGET_SECS).await;
        Ok((channel, replay, stream))
    }

    async fn attach_terminal_at_boundary(
        &self,
        session_id: &str,
        cols: u16,
        rows: u16,
        terminal: TerminalSelector,
        lease: &str,
    ) -> anyhow::Result<(u32, TermStream)> {
        self.attach_terminal(session_id, cols, rows, terminal, lease)
            .await
    }

    async fn attach_terminal_if_unowned_at_boundary(
        &self,
        session_id: &str,
        cols: u16,
        rows: u16,
        terminal: TerminalSelector,
        lease: &str,
    ) -> anyhow::Result<(u32, TermStream)> {
        self.attach_terminal_if_unowned(session_id, cols, rows, terminal, lease)
            .await
    }

    async fn send_keys(&self, channel: u32, bytes: Vec<u8>) {
        let text = String::from_utf8(bytes).expect("typing into a grid attachment takes UTF-8");
        // Each piece holds at most the protocol's text bound, and is cut
        // smaller while its encoding is over a grid input message's bound:
        // JSON writes a control byte as six, so a piece of control bytes
        // that fits the text bound can still be too large a message.
        let mut rest = text.as_str();
        while !rest.is_empty() {
            let mut end = rest
                .len()
                .min(farhelm_proto::grid::GRID_MAX_TEXT_INPUT_BYTES);
            let message = loop {
                while !rest.is_char_boundary(end) {
                    end -= 1;
                }
                let message = farhelm_proto::grid::GridInput::Text {
                    data: rest[..end].to_string(),
                }
                .encode();
                match message {
                    Ok(message) if message.len() <= farhelm_proto::grid::GRID_MAX_INPUT_MESSAGE => {
                        break message;
                    }
                    _ if end > 1 => end /= 2,
                    other => panic!("one character cannot be typed as a grid message: {other:?}"),
                }
            };
            // The only refusal left is an attachment that has ended, whose
            // input is dropped.
            if self.send_grid_input(channel, message).await.is_err() {
                return;
            }
            rest = &rest[end..];
        }
    }
}

/// Terminal width used wherever a test reads the fake agent's argv marker.
///
/// Far wider than the suite's usual 80 because the marker carries two
/// absolute tempdir paths plus injected settings JSON. Codex's injected
/// SessionStart and Stop hooks each name the absolute path of the `farhelm`
/// binary under test, so the line grows with the checkout's path length: 500
/// columns fit a 33-character checkout path but not a 43-character one, which
/// is why the bound is set well above any line measured so far. A terminal
/// narrower than the line wraps it, and a replayed wrap comes back as a real
/// newline; callers therefore fail loudly through [`argv_marker`] if this
/// bound stops being sufficient.
pub(crate) const WIDE_COLS: u16 = 1000;

/// Terminal height; nothing here depends on it.
pub(crate) const ROWS: u16 = 24;

/// The marker the record-writing fixtures echo their own argv under.
pub(crate) const ARGV_MARKER: &str = "FAKE-AGENT ARGV:";

/// Extract the argv the fixture echoed on its most recent launch.
///
/// The LAST occurrence matters because a reattach after a relaunch replays
/// earlier generations too, and the first marker would answer for the wrong
/// generation. The width assertion is not paranoia: a wrapped line comes
/// back from replay as a genuine newline, so without it this would silently
/// return a prefix of the argv and every injection assertion would fail with
/// the flag simply missing. Failing on the width names the fix: raise
/// [`WIDE_COLS`].
///
/// The marker's own width counts toward the bound. The fixture prints it at
/// column zero and the argv follows on the same row, so measuring only the
/// argv would accept a line that had already wrapped by exactly the marker's
/// length.
///
/// The normalizer trims trailing blanks BEFORE the bound is applied. When
/// the fixture wins the race against the test's attach, the marker line
/// arrives through the attach snapshot rather than live, and a snapshot row
/// is padded with spaces out to the full terminal width — a 484-character "line"
/// for a 245-character argv in a 500-column terminal. That padding is not
/// wrapping: a row that really wrapped is full of argv characters to its last
/// column, so the trimmed length still trips the bound for the case it exists
/// to catch. The untrimmed check failed the 0.3.0-rc.1 release gate on exactly
/// this snapshot shape.
pub(crate) fn argv_marker(transcript: &[u8]) -> String {
    let text = normalize_terminal_text(transcript);
    let start = text
        .rfind(ARGV_MARKER)
        .unwrap_or_else(|| panic!("no {ARGV_MARKER} in transcript:\n{text}"))
        + ARGV_MARKER.len();
    let line = text[start..]
        .lines()
        .next()
        .expect("a marker is followed by at least a line ending")
        .to_string();
    assert!(
        ARGV_MARKER.chars().count() + line.chars().count() < WIDE_COLS as usize,
        "the argv line filled the terminal and may have wrapped; raise WIDE_COLS: {line}"
    );
    line
}

/// The built farhelm binary: the launch shim and hooks sessions run, exactly
/// as production ships it.
pub(crate) fn farhelm_bin() -> &'static str {
    env!("CARGO_BIN_EXE_farhelm")
}

/// The `farhelm-fixtures` binary: the fake agent, the state sweep and the
/// other stand-in programs, which are not part of the shipped product.
///
/// Another package's binary, so Cargo gives integration tests no path to
/// it. It is found beside [`farhelm_bin`] instead, in the same target
/// directory: `.config/nextest.toml` builds it before any e2e test runs, and
/// a plain `cargo build` builds it as a default member. A missing binary
/// panics with that remedy rather than failing some later spawn obscurely.
pub(crate) fn fixtures_bin() -> &'static str {
    static PATH: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    PATH.get_or_init(|| {
        let path = std::path::Path::new(farhelm_bin()).with_file_name("farhelm-fixtures");
        assert!(
            path.is_file(),
            "{} is missing; build it with `cargo build -p farhelm-fixtures` (nextest does this \
             before e2e tests through .config/nextest.toml)",
            path.display()
        );
        path.to_str().expect("a UTF-8 target directory").to_string()
    })
}

/// Run a readiness command without blocking the test runtime or abandoning its child.
///
/// These tests use the real monotonic clock. Passing the absolute deadline into
/// the blocking worker includes queue delay in the execution budget; the shared
/// runner additionally reserves one second to clean up the direct child. The
/// worker retains child ownership even if the async caller is cancelled.
/// `None` means its execution budget expired before spawn; the caller still
/// owns the readiness context needed to explain that failure.
pub(crate) async fn command_output_before_deadline(
    command: std::process::Command,
    deadline: tokio::time::Instant,
) -> Option<std::process::Output> {
    tokio::task::spawn_blocking(move || {
        crate::cli_support::output_before_deadline(command, deadline.into_std())
    })
    .await
    .expect("readiness command worker")
}

/// A queued probe whose budget is gone must report expiry without starting a child.
/// The marker distinguishes refusal before spawn from launching a command and
/// merely discarding its output, which could still mutate the fixture after expiry.
#[farhelm_testtrace::test]
async fn an_expired_readiness_command_never_starts_its_child() {
    let state = farhelm_teststate::tempdir().expect("test state");
    let marker = state.path().join("command-started");
    let mut command = std::process::Command::new("touch");
    command.arg(&marker);
    let output = command_output_before_deadline(command, tokio::time::Instant::now()).await;
    assert!(
        output.is_none(),
        "expired probe must return its deadline outcome"
    );
    assert!(!marker.exists(), "expired probe must not start its child");
}

/// Wait until a supervisor on `state_dir` can be DIALLED, for tests that
/// drive `serve()` directly (or run a supervisor as a real child process)
/// rather than using an in-process duplex pipe.
///
/// What a successful dial proves is exactly that a listening socket is
/// bound at that path — no more. It does not prove the supervisor has
/// accepted the connection (the kernel completes the handshake into the
/// listen backlog on its own), and it certainly does not prove startup
/// reconciliation has run, since `serve()` binds before it reconciles. A
/// test that needs either of those must still prove it with a completed
/// REQUEST; the attachment-sweep test does exactly that.
///
/// A dial is nonetheless the right thing to poll for, because the SOCKET
/// FILE is not. The file is wrong in both directions: `serve()` creates it
/// before it is listening on it, and — the case that made this a real bug
/// rather than a theoretical one — a `SIGKILL`ed supervisor leaves its
/// socket file behind, so a test waiting for a REPLACEMENT supervisor's
/// socket is satisfied instantly by the dead one's leftovers and proceeds
/// to race a process that has not bound anything yet. A dial against that
/// stale file is refused, which is the distinction the file cannot make.
///
/// The budget matches the rest of this suite's waits (20s) rather than the
/// 5s the file-existence version used: spawning a supervisor process,
/// opening its store, and binding is not a sub-second operation on a
/// loaded machine, and a wait four times tighter than every sibling is a
/// flake source of its own.
///
/// On top of those 20 s comes the startup reclaim of orphaned terminal
/// hosts' whole budget ([`farhelm_supervisor::service::ORPHAN_RECLAIM_BUDGET`]),
/// since `serve()` runs that reclaim before it binds: a test that leaves the
/// reclaim slow work (a wedged or stopped host, an interrupted start) must
/// not read a reclaim within its bound as a supervisor that never listened.
pub(crate) async fn wait_for_supervisor_ready(state_dir: &std::path::Path) {
    let deadline = tokio::time::Instant::now()
        + Duration::from_secs(20)
        + farhelm_supervisor::service::ORPHAN_RECLAIM_BUDGET;
    loop {
        match farhelm_supervisor::service::connect(state_dir).await {
            // Dropped immediately: this connection is the probe, not a
            // client. The supervisor sees a peer that hangs up before
            // saying hello, which it is already required to survive.
            Ok(_stream) => return,
            Err(e) => {
                assert!(
                    tokio::time::Instant::now() < deadline,
                    "nothing was listening on {}'s supervisor socket: {e:#}",
                    state_dir.display()
                );
                // sleep-ok: retry the named socket-listening boundary while the supervisor binds and starts accepting peers.
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        }
    }
}

/// An agent invocation string running the fixtures binary with `args`:
/// `fixture_cmd("fake-agent --script basic")` is the agent an e2e session
/// usually runs.
///
/// The path is quoted because the supervisor parses invocations with
/// shell-words; without it a checkout under a path with spaces would
/// fragment the argv and fail every test confusingly.
pub(crate) fn fixture_cmd(args: &str) -> String {
    format!("{} {args}", shell_words::quote(fixtures_bin()))
}

/// Caps harnesses inside one process; nextest's shared budget lives in `.config/nextest.toml`.
///
/// The maintained runner starts a process per test, so this semaphore cannot
/// coordinate those processes. Retain it for explicit libtest diagnosis and
/// tests that construct multiple harnesses: each harness owns its terminals,
/// shell, and agent. Callers must never treat this permit as proof that another
/// nextest test is idle; runner groups and slot reservations establish that.
pub(crate) static SLOTS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(4);

// ---------------------------------------------------------------
// The REAL-STACK fixtures: separate `farhelm` supervisor processes, a
// helm on a loopback port, and HTTP.
//
// Everything above this banner drives an in-process `Supervisor` over a
// duplex pipe, which is the right shape for almost everything: it is fast,
// it is deterministic, and it still runs real terminals. What it
// cannot show is that the SHIPPED pieces assemble themselves correctly —
// which flags the binary parses, which pieces each startup wires together.
// The helpers below stand up the product's own supervisor processes, and a
// helm through the helm library's embedded entry, the one the desktop app
// starts its helm with (inside this test process, as the app runs it
// inside its own), but without the app's link opener, Downloads or payload
// directory. They serve the handful of tests whose subject is exactly
// that, and live here rather than in one of those modules because more
// than one needs them.
// ---------------------------------------------------------------

/// How long a real-stack test waits for a multi-process stack to reach a
/// state.
///
/// Generous rather than tight: supervisors, terminal hosts, an ssh handshake
/// and a helm all have to come up, and on a loaded runner that is genuinely
/// slow. The failure this bound reports — "it never got there" — is not
/// diagnosed any better by a shorter wait.
pub(crate) const REAL_STACK_SETTLE: Duration = Duration::from_secs(90);

/// One running supervisor process plus everything that must die with it.
///
/// Field order is drop order and is load-bearing: the process first, then
/// the directory holding its sockets. The directory is also the terminal
/// hosts' guard: a host outlives the supervisor that started it, and the
/// `TestDir`'s drop ends every host with a socket in it before removing it,
/// keeping it for the sweep when it cannot confirm they ended
/// (`terminal_host_cleanup` pins this).
///
/// The child needs no guard of its own — every process here is spawned with
/// `kill_on_drop(true)`, so dropping the `Child` is what kills it, and a
/// wrapper would only restate that. Which matters for the same reason the
/// order does: a test that fails an assertion never reaches an explicit
/// teardown, and a leaked process holding a socket or a terminal host is
/// exactly the debris that makes the NEXT run fail for an unrelated reason.
pub(crate) struct SupervisorProcess {
    _child: tokio::process::Child,
    pub(crate) state: farhelm_teststate::TestDir,
}

/// Start a real `farhelm supervisor run` on a fresh state directory and
/// wait for its socket path to appear.
///
/// The command every shipped launch runs, except that its launches get no
/// systemd scopes (see [`NO_SCOPES`]), so its sessions run in terminal hosts.
///
/// This establishes that startup has published the path, not that a peer
/// can connect or that later initialization is finished. Call
/// [`wait_for_supervisor_ready`] before an action that requires an
/// accepting socket; a helm started earlier may still be retrying.
pub(crate) async fn supervisor_process() -> SupervisorProcess {
    let state = farhelm_teststate::tempdir().expect("supervisor state dir");
    supervisor_process_on_state(state, std::iter::empty()).await
}

/// [`supervisor_process`] with `env` applied to the CHILD's environment
/// before spawn.
///
/// Every other real-stack fixture builds a [`SupervisorStartup`] directly
/// in Rust, which is the right shape for almost everything — but it never
/// exercises `main.rs`'s own `std::env::var` reads for
/// `FARHELM_AGENT_HOOKS`/`FARHELM_AGENT_INSTRUCTIONS` at all, since those
/// reads live in the CLI arm and a struct built by hand skips over them
/// entirely. Tests that need exactly that arm exercised, env var and
/// non-UTF-8 fallback included, set an environment variable on a spawned
/// `farhelm` process rather than mutating this test process's own — the two
/// are never confused, because `Command::env` only ever reaches the CHILD.
pub(crate) async fn supervisor_process_with_env(
    env: impl IntoIterator<Item = (&'static str, std::ffi::OsString)>,
) -> SupervisorProcess {
    let state = farhelm_teststate::tempdir().expect("supervisor state dir");
    spawn_supervisor_process(state, env, std::iter::empty()).await
}

/// [`supervisor_process_with_env`], after removing named inherited
/// variables .
pub(crate) async fn supervisor_process_with_env_removed(
    env: impl IntoIterator<Item = (&'static str, std::ffi::OsString)>,
    removed: impl IntoIterator<Item = std::ffi::OsString>,
) -> SupervisorProcess {
    let state = farhelm_teststate::tempdir().expect("supervisor state dir");
    spawn_supervisor_process(state, env, removed).await
}

/// [`supervisor_process`], on a caller-prepared state directory.
///
/// Exists for tests that must plant on-disk state (an older build's
/// leftovers, say) BEFORE the supervisor's own startup sequence runs over
/// it — the in-process [`harness`] cannot serve them, because it wires its
/// client straight into `handle_connection` and never runs `serve`, which
/// is where the startup sweeps live. This spawns the real
/// `supervisor run` CLI, so what runs over the planted state is the
/// production startup path, except that its launches get no systemd scopes
/// (see [`NO_SCOPES`]).
pub(crate) async fn supervisor_process_on_state(
    state: farhelm_teststate::TestDir,
    env: impl IntoIterator<Item = (&'static str, std::ffi::OsString)>,
) -> SupervisorProcess {
    spawn_supervisor_process(state, env, std::iter::empty()).await
}

/// The variable that makes a debug-build `farhelm supervisor run` launch
/// without systemd scopes when it is `1` (R-S4XJZ).
///
/// Every supervisor process these fixtures start gets it, for the reason
/// [`scopeless_seams`] gives for the supervisors inside the test process. A
/// test about scopes on a real supervisor process passes `0` instead, as
/// `the_scope_opt_out_reaches_a_real_supervisor_process` does.
pub(crate) const NO_SCOPES: &str = "FARHELM_TEST_NO_SCOPES";

/// Shared spawn path for every real-process supervisor fixture: the scope
/// opt-out ([`NO_SCOPES`]), then removals, then explicit fixture values, so
/// test-owned configuration wins without changing the test process's
/// environment or runtime substrate.
async fn spawn_supervisor_process(
    state: farhelm_teststate::TestDir,
    env: impl IntoIterator<Item = (&'static str, std::ffi::OsString)>,
    removed: impl IntoIterator<Item = std::ffi::OsString>,
) -> SupervisorProcess {
    let mut command = tokio::process::Command::new(farhelm_bin());
    command
        .args(["supervisor", "run", "--state-dir"])
        .arg(state.path())
        .env(NO_SCOPES, "1");
    isolate_codex_home(&mut command, state.path());
    for key in removed {
        command.env_remove(key);
    }
    for (key, value) in env {
        command.env(key, value);
    }
    let child = command
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .expect("spawn supervisor");
    let socket = state.path().join("supervisor.sock");
    // Preserve this fixture's path-created boundary. Callers that need an
    // accepting peer establish that separately with wait_for_supervisor_ready.
    wait_for_file(&socket, REAL_STACK_SETTLE.as_secs()).await;
    SupervisorProcess {
        _child: child,
        state,
    }
}

/// A helm running inside this test process through the helm library's
/// embedded entry (`farhelm_helm::run_embedded`), the one the desktop app
/// starts its helm with, and the credential it handed back at readiness.
///
/// It is not the desktop app's helm in full: it gets no link opener, no
/// Downloads and no payload directory unless a test sets one (a real opener
/// would launch a browser), and none of the app's own startup around the
/// helm (its app lock, its supervisor start, its helm monitor).
///
/// The helm owns its runtime on a named thread of its own, as in the desktop
/// app, so it never depends on the test's runtime being polled. Stopping it
/// is the orderly stop the desktop performs (the shutdown signal, then the
/// thread's return), which also releases the helm's claim on the state
/// directory. Nothing here can kill it abruptly the way the separate helm
/// process these tests ran before could be killed.
///
/// Dropping it stops it the same way and waits for that, bounded by
/// [`REAL_STACK_SETTLE`], so a test that never calls [`Self::stop`] still
/// has no helm talking to its supervisors while their fixtures drop. During
/// a panic the wait still happens but its outcome is not asserted, since a
/// second panic would abort the test process and lose the first.
///
/// NOTE: the helm takes its own executable as the local `farhelm` for a
/// probe of the local host (`std::env::current_exe()`), and here that is
/// this e2e test binary, which refuses `internal stdio`. Nothing in the
/// suite probes the local row; a test that needs that probe cannot use this
/// helm as it is.
pub(crate) struct EmbeddedHelm {
    /// `http://<addr>`, derived from [`Self::addr`] once at start, for
    /// building request URLs.
    pub(crate) base: String,
    /// The device credential the helm minted for its owner, the one the
    /// desktop's GUI presents. Also needed raw (not only as a configured
    /// [`reqwest::Client`]) because the WebSocket routes carry it in
    /// `Sec-WebSocket-Protocol`, which no client default header can supply.
    pub(crate) secret: String,
    addr: std::net::SocketAddr,
    running: Option<RunningHelm>,
}

/// The parts of an [`EmbeddedHelm`] that stop it: the shutdown signal, a
/// channel that closes once the helm's thread has returned, and the thread.
///
/// Signalling and waiting are separate steps so that an async caller can
/// signal before its first await: a stop whose future is dropped part way
/// has then still told the helm to stop, and leaves only the wait undone.
///
/// The `done` channel exists so the wait for the thread can be bounded: a
/// `JoinHandle` has no timed join, and polling `is_finished` would need a
/// sleep loop.
struct RunningHelm {
    shutdown: Option<tokio::sync::oneshot::Sender<()>>,
    done: std::sync::mpsc::Receiver<()>,
    thread: std::thread::JoinHandle<anyhow::Result<()>>,
}

impl RunningHelm {
    /// Tell the helm to stop. A send fails only when the helm already
    /// returned by itself, and the wait reports what it returned.
    fn signal(&mut self) {
        if let Some(shutdown) = self.shutdown.take() {
            let _ = shutdown.send(());
        }
    }

    /// Signal the helm (if not yet) and wait for its thread, at most
    /// [`REAL_STACK_SETTLE`], returning what the helm returned. Blocking:
    /// the thread returns only after the helm's runtime has drained and its
    /// state-directory claim is released.
    fn stop_blocking(mut self) -> anyhow::Result<()> {
        self.signal();
        match self.done.recv_timeout(REAL_STACK_SETTLE) {
            // Nothing is ever sent on `done`: its sender dropping as the
            // thread returns is the signal, which reads as a disconnect.
            Ok(()) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {}
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                anyhow::bail!("the helm did not stop within {REAL_STACK_SETTLE:?}")
            }
        }
        match self.thread.join() {
            Ok(result) => result,
            Err(payload) => {
                let message = payload
                    .downcast_ref::<&str>()
                    .map(|text| text.to_string())
                    .or_else(|| payload.downcast_ref::<String>().cloned())
                    .unwrap_or_else(|| "a non-text panic payload".to_string());
                anyhow::bail!("the helm's thread panicked: {message}")
            }
        }
    }
}

impl EmbeddedHelm {
    /// The loopback address the helm bound, for the clients that cannot use
    /// an HTTP library: the WebSocket upgrades.
    pub(crate) fn addr(&self) -> std::net::SocketAddr {
        self.addr
    }

    /// An HTTP client carrying this helm's credential on every request.
    pub(crate) fn client(&self) -> reqwest::Client {
        client_with_secret(&self.secret)
    }

    /// Stop this helm and wait until it is gone, failing the test if it does
    /// not stop cleanly in time.
    ///
    /// A restart test needs this boundary: the old helm must have released
    /// the state directory before the replacement claims it and opens its
    /// database. Consuming `self` also keeps callers from holding on to a
    /// stale address or credential.
    ///
    /// The shutdown signal goes out before the first await, so if this
    /// future is dropped (a scenario timeout, say) the helm still stops; only
    /// the wait for it is left undone.
    pub(crate) async fn stop(mut self) {
        let mut running = self.running.take().expect("the helm is running");
        running.signal();
        tokio::task::spawn_blocking(move || running.stop_blocking())
            .await
            .expect("the helm's stop task did not panic")
            .expect("the helm stopped cleanly");
    }
}

impl Drop for EmbeddedHelm {
    fn drop(&mut self) {
        if let Some(running) = self.running.take() {
            let stopped = running.stop_blocking();
            if !std::thread::panicking() {
                stopped.expect("the helm stopped cleanly when its fixture dropped");
            }
        }
    }
}

/// The arguments [`start_helm`] runs a helm with: port 0 (the kernel picks a
/// free one, as it does for the desktop app), `state_dir`, and nothing else.
///
/// A test that needs the payload directory or the backstop poll interval
/// sets that field on the returned struct and calls [`start_helm_with`].
///
/// The state directory is a LOCAL supervisor's, deliberately. The local
/// row is reached through whatever listens in the helm's own state
/// directory, so sharing one directory is not a shortcut — it is the
/// production arrangement, the one where helm.db and `supervisor.sock` are
/// siblings and the local host needs no registering at all.
pub(crate) fn helm_args(state_dir: &std::path::Path) -> farhelm_helm::HelmArgs {
    farhelm_helm::HelmArgs {
        port: 0,
        state_dir: state_dir.to_path_buf(),
        devbuild: false,
        desktop_login_path_available: None,
        ssh_askpass_program: None,
        ensure_hosts: None,
        payload_dir: None,
        announcements_path: None,
        check_announcements: false,
        backstop_refresh_secs: None,
    }
}

/// Start a helm in this process on an ephemeral port, against a state
/// directory somebody else owns. [`EmbeddedHelm`] says how it runs and
/// stops.
///
/// Port 0 rather than picking a port and hoping: this suite runs
/// concurrently with itself and with whatever else is on the machine, and a
/// hardcoded port is a flake waiting for a second worktree.
pub(crate) async fn start_helm(state_dir: &std::path::Path) -> EmbeddedHelm {
    start_helm_with(helm_args(state_dir)).await
}

/// [`start_helm`] with the caller's own [`helm_args`], failing the test if
/// the helm does not become ready within [`REAL_STACK_SETTLE`].
pub(crate) async fn start_helm_with(args: farhelm_helm::HelmArgs) -> EmbeddedHelm {
    try_start_helm(args, REAL_STACK_SETTLE)
        .await
        .unwrap_or_else(|error| panic!("the helm did not start: {error:#}"))
}

/// Start a helm with `args` and wait up to `ready_within` for its readiness,
/// or return the error it returned before becoming ready. A helm still not
/// ready by then fails the test.
///
/// The wait blocks a thread of the blocking pool, so `ready_within` is also
/// how long a caller that drops this future (its own timeout, say) keeps the
/// test runtime's shutdown waiting. The helm itself still stops in that
/// case: its shutdown sender drops with the future.
///
/// `HelmArgs::state_dir` has no default, so a test helm can never fall
/// back to the user's real state directory, where a development build could
/// open and migrate the live install's helm.db.
pub(crate) async fn try_start_helm(
    args: farhelm_helm::HelmArgs,
    ready_within: Duration,
) -> anyhow::Result<EmbeddedHelm> {
    let (ready_tx, ready_rx) = std::sync::mpsc::channel();
    let (shutdown, shutdown_rx) = tokio::sync::oneshot::channel();
    let (done_tx, done) = std::sync::mpsc::channel::<()>();
    let thread = std::thread::Builder::new()
        .name("e2e-embedded-helm".into())
        .spawn(move || {
            let _done = done_tx;
            farhelm_helm::run_embedded(args, None, None, ready_tx, shutdown_rx)
        })
        .expect("spawn the helm's thread");
    let running = RunningHelm {
        shutdown: Some(shutdown),
        done,
        thread,
    };
    // Blocking waits run off the test's runtime, which stays free to drive
    // whatever else the test has in flight.
    let ready = tokio::task::spawn_blocking(move || ready_rx.recv_timeout(ready_within))
        .await
        .expect("the readiness wait did not panic");
    match ready {
        Ok(ready) => Ok(EmbeddedHelm {
            base: format!("http://{}", ready.addr),
            secret: ready.native_device_secret,
            addr: ready.addr,
            running: Some(running),
        }),
        // The helm dropped its readiness sender without sending: it returned
        // before becoming ready, and its thread holds the reason.
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
            let stopped = tokio::task::spawn_blocking(move || running.stop_blocking())
                .await
                .expect("the helm's stop task did not panic");
            Err(stopped
                .err()
                .unwrap_or_else(|| anyhow::anyhow!("the helm returned Ok before becoming ready")))
        }
        // `running` drops with this panic, and its shutdown sender with it,
        // which tells the helm to stop once it reaches serving.
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
            panic!("the helm did not become ready within {ready_within:?}")
        }
    }
}

/// Register this machine, reached over the user's own `ssh localhost`, as an
/// ssh host of `helm`, with the supervisor whose state directory is
/// `remote_state`, and return the new host's id.
///
/// Through the helm's own `POST /api/hosts`, so the running helm writes the
/// row and starts its connection actor at once. The host stays in helm.db,
/// so a helm restarted on the same state directory keeps it without
/// registering it again.
///
/// The remote `farhelm` is the built one, and the isolated state directory
/// keeps a test that says "remote" from ever touching the developer's real
/// `~/.local/state/farhelm`.
pub(crate) async fn register_self_ssh_host(
    helm: &EmbeddedHelm,
    remote_state: &std::path::Path,
) -> i64 {
    let (status, body) = post(
        &helm.client(),
        &format!("{}/api/hosts", helm.base),
        serde_json::json!({
            "ssh": "localhost",
            "remote_farhelm": farhelm_bin(),
            "remote_state_dir": remote_state.to_string_lossy(),
        }),
    )
    .await;
    assert!(status.is_success(), "registering ssh localhost: {body}");
    let host: serde_json::Value = serde_json::from_str(&body).expect("the host view is JSON");
    host["id"].as_i64().expect("the host view names its id")
}

/// An HTTP client carrying `secret` on every request.
pub(crate) fn client_with_secret(secret: &str) -> reqwest::Client {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        reqwest::header::AUTHORIZATION,
        reqwest::header::HeaderValue::from_str(&format!("Bearer {secret}"))
            .expect("the device secret is an Authorization value"),
    );
    reqwest::Client::builder()
        .default_headers(headers)
        .build()
        .expect("build authenticated client")
}

/// GET a JSON body from the helm, failing the test on a non-2xx.
pub(crate) async fn get_json(client: &reqwest::Client, url: &str) -> serde_json::Value {
    let response = client.get(url).send().await.expect("GET reached the helm");
    let status = response.status();
    let body = response.text().await.expect("read body");
    assert!(status.is_success(), "GET {url} answered {status}: {body}");
    serde_json::from_str(&body)
        .unwrap_or_else(|e| panic!("GET {url} body is not JSON ({e}): {body}"))
}

/// POST a JSON body to the helm, returning the status and the body text —
/// both, because a refusal's body is prose and is half of what this stack
/// promises about refusals.
pub(crate) async fn post(
    client: &reqwest::Client,
    url: &str,
    body: serde_json::Value,
) -> (reqwest::StatusCode, String) {
    let response = client
        .post(url)
        .json(&body)
        .send()
        .await
        .expect("POST reached the helm");
    let status = response.status();
    (status, response.text().await.expect("read body"))
}

pub(crate) struct Harness {
    pub(crate) client: Arc<SupervisorClient>,
    /// Shared so tests can open additional connections to the same
    /// supervisor (`second_client`) — cross-connection enforcement is
    /// exactly what some rules of the module spec tree are about.
    pub(crate) sup: Arc<Supervisor>,
    // Read in tests (socket paths).
    //
    // A `TestDir` rather than a plain `TempDir`: drop-time removal is the
    // same (normal exit and panic unwinding alike), but the dir lives
    // under farhelm-teststate's shared /tmp scheme (sweepable `fh-it.`
    // container, held flock), so state killed too abruptly for
    // destructors to run (SIGKILL, abort) is reclaimed by a later run's
    // sweep once the protocol's grace passes, instead of orphaned
    // forever.
    //
    // Its drop is also this harness's terminal-host guard, whichever
    // constructor built the `Harness` (the guarantee comes from this
    // field's type): it ends each host with a socket in the directory
    // before removing it, and keeps the directory for the sweep when it
    // cannot confirm they ended (`terminal_host_cleanup` pins this). A
    // destructuring site that moves `state` out keeps that guarantee for as
    // long as it holds the value. It assumes nothing starts a host after
    // the drop's scan: the in-process supervisor can outlive the harness
    // (its connection tasks hold their own `Arc`), so once it starts hosts
    // on its own, it must be quiesced before this field drops.
    pub(crate) state: farhelm_teststate::TestDir,
    // Released on drop, letting the next test start its stack.
    pub(crate) _slot: tokio::sync::SemaphorePermit<'static>,
}

/// Drain and drop `sup` and `client`, the only client holding a connection
/// to it, and wait until the kernel has released `sup`'s claim on
/// `state_dir`: after this a supervisor built on `state_dir` owns it, and
/// adopts its terminal hosts without a predecessor to fight over them (see
/// [`Harness::restart_supervisor`]).
pub(crate) async fn retire_supervisor(
    state_dir: &std::path::Path,
    sup: Arc<Supervisor>,
    client: Arc<SupervisorClient>,
) {
    drop(client);
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    while Arc::strong_count(&sup) > 1 {
        assert!(
            tokio::time::Instant::now() < deadline,
            "the old supervisor's connection tasks never released it"
        );
        // sleep-ok: observe reference drain before dropping the owner and checking kernel-lock release.
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    drop(sup);
    crate::create_idempotency::wait_for_state_dir_claim_release(state_dir, deadline).await;
}

impl Harness {
    /// Restart this harness's supervisor on the same state directory: drain
    /// and drop the running one (and the client whose connection holds it),
    /// wait until the kernel has released its claim on the state directory,
    /// and only then build the next one with `build` and connect a new
    /// client to it.
    ///
    /// The order is what a supervisor restart is, and with terminal hosts it
    /// is required: a terminal host serves one connection and every new one
    /// takes it over, so a second supervisor built beside a live first one
    /// would fight it for every host (and start read-only, without the
    /// state directory's claim). The slot and the state directory carry
    /// over.
    pub(crate) async fn restart_supervisor<F, Fut>(self, build: F) -> Harness
    where
        F: FnOnce(std::path::PathBuf) -> Fut,
        Fut: std::future::Future<Output = Arc<Supervisor>>,
    {
        let Harness {
            client,
            sup,
            state,
            _slot,
        } = self;
        retire_supervisor(state.path(), sup, client).await;
        let sup = build(state.path().to_path_buf()).await;
        assert!(
            sup.owns_state_dir(),
            "the restarted supervisor must hold the state directory's claim"
        );
        let client = connect_client(&sup).await;
        Harness {
            client,
            sup,
            state,
            _slot,
        }
    }

    /// Open a second, independent connection to this harness's
    /// supervisor — a stand-in for the helm's next connection after a
    /// reconnect or restart, or for any other full-authority client.
    /// Its channel ids number from 1 like any client's, which is the
    /// collision the cross-connection tests rely on.
    pub(crate) async fn second_client(&self) -> Arc<SupervisorClient> {
        connect_client(&self.sup).await
    }
}

/// Connect one client to a supervisor over an in-process duplex pipe
/// (the local-transport shape, minus the socket file).
pub(crate) async fn connect_client(sup: &Arc<Supervisor>) -> Arc<SupervisorClient> {
    let (client_side, server_side) = tokio::io::duplex(1 << 20);
    let sup = Arc::clone(sup);
    tokio::spawn(async move {
        let _ = handle_connection(sup, server_side).await;
    });
    let (r, w) = tokio::io::split(client_side);
    SupervisorClient::start(r, w).await.expect("handshake")
}

/// Return a basic fake-agent session while its launch may still be in flight.
///
/// Returns as soon as `create` has REPLIED, which says a terminal exists and
/// nothing more — the agent inside it may not have execed yet, and may
/// never. Use this only when acting before startup is part of the test's
/// premise; [`basic_session`] supplies the normal ready fixture. Keep the
/// returned workdir alive as `_work`, because it is the session's cwd.
pub(crate) async fn basic_session_mid_launch(
    h: &Harness,
) -> (SessionInfo, farhelm_teststate::TestDir) {
    let work = farhelm_teststate::tempdir().expect("workdir");
    let session = h
        .client
        .create_session(
            &work.path().to_string_lossy(),
            &fixture_cmd("fake-agent --script basic"),
            None,
            80,
            24,
        )
        .await
        .expect("create");
    (session, work)
}

/// The sentinel every fake-agent script prints exactly once, after the
/// `exec` that replaced the shim with the agent and after whatever setup
/// that script does first (`fake_agent.rs`'s "contract with tests").
///
/// Named here rather than spelled inline because [`wait_for_agent_ready`]
/// rests on WHERE in the launch chain it is written, not merely on the
/// text: nothing before the exec can print it. The converse is weaker —
/// its absence says only that readiness was never observed, not at which
/// link the chain died.
pub(crate) const AGENT_READY_MARKER: &str = "FAKE-AGENT READY";

/// How long [`wait_for_agent_ready`] gives a launch to reach the agent.
///
/// Matches the suite's other post-exec waits (`wait_for`'s 20–30s calls)
/// rather than being tuned down: this is a setup barrier on a machine that
/// may be running four harnesses plus a full workspace suite, so it has to
/// be generous enough that a merely SLOW launch never fails it. What keeps
/// the generosity honest is that a host whose child already exited fails
/// immediately rather than waiting the budget out, and the panic reports the
/// host's liveness and screen.
const AGENT_READY_SECS: u64 = 30;

/// Wait until `session_id`'s agent on `h` has actually STARTED:
/// [`wait_for_agent_ready_on`] for the harness's own supervisor.
pub(crate) async fn wait_for_agent_ready(h: &Harness, session_id: &str) {
    wait_for_agent_ready_on(&h.sup, h.state.path(), session_id).await;
}

/// Whether `session_id`'s durable row on `state_dir` says its agent runs in
/// a terminal host. The helpers here that read an agent's terminal assert it
/// first, so that a row of the kind an earlier release wrote (which only
/// tests that model an earlier release's rows write) fails by name rather
/// than being read as something it is not.
pub(crate) async fn is_host_row(state_dir: &std::path::Path, session_id: &str) -> bool {
    SessionStore::open(&state_dir.join("supervisor.db"), false)
        .await
        .expect("open the store")
        .session(session_id)
        .await
        .expect("read the row")
        .unwrap_or_else(|| panic!("session {session_id} has no row"))
        .terminal_kind
        == farhelm_supervisor::store::TerminalKind::Host
}

/// The runtime `sup` publishes for `session_id`'s agent terminal host.
///
/// Every session a supervisor runs has its agent in a terminal host, so a
/// row that says otherwise (a row of the kind an earlier release wrote,
/// which only tests that model an earlier release's rows write) or a host
/// row without a published runtime (a reload that has not adopted it, an
/// entry left without a terminal) fails the test by name rather than being
/// read some other way.
pub(crate) async fn agent_host(
    sup: &Supervisor,
    state_dir: &std::path::Path,
    session_id: &str,
) -> farhelm_supervisor::hosts::HostTerminal {
    assert!(
        is_host_row(state_dir, session_id).await,
        "session {session_id}'s row is not a host row"
    );
    sup.agent_host_for_test(session_id)
        .await
        .unwrap_or_else(|| {
            panic!("session {session_id}'s row is a host row, but no host runtime is published")
        })
}

/// Wait until `session_id`'s agent on `sup` (whose state directory is
/// `state_dir`) has printed [`AGENT_READY_MARKER`] in its terminal host,
/// failing the test by name if it never does or its terminal dies first
/// ([`wait_for_host_agent_ready`]).
///
/// A create's reply is enough to call this: a create into a host returns
/// once the host is adopted ([`agent_host`]).
pub(crate) async fn wait_for_agent_ready_on(
    sup: &Supervisor,
    state_dir: &std::path::Path,
    session_id: &str,
) {
    let host = agent_host(sup, state_dir, session_id).await;
    wait_for_host_agent_ready(&host, session_id).await;
}

/// What the fake agent prints when it echoes `text` back, as a grid
/// transcript holds it ([`grid_text`]): `echo:` and the text, the agent's
/// color dropped with the escapes.
///
/// The prefix is the agent's own, which is what tells its answer from the
/// terminal driver's echo of the typed line.
pub(crate) fn agent_echo(text: &str) -> String {
    format!("echo:{text}")
}

/// The pid of the process `session_id`'s agent terminal runs (its host's
/// child), read without a listing.
pub(crate) async fn agent_pid(h: &Harness, session_id: &str) -> u32 {
    agent_host(&h.sup, h.state.path(), session_id)
        .await
        .status()
        .child_pid
}

/// Whether `session_id`'s agent has exited right now, read without a
/// listing: the host runtime's liveness. One observation; callers poll.
pub(crate) async fn agent_has_exited(h: &Harness, session_id: &str) -> bool {
    matches!(
        agent_host(&h.sup, h.state.path(), session_id)
            .await
            .liveness(),
        farhelm_supervisor::hosts::Liveness::Exited { .. }
    )
}

/// The exit code `session_id`'s exited agent left in its terminal, read
/// without a listing: the host runtime's record of the child's exit. `None`
/// while it runs, or for a death by signal.
pub(crate) async fn agent_exit_code(h: &Harness, session_id: &str) -> Option<i32> {
    agent_host(&h.sup, h.state.path(), session_id)
        .await
        .exit_code()
}

/// What names the terminal `session_id`'s agent runs in, without a listing:
/// its terminal host's socket. A test compares two readings to show the
/// agent was left in the terminal it had.
pub(crate) async fn agent_terminal_identity(h: &Harness, session_id: &str) -> String {
    agent_host(&h.sup, h.state.path(), session_id)
        .await
        .socket()
        .display()
        .to_string()
}

/// Wait until `session_id`'s agent on `sup` has exited, without a listing
/// (which is how a supervisor witnesses an exit, and which some tests must
/// not trigger before the action under test): the host runtime's own
/// liveness.
///
/// The host runtime learns of the exit from the host's exit record, which
/// is the host's own observation, not the supervisor's reconciliation: the
/// stored outcome is still whatever it was until a pass records it.
pub(crate) async fn wait_for_dead_agent(
    sup: &Supervisor,
    state_dir: &std::path::Path,
    session_id: &str,
) {
    let host = agent_host(sup, state_dir, session_id).await;
    let mut status = host.subscribe();
    let exited = tokio::time::timeout(Duration::from_secs(30), async {
        while !matches!(
            host.liveness(),
            farhelm_supervisor::hosts::Liveness::Exited { .. }
        ) {
            if status.changed().await.is_err() {
                break;
            }
        }
    })
    .await;
    assert!(
        exited.is_ok()
            && matches!(
                host.liveness(),
                farhelm_supervisor::hosts::Liveness::Exited { .. }
            ),
        "session {session_id}'s agent never exited in its terminal host; liveness {:?}, screen:\n{}",
        host.liveness(),
        host.screen_tail(4096)
    );
}

/// [`wait_for_agent_ready_on`] for a supervisor running as its own process
/// (the real-stack fixtures), on `state_dir`: the agent's terminal host is
/// read through a viewer attached over the supervisor's socket.
///
/// The viewer attaches only if no other client holds the session (it must
/// never take a test's own attachment over) and at 80x24, which resizes the
/// agent's terminal to that size, as any viewer's attach does; it detaches
/// once it has seen the marker. A host cannot be read directly: connecting to it would take it over from the
/// supervisor.
pub(crate) async fn wait_for_agent_ready_at(state_dir: &std::path::Path, session_id: &str) {
    assert!(
        is_host_row(state_dir, session_id).await,
        "session {session_id}'s row is not a host row"
    );
    let transport = farhelm_supervisor::service::connect(state_dir)
        .await
        .expect("dial the supervisor for a readiness viewer");
    let (reader, writer) = tokio::io::split(transport);
    let client = SupervisorClient::start(reader, writer)
        .await
        .expect("handshake the readiness viewer");
    let (channel, mut stream) = client
        .attach_terminal_if_unowned_at_boundary(
            session_id,
            80,
            24,
            TerminalSelector::default(),
            "harness-readiness-viewer",
        )
        .await
        .expect("attach a readiness viewer to an unowned session");
    let mut seen = Vec::new();
    wait_for(&mut stream, &mut seen, AGENT_READY_MARKER, AGENT_READY_SECS).await;
    client.detach(channel).await;
}

/// The whole text `session_id`'s agent terminal holds, history included, as
/// a supervisor running as its own process on `state_dir` shows it: for an
/// agent in a terminal host, the catch-up of a viewer attached over the
/// supervisor's socket (each row once, up to `ReplayComplete`, see
/// [`grid_text`]). Normalized ([`normalize_terminal_text`]).
///
/// The viewer attaches only if no other client holds the session, at
/// `WIDE_COLS`x`ROWS` (so it resizes the terminal), and detaches at once.
pub(crate) async fn terminal_text_at(state_dir: &std::path::Path, session_id: &str) -> String {
    assert!(
        is_host_row(state_dir, session_id).await,
        "session {session_id}'s row is not a host row"
    );
    let transport = farhelm_supervisor::service::connect(state_dir)
        .await
        .expect("dial the supervisor for a reading viewer");
    let (reader, writer) = tokio::io::split(transport);
    let client = SupervisorClient::start(reader, writer)
        .await
        .expect("handshake the reading viewer");
    let (channel, mut stream) = client
        .attach_terminal_if_unowned_at_boundary(
            session_id,
            WIDE_COLS,
            ROWS,
            TerminalSelector::default(),
            "harness-reading-viewer",
        )
        .await
        .expect("attach a reading viewer to an unowned session");
    let mut seen = Vec::new();
    wait_for_replay_complete(&mut stream, &mut seen, ATTACH_LIVE_REPLAY_BUDGET_SECS).await;
    client.detach(channel).await;
    normalize_terminal_text(&seen)
}

/// Wait until `session_id`'s agent has actually STARTED — has printed
/// [`AGENT_READY_MARKER`] on the supervisor's own screen of its terminal
/// host (the emulator, read without a second connection that would take the
/// host over) — failing the test by name, with the screen as the child left
/// it, if it never does or the host's child dies first.
///
/// # Why a post-exec marker and not a live terminal
///
/// A launch is a chain: the host runs a login shell, the shell runs the
/// transient cgroup scope wrapper (`systemd-run --user --scope`, when the
/// test turned scopes on), the wrapper `exec`s farhelm's launch shim, and
/// the shim `exec`s the agent. Every link before the last one holds a
/// LIVE terminal, so "the terminal exists" and even "the session lists as
/// live" are satisfied by a launch that is about to die without ever having
/// run an agent. Only a post-exec write proves the chain completed. On
/// 2026-08-18 a stop test failed on its `Exited` assertion because its
/// session's launch had died before the shim, so the stop recorded a launch
/// failure instead; this barrier turns that exposure into a setup failure
/// that names what actually went wrong.
///
/// # Reading the failure
///
/// Waits on the runtime's status, whose revision moves with every change of
/// the screen. A host whose child has exited, or that is gone or unusable,
/// fails at once (the screen is whatever the chain left on the pty, which is
/// diagnostics, not attribution); a running one with no marker at the
/// deadline is a launch that was merely slow. The marker is searched in the
/// visible screen only, which a fresh fake agent's few startup lines never
/// leave, so this is for a FRESH session straight after its create.
pub(crate) async fn wait_for_host_agent_ready(
    host: &farhelm_supervisor::hosts::HostTerminal,
    session_id: &str,
) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(AGENT_READY_SECS);
    let mut status = host.subscribe();
    loop {
        let screen = host.screen_tail(64 * 1024);
        if screen.contains(AGENT_READY_MARKER) {
            return;
        }
        let liveness = host.liveness();
        let running = matches!(
            liveness,
            farhelm_supervisor::hosts::Liveness::Running { .. }
        );
        if !running || tokio::time::Instant::now() >= deadline {
            panic!(
                "test setup: session {session_id}'s agent never printed {AGENT_READY_MARKER:?} \
                 in its terminal host (liveness {liveness:?}), so this test's subject never \
                 started. A host whose child exited means the launch died before printing \
                 readiness; a running one means the launch was merely slow. Screen:\n{screen}"
            );
        }
        // A status change (output, an exit) wakes this at once; the bound
        // only re-checks the deadline while nothing changes.
        let _ = tokio::time::timeout_at(deadline, status.changed()).await;
    }
}

/// Create a basic fake-agent session and observe its post-exec ready marker.
///
/// A create reply only establishes that the terminal exists. Most tests need
/// an agent that actually started; [`wait_for_agent_ready`] makes a failed
/// launch a named setup failure instead of corrupting a later assertion.
/// Tests deliberately acting during launch choose [`basic_session_mid_launch`].
///
/// The returned SessionInfo is still the original create reply, not a fresh
/// listing. Readiness does not imply that the prompt or an attachment's
/// replay has settled: retain those stronger barriers where needed. Keep
/// the returned workdir alive as `_work` for the session's lifetime.
pub(crate) async fn basic_session(h: &Harness) -> (SessionInfo, farhelm_teststate::TestDir) {
    let (session, work) = basic_session_mid_launch(h).await;
    wait_for_agent_ready(h, &session.id).await;
    (session, work)
}

/// A command launch declaring `agent`, asserted not YOLO, with its command
/// and optional resume command as written: how these tests launch a fake
/// agent under a real integration.
pub(crate) fn declared_command(
    command: &str,
    agent: farhelm_proto::LaunchHarness,
    resume: Option<&str>,
) -> farhelm_proto::SessionLaunch {
    farhelm_proto::SessionLaunch::Command(farhelm_proto::CommandLaunch {
        custom_agent: None,
        command: command.to_string(),
        yolo: false,
        agent: Some(agent),
        resume: resume.map(str::to_string),
    })
}

/// The conversation id [`create_resumable_session`] records.
pub(crate) const RESUMABLE_TEST_CONVERSATION: &str = "conv-test";

/// Create a session running `invocation` that Restart can resume, and return
/// the create reply.
///
/// Restart only ever resumes a captured conversation (R-3XDE5), so tests of
/// restart mechanics need a session that offers Resume without depending on
/// a real agent's report. The session is a command launch declaring Goose
/// that runs `invocation` under `sh -c 'exec …'`; its resume command runs
/// the same line and passes the conversation id as a positional argument
/// the shell ignores. The conversation is then bound through the
/// supervisor's `test-seams` recording seam. Goose because it has no screen
/// reader of its own (status reads exactly as for a plain command) and does
/// not verify a resume target on disk, and its `{farhelm_args}` land as
/// positional arguments `sh -c` hands the script unread. `invocation` must
/// be a single command `exec` can run, such as a [`fixture_cmd`] line.
pub(crate) async fn create_resumable_session(
    h: &Harness,
    cwd: &str,
    invocation: &str,
    cols: u16,
    rows: u16,
) -> SessionInfo {
    create_resumable_session_on(&h.client, &h.sup, cwd, invocation, cols, rows).await
}

/// [`create_resumable_session`] through `client` on `sup`, for a test that
/// builds its supervisors itself rather than through a [`Harness`] (one that
/// restarts the supervisor on the same state directory, say).
pub(crate) async fn create_resumable_session_on(
    client: &SupervisorClient,
    sup: &Supervisor,
    cwd: &str,
    invocation: &str,
    cols: u16,
    rows: u16,
) -> SessionInfo {
    let line = shell_words::quote(&format!("exec {invocation}")).into_owned();
    let created = client
        .create_session_with_extras(
            cwd,
            declared_command(
                &format!("sh -c {line} {{farhelm_args}}"),
                farhelm_proto::LaunchHarness::Goose,
                Some(&format!(
                    "sh -c {line} farhelm-test-resume {{conversation}} {{farhelm_args}}"
                )),
            ),
            None,
            cols,
            rows,
            farhelm_helm::CreateExtras::default(),
        )
        .await
        .expect("create a resumable session");
    sup.record_conversation_for_test(&created.id, RESUMABLE_TEST_CONVERSATION)
        .await;
    created
}

/// [`basic_session`], but resumable: the same fake agent through
/// [`create_resumable_session`], for tests that restart it.
pub(crate) async fn resumable_basic_session(
    h: &Harness,
) -> (SessionInfo, farhelm_teststate::TestDir) {
    let work = farhelm_teststate::tempdir().expect("workdir");
    let session = create_resumable_session(
        h,
        &work.path().to_string_lossy(),
        &fixture_cmd("fake-agent --script basic"),
        80,
        24,
    )
    .await;
    wait_for_agent_ready(h, &session.id).await;
    (session, work)
}

/// Poll `list_sessions` until `session_id`'s status is no longer LIVE,
/// returning the settled `SessionInfo`.
///
/// Liveness is asked through `SessionStatus::is_live` rather than compared
/// against one variant: `PROTOCOL_VERSION` 10 split the single live status
/// into running/waiting/idle, and an equality here would silently start
/// treating a merely-idle agent as settled the moment the sampler lands.
///
/// Liveness is computed fresh from the terminal host at LIST time, never
/// pushed (`service.rs`'s `ListSessions` handler) — so observing a
/// transition (an agent exiting on its own, a stop's kill sweep completing)
/// needs a bounded poll rather than a single read racing the host's exit
/// record.
pub(crate) async fn wait_for_non_live_status(
    client: &SupervisorClient,
    session_id: &str,
    secs: u64,
) -> SessionInfo {
    let settled = |sessions: &[SessionInfo]| {
        sessions
            .iter()
            .any(|session| session.id == session_id && !session.status.is_live())
    };
    wait_for_listing(
        client,
        secs,
        &format!("session {session_id} left a live status"),
        settled,
    )
    .await
    .into_iter()
    .find(|session| session.id == session_id && !session.status.is_live())
    .expect("the predicate above matched this id")
}

/// Advance background reconciliation while waiting for a reply-visible condition.
///
/// Most in-process fixtures do not run `serve`, so they have no timer to
/// observe launch errors, commit outcomes or apply hook reports. Callers
/// testing those effects use this helper; liveness-only tests keep using
/// `wait_for_listing` so their requests exercise the ordinary read path.
/// No screens are sampled, and intentionally unobserved boundaries must not
/// call this helper before the action that depends on them.
pub(crate) async fn wait_for_reconciled_listing(
    sup: &Supervisor,
    client: &SupervisorClient,
    secs: u64,
    what: &str,
    settled: impl Fn(&[SessionInfo]) -> bool,
) -> Vec<SessionInfo> {
    wait_for_listing_with(
        || async {
            sup.reconcile_for_test().await;
            client.list_sessions().await.map(|listing| listing.sessions)
        },
        secs,
        what,
        |sessions: &Vec<SessionInfo>| settled(sessions),
    )
    .await
}

/// Poll `list_sessions` until one whole reply satisfies `settled`, and
/// return THAT reply's sessions.
///
/// A single list is not enough for the reason [`wait_for_non_live_status`]
/// documents: status is computed fresh from the terminal host at LIST time
/// rather than pushed, so a transition in liveness is observable only by
/// polling for it. Launch errors, durable outcomes and report-driven state
/// instead require explicit reconciliation in fixtures without a running
/// supervisor timer.
///
/// Returning the whole listing, rather than only the entry that satisfied
/// the predicate, is what lets a caller assert about SEVERAL rows of one
/// reply — "this one is alive AND that one is exited" is a claim about a
/// single observation of the world, and re-listing to check the second row
/// would reintroduce exactly the racing single-shot read this exists to
/// remove.
///
/// `what` names the condition for the timeout panic, which also reports
/// the last listing seen: "never settled" is not actionable without
/// knowing what it settled on instead.
pub(crate) async fn wait_for_listing(
    client: &SupervisorClient,
    secs: u64,
    what: &str,
    settled: impl Fn(&[SessionInfo]) -> bool,
) -> Vec<SessionInfo> {
    wait_for_listing_with(
        || async { client.list_sessions().await.map(|listing| listing.sessions) },
        secs,
        what,
        |sessions: &Vec<SessionInfo>| settled(sessions),
    )
    .await
}

/// Poll an injectable whole-list request until its reply satisfies `settled`.
///
/// The injected request keeps the timing contract testable without a real
/// supervisor connection, and lets the same budget bound other listings (a
/// helm's HTTP readers, for one), whatever their reply type. One timeout
/// covers both a request that never replies and the sleeps between
/// completed replies; when it expires Tokio cancels a pending request
/// future. This is a test-helper budget, not a new production RPC timeout.
pub(crate) async fn wait_for_listing_with<Listing, Request, RequestFuture, Settled>(
    mut request: Request,
    secs: u64,
    what: &str,
    settled: Settled,
) -> Listing
where
    Listing: std::fmt::Debug,
    Request: FnMut() -> RequestFuture,
    RequestFuture: std::future::Future<Output = anyhow::Result<Listing>>,
    Settled: Fn(&Listing) -> bool,
{
    // This remains outside the timed future so a timeout can say whether a
    // request never completed or completed with rows that did not settle.
    let mut last_listing = None;
    let result = tokio::time::timeout(Duration::from_secs(secs), async {
        loop {
            let sessions = request().await.unwrap_or_else(|error| {
                panic!("{what} list request failed while polling: {error:#}")
            });
            if settled(&sessions) {
                return sessions;
            }
            last_listing = Some(sessions);
            // sleep-ok: listings converge asynchronously; retry the caller's explicit predicate inside the overall timeout.
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await;

    match result {
        Ok(sessions) => sessions,
        Err(_) => match last_listing {
            Some(sessions) => {
                panic!("{what} did not hold within {secs}s (last listing: {sessions:?})")
            }
            None => panic!("{what} did not hold within {secs}s (no completed listing)"),
        },
    }
}

/// Poll `list_sessions` until `session_id` reports a LIVE status, returning
/// the settled `SessionInfo`.
///
/// The overwhelmingly common shape of [`wait_for_listing`], and the only
/// status this suite ever waits for positively — every other settled state
/// is either reached through [`wait_for_non_live_status`] or asserted on
/// a listing that a wait already settled. See [`wait_for_listing`] for why
/// waiting rather than reading once is the right shape at all; reach for
/// it directly when the assertion spans more than one row of the reply.
///
/// A restart is the motivating case: its reply says the new terminal
/// exists, not that the agent inside it has execed yet, so "the relaunch is
/// running" is only ever observable by asking again.
pub(crate) async fn wait_for_live_status(
    client: &SupervisorClient,
    session_id: &str,
    secs: u64,
) -> SessionInfo {
    let alive = |sessions: &[SessionInfo]| {
        sessions
            .iter()
            .any(|s| s.id == session_id && s.status.is_live())
    };
    wait_for_listing(
        client,
        secs,
        &format!("session {session_id} became live"),
        alive,
    )
    .await
    .into_iter()
    .find(|s| s.id == session_id)
    .expect("the predicate above matched this id")
}

/// Wait until `session_id`'s agent terminal on `sup` (state directory
/// `state_dir`) is live, without consulting the sampler-owned status
/// classification: the host runtime running a child.
///
/// For in-process restart tests, which connect directly to
/// `handle_connection` and so run no `Supervisor::serve` and no activity
/// ticker to clear a reloaded entry's deliberate provisional `Unknown`
/// status; a live child is the exact fact those scenarios require. A host
/// row's runtime may be published only once reload has adopted the host, so
/// the wait covers that too.
pub(crate) async fn wait_for_live_agent(
    sup: &Supervisor,
    state_dir: &std::path::Path,
    session_id: &str,
    secs: u64,
) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(secs);
    assert!(
        is_host_row(state_dir, session_id).await,
        "session {session_id}'s row is not a host row"
    );
    loop {
        if let Some(host) = sup.agent_host_for_test(session_id).await
            && matches!(
                host.liveness(),
                farhelm_supervisor::hosts::Liveness::Running { .. }
            )
        {
            return;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "session {session_id}'s terminal host was not running within {secs}s"
        );
        // sleep-ok: reload adopts host rows in the background; poll until the runtime is published and running.
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// Poll `list_sessions` until `session_id` reports `Exited` with the
/// expected code.
///
/// Polled because status is computed at list time from the host runtime,
/// which learns of the exit from the host's exit record asynchronously; a
/// codeless `Exited` seen on the way is tolerated, any other code fails at
/// once.
pub(crate) async fn wait_for_exit_code(
    client: &SupervisorClient,
    session_id: &str,
    expected: i32,
    secs: u64,
) -> SessionInfo {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(secs);
    let mut last_seen: Option<SessionInfo> = None;
    loop {
        let listed = client
            .list_sessions()
            .await
            .expect("list while polling for a status transition");
        if let Some(found) = listed.sessions.iter().find(|s| s.id == session_id) {
            match found.status {
                SessionStatus::Exited {
                    exit_code: Some(code),
                } if code == expected => return found.clone(),
                SessionStatus::Exited { exit_code } => {
                    assert!(
                        exit_code.is_none(),
                        "session {session_id} exited with {exit_code:?}, expected \
                         Some({expected})"
                    );
                }
                _ => {}
            }
            last_seen = Some(found.clone());
        }
        if tokio::time::Instant::now() >= deadline {
            panic!(
                "session {session_id} never reached Exited {{ Some({expected}) }} within \
                 {secs}s (last observed: {last_seen:?})"
            );
        }
        // sleep-ok: the listing reads the host runtime's exit record, which arrives asynchronously; poll until it carries the code.
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// Boot a supervisor on a throwaway state dir and connect a client to it.
///
/// Its sessions and tabs run in terminal hosts, as every supervisor's do.
pub(crate) async fn harness() -> Harness {
    harness_with_timeouts(SupervisorTimeouts::default()).await
}

/// A supervisor on `state_dir`, with default timeouts, [`scopeless_seams`]
/// and the built `farhelm` as its launch shim, outside any [`Harness`]: for a
/// test that starts a supervisor again on a harness's state directory.
pub(crate) async fn supervisor_on(state_dir: &std::path::Path) -> anyhow::Result<Arc<Supervisor>> {
    new_supervisor(
        state_dir,
        farhelm_bin().into(),
        SupervisorTimeouts::default(),
        scopeless_seams(),
    )
    .await
}

/// Default seams with systemd scopes turned off (`ScopeManager::disabled`):
/// what every test uses that has nothing to say about launch scopes, and
/// what [`harness`] and its siblings start from.
///
/// On the shipped seams such a test passes or fails on the machine's one
/// systemd user manager, which every agent and test here shares. When that
/// stays silent past the probe's 15 seconds, a create, Restart or tab open is
/// refused (R-CEY1Z), and so is the Delete of a session whose recorded scope
/// cannot be checked (R-TMNM3, R-A2RY0). That failed `create_idempotency`
/// on loaded Tensorlake shards and `containerized_sessions` in a release
/// gate (FLAKES_ARCHIVE.md, 2026-11-09 and 2026-11-17). A disabled manager
/// never asks systemd and never records a scoped launch, so teardown takes
/// the process-tree sweep and a retried create relies on its host and
/// sentinel evidence, all of it as on macOS. Every supervisor a test builds
/// on one state directory must use it, not only the first.
///
/// Tests about the scope path itself use [`probed_scope_manager`] instead,
/// which keeps what ships on Linux covered.
pub(crate) fn scopeless_seams() -> SupervisorSeams {
    SupervisorSeams {
        scopes: Arc::new(farhelm_supervisor::scope::ScopeManager::disabled()),
        ..SupervisorSeams::default()
    }
}

/// End every terminal on `state_dir` the way a reboot does, while leaving
/// the state directory (database, launch records, reports) alone: every
/// terminal host whose socket is in it.
///
/// How the suite simulates a reboot, or a terminal lost underneath the
/// supervisor. A host is ended through its own
/// protocol, which takes it over from a supervisor runtime still connected
/// to it; that runtime then reads it as gone, as it would after a reboot.
/// Fails the test unless every host was confirmed ended.
pub(crate) async fn end_all_terminals(state_dir: &std::path::Path) {
    let report = farhelm_supervisor::hosts::stop_terminal_hosts(state_dir).await;
    assert!(
        report.all_stopped(),
        "test setup: the state directory's terminal hosts must all end: {:?}",
        report.lines()
    );
}

/// `session_id`'s recorded agent terminal, as its row names it: the socket
/// of its terminal host. Read once, so a test can ask whether the terminal
/// still exists after Delete has removed the row.
pub(crate) struct RecordedTerminal(std::path::PathBuf);

impl RecordedTerminal {
    /// Read `session_id`'s row on `state_dir` for its terminal.
    pub(crate) async fn of(state_dir: &std::path::Path, session_id: &str) -> Self {
        let row = SessionStore::open(&state_dir.join("supervisor.db"), false)
            .await
            .expect("open the store")
            .session(session_id)
            .await
            .expect("read the row")
            .expect("the row exists");
        assert_eq!(
            row.terminal_kind,
            farhelm_supervisor::store::TerminalKind::Host,
            "session {session_id}'s row is not a host row"
        );
        RecordedTerminal(
            farhelm_supervisor::hosts::hosts_dir(state_dir).join(&row.terminal_address),
        )
    }

    /// Whether the terminal still exists, read without connecting to it (a
    /// connection would take a host over): a process serving the host's
    /// socket.
    pub(crate) async fn exists(&self) -> bool {
        let socket = &self.0;
        // An unbound host row names no socket, and its path is then the
        // socket directory itself, which serves nothing.
        assert_ne!(
            socket.file_name(),
            Some(std::ffi::OsStr::new(
                farhelm_supervisor::hosts::HOSTS_DIR_NAME
            )),
            "the host row names no socket: {}",
            socket.display()
        );
        crate::host_terminals::host_process(socket).is_some()
    }
}

/// Wait until `sup`'s runtime for `session_id`'s agent reads its host as
/// gone or unusable, or `sup` no longer publishes one: what
/// [`end_agent_terminal`] waits for. Bounded by the runtime's reconnect
/// window and then some.
pub(crate) async fn wait_until_host_seen_gone(sup: &Supervisor, session_id: &str) {
    use farhelm_supervisor::hosts::Liveness;
    let Some(host) = sup.agent_host_for_test(session_id).await else {
        return;
    };
    let mut status = host.subscribe();
    let seen = tokio::time::timeout(Duration::from_secs(30), async {
        loop {
            if matches!(
                host.liveness(),
                Liveness::Gone | Liveness::Unavailable { .. }
            ) {
                return;
            }
            if status.changed().await.is_err() {
                return;
            }
        }
    })
    .await;
    assert!(
        seen.is_ok(),
        "session {session_id}'s runtime never saw its ended host go; liveness {:?}",
        host.liveness()
    );
}

/// End `session_id`'s agent terminal underneath the supervisor, the way
/// something outside Farhelm could (a crash, a person): its terminal host,
/// through the host's own protocol. The session's row and files stay; what the
/// supervisor makes of the missing terminal is the test's subject.
///
/// `seen_by` is the supervisor still running on `state_dir`, if any: this
/// returns only once that supervisor's runtime for the agent reads the host
/// as gone (or unusable), or is no longer published. A host ended through
/// its own protocol is taken over, and the runtime learns of it only when
/// its own connection fails and a reconnect finds nothing, asynchronously,
/// while a test that reconciles, lists or deletes right after must see the
/// terminal gone.
pub(crate) async fn end_agent_terminal(
    seen_by: Option<&Supervisor>,
    state_dir: &std::path::Path,
    session_id: &str,
) {
    let row = SessionStore::open(&state_dir.join("supervisor.db"), false)
        .await
        .expect("open the store")
        .session(session_id)
        .await
        .expect("read the row")
        .expect("the row exists");
    assert_eq!(
        row.terminal_kind,
        farhelm_supervisor::store::TerminalKind::Host,
        "session {session_id}'s row is not a host row"
    );
    let socket = farhelm_supervisor::hosts::hosts_dir(state_dir).join(&row.terminal_address);
    let outcome = farhelm_supervisor::hosts::end_host_at(
        &socket,
        farhelm_supervisor::hosts::StopLimits::default(),
    )
    .await;
    assert!(
        matches!(outcome, farhelm_supervisor::hosts::HostOutcome::Stopped(_)),
        "test setup: ending session {session_id}'s terminal host must succeed: {outcome:?}"
    );
    if let Some(sup) = seen_by {
        wait_until_host_seen_gone(sup, session_id).await;
    }
}

/// Like [`harness`], but with the supervisor's gone-not-slow timeouts
/// shortened.
///
/// The seam exists because both production values are a minute — a
/// deliberate choice (a false detach is cheap, a missed one pins buffers),
/// but far longer than any test can afford to wait out. Injected through
/// the constructor rather than an environment variable: this repo's tests
/// never mutate the process environment, and a per-process knob would be
/// shared by every concurrently-running harness in the binary anyway.
pub(crate) async fn harness_with_timeouts(timeouts: SupervisorTimeouts) -> Harness {
    harness_with_seams(timeouts, scopeless_seams()).await
}

/// Like [`harness_with_timeouts`], but with the supervisor's injection
/// points supplied too. Tests use these seams to control lifecycle boundaries
/// and injected failures without altering the test runner's environment.
/// Every entry point above funnels through here.
///
/// Every harness's sessions start with a private `CODEX_HOME` unless the test
/// chose one. It holds only until the session's login shell sets another, so a
/// test that starts a Codex session with a profile also needs
/// `FakeHarness::login_shell_seams` ([`new_supervisor`] says why).
pub(crate) async fn harness_with_seams(
    timeouts: SupervisorTimeouts,
    seams: SupervisorSeams,
) -> Harness {
    let slot = SLOTS.acquire().await.expect("semaphore is never closed");
    let state = farhelm_teststate::tempdir().expect("tempdir");
    let sup = new_supervisor(state.path(), farhelm_bin().into(), timeouts, seams)
        .await
        .expect("supervisor");
    let client = connect_client(&sup).await;
    Harness {
        client,
        sup,
        state,
        _slot: slot,
    }
}

/// The one way the e2e suite builds an in-process supervisor:
/// `Supervisor::new_with_seams` with [`with_private_codex_home`] applied.
///
/// Every construction goes through here, a restarted supervisor on a
/// harness's state directory included, so every launch starts with a private
/// `CODEX_HOME`. A test calling `Supervisor::new_with_seams` directly loses
/// even that; the one that does on purpose is the real-agent suite's
/// `serving_supervisor`, whose cases run the user's logged-in Codex.
///
/// The private home alone does not keep a Codex session out of the
/// developer's own one. The session's login shell runs the developer's
/// startup files after the launch environment is set, and they may export
/// another `CODEX_HOME`. A test that starts a Codex session with a profile
/// also needs a login shell of its own, which
/// `FakeHarness::login_shell_seams` gives it.
pub(crate) async fn new_supervisor(
    state_dir: &std::path::Path,
    farhelm_exe: std::path::PathBuf,
    timeouts: SupervisorTimeouts,
    seams: SupervisorSeams,
) -> anyhow::Result<Arc<Supervisor>> {
    let seams = with_private_codex_home(seams, state_dir);
    Supervisor::new_with_seams(state_dir, farhelm_exe, timeouts, seams).await
}

/// The private Codex home the suite gives the sessions of a supervisor on
/// `state_dir` ([`with_private_codex_home`]), for a test that inspects it.
pub(crate) fn private_codex_home(state_dir: &std::path::Path) -> std::path::PathBuf {
    state_dir.join("codex-home")
}

/// `seams` with `CODEX_HOME` pointing into `state_dir` for every launch,
/// unless the test already put one in `launch_env`. It holds only until the
/// login shell's startup files set the variable again ([`new_supervisor`]).
///
/// A Codex launch with hooks on (the default) has its shim write a
/// per-launch profile into Codex's home (R-T7RS3: the one Codex reports when
/// asked, which the suite's stand-ins answer from `CODEX_HOME`, as Codex
/// does; a launch whose question goes unanswered fails instead, and
/// `FakeHarness::login_shell_seams` says which tests need a stand-in).
/// Without this, every test that starts a Codex session, fake agent or not,
/// would write into the developer's own Codex home and, unless it deletes
/// the session, leave the file there. The
/// launch environment is the supervisor's seam for exactly this, so the test
/// process's environment stays untouched.
fn with_private_codex_home(
    mut seams: SupervisorSeams,
    state_dir: &std::path::Path,
) -> SupervisorSeams {
    if !seams
        .launch_env
        .iter()
        .any(|(name, _)| name == "CODEX_HOME")
    {
        seams.launch_env.push((
            "CODEX_HOME".into(),
            private_codex_home(state_dir).to_string_lossy().into_owned(),
        ));
    }
    seams
}

/// Give a spawned `farhelm supervisor run` the suite's private Codex home
/// for `state_dir`, before the fixture applies its own environment (which
/// wins when it names `CODEX_HOME`).
///
/// A real supervisor process launches its sessions with the environment it
/// was started with, so this is the process-fixture counterpart of
/// [`with_private_codex_home`]; it sets the variable on the CHILD only.
pub(crate) fn isolate_codex_home(
    command: &mut tokio::process::Command,
    state_dir: &std::path::Path,
) {
    command.env("CODEX_HOME", private_codex_home(state_dir));
}

/// Build a harness with private kind-named fixture executables and agent home.
///
/// The private fixture directories isolate vendor records and executables
/// from the developer's agents. Callers choose the reporting and lifecycle
/// seams without changing where the fake agent writes its own files.
pub(crate) async fn fixture_harness_with_seams(
    adjust: impl FnOnce(&mut SupervisorSeams),
) -> (Harness, CaptureFixtures) {
    let home = farhelm_teststate::tempdir().expect("agent home");
    let bin = farhelm_teststate::tempdir().expect("agent bin");
    for kind in ["claude", "codex", "muse"] {
        std::os::unix::fs::symlink(fixtures_bin(), bin.path().join(kind))
            .expect("symlink the farhelm binary under an agent's own name");
    }
    let mut seams = SupervisorSeams {
        scopes: Arc::new(farhelm_supervisor::scope::ScopeManager::disabled()),
        ..SupervisorSeams::default()
    };
    adjust(&mut seams);
    let h = harness_with_seams(SupervisorTimeouts::default(), seams).await;
    (h, CaptureFixtures { home, bin })
}

/// Drain terminal events until `pred` accepts the accumulated transcript.
///
/// The predicate rescans the whole buffer after every received event. A
/// `Detached` event ends the stream, but queued data behind it is drained and
/// the predicate gets one final chance because an agent's last output and
/// the terminal-ended detach can race. The panic text preserves the waited-for label,
/// end reason, and lossy transcript for debugging.
pub(crate) async fn wait_until<S: TermSource>(
    rx: &mut S,
    seen: &mut Vec<u8>,
    secs: u64,
    what: &str,
    mut pred: impl FnMut(&[u8]) -> bool,
) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(secs);
    let mut ended: Option<String> = None;
    loop {
        if pred(seen) {
            return;
        }
        if let Some(reason) = ended {
            panic!(
                "stream ended ({reason}) without {what}; transcript so far:\n{}",
                String::from_utf8_lossy(seen)
            );
        }
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        let grid = rx.is_grid();
        match tokio::time::timeout(remaining, rx.recv()).await {
            Ok(Some(TermEvent::Data(bytes))) => append_transcript(grid, seen, &bytes),
            // The replay-complete marker (PLAN_M5.md item 4) is
            // presentation metadata — it carries no bytes and this helper
            // is a plain text scan, so there is nothing for it to add to
            // `seen`. Its own ordering contract is pinned by the
            // supervisor's `service::grid_stream` tests and, helm-side, in
            // farhelm-helm's client.rs/lib.rs; these supervisor-facing
            // tests deliberately do not re-assert it here.
            Ok(Some(TermEvent::ReplayComplete)) => {}
            // Drain whatever is already queued behind the notice before
            // deciding the needle never arrived.
            Ok(Some(TermEvent::Detached(detach))) => {
                while let Ok(TermEvent::Data(bytes)) = rx.try_recv() {
                    append_transcript(grid, seen, &bytes);
                }
                ended = Some(detach.reason);
            }
            Ok(None) => ended = Some("closed".to_string()),
            Err(_) => panic!(
                "timed out waiting for {what}; transcript so far:\n{}",
                String::from_utf8_lossy(seen)
            ),
        }
    }
}

/// Drain an attachment into `seen` for `window`, returning any detach
/// reason that arrived.
///
/// Distinct from [`wait_for`] because its callers need to observe the
/// ABSENCE of something or to keep reading through a period with no
/// particular marker due — neither of which a needle-driven wait can
/// express.
pub(crate) async fn drain_for(
    rx: &mut TermStream,
    seen: &mut Vec<u8>,
    window: Duration,
) -> Option<String> {
    let deadline = tokio::time::Instant::now() + window;
    loop {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() {
            return None;
        }
        match tokio::time::timeout(remaining, rx.recv()).await {
            Ok(Some(TermEvent::Data(bytes))) => seen.extend_from_slice(&bytes),
            // The replay-complete marker (PLAN_M5.md item 4) is
            // presentation metadata no caller of this drain asserts on;
            // the catch-up boundary has its own coverage, helm-side, in
            // farhelm-helm's client.rs/lib.rs.
            Ok(Some(TermEvent::ReplayComplete)) => {}
            Ok(Some(TermEvent::Detached(detach))) => return Some(detach.reason),
            Ok(None) => return Some("closed".to_string()),
            Err(_) => return None,
        }
    }
}

/// Drain terminal events until `needle` has appeared in the accumulated
/// output, failing the test after `secs`. Everything received is
/// appended to `seen`, so callers can make further assertions on the
/// transcript after the call returns.
///
/// A `Detached` event ends the stream but is not itself a failure: when
/// an agent exits, its last output and the terminal-ended detach race, and
/// the bytes may already be in hand. So the needle is re-checked after
/// the stream ends and only then reported missing. This now runs on the
/// shared [`wait_until`] drain core.
pub(crate) async fn wait_for(rx: &mut TermStream, seen: &mut Vec<u8>, needle: &str, secs: u64) {
    wait_for_inner(rx, seen, needle, secs).await;
}

/// Generic implementation for [`wait_for`], kept separate so the harness's
/// drain and predicate can be tested with a scripted source.
async fn wait_for_inner<S: TermSource>(rx: &mut S, seen: &mut Vec<u8>, needle: &str, secs: u64) {
    wait_until(rx, seen, secs, &format!("{needle:?}"), |seen| {
        String::from_utf8_lossy(seen).contains(needle)
    })
    .await;
}

/// Like [`wait_for`], but ordered: first wait until `first` appears, then
/// keep reading until `then` appears strictly AFTER `first`'s position.
///
/// Its job is the fixture-readiness barrier: `("FAKE-AGENT READY", "> ")`
/// waits for the fake agent's PROMPT rather than its ready marker, which
/// is what a test must do before it types if it later asserts on the
/// startup rows. Anchoring
/// matters because `"> "` is not unique to startup, so only its position
/// after the marker identifies it. (It once also anchored assertions on a
/// dead terminal's appended stop-time snapshot; that mechanism is gone.)
pub(crate) async fn wait_for_after(
    rx: &mut TermStream,
    seen: &mut Vec<u8>,
    first: &str,
    then: &str,
    secs: u64,
) {
    wait_for_after_inner(rx, seen, first, then, secs).await;
}

/// Generic implementation for [`wait_for_after`], kept separate so its
/// ordering predicate and diagnostics can be tested with a scripted source.
async fn wait_for_after_inner<S: TermSource>(
    rx: &mut S,
    seen: &mut Vec<u8>,
    first: &str,
    then: &str,
    secs: u64,
) {
    wait_until(
        rx,
        seen,
        secs,
        &format!("{then:?} after {first:?}"),
        |seen| {
            let text = String::from_utf8_lossy(seen);
            text.find(first)
                .is_some_and(|idx| text[idx + first.len()..].contains(then))
        },
    )
    .await;
}

const REPLAY_COMPLETE_RULE: &str = "this must be the first wait on a fresh attachment, because wait_for and wait_for_after consume the marker";

/// Return the byte offset where this attachment's live stream begins.
///
/// This must be the FIRST wait on a fresh attachment: `wait_for` and
/// `wait_for_after` swallow `ReplayComplete`, so calling this helper after
/// either one can only time out. It bounds this attachment's initial
/// catch-up and nothing later. The supervisor emits this marker even when
/// the terminal has no history, so a fresh attachment always has a boundary to receive.
pub(crate) async fn wait_for_replay_complete(
    rx: &mut TermStream,
    seen: &mut Vec<u8>,
    secs: u64,
) -> usize {
    wait_for_replay_complete_inner(rx, seen, secs).await
}

/// Generic implementation for [`wait_for_replay_complete`], kept separate so
/// the marker boundary can be tested with a scripted source.
async fn wait_for_replay_complete_inner<S: TermSource>(
    rx: &mut S,
    seen: &mut Vec<u8>,
    secs: u64,
) -> usize {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(secs);
    loop {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        let grid = rx.is_grid();
        match tokio::time::timeout(remaining, rx.recv()).await {
            Ok(Some(TermEvent::Data(bytes))) => append_transcript(grid, seen, &bytes),
            Ok(Some(TermEvent::ReplayComplete)) => return seen.len(),
            Ok(Some(TermEvent::Detached(reason))) => {
                while let Ok(TermEvent::Data(bytes)) = rx.try_recv() {
                    append_transcript(grid, seen, &bytes);
                }
                panic!(
                    "stream ended ({reason}) before ReplayComplete; {REPLAY_COMPLETE_RULE}; transcript so far:\n{}",
                    String::from_utf8_lossy(seen)
                );
            }
            Ok(None) => panic!(
                "stream ended (closed) before ReplayComplete; {REPLAY_COMPLETE_RULE}; transcript so far:\n{}",
                String::from_utf8_lossy(seen)
            ),
            Err(_) => panic!(
                "timed out waiting for ReplayComplete; {REPLAY_COMPLETE_RULE}; transcript so far:\n{}",
                String::from_utf8_lossy(seen)
            ),
        }
    }
}

/// Remove terminal presentation escapes and snapshot-only row padding, so a
/// test can read terminal text without caring whether it arrived through the
/// attach snapshot or the live stream.
///
/// Lossy UTF-8 first, then every ECMA-48 escape sequence is removed whole.
/// The grammar covered: a CSI sequence (`ESC [`, then parameter bytes
/// `0x30..=0x3f` and intermediate bytes `0x20..=0x2f`, then one final byte
/// `0x40..=0x7e`) and a plain escape (`ESC`, zero or more intermediate bytes
/// `0x20..=0x2f`, then one final byte `0x30..=0x7e`), so `ESC(B` goes as a
/// unit, not as `ESC(` with a `B` left behind to glue onto a token. A
/// sequence the text cuts short (a lone trailing ESC, a CSI with no final
/// byte) is dropped up to the cut; an ESC followed by something that cannot
/// be a final byte (a non-ASCII character, say) drops only the ESC and keeps
/// the character intact. Then every line loses its trailing spaces and the
/// `\r` before its newline: that is the padding a snapshot row carries out
/// to the terminal width, which is not part of what any fixture printed.
///
/// What it does NOT do: it does not touch invalid bytes, because they are
/// already gone by the time text exists (that is what the live boundary from
/// [`wait_for_replay_complete`] is for), and it does not parse string-type
/// sequences such as OSC, because a redraw does not emit them and guessing at their terminators would risk swallowing real
/// output.
pub(crate) fn normalize_terminal_text(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let is_intermediate = |b: u8| (0x20..=0x2f).contains(&b);
    let mut out = String::with_capacity(text.len());
    let mut rest = text.as_ref();
    while let Some(at) = rest.find('\x1b') {
        out.push_str(&rest[..at]);
        let after = &rest.as_bytes()[at + 1..];
        let mut end = 0;
        if after.first() == Some(&b'[') {
            end = 1;
            while after
                .get(end)
                .is_some_and(|b| (0x30..=0x3f).contains(b) || is_intermediate(*b))
            {
                end += 1;
            }
            if after.get(end).is_some_and(|b| (0x40..=0x7e).contains(b)) {
                end += 1;
            }
        } else {
            while after.get(end).is_some_and(|b| is_intermediate(*b)) {
                end += 1;
            }
            if after.get(end).is_some_and(|b| (0x30..=0x7e).contains(b)) {
                end += 1;
            }
        }
        // `end` only ever advanced over ASCII bytes, so it is a char boundary.
        rest = &rest[at + 1 + end..];
    }
    out.push_str(rest);
    out.split('\n')
        .map(|line| line.trim_end_matches([' ', '\r']))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Wait for `needle` in the normalized terminal transcript.
///
/// This is opt-in because the default [`wait_for`] remains a raw matcher:
/// existing tests deliberately inspect escape sequences, including
/// bracketed-paste enablement and alternate-screen ordering. Keeping raw
/// matching as the default preserves those byte-level assertions while this
/// helper makes snapshot-shaped text indifferent to cursor addresses and
/// row padding.
// Opt-in primitive with no current caller, kept for the next test that reads
// a startup-printed row through the normalizer.
#[allow(dead_code)]
pub(crate) async fn wait_for_normalized(
    rx: &mut TermStream,
    seen: &mut Vec<u8>,
    needle: &str,
    secs: u64,
) {
    wait_for_normalized_inner(rx, seen, needle, secs).await;
}

/// Generic implementation for [`wait_for_normalized`], kept separate so
/// normalization-aware matching can share the same test seam as raw waits.
async fn wait_for_normalized_inner<S: TermSource>(
    rx: &mut S,
    seen: &mut Vec<u8>,
    needle: &str,
    secs: u64,
) {
    wait_until(rx, seen, secs, &format!("{needle:?}"), |seen| {
        normalize_terminal_text(seen).contains(needle)
    })
    .await;
}

/// Wait for an attachment's `Detached` notice and return it (reason and code).
///
/// Every takeover test needs this same wait, and the two failure modes it
/// distinguishes are exactly the ones a bug in the takeover path
/// produces: a stream that ends without any notice at all (the client was
/// torn down silently) versus one that simply never hears anything (the
/// incumbent was never kicked). Panicking with that distinction is the
/// point — an `Option` return would let a caller blur them.
pub(crate) async fn expect_detached(rx: &mut TermStream, secs: u64) -> Detach {
    tokio::time::timeout(Duration::from_secs(secs), async {
        while let Some(ev) = rx.recv().await {
            if let TermEvent::Detached(reason) = ev {
                return reason;
            }
        }
        panic!("attachment stream ended without a Detached notice");
    })
    .await
    .expect("timed out waiting for a Detached notice")
}

/// Pull the pid printed after `marker` (`"SELF-PID:"` or `"CHILD-PID:"`)
/// out of a fake-agent `spawner` transcript, panicking with the whole
/// transcript on any parse failure — a silent `0` or a wrong pid here
/// would make the process-tree-kill tests (in `session_lifecycle` and
/// the tab modules) pass or fail for reasons
/// unrelated to the code under test.
pub(crate) fn extract_pid(transcript: &[u8], marker: &str) -> u32 {
    let text = String::from_utf8_lossy(transcript);
    let after = text
        .find(marker)
        .unwrap_or_else(|| panic!("{marker} not found in transcript:\n{text}"))
        + marker.len();
    let digits: String = text[after..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits
        .parse()
        .unwrap_or_else(|_| panic!("could not parse a pid after {marker} in:\n{text}"))
}

/// Whether `pid` is gone in the sense that matters for a tree-kill test:
/// no `/proc` entry at all, or a zombie (`Z`) still waiting on a parent
/// that may never call `wait()` on it (the fake-agent `spawner` script
/// deliberately never reaps its own child — see that script's docs).
/// Treating a zombie as "gone" is what keeps this test from depending on
/// exactly which ancestor ends up reaping an orphan once its own parent
/// dies to the same tree-kill.
pub(crate) fn process_is_gone(pid: u32) -> bool {
    process_state(pid).is_none_or(|state| state == 'Z')
}

/// The state letter `/proc/<pid>/stat` gives a process (`R`, `S`, `T`,
/// `Z`, ...), or `None` when there is no such process. The one parser of
/// that file's state field in this suite.
pub(crate) fn process_state(pid: u32) -> Option<char> {
    let content = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let after_comm = content.rfind(')')?;
    content[after_comm + 1..]
        .split_whitespace()
        .next()?
        .chars()
        .next()
}

/// Poll until `pid` is in `state` (see [`process_state`]), failing the test
/// with the last state seen if it is not within `secs`, or if the process
/// is gone: what a test that stops a process with a signal waits on, since
/// a successful `kill` only says the signal was sent.
pub(crate) async fn wait_for_process_state(pid: u32, state: char, secs: u64) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(secs);
    loop {
        let seen = process_state(pid);
        if seen == Some(state) {
            return;
        }
        assert!(
            seen.is_some_and(|seen| seen != 'Z'),
            "pid {pid} went while waiting for state {state}"
        );
        assert!(
            tokio::time::Instant::now() < deadline,
            "pid {pid} was in state {seen:?}, not {state}, after {secs}s"
        );
        // sleep-ok: a signal's effect on the target's state is asynchronous; recheck the owned PID until the caller's deadline.
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// Poll until `pid` is gone (see `process_is_gone`), failing the test if
/// it never is. `kill_process_tree`'s SIGTERM/grace/SIGSTOP/SIGKILL
/// sequence is not instantaneous, so this is the only honest way to
/// observe its completion.
pub(crate) async fn wait_until_pid_gone(pid: u32, secs: u64) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(secs);
    loop {
        if process_is_gone(pid) {
            return;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "pid {pid} was still alive after {secs}s"
        );
        // sleep-ok: process teardown completes asynchronously; recheck the owned PID's disappearance until the caller's deadline.
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// Poll until a systemd user-manager scope `unit` is no longer known,
/// failing the test if it never is.
///
/// Shared by every scope-gated test that needs to confirm a torn-down
/// scope's unit was actually collected, rather than each inlining its own
/// poll loop (`.agents/test-authoring.md`'s "use shared polling helpers"
/// rule). By the time a delete RPC has returned success, the
/// production teardown path (`kill_scope`'s own `confirm_scope_gone` in
/// sweep.rs) should already have settled this — this wait is a small
/// margin for the manager's answer to lag by a beat, not a substitute for
/// that confirmation.
pub(crate) async fn wait_until_scope_gone(
    scopes: &farhelm_supervisor::scope::ScopeManager,
    unit: &str,
    secs: u64,
) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(secs);
    loop {
        if let Ok(false) = scopes.exists(unit).await {
            return;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "scope {unit} was still reported as existing after {secs}s"
        );
        // sleep-ok: poll the systemd user manager's own view of unit existence until it reports this scope collected.
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// Assert the premise of the `stubborn-threads` fake-agent fixture holds
/// for `pid` RIGHT NOW: the process is multithreaded, ignores SIGTERM, and
/// (when `unit` is given) is a member of that cgroup scope.
///
/// The systemd-255 scope-kill tests pass just as well on a host without
/// the quirk, so nothing in their outcome proves the fixture had the shape
/// that triggers it. A future edit that dropped the fixture's thread loop
/// or its `SIG_IGN`, or a launch-path change that left the agent outside
/// its scope, would leave those tests green while guarding nothing; this
/// is the `.agents/test-authoring.md` "assert the fixture premise" rule
/// for exactly that fixture. Read straight from `/proc` because all three
/// facts are kernel-reported and need no wait: the fixture sets them all
/// before it prints READY.
pub(crate) fn assert_stubborn_threads_premise(pid: u32, unit: Option<&str>) {
    let status = std::fs::read_to_string(format!("/proc/{pid}/status"))
        .unwrap_or_else(|e| panic!("test setup: reading /proc/{pid}/status: {e}"));
    let field = |name: &str| -> String {
        status
            .lines()
            .find_map(|line| line.strip_prefix(name))
            .unwrap_or_else(|| panic!("test setup: /proc/{pid}/status has no {name} line"))
            .trim()
            .to_string()
    };
    let threads: u32 = field("Threads:")
        .parse()
        .expect("test setup: Threads: must be a count");
    assert!(
        threads > 1,
        "test setup: the fixture must be multithreaded, but pid {pid} has {threads} thread(s)"
    );
    // `SigIgn` is a hex bitmask with signal N at bit N-1; SIGTERM is 15.
    let ignored =
        u64::from_str_radix(&field("SigIgn:"), 16).expect("test setup: SigIgn: must be a hex mask");
    assert!(
        ignored & (1 << (libc::SIGTERM - 1)) != 0,
        "test setup: the fixture must ignore SIGTERM, but pid {pid} has SigIgn {ignored:#x}"
    );
    if let Some(unit) = unit {
        let cgroup = std::fs::read_to_string(format!("/proc/{pid}/cgroup"))
            .unwrap_or_else(|e| panic!("test setup: reading /proc/{pid}/cgroup: {e}"));
        assert!(
            cgroup
                .lines()
                .any(|line| line.trim_end_matches('/').ends_with(&format!("/{unit}"))),
            "test setup: pid {pid} must be a member of scope {unit}; /proc/{pid}/cgroup says:\n{cgroup}"
        );
    }
}

/// Every currently-live pid whose parent is `parent`, read directly from
/// `/proc`. Used to discover a grandchild the fake-agent `spawner`
/// scripts never print themselves (only `SELF-PID`/`CHILD-PID`). Their
/// child is a shell that forks its `sleep` rather than becoming it, so the
/// process tree these tests kill is really three levels deep, and a test
/// that only checks the two printed pids cannot tell "killed the tree"
/// apart from "killed everything but the leaf".
fn children_of(parent: u32) -> Vec<u32> {
    let mut children = Vec::new();
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return children;
    };
    for entry in entries.flatten() {
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|s| s.parse::<u32>().ok())
        else {
            continue;
        };
        let Ok(content) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else {
            continue;
        };
        let Some(after_comm) = content.rfind(')') else {
            continue;
        };
        let Some(ppid) = content[after_comm + 1..]
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.parse::<u32>().ok())
        else {
            continue;
        };
        if ppid == parent {
            children.push(pid);
        }
    }
    children
}

/// Poll until `parent` has forked at least one child, returning its pid.
/// `spawner`'s child process is created via `std::process::Command::spawn`
/// (backed by `posix_spawn`), which returns once process creation has
/// SUCCEEDED — but that says nothing about how far the new process itself
/// has gotten. The race this closes is the child shell not yet having
/// forked its OWN `sleep` grandchild by the time we look, not anything
/// about when `spawn()` itself returns; this is the bounded wait for that,
/// rather than assuming the grandchild already exists the instant
/// `FAKE-AGENT READY` is seen.
pub(crate) async fn wait_for_child(parent: u32, secs: u64) -> u32 {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(secs);
    loop {
        if let Some(&pid) = children_of(parent).first() {
            return pid;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "pid {parent} never forked a child within {secs}s"
        );
        // sleep-ok: observe an actual child of this parent before a test can rely on that descendant existing.
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// Wait for a fixture-owned path to appear, without implying that its
/// contents or the service behind it are ready.
///
/// Disconnected fake-agent children signal by creating a file (see
/// `spawner-stubborn`); a spawned supervisor uses its socket path as a
/// separate construction boundary. A caller needing a parseable PID or
/// an accepting socket must use the corresponding stronger oracle.
pub(crate) async fn wait_for_file(path: &std::path::Path, secs: u64) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(secs);
    loop {
        if path.exists() {
            return;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "{} never appeared within {secs}s",
            path.display()
        );
        // sleep-ok: the fixture publishes this path asynchronously; existence is the caller's explicitly chosen boundary.
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// Poll `path` until it contains a parseable pid, returning it. Used to
/// read the reparenting daemon's own self-reported pid out of
/// `reparented.pid` — see `spawner-reparent`'s docs for why a file is the
/// only way to learn it at all.
pub(crate) async fn wait_for_pid_file(path: &std::path::Path, secs: u64) -> u32 {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(secs);
    loop {
        if let Ok(contents) = std::fs::read_to_string(path)
            && let Ok(pid) = contents.trim().parse::<u32>()
        {
            return pid;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "{} never contained a parseable pid within {secs}s",
            path.display()
        );
        // sleep-ok: a created PID file may precede its contents; retry until the fixture publishes a complete parseable identity.
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// Probe once for a usable systemd user manager, and hand back the
/// ALREADY-PROBED manager for the caller to inject via
/// `SupervisorSeams::scopes` — or `None`, with the existing loud skip,
/// when this host has none.
///
/// This used to be `cgroup_path_available`, a bare predicate backed by its
/// own throwaway `ScopeManager`. That meant every scope-gated test ran TWO
/// independent probes of the same host property: this one, and a second
/// one the supervisor under test would lazily run on ITS OWN manager at
/// first launch (`core.rs`'s `scope_selected`, via
/// `scope::ScopeManager::require`). Each probe retries a real
/// `systemd-run`/`systemctl` round trip inside a shared 15s budget, so two
/// probes racing a loaded user manager can disagree: one sees the manager
/// answer in time, the other times out and refuses the launch. The test
/// would then flake — not because scoping was broken, but because its own
/// precondition check and the supervisor's lazy probe asked the same
/// question twice and got two different answers. (Flaked for real in CI on
/// 2026-08-03, when such a launch still ran unscoped.)
///
/// Handing back the same `Arc<ScopeManager>` this function already probed,
/// for injection into a supervisor's seams, collapses the two probes into
/// one verdict: whichever supervisor is built with THIS `Arc` gets a cached
/// "usable" that is never taken back, so any of its calls that reach
/// the manager — `require` (which `scope_selected` reads at launch),
/// but equally `exists`/`kill` (which the stop path's `kill_scope` reads,
/// see sweep.rs) — can only ever agree with what this function saw, never
/// re-probe and never re-race. The one probe still runs through the
/// production entry point (`ScopeManager::for_platform().available()`) rather
/// than a hand-rolled `which systemd-run`, so it keeps asking the same
/// question the supervisor asks, by the same experiment.
///
/// The guarantee is per-`Arc`, not per-test: a test that builds a SECOND
/// supervisor (a restart) and does not thread this same `Arc` into ITS
/// seams gets a fresh, unprobed `ScopeManager` for that supervisor, and
/// the two-probe race reopens there instead — `exists`/`kill` trigger
/// their own first-touch probe exactly as `available` does, independent
/// of whether some OTHER `ScopeManager` already answered the same
/// question. Callers that restart a supervisor mid-test must reuse the
/// probed manager on every construction, not just the first.
///
/// The residual this does NOT close: a manager that dies AFTER this probe
/// succeeds but before the launch's own `systemd-run` runs. That is the
/// product's own documented residual (`scope::ScopeManager`'s doc comment
/// on the cached verdict), not a test-harness gap — production has the
/// identical exposure between a supervisor's first launch and its Nth, and
/// engineering the test around it would mean proving a stronger guarantee
/// here than the code under test actually makes.
///
/// `#[ignore]` would be the obvious alternative and is the wrong one
/// (PLAN_M3.md item 10 says so explicitly): an ignored test is ignored
/// everywhere, including on the development hosts where the scope path is
/// the whole point. The message reaches CI's transcript because the test
/// step runs with `--show-output` (see `.github/workflows/ci.yml`).
pub(crate) async fn probed_scope_manager(
    test: &str,
) -> Option<Arc<farhelm_supervisor::scope::ScopeManager>> {
    probe_scope_manager(
        test,
        farhelm_supervisor::scope::ScopeManager::for_platform(),
    )
    .await
}

/// Gate a scope test on the manager it will inject, including any seam the
/// test installs. The same instance carries the probe verdict into the launch.
pub(crate) async fn probe_scope_manager(
    test: &str,
    scopes: farhelm_supervisor::scope::ScopeManager,
) -> Option<Arc<farhelm_supervisor::scope::ScopeManager>> {
    let scopes = Arc::new(scopes);
    if scopes.available().await {
        return Some(scopes);
    }
    eprintln!(
        "SKIPPED {test}: this host has no usable systemd user manager, so nothing here covers \
         running a session in a systemd scope (PLAN_M3.md item 10), which is the only way \
         Farhelm runs one on Linux; the rest of this suite runs with scopes turned off"
    );
    None
}

/// [`probed_scope_manager`] plus the harness built from its verdict — the
/// entry point every scope-gated test wants EXCEPT one that goes on to
/// build a second supervisor (a restart) of its own, which needs the raw
/// `Arc` back to inject into that construction too. Bundling the common
/// case here (rather than making every caller repeat the probe-then-seam
/// plumbing) keeps that plumbing in one place while still handing back the
/// `Arc` for the one caller that needs it twice.
///
/// Returns `None`, after the existing loud skip, on a host with no usable
/// systemd user manager.
pub(crate) async fn scope_gated_harness(
    test: &str,
) -> Option<(Harness, Arc<farhelm_supervisor::scope::ScopeManager>)> {
    scope_gated_harness_with(test, SupervisorSeams::default()).await
}

/// [`scope_gated_harness`] built on `base`, whose scope manager the probed
/// one replaces.
async fn scope_gated_harness_with(
    test: &str,
    base: SupervisorSeams,
) -> Option<(Harness, Arc<farhelm_supervisor::scope::ScopeManager>)> {
    let scopes = probed_scope_manager(test).await?;
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            scopes: scopes.clone(),
            ..base
        },
    )
    .await;
    Some((h, scopes))
}

/// SIGKILLs a pid on drop — failure-safe cleanup for the one fixture
/// `MarkerCleanupGuard` cannot reach.
///
/// The cloaked daemon (`Script::SpawnerCloaked`) carries no marker by
/// construction, so the marker sweep this file's other guard performs
/// would never find it; and on a host without a user manager it is
/// expected to SURVIVE the stop under test. Its own 120s self-expiry is
/// the backstop under this, not a substitute for it.
pub(crate) struct PidKillGuard {
    pid: u32,
    /// The pid's `/proc` start time when this guard was armed.
    ///
    /// Validated again before signaling, exactly as the production sweep
    /// does (`signal_validated` in service.rs). Not paranoia here: this
    /// guard's whole purpose is to clean up a pid the test EXPECTS to be
    /// killed by the code under test, so by the time `Drop` runs the number
    /// is usually free — and a test host busy enough to run this suite is
    /// exactly a host recycling pids. SIGKILLing an unrelated process
    /// because its number came up is not an acceptable cost of tidiness.
    starttime: Option<u64>,
}

impl PidKillGuard {
    pub(crate) fn arm(pid: u32) -> PidKillGuard {
        PidKillGuard {
            pid,
            starttime: proc_starttime(pid),
        }
    }
}

impl Drop for PidKillGuard {
    fn drop(&mut self) {
        if self.starttime.is_none() || proc_starttime(self.pid) != self.starttime {
            return;
        }
        // SAFETY: `libc::kill` validates the pid itself; one that is already
        // gone yields an ignorable errno.
        unsafe {
            libc::kill(self.pid as libc::pid_t, libc::SIGKILL);
        }
    }
}

/// A pid's `/proc` start time (field 22 of `stat`), or `None` if it cannot
/// be read.
///
/// The identity half of a `(pid, starttime)` pair: pids repeat, this does
/// not. Parsed from after the LAST `)` because `comm` can contain both
/// spaces and parentheses — the same rule the supervisor's own `parse_stat`
/// follows, restated here rather than shared because a test reaching into
/// private production internals to check production would prove less.
pub(crate) fn proc_starttime(pid: u32) -> Option<u64> {
    let raw = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let tail = &raw[raw.rfind(')')? + 1..];
    tail.split_whitespace().nth(19)?.parse().ok()
}

/// A marked process spawned OUTSIDE the session's cgroup, killed and
/// reaped on drop.
///
/// Makes invocation or omission of the marker sweep observable. This
/// process carries the session marker but belongs to neither its scope
/// nor its terminal's descendant tree. A scoped Stop must leave it alive;
/// an unscoped Stop finds it through the marker. A cloaked daemon inside
/// the scope provides the complementary proof of scope cleanup.
///
/// Owns the `Child` rather than handing back a bare pid so the zombie is
/// reaped: this IS a child of the test process, and the sweep under test
/// only kills it — somebody still has to `wait()`.
pub(crate) struct MarkedDecoy(std::process::Child);

impl MarkedDecoy {
    /// `Command::env` sets the CHILD's environment, never this process's,
    /// which is the repo rule this file lives under. `sleep 120` bounds the
    /// leak if the test dies before its own cleanup runs.
    ///
    /// The kind markers are scrubbed because the test runner itself may be
    /// running inside a Farhelm session — the ordinary state of an agent
    /// developing farhelm on a farhelm-supervised box — where
    /// `FARHELM_AGENT_ID` (or, from a tab, `FARHELM_TAB_ID`) sits in the
    /// runner's own environment. A decoy inheriting either marker is no
    /// longer the legacy shape it exists to embody (session marker, no
    /// kind marker): the sweep's any-agent/any-tab rules read the
    /// inherited marker as "already claimed by someone else's launch" and
    /// the legacy bucket correctly refuses it, timing out both
    /// sweep-backstop tests. (The spawn-CLI tests take the same child-only
    /// precaution for the different trio of variables they care about —
    /// session id, token, supervisor socket.)
    ///
    /// Split from [`MarkedDecoy::spawn`] so a test can assert the
    /// CONFIGURED environment operations via `Command::get_envs` — the
    /// scrub only changes a child's actual environment on a host whose
    /// runner carries the markers, so inspecting a live child would prove
    /// nothing on clean CI, while the builder's op list is the same
    /// everywhere.
    pub(crate) fn command(session_id: &str) -> std::process::Command {
        let mut command = std::process::Command::new("sh");
        command
            .arg("-c")
            .arg("sleep 120")
            .env("FARHELM_SESSION_ID", session_id)
            .env_remove("FARHELM_AGENT_ID")
            .env_remove("FARHELM_TAB_ID")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        command
    }

    /// Launch [`MarkedDecoy::command`]'s spec, owning the `Child` so the
    /// zombie is reaped on drop (see the struct docs).
    pub(crate) fn spawn(session_id: &str) -> MarkedDecoy {
        MarkedDecoy(
            Self::command(session_id)
                .spawn()
                .expect("spawning the marked decoy"),
        )
    }

    /// Launch a decoy that is this session's agent by its agent marker and a
    /// tab's process by its tab marker.
    ///
    /// An agent of a Farhelm that runs inside a Farhelm tab would look like
    /// this if its launch stopped removing the outer tab's marker (R-17VA6).
    ///
    /// `foreign_tab` must be no tab of the session. Stop also closes the
    /// session's tabs, each by its own ID, so a decoy that named one of them
    /// would be ended by that close and show nothing about the agent's sweep.
    pub(crate) fn spawn_agent_with_foreign_tab(session_id: &str, foreign_tab: &str) -> MarkedDecoy {
        MarkedDecoy(
            Self::command(session_id)
                .env("FARHELM_AGENT_ID", session_id)
                .env("FARHELM_TAB_ID", foreign_tab)
                .spawn()
                .expect("spawning the marked decoy with a foreign tab marker"),
        )
    }

    /// Wait until the decoy's environment shows every `NAME=value` entry in
    /// `markers`, failing the test if it doesn't within ten seconds.
    ///
    /// For the premise of a sweep test: a decoy without the markers it was
    /// given would be found, or missed, for another reason than the test's.
    /// It polls because the decoy's shell may replace itself with its
    /// `sleep`, and a read at that moment can show no environment.
    pub(crate) async fn wait_until_marked(&self, markers: &[String]) {
        let pid = self.pid();
        let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
        loop {
            let environ = std::fs::read(format!("/proc/{pid}/environ")).unwrap_or_default();
            let shown: Vec<_> = environ
                .split(|&byte| byte == 0)
                .map(String::from_utf8_lossy)
                .filter(|entry| entry.starts_with("FARHELM_"))
                .collect();
            if markers
                .iter()
                .all(|marker| shown.iter().any(|entry| entry == marker))
            {
                return;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "test setup: decoy {pid} (gone: {}) shows {shown:?} instead of {markers:?}",
                process_is_gone(pid)
            );
            // sleep-ok: nothing reports the end of a process's exec; recheck the decoy until the deadline.
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    pub(crate) fn pid(&self) -> u32 {
        self.0.id()
    }
}

impl Drop for MarkedDecoy {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Failure-safe cleanup for tests whose fixtures can leave marked
/// processes running when an assertion panics before `stop`/`delete` is
/// ever called (or before it completes). `Drop` runs even during a panic
/// unwind, so holding one of these for the duration of a test guarantees
/// a best-effort SIGKILL sweep of anything still carrying the session's
/// marker, regardless of where the test failed — the fixtures' own
/// self-expiry bounds (see `Script::SpawnerForkStorm`'s docs) are the
/// backstop under THIS, for the one case even a `Drop` cannot reach: the
/// whole test process being killed externally (a CI timeout, say) before
/// unwinding ever runs.
///
/// Deliberately synchronous (plain `libc::kill`, no starttime validation
/// like `kill_process_tree`'s production sweep): this is test cleanup for
/// a session id that is scoped to this one test and never reused, not a
/// production code path sharing a host with unrelated processes, so the
/// pid-reuse residual that motivates that validation elsewhere does not
/// apply here with any practical likelihood.
pub(crate) struct MarkerCleanupGuard {
    session_id: String,
}

impl MarkerCleanupGuard {
    pub(crate) fn new(session_id: impl Into<String>) -> Self {
        Self {
            session_id: session_id.into(),
        }
    }
}

impl Drop for MarkerCleanupGuard {
    fn drop(&mut self) {
        for pid in marked_pids(&self.session_id) {
            // SAFETY: `libc::kill` validates `pid` itself; a pid that is
            // already gone or not ours simply yields an ignorable errno.
            unsafe {
                libc::kill(pid as libc::pid_t, libc::SIGKILL);
            }
        }
    }
}

/// Every currently-live pid whose `/proc/<pid>/environ` carries an exact
/// `FARHELM_SESSION_ID=<id>` entry — the test-side mirror of the
/// supervisor's own marker scan (`environ_contains_marker` in
/// service.rs), used here to assert nothing survives a stop, independent
/// of ancestry.
pub(crate) fn marked_pids(session_id: &str) -> Vec<u32> {
    let marker = format!("FARHELM_SESSION_ID={session_id}");
    let mut pids = Vec::new();
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return pids;
    };
    for entry in entries.flatten() {
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|s| s.parse::<u32>().ok())
        else {
            continue;
        };
        let Ok(environ) = std::fs::read(format!("/proc/{pid}/environ")) else {
            continue;
        };
        if environ
            .split(|&b| b == 0)
            .any(|entry| entry == marker.as_bytes())
        {
            pids.push(pid);
        }
    }
    pids
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    /// Omitting default blank cells from the wire must not join words in
    /// a transcript match. The gap starts after the wide glyph's last cell.
    #[farhelm_testtrace::test]
    fn a_grid_row_keeps_the_gap_between_runs() {
        use farhelm_proto::grid::{Row, Run, Style};
        let run = |col, width, text: &str| Run {
            col,
            width,
            text: text.to_owned(),
            style: Style::PLAIN,
            link: None,
        };
        let row = Row {
            wraps: false,
            wide_wrap_padding: false,
            runs: vec![run(0, 2, "界"), run(3, 1, ">")],
        };
        assert_eq!(grid_row_text(&row), "界 >");
    }

    /// One scripted answer from the injectable listing seam.
    ///
    /// A pending answer models an RPC that accepted its request but never
    /// replied, which is the failure shape the outer polling budget exists to
    /// bound. Completed answers keep empty and non-empty observations
    /// distinct in the timeout assertions below.
    enum ScriptedListingReply {
        Completed(anyhow::Result<Vec<SessionInfo>>),
        Pending,
    }

    /// Build an otherwise unremarkable row whose id and title make timeout
    /// diagnostics useful to these tests.
    fn scripted_session(id: &str, title: &str) -> SessionInfo {
        SessionInfo {
            persistent_hook_setup: Default::default(),
            tracking_skip: None,
            terminal_missing: false,
            unsaved_conversation: None,
            launch_order: Default::default(),
            screen_yolo: false,
            permission_summary: None,
            claude_trust_prompt: false,
            unknown_authoritative: false,
            workspace_trust_prompt: false,
            agent_instance: None,
            restart_settling: false,
            has_background_work: false,
            background_work_unknown: false,
            agent_kind: farhelm_proto::AgentKind::Generic,
            id: id.to_string(),
            title: title.to_string(),
            created_at: 1_700_000_000,
            last_activity_at: 1_700_000_000,
            last_work_started_at: 0,
            creation_seq: None,
            cwd: format!("/{id}"),
            canonical_cwd: None,
            invocation: "agent".to_string(),
            launch: farhelm_proto::SessionLaunch::plain_command("agent"),
            status: SessionStatus::Running,
            annotation: None,
            restart_offer: Default::default(),
            tabs: Vec::new(),
            github_repo: None,
            working_copy: None,
            notifications: Vec::new(),
        }
    }

    /// Turn a finite response script into the request closure the polling
    /// core accepts, without involving a real `SupervisorClient`.
    fn scripted_listing_request(
        mut script: VecDeque<ScriptedListingReply>,
    ) -> impl FnMut() -> Pin<
        Box<dyn std::future::Future<Output = anyhow::Result<Vec<SessionInfo>>> + Send>,
    > {
        move || {
            let reply = script
                .pop_front()
                .expect("the listing helper made an unexpected request");
            Box::pin(async move {
                match reply {
                    ScriptedListingReply::Completed(reply) => reply,
                    ScriptedListingReply::Pending => std::future::pending().await,
                }
            })
        }
    }

    /// Await a helper task under a larger virtual-time budget and recover its
    /// panic text. If the helper loses its own deadline, this guard advances
    /// paused Tokio time and aborts the stuck task instead of hanging the
    /// test process.
    async fn expect_listing_panic(
        mut task: tokio::task::JoinHandle<Vec<SessionInfo>>,
        expected: &str,
    ) -> String {
        match tokio::time::timeout(Duration::from_secs(2), &mut task).await {
            Ok(Err(error)) if error.is_panic() => {
                let panic = error.into_panic();
                let message = panic
                    .downcast_ref::<String>()
                    .map(String::as_str)
                    .or_else(|| panic.downcast_ref::<&str>().copied())
                    .unwrap_or("non-string panic payload");
                assert!(
                    message.contains(expected),
                    "panic must mention {expected:?}, got {message:?}"
                );
                message.to_string()
            }
            Ok(Err(error)) => panic!("listing helper task was cancelled: {error}"),
            Ok(Ok(_)) => panic!("listing helper unexpectedly returned successfully"),
            Err(_) => {
                task.abort();
                let _ = task.await;
                panic!("listing helper exceeded the outer virtual-time guard")
            }
        }
    }

    /// A request that never replies has no completed listing to show, and the
    /// helper's budget must cancel that pending wait rather than waiting for a
    /// transport-level timeout that this test does not control.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn listing_wait_times_out_when_the_first_request_never_completes() {
        let script = VecDeque::from([ScriptedListingReply::Pending]);
        let task = tokio::spawn(wait_for_listing_with(
            scripted_listing_request(script),
            1,
            "first request pending",
            |_| false,
        ));
        expect_listing_panic(task, "no completed listing").await;
    }

    /// An empty reply is an observation, unlike a request that never
    /// completed. A later stuck request must retain that distinction in its
    /// timeout diagnostic instead of reporting the empty list as no result.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn listing_wait_retains_an_empty_reply_before_a_later_request_stalls() {
        let script = VecDeque::from([
            ScriptedListingReply::Completed(Ok(Vec::new())),
            ScriptedListingReply::Pending,
        ]);
        let task = tokio::spawn(wait_for_listing_with(
            scripted_listing_request(script),
            1,
            "later request pending",
            |_| false,
        ));
        expect_listing_panic(task, "last listing: []").await;
    }

    /// One deadline covers the whole polling loop, not each request in
    /// isolation. The first complete listing starts neither a replacement
    /// budget nor a fresh diagnostic baseline before the next request stalls.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn listing_wait_keeps_one_budget_across_a_completed_listing_and_stall() {
        let script = VecDeque::from([
            ScriptedListingReply::Completed(Ok(vec![scripted_session(
                "observed-session",
                "still-not-ready",
            )])),
            ScriptedListingReply::Pending,
        ]);
        let started = tokio::time::Instant::now();
        let task = tokio::spawn(wait_for_listing_with(
            scripted_listing_request(script),
            1,
            "one budget across requests",
            |_| false,
        ));
        let message = expect_listing_panic(task, "last listing").await;
        assert!(message.contains("observed-session"));
        assert!(message.contains("still-not-ready"));
        assert_eq!(
            tokio::time::Instant::now().duration_since(started),
            Duration::from_secs(1),
            "an unsatisfied reply must not renew the helper's whole polling budget"
        );
    }

    /// A later completed reply returns every row from that one observation,
    /// rather than only the matching row the predicate used to settle.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn listing_wait_returns_the_complete_reply_that_eventually_matches() {
        let initial = vec![scripted_session("first", "still-not-ready")];
        let matching = vec![
            scripted_session("first", "still-not-ready"),
            scripted_session("target", "ready"),
        ];
        let script = VecDeque::from([
            ScriptedListingReply::Completed(Ok(initial)),
            ScriptedListingReply::Completed(Ok(matching.clone())),
        ]);

        let listed = wait_for_listing_with(
            scripted_listing_request(script),
            1,
            "target appeared",
            |sessions| sessions.iter().any(|session| session.id == "target"),
        )
        .await;
        assert_eq!(listed, matching);
    }

    /// Request errors are terminal evidence for this helper. Retrying them
    /// would delay the useful error and hide a broken list connection behind a
    /// timeout that says nothing about its cause.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn listing_wait_reports_an_rpc_error_without_retrying() {
        let script = VecDeque::from([ScriptedListingReply::Completed(Err(anyhow::anyhow!(
            "scripted RPC failure"
        )))]);
        let task = tokio::spawn(wait_for_listing_with(
            scripted_listing_request(script),
            1,
            "rpc error",
            |_| false,
        ));
        expect_listing_panic(task, "scripted RPC failure").await;
    }

    /// The first request remains immediate, including at a zero-second
    /// budget. This preserves a useful one-shot assertion when its reply is
    /// already ready while still bounding every request that has to wait.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn listing_wait_allows_an_immediately_ready_zero_second_reply() {
        let expected = vec![scripted_session("ready", "immediate")];
        let script = VecDeque::from([ScriptedListingReply::Completed(Ok(expected.clone()))]);
        let listed = wait_for_listing_with(
            scripted_listing_request(script),
            0,
            "immediately ready listing",
            |_| true,
        )
        .await;
        assert_eq!(listed, expected);
    }

    /// A deterministic event source for testing wait behavior without a
    /// production `TermStream`, which has no public constructor.
    struct ScriptedSource {
        events: VecDeque<TermEvent>,
        pending: bool,
    }

    impl ScriptedSource {
        /// Build a source that returns the supplied events in order.
        fn new(events: impl IntoIterator<Item = TermEvent>) -> Self {
            Self {
                events: events.into_iter().collect(),
                pending: false,
            }
        }

        /// Build a source whose receive operation remains pending until the
        /// caller's timeout expires.
        fn pending() -> Self {
            Self::then_pending([])
        }

        /// Build a source that delivers `events` in order and then stays
        /// pending, the shape of a live attachment that has gone quiet:
        /// what a wait sees when the thing it waits for never comes.
        fn then_pending(events: impl IntoIterator<Item = TermEvent>) -> Self {
            Self {
                events: events.into_iter().collect(),
                pending: true,
            }
        }
    }

    impl TermSource for ScriptedSource {
        async fn recv(&mut self) -> Option<TermEvent> {
            match self.events.pop_front() {
                Some(event) => Some(event),
                None if self.pending => std::future::pending().await,
                None => None,
            }
        }

        fn try_recv(&mut self) -> Result<TermEvent, tokio::sync::mpsc::error::TryRecvError> {
            self.events
                .pop_front()
                .ok_or(tokio::sync::mpsc::error::TryRecvError::Empty)
        }
    }

    /// The normalizer must remove complete CSI and two-byte escapes without
    /// leaving a final byte glued to the first meaningful token.
    #[farhelm_testtrace::test]
    fn normalize_terminal_text_removes_whole_sequences_and_nothing_else() {
        assert_eq!(normalize_terminal_text(b"\x1b(B61 7f"), "61 7f");
        assert_eq!(normalize_terminal_text(b"\x1b[1A61"), "61");
        assert_eq!(normalize_terminal_text(b"\x1b[?25f61 \x1b[0m7a"), "61 7a");
        assert_eq!(normalize_terminal_text(b"\x1b=61"), "61");
        assert_eq!(normalize_terminal_text(b"61\x1b"), "61");
        assert_eq!(normalize_terminal_text(b"61\x1b[2;1"), "61");
        assert_eq!(normalize_terminal_text("\x1bé 61".as_bytes()), "é 61");
        assert_eq!(normalize_terminal_text(b"plain 61 7f"), "plain 61 7f");
    }

    /// Snapshot rows contain terminal positioning and width padding; the
    /// normalized form must expose only the text a test means to read.
    #[farhelm_testtrace::test]
    fn normalize_terminal_text_trims_snapshot_row_padding() {
        assert_eq!(
            normalize_terminal_text(b"\x1b[2;1HREADY       \r\nPROMPT   \r\n"),
            "READY\nPROMPT\n"
        );
    }

    /// The returned replay boundary must point exactly between the initial
    /// catch-up bytes and the first live event.
    #[farhelm_testtrace::test]
    async fn wait_for_replay_complete_returns_pre_marker_offset() {
        let mut source = ScriptedSource::new([
            TermEvent::Data(b"snapshot".to_vec()),
            TermEvent::ReplayComplete,
            TermEvent::Data(b"live".to_vec()),
        ]);
        let mut seen = Vec::new();
        let live_from = wait_for_replay_complete_inner(&mut source, &mut seen, 1).await;
        assert_eq!(live_from, b"snapshot".len());
        assert_eq!(seen, b"snapshot");
    }

    /// A detach before the marker must explain that the helper was required
    /// to be the first wait on this fresh attachment.
    #[farhelm_testtrace::test]
    #[should_panic(expected = "this must be the first wait on a fresh attachment")]
    async fn wait_for_replay_complete_reports_missing_marker_rule() {
        let mut source = ScriptedSource::new([
            TermEvent::Data(b"snapshot".to_vec()),
            TermEvent::Detached(Detach::other("taken over")),
        ]);
        let mut seen = Vec::new();
        let _ = wait_for_replay_complete_inner(&mut source, &mut seen, 1).await;
    }

    /// Raw waits must match a needle split across independently delivered
    /// terminal chunks.
    #[farhelm_testtrace::test]
    async fn wait_for_matches_across_chunk_boundaries() {
        let mut source = ScriptedSource::new([
            TermEvent::Data(b"nee".to_vec()),
            TermEvent::Data(b"dle".to_vec()),
        ]);
        let mut seen = Vec::new();
        wait_for_inner(&mut source, &mut seen, "needle", 1).await;
        assert_eq!(seen, b"needle");
    }

    /// An ordinary wait timeout must name the raw needle that was missing.
    #[farhelm_testtrace::test]
    #[should_panic(expected = "timed out waiting for \"needle\"")]
    async fn wait_for_timeout_names_needle() {
        let mut source = ScriptedSource::pending();
        let mut seen = Vec::new();
        wait_for_inner(&mut source, &mut seen, "needle", 0).await;
    }

    /// Ordered waits must preserve the requirement that the second marker
    /// occurs after the first, even when both arrive in separate chunks.
    #[farhelm_testtrace::test]
    async fn wait_for_after_matches_across_chunk_boundaries() {
        let mut source = ScriptedSource::new([
            TermEvent::Data(b"first".to_vec()),
            TermEvent::Data(b"then".to_vec()),
        ]);
        let mut seen = Vec::new();
        wait_for_after_inner(&mut source, &mut seen, "first", "then", 1).await;
        assert_eq!(seen, b"firstthen");
    }

    /// An ordered wait timeout must retain both marker labels in its
    /// diagnostic so the missing ordering edge is identifiable.
    #[farhelm_testtrace::test]
    #[should_panic(expected = "timed out waiting for \"then\" after \"first\"")]
    async fn wait_for_after_timeout_names_markers() {
        let mut source = ScriptedSource::pending();
        let mut seen = Vec::new();
        wait_for_after_inner(&mut source, &mut seen, "first", "then", 0).await;
    }

    /// The normalized wait must match a needle that exists ONLY after
    /// escape removal and row-padding trim, across chunk boundaries, while
    /// leaving the raw bytes in `seen` for any later byte-level assertion.
    /// A raw `contains` implementation, or one that normalizes only the
    /// newest chunk, fails this.
    #[farhelm_testtrace::test]
    async fn wait_for_normalized_matches_only_after_normalization() {
        let mut source = ScriptedSource::new([
            TermEvent::Data(b"\x1b[2;1HREA".to_vec()),
            TermEvent::Data(b"DY     \r\n".to_vec()),
        ]);
        let mut seen = Vec::new();
        wait_for_normalized_inner(&mut source, &mut seen, "READY\n", 1).await;
        assert_eq!(seen, b"\x1b[2;1HREADY     \r\n");
        assert!(!String::from_utf8_lossy(&seen).contains("READY\n"));
    }

    /// The first-wait rule, exercised the way it is actually broken: a
    /// `wait_for` consumes the marker, and the boundary wait after it can
    /// only time out. Its timeout must name the rule, because a bare
    /// "timed out waiting for ReplayComplete" reads like a supervisor bug.
    #[farhelm_testtrace::test]
    #[should_panic(expected = "timed out waiting for ReplayComplete; this must be the first wait")]
    async fn wait_for_replay_complete_after_a_consuming_wait_names_the_rule() {
        let mut source = ScriptedSource::then_pending([
            TermEvent::Data(b"snapshot".to_vec()),
            TermEvent::ReplayComplete,
            TermEvent::Data(b"FAKE-AGENT READY".to_vec()),
        ]);
        let mut seen = Vec::new();
        wait_for_inner(&mut source, &mut seen, "READY", 1).await;
        let _ = wait_for_replay_complete_inner(&mut source, &mut seen, 0).await;
    }

    /// A `Detached` ends the stream but is not itself a failure: data still
    /// queued behind it is drained and the predicate gets one last chance,
    /// because an agent's final output and the terminal-ended detach race.
    /// Dropping either the drain or the recheck would revive that race.
    #[farhelm_testtrace::test]
    async fn wait_for_finds_a_needle_queued_behind_detached() {
        let mut source = ScriptedSource::new([
            TermEvent::Data(b"bye".to_vec()),
            TermEvent::Detached(Detach::other("the terminal ended")),
            TermEvent::Data(b" needle".to_vec()),
        ]);
        let mut seen = Vec::new();
        wait_for_inner(&mut source, &mut seen, "needle", 1).await;
        assert_eq!(seen, b"bye needle");
    }
}
