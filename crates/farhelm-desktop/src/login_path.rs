//! Resolve the desktop's tool search path before its first runtime starts.
//!
//! A login shell can print arbitrary startup output. It passes its PATH
//! to `/bin/sh` as one argument for the private result file. Stderr is
//! diagnostic only. The shell's exit ends capture even if a job it
//! started still holds the writer. After setting PATH the app discards
//! further output so those jobs can keep writing.

use farhelm_proto::text::escaped;
use std::ffi::OsString;
use std::io::{self, Read as _};
use std::os::fd::{AsRawFd as _, OwnedFd};
use std::os::unix::ffi::OsStringExt as _;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

pub(crate) const TIMEOUT: Duration = Duration::from_secs(30);
const OUTPUT_FILE: &str = "FARHELM_LOGIN_PATH_FILE";
// The private file already exists. Appending also works for login shells
// configured to refuse overwriting an existing file with `>`.
const PRINT_PATH: &str = r#"exec /bin/sh -c 'printf "%s\n" "$1"' farhelm-login-path "$PATH" >> "$FARHELM_LOGIN_PATH_FILE""#;
const MAX_PATH: u64 = 1024 * 1024;

/// Bound both the bytes retained and the space their escaped spelling can
/// take up in the startup alert. A single control byte expands to eight.
const STDERR_CAP: usize = 1024;

/// Only a deadline expiry tells us that shell startup took too long.
#[derive(Debug)]
pub(crate) enum Failure {
    /// Includes creating or reading the result file and waiting for the child.
    Start(io::Error),
    NoPath,
    Timeout,
}

/// The startup refusal reaches stderr, Console and the alert. Keep the
/// PATH result separate so no failure can accidentally display it.
#[derive(Debug)]
pub(crate) struct LookupError {
    pub(crate) failure: Failure,
    pub(crate) shell: String,
    pub(crate) status: Option<ExitStatus>,
    pub(crate) stderr: String,
}

/// Choose advice by the name of the shell we actually tried. Even an
/// unsupported shell can return a usable PATH, so this is only for failures.
fn is_supported_login_shell(shell: &str) -> bool {
    matches!(
        Path::new(shell).file_name().and_then(|name| name.to_str()),
        Some("bash" | "zsh")
    )
}

impl std::fmt::Display for LookupError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let supported = is_supported_login_shell(&self.shell);
        match &self.failure {
            Failure::Start(error) => {
                let reason = escaped(&error.to_string());
                write!(
                    f,
                    "Farhelm couldn't read your login shell's PATH — {reason}. \
                    Check that your login shell can run and your temporary folder is writable"
                )?;
                f.write_str(if supported {
                    ", then reopen Farhelm."
                } else {
                    "."
                })?;
            }
            Failure::NoPath => {
                f.write_str("Your login shell didn't return a usable PATH.")?;
                if supported {
                    f.write_str(
                        " Check that your shell startup files set PATH and finish without errors, \
                        then reopen Farhelm.",
                    )?;
                }
            }
            Failure::Timeout => {
                write!(
                    f,
                    "Your login shell didn't return PATH within {} seconds.",
                    TIMEOUT.as_secs()
                )?;
                if supported {
                    f.write_str(
                        " Check your shell startup files for commands that take too long or wait for input, \
                        then reopen Farhelm.",
                    )?;
                }
            }
        }
        if !supported {
            // Reopening alone can leave the old SHELL in the app's environment.
            f.write_str(
                " Farhelm supports only bash and zsh as login shells. Agents and terminal tabs also need one of them. \
                Switch your login shell to bash or zsh, log out and back in, then reopen Farhelm.",
            )?;
        }
        write!(f, " Shell: {}", escaped(&self.shell))?;
        if let Some(status) = self.status {
            write!(f, " ({status})")?;
        }
        f.write_str(".")?;
        if !self.stderr.is_empty() {
            write!(f, " Error output: {}", excerpt(&self.stderr))?;
        }
        Ok(())
    }
}

/// What a startup refusal quotes of a program's own error text: one line with
/// its control characters spelled out, in at most [`STDERR_CAP`] bytes, ending
/// in `…` when there was more.
///
/// Give it all of `text`. Which characters are spelled out depends on the
/// whole, so the cut falls between the spelled units and not in the text.
pub(crate) fn excerpt(text: &str) -> String {
    let mut excerpt = String::new();
    for unit in farhelm_proto::text::escaped_units(text) {
        if excerpt.len() + unit.len() + '…'.len_utf8() > STDERR_CAP {
            excerpt.push('…');
            break;
        }
        excerpt.push_str(&unit);
    }
    excerpt
}

/// Keep the reader alive across the single-threaded PATH update. Closing
/// it when the shell exits can kill background jobs on their next write.
#[derive(Debug)]
pub(crate) struct LoginPath {
    pub(crate) path: OsString,
    pub(crate) stderr: UnixStream,
}

impl LoginPath {
    /// Start the reader only after the caller has finished changing the
    /// environment. A writer can briefly block during the handoff. Once
    /// the last writer closes, the detached thread sees EOF and exits.
    pub(crate) fn apply(self, set_path: impl FnOnce(&std::ffi::OsStr)) -> io::Result<()> {
        set_path(&self.path);
        let mut reader = self.stderr;
        reader.set_nonblocking(false)?;
        std::thread::Builder::new()
            .name("farhelm-login-stderr".into())
            .spawn(move || {
                let _ = io::copy(&mut reader, &mut io::sink());
            })?;
        Ok(())
    }
}

/// Read PATH after interactive login startup without taking
/// control of the terminal that may have launched the app. The OS bytes
/// matter here, including newlines and non-UTF-8 directory names.
/// On success call [`LoginPath::apply`] before starting the desktop.
pub(crate) fn lookup(shell: &Path, timeout: Duration) -> Result<LoginPath, LookupError> {
    let mut status = None;
    let mut stderr = Vec::new();
    let mut run = || {
        let output = tempfile::NamedTempFile::new().map_err(Failure::Start)?;
        let deadline = Instant::now() + timeout;
        let (child, mut reader) = spawn_shell(shell, output.path()).map_err(Failure::Start)?;
        let exit = wait_for_shell(child, deadline, &mut reader, &mut stderr)?;
        status = Some(exit);
        if !exit.success() {
            return Err(Failure::NoPath);
        }

        // Read the originally opened file. The final newline is the writer's,
        // distinct from any trailing newline in the value itself.
        let mut path = Vec::new();
        output
            .as_file()
            .take(MAX_PATH + 1)
            .read_to_end(&mut path)
            .map_err(Failure::Start)?;
        if path.len() as u64 > MAX_PATH
            || path.pop() != Some(b'\n')
            || path.is_empty()
            || path.contains(&0)
        {
            return Err(Failure::NoPath);
        }
        Ok(LoginPath {
            path: OsString::from_vec(path),
            stderr: reader,
        })
    };
    run().map_err(|failure| LookupError {
        failure,
        shell: shell.to_string_lossy().into_owned(),
        status,
        stderr: String::from_utf8_lossy(&stderr).into_owned(),
    })
}

/// Keep startup and its output off the launching terminal. The shell uses
/// its own PATH value even when a startup file left it unexported. `exec`
/// lets the lookup finish without running the login shell's logout hooks.
fn spawn_shell(shell: &Path, output: &Path) -> io::Result<(Child, UnixStream)> {
    // A background job could keep growing a temporary stderr file long
    // after we unlink it. Only our end of the socket is nonblocking so
    // a full buffer still makes the shell wait for us to drain it.
    let (reader, writer) = UnixStream::pair()?;
    reader.set_nonblocking(true)?;
    let mut command = Command::new(shell);
    command
        .args(["-l", "-i", "-c", PRINT_PATH])
        .env(OUTPUT_FILE, output)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(OwnedFd::from(writer));
    crate::detach_from_terminal(&mut command);
    Ok((command.spawn()?, reader))
}

/// Wait without starting a runtime. The leader's exit status confirms the
/// command succeeded. The caller still has to check the result file.
///
/// Keep reading after the prefix fills so a noisy startup script can
/// finish. One chunk per deadline check also bounds a continuous flood.
/// No reader thread can survive into the single-threaded PATH swap.
fn wait_for_shell(
    mut child: Child,
    deadline: Instant,
    reader: &mut UnixStream,
    stderr: &mut Vec<u8>,
) -> Result<ExitStatus, Failure> {
    let mut chunk = [0; 8192];
    let outcome = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Ok(status),
            Ok(None) => {}
            // `try_wait` retries interrupted waits. An ECHILD gives us no
            // unreaped PID with which to address the group safely.
            Err(error) => break Err(Failure::Start(error)),
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            terminate_startup(child);
            break Err(Failure::Timeout);
        }
        let interval = remaining.min(Duration::from_millis(20));
        match reader.read(&mut chunk) {
            // EOF stays readable. Only the shell's exit matters now.
            Ok(0) => std::thread::sleep(interval),
            Ok(n) => stderr.extend_from_slice(&chunk[..n.min(STDERR_CAP - stderr.len())]),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                // Sleeping a full interval each time we catch up with the
                // writer can spend the entire startup budget on stderr
                // with a small Mac socket buffer. Wake on the next byte,
                // but still check for shell exit if a descendant stays quiet.
                let mut fd = libc::pollfd {
                    fd: reader.as_raw_fd(),
                    events: libc::POLLIN,
                    revents: 0,
                };
                // SAFETY: fd is one live entry and reader owns its socket
                // throughout the call. Even on interruption we recheck the deadline.
                unsafe { libc::poll(&mut fd, 1, interval.as_millis() as i32) };
            }
            Err(_) => std::thread::sleep(interval),
        }
    };
    // A short-lived shell may have exited before our first read. Keep
    // any queued prefix, never wait for a descendant to close its copy.
    let remaining = STDERR_CAP - stderr.len();
    let _ = reader.take(remaining as u64).read_to_end(stderr);
    outcome
}

/// TERM traps in startup files must not extend the lookup deadline.
/// Signal before reaping so the leader still owns its PID. A stalled
/// filesystem can defer exit even after SIGKILL, so reaping must not keep
/// the app waiting past the deadline.
fn terminate_startup(mut child: Child) {
    if let Ok(group) = libc::pid_t::try_from(child.id()) {
        // SAFETY: setsid made this unreaped child's PID its group ID.
        unsafe { libc::kill(-group, libc::SIGKILL) };
    }
    let _ = child.kill();
    if matches!(child.try_wait(), Ok(None))
        && let Err(error) = std::thread::Builder::new()
            .name("farhelm-login-shell-reaper".into())
            .spawn(move || {
                let _ = child.wait();
            })
    {
        tracing::warn!(%error, "could not start the login shell reaper");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::PermissionsExt as _;
    use std::path::PathBuf;

    /// An unfamiliar shell can fail even with perfectly good startup files.
    /// Switching shells won't fix a temporary folder we can't write, though.
    #[test]
    fn unsupported_shell_advice_keeps_the_cause_and_any_temporary_folder_remedy() {
        for (failure, cause) in [
            (
                Failure::Start(io::Error::other("permission denied")),
                "permission denied",
            ),
            (Failure::Timeout, "within 30 seconds"),
            (Failure::NoPath, "usable PATH"),
        ] {
            let start = matches!(failure, Failure::Start(_));
            let message = LookupError {
                failure,
                shell: "/opt/bin/fish".into(),
                status: None,
                stderr: "wrong\nsyntax".into(),
            }
            .to_string();
            assert!(message.contains(cause), "{message}");
            assert!(message.contains("supports only bash and zsh"), "{message}");
            assert!(
                message.contains("Switch your login shell to bash or zsh, log out and back in"),
                "{message}"
            );
            assert!(!message.contains("startup files"), "{message}");
            assert_eq!(
                message.contains("login shell can run and your temporary folder is writable"),
                start,
                "{message}"
            );
            assert!(
                message.ends_with("Shell: /opt/bin/fish. Error output: wrong<U+000A>syntax"),
                "{message}"
            );
        }
    }

    /// Only the basename matters. A newline in the directory must neither
    /// change the advice nor split a refusal across multiple log lines.
    #[test]
    fn supported_shells_keep_their_startup_file_advice() {
        for (shell, shown) in [("bash", "bash"), ("/bad\ndir/zsh", "/bad<U+000A>dir/zsh")] {
            let message = LookupError {
                failure: Failure::NoPath,
                shell: shell.into(),
                status: None,
                stderr: String::new(),
            }
            .to_string();
            assert_eq!(
                message,
                format!(
                    "Your login shell didn't return a usable PATH. \
                     Check that your shell startup files set PATH and finish without errors, \
                     then reopen Farhelm. Shell: {shown}."
                )
            );
        }
    }

    /// An executable fixture supplies only the startup behavior. The lookup
    /// still spawns, detaches, waits for and reads from a real process.
    fn shell(dir: &Path, startup: &str) -> PathBuf {
        let shell = dir.join("shell");
        fs::write(&shell, format!("#!/bin/sh\n{startup}\n")).unwrap();
        fs::set_permissions(&shell, fs::Permissions::from_mode(0o700)).unwrap();
        shell
    }

    /// Stderr must drain well past the capture cap, or the shell will
    /// block before it can return its unexported PATH with Unix bytes intact.
    #[test]
    fn noisy_startup_preserves_the_shells_path_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let shell = shell(
            dir.path(),
            r#"
test "$1 $2 $3" = '-l -i -c' || exit 1
if read unused; then exit 1; fi
/bin/dd if=/dev/zero bs=65536 count=8
/bin/dd if=/dev/zero bs=32768 count=128 >&2 || exit 1
unset PATH
PATH=$(printf '/tools/\377:/usr/bin')
set -C
eval "$4"
"#,
        );
        assert_eq!(
            lookup(&shell, TIMEOUT).unwrap().path,
            OsString::from_vec(b"/tools/\xff:/usr/bin".to_vec())
        );
    }

    /// A job that inherited stderr must still be able to write after the
    /// PATH swap. Gate the first write on the handoff, then exceed the
    /// socket buffer so leaving an idle descriptor open cannot pass.
    #[test]
    fn background_job_can_write_stderr_after_lookup() {
        let dir = tempfile::tempdir().unwrap();
        let shell = shell(
            dir.path(),
            r#"
(
  ticks=80
  while test "$ticks" -gt 0; do
    test -e "$0" || exit 1
    if test -e "$0.go"; then
      /bin/dd if=/dev/zero bs=32768 count=128 >&2 2>/dev/null || exit 1
      echo done > "$0.done"
      exit
    fi
    ticks=$((ticks - 1))
    /bin/sleep 0.1
  done
) &
echo "$!" > "$0.child"
PATH=/tools
eval "$4"
"#,
        );
        let login = lookup(&shell, TIMEOUT).unwrap();
        login.apply(|path| assert_eq!(path, "/tools")).unwrap();
        let pid = fs::read_to_string(dir.path().join("shell.child"))
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        assert!(process_running(pid));
        fs::write(dir.path().join("shell.go"), "").unwrap();
        let receipt = dir.path().join("shell.done");
        assert!(
            until_probe(|| (fs::read_to_string(&receipt).ok()?.trim() == "done").then_some(()))
                .is_some(),
            "stderr write failed or stalled, writer running: {}",
            process_running(pid)
        );
    }

    /// A successful exit without a value and an exported empty value both
    /// warrant a different remedy from a shell that could not start.
    #[test]
    fn distinguishes_a_shell_that_cannot_start_from_one_without_a_path() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("missing");
        let error = lookup(&missing, TIMEOUT).unwrap_err();
        assert!(matches!(error.failure, Failure::Start(_)));
        assert!(error.to_string().contains("os error"));
        assert!(error.to_string().contains(&missing.display().to_string()));
        assert!(error.to_string().ends_with('.'));
        for behavior in [
            "exit 1",
            "exit 0",
            "PATH=; export PATH; exec /bin/sh -c \"$4\"",
        ] {
            assert!(matches!(
                lookup(&shell(dir.path(), behavior), TIMEOUT),
                Err(LookupError {
                    failure: Failure::NoPath,
                    ..
                })
            ));
        }
    }

    /// A background job inherits stderr. The refusal must be available
    /// while that job is alive, and even a noisy shell must fit one line
    /// without exposing stdout or the PATH result. Leave the raw prefix
    /// partly empty so waiting for more bytes would stall on the job.
    #[test]
    fn login_failure_reports_only_bounded_stderr_before_descendants_exit() {
        let dir = tempfile::tempdir().unwrap();
        let shell = shell(
            dir.path(),
            r#"
echo hidden-stdout
echo hidden-path >> "$FARHELM_LOGIN_PATH_FILE"
printf 'bad\nstartup\033' >&2
/bin/dd if=/dev/zero bs=256 count=1 >&2 2>/dev/null || exit 1
echo beyond-limit >&2
# Release the descriptor when the fixture goes away. Bound the wait
# independently so a regression that waits for EOF still fails.
(
  for tick in 1 2 3 4 5 6 7 8; do
    test -e "$0" || exit
    /bin/sleep 1
  done
) &
echo "$!" > "$0.child"
exit 42
"#,
        );
        let error = lookup(&shell, TIMEOUT).unwrap_err();
        let pid = fs::read_to_string(dir.path().join("shell.child"))
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        assert!(
            process_running(pid),
            "lookup waited for the background job: {error}"
        );
        fs::remove_file(&shell).unwrap();
        assert!(until_probe(|| (!process_running(pid)).then_some(())).is_some());
        assert!(error.stderr.len() < STDERR_CAP && error.stderr.contains("beyond-limit"));
        let shown = error.to_string();
        let excerpt = shown.split_once(" Error output: ").unwrap().1;
        assert!(excerpt.len() <= STDERR_CAP && excerpt.ends_with("<U+0000>…"));
        assert!(shown.contains("bad<U+000A>startup<U+001B>") && shown.contains("exit status: 42"));
        assert!(
            !shown.contains(['\n', '\x1b', '\0'])
                && !shown.contains("hidden-")
                && !shown.contains("beyond-limit")
        );
    }

    /// The same slow shell must finish under a generous deadline and time
    /// out under a short one. A fixed timeout would give the same result twice.
    #[test]
    fn slow_startup_can_finish_within_the_shell_deadline() {
        let dir = tempfile::tempdir().unwrap();
        let shell = shell(
            dir.path(),
            r#"/bin/sleep 1 || exit 1
PATH=/tools
eval "$4"
"#,
        );
        assert_eq!(
            lookup(&shell, Duration::from_secs(6)).unwrap().path,
            "/tools"
        );
        assert!(matches!(
            lookup(&shell, Duration::from_millis(200)),
            Err(LookupError {
                failure: Failure::Timeout,
                ..
            })
        ));
    }

    /// The leader exiting cannot stand in for group cleanup. The script
    /// confirms it started a child that would otherwise still be running.
    /// Even on timeout retain only the first kilobyte of stderr.
    #[test]
    fn timeout_ends_the_startup_process_group() {
        let dir = tempfile::tempdir().unwrap();
        let shell = shell(
            dir.path(),
            r#"
/bin/sleep 10 &
kill -0 "$!" || exit 1
/bin/dd if=/dev/zero bs=2048 count=1 >&2 2>/dev/null || exit 1
printf '%s\n' "$!" > "$0.child"
wait
"#,
        );
        let output = tempfile::NamedTempFile::new().unwrap();
        let (child, mut reader) = spawn_shell(&shell, output.path()).unwrap();
        let receipt = dir.path().join("shell.child");
        let sleeper = until_probe(|| {
            let pid = fs::read_to_string(&receipt)
                .ok()?
                .trim()
                .parse::<u32>()
                .ok()?;
            process_running(pid).then_some(pid)
        });
        // Clean up even if a loaded machine failed to reach the fixture's
        // readiness boundary. Start the short test deadline after the probe.
        let mut stderr = Vec::new();
        let outcome = wait_for_shell(
            child,
            Instant::now() + Duration::from_millis(50),
            &mut reader,
            &mut stderr,
        );
        let pid = sleeper.expect("the startup script must have a live sleeper before timing out");
        assert!(matches!(outcome, Err(Failure::Timeout)));
        assert_eq!(stderr, vec![0; STDERR_CAP]);
        assert!(
            until_probe(|| (!process_running(pid)).then_some(())).is_some(),
            "startup sleeper survived the group signal"
        );
    }

    /// Watch the fixture's receipt or exit state, with the same bound and
    /// cadence for both. No particular scheduler interleaving is required.
    fn until_probe<T>(mut observe: impl FnMut() -> Option<T>) -> Option<T> {
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            if let Some(value) = observe() {
                return Some(value);
            }
            if Instant::now() >= deadline {
                return None;
            }
            std::thread::sleep(Duration::from_millis(10)); // sleep-ok: pace the bounded readiness and process-exit probes
        }
    }

    /// A zombie has stopped executing even if its parent's reap is pending.
    /// `ps` reports a missing PID with exit 1 and no output.
    fn process_running(pid: u32) -> bool {
        let output = Command::new("/bin/ps")
            .args(["-o", "state=", "-p", &pid.to_string()])
            .output()
            .unwrap();
        if output.status.code() == Some(1) && output.stdout.is_empty() && output.stderr.is_empty() {
            return false;
        }
        let state = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && !state.trim().is_empty(),
            "could not inspect fixture process {pid}: {output:?}"
        );
        !state.trim().starts_with('Z')
    }
}
