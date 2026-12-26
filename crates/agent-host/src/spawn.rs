//! Starting a host: the command line, the child spec, the two-stage start,
//! the child's pipes and its process setup (CONTRACT.md, "Command line and
//! child spec" and "Lifecycle").
//!
//! This is the terminal host's start with the pty replaced by three pipes;
//! everything else (the readiness report, a SIGTERM during the start, the
//! abandoned start, the clean descriptors and signals) is the same and for
//! the same reasons, which `crates/terminal-host/src/spawn.rs` and
//! `crates/terminal-host/SPEC.md` explain at length.
//!
//! Everything between a `fork` and the `exec` or `_exit` that follows it
//! runs in a copy of this process where only async-signal-safe calls are
//! allowed, so all of it is prepared before forking (C strings, the signal
//! set) and the child code itself is a
//! short list of raw system calls. Coverage tools cannot see that code
//! (the process never returns to report it); it is exercised by the
//! process-level integration tests instead.

use crate::protocol::{MAX_SPEC, Spawn, decode_spawn};
use std::ffi::{CString, OsString};
use std::io::{self, Read as _, Write as _};
use std::os::fd::{AsRawFd as _, FromRawFd as _, OwnedFd, RawFd};
use std::path::{Path, PathBuf};

/// Run a host from the command line: parse `args` (without the program
/// name), read the child spec from stdin, and start the host. Returns the
/// first stage's exit status: 0 once the host and its child run, 1 on a
/// start failure (after one line on stderr), 2 on a usage error.
///
/// The socket path must be absolute. The second stage changes to `/`
/// before it binds, so a relative path would be checked against the
/// caller's directory and bound in another; refusing it is simpler than
/// resolving a path whose last part does not exist yet.
///
/// Must be called from a single-threaded process before anything else
/// starts threads: it forks, and the second stage keeps running as the host.
pub fn main_entry(args: impl IntoIterator<Item = OsString>) -> i32 {
    let args: Vec<OsString> = args.into_iter().collect();
    let socket = match args.as_slice() {
        [flag, path] if flag == "--socket" && Path::new(path).is_absolute() => PathBuf::from(path),
        _ => {
            eprintln!("usage: agent-host --socket <absolute path> < child-spec");
            return 2;
        }
    };
    match start(&socket) {
        Ok(()) => 0,
        Err(error) => {
            // The client shows the first line to the user. Keep the socket
            // path out of it even on bind errors. A newline in the path
            // would cut off the reason.
            eprintln!("{error}");
            1
        }
    }
}

/// Read and check the child spec, then fork the second stage and wait for
/// it to report readiness or its error.
fn start(socket: &Path) -> Result<(), String> {
    // One frame whose length field is at most MAX_SPEC: the field itself
    // plus that many bytes. One byte more is read to tell "too long" apart
    // from "exactly at the limit".
    let limit = MAX_SPEC + 4;
    let mut input = Vec::new();
    io::stdin()
        .lock()
        .take(limit as u64 + 1)
        .read_to_end(&mut input)
        .map_err(|error| format!("reading the child spec: {error}"))?;
    if input.len() > limit {
        return Err("the child spec is too long".into());
    }
    let spawn = decode_spawn(&input).map_err(|error| error.to_string())?;
    // The host proper runs inside this function's frame for weeks, so
    // nothing of the start may stay alive here: the raw spec goes now, and
    // the decoded one moves into the second stage, which keeps only what
    // the host needs (a 16 MiB initial checkpoint would otherwise be held
    // several times over, and the child's environment for no reason).
    drop(input);
    if std::fs::symlink_metadata(socket).is_ok() {
        return Err("the agent socket already exists".into());
    }
    let prepared = Prepared::new(&spawn)?;
    // Both ends above the standard descriptors: a starter that closed its
    // stdout or stderr would otherwise get the pipe there, and the second
    // stage's redirection to /dev/null would then overwrite its end of it.
    let (ready_read, ready_write) = pipe()
        .and_then(|(read, write)| Ok((above_stdio(read)?, above_stdio(write)?)))
        .map_err(|error| format!("creating a pipe: {error}"))?;
    // SAFETY: fork has no preconditions here: this process is single-threaded
    // (the caller's contract), so the child is a complete copy.
    match unsafe { libc::fork() } {
        -1 => Err(format!(
            "starting the agent process: {}",
            io::Error::last_os_error()
        )),
        0 => {
            drop(ready_read);
            let ready_write = std::fs::File::from(ready_write);
            let status = match second_stage(socket, spawn, prepared, ready_write.as_raw_fd()) {
                Ok(host) => match report_ready(host, ready_write) {
                    Some(host) => {
                        host.run();
                        0
                    }
                    None => 1,
                },
                Err(error) => {
                    let _ = (&ready_write).write_all(error.as_bytes());
                    1
                }
            };
            // An ordinary exit, not `_exit`: the first stage registers no
            // exit handlers and buffers no output before the fork, so there
            // is nothing copied to run twice, and an ordinary exit is what
            // lets a coverage-instrumented build write its profile from the
            // daemon (the only way the code after readiness is measured).
            std::process::exit(status)
        }
        _second_stage => {
            drop(ready_write);
            let mut report = Vec::new();
            let _ = std::fs::File::from(ready_read)
                .take(64 * 1024)
                .read_to_end(&mut report);
            match report.as_slice() {
                b"ok" => Ok(()),
                b"" => Err("the agent process ended before it was ready".into()),
                error => Err(String::from_utf8_lossy(error).into_owned()),
            }
        }
    }
}

/// The second stage up to readiness: a session of its own, clean
/// descriptors and signals, the socket, the pipes and the child.
///
/// The signal handlers come before the socket: a SIGTERM that arrived
/// between binding and installing them would end the second stage at its
/// default disposition and leave the socket file behind, while one that
/// arrives after them is noted, fails the start if it came before the
/// child's start or the readiness report ([`after_bind`]), and otherwise
/// ends the host on its first iteration, which removes the socket. Every
/// failure once the socket is bound removes it again too: the first stage
/// reports the failure, and a retry on the same path must not find the
/// socket of a host that never ran.
fn second_stage(
    socket: &Path,
    spawn: Spawn,
    prepared: Prepared,
    ready: RawFd,
) -> Result<crate::host::Host, String> {
    // SAFETY: setsid has no preconditions; the forked second stage is not a
    // process group leader, so it succeeds.
    if unsafe { libc::setsid() } == -1 {
        return Err(format!("setsid: {}", io::Error::last_os_error()));
    }
    // The redirection first, so that closing what was inherited can leave
    // exactly 0 to 2 (now /dev/null) and the readiness pipe.
    null_stdio()?;
    close_inherited(&[ready])?;
    std::env::set_current_dir("/").map_err(|error| format!("changing to /: {error}"))?;
    // Before the child exists, so its exit always finds the handler, and
    // before the socket (see above).
    let signals = crate::host::install_signal_handlers()?;
    // The starter's mask survives fork and exec. With SIGTERM blocked the
    // host would never end on it, and with SIGCHLD blocked a child that
    // exits after closing its pipes would go unreaped until something else
    // woke the loop. Only now, with the handlers in place, may they arrive.
    // SAFETY: sigset_t is plain data, filled by sigemptyset.
    let unblocked = unsafe {
        let mut empty: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&mut empty);
        libc::sigprocmask(libc::SIG_SETMASK, &empty, std::ptr::null_mut())
    };
    if unblocked != 0 {
        return Err(format!(
            "clearing the signal mask: {}",
            io::Error::last_os_error()
        ));
    }
    let (listener, socket_file) = crate::host::listen(socket)?;
    after_bind(
        socket,
        socket_file,
        spawn,
        prepared,
        (listener, signals),
        &crate::host::terminated,
    )
    .inspect_err(|_| crate::host::remove_socket(socket, socket_file))
}

/// Tell the first stage the host is ready, and hand the host back to run;
/// or, when that report cannot be written, end the start as a failed one and
/// hand back nothing.
///
/// The report fails when the first stage is gone (killed, say, by a starter
/// that gave up waiting): the pipe has no reader, and with SIGPIPE ignored
/// the write returns `EPIPE`. Then nobody learned that this host exists, and
/// whoever started it was told the start failed or never finished, so a host
/// that ran on would serve a program nobody knows about. It is ended the
/// way a SIGTERM during the start ends one: the child's process group is
/// killed and the child reaped, and the socket is removed.
fn report_ready(host: crate::host::Host, ready: std::fs::File) -> Option<crate::host::Host> {
    match (&ready).write_all(b"ok") {
        Ok(()) => Some(host),
        Err(_) => {
            host.abandon();
            None
        }
    }
}

/// Kill the started child's whole process group and reap the child: what a
/// start that fails after the child exists does. The child leads its own
/// session and process group, so anything it forked in the moment since it
/// started dies with it rather than outliving a start that failed.
pub(crate) fn kill_child_group(child: u32) {
    // SAFETY: signalling this process's own child's group and reaping the
    // child, which nothing else waits for.
    unsafe {
        libc::kill(-(child as libc::pid_t), libc::SIGKILL);
        libc::waitpid(child as libc::pid_t, std::ptr::null_mut(), 0);
    }
}

/// What a start fails with when a SIGTERM came first.
const TERMINATED_DURING_START: &str = "terminated during the start";

/// The second stage from the bound socket to the running child.
///
/// Takes the decoded spec by value and keeps only what the running host
/// needs from it: its tag, and the initial checkpoint, which moves into the
/// journal. The argv, working directory and environment were already turned
/// into `prepared`, which the child's start consumes; they are freed here.
///
/// `terminated` says whether a SIGTERM has arrived (the real one is
/// [`crate::host::terminated`]; a test passes its own, since the test
/// process installs no handler). It is asked before the child is started
/// and again before the host is handed back to report readiness: a host
/// told to end during its start fails the start instead of starting a child
/// for nothing and reporting ready. A child already started then is killed
/// and reaped, like one that failed to start; the caller never learns its
/// pid, so nothing else could. A SIGTERM after the second check is the
/// running host's to handle, on its first iteration.
fn after_bind(
    socket: &Path,
    socket_file: crate::host::SocketFile,
    spawn: Spawn,
    prepared: Prepared,
    (listener, signals): (OwnedFd, OwnedFd),
    terminated: &dyn Fn() -> bool,
) -> Result<crate::host::Host, String> {
    let Spawn {
        journal_cap,
        tag,
        initial_checkpoint,
        ..
    } = spawn;
    let pipes = open_pipes()?;
    if terminated() {
        return Err(TERMINATED_DURING_START.into());
    }
    let (child, host_ends) = spawn_child(pipes, prepared)?;
    if terminated() {
        kill_child_group(child);
        return Err(TERMINATED_DURING_START.into());
    }
    Ok(crate::host::Host::new(
        crate::host::Setup {
            listener,
            socket: socket.to_path_buf(),
            socket_file,
            stdin: host_ends.stdin,
            stdout: host_ends.stdout,
            stderr: host_ends.stderr,
            child,
            journal_cap,
            tag,
        },
        initial_checkpoint,
        Some(signals),
    ))
}

/// What the child's `exec` needs, built before forking.
pub(crate) struct Prepared {
    program: CString,
    argv: Vec<CString>,
    env: Vec<CString>,
    cwd: CString,
}

impl Prepared {
    /// Turn the spec into C strings. The program is `argv[0]` as it is:
    /// an absolute path (the spec's decoder refuses anything else), with no
    /// `PATH` lookup, so what runs depends on neither the child's `PATH`
    /// nor the host's (CONTRACT.md, "Command line and child spec"). The
    /// check is repeated here so that no caller can hand `execve` a name
    /// the kernel would resolve against the child's working directory.
    pub(crate) fn new(spawn: &Spawn) -> Result<Self, String> {
        let c = |bytes: &[u8]| {
            CString::new(bytes).map_err(|_| "a NUL byte in the child spec".to_string())
        };
        if spawn.argv.first().and_then(|program| program.first()) != Some(&b'/') {
            return Err("the program (argv[0]) is not an absolute path".into());
        }
        let argv: Vec<CString> = spawn
            .argv
            .iter()
            .map(|arg| c(arg))
            .collect::<Result<_, _>>()?;
        let env: Vec<CString> = spawn
            .env
            .iter()
            .map(|entry| c(entry))
            .collect::<Result<_, _>>()?;
        Ok(Self {
            program: argv[0].clone(),
            argv,
            env,
            cwd: c(&spawn.cwd)?,
        })
    }
}

/// The host's ends of the child's three pipes: the write end of its stdin
/// and the read ends of its stdout and stderr, each non-blocking and
/// close-on-exec, so the event loop never blocks on the child and nothing
/// the host ever starts holds them.
pub(crate) struct HostEnds {
    pub(crate) stdin: OwnedFd,
    pub(crate) stdout: OwnedFd,
    pub(crate) stderr: OwnedFd,
}

/// All three pipes before the child starts: the host's ends, and the
/// child's (`child[0]` its stdin's read end, `child[1]` and `child[2]` its
/// stdout's and stderr's write ends), every one close-on-exec. The child's
/// ends become its descriptors 0 to 2 by `dup2`, which clears the flag on
/// the copies only; the host drops its copies once the child has started.
pub(crate) struct Pipes {
    host: HostEnds,
    child: [OwnedFd; 3],
}

/// Make the child's three pipes, the host's ends non-blocking.
pub(crate) fn open_pipes() -> Result<Pipes, String> {
    let made = || -> io::Result<Pipes> {
        let (stdin_read, stdin_write) = pipe()?;
        let (stdout_read, stdout_write) = pipe()?;
        let (stderr_read, stderr_write) = pipe()?;
        for fd in [&stdin_write, &stdout_read, &stderr_read] {
            set_nonblocking(fd.as_raw_fd())?;
        }
        Ok(Pipes {
            host: HostEnds {
                stdin: stdin_write,
                stdout: stdout_read,
                stderr: stderr_read,
            },
            child: [stdin_read, stdout_write, stderr_write],
        })
    };
    made().map_err(|error| format!("creating the child's pipes: {error}"))
}

/// Start the child on `pipes` and return its pid once it has exec'd its
/// program, with the host's ends of its pipes; or the error that kept it
/// from starting. The child's ends are closed in the host either way, so
/// the host's reads see end of file once the child and whatever inherited
/// its descriptors close them.
pub(crate) fn spawn_child(pipes: Pipes, prepared: Prepared) -> Result<(u32, HostEnds), String> {
    let argv: Vec<*const libc::c_char> = prepared
        .argv
        .iter()
        .map(|arg| arg.as_ptr())
        .chain([std::ptr::null()])
        .collect();
    let envp: Vec<*const libc::c_char> = prepared
        .env
        .iter()
        .map(|entry| entry.as_ptr())
        .chain([std::ptr::null()])
        .collect();
    // Its own wording, not the readiness pipe's "creating a pipe": a test
    // that fails this one on purpose must be able to tell which failed.
    let (error_read, error_write) =
        pipe().map_err(|error| format!("creating the child's error pipe: {error}"))?;
    let Pipes { host, child } = pipes;
    let child_fds = [
        child[0].as_raw_fd(),
        child[1].as_raw_fd(),
        child[2].as_raw_fd(),
    ];
    let error_fd = error_write.as_raw_fd();
    // SAFETY: the child below only makes async-signal-safe calls on data
    // prepared before the fork, then execs or _exits.
    let pid = unsafe { libc::fork() };
    if pid == -1 {
        return Err(format!("forking the child: {}", io::Error::last_os_error()));
    }
    if pid == 0 {
        // SAFETY: async-signal-safe calls only; see the function's contract.
        unsafe { child_after_fork(child_fds, &prepared, &argv, &envp, error_fd) }
    }
    drop(child);
    drop(error_write);
    let mut report = Vec::new();
    let _ = std::fs::File::from(error_read).read_to_end(&mut report);
    if report.is_empty() {
        return Ok((pid as u32, host));
    }
    let errno = i32::from_ne_bytes(report[..4.min(report.len())].try_into().unwrap_or([0; 4]));
    // The child has already _exit'ed; reap it so nothing is left behind.
    let mut status = 0;
    // SAFETY: pid is this process's own child.
    unsafe { libc::waitpid(pid, &mut status, 0) };
    Err(format!(
        "starting {}: {}",
        prepared.program.to_string_lossy(),
        io::Error::from_raw_os_error(errno)
    ))
}

/// The child between fork and exec: its own session and process group with
/// no controlling terminal, the pipes as its stdin, stdout and stderr, every
/// signal at its default disposition and an empty mask, the requested
/// working directory, then exec. Any failure writes errno to `error_fd` and
/// exits 127.
///
/// `fds` are the child's pipe ends, all above 2 and close-on-exec; their
/// `dup2` copies onto 0 to 2 are not, so exactly those three survive the
/// exec.
///
/// # Safety
///
/// Only call in a freshly forked child; uses only async-signal-safe calls.
#[cfg_attr(coverage_nightly, coverage(off))]
unsafe fn child_after_fork(
    fds: [RawFd; 3],
    prepared: &Prepared,
    argv: &[*const libc::c_char],
    envp: &[*const libc::c_char],
    error_fd: RawFd,
) -> ! {
    #[cfg_attr(coverage_nightly, coverage(off))]
    unsafe fn fail(error_fd: RawFd) -> ! {
        unsafe {
            let errno = *errno_location();
            libc::write(error_fd, (&errno as *const i32).cast(), 4);
            libc::_exit(127)
        }
    }
    unsafe {
        // A session of its own: the client ends the program's process tree
        // by its process group, and no terminal is ever its controlling
        // one (the second stage has none to give).
        if libc::setsid() == -1 {
            fail(error_fd);
        }
        for (target, fd) in fds.into_iter().enumerate() {
            if libc::dup2(fd, target as libc::c_int) == -1 {
                fail(error_fd);
            }
        }
        // Default dispositions and an empty mask: ignored signals would
        // survive exec, and a program cannot un-ignore what it does not know
        // it inherited. SIGPIPE above all: the host ignores it, and a child
        // inheriting that would never die writing to a pipe nobody reads.
        for signal in 1..signal_count() {
            if signal != libc::SIGKILL && signal != libc::SIGSTOP {
                libc::signal(signal, libc::SIG_DFL);
            }
        }
        let mut empty: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&mut empty);
        libc::sigprocmask(libc::SIG_SETMASK, &empty, std::ptr::null_mut());
        if libc::chdir(prepared.cwd.as_ptr()) == -1 {
            fail(error_fd);
        }
        libc::execve(prepared.program.as_ptr(), argv.as_ptr(), envp.as_ptr());
        fail(error_fd)
    }
}

/// One past the highest signal number. Called only after fork.
#[cfg_attr(coverage_nightly, coverage(off))]
fn signal_count() -> libc::c_int {
    #[cfg(target_os = "linux")]
    {
        // SIGRTMAX is a function call on glibc; 65 covers it.
        65
    }
    #[cfg(not(target_os = "linux"))]
    {
        32
    }
}

/// This thread's `errno`, for code that may not call into std: the child
/// between fork and exec, and the signal handler in `crate::host`.
#[cfg(target_os = "linux")]
#[cfg_attr(coverage_nightly, coverage(off))]
pub(crate) unsafe fn errno_location() -> *mut libc::c_int {
    unsafe { libc::__errno_location() }
}

/// See the Linux version.
#[cfg(target_os = "macos")]
#[cfg_attr(coverage_nightly, coverage(off))]
pub(crate) unsafe fn errno_location() -> *mut libc::c_int {
    unsafe { libc::__error() }
}

/// A close-on-exec pipe: atomically on Linux (`pipe2`), in two steps on
/// macOS, which has no `pipe2`.
///
/// The daemon is single-threaded, so nothing can fork between the two
/// steps there. The in-process tests are not: libtest runs them as threads
/// of one process, and a child another test starts in that window would
/// carry the descriptor past its `exec` (an error pipe's write end held that
/// way keeps `spawn_child` waiting for that unrelated child to die, and an
/// output pipe's write end keeps a test from ever seeing its end of
/// output). The same holds for the listener and accepted connections in
/// `crate::host`. Linux makes all of them atomically; macOS has no atomic
/// form for any of them. So the crate's tests run with one test thread
/// under libtest on both platforms (INTERNALS.md, "Testing"), and nextest,
/// which runs each test in a process of its own, needs nothing.
pub(crate) fn pipe() -> io::Result<(OwnedFd, OwnedFd)> {
    let mut fds = [0; 2];
    #[cfg(target_os = "linux")]
    {
        // SAFETY: fds has room for the two descriptors pipe2 writes.
        if unsafe { libc::pipe2(fds.as_mut_ptr(), libc::O_CLOEXEC) } != 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: pipe2 returned two fresh descriptors.
        Ok(unsafe { (OwnedFd::from_raw_fd(fds[0]), OwnedFd::from_raw_fd(fds[1])) })
    }
    #[cfg(not(target_os = "linux"))]
    {
        // SAFETY: fds has room for the two descriptors pipe writes.
        if unsafe { libc::pipe(fds.as_mut_ptr()) } != 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: pipe returned two fresh descriptors.
        let pair = unsafe { (OwnedFd::from_raw_fd(fds[0]), OwnedFd::from_raw_fd(fds[1])) };
        set_cloexec(fds[0])?;
        set_cloexec(fds[1])?;
        Ok(pair)
    }
}

/// Set `FD_CLOEXEC` on `fd`, keeping its other descriptor flags. For the
/// descriptors macOS cannot open close-on-exec in one call; Linux opens
/// every one of them that way, so there only the tests call it.
#[cfg_attr(target_os = "linux", allow(dead_code))]
pub(crate) fn set_cloexec(fd: RawFd) -> io::Result<()> {
    // SAFETY: fcntl on a valid descriptor with integer arguments.
    unsafe {
        let flags = libc::fcntl(fd, libc::F_GETFD);
        if flags == -1 || libc::fcntl(fd, libc::F_SETFD, flags | libc::FD_CLOEXEC) == -1 {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(())
}

/// Set `O_NONBLOCK` on `fd`, keeping its other status flags.
pub(crate) fn set_nonblocking(fd: RawFd) -> io::Result<()> {
    // SAFETY: fcntl on a valid descriptor with integer arguments.
    unsafe {
        let flags = libc::fcntl(fd, libc::F_GETFL);
        if flags == -1 || libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK) == -1 {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(())
}

/// Close every descriptor above stderr except `keep`: the host must not
/// hold its starter's sockets, locks or pipes for weeks. Runs after
/// [`null_stdio`], which is what 0 to 2 then hold.
fn close_inherited(keep: &[RawFd]) -> Result<(), String> {
    let open: Vec<RawFd> = std::fs::read_dir("/dev/fd")
        .map_err(|error| format!("listing open descriptors: {error}"))?
        .filter_map(|entry| entry.ok()?.file_name().to_str()?.parse().ok())
        .collect();
    for fd in open {
        if fd > 2 && !keep.contains(&fd) {
            // SAFETY: closing a descriptor number this process may hold; one
            // already gone (the listing's own) just fails.
            unsafe { libc::close(fd) };
        }
    }
    Ok(())
}

/// Put stdin, stdout and stderr on `/dev/null`, whichever of them the
/// starter left open or closed.
fn null_stdio() -> Result<(), String> {
    let null: OwnedFd = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/null")
        .map_err(|error| format!("opening /dev/null: {error}"))?
        .into();
    // With a standard descriptor closed, the open above returns that very
    // number; `dup2` onto it would do nothing, and closing `null` would
    // then close it again, leaving the slot for the next socket or pipe.
    let null = above_stdio(null).map_err(|error| format!("opening /dev/null: {error}"))?;
    for target in 0..3 {
        // SAFETY: dup2 onto the standard descriptors.
        if unsafe { libc::dup2(null.as_raw_fd(), target) } == -1 {
            return Err(format!("redirecting stdio: {}", io::Error::last_os_error()));
        }
    }
    Ok(())
}

/// `fd` renumbered to 3 or above (close-on-exec), the original closed: for
/// a descriptor that must not sit where stdin, stdout or stderr go, because
/// those are about to be redirected. Always copies, which costs one call
/// where `fd` is already above them.
fn above_stdio(fd: OwnedFd) -> io::Result<OwnedFd> {
    // SAFETY: fcntl on a valid descriptor; F_DUPFD_CLOEXEC returns a fresh
    // one at or above 3.
    let moved = unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_DUPFD_CLOEXEC, 3) };
    if moved < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: fcntl returned a fresh descriptor this function now owns.
    Ok(unsafe { OwnedFd::from_raw_fd(moved) })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Descriptor flags as `fcntl` reports them.
    fn flags(fd: RawFd) -> (libc::c_int, libc::c_int) {
        // SAFETY: fcntl queries on a descriptor the test owns.
        unsafe {
            (
                libc::fcntl(fd, libc::F_GETFD),
                libc::fcntl(fd, libc::F_GETFL),
            )
        }
    }

    /// A child spec running `script` under `/bin/sh -c`.
    fn shell_spec(script: &str) -> Spawn {
        Spawn {
            argv: ["/bin/sh", "-c", script]
                .iter()
                .map(|arg| arg.as_bytes().to_vec())
                .collect(),
            cwd: b"/".to_vec(),
            env: vec![b"PATH=/usr/bin:/bin".to_vec()],
            journal_cap: 1 << 20,
            tag: Vec::new(),
            initial_checkpoint: None,
        }
    }

    /// Wait up to ten seconds for the test's own child to write a pid to
    /// `pid_file`, and return it.
    fn wait_for_pid(pid_file: &Path) -> libc::pid_t {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        loop {
            let text = std::fs::read_to_string(pid_file).unwrap_or_default();
            if let Ok(pid) = text.trim().parse::<libc::pid_t>() {
                assert!(pid > 1, "implausible pid {pid}");
                return pid;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "the child never wrote its pid"
            );
            // sleep-ok: polling interval for a pid file the test's own child writes.
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }

    /// Setting close-on-exec or non-blocking adds the flag and keeps it
    /// set when it already was, leaving the other flags alone.
    ///
    /// Why: some descriptors arrive with a flag already set (on macOS an
    /// accepted connection inherits `O_NONBLOCK` from the listener), and a
    /// helper that toggled instead of setting would turn it off there and
    /// leave the host's loop blocked on one connection. Spec: after one or
    /// two calls, `FD_CLOEXEC` and `O_NONBLOCK` are set; the access mode is
    /// unchanged.
    #[test]
    fn the_descriptor_flag_helpers_set_and_never_toggle() {
        let (read, _write) = pipe().expect("fixture: a pipe");
        let fd = read.as_raw_fd();
        // Linux's pipe helper already sets close-on-exec. Clear it so the
        // first call must set the flag, then the second must leave it set.
        // SAFETY: fd is an open descriptor owned by this test.
        assert_eq!(unsafe { libc::fcntl(fd, libc::F_SETFD, 0) }, 0);
        assert_eq!(flags(fd).0 & libc::FD_CLOEXEC, 0);
        let (_, before) = flags(fd);
        for _ in 0..2 {
            set_cloexec(fd).unwrap();
            set_nonblocking(fd).unwrap();
            let (fd_flags, status) = flags(fd);
            assert_ne!(fd_flags & libc::FD_CLOEXEC, 0);
            assert_ne!(status & libc::O_NONBLOCK, 0);
            assert_eq!(status & libc::O_ACCMODE, before & libc::O_ACCMODE);
        }
    }

    /// The host's ends of the child's pipes are non-blocking and
    /// close-on-exec, and point the right way.
    ///
    /// Why: one blocking end would let the program stall the whole event
    /// loop (a full stdin pipe, an output pipe with nothing to read), and an
    /// end without close-on-exec would be inherited by the next child
    /// anything in the host starts, holding the program's pipes open
    /// (CONTRACT.md, "The child"). Spec: the stdin end is write-only, the
    /// stdout and stderr ends read-only, and all three have `O_NONBLOCK`
    /// and `FD_CLOEXEC`.
    #[test]
    fn the_hosts_pipe_ends_are_non_blocking_and_close_on_exec() {
        let pipes = open_pipes().expect("fixture: the pipes");
        for (fd, mode) in [
            (pipes.host.stdin.as_raw_fd(), libc::O_WRONLY),
            (pipes.host.stdout.as_raw_fd(), libc::O_RDONLY),
            (pipes.host.stderr.as_raw_fd(), libc::O_RDONLY),
        ] {
            let (fd_flags, status) = flags(fd);
            assert_ne!(fd_flags & libc::FD_CLOEXEC, 0, "descriptor {fd}");
            assert_ne!(status & libc::O_NONBLOCK, 0, "descriptor {fd}");
            assert_eq!(status & libc::O_ACCMODE, mode, "descriptor {fd}");
        }
    }

    /// A SIGTERM noted during the start fails the start: before the child is
    /// started, or once it is, with the child killed and reaped.
    ///
    /// Why: a host told to end while it starts must neither report ready
    /// nor leave behind a child started for nothing (CONTRACT.md, "Start and
    /// readiness"). The test process installs no handler that could note a
    /// SIGTERM, so the check is handed in. Spec: with a SIGTERM noted from
    /// the start, the start fails saying so after a single check, and the
    /// child never ran (its pid file never appears); with one noted only
    /// once the child runs (it records its pid in a file first), the start
    /// fails after the second check, and that pid then names no process, not
    /// even a zombie.
    #[test]
    fn a_sigterm_during_the_start_fails_it() {
        use std::cell::Cell;
        let dir = tempfile::tempdir().expect("fixture: a directory");
        let pid_file = dir.path().join("pid");
        let guard = GroupGuard::new(&pid_file);
        let script = format!("echo $$ > '{}'; exec /bin/sleep 1000", pid_file.display());
        let spawn = shell_spec(&script);
        let attempt = |terminated: &dyn Fn() -> bool| {
            let socket = dir.path().join("h");
            let _ = std::fs::remove_file(&socket);
            let (listener, file) = crate::host::listen(&socket).expect("fixture: a socket");
            let (signals, _) = pipe().expect("fixture: a pipe");
            let prepared = Prepared::new(&spawn).expect("fixture: the spec");
            after_bind(
                &socket,
                file,
                spawn.clone(),
                prepared,
                (listener, signals),
                terminated,
            )
            .err()
        };

        let calls = Cell::new(0);
        let error = attempt(&|| {
            calls.set(calls.get() + 1);
            true
        });
        assert_eq!(error.as_deref(), Some(TERMINATED_DURING_START));
        assert_eq!(calls.get(), 1, "the start went past the first check");
        assert!(!pid_file.exists(), "a child was started");

        let calls = Cell::new(0);
        let child = Cell::new(None);
        let error = attempt(&|| {
            calls.set(calls.get() + 1);
            if calls.get() == 1 {
                return false;
            }
            child.set(Some(wait_for_pid(&pid_file)));
            true
        });
        assert_eq!(error.as_deref(), Some(TERMINATED_DURING_START));
        let pid = child.get().expect("premise: the child ran");
        // SAFETY: probing, and if need be ending, the test's own child.
        let alive = unsafe { libc::kill(pid, 0) } == 0;
        if alive {
            unsafe {
                libc::kill(pid, libc::SIGKILL);
                libc::waitpid(pid, std::ptr::null_mut(), 0);
            }
        }
        assert!(!alive, "the child {pid} was left behind");
        guard.disarm();
    }

    /// A start whose readiness report has no reader fails: its child is
    /// killed and reaped and its socket removed; one whose report is read
    /// hands the host on to run.
    ///
    /// Why: a starter that gave up (a supervisor whose spawn timed out and
    /// killed the first stage) told its caller the start failed, so a host
    /// that ran on would serve a program nobody knows about (CONTRACT.md,
    /// "Start and readiness"). Spec: with a child that records its pid, a
    /// report written to a pipe whose read end is closed gives no host, and
    /// afterwards the child's pid names no process (not even a zombie) and
    /// the socket file is gone; a report written to an open pipe gives the
    /// host back and the reader gets `ok`.
    #[test]
    fn a_readiness_report_nobody_reads_ends_the_start() {
        let dir = tempfile::tempdir().expect("fixture: a directory");
        let pid_file = dir.path().join("pid");
        // Both starts write this pid file, each after the last's is removed,
        // so a failure anywhere ends the group of whichever child runs then.
        let guard = GroupGuard::new(&pid_file);
        let script = format!("echo $$ > '{}'; exec /bin/sleep 1000", pid_file.display());
        let spawn = shell_spec(&script);
        let socket = dir.path().join("h");
        let started = || {
            let _ = std::fs::remove_file(&pid_file);
            let (listener, file) = crate::host::listen(&socket).expect("fixture: a socket");
            let (signals, _) = pipe().expect("fixture: a pipe");
            let prepared = Prepared::new(&spawn).expect("fixture: the spec");
            let host = after_bind(
                &socket,
                file,
                spawn.clone(),
                prepared,
                (listener, signals),
                &|| false,
            )
            .expect("fixture: the start");
            (host, wait_for_pid(&pid_file))
        };

        let (host, pid) = started();
        let (read, write) = pipe().expect("fixture: a pipe");
        drop(read);
        let kept = report_ready(host, std::fs::File::from(write));
        // SAFETY: probing, and if need be ending, the test's own child.
        let alive = unsafe { libc::kill(pid, 0) } == 0;
        if alive {
            unsafe {
                libc::kill(pid, libc::SIGKILL);
                libc::waitpid(pid, std::ptr::null_mut(), 0);
            }
        }
        assert!(kept.is_none(), "an unreported start handed its host on");
        assert!(!alive, "the child {pid} was left behind");
        assert!(
            std::fs::symlink_metadata(&socket).is_err(),
            "the socket was left behind"
        );

        let (host, _) = started();
        let (read, write) = pipe().expect("fixture: a pipe");
        let host = report_ready(host, std::fs::File::from(write)).expect("a reported start");
        let mut report = Vec::new();
        std::fs::File::from(read)
            .read_to_end(&mut report)
            .expect("reading the report");
        assert_eq!(report, b"ok");
        // Ends this fixture's child and socket the same way.
        host.abandon();
        guard.disarm();
        assert!(std::fs::symlink_metadata(&socket).is_err());
    }

    /// An abandoned start ends the child's whole process group, not only the
    /// child.
    ///
    /// Why: a program forks as soon as it runs (a shell starting a
    /// background job, say), and a start that fails must not leave what it
    /// forked running for nobody (CONTRACT.md, "Start and readiness").
    /// Killing the child's pid alone would end the shell and orphan the job.
    /// Spec: with a child shell that starts a background `sleep` (in the
    /// shell's own process group, as a shell without job control does) and
    /// records both pids, abandoning the start before readiness is reported
    /// leaves the job not running (gone, or a zombie awaiting its new
    /// parent) within a bounded wait.
    #[test]
    fn an_abandoned_start_ends_the_childs_process_group() {
        let dir = tempfile::tempdir().expect("fixture: a directory");
        let pids = dir.path().join("pids");
        let script = format!(
            "/bin/sleep 1000 & echo \"$$ $!\" > '{}.tmp'; mv '{0}.tmp' '{0}'; wait",
            pids.display()
        );
        let spawn = shell_spec(&script);
        let guard = GroupGuard::new(&pids);
        let socket = dir.path().join("h");
        let (listener, file) = crate::host::listen(&socket).expect("fixture: a socket");
        let (signals, _) = pipe().expect("fixture: a pipe");
        let prepared = Prepared::new(&spawn).expect("fixture: the spec");
        let host = after_bind(
            &socket,
            file,
            spawn.clone(),
            prepared,
            (listener, signals),
            &|| false,
        )
        .expect("fixture: the start");

        let wait = std::time::Duration::from_secs(10);
        let deadline = std::time::Instant::now() + wait;
        let (child, grandchild) = loop {
            // Written whole by a rename, so a read never sees half of it.
            let text = std::fs::read_to_string(&pids).unwrap_or_default();
            let mut fields = text.split_whitespace().map(str::parse::<libc::pid_t>);
            if let (Some(Ok(child)), Some(Ok(grandchild))) = (fields.next(), fields.next()) {
                break (child, grandchild);
            }
            assert!(
                std::time::Instant::now() < deadline,
                "the child never recorded its pids"
            );
            // sleep-ok: polling interval for a pid file the test's own child writes.
            std::thread::sleep(std::time::Duration::from_millis(20));
        };
        assert!(
            child > 1 && grandchild > 1,
            "implausible pids {child} {grandchild}"
        );
        // SAFETY: getpgid only reads the process's group.
        assert_eq!(
            unsafe { libc::getpgid(grandchild) },
            child,
            "premise: the background job is in the child's process group"
        );

        let (read, write) = pipe().expect("fixture: a pipe");
        drop(read);
        assert!(report_ready(host, std::fs::File::from(write)).is_none());

        let deadline = std::time::Instant::now() + wait;
        let mut ended = !running(grandchild);
        while !ended && std::time::Instant::now() < deadline {
            // sleep-ok: polling interval for the end of a process the test's own child started.
            std::thread::sleep(std::time::Duration::from_millis(20));
            ended = !running(grandchild);
        }
        if !ended {
            // SAFETY: ending the background job the test's own child started.
            unsafe { libc::kill(grandchild, libc::SIGKILL) };
        }
        assert!(
            ended,
            "the child's background job {grandchild} outlived the start"
        );
        guard.disarm();
    }

    /// Kills the process group of a child a test started when dropped
    /// while armed, so a failing assertion (or a panic in a fixture) cannot
    /// leave the child and what it forked running for the rest of the test
    /// run. The child is found through the pid file it writes, whose first
    /// field is its pid; it leads its own session, so that is its group.
    ///
    /// A test disarms it once it has seen the group end: the group's number
    /// is free for reuse from then on, and must not be signalled.
    struct GroupGuard {
        pid_file: PathBuf,
        armed: bool,
    }

    impl GroupGuard {
        fn new(pid_file: &Path) -> Self {
            Self {
                pid_file: pid_file.to_owned(),
                armed: true,
            }
        }

        fn disarm(mut self) {
            self.armed = false;
        }
    }

    impl Drop for GroupGuard {
        fn drop(&mut self) {
            if !self.armed {
                return;
            }
            let text = std::fs::read_to_string(&self.pid_file).unwrap_or_default();
            if let Some(Ok(pid)) = text
                .split_whitespace()
                .next()
                .map(str::parse::<libc::pid_t>)
                && pid > 1
            {
                // SAFETY: ending the process group of the test's own child.
                unsafe { libc::kill(-pid, libc::SIGKILL) };
            }
        }
    }

    /// Whether `pid` exists and is not a zombie: an orphan killed with its
    /// group stays a zombie until whoever adopted it reaps it, which this
    /// test does not control.
    fn running(pid: libc::pid_t) -> bool {
        // SAFETY: signal 0 only checks for the process.
        if unsafe { libc::kill(pid, 0) } != 0 {
            return false;
        }
        #[cfg(target_os = "linux")]
        let state = std::fs::read_to_string(format!("/proc/{pid}/stat"))
            .ok()
            .and_then(|stat| stat.rsplit_once(") ").map(|(_, rest)| rest.to_owned()))
            .unwrap_or_default();
        #[cfg(target_os = "macos")]
        let state = std::process::Command::new("/bin/ps")
            .args(["-o", "stat=", "-p", &pid.to_string()])
            .output()
            .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
            .unwrap_or_default();
        !state.is_empty() && !state.starts_with('Z')
    }
}
