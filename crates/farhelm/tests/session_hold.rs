//! Process-level proof that a new session's window holds its version of
//! Farhelm through the login shell's startup, with the real `farhelm`
//! binary in a fake Mac app layout (see `farhelm_supervisor::session_hold`).
//!
//! The hold step's whole point is a hand-off between processes that replace
//! one another in place: the hold step becomes the shell, which becomes the
//! launch shim, while a detached keeper keeps the version locked in between.
//! None of that can be observed in one process, so each test runs the real
//! hold step (or launch shim) as a child, with a small `sh` script standing
//! in for the user's login shell, and watches the version's lock from
//! outside the way an install would: with an exclusive no-wait attempt.
//!
//! Every test owns its children through [`ChildGuard`] and bounds every
//! read and wait, so a hung program fails the test instead of hanging it.

mod cli_support;

use std::fs::{File, TryLockError};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// Generous bound for anything a test waits on; the programs here answer
/// in well under a second.
const DEADLINE: Duration = Duration::from_secs(30);

/// A session id for one test's launch files. Unique per test because the
/// tests run concurrently and one of them finds the keeper by its session
/// marker; a shared id would find every test's keeper.
fn session_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

/// A fake app bundle holding one version, 1.2.3, whose `farhelm` is a copy
/// of the binary under test, plus a launch directory beside it. Returns the
/// version's program and the path a launch spec for `session` would have
/// (the hold step never reads the spec, so it is not written).
fn fake_layout(root: &Path, session: &str) -> (PathBuf, PathBuf) {
    let version = root.join("Farhelm.app/Contents/Versions/1.2.3");
    std::fs::create_dir_all(&version).expect("fixture: version folder");
    std::fs::create_dir_all(root.join("Farhelm.app/Contents/MacOS")).expect("fixture: MacOS");
    let program = version.join("farhelm");
    std::fs::copy(env!("CARGO_BIN_EXE_farhelm"), &program).expect("fixture: the version's farhelm");
    let launch = root.join("state/launch");
    std::fs::create_dir_all(&launch).expect("fixture: launch dir");
    (program, launch.join(format!("{session}.0.json")))
}

/// Whether an exclusive no-wait attempt on `program` (what pruning and
/// uninstall do) fails because someone holds the version. A successful
/// attempt is released at once.
fn version_is_held(program: &Path) -> bool {
    let probe = File::open(program).expect("open the version's program");
    matches!(probe.try_lock(), Err(TryLockError::WouldBlock))
}

/// Poll until `program`'s version is no longer held, failing at the
/// deadline with `what`.
fn wait_until_released(program: &Path, deadline: Instant, what: &str) {
    while version_is_held(program) {
        assert!(
            Instant::now() < deadline,
            "{what}: still held at the deadline"
        );
        // sleep-ok: polling interval while waiting for the keeper to exit, bounded by the deadline above.
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The hold step's command for `program` and `spec`, running `script` under
/// `sh` in place of the login shell, with `args` as its positional
/// parameters. Stray version-lock and session variables from the test's own
/// environment are removed, so the child sees only what the hold step sets.
fn hold_command(program: &Path, spec: &Path, script: &str, args: &[&Path]) -> Command {
    let mut command = Command::new(program);
    command
        .args(["internal", "hold"])
        .arg(spec)
        .args(["--", "/bin/sh", "-c", script, "sh"])
        .args(args)
        .env_remove("FARHELM_VERSION_LOCK_FD")
        .env_remove("FARHELM_SESSION_ID")
        .env_remove("FARHELM_AGENT_ID");
    command
}

/// A child process the test owns: killed and reaped when dropped, so no
/// failure path leaves it running.
struct ChildGuard(Child);

impl ChildGuard {
    /// Wait for the child to exit, at most until `deadline`.
    fn wait_until(&mut self, deadline: Instant, what: &str) -> ExitStatus {
        loop {
            if let Some(status) = self.0.try_wait().expect("poll the child") {
                return status;
            }
            assert!(
                Instant::now() < deadline,
                "{what}: still running at the deadline"
            );
            // sleep-ok: polling interval while waiting for a child's exit, bounded by the deadline above.
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn stdin(&mut self) -> &mut ChildStdin {
        self.0.stdin.as_mut().expect("the child's stdin is piped")
    }
}

impl Drop for ChildGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Read one line from `reader` on a helper thread, at most 4 KiB, waiting
/// at most until `deadline`. `None` means end of input before a line.
fn read_line_by(
    reader: impl Read + Send + 'static,
    deadline: Instant,
    what: &str,
) -> Option<String> {
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        let mut line = String::new();
        let read = BufReader::new(reader.take(4096)).read_line(&mut line);
        let _ = send.send(read.map(|n| (n, line)));
    });
    let timeout = deadline.saturating_duration_since(Instant::now());
    match receive.recv_timeout(timeout) {
        Ok(Ok((0, _))) => None,
        Ok(Ok((_, line))) => Some(line),
        Ok(Err(error)) => panic!("{what}: reading failed: {error}"),
        Err(_) => panic!("{what}: no line before the deadline"),
    }
}

/// The pid a mark file holds, if it exists and holds one.
fn mark_pid(path: &Path) -> Option<u32> {
    std::fs::read_to_string(path).ok()?.trim().parse().ok()
}

/// The whole hand-off, in the order the design requires. While the shell's
/// startup runs, the version is held although the shell itself holds no
/// lock and was handed no lock variable, so only the keeper can be holding
/// it; the "held" mark names the terminal's root process. Once the shell (standing
/// in for the launch shim) marks "launched" with its own pid, the keeper
/// lets go while the shell is still running, which proves both that the
/// keeper was the holder and that it reacts to the mark. A keeper that
/// never started, a hold step that leaked its lock into the shell, or a
/// keeper that ignored "launched" each fails one of the checks.
#[farhelm_testtrace::test]
fn the_keeper_holds_the_version_through_shell_startup_until_launched() {
    let root = farhelm_teststate::tempdir().expect("isolated root");
    let (program, spec) = fake_layout(root.path(), &session_id());
    let launched = spec.with_extension("launched");
    assert!(
        !version_is_held(&program),
        "control: nothing holds the version yet"
    );

    let script = "echo \"shell $$ ${FARHELM_VERSION_LOCK_FD-unset}\"; \
                  read go; echo $$ > \"$1\"; echo marked; read go; exit 0";
    let mut child = ChildGuard(
        hold_command(&program, &spec, script, &[&launched])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("start the hold step"),
    );
    let deadline = Instant::now() + DEADLINE;
    let stdout = child.0.stdout.take().expect("piped stdout");
    let (lines_send, lines) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            if lines_send.send(line).is_err() {
                return;
            }
        }
    });
    let next_line = |what: &str| -> String {
        lines
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .unwrap_or_else(|_| panic!("{what}: no line before the deadline"))
            .expect("read the shell's output")
    };

    let started = next_line("the shell starting");
    assert_eq!(
        started,
        format!("shell {} unset", child.0.id()),
        "the shell runs in the hold step's own process, without the lock variable"
    );
    assert_eq!(
        mark_pid(&spec.with_extension("held")),
        Some(child.0.id()),
        "the held mark names the terminal's root process"
    );
    assert!(
        version_is_held(&program),
        "the version stays held while the shell's startup runs"
    );

    child
        .stdin()
        .write_all(b"go\n")
        .expect("let the shell mark launched");
    assert_eq!(next_line("the shell marking launched"), "marked");
    wait_until_released(
        &program,
        deadline,
        "after launched, with the shell still running",
    );

    child
        .stdin()
        .write_all(b"go\n")
        .expect("let the shell exit");
    assert!(child.wait_until(deadline, "the shell").success());
}

/// A shell that exits before anything marks "launched" (its startup files
/// failed, or the terminal was closed) releases the version: the keeper
/// watches the root process and goes away with it, rather than holding the
/// version until something else happens to kill it.
#[farhelm_testtrace::test]
fn the_keeper_lets_go_when_the_shell_exits_first() {
    let root = farhelm_teststate::tempdir().expect("isolated root");
    let (program, spec) = fake_layout(root.path(), &session_id());
    let mut child = ChildGuard(
        hold_command(&program, &spec, "echo started; read go; exit 3", &[])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("start the hold step"),
    );
    let deadline = Instant::now() + DEADLINE;
    let stdout = child.0.stdout.take().expect("piped stdout");
    assert_eq!(
        read_line_by(stdout, deadline, "the shell starting").as_deref(),
        Some("started\n")
    );
    assert!(version_is_held(&program), "held while the shell runs");
    child
        .stdin()
        .write_all(b"go\n")
        .expect("let the shell exit");
    assert_eq!(child.wait_until(deadline, "the shell").code(), Some(3));
    wait_until_released(&program, deadline, "after the shell exited");
}

/// A process's parent pid and session id, from `/proc/<pid>/stat` (the
/// fields after the parenthesized command name are state, ppid, pgrp,
/// session).
#[cfg(target_os = "linux")]
fn parent_and_session(pid: u32) -> (u32, u32) {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).expect("read stat");
    let fields: Vec<&str> = stat
        .rsplit_once(')')
        .expect("stat has a command name")
        .1
        .split_whitespace()
        .collect();
    (
        fields[1].parse().expect("ppid"),
        fields[3].parse().expect("session"),
    )
}

/// The processes whose environment carries session `session`'s agent
/// marker: the keeper, and anything else the session's markers reach.
/// Linux only, because it reads `/proc`.
#[cfg(target_os = "linux")]
fn marked_processes(session: &str) -> Vec<u32> {
    let marker = format!("FARHELM_AGENT_ID={session}");
    std::fs::read_dir("/proc")
        .expect("list /proc")
        .filter_map(|entry| entry.ok()?.file_name().to_str()?.parse::<u32>().ok())
        .filter(|pid| {
            std::fs::read(format!("/proc/{pid}/environ"))
                .is_ok_and(|env| env.split(|b| *b == 0).any(|var| var == marker.as_bytes()))
        })
        .collect()
}

/// The keeper is found by the session's stop sweep and survives the
/// terminal: it carries the session's markers in its own environment (the
/// shell does not), and it runs in a session of its own rather than as a
/// child of the root process. Linux only, because it reads `/proc`; the
/// detaching code is the same on every platform.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
fn the_keeper_is_detached_and_carries_the_session_markers() {
    let root = farhelm_teststate::tempdir().expect("isolated root");
    let session = session_id();
    let (program, spec) = fake_layout(root.path(), &session);
    let script = "echo \"${FARHELM_AGENT_ID-unset}\"; read go; exit 0";
    let mut child = ChildGuard(
        hold_command(&program, &spec, script, &[])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("start the hold step"),
    );
    let deadline = Instant::now() + DEADLINE;
    let stdout = child.0.stdout.take().expect("piped stdout");
    assert_eq!(
        read_line_by(stdout, deadline, "the shell starting").as_deref(),
        Some("unset\n"),
        "the shell does not get the session markers"
    );

    let keepers = marked_processes(&session);
    assert_eq!(
        keepers.len(),
        1,
        "exactly one process carries the marker: {keepers:?}"
    );
    let keeper = keepers[0];
    let (keeper_parent, keeper_session) = parent_and_session(keeper);
    let (_, root_session) = parent_and_session(child.0.id());
    assert_ne!(
        keeper_parent,
        child.0.id(),
        "the keeper is not a child of the root process"
    );
    // The double fork's point: a session other than the root process's (so the
    // terminal's signals do not reach it), whose leader is the
    // intermediate process that exited, so the keeper can never acquire a
    // controlling terminal.
    assert_ne!(
        keeper_session, root_session,
        "the keeper left the root process's session"
    );
    assert_ne!(
        keeper_session, keeper,
        "the keeper does not lead its session"
    );

    child
        .stdin()
        .write_all(b"go\n")
        .expect("let the shell exit");
    assert!(child.wait_until(deadline, "the shell").success());
    wait_until_released(&program, deadline, "after the shell exited");
}

/// Why: a directly integrated agent's window runs behind the protocol
/// pre-step (`farhelm internal agent-stdio`), which parks the agent's
/// protocol pipes on descriptors the hold step and the login shell inherit
/// so the launch shim can take them back. The keeper the hold step starts
/// is Farhelm's own helper, not the agent: holding those pipes open would
/// keep the agent host from seeing the agent close its protocol stream, and
/// keep the stdin pipe's read end alive after the agent let go of it, for
/// as long as the keeper lives.
///
/// Specified: the real pre-step in front of the real hold step, in the fake
/// version layout, with the test's pipes as the pre-step's stdout and
/// stdin. While the shell stand-in runs, it holds both parked descriptors,
/// and the keeper (the one process carrying the session's marker) holds
/// neither. Linux only, because it reads `/proc`; the descriptor handling
/// is the same on every platform.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
fn the_keeper_behind_the_protocol_pre_step_holds_no_protocol_pipe() {
    use std::os::fd::AsRawFd;

    use farhelm_supervisor::launch::{PROTOCOL_STDIN_FD, PROTOCOL_STDOUT_FD};

    let root = farhelm_teststate::tempdir().expect("isolated root");
    let session = session_id();
    let (program, spec) = fake_layout(root.path(), &session);
    let go = root.path().join("go");
    // The shell stand-in waits for the test to look, then exits; its
    // stdout and stdin are the pre-step's stand-ins, not the test's pipes.
    let script = "while [ ! -e \"$1\" ]; do sleep 0.02; done";
    let mut child = ChildGuard(
        Command::new(&program)
            .args(["internal", "agent-stdio", "--"])
            .arg(&program)
            .args(["internal", "hold"])
            .arg(&spec)
            .args(["--", "/bin/sh", "-c", script, "sh"])
            .arg(&go)
            .env_remove("FARHELM_VERSION_LOCK_FD")
            .env_remove("FARHELM_SESSION_ID")
            .env_remove("FARHELM_AGENT_ID")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("start the pre-step"),
    );
    let deadline = Instant::now() + DEADLINE;
    // The hold step starts the keeper before it becomes the shell, so once
    // the keeper is there the root process (the pre-step's own, now the
    // hold step or the shell) holds the parked descriptors.
    let keeper = loop {
        let keepers = marked_processes(&session);
        if let [keeper] = keepers[..] {
            break keeper;
        }
        assert!(
            Instant::now() < deadline,
            "the keeper never started: {keepers:?}"
        );
        // sleep-ok: polling interval while waiting for the keeper to start, bounded by the deadline above.
        std::thread::sleep(Duration::from_millis(20));
    };
    // What a process's descriptor `fd` refers to (`pipe:[inode]` for a
    // pipe), or `None` when it has none there or it cannot be read.
    let target = |pid: &str, fd: i32| std::fs::read_link(format!("/proc/{pid}/fd/{fd}")).ok();
    let root = child.0.id().to_string();
    let keeper = keeper.to_string();
    // The pipes the test holds the other ends of: the parked descriptors
    // must be exactly these, not whatever else might sit on 40 or 41.
    let ours = [
        (
            PROTOCOL_STDOUT_FD,
            child.0.stdout.as_ref().expect("piped stdout").as_raw_fd(),
        ),
        (
            PROTOCOL_STDIN_FD,
            child.0.stdin.as_ref().expect("piped stdin").as_raw_fd(),
        ),
    ];
    assert!(
        target(&keeper, 0).is_some(),
        "premise: the keeper is alive and its descriptors can be read"
    );
    for (parked, own) in ours {
        let pipe = target("self", own).expect("the test's end of the pipe");
        assert_eq!(
            target(&root, parked).as_ref(),
            Some(&pipe),
            "premise: the root process holds the protocol pipe parked on {parked}"
        );
        assert_eq!(
            target(&keeper, parked),
            None,
            "the keeper holds nothing on {parked}, so not the protocol pipe {pipe:?}"
        );
    }
    assert!(
        version_is_held(&program),
        "premise: the keeper still holds the version, so it was alive when looked at"
    );

    std::fs::write(&go, b"").expect("let the shell exit");
    assert!(child.wait_until(deadline, "the shell").success());
    wait_until_released(&program, deadline, "after the shell exited");
}

/// A directly integrated agent's protocol crosses the hold step intact: the
/// protocol pre-step parks the agent host's pipes on descriptors 40 and 41,
/// the hold step becomes the login shell with them still open, and what the
/// shell's startup prints or reads stays off them.
///
/// Why: in the Mac versioned layout the hold step sits between the pre-step
/// and the login shell of every direct agent (R-AB3RT), and the end-to-end
/// suite runs outside that layout, so it never crosses this step. A hold
/// step that closed, redirected or marked close-on-exec the parked
/// descriptors, or that let the shell's startup reach the protocol pipes,
/// would leave every Mac direct agent without a protocol. Which processes
/// may hold the pipes (the keeper may not) is
/// `the_keeper_behind_the_protocol_pre_step_holds_no_protocol_pipe`'s.
///
/// Specified: the real pre-step in front of the real hold step, in the fake
/// version layout, with the test's pipes as the pre-step's stdout and
/// stdin. The shell stand-in, while the keeper holds the version, prints a
/// line on its own stdout, reads its own stdin, then reads one line from
/// descriptor 41 and answers on descriptor 40. The first line on the
/// test's stdout pipe is that answer to the first line the test wrote, carrying
/// the end of input the shell's own stdin read; nothing the shell printed
/// on its stdout comes before it. The shell then exits successfully and
/// the version is released.
#[farhelm_testtrace::test]
fn the_protocol_pipes_cross_the_hold_step_and_shell_startup_stays_off_them() {
    let root = farhelm_teststate::tempdir().expect("isolated root");
    let (program, spec) = fake_layout(root.path(), &session_id());
    // The shell stand-in's own stdout and stdin are the pre-step's
    // stand-ins; only descriptors 40 and 41 are the test's pipes. It
    // reaches them through `/dev/fd` because a POSIX `sh` (dash) cannot
    // name a descriptor above 9 in a redirection.
    let script = "echo startup-noise\n\
                  if read -r swallowed; then own=\"stdin-leaked:$swallowed\"; else own=stdin-was-empty; fi\n\
                  read -r line < /dev/fd/41 || exit 3\n\
                  printf 'answer:%s:%s\\n' \"$line\" \"$own\" > /dev/fd/40";
    let mut child = ChildGuard(
        Command::new(&program)
            .args(["internal", "agent-stdio", "--"])
            .arg(&program)
            .args(["internal", "hold"])
            .arg(&spec)
            .args(["--", "/bin/sh", "-c", script, "sh"])
            .env_remove("FARHELM_VERSION_LOCK_FD")
            .env_remove("FARHELM_SESSION_ID")
            .env_remove("FARHELM_AGENT_ID")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("start the pre-step"),
    );
    let deadline = Instant::now() + DEADLINE;
    // The shell waits on descriptor 41 for the test's line, so the keeper is
    // still holding the version here once it has started: that proves the
    // window went through the hold step rather than straight to the shell.
    while !version_is_held(&program) {
        assert!(
            Instant::now() < deadline,
            "premise: the hold step's keeper never held the version"
        );
        // sleep-ok: polling interval while waiting for the keeper to start, bounded by the deadline above.
        std::thread::sleep(Duration::from_millis(20));
    }

    // Two lines in one write: a shell whose stdin were the protocol pipe
    // would swallow the first and still find the second on 41, so a leak
    // shows as `stdin-leaked` in the answer rather than as a hang.
    write!(child.stdin(), "from-the-host\nsecond\n").expect("write the protocol lines");
    let stdout = child.0.stdout.take().expect("piped stdout");
    let answer = read_line_by(stdout, deadline, "the protocol answer");
    assert_eq!(
        answer.as_deref(),
        Some("answer:from-the-host:stdin-was-empty\n"),
        "the shell read the test's line on 41, answered on 40, read only end of input on its \
         own stdin, and printed nothing onto the protocol stdout"
    );
    assert!(child.wait_until(deadline, "the shell").success());
    wait_until_released(&program, deadline, "after the shell exited");
}

/// A window whose version an install holds exclusively cannot start
/// unprotected: the hold step refuses after the shared wait, records why in
/// the launch's status file (so the session shows an error, not an ordinary
/// exit), and never runs the shell.
#[farhelm_testtrace::test]
fn a_hold_step_that_cannot_hold_its_version_records_a_failed_start() {
    let root = farhelm_teststate::tempdir().expect("isolated root");
    let (program, spec) = fake_layout(root.path(), &session_id());
    let installer = File::open(&program).expect("open");
    installer
        .try_lock()
        .expect("the stand-in install holds the version exclusively");
    let marker = root.path().join("shell-ran");
    let output =
        cli_support::output_with_timeout(hold_command(&program, &spec, "touch \"$1\"", &[&marker]));
    assert!(!output.status.success(), "the hold step refuses");
    assert!(!marker.exists(), "the shell never ran");
    let status = std::fs::read_to_string(spec.with_extension("status"))
        .expect("the failure is recorded in the launch's status file");
    assert!(status.contains("being updated or uninstalled"), "{status}");
    assert!(
        !spec.with_extension("held").exists(),
        "nothing claims to hold it"
    );
}

/// The launch shim's half of the hand-off: once it holds its own lock, it
/// marks "launched" with its pid before it does anything else, so even a
/// launch that then fails (here, its spec is missing) lets the keeper go.
/// The shim and the shell share a pid in a real window, which is why the
/// pid is the one the keeper waits for.
#[farhelm_testtrace::test]
fn the_launch_shim_marks_launched_with_its_own_pid() {
    let root = farhelm_teststate::tempdir().expect("isolated root");
    let (program, spec) = fake_layout(root.path(), &session_id());
    let mut command = Command::new(&program);
    command
        .args(["internal", "launch"])
        .arg(&spec)
        .env_remove("FARHELM_VERSION_LOCK_FD")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let child = ChildGuard(command.spawn().expect("start the launch shim"));
    let pid = child.0.id();
    let mut child = child;
    assert!(
        !child
            .wait_until(Instant::now() + DEADLINE, "the shim")
            .success(),
        "a missing spec fails the launch"
    );
    assert_eq!(mark_pid(&spec.with_extension("launched")), Some(pid));
}

/// Outside the version layout the hold step has nothing to hold: it runs
/// the window's command as it is and writes no mark. A supervisor never
/// starts it there, but a window it did start must still reach its shell.
#[farhelm_testtrace::test]
fn outside_the_version_layout_the_hold_step_just_runs_the_shell() {
    let root = farhelm_teststate::tempdir().expect("isolated root");
    let spec = root.path().join(format!("{}.0.json", session_id()));
    let output = cli_support::output_with_timeout(hold_command(
        Path::new(env!("CARGO_BIN_EXE_farhelm")),
        &spec,
        "echo ran",
        &[],
    ));
    assert!(output.status.success(), "{output:?}");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "ran\n");
    assert!(!spec.with_extension("held").exists());
}
