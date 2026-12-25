//! Process-level proof of version locks with the real `farhelm` binary (see
//! `farhelm_supervisor::version_lock` and the forwarder text in
//! `scripts/install.sh`).
//!
//! The version-lock module's unit tests cover the lock itself, in process,
//! and the shell harness (`scripts/test-install-sh.sh`) covers the
//! forwarder's protocol with stand-in programs, including that it keeps
//! descriptor 8 open across its exec. What only a real process can show is
//! here: that the real helper's claim survives the helper process exiting,
//! that a real program refuses to run a version it cannot hold (silently,
//! for an agent hook), that the whole chain through the shipped forwarder
//! text holds a version exactly as long as the program it started, and that
//! a terminal tab started through it hands its shell a clean start.
//!
//! Every test owns its children through [`ChildGuard`], which kills and
//! reaps them on any exit from the test, and bounds every read and wait, so
//! a hung program fails the test with a diagnosis instead of hanging it.

use std::fs::{File, TryLockError};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// Generous bound for anything a test waits on: the programs here answer in
/// well under a second, except where a test makes one wait out the version
/// lock's five-second shared wait.
const DEADLINE: Duration = Duration::from_secs(30);

/// The forwarder script exactly as `scripts/install.sh` writes it, taken
/// from the installer's heredoc so this test exercises the shipped text.
fn forwarder_text() -> String {
    let installer = include_str!("../../../scripts/install.sh");
    let start_marker = "<<'FORWARDER_EOF'\n";
    let start = installer
        .find(start_marker)
        .expect("the installer embeds the forwarder")
        + start_marker.len();
    let end = start
        + installer[start..]
            .find("\nFORWARDER_EOF\n")
            .expect("the forwarder heredoc ends");
    format!("{}\n", &installer[start..end])
}

/// A fake app bundle holding the forwarder and one version, 1.2.3, whose
/// `farhelm` is a copy of the binary under test. Returns the forwarder and
/// the version's program path.
fn fake_bundle(root: &Path) -> (PathBuf, PathBuf) {
    let contents = root.join("Farhelm.app/Contents");
    let macos = contents.join("MacOS");
    let version = contents.join("Versions/1.2.3");
    std::fs::create_dir_all(&macos).expect("fixture: MacOS");
    std::fs::create_dir_all(&version).expect("fixture: version folder");
    let forwarder = macos.join("farhelm");
    std::fs::write(&forwarder, forwarder_text()).expect("fixture: forwarder");
    std::fs::set_permissions(&forwarder, std::fs::Permissions::from_mode(0o755)).expect("chmod");
    let program = version.join("farhelm");
    std::fs::copy(env!("CARGO_BIN_EXE_farhelm"), &program).expect("fixture: the version's farhelm");
    std::fs::write(contents.join("Versions/installed"), "1.2.3\n")
        .expect("fixture: Installed record");
    (forwarder, program)
}

/// Whether an exclusive no-wait attempt on `program` (what pruning and
/// uninstall do) fails because someone holds the version. A successful
/// attempt is released at once.
fn version_is_held(program: &Path) -> bool {
    let probe = File::open(program).expect("open the version's program");
    matches!(probe.try_lock(), Err(TryLockError::WouldBlock))
}

/// A child process the test owns: killed and reaped when dropped, so no
/// failure path leaves it running.
struct ChildGuard(Child);

impl ChildGuard {
    /// Wait for the child to exit, at most until `deadline`. Panics with
    /// whether it was still alive if it did not.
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

/// Read everything from `reader` on a helper thread, waiting at most until
/// `deadline`. A process that was left holding the pipe fails the test here
/// instead of hanging it.
fn read_all_by(mut reader: impl Read + Send + 'static, deadline: Instant, what: &str) -> String {
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        let mut text = String::new();
        let read = reader.read_to_string(&mut text);
        let _ = send.send(read.map(|_| text));
    });
    let timeout = deadline.saturating_duration_since(Instant::now());
    match receive.recv_timeout(timeout) {
        Ok(Ok(text)) => text,
        Ok(Err(error)) => panic!("{what}: reading failed: {error}"),
        Err(_) => panic!("{what}: no end of input before the deadline"),
    }
}

/// The real helper's claim outlives the helper process. The test opens the
/// version's program, hands the helper a copy of that descriptor (as the
/// forwarder does with descriptor 8), and lets the helper exit; the lock the
/// helper took must still keep a deleter out while the test's descriptor is
/// open, and go away when it closes. A helper that unlocked on its way out,
/// or locked a file of its own instead of the inherited one, fails the
/// middle check. The first check is the control: the same observation sees
/// an unheld version as unheld.
#[farhelm_testtrace::test]
fn the_real_helpers_claim_outlives_the_helper_process() {
    let root = farhelm_teststate::tempdir().expect("isolated root");
    let (_forwarder, program) = fake_bundle(root.path());
    assert!(
        !version_is_held(&program),
        "control: nothing holds the version yet"
    );

    let claim = File::open(&program).expect("the forwarder's descriptor, opened by the test");
    let fd = claim.as_raw_fd();
    let mut command = Command::new(&program);
    command
        .args(["internal", "version-lock", "3"])
        .env_clear()
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // SAFETY: only async-signal-safe calls between fork and exec: dup2 to
    // place the claim's descriptor at 3 without close-on-exec, which is how
    // the forwarder hands descriptor 8 to the helper.
    unsafe {
        command.pre_exec(move || {
            if libc::dup2(fd, 3) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut helper = ChildGuard(command.spawn().expect("run the helper"));
    let status = helper.wait_until(Instant::now() + DEADLINE, "the helper");
    assert_eq!(
        status.code(),
        Some(0),
        "the helper reports the version held"
    );

    assert!(
        version_is_held(&program),
        "the claim stays after the helper exits, held through the test's descriptor"
    );
    drop(claim);
    assert!(
        !version_is_held(&program),
        "the claim goes away with the last descriptor"
    );
}

/// A version an update or uninstall holds exclusively is never run
/// unprotected. An agent hook gives up silently with status 0 after the
/// bounded wait (its streams are the agent's terminal) and does not serve;
/// any other command refuses with one line saying what is happening.
#[farhelm_testtrace::test]
fn a_program_whose_version_is_held_exclusively_refuses_to_run() {
    let root = farhelm_teststate::tempdir().expect("isolated root");
    let (_forwarder, program) = fake_bundle(root.path());
    let deleter = File::open(&program).expect("open");
    deleter
        .try_lock()
        .expect("the test holds the version exclusively");

    let mut hook = ChildGuard(
        Command::new(&program)
            .args(["internal", "goose-hook"])
            .env_clear()
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("start the hook"),
    );
    let mut stdin = hook.0.stdin.take().expect("stdin");
    // Written before the hook gives up; a hook that served anyway would
    // answer it.
    stdin
        .write_all(b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n")
        .expect("send a ping");
    let stdout = hook.0.stdout.take().expect("stdout");
    let stderr = hook.0.stderr.take().expect("stderr");
    let deadline = Instant::now() + DEADLINE;
    assert_eq!(
        read_line_by(stdout, deadline, "the hook's stdout"),
        None,
        "the hook never serves a version it cannot hold"
    );
    let status = hook.wait_until(deadline, "the hook");
    assert_eq!(status.code(), Some(0), "a hook gives up with status 0");
    assert_eq!(
        read_line_by(stderr, deadline, "the hook's stderr"),
        None,
        "and silently"
    );
    drop(stdin);

    let mut other = ChildGuard(
        Command::new(&program)
            .args(["internal", "stdio", "--state-dir"])
            .arg(root.path().join("no-state"))
            .env_clear()
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .expect("start another command"),
    );
    let stderr = other.0.stderr.take().expect("stderr");
    let message = read_line_by(stderr, deadline, "the command's stderr").unwrap_or_default();
    let status = other.wait_until(deadline, "the command");
    assert!(!status.success(), "any other command refuses: {status}");
    assert!(
        message.contains("is being updated or uninstalled"),
        "with a one-line reason: {message}"
    );
}

/// A custom agent calls the versioned PATH entry. If the exclusive lock blocks forwarding, the
/// CLI never starts and the forwarder itself must preserve the callback's silent success.
#[farhelm_testtrace::test]
fn the_forwarder_keeps_a_custom_report_quiet_during_an_exclusive_version_hold() {
    const CONTRACT: &str = "custom-agent-contract.md, Contract changelog";
    let root = farhelm_teststate::tempdir().expect("isolated root");
    let (forwarder, program) = fake_bundle(root.path());
    let deleter = File::open(&program).expect("open the fixture version");
    deleter.try_lock().expect("hold the version exclusively");
    assert!(version_is_held(&program), "the version cannot run yet");

    let mut child = ChildGuard(
        Command::new(&forwarder)
            .args(["custom-agent", "report-conversation", "--id", "conv"])
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("start the PATH entry"),
    );
    let stdout = child.0.stdout.take().expect("stdout");
    let stderr = child.0.stderr.take().expect("stderr");
    let deadline = Instant::now() + DEADLINE;
    assert_eq!(
        child.wait_until(deadline, CONTRACT).code(),
        Some(0),
        "{CONTRACT}"
    );
    assert_eq!(
        read_line_by(stdout, deadline, "reporter stdout"),
        None,
        "{CONTRACT}"
    );
    assert_eq!(
        read_line_by(stderr, deadline, "reporter stderr"),
        None,
        "{CONTRACT}"
    );
    assert!(
        version_is_held(&program),
        "the exclusive hold outlives the callback"
    );
}

/// What one call through the forwarder left behind once it ended.
struct Ended {
    status: Option<i32>,
    stdout: String,
    stderr: String,
}

/// Run the forwarder with `args` and an empty standard input, and collect all it prints. Bounded like every wait here:
/// each call spends the version lock's five-second wait up to three times while the version is held.
fn run_through(forwarder: &Path, args: &[&str]) -> Ended {
    let mut child = ChildGuard(
        Command::new(forwarder)
            .args(args)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("start the forwarder"),
    );
    let stdout = child.0.stdout.take().expect("stdout");
    let stderr = child.0.stderr.take().expect("stderr");
    let what = args.join(" ");
    let deadline = Instant::now() + DEADLINE;
    let status = child.wait_until(deadline, &what).code();
    // Everything these calls print fits a pipe, so reading after the exit
    // cannot have blocked them.
    Ended {
        status,
        stdout: read_all_by(stdout, deadline, &what),
        stderr: read_all_by(stderr, deadline, &what),
    }
}

/// While an update or uninstall holds the version, an agent hook through the
/// forwarder ends with status 0 and no error, and Antigravity's still gives
/// the empty JSON answer that agent expects from every hook. An ordinary
/// command keeps the forwarder's line and status 127 (R-YMYVG, R-7340V).
///
/// Why: sessions name the forwarder in their hook commands, so the hook's
/// own silent refusal never runs here. The forwarder's line or a status of
/// 127 would show up in the agent's terminal as a hook error.
#[farhelm_testtrace::test]
fn the_forwarder_keeps_agent_hooks_quiet_during_an_exclusive_version_hold() {
    let root = farhelm_teststate::tempdir().expect("isolated root");
    let (forwarder, program) = fake_bundle(root.path());
    let deleter = File::open(&program).expect("open the fixture version");
    deleter.try_lock().expect("hold the version exclusively");

    // The three calls wait out the same lock, so they run side by side.
    let (claude, antigravity, ordinary) = std::thread::scope(|scope| {
        let claude = scope.spawn(|| {
            run_through(
                &forwarder,
                &["internal", "hook", "--vendor", "claude", "--announce"],
            )
        });
        let antigravity = scope.spawn(|| {
            run_through(
                &forwarder,
                &["internal", "hook", "--vendor", "antigravity", "--announce"],
            )
        });
        let ordinary = scope.spawn(|| run_through(&forwarder, &["internal", "stdio"]));
        (
            claude.join().expect("the Claude hook"),
            antigravity.join().expect("the Antigravity hook"),
            ordinary.join().expect("the ordinary command"),
        )
    });
    assert!(
        version_is_held(&program),
        "the exclusive hold outlives every call"
    );

    assert_eq!(claude.status, Some(0), "a hook never fails the agent");
    assert_eq!(claude.stdout, "", "Claude expects no answer");
    assert_eq!(claude.stderr, "", "no error reaches the agent's terminal");

    assert_eq!(antigravity.status, Some(0));
    assert_eq!(antigravity.stdout, "{}\n", "the empty answer, exactly");
    assert_eq!(antigravity.stderr, "");

    assert_eq!(ordinary.status, Some(127));
    assert_eq!(ordinary.stdout, "");
    assert_eq!(
        ordinary.stderr,
        "farhelm: could not start version 1.2.3 of Farhelm; it is being updated or uninstalled. Run the command \
         again.\n",
        "a person still learns why the command did not run"
    );
}

/// The whole chain through the shipped forwarder text, as a smoke test of
/// the parts the other tests prove separately: a program started through the
/// forwarder holds its version while it runs, and nothing holds it after it
/// exits (so nothing leaked the lock to outlive it).
#[farhelm_testtrace::test]
fn a_program_started_through_the_forwarder_holds_its_version_while_it_runs() {
    let root = farhelm_teststate::tempdir().expect("isolated root");
    let (forwarder, program) = fake_bundle(root.path());
    assert!(
        !version_is_held(&program),
        "control: nothing holds the version yet"
    );

    let mut child = ChildGuard(
        Command::new("/bin/sh")
            .arg(&forwarder)
            .args(["internal", "goose-hook"])
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("start the forwarder"),
    );
    let mut stdin = child.0.stdin.take().expect("stdin");
    let stdout = child.0.stdout.take().expect("stdout");
    let deadline = Instant::now() + DEADLINE;

    // Readiness oracle: an answer to a ping can only come from the farhelm
    // the forwarder exec'd (the claim's helper runs with its streams on
    // /dev/null), so once it arrives the started program is the one running.
    stdin
        .write_all(b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n")
        .expect("send a ping");
    stdin.flush().expect("flush");
    let answer = read_line_by(stdout, deadline, "the program's answer").unwrap_or_default();
    assert!(
        answer.contains("\"id\":1"),
        "the started program answered: {answer}"
    );

    assert!(
        version_is_held(&program),
        "the running program holds its version"
    );

    drop(stdin);
    let status = child.wait_until(deadline, "the program");
    assert!(
        status.success(),
        "the program exits cleanly at end of input: {status}"
    );
    assert!(
        !version_is_held(&program),
        "nothing holds the version after it exits"
    );
}

/// A terminal tab started through the forwarder (as the supervisor starts
/// one in the app's version layout) reaches its shell in the tab's folder,
/// and the shell inherits neither the claim's descriptor nor its variable,
/// so nothing holds the version once the shell runs. Nor does it inherit the
/// variable that marks an agent's processes.
///
/// Why: tabs start the tab helper through the forwarder so their version is
/// claimed from before the helper runs (a tab's terminal host can start its
/// child after its supervisor has stopped); the helper must then hand over a clean
/// shell, because a tab shell that kept the lock would hold its version for
/// as long as the tab stays open and stop installs from ever pruning it.
/// The agent marker must go too (R-17VA6). Only the tab helper removes it
/// here: the forwarder passes the environment on.
/// The stand-in shell reports what it was given and waits on its input, so
/// the observation is taken while it runs.
#[farhelm_testtrace::test]
fn a_tab_started_through_the_forwarder_hands_a_clean_shell_its_folder() {
    let root = farhelm_teststate::tempdir().expect("isolated root");
    let (forwarder, program) = fake_bundle(root.path());
    let folder = root.path().join("work");
    std::fs::create_dir(&folder).expect("fixture: the tab's folder");
    let shell = root.path().join("stand-in-shell");
    std::fs::write(
        &shell,
        "#!/bin/sh\n\
         fd8=closed\n\
         if (: <&8) 2>/dev/null; then fd8=open; fi\n\
         printf '%s|%s|%s|%s\\n' \"$(pwd -P)\" \"${FARHELM_VERSION_LOCK_FD:-unset}\" \"$fd8\" \\\n\
         \"${FARHELM_AGENT_ID:-unset}\"\n\
         read -r _ || :\n",
    )
    .expect("fixture: the stand-in shell");
    std::fs::set_permissions(&shell, std::fs::Permissions::from_mode(0o755)).expect("chmod");

    let mut child = ChildGuard(
        Command::new("/bin/sh")
            .arg(&forwarder)
            .args(["internal", "tab-shell", "--"])
            .arg(&folder)
            .arg(&shell)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("FARHELM_AGENT_ID", "an-outer-agent")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("start the forwarder"),
    );
    let stdin = child.0.stdin.take().expect("stdin");
    let stdout = child.0.stdout.take().expect("stdout");
    let deadline = Instant::now() + DEADLINE;
    let report = read_line_by(stdout, deadline, "the stand-in shell's report").unwrap_or_default();
    let expected_folder = folder.canonicalize().expect("canonical folder");
    assert_eq!(
        report.trim_end(),
        format!("{}|unset|closed|unset", expected_folder.display()),
        "the shell runs in the tab's folder with no claim descriptor or variable and no agent \
         marker"
    );
    assert!(
        !version_is_held(&program),
        "nothing holds the version once the tab's shell runs"
    );
    drop(stdin);
    let status = child.wait_until(deadline, "the stand-in shell");
    assert!(
        status.success(),
        "the stand-in shell exits at end of input: {status}"
    );
}
