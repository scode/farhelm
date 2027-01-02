//! Starting a create's agent in a terminal host, where every launch starts.
//!
//! Everything up to the command is shared with Restart
//! ([`Supervisor::prepare_launch`]: the spec, the hook policy, the login
//! shell and the shim's command line, with the `systemd-run --user --scope`
//! wrapper inside it); this module only starts that command as a host's
//! child, and answers the questions the create's launch identity asks of a
//! host:
//!
//! - **What the child gets** ([`host_child_env`]): the supervisor's own
//!   environment with the variables of Farhelm's terminal set over it
//!   (`TERM_PROGRAM=farhelm` among them), a UTF-8 language on a Mac when
//!   nothing chose one, and nothing that names a tmux
//!   server or pane. The host itself starts with an
//!   empty environment and only the socket on its command line
//!   (`crate::hosts::spawn`), so the session's markers and credential,
//!   which reach the child through this environment and the launch spec,
//!   are never on the host: Stop's marker sweep never finds it, and a
//!   process that lives for weeks keeps no credential readable by others.
//! - **Which launch a host belongs to**. Its tag names the session, launch
//!   generation and optional agent ID. Until confirmation records the socket
//!   in `terminal_address`, the launch record below names the socket.
//! - **The launch record** ([`LaunchHostRecord`]): before the host's first
//!   stage is given the spec it starts the host from, the launch's
//!   artifacts record which socket the host will bind and which process the
//!   first stage is, pinned to its start identity. A supervisor that dies
//!   after that leaves a first stage that can still start the host on its
//!   own; the record is how a retry of the same create finds and fences it
//!   ([`Supervisor::host_launch_evidence`]). A supervisor that dies before
//!   it leaves a first stage that sees its stdin end without a spec and
//!   starts nothing.
//! - **What a failed start may have left** ([`HostLeft`]), from the first
//!   stage's exit status and the adoption, and how such a host is ended,
//!   its child read first for the rollback's process sweep
//!   ([`Supervisor::end_host_tagged_for`]).
//!
//! The host's child stays in the supervisor's own control group: a host gets
//! no systemd scope of its own. Its lifetime is the unit's (`KillMode=process` keeps it
//! across supervisor restarts), and the agent inside keeps its
//! per-launch scope from the wrapper in its command.

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::time::Duration;

use terminal_host::protocol::{Info, Size};
use tracing::warn;

use super::{
    FarhelmArgsMode, LaunchEvidence, LaunchesClosed, PreparedLaunch, ShellSource, Supervisor,
};
use crate::agent_kind::IntegrationSnapshot;
use crate::hosts::terminal::{Child, pin_child};
use crate::hosts::{
    AdoptError, Adoption, ChildSpec, ClientDeadlines, ClientError, ConnectError,
    DEFAULT_JOURNAL_CAP, GoneHost, HostConnection, HostName, HostOutcome, HostProcess, HostRole,
    HostTag, HostTerminal, HostTerminalOptions, Liveness, ProcessRoot, SpawnError, StopLimits,
    Termination, terminate_verified,
};
use crate::launch::LaunchArtifacts;

// ---- The child's environment -------------------------------------------------------

/// `TERM` for a host's child: the terminal type the supervisor's emulator
/// implements (`farhelm_terminal_emulator`).
pub(crate) const HOST_TERM: &str = "xterm-256color";

/// `COLORTERM` for a host's child: the emulator draws 24-bit color, which
/// programs only use when this says so (`TERM` cannot).
const HOST_COLORTERM: &str = "truecolor";

/// `TERM_PROGRAM` for a host's child: the terminal is Farhelm's own, and
/// says so. Programs that adapt to the terminal they run in read this
/// variable, so it names the terminal the child really runs in rather than
/// one it does not (whatever terminal the supervisor was started from, say).
pub(crate) const HOST_TERM_PROGRAM: &str = "farhelm";

/// `TERM_PROGRAM_VERSION` for a host's child: this build's version, the
/// same one the emulator reports when a program asks for the terminal's
/// version (XTVERSION, `farhelm_terminal_emulator::VERSION_REPORT`), so that
/// the two ways a program can learn the terminal's version agree.
pub(crate) const HOST_TERM_PROGRAM_VERSION: &str = farhelm_proto::BUILD_VERSION;

/// What `PATH` is when neither the supervisor nor the launch environment
/// has one, so that the login shell and the launch shim can still find the
/// system's programs.
pub const DEFAULT_SESSION_PATH: &str = "/usr/bin:/bin";

/// The desktop's inherited PATH, passed privately to its managed supervisor
/// after the app switches to the login PATH for its own tools.
pub const SESSION_START_PATH_ENV: &str = "FARHELM_SESSION_START_PATH";

/// `LANG` for a host's child on a Mac when nothing chose a language
/// ([`add_mac_language`]).
///
/// One fixed value for every Mac, not the region from System Settings: what
/// a program without a language lacks is UTF-8, and reading the region would
/// take a lookup of its own. A startup file that sets a language only when
/// none is set finds this one and leaves it.
const MAC_DEFAULT_LANG: &str = "en_US.UTF-8";

/// Variables a host's child never inherits from the supervisor, because
/// they describe something the child is not part of.
///
/// - `TMUX` and `TMUX_PANE` name a tmux server and a pane, and a host's
///   child is in neither. A supervisor started from inside the user's own
///   tmux has them; a child that inherited them would send a plain `tmux`
///   command to that server and believe it runs in one of its panes.
/// - `LISTEN_PID`, `LISTEN_FDS`, `LISTEN_FDNAMES`: systemd's socket
///   activation hand-off, which names descriptors given to the supervisor
///   process, not to the child.
/// - [`SESSION_START_PATH_ENV`] is consumed by the supervisor before a
///   session starts. A later app launch inside that session gets its own base.
///
/// The terminal's own variables (`TERM`, `COLORTERM`, `TERM_PROGRAM`,
/// `TERM_PROGRAM_VERSION`) are handled separately. Every host replaces
/// or clears whatever the supervisor's terminal left.
const NOT_INHERITED: [&str; 6] = [
    "TMUX",
    "TMUX_PANE",
    "LISTEN_PID",
    "LISTEN_FDS",
    "LISTEN_FDNAMES",
    SESSION_START_PATH_ENV,
];

/// The complete environment of a terminal or tab host's child.
///
/// The child gets the supervisor's environment, with the app's inherited
/// PATH restored when the managed supervisor received one. A session's
/// login shell must not start from the result of another login shell.
/// `launch_env` then applies, followed by the variables that describe the terminal
/// over both: [`HOST_TERM`], [`HOST_COLORTERM`], [`HOST_TERM_PROGRAM`] and
/// [`HOST_TERM_PROGRAM_VERSION`]. These are always set, never inherited, so
/// that a supervisor started from some other terminal (an iTerm, the user's
/// own tmux) passes none of that terminal's claims to the child. Then
/// `SHELL` (`shell`, the user's login shell) and `PWD` (`cwd`), and `PATH`
/// when nothing gave one ([`DEFAULT_SESSION_PATH`]). The [`NOT_INHERITED`]
/// variables are removed, also when `launch_env` sets them. On a Mac, a
/// child for which neither layer chose a language gets a UTF-8 one
/// ([`add_mac_language`]).
///
/// Nothing here claims tmux: a host's child runs in no tmux, and a login
/// shell's startup file that starts tmux when `TMUX` is unset runs as it
/// would in any terminal outside tmux.
///
/// Sorted by name, so the same inputs give the same spec.
pub(crate) fn host_child_env(
    base: impl IntoIterator<Item = (OsString, OsString)>,
    session_start_path: Option<&OsStr>,
    launch_env: &[(String, String)],
    shell: &str,
    cwd: &str,
) -> Vec<(OsString, OsString)> {
    child_env_on(
        cfg!(target_os = "macos"),
        true,
        base,
        session_start_path,
        launch_env,
        shell,
        cwd,
    )
}

/// Agent hosts use pipes. Identify Farhelm to integrations without
/// advertising a terminal to the login shell or the command it starts.
pub(crate) fn agent_host_child_env(
    base: impl IntoIterator<Item = (OsString, OsString)>,
    session_start_path: Option<&OsStr>,
    launch_env: &[(String, String)],
    shell: &str,
    cwd: &str,
) -> Vec<(OsString, OsString)> {
    child_env_on(
        cfg!(target_os = "macos"),
        false,
        base,
        session_start_path,
        launch_env,
        shell,
        cwd,
    )
}

/// [`host_child_env`] with the platform as an argument (`mac`), so that the
/// tests cover what a Mac adds wherever they run.
fn child_env_on(
    mac: bool,
    terminal: bool,
    base: impl IntoIterator<Item = (OsString, OsString)>,
    session_start_path: Option<&OsStr>,
    launch_env: &[(String, String)],
    shell: &str,
    cwd: &str,
) -> Vec<(OsString, OsString)> {
    let mut env: BTreeMap<OsString, OsString> = base.into_iter().collect();
    if let Some(path) = session_start_path {
        env.insert("PATH".into(), path.into());
    }
    for (name, value) in launch_env {
        env.insert(name.into(), value.into());
    }
    for name in NOT_INHERITED {
        env.remove(std::ffi::OsStr::new(name));
    }
    if mac {
        add_mac_language(&mut env);
    }
    if terminal {
        env.insert("TERM".into(), HOST_TERM.into());
        env.insert("COLORTERM".into(), HOST_COLORTERM.into());
    } else {
        env.remove(OsStr::new("TERM"));
        env.remove(OsStr::new("COLORTERM"));
    }
    env.insert("TERM_PROGRAM".into(), HOST_TERM_PROGRAM.into());
    env.insert(
        "TERM_PROGRAM_VERSION".into(),
        HOST_TERM_PROGRAM_VERSION.into(),
    );
    env.entry("PATH".into())
        .or_insert_with(|| DEFAULT_SESSION_PATH.into());
    env.insert("SHELL".into(), shell.into());
    env.insert("PWD".into(), cwd.into());
    env.into_iter().collect()
}

/// Set `LANG` to [`MAC_DEFAULT_LANG`] when `env` chooses no language, that is
/// when `LC_ALL`, `LC_CTYPE` and `LANG` are each missing or empty (programs
/// treat an empty one as not set).
///
/// macOS gives no language to a launchd job, as which a remote Mac's
/// supervisor runs, or to an app opened from the Dock, whose supervisor
/// inherits its environment, and programs without one garble text that is
/// not ASCII. The value is a default for the user's
/// startup files to change: it is in place before the login shell reads them,
/// and it is `LANG` because `LC_ALL` and `LC_CTYPE` would win over a `LANG`
/// set there.
fn add_mac_language(env: &mut BTreeMap<OsString, OsString>) {
    let chosen = ["LC_ALL", "LC_CTYPE", "LANG"].iter().any(|name| {
        env.get(OsStr::new(name))
            .is_some_and(|value| !value.is_empty())
    });
    if !chosen {
        env.insert("LANG".into(), MAC_DEFAULT_LANG.into());
    }
}

// ---- The launch record -------------------------------------------------------------

/// How long a retry's evidence waits for an interrupted start's recorded
/// first stage to finish before ending it with the verified signal.
///
/// A healthy first stage only forks the host and waits for it to bind and
/// start its child, well under a second. Ending one that is merely slow is
/// harmless: a second stage already forked goes on to bind the socket and
/// start the child, but then finds its readiness report unread and ends
/// both again (`crates/terminal-host/SPEC.md`, "Start and readiness"),
/// which the evidence waits for ([`STRAY_WAIT`]) before relaunching.
const STARTER_WAIT: Duration = Duration::from_secs(5);

/// How long a retry's evidence waits, once the recorded first stage is
/// gone and nothing answers at the recorded socket, for every process
/// whose command line still names that socket to go: a second stage forked
/// before its first stage ended, which may still bind the socket and start
/// the child before it notices and ends itself. One that does not go in
/// time leaves the answer unresolved.
const STRAY_WAIT: Duration = Duration::from_secs(5);

/// How often that wait looks at the first stage again.
const STARTER_POLL: Duration = Duration::from_millis(50);

/// How long a launch's runtime gets to confirm its host ended through the
/// protocol ([`HostTerminal::shutdown`]: its reply and shutdown deadlines,
/// and the wait for the host's process) before the host is ended by its
/// socket instead. The runtime takes a shutdown up only between its other
/// work, which a snapshot encode at full scrollback can hold for seconds.
const RUNTIME_SHUTDOWN_BOUND: Duration = Duration::from_secs(15);

/// The launch record's first line, which names its format.
const RECORD_HEADER: &str = "farhelm launch host 1";

/// Which socket a launch's host binds, and which first-stage process may
/// still start it: written to the launch's artifacts
/// ([`LaunchArtifacts::host`]) before that process is given the spec.
///
/// The record is what a later supervisor fences a start that outlived its
/// supervisor by (module docs, "The launch record"). It stays while the
/// launch is unconfirmed and its host may run; the rollback paths remove it
/// only once the host is confirmed ended, and a retry's takeover only once
/// the evidence found the first stage gone and nothing at the socket. The
/// cleanup after an agent's launch error leaves it: the error settles the
/// agent, not the host, which may still run with nothing else naming it.
/// Startup clears records from earlier boots (R-CKFZJ).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LaunchHostRecord {
    /// The socket's name in the state directory's socket directory.
    pub(crate) socket: HostName,
    /// The first stage, pinned to its start identity.
    pub(crate) starter: HostProcess,
}

impl LaunchHostRecord {
    /// The record's bytes: three lines, the header, `socket <name>` and
    /// `starter <pid> <start>`.
    pub(crate) fn encode(&self) -> String {
        format!(
            "{RECORD_HEADER}\nsocket {}\nstarter {} {}\n",
            self.socket, self.starter.pid, self.starter.start
        )
    }

    /// Read a record [`Self::encode`] wrote, refusing anything else.
    pub(crate) fn decode(text: &str) -> Result<Self, String> {
        let mut lines = text.lines();
        if lines.next() != Some(RECORD_HEADER) {
            return Err("it is not a launch host record this build reads".into());
        }
        let socket = lines
            .next()
            .and_then(|line| line.strip_prefix("socket "))
            .and_then(HostName::parse)
            .ok_or("it names no socket")?;
        let (pid, start) = lines
            .next()
            .and_then(|line| line.strip_prefix("starter "))
            .and_then(|rest| rest.split_once(' '))
            .and_then(|(pid, start)| Some((pid.parse().ok()?, start.parse().ok()?)))
            .ok_or("it names no starter")?;
        if lines.next().is_some() {
            return Err("it has more than three lines".into());
        }
        Ok(Self {
            socket,
            starter: HostProcess { pid, start },
        })
    }
}

/// The launch record at `path`: `Ok(None)` when there is none, an error
/// when one is there and cannot be read, which says nothing about whether
/// the launch started a host.
pub(crate) async fn read_launch_record(path: &Path) -> anyhow::Result<Option<LaunchHostRecord>> {
    match tokio::fs::read_to_string(path).await {
        Ok(text) => LaunchHostRecord::decode(&text)
            .map(Some)
            .map_err(|why| anyhow::anyhow!("the launch host record {}: {why}", path.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(anyhow::Error::new(error)
            .context(format!("reading the launch host record {}", path.display()))),
    }
}

/// What [`Supervisor::settle_launch_record`] found at a launch record's
/// socket, once the recorded first stage can start nothing more.
pub(crate) enum AtRecordedSocket {
    /// Nothing serves the socket and no process names it: no host runs
    /// there, and none can start.
    Gone,
    /// A host answered with its `Info`, over the connection that now owns
    /// it (boxed, being much the largest variant). Whose host it is, its
    /// tag says.
    Answered {
        connection: Box<HostConnection>,
        info: Info,
    },
    /// Something may serve the socket but did not take the connection
    /// usefully: busy, another protocol, no answer, or a process that still
    /// names the socket without accepting. Its peer, when one is known, is
    /// what the verified signal may end.
    NoAnswer(ConnectError),
    /// A host took the connection and did not report its `Info`.
    NoInfo {
        error: ClientError,
        peer: Option<HostProcess>,
    },
}

// ---- Starting a host ---------------------------------------------------------------

/// A launch's agent started in a host, a create's or a Restart's: what
/// [`Supervisor::spawn_agent_in_host`] produced.
pub(super) struct SpawnedInHost {
    /// The runtime adopted for the new host, reporting to the supervisor's
    /// liveness notifier.
    pub(super) host: HostTerminal,
    /// The files this launch owns: its spec and the rest of its launch
    /// artifacts, which the caller removes if the launch is given up.
    pub(super) artifacts: LaunchArtifacts,
    /// Whether this launch's command or vendor configuration carries the conversation hook.
    ///
    /// Returned rather than left on the supervisor because the cell that
    /// records it, `RunCells::hooked`, belongs to the entry PUBLISHED for
    /// this launch, and on the create path that entry does not exist until
    /// the launch is confirmed. Both callers carry this value forward to
    /// that publication; nothing else reads it.
    pub(super) hooked: bool,
    /// Carry the decision even for a deliberate opt-out, which produces no notification.
    pub(super) tracking_skip: Option<farhelm_proto::TrackingSkip>,
    /// Companion result for agents whose hooks are discovered from configuration files.
    pub(super) persistent_hook_setup: farhelm_proto::PersistentHookSetup,
    /// [`Supervisor::host_scan`] held shared since just before the host's
    /// first stage started: the caller keeps it until the host's entry is
    /// on the session map, or releases it before giving the host up.
    pub(super) spawning: tokio::sync::OwnedRwLockReadGuard<()>,
}

/// Why [`Supervisor::spawn_agent_in_host`] did not start the agent.
pub(super) enum HostSpawnFailure {
    /// Spec preparation failed before any host start (`prepare_launch`).
    /// Publication itself handles a failure after linking the file.
    Spec(anyhow::Error),
    /// The spec landed and the host did not start, or started and could not
    /// be adopted. `left` says whether a host may remain; the shim may never
    /// run to consume the spec, so the artifacts are the caller's to remove
    /// once it knows.
    Host {
        artifacts: LaunchArtifacts,
        error: anyhow::Error,
        left: HostLeft,
    },
    /// The start was interrupted on purpose ([`super::HostStartInterrupt`]),
    /// as a supervisor crash would interrupt it: the caller returns at once
    /// with no cleanup, leaving the row, the record and the first stage.
    #[cfg(any(test, feature = "test-seams"))]
    Interrupted(anyhow::Error),
}

/// What a failed host start may have left running, from what the start
/// itself could tell.
pub(super) enum HostLeft {
    /// No host: the first stage refused (and a refusing first stage leaves
    /// nothing, `crates/terminal-host/SPEC.md`, "Start and readiness"), the
    /// spawn confirmed an unfinished start gone, nothing was attempted, the
    /// first stage was never given its spec, or the host ended before it
    /// could be adopted. The child may have run for a moment; the caller's
    /// process sweep is for that.
    Nothing,
    /// A host may still run at `socket`: an unfinished start the spawn could
    /// not confirm ended, or a host that reported ready but cannot be used.
    /// Whatever answers there is this launch's own, since its socket name
    /// was drawn fresh for it.
    MayRemain { socket: PathBuf },
}

/// What ending the host a failed start may have left came to
/// ([`Supervisor::end_host_tagged_for`]). The two are independent: a child
/// can outlive a host confirmed ended, and can be known although its host's
/// end is not confirmed.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct EndedStart<E = String> {
    /// `Err` with why the host may still run.
    /// A direct launch keeps a typed refusal until the caller can rule
    /// out suggesting Delete for a process it cannot identify.
    pub(super) ended: Result<(), E>,
    /// The host's child as pinned just before the end, not rechecked since,
    /// for the caller's process sweep to start from. `Ok(None)` when it had
    /// ended, or when no host of this session answered for one; `Err` with
    /// why when it could not be read, though it may run.
    pub(super) child: Result<Option<ProcessRoot>, String>,
}

/// End a host that answers nothing useful, for the reason `why`: the
/// verified signal to `peer`, the process the connection to `socket` named.
/// Unconfirmed when the platform named none.
async fn signal_connected(
    peer: Option<HostProcess>,
    socket: &Path,
    why: String,
    limits: StopLimits,
) -> HostOutcome {
    match peer {
        Some(peer) => crate::hosts::stop::signal(&peer, socket, &why, limits.client).await,
        None => HostOutcome::Unconfirmed(format!("{why}, and its process is unknown")),
    }
}

impl Supervisor {
    /// The program this supervisor starts hosts from: its own executable
    /// ([`crate::hosts::own_host_program`]), as a shipped supervisor does,
    /// unless, in builds with test seams, the seam names another program or
    /// the supervisor runs inside another program.
    ///
    /// The second case is an in-process supervisor in a test binary: its own
    /// executable is the test binary, which has no `internal terminal-host`,
    /// while the launch shim program the test gave it (`farhelm_exe`) is the
    /// built `farhelm` in the Rust e2e suite. It is told apart by that shim
    /// program not being the running executable; a real `farhelm supervisor
    /// run`, even one built with test seams for the e2e suite's process
    /// tests, runs its shim from itself and so starts hosts the shipped way,
    /// from `/proc/self/exe` on Linux. In this crate's own unit tests the
    /// fallback is a path that does not exist, even when a test passes the
    /// libtest runner as its launch shim: a unit test that wants real hosts
    /// names its own test binary through the seam (`tests::host_seams`),
    /// which answers a host's command line before libtest sees it
    /// (`hosts::test_program`).
    #[cfg(any(test, feature = "test-seams"))]
    pub(super) fn host_program(&self) -> PathBuf {
        if let Some(program) = &self.seams.host_program {
            return program.clone();
        }
        if cfg!(test) {
            return PathBuf::from("/nonexistent/farhelm-unit-tests-have-no-host-program");
        }
        let in_another_program = std::env::current_exe().is_ok_and(|own| own != self.farhelm_exe);
        if in_another_program {
            return self.farhelm_exe.clone();
        }
        crate::hosts::own_host_program(&self.farhelm_exe)
    }

    #[cfg(not(any(test, feature = "test-seams")))]
    pub(super) fn host_program(&self) -> PathBuf {
        crate::hosts::own_host_program(&self.farhelm_exe)
    }

    /// `SHELL` for a host's child: the user's login shell. That is the
    /// launch's own shell in production. A supervisor whose launch shell is
    /// a test seam (a stand-in that records what it was given, say) still
    /// gives the user's login shell, so that the stand-in changes only how
    /// the launch starts, not which shell the child's programs see as the
    /// user's.
    pub(super) async fn host_shell_variable(&self, launch_shell: &str) -> String {
        match &self.seams.launch_shell {
            Some(_) => crate::launch::resolve_shell().await,
            None => launch_shell.to_string(),
        }
    }

    /// Use the same login shell and initial environment as a session,
    /// before adding any session credentials.
    pub(super) async fn probe_shell(&self, cwd: &str) -> std::process::Command {
        let shell = self.launch_shell().await;
        let shell_variable = self.host_shell_variable(&shell).await;
        let env = host_child_env(
            std::env::vars_os(),
            self.seams.session_start_path.as_deref(),
            &self.seams.launch_env,
            &shell_variable,
            cwd,
        );
        let mut command = std::process::Command::new(shell);
        command.current_dir(cwd).env_clear().envs(env);

        command
    }

    /// Refuse Restart before the stop if the next structured Grok launch
    /// would find an unsupported or unknown version. Use the replacement
    /// launch for Restart with, since it can add or remove a wrapper. Only
    /// run the login shell and version check here. Session and recipe
    /// credentials are injected only on the normal launch path.
    pub(super) async fn check_restart_version(
        &self,
        launch: &farhelm_proto::SessionLaunch,
        argv: &[String],
        cwd: &str,
    ) -> Result<(), super::RequestError> {
        use crate::launch::{
            GROK_RESTART_LIMITS, GrokCheckFailure, check_grok_restart_version, requires_grok_build,
        };
        if !requires_grok_build(launch.agent_selection()) {
            return Ok(());
        }
        let command = self.probe_shell(cwd).await;
        let checked = match argv.first() {
            Some(program) => {
                let bin_dir = self.session_bin_dir();
                check_grok_restart_version(command, cwd, bin_dir, program, GROK_RESTART_LIMITS)
                    .await
            }
            None => Err(GrokCheckFailure::Unverified),
        };
        checked.map_err(|failure| {
            super::RequestError::new(farhelm_proto::ErrorKind::Conflict, failure.to_string())
        })
    }

    /// [`Self::check_restart_version`] for `launch` in `cwd`, without a
    /// session to restart: whether Farhelm would refuse the installed
    /// program, with the refusal's own message as the error.
    ///
    /// The check answers "fine" for a launch it does not apply to, which
    /// would let a test pass without checking anything, so that is an error
    /// here. The launch shim's own check at start is a separate one.
    /// Compiled only for tests and the `test-seams` feature.
    #[cfg(any(test, feature = "test-seams"))]
    pub async fn check_restart_version_for_test(
        &self,
        launch: &farhelm_proto::SessionLaunch,
        cwd: &str,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            crate::launch::requires_grok_build(launch.agent_selection()),
            "Farhelm checks no version before restarting this launch"
        );
        let argv = launch.start_argv().map_err(anyhow::Error::msg)?;
        self.check_restart_version(launch, &argv, cwd)
            .await
            .map_err(|refusal| anyhow::anyhow!("{}", refusal.message))
    }

    /// Start one launch's agent in a new terminal host, tagged with its
    /// session, launch generation and optional agent ID, and adopt the host.
    ///
    /// The host's child runs the launch's composed command
    /// ([`Self::prepare_launch`]), in `cwd`, at `cols` x `rows` (clamped
    /// into the host protocol's accepted range, 1 to `MAX_DIMENSION` each
    /// way, so a client's out-of-range size starts a terminal rather than
    /// having the host refuse its spec), with the environment of [`host_child_env`]
    /// and the default journal cap. `initial_snapshot` seeds its terminal:
    /// a create has none, and a Restart gives the previous terminal's history
    /// (`host_restart`). The host is started from this supervisor's own program
    /// ([`Self::host_program`]) at a socket name drawn here; before its
    /// first stage is given the spec, the launch record (module docs) is
    /// written, and a start whose first stage cannot be pinned or whose
    /// record cannot be written is ended there, with nothing started. The
    /// host is then adopted as freshly spawned, reporting to the
    /// supervisor's liveness notifier, before this returns.
    ///
    /// Takes [`Self::host_scan`] shared just before the first stage starts
    /// and hands the guard over with the host ([`SpawnedInHost::spawning`]);
    /// a failure releases it before returning, so the caller may end what
    /// was left ([`Self::end_launch_host`] takes the lock exclusively).
    #[allow(clippy::too_many_arguments)]
    #[allow(
        clippy::result_large_err,
        reason = "one launch per call, never a hot path; the failure hands the caller the \
                  launch's artifact owner by value, for cleanup once it knows what is left"
    )]
    pub(super) async fn spawn_agent_in_host(
        &self,
        id: &str,
        session_token: &str,
        generation: i64,
        agent_instance: Option<&str>,
        argv: Vec<String>,
        shell_source: Option<ShellSource<'_>>,
        snapshot: &IntegrationSnapshot,
        args_mode: FarhelmArgsMode,
        cwd: &str,
        cols: u16,
        rows: u16,
        scope: Option<&str>,
        preparation: Option<crate::launch::CheckoutPreparation>,
        initial_prompt: Option<(farhelm_proto::LaunchHarness, &str)>,
        initial_snapshot: Option<Vec<u8>>,
        setup_persistent_hooks: bool,
        extra_instructions: Option<&str>,
    ) -> Result<SpawnedInHost, HostSpawnFailure> {
        // A corrupt file refuses before the launch spec is published.
        // Only the terminal child receives these values.
        let mut credentials = crate::recipe_credentials::RecipeCredentials::read(
            &crate::recipe_credentials::host_file(&self.state_dir),
        )
        .await
        .map_err(HostSpawnFailure::Spec)?;
        let PreparedLaunch {
            cwd,
            artifacts,
            shell,
            cmd,
            hooked,
            hook_skip,
            tracking_skip,
            persistent_hook_setup,
        } = self
            .prepare_launch(
                id,
                session_token,
                generation,
                argv,
                shell_source,
                snapshot,
                args_mode,
                cwd,
                scope,
                preparation,
                initial_prompt,
                setup_persistent_hooks,
                snapshot.stage_endpoint(&mut credentials),
                extra_instructions,
            )
            .await
            .map_err(HostSpawnFailure::Spec)?;
        // Counted from before the host starts until it is tracked below (or
        // this launch fails): a stop in between still waits for it, and
        // once the stop's wait has ended nothing starts.
        let _starting = match self.starting_launch() {
            Ok(starting) => starting,
            Err(LaunchesClosed) => {
                return Err(HostSpawnFailure::Host {
                    artifacts,
                    error: anyhow::anyhow!(
                        "Farhelm's supervisor is stopping, so no terminal host was started"
                    ),
                    left: HostLeft::Nothing,
                });
            }
        };
        let shell_variable = self.host_shell_variable(&shell).await;
        let mut env = host_child_env(
            std::env::vars_os(),
            self.seams.session_start_path.as_deref(),
            &self.seams.launch_env,
            &shell_variable,
            &cwd,
        );
        // The login shell and managed clone inherit this before the launch
        // shim applies persisted launch settings. The terminal host itself
        // receives it only in its child's stdin spec, never its own environment.
        if let Err(error) =
            crate::github_token::inject(&mut env, &crate::github_token::host_file(&self.state_dir))
        {
            return Err(HostSpawnFailure::Host {
                artifacts,
                error,
                left: HostLeft::Nothing,
            });
        }
        credentials.inject(&mut env);
        let child = ChildSpec {
            argv: cmd.into_iter().map(OsString::from).collect(),
            cwd: PathBuf::from(&cwd),
            env,
            size: Size {
                cols: cols.clamp(1, terminal_host::protocol::MAX_DIMENSION),
                rows: rows.clamp(1, terminal_host::protocol::MAX_DIMENSION),
            },
            journal_cap: DEFAULT_JOURNAL_CAP,
            initial_snapshot,
        };
        let tag = HostTag {
            session_id: id.to_string(),
            created_ns: crate::hosts::tag::creation_stamp(),
            role: HostRole::Agent {
                generation,
                agent_instance: agent_instance.map(str::to_owned),
            },
        };
        // Every failure from here to the end of the start says nothing
        // started: the first stage is killed (by dropping it) before it is
        // given its spec.
        let not_started = |artifacts, error: anyhow::Error| HostSpawnFailure::Host {
            artifacts,
            error: error.context("starting the session's terminal host"),
            left: HostLeft::Nothing,
        };
        let name = match crate::hosts::free_host_name(&self.state_dir) {
            Ok(name) => name,
            Err(error) => return Err(not_started(artifacts, error.into())),
        };
        let spawning = self.host_scan.clone().read_owned().await;
        let starting = match crate::hosts::start_host(
            &self.host_program(),
            &self.state_dir,
            name,
            child,
            &tag,
        ) {
            Ok(starting) => starting,
            Err(error) => return Err(not_started(artifacts, error.into())),
        };
        let Some(starter) = starting.starter() else {
            return Err(not_started(
                artifacts,
                anyhow::anyhow!("its first stage's process could not be read"),
            ));
        };
        let record = LaunchHostRecord {
            socket: starting.name().clone(),
            starter,
        };
        let artifacts = match crate::launch::publish_host_record(
            artifacts.host(),
            self.boot_tag(),
            record.encode().as_bytes(),
        )
        .await
        {
            Ok(path) => artifacts.with_host(path),
            Err(error) => {
                return Err(not_started(
                    artifacts,
                    anyhow::Error::new(error).context("recording the launch's terminal host"),
                ));
            }
        };
        #[cfg(any(test, feature = "test-seams"))]
        {
            if let Some(interrupt) = self.seams.faults.host_start_interrupt()
                && let Err(error) = interrupt()
            {
                if let Err(delivery) = starting.deliver_and_abandon_for_test().await {
                    warn!(session = %id, error = %delivery,
                        "the interrupted start's spec was not delivered");
                }
                return Err(HostSpawnFailure::Interrupted(
                    error.context(super::SimulatedCrash),
                ));
            }
        }
        let spawned = match starting.finish().await {
            Ok(spawned) => spawned,
            Err(error) => {
                let left = match &error {
                    SpawnError::MayRemain { socket, .. } => HostLeft::MayRemain {
                        socket: socket.clone(),
                    },
                    SpawnError::StateDir(_)
                    | SpawnError::HostsDir(_)
                    | SpawnError::Tag(_)
                    | SpawnError::Name(_)
                    | SpawnError::Start { .. }
                    | SpawnError::Refused { .. }
                    | SpawnError::Abandoned { .. } => HostLeft::Nothing,
                };
                return Err(HostSpawnFailure::Host {
                    artifacts,
                    error: anyhow::Error::new(error)
                        .context("starting the session's terminal host"),
                    left,
                });
            }
        };
        let mut options = HostTerminalOptions {
            notifier: Some(self.host_liveness.clone()),
            ..Default::default()
        };
        if let Some(adjust) = self.seams.faults.host_terminal_options() {
            adjust(&mut options);
        }
        let adopted = HostTerminal::adopt(&spawned.socket, Adoption::Fresh, options).await;
        let host = match adopted {
            Ok(host) => host,
            Err(error) => {
                let left = match &error {
                    AdoptError::Gone(_) => HostLeft::Nothing,
                    AdoptError::Unavailable { .. } => HostLeft::MayRemain {
                        socket: spawned.socket.clone(),
                    },
                };
                return Err(HostSpawnFailure::Host {
                    artifacts,
                    error: anyhow::Error::new(error)
                        .context("connecting to the session's new terminal host"),
                    left,
                });
            }
        };
        // The hook Farhelm could not add, told to the user once the launch
        // is known to be running. The store fences the record on this
        // generation, which the row already carries.
        if let Some(skip) = hook_skip {
            self.notify_hook_skip(id, generation, skip).await;
        }
        self.track_pending_hold(id, generation, artifacts.spec(), host.clone());
        Ok(SpawnedInHost {
            host,
            artifacts,
            hooked,
            tracking_skip,
            persistent_hook_setup,
            spawning,
        })
    }

    /// End a host this supervisor started for `session_id`, or a host its
    /// runtime holds for a session being deleted, confirm it ended, and
    /// remove the socket file it left.
    ///
    /// Through its runtime's `Shutdown` first, when `host` is that runtime,
    /// within [`RUNTIME_SHUTDOWN_BOUND`]. When that does not confirm the
    /// end (the bound ran out, the runtime had already ended as running,
    /// exited or unavailable, its socket went away while its adopted process
    /// could still run, or an earlier caller stopped it), the runtime
    /// is stopped ([`HostTerminal::abort`], so that it does not take the host
    /// back) and the process it adopted ([`HostTerminal::adopted_process`],
    /// fixed at adoption) is ended with the verified signal, without
    /// connecting to the socket again: whatever serves the socket now may
    /// have replaced the adopted host (renamed over its path), and is never
    /// shut down or signalled for it. A replacement's socket file is left in
    /// place ([`Self::remove_ended_socket`] removes only a socket nothing
    /// serves).
    ///
    /// With no adopted process (no runtime, as for a start that may have
    /// left a host the spawn could not hand over, or a platform that named
    /// no peer), the socket is connected to, and only a host whose tag names
    /// `session_id` is shut down, over that same connection; a host that
    /// takes the connection but cannot be read is ended by the verified
    /// signal to the process the connection named, which checks that its
    /// command line names this socket. A host with another tag, or one whose
    /// tag cannot be read, is never shut down, and nothing at all with no
    /// process known is signalled: both are errors. Every wait here is
    /// bounded.
    ///
    /// Ending the host closes its pty, which hangs up the child; the
    /// caller's process sweep is what reaches descendants that outlive the
    /// hangup. `Err` carries why the host may still run.
    ///
    /// The caller must not hold [`Self::host_scan`]: removing the socket a
    /// signal left takes it exclusively.
    pub(crate) async fn end_launch_host(
        &self,
        host: Option<&HostTerminal>,
        socket: &Path,
        session_id: &str,
    ) -> Result<(), String> {
        if let Some(host) = host {
            let ended = self.end_runtime_host(host, socket).await;
            if ended.is_ok() || host.adopted_process().is_some() {
                return ended;
            }
        }
        self.end_host_tagged_for(socket, session_id).await.ended
    }

    /// Stop at the limit of the runtime's authority. A failed launch
    /// can fall back to a host tagged for the session. Closing one tab
    /// cannot, since that would include its siblings (R-W9XEF).
    pub(crate) async fn end_runtime_host(
        &self,
        host: &HostTerminal,
        socket: &Path,
    ) -> Result<(), String> {
        match tokio::time::timeout(RUNTIME_SHUTDOWN_BOUND, host.shutdown()).await {
            Ok(Ok(report)) if report.ended => {
                self.remove_ended_socket(socket).await;
                return Ok(());
            }
            Ok(Err(Liveness::Gone)) if host.adopted_process().is_none() => {
                self.remove_ended_socket(socket).await;
                return Ok(());
            }
            Ok(Ok(report)) => warn!(
                socket = %socket.display(), goodbye = report.goodbye,
                "a terminal host was not confirmed ended after Shutdown; ending the \
                 process its runtime adopted"
            ),
            Ok(Err(liveness)) => warn!(
                socket = %socket.display(), ?liveness,
                "a terminal host can no longer be ended through its runtime; ending the \
                 process its runtime adopted"
            ),
            Err(_) => warn!(
                socket = %socket.display(), bound = ?RUNTIME_SHUTDOWN_BOUND,
                "a terminal host runtime did not finish its Shutdown in time; ending the \
                 process it adopted"
            ),
        }
        host.abort();
        if let Some(adopted) = host.adopted_process() {
            return self.end_adopted_process(adopted, socket).await;
        }
        Err("it didn't confirm shutdown and its process is unknown".into())
    }

    /// End `adopted`, the process a runtime adopted as the host on `socket`,
    /// with the verified signal and nothing else (see
    /// [`Self::end_launch_host`]): ended once that process is seen gone,
    /// whether by the signal or before it. Its socket file is removed only if
    /// nothing serves it now.
    pub(super) async fn end_adopted_process(
        &self,
        adopted: HostProcess,
        socket: &Path,
    ) -> Result<(), String> {
        match terminate_verified(&adopted, socket).await {
            Ok(Termination::AlreadyGone | Termination::Terminated | Termination::Killed) => {
                self.remove_ended_socket(socket).await;
                Ok(())
            }
            Ok(Termination::StillRunning) => Err(format!(
                "the terminal host's process {} survived SIGTERM and SIGKILL",
                adopted.pid
            )),
            Err(error) => Err(format!(
                "the terminal host's process {} could not be ended: {error}",
                adopted.pid
            )),
        }
    }

    /// End the host at `socket` with no adopted process to go by (see
    /// [`Self::end_launch_host`]): `Shutdown` only to a host whose tag
    /// names `session_id`, over the connection that read the tag; the
    /// verified signal to the connection's process for one that cannot be
    /// read; gone when nothing serves the socket.
    ///
    /// The host's child is pinned over the same connection before the
    /// `Shutdown`, for a caller whose process sweep comes after the end (the
    /// rollback of a create or a Restart whose start failed). Ending the
    /// host only hangs its child up, and a launch with no scope whose agent
    /// ignores that, and hides its marker, is reachable only from this root
    /// (R-KQHJK, R-SB991).
    ///
    /// Unlike on a failed direct Restart, a child that runs but
    /// cannot be read does not keep the host running. A failed start leaves no
    /// terminal host behind it (R-FPGPW, R-RZQAY), so the host is ended
    /// anyway and [`EndedStart::child`] says that the cleanup cannot be
    /// confirmed (R-TMNM3).
    pub(super) async fn end_host_tagged_for(&self, socket: &Path, session_id: &str) -> EndedStart {
        let limits = StopLimits::default();
        let mut child = Ok(None);
        let outcome = match HostConnection::connect_with(socket, limits.client).await {
            Err(ConnectError::Gone(gone)) => {
                HostOutcome::Stopped(crate::hosts::Stopped::Gone(gone))
            }
            Err(error @ (ConnectError::Busy { peer } | ConnectError::Unavailable { peer, .. })) => {
                signal_connected(peer, socket, error.to_string(), limits).await
            }
            Ok(mut connection) => match connection.info().await {
                Ok(info) => match HostTag::decode(&info.tag) {
                    Ok(tag) if tag.session_id == session_id => {
                        match pin_child(&mut connection).await {
                            Ok((found, info)) => {
                                child = match found {
                                    Child::Running(root) => Ok(Some(root)),
                                    Child::Reaped => Ok(None),
                                    Child::Unpinned => Err(format!(
                                        "the terminal host at {} said its child {} runs, but the \
                                         child could not be read",
                                        socket.display(),
                                        info.child_pid
                                    )),
                                };
                                crate::hosts::stop::shut_down(connection, socket, limits).await
                            }
                            // The reply that named its tag also said whether
                            // its child runs. If it does, the child is unread
                            // rather than absent, and it can outlive the
                            // signal that ends the host.
                            Err(error) => {
                                if info.child_exit.is_none() {
                                    child = Err(format!(
                                        "the terminal host at {} said its child {} runs, then \
                                         stopped answering ({error})",
                                        socket.display(),
                                        info.child_pid
                                    ));
                                }
                                signal_connected(
                                    connection.peer(),
                                    socket,
                                    format!("it stopped answering ({error})"),
                                    limits,
                                )
                                .await
                            }
                        }
                    }
                    Ok(tag) => HostOutcome::Unconfirmed(format!(
                        "it is served by a host for another terminal ({tag:?}), which was left \
                         alone"
                    )),
                    Err(unreadable) => HostOutcome::Unconfirmed(format!(
                        "it is served by a host whose tag cannot be read ({unreadable}), which \
                         was left alone"
                    )),
                },
                Err(error) => {
                    signal_connected(
                        connection.peer(),
                        socket,
                        format!("it did not report itself ({error})"),
                        limits,
                    )
                    .await
                }
            },
        };
        let ended = match outcome {
            HostOutcome::Stopped(_) => {
                self.remove_ended_socket(socket).await;
                Ok(())
            }
            HostOutcome::Unconfirmed(why) => Err(why),
        };
        if matches!(child, Ok(Some(_)))
            && let Some(fault) = self.seams.faults.failed_start_child_fault()
            && let Err(why) = fault()
        {
            child = Err(why);
        }
        EndedStart { ended, child }
    }

    /// Remove the socket file of a host just confirmed ended, if one is left
    /// (a host ended by a signal leaves it), so that a later look at the
    /// socket finds nothing there at once rather than after the refusal
    /// window. Through the registry's re-verifying removal, which judges
    /// the socket gone again before it unlinks anything, under
    /// [`Self::host_scan`] held exclusively, as that removal requires (no
    /// spawn in the directory meanwhile). Best effort: a file it cannot
    /// remove is only logged, since the host is gone either way.
    pub(crate) async fn remove_ended_socket(&self, socket: &Path) {
        let _no_spawns = self.host_scan.write().await;
        remove_ended_socket_file(socket).await;
    }

    /// Whether session `session_id`'s first launch (generation 0) started a
    /// terminal host, for a retried create whose row does not show it
    /// launched: the last source of `reserved_launch_evidence` for a host
    /// row.
    ///
    /// The bias is the evidence's: relaunching needs positive evidence of
    /// absence, so anything that cannot be settled is unresolved. In order:
    ///
    /// - **The session's own published host.** A create whose confirmation
    ///   failed and whose host could not be confirmed ended keeps its row
    ///   and publishes that host, with the row still showing no launch. A
    ///   host on the session's entry is the launch (`Present`), whether or
    ///   not its runtime still answers; nothing here connects to it.
    /// - **The launch record** ([`LaunchHostRecord`]). None means no host
    ///   start ever got as far as being given a spec (the record is written
    ///   first), so `Absent`; one that cannot be read is unresolved.
    /// - **Its first stage.** While the recorded process still runs (a start
    ///   that outlived the supervisor that made it), it may yet start the
    ///   host: it is waited for up to [`STARTER_WAIT`], then ended with the
    ///   verified signal, which checks that it is still that process and
    ///   still names the recorded socket. A first stage that cannot be
    ///   confirmed gone leaves the answer unresolved.
    /// - **The recorded socket.** A host there whose tag names this
    ///   session's first launch is `Present`; anything else that answers
    ///   (unreadable, another tag) is unresolved. Nothing there is not yet
    ///   absence: a second stage the first stage forked before it ended can
    ///   still bind the socket and start the child (the host binds and starts
    ///   its child before it reports ready, and only then finds its first
    ///   stage gone and ends both). Every such process names the socket on
    ///   its command line, as a fork of the first stage, so the socket is
    ///   looked at again until no live process names it (the client's own
    ///   rule: a socket is never gone while one does), for up to
    ///   [`STRAY_WAIT`]: then `Absent`, and unresolved when one stays or the
    ///   process table cannot be searched.
    ///
    /// Connecting takes over the host at the socket. No runtime of this
    /// supervisor holds it (a published one returned above, and the same
    /// session's create is excluded by its intent key); the connection ends
    /// when this returns, which leaves the host as it was.
    pub(super) async fn host_launch_evidence(&self, session_id: &str) -> LaunchEvidence {
        let published = self.sessions.lock().await.get(session_id).cloned();
        if published.is_some_and(|entry| entry.terminal.is_some()) {
            return LaunchEvidence::Present;
        }
        let artifacts = LaunchArtifacts::for_launch(&self.state_dir, session_id, 0);
        let artifacts = match artifacts.resolve_host(self.boot_tag()).await {
            Ok(found) => found,
            Err(error) => return LaunchEvidence::Unresolved(error.into()),
        };
        // A direct agent's record names an agent host, which only its own
        // evidence can settle (`direct_agents`).
        if super::is_agent_launch_record(artifacts.host()).await {
            return self.direct_launch_evidence(session_id).await;
        }
        let record = match read_launch_record(artifacts.host()).await {
            Ok(Some(record)) => record,
            Ok(None) => return LaunchEvidence::Absent,
            Err(error) => return LaunchEvidence::Unresolved(error),
        };
        let socket = match self.recorded_socket(&record) {
            Ok(socket) => socket,
            Err(error) => return LaunchEvidence::Unresolved(error),
        };
        let info = match self.settle_launch_record(&record, &socket).await {
            Err(why) => {
                return LaunchEvidence::Unresolved(anyhow::anyhow!(
                    "the interrupted launch's terminal host start (process {}) could not be \
                     confirmed ended: {why}",
                    record.starter.pid
                ));
            }
            Ok(AtRecordedSocket::Gone) => return LaunchEvidence::Absent,
            Ok(AtRecordedSocket::NoAnswer(error)) => {
                return LaunchEvidence::Unresolved(anyhow::Error::new(error).context(format!(
                    "the interrupted launch's terminal host at {} cannot be read, or a \
                         process that may yet start it still names its socket",
                    socket.display()
                )));
            }
            Ok(AtRecordedSocket::NoInfo { error, .. }) => {
                return LaunchEvidence::Unresolved(anyhow::Error::new(error).context(format!(
                    "the interrupted launch's terminal host at {} did not report itself",
                    socket.display()
                )));
            }
            Ok(AtRecordedSocket::Answered { info, .. }) => info,
        };
        match HostTag::decode(&info.tag) {
            Ok(tag)
                if tag.session_id == session_id
                    && matches!(tag.role, HostRole::Agent { generation: 0, .. }) =>
            {
                LaunchEvidence::Present
            }
            Ok(tag) => LaunchEvidence::Unresolved(anyhow::anyhow!(
                "the interrupted launch's terminal host socket {} is served by a host for \
                 another terminal ({tag:?})",
                socket.display()
            )),
            Err(unreadable) => {
                LaunchEvidence::Unresolved(anyhow::Error::new(unreadable).context(format!(
                    "the interrupted launch's terminal host at {} carries a tag this build \
                     cannot read",
                    socket.display()
                )))
            }
        }
    }

    /// The full path of the socket `record` names, in this supervisor's
    /// socket directory, spelled absolute as the spawn spells it (which the
    /// verified signal compares byte for byte).
    pub(crate) fn recorded_socket(&self, record: &LaunchHostRecord) -> anyhow::Result<PathBuf> {
        self.named_socket(&record.socket)
    }

    /// The full path of the socket called `name` in this supervisor's
    /// socket directory, spelled as [`Self::recorded_socket`] spells a
    /// record's, so that Delete finds a placeholder's socket and a record's
    /// equal exactly when they are one socket.
    pub(crate) fn named_socket(&self, name: &crate::hosts::HostName) -> anyhow::Result<PathBuf> {
        let state_dir = std::path::absolute(&self.state_dir)
            .map_err(|error| anyhow::Error::new(error).context("resolving the state directory"))?;
        Ok(name.socket_in(&crate::hosts::hosts_dir(&state_dir)))
    }

    /// Settle what a launch record's start left at its socket, for a caller
    /// that holds no runtime for it: a retried create
    /// ([`Self::host_launch_evidence`]), Delete and a tab's Close
    /// (`service::session_hosts`, R-KW9AD).
    /// A reload settles a tab host's record the same way, through
    /// [`settle_launch_record_with`].
    ///
    /// First the recorded first stage is fenced ([`fence_starter`]:
    /// waited for, then ended with the verified signal), so that it cannot
    /// start a host after this answers; `Err` with why when it may still run.
    /// Then the socket is connected to (which takes over any host there). A
    /// socket nothing serves is not yet [`AtRecordedSocket::Gone`] while a
    /// live process still names it on its command line: a second stage the
    /// first stage forked before it ended still binds the socket and starts
    /// the child before its readiness report finds the first stage gone and
    /// it ends both, so the socket is looked at again for up to
    /// [`STRAY_WAIT`] while such a process remains, and one that stays is
    /// [`AtRecordedSocket::NoAnswer`] with that process as its peer.
    pub(crate) async fn settle_launch_record(
        &self,
        record: &LaunchHostRecord,
        socket: &Path,
    ) -> Result<AtRecordedSocket, String> {
        settle_launch_record_with(record, socket, &self.seams.faults).await
    }
}

/// [`Supervisor::settle_launch_record`] with the test hooks given as
/// `faults` rather than read from a supervisor: for a reload, which settles a
/// tab host's interrupted start before it accepts that the start left
/// nothing (`host_tabs`, "After a restart"). The constructor's reload runs
/// before any supervisor exists; `serve`'s reload calls it the same way.
pub(crate) async fn settle_launch_record_with(
    record: &LaunchHostRecord,
    socket: &Path,
    faults: &super::FaultHooks,
) -> Result<AtRecordedSocket, String> {
    fence_starter(record.starter, socket, faults).await?;
    contact_recorded_terminal(socket, faults).await
}

/// The caller has fenced the first stage. Restart needs this boundary
/// to check for a terminal adopted during the wait (R-RZ3CE).
pub(super) async fn contact_recorded_terminal(
    socket: &Path,
    faults: &super::FaultHooks,
) -> Result<AtRecordedSocket, String> {
    // The client judges a socket gone only while no live process names
    // it (`hosts::client`, "Never gone while a host process serves the
    // socket"); one that does, with nothing listening yet, is
    // "not accepting", which is what a second stage still on its way
    // to binding looks like.
    let strays_until = tokio::time::Instant::now() + STRAY_WAIT;
    let mut announced = false;
    let mut connection = loop {
        match HostConnection::connect(socket).await {
            Ok(connection) => break connection,
            Err(ConnectError::Gone(_)) => return Ok(AtRecordedSocket::Gone),
            Err(ConnectError::Unavailable {
                reason: crate::hosts::Unavailable::NotAccepting,
                peer,
            }) if tokio::time::Instant::now() < strays_until => {
                tracing::debug!(socket = %socket.display(), ?peer,
                        "a process still names a recorded host socket; waiting");
                if !announced {
                    announced = true;
                    if let Some(waiting) = faults.launch_stray_waiting() {
                        waiting();
                    }
                }
                tokio::time::sleep(STARTER_POLL).await;
            }
            Err(error) => return Ok(AtRecordedSocket::NoAnswer(error)),
        }
    };
    match connection.info().await {
        Ok(info) => Ok(AtRecordedSocket::Answered {
            connection: Box::new(connection),
            info,
        }),
        Err(error) => Ok(AtRecordedSocket::NoInfo {
            error,
            peer: connection.peer(),
        }),
    }
}

/// Make sure a recorded first stage can fork nothing more: `Ok` once it is
/// gone, by itself within [`STARTER_WAIT`] or by the verified signal after
/// it; `Err` with why it may still run.
pub(super) async fn fence_starter(
    starter: HostProcess,
    socket: &Path,
    faults: &super::FaultHooks,
) -> Result<(), String> {
    let deadline = tokio::time::Instant::now() + STARTER_WAIT;
    let mut announced = false;
    loop {
        if !starter.is_running()? {
            return Ok(());
        }
        if !announced {
            announced = true;
            if let Some(waiting) = faults.launch_starter_waiting() {
                waiting();
            }
        }
        if tokio::time::Instant::now() >= deadline {
            break;
        }
        tokio::time::sleep(STARTER_POLL).await;
    }
    match terminate_verified(&starter, socket).await {
        Ok(Termination::AlreadyGone | Termination::Terminated | Termination::Killed) => Ok(()),
        Ok(Termination::StillRunning) => Err("it survived SIGTERM and SIGKILL".into()),
        Err(error) => Err(error.to_string()),
    }
}

/// [`Supervisor::remove_ended_socket`] without taking the lock it takes:
/// for a caller that already keeps host spawns out of the socket directory
/// (holding `host_scan` exclusively, or running before any supervisor
/// exists, as the constructor's reload does).
pub(super) async fn remove_ended_socket_file(socket: &Path) {
    let gone = match GoneHost::ended_at(socket, ClientDeadlines::default()) {
        Ok(Some(gone)) => gone,
        Ok(None) => return,
        Err(error) => {
            warn!(socket = %socket.display(), %error,
                "could not look at an ended terminal host's socket file");
            return;
        }
    };
    match gone.remove_socket().await {
        crate::hosts::SocketRemoval::Removed | crate::hosts::SocketRemoval::AlreadyGone => {}
        other => warn!(socket = %socket.display(), outcome = ?other,
            "left an ended terminal host's socket file in place"),
    }
}

#[cfg(test)]
mod tests {
    //! The child's environment and the launch record, as pure functions of
    //! their inputs. That a real agent launched in a host gets this
    //! environment, and that the record fences a start that outlived its
    //! supervisor, is shown against real hosts in
    //! `crates/farhelm/tests/e2e/host_creates.rs`.

    use super::*;

    fn env(pairs: &[(&str, &str)]) -> Vec<(OsString, OsString)> {
        pairs
            .iter()
            .map(|(name, value)| (OsString::from(name), OsString::from(value)))
            .collect()
    }

    fn get<'a>(env: &'a [(OsString, OsString)], name: &str) -> Option<&'a str> {
        env.iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.to_str().unwrap())
    }

    /// The supervisor's environment reaches the child, with Farhelm's
    /// terminal variables set over it and an outer tmux's or terminal's
    /// claims replaced or removed.
    ///
    /// Why: the child's environment is R-06JRG's "as if the user had
    /// SSHed in" contract, so the supervisor's own variables must pass
    /// through; and a terminal must not claim to be tmux or the terminal
    /// the supervisor happened to start from, since programs adapt to what
    /// these variables say. Spec: from a
    /// supervisor environment holding `HOME`, `LANG`, `PATH`, a `FARHELM_`
    /// variable, an outer tmux's `TMUX`/`TMUX_PANE`, an outer
    /// terminal's `TERM`, `TERM_PROGRAM`, `TERM_PROGRAM_VERSION` and
    /// `COLORTERM`, and systemd's `LISTEN_*`, the child gets `HOME`, `LANG`,
    /// `PATH` and the `FARHELM_` variable unchanged, `TERM=xterm-256color`,
    /// `COLORTERM=truecolor`, `TERM_PROGRAM=farhelm`, `TERM_PROGRAM_VERSION`
    /// set to this build's version, `SHELL` and `PWD` from the arguments, and
    /// no `TMUX`, `TMUX_PANE` or `LISTEN_*`; the result is
    /// sorted by name.
    #[test]
    fn the_child_gets_the_supervisors_environment_in_farhelms_terminal() {
        let child = host_child_env(
            env(&[
                ("HOME", "/home/someone"),
                // Keeps the comparison below the same on a Mac, which adds
                // one when there is none.
                ("LANG", "sv_SE.UTF-8"),
                ("PATH", "/opt/bin:/usr/bin"),
                ("FARHELM_AGENT_HOOKS", "off"),
                ("TMUX", "/tmp/tmux-1000/default,42,0"),
                ("TMUX_PANE", "%3"),
                ("TERM", "screen"),
                ("TERM_PROGRAM", "iTerm.app"),
                ("TERM_PROGRAM_VERSION", "3.5"),
                ("COLORTERM", "24bit"),
                ("LISTEN_PID", "1"),
                ("LISTEN_FDS", "1"),
                ("LISTEN_FDNAMES", "x"),
            ]),
            None,
            &[],
            "/bin/zsh",
            "/work",
        );
        assert_eq!(
            child,
            env(&[
                ("COLORTERM", "truecolor"),
                ("FARHELM_AGENT_HOOKS", "off"),
                ("HOME", "/home/someone"),
                ("LANG", "sv_SE.UTF-8"),
                ("PATH", "/opt/bin:/usr/bin"),
                ("PWD", "/work"),
                ("SHELL", "/bin/zsh"),
                ("TERM", "xterm-256color"),
                ("TERM_PROGRAM", "farhelm"),
                ("TERM_PROGRAM_VERSION", farhelm_proto::BUILD_VERSION),
            ])
        );
    }

    /// `TERM_PROGRAM_VERSION` is the version the emulator reports to a
    /// program that asks the terminal for its version.
    ///
    /// Why: a program can learn the terminal's version from the environment
    /// or by asking the terminal (XTVERSION); two different answers would
    /// make one of them a lie. Spec: the emulator's XTVERSION answer is
    /// `DCS > | Farhelm <TERM_PROGRAM_VERSION> ST`.
    #[test]
    fn the_version_is_the_one_the_emulator_reports() {
        assert_eq!(
            farhelm_terminal_emulator::VERSION_REPORT,
            format!("\x1bP>|Farhelm {HOST_TERM_PROGRAM_VERSION}\x1b\\")
        );
    }

    /// The launch environment applies over the supervisor's own, under the
    /// terminal's variables, and cannot bring back what a child never
    /// inherits.
    ///
    /// Why: the launch environment carries a tab's markers and credential
    /// and, in tests, a launch's own `HOME`; it must win over the
    /// supervisor's values, but the terminal's description is not the
    /// launch's to change. Spec: a launch environment setting `HOME`,
    /// `PATH`, `TERM`, `TERM_PROGRAM`, `TERM_PROGRAM_VERSION`, `SHELL` and
    /// `TMUX` gives the child its `HOME` and `PATH`, the terminal's `TERM`,
    /// `TERM_PROGRAM` and `TERM_PROGRAM_VERSION`, `SHELL` from the argument
    /// and no `TMUX`.
    #[test]
    fn the_launch_environment_applies_under_the_terminals_variables() {
        let child = host_child_env(
            env(&[("HOME", "/home/someone"), ("PATH", "/usr/bin")]),
            Some(OsStr::new("/unused-app-path")),
            &[
                ("HOME".into(), "/fixture/home".into()),
                ("PATH".into(), "/fixture/bin".into()),
                ("TERM".into(), "dumb".into()),
                ("TERM_PROGRAM".into(), "fixture".into()),
                ("TERM_PROGRAM_VERSION".into(), "0.0.1".into()),
                ("SHELL".into(), "/fixture/sh".into()),
                ("TMUX".into(), "/fixture/tmux,1,0".into()),
            ],
            "/bin/bash",
            "/",
        );
        assert_eq!(get(&child, "HOME"), Some("/fixture/home"));
        assert_eq!(get(&child, "PATH"), Some("/fixture/bin"));
        assert_eq!(get(&child, "TERM"), Some(HOST_TERM));
        assert_eq!(get(&child, "TERM_PROGRAM"), Some(HOST_TERM_PROGRAM));
        assert_eq!(
            get(&child, "TERM_PROGRAM_VERSION"),
            Some(HOST_TERM_PROGRAM_VERSION)
        );
        assert_eq!(get(&child, "SHELL"), Some("/bin/bash"));
        assert_eq!(get(&child, "TMUX"), None);
    }

    /// Neither source may tell a pipe it is a terminal. A direct agent
    /// still needs the same session identity, search path and locale.
    #[test]
    fn pipes_keep_program_identity_without_terminal_capabilities() {
        let vars = [("TERM", "xterm"), ("COLORTERM", "color"), ("TMUX", "outer")];
        let launch = vars.map(|(k, v)| (k.to_owned(), v.to_owned()));
        for child in [
            agent_host_child_env(env(&vars), None, &[], "/bin/sh", "/here"),
            agent_host_child_env(env(&[]), None, &launch, "/bin/sh", "/here"),
            child_env_on(true, false, env(&vars), None, &launch, "/bin/sh", "/here"),
        ] {
            for key in ["TERM", "COLORTERM", "TMUX"] {
                assert_eq!(get(&child, key), None);
            }
            assert_eq!(get(&child, "TERM_PROGRAM"), Some(HOST_TERM_PROGRAM));
            assert_eq!(
                get(&child, "TERM_PROGRAM_VERSION"),
                Some(HOST_TERM_PROGRAM_VERSION)
            );
            assert_eq!(get(&child, "PATH"), Some(DEFAULT_SESSION_PATH));
            assert_eq!(get(&child, "SHELL"), Some("/bin/sh"));
            assert_eq!(get(&child, "PWD"), Some("/here"));
        }
        let mac = child_env_on(true, false, env(&[]), None, &[], "/bin/sh", "/");
        assert_eq!(get(&mac, "LANG"), Some(MAC_DEFAULT_LANG));
    }

    /// A supervisor without `PATH` gives the child a minimal default one,
    /// unless the launch environment gives one.
    ///
    /// Why: a login shell started with no `PATH` cannot find the programs
    /// its startup files run. Spec: no
    /// `PATH` anywhere gives `/usr/bin:/bin`; a launch environment `PATH`
    /// with none in the supervisor's is kept.
    #[test]
    fn without_a_path_the_child_gets_a_default() {
        let child = host_child_env(env(&[]), None, &[], "/bin/sh", "/");
        assert_eq!(get(&child, "PATH"), Some(DEFAULT_SESSION_PATH));
        let child = host_child_env(
            env(&[]),
            None,
            &[("PATH".into(), "/fixture/bin".into())],
            "/bin/sh",
            "/",
        );
        assert_eq!(get(&child, "PATH"), Some("/fixture/bin"));
    }

    /// On a Mac, a child for which nothing chose a language gets
    /// `LANG=en_US.UTF-8`; any choice, from either layer, is left alone.
    ///
    /// Why: macOS gives a launchd job and an app opened from the Dock no
    /// language, and programs without one show accents and Japanese as
    /// question marks; but a default must never replace what the user or the
    /// launch chose. Spec: with `LC_ALL`, `LC_CTYPE` and `LANG` missing, or
    /// all three empty, the child's `LANG` is `en_US.UTF-8`. With any one of
    /// them set to `C`, in the supervisor's environment or in the launch's,
    /// the child gets that one unchanged and neither of the others: `C` is
    /// not UTF-8, so this also shows that a choice counts whatever it is.
    #[test]
    fn a_mac_child_without_a_language_gets_a_utf8_one() {
        const NAMES: [&str; 3] = ["LC_ALL", "LC_CTYPE", "LANG"];
        let languages = |base: &[(&str, &str)], launch: &[(String, String)]| {
            let child = child_env_on(true, true, env(base), None, launch, "/bin/zsh", "/");
            NAMES.map(|name| get(&child, name).map(str::to_owned))
        };
        let default = Some("en_US.UTF-8".to_owned());
        assert_eq!(languages(&[], &[]), [None, None, default.clone()]);
        assert_eq!(
            languages(&NAMES.map(|name| (name, "")), &[]),
            [Some(String::new()), Some(String::new()), default]
        );
        for chosen in NAMES {
            let expected = NAMES.map(|name| (name == chosen).then(|| "C".to_owned()));
            assert_eq!(languages(&[(chosen, "C")], &[]), expected);
            assert_eq!(languages(&[], &[(chosen.into(), "C".into())]), expected);
        }
    }

    /// Off a Mac no language is added.
    ///
    /// Why: the missing language is macOS's own gap, and elsewhere
    /// `en_US.UTF-8` need not be installed, so the default could name a
    /// language the machine does not have.
    /// Spec: with none of the three variables set, the child has none either.
    #[test]
    fn a_linux_child_gets_no_language_from_farhelm() {
        let child = child_env_on(false, true, env(&[]), None, &[], "/bin/bash", "/");
        for name in ["LC_ALL", "LC_CTYPE", "LANG"] {
            assert_eq!(get(&child, name), None);
        }
    }

    /// The app's starting PATH feeds the session's login shell once. Its
    /// private handoff must disappear even if the launch sets it again.
    #[test]
    fn a_desktop_supervisor_restores_the_sessions_starting_path() {
        for original in [None, Some("/inherited/bin"), Some("")] {
            let child = host_child_env(
                env(&[("PATH", "/login/bin"), (SESSION_START_PATH_ENV, "handoff")]),
                original.map(OsStr::new),
                &[(SESSION_START_PATH_ENV.into(), "override".into())],
                "/bin/sh",
                "/",
            );
            assert_eq!(get(&child, "PATH"), Some(original.unwrap_or("/login/bin")));
            assert_eq!(get(&child, SESSION_START_PATH_ENV), None);
        }
    }

    /// The launch record reads back what was written, and refuses anything
    /// it did not write.
    ///
    /// Why: the record is what fences a start that outlived its supervisor;
    /// a damaged one read as some other socket or process would point the
    /// retry's verified signal at the wrong thing, and one read as absent
    /// would let the retry relaunch beside a running host. Spec: an encoded
    /// record decodes to itself; a record with another header, a socket
    /// name that is not a host name (a path, the wrong length), a starter
    /// that is not two numbers, a missing line or an extra line is refused.
    #[test]
    fn the_launch_record_round_trips_and_refuses_anything_else() {
        let record = LaunchHostRecord {
            socket: HostName::parse("abcdefgh").unwrap(),
            starter: HostProcess {
                pid: 4242,
                start: 987_654_321,
            },
        };
        let text = record.encode();
        assert_eq!(LaunchHostRecord::decode(&text), Ok(record));
        for damaged in [
            text.replace(RECORD_HEADER, "farhelm launch host 2"),
            text.replace("abcdefgh", "../../etc"),
            text.replace("abcdefgh", "abcdefg"),
            text.replace("4242 987654321", "4242"),
            text.replace("4242 ", "x "),
            text.lines().take(2).collect::<Vec<_>>().join("\n"),
            format!("{text}extra\n"),
            String::new(),
        ] {
            assert!(
                LaunchHostRecord::decode(&damaged).is_err(),
                "accepted {damaged:?}"
            );
        }
    }
}
