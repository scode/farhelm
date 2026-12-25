//! `farhelm internal agent-host` with the real `farhelm` binary: the entry
//! point that ships the agent host inside Farhelm, and the test-state
//! sweep's end of the hosts it starts.
//!
//! The host's own behavior is the `agent-host` crate's to test; what is
//! Farhelm's here is that the entry point holds no version of Farhelm (an
//! agent host lives as long as its agent, and a version lock it kept would
//! hold that version against pruning and uninstall's exclusive lock for as
//! long, R-EPFWC, R-61X00), that it passes the host only the command line
//! form its contract allows (`crates/agent-host/CONTRACT.md`, R-B3W16), and
//! that the test-state cleanup every test relies on ends agent hosts too
//! (R-B7SE2).
//!
//! Mirrors `terminal_host_entry.rs`, whose helpers it repeats rather than
//! shares: that file keeps its own copies until it is next changed. Only the
//! bounded poll comes from `terminal_host_support`.

mod terminal_host_support;

use agent_host::protocol::{ClientMessage, Spawn, encode_client, encode_spawn};
use std::io::{Read as _, Write as _};
use std::os::fd::AsRawFd as _;
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use terminal_host_support::eventually;

/// The pid of the process listening on the other end of `stream`: a
/// connection's peer credentials are the listener's.
fn peer_pid(stream: &UnixStream) -> libc::pid_t {
    #[cfg(target_os = "linux")]
    {
        // SAFETY: ucred is plain data; SO_PEERCRED fills one of this size.
        let mut cred: libc::ucred = unsafe { std::mem::zeroed() };
        let mut len = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
        let result = unsafe {
            libc::getsockopt(
                stream.as_raw_fd(),
                libc::SOL_SOCKET,
                libc::SO_PEERCRED,
                (&mut cred as *mut libc::ucred).cast(),
                &mut len,
            )
        };
        assert_eq!(result, 0, "SO_PEERCRED");
        cred.pid
    }
    #[cfg(target_os = "macos")]
    {
        let mut pid: libc::pid_t = 0;
        let mut len = std::mem::size_of::<libc::pid_t>() as libc::socklen_t;
        // SAFETY: LOCAL_PEERPID fills one pid_t.
        let result = unsafe {
            libc::getsockopt(
                stream.as_raw_fd(),
                libc::SOL_LOCAL,
                libc::LOCAL_PEERPID,
                (&mut pid as *mut libc::pid_t).cast(),
                &mut len,
            )
        };
        assert_eq!(result, 0, "LOCAL_PEERPID");
        pid
    }
}

/// Whether `pid` exists and is not a zombie (`kill(pid, 0)` alone succeeds
/// for a zombie too), as `ps` reports it on Linux and macOS alike.
fn exists(pid: libc::pid_t) -> bool {
    // SAFETY: signal 0 only checks for the process.
    if unsafe { libc::kill(pid, 0) } != 0 {
        return false;
    }
    let output = Command::new("ps")
        .args(["-o", "stat=", "-p", &pid.to_string()])
        .output()
        .expect("running ps");
    let state = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    !state.is_empty() && !state.starts_with('Z')
}

/// The host this test started, ended when the guard drops, so that a
/// failing assertion cannot leave it running: `Shutdown` through its
/// socket, then SIGKILL if it still runs after a bounded wait.
struct Running {
    socket: PathBuf,
    pid: libc::pid_t,
}

impl Drop for Running {
    fn drop(&mut self) {
        if let Ok(mut stream) = UnixStream::connect(&self.socket) {
            let mut bytes = encode_client(&ClientMessage::Hello {
                version: 1,
                take_over: true,
            });
            bytes.extend(encode_client(&ClientMessage::Shutdown));
            let _ = stream.write_all(&bytes);
            let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
            let deadline = Instant::now() + Duration::from_secs(10);
            let mut buf = [0u8; 256];
            while Instant::now() < deadline && !matches!(stream.read(&mut buf), Ok(0) | Err(_)) {}
        }
        // The socket is gone once the host ended; a host still listening
        // after the Shutdown is killed. (A pid of 0 or 1 would hit this
        // test's own process group or init.)
        if self.socket.exists() && self.pid > 1 {
            // SAFETY: signalling the host this test started.
            unsafe { libc::kill(self.pid, libc::SIGKILL) };
        }
    }
}

/// A child spec running `cat`, which ends at end of file on its input:
/// when its host ends, so does it, so a test leaves no program behind.
fn cat() -> Spawn {
    Spawn {
        argv: vec![b"/bin/cat".to_vec()],
        cwd: b"/".to_vec(),
        env: vec![b"PATH=/usr/bin:/bin".to_vec()],
        journal_cap: 1024 * 1024,
        tag: vec![],
        initial_checkpoint: None,
    }
}

/// Run `program internal agent-host --socket <socket>` (configured further
/// by `configure`), give it [`cat`]'s spec, and require that its first
/// stage reports the host started; the running host, ended on drop.
fn start(program: &Path, socket: &Path, configure: impl FnOnce(&mut Command)) -> Running {
    let mut command = Command::new(program);
    command
        .args(["internal", "agent-host", "--socket"])
        .arg(socket)
        .stdin(Stdio::piped())
        .stderr(Stdio::piped());
    configure(&mut command);
    let mut child = command.spawn().unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(&encode_spawn(&cat()))
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "the agent host did not start: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Running {
        pid: peer_pid(&UnixStream::connect(socket).unwrap()),
        socket: socket.to_path_buf(),
    }
}

/// An agent host started through `farhelm internal agent-host` while it
/// inherits a shared lock on a version file (its descriptor announced in
/// `FARHELM_VERSION_LOCK_FD`, the way the forwarder hands its lock to the
/// program it starts) keeps no descriptor on that file.
///
/// Why: as for the terminal host (`terminal_host_entry.rs`): every other
/// command keeps the forwarder's lock for its lifetime on purpose, and an
/// agent host that did would hold its version for as long as its agent
/// runs. Spec: with the starter shown to hold the inherited lock (an
/// exclusive try-lock from the test fails while the starter waits for its
/// spec), once the host has started an exclusive lock on the version file
/// succeeds while the host runs, and (on Linux) no descriptor of the host
/// refers to that file.
#[test]
fn an_agent_host_holds_no_version_of_farhelm() {
    let dir = tempfile::tempdir().unwrap();
    let version = dir.path().join("farhelm-version");
    std::fs::write(&version, b"stand-in program").unwrap();
    let lock = std::fs::File::open(&version).unwrap();
    lock.lock_shared().unwrap();
    let lock_fd = lock.as_raw_fd();
    // Duplicating onto the file's own descriptor would leave close-on-exec set.
    let target = if lock_fd == 8 { 9 } else { 8 };
    let probe = std::fs::File::open(&version).unwrap();
    let socket = dir.path().join("h");
    let mut command = Command::new(env!("CARGO_BIN_EXE_farhelm"));
    command
        .args(["internal", "agent-host", "--socket"])
        .arg(&socket)
        .env("FARHELM_VERSION_LOCK_FD", target.to_string())
        .stdin(Stdio::piped())
        .stderr(Stdio::piped());
    // SAFETY: dup2 is async-signal-safe. A distinct target carries the lock
    // across exec. A failed handoff fails the spawn: a host that never got
    // the lock would pass the check below without testing anything.
    unsafe {
        command.pre_exec(move || {
            if libc::dup2(lock_fd, target) == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut child = command.spawn().unwrap();
    // The starter waits for its spec. After the parent drops its copy, only
    // the inherited lock can block the probe.
    drop(lock);
    let inherited = probe.try_lock();
    if !matches!(inherited, Err(std::fs::TryLockError::WouldBlock)) {
        let _ = child.kill();
        let _ = child.wait();
        panic!("the starter must hold the inherited lock: {inherited:?}");
    }
    child
        .stdin
        .take()
        .unwrap()
        .write_all(&encode_spawn(&cat()))
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "the agent host did not start: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let host = Running {
        pid: peer_pid(&UnixStream::connect(&socket).unwrap()),
        socket,
    };
    let result = probe.try_lock();
    #[cfg(target_os = "linux")]
    let host_files: Vec<std::path::PathBuf> = std::fs::read_dir(format!("/proc/{}/fd", host.pid))
        .unwrap()
        .filter_map(|entry| std::fs::read_link(entry.ok()?.path()).ok())
        .collect();
    drop(host);
    assert!(
        result.is_ok(),
        "the agent host still held the version lock: {result:?}"
    );
    #[cfg(target_os = "linux")]
    assert!(
        !host_files
            .iter()
            .any(|target| target.ends_with("farhelm-version")),
        "the agent host kept a descriptor on the version file: {host_files:?}"
    );
}

/// An agent host starts from a version that an update or uninstall holds
/// exclusively, without waiting for it.
///
/// Why: the test above cannot tell whether the entry point skips the lock
/// (outside the Mac app's version layout no lock is taken, and the host's
/// second stage closes every inherited descriptor anyway), so this one runs
/// the program from inside a version layout, as
/// `terminal_host_entry.rs`'s test of the same shape does; an agent that
/// could not start during an update would stall or fail. Spec: with a copy
/// (or hard link) of `farhelm` at `Farhelm.app/Contents/Versions/9.9.9/
/// farhelm` that the test holds exclusively, an ordinary command run from
/// it (`internal stdio`, on a private state directory) refuses because the
/// version is being updated (the fixture is the layout and the lock is in
/// force); `farhelm internal agent-host` run from it starts its host (exit
/// status 0), and the host is listening.
#[test]
fn an_agent_host_starts_while_its_version_is_held_exclusively() {
    let dir = tempfile::tempdir().unwrap();
    let version_dir = dir.path().join("Farhelm.app/Contents/Versions/9.9.9");
    std::fs::create_dir_all(&version_dir).unwrap();
    let program = version_dir.join("farhelm");
    // A hard link where the build directory allows one, so that no copy of a
    // large debug binary is made; otherwise a copy.
    if std::fs::hard_link(env!("CARGO_BIN_EXE_farhelm"), &program).is_err() {
        std::fs::copy(env!("CARGO_BIN_EXE_farhelm"), &program).unwrap();
    }
    let held = std::fs::File::open(&program).unwrap();
    held.lock().unwrap();
    let ordinary = Command::new(&program)
        .args(["internal", "stdio", "--state-dir"])
        .arg(dir.path().join("state"))
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let refusal = String::from_utf8_lossy(&ordinary.stderr);
    assert!(
        !ordinary.status.success() && refusal.contains("being updated or uninstalled"),
        "premise: an ordinary command from this version refuses while it is held: {refusal}"
    );
    let _host = start(&program, &dir.path().join("h"), |_| {});
}

/// The test-state sweep ends an agent host in an `agents` directory, as it
/// ends terminal hosts in `hosts`.
///
/// Why: every test's state directory is cleaned up by this sweep, which
/// must end the hosts in it before the directory goes (R-B7SE2); an agent
/// host it missed would run on with its socket deleted, out of every later
/// sweep's reach. The sweep sends fixed bytes, the frames both hosts share,
/// so this also pins them against the real binary. Spec: with
/// an agent host from `farhelm internal agent-host` at
/// `<dir>/agents/<name>` running `cat`, `stop_hosts_within` on `<dir>`
/// reports every host confirmed ended, and its socket file is gone when it
/// returns. The host process ends within a bounded time after that: the sweep
/// waits for its connection to end and for the socket file to go, not for the
/// exit itself.
#[test]
fn the_test_state_sweep_ends_agent_hosts() {
    let dir = tempfile::tempdir().unwrap();
    let agents = dir.path().join(farhelm_teststate::hosts::AGENTS_DIR_NAME);
    std::fs::create_dir(&agents).unwrap();
    let host = start(
        Path::new(env!("CARGO_BIN_EXE_farhelm")),
        &agents.join("aaaaaaaa"),
        |_| {},
    );
    assert!(exists(host.pid), "premise: the agent host runs");
    let confirmed = farhelm_teststate::hosts::stop_hosts_within(
        dir.path(),
        farhelm_teststate::hosts::HOST_SOCKET_WALK_DEPTH,
        Instant::now() + Duration::from_secs(30),
    );
    assert!(confirmed, "the sweep did not confirm the agent host ended");
    assert!(!host.socket.exists(), "the agent host's socket was left");
    assert!(
        eventually(|| !exists(host.pid)),
        "the agent host outlived the sweep"
    );
}

/// `farhelm internal agent-host --socket=<path>`, the joined form clap
/// would otherwise accept, is a usage error and starts no host.
///
/// Why: stop clients (the stop command's verified signal, the test-state
/// sweep's process search) recognize an agent host by its argv ending in
/// `--socket` and the path as two separate elements, and the contract pins
/// that form (R-B3W16). A host started with the joined form would run with
/// a command line nothing recognizes, so it could never be signalled once
/// it stopped answering. Spec: with an absolute socket path and no child
/// spec, the command exits with status 2, says "usage" on stderr, and
/// leaves no socket file.
#[test]
fn the_joined_socket_argument_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("h");
    let mut joined = std::ffi::OsString::from("--socket=");
    joined.push(&socket);
    let output = Command::new(env!("CARGO_BIN_EXE_farhelm"))
        .args(["internal", "agent-host"])
        .arg(joined)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("usage"), "{stderr}");
    assert!(!socket.exists(), "a host started anyway");
}
