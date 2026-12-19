//! Running a helper program asynchronously with a deadline, bounded output,
//! and group-signal cleanup for ordinary descendants.
//!
//! The supervisor shells out to small helpers (`systemctl --user`, `git`)
//! whose output it parses and whose runtime it cannot predict: a wedged user
//! manager or a misconfigured Git can hang, print without end, or fork a
//! child that keeps the pipes open after the parent exits. [`GroupChild`]
//! holds the three limits every such call needs. The program runs in its own
//! process group, so one signal requests termination of same-group descendants.
//! Deliberate session/group escape is outside this contract. Each output stream
//! is read up to a byte cap, and one byte past it counts as a refusal rather
//! than a truncation. And the whole run, reading included, ends at a
//! deadline. A program's stdin is the null device, except for
//! [`run_until_answered`], which writes one request, keeps stdin open until
//! stdout answers it, and only then closes it. Its diagnostic stderr
//! alone may be truncated without failing the run.

use std::io;
use std::process::{ExitStatus, Output, Stdio};
use tokio::io::{AsyncRead, AsyncReadExt as _};
use tokio::process::{Child, ChildStdin, Command};
use tokio::time::{Duration, Instant};

/// How much of each output stream a run keeps.
#[derive(Debug, Clone, Copy)]
pub struct OutputCaps {
    /// The most stdout bytes accepted. More is [`Ended::OutputOverCap`].
    pub stdout: usize,
    /// The most stderr bytes accepted, or `None` to discard stderr entirely
    /// (it is then connected to the null device, never read).
    pub stderr: Option<usize>,
}

/// How a bounded run ended.
#[derive(Debug)]
pub enum Ended {
    /// The program exited on its own, within the deadline and the caps. Its
    /// stderr is empty when [`OutputCaps::stderr`] was `None`.
    Exited(Output),
    /// The deadline passed first. The group was killed and reaped.
    TimedOut,
    /// A stream exceeded its cap. The group was killed and reaped.
    OutputOverCap,
}

/// A spawned program leading its own process group.
///
/// Dropping one that has not been reaped signals the whole group. This is a
/// termination request, not proof that every descendant has exited. Reaping the
/// leader is then left to tokio (`kill_on_drop`), and the caller that needs
/// to know the child is gone must reap it through [`GroupChild::kill_and_reap`]
/// or [`GroupChild::finish`] instead of dropping it.
#[derive(Debug)]
pub struct GroupChild {
    child: Child,
    /// The group id, which `process_group(0)` or detached `setsid` makes equal
    /// to the leader's pid. `None` only if the OS reported no pid for a live spawn.
    group: Option<i32>,
    reaped: bool,
    stdout_open: bool,
    /// The spare guard's lifetime pipe must outlive `Child::wait`, which closes
    /// Child.stdin automatically. Never clone this writer into another process.
    _tether: Option<ChildStdin>,
}

impl GroupChild {
    /// Spawn `command` as the leader of a new process group, with stdin
    /// closed and stdout piped. Stderr is piped only when `caps.stderr` asks
    /// for it; otherwise it goes to the null device.
    pub fn spawn(command: &mut Command, caps: OutputCaps) -> io::Result<Self> {
        Self::spawn_with_stdin(command, caps, Stdio::null())
    }

    /// [`Self::spawn`] with `stdin` as the program's standard input, for
    /// [`run_until_answered`], which pipes it.
    fn spawn_with_stdin(command: &mut Command, caps: OutputCaps, stdin: Stdio) -> io::Result<Self> {
        command
            .stdin(stdin)
            .stdout(Stdio::piped())
            .stderr(if caps.stderr.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .process_group(0)
            .kill_on_drop(true);
        let child = command.spawn()?;
        let group = child.id().and_then(|pid| i32::try_from(pid).ok());
        Ok(GroupChild {
            child,
            group,
            reaped: false,
            stdout_open: true,
            _tether: None,
        })
    }

    /// Start the spare guard without a controlling terminal, at low CPU priority.
    /// Its stdin is an owner-lifetime pipe, not user input. `setsid` supplies the
    /// group identity itself: setting a process group first would prevent it.
    /// Ordinary callers retain [`Self::spawn`]'s existing process-group policy.
    pub fn spawn_detached_tethered(command: &mut Command, caps: OutputCaps) -> io::Result<Self> {
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(if caps.stderr.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .kill_on_drop(true);
        // SAFETY: only async-signal-safe libc calls run between fork and exec;
        // no allocation, logging, mutex or captured Rust state is touched.
        unsafe {
            command.pre_exec(|| {
                if libc::setsid() == -1 || libc::setpriority(libc::PRIO_PROCESS, 0, 10) == -1 {
                    return Err(io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let mut child = command.spawn()?;
        let group = child.id().and_then(|pid| i32::try_from(pid).ok());
        let tether = child.stdin.take();
        Ok(Self {
            child,
            group,
            reaped: false,
            stdout_open: true,
            _tether: tether,
        })
    }

    /// Whether the leader has been waited for, so its exit is known.
    pub fn is_reaped(&self) -> bool {
        self.reaped
    }

    /// Read both streams to their end and wait for the leader, all before
    /// `deadline` and within `caps`; on timeout or overflow, kill the group
    /// and reap it.
    ///
    /// Callable once. An `Err` is an I/O failure reading or waiting, after
    /// which the group has been signalled but may not be reaped: check
    /// [`GroupChild::is_reaped`] before treating the program as gone.
    pub async fn finish(&mut self, deadline: Instant, caps: OutputCaps) -> io::Result<Ended> {
        assert!(self.stdout_open, "GroupChild::finish called twice");
        self.stdout_open = false;
        let stdout = self.child.stdout.take().expect("stdout is piped at spawn");
        let stderr = self.child.stderr.take();
        // `try_join!` so the first stream past its cap ends BOTH reads at
        // once: a program that floods stdout while holding stderr open must
        // be refused now, not left running until the deadline.
        let read = async {
            tokio::try_join!(read_capped(stdout, caps.stdout), async {
                match (stderr, caps.stderr) {
                    (Some(stderr), Some(cap)) => read_capped(stderr, cap).await,
                    _ => Ok(Vec::new()),
                }
            })
        };
        let (stdout, stderr) = match tokio::time::timeout_at(deadline, read).await {
            Err(_) => {
                self.kill_and_reap().await?;
                return Ok(Ended::TimedOut);
            }
            Ok(Err(error)) if is_over_cap(&error) => {
                self.kill_and_reap().await?;
                return Ok(Ended::OutputOverCap);
            }
            Ok(Err(error)) => {
                self.kill_group();
                return Err(error);
            }
            Ok(Ok(streams)) => streams,
        };
        let status = match tokio::time::timeout_at(deadline, self.child.wait()).await {
            Err(_) => {
                self.kill_and_reap().await?;
                return Ok(Ended::TimedOut);
            }
            Ok(status) => status?,
        };
        self.reaped = true;
        Ok(Ended::Exited(Output {
            status,
            stdout,
            stderr,
        }))
    }

    /// Kill the whole group and wait for the leader.
    pub async fn kill_and_reap(&mut self) -> io::Result<ExitStatus> {
        self.kill_group();
        let status = self.child.wait().await?;
        self.reaped = true;
        Ok(status)
    }

    /// Send SIGKILL to the group, and to the leader directly in case it has
    /// already left the group. Harmless if they are gone.
    pub fn kill_group(&mut self) {
        if let Some(group) = self.group {
            // SAFETY: `kill` with a negative pid signals a process group and
            // touches no memory. A group that is already gone answers ESRCH,
            // which is the outcome this wants anyway.
            unsafe { libc::kill(-group, libc::SIGKILL) };
        }
        let _ = self.child.start_kill();
    }
}

impl Drop for GroupChild {
    fn drop(&mut self) {
        if !self.reaped {
            self.kill_group();
        }
    }
}

/// Spawn `command` and [`GroupChild::finish`] it: the one-call form for a
/// caller with nothing to hold across the run.
pub async fn run(command: &mut Command, deadline: Instant, caps: OutputCaps) -> io::Result<Ended> {
    GroupChild::spawn(command, caps)?
        .finish(deadline, caps)
        .await
}

/// How a [`run_until_answered`] run ended.
#[derive(Debug)]
pub enum Asked<T> {
    /// Stdout answered the request: the caller's test returned this for the
    /// complete lines read so far (or for all of stdout, once it ended). By
    /// the time this is returned, stdin has been closed and the group killed
    /// and reaped.
    Answered(T),
    /// Keep the diagnostic prefix even on a timeout or stdout overflow.
    Unanswered(ProbeEnd, Vec<u8>),
}

/// Unlike [`Ended`], a probe reports the leader's status even when the
/// group needed killing. The leader may have failed independently long
/// before a descendant holding stdout caused the timeout.
#[derive(Debug)]
pub enum ProbeEnd {
    Exited(Output),
    TimedOut(ExitStatus),
    OutputOverCap(ExitStatus),
}

/// The caller may display this much of an unanswered probe's stderr.
/// Keep a token's worth of lookahead beyond it for detecting echoes.
pub(crate) const PROBE_STDERR_PREFIX: usize = 1024;

/// Run `command` as its own process group, write `request` to its stdin,
/// and read its stdout until `answer` finds an answer there; only then close
/// stdin. The run ends at the answer, at the end of stdout, at `deadline`,
/// or once stdout passes `stdout_cap` bytes with no answer yet. Drain stderr
/// concurrently even past the diagnostic cap so it cannot block an answer.
///
/// This is for a program that serves requests on stdin until its input
/// ends, as an agent's JSON-RPC server does. Why stdin stays open until the
/// answer: such a program may treat the end of its input as a request to
/// shut down and race that shutdown against its reply. Codex 0.177.4's
/// `app-server --listen stdio://` does exactly that, and exited without a
/// word in 7 of 25 measured runs when its stdin closed right after the
/// request. With stdin held open until the reply arrived it answered 15 of
/// 15. Why the write runs alongside the read rather than before it: a
/// program may answer (or flood) before it has read everything, and a writer
/// that waited for a full pipe buffer while nobody drained stdout would hold
/// the run until the deadline.
///
/// `answer` is offered stdout from its start through the end of the last
/// complete line, each time a read completes a line within the cap, and all
/// of it once stdout ends, so a final line without a newline still counts.
/// Output after the answer does not count against the cap and is not kept.
///
/// After the answer, closing stdin is the program's cue to exit. It gets
/// `exit_grace` (never past `deadline`) for its stdout to end, which stands
/// for its exit: the pipe's end comes once every process holding it has
/// exited or closed it. The group is then killed before the leader is
/// reaped, whether or not it ended in time. Killing it in every case means
/// nothing the program started outlives the run, and doing it before the
/// reap means the group id still names this group (an unreaped leader
/// keeps it from being reused). Waiting first, rather than killing at once,
/// lets a program that exits at the end of its input finish its own
/// shutdown instead of being cut off mid-write, while one that keeps
/// printing, or leaves a descendant holding stdout, costs at most the grace.
///
/// A program that exits, or closes its stdin, without reading all of
/// `request` is not an error here (the broken pipe is ignored): what it
/// printed is still its answer, for `answer` to judge. Any other write
/// failure is returned as `Err` once a run with no answer has ended, since
/// an answer makes it moot.
pub async fn run_until_answered<T>(
    command: &mut Command,
    request: &[u8],
    deadline: Instant,
    exit_grace: Duration,
    stdout_cap: usize,
    mut answer: impl FnMut(&[u8]) -> Option<T>,
) -> io::Result<Asked<T>> {
    const STDERR_CAP: usize = PROBE_STDERR_PREFIX + farhelm_proto::recipes::TOKEN_CAP;
    let caps = OutputCaps {
        stdout: stdout_cap,
        stderr: Some(STDERR_CAP),
    };
    let mut child = GroupChild::spawn_with_stdin(command, caps, Stdio::piped())?;
    let mut stderr = child.child.stderr.take().expect("stderr is piped at spawn");
    let mut prefix = Vec::new();
    let exchange = exchange_request(
        &mut child,
        request,
        deadline,
        exit_grace,
        stdout_cap,
        &mut answer,
    );
    let result = {
        let drain = async {
            let _ = (&mut stderr)
                .take(STDERR_CAP as u64)
                .read_to_end(&mut prefix)
                .await;
            discard(stderr).await;
        };
        tokio::pin!(drain, exchange);
        tokio::select! {
            () = &mut drain => exchange.await?,
            outcome = &mut exchange => {
                let result = outcome?;
                if result.is_err() {
                    // The last write can be ready in the pipe before the
                    // reactor reports it. Give it one bounded chance even
                    // if a background descendant retained the descriptor.
                    let settle = deadline.min(Instant::now() + Duration::from_millis(100));
                    let _ = tokio::time::timeout_at(settle, drain).await;
                }
                result
            }
        }
    };
    Ok(match result {
        Ok(found) => Asked::Answered(found),
        Err(end) => Asked::Unanswered(end, prefix),
    })
}

/// Own stdin, stdout and process cleanup while the caller drains stderr.
/// The inner result distinguishes an unanswered exchange from I/O failure.
async fn exchange_request<T>(
    child: &mut GroupChild,
    request: &[u8],
    deadline: Instant,
    exit_grace: Duration,
    stdout_cap: usize,
    answer: &mut impl FnMut(&[u8]) -> Option<T>,
) -> io::Result<Result<T, ProbeEnd>> {
    use tokio::io::AsyncWriteExt as _;
    // This run reads stdout itself, so `finish` must never be called on it.
    child.stdout_open = false;
    let mut stdout = child.child.stdout.take().expect("stdout is piped at spawn");
    let stdin = child.child.stdin.take();
    // The write hands stdin back when it is done, so the pipe outlives the
    // request: closing it is the answer's cue, not the write's.
    let write = async move {
        let mut stdin = stdin?;
        let written = match stdin.write_all(request).await {
            Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
            other => other,
        };
        Some((stdin, written))
    };
    let exchange = async {
        let mut write = std::pin::pin!(write);
        let mut read = std::pin::pin!(read_until_answer(&mut stdout, stdout_cap, answer));
        let mut written = None;
        let read = loop {
            tokio::select! {
                done = &mut write, if written.is_none() => {
                    written = Some(done);
                }
                read = &mut read => break read,
            }
        };
        // Whichever holds stdin now (the unfinished write, or the stdin it
        // handed back) is dropped on the way out, which closes the pipe.
        let written = written.flatten().map(|(_stdin, written)| written);
        (read, written)
    };
    let (reading, written) = match tokio::time::timeout_at(deadline, exchange).await {
        Err(_) => {
            return Ok(Err(ProbeEnd::TimedOut(child.kill_and_reap().await?)));
        }
        Ok((Err(error), _)) if is_over_cap(&error) => {
            return Ok(Err(ProbeEnd::OutputOverCap(child.kill_and_reap().await?)));
        }
        Ok((Err(error), _)) => {
            child.kill_group();
            return Err(error);
        }
        Ok((Ok(reading), written)) => (reading, written),
    };
    match reading {
        Reading::Answered(found) => {
            let settle = deadline.min(Instant::now() + exit_grace);
            let _ = tokio::time::timeout_at(settle, discard(&mut stdout)).await;
            child.kill_and_reap().await?;
            Ok(Ok(found))
        }
        Reading::Ended(output) => {
            // Stdout has ended, so the program is gone or going; the deadline
            // still bounds a leader that closed stdout and lingers.
            let status = match tokio::time::timeout_at(deadline, child.child.wait()).await {
                Err(_) => {
                    return Ok(Err(ProbeEnd::TimedOut(child.kill_and_reap().await?)));
                }
                Ok(status) => status?,
            };
            child.reaped = true;
            if let Some(Err(error)) = written {
                return Err(error);
            }
            Ok(Err(ProbeEnd::Exited(Output {
                status,
                stdout: output,
                stderr: Vec::new(),
            })))
        }
    }
}

/// What [`read_until_answer`] found: an answer, or the end of the stream
/// with everything it held.
enum Reading<T> {
    Answered(T),
    Ended(Vec<u8>),
}

/// Read `stream` until `answer` accepts what it holds, offering the stream
/// through its last complete line whenever a read completes one, and all of
/// it at its end. Fails with [`OverCap`] once the stream passes `cap` bytes
/// with no answer; like [`read_capped`], it keeps at most one byte past the
/// cap, and only lines ending within the cap are offered.
async fn read_until_answer<T>(
    mut stream: impl AsyncRead + Unpin,
    cap: usize,
    answer: &mut impl FnMut(&[u8]) -> Option<T>,
) -> io::Result<Reading<T>> {
    let mut output = Vec::new();
    // On the heap for the reason `read_capped` gives.
    let mut chunk = vec![0_u8; 4096];
    loop {
        let read = stream.read(&mut chunk).await?;
        if read == 0 {
            return Ok(match answer(&output) {
                Some(found) => Reading::Answered(found),
                None => Reading::Ended(output),
            });
        }
        let before = output.len();
        let room = cap + 1 - before;
        output.extend_from_slice(&chunk[..read.min(room)]);
        let within = output.len().min(cap);
        if let Some(end) = output[..within].iter().rposition(|&byte| byte == b'\n')
            && end >= before
            && let Some(found) = answer(&output[..=end])
        {
            return Ok(Reading::Answered(found));
        }
        if output.len() > cap {
            return Err(io::Error::other(OverCap));
        }
    }
}

/// Read `stream` to its end and throw the bytes away, so a program that
/// keeps printing after its answer never blocks on a full pipe while it
/// winds down. A read error ends it like the end of the stream: either way
/// the caller kills the group next.
async fn discard(mut stream: impl AsyncRead + Unpin) {
    let mut chunk = vec![0_u8; 4096];
    while let Ok(read) = stream.read(&mut chunk).await {
        if read == 0 {
            return;
        }
    }
}

/// The marker [`read_capped`] fails with when a stream passes its cap.
///
/// An error rather than a value so `try_join!` stops the other stream's read
/// the moment one overflows; [`is_over_cap`] tells it apart from a real I/O
/// failure.
#[derive(Debug)]
struct OverCap;

impl std::fmt::Display for OverCap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("output exceeded its cap")
    }
}

impl std::error::Error for OverCap {}

fn is_over_cap(error: &io::Error) -> bool {
    error.get_ref().is_some_and(|inner| inner.is::<OverCap>())
}

/// Read `stream` to its end, failing with [`OverCap`] once it yields more
/// than `cap` bytes. Reads at most one byte past the cap, so a flood is
/// classified without being buffered.
async fn read_capped(mut stream: impl AsyncRead + Unpin, cap: usize) -> io::Result<Vec<u8>> {
    let mut output = Vec::new();
    // On the heap, not an array: the buffer is held across an await, so an
    // array would live inside this future, and inside every future that
    // awaits a run. Two concurrent reads made that 8 KiB in each caller's
    // state, which overflowed a test thread's stack in a debug build of the
    // deeply nested teardown path.
    let mut chunk = vec![0_u8; 4096];
    loop {
        let read = stream.read(&mut chunk).await?;
        if read == 0 {
            return Ok(output);
        }
        let room = cap + 1 - output.len();
        output.extend_from_slice(&chunk[..read.min(room)]);
        if output.len() > cap {
            return Err(io::Error::other(OverCap));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    const CAPS: OutputCaps = OutputCaps {
        stdout: 16,
        stderr: Some(16),
    };

    fn sh(script: &str) -> Command {
        let mut command = Command::new("/bin/sh");
        command.arg("-c").arg(script);
        command
    }

    fn soon() -> Instant {
        Instant::now() + Duration::from_secs(10)
    }

    /// Spec: a program that exits within the limits returns its status and
    /// both streams exactly.
    #[farhelm_testtrace::test]
    async fn an_ordinary_run_returns_status_and_both_streams() {
        let ended = run(&mut sh("printf out; printf err >&2; exit 3"), soon(), CAPS)
            .await
            .unwrap();
        let Ended::Exited(output) = ended else {
            panic!("expected an exit: {ended:?}");
        };
        assert_eq!(output.status.code(), Some(3));
        assert_eq!(output.stdout, b"out");
        assert_eq!(output.stderr, b"err");
    }

    /// Spec: output exactly at the cap is accepted, and one byte more is a
    /// refusal, on either stream.
    ///
    /// The boundary is the contract callers parse against: accepting a
    /// truncated prefix as if it were the whole answer is the failure the
    /// cap exists to prevent.
    #[farhelm_testtrace::test]
    async fn the_cap_admits_exactly_its_size() {
        let at_cap = run(&mut sh("printf 0123456789abcdef"), soon(), CAPS)
            .await
            .unwrap();
        assert!(matches!(at_cap, Ended::Exited(ref out) if out.stdout.len() == 16));
        let over = run(&mut sh("printf 0123456789abcdefX"), soon(), CAPS)
            .await
            .unwrap();
        assert!(matches!(over, Ended::OutputOverCap), "{over:?}");
        let over_err = run(&mut sh("printf 0123456789abcdefX >&2"), soon(), CAPS)
            .await
            .unwrap();
        assert!(matches!(over_err, Ended::OutputOverCap), "{over_err:?}");
    }

    /// Spec: overflowing one stream ends the run at once, even while the
    /// other stream is still open.
    ///
    /// A reader that waited for both streams would leave such a program
    /// running until the deadline and then report a timeout, which is the
    /// wrong answer to the wrong question. `exec sleep` keeps the other
    /// pipe open for the whole run, so only an immediate refusal passes.
    #[farhelm_testtrace::test]
    async fn an_overflow_is_refused_while_the_other_stream_is_open() {
        for script in [
            "printf 0123456789abcdefX; exec sleep 300",
            "printf 0123456789abcdefX >&2; exec sleep 300",
        ] {
            let started = Instant::now();
            let ended = run(&mut sh(script), soon(), CAPS).await.unwrap();
            assert!(matches!(ended, Ended::OutputOverCap), "{script}: {ended:?}");
            assert!(
                started.elapsed() < Duration::from_secs(5),
                "{script}: the overflow waited for the deadline"
            );
        }
    }

    /// Whether `pid` has terminated: gone from the process table, or a
    /// zombie awaiting its parent's wait.
    ///
    /// The zombie case counts because the descendant below is not this
    /// test's child: once killed, it is reaped by whatever adopts it, on
    /// that process's schedule, so existence alone would make the test
    /// depend on an unrelated process's reaping.
    fn terminated(pid: i32) -> bool {
        let out = std::process::Command::new("ps")
            .args(["-o", "stat=", "-p", &pid.to_string()])
            .output()
            .expect("run ps");
        let stat = String::from_utf8_lossy(&out.stdout);
        let stat = stat.trim();
        stat.is_empty() || stat.starts_with('Z')
    }

    /// Spec: a deadline ends the run even when a forked descendant holds
    /// the output pipe open, and the kill reaches that descendant.
    ///
    /// This is why the program gets its own process group. Killing only the
    /// leader would leave the background `sleep` holding stdout, so the
    /// read would never see its end, and the sleep would outlive the call.
    /// The descendant is confirmed running before the deadline starts, so a
    /// slow fork cannot turn this into a test of an earlier timeout.
    #[farhelm_testtrace::test]
    async fn a_timeout_kills_the_whole_group() {
        let dir = tempfile::tempdir().unwrap();
        let pidfile = dir.path().join("descendant.pid");
        let staged = dir.path().join("descendant.pid.tmp");
        // Published by rename, so a reader never sees a partial pid.
        let script = format!(
            "sleep 300 & echo $! > {staged}; mv {staged} {pidfile}; wait",
            staged = staged.display(),
            pidfile = pidfile.display()
        );
        let mut child = GroupChild::spawn(&mut sh(&script), CAPS).unwrap();
        let ready_by = std::time::Instant::now() + Duration::from_secs(10);
        let pid: i32 = loop {
            if let Ok(text) = std::fs::read_to_string(&pidfile) {
                break text.trim().parse().expect("a whole pid");
            }
            assert!(
                std::time::Instant::now() < ready_by,
                "the shell never published its descendant's pid (pidfile {}, staged {})",
                pidfile.exists(),
                staged.exists()
            );
            // sleep-ok: polling interval while the shell forks its descendant.
            tokio::time::sleep(Duration::from_millis(10)).await;
        };
        assert!(
            !terminated(pid),
            "the descendant {pid} exited before the test began"
        );

        let started = Instant::now();
        let ended = child
            .finish(Instant::now() + Duration::from_millis(200), CAPS)
            .await
            .unwrap();
        assert!(matches!(ended, Ended::TimedOut), "{ended:?}");
        assert!(started.elapsed() < Duration::from_secs(5));
        let gone_by = std::time::Instant::now() + Duration::from_secs(5);
        while !terminated(pid) {
            assert!(
                std::time::Instant::now() < gone_by,
                "descendant {pid} survived the group kill"
            );
            // sleep-ok: polling interval while the signalled descendant dies.
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    /// The first stdout line starting with `ANSWER`, as the answer test the
    /// `run_until_answered` tests below hand it.
    fn answer_line(stdout: &[u8]) -> Option<Vec<u8>> {
        stdout
            .split(|&byte| byte == b'\n')
            .find(|line| line.starts_with(b"ANSWER"))
            .map(<[u8]>::to_vec)
    }

    /// Spec: `run_until_answered` hands the program exactly its request and
    /// keeps stdin open until stdout answers, then closes it, so a program
    /// that answers only while its input is open is answered and then exits
    /// at the end of its input on its own.
    ///
    /// Why: this is how Codex's app server behaves (it races the shutdown
    /// that end of input starts against its reply), and the launch's home
    /// probe depends on it. The stand-in answers only if neither a second
    /// line nor end of input arrives within a second, so a run that closed
    /// stdin after the request gets no answer. It then copies whatever else
    /// reaches its stdin and leaves a mark once its input ends; the mark
    /// tells a close after the answer apart from a kill after the grace, and
    /// the copy shows nothing followed the request.
    #[farhelm_testtrace::test]
    async fn stdin_stays_open_until_the_answer_and_closes_after_it() {
        let dir = tempfile::tempdir().unwrap();
        let received = dir.path().join("received");
        let finished = dir.path().join("finished");
        let script = format!(
            "IFS= read -r request\n\
             printf '%s\\n' \"$request\" > '{received}'\n\
             if IFS= read -r -t 1 _; then exit 0\n\
             elif [ $? -gt 128 ]; then\n\
             echo ANSWER\n\
             /bin/cat >> '{received}'\n\
             : > '{finished}'\n\
             fi\n",
            received = received.display(),
            finished = finished.display()
        );
        let mut command = Command::new("/bin/bash");
        command.arg("-c").arg(script);
        let asked = run_until_answered(
            &mut command,
            b"request\n",
            soon(),
            Duration::from_secs(5),
            64,
            answer_line,
        )
        .await
        .unwrap();
        assert!(
            matches!(asked, Asked::Answered(ref line) if line == b"ANSWER"),
            "{asked:?}"
        );
        assert!(
            finished.exists(),
            "the program never saw the end of its input"
        );
        assert_eq!(std::fs::read(&received).unwrap(), b"request\n");
    }

    /// Spec: once stdout has answered, the run ends within the exit grace
    /// however the program carries on, and output after the answer does not
    /// count against the cap: a program that keeps printing, and one that
    /// leaves a descendant holding stdout, are both answered within the
    /// grace, and the descendant is killed with the group.
    ///
    /// Why: the answer is all the caller wanted, so a chatty server or a
    /// stray child must neither cost the whole deadline nor turn a good
    /// answer into a flood refusal, and nothing the program started may
    /// outlive the run. The descendant publishes its pid before the answer
    /// is printed, so its pidfile exists whenever the run was answered.
    #[farhelm_testtrace::test]
    async fn an_answer_ends_the_run_however_the_program_carries_on() {
        let dir = tempfile::tempdir().unwrap();
        let pidfile = dir.path().join("descendant.pid");
        let staged = dir.path().join("descendant.pid.tmp");
        let lingering = format!(
            "sleep 300 & echo $! > '{staged}'; mv '{staged}' '{pidfile}'\n\
             IFS= read -r _; echo ANSWER; wait\n",
            staged = staged.display(),
            pidfile = pidfile.display()
        );
        for script in ["IFS= read -r _; echo ANSWER; exec yes", lingering.as_str()] {
            let started = Instant::now();
            let asked = run_until_answered(
                &mut sh(script),
                b"request\n",
                soon(),
                Duration::from_millis(200),
                16,
                answer_line,
            )
            .await
            .unwrap();
            assert!(matches!(asked, Asked::Answered(_)), "{script}: {asked:?}");
            assert!(
                started.elapsed() < Duration::from_secs(5),
                "{script}: the run outlasted its grace"
            );
        }
        let pid: i32 = std::fs::read_to_string(&pidfile)
            .expect("the descendant's pid was published before the answer")
            .trim()
            .parse()
            .expect("a whole pid");
        let gone_by = std::time::Instant::now() + Duration::from_secs(5);
        while !terminated(pid) {
            assert!(
                std::time::Instant::now() < gone_by,
                "descendant {pid} survived the answered run"
            );
            // sleep-ok: polling interval while the signalled descendant dies.
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    /// Spec: a `run_until_answered` run with no answer reports how it ended:
    /// a program that exits without answering (including one that never
    /// reads a request far larger than a pipe buffer) is an ordinary exit
    /// with its status and stdout; a last line without a newline still
    /// answers at the end of stdout; and stdout passing the cap before an
    /// answer, including an answer line that ends past the cap, is a flood,
    /// refused at once even while the program keeps running.
    ///
    /// Why: the caller tells "could not ask" apart from "asked, and it
    /// answered" by these outcomes, and a program that never reads must not
    /// turn into an I/O error the caller cannot tell from a real failure.
    #[farhelm_testtrace::test]
    async fn an_unanswered_run_reports_how_it_ended() {
        let ask = |script: &str, request: &[u8]| {
            let mut command = sh(script);
            let request = request.to_vec();
            async move {
                run_until_answered(
                    &mut command,
                    &request,
                    soon(),
                    Duration::from_secs(5),
                    16,
                    answer_line,
                )
                .await
                .unwrap()
            }
        };

        let asked = ask("printf 'noise\\n'; exit 3", b"request\n").await;
        let Asked::Unanswered(ProbeEnd::Exited(output), _) = asked else {
            panic!("expected an exit: {asked:?}");
        };
        assert_eq!(output.status.code(), Some(3));
        assert_eq!(output.stdout, b"noise\n");

        let large = vec![b'x'; 1 << 20];
        let asked = ask("printf noise; exit 0", &large).await;
        assert!(
            matches!(asked, Asked::Unanswered(ProbeEnd::Exited(ref output), _) if output.stdout == b"noise"),
            "{asked:?}"
        );

        let asked = ask("IFS= read -r _; printf ANSWER", b"request\n").await;
        assert!(
            matches!(asked, Asked::Answered(ref line) if line == b"ANSWER"),
            "{asked:?}"
        );

        for script in [
            "IFS= read -r _; printf '0123456789\\nANSWER\\n'; exec sleep 300",
            "printf 0123456789abcdefX; exec sleep 300",
        ] {
            let started = Instant::now();
            let asked = ask(script, b"request\n").await;
            assert!(
                matches!(asked, Asked::Unanswered(ProbeEnd::OutputOverCap(status), _) if !status.success()),
                "{script}: {asked:?}"
            );
            assert!(
                started.elapsed() < Duration::from_secs(5),
                "{script}: the flood waited for the deadline"
            );
        }
    }

    /// Spec: with stderr discarded, a program writing to it still runs to
    /// completion and reports empty stderr.
    #[farhelm_testtrace::test]
    async fn discarded_stderr_is_never_read() {
        let caps = OutputCaps {
            stdout: 16,
            stderr: None,
        };
        let ended = run(&mut sh("printf noise >&2; printf ok"), soon(), caps)
            .await
            .unwrap();
        let Ended::Exited(output) = ended else {
            panic!("expected an exit: {ended:?}");
        };
        assert_eq!(output.stdout, b"ok");
        assert!(output.stderr.is_empty());
    }
}
