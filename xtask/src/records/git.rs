//! Running the `git` CLI: one place that decides what every git child process sees.
//!
//! The tool shells out to git rather than linking a git library: every host has git, the operations are few, and the
//! CLI's behavior is what attended clones see too, except where the settings below differ from git's defaults.
//!
//! Every child gets the same controlled environment, because the tool runs unattended on hosts whose git setup it
//! does not own:
//!
//! - Inherited `GIT_*` variables are removed, so a caller's `GIT_DIR`, `GIT_INDEX_FILE` or `GIT_CONFIG_COUNT` (from a
//!   hook, or a test harness) cannot redirect the tool to another repository or splice in config.
//! - System and global config are ignored (`GIT_CONFIG_NOSYSTEM`, `GIT_CONFIG_GLOBAL=/dev/null`): a user's hooks
//!   path, signing setup, credential helpers (including the macOS keychain), excludes file or `url.insteadOf` must not
//!   change what a records push does. Only the clone's own config applies.
//! - Settings the tool depends on are passed as `GIT_CONFIG_KEY_<i>`/`GIT_CONFIG_VALUE_<i>` pairs: no hooks, no
//!   signing, no credential helper, no excludes file, a low-speed abort so a stalled transfer fails instead of holding
//!   the clone's lock forever, git's original wire protocol, because the records remote fails some version 2 fetches
//!   (`FIXED_CONFIG`), and `core.symlinks=false`, so a symbolic link someone committed to the records repo is
//!   checked out as a plain file holding the link's target rather than as a link (records are plain files, and a
//!   link would let a record's directory point outside the clone; `clone` module docs, "Plain directories").
//! - With a token, the pairs also carry `http.extraHeader = Authorization: Bearer <token>`, the whole token string
//!   including its `?expires=` suffix (Cloudflare's recommended form for git over HTTPS). Passing it in the child's
//!   environment keeps it off every command line (visible to other users in `ps`), out of the clone's config, and out
//!   of output; git redacts the header in its own traces.
//! - `GIT_TERMINAL_PROMPT=0`, an empty `GIT_ASKPASS`, no `SSH_ASKPASS`, `SSH_ASKPASS_REQUIRE=never` and a null stdin:
//!   nothing may ever wait for a password. `GIT_TERMINAL_PROMPT` only stops prompts on the terminal; git still asks a
//!   password program first (`GIT_ASKPASS`, then `core.askPass`, then `SSH_ASKPASS`), and on a desktop session that
//!   program opens a dialog nobody answers while the push holds the clone's lock. An empty `GIT_ASKPASS` makes git
//!   skip all three. ssh, for an ssh remote, has a password program of its own that it falls back to when
//!   `SSH_ASKPASS` is unset; `SSH_ASKPASS_REQUIRE=never` turns that off.
//! - `LC_ALL=C`, because the push rejection reasons are matched as text.
//!
//! Commands that talk to the remote also run with git's curl trace on ([`GitCall::traced`]), because git's own messages
//! leave out what the server said when it failed.
//!
//! # Minimum git version
//!
//! The isolation above depends on git features that an older git ignores rather than rejects: the
//! `GIT_CONFIG_COUNT`/`GIT_CONFIG_KEY_<i>` pairs arrived in git 2.31 and `GIT_CONFIG_GLOBAL` in 2.32. Below 2.31 the
//! token header and the hooks, signing and credential overrides silently stop applying, and at 2.31 the user's global
//! config still does, so `path`, `push` and `settings` refuse git older than 2.32 ([`SLOT_COMMANDS_MIN_GIT`]). `backup`
//! additionally reads `git fetch --porcelain` (git 2.41), which an older git rejects as a usage error that would
//! otherwise be reported as a failed fetch, so it refuses git older than 2.41 ([`BACKUP_MIN_GIT`]). Each command checks
//! once, before it reads a token or touches a clone ([`Git::require_version`]). The floors are split so that a host
//! with a git between the two (Debian 12 ships 2.39) can still run executors, which only need `path` and `push`.

use std::ffi::{OsStr, OsString};
use std::fmt;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Instant, SystemTime};

use super::Failure;
use super::error::redact;
use super::remote::{Attempt, HttpError, Step, TraceFilter};
use super::retry::Retries;

/// A git release, compared by `major.minor`: every floor the tool has is a feature release, never a patch release.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct GitVersion {
    pub major: u32,
    pub minor: u32,
}

impl fmt::Display for GitVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

/// The oldest git `path`, `push` and `settings` work with: 2.32, for `GIT_CONFIG_GLOBAL` (module docs, "Minimum git
/// version").
pub const SLOT_COMMANDS_MIN_GIT: GitVersion = GitVersion {
    major: 2,
    minor: 32,
};

/// The oldest git `backup` works with: 2.41, for `git fetch --porcelain` (module docs, "Minimum git version").
pub const BACKUP_MIN_GIT: GitVersion = GitVersion {
    major: 2,
    minor: 41,
};

/// Reads the release from `git --version` output: `git version 2.43.0`, `git version 2.39.5 (Apple Git-154)` and
/// `git version 2.45.1.windows.1` all have the form `git version <major>.<minor>[.<anything>]`. Anything else is
/// `None`, which callers treat as a refusal: the tool cannot vouch for a git whose version it cannot read.
fn parse_version(output: &str) -> Option<GitVersion> {
    let release = output.trim().strip_prefix("git version ")?;
    let release = release.split_whitespace().next()?;
    let mut parts = release.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    Some(GitVersion { major, minor })
}

/// Accepts `git --version` output at or above `minimum` and refuses anything else, naming what was found and what
/// `needed_for` (the commands, in the user's words) requires. Split from [`Git::require_version`] so the refusal is
/// testable without an old git on the host.
fn check_version_output(
    output: &str,
    minimum: GitVersion,
    needed_for: &str,
) -> Result<(), Failure> {
    match parse_version(output) {
        Some(found) if found >= minimum => Ok(()),
        Some(found) => Err(Failure::failed(format!(
            "{needed_for}: git {minimum} or newer is required, and this host's git is {found}; install a newer git"
        ))),
        None => Err(Failure::failed(format!(
            "{needed_for}: git {minimum} or newer is required, and `git --version` printed `{}`, which is not a \
             version this tool can read",
            output.trim()
        ))),
    }
}

/// Git settings every child process gets, as `(key, value)`. See the module docs for why each one is here.
const FIXED_CONFIG: &[(&str, &str)] = &[
    ("core.hooksPath", "/dev/null"),
    ("core.excludesFile", "/dev/null"),
    ("commit.gpgSign", "false"),
    ("credential.helper", ""),
    // Abort an HTTP transfer that stays below 1 KB/s for five minutes. The clock also runs while the server prepares its
    // answer, and Cloudflare Artifacts can stay silent for a minute or more before it sends the first byte: with a
    // limit of 60 seconds, new hosts failed on the first full fetch and on small later ones alike (seen 2026-12-22).
    // The limit only has to end a dead transfer eventually, so it is set well above that.
    ("http.lowSpeedLimit", "1000"),
    ("http.lowSpeedTime", "300"),
    // Talk git's original wire protocol instead of version 2, git's default. On 2026-12-27 Cloudflare Artifacts was seen
    // answering version 2 fetches with HTTP 500 from eight of nine clones that were behind the remote. Git opens by
    // listing 16 commits it already has, and the same request with 15 or fewer succeeded. The original protocol sends
    // the same list and worked from all nine, so the server's reason is unknown. The failure repeated on every attempt,
    // so retries could not get past it. Before removing this, check version 2 fetches from several clones that are
    // behind by different amounts: one of the nine was, and still worked.
    ("protocol.version", "0"),
    ("core.symlinks", "false"),
];

/// The environment variables a git child gets on top of the inherited ones (minus inherited `GIT_*` and `SSH_ASKPASS`).
///
/// This is the only place the token goes, and it goes into a value, never a key or an argument.
pub fn child_env(token: Option<&str>) -> Vec<(String, String)> {
    let mut config: Vec<(String, String)> = FIXED_CONFIG
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    if let Some(token) = token {
        config.push((
            "http.extraHeader".to_string(),
            format!("Authorization: Bearer {token}"),
        ));
    }
    let mut env = vec![
        ("GIT_CONFIG_NOSYSTEM".to_string(), "1".to_string()),
        ("GIT_CONFIG_GLOBAL".to_string(), "/dev/null".to_string()),
        ("GIT_TERMINAL_PROMPT".to_string(), "0".to_string()),
        // Set and empty, which git reads as "ask no password program", ahead of core.askPass and SSH_ASKPASS.
        ("GIT_ASKPASS".to_string(), String::new()),
        ("SSH_ASKPASS_REQUIRE".to_string(), "never".to_string()),
        // Record names and directories are plain path components, but a pathspec should never be a pattern.
        ("GIT_LITERAL_PATHSPECS".to_string(), "1".to_string()),
        ("LC_ALL".to_string(), "C".to_string()),
        ("GIT_CONFIG_COUNT".to_string(), config.len().to_string()),
    ];
    for (i, (key, value)) in config.into_iter().enumerate() {
        env.push((format!("GIT_CONFIG_KEY_{i}"), key));
        env.push((format!("GIT_CONFIG_VALUE_{i}"), value));
    }
    env
}

/// A git runner bound to one credential (or none).
pub struct Git {
    token: Option<String>,
    /// Hidden from what failed attempts quote, with the token.
    remote: String,
}

impl Git {
    pub fn new(token: Option<String>) -> Self {
        Self {
            token,
            remote: String::new(),
        }
    }

    /// Names the remote, so that failed attempts never quote it. Needed on every runner that talks to one: a server's
    /// text is cut to length before the caller's own redaction sees it (`error::redact`).
    pub fn for_remote(self, remote: &str) -> Self {
        Self {
            remote: remote.to_string(),
            ..self
        }
    }

    /// When the token runs out, in Unix seconds, from the `?expires=` suffix Artifacts puts on it.
    pub fn token_expires(&self) -> Option<u64> {
        let (_, expires) = self.token.as_deref()?.split_once("?expires=")?;
        expires.parse().ok()
    }

    /// Starts building `git -C <dir> ...` with the controlled environment.
    pub fn at(&self, dir: &Path) -> GitCall {
        let mut call = self.call();
        call.command.arg("-C").arg(dir);
        call
    }

    /// Whether `ancestor` is an ancestor of (or the same commit as) `descendant` in the repo at `dir`, by `git
    /// merge-base --is-ancestor`. Its exit status 1 is a plain "no"; anything else, a missing object included, is an
    /// error, so a caller never mistakes "could not tell" for an answer.
    pub fn is_ancestor(
        &self,
        dir: &Path,
        ancestor: &str,
        descendant: &str,
    ) -> Result<bool, Failure> {
        let output = self
            .at(dir)
            .args(["merge-base", "--is-ancestor", ancestor, descendant])
            .output()?;
        match output.status.code() {
            Some(0) => Ok(true),
            Some(1) => Ok(false),
            _ => Err(Failure::failed(format!(
                "git merge-base failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ))),
        }
    }

    /// Refuses (exit 1) when the host's git is older than `minimum`; `needed_for` names the commands that need it, for
    /// the message. Runs `git --version` once, in the same controlled environment as every other child, and with no
    /// token, since a command calls it before it reads one.
    pub fn require_version(minimum: GitVersion, needed_for: &str) -> Result<(), Failure> {
        let output = Self::new(None).call().args(["--version"]).run()?;
        check_version_output(&output.text(), minimum, needed_for)
    }

    /// `git` with the controlled environment and no arguments yet.
    fn call(&self) -> GitCall {
        let mut command = Command::new("git");
        for (key, _) in std::env::vars_os() {
            if key.to_string_lossy().starts_with("GIT_") {
                command.env_remove(key);
            }
        }
        // Not a `GIT_*` variable, so the loop above keeps it; git reads it after `GIT_ASKPASS` (module docs).
        command.env_remove("SSH_ASKPASS");
        for (key, value) in child_env(self.token.as_deref()) {
            command.env(key, value);
        }
        GitCall {
            command,
            args: Vec::new(),
            stdin: None,
            traced: false,
            remote: self.remote.clone(),
            token: self.token.clone(),
        }
    }
}

/// One git invocation being built. `args` mirrors the arguments for error messages; they never hold a secret.
pub struct GitCall {
    command: Command,
    args: Vec<OsString>,
    stdin: Option<Vec<u8>>,
    traced: bool,
    remote: String,
    token: Option<String>,
}

/// What a finished git process produced.
pub struct GitOutput {
    pub status: ExitStatus,
    pub stdout: Vec<u8>,
    /// Without the trace of a `traced` run.
    pub stderr: Vec<u8>,
    /// The server's answer, when a `traced` run ended on an HTTP error.
    pub http: Option<HttpError>,
}

impl GitOutput {
    /// Stdout as text with the trailing newline removed (for single-value commands like `rev-parse`).
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.stdout).trim_end().to_string()
    }
}

impl GitCall {
    pub fn args<I, S>(mut self, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        for arg in args {
            self.args.push(arg.as_ref().to_os_string());
            self.command.arg(arg);
        }
        self
    }

    pub fn env(mut self, key: &str, value: impl AsRef<OsStr>) -> Self {
        self.command.env(key, value);
        self
    }

    pub fn stdin(mut self, input: Vec<u8>) -> Self {
        self.stdin = Some(input);
        self
    }

    /// Records the server's answer, so that a failure can quote it (`remote` module). For every command that talks to
    /// the remote.
    ///
    /// `with_text` includes the response's text. Git then prints everything it receives, which is wasteful for a first
    /// clone's hundreds of megabytes, so leave it out there.
    pub fn traced(mut self, with_text: bool) -> Self {
        self.traced = true;
        self.command.env("GIT_TRACE_CURL", "1");
        if !with_text {
            self.command.env("GIT_TRACE_CURL_NO_DATA", "1");
        }
        self
    }

    /// Runs a command that talks to the remote, once. When it failed, the attempt comes back beside the output, for the
    /// caller to retry or report. An error means that git could not be run at all.
    pub fn attempt(&mut self, step: Step) -> Result<(GitOutput, Option<Attempt>), Failure> {
        let (started, clock) = (SystemTime::now(), Instant::now());
        let mut output = self.spawn_and_wait()?;
        let took = clock.elapsed();
        let hide = |text: &str| redact(text, &self.remote, self.token.as_deref());
        let failed = (!output.status.success()).then(|| Attempt {
            step,
            started,
            took,
            http: output.http.clone().map(|http| http.redacted(hide)),
            stderr: hide(&String::from_utf8_lossy(&output.stderr)),
        });
        // A push's report on stdout quotes the server too, and callers put it in messages.
        if failed.is_some() {
            output.stdout = hide(&String::from_utf8_lossy(&output.stdout)).into_bytes();
        }
        Ok((output, failed))
    }

    /// Runs git and returns its output whatever the exit status; for commands whose status is an answer
    /// (`merge-base --is-ancestor`, a rejected `push`).
    pub fn output(mut self) -> Result<GitOutput, Failure> {
        self.spawn_and_wait()
    }

    /// Like `output`, for a command that reads from the remote: a failure that looks temporary (`retry` module) is run
    /// again after a wait, until `retries` runs out. The last run's output is returned either way.
    ///
    /// Only for commands that are safe to repeat blindly, which a fetch is. A push is not: the server may have taken it
    /// before the connection broke, so `SlotClone::push` looks at the remote before it sends again.
    ///
    /// `retries` keeps the failed attempts, for the error message.
    pub fn output_with_retries(
        mut self,
        step: Step,
        retries: &mut Retries,
    ) -> Result<GitOutput, Failure> {
        debug_assert!(self.stdin.is_none(), "stdin is consumed by the first run");
        loop {
            let (output, failed) = self.attempt(step)?;
            if !failed.is_some_and(|attempt| retries.wait_after(attempt)) {
                return Ok(output);
            }
        }
    }

    /// One run of the command, with its stdin (if any) written from another thread.
    fn spawn_and_wait(&mut self) -> Result<GitOutput, Failure> {
        let has_stdin = self.stdin.is_some();
        self.command
            .stdin(if has_stdin {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = self
            .command
            .spawn()
            .map_err(|e| Failure::failed(format!("cannot run git: {e}")))?;
        // Write stdin on its own thread so a child that fills its stdout pipe before reading all of stdin cannot
        // deadlock against us.
        let writer = match (self.stdin.take(), child.stdin.take()) {
            (Some(input), Some(mut pipe)) => {
                Some(std::thread::spawn(move || pipe.write_all(&input)))
            }
            _ => None,
        };
        // Stderr is filtered line by line as it arrives rather than collected, since a trace repeats every byte git
        // receives. It has its own thread so that neither pipe can fill up while the other is being read.
        let mut lines = BufReader::new(child.stderr.take().expect("stderr is piped"));
        let traced = self.traced;
        let errors = std::thread::spawn(move || {
            if !traced {
                let mut all = Vec::new();
                return lines.read_to_end(&mut all).map(|_| (all, None));
            }
            let mut filter = TraceFilter::default();
            let mut line = Vec::new();
            while lines.read_until(b'\n', &mut line)? > 0 {
                filter.line(&line);
                line.clear();
            }
            Ok(filter.finish())
        });
        let waiting = |e: std::io::Error| Failure::failed(format!("waiting for git: {e}"));
        let mut stdout = Vec::new();
        let read = child
            .stdout
            .take()
            .expect("stdout is piped")
            .read_to_end(&mut stdout);
        let status = child.wait().map_err(waiting)?;
        read.map_err(waiting)?;
        let (stderr, http) = errors
            .join()
            .expect("the stderr reader does not panic")
            .map_err(waiting)?;
        if let Some(writer) = writer {
            // A write error means git exited early; its status and stderr below say why.
            let _ = writer.join();
        }
        Ok(GitOutput {
            status,
            stdout,
            stderr,
            http,
        })
    }

    /// Runs git and fails (exit 1) unless it succeeded, quoting git's stderr.
    pub fn run(self) -> Result<GitOutput, Failure> {
        let described = self.describe();
        let output = self.output()?;
        if output.status.success() {
            Ok(output)
        } else {
            Err(Failure::failed(format!(
                "{described} failed ({}): {}",
                output.status,
                String::from_utf8_lossy(&output.stderr).trim()
            )))
        }
    }

    /// `git <args>` for error messages, without `-C <dir>` (the caller's context names the clone).
    pub fn describe(&self) -> String {
        let args: Vec<_> = self.args.iter().map(|a| a.to_string_lossy()).collect();
        format!("git {}", args.join(" "))
    }

    /// The command as it will be spawned, for tests that check what reaches the child.
    #[cfg(test)]
    pub fn command(&self) -> &Command {
        &self.command
    }
}

#[cfg(test)]
mod tests {
    use std::net::TcpListener;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::super::remote;
    use super::*;

    /// A server on 127.0.0.1 that answers every request with `status` and counts them. Returns its URL and the count.
    /// The thread is never joined; it stays blocked in accept until the test binary exits.
    fn failing_server(status: u16) -> (String, Arc<AtomicUsize>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/r.git", listener.local_addr().unwrap());
        let count = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&count);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { return };
                // Read the whole request head first: closing with unread input would reset the connection.
                let mut lines = BufReader::new(&stream).lines();
                while lines.next().is_some_and(|l| l.is_ok_and(|l| !l.is_empty())) {}
                counted.fetch_add(1, Ordering::SeqCst);
                let _ = write!(
                    stream,
                    "HTTP/1.1 {status} X\r\ncf-ray: ray-1\r\nContent-Type: text/plain\r\nContent-Length: 13\r\n\
                     Connection: close\r\n\r\nout of memory"
                );
            }
        });
        (url, count)
    }

    /// Runs `git ls-remote` against a server that always answers `status`; returns the error and the request count.
    fn read_from_failing_server(status: u16) -> (String, usize) {
        let (url, count) = failing_server(status);
        let mut retries = Retries::without_waiting();
        let output = Git::new(None)
            .at(&std::env::temp_dir())
            // The host's proxy settings must not route a request for 127.0.0.1 elsewhere.
            .env("no_proxy", "127.0.0.1")
            .args(["ls-remote", &url])
            .traced(true)
            .output_with_retries(Step::List, &mut retries)
            .unwrap();
        assert!(!output.status.success(), "the server never succeeds");
        let failure = remote::failure("listing", retries.attempts(), None);
        (failure.message, count.load(Ordering::SeqCst))
    }

    /// A remote that stays broken still fails the command, after a bounded number of attempts, and the message says how
    /// many and what the server answered: a real outage has to surface, and must not be hammered. This drives the real
    /// git, so it also checks that the texts `retry` matches and the trace `remote` reads are what this host's git
    /// prints.
    #[test]
    fn a_lasting_server_error_fails_after_bounded_retries() {
        let (message, requests) = read_from_failing_server(500);
        assert_eq!(requests, 7, "{message}");
        assert!(message.contains("(after 7 attempts"), "{message}");
        assert!(
            message.contains("HTTP 500 X, saying \"out of memory\" (Cloudflare request ray-1)"),
            "{message}"
        );
        assert!(!message.contains("http.c:"), "trace left in: {message}");
    }

    /// A refused token is not retried: waiting cannot fix it, and the caller should hear about it at once.
    #[test]
    fn a_refusal_is_not_retried() {
        let (message, requests) = read_from_failing_server(403);
        assert_eq!(requests, 1, "{message}");
        assert!(!message.contains("(after"), "{message}");
        assert!(message.contains("refused the repo token"), "{message}");
    }

    const TOKEN: &str = "art_v1_secretsecret?expires=1760000000";

    /// The token reaches git only as the value of an `http.extraHeader` config pair in the child's environment, whole
    /// (with its `?expires=` suffix) and as a Bearer header. It must never be an argument: command lines are visible
    /// to every user on the host, and they end up in error messages and logs.
    #[test]
    fn token_travels_only_in_the_environment() {
        let call = Git::new(Some(TOKEN.to_string()))
            .at(Path::new("/clone"))
            .args(["fetch", "origin"]);
        let command = call.command();
        for arg in command.get_args() {
            assert!(
                !arg.to_string_lossy().contains("secret"),
                "token in argv: {arg:?}"
            );
        }
        assert!(!call.describe().contains("secret"));
        let env: Vec<(String, String)> = command
            .get_envs()
            .filter_map(|(k, v)| {
                Some((
                    k.to_string_lossy().into_owned(),
                    v?.to_string_lossy().into_owned(),
                ))
            })
            .collect();
        let count: usize = env
            .iter()
            .find(|(k, _)| k == "GIT_CONFIG_COUNT")
            .unwrap()
            .1
            .parse()
            .unwrap();
        let pairs: Vec<(String, String)> = (0..count)
            .map(|i| {
                let get = |name: String| env.iter().find(|(k, _)| *k == name).unwrap().1.clone();
                (
                    get(format!("GIT_CONFIG_KEY_{i}")),
                    get(format!("GIT_CONFIG_VALUE_{i}")),
                )
            })
            .collect();
        let headers: Vec<_> = pairs
            .iter()
            .filter(|(k, _)| k == "http.extraHeader")
            .collect();
        assert_eq!(headers.len(), 1);
        assert_eq!(headers[0].1, format!("Authorization: Bearer {TOKEN}"));
        for (key, value) in &env {
            if value.contains("secret") {
                assert!(key.starts_with("GIT_CONFIG_VALUE_"), "token in {key}");
            }
        }
    }

    /// Without a token (a local bare remote) no Authorization header is configured at all.
    #[test]
    fn no_token_means_no_header() {
        assert!(
            child_env(None)
                .iter()
                .all(|(_, v)| !v.contains("Authorization"))
        );
    }

    /// The isolation settings are always present: they are what make the tool's git behave the same on every host.
    #[test]
    fn isolation_settings_are_always_present() {
        let env = child_env(None);
        for key in [
            "GIT_CONFIG_NOSYSTEM",
            "GIT_CONFIG_GLOBAL",
            "GIT_TERMINAL_PROMPT",
            "LC_ALL",
        ] {
            assert!(env.iter().any(|(k, _)| k == key), "{key}");
        }
        // File names under notes/ may contain `[`, `*` or `?`; as pathspecs they must stay names, not globs.
        assert!(
            env.iter()
                .any(|(k, v)| k == "GIT_LITERAL_PATHSPECS" && v == "1")
        );
        assert!(env.iter().any(|(_, v)| v == "core.hooksPath"));
        // Each key and its value travel in two variables with the same index. Protocol 0 is what keeps fetches from the
        // records remote working (`FIXED_CONFIG`).
        for (setting, expected) in [("core.symlinks", "false"), ("protocol.version", "0")] {
            let value = env
                .iter()
                .find(|(_, v)| v == setting)
                .map(|(k, _)| k.replace("GIT_CONFIG_KEY_", "GIT_CONFIG_VALUE_"))
                .expect(setting);
            assert!(env.iter().any(|(k, v)| *k == value && v == expected));
        }
        // Set and empty, not absent: absent would let git fall through to core.askPass and SSH_ASKPASS.
        assert!(env.iter().any(|(k, v)| k == "GIT_ASKPASS" && v.is_empty()));
        assert!(
            env.iter()
                .any(|(k, v)| k == "SSH_ASKPASS_REQUIRE" && v == "never")
        );
    }

    /// Every git child loses `SSH_ASKPASS` whatever the caller's environment holds, so git cannot fall back to it and
    /// open a password dialog on a desktop session while the tool holds the clone's lock. Checked on the built command
    /// rather than by setting the variable, since a test must not change its own process's environment.
    #[test]
    fn ssh_askpass_is_removed_from_every_child() {
        let call = Git::new(None).call();
        let removed = call
            .command
            .get_envs()
            .any(|(key, value)| key == "SSH_ASKPASS" && value.is_none());
        assert!(removed);
    }

    /// `git --version` is read as `major.minor` from every shape git prints (plain, Apple's suffix, Git for Windows'
    /// extra components, a bare `major.minor`), and output that is not a git version reads as none, so the check can
    /// refuse it rather than guess.
    #[test]
    fn versions_are_read_from_every_known_shape() {
        let v = |major, minor| Some(GitVersion { major, minor });
        assert_eq!(parse_version("git version 2.43.0\n"), v(2, 43));
        assert_eq!(
            parse_version("git version 2.39.5 (Apple Git-154)"),
            v(2, 39)
        );
        assert_eq!(parse_version("git version 2.45.1.windows.1"), v(2, 45));
        assert_eq!(parse_version("git version 2.32"), v(2, 32));
        assert_eq!(parse_version("git version 3.0.0"), v(3, 0));
        for junk in [
            "",
            "git version",
            "git version two.forty",
            "git version 2",
            "hub version 2.43.0",
        ] {
            assert_eq!(parse_version(junk), None, "{junk:?}");
        }
    }

    /// The floors compare by release, not text: the floor itself and anything newer (a later minor, a new major)
    /// pass, and an older git is refused with exit status 1 and a message naming the git found, the floor and the
    /// commands that need it, so an operator can act without reading the code. Unreadable output is refused too.
    #[test]
    fn an_older_git_is_refused_with_a_clear_message() {
        let needed_for = "`records path` and `records push`";
        for ok in [
            "git version 2.32.0",
            "git version 2.43.0",
            "git version 3.0.0",
        ] {
            assert!(
                check_version_output(ok, SLOT_COMMANDS_MIN_GIT, needed_for).is_ok(),
                "{ok}"
            );
        }
        let refused = check_version_output("git version 2.31.8", SLOT_COMMANDS_MIN_GIT, needed_for)
            .unwrap_err();
        assert_eq!(refused.code, 1);
        assert_eq!(
            refused.message,
            "`records path` and `records push`: git 2.32 or newer is required, and this host's git is 2.31; install a \
             newer git"
        );
        // Debian 12's git passes the slot commands' floor and fails backup's.
        let debian = "git version 2.39.5";
        assert!(check_version_output(debian, SLOT_COMMANDS_MIN_GIT, needed_for).is_ok());
        let backup = check_version_output(debian, BACKUP_MIN_GIT, "`records backup`").unwrap_err();
        assert!(
            backup.message.contains("git 2.41 or newer"),
            "{}",
            backup.message
        );
        assert!(
            backup.message.contains("this host's git is 2.39"),
            "{}",
            backup.message
        );
        let unreadable =
            check_version_output("not git", SLOT_COMMANDS_MIN_GIT, needed_for).unwrap_err();
        assert_eq!(unreadable.code, 1);
        assert!(
            unreadable.message.contains("`not git`"),
            "{}",
            unreadable.message
        );
    }

    /// The host's own git passes the slot commands' floor: the integration tests and every executor host run it, so a
    /// check that refused a current git, or could not run `git --version` in the controlled environment, would show up
    /// here first.
    #[test]
    fn the_hosts_git_passes_the_slot_floor() {
        Git::require_version(SLOT_COMMANDS_MIN_GIT, "the test").unwrap();
    }
}
