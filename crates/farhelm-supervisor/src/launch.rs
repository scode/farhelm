//! Launch plumbing: how an agent invocation becomes a process inside the
//! session's login shell, and how exec failure is told apart from
//! ran-and-died.
//!
//! The chain is: the terminal host's child command → user's shell as an interactive
//! login shell (`-l -i -c`) → Farhelm's optional scope-waypoint helper →
//! the scope wrapper → `farhelm internal launch <spec>` → the shim execs
//! the executable argv: direct agent words, or Bash with original user command
//! text whose placeholders the supervisor filled safely, or raw wrapper text
//! followed by quoted composed agent words. Unscoped launches go straight to the shim. The
//! waypoint proves shell startup completed even when the wrapper refuses
//! to start the shim. The shim exists because a sentinel
//! written by the shell after a failed `exec` can never fire under zsh
//! (zsh terminates on failed exec in every mode — audited, R-HWJTJ);
//! the shim always exists, so its exec always succeeds, and it can record
//! the real exec's errno before exiting. When Bash starts successfully, a
//! command it cannot find instead exits normally with Bash's error; that is
//! not a shim exec failure. The `-l -i` reproduces the file
//! sourcing an SSH-and-type session gets, which is R-06JRG's environment
//! contract; `-i` is load-bearing (bare `-c` skips `.zshrc`/`.bashrc`).
//! For unwrapped Grok Build launches the shim verifies the version after
//! login startup and checkout preparation. An unknown or unsupported
//! version leaves a launch failure sentinel before input handoff.
//! A command or wrapper's inner noninteractive Bash inherits the shim's final environment;
//! it still honors explicit `BASH_ENV` and exported Bash functions. Those are
//! user-configured execution, not another login-shell startup pass.
//!
//! `LaunchArtifacts` names the generation's spec and evidence files. The shim
//! consumes its input through that value; the service supplies the settlement
//! removals and directory sweeps after preserving the evidence its lifecycle needs.

use crate::bounded_command::MarkedLimits;
use anyhow::Context;
use serde::{Deserialize, Serialize};
use std::os::fd::AsRawFd;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

// The take belongs to this shim's durable preparation stage and uses the
// same child environment; keeping it private avoids a second launch API.
#[path = "spare_take.rs"]
mod spare_take;

/// The environment marker every launched session carries: its own session
/// id, set by the shim just before `exec`. Two independent consumers rely
/// on it, both documented in R-FXNS8, R-8R2J8 and lore/2026-07-27-m2-process-tree-
/// stop.md: it is the per-session spawn credential's session identifier,
/// and — the reason it exists at THIS layer rather than only being passed
/// as an argument — `kill_process_tree` (service.rs) scans same-user
/// `/proc/*/environ` for an exact `FARHELM_SESSION_ID=<id>` entry to find
/// descendants that already reparented to init before a PPID walk could
/// see them. Environment variables are inherited across fork and exec by
/// the kernel, so setting this once here reaches every process the agent
/// ever spawns, transitively, with no further plumbing — UNLESS a
/// descendant deliberately scrubs or replaces its own environment before
/// spawning further children, which escapes the marker scan. That
/// residual is what the per-launch cgroup scope closes on Linux
/// (`crate::scope`, `service.rs`'s `reap_process_tree`). It remains open on
/// macOS, and on Linux for a session an earlier release started without a
/// scope: the marker is still the only mechanism there, which is why it is
/// set here rather than left to the cgroup.
pub const SESSION_ID_ENV_VAR: &str = "FARHELM_SESSION_ID";

/// The bearer value proving which session requested a restricted spawn.
pub const SESSION_TOKEN_ENV_VAR: &str = "FARHELM_SESSION_TOKEN";

// A shell can replace just the URL, leaving the selected token pointed
// at a different server. Carry both values under private names until exec.
// This handoff relies on R-H0FBP. Startup must leave the private names alone.
const CLAUDE_URL: &str = "ANTHROPIC_BASE_URL";
const CLAUDE_TOKEN: &str = "ANTHROPIC_AUTH_TOKEN";
const SHIM_CLAUDE_URL: &str = "FARHELM_LAUNCH_CLAUDE_BASE_URL";
const SHIM_CLAUDE_TOKEN: &str = "FARHELM_LAUNCH_CLAUDE_AUTH_TOKEN";

/// Stage only a complete pair from this spawn's snapshot, never a value
/// from the supervisor's environment. Keep the ordinary entries for shell
/// startup. Older helms delivered an empty token for tokenless endpoints.
pub(crate) fn stage_claude_endpoint(
    credentials: &mut crate::recipe_credentials::RecipeCredentials,
) -> bool {
    let env = &mut credentials.env;
    let (Some(url), Some(token)) = (env.get(CLAUDE_URL), env.get(CLAUDE_TOKEN)) else {
        return false;
    };
    env.extend([
        (SHIM_CLAUDE_URL.into(), url.clone()),
        (SHIM_CLAUDE_TOKEN.into(), token.clone()),
    ]);
    true
}

/// The exact local supervisor socket this launch belongs to.
///
/// This is an implementation detail for the bundled spawn CLI, not part of
/// the third-party environment contract. Falling back to a default state
/// directory would silently dial the wrong supervisor after `--state-dir`.
pub const SUPERVISOR_SOCK_ENV_VAR: &str = "FARHELM_SUPERVISOR_SOCK";

/// Current-launch controls consumed by Goose's persisted reporter.
pub const GOOSE_REPORTER_ENABLED_ENV_VAR: &str = "FARHELM_GOOSE_REPORTER_ENABLED";
pub const GOOSE_INSTRUCTIONS_ENV_VAR: &str = "FARHELM_GOOSE_INSTRUCTIONS";
/// The launch's extra instructions for Goose's reporter to print after the pointer, set only beside
/// [`GOOSE_INSTRUCTIONS_ENV_VAR`]`=1` (`HookPolicy::extra_instructions`).
pub const GOOSE_EXTRA_INSTRUCTIONS_ENV_VAR: &str = "FARHELM_GOOSE_EXTRA_INSTRUCTIONS";
pub const GOOSE_REPORTER_EXE_ENV_VAR: &str = "FARHELM_GOOSE_REPORTER_EXE";

/// Absolute reporter executable supplied only to Pi launches Farhelm injected.
pub const PI_REPORTER_EXE_ENV_VAR: &str = "FARHELM_PI_REPORTER_EXE";

/// Absolute reporter executable supplied only to OMP launches Farhelm
/// injected. Deliberately its own variable rather than Pi's: the two
/// harnesses are different processes and a launch must never be able to
/// cross-report through the other vendor's channel.
pub const OMP_REPORTER_EXE_ENV_VAR: &str = "FARHELM_OMP_REPORTER_EXE";

/// The environment marker every TERMINAL TAB carries on top of
/// [`SESSION_ID_ENV_VAR`]: the tab's own id (PLAN_M4.md item 2). The
/// supervisor supplies it in the tab's complete environment, the terminal
/// host's child environment. The tab helper
/// preserves that identity when it execs the user's login shell.
///
/// Its job is SELECTION: closing a tab must reap that tab's shell and
/// everything it left behind, and nothing else of the session, so the
/// close sweep scans for an exact `FARHELM_TAB_ID=<tab>` entry alongside
/// the session marker. It never selects on its own — see
/// [`AGENT_ID_ENV_VAR`] for the shape of the whole split, and
/// `service.rs`'s `SweepTarget` for the rules.
pub const TAB_ID_ENV_VAR: &str = "FARHELM_TAB_ID";

/// The environment marker every AGENT launch carries on top of
/// [`SESSION_ID_ENV_VAR`]: its own session id again, under a name that
/// says which KIND of terminal it belongs to (PLAN_M4.md item 2).
///
/// # Why both kinds are marked positively
///
/// Stop reaps the agent first and then closes tabs individually. Restart
/// reaps the agent while keeping tabs, Delete takes the whole session in
/// one sweep, and Close takes one tab. The positive markers let each
/// sweep select the processes it owns.
///
/// An earlier cut did that by EXCLUSION — sweep the session marker,
/// subtract anything wearing a tab marker — and it had a hole that only
/// shows up when farhelm supervises farhelm. A supervisor running inside
/// somebody's tab inherits that tab's `FARHELM_TAB_ID`. Terminal hosts start
/// with an empty environment, but a child launch spec can carry inherited
/// variables. Under exclusion, a stale outer tab marker in that spec could
/// make the inner agent escape its own session's stop. Positive marking closes it:
/// an inner agent carries `FARHELM_AGENT_ID=<its own session>`, which is
/// what stop selects on, and the stale outer tab marker decides nothing.
///
/// # Why the legacy bucket still exists
///
/// A positive agent marker alone would silently stop reaching daemons left
/// by sessions launched BEFORE this build — they carry the session marker
/// and neither kind marker. So the stop sweep also claims exactly that
/// shape (`SweepTarget::AgentOnly`'s third root set): session-marked,
/// wearing neither marker.
///
/// # Scrubbing
///
/// Every launch boundary removes the OTHER kind's marker before setting
/// its own — the agent shim `env_remove`s [`TAB_ID_ENV_VAR`], and the tab
/// helper `env_remove`s [`AGENT_ID_ENV_VAR`] before execing its shell — so an ambient
/// marker inherited from an outer farhelm can never survive into an inner
/// launch of the opposite kind and misfile it.
pub const AGENT_ID_ENV_VAR: &str = "FARHELM_AGENT_ID";

/// The variables tmux sets in every pane it runs, naming its own server
/// and the pane. Farhelm removes both from agents and terminal tabs.
///
/// Hygiene about the user's own tmux: a Farhelm terminal is not a tmux
/// pane, so nothing in it may claim to be one. A terminal host's child
/// never gets either (`service::core::host_launch::host_child_env`, which
/// covers a supervisor started from inside the user's tmux), so this removal
/// finds something only when a login shell's startup file set them; it then
/// keeps a plain `tmux` command in the session behaving as it would in an
/// SSH login, reaching the user's own server or saying none is running.
pub const OUTER_TMUX_ENV_VARS: [&str; 2] = ["TMUX", "TMUX_PANE"];

/// What the shim needs to launch the agent: written as JSON by the
/// supervisor, read by `farhelm internal launch` inside the session. A
/// file (not argv) so the invocation never fights shell quoting twice.
#[derive(Clone, Serialize, Deserialize)]
pub struct LaunchSpec {
    /// The executable vector prepared by the supervisor: literal agent words,
    /// or `bash -c` with safely filled command text or a raw wrapper followed
    /// by quoted composed agent words. The shim neither parses shell text nor
    /// decides hooks. A queued spec from the retired container model is refused
    /// before this vector can run on the outside host.
    pub argv: Vec<String>,
    /// The directory the agent must enter after login-shell initialization and checkout
    /// preparation. The terminal's start directory is not enough: shell startup can
    /// change it again. The shim enters this directory
    /// before exec and supplies matching PWD. Absent only for older supervisors' specs.
    #[serde(default)]
    pub working_directory: Option<PathBuf>,
    /// Whether this scoped launch writes a waypoint before execing its wrapper.
    /// Older specs have no waypoint step: absence must retain their ambiguous
    /// shell-or-wrapper diagnosis rather than falsely blaming shell startup.
    #[serde(default)]
    pub scope_waypoint_expected: bool,
    /// Where the shim attempts to record exec failure.
    ///
    /// Presence positively identifies a failed `exec`. Absence alone is
    /// not proof of success: the shim may not have attempted `exec` yet,
    /// or the sentinel write itself may have failed. Later status
    /// classification must combine this evidence with terminal/process state.
    pub status_file: PathBuf,
    /// This session's id, injected into the agent's environment as
    /// [`SESSION_ID_ENV_VAR`] — see that constant's docs for why.
    pub session_id: String,
    /// Recoverable per-session credential, unchanged across relaunches.
    ///
    /// This bearer value must never enter logs. `LaunchSpec` deliberately
    /// has no derived `Debug` implementation so tracing the surrounding
    /// launch request cannot disclose it by accident.
    pub session_token: String,
    /// Exact unix socket path the spawn CLI must dial.
    pub supervisor_sock: PathBuf,
    /// The directory whose `farhelm` the session should reach: the
    /// supervisor's own binary's directory, or, in the Mac app's versioned
    /// layout, the bundle forwarder's (see `Supervisor::session_farhelm_exe`).
    ///
    /// The shim prepends it to the PATH produced by login-shell startup,
    /// so an agent invoking `farhelm` by name reaches Farhelm's own CLI
    /// before considering any ambient installation.
    pub farhelm_bin_dir: PathBuf,
    /// A remote-host browser fallback, separate from harness reporter settings. The final
    /// agent assembly uses it only when login-shell startup supplied no BROWSER. Any inherited
    /// value, including empty, wins. Preparation git and the post-clone hook receive no fallback.
    #[serde(default)]
    pub browser_command: Option<String>,
    /// When present, the shim must prepare a git working copy inside this
    /// session's terminal — clone, run the post-clone hook, and only then
    /// exec the agent — before launching anything. `None` (the serde
    /// default, so specs written before this field existed still parse) is
    /// an ordinary launch with no checkout preparation.
    ///
    /// This field travels INSIDE the spec because the spec is the one
    /// message the supervisor hands the shim, but nothing bookkeeping-
    /// related may live inside the checkout directory itself: git requires
    /// the clone target to be an empty, allocated directory, so every
    /// durable artifact (the state file, the flock) lives under the
    /// supervisor's own state tree, addressed by
    /// [`CheckoutPreparation::state_path`].
    #[serde(default)]
    pub preparation: Option<CheckoutPreparation>,
    /// The structured launch opted in to editing Claude's trust key before
    /// exec. Older specs keep the ordinary launch path by default.
    #[serde(default)]
    pub claude_workspace_trust: bool,
    /// Grok Build starts with an option that makes it save this folder as trusted. For a new managed checkout the shim
    /// records where, so that archiving can take the entry back. Older specs record nothing.
    #[serde(default)]
    pub records_grok_trust: bool,
    /// Require the private pair staged for this launch. Without a separate
    /// instruction, a shell that cleared both names would look like a host
    /// with no endpoint selected. Older specs never staged a pair.
    #[serde(default)]
    pub restore_claude_endpoint: bool,
    /// Only an unwrapped, structured Grok Build launch can be checked by
    /// running its program with `--version`. A wrapper or declared command
    /// controls which executable runs and must never run as a probe.
    /// Specs predating the separate Grok Build choice have no such check.
    #[serde(default)]
    pub require_grok_build: bool,
    /// Decode old queued specs only to refuse them before preparation or exec.
    /// Ignoring this marker could run an old container's argv on the outside
    /// host after upgrade. New specs never serialize this compatibility field.
    #[serde(default, skip_serializing)]
    pub container: Option<serde_json::Value>,
    /// Settings the agent's own conversation reporter reads, added to the
    /// agent's environment and to nothing else the shim runs (git and the
    /// post-clone hook never see them). R-SRHNS keeps the environment out
    /// of turning integration on, because every process the agent starts
    /// inherits it; what arrives here is only what a reporter that an
    /// argument already loaded needs, plus Goose's resume switch. Empty
    /// for a legacy session, whose reporter settings ride in its argv as an
    /// `env` prefix, and for any spec written before this field existed.
    #[serde(default)]
    pub env: Vec<(String, String)>,
    /// A directly integrated agent's launch (`crate::direct_agent`): its
    /// protocol pipes wait on descriptors [`PROTOCOL_STDOUT_FD`] and
    /// [`PROTOCOL_STDIN_FD`], where the protocol pre-step parked them
    /// ([`protocol_stdio_command`]). The shim marks them close-on-exec as
    /// it starts, so no child it runs first inherits them, and makes them
    /// the agent's standard output and input right before `exec`
    /// ([`take_protocol_stdio`]). Everything before that (the login shell's
    /// startup files, a managed checkout's clone and post-clone hook, the
    /// shim's own messages) wrote to stderr and read nothing, so none of it
    /// can corrupt or consume the protocol stream. What the login shell's
    /// startup files leave running in the background still holds them, as
    /// it would hold a terminal.
    /// `false` (the serde default, and every older spec) is an ordinary
    /// terminal launch, whose descriptors the shim leaves alone.
    #[serde(default)]
    pub protocol_stdio: bool,
    /// A per-launch configuration file the shim writes into the agent's own
    /// configuration home before exec, which the launch's arguments name
    /// (today only Codex's `--profile`). The integration decided its
    /// contents and its place (`agent_kind`); the shim only learns the home
    /// (from the agent itself when the profile says how, else from the login
    /// shell's environment) and writes it ([`LaunchProfile`]).
    /// `None` (the serde default, every older spec, and every launch whose
    /// integration had nothing to put in one) writes nothing. Skipped when
    /// absent so a launch without one keeps its spec bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<LaunchProfile>,
}

/// One launch's configuration file in the agent's own configuration home,
/// as the integration composed it, with nothing in it the shim must interpret.
///
/// Why the shim writes it rather than the supervisor: the home is whatever the
/// agent's command resolves after the login shell's startup (`CODEX_HOME`,
/// say), which is only known after shell startup, exactly as for the Claude
/// trust edit (R-MJSN5); [`HomeProbe`] asks the agent itself. Why the fields
/// are plain data rather than a harness enum: the shim stays ignorant of
/// harnesses (R-48XTJ); every per-harness answer (the variable, the
/// fallback, the probe, the name and the contents) comes from `agent_kind`
/// and the supervisor's launch composition.
///
/// The contents are non-secret by contract: a bearer token never goes here,
/// only the name of the environment variable that carries it (R-QRTWV). The
/// written file is 0600 anyway, because it can hold the launch's hook command
/// lines and the blocked-agent instruction.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaunchProfile {
    /// The environment variable that names the configuration home in the
    /// login shell's environment, when set to a nonempty value.
    pub home_env: String,
    /// The home's path relative to `$HOME`, used when `home_env` is unset or
    /// empty.
    pub home_fallback: String,
    /// The file's name inside the home: one plain path component, which the
    /// shim refuses otherwise.
    pub file_name: String,
    /// The complete file contents.
    pub contents: String,
    /// How to ask the agent itself which home it will read, when the
    /// integration knows a way ([`HomeProbe`]). When present, the shim writes
    /// the file into the home the agent reports, and refuses the launch when
    /// it gets no answer; `home_env`/`home_fallback` are then never consulted.
    /// `None` resolves the home from the login shell alone: a launch whose
    /// program the supervisor cannot know, such as a Codex custom command
    /// (R-T7RS3), and, as the serde default, a spec a development build of
    /// the profile change wrote before the field existed.
    /// Skipped when absent so such a spec keeps its bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub home_probe: Option<HomeProbe>,
}

/// A program the shim runs, right before writing a [`LaunchProfile`], to ask
/// the agent which configuration home it will read: one JSON request line
/// on the program's stdin, the home read from the first response line that
/// carries one, and end of input only once that line has arrived.
///
/// Why a launch would ask rather than read the login shell's variable: the
/// agent's own command can change the home after the login shell has set it
/// (a wrapper prefix like `env CODEX_HOME=…`, or a wrapper script installed
/// under the agent's name on `PATH`), and nothing the shim can see tells it
/// so. An agent that finds no file under the name its arguments give may
/// simply run without it, so a file written to the wrong home is a silent
/// loss of everything in it. Running the launch's own command (prefix and
/// program, with a request in place of its own arguments) is the one way to
/// learn the home it will really use. What the program is and why it is
/// safe to run is the integration's business (Codex's in
/// `agent_kind/codex.rs`); the shim only runs the argv it is given.
///
/// The bounds: the program gets the agent's own environment and directory
/// but never the session's credentials (it is not the agent and authorizes
/// nothing), leads its own process group, has its stderr sampled and its
/// stdout read up to [`HOME_PROBE_STDOUT_CAP`] until it answers, and has
/// its group killed however it ends: once it has answered and exited (or
/// [`HOME_PROBE_EXIT_GRACE`] after the answer), once it exits without an
/// answer, past the stdout cap, or at [`HOME_PROBE_DEADLINE`]. A process of
/// another user in that group, such as a `sudo` that waits for a password,
/// refuses the kill; it is left running, and the launch waits at most two
/// more seconds for it.
///
/// Any failure refuses the launch through the launch failure sentinel
/// ([`launch_profile_path`]), and nothing is written. Without the agent's
/// answer the shim cannot know where the agent will look, and guessing the
/// login shell's home would bring back exactly the silent loss the probe
/// exists to prevent: an agent whose command moved its home runs without its
/// hooks, endpoint and, for a Guarded session, the approval settings that
/// keep later conversations Guarded. A refusal the user can read and fix is
/// better than a session that quietly runs without what it was launched
/// with (R-T7RS3; the maintainer's call, `spec-lore/HISTORY.md`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HomeProbe {
    /// The exact program and arguments to run, already wrapped in `bash -c`
    /// when the launch's own command is (a raw wrapper prefix).
    pub argv: Vec<String>,
    /// The one request line written to the program's stdin, without its
    /// newline. When it is a JSON object with an `id`, only a response line
    /// carrying the same `id` counts as the answer.
    pub request: String,
    /// The JSON pointer (RFC 6901) naming the home in a response line, such
    /// as `/result/codexHome`. Only a nonempty absolute path there counts.
    pub home_pointer: String,
    /// The agent's name for people, for the refusal a failed probe leaves
    /// in the launch failure sentinel ([`home_probe_refusal`]).
    pub agent_name: String,
    /// What a person can do about a probe that got no answer, in the
    /// integration's own words. R-JNRYZ says when to omit it. The shim cannot
    /// word it itself: what the program must pass through (Codex's
    /// `app-server`) is the integration's business, not the shim's
    /// (R-48XTJ). Empty (the serde default) ends the refusal after its
    /// reason.
    #[serde(default)]
    pub advice: String,
}

/// The descriptor the protocol pre-step parks a directly integrated agent's
/// protocol stdout on, until the shim takes it back ([`LaunchSpec::protocol_stdio`]).
///
/// Deliberately above 19: an interactive login bash marks every inherited
/// descriptor from 3 through 19 close-on-exec before it reads a single
/// startup file (observed with bash 5.2, whatever the startup files hold),
/// so a pipe parked on 3 or 4 is gone by the time the shell execs the shim.
/// Higher descriptors pass through it untouched. Still well under the 256
/// descriptors macOS allows a process by default.
pub const PROTOCOL_STDOUT_FD: i32 = 40;

/// The descriptor the protocol pre-step parks a directly integrated agent's
/// protocol stdin on, until the shim takes it back ([`LaunchSpec::protocol_stdio`]).
/// Above 19 for the reason [`PROTOCOL_STDOUT_FD`] gives.
pub const PROTOCOL_STDIN_FD: i32 = 41;

/// A directly integrated agent's host child: `farhelm internal agent-stdio`
/// parking the protocol pipes ([`exec_protocol_stdio`]), then `window`, the
/// same command a terminal agent's host runs (the hold step, the login
/// shell, the scope wrapper and the shim).
///
/// Why a pre-step: an agent host hands its child the agent's protocol pipes
/// as stdin and stdout, but the login shell's startup files and a managed
/// checkout's preparation run first and may print (a banner, clone
/// progress) or read. Moving the pipes aside BEFORE the login shell starts
/// is the only point early enough. The shim puts the pipes back right
/// before it execs the agent ([`LaunchSpec::protocol_stdio`]), so the agent,
/// or its wrapper prefix, gets them and nothing else does.
///
/// Why `farhelm` and not `/bin/sh`: the pipes must sit on descriptors above
/// 19 ([`PROTOCOL_STDOUT_FD`]), and the `/bin/sh` of many hosts (dash) only
/// takes single-digit descriptors in a redirection. `farhelm_exe` is the
/// supervisor's own program, an absolute path, as an agent host (which does
/// no `PATH` lookup) needs; it is the same program the hold step and the
/// shim run.
pub fn protocol_stdio_command(farhelm_exe: &Path, window: Vec<String>) -> Vec<String> {
    // The path is valid UTF-8 for the reason `window_command` gives
    // (supervisor startup refuses anything else).
    let mut argv = vec![
        farhelm_exe.to_string_lossy().into_owned(),
        "internal".to_string(),
        "agent-stdio".to_string(),
        "--".to_string(),
    ];
    argv.extend(window);
    argv
}

/// The protocol pre-step (`farhelm internal agent-stdio`): park this
/// process's stdout and stdin on [`PROTOCOL_STDOUT_FD`] and
/// [`PROTOCOL_STDIN_FD`], point stdout at stderr and stdin at `/dev/null`,
/// then become `command`. Returns only on failure.
///
/// The parked descriptors are inherited (`dup2` never sets close-on-exec),
/// so they reach the shim through the hold step and the login shell; the
/// shim takes them back ([`take_protocol_stdio`]). A failure here is
/// reported on stderr by the caller, which the agent host keeps and the
/// runtime shows when the protocol stream closes (R-8SQ2T); there is no
/// launch spec in this argv to record it in.
pub fn exec_protocol_stdio(command: &[std::ffi::OsString]) -> anyhow::Error {
    use std::os::unix::process::CommandExt;
    let Some((program, args)) = command.split_first() else {
        return anyhow::anyhow!("the agent's protocol pre-step got no command");
    };
    let moves = [
        (
            libc::STDOUT_FILENO,
            PROTOCOL_STDOUT_FD,
            "parking the agent's protocol stdout",
        ),
        (
            libc::STDIN_FILENO,
            PROTOCOL_STDIN_FD,
            "parking the agent's protocol stdin",
        ),
        (
            libc::STDERR_FILENO,
            libc::STDOUT_FILENO,
            "pointing stdout at stderr",
        ),
    ];
    for (from, to, what) in moves {
        // SAFETY: `dup2` only rearranges this process's descriptor table;
        // it touches no memory. Nothing in this single-purpose process owns
        // `to` (it is above every descriptor `main` opens, or it is stdout,
        // whose old pipe was parked first).
        if unsafe { libc::dup2(from, to) } < 0 {
            return anyhow::Error::from(std::io::Error::last_os_error()).context(what);
        }
    }
    let null = match std::fs::File::open("/dev/null") {
        Ok(null) => null,
        Err(error) => {
            return anyhow::Error::from(error).context("opening /dev/null for stdin");
        }
    };
    // The descriptor `File::open` returned is close-on-exec; only its copy
    // on 0 survives the exec below.
    // SAFETY: as above.
    if unsafe { libc::dup2(std::os::fd::AsRawFd::as_raw_fd(&null), libc::STDIN_FILENO) } < 0 {
        return anyhow::Error::from(std::io::Error::last_os_error())
            .context("pointing stdin at /dev/null");
    }
    drop(null);
    let error = std::process::Command::new(program).args(args).exec();
    anyhow::Error::from(error).context(format!(
        "starting {} behind the agent's protocol pre-step",
        program.to_string_lossy()
    ))
}

/// Take the parked protocol pipes ([`PROTOCOL_STDOUT_FD`],
/// [`PROTOCOL_STDIN_FD`]) as (stdout, stdin), marked close-on-exec.
///
/// Taken at the shim's entry, before anything else the launch runs:
/// close-on-exec keeps them from every child the shim starts first (the
/// checkout preparation's `git clone` and post-clone hook, and whatever
/// those leave running), which would otherwise hold the protocol stdout
/// open after the agent ends (no end of file) and its stdin's read end
/// after the agent exits. The shim makes them the agent's stdout and stdin
/// only at its exec, so the agent holds each pipe once, at 1 and 0.
///
/// Called only in the shim, a single-purpose process that execs the agent
/// or exits; an error means the pre-step's descriptors are not there
/// (something between the pre-step and the shim, most likely a login
/// shell's startup, closed them), which leaves the agent without its
/// protocol, so the launch fails instead.
fn take_protocol_stdio() -> anyhow::Result<(std::os::fd::OwnedFd, std::os::fd::OwnedFd)> {
    use std::os::fd::{FromRawFd, OwnedFd};
    for fd in [PROTOCOL_STDOUT_FD, PROTOCOL_STDIN_FD] {
        // SAFETY: `fcntl` with F_GETFD and F_SETFD reads and sets one
        // descriptor's flags; it touches no memory and is sound for any
        // descriptor number, open or not.
        let flags = unsafe { libc::fcntl(fd, libc::F_GETFD) };
        if flags < 0 {
            anyhow::bail!(
                "the agent's protocol pipe on descriptor {fd} is not open: something in the \
                 login shell's startup closed it, so the agent could not be given its protocol \
                 stream"
            );
        }
        // SAFETY: as above.
        if unsafe { libc::fcntl(fd, libc::F_SETFD, flags | libc::FD_CLOEXEC) } < 0 {
            anyhow::bail!(
                "marking the agent's protocol pipe on descriptor {fd} close-on-exec: {}",
                std::io::Error::last_os_error()
            );
        }
    }
    // SAFETY: both descriptors are open (checked above) and owned by nothing
    // else in this process: the shim never opens them itself, and its own
    // files are opened close-on-exec at the lowest free numbers, far below
    // these (the pre-step made them before this process started).
    Ok(unsafe {
        (
            OwnedFd::from_raw_fd(PROTOCOL_STDOUT_FD),
            OwnedFd::from_raw_fd(PROTOCOL_STDIN_FD),
        )
    })
}

/// One session-terminal checkout preparation: clone a repository into the
/// session's allocated directory, run an already-resolved post-clone hook,
/// then let the ordinary agent launch proceed — all INSIDE the session's
/// terminal, so credential prompts and clone output are ordinary terminal
/// work the user can see and answer.
///
/// Built by the helm/supervisor from validated user input and carried in
/// [`LaunchSpec::preparation`]; the shim (this module's
/// [`exec_launch_spec_with_seam`]) is the only component that advances the
/// durable state behind [`CheckoutPreparation::state_path`].
#[derive(Clone, Serialize, Deserialize)]
pub struct CheckoutPreparation {
    /// Stable id for the state file and lock under supervisor state. A
    /// working-copy id (not the session id) because the preparation
    /// outlives relaunches of one session and two sessions must never
    /// prepare the same id concurrently — the flock (see
    /// [`acquire_preparation_lock`]) is keyed on this id.
    pub working_copy_id: String,
    /// The clone URL, already constructed by the helm from validated
    /// fields. Verified here defensively (shape, no shell metacharacters)
    /// before any process runs: fail closed on anything unexpected.
    pub clone_url: String,
    /// Host-local object cache key derived by the supervisor, never supplied by
    /// a create request. Older launch specs deserialize with an empty path;
    /// an unstarted preparation then fails its clone stage rather than bypassing
    /// the cache. The physical path is resolved under the repo lock at launch.
    /// A Ready preparation still needs no Git work on restart.
    #[serde(default)]
    pub repo_cache_path: PathBuf,
    /// The allocated target directory, accepted as an absolute path. May
    /// contain spaces or shell-hostile characters — the shim runs argv,
    /// never shell text, so the path only needs to BE a directory, never
    /// survive a quoting round-trip.
    pub cwd: String,
    /// The directory's identity as captured at allocation time (device +
    /// inode). The shim re-stats and refuses on mismatch: the allocation
    /// could have been replaced between creation and launch, and cloning
    /// into whatever now sits at `cwd` would defeat the whole reservation.
    pub directory_device: u64,
    pub directory_inode: u64,
    /// The post-clone hook, ALREADY resolved (global/override decisions
    /// made by the helm). Run as `<shell> -c <hook>` with the checkout as
    /// the working directory; the shim deliberately does not shell-expand
    /// the repo identifier or cwd into it.
    pub post_clone: Option<String>,
    /// Frozen permission to consume a prepared checkout. Omitted false keeps
    /// retained launch specs unchanged. The helm freezes its default-on global
    /// setting for each new create; older accepted creates remain off.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub keep_spare: bool,
    /// The resolved shell the hook runs under.
    pub shell: String,
    /// Supervisor-generated path of this preparation's persistent state
    /// file (`checkout-preparation/<working-copy-id>.json` under
    /// supervisor state, from [`preparation_state_path`]). Generated by the
    /// supervisor so both sides — the create path that publishes
    /// `NotStarted` and the shim that advances it — share one derivation.
    pub state_path: PathBuf,
}

/// Resolve the shell to launch sessions through: `$SHELL`, then the
/// passwd database, then `/bin/sh`.
///
/// The passwd fallback is not belt-and-braces: systemd user managers
/// older than 255 do not set `$SHELL` for services (R-HV366), and a
/// provisioned supervisor runs as exactly such a service — without it,
/// those hosts would silently launch agents under `/bin/sh` and lose the
/// user's rc-file environment, which is the contract R-06JRG makes.
///
/// Fallback transitions and failures are logged: `$SHELL`-missing is
/// expected and unremarkable (`debug!`), and landing on `/bin/sh` breaks
/// the R-06JRG environment contract and must be loud (`warn!`) — the
/// previous implementation swallowed every failure silently, which is
/// exactly how this fallback chain went unnoticed when it mattered. A
/// usable `$SHELL`, or a passwd lookup that resolves cleanly, logs
/// nothing at all.
pub async fn resolve_shell() -> String {
    let env_shell = std::env::var("SHELL").ok();
    let env_shell_usable = env_shell.as_deref().is_some_and(|s| !s.is_empty());

    // Only pay for the passwd lookup when $SHELL can't answer the
    // question; it also lets the debug log below fire exactly when the
    // lookup is actually needed rather than on every call.
    let passwd = if env_shell_usable {
        None
    } else {
        tracing::debug!("$SHELL is unset or empty; looking up the login shell in passwd");
        passwd_shell().await
    };
    let passwd_usable = passwd.as_deref().is_some_and(|s| !s.is_empty());

    if !env_shell_usable && !passwd_usable {
        tracing::warn!(
            "no usable $SHELL and no passwd entry for this process's euid; falling back to \
             /bin/sh, which means the launched session will not see the user's rc-file \
             environment (SPEC.md's environment contract)"
        );
    }

    resolve_shell_from(env_shell, passwd)
}

/// The decision half of [`resolve_shell`], split out from the lookups so
/// the fallback chain is testable without mutating the test process's
/// environment (a project-wide prohibition).
pub fn resolve_shell_from(env_shell: Option<String>, passwd_shell: Option<String>) -> String {
    env_shell
        .filter(|s| !s.is_empty())
        .or_else(|| passwd_shell.filter(|s| !s.is_empty()))
        .unwrap_or_else(|| "/bin/sh".to_string())
}

/// The current process's login shell per the passwd database, looked up
/// by euid; `None` when both lookup rungs fail (each rung logs its own
/// reason, at `debug!` when the next rung can plausibly cover it and
/// `warn!` when the failure looks like a real problem rather than an
/// absent tool or an unusable entry).
///
/// Two rungs, in order, each covering the other's blind spot:
///
/// 1. `getent passwd <euid>`, shelled out to. This supervisor binary is
///    statically linked against musl for release builds (R-VR36A),
///    so its own libc can only read `/etc/passwd` directly (or nscd) — it
///    cannot load the host's glibc NSS modules, so LDAP/SSSD-backed
///    accounts would resolve to nothing through an in-process lookup.
///    `getent`, run as a *host* binary, goes through the host's own NSS
///    stack and sees those accounts.
/// 2. [`passwd_shell_for_euid`]'s direct `getpwuid_r` call, used when
///    `getent` isn't there to ask (normal on macOS and musl-based distros
///    such as Alpine, which don't ship it) or ran but produced nothing
///    usable.
///
/// Looked up by euid rather than `$USER` in both rungs: `$USER` can be
/// stale or spoofed (it is just an environment variable, inherited across
/// `su`/`sudo` without necessarily being updated), which would select
/// another account's login shell, and the case this fallback exists for —
/// a systemd user service with no `$SHELL` — often has no `$USER` either,
/// so euid is the only input guaranteed to be present and trustworthy.
async fn passwd_shell() -> Option<String> {
    if let Some(shell) = getent_passwd_shell().await {
        return Some(shell);
    }

    // getpwuid_r is blocking C code (it may do NSS/network lookups under
    // e.g. sssd or LDAP-backed passwd), so it must not run on the async
    // runtime's worker threads. The join wait is bounded even though the
    // blocking task itself cannot be cancelled once it has started.
    match tokio::time::timeout(
        NSS_LOOKUP_TIMEOUT,
        tokio::task::spawn_blocking(passwd_shell_for_euid),
    )
    .await
    {
        Ok(Ok(shell)) => shell,
        Ok(Err(e)) => {
            tracing::warn!(error = %e, "passwd lookup task panicked");
            None
        }
        Err(_) => {
            tracing::warn!(
                "abandoned getpwuid_r passwd lookup after timeout; its blocking thread will finish on its own"
            );
            None
        }
    }
}

/// Bound NSS-dependent shell resolution so a wedged identity service cannot
/// hold every launch waiting for either lookup rung indefinitely.
const NSS_LOOKUP_TIMEOUT: Duration = Duration::from_secs(5);

/// The `getent passwd <euid>` rung of [`passwd_shell`]; see that
/// function's docstring for why `getent` is tried before `getpwuid_r`.
///
/// Every failure mode here is expected on *some* host and covered by the
/// `getpwuid_r` fallback, so this returns `None` rather than propagating
/// an error: a missing binary (macOS, musl distros) and a non-zero exit
/// (exit 2 is "no such key"; anything else is an NSS-backend error) are
/// both logged at `debug!`. A successful exit with unparseable output
/// would mean `getent`'s contract itself is violated, which is worth a
/// `warn!` even though the fallback still saves the caller.
async fn getent_passwd_shell() -> Option<String> {
    getent_passwd_shell_with_program(Path::new("getent"), NSS_LOOKUP_TIMEOUT).await
}

/// Run the host `getent` lookup through an injectable executable path and
/// time bound.
///
/// Production passes the bare command name so normal `PATH` lookup remains
/// unchanged, and [`NSS_LOOKUP_TIMEOUT`]. Tests use the seam to own a
/// sleeping stand-in without changing the test process's environment or its
/// `PATH`, and a short REAL bound: the bound races a real child process, so
/// a paused clock (which elapses the moment the runtime is idle, before the
/// child has even started) cannot prove the child was killed rather than
/// never run.
async fn getent_passwd_shell_with_program(program: &Path, bound: Duration) -> Option<String> {
    // SAFETY: geteuid takes no arguments and cannot fail; it is always
    // safe to call.
    let euid = unsafe { libc::geteuid() };

    let output = match tokio::time::timeout(
        bound,
        tokio::process::Command::new(program)
            .kill_on_drop(true)
            .arg("passwd")
            .arg(euid.to_string())
            .output(),
    )
    .await
    {
        Ok(Ok(output)) => output,
        Ok(Err(e)) => {
            tracing::debug!(
                error = %e,
                "getent unavailable; falling back to direct passwd lookup"
            );
            return None;
        }
        Err(_) => {
            tracing::warn!(
                euid,
                "getent passwd timed out; falling back to direct passwd lookup"
            );
            return None;
        }
    };

    if !output.status.success() {
        tracing::debug!(
            euid,
            code = output.status.code(),
            "getent passwd exited non-zero; falling back to direct passwd lookup"
        );
        return None;
    }

    // Only the first line matters: `getent passwd <uid>` queried by a
    // single numeric key returns at most one entry, but guard against a
    // misbehaving NSS module or wrapper script emitting extra lines.
    let stdout = String::from_utf8_lossy(&output.stdout);
    let Some(line) = stdout.lines().next() else {
        tracing::warn!(euid, "getent passwd succeeded but produced no output");
        return None;
    };

    match parse_getent_passwd_line(line) {
        Some(shell) => Some(shell),
        None => {
            tracing::warn!(euid, line, "getent passwd line has no shell field");
            None
        }
    }
}

/// Pull the shell field (the last colon-separated column) out of one
/// `getent passwd` line (`name:passwd:uid:gid:gecos:home:shell`).
///
/// `None` covers a line with no passwd separator and a trailing-empty
/// shell field. Neither provides a shell value, so the caller warns and
/// lets the direct `getpwuid_r` lookup try the same account. Requiring a
/// colon matters because without one the whole malformed line would
/// otherwise look like a shell when selecting the last field.
fn parse_getent_passwd_line(line: &str) -> Option<String> {
    if !line.contains(':') {
        return None;
    }

    let shell = line.rsplit(':').next()?.trim();
    (!shell.is_empty()).then(|| shell.to_string())
}

/// Synchronous `getpwuid_r` lookup for the process's effective UID.
///
/// The buffer-growth retry protocol lives in [`lookup_with_growing_buffer`]
/// so it can be unit-tested without a real passwd database; this function
/// supplies the initial size hint and the actual unsafe libc call as a
/// closure.
pub fn passwd_shell_for_euid() -> Option<String> {
    // SAFETY: geteuid takes no arguments and cannot fail; it is always
    // safe to call.
    let euid = unsafe { libc::geteuid() };

    // SAFETY: sysconf with a valid, always-recognized name; reads no
    // pointers, cannot fail in a way that is unsafe to observe (a
    // negative result just means "no hint available"). glibc's own docs
    // suggest 1 KiB as the fallback guess when no hint is available.
    let initial_len: usize = match unsafe { libc::sysconf(libc::_SC_GETPW_R_SIZE_MAX) } {
        hint if hint > 0 => hint as usize,
        _ => 1024,
    };

    lookup_with_growing_buffer(initial_len, euid, |buf| {
        // zeroed() is fine here: passwd is a C struct of pointers/ints/
        // longs, all of which are valid when all-zero-bits, and it is
        // fully overwritten by getpwuid_r before use on success.
        let mut pwd: libc::passwd = unsafe { std::mem::zeroed() };
        let mut result: *mut libc::passwd = std::ptr::null_mut();

        // SAFETY: `buf` is a valid, `buf.len()`-byte scratch region that
        // outlives this call (it is not touched again until after
        // `getpwuid_r` returns); `pwd` is a valid, writable `passwd` on
        // this stack frame; `result` is a valid out-pointer. `pwd`'s
        // string fields (including `pw_shell`, read below) point into
        // `buf`'s storage, so `buf` must not be dropped or reused before
        // those fields are read — it lives in this closure's stack frame
        // and is not reused until the next call, after `pwd` has already
        // been consumed.
        let rc =
            unsafe { libc::getpwuid_r(euid, &mut pwd, buf.as_mut_ptr(), buf.len(), &mut result) };

        if rc == libc::ERANGE {
            return PwAttempt::Erange;
        }
        if rc != 0 {
            return PwAttempt::Errno(rc);
        }
        if result.is_null() {
            // Not an error (rc == 0): glibc/musl both report "no such
            // entry" this way, e.g. a uid removed from passwd underneath
            // a still-running process.
            return PwAttempt::NoEntry;
        }

        // A degenerate passwd entry can leave pw_shell null on some
        // platforms; CStr::from_ptr on null is UB, so this check is
        // load-bearing, not defensive decoration.
        if pwd.pw_shell.is_null() {
            tracing::warn!(euid, "passwd entry has a null shell field");
            return PwAttempt::Shell(None);
        }
        // SAFETY: result is non-null, and both glibc and musl guarantee
        // that when non-null it points at `pwd` (populated above); the
        // string fields it references, including pw_shell (null-checked
        // above), live in `buf`, which is still in scope and unmodified.
        let shell = unsafe { std::ffi::CStr::from_ptr(pwd.pw_shell) };
        PwAttempt::Shell(match shell.to_str() {
            Ok(s) if !s.is_empty() => Some(s.to_string()),
            Ok(_) => {
                tracing::warn!(euid, "passwd entry has an empty shell field");
                None
            }
            Err(e) => {
                tracing::warn!(euid, error = %e, "passwd pw_shell is not valid UTF-8");
                None
            }
        })
    })
}

/// Outcome of a single `getpwuid_r`-shaped lookup attempt, reported by the
/// closure passed to [`lookup_with_growing_buffer`] so the retry driver
/// stays generic over libc.
enum PwAttempt {
    /// The scratch buffer was too small; the driver should grow it and
    /// call again.
    Erange,
    /// `getpwuid_r` returned a nonzero errno other than `ERANGE`.
    Errno(i32),
    /// The call succeeded (`rc == 0`) but reported no entry for the key.
    NoEntry,
    /// An entry was found. `None` means its shell field was present but
    /// unusable (null, empty, or not valid UTF-8) — the closure is
    /// responsible for logging why in that case, since only it has the
    /// raw field to describe.
    Shell(Option<String>),
}

/// Drive a `getpwuid_r`-shaped lookup through the ERANGE buffer-growth
/// retry protocol, generic over the actual libc call via `call` so the
/// retry logic itself is testable without a real passwd database.
///
/// Owns the parts of the protocol that have nothing to do with libc:
/// clamping the initial size hint (`initial_len` may come from an
/// unbounded `sysconf` hint), doubling the buffer on `Erange` up to a
/// 1 MiB cap — past which a pathological or hostile NSS backend could
/// otherwise grow this allocation without bound — and logging each
/// terminal, non-success outcome. `euid` is carried through purely to
/// label those log lines; the driver never inspects it otherwise.
fn lookup_with_growing_buffer(
    initial_len: usize,
    euid: libc::uid_t,
    mut call: impl FnMut(&mut Vec<libc::c_char>) -> PwAttempt,
) -> Option<String> {
    const MAX_BUF_LEN: usize = 1024 * 1024;
    let mut buf_len = initial_len.min(MAX_BUF_LEN);

    loop {
        let mut buf: Vec<libc::c_char> = vec![0; buf_len];
        match call(&mut buf) {
            PwAttempt::Erange => {
                if buf_len >= MAX_BUF_LEN {
                    tracing::warn!(
                        euid,
                        buf_len,
                        "getpwuid_r buffer exceeded 1 MiB cap; giving up on passwd lookup"
                    );
                    return None;
                }
                buf_len = (buf_len * 2).min(MAX_BUF_LEN);
            }
            PwAttempt::Errno(errno) => {
                tracing::warn!(euid, errno, "getpwuid_r failed");
                return None;
            }
            PwAttempt::NoEntry => {
                tracing::warn!(euid, "no passwd entry found for this euid");
                return None;
            }
            PwAttempt::Shell(shell) => return shell,
        }
    }
}

/// Build the agent terminal's command argv: the interactive login shell running
/// the launch shim. `farhelm_exe` is this supervisor's own binary — the
/// shim ships inside it, which is why one artifact per host suffices.
///
/// `scope_prefix` is the cgroup hardening (`crate::scope`), empty on a
/// platform without systemd scopes. A scoped command first execs
/// [`exec_wrapped_launch`], which writes its waypoint then execs the wrapper
/// around the ordinary shim invocation. The wrapper stays after shell startup for two
/// reasons that pull in the same direction: the login shell must still be
/// the outermost thing the terminal host starts (R-06JRG's environment contract is what
/// `-l -i` delivers, and a scope around the SHELL would put the rc files'
/// own subprocesses in the cgroup too), while everything the shim
/// promises — its `exec` of the agent, its sentinel, its session-id marker
/// — must stay inside it. `systemd-run --scope` `exec`s in place
/// (`crate::scope`'s module docs record the empirical check), so the
/// resulting process tree is byte-for-byte the shape it was without the
/// prefix; nothing downstream of here can tell the difference.
pub fn window_command(
    shell: &str,
    farhelm_exe: &Path,
    spec_path: &Path,
    scope_prefix: Vec<String>,
) -> Vec<String> {
    // Quoting matters because both paths derive from $HOME or user flags
    // and can contain spaces, quotes, or characters the login shell would
    // expand (braces; `!` under `-i`), so every word is single-quoted by
    // `farhelm_proto::text::shell_quote`. The scope prefix goes through the
    // same quoting even though its words are all literals this crate wrote:
    // one encoder for the whole command line is one fewer place for a future
    // flag with a shell metacharacter in it to break the launch. The leading
    // `exec` is the one literal left bare: it is this crate's own keyword,
    // and the no-preamble test pins the script as starting with it.
    let scoped = !scope_prefix.is_empty();
    let mut words = Vec::new();
    // Both paths are valid UTF-8, so these conversions never replace
    // anything: supervisor startup refuses a farhelm program path or state
    // directory that is not (R-039HR), and
    // the spec file's name under the state directory is Farhelm's own. A
    // replaced byte here would name a program that does not exist and fail
    // every launch, which is why that refusal exists.
    words.push(farhelm_exe.to_string_lossy().into_owned());
    words.push("internal".to_string());
    words.push(if scoped { "launch-wrapped" } else { "launch" }.to_string());
    words.push(spec_path.to_string_lossy().into_owned());
    if scoped {
        // Preserve the exact launch executable, including a bundle forwarder.
        // current_exe inside the helper may resolve to a different versioned path.
        words.push("--farhelm-exe".to_string());
        words.push(farhelm_exe.to_string_lossy().into_owned());
        words.push("--".to_string());
        words.extend(scope_prefix);
    }
    let quoted = words
        .iter()
        .map(|w| farhelm_proto::text::shell_quote(w))
        .collect::<Vec<_>>()
        .join(" ");
    let inner = format!("exec {quoted}");
    vec![
        shell.to_string(),
        "-l".to_string(),
        "-i".to_string(),
        "-c".to_string(),
        inner,
    ]
}

/// Build the terminal tab's directory-enforcing helper command, inside its scope.
/// The helper enters the requested folder before execing the user's interactive
/// login shell, so a folder it cannot enter fails the tab open's liveness check
/// instead of opening elsewhere. (It also keeps the folder the shell starts in
/// independent of the scope wrapper's own directory.)
/// Tabs need no spec or sentinel: a shell that dies during open already refuses the
/// open with its last output, while a later exit silently reaps the tab.
///
/// `-l -i` is the same SSH-and-type contract the agent launch delivers,
/// and `-i` is equally load-bearing here: without it the shell skips
/// `.zshrc`/`.bashrc`, so a tab would not see the environment the user's
/// own terminals do.
///
/// `scope_prefix` wraps the helper AND SHELL, unlike [`window_command`] where it
/// wraps only the shim. That difference is deliberate and follows from the
/// same rule both obey — everything the operation promises to reap must be
/// inside the cgroup. For an agent that is the shim and its exec'd agent,
/// and keeping the login shell outside spares the rc files' own
/// subprocesses from the scope. For a tab, "kills that shell and its
/// processes" (R-1TMAS) names the shell itself, so the shell must be in
/// the cgroup, rc-file subprocesses and all.
///
/// The terminal host runs this argv directly, so — unlike `window_command`'s `-c`
/// payload — nothing here is ever re-parsed by a shell and nothing needs
/// quoting.
///
/// [`exec_tab_shell`] scrubs the agent marker ([`AGENT_ID_ENV_VAR`]) immediately
/// before exec, so the shell and its startup children carry only the tab identity,
/// including when a scope wrapper supplied an ambient marker.
///
/// The same helper removes [`OUTER_TMUX_ENV_VARS`] (in case something
/// above the shell set them). For a tab that has to happen before the user's shell starts,
/// so its startup files run without them too: a tab then behaves like a
/// fresh SSH login, and an rc snippet that starts or attaches tmux when
/// `TMUX` is unset fires here exactly as it would there (accepted when
/// this was decided, 2026-09-30).
pub fn tab_window_command(
    shell: &str,
    farhelm_exe: &Path,
    directory: &str,
    scope_prefix: Vec<String>,
) -> Vec<String> {
    let mut argv = scope_prefix;
    // Like window_command, the supervisor's startup validation guarantees this
    // executable path is UTF-8. The host receives argv directly, without shell parsing.
    argv.extend([
        farhelm_exe.to_string_lossy().into_owned(),
        "internal".to_string(),
        "tab-shell".to_string(),
        "--".to_string(),
        directory.to_string(),
        shell.to_string(),
    ]);
    argv
}

/// The files belonging to one launch, independent of its process or durable row.
///
/// The service removes these paths only after preserving the evidence its
/// lifecycle needs. The shim has a narrower responsibility: consume only the
/// spec after reading it, before parsing credential-bearing bytes. Keeping the
/// paths together lets both sides agree without reading the spec's payload.
pub(crate) struct LaunchArtifacts {
    spec: PathBuf,
    status: PathBuf,
    waypoint: PathBuf,
    handoff: PathBuf,
    host: PathBuf,
    // A failed no-clobber write must leave the previous attempt's record alone.
    owns_host: bool,
    profile_record: PathBuf,
}

/// The extension of a launch's profile record ([`LaunchArtifacts::profile_record`]).
///
/// It names Codex because Codex is the only integration whose launches carry a
/// [`LaunchProfile`] today; nothing reading the record depends on the harness,
/// since the record holds only the written file's path.
const PROFILE_RECORD_EXTENSION: &str = "codex-profile";

/// Whether a launch-directory entry name is a profile record, which the
/// startup sweep keeps and Delete unlinks the target of before removing it.
/// Only the extension is checked; callers pair it with
/// [`parse_launch_file_name`] for the owner.
pub(crate) fn is_profile_record_name(name: &str) -> bool {
    Path::new(name)
        .extension()
        .is_some_and(|extension| extension == PROFILE_RECORD_EXTENSION)
}

impl LaunchArtifacts {
    /// Name one generation's files without consulting or changing the filesystem.
    /// Different generations must never share evidence, even if old cleanup failed.
    pub(crate) fn for_launch(state_dir: &Path, id: &str, generation: i64) -> Self {
        Self::from_spec_path(
            &state_dir
                .join("launch")
                .join(format!("{id}.{generation}.json")),
        )
    }

    /// Derive sibling evidence paths even when the supplied spec cannot be read.
    /// Internal shim invocations can use relative or malformed spec paths; failure
    /// reporting must not depend on parsing either their filename or JSON content.
    pub(crate) fn from_spec_path(spec: &Path) -> Self {
        Self {
            spec: spec.to_path_buf(),
            status: spec.with_extension("status"),
            waypoint: spec.with_extension("waypoint"),
            handoff: spec.with_extension("handoff"),
            host: spec.with_extension("host"),
            owns_host: true,
            profile_record: spec.with_extension(PROFILE_RECORD_EXTENSION),
        }
    }

    /// The credential-bearing input that the shim consumes before parsing.
    pub(crate) fn spec(&self) -> &Path {
        &self.spec
    }

    /// Durable failure evidence, addressable without decoding the spec.
    pub(crate) fn status(&self) -> &Path {
        &self.status
    }

    /// Generation-local proof that shell startup reached the scope wrapper.
    pub(crate) fn waypoint(&self) -> &Path {
        &self.waypoint
    }

    /// The shim creates this after every terminal-consuming preparation step.
    /// Its presence lets a supervisor count later input toward the hook warning.
    pub(crate) fn handoff(&self) -> &Path {
        &self.handoff
    }

    /// A new launch has no host record to unwind until publication succeeds.
    pub(crate) fn for_new_launch(state_dir: &Path, id: &str, generation: i64) -> Self {
        Self {
            owns_host: false,
            ..Self::for_launch(state_dir, id, generation)
        }
    }

    /// Bind cleanup to the exact name published or verified (R-RDTSP).
    pub(crate) fn with_host(self, host: PathBuf) -> Self {
        Self {
            host,
            owns_host: true,
            ..self
        }
    }

    pub(crate) fn owns_host(&self) -> bool {
        self.owns_host
    }

    /// Resolve the untagged base path before acting on an existing launch.
    pub(crate) async fn resolve_host(self, tag: Option<&str>) -> std::io::Result<Self> {
        let path = lookup_host_record(self.host(), tag).await?;
        Ok(self.with_host(path))
    }

    /// Initially the untagged base name. After publication or resolution,
    /// the actual record (R-RDTSP) specifying which socket the host was to bind and
    /// which first-stage process could still start it, recorded before that
    /// process is given the spec (`service::core::host_launch`, "The launch
    /// record"). What a later supervisor fences an interrupted create's
    /// starter by; it holds no credential.
    pub(crate) fn host(&self) -> &Path {
        &self.host
    }

    /// Where the shim records the absolute path of the [`LaunchProfile`] it
    /// wrote for this launch, before writing the file itself, so that the
    /// supervisor can unlink exactly that file once the launch is over
    /// ([`unlink_recorded_profile`]) without knowing the agent's
    /// configuration home. It holds no credential.
    ///
    /// Its lifetime differs from the shim's other evidence: settlement and the
    /// startup sweep leave it alone (the file it names lives as long as the
    /// launch's agent may), and it goes only once its file was unlinked, at a
    /// failed launch's unwind, a Restart that superseded the launch, or the
    /// session's Delete. Nothing sweeps the configuration home for files whose
    /// record was lost (R-7NVTN).
    pub(crate) fn profile_record(&self) -> &Path {
        &self.profile_record
    }

    /// Unlink only a spec whose bytes the shim has already read, before parsing.
    /// Every unlink failure remains fatal here, including absence after the read;
    /// settlement's absence-tolerant cleanup must not weaken that existing rule.
    /// The caller records the failure in the sentinel with its original context.
    fn consume_spec(&self) -> std::io::Result<()> {
        std::fs::remove_file(self.spec())
    }
}

/// Publish an empty marker in the private launch directory. An existing path
/// can be evidence from a different attempt and must never stand in for this one.
fn create_launch_marker(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::OpenOptionsExt;

    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW)
        .open(path)
        .map(drop)
}

/// Where one LAUNCH's spec file lives:
/// `<state_dir>/launch/<id>.<generation>.json`.
///
/// Keyed by session id AND launch generation (`store::StoredSession::
/// generation`), which is the naming PLAN_M3.md item 3 asked for and item
/// 9's restart is what finally needs: a session can now launch many times,
/// and the files a launch owns — this spec, its sentinel and its optional
/// scope waypoint — are evidence ABOUT ONE LAUNCH. Sharing one path across
/// launches made a stale sentinel and a fresh one indistinguishable except
/// by careful deletion, so a cleanup that failed (or a crash before it
/// ran) could paint a perfectly good relaunch as `error`. Different
/// generations are different paths, so that misattribution is not a race
/// to win but a state that cannot be constructed.
///
/// Generation 0 is a session's original launch, which is also what every
/// row predating the generation column carries after the schema migration
/// — so a session created by an older build finds its files exactly where
/// this build looks for them.
///
/// `service.rs`'s launch path and the sentinel reader both call this SAME
/// function, so the two sides can never compute diverging paths for the
/// same launch.
pub fn spec_path_for_launch(state_dir: &Path, id: &str, generation: i64) -> PathBuf {
    LaunchArtifacts::for_launch(state_dir, id, generation).spec
}

/// Which of a session's terminals a launch-directory artifact belongs to,
/// as [`parse_launch_file_name`] reads it from the file's name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaunchFileOf<'a> {
    /// One launch of the session's agent, by its launch generation
    /// (`store::StoredSession::generation`): every artifact the launch path
    /// writes (spec, sentinel, waypoint, handoff, the session hold's marks and a host
    /// launch's record).
    Launch(i64),
    /// One of the session's terminal tabs that runs in a terminal host, by
    /// its tab id. The record (R-WBJ5C, [`tab_host_record_path`]) is
    /// the only artifact a tab has.
    Tab(&'a str),
}

/// The stem prefix that tells a tab's record (R-WBJ5C) from a launch's (R-RDTSP).
/// A generation is a number, so it never starts with it.
const TAB_RECORD_PREFIX: &str = "tab-";

/// The untagged base name for a terminal tab's launch record (R-WBJ5C).
/// Pass it to [`publish_host_record`] or [`lookup_host_record`].
///
/// The record is the agent launch's record (`service::core::host_launch`,
/// "The launch record") under a name of its own: a tab has no launch
/// generation, and its id is what identifies it. It is written before the
/// tab host's first stage is given its spec. The same listing
/// lets Delete find agent and tab hosts that no runtime holds, and a
/// restarted supervisor finds each tab host's socket again
/// (`service::core::host_tabs`). Tab ids are UUIDs the supervisor mints, so
/// they hold no `.`, which [`parse_launch_file_name`] splits on.
pub(crate) fn tab_host_record_path(state_dir: &Path, id: &str, tab_id: &str) -> PathBuf {
    state_dir
        .join("launch")
        .join(format!("{id}.{TAB_RECORD_PREFIX}{tab_id}.host"))
}

/// Split a launch artifact NAME back into the session id and the terminal
/// it belongs to ([`LaunchFileOf`]), or `None` when it is not one of ours.
///
/// Recognizes the `.json` spec, `.status` sentinel, `.waypoint` and `.handoff` derived
/// from [`spec_path_for_launch`], and the session hold's marks below. Sweeps
/// and Delete use that ownership before removing anything. A session id is a UUID and
/// contains no `.`, so splitting off the owner after removing any boot
/// tag is unambiguous. Anything that does not parse is left alone rather than
/// guessed at, since an unrecognized file in this directory is not this
/// code's to delete.
///
/// Besides these shim artifacts, a
/// launch in the Mac app's version layout leaves two marks with the same stem
/// (`crate::session_hold`'s `.held` and `.launched`), and a launch in a
/// terminal host its host record (`.host`, [`LaunchArtifacts::host`]), so
/// every sweep and delete that enumerates this directory removes them with
/// their launch. A terminal tab in a host leaves only its host record, named
/// by its tab id rather than a generation ([`tab_host_record_path`]); the
/// tab form is recognized for `.host` alone, since nothing else is ever
/// written for a tab. A launch's profile record (`.codex-profile`,
/// [`LaunchArtifacts::profile_record`]) is recognized too, so that Delete
/// enumerates it; every caller that removes a recognized file must unlink the
/// file it names first, and the startup sweep keeps it.
pub fn parse_launch_file_name(name: &str) -> Option<(&str, LaunchFileOf<'_>)> {
    parse_launch_artifact(name).map(|(id, owner, _)| (id, owner))
}

/// Only a name recognized by the ownership parser can prove a record
/// belongs to another boot, even if the file itself is unreadable.
pub(crate) fn record_boot_tag(name: &str) -> Option<&str> {
    parse_launch_artifact(name)?.2
}

/// Only host records carry a boot tag (R-RDTSP, R-WBJ5C).
fn parse_launch_artifact(name: &str) -> Option<(&str, LaunchFileOf<'_>, Option<&str>)> {
    let (rest, extension) = name.rsplit_once('.')?;
    if !matches!(
        extension,
        "json"
            | "status"
            | "waypoint"
            | "handoff"
            | "held"
            | "launched"
            | "host"
            | PROFILE_RECORD_EXTENSION
    ) {
        return None;
    }
    let (rest, tag) = match rest.rsplit_once(".boot-") {
        Some((stem, tag))
            if extension == "host"
                && tag.len() == 32
                && tag
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) =>
        {
            (stem, Some(tag))
        }
        Some(_) => return None,
        None => (rest, None),
    };
    let (id, owner) = rest.rsplit_once('.')?;
    if id.is_empty() || id.contains('.') {
        return None;
    }
    match owner.strip_prefix(TAB_RECORD_PREFIX) {
        Some(tab_id) if extension == "host" && !tab_id.is_empty() => {
            Some((id, LaunchFileOf::Tab(tab_id), tag))
        }
        Some(_) => None,
        None => Some((id, LaunchFileOf::Launch(owner.parse().ok()?), tag)),
    }
}

/// Keep arbitrary boot ids out of paths and preserve the tag even if
/// the record's contents are lost (R-CKFZJ).
pub(crate) fn boot_tag(boot_id: &str) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(boot_id)[..16]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Hosts without a readable boot id still publish the untagged form.
pub(crate) fn host_record_path(base: &Path, tag: Option<&str>) -> PathBuf {
    match tag {
        Some(tag) => base.with_extension(format!("boot-{tag}.host")),
        None => base.to_owned(),
    }
}

/// A dangling symlink is unresolved evidence. Following it would turn it
/// into a false absence and allow fallback to a different record.
async fn record_exists(path: &Path) -> std::io::Result<bool> {
    use std::io::{Error, ErrorKind};
    match tokio::fs::symlink_metadata(path).await {
        Ok(meta) if meta.is_file() => Ok(true),
        // Unlike an unreadable file, a directory would survive even a
        // force-delete. Let Close explain that before suggesting Delete.
        Ok(meta) if meta.is_dir() => Err(Error::new(
            ErrorKind::IsADirectory,
            format!("{} is a folder", path.display()),
        )),
        Ok(_) => Err(Error::new(
            ErrorKind::InvalidData,
            format!("{} is not a regular file", path.display()),
        )),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

/// Prefer this boot's record, falling back to the legacy name only on
/// absence. Return the base path for a missing record so callers keep
/// their usual handling of a missing file. Without a boot id we cannot
/// choose between two records, even if one looks readable.
pub(crate) async fn lookup_host_record(base: &Path, tag: Option<&str>) -> std::io::Result<PathBuf> {
    use std::io::{Error, ErrorKind};
    if tag.is_some() {
        let current = host_record_path(base, tag);
        if record_exists(&current).await? {
            return Ok(current);
        }
        record_exists(base).await?;
        return Ok(base.to_owned());
    }
    let mut entries = match tokio::fs::read_dir(base.parent().expect("launch directory")).await {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(base.to_owned()),
        Err(error) => return Err(error),
    };
    let mut found = None;
    while let Some(entry) = entries.next_entry().await? {
        let name = entry.file_name();
        let tag = name.to_str().and_then(record_boot_tag);
        if host_record_path(base, tag).file_name() == Some(name.as_os_str())
            && found.replace(entry.path()).is_some()
        {
            return Err(Error::new(
                ErrorKind::InvalidData,
                format!("multiple saved launch records for {}", base.display()),
            ));
        }
    }
    let path = found.unwrap_or_else(|| base.to_owned());
    record_exists(&path).await?;
    Ok(path)
}

/// A directory sync can fail after publication. Unwind only our own
/// link. On a collision the file belongs to another attempt.
pub(crate) async fn publish_launch_file(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    finish_publication(path, crate::write_durable_private_file(path, bytes).await).await
}

/// Keep the cleanup decision independent of the writer so a test can
/// supply a failed directory sync after a real link.
async fn finish_publication(path: &Path, result: std::io::Result<()>) -> std::io::Result<()> {
    if let Err(error) = result {
        if crate::files::durable_publication_failed_after_link(&error)
            && let Err(cleanup) = tokio::fs::remove_file(path).await
            && cleanup.kind() != std::io::ErrorKind::NotFound
        {
            return Err(std::io::Error::other(format!(
                "{error}, removing {} failed: {cleanup}",
                path.display()
            )));
        }
        return Err(error);
    }
    Ok(())
}

/// The link protects only the exact destination. Under the supervisor's
/// exclusive launch ownership, check for a previous attempt under another
/// name too, including records left by older versions.
pub(crate) async fn publish_host_record(
    base: &Path,
    tag: Option<&str>,
    bytes: &[u8],
) -> std::io::Result<PathBuf> {
    use std::io::{Error, ErrorKind};
    let existing = lookup_host_record(base, tag).await?;
    if record_exists(&existing).await? {
        return Err(Error::new(
            ErrorKind::AlreadyExists,
            format!("{} already exists", existing.display()),
        ));
    }
    let path = host_record_path(base, tag);
    publish_launch_file(&path, bytes).await?;
    Ok(path)
}

/// Read one LAUNCH's exec-failure sentinel, if one exists.
///
/// `generation` names the launch (see [`spec_path_for_launch`]): a caller
/// passes the generation of the run it is classifying, so a sentinel left
/// by an earlier launch is not merely ignored but unreachable.
///
/// `Ok(None)` is the ordinary case: no launch failure is known for this
/// session, which covers both "never failed" and "the shim has not run
/// yet" — this function draws no distinction between them, exactly like
/// [`LaunchSpec::status_file`]'s own docs on presence-vs-absence.
///
/// A read failure that is NOT "the file does not exist" — a permission
/// error, the path naming a directory instead of a file, content that
/// fails to decode as UTF-8, or content that decodes but is empty or pure
/// whitespace — is returned as `Err` rather than folded into `Ok(None)`.
/// This is deliberate, not over-caution: the sentinel is written through
/// [`crate::files::write_durable_sync`], the durability-bearing tier
/// (`crate::files` module docs), whose entire contract is that a reader
/// only ever observes complete old content, complete new content, or
/// nothing at all — and [`record_launch_failure`] never writes an empty
/// report (every call site passes a real, non-empty message). A torn,
/// corrupt, or empty sentinel is therefore a state this tier is supposed
/// to make impossible, so encountering one means that promise has been
/// violated somewhere beneath this function (a hand-edited state dir, a
/// corrupted filesystem, a filesystem that lied about `fsync`) — exactly
/// the class of anomaly this crate treats loudly elsewhere
/// (`LastOutcome::from_columns`'s refusal to guess at a corrupt row is the
/// same instinct applied to SQLite instead of a plain file). Silently
/// treating any of these as "no sentinel" would let a launch that truly
/// failed read back as a plain, wrong `Exited` — precisely the conversion
/// PLAN_M3.md item 5 forbids.
pub fn read_launch_sentinel(
    state_dir: &Path,
    id: &str,
    generation: i64,
) -> anyhow::Result<Option<String>> {
    let artifacts = LaunchArtifacts::for_launch(state_dir, id, generation);
    let status_path = artifacts.status();
    match std::fs::read(status_path) {
        Ok(bytes) => {
            let content = String::from_utf8(bytes).with_context(|| {
                format!(
                    "launch sentinel at {} is not valid UTF-8; the durability-bearing write \
                     tier should make a torn or corrupt sentinel impossible, so this means \
                     something has gone wrong beneath that promise",
                    status_path.display()
                )
            })?;
            if content.trim().is_empty() {
                anyhow::bail!(
                    "launch sentinel at {} is empty or pure whitespace; the shim never writes \
                     an empty report, so this is corrupt state, not evidence of anything",
                    status_path.display()
                );
            }
            Ok(Some(content))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(anyhow::Error::from(e).context(format!(
            "reading launch sentinel at {} (durability-bearing tier; expected to fail only by \
             absence)",
            status_path.display()
        ))),
    }
}

/// Deterministically derive a launch's SENTINEL path from its SPEC path —
/// pure, requiring no JSON parsing — so the shim can still report a
/// launch failure when the spec itself cannot be read, or turns out to
/// be malformed, unreadable, or empty. Without this, those failure modes
/// have no known status-file path to write to at all (the path only
/// lives INSIDE the parsed JSON), and silently degrade to a plain
/// "exited" classification later — exactly the conversion PLAN_M3.md item
/// 5 forbids. `service.rs`'s `create_session` derives this SAME path the
/// same way when it first writes the spec, so the two sides always agree
/// without the spec's own payload needing to restate it.
pub fn status_path_for_spec(spec_path: &Path) -> PathBuf {
    LaunchArtifacts::from_spec_path(spec_path).status
}

/// The generation-specific proof that shell startup reached Farhelm's wrapper step.
/// It shares the spec's private launch directory and naming, so an older launch
/// cannot supply evidence about a newer one. The empty file carries no terminal text.
pub fn waypoint_path_for_spec(spec_path: &Path) -> PathBuf {
    LaunchArtifacts::from_spec_path(spec_path).waypoint
}

/// Which program Farhelm tried to start. The same missing file means
/// different things before shell startup and after the shell has set PATH.
pub(crate) enum ExecStep {
    Program,
    /// A preparation child whose spawn also has to enter a directory.
    InDirectory,
    HomeProbe,
    ScopeWrapper,
    LoginShell,
}

/// The complete launch error, suitable for the terminal and the sentinel.
/// Only the program belongs here. Arguments can contain a prompt, a whole
/// shell command or the user's post-clone script.
pub(crate) fn format_exec_failure(
    step: ExecStep,
    program: &std::ffi::OsStr,
    error: &std::io::Error,
) -> String {
    let program = farhelm_proto::text::escaped(&program.to_string_lossy());
    match step {
        ExecStep::ScopeWrapper => {
            return format!("Farhelm could not run the scope wrapper “{program}”. {error}.");
        }
        ExecStep::LoginShell => {
            return format!("Farhelm could not start the login shell “{program}”. {error}.");
        }
        ExecStep::Program | ExecStep::InDirectory | ExecStep::HomeProbe => {}
    }

    // ENOENT can mean a missing program, #! interpreter or loader. With
    // current_dir (ready-checkout Git and post-clone commands) the directory
    // can also have disappeared before spawn. EACCES can mean a directory
    // denied access or a noexec mount, so suggest checking the execute bit
    // without claiming to know it's missing.
    let lead = format!("Farhelm could not run “{program}”.");
    let advice = match error.kind() {
        std::io::ErrorKind::NotFound => {
            let missing = if matches!(step, ExecStep::InDirectory) {
                "The program, an interpreter it needs, or the working folder was not found."
            } else {
                "The program or an interpreter it needs was not found."
            };
            let check = if program.contains('/') {
                "Check the path and, for a script, the interpreter named on its first line."
            } else {
                "Install it on this host or make sure your login shell puts it on PATH. \
                 Shell aliases and functions aren't used. Check any interpreter the program needs."
            };
            format!("{missing} {check}")
        }
        std::io::ErrorKind::PermissionDenied => {
            "Permission was denied. Check that the file is executable.".to_owned()
        }
        _ => return format!("{lead} {error}."),
    };
    match step {
        ExecStep::HomeProbe => format!("{lead} {error}. {advice}"),
        ExecStep::InDirectory => {
            format!("{lead} {advice} Also check that the working folder is accessible. {error}.")
        }
        _ => format!("{lead} {advice} {error}."),
    }
}

/// Mark successful shell handoff, then replace this process with the scope wrapper.
/// The wrapper receives the ordinary shim argv appended verbatim. Nothing is printed
/// before exec, no environment is changed, and the spec remains for the shim to consume.
/// Every failure records the ordinary sentinel; a failed wrapper exec names its errno.
/// On success this never returns. Like the shim, its caller must exit after failure.
pub fn exec_wrapped_launch(
    spec_path: &Path,
    farhelm_exe: &Path,
    wrapper: &[std::ffi::OsString],
) -> anyhow::Error {
    use std::os::unix::process::CommandExt;

    let artifacts = LaunchArtifacts::from_spec_path(spec_path);
    let status_path = artifacts.status();
    let Some((program, arguments)) = wrapper.split_first() else {
        return anyhow::anyhow!(record_launch_failure(
            status_path,
            "scope wrapper has empty argv".to_string(),
            &crate::files::RealFs,
        ));
    };
    let waypoint = artifacts.waypoint();
    if let Err(error) = create_launch_marker(waypoint) {
        let report = record_launch_failure(
            status_path,
            format!("creating scope waypoint {}: {error}", waypoint.display()),
            &crate::files::RealFs,
        );
        return anyhow::Error::from(error).context(report);
    }
    let error = std::process::Command::new(program)
        .args(arguments)
        .arg(farhelm_exe)
        .args(["internal", "launch"])
        .arg(spec_path)
        .exec();
    let report = record_launch_failure(
        status_path,
        format_exec_failure(ExecStep::ScopeWrapper, program, &error),
        &crate::files::RealFs,
    );
    anyhow::Error::from(error).context(report)
}

/// The shim body: exec the spec's argv, recording failure to the status
/// file first. Lives here (not in the bin crate) so it is unit-testable;
/// `farhelm internal launch` is a thin caller. On success this function
/// never returns. Delegates to [`exec_launch_spec_with_seam`] with the
/// real filesystem; see that function for the actual logic.
pub fn exec_launch_spec(spec_path: &Path) -> anyhow::Error {
    exec_launch_spec_with_seam(spec_path, &crate::files::RealFs)
}

/// [`exec_launch_spec`]'s real body, parameterized over the write-
/// atomicity seam so a test can inject a failure into the sentinel write
/// itself while driving the ACTUAL production shim logic — not a
/// synthetic call directly into `crate::files` that merely resembles it
/// (PLAN_M3.md item 5's seam requirement: every tier-owed window driven
/// through each real call site).
///
/// EVERY early-return path here writes a sentinel via
/// [`status_path_for_spec`]'s derived path, not just the exec-failure one
/// at the bottom: a spec that cannot even be read, or that parses into
/// garbage, or whose argv is empty, must classify as error exactly as
/// surely as a real exec failure does. Before this, those paths returned
/// bare, unrecorded errors — invisible to any classifier that only ever
/// looks for a sentinel file.
pub fn exec_launch_spec_with_seam(
    spec_path: &Path,
    seam: &dyn crate::files::FaultSeam,
) -> anyhow::Error {
    use std::os::unix::process::CommandExt;

    let artifacts = LaunchArtifacts::from_spec_path(spec_path);
    let status_path = artifacts.status();

    let bytes = match std::fs::read(artifacts.spec()) {
        Ok(bytes) => bytes,
        Err(e) => {
            let report = record_launch_failure(
                status_path,
                format!("launch spec unreadable at {}: {e}", spec_path.display()),
                seam,
            );
            return anyhow::Error::from(e).context(report);
        }
    };
    // Unlink the moment the bytes are in hand — before parsing, not just
    // before exec: the spec holds the agent's full command line, which
    // users do put credentials into, and an early return on a malformed
    // spec must not leave it on disk. Sibling evidence belongs to settlement,
    // so consuming the input must not clear the sentinel or wrapper waypoint.
    if let Err(e) = artifacts.consume_spec() {
        let report = record_launch_failure(
            status_path,
            format!("removing launch spec {}: {e}", spec_path.display()),
            seam,
        );
        return anyhow::Error::from(e).context(report);
    }
    let spec: LaunchSpec = match serde_json::from_slice(&bytes) {
        Ok(spec) => spec,
        Err(e) => {
            let report = record_launch_failure(
                status_path,
                format!("launch spec at {} is malformed: {e}", spec_path.display()),
                seam,
            );
            return anyhow::Error::from(e).context(report);
        }
    };
    // Deserializing an old spec must not erase its isolation intent and turn
    // the same argv into an ordinary launch on the outside host.
    if spec.container.is_some() {
        let report =
            record_launch_failure(status_path, crate::container::RETIRED_MESSAGE.into(), seam);
        return anyhow::anyhow!(report);
    }
    if spec.argv.is_empty() {
        let report =
            record_launch_failure(status_path, "launch spec has empty argv".to_string(), seam);
        return anyhow::anyhow!(report);
    }
    debug_assert_eq!(
        spec.status_file, status_path,
        "a spec's own status_file field must always match what status_path_for_spec derives \
         from its own path — service.rs's create_session and this derivation must never \
         disagree, or the exec-failure path below would write to the wrong place"
    );
    // A directly integrated agent's protocol pipes are taken before
    // anything else runs, so nothing but the agent inherits them
    // (`take_protocol_stdio`).
    let protocol_stdio = if spec.protocol_stdio {
        match take_protocol_stdio() {
            Ok(pipes) => Some(pipes),
            Err(error) => {
                let report = record_launch_failure(status_path, format!("{error:#}"), seam);
                return error.context(report);
            }
        }
    } else {
        None
    };
    // Checkout preparation (session-terminal clone + post-clone hook),
    // when this launch carries one. Preparation records the failure in
    // the sentinel. Return the same error so main prints it once and leaves
    // the terminal and any partial checkout available for inspection.
    if let Some(preparation) = &spec.preparation
        && let Err(e) = run_checkout_preparation(&spec, preparation, status_path, seam)
    {
        return e;
    }
    // This disposable shim enters the directory itself and reports a failed
    // chdir separately from failed exec. Keep both evidence paths anchored
    // across that chdir, even for a relative internal spec.
    let artifacts = match std::path::absolute(artifacts.spec()) {
        Ok(path) => LaunchArtifacts::from_spec_path(&path),
        Err(error) => {
            let report = record_launch_failure(
                status_path,
                format!("resolving launch failure path: {error}"),
                seam,
            );
            return anyhow::Error::from(error).context(report);
        }
    };
    let status_path = artifacts.status();
    if let Some(directory) = &spec.working_directory
        && let Err(error) = enter_session_directory(directory)
    {
        let report = record_launch_failure(status_path, format!("{error:#}"), seam);
        return error.context(report);
    }
    if spec.require_grok_build
        && let Err(error) = check_shim_grok_version(&spec)
    {
        let report = record_launch_failure(status_path, error.to_string(), seam);
        return anyhow::anyhow!(report);
    }
    if spec.claude_workspace_trust {
        // Claude's config selection depends on the login shell environment
        // and its project key must name the final directory.
        apply_claude_workspace_trust(Path::new("."), |trust_record| {
            if let Some(preparation) = &spec.preparation {
                record_preparation_trust(
                    preparation,
                    trust_record,
                    |record| &mut record.claude_trust,
                    seam,
                )?;
            }
            Ok(())
        });
    }
    if spec.records_grok_trust
        && let Some(preparation) = &spec.preparation
        && let Err(error) = crate::agent_kind::grok::trust::expected(Path::new(&preparation.cwd))
            .and_then(|expected| {
                record_preparation_trust(
                    preparation,
                    &expected,
                    |record| &mut record.grok_trust,
                    seam,
                )
            })
    {
        // Grok still gets its option: the user chose the trust, and only its removal is best effort (R-7WKQ4).
        eprintln!(
            "Farhelm won't be able to remove Grok's folder trust when this checkout moves to the trash. ({error:#})"
        );
    }
    // After the directory entry and the trust edit, so a relative home
    // resolves against the directory the agent starts in, and right before
    // exec, so a refusal above leaves no file behind. Unlike the trust edit,
    // a profile the launch's arguments name is not optional: the agent would
    // run without its hooks or endpoint, so every failure to write it is a
    // launch error. The home probe runs here too, in the directory and
    // environment the agent is about to get, and a probe that gets no answer
    // is a launch error as well: without it the file's place is a guess.
    let written_profile = match &spec.profile {
        Some(profile) => {
            match write_launch_profile(&spec, profile, artifacts.profile_record(), seam) {
                Ok(path) => Some(path),
                Err(error) => {
                    let report = record_launch_failure(status_path, format!("{error:#}"), seam);
                    return error.context(report);
                }
            }
        }
        None => None,
    };
    // A launch that fails from here on never runs the agent that would read
    // the profile, so the shim takes its own file back. Best effort: the
    // supervisor's unwind retries from the record.
    let discard_profile = || {
        if let Some(path) = &written_profile {
            match unlink_profile_file(path) {
                Ok(true) => {}
                Ok(false) => tracing::warn!(path = %path.display(),
                    "the failed launch's profile is no longer a regular file; left in place"),
                Err(error) => {
                    tracing::warn!(%error, "could not remove the failed launch's profile")
                }
            }
        }
    };

    // No synthetic screen is written to the terminal before `exec`. The shim once
    // painted a "preamble" here — the previous run's captured last screen,
    // handed over by a restart — and R-YHMHC now forbids exactly that: a
    // frame with no process behind it looks live, accepts typing, and is
    // overwritten when the real program draws. The agent's own first byte
    // is the first thing the relaunched terminal shows.
    //
    // `exec` only returns on failure. `Command::env` adds to (never clears)
    // the shim's own inherited environment, so this joins the rc-file
    // variables the login shell already sourced rather than replacing
    // them — R-06JRG's environment contract is otherwise untouched.
    //
    // Among the things deliberately REMOVED is the opposite kind's marker
    // (see [`AGENT_ID_ENV_VAR`]): a supervisor running inside somebody's
    // Farhelm tab can carry its outer `FARHELM_TAB_ID` in the child launch
    // environment. The exec scrubs it so the agent's descendants carry
    // only this launch's ownership markers.
    let mut command = agent_command(&spec);
    if spec.restore_claude_endpoint {
        // A second read of the file could pick up a different selection.
        // If startup cleared our handoff, the ordinary token could now be
        // pointing at an unrelated server. Don't pass it on (R-8SJ0X).
        match (
            std::env::var_os(SHIM_CLAUDE_URL),
            std::env::var_os(SHIM_CLAUDE_TOKEN),
        ) {
            (Some(url), Some(token)) if !url.is_empty() => {
                command.env(CLAUDE_URL, url).env(CLAUDE_TOKEN, token);
            }
            _ => {
                command.env_remove(CLAUDE_TOKEN);
                eprintln!(
                    "Farhelm couldn't apply the selected Claude Code endpoint because your shell startup files cleared it. Starting Claude Code without ANTHROPIC_AUTH_TOKEN."
                );
            }
        }
    }
    // A directly integrated agent's protocol pipes go back to it only now,
    // after everything else the launch ran (`LaunchSpec::protocol_stdio`).
    if let Some((stdout, stdin)) = protocol_stdio {
        command.stdout(stdout).stdin(stdin);
    }
    // Interactive preparation is over, so every later line in this terminal
    // is for the agent. Publish only after the directory and trust work.
    let handoff = artifacts.handoff();
    let marked_handoff = match create_launch_marker(handoff) {
        Ok(()) => true,
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            // Starting on top of an occupied path could let an earlier
            // attempt qualify input for this launch.
            discard_profile();
            let report = record_launch_failure(
                status_path,
                format!("creating launch handoff: {error}"),
                seam,
            );
            return anyhow::Error::from(error).context(report);
        }
        Err(error) => {
            // The marker is diagnostic evidence. An unwritable marker
            // leaves the warning unarmed while the agent can still start.
            tracing::warn!(%error, "could not record the launch handoff");
            false
        }
    };
    let err = command.exec();
    // Failed exec leaves no agent to accept a line. Settled-launch cleanup
    // will retry the unlink if the shim cannot remove it.
    if marked_handoff && let Err(error) = std::fs::remove_file(handoff) {
        tracing::warn!(%error, "could not clear the failed launch's handoff marker");
    }
    discard_profile();
    let report = format_exec_failure(ExecStep::Program, command.get_program(), &err);
    let report = record_launch_failure(status_path, report, seam);
    anyhow::Error::from(err).context(report)
}

// ---- Per-launch profiles ----------------------------------------------------------
//
// A launch's [`LaunchProfile`] is written by the shim into the agent's own
// configuration home and removed by the supervisor once the launch is over.
// The two sides never share the home's location: the shim learns it (from the
// agent itself when the profile says how to ask, else the login shell) and
// records the exact path it wrote in
// the launch directory ([`LaunchArtifacts::profile_record`]), and the
// supervisor unlinks only what
// a record names. The user's own configuration (Codex's `config.toml`) is
// never opened: the shim writes one file of the integration's own name and
// the supervisor removes only that file.

/// The prefix every launch profile's file name carries, whichever harness
/// composed it.
///
/// The profile lands in a directory the user owns, beside their own files,
/// and the supervisor later unlinks whatever path a record in its state
/// directory names. Requiring the prefix on both sides means a bad file name
/// from an integration, or a corrupted record, can never make the shim
/// overwrite or the supervisor remove a file that is not Farhelm's
/// (`config.toml`, say); R-T7RS3 promises a Farhelm-named file anyway.
pub(crate) const PROFILE_FILE_PREFIX: &str = "farhelm-";

/// Where the profile file of a launch without a probe goes: `<home>/<file_name>`, with
/// the home taken from the login shell's environment as the agent itself would see it.
///
/// Only a profile without a [`HomeProbe`] comes here: a launch whose program the
/// supervisor cannot know, such as a Codex custom command (R-T7RS3), or a spec a
/// development build wrote before the probe existed. A profile with a probe never
/// falls back to this; a failed probe refuses the launch ([`launch_profile_path`]).
///
/// `lookup` reads one environment variable and `cwd` is the directory the
/// shim has entered; both are inputs so tests can pin every case without
/// touching the test process's own environment.
///
/// The home is `profile.home_env` when that is set and nonempty, resolved
/// against `cwd` when relative (the agent starts in the same directory), and
/// otherwise `$HOME/<home_fallback>`, which requires an absolute `HOME`.
/// Returns the reason when it refuses. Refusals cover a home or `HOME`
/// that is not valid UTF-8 (R-039HR: converting one would write somewhere the
/// agent never looks), an unusable `HOME`, a file name that is not one plain
/// path component, and one that does not start with [`PROFILE_FILE_PREFIX`].
pub(crate) fn resolve_profile_path(
    profile: &LaunchProfile,
    lookup: impl Fn(&str) -> Option<std::ffi::OsString>,
    cwd: &Path,
) -> Result<PathBuf, String> {
    let name = profile_file_name(profile)?;
    let home = match lookup(&profile.home_env).filter(|value| !value.is_empty()) {
        Some(value) => {
            let value = value.into_string().map_err(|value| {
                format!(
                    "{} ({}) is not valid UTF-8; Farhelm supports only UTF-8 paths",
                    profile.home_env,
                    Path::new(&value).display()
                )
            })?;
            cwd.join(value)
        }
        None => {
            let home = lookup("HOME")
                .filter(|value| !value.is_empty())
                .ok_or_else(|| {
                    format!(
                        "neither {} nor HOME is set, so the launch profile has no home",
                        profile.home_env
                    )
                })?
                .into_string()
                .map_err(|value| {
                    format!(
                        "HOME ({}) is not valid UTF-8; Farhelm supports only UTF-8 paths",
                        Path::new(&value).display()
                    )
                })?;
            let home = PathBuf::from(home);
            if !home.is_absolute() {
                return Err(format!(
                    "HOME ({}) is not absolute, so the launch profile has no home",
                    home.display()
                ));
            }
            home.join(&profile.home_fallback)
        }
    };
    Ok(home.join(name))
}

/// The profile's file name, refused unless it is one plain path component
/// starting with [`PROFILE_FILE_PREFIX`], wherever its home comes from.
fn profile_file_name(profile: &LaunchProfile) -> Result<&str, String> {
    let name = profile.file_name.as_str();
    if name.is_empty() || name == "." || name == ".." || name.contains(['/', '\0']) {
        return Err(format!(
            "the launch profile's file name {name:?} is not a plain file name"
        ));
    }
    if !name.starts_with(PROFILE_FILE_PREFIX) {
        return Err(format!(
            "the launch profile's file name {name:?} does not start with {PROFILE_FILE_PREFIX:?}"
        ));
    }
    Ok(name)
}

// ---- Asking the agent for its home ------------------------------------------------
//
// A [`HomeProbe`] runs the launch's own command, with a request in place of
// the agent's arguments, so the profile lands in the home the agent will
// really read even when its command changes the home after the login shell
// (the type's docs say why that matters). The probe is a precondition with a
// hard budget: an agent that does not answer within it is not launched, and
// the launch failure sentinel says why and what to check. Falling back to
// the login shell's home instead would be right only when the command does
// not move the home, which is exactly what the shim cannot tell.

/// How long the shim waits for a home probe's answer before killing its
/// process group and refusing the launch; an answered probe's exit grace
/// never runs past it either. Codex itself answers in about a second, but
/// the probe runs through the session's wrapper, and one that starts a
/// container or fetches Codex first can take far longer. Missing the
/// deadline refuses the launch, so it is sized for those wrappers rather
/// than for Codex; what it bounds is how long a probe that will never
/// answer delays the session's error.
const HOME_PROBE_DEADLINE: Duration = Duration::from_secs(30);

/// The most stdout a home probe may print before its answer. The answer is
/// one short line, after at most a few notifications; a program printing
/// more than this is not answering the request.
const HOME_PROBE_STDOUT_CAP: usize = 64 * 1024;

/// How long a home probe that has answered gets to exit on its own once its
/// stdin closes, before its process group is killed anyway. Codex exits at
/// once at the end of its input; the grace only spares it being killed
/// while it shuts down, and caps what a wrapper that lingers can cost.
const HOME_PROBE_EXIT_GRACE: Duration = Duration::from_secs(2);

/// Why a home probe gave no usable home. Only diagnostic stderr belongs
/// here. Stdout carries protocol replies and must never reach the sentinel.
#[derive(Debug, PartialEq, Eq)]
enum HomeProbeFailure {
    /// The full refusal when a program couldn't start or the probe's exit
    /// suggests that. Configuration advice would send the user looking in
    /// the wrong place.
    NotStarted(String),
    /// A bad probe description or an error setting up or running the check.
    Failed(String),
    /// The ending and any escaped diagnostic, already stripped of credentials.
    Unanswered(String),
}

impl std::fmt::Display for HomeProbeFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HomeProbeFailure::NotStarted(error) => f.write_str(error),
            HomeProbeFailure::Failed(error) => write!(f, "running it failed: {error}"),
            HomeProbeFailure::Unanswered(reason) => f.write_str(reason),
        }
    }
}

/// The command a home probe runs: the launch's environment contract for
/// every child the shim starts ([`launch_child_command`]: PATH, session
/// markers, scrubbed authority), plus the agent's own extra environment and
/// `PWD`, exactly as [`agent_command_with_browser`] gives the agent.
///
/// What it deliberately lacks is what only the agent may hold: the session
/// token and the supervisor socket, which authorize spawns against the
/// supervisor. The probe is not the agent, and a wrapper it runs through
/// must not get a credential the user never meant it to see twice. No
/// `BROWSER` fallback either: the probe opens nothing.
fn home_probe_command(probe: &HomeProbe, spec: &LaunchSpec) -> std::process::Command {
    let mut command = launch_child_command(&probe.argv[0], spec);
    command
        .args(&probe.argv[1..])
        .envs(spec.env.iter().map(|(name, value)| (name, value)));
    if let Some(directory) = &spec.working_directory {
        command.env("PWD", directory);
    }
    command
}

/// Run `command` as `probe` describes and return the home it reports, or why
/// it reported none, within `deadline`.
///
/// `command` is [`home_probe_command`]'s in production; tests pass their own
/// deadline so a hang costs them a fraction of a second. The request goes to
/// the program's stdin, which stays open until a stdout line answers it
/// ([`run_until_answered`] says why Codex needs that) and is closed then, so
/// a program that serves until the end of its input exits on its own. The
/// program runs as its own process group, which is killed however the probe
/// ends, so nothing in that group outlives the probe, except a process of
/// another user that Farhelm may not signal, such as `sudo`; the probe ends
/// without it, a moment after the kill, and has no exit status to report
/// then. The group is not the
/// terminal's, and nothing hands it the terminal, so a wrapper can't ask for
/// input there (the integration's advice says so). The program's
/// exit status matters only without an answer. The answer line is self-identifying
/// (matching `id`, absolute path), and a program that printed one and then
/// exited unhappily still answered.
///
/// [`run_until_answered`]: crate::bounded_command::run_until_answered
async fn ask_profile_home(
    probe: &HomeProbe,
    command: std::process::Command,
    deadline: Duration,
) -> Result<PathBuf, HomeProbeFailure> {
    use crate::bounded_command::{Asked, ProbeEnd, run_until_answered};
    let mut command = tokio::process::Command::from(command);
    let mut request = probe.request.clone().into_bytes();
    request.push(b'\n');
    let deadline = tokio::time::Instant::now() + deadline;
    let asked = run_until_answered(
        &mut command,
        &request,
        deadline,
        HOME_PROBE_EXIT_GRACE,
        HOME_PROBE_STDOUT_CAP,
        |stdout| reported_home(stdout, &probe.request, &probe.home_pointer),
    )
    .await;
    match asked {
        Ok(Asked::Answered(home)) => Ok(home),
        Ok(Asked::Unanswered(end, stderr)) => {
            // A shell usually returns 127 for a missing command and 126
            // when it found the file but couldn't execute it. An unwrapped
            // script can do the same (e.g. /usr/bin/env looking for Node).
            // Either can also return those codes itself. This is a clue
            // about an unanswered probe, never a way to classify the
            // session's own exit. A descendant can keep the pipe open past
            // the deadline even when the wrapper already exited.
            let code = match &end {
                ProbeEnd::Exited(output) => output.status.code(),
                ProbeEnd::TimedOut(status) | ProbeEnd::OutputOverCap(status) => {
                    status.and_then(|status| status.code())
                }
            };
            let diagnostic = if stderr.is_empty() {
                String::new()
            } else {
                format!(", error output: {}", probe_stderr(&stderr, &command))
            };
            if let Some(code @ (126 | 127)) = code {
                let cause = if code == 127 {
                    "a command was not found"
                } else {
                    "a file could not be executed"
                };
                let agent = &probe.agent_name;
                return Err(HomeProbeFailure::NotStarted(format!(
                    "The startup check for {agent} exited with status {code}{diagnostic}. \
                     This usually means {cause}. If you use a wrapper prefix, check that it runs \
                     {agent} and passes all its arguments through. Check that {agent} is installed \
                     and on PATH and that any runtime or interpreter it needs is available."
                )));
            }
            let mut reason = match end {
                ProbeEnd::Exited(output) => format!(
                    "it exited without naming a usable folder, {}",
                    output.status
                ),
                ProbeEnd::TimedOut(status) => format!(
                    "it did not answer within {} seconds, {}",
                    HOME_PROBE_DEADLINE.as_secs(),
                    stopped_check(status)
                ),
                ProbeEnd::OutputOverCap(status) => {
                    format!("it printed too much output, {}", stopped_check(status))
                }
            };
            reason.push_str(&diagnostic);
            Err(HomeProbeFailure::Unanswered(reason))
        }
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::PermissionDenied
            ) =>
        {
            Err(HomeProbeFailure::NotStarted(format_exec_failure(
                ExecStep::HomeProbe,
                command.as_std().get_program(),
                &error,
            )))
        }
        Err(error) => Err(HomeProbeFailure::Failed(error.to_string())),
    }
}

/// How a refusal says that Farhelm ended a probe: with the program's exit
/// status, or, when the program outlived the kill, that it may still run. The
/// user has to end that one (a `sudo` that waits for a password, say), so a
/// bare "stopped" would hide something they can act on.
fn stopped_check(status: Option<std::process::ExitStatus>) -> String {
    match status {
        Some(status) => format!("so Farhelm stopped the check — {status}"),
        None => "so Farhelm stopped the check, but could not end the program, which may still be \
                 running"
            .to_owned(),
    }
}

/// Managed tokens a wrapper could echo from its environment. Include
/// the old Claude variable for snapshots written before its removal.
const PROBE_TOKEN_NAMES: [&str; 4] = [
    "GH_TOKEN",
    CLAUDE_TOKEN,
    "CLAUDE_CODE_OAUTH_TOKEN",
    crate::recipe_credentials::CODEX_ENDPOINT_TOKEN_ENV,
];

/// A probe inherits the agent's token variables. Suppress an excerpt
/// containing one of those values before cutting it for display (R-1N0VC).
/// The capture includes one token's worth of lookahead past that cut.
fn probe_stderr(bytes: &[u8], command: &tokio::process::Command) -> String {
    let text = String::from_utf8_lossy(bytes);
    for name in PROBE_TOKEN_NAMES {
        let value = command
            .as_std()
            .get_envs()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value.map(std::ffi::OsStr::to_owned))
            .unwrap_or_else(|| std::env::var_os(name));
        if let Some(token) = value.and_then(|value| value.into_string().ok())
            && !token.is_empty()
            && text.contains(&token)
        {
            return "[redacted]".into();
        }
    }
    // Cap the actual sentinel text, including the ellipsis, and never
    // cut a control character's escape in half.
    let mut shown = String::new();
    for unit in farhelm_proto::text::escaped_units(&text) {
        if shown.len() + unit.len() + '…'.len_utf8() > crate::bounded_command::PROBE_STDERR_PREFIX
        {
            shown.push('…');
            break;
        }
        shown.push_str(&unit);
    }
    shown
}

/// The home in the first line of `stdout` that answers `request`: a JSON
/// value whose `id` matches the request's (when the request has one) and
/// whose `pointer` names a nonempty absolute path with no NUL.
///
/// Lines that are not JSON, answer something else, or name a relative or
/// empty path are skipped, so log lines or notifications before the answer
/// do no harm. A relative home is refused rather than resolved: the program
/// that reported it ran in the session directory, but nothing says the
/// agent's notion of "relative" is that directory.
fn reported_home(stdout: &[u8], request: &str, pointer: &str) -> Option<PathBuf> {
    let request_id = serde_json::from_str::<serde_json::Value>(request)
        .ok()
        .and_then(|request| request.get("id").cloned());
    stdout.split(|&byte| byte == b'\n').find_map(|line| {
        let response: serde_json::Value = serde_json::from_slice(line).ok()?;
        if let Some(id) = &request_id
            && response.get("id") != Some(id)
        {
            return None;
        }
        let home = response.pointer(pointer)?.as_str()?;
        let path = Path::new(home);
        (path.is_absolute() && !home.contains('\0')).then(|| path.to_path_buf())
    })
}

/// [`ask_profile_home`] from the synchronous shim, with the production
/// deadline and command. Like [`check_shim_grok_version`], it runs on a private
/// current-thread runtime that is dropped before the shim execs.
fn shim_profile_home(probe: &HomeProbe, spec: &LaunchSpec) -> Result<PathBuf, HomeProbeFailure> {
    // A spec is data from disk; an empty argv must not reach the indexing in
    // `home_probe_command`.
    if probe.argv.is_empty() {
        return Err(HomeProbeFailure::Failed("the check has no program".into()));
    }
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| HomeProbeFailure::Failed(error.to_string()))?;
    runtime.block_on(ask_profile_home(
        probe,
        home_probe_command(probe, spec),
        HOME_PROBE_DEADLINE,
    ))
}

/// The whole error the session shows. R-JNRYZ says which failures get
/// the integration's advice and which already have their own remedy.
fn home_probe_refusal(probe: &HomeProbe, failure: &HomeProbeFailure) -> String {
    if let HomeProbeFailure::NotStarted(refusal) = failure {
        return refusal.clone();
    }
    let agent = &probe.agent_name;
    let refusal = format!(
        "Farhelm could not ask {agent} where its configuration folder is ({failure}). \
         Farhelm did not start {agent}."
    );
    match probe.advice.trim() {
        "" => refusal,
        advice => format!("{refusal} {advice}"),
    }
}

/// Where this launch's profile goes: the home the agent reports when the
/// profile carries a [`HomeProbe`], else the login shell's home
/// ([`resolve_profile_path`]).
///
/// A probe that gets no usable answer refuses the launch with
/// [`home_probe_refusal`] and never falls back to the login shell's home
/// (the probe's docs say why). A probed home is used as given (it is
/// absolute UTF-8 by construction, being a JSON string); whether it can be
/// written is [`publish_launch_profile`]'s question, and a failure there is
/// a launch error like any other.
///
/// Every refusal happens before [`publish_launch_profile`] records or writes
/// anything, so a refused launch leaves no profile and no record for the
/// supervisor's cleanup to follow.
fn launch_profile_path(
    spec: &LaunchSpec,
    profile: &LaunchProfile,
    cwd: &Path,
) -> anyhow::Result<PathBuf> {
    let unusable =
        |reason: String| anyhow::anyhow!("Farhelm could not write this launch's profile: {reason}");
    let Some(probe) = &profile.home_probe else {
        return resolve_profile_path(profile, |name| std::env::var_os(name), cwd).map_err(unusable);
    };
    let name = profile_file_name(profile).map_err(unusable)?;
    shim_profile_home(probe, spec)
        .map(|home| home.join(name))
        .map_err(|failure| anyhow::anyhow!(home_probe_refusal(probe, &failure)))
}

/// Write `profile` for this launch and return the path written.
///
/// The home comes from [`launch_profile_path`]: the agent's answer to the
/// profile's probe, or, for a profile without one, the login shell's
/// environment. Its refusals (a failed probe among them) come back as they
/// are, since they already say what went wrong in the user's terms.
///
/// The record at `record` is written first, so that whatever happens to the
/// profile write a later cleanup knows which file to look for; a launch whose
/// record cannot be written is refused rather than leaving a file nothing will
/// ever remove. The profile itself is a 0600 file staged beside its
/// destination and renamed over it (`files::overwrite_private_file_sync`),
/// so a reader sees the whole old file or the whole new one and the write
/// never follows a symlink. Anything at the destination that is not a
/// regular file (a symlink, a directory) is refused instead of replaced: the
/// name is Farhelm's, and something else holding it is not Farhelm's to
/// remove. The home is created (0700) when missing.
fn write_launch_profile(
    spec: &LaunchSpec,
    profile: &LaunchProfile,
    record: &Path,
    seam: &dyn crate::files::FaultSeam,
) -> anyhow::Result<PathBuf> {
    let cwd = std::env::current_dir().context("reading the session directory")?;
    let path = launch_profile_path(spec, profile, &cwd)?;
    publish_launch_profile(profile, &path, record, seam).with_context(|| {
        format!(
            "Farhelm could not write this launch's profile {}",
            path.display()
        )
    })?;
    Ok(path)
}

/// The I/O half of [`write_launch_profile`], for an already resolved `path`.
fn publish_launch_profile(
    profile: &LaunchProfile,
    path: &Path,
    record: &Path,
    seam: &dyn crate::files::FaultSeam,
) -> anyhow::Result<()> {
    use std::os::unix::fs::DirBuilderExt;

    let text = path
        .to_str()
        .context("the profile path is not valid UTF-8")?;
    let home = path.parent().context("the profile path has no directory")?;
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home)
        .with_context(|| format!("creating {}", home.display()))?;
    match std::fs::symlink_metadata(path) {
        Ok(metadata) if !metadata.file_type().is_file() => {
            anyhow::bail!("something other than a regular file is already there")
        }
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(anyhow::Error::from(error).context("checking what is there")),
    }
    crate::files::overwrite_private_file_sync(record, text.as_bytes(), seam)
        .with_context(|| format!("recording it at {}", record.display()))?;
    crate::files::overwrite_private_file_sync(path, profile.contents.as_bytes(), seam)
        .context("writing it")?;
    Ok(())
}

/// Unlink a launch profile file, only if it is a regular file.
///
/// `Ok(true)` means no file is left: it was unlinked, or was already absent.
/// `Ok(false)` means something other than a regular file (a symlink, a
/// directory) holds the path and was left alone: the name was Farhelm's, but
/// whatever replaced the file is not. Used by the shim for its own failed
/// launch and by [`unlink_recorded_profile`].
pub(crate) fn unlink_profile_file(path: &Path) -> std::io::Result<bool> {
    match std::fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_file() => match std::fs::remove_file(path) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error),
            _ => Ok(true),
        },
        Ok(_) => Ok(false),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(true),
        Err(error) => Err(error),
    }
}

/// Unlink the profile file a launch's record names, leaving the record.
///
/// `Ok` means nothing more can be done for that file, so the caller may
/// remove the record: the record or the file is already gone, the file was
/// unlinked, or what the record names cannot be acted on (a record that is not
/// an absolute UTF-8 path, a file name without [`PROFILE_FILE_PREFIX`], or
/// something other than a regular file at the path), which is logged and
/// left. `Err` is an I/O failure a later attempt may get past, so the caller
/// keeps the record for it.
///
/// Blocking; the supervisor calls it on the blocking pool.
pub(crate) fn unlink_recorded_profile(record: &Path) -> Result<(), String> {
    let bytes = match std::fs::read(record) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("reading {}: {error}", record.display())),
    };
    let target = match String::from_utf8(bytes) {
        Ok(text) if Path::new(&text).is_absolute() => PathBuf::from(text),
        _ => {
            tracing::warn!(record = %record.display(),
                "a launch profile record names no absolute path; nothing to remove");
            return Ok(());
        }
    };
    // The shim only ever writes a prefixed name, so a record naming anything
    // else was not written by it, and the file is not Farhelm's to remove.
    if !target
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with(PROFILE_FILE_PREFIX))
    {
        tracing::warn!(record = %record.display(), path = %target.display(),
            "a launch profile record names a file that is not Farhelm's; leaving it");
        return Ok(());
    }
    match unlink_profile_file(&target) {
        Ok(true) => Ok(()),
        Ok(false) => {
            tracing::warn!(path = %target.display(),
                "leaving a launch profile path that is no longer a regular file");
            Ok(())
        }
        Err(error) => Err(format!("removing {}: {error}", target.display())),
    }
}

// ---- Grok Build version at Restart and at exec ------------------------------------

/// Version checking requires the program to be the helm's own choice.
/// A command declaration gives the same integrations but makes no promise
/// about what running its first word alone would do.
pub(crate) fn requires_grok_build(selection: Option<&farhelm_proto::LaunchSelection>) -> bool {
    selection
        .is_some_and(|s| s.harness.requires_unified_version_check() && s.wrapper_prefix.is_none())
}

/// The refusal when the version could not be established, at Restart and in
/// the launch shim. Setup failures and timeouts say so separately
/// ([`GrokCheckFailure`]): upgrading Grok would not help there. Keep arbitrary
/// shell output and arguments out of the Restart reply and the launch failure
/// sentinel.
pub(crate) const GROK_BUILD_REQUIRED: &str = "Farhelm couldn't verify Grok Build 2.x. Check `grok --version` on this host. \
     To upgrade from 1.x, run `grok update --channel unified`.";

/// Only the leading version identifies the program. The unified CLI
/// also prints the version on the public channel, which may still be 1.x.
fn check_grok_output(output: &[u8]) -> Result<(), GrokCheckFailure> {
    use GrokCheckFailure::Unverified;
    let line = std::str::from_utf8(output).map_err(|_| Unverified)?.trim();
    if line.contains(['\r', '\n']) {
        return Err(Unverified);
    }
    let version = line
        .strip_prefix("grok ")
        .unwrap_or(line)
        .split_ascii_whitespace()
        .next()
        .ok_or(Unverified)?;
    let mut parts = version.split('.');
    let major = parts.next().ok_or(Unverified)?;
    let number = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    if !number(major) || !parts.next().is_some_and(number) {
        return Err(Unverified);
    }
    if major == "2" {
        return if parts.next().is_some_and(number) && parts.next().is_none() {
            Ok(())
        } else {
            Err(Unverified)
        };
    }
    // Only a bounded numeric token may leave the probe. In particular,
    // never copy a wrapper's diagnostic or an alternate channel's version.
    if version.len() > 32 || !parts.all(number) {
        return Err(Unverified);
    }
    Err(GrokCheckFailure::Unsupported {
        version: version.to_owned(),
        advice: if major == "1" {
            " To upgrade from 1.x, run `grok update --channel unified`."
        } else {
            ""
        },
    })
}

/// The shim's version check. No shell starts here, so one deadline bounds the
/// program and the end of its output together, and one size limit covers all
/// it prints. A successful prefix followed by a hang or an error proves
/// nothing.
async fn check_grok_command(command: std::process::Command) -> Result<(), GrokCheckFailure> {
    use crate::bounded_command::{Ended, GroupChild, OutputCaps};
    let limit = Duration::from_secs(5);
    let deadline = tokio::time::Instant::now() + limit;
    let caps = OutputCaps {
        stdout: 4096,
        stderr: None,
    };
    let mut command = tokio::process::Command::from(command);
    // Only a spawn failure can tell us the executable was missing.
    // A later I/O failure while collecting the output cannot.
    let mut child = GroupChild::spawn(&mut command, caps).map_err(|error| {
        GrokCheckFailure::NotStarted(format_exec_failure(
            ExecStep::Program,
            command.as_std().get_program(),
            &error,
        ))
    })?;
    match child.finish(deadline, caps).await {
        Ok(Ended::Exited(output)) if output.status.success() => check_grok_output(&output.stdout),
        Ok(Ended::Exited(output)) => Err(GrokCheckFailure::Exit(output.status)),
        Ok(Ended::TimedOut) => Err(GrokCheckFailure::VersionTimedOut(limit)),
        Ok(Ended::OutputOverCap) | Err(_) => Err(GrokCheckFailure::Unverified),
    }
}

/// How long Restart's version check may take. The app waits at most 20 seconds
/// for a Restart (R-JEEEJ), and a refusal that comes later reads as a host that
/// did not answer, so the two times together stay well below that.
pub(crate) const GROK_RESTART_LIMITS: MarkedLimits = MarkedLimits {
    startup: Duration::from_secs(10),
    program: Duration::from_secs(5),
    stdout: 4096,
};

/// Why the shim or Restart refused Grok, in the words of the
/// refusal. Each names what the user can look at: their shell's startup files,
/// the temporary directory, a `grok` that hangs, or the installed version.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum GrokCheckFailure {
    /// No version was tested. Changing Grok cannot repair this directory.
    #[error(
        "Farhelm couldn't set up the Grok version check in this host's temporary folder at {path}. {reason}"
    )]
    Setup { path: String, reason: String },
    /// Shell startup took longer than the time given here.
    #[error(
        "Farhelm couldn't check the Grok version because the login shell on this host took more \
         than {} seconds to start.",
        .0.as_secs()
    )]
    ShellTimedOut(Duration),
    /// The shell was ready, but the version command took longer than this.
    #[error(
        "Farhelm couldn't check the Grok version because `grok --version` didn't finish within \
         {} seconds. Try again.",
        .0.as_secs()
    )]
    VersionTimedOut(Duration),
    /// The shim tried the exact executable selected for the session.
    #[error("{0}")]
    NotStarted(String),
    /// Only the shell's exit status is available after Restart's marker.
    #[error(
        "Farhelm couldn't check the Grok version ({0}). `grok` may be missing or unable to run. Check `grok --version` on this host."
    )]
    MayBeMissing(std::process::ExitStatus),
    /// A shell can fail before it even tries Grok.
    #[error("Farhelm couldn't verify Grok Build 2.x ({0}). Check `grok --version` on this host.")]
    Exit(std::process::ExitStatus),
    /// A known different release needs different advice from a failed check.
    #[error("Found Grok {version}, but Farhelm needs Grok Build 2.x.{advice}")]
    Unsupported {
        version: String,
        advice: &'static str,
    },
    /// The check ran and did not show a supported version, or could not run.
    #[error("{GROK_BUILD_REQUIRED}")]
    Unverified,
}

/// A private pipe keeps startup output out of the version parser. An inherited
/// descriptor would also reach background jobs started by the login shell.
/// Keep a writer open until the leader exits so the reader cannot see EOF
/// before the shell fragment connects.
struct VersionPipe {
    _directory: tempfile::TempDir,
    path: String,
    reader: tokio::net::unix::pipe::Receiver,
    _writer: tokio::net::unix::pipe::Sender,
}

impl VersionPipe {
    /// Name the parent the user can check. The private directory is gone
    /// by the time the user sees a refusal.
    fn open(parent: &Path) -> Result<Self, GrokCheckFailure> {
        use std::os::unix::fs::PermissionsExt;
        use tokio::net::unix::pipe::OpenOptions;
        let failed = |error: std::io::Error| GrokCheckFailure::Setup {
            path: parent.to_string_lossy().into_owned(),
            reason: error.to_string(),
        };
        let directory = tempfile::Builder::new()
            .permissions(std::fs::Permissions::from_mode(0o700))
            .tempdir_in(parent)
            .map_err(failed)?;
        let fifo = directory.path().join("version");
        let path = fifo
            .to_str()
            .ok_or_else(|| failed(std::io::Error::other("The path isn't valid UTF-8.")))?;
        let name = std::ffi::CString::new(path).map_err(|e| failed(e.into()))?;
        // SAFETY: name owns the terminated path throughout the call. The
        // directory is private and mkfifo refuses an existing entry.
        if unsafe { libc::mkfifo(name.as_ptr(), 0o600) } != 0 {
            return Err(failed(std::io::Error::last_os_error()));
        }
        let reader = OpenOptions::new().open_receiver(path).map_err(failed)?;
        let writer = OpenOptions::new().open_sender(path).map_err(failed)?;
        Ok(Self {
            _directory: directory,
            path: path.to_owned(),
            reader,
            _writer: writer,
        })
    }
}

/// Restart checks before stopping the previous run. Start with the host
/// child's environment and use the same interactive login shell as the
/// terminal. A fixed sh fragment restores cwd and prepends Farhelm's bin
/// directory as the shim will. Pass the paths as literal arguments. The NUL
/// starts the program's separate timer and distinguishes reaching the command
/// from a successful exit during shell startup. As at launch, the
/// user's shell and startup files are trusted.
///
/// `limits` is [`GROK_RESTART_LIMITS`] except in tests, which need not wait
/// that long.
pub(crate) async fn check_grok_restart_version(
    mut shell: std::process::Command,
    cwd: &str,
    bin_dir: &Path,
    program: &str,
    limits: MarkedLimits,
) -> Result<(), GrokCheckFailure> {
    use crate::bounded_command::{GroupChild, MarkedEnd};
    use farhelm_proto::text::shell_quote;
    let pipe = VersionPipe::open(&std::env::temp_dir())?;
    let check = r#"cd "$1" && export PATH="$2${PATH:+:$PATH}" && exec >"$4" && printf '\000' && exec "$3" --version"#;
    let script = format!(
        "exec /bin/sh -c {} sh {} {} {} {}",
        shell_quote(check),
        shell_quote(cwd),
        shell_quote(&bin_dir.to_string_lossy()),
        shell_quote(program),
        shell_quote(&pipe.path),
    );
    scrub_session_identity(&mut shell);
    shell.args(["-l", "-i", "-c", &script]);
    let mut shell = tokio::process::Command::from(shell);
    let end = match GroupChild::spawn_silent(&mut shell) {
        Ok(mut child) => child.finish_after_marker(pipe.reader, limits).await,
        Err(error) => Err(error),
    };
    match end {
        Ok(MarkedEnd::Exited {
            status,
            output: Some(output),
        }) if status.success() => check_grok_output(&output),
        // Before the NUL marker, 126/127 can be a login startup failure.
        // Afterwards even 127 is only a hint: grok may exist but lack
        // the interpreter named by its #! line.
        Ok(MarkedEnd::Exited {
            status,
            output: Some(_),
        }) if matches!(status.code(), Some(126 | 127)) => {
            Err(GrokCheckFailure::MayBeMissing(status))
        }
        Ok(MarkedEnd::Exited { status, .. }) if !status.success() => {
            Err(GrokCheckFailure::Exit(status))
        }
        Ok(MarkedEnd::StartupTimedOut) => Err(GrokCheckFailure::ShellTimedOut(limits.startup)),
        Ok(MarkedEnd::ProgramTimedOut) => Err(GrokCheckFailure::VersionTimedOut(limits.program)),
        Ok(MarkedEnd::Exited { .. } | MarkedEnd::OutputOverCap) | Err(_) => {
            Err(GrokCheckFailure::Unverified)
        }
    }
}

/// A pre-stop check can't vouch for a later exec. Even without an
/// intervening install, startup files may choose a different PATH in a
/// PTY. Check again in the shim after entering the session directory,
/// using the same executable and PATH as the final command. Withhold
/// arguments and the session bearer until the check passes.
fn check_shim_grok_version(spec: &LaunchSpec) -> Result<(), GrokCheckFailure> {
    let mut command = launch_child_command(&spec.argv[0], spec);
    if let Some(directory) = &spec.working_directory {
        command.env("PWD", directory);
    }
    command.arg("--version");
    // The disposable launch shim runs synchronously. As for spare
    // inspection, drop the private reactor before replacing the process.
    let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return Err(GrokCheckFailure::Unverified);
    };
    runtime.block_on(check_grok_command(command))
}

/// Build the final agent command, including Farhelm's private launch
/// contract and, for terminal sessions, the client's truecolor capability.
/// The inherited environment remains untouched outside this child process.
fn agent_command(spec: &LaunchSpec) -> std::process::Command {
    let inherited = std::env::var_os("BROWSER");
    agent_command_with_browser(spec, inherited.as_deref())
}

/// Preserve the environment established by shell startup, with presence rather than
/// nonempty text deciding precedence. The explicit input is also the no-global-mutation seam.
fn agent_command_with_browser(
    spec: &LaunchSpec,
    inherited_browser: Option<&std::ffi::OsStr>,
) -> std::process::Command {
    let mut command = launch_child_command(&spec.argv[0], spec);
    command
        .args(&spec.argv[1..])
        .env(SESSION_TOKEN_ENV_VAR, &spec.session_token)
        .env(SUPERVISOR_SOCK_ENV_VAR, &spec.supervisor_sock)
        // After `launch_child_command`'s scrub of inherited reporter
        // settings, so this launch's own values are the ones that survive.
        .envs(spec.env.iter().map(|(name, value)| (name, value)));
    if inherited_browser.is_none()
        && !spec.env.iter().any(|(name, _)| name == "BROWSER")
        && let Some(browser) = &spec.browser_command
    {
        command.env("BROWSER", browser);
    }
    if let Some(directory) = &spec.working_directory {
        command.env("PWD", directory);
    }
    command
}

/// Enter the launch directory in the single-purpose shim or tab helper itself.
/// Success establishes the cwd inherited by exec; a later path replacement cannot
/// redirect it through a second lookup. Call only in a disposable helper process,
/// never in the supervisor or a shared test process. PWD is set on the final command.
fn enter_session_directory(directory: &Path) -> anyhow::Result<()> {
    std::env::set_current_dir(directory)
        .with_context(|| format!("could not enter working directory {}", directory.display()))
}

/// Enter a tab's session folder before starting its interactive login shell.
/// The shell's own startup files may subsequently cd, as in an ordinary terminal.
/// The scope wrapper already contains this helper and everything the shell starts;
/// an entry or exec failure prints through the CLI and the tab-open liveness check.
/// This changes the helper process's cwd. Callers must exit on return, since a
/// failed exec can leave the process environment unsafe for further use.
pub fn exec_tab_shell(directory: &Path, shell: &Path) -> anyhow::Error {
    use std::os::unix::process::CommandExt;

    if let Err(error) = enter_session_directory(directory) {
        return error;
    }
    let mut command = std::process::Command::new(shell);
    command
        .args(["-l", "-i"])
        .env("PWD", directory)
        .env_remove(AGENT_ID_ENV_VAR);
    for name in OUTER_TMUX_ENV_VARS {
        command.env_remove(name);
    }
    let error = command.exec();
    anyhow::Error::from(error).context(format!(
        "could not execute terminal shell {}",
        shell.display()
    ))
}

/// BROWSER readers split on colon and whitespace, and substitute percent placeholders.
/// No quoting works for all of them. Omit an unsafe fallback instead of naming a different
/// executable after their parsing; a user-supplied BROWSER still wins independently.
pub(crate) fn browser_forwarding_command(exe: &std::path::Path) -> Option<String> {
    let path = exe.to_string_lossy();
    let reason = if exe.to_str().is_none() {
        "path is not UTF-8".to_owned()
    } else if !exe.is_absolute() {
        "path is relative".to_owned()
    } else if let Some(ch) = path.chars().find(|&c| {
        c.is_whitespace() || matches!(c, ':' | '%' | '\\' | '\'' | '"' | '*' | '?' | '[' | ']')
    }) {
        format!(
            "unsupported character {}",
            farhelm_proto::text::notation(ch)
        )
    } else {
        return Some(format!("{path} agent open-url -- %s"));
    };
    tracing::warn!(path = %farhelm_proto::text::escaped(&path), %reason, "not forwarding BROWSER");
    None
}

/// Tabs inherit the supervisor's environment, then run shell startup. An
/// explicit fixture value wins first, then any inherited value (even empty), then fallback.
/// A non-UTF-8 inherited value cannot be represented in the string environment; leave it ambient
/// rather than replacing it with a generated command. The local-host path does not call this.
pub(crate) fn append_tab_browser(
    env: &mut Vec<(String, String)>,
    inherited: Option<&std::ffi::OsStr>,
    fallback: Option<&str>,
) {
    if env.iter().any(|(name, _)| name == "BROWSER") {
        return;
    }
    let browser = match inherited {
        Some(value) => value.to_str(),
        None => fallback,
    };
    if let Some(browser) = browser {
        env.push(("BROWSER".into(), browser.into()));
    }
}

/// Refuse a session program whose folder would split into multiple PATH entries.
///
/// Startup supplies the effective session program: the app forwarder in the
/// versioned Mac layout, otherwise the supervisor's executable. Check before
/// creating supervisor state; quoting cannot preserve a colon inside PATH.
/// The program's filename is not part of that entry and may contain a colon.
pub fn validate_session_program_path(program: &Path) -> anyhow::Result<()> {
    let folder = program
        .parent()
        .context("resolving the session program's folder")?;
    if folder.as_os_str().as_encoded_bytes().contains(&b':') {
        anyhow::bail!(
            "the Farhelm program folder, {}, contains ':' and cannot be used as one PATH entry",
            folder.display()
        );
    }
    Ok(())
}

/// The environment and PATH contract every child process the launch shim
/// creates shares: the supervisor binary's directory wins PATH resolution
/// (so every child — agent, `git`, post-clone hook — invoking `farhelm`
/// by name reaches the same artifact that launched it), the session id
/// marker and the AGENT-kind marker (both [`SESSION_ID_ENV_VAR`] and
/// [`AGENT_ID_ENV_VAR`] carry the session id, so Stop/Delete's process
/// sweeps find a git clone or a hung hook exactly as they find the agent
/// itself), truecolor for terminal sessions, and the removal of the opposite
/// kind's markers (the same scrub [`AGENT_ID_ENV_VAR`]'s docs describe
/// for the exec below the shim — a git clone inside an agent's tab must
/// not inherit that tab's `FARHELM_TAB_ID` either), and the removal of
/// `TMUX`/`TMUX_PANE` ([`OUTER_TMUX_ENV_VARS`]), here rather than earlier
/// so the login shell's startup files still ran with whatever they set.
///
/// The bearer spawn credential ([`SESSION_TOKEN_ENV_VAR`]) and the
/// supervisor socket deliberately stay OUT of git and hook children
/// (added only by [`agent_command`]): they exist to authorize a spawn
/// against the supervisor over its socket, which only the agent ever
/// does. Git and the hook share everything else because the task of the
/// shared contract is "which process tree is this" — a credential is the
/// one thing a clone or a user-authored hook has no business holding.
fn launch_child_command(
    program: impl AsRef<std::ffi::OsStr>,
    spec: &LaunchSpec,
) -> std::process::Command {
    let mut command =
        preparation_child_command(program, &spec.farhelm_bin_dir, Some(&spec.session_id));
    if spec.protocol_stdio {
        // Login scripts can reintroduce these after the host clears them.
        command.env_remove("TERM").env_remove("COLORTERM");
    } else {
        command.env("COLORTERM", "truecolor");
    }
    command
}

/// Share preparation PATH and credential hygiene without inventing a session for
/// background Git. The login shell has already established the user's environment.
fn preparation_child_command(
    program: impl AsRef<std::ffi::OsStr>,
    farhelm_bin_dir: &Path,
    session: Option<&str>,
) -> std::process::Command {
    let mut command = std::process::Command::new(program);
    let inherited_path = std::env::var_os("PATH").unwrap_or_default();
    let mut path = farhelm_bin_dir.as_os_str().to_os_string();
    if !inherited_path.is_empty() {
        path.push(":");
        path.push(inherited_path);
    }
    command.env("PATH", path);
    scrub_session_identity(&mut command);
    if let Some(session) = session {
        command
            .env(SESSION_ID_ENV_VAR, session)
            .env(AGENT_ID_ENV_VAR, session);
    }
    // Removed after login initialization, matching the visible launch contract.
    for name in OUTER_TMUX_ENV_VARS {
        command.env_remove(name);
    }
    command
}

/// Keep `command` from inheriting the session this process may itself run in:
/// the ownership markers, the session's credential and socket, and the agent
/// reporters' variables.
///
/// For children that belong to no session, or not to that one. Git, hooks and
/// background login initialization must not hold its credential, also when the
/// supervisor preparing them is nested inside a session. A supervisor that the
/// desktop app starts must not count as part of the session the app was opened
/// from (R-XRXV5). Only the child's environment changes, and a caller that
/// gives the child a session of its own sets that afterwards.
pub fn scrub_session_identity(command: &mut std::process::Command) {
    command
        // Only the shim consumes these copies. Neither preparation nor
        // the agent should pass them on to its children.
        .env_remove(SHIM_CLAUDE_URL)
        .env_remove(SHIM_CLAUDE_TOKEN)
        .env_remove(SESSION_ID_ENV_VAR)
        .env_remove(AGENT_ID_ENV_VAR)
        // A nested supervisor can inherit another session's credential.
        // Preparation children must lose it; agent_command installs only
        // this launch's credential after the shared environment is built.
        .env_remove(SESSION_TOKEN_ENV_VAR)
        .env_remove(SUPERVISOR_SOCK_ENV_VAR)
        .env_remove(TAB_ID_ENV_VAR)
        .env_remove(GOOSE_REPORTER_ENABLED_ENV_VAR)
        .env_remove(GOOSE_INSTRUCTIONS_ENV_VAR)
        .env_remove(GOOSE_EXTRA_INSTRUCTIONS_ENV_VAR)
        .env_remove(GOOSE_REPORTER_EXE_ENV_VAR)
        .env_remove(PI_REPORTER_EXE_ENV_VAR)
        // The OMP reporter's executable pointer: preparation children
        // never receive `-e`, so the variable is inert there — the same
        // reason the Goose/Pi reporter variables are scrubbed. Its only
        // in-support consumer is the OMP asset itself, which reads it from
        // the agent command's environment, installed separately.
        .env_remove(OMP_REPORTER_EXE_ENV_VAR);
}

/// Start the background guard without inherited session authority. An
/// ambient `TMUX` and `TMUX_PANE` (a supervisor started inside the user's
/// tmux) are left for rc files to see, unlike a visible launch's, whose
/// terminal host child never gets them; the post-login Git constructor
/// removes them. PATH
/// projection also waits for rc.
pub(crate) fn background_guard_command(program: &Path) -> std::process::Command {
    let mut command = std::process::Command::new(program);
    scrub_session_identity(&mut command);
    disable_git_prompts(&mut command);
    command
}

/// Apply ordinary Git/SSH askpass controls both before startup and again after
/// it. User startup can overwrite environment, so the latter is indispensable.
fn disable_git_prompts(command: &mut std::process::Command) {
    command
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_ASKPASS", "/bin/false")
        .env("SSH_ASKPASS", "/bin/false")
        .env("SSH_ASKPASS_REQUIRE", "never");
}

/// The durable state of one checkout preparation, advanced ONLY by the
/// launch shim while it works inside the session terminal and read by the
/// supervisor's create/reload paths to classify what happened.
///
/// The restart contract this encodes is deliberate and the code below is
/// its only author:
///
/// - **Ready** means clone AND hook both completed and were durably
///   recorded. A relaunch skips both entirely and execs the agent
///   directly — never clone again, never re-run a hook again (a hook is
///   user-authored and not assumed idempotent).
/// - **CloneStarted / HookStarted / Failed** mean setup did not run to
///   completion, and the shim REFUSES to continue: setup is not
///   automatically repeated. The user can inspect the terminal and the
///   partial checkout, launch an ordinary session in the directory, or
///   delete and create afresh. This refusal is unconditional — even a
///   crash between a successful hook exit and the durable `Ready` write
///   lands here, because "the hook exited zero" and "a `Ready` record
///   exists" cannot be told apart, and the hook may not be idempotent.
///   In particular the shim NEVER infers completion from `.git` existing:
///   a partial clone leaves `.git` behind too, and the file's state is
///   the only truth.
/// - **NotStarted** means no step has run. The shim proceeds on it as the
///   ordinary first-attempt case; the not-yet-launched create reservation
///   recovery path is the only caller for whom "NotStarted implies no
///   live launch" could matter, and THAT proof (no live launch for the
///   reservation) is the create path's own job, not the shim's.
///
/// Every reader of this state treats a MISSING, unreadable, or corrupt
/// state file as an ERROR, never as `NotStarted`: `NotStarted` is a
/// state the create path deliberately published before spawning the
/// window, so its absence means something else removed or mangled the
/// file, and silently proceeding would turn "state unknown" into "state
/// trusted". The file-absent case is representable ONLY through
/// [`read_preparation_state`]'s `Ok(None)`, for the create path's own
/// initial publication bookkeeping.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum PreparationState {
    /// Published by the create path before the terminal is spawned; the
    /// shim's signal that it may proceed through clone, hook, and Ready.
    NotStarted,
    /// The durable record that a clone is about to run or is running;
    /// written BEFORE the clone child is spawned, never after.
    CloneStarted,
    /// The durable record that the post-clone hook is about to run;
    /// written BEFORE the hook child is spawned, never after.
    HookStarted,
    /// Clone and hook both completed; the agent may launch and may be
    /// relaunched, but setup never runs again for this working copy.
    Ready,
    /// A step failed; the terminal carries the visible error and the
    /// partial checkout is left in place for inspection. `stage` names
    /// which step failed (`clone`, `post-clone`, `cwd-identity`,
    /// `validate`); `detail` carries the failure reason without logging
    /// the hook's command text (user-authored content).
    Failed { stage: String, detail: String },
}

/// The versioned on-disk shape of a preparation's state file — the JSON
/// at [`CheckoutPreparation::state_path`]. `version` exists so a future
/// schema change can be detected rather than silently misread: a reader
/// that encounters an unrecognized version fails closed, the same
/// treatment as corrupt content.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreparationRecord {
    /// The state-file schema version; currently always 1.
    pub version: u32,
    /// The working copy this record belongs to; a reader refuses a file
    /// whose id does not match the preparation being considered.
    pub working_copy_id: String,
    /// The state itself; see [`PreparationState`] for the contract.
    pub state: PreparationState,
    /// When this record was written, as seconds since the unix epoch.
    /// Informational (crash forensics), not a readiness oracle — the
    /// state's MEANING is what the restart rules act on.
    pub updated_at_unix_seconds: u64,
    /// Exact vendor file/key to undo when this checkout is archived. Published
    /// before the best-effort edit so a crash cannot lose cleanup authority.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claude_trust: Option<ClaudeTrustRecord>,
    /// The same for the entry Grok writes itself when it starts with `--trust`.
    /// A build that doesn't know this field drops it, and the entry then stays.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grok_trust: Option<GrokTrustRecord>,
}

impl PreparationRecord {
    /// Whether archiving this checkout has an agent's saved trust to remove.
    pub(crate) fn has_trust_to_remove(&self) -> bool {
        self.claude_trust.is_some() || self.grok_trust.is_some()
    }
}

/// Public on-disk removal evidence; vendor mutation remains behind the Claude seam.
pub use crate::agent_kind::claude::trust::TrustRecord as ClaudeTrustRecord;
/// The same for Grok, whose file only its own module edits.
pub use crate::agent_kind::grok::trust::TrustRecord as GrokTrustRecord;

/// The schema version this build writes and accepts for
/// [`PreparationRecord`].
const PREPARATION_STATE_VERSION: u32 = 1;

/// Durably write one preparation-state transition.
///
/// Uses [`crate::files::write_durable_sync`], the durability-bearing tier
/// (`crate::files` module docs): each transition is the evidence a
/// later restart classifies, so a torn or lost transition would be the
/// same class of silent conversion the launch sentinel's tier exists to
/// prevent — and the file must survive a supervisor crash or host reboot
/// with the same fidelity.
pub fn write_preparation_state(
    state_path: &Path,
    working_copy_id: &str,
    state: &PreparationState,
    seam: &dyn crate::files::FaultSeam,
) -> std::io::Result<()> {
    let record = PreparationRecord {
        version: PREPARATION_STATE_VERSION,
        working_copy_id: working_copy_id.to_string(),
        state: state.clone(),
        // A pre-epoch clock reads as 0 either way.
        updated_at_unix_seconds: crate::store::now_unix().max(0) as u64,
        claude_trust: None,
        grok_trust: None,
    };
    let bytes = serde_json::to_vec(&record)
        .map_err(|e| std::io::Error::other(format!("serializing preparation state: {e}")))?;
    crate::files::write_durable_sync(state_path, &bytes, seam)
}

/// Read one preparation's state file: `Ok(None)` means the file is
/// ABSENT — a distinction only the create path may treat as "nothing
/// published yet" (its initial `NotStarted` write); every other caller,
/// notably the shim, must treat absence as an error, never as
/// `NotStarted` (see [`PreparationState`]'s docs).
///
/// Any other read failure, unparseable JSON, an unrecognized schema
/// version, or a working-copy id that does not match the expected one is
/// `Err` — fail closed, never folded into "not started".
pub fn read_preparation_state(
    state_path: &Path,
    working_copy_id: &str,
) -> anyhow::Result<Option<PreparationRecord>> {
    let bytes = match std::fs::read(state_path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => {
            return Err(anyhow::Error::from(e).context(format!(
                "reading preparation state at {} (absence is `Ok(None)`; anything else is a \
                 hard failure, never a silent `NotStarted`)",
                state_path.display()
            )));
        }
    };
    let record: PreparationRecord = serde_json::from_slice(&bytes).with_context(|| {
        format!(
            "preparation state at {} is not parseable; a durability-bearing write never leaves \
             torn content, so this is corrupt state, not an early crash",
            state_path.display()
        )
    })?;
    if record.version != PREPARATION_STATE_VERSION {
        anyhow::bail!(
            "preparation state at {} has schema version {} but this build understands {}",
            state_path.display(),
            record.version,
            PREPARATION_STATE_VERSION
        );
    }
    if record.working_copy_id != working_copy_id {
        anyhow::bail!(
            "preparation state at {} names working copy {:?} but this preparation is {:?}",
            state_path.display(),
            record.working_copy_id,
            working_copy_id
        );
    }
    Ok(Some(record))
}

/// Blocking cleanup for a worker that owns admission and state-directory
/// ownership itself. Async cancellation must not release either while the
/// vendor filesystem mutation can still run.
/// Clearing the record after removal prevents a later retry from removing
/// a newer trust choice at the same path.
/// The contention budget belongs to the caller: startup tries once, while
/// post-Delete cleanup can wait off the reply path. Failure retains the record.
pub(crate) fn remove_preparation_trust_sync(
    state_dir: &Path,
    working_copy_id: &str,
    lock_wait: Duration,
) -> anyhow::Result<()> {
    let state_path = preparation_state_path(state_dir, working_copy_id);
    let Some(mut record) = read_preparation_state(&state_path, working_copy_id)? else {
        return Ok(());
    };
    if !record.has_trust_to_remove() {
        return Ok(());
    }
    // One launch creates a checkout, so at most one of the two is set.
    crate::agent_kind::claude::trust::edit_with_budget(
        record.claude_trust.as_ref(),
        false,
        lock_wait,
    )?;
    if let Some(trust) = &record.grok_trust {
        crate::agent_kind::grok::trust::remove(trust, lock_wait)?;
    }
    record.claude_trust = None;
    record.grok_trust = None;
    crate::files::write_durable_sync(
        &state_path,
        &serde_json::to_vec(&record)?,
        &crate::files::RealFs,
    )?;
    Ok(())
}

/// Where one working copy's preparation state lives:
/// `<state_dir>/checkout-preparation/<working_copy_id>.json`.
///
/// Every supervisor path that publishes, reads, or removes that file derives
/// it here, and the shim receives the result rather than rebuilding it
/// ([`CheckoutPreparation::state_path`]), so the layout is stated once. The
/// depth is load-bearing: publishing fsyncs the state directory itself to make
/// the `checkout-preparation` entry durable, which is only the right parent
/// while that directory sits directly under the state directory.
///
/// The id is used as given. Callers that go on to unlink the file validate it
/// as a path component first (teardown does); readers get their check from
/// [`read_preparation_state`], which refuses a record naming another id.
pub fn preparation_state_path(state_dir: &Path, working_copy_id: &str) -> PathBuf {
    state_dir
        .join("checkout-preparation")
        .join(format!("{working_copy_id}.json"))
}

/// The flock target for one working copy's preparation: a lock file
/// BESIDE the state file (`checkout-preparation/<id>.lock`), not inside
/// the checkout — nothing bookkeeping-related may live inside the
/// checkout directory itself, which git requires to be empty.
pub fn preparation_lock_path(state_path: &Path) -> PathBuf {
    state_path.with_extension("lock")
}

/// The shim prepares a checkout under its own flock before starting the
/// program. Git and the hook share the session terminal or, for a directly
/// integrated agent, the stream that feeds startup notices.
///
/// Returns `Ok(())` when the ordinary agent exec should proceed (either
/// setup just completed or a prior `Ready` says it already did). On any
/// abort this function has ALREADY written the launch sentinel (the
/// ordinary classification evidence) and — when the state's meaning
/// allows it — recorded `Failed`, and returns `Err` whose chain carries
/// the user-facing message. The caller prints it and never execs.
///
/// ## Order of the checks, and why the lock comes before the state read
///
/// Field validation and the cwd identity check happen before any
/// process could run (fail closed). The flock is acquired before the
/// state is READ as well as before the clone: two concurrent launches of
/// the same working copy must serialize their whole read-decide-clone
/// sequence, not merely their writes, or both could read `NotStarted`
/// and both clone. The identity check precedes the state read so a
/// launch pointing at a replaced directory is refused on the identity
/// evidence, before the state's meaning is even consulted.
fn run_checkout_preparation(
    spec: &LaunchSpec,
    preparation: &CheckoutPreparation,
    status_path: &Path,
    seam: &dyn crate::files::FaultSeam,
) -> anyhow::Result<()> {
    // Fail closed on structurally invalid input BEFORE any process runs.
    // This is not the helm's validation re-run for politeness: the shim is
    // the last writer and treats its input as untrusted.
    if let Err(reason) = validate_preparation(preparation) {
        return abort_preparation(
            spec,
            preparation,
            status_path,
            seam,
            "validate",
            reason,
            true,
        );
    }

    // Identity: the directory the clone is aimed at must still be the
    // one the create accepted. stat the CURRENT directory and compare
    // device+inode with what the create handed over.
    //
    // A plain `(dev, ino)` comparison, which is NOT the device-number
    // identity check R-W0T59 forbids for directories Farhelm created: the
    // value compared against is never the one recorded at allocation days
    // ago. A first attempt hands over what its own mkdir just captured, and
    // a retry hands over what `working_copies::verify_identity_observed`
    // read moments ago after accepting the folder by inode and creation
    // time. Both readings come from one create, seconds apart, which no
    // remount separates; the remount-tolerant rule itself lives only in
    // `working_copies::same_directory`.
    let cwd = Path::new(&preparation.cwd);
    let identity = match std::fs::metadata(cwd) {
        Ok(metadata) => (metadata.dev(), metadata.ino()),
        Err(e) => {
            return abort_preparation(
                spec,
                preparation,
                status_path,
                seam,
                "cwd-identity",
                format!("the allocated directory {} is gone: {e}", preparation.cwd),
                true,
            );
        }
    };
    if identity != (preparation.directory_device, preparation.directory_inode) {
        return abort_preparation(
            spec,
            preparation,
            status_path,
            seam,
            "cwd-identity",
            format!(
                "the directory at {} was replaced since it was allocated (device/inode \
                 {}:{} no longer {}:{}); refusing to clone into it",
                preparation.cwd,
                identity.0,
                identity.1,
                preparation.directory_device,
                preparation.directory_inode
            ),
            true,
        );
    }

    // One preparation at a time per working copy. Blocking flock: a
    // second concurrent launch WAITS for the first to finish rather than
    // failing the launch — the first may simply be a slow clone, and
    // after it records `Ready` this launch's restart rules do the right
    // thing (skip setup, run the agent).
    let lock = match acquire_preparation_lock(&preparation_lock_path(&preparation.state_path)) {
        Ok(lock) => lock,
        Err(e) => {
            return abort_preparation(
                spec,
                preparation,
                status_path,
                seam,
                "lock",
                format!(
                    "could not acquire the checkout preparation lock: {e} (the lock must be \
                     held for the whole preparation and must never leak into any child \
                     process)"
                ),
                false,
            );
        }
    };

    // The state read happens UNDER the lock (see this function's docs).
    // Absent is an error here — `Ok(None)` exists only for the create
    // path's own bookkeeping; the create path publishes `NotStarted`
    // BEFORE this window is spawned, so a missing file at this point
    // means the state evidence is gone, and proceeding would turn
    // "state unknown" into "state trusted".
    let record = match read_preparation_state(&preparation.state_path, &preparation.working_copy_id)
    {
        Ok(Some(record)) => record,
        Ok(None) => {
            return abort_preparation(
                spec,
                preparation,
                status_path,
                seam,
                "state-read",
                format!(
                    "the preparation state file {} does not exist although the create path \
                     publishes NotStarted before spawning this terminal; refusing to prepare \
                     without state evidence (the file's absence is never treated as \
                     NotStarted)",
                    preparation.state_path.display()
                ),
                false,
            );
        }
        Err(e) => {
            // Unreadable or corrupt: fail closed WITHOUT overwriting
            // whatever is there — the file is the evidence, and a
            // `Failed` write would destroy it.
            return abort_preparation(
                spec,
                preparation,
                status_path,
                seam,
                "state-read",
                format!("{e:#}"),
                false,
            );
        }
    };

    match record.state {
        PreparationState::Ready => {
            // Setup completed in a previous launch. Skip clone AND hook;
            // the ordinary agent exec below handles restart. The lock is
            // released before the exec (its Drop); the agent must never
            // inherit it.
            return Ok(());
        }
        state @ (PreparationState::CloneStarted | PreparationState::HookStarted) => {
            return abort_preparation(
                spec,
                preparation,
                status_path,
                seam,
                "restart",
                format!(
                    "this working copy's checkout preparation is recorded as {state:?}: \
                     setup did not finish and is not automatically repeated. Inspect the \
                     directory (a partial checkout may be there), launch an ordinary \
                     session in it, or delete and create the session afresh."
                ),
                false,
            );
        }
        PreparationState::Failed { stage, detail } => {
            return abort_preparation(
                spec,
                preparation,
                status_path,
                seam,
                "restart",
                format!(
                    "this working copy's checkout preparation previously failed at stage \
                     {stage:?} ({detail}) and is not automatically repeated. Inspect the \
                     directory, launch an ordinary session in it, or delete and create the \
                     session afresh."
                ),
                false,
            );
        }
        // NotStarted is the ordinary first attempt; the create path
        // published it before spawning this window and owns the proof
        // that no other launch is live for this reservation.
        PreparationState::NotStarted => {}
    }

    // Clone. NO timeout: a credential prompt or a slow network is
    // ordinary terminal work; Stop/Delete own this process tree.
    if let Err(stage_detail) = write_preparation_state(
        &preparation.state_path,
        &preparation.working_copy_id,
        &PreparationState::CloneStarted,
        seam,
    ) {
        return abort_preparation(
            spec,
            preparation,
            status_path,
            seam,
            "clone",
            format!("could not durably record CloneStarted: {stage_detail}"),
            false,
        );
    }
    let clone_result = spare_take::take(spec, preparation, status_path).and_then(|taken| {
        if taken {
            Ok(())
        } else {
            clone_with_repo_cache(spec, preparation)
        }
    });
    if let Err(detail) = clone_result {
        return abort_preparation(spec, preparation, status_path, seam, "clone", detail, true);
    }

    // Post-clone hook, if the helm resolved one. Run as
    // `<shell> -c <hook>` with the checkout as cwd — the hook is
    // user-authored shell text and may do anything the user configured;
    // the repo identifier and cwd are deliberately NOT expanded into it.
    // No second `-l -i` initialization: the hook is not a login shell,
    // it is a one-shot command in the environment the session already
    // has.
    if let Some(hook) = &preparation.post_clone {
        if let Err(stage_detail) = write_preparation_state(
            &preparation.state_path,
            &preparation.working_copy_id,
            &PreparationState::HookStarted,
            seam,
        ) {
            return abort_preparation(
                spec,
                preparation,
                status_path,
                seam,
                "post-clone",
                format!("could not durably record HookStarted: {stage_detail}"),
                false,
            );
        }
        let mut hook_command = post_clone_command(&preparation.shell, hook, spec);
        hook_command.current_dir(cwd);
        if let Err(error) =
            run_preparation_child_process(&mut hook_command, "The post-clone command")
        {
            let repo = checkout_repository(preparation);
            let failure = CheckoutFailure {
                detail: format!(
                    "The checkout of {repo} succeeded, but the post-clone command failed. \
                     Farhelm did not start the program. {error}"
                ),
                advice: CheckoutAdvice::PostClone,
                cache: None,
            };
            return abort_preparation(
                spec,
                preparation,
                status_path,
                seam,
                "post-clone",
                failure,
                true,
            );
        }
    }

    if let Err(stage_detail) = write_preparation_state(
        &preparation.state_path,
        &preparation.working_copy_id,
        &PreparationState::Ready,
        seam,
    ) {
        return abort_preparation(
            spec,
            preparation,
            status_path,
            seam,
            "ready",
            format!("could not durably record Ready: {stage_detail}"),
            false,
        );
    }

    // Released when preparation finishes (the lock file is closed here), and
    // CLOEXEC'd at open so git/hook children never inherited it either.
    drop(lock);
    Ok(())
}

/// Give archive the exact vendor file and key before either can change.
/// The preparation lock serializes the durable update with shim retries. Archive
/// waits for process teardown, so the lock can be released before the vendor edit.
/// A recovered create can repeat the recorded edit. It cannot replace the only
/// cleanup record with one for a different config. `slot` picks the vendor's field.
fn record_preparation_trust<T: Clone + PartialEq>(
    preparation: &CheckoutPreparation,
    trust_record: &T,
    slot: impl FnOnce(&mut PreparationRecord) -> &mut Option<T>,
    seam: &dyn crate::files::FaultSeam,
) -> anyhow::Result<()> {
    let _lock = acquire_preparation_lock(&preparation_lock_path(&preparation.state_path))?;
    let mut record = read_preparation_state(&preparation.state_path, &preparation.working_copy_id)?
        .context("ready preparation record is absent")?;
    let recorded = slot(&mut record);
    if let Some(previous) = recorded {
        anyhow::ensure!(
            previous == trust_record,
            "Farhelm already recorded a different settings file or folder for this checkout"
        );
        return Ok(());
    }
    *recorded = Some(trust_record.clone());
    crate::files::write_durable_sync(&preparation.state_path, &serde_json::to_vec(&record)?, seam)?;
    Ok(())
}

/// Apply the same best-effort trust policy to ordinary and managed checkout launches.
/// A fresh checkout persists the cleanup record before writing Claude's key so archive can reverse it after a crash.
fn apply_claude_workspace_trust(
    cwd: &Path,
    record: impl FnOnce(&ClaudeTrustRecord) -> anyhow::Result<()>,
) {
    use crate::agent_kind::claude::trust;
    let result = (|| -> anyhow::Result<()> {
        let environment = trust::Environment::current()?;
        if let Some(trust_record) = trust::resolve(&environment, cwd)? {
            record(&trust_record)?;
            trust::edit(Some(&trust_record), true)?;
        }
        Ok(())
    })();
    if let Err(error) = result {
        // "Did not" rather than "could not": the error is as often a deliberate refusal (home or a folder above it,
        // an unusable HOME) as a failure such as a busy lock, and the parenthetical says which.
        eprintln!("Farhelm did not mark this folder trusted. Claude may ask. ({error:#})");
    }
}

/// Give cache clones, spare inspection and updates the same Git environment.
/// Repository-location overrides cannot redirect preparation into an inherited
/// repository; ordinary config, credentials and URL rewrites remain available.
/// Agent commands keep the session's ordinary environment, and post-clone
/// commands get theirs from [`post_clone_command`].
///
/// Git may prompt in the session's terminal, where the user sees and answers
/// it (`GIT_TERMINAL_PROMPT=1`), except in a directly integrated agent's
/// launch ([`LaunchSpec::protocol_stdio`]): it has no terminal, so a prompt
/// would wait on input nobody can give, and Git's terminal prompts are
/// turned off instead (its askpass helpers are left to the user's setup).
fn git_preparation_command(spec: &LaunchSpec) -> std::process::Command {
    let mut command = launch_child_command(std::ffi::OsStr::new("git"), spec);
    command.env(
        "GIT_TERMINAL_PROMPT",
        if spec.protocol_stdio { "0" } else { "1" },
    );
    scrub_git_repository_environment(&mut command);
    command
}

/// The configured post-clone command, run by the preparation's shell with
/// `-c` in the session's ordinary environment.
///
/// In a directly integrated agent's launch ([`LaunchSpec::protocol_stdio`])
/// it also gets Git's terminal prompts off, as the preparation's own Git
/// does (R-20EX4): it has no terminal, so a Git command in the hook that
/// asked for credentials would wait on input nobody can give. A terminal
/// agent's hook keeps the environment as it is, prompts included, since
/// its user sees them in the session's terminal.
fn post_clone_command(shell: &str, hook: &str, spec: &LaunchSpec) -> std::process::Command {
    let mut command = launch_child_command(std::ffi::OsStr::new(shell), spec);
    command.args(["-c", hook]);
    if spec.protocol_stdio {
        command.env("GIT_TERMINAL_PROMPT", "0");
    }
    command
}

/// Background Git shares clone configuration and executable selection with a
/// terminal preparation, but never session authority or credential prompts.
pub(crate) fn background_git_command(farhelm_bin_dir: &Path) -> std::process::Command {
    let mut command = preparation_child_command("git", farhelm_bin_dir, None);
    scrub_git_repository_environment(&mut command);
    disable_git_prompts(&mut command);
    command
}

/// Repository redirections must not outrank our explicit paths. Configuration
/// variables deliberately remain: credential helpers and URL rewrites are user
/// policy, and they also carry Farhelm's own settings for the host's GitHub
/// token (R-AJ5AV).
fn scrub_git_repository_environment(command: &mut std::process::Command) {
    // `git rev-parse --local-env-vars`, excluding its configuration variables:
    // -C and explicit paths cannot protect the cache when GIT_DIR or another
    // repository-local override takes precedence. Keep configuration so URL
    // rewrites and ordinary credential settings continue to work.
    const REPOSITORY_ENV_VARS: [&str; 12] = [
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_OBJECT_DIRECTORY",
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_IMPLICIT_WORK_TREE",
        "GIT_GRAFT_FILE",
        "GIT_INDEX_FILE",
        "GIT_NO_REPLACE_OBJECTS",
        "GIT_REPLACE_REF_BASE",
        "GIT_PREFIX",
        "GIT_SHALLOW_FILE",
        "GIT_COMMON_DIR",
    ];
    for name in REPOSITORY_ENV_VARS {
        command.env_remove(name);
    }
}

/// Display the repository the user chose. The validated URL adds one .git
/// suffix even if the repository name itself already ends in .git.
fn checkout_repository(preparation: &CheckoutPreparation) -> &str {
    let url = preparation.clone_url.as_str();
    let repo = url.strip_prefix("https://github.com/").unwrap_or(url);
    repo.strip_suffix(".git").unwrap_or(repo)
}

/// The cache also serves background builds. Keep the operation and OS or Git
/// error useful on their own, without assuming the caller has a terminal.
#[derive(Debug, thiserror::Error)]
#[error("{detail}")]
pub(crate) struct CacheFailure {
    problem: CacheProblem,
    detail: String,
}

/// Only a fetch or clone that actually ran warrants suggesting that the user
/// check access to GitHub. A failed init is local even though Git ran.
#[derive(Debug)]
enum CacheProblem {
    Local,
    Init,
    FetchOrClone,
    NotStarted,
    RecordUse,
}

impl From<String> for CacheFailure {
    fn from(detail: String) -> Self {
        Self {
            problem: CacheProblem::Local,
            detail,
        }
    }
}

impl CacheFailure {
    /// A spawn error supersedes the diagnosis we'd give for a nonzero exit.
    fn git(error: ChildFailure, on_exit: CacheProblem) -> Self {
        Self {
            problem: if error.ran() {
                on_exit
            } else {
                CacheProblem::NotStarted
            },
            detail: error.to_string(),
        }
    }
}

/// Refresh the cache under its existing lock and produce an independent clone.
/// The working-copy lock is held first; the cache lock spans dissociation.
/// Cleanup belongs to the background attempt after this stage, because the
/// user is waiting here. Errors abort visibly, with no plain-clone retry.
/// A take never enters this fallback after a fetch failure or any moved entry.
fn clone_with_repo_cache(
    spec: &LaunchSpec,
    preparation: &CheckoutPreparation,
) -> Result<(), CheckoutFailure> {
    let repo = checkout_repository(preparation);
    clone_from_repo_cache(
        &preparation.repo_cache_path,
        &preparation.clone_url,
        Path::new(&preparation.cwd),
        CacheCleanup::Defer,
        spec.protocol_stdio,
        || git_preparation_command(spec),
        || Ok(()),
        || {
            // The protocol pre-step redirects this same stream to startup
            // notices. A closed stream must not abort a checkout.
            use std::io::Write as _;
            let mut output = std::io::stdout().lock();
            let _ = writeln!(
                output,
                "Farhelm: waiting for other work on this host's cached copy of {repo} to finish. \
                 If another session is checking it out, it may be waiting for credentials."
            );
            let _ = output.flush();
        },
    )
    .map_err(|failure| {
        let mut report = match failure.problem {
            CacheProblem::Local | CacheProblem::Init => CheckoutFailure::clone(
                format!("Could not prepare Farhelm's cached copy of {repo} on this host."),
                matches!(failure.problem, CacheProblem::Init),
            ),
            CacheProblem::FetchOrClone => CheckoutFailure {
                detail: format!("Could not clone {repo} from GitHub."),
                advice: CheckoutAdvice::GitHub,
                cache: None,
            },
            CacheProblem::RecordUse => CheckoutFailure::clone(
                format!(
                    "The clone of {repo} finished, but Farhelm could not record its cache use."
                ),
                false,
            ),
            CacheProblem::NotStarted => return CheckoutFailure::clone(failure.detail, false),
        };
        report.cache = Some(failure.detail);
        report
    })
}

/// Choose whether a cache refresh may consolidate while its caller waits.
/// Visible launches defer cleanup to the existing background attempt. A spare
/// build already runs there and consolidates during its own refresh instead.
#[derive(Clone, Copy)]
pub(crate) enum CacheCleanup {
    Defer,
    Run,
}

/// Command-local overrides keep native launch Git from starting cleanup. They
/// do not change the user's repository configuration or post-clone commands.
const NO_AUTO_GIT_CLEANUP: [&str; 4] = ["-c", "gc.auto=0", "-c", "maintenance.auto=false"];

/// Cleanup must finish before the cache flock is released. The lower pack
/// threshold avoids repeating delta search on every dissociating clone.
const CACHE_CLEANUP_CONFIG: [&str; 6] = [
    "-c",
    "gc.autoDetach=false",
    "-c",
    "maintenance.autoDetach=false",
    "-c",
    "gc.autoPackLimit=10",
];

/// Run the shared cache/clone sequence with cleanup explicit at the call site.
/// A delayed builder verifies its still-owned target only after the existing
/// flock, before *any* Git child; it must never recreate startup-removed content.
/// The flock spans fetch, optional cleanup and dissociation. Clone itself never
/// starts automatic cleanup, even when its cache refresh is a background build.
/// Only a busy cache invokes `on_wait`, once, before the blocking flock.
#[expect(
    clippy::too_many_arguments,
    reason = "Keep the foreground and background callers' cleanup, output and lock policies explicit"
)]
pub(crate) fn clone_from_repo_cache(
    cache: &Path,
    clone_url: &str,
    target: &Path,
    cleanup: CacheCleanup,
    quiet: bool,
    mut make_git: impl FnMut() -> std::process::Command,
    verify_target_after_lock: impl FnOnce() -> Result<(), String>,
    on_wait: impl FnOnce(),
) -> Result<(), CacheFailure> {
    use crate::repo_cache::RefreshFailure;
    // Name the generation Git used once. Selection and lock errors concern
    // the repository as a whole and have only the permanent key to report.
    let mut generation = None;
    let result: Result<(), CacheFailure> = (|| {
        validate_repo_cache_path(cache)?;
        let lock_error = |e| format!("could not lock cache: {e}");
        let lock = crate::repo_cache::open_lock(cache).map_err(lock_error)?;
        if !lock.try_acquire().map_err(lock_error)? {
            on_wait();
            lock.acquire().map_err(lock_error)?;
        }
        verify_target_after_lock()?;
        let physical = crate::repo_cache::refresh(cache, &lock, |path| {
            init_and_fetch(path, clone_url, cleanup, quiet, &mut make_git)
        })
        .map_err(|error| match error {
            RefreshFailure::Local(detail) => CacheFailure::from(detail),
            RefreshFailure::Prepare {
                path,
                first,
                mut last,
            } => {
                // Both attempts share the permanent key. The fresh path alone
                // would attribute the selected copy’s failure to its replacement.
                if first.is_none() {
                    generation = Some(path);
                }
                // A failed rebuild does not erase a fetch that already ran.
                // Keep both statuses, but give identical spawn advice only once.
                if let Some(first) = first {
                    if matches!(first.problem, CacheProblem::FetchOrClone) {
                        last.problem = CacheProblem::FetchOrClone;
                    }
                    if !matches!(first.problem, CacheProblem::NotStarted)
                        || first.detail != last.detail
                    {
                        last.detail = format!(
                            "Refreshing the existing cache failed ({}). Rebuilding the cache also failed: {last}",
                            first.detail.trim_end_matches('.')
                        );
                    }
                }
                last
            }
        })?;

        // Git before 2.55.0 can lose a cached commit's tree during dissociation
        // when the reference's commit-graph covers it ("unable to parse commit").
        // Upstream fix 3d8e4004c6 restores that lookup; remove this workaround once
        // Git 2.55 is Farhelm's minimum. Neither repository's config is changed.
        let mut clone = make_git();
        clone
            .args(["-c", "core.commitGraph=false"])
            .args(NO_AUTO_GIT_CLEANUP)
            .args(["clone", "--reference"])
            .arg(&physical)
            .args(["--dissociate", "--", clone_url])
            .arg(target);
        run_preparation_child_process(&mut clone, "clone").map_err(|error| {
            generation = Some(physical);
            CacheFailure::git(error, CacheProblem::FetchOrClone)
        })?;
        lock.mark_used().map_err(|e| CacheFailure {
            problem: CacheProblem::RecordUse,
            detail: format!("updating the last-use time: {e}"),
        })?;
        Ok(())
    })();
    result.map_err(|mut failure| {
        let path = generation.as_deref().unwrap_or(cache).display();
        failure.detail = match failure.problem {
            CacheProblem::NotStarted => format!(
                "{} (repository cache {path})",
                failure.detail.trim_end_matches('.')
            ),
            _ => format!("repository cache {path}: {}", failure.detail),
        };
        failure
    })
}

/// Populate one bare cache. Checkout recovery can run the same Git sequence
/// again in a fresh directory while the caller continues to hold the flock.
fn init_and_fetch(
    physical: &Path,
    clone_url: &str,
    cleanup: CacheCleanup,
    quiet: bool,
    make_git: &mut impl FnMut() -> std::process::Command,
) -> Result<(), CacheFailure> {
    let mut init = make_git();
    init.args(["init", "--bare", "-q"]).arg(physical);
    run_preparation_child_process(&mut init, "cache init")
        .map_err(|error| CacheFailure::git(error, CacheProblem::Init))?;

    let mut fetch = make_git();
    // Explicit --git-dir satisfies safe.bareRepository=explicit. Foreground
    // cleanup, when allowed, stays inside the repository flock's lifetime.
    match cleanup {
        CacheCleanup::Defer => fetch.args(NO_AUTO_GIT_CLEANUP),
        CacheCleanup::Run => fetch.args(CACHE_CLEANUP_CONFIG),
    };
    // Direct sessions put this output in the conversation. Leave room
    // for the checkout hook instead of listing every remote ref.
    fetch.arg("--git-dir").arg(physical).arg("fetch");
    if quiet {
        fetch.arg("--quiet");
    }
    fetch.args([
        "--prune",
        clone_url,
        "+refs/heads/*:refs/heads/*",
        "+refs/tags/*:refs/tags/*",
    ]);
    run_preparation_child_process(&mut fetch, "cache fetch")
        .map_err(|error| CacheFailure::git(error, CacheProblem::FetchOrClone))
}

/// Consolidate an existing cache when the background attempt has no spare to build.
/// Use the same permanent lock and pack threshold as a background refresh. Both
/// detachment settings keep cleanup inside this guard's lifetime; this does not
/// replace a cache on failure or count maintenance as a checkout for eviction.
/// A failed first clone or an eviction can leave just the lock and nothing to do.
pub(crate) fn consolidate_repo_cache(
    cache: &Path,
    mut make_git: impl FnMut() -> std::process::Command,
) -> Result<(), String> {
    let result = (|| {
        validate_repo_cache_path(cache)?;
        let lock =
            crate::repo_cache::acquire(cache).map_err(|e| format!("could not lock cache: {e}"))?;
        let physical = crate::repo_cache::current(cache, &lock)
            .map_err(|e| format!("could not read cache selection: {e}"))?;
        let path = physical.as_deref().unwrap_or(cache);
        if !path
            .try_exists()
            .map_err(|e| format!("could not inspect cache: {e}"))?
        {
            return Ok(());
        }
        let mut gc = make_git();
        gc.args(CACHE_CLEANUP_CONFIG)
            .arg("--git-dir")
            .arg(path)
            .args(["gc", "--auto"]);
        run_preparation_child_process(&mut gc, "cache cleanup")
            .map_err(|detail| format!("{}: {detail}", path.display()))
    })();
    result.map_err(|detail| format!("repository cache {}: {detail}", cache.display()))
}

/// Refuse old launch specs rather than letting Git choose a relative cache or
/// silently bypassing it. Clone and cleanup share this path contract.
fn validate_repo_cache_path(cache: &Path) -> Result<(), String> {
    if !cache.is_absolute() {
        return Err("repository cache path must be absolute; this launch spec may predate repository caching".to_string());
    }
    Ok(())
}

/// A spawn failure has no child output to consult. Git's exit status,
/// including 126 or 127, always counts as a command that ran.
#[derive(Debug, thiserror::Error)]
enum ChildFailure {
    #[error("{0}")]
    NotStarted(String),
    #[error("{0}")]
    Ran(String),
}

impl ChildFailure {
    fn ran(&self) -> bool {
        matches!(self, Self::Ran(_))
    }
}

/// Run one preparation Git or hook child with the caller's I/O configuration.
/// This synchronous boundary has no timeout: visible preparation permits
/// credential prompts and slow networks, with Stop/Delete owning the process
/// tree. Background callers instead run inside the spare guard's deadline and
/// owner tether, with terminal prompts disabled by their command factory.
///
/// The returned detail names the failure reason only — exit status,
/// spawn or wait error — never the command text itself (the hook is
/// user-authored content that must not land in logs or sentinels).
fn run_preparation_child_process(
    command: &mut std::process::Command,
    stage: &'static str,
) -> Result<(), ChildFailure> {
    let mut child = command.spawn().map_err(|error| {
        let step = if command.get_current_dir().is_some() {
            ExecStep::InDirectory
        } else {
            ExecStep::Program
        };
        ChildFailure::NotStarted(format_exec_failure(step, command.get_program(), &error))
    })?;
    match child.wait() {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(ChildFailure::Ran(match status.code() {
            Some(code) => format!("{stage} exited with status {code}"),
            None => format!("{stage} was terminated by a signal"),
        })),
        Err(e) => Err(ChildFailure::Ran(format!(
            "{stage} started, but Farhelm could not wait for it: {e}"
        ))),
    }
}

/// Restart quotes the cause from the previous launch. Only the first launch
/// can point at its own output and give instructions for trying again.
#[derive(Debug)]
pub(super) struct CheckoutFailure {
    detail: String,
    advice: CheckoutAdvice,
    /// Keep long paths after the advice so the reason and remedy stay together.
    cache: Option<String>,
}

/// A stage alone can't tell us what to suggest. For instance, a failure to
/// record CloneStarted belongs to the clone stage but ran no Git command.
#[derive(Debug)]
enum CheckoutAdvice {
    General,
    Clone { git_output: bool },
    GitHub,
    PostClone,
}

impl From<String> for CheckoutFailure {
    fn from(reason: String) -> Self {
        Self {
            detail: format!("Farhelm could not prepare this session's checkout: {reason}"),
            advice: CheckoutAdvice::General,
            cache: None,
        }
    }
}

impl CheckoutFailure {
    /// An ordinary clone and a failed ready checkout share the same retry
    /// rule, even when a partial move means there was no Git failure.
    fn clone(detail: String, git_output: bool) -> Self {
        Self {
            detail,
            advice: CheckoutAdvice::Clone { git_output },
            cache: None,
        }
    }

    /// Include the cache path and stage evidence in both versions of the error.
    fn with_cache(&self, mut text: String) -> String {
        if let Some(cache) = &self.cache {
            text.push_str(&format!(" ({cache})"));
        }
        text
    }

    /// The protocol pre-step sends the same child output to startup notices
    /// that a terminal launch leaves in its scrollback (R-20EX4).
    fn message(&self, spec: &LaunchSpec) -> String {
        let output = if spec.protocol_stdio {
            "the session's startup output"
        } else {
            "the session's terminal"
        };
        let mut text = self.detail.clone();
        if matches!(self.advice, CheckoutAdvice::General) {
            return text;
        }
        if !text.ends_with('.') {
            text.push('.');
        }
        match self.advice {
            CheckoutAdvice::GitHub | CheckoutAdvice::Clone { git_output: true } => {
                text.push_str(&format!(" See Git's output in {output}."));
            }
            CheckoutAdvice::PostClone => text.push_str(&format!(" See {output}.")),
            CheckoutAdvice::General | CheckoutAdvice::Clone { git_output: false } => {}
        }
        if matches!(self.advice, CheckoutAdvice::GitHub) {
            text.push_str(
                " Check the repository name, your access to it and the network connection.",
            );
        }
        text.push_str(" Restart cannot repeat a failed checkout. To try again, use Clone or start a new session with a new checkout.");
        self.with_cache(text)
    }
}

/// Preserve the cause for Restart and give this launch the full message
/// in both its sentinel and its exit error. Returning that error from
/// `main` already prints it. Printing here too would show it twice.
///
/// `overwrite_state` is false for the refusals that must PRESERVE the
/// existing evidence (unreadable state, an unfinished state, a lock
/// failure): the state file's meaning is the restart rules' input, and a
/// refusal is not a new fact about the working copy.
fn abort_preparation(
    spec: &LaunchSpec,
    preparation: &CheckoutPreparation,
    status_path: &Path,
    seam: &dyn crate::files::FaultSeam,
    stage: &str,
    failure: impl Into<CheckoutFailure>,
    overwrite_state: bool,
) -> anyhow::Result<()> {
    let failure = failure.into();
    let mut message = failure.message(spec);
    if overwrite_state {
        // Best-effort: a Failed write that itself fails is folded into
        // the message; the sentinel below still carries the evidence.
        if let Err(e) = write_preparation_state(
            &preparation.state_path,
            &preparation.working_copy_id,
            &PreparationState::Failed {
                stage: stage.to_string(),
                detail: failure.with_cache(failure.detail.clone()),
            },
            seam,
        ) {
            if !message.ends_with('.') {
                message.push('.');
            }
            message.push_str(&format!(" Farhelm also could not save this failure: {e}."));
        }
    }
    let report = record_launch_failure(status_path, message, seam);
    Err(anyhow::anyhow!(report))
}

/// The shim's field validation of a preparation, independent of anything
/// the helm already checked: `clone_url` must be an https GitHub URL with
/// no shell metacharacters (the shim runs argv, but the URL is
/// user-influenced content and refusing metacharacters closes the door on
/// any future caller that composes a command line), `cwd` must be
/// absolute, and the id and shell must be non-empty. Every refusal is a
/// fail-closed abort before any process runs.
fn validate_preparation(preparation: &CheckoutPreparation) -> Result<(), String> {
    const GITHUB_PREFIX: &str = "https://github.com/";
    if !preparation.clone_url.starts_with(GITHUB_PREFIX) {
        return Err(format!(
            "clone_url must start with {GITHUB_PREFIX:?}, got {:?}",
            preparation.clone_url
        ));
    }
    const SHELL_METACHARACTERS: &str = ";|&`$()<>\\\"'!*?[]{}#~\n\r\t ";
    if preparation
        .clone_url
        .contains(|c: char| SHELL_METACHARACTERS.contains(c))
    {
        return Err(format!(
            "clone_url contains a shell metacharacter, which is refused: {:?}",
            preparation.clone_url
        ));
    }
    if preparation.clone_url == GITHUB_PREFIX {
        return Err("clone_url must name a repository".to_string());
    }
    if preparation.working_copy_id.is_empty() {
        return Err("working_copy_id is empty".to_string());
    }
    if preparation.shell.is_empty() {
        return Err("shell is empty".to_string());
    }
    let cwd = Path::new(&preparation.cwd);
    if !cwd.is_absolute() {
        return Err(format!(
            "cwd must be an absolute path, got {:?}",
            preparation.cwd
        ));
    }
    Ok(())
}

/// A CLOEXEC flock shared by checkout preparation and repository-cache guards.
/// Preparation holds it across read-decide-clone-hook-record; the nested cache
/// guard holds it across init-fetch-clone. Both end before the agent exec.
///
/// Two properties, both load-bearing:
///
/// - **Exclusivity** via `flock(LOCK_EX)`, blocking: a second concurrent
///   preparation of the same working copy WAITS rather than failing, so
///   a slow first clone does not fail an unrelated relaunch.
/// - **CLOEXEC**: the descriptor is explicitly marked close-on-exec
///   (`std::fs::File` opens with `O_CLOEXEC` already; the `F_SETFD` call
///   is kept as the load-bearing defense so this property survives
///   whatever code opens the file in the future), so neither git, the
///   hook, nor the agent ever inherits the lock. A child holding an
///   flock would keep the guard alive after the shim released it,
///   silently re-serializing unrelated preparations for as long as the
///   agent lived.
pub(crate) struct PreparationLock(std::fs::File);

impl PreparationLock {
    /// Open a permanent lock inode with no descriptor inheritance into children.
    pub(crate) fn open(path: &Path) -> std::io::Result<Self> {
        use std::os::unix::fs::OpenOptionsExt;
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .open(path)?;
        // Belt and braces on CLOEXEC: std already opens O_CLOEXEC, but
        // this property is the whole point of the type, so assert it in
        // place rather than trusting the open's current implementation.
        // SAFETY: F_SETFD/FD_CLOEXEC on a valid fd cannot fail with
        // these arguments and has no preconditions beyond the fd.
        let existing = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_GETFD) };
        if existing < 0
            || unsafe { libc::fcntl(file.as_raw_fd(), libc::F_SETFD, existing | libc::FD_CLOEXEC) }
                < 0
        {
            return Err(std::io::Error::last_os_error());
        }
        Ok(Self(file))
    }

    /// Take the exclusive lock, blocking until it is free.
    pub(crate) fn acquire(&self) -> std::io::Result<()> {
        // SAFETY: flock on a valid fd; LOCK_EX is the exclusive mode.
        if unsafe { libc::flock(self.0.as_raw_fd(), libc::LOCK_EX) } < 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }

    /// Startup skips an active cache. Foreground checkout keeps a successful
    /// probe or announces the wait before blocking on this same descriptor.
    /// An independently opened descriptor observes a held lock, even in this
    /// process; only a genuine would-block result means someone else owns it.
    pub(crate) fn try_acquire(&self) -> std::io::Result<bool> {
        // SAFETY: flock operates on this guard's valid descriptor.
        if unsafe { libc::flock(self.0.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
            return Ok(true);
        }
        let error = std::io::Error::last_os_error();
        if error.kind() == std::io::ErrorKind::WouldBlock {
            Ok(false)
        } else {
            Err(error)
        }
    }

    /// Last successful cache use, read under its lock before deciding eviction.
    pub(crate) fn modified(&self) -> std::io::Result<std::time::SystemTime> {
        self.0.metadata()?.modified()
    }

    /// Successful dissociation renews retention without replacing the lock inode.
    pub(crate) fn mark_used(&self) -> std::io::Result<()> {
        self.0
            .set_times(std::fs::FileTimes::new().set_modified(std::time::SystemTime::now()))
    }
}

/// Open and hold the preparation lock for a working copy: creates the
/// lock file if absent (its directory already exists — the create path
/// made it when publishing the state file) and blocks until the lock is
/// free.
fn acquire_preparation_lock(lock_path: &Path) -> std::io::Result<PreparationLock> {
    let lock = PreparationLock::open(lock_path)?;
    lock.acquire()?;
    Ok(lock)
}

/// Write `report` as this launch's durable sentinel (`crate::files`
/// module docs: the exec-failure sentinel is the durability-bearing
/// tier), returning either the bare report or one augmented with the
/// write's own failure detail. Shared by every early-return path in
/// [`exec_launch_spec_with_seam`], not just the exec-failure one at the
/// bottom, so every launch-failure class gets identical durable evidence.
pub(crate) fn record_launch_failure(
    status_path: &Path,
    report: String,
    seam: &dyn crate::files::FaultSeam,
) -> String {
    match crate::files::write_durable_sync(status_path, report.as_bytes(), seam) {
        Ok(()) => report,
        Err(write_error) => format!(
            "{report}; could not record launch failure at {}: {write_error}",
            status_path.display()
        ),
    }
}

#[cfg(test)]
mod tests {
    //! Exec-failure tests run the shim in a disposable child process. Rust's
    //! `CommandExt::exec` documentation warns that a failed exec can leave the
    //! process environment inconsistent; on Unix, the returned call can leave
    //! libc's `environ` pointing at the command's freed environment vector.
    //! That is a process-wide hazard for any later `getenv`, not a local error
    //! the test can safely recover from. Production shims exit immediately;
    //! these tests must do the same without poisoning the shared test process.

    use super::*;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::PermissionsExt;

    const EXEC_FAILURE_CHILD_SPEC: &str = "FARHELM_LAUNCH_EXEC_FAILURE_CHILD_SPEC";
    const EXEC_FAILURE_CHILD_KIND: &str = "FARHELM_LAUNCH_EXEC_FAILURE_CHILD_KIND";

    /// A failed launch must leave neither its credential nor a misleading
    /// record. Removing another launch's file on collision would lose evidence.
    #[farhelm_testtrace::test]
    async fn failed_publication_removes_only_its_own_link() {
        struct FailDirectorySync;
        impl crate::files::FaultSeam for FailDirectorySync {
            fn fsync_dir(&self, _: &std::fs::File) -> std::io::Result<()> {
                Err(std::io::Error::other("directory sync failed"))
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("launch.json");
        let write =
            || crate::files::write_durable_private_file_sync(&path, b"new", &FailDirectorySync);
        let failure = write();
        assert_eq!(std::fs::read(&path).unwrap(), b"new");
        finish_publication(&path, failure).await.unwrap_err();
        assert!(!path.try_exists().unwrap());

        std::fs::write(&path, b"previous").unwrap();
        let collision = finish_publication(&path, write()).await.unwrap_err();
        assert_eq!(collision.kind(), std::io::ErrorKind::AlreadyExists);
        assert_eq!(std::fs::read(&path).unwrap(), b"previous");
    }

    /// Spec (R-HRGEV): a directly integrated agent's protocol pipes are
    /// parked before anything in the launch chain runs, so whatever the
    /// window command prints goes to stderr and whatever it reads comes
    /// from `/dev/null`, while the parked descriptors still reach the
    /// host's stdout and stdin for the shim to hand to the agent.
    ///
    /// Why: a login shell's startup files and a managed checkout's clone
    /// run between the host and the agent. One stray line on the protocol
    /// stdout is a frame the driver cannot parse, and a stray read would
    /// swallow the supervisor's first message. The real host, login shell
    /// and shim are covered end to end (the e2e direct-agent suite, whose
    /// login bash once closed pipes parked on descriptors 3 and 4); this
    /// pins the pre-step's own redirections. The pre-step runs in a
    /// re-invoked copy of this test binary ([`protocol_stdio_child`]),
    /// because it rewires the process's own stdio and then execs.
    #[farhelm_testtrace::test]
    fn the_protocol_pre_step_parks_the_pipes_and_isolates_the_window_command() {
        use std::io::Write as _;
        let window = [
            // bash, not `/bin/sh`: dash only takes single-digit descriptors
            // in a redirection, and the parked ones are above 19.
            "bash".to_string(),
            "-c".to_string(),
            // Noise on stdout, a read of stdin (which must see EOF at once),
            // then one line read from the parked stdin echoed to the parked
            // stdout.
            format!(
                "echo rc-noise; if read x; then echo stdin-leaked; else echo stdin-closed; fi; \
                 read y <&{PROTOCOL_STDIN_FD}; echo \"proto:$y\" >&{PROTOCOL_STDOUT_FD}"
            ),
        ];
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "launch::tests::protocol_stdio_child",
                "--ignored",
                "--nocapture",
            ])
            .env_remove(TRACE_DIR_VARIABLE)
            .env(
                "FARHELM_PROTOCOL_STDIO_CHILD_ARGV",
                serde_json::to_string(&window).unwrap(),
            )
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(b"hello\n").unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success(), "{output:?}");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        // libtest's own banner reaches stdout before the pre-step runs; the
        // window command's output must not, and the protocol line is last.
        assert!(stdout.ends_with("proto:hello\n"), "{stdout:?}");
        assert!(!stdout.contains("rc-noise"), "{stdout:?}");
        assert!(stderr.ends_with("rc-noise\nstdin-closed\n"), "{stderr:?}");
    }

    /// The child half of
    /// [`the_protocol_pre_step_parks_the_pipes_and_isolates_the_window_command`]:
    /// run the real pre-step on the window command the parent passed. It
    /// returns only if the exec failed, which is then this child's failure.
    #[farhelm_testtrace::test]
    #[ignore = "the child half of the protocol pre-step test"]
    fn protocol_stdio_child() {
        let window: Vec<String> =
            serde_json::from_str(&std::env::var("FARHELM_PROTOCOL_STDIO_CHILD_ARGV").unwrap())
                .unwrap();
        let window: Vec<_> = window.into_iter().map(std::ffi::OsString::from).collect();
        let error = exec_protocol_stdio(&window);
        eprintln!("{error:#}");
        // SAFETY: failed exec is isolated in this child; cleanup must not inspect
        // the process environment that CommandExt::exec may have invalidated.
        unsafe { libc::_exit(1) }
    }

    /// The target callback is the late-orphan fence, so moving it before the
    /// cache flock or after even bare init would make startup removal unsafe.
    /// A second open description contests the actual lock inside the callback;
    /// refusal then proves no Git factory was invoked and no target recreated.
    #[farhelm_testtrace::test]
    fn clone_core_verifies_target_under_cache_lock_before_any_git() {
        use std::os::fd::AsRawFd as _;
        let directory = tempfile::tempdir().unwrap();
        let cache = directory.path().join("state/acme/repo.git");
        let target = directory.path().join("removed-building");
        let git_marker = directory.path().join("git-started");
        let result = clone_from_repo_cache(
            &cache,
            "https://github.com/acme/repo.git",
            &target,
            CacheCleanup::Run,
            false,
            || {
                std::fs::write(&git_marker, "factory invoked").unwrap();
                std::process::Command::new("false")
            },
            || {
                let other = std::fs::OpenOptions::new()
                    .read(true)
                    .write(true)
                    .open(cache.with_extension("lock"))
                    .unwrap();
                assert_eq!(
                    unsafe { libc::flock(other.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) },
                    -1
                );
                assert_eq!(
                    std::io::Error::last_os_error().kind(),
                    std::io::ErrorKind::WouldBlock,
                    "verification must run while the clone core holds the same cache flock"
                );
                Err("deliberately removed target".into())
            },
            || panic!("an uncontended cache must not report a wait"),
        );
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("deliberately removed target")
        );
        assert!(
            !git_marker.exists(),
            "not even cache init may precede verification"
        );
        assert!(!target.exists());
        assert!(!cache.exists());
    }

    /// A cleanup-only attempt must use the cache's existing lock and foreground
    /// settings, without extending its checkout-use age. Contend through another
    /// open description at the Git factory boundary, then inspect the actual argv
    /// passed to the child and prove the guard was released after it returned.
    #[farhelm_testtrace::test]
    fn consolidation_core_locks_cache_and_preserves_checkout_use() {
        let directory = tempfile::tempdir().unwrap();
        let cache = directory.path().join("state/acme/repo.git");
        std::fs::create_dir_all(&cache).unwrap();
        let lock = crate::repo_cache::acquire(&cache).unwrap();
        let modified = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
        std::fs::File::open(cache.with_extension("lock"))
            .unwrap()
            .set_times(std::fs::FileTimes::new().set_modified(modified))
            .unwrap();
        let recorded_modified = lock.modified().unwrap();
        drop(lock);
        let other = crate::repo_cache::open_lock(&cache).unwrap();
        assert!(other.try_acquire().unwrap(), "premise: cache lock is free");
        drop(other);
        let argv = directory.path().join("cleanup-argv");
        consolidate_repo_cache(&cache, || {
            let other = crate::repo_cache::open_lock(&cache).unwrap();
            assert!(
                !other.try_acquire().unwrap(),
                "cleanup must hold the cache flock before Git"
            );
            let mut command = std::process::Command::new("/bin/sh");
            command
                .args(["-c", "printf '%s\\n' \"$@\" > \"$0\""])
                .arg(&argv);
            command
        })
        .unwrap();
        assert_eq!(
            std::fs::read_to_string(argv).unwrap(),
            format!(
                "-c\ngc.autoDetach=false\n-c\nmaintenance.autoDetach=false\n-c\ngc.autoPackLimit=10\n--git-dir\n{}\ngc\n--auto\n",
                cache.display()
            )
        );
        let other = crate::repo_cache::open_lock(&cache).unwrap();
        assert!(
            other.try_acquire().unwrap(),
            "cleanup must release the cache flock"
        );
        assert_eq!(other.modified().unwrap(), recorded_modified);
        assert!(cache.read_dir().unwrap().next().is_none());
    }

    /// Store the failed exec's error for the parent, then leave immediately.
    ///
    /// Nothing after `exec_launch_spec` may return to libtest: its normal
    /// bookkeeping can consult the process environment after the failed exec
    /// left that environment unsafe. The parent owns every assertion and
    /// treats either a failed write or an abnormal child exit as a test
    /// failure.
    fn finish_exec_failure_child(spec_path: &Path, error: &anyhow::Error) -> ! {
        let wrote_error = std::fs::write(
            exec_failure_child_result_path(spec_path),
            format!("{error:#}"),
        )
        .is_ok();
        // SAFETY: this is the disposable child process, after the result file
        // is complete. Skipping Rust and libtest cleanup is the point: either
        // may read the process-wide environment that failed exec invalidated.
        unsafe { libc::_exit(if wrote_error { 0 } else { 1 }) }
    }

    /// Keep a child's error report beside its spec without colliding with the
    /// durable `.status` sentinel the production shim writes.
    fn exec_failure_child_result_path(spec_path: &Path) -> PathBuf {
        spec_path.with_extension("child-error")
    }

    /// Run the ignored child helper as a single-purpose exec-failure process.
    ///
    /// `--exact` and `--ignored` are both load-bearing: a normal test run can
    /// never enter the child path because an unrelated caller happened to set
    /// one of its environment variables. The child writes the returned error
    /// to a file and calls `_exit`; this parent remains safe to inspect that
    /// output, the sentinel, and every original invariant.
    fn run_exec_failure_child(spec_path: &Path, kind: &str) -> String {
        let exe = std::env::current_exe().expect("locate the supervisor test binary");
        let run = std::process::Command::new(&exe)
            .args([
                "--exact",
                "launch::tests::exec_failure_child",
                "--ignored",
                "--nocapture",
            ])
            .env_remove(TRACE_DIR_VARIABLE)
            .env(EXEC_FAILURE_CHILD_SPEC, spec_path)
            .env(EXEC_FAILURE_CHILD_KIND, kind)
            .output()
            .unwrap_or_else(|error| panic!("re-running {exe:?}: {error}"));
        assert!(
            run.status.success(),
            "the exec-failure child must exit cleanly: status={:?}, stdout={}, stderr={}",
            run.status,
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        );
        std::fs::read_to_string(exec_failure_child_result_path(spec_path))
            .expect("the exec-failure child must leave its error report")
    }

    /// Where a recorded run keeps its test traces. Every child that this module
    /// re-runs the test binary as drops it.
    ///
    /// These children replace themselves with another program, call `_exit` or
    /// are killed, so they never reach the teardown that frees their trace slot.
    /// A run has a fixed number of slots, and once abandoned ones fill them,
    /// every later test's capture is incomplete and a test that reads its own
    /// capture fails. The parents own the verdict and keep their own traces.
    const TRACE_DIR_VARIABLE: &str = "FARHELM_TEST_TRACE_DIR";

    /// Drive one real failed exec, record its result for the parent, and exit.
    ///
    /// This is the only test that enters the unsafe post-exec-failure state.
    /// It is ignored during ordinary runs and invoked deliberately by
    /// [`run_exec_failure_child`] under its exact test name. The two modes
    /// cover the real filesystem and the sentinel-write fault seam without
    /// returning either case to libtest cleanup.
    #[farhelm_testtrace::test]
    #[ignore = "the child half of the exec-failure isolation tests"]
    fn exec_failure_child() {
        let spec_path = std::env::var_os(EXEC_FAILURE_CHILD_SPEC)
            .map(PathBuf::from)
            .expect("the parent must provide the child spec path");
        let kind = std::env::var(EXEC_FAILURE_CHILD_KIND)
            .expect("the parent must provide the child scenario");
        let error = match kind.as_str() {
            "real" => exec_launch_spec(&spec_path),
            "fail-at-write" => {
                struct FailAtWrite;
                impl crate::files::FaultSeam for FailAtWrite {
                    fn write(
                        &self,
                        _file: &mut std::fs::File,
                        _bytes: &[u8],
                    ) -> std::io::Result<()> {
                        Err(std::io::Error::other("injected sentinel-write failure"))
                    }
                }
                exec_launch_spec_with_seam(&spec_path, &FailAtWrite)
            }
            other => panic!("unknown exec-failure child scenario: {other}"),
        };
        finish_exec_failure_child(&spec_path, &error);
    }

    /// Replace only a disposable child with the real wrapper helper. Child-only
    /// environment wiring leaves the test runner untouched, including after exec fails.
    fn wrapped_launch_child_command(
        spec: &Path,
        farhelm_exe: &Path,
        wrapper: &[String],
    ) -> std::process::Command {
        let mut command = std::process::Command::new(std::env::current_exe().unwrap());
        command
            .args([
                "--exact",
                "launch::tests::wrapped_launch_child",
                "--ignored",
                "--nocapture",
            ])
            .env_remove(TRACE_DIR_VARIABLE)
            .env("FARHELM_WRAPPED_CHILD_SPEC", spec)
            .env("FARHELM_WRAPPED_CHILD_EXE", farhelm_exe)
            .env(
                "FARHELM_WRAPPED_CHILD_ARGV",
                serde_json::to_string(wrapper).unwrap(),
            );
        command
    }

    /// Exercise the production exec boundary without returning its failed-exec
    /// environment to libtest cleanup. A returned helper error means launch failure.
    #[farhelm_testtrace::test]
    #[ignore = "the child half of the wrapped-launch fixtures"]
    fn wrapped_launch_child() {
        let spec = PathBuf::from(std::env::var_os("FARHELM_WRAPPED_CHILD_SPEC").unwrap());
        let executable = PathBuf::from(std::env::var_os("FARHELM_WRAPPED_CHILD_EXE").unwrap());
        let wrapper: Vec<String> =
            serde_json::from_str(&std::env::var("FARHELM_WRAPPED_CHILD_ARGV").unwrap()).unwrap();
        let wrapper: Vec<_> = wrapper.into_iter().map(std::ffi::OsString::from).collect();
        let error = exec_wrapped_launch(&spec, &executable, &wrapper);
        eprintln!("{error:#}");
        // SAFETY: failed exec is isolated in this child; cleanup must not inspect
        // the process environment that CommandExt::exec may have invalidated.
        unsafe { libc::_exit(1) }
    }

    /// The wrapper sees a private waypoint before it runs, and receives the exact
    /// executable and spec after its own argv. Neither helper consumes the spec nor
    /// shell quoting of spaces and metacharacters may alter that handoff.
    #[farhelm_testtrace::test]
    fn wrapped_launch_marks_shell_handoff_then_execs_exact_wrapper_argv() {
        let tmp = tempfile::tempdir().unwrap();
        let spec = spec_path_for_launch(tmp.path(), "wrapped", 7);
        std::fs::create_dir_all(spec.parent().unwrap()).unwrap();
        std::fs::set_permissions(
            spec.parent().unwrap(),
            std::fs::Permissions::from_mode(0o700),
        )
        .unwrap();
        std::fs::write(&spec, b"unconsumed spec").unwrap();
        let waypoint = waypoint_path_for_spec(&spec);
        let executable = Path::new("/bundle/forward er'!$/farhelm");
        // A POSIX-shell fixture matches existing launch tests and inspects the
        // actual exec'd argv; a command-builder assertion alone cannot prove exec.
        let wrapper = vec![
            "/bin/sh".into(),
            "-c".into(),
            "test -f \"$1\" || exit 91; shift; printf '%s\\n' \"$@\"".into(),
            "wrapper-fixture".into(),
            waypoint.to_string_lossy().into_owned(),
            "literal ' !$ {}".into(),
        ];
        let output = wrapped_launch_child_command(&spec, executable, &wrapper)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        let expected = format!(
            "literal ' !$ {{}}\n{}\ninternal\nlaunch\n{}\n",
            executable.display(),
            spec.display()
        );
        assert!(
            String::from_utf8(output.stdout)
                .unwrap()
                .ends_with(&expected)
        );
        let metadata = std::fs::metadata(&waypoint).unwrap();
        assert_eq!(metadata.len(), 0);
        assert_eq!(metadata.permissions().mode() & 0o777, 0o600);
        assert_eq!(std::fs::read(&spec).unwrap(), b"unconsumed spec");
        assert!(!status_path_for_spec(&spec).exists());
    }

    /// A missing wrapper is an ordinary launch error with the OS errno, rather
    /// than a later ambiguous shell diagnosis; the shim has not consumed its spec.
    #[farhelm_testtrace::test]
    fn wrapped_launch_records_wrapper_exec_errno_without_consuming_spec() {
        let tmp = tempfile::tempdir().unwrap();
        let spec = spec_path_for_launch(tmp.path(), "missing-wrapper", 3);
        std::fs::create_dir_all(spec.parent().unwrap()).unwrap();
        std::fs::write(&spec, b"private spec").unwrap();
        let missing = tmp.path().join("absent-wrapper");
        assert!(!missing.try_exists().unwrap());
        let output = wrapped_launch_child_command(
            &spec,
            Path::new("/farhelm"),
            &[missing.to_string_lossy().into_owned()],
        )
        .output()
        .unwrap();
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let sentinel = std::fs::read_to_string(status_path_for_spec(&spec)).unwrap();
        assert_eq!(
            sentinel,
            format!(
                "Farhelm could not run the scope wrapper “{}”. {}.",
                missing.display(),
                std::io::Error::from_raw_os_error(libc::ENOENT)
            )
        );
        assert!(waypoint_path_for_spec(&spec).is_file());
        assert_eq!(std::fs::read(&spec).unwrap(), b"private spec");
    }

    /// An existing waypoint symlink must never be followed or accepted as proof
    /// of this invocation. Refusal leaves its target and the launch spec untouched.
    #[farhelm_testtrace::test]
    fn wrapped_launch_refuses_waypoint_symlinks() {
        let tmp = tempfile::tempdir().unwrap();
        let spec = spec_path_for_launch(tmp.path(), "symlink", 2);
        std::fs::create_dir_all(spec.parent().unwrap()).unwrap();
        std::fs::write(&spec, b"private spec").unwrap();
        let target = tmp.path().join("untouched");
        std::fs::write(&target, b"keep this").unwrap();
        let waypoint = waypoint_path_for_spec(&spec);
        std::os::unix::fs::symlink(&target, &waypoint).unwrap();
        assert!(
            std::fs::symlink_metadata(&waypoint)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        let output =
            wrapped_launch_child_command(&spec, Path::new("/farhelm"), &["/bin/true".into()])
                .output()
                .unwrap();
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(
            std::fs::read_to_string(status_path_for_spec(&spec))
                .unwrap()
                .contains("creating scope waypoint")
        );
        assert_eq!(std::fs::read(&target).unwrap(), b"keep this");
        assert!(
            std::fs::symlink_metadata(&waypoint)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(std::fs::read(&spec).unwrap(), b"private spec");
    }

    /// The ordinary case: no launch has ever failed for this session, so
    /// there is no sentinel file at all, and the reader must say so
    /// plainly rather than treating a missing file as any kind of error.
    #[farhelm_testtrace::test]
    fn read_launch_sentinel_is_none_when_nothing_was_ever_written() {
        let tmp = tempfile::tempdir().unwrap();
        let result = read_launch_sentinel(tmp.path(), "never-launched", 0).unwrap();
        assert_eq!(result, None);
    }

    /// Consuming malformed input still removes only the spec before parsing;
    /// failure evidence remains available, and a repeated consume cannot turn a
    /// disappeared input into success. The arbitrary filename needs no launch id.
    #[farhelm_testtrace::test]
    fn consuming_a_spec_preserves_sibling_evidence_and_rejects_absence() {
        let tmp = tempfile::tempdir().unwrap();
        let artifacts = LaunchArtifacts::from_spec_path(&tmp.path().join("unparsed.input"));
        std::fs::write(artifacts.spec(), b"not JSON").unwrap();
        std::fs::write(artifacts.status(), b"failure evidence").unwrap();
        std::fs::write(artifacts.waypoint(), b"").unwrap();
        assert_eq!(std::fs::read(artifacts.spec()).unwrap(), b"not JSON");
        assert!(artifacts.status().is_file() && artifacts.waypoint().is_file());

        artifacts.consume_spec().unwrap();

        assert!(!artifacts.spec().exists());
        assert_eq!(
            std::fs::read(artifacts.status()).unwrap(),
            b"failure evidence"
        );
        assert!(artifacts.waypoint().is_file());
        assert_eq!(
            artifacts.consume_spec().unwrap_err().kind(),
            std::io::ErrorKind::NotFound
        );
    }

    /// Common readers disagree about quoting. Forward only paths whose literal spelling
    /// survives colon splitting, word splitting, printf substitution and shell globbing.
    #[farhelm_testtrace::test]
    fn browser_forwarding_uses_a_literal_absolute_executable_or_omits_it() {
        assert_eq!(
            browser_forwarding_command(Path::new("/opt/farhelm/bin/farhelm")),
            Some("/opt/farhelm/bin/farhelm agent open-url -- %s".into())
        );
        for path in [
            "farhelm",
            "/opt/far helm",
            "/opt/far:helm",
            "/opt/far%helm",
            "/opt/far\\helm",
            "/opt/far'helm",
            "/opt/far\"helm",
            "/opt/far*helm",
            "/opt/far?helm",
            "/opt/far[helm]",
        ] {
            assert_eq!(browser_forwarding_command(Path::new(path)), None, "{path}");
        }
        // A log reader needs to identify the offending path even when
        // the character that stopped forwarding is invisible.
        assert_eq!(browser_forwarding_command(Path::new("/opt/a\nb")), None);
        let events = farhelm_testtrace::current_capture()
            .unwrap()
            .matching("not forwarding BROWSER")
            .unwrap();
        assert!(
            events
                .iter()
                .any(|event| event.fields["path"] == "/opt/a<U+000A>b"
                    && event.fields["reason"].contains("<U+000A>"))
        );
    }

    /// Forwarding is a fallback evaluated after shell startup, never a harness setting.
    /// Empty user values are intentional too, and preparation children receive no fallback.
    #[farhelm_testtrace::test]
    fn browser_forwarding_preserves_agent_environment_and_excludes_preparation() {
        let spec = LaunchSpec {
            claude_workspace_trust: false,
            records_grok_trust: false,
            restore_claude_endpoint: false,
            require_grok_build: false,
            scope_waypoint_expected: false,
            working_directory: None,
            argv: vec!["agent".into()],
            status_file: PathBuf::from("/tmp/status"),
            session_id: "session".into(),
            session_token: "token".into(),
            supervisor_sock: PathBuf::from("/tmp/sock"),
            farhelm_bin_dir: PathBuf::from("/opt/bin"),
            browser_command: Some("/opt/bin/farhelm agent open-url -- %s".into()),
            preparation: None,
            container: None,
            env: Vec::new(),
            protocol_stdio: false,
            profile: None,
        };
        let browser_override = |command: &std::process::Command| {
            command
                .get_envs()
                .find(|(key, _)| *key == "BROWSER")
                .map(|(_, value)| value.map(|v| v.to_owned()))
        };
        assert_eq!(
            browser_override(&agent_command_with_browser(&spec, None)),
            Some(Some(std::ffi::OsString::from(
                spec.browser_command.as_ref().unwrap()
            )))
        );
        for inherited in ["", "custom-browser --private %s"] {
            assert_eq!(
                browser_override(&agent_command_with_browser(&spec, Some(inherited.as_ref()))),
                None,
                "an inherited value must stay ambient without an overriding command.env"
            );
        }
        assert_eq!(browser_override(&launch_child_command("git", &spec)), None);
        let mut explicit = spec.clone();
        explicit
            .env
            .push(("BROWSER".into(), "fixture-browser".into()));
        assert_eq!(
            browser_override(&agent_command_with_browser(&explicit, None)),
            Some(Some("fixture-browser".into()))
        );
        let mut legacy = serde_json::to_value(&spec).unwrap();
        legacy.as_object_mut().unwrap().remove("browser_command");
        legacy.as_object_mut().unwrap().remove("working_directory");
        legacy
            .as_object_mut()
            .unwrap()
            .remove("claude_workspace_trust");
        legacy
            .as_object_mut()
            .unwrap()
            .remove("scope_waypoint_expected");
        let legacy: LaunchSpec = serde_json::from_value(legacy).unwrap();
        assert!(legacy.working_directory.is_none());
        assert!(legacy.browser_command.is_none());
        assert!(!legacy.scope_waypoint_expected);
        assert!(!legacy.claude_workspace_trust);
    }

    /// Explicit launch environment must not override the PWD established after
    /// directory entry. Exercise only the command environment in this shared process;
    /// the disposable helper's actual chdir is covered by the launch runtime tests.
    #[farhelm_testtrace::test]
    fn agent_command_sets_pwd_after_launch_environment() {
        let work = farhelm_teststate::tempdir().unwrap();
        // Use the canonical spelling supplied by the production builder, even
        // where the system temp directory itself is a symlink.
        let directory = std::fs::canonicalize(work.path()).unwrap();
        let spec = LaunchSpec {
            claude_workspace_trust: false,
            records_grok_trust: false,
            restore_claude_endpoint: false,
            require_grok_build: false,
            argv: vec!["/usr/bin/printenv".into(), "PWD".into()],
            scope_waypoint_expected: false,
            working_directory: Some(directory.clone()),
            status_file: work.path().join("unused.status"),
            session_id: "directory-test".into(),
            session_token: "credential".into(),
            supervisor_sock: work.path().join("unused.sock"),
            farhelm_bin_dir: PathBuf::from("/usr/bin"),
            browser_command: None,
            preparation: None,
            container: None,
            env: vec![("PWD".into(), "/wrong".into())],
            protocol_stdio: false,
            profile: None,
        };
        let output = agent_command(&spec).output().unwrap();
        assert!(output.status.success(), "{output:?}");
        let expected = format!("{}\n", directory.display());
        assert_eq!(String::from_utf8(output.stdout).unwrap(), expected);
    }

    /// The reader's whole reason to exist: surfacing exactly what
    /// [`exec_launch_spec`] left behind, at the SAME path
    /// [`spec_path_for_session`]/[`status_path_for_spec`] derive
    /// independently — proving the two sides of this contract (the
    /// writer inside the shim, the reader inside the supervisor) actually
    /// agree on where a launch's sentinel lives.
    #[farhelm_testtrace::test]
    fn read_launch_sentinel_reads_back_what_the_shim_wrote() {
        let tmp = tempfile::tempdir().unwrap();
        let id = "session-1";
        let spec_path = spec_path_for_launch(tmp.path(), id, 0);
        std::fs::create_dir_all(spec_path.parent().unwrap()).unwrap();
        let missing_binary = tmp.path().join("no-such-farhelm-test-binary");
        let spec = LaunchSpec {
            claude_workspace_trust: false,
            records_grok_trust: false,
            restore_claude_endpoint: false,
            require_grok_build: false,
            scope_waypoint_expected: false,
            working_directory: None,
            argv: vec![missing_binary.to_string_lossy().into_owned()],
            status_file: status_path_for_spec(&spec_path),
            session_id: id.to_string(),
            session_token: "test-token".to_string(),
            supervisor_sock: PathBuf::from("/tmp/supervisor.sock"),
            farhelm_bin_dir: PathBuf::from("/opt/farhelm/bin"),
            browser_command: None,
            preparation: None,
            container: None,
            env: Vec::new(),
            protocol_stdio: false,
            profile: None,
        };
        std::fs::write(&spec_path, serde_json::to_vec(&spec).unwrap()).unwrap();
        run_exec_failure_child(&spec_path, "real");

        // Compared against the file's FULL content, not merely `contains`:
        // the reader's whole job is to hand back exactly what is on disk,
        // and a substring check would not catch a reader that silently
        // truncated, trimmed, or otherwise mangled the bytes on the way
        // through.
        let status_path = status_path_for_spec(&spec_path);
        let on_disk = std::fs::read_to_string(&status_path).expect("sentinel must exist on disk");
        let sentinel = read_launch_sentinel(tmp.path(), id, 0)
            .expect("read must succeed")
            .expect("a sentinel must exist after the exec failure above");
        assert_eq!(
            sentinel, on_disk,
            "the reader must hand back the exact bytes the shim wrote, not a paraphrase"
        );
        assert!(sentinel.contains("Farhelm could not run"));
    }

    /// Item 17's directory case: the status path naming a DIRECTORY rather
    /// than a file is a different `read` failure than a plain permission
    /// error (`EISDIR`, not `EACCES`), and must get the same loud,
    /// contextual `Err` treatment as every other non-`NotFound` failure —
    /// never folded into `Ok(None)`, which would silently convert a real
    /// anomaly (something else has clobbered this launch's sentinel path)
    /// into "no launch failure known".
    #[farhelm_testtrace::test]
    fn read_launch_sentinel_reports_a_directory_at_the_status_path_loudly() {
        let tmp = tempfile::tempdir().unwrap();
        let id = "session-dir";
        let status_path = status_path_for_spec(&spec_path_for_launch(tmp.path(), id, 0));
        std::fs::create_dir_all(&status_path).unwrap();

        let err = read_launch_sentinel(tmp.path(), id, 0)
            .expect_err("a directory at the sentinel path must be a hard error, not absence");
        assert!(
            format!("{err:#}").contains("reading launch sentinel"),
            "must name what it was doing, not just relay a bare OS error: {err:#}"
        );
    }

    /// Item 20: the shim never writes an empty report (every
    /// `record_launch_failure` call site passes a real message), so an
    /// empty or pure-whitespace sentinel is corrupt state — the same class
    /// of anomaly as invalid UTF-8 — and must be refused just as loudly,
    /// not treated as "no sentinel" (`Ok(None)`) nor as an empty-but-valid
    /// detail string.
    #[farhelm_testtrace::test]
    fn read_launch_sentinel_rejects_empty_and_whitespace_only_content() {
        let tmp = tempfile::tempdir().unwrap();
        for (id, content) in [("empty", ""), ("blank", "   \n\t  ")] {
            let status_path = status_path_for_spec(&spec_path_for_launch(tmp.path(), id, 0));
            std::fs::create_dir_all(status_path.parent().unwrap()).unwrap();
            std::fs::write(&status_path, content).unwrap();

            let err = read_launch_sentinel(tmp.path(), id, 0)
                .expect_err("an empty or whitespace-only sentinel must be a hard error");
            assert!(
                format!("{err:#}").contains("empty or pure whitespace"),
                "{id}: {err:#}"
            );
        }
    }

    /// The loud half of the reader's contract (its own docs): a sentinel
    /// that fails to decode as UTF-8 is exactly the anomaly the
    /// durability-bearing write tier is supposed to make impossible, so
    /// it must come back as `Err`, never be folded into `Ok(None)` as if
    /// nothing had ever gone wrong. A silent "no sentinel" here would let
    /// a genuine launch failure read back as a plain, wrong `Exited`.
    #[farhelm_testtrace::test]
    fn read_launch_sentinel_refuses_to_treat_invalid_utf8_as_absent() {
        let tmp = tempfile::tempdir().unwrap();
        let id = "session-2";
        let status_path = status_path_for_spec(&spec_path_for_launch(tmp.path(), id, 0));
        std::fs::create_dir_all(status_path.parent().unwrap()).unwrap();
        std::fs::write(&status_path, [0xff, 0xfe, 0xfd]).unwrap();

        let err = read_launch_sentinel(tmp.path(), id, 0)
            .expect_err("invalid UTF-8 must be a hard error, not a silent absence");
        assert!(format!("{err:#}").contains("not valid UTF-8"));
    }

    /// A missing login shell fails before shell startup can set PATH.
    /// Name that step and preserve the OS explanation without suggesting
    /// changes to the agent or the shell's startup files.
    #[farhelm_testtrace::test]
    fn formatter_names_the_login_shell_without_agent_install_advice() {
        let error = std::io::Error::from_raw_os_error(libc::ENOENT);
        assert_eq!(
            format_exec_failure(ExecStep::LoginShell, "/bin/zsh".as_ref(), &error),
            format!("Farhelm could not start the login shell “/bin/zsh”. {error}.")
        );
    }

    /// The shim's own end-to-end path from a spec on disk to a durable
    /// sentinel: an argv0 GUARANTEED not to exist (a name inside this
    /// test's own fresh tempdir, never created — item 23: the old version
    /// of this test used a hardcoded `/nonexistent/...` path that the
    /// real filesystem is never actually guaranteed to lack) makes the
    /// real `exec` fail with `ENOENT`, and this pins that the sentinel
    /// [`exec_launch_spec`] leaves behind is exactly what a later
    /// classifier will read — 0600, containing the errno, at the path the
    /// spec named — via the same code path production uses, not a
    /// synthetic call into `crate::files` directly.
    #[farhelm_testtrace::test]
    fn exec_launch_spec_writes_a_durable_sentinel_on_exec_failure() {
        let tmp = tempfile::tempdir().unwrap();
        let spec_path = tmp.path().join("spec.json");
        let missing_binary = tmp.path().join("no-such-farhelm-test-binary");
        let spec = LaunchSpec {
            claude_workspace_trust: false,
            records_grok_trust: false,
            restore_claude_endpoint: false,
            require_grok_build: false,
            scope_waypoint_expected: false,
            working_directory: Some(tmp.path().to_path_buf()),
            argv: vec![missing_binary.to_string_lossy().into_owned()],
            status_file: status_path_for_spec(&spec_path),
            session_id: "test-session".to_string(),
            session_token: "test-token".to_string(),
            supervisor_sock: PathBuf::from("/tmp/supervisor.sock"),
            farhelm_bin_dir: PathBuf::from("/opt/farhelm/bin"),
            browser_command: None,
            preparation: None,
            container: None,
            env: Vec::new(),
            protocol_stdio: false,
            profile: None,
        };
        std::fs::write(&spec_path, serde_json::to_vec(&spec).unwrap()).unwrap();

        assert!(!missing_binary.try_exists().unwrap());
        let rendered = run_exec_failure_child(&spec_path, "real");
        assert!(
            rendered.contains("Farhelm could not run"),
            "error chain should surface the exec-failure report: {rendered}"
        );
        assert!(
            !rendered.contains("working folder") && !rendered.contains("working directory"),
            "successful directory entry must not mislabel a missing program: {rendered}"
        );

        let status_path = status_path_for_spec(&spec_path);
        let content = std::fs::read_to_string(&status_path).unwrap();
        assert!(
            content.contains("Farhelm could not run")
                && content.contains(&missing_binary.to_string_lossy()[..])
                && content.contains("Check the path")
                && !content.contains("PATH")
                && content.contains(&std::io::Error::from_raw_os_error(libc::ENOENT).to_string()),
            "sentinel content must name the exec failure and the argv0 that failed: {content:?}"
        );
        let mode = std::fs::metadata(&status_path)
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600, "sentinel must be 0600, got {mode:o}");
        assert!(
            !LaunchArtifacts::from_spec_path(&spec_path)
                .handoff()
                .exists()
        );

        // The spec itself must always be gone by this point, success or
        // failure — it carries the agent's full command line.
        assert!(
            !spec_path.exists(),
            "launch spec must be unlinked once read"
        );
    }

    /// Entry failure is recorded before trying the agent, even if that program
    /// is also missing. This distinguishes the directory diagnosis from exec's
    /// identical ENOENT and keeps the failure visible through the durable sentinel.
    #[farhelm_testtrace::test]
    fn exec_launch_spec_names_a_directory_only_when_entry_fails() {
        let tmp = tempfile::tempdir().unwrap();
        let spec_path = tmp.path().join("spec.json");
        let directory = tmp.path().join("missing-directory");
        let spec = LaunchSpec {
            claude_workspace_trust: false,
            records_grok_trust: false,
            restore_claude_endpoint: false,
            require_grok_build: false,
            scope_waypoint_expected: false,
            working_directory: Some(directory.clone()),
            argv: vec![tmp.path().join("missing-agent").to_str().unwrap().into()],
            status_file: status_path_for_spec(&spec_path),
            session_id: "test-session".into(),
            session_token: "test-token".into(),
            supervisor_sock: tmp.path().join("supervisor.sock"),
            farhelm_bin_dir: tmp.path().into(),
            browser_command: None,
            preparation: None,
            container: None,
            env: Vec::new(),
            protocol_stdio: false,
            profile: None,
        };
        assert!(
            !directory.exists(),
            "premise: the launch directory is absent"
        );
        std::fs::write(&spec_path, serde_json::to_vec(&spec).unwrap()).unwrap();
        let rendered = run_exec_failure_child(&spec_path, "real");
        let sentinel = std::fs::read_to_string(status_path_for_spec(&spec_path)).unwrap();
        for report in [&rendered, &sentinel] {
            assert!(
                report.contains("could not enter working directory"),
                "{report}"
            );
            assert!(report.contains(directory.to_str().unwrap()), "{report}");
            assert!(!report.contains("Farhelm could not run"), "{report}");
        }
    }

    /// Spec (R-20EX4, R-NNCYK): a directly integrated agent's checkout preparation
    /// runs Git, and its configured post-clone command, with Git's terminal
    /// prompts off, while a terminal agent's keeps them on (its post-clone
    /// command keeps the session's environment as it is).
    ///
    /// Why: a direct agent's preparation has no terminal (its stdin is
    /// `/dev/null` and its output becomes notices), so a credential prompt
    /// would hang the start with nobody able to answer, where a terminal
    /// agent's user types the answer into the session's own terminal.
    #[farhelm_testtrace::test]
    fn git_preparation_prompts_only_when_the_launch_has_a_terminal() {
        let spec = |protocol_stdio| LaunchSpec {
            claude_workspace_trust: false,
            records_grok_trust: false,
            restore_claude_endpoint: false,
            require_grok_build: false,
            scope_waypoint_expected: false,
            working_directory: None,
            argv: vec!["agent".to_string()],
            status_file: PathBuf::from("/tmp/launch.status"),
            session_id: "test-session".to_string(),
            session_token: "test-token".to_string(),
            supervisor_sock: PathBuf::from("/tmp/supervisor.sock"),
            farhelm_bin_dir: PathBuf::from("/opt/farhelm/bin"),
            browser_command: None,
            preparation: None,
            container: None,
            env: Vec::new(),
            protocol_stdio,
            profile: None,
        };
        let prompt = |protocol_stdio| {
            git_preparation_command(&spec(protocol_stdio))
                .get_envs()
                .find(|(name, _)| *name == "GIT_TERMINAL_PROMPT")
                .and_then(|(_, value)| value)
                .map(|value| value.to_string_lossy().into_owned())
        };
        assert_eq!(prompt(false).as_deref(), Some("1"));
        assert_eq!(prompt(true).as_deref(), Some("0"));

        // `get_envs` reports a removed variable as `(name, None)`, so the
        // terminal agent's case asks whether the name appears at all:
        // "left as it is" means neither set nor removed.
        let hook_prompt = |protocol_stdio| {
            post_clone_command("/bin/sh", "make setup", &spec(protocol_stdio))
                .get_envs()
                .find(|(name, _)| *name == "GIT_TERMINAL_PROMPT")
                .map(|(_, value)| value.map(|set| set.to_string_lossy().into_owned()))
        };
        assert_eq!(
            hook_prompt(false),
            None,
            "a terminal agent's hook is left as it is"
        );
        assert_eq!(hook_prompt(true), Some(Some("0".to_string())));
    }

    /// The EACCES half of "exec fails" (item 23), distinct from the
    /// ENOENT case above: a real, existing file with no execute bit set
    /// at all makes `exec` fail for a completely different reason
    /// (permissions, not absence), and both must classify identically —
    /// a durable sentinel naming the failure, never a silent "exited".
    #[farhelm_testtrace::test]
    fn exec_launch_spec_writes_a_durable_sentinel_on_a_non_executable_file() {
        let tmp = tempfile::tempdir().unwrap();
        let spec_path = tmp.path().join("spec.json");
        let non_executable = tmp.path().join("not-executable");
        std::fs::write(&non_executable, b"not a real binary").unwrap();
        std::fs::set_permissions(&non_executable, std::fs::Permissions::from_mode(0o600)).unwrap();
        let spec = LaunchSpec {
            claude_workspace_trust: false,
            records_grok_trust: false,
            restore_claude_endpoint: false,
            require_grok_build: false,
            scope_waypoint_expected: false,
            working_directory: None,
            argv: vec![non_executable.to_string_lossy().into_owned()],
            status_file: status_path_for_spec(&spec_path),
            session_id: "test-session".to_string(),
            session_token: "test-token".to_string(),
            supervisor_sock: PathBuf::from("/tmp/supervisor.sock"),
            farhelm_bin_dir: PathBuf::from("/opt/farhelm/bin"),
            browser_command: None,
            preparation: None,
            container: None,
            env: Vec::new(),
            protocol_stdio: false,
            profile: None,
        };
        std::fs::write(&spec_path, serde_json::to_vec(&spec).unwrap()).unwrap();

        let mode = std::fs::metadata(&non_executable)
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o111, 0);
        let rendered = run_exec_failure_child(&spec_path, "real");
        assert!(rendered.contains("Permission was denied"));

        let content = std::fs::read_to_string(status_path_for_spec(&spec_path)).unwrap();
        assert!(
            content.contains(&non_executable.to_string_lossy()[..])
                && content.contains("Permission was denied")
                && content.contains("Check that the file is executable")
                && content.contains(&std::io::Error::from_raw_os_error(libc::EACCES).to_string()),
            "a non-executable target must still classify as a recorded exec failure: {content:?}"
        );
    }

    /// Item 21's core regression: a MISSING spec (the login shell reached
    /// the shim, but the spec file it names is simply not there — a
    /// supervisor-side bug, a race, or a sweep gone wrong) must still
    /// leave a durable sentinel behind at the path derived from the spec
    /// path alone. Before this fix, `exec_launch_spec` returned bare on a
    /// read failure with NOTHING written anywhere — invisible to any
    /// later classifier, silently converting what should be "error" into
    /// "exited" (there being no evidence of a launch attempt at all).
    #[farhelm_testtrace::test]
    fn exec_launch_spec_records_a_sentinel_for_a_missing_spec() {
        let tmp = tempfile::tempdir().unwrap();
        let spec_path = tmp.path().join("spec.json");
        // Never created: this is the whole point of the test.

        let err = exec_launch_spec(&spec_path);
        assert!(format!("{err:#}").contains("unreadable"));

        let status_path = status_path_for_spec(&spec_path);
        let content = std::fs::read_to_string(&status_path).unwrap();
        assert!(
            content.contains("unreadable"),
            "a missing spec must still leave a durable failure sentinel: {content:?}"
        );
    }

    /// Item 21's other core regression: a spec that EXISTS but is not
    /// valid JSON (truncated, corrupted, or simply garbage) must ALSO
    /// leave a durable sentinel — the failure is discovered only after
    /// parsing, but the destination path is derived from `spec_path`
    /// alone (never from the unparseable content), so it is known
    /// regardless of how badly the JSON is broken.
    #[farhelm_testtrace::test]
    fn exec_launch_spec_records_a_sentinel_for_a_malformed_spec() {
        let tmp = tempfile::tempdir().unwrap();
        let spec_path = tmp.path().join("spec.json");
        std::fs::write(&spec_path, b"this is not json").unwrap();

        let err = exec_launch_spec(&spec_path);
        assert!(format!("{err:#}").contains("malformed"));

        let content = std::fs::read_to_string(status_path_for_spec(&spec_path)).unwrap();
        assert!(content.contains("malformed"));
        // Malformed-but-present specs are still unlinked before parsing
        // is attempted — see the function's own docs on why.
        assert!(!spec_path.exists());
    }

    /// A delayed pre-upgrade shim cannot reinterpret its container argv as a
    /// host launch. Its rejection precedes checkout preparation and directory
    /// entry, and leaves the ordinary durable failure evidence for settlement.
    #[farhelm_testtrace::test]
    fn a_queued_retired_container_spec_never_executes_on_the_host() {
        let root = tempfile::tempdir().unwrap();
        let spec_path = root.path().join("queued.json");
        let ran = root.path().join("agent-ran");
        let preparation_state = root.path().join("preparation.json");
        let spec = LaunchSpec {
            claude_workspace_trust: false,
            records_grok_trust: false,
            restore_claude_endpoint: false,
            require_grok_build: false,
            scope_waypoint_expected: false,
            working_directory: Some(root.path().join("missing-directory")),
            argv: vec![
                "/bin/sh".into(),
                "-c".into(),
                ": > \"$1\"".into(),
                "retirement-test".into(),
                ran.to_string_lossy().into_owned(),
            ],
            status_file: status_path_for_spec(&spec_path),
            session_id: "retired-session".into(),
            session_token: "retired-token".into(),
            supervisor_sock: root.path().join("supervisor.sock"),
            farhelm_bin_dir: root.path().into(),
            browser_command: None,
            preparation: Some(CheckoutPreparation {
                working_copy_id: uuid::Uuid::new_v4().to_string(),
                clone_url: "https://example.invalid/owner/repo.git".into(),
                repo_cache_path: root.path().join("cache"),
                cwd: root
                    .path()
                    .join("missing-checkout")
                    .to_string_lossy()
                    .into_owned(),
                directory_device: 0,
                directory_inode: 0,
                post_clone: None,
                keep_spare: false,
                shell: "/bin/sh".into(),
                state_path: preparation_state.clone(),
            }),
            container: None,
            env: Vec::new(),
            protocol_stdio: false,
            profile: None,
        };
        let mut queued = serde_json::to_value(&spec).unwrap();
        queued["container"] =
            serde_json::json!({ "ticket_path": root.path().join("old-ticket.json") });
        assert!(
            serde_json::from_value::<LaunchSpec>(queued.clone())
                .unwrap()
                .container
                .is_some()
        );
        std::fs::write(&spec_path, serde_json::to_vec(&queued).unwrap()).unwrap();
        assert!(!ran.exists() && !preparation_state.exists());

        let report = run_exec_failure_child(&spec_path, "real");

        assert!(
            report.contains(crate::container::RETIRED_MESSAGE),
            "{report}"
        );
        assert!(!ran.exists());
        assert!(
            !preparation_state.exists(),
            "refusal must precede checkout preparation"
        );
        assert!(!spec_path.exists());
        assert!(
            std::fs::read_to_string(status_path_for_spec(&spec_path))
                .unwrap()
                .contains("retired")
        );
    }

    /// The empty-argv case, the one launch-failure class that was ALREADY
    /// reachable from valid JSON before item 21: it must get the same
    /// durable-sentinel treatment as every other failure branch, not the
    /// bare unrecorded error the pre-fix code returned.
    #[farhelm_testtrace::test]
    fn exec_launch_spec_records_a_sentinel_for_empty_argv() {
        let tmp = tempfile::tempdir().unwrap();
        let spec_path = tmp.path().join("spec.json");
        let spec = LaunchSpec {
            claude_workspace_trust: false,
            records_grok_trust: false,
            restore_claude_endpoint: false,
            require_grok_build: false,
            scope_waypoint_expected: false,
            working_directory: None,
            argv: vec![],
            status_file: status_path_for_spec(&spec_path),
            session_id: "test-session".to_string(),
            session_token: "test-token".to_string(),
            supervisor_sock: PathBuf::from("/tmp/supervisor.sock"),
            farhelm_bin_dir: PathBuf::from("/opt/farhelm/bin"),
            browser_command: None,
            preparation: None,
            container: None,
            env: Vec::new(),
            protocol_stdio: false,
            profile: None,
        };
        std::fs::write(&spec_path, serde_json::to_vec(&spec).unwrap()).unwrap();

        let err = exec_launch_spec(&spec_path);
        assert!(format!("{err:#}").contains("empty argv"));

        let content = std::fs::read_to_string(status_path_for_spec(&spec_path)).unwrap();
        assert!(content.contains("empty argv"));
    }

    /// The seam-injectable real call site (items 7/8): a failure injected
    /// into the sentinel write ITSELF, driven through
    /// [`exec_launch_spec_with_seam`] — the actual production shim
    /// logic, not a standalone call into `crate::files` — must still
    /// leave the shim's own error naming the exec failure (the root cause
    /// the caller most needs), with the write failure folded in as
    /// additional context, and must never leave a torn sentinel: absent
    /// before the write's publish step, complete at or after it. This
    /// supersedes the earlier, generic-duplicate version of this test
    /// that bypassed the shim entirely.
    #[farhelm_testtrace::test]
    fn exec_launch_spec_with_seam_reports_both_failures_without_a_torn_sentinel() {
        let tmp = tempfile::tempdir().unwrap();
        let spec_path = tmp.path().join("spec.json");
        let missing_binary = tmp.path().join("no-such-farhelm-test-binary");
        let spec = LaunchSpec {
            claude_workspace_trust: false,
            records_grok_trust: false,
            restore_claude_endpoint: false,
            require_grok_build: false,
            scope_waypoint_expected: false,
            working_directory: None,
            argv: vec![missing_binary.to_string_lossy().into_owned()],
            status_file: status_path_for_spec(&spec_path),
            session_id: "test-session".to_string(),
            session_token: "test-token".to_string(),
            supervisor_sock: PathBuf::from("/tmp/supervisor.sock"),
            farhelm_bin_dir: PathBuf::from("/opt/farhelm/bin"),
            browser_command: None,
            preparation: None,
            container: None,
            env: Vec::new(),
            protocol_stdio: false,
            profile: None,
        };
        std::fs::write(&spec_path, serde_json::to_vec(&spec).unwrap()).unwrap();

        let rendered = run_exec_failure_child(&spec_path, "fail-at-write");
        assert!(
            rendered.contains("Farhelm could not run"),
            "the exec failure remains the reported root cause: {rendered}"
        );
        assert!(
            rendered.contains("could not record launch failure"),
            "the sentinel write's own failure must be surfaced too: {rendered}"
        );
        assert!(
            !status_path_for_spec(&spec_path).exists(),
            "a failure injected at the write step must never publish a torn sentinel"
        );
    }

    /// The window command shape is a contract with R-ZBF29 and R-0FF8E:
    /// login + interactive + exec-shim, exactly.
    /// `-i` is the load-bearing flag (bare `-c` skips rc files), so a
    /// regression that drops it must fail here.
    #[farhelm_testtrace::test]
    fn window_command_is_login_interactive_exec_shim() {
        let cmd = window_command(
            "/bin/bash",
            Path::new("/opt/farhelm"),
            Path::new("/state/launch/abc.json"),
            Vec::new(),
        );
        assert_eq!(cmd[0..4], ["/bin/bash", "-l", "-i", "-c"]);
        assert_eq!(
            cmd[4],
            "exec '/opt/farhelm' 'internal' 'launch' '/state/launch/abc.json'"
        );
    }

    /// Why this matters: the launch script runs under the user's interactive
    /// login shell (`-l -i -c`), which brace-expands and history-expands
    /// unquoted words, and the executable and spec paths come from `$HOME`
    /// and state-directory flags Farhelm does not choose.
    ///
    /// Specification: paths containing braces, `!`, `$`, spaces, and single
    /// quotes reach the launch as exactly one word each when the script runs
    /// through a real `sh -c` (and `bash -i -c` when bash is installed).
    #[cfg(unix)]
    #[farhelm_testtrace::test]
    fn window_command_passes_hostile_paths_through_the_shell_verbatim() {
        let exe = "/home/u/a{1,2} dir/it's!$HOME/farhelm";
        let spec = "/state/{x,y}/launch!/abc.json";
        let cmd = window_command("/bin/sh", Path::new(exe), Path::new(spec), Vec::new());
        // Swap `exec` for printing the argv the shell would have exec'd.
        let script = cmd[4].replacen("exec ", "printf '%s\\n' ", 1);
        for (shell, flags) in [("sh", vec!["-c"]), ("bash", vec!["-i", "-c"])] {
            let Ok(out) = std::process::Command::new(shell)
                .args(&flags)
                .arg(&script)
                .env("HOME", "/nonexistent")
                .output()
            else {
                assert_ne!(shell, "sh", "a POSIX sh is required for this test");
                continue;
            };
            assert!(out.status.success(), "{shell} rejected {script:?}");
            let words: Vec<&str> = std::str::from_utf8(&out.stdout).unwrap().lines().collect();
            assert_eq!(
                words,
                [exe, "internal", "launch", spec],
                "{shell} must see each path as one verbatim word"
            );
        }
    }

    /// The shim's window command writes NOTHING to the terminal before the
    /// `exec` — R-YHMHC's rule that Farhelm must never paint a captured
    /// screen back ahead of a new process (a launch "preamble" once did
    /// exactly that from inside the shim). Pinned structurally rather than
    /// by full-string equality so incidental argv growth cannot rot it:
    /// the `-c` script must BE a single `exec` command — it starts with
    /// `exec ` and contains no separator that could smuggle an earlier
    /// command (and therefore an earlier terminal write) in front of it.
    /// Exercised with a scope prefix, the one thing that legitimately
    /// splices into the command, to show it lands after the `exec` word
    /// rather than as a command of its own.
    #[farhelm_testtrace::test]
    fn window_command_script_runs_nothing_before_the_exec() {
        let cmd = window_command(
            "/bin/bash",
            Path::new("/opt/farhelm"),
            Path::new("/state/launch/abc.json"),
            vec!["systemd-run".to_string(), "--scope".to_string()],
        );
        let script = &cmd[4];
        assert!(
            script.starts_with("exec "),
            "the shim script's first and only command must be the exec: {script:?}"
        );
        for separator in [";", "&&", "||", "\n", "|", "`", "$("] {
            assert!(
                !script.contains(separator),
                "the shim script must be a single command with no {separator:?} that could \
                 run anything (or write anything to the terminal) before the exec: {script:?}"
            );
        }
    }

    /// Spec: a launch's own environment (`LaunchSpec.env`, the reporter
    /// settings `{farhelm_args}` expansion produced) reaches the agent and
    /// wins over the same variable inherited from the supervisor, while
    /// the preparation children (git, the post-clone hook) never get it.
    ///
    /// Why: R-SRHNS moved reporter settings for new launches out of the
    /// command line, so this field is the only way they reach the agent; an
    /// inherited value from a nested supervisor naming another executable
    /// must not survive, and a clone or user hook has no use for them.
    #[farhelm_testtrace::test]
    fn a_launchs_own_environment_reaches_only_the_agent_and_wins() {
        let spec = LaunchSpec {
            claude_workspace_trust: false,
            records_grok_trust: false,
            restore_claude_endpoint: false,
            require_grok_build: false,
            scope_waypoint_expected: false,
            working_directory: None,
            argv: vec!["pi".to_string()],
            status_file: PathBuf::from("/tmp/status"),
            session_id: "session-7".to_string(),
            session_token: "private-token".to_string(),
            supervisor_sock: PathBuf::from("/run/user/1000/farhelm.sock"),
            farhelm_bin_dir: PathBuf::from("/opt/farhelm/bin"),
            browser_command: None,
            preparation: None,
            container: None,
            env: vec![(
                PI_REPORTER_EXE_ENV_VAR.to_string(),
                "/opt/farhelm/bin/farhelm".to_string(),
            )],
            protocol_stdio: false,
            profile: None,
        };
        let value_of = |command: &std::process::Command| {
            command
                .get_envs()
                .find(|(name, _)| *name == std::ffi::OsStr::new(PI_REPORTER_EXE_ENV_VAR))
                .map(|(_, value)| value.map(|value| value.to_string_lossy().into_owned()))
        };
        assert_eq!(
            value_of(&agent_command(&spec)),
            Some(Some("/opt/farhelm/bin/farhelm".to_string())),
            "set after the scrub, so this launch's value is the one the agent sees"
        );
        assert_eq!(
            value_of(&launch_child_command("git", &spec)),
            Some(None),
            "a preparation child gets the variable removed, not this launch's value"
        );
    }

    /// The final exec receives the session credential and the exact socket
    /// that minted it; neither may depend on a guessed state-directory path.
    #[farhelm_testtrace::test]
    fn agent_command_injects_the_spawn_contract() {
        let spec = LaunchSpec {
            claude_workspace_trust: false,
            records_grok_trust: false,
            restore_claude_endpoint: false,
            require_grok_build: false,
            scope_waypoint_expected: false,
            working_directory: None,
            argv: vec!["agent".to_string()],
            status_file: PathBuf::from("/tmp/status"),
            session_id: "session-7".to_string(),
            session_token: "private-token".to_string(),
            supervisor_sock: PathBuf::from("/run/user/1000/farhelm.sock"),
            farhelm_bin_dir: PathBuf::from("/opt/farhelm/bin"),
            browser_command: None,
            preparation: None,
            container: None,
            env: Vec::new(),
            protocol_stdio: false,
            profile: None,
        };
        let command = agent_command(&spec);
        let env = command
            .get_envs()
            .map(|(name, value)| {
                (
                    name.to_string_lossy().into_owned(),
                    value.map(|value| value.to_string_lossy().into_owned()),
                )
            })
            .collect::<std::collections::HashMap<_, _>>();
        assert_eq!(
            env.get(SESSION_ID_ENV_VAR).and_then(Option::as_deref),
            Some("session-7")
        );
        assert_eq!(
            env.get(SESSION_TOKEN_ENV_VAR).and_then(Option::as_deref),
            Some("private-token")
        );
        assert_eq!(
            env.get(SUPERVISOR_SOCK_ENV_VAR).and_then(Option::as_deref),
            Some("/run/user/1000/farhelm.sock")
        );
        assert_eq!(
            env.get("COLORTERM").and_then(Option::as_deref),
            Some("truecolor")
        );
        assert_eq!(env.get(TAB_ID_ENV_VAR), Some(&None));
        assert!(
            env.get("PATH")
                .and_then(Option::as_deref)
                .is_some_and(
                    |path| path == "/opt/farhelm/bin" || path.starts_with("/opt/farhelm/bin:")
                ),
            "the running binary's directory must win PATH resolution"
        );

        // The login shell can set terminal variables again. Test
        // that both preparation and the final agent clear them.
        let mut direct = spec;
        direct.protocol_stdio = true;
        for command in [launch_child_command("git", &direct), agent_command(&direct)] {
            for key in ["TERM", "COLORTERM"] {
                assert_eq!(
                    command
                        .get_envs()
                        .find(|(name, _)| *name == key)
                        .map(|(_, v)| v),
                    Some(None)
                );
            }
        }
    }

    /// The cgroup wrapper (PLAN_M3.md item 10) must land BETWEEN the
    /// waypoint helper and the shim, leaving both ends of the chain exactly
    /// as they were: the login shell still outermost (the environment
    /// contract), the shim still `exec`ing the agent (the sentinel
    /// contract). A prefix that wrapped the shell instead, or that
    /// displaced the `exec`, would break one of the two silently.
    #[farhelm_testtrace::test]
    fn a_scope_prefix_wraps_only_the_shim_invocation() {
        // A hand-written prefix, not one from `ScopeManager`: what is under
        // test here is the COMPOSITION (where the prefix lands in the chain),
        // and the manager's own flag list has its own test — against the real
        // probed binary, which is the only place that list means anything.
        let prefix: Vec<String> = ["systemd-run", "--user", "--scope", "--collect", "--quiet"]
            .iter()
            .map(|s| s.to_string())
            .chain(["--unit=farhelm-abc-0.scope".to_string(), "--".to_string()])
            .collect();
        let cmd = window_command(
            "/bin/bash",
            Path::new("/opt/farhelm"),
            Path::new("/state/launch/abc.0.json"),
            prefix,
        );
        assert_eq!(cmd[0..4], ["/bin/bash", "-l", "-i", "-c"]);
        // Asserted through the SHELL's own parser rather than on the raw
        // string: `shell_words` quotes `--unit=...` (its safe-character
        // set excludes `=`), which is harmless — the shell strips the
        // quotes — but would make a literal comparison a test of the
        // quoting library rather than of this function's composition.
        let parsed = shell_words::split(&cmd[4]).expect("shell-parseable");
        assert_eq!(
            parsed,
            vec![
                "exec",
                "/opt/farhelm",
                "internal",
                "launch-wrapped",
                "/state/launch/abc.0.json",
                "--farhelm-exe",
                "/opt/farhelm",
                "--",
                "systemd-run",
                "--user",
                "--scope",
                "--collect",
                "--quiet",
                "--unit=farhelm-abc-0.scope",
                "--",
            ]
        );
    }

    /// Tabs enforce entry before shell startup without a shell-parsed payload.
    /// Folder and shell paths remain individual arguments, including metacharacters.
    #[farhelm_testtrace::test]
    fn tab_window_command_enters_directory_before_login_shell() {
        assert_eq!(
            tab_window_command(
                "/bin/zsh",
                Path::new("/opt/farhelm"),
                "/work a'{}",
                Vec::new()
            ),
            vec![
                "/opt/farhelm",
                "internal",
                "tab-shell",
                "--",
                "/work a'{}",
                "/bin/zsh",
            ]
        );
    }

    /// The tab scope wraps the SHELL, where the agent's wraps only the
    /// shim — the asymmetry `tab_window_command`'s docs argue for, pinned
    /// here so it reads as a decision rather than as a bug the next reader
    /// "fixes" into symmetry with `window_command`. A prefix that ended up
    /// inside or after the shell would leave the tab's own shell outside
    /// the cgroup, which is exactly the process close promises to kill.
    #[farhelm_testtrace::test]
    fn a_tab_scope_prefix_wraps_the_shell_itself() {
        let prefix: Vec<String> = ["systemd-run", "--user", "--scope", "--"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(
            tab_window_command("/bin/bash", Path::new("/opt/farhelm"), "/work", prefix),
            vec![
                "systemd-run",
                "--user",
                "--scope",
                "--",
                "/opt/farhelm",
                "internal",
                "tab-shell",
                "--",
                "/work",
                "/bin/bash",
            ]
        );
    }

    /// A state dir under a path with spaces or quotes must still produce
    /// a command the shell parses as one argument — otherwise sessions
    /// fail to launch on perfectly legal home directories.
    #[farhelm_testtrace::test]
    fn window_command_quotes_hostile_paths() {
        let cmd = window_command(
            "/bin/zsh",
            Path::new("/opt/far helm"),
            Path::new("/state/it's/abc.json"),
            Vec::new(),
        );
        let parsed = shell_words::split(&cmd[4]).expect("shell-parseable");
        assert_eq!(
            parsed,
            vec![
                "exec",
                "/opt/far helm",
                "internal",
                "launch",
                "/state/it's/abc.json"
            ]
        );
    }

    /// The shell-resolution chain exists for systemd user services older
    /// than 255, which do not set $SHELL; getting it wrong means agents
    /// launch under /bin/sh without the user's environment.
    #[farhelm_testtrace::test]
    fn shell_resolution_prefers_env_then_passwd_then_sh() {
        assert_eq!(
            resolve_shell_from(Some("/bin/fish".into()), Some("/bin/zsh".into())),
            "/bin/fish"
        );
        // Empty $SHELL must not win — this is the systemd case.
        assert_eq!(
            resolve_shell_from(Some(String::new()), Some("/bin/zsh".into())),
            "/bin/zsh"
        );
        assert_eq!(
            resolve_shell_from(None, Some("/bin/zsh".into())),
            "/bin/zsh"
        );
        assert_eq!(resolve_shell_from(None, None), "/bin/sh");
        assert_eq!(resolve_shell_from(None, Some(String::new())), "/bin/sh");
    }

    /// A smoke test against whatever real passwd entry the test runner
    /// happens to have — it exercises the direct `getpwuid_r` path
    /// end-to-end, but proves nothing about the macOS or musl behavior
    /// the fallback chain was written for (CI runs glibc Linux, where the
    /// `getent` rung in [`passwd_shell`] would normally win first).
    /// Containers and user namespaces can legitimately run under a euid
    /// with no passwd entry at all, which production code already treats
    /// as `None`, so this only asserts shape when a result comes back.
    #[farhelm_testtrace::test]
    fn passwd_shell_for_euid_resolves_to_absolute_path() {
        if let Some(shell) = passwd_shell_for_euid() {
            assert!(
                shell.starts_with('/'),
                "expected an absolute path, got {shell:?}"
            );
        }
    }

    /// `getent`'s `name:passwd:uid:gid:gecos:home:shell` format puts the
    /// shell last; this is the only contract [`parse_getent_passwd_line`]
    /// relies on, so pin it against the documented field order rather
    /// than trusting the `rsplit` call by inspection alone.
    #[farhelm_testtrace::test]
    fn parse_getent_passwd_line_extracts_last_field() {
        assert_eq!(
            parse_getent_passwd_line("root:x:0:0:root:/root:/bin/bash"),
            Some("/bin/bash".to_string())
        );
    }

    /// A trailing-empty shell field (account exists but has no shell set)
    /// must be treated the same as `getent` producing nothing at all, so
    /// the caller falls through to the `getpwuid_r` rung instead of
    /// "resolving" to an empty string.
    #[farhelm_testtrace::test]
    fn parse_getent_passwd_line_rejects_empty_shell() {
        assert_eq!(parse_getent_passwd_line("root:x:0:0:root:/root:"), None);
    }

    /// Separator-free successful output is not a passwd record; treating
    /// it as a shell would skip the warning and direct database fallback.
    #[farhelm_testtrace::test]
    fn parse_getent_passwd_line_rejects_missing_separator() {
        assert_eq!(parse_getent_passwd_line("weird"), None);
    }

    /// A `getent` process that never answers must not hold shell resolution
    /// past the NSS bound. The marker proves the stand-in was actually
    /// running; checking its recorded PID after the lookup proves the
    /// timeout dropped the child with `kill_on_drop` instead of orphaning it.
    ///
    /// Real time, deliberately: the bound races a real child process, and a
    /// paused clock elapses the instant the runtime goes idle, which can be
    /// before the stand-in has run its first line — the marker is then
    /// missing and the test cannot tell "killed" from "never started". A
    /// half-second real bound is long enough for `sh` to write one file on a
    /// loaded machine and short enough to keep the test cheap.
    #[farhelm_testtrace::test]
    async fn getent_timeout_kills_the_child() {
        const TEST_BOUND: Duration = Duration::from_millis(500);
        let tmp = tempfile::tempdir().unwrap();
        let marker = tmp.path().join("getent.pid");
        let program = tmp.path().join("getent");
        let script = format!(
            r#"#!/bin/sh
printf '%s' "$$" > {}
exec sleep 60
"#,
            marker.display()
        );
        std::fs::write(&program, script).unwrap();
        let mut permissions = std::fs::metadata(&program).unwrap().permissions();
        permissions.set_mode(0o700);
        std::fs::set_permissions(&program, permissions).unwrap();

        let started_at = std::time::Instant::now();
        let shell = getent_passwd_shell_with_program(&program, TEST_BOUND).await;
        let elapsed = started_at.elapsed();

        let pid = std::fs::read_to_string(&marker)
            .expect("stand-in must have started before timeout completed")
            .parse::<libc::pid_t>()
            .expect("stand-in PID marker must be numeric");
        assert_eq!(shell, None);
        // Generous on the upper side: the point is "the bound fired", not
        // "it fired promptly under load"; a wedged child would take 60 s.
        assert!(
            elapsed < TEST_BOUND * 20,
            "lookup took {elapsed:?}, bound is {TEST_BOUND:?}"
        );

        // The kill is asynchronous with respect to this task: `kill_on_drop`
        // sends SIGKILL when the timed-out future is dropped, and the child's
        // exit then has to be observed by the kernel and, possibly, reaped by
        // tokio's own reaper. Polling with WNOHANG behind a real, bounded
        // interval is the readiness oracle for "the child is gone"; a
        // yield-only loop was a hundred scheduler turns that a loaded host
        // finishes long before the kill lands.
        let mut status = 0;
        let mut reaped = false;
        let reap_deadline = std::time::Instant::now() + Duration::from_secs(5);
        while std::time::Instant::now() < reap_deadline {
            match unsafe { libc::waitpid(pid, &mut status, libc::WNOHANG) } {
                waited if waited == pid => {
                    reaped = true;
                    break;
                }
                // WNOHANG above is the actual oracle; this is only the pace.
                // sleep-ok: polling interval while the killed stand-in exits
                0 => tokio::time::sleep(Duration::from_millis(10)).await,
                -1 if std::io::Error::last_os_error().raw_os_error() == Some(libc::ECHILD) => {
                    // Tokio may have reaped the child while dropping its
                    // internal process handle; ECHILD is then the proof
                    // that no child with this PID remains for this test.
                    reaped = true;
                    break;
                }
                other => panic!("unexpected waitpid result for stand-in: {other}"),
            }
        }
        assert!(reaped, "timed-out getent child was not reaped");
    }

    /// `ERANGE` must actually grow the buffer passed to the next attempt,
    /// not just retry with the same undersized allocation — that would be
    /// an infinite loop against a real too-small hint. The closure
    /// records every buffer length it was handed so the test can verify
    /// growth directly instead of trusting the return value alone.
    #[farhelm_testtrace::test]
    fn lookup_with_growing_buffer_grows_on_erange_then_succeeds() {
        let mut seen_lens = Vec::new();
        let shell = lookup_with_growing_buffer(64, 0, |buf| {
            seen_lens.push(buf.len());
            if seen_lens.len() == 1 {
                PwAttempt::Erange
            } else {
                PwAttempt::Shell(Some("/bin/zsh".to_string()))
            }
        });
        assert_eq!(shell, Some("/bin/zsh".to_string()));
        assert_eq!(seen_lens, vec![64, 128]);
    }

    /// A backend that never stops returning `ERANGE` (a hostile or
    /// simply broken NSS module) must still terminate and must never
    /// grow the scratch allocation past the 1 MiB cap — the whole point
    /// of the cap is to bound this exact scenario. The closure records
    /// every length it saw so the assertion checks the cap directly
    /// rather than trusting that the loop merely returned eventually.
    #[farhelm_testtrace::test]
    fn lookup_with_growing_buffer_gives_up_past_cap() {
        let mut seen_lens = Vec::new();
        let shell = lookup_with_growing_buffer(1024, 0, |buf| {
            seen_lens.push(buf.len());
            PwAttempt::Erange
        });
        assert_eq!(shell, None);
        assert!(
            seen_lens.iter().all(|&len| len <= 1024 * 1024),
            "buffer length exceeded the 1 MiB cap: {seen_lens:?}"
        );
        assert_eq!(*seen_lens.last().unwrap(), 1024 * 1024);
    }

    /// A non-`ERANGE` errno is a hard failure the driver must not retry —
    /// distinguishing it from `Erange` is the entire reason `PwAttempt`
    /// has separate variants instead of a bare `Result<_, i32>`.
    #[farhelm_testtrace::test]
    fn lookup_with_growing_buffer_errno_returns_none() {
        let shell = lookup_with_growing_buffer(64, 0, |_| PwAttempt::Errno(13));
        assert_eq!(shell, None);
    }

    /// `rc == 0` with a null result pointer means "no such passwd entry",
    /// which must resolve the same way as any other unresolvable lookup
    /// (`None`), not be mistaken for success with an empty shell.
    #[farhelm_testtrace::test]
    fn lookup_with_growing_buffer_no_entry_returns_none() {
        let shell = lookup_with_growing_buffer(64, 0, |_| PwAttempt::NoEntry);
        assert_eq!(shell, None);
    }

    /// An entry can exist yet carry an unusable shell field (null, empty,
    /// or non-UTF-8); the closure signals this as `Shell(None)`, and the
    /// driver must pass that through as "no shell" rather than treating
    /// "entry found" as proof a shell was found.
    #[farhelm_testtrace::test]
    fn lookup_with_growing_buffer_shell_none_returns_none() {
        let shell = lookup_with_growing_buffer(64, 0, |_| PwAttempt::Shell(None));
        assert_eq!(shell, None);
    }

    // =========================================================================
    // Checkout preparation (Design D). Every suite drives the REAL shim
    // (`exec_launch_spec`) inside a disposable child process — the same
    // exec-failure isolation the tests above use — with fake `git`, a
    // fake hook shell, and a fake agent installed in a CHILD-ONLY PATH
    // directory. All fixtures and environment arrive on child `Command`s
    // or inside the serialized LaunchSpec; no test below mutates the test
    // process's own environment.
    // =========================================================================

    /// The env vars the parent sets on a prep-child Command to point it
    /// at its spec file and scenario (same pattern as EXEC_FAILURE_CHILD_*).
    const PREP_CHILD_SPEC: &str = "FARHELM_LAUNCH_PREP_CHILD_SPEC";
    const PREP_CHILD_KIND: &str = "FARHELM_LAUNCH_PREP_CHILD_KIND";

    /// Everything one preparation test needs on disk: a fixture bin
    /// directory (becomes the shim child's entire PATH), an allocated
    /// empty checkout directory whose device/inode identity is recorded,
    /// a supervisor state tree with the `NotStarted` state file already
    /// published (the create path's job — the shim refuses an ABSENT
    /// state file), and a launch spec pointing at all of it.
    struct PrepFixture {
        tmp: tempfile::TempDir,
        spec_path: PathBuf,
        preparation: CheckoutPreparation,
    }

    /// The launch argv the fake agent must see, and the session id /
    /// token contract checks below assert on.
    const FAKE_AGENT_ARGV: [&str; 2] = ["fake-agent", "--serve"];

    impl PrepFixture {
        /// Build a fixture. `shell` names the executable (found via the
        /// child-only PATH) the hook runs under.
        fn new(clone_url: &str, post_clone: Option<String>, shell: &str) -> Self {
            let tmp = tempfile::tempdir().unwrap();
            let bin_dir = tmp.path().join("bin");
            std::fs::create_dir(&bin_dir).unwrap();
            let cwd = tmp.path().join("checkout");
            std::fs::create_dir(&cwd).unwrap();
            let state_dir = tmp.path().join("state");
            std::fs::create_dir_all(state_dir.join("checkout-preparation")).unwrap();
            let state_path = state_dir.join("checkout-preparation").join("wc-1.json");
            // The create path publishes NotStarted before spawning the
            // window; without it the shim's state-read refusal fires.
            write_preparation_state(
                &state_path,
                "wc-1",
                &PreparationState::NotStarted,
                &crate::files::RealFs,
            )
            .unwrap();
            let cwd_metadata = std::fs::metadata(&cwd).unwrap();
            let preparation = CheckoutPreparation {
                working_copy_id: "wc-1".to_string(),
                clone_url: clone_url.to_string(),
                repo_cache_path: state_dir.join("repo-cache/example/repo.git"),
                cwd: cwd.to_string_lossy().into_owned(),
                directory_device: cwd_metadata.dev(),
                directory_inode: cwd_metadata.ino(),
                post_clone,
                keep_spare: false,
                shell: shell.to_string(),
                state_path,
            };
            Self {
                spec_path: tmp.path().join("launch-spec.json"),
                preparation,
                tmp,
            }
        }

        /// The fixture bin directory that becomes the shim child's PATH.
        fn bin_dir(&self) -> PathBuf {
            self.tmp.path().join("bin")
        }

        /// Inspect the cache published by a completed preparation. A failed
        /// first fetch must leave no selection even if it started writing Git objects.
        fn selected_cache(&self) -> Option<PathBuf> {
            let key = &self.preparation.repo_cache_path;
            let lock = crate::repo_cache::acquire(key).unwrap();
            crate::repo_cache::current(key, &lock).unwrap()
        }

        /// Give a test control of the Git contents in a selected generation
        /// before launching a shim or running the background cleanup.
        fn seed_cache(&self, mut populate: impl FnMut(&Path)) -> PathBuf {
            let key = &self.preparation.repo_cache_path;
            let lock = crate::repo_cache::acquire(key).unwrap();
            assert!(crate::repo_cache::current(key, &lock).unwrap().is_none());
            crate::repo_cache::refresh(key, &lock, |physical| {
                populate(physical);
                Ok::<_, ()>(())
            })
            .unwrap()
        }

        /// The path the D-suite fakes hang their stage markers and argv
        /// records off (`marker.git`, `marker.hook.argv`, ...).
        ///
        /// Inside the fixture's own temporary directory, so each test gets
        /// fresh markers and they are removed with the fixture. Loose
        /// `/tmp/prep-<test>-<pid>.*` files used to leak on every run, and a
        /// reused PID inherited stale stage markers from an earlier run.
        fn marker(&self) -> PathBuf {
            self.tmp.path().join("marker")
        }

        /// Install an executable fixture script in the bin directory.
        fn install_script(&self, name: &str, body: &str) {
            let path = self.bin_dir().join(name);
            std::fs::write(&path, body).unwrap();
            let mut permissions = std::fs::metadata(&path).unwrap().permissions();
            permissions.set_mode(0o700);
            std::fs::set_permissions(&path, permissions).unwrap();
        }

        /// Run the real shim in a disposable child whose ENTIRE PATH is
        /// the fixture bin directory. Returns the child's error report
        /// (the shim's own error chain), its combined stdout+stderr (the
        /// "terminal" the child inherited), and its exit status.
        /// (Re)write the launch spec. Rewritten on EVERY run: the shim
        /// unlinks the spec the moment it has read it, so a restart needs
        /// a fresh copy. Carry the preparation destination into final exec too,
        /// matching the production builder's post-preparation directory contract.
        fn write_spec(&self) -> PathBuf {
            let spec = LaunchSpec {
                claude_workspace_trust: false,
                records_grok_trust: false,
                restore_claude_endpoint: false,
                require_grok_build: false,
                scope_waypoint_expected: false,
                working_directory: Some(PathBuf::from(&self.preparation.cwd)),
                argv: FAKE_AGENT_ARGV.iter().map(|s| s.to_string()).collect(),
                status_file: status_path_for_spec(&self.spec_path),
                session_id: parse_launch_file_name(
                    self.spec_path.file_name().unwrap().to_str().unwrap(),
                )
                .map(|(id, _)| id.to_owned())
                .unwrap_or_else(|| "prep-session".to_string()),
                session_token: "prep-token".to_string(),
                supervisor_sock: self.tmp.path().join("supervisor.sock"),
                farhelm_bin_dir: self.bin_dir(),
                browser_command: None,
                preparation: Some(self.preparation.clone()),
                container: None,
                env: Vec::new(),
                protocol_stdio: false,
                profile: None,
            };
            std::fs::write(&self.spec_path, serde_json::to_vec(&spec).unwrap()).unwrap();
            self.spec_path.clone()
        }

        fn run_shim_in_child(&self) -> (String, String, std::process::ExitStatus) {
            self.run_shim_in_child_with(None, &[], &[])
        }

        /// The runner with overrides: `path_override` replaces the
        /// child's PATH (whose default is the fixture bin dir alone) and
        /// `envs` adds child-only variables (D2's GIT_CONFIG_*). Both are
        /// Command-level; the test process's own environment is never
        /// touched.
        fn run_shim_in_child_with(
            &self,
            path_override: Option<&std::ffi::OsStr>,
            envs: &[(&str, &std::ffi::OsStr)],
            env_removes: &[&str],
        ) -> (String, String, std::process::ExitStatus) {
            self.write_spec();
            self.run_written_shim_in_child(path_override, envs, env_removes)
        }

        /// Run an already written spec, including ordinary launches whose
        /// layout deliberately omits this fixture's checkout preparation.
        fn run_written_shim_in_child(
            &self,
            path_override: Option<&std::ffi::OsStr>,
            envs: &[(&str, &std::ffi::OsStr)],
            env_removes: &[&str],
        ) -> (String, String, std::process::ExitStatus) {
            let exe = std::env::current_exe().expect("locate the supervisor test binary");
            let mut command = std::process::Command::new(&exe);
            command
                .args([
                    "--exact",
                    "launch::tests::prep_failure_child",
                    "--ignored",
                    "--nocapture",
                ])
                .env_remove(TRACE_DIR_VARIABLE)
                .env(PREP_CHILD_SPEC, &self.spec_path)
                .env(PREP_CHILD_KIND, "real");
            let path_value = path_override
                .map(std::ffi::OsStr::to_os_string)
                .unwrap_or_else(|| self.bin_dir().into_os_string());
            command.env("PATH", path_value);
            for (name, value) in envs {
                command.env(name, value);
            }
            for name in env_removes {
                command.env_remove(name);
            }
            let output = command.output().expect("re-run the prep child");
            let report = std::fs::read_to_string(self.spec_path.with_extension("child-error"))
                .unwrap_or_default();
            (
                report,
                format!(
                    "{}{}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                ),
                output.status,
            )
        }

        /// The durable state currently recorded for the fixture's working
        /// copy: `Err` on absent/corrupt (fail closed), `Ok(None)` never
        /// happens for a state file the create path published.
        fn state(&self) -> anyhow::Result<PreparationState> {
            Ok(
                read_preparation_state(&self.preparation.state_path, "wc-1")?
                    .expect("the fixture publishes NotStarted first")
                    .state,
            )
        }

        /// Whether the ordinary launch sentinel exists and contains
        /// `needle` — the same classification evidence the supervisor
        /// reads after any failed launch.
        fn sentinel_contains(&self, needle: &str) -> bool {
            std::fs::read_to_string(status_path_for_spec(&self.spec_path))
                .map(|c| c.contains(needle))
                .unwrap_or(false)
        }

        /// The preparation lock path (derived exactly as the shim does).
        fn lock_path(&self) -> PathBuf {
            preparation_lock_path(&self.preparation.state_path)
        }

        /// Spawn the shim child with null stdio and keep the handle, for
        /// the D4 test that holds contention evidence while it runs.
        #[cfg(target_os = "linux")]
        fn spawn_shim(&self) -> std::process::Child {
            self.shim_command().spawn().expect("spawn the prep child")
        }

        /// Spawn the shim as the leader of its own process group, for a
        /// test whose shim starts a preparation hook that can outlive it.
        /// See [`OwnedShimGroup`] for why the group is the cleanup
        /// boundary.
        fn spawn_shim_group(&self) -> OwnedShimGroup {
            use std::os::unix::process::CommandExt as _;
            let child = self
                .shim_command()
                .process_group(0)
                .spawn()
                .expect("spawn the prep child in its own process group");
            OwnedShimGroup {
                group: Some(child.id()),
                child,
            }
        }

        /// The shim re-run of this test binary, with the spec written and
        /// the child's environment wired, ready to spawn.
        fn shim_command(&self) -> std::process::Command {
            self.write_spec();
            let exe = std::env::current_exe().expect("locate the supervisor test binary");
            let mut command = std::process::Command::new(&exe);
            command
                .args([
                    "--exact",
                    "launch::tests::prep_failure_child",
                    "--ignored",
                    "--nocapture",
                ])
                .env_remove(TRACE_DIR_VARIABLE)
                .env(PREP_CHILD_SPEC, &self.spec_path)
                .env(PREP_CHILD_KIND, "real")
                .env("PATH", self.bin_dir())
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null());
            command
        }
    }

    /// A shim and every process it started, owned as one process group
    /// from the moment of spawn, so a failing assertion cannot leak them.
    ///
    /// The shim's preparation hook inherits the shim's group, and a hook
    /// parked on a FIFO it opened read-write never sees EOF: deleting the
    /// fixture directory does not unblock it, and killing only the shim
    /// (what [`ReapedPrepChild`] does) orphans it. Leaked processes then
    /// load the shared machine for good, which is exactly the stray load
    /// FLAKES.md records tripping other tests' timing budgets.
    ///
    /// Signaling the group is only safe while its id is still reserved: a
    /// freed id can be reused by an unrelated process group of the same
    /// user (other agents' test runs, the live install). The leader keeps
    /// the id reserved until it is reaped, even as a zombie, and only this
    /// type reaps it, always after signaling the group. A test that needs
    /// to know the shim died uses [`Self::wait_exited_without_reaping`] or
    /// [`Self::exited_without_reaping`], never `Child::wait`/`try_wait`.
    /// Because of that ordering the group can be signaled unconditionally
    /// on drop, whether or not the test is unwinding; a passing test calls
    /// [`Self::teardown`], which does the same thing earlier.
    ///
    /// Accepted trade-off: `process_group(0)` also takes the shim and hook
    /// out of the test runner's process group. A runner that kills the test
    /// process without unwinding (a nextest timeout, Ctrl-C) therefore no
    /// longer takes them down with it; this owner covers the failing
    /// assertions it can see.
    struct OwnedShimGroup {
        child: std::process::Child,
        /// `process_group(0)` makes the leader's pid the group id, so this
        /// is `child.id()` captured at spawn. `None` once the group has
        /// been torn down, or if `waitid` reported the leader already
        /// reaped (by something other than this type), since the id may
        /// then be free.
        group: Option<u32>,
    }

    impl OwnedShimGroup {
        /// Block until the shim has exited, leaving it unreaped so its
        /// group id stays reserved (see the type docs).
        fn wait_exited_without_reaping(&mut self) {
            while !self.waitid_without_reaping(0) {}
        }

        /// Whether the shim has exited, without reaping it; for
        /// diagnostics that must not free the group id.
        fn exited_without_reaping(&mut self) -> bool {
            self.waitid_without_reaping(libc::WNOHANG)
        }

        /// `waitid(WEXITED | WNOWAIT)` on the shim: true once it has
        /// exited. EINTR reports "not yet" to blocking callers, which loop.
        /// ECHILD means someone else reaped the leader, so the group id is
        /// no longer reserved: signaling is disarmed and the shim counts as
        /// exited.
        fn waitid_without_reaping(&mut self, extra: libc::c_int) -> bool {
            // SAFETY: an all-zero siginfo_t is a valid value for waitid to
            // fill in; with WNOHANG and no exited child it stays zeroed,
            // so `si_signo == 0` means "still running" on every platform.
            let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
            // SAFETY: waitid on our own child's pid with a valid out
            // pointer; WNOWAIT leaves the child waitable.
            let rc = unsafe {
                libc::waitid(
                    libc::P_PID,
                    self.child.id() as libc::id_t,
                    &mut info,
                    libc::WEXITED | libc::WNOWAIT | extra,
                )
            };
            if rc == 0 {
                return info.si_signo != 0;
            }
            let error = std::io::Error::last_os_error();
            match error.raw_os_error() {
                Some(libc::EINTR) => false,
                Some(libc::ECHILD) => {
                    self.group = None;
                    true
                }
                _ => panic!("waitid on the shim: {error}"),
            }
        }

        /// Kill the whole group, then reap the leader: what drop does, done
        /// at a point the test chooses.
        fn teardown(mut self) {
            self.signal_group_and_reap();
        }

        /// The group goes first, while the unreaped leader still reserves
        /// the id; then the leader is killed if needed and reaped. Runs at
        /// most once: afterwards the group is disarmed.
        fn signal_group_and_reap(&mut self) {
            if let Some(group) = self.group.take() {
                // SAFETY: `kill` with a negative pid signals a process
                // group and touches no memory. ESRCH (group already gone)
                // is the outcome this wants anyway.
                unsafe {
                    let _ = libc::kill(-(group as libc::pid_t), libc::SIGKILL);
                }
            }
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }

    impl Drop for OwnedShimGroup {
        fn drop(&mut self) {
            self.signal_group_and_reap();
        }
    }

    /// The ignored child helper every preparation test re-runs under its
    /// exact name: run the REAL shim and leave the error beside the spec,
    /// then exit without returning to libtest (same isolation reasoning
    /// as `exec_failure_child` above). The child's PATH is the fixture
    /// bin dir; its trace and wiring variables were set by the parent.
    #[farhelm_testtrace::test]
    #[ignore = "the child half of the checkout-preparation tests"]
    fn prep_failure_child() {
        let spec_path = std::env::var_os(PREP_CHILD_SPEC)
            .map(PathBuf::from)
            .expect("the parent must provide the child spec path");
        let kind = std::env::var(PREP_CHILD_KIND).expect("the parent must provide the kind");
        let error = match kind.as_str() {
            "real" => exec_launch_spec(&spec_path),
            "witness-trust-write" => {
                // Observe the real durable write from a second open of the
                // checkout flock. Checking after exec would miss its lifetime.
                struct WitnessTrustWrite {
                    lock: PathBuf,
                    handoff: PathBuf,
                }
                impl crate::files::FaultSeam for WitnessTrustWrite {
                    fn write(&self, file: &mut std::fs::File, bytes: &[u8]) -> std::io::Result<()> {
                        if let Ok(record) = serde_json::from_slice::<PreparationRecord>(bytes)
                            && let Some(trust) = record.claude_trust
                        {
                            assert_eq!(record.state, PreparationState::Ready);
                            assert!(!PreparationLock::open(&self.lock)?.try_acquire()?);
                            assert!(!self.handoff.exists(), "trust work still precedes handoff");
                            assert_eq!(std::fs::read_to_string(trust.config_path)?, "{}");
                            eprintln!("TRUST-RECORD-WRITTEN-UNDER-LOCK");
                        }
                        std::io::Write::write_all(file, bytes)
                    }
                }
                let spec: LaunchSpec =
                    serde_json::from_slice(&std::fs::read(&spec_path).unwrap()).unwrap();
                let lock = preparation_lock_path(&spec.preparation.unwrap().state_path);
                let handoff = LaunchArtifacts::from_spec_path(&spec_path).handoff;
                exec_launch_spec_with_seam(&spec_path, &WitnessTrustWrite { lock, handoff })
            }
            "fail-at-write" => {
                struct FailEveryWrite;
                impl crate::files::FaultSeam for FailEveryWrite {
                    fn write(
                        &self,
                        _file: &mut std::fs::File,
                        _bytes: &[u8],
                    ) -> std::io::Result<()> {
                        Err(std::io::Error::other(
                            "injected durable-state write failure",
                        ))
                    }
                }
                exec_launch_spec_with_seam(&spec_path, &FailEveryWrite)
            }
            other => panic!("unknown prep child scenario: {other}"),
        };
        // Production returns this error from main. The test exits directly
        // below, so it has to reproduce main's stderr diagnostic itself.
        eprintln!("Error: {error:?}");
        let wrote_error = std::fs::write(
            spec_path.with_extension("child-error"),
            format!("{error:#}"),
        )
        .is_ok();
        // SAFETY: nothing may return to libtest after the shim has run.
        unsafe { libc::_exit(if wrote_error { 0 } else { 1 }) }
    }

    /// Record each Git stage separately and require init → fetch → clone.
    /// Only clone writes the completion marker; a repeated preparation fails
    /// instead of overwriting its evidence. The call log also records refused
    /// repeats so tests can distinguish an error before and after retrying.
    /// Failure wiring targets clone unless
    /// a stage-specific `.fail` file asks init or fetch to refuse. Fetch and clone
    /// both begin with `-c`, so their configuration keys distinguish the stages;
    /// the exact-argv test separately holds the whole command shape to account.
    /// Clone's target is the final recorded argument, independent of overrides.
    fn fake_git_script(argv_record: &str, marker: &str) -> String {
        format!(
            r#"#!/bin/sh
case "$1:$2" in
    init:--bare) stage=init; record="{argv_record}.init" ;;
    -c:gc.auto=0) stage=fetch; record="{argv_record}.fetch" ;;
    -c:core.commitGraph=false) stage=clone; record="{argv_record}" ;;
    *) echo "unexpected Git stage" >&2; exit 98 ;;
esac
printf '%s\n' "$stage" >> "{argv_record}.calls"
if [ -f "$record.count" ]; then
    echo "fake git: repeated $stage" >&2
    exit 99
fi
case "$stage" in
    fetch) [ -f "{argv_record}.init.done" ] || exit 97 ;;
    clone) [ -f "{argv_record}.fetch.done" ] || exit 96 ;;
esac
i=0
for a in "$@"; do
    printf '%s' "$a" > "$record.$i"
    i=$((i+1))
done
printf '%s' "$i" > "$record.count"
printf '%s' "$(pwd)" > "$record.cwd"
# Both guards must be CLOEXEC; inspect every Git child's descriptors.
/bin/ls -l /proc/self/fd > "$record.fds" 2>/dev/null || true
[ "${{GIT_TERMINAL_PROMPT-unset}}" = 1 ] || exit 95
# Park after both guards exist; the readiness file names that boundary.
if [ -f "$record.block" ]; then
    release="$(/bin/cat "$record.block")"
    exec 3<>"$release"
    printf '%s' "$$" > "$record.ready"
    read -r _ <&3 || exit 93
fi
if [ -f "$record.fail" ]; then exit 44; fi
if [ "$stage" = clone ]; then
    : > "{marker}.git-ran"
    if [ -f "{argv_record}.git-fail" ]; then
        printf 'partial\n' > "$a/.git-partial" || exit 94
        exit 1
    fi
    : > "{marker}"
fi
: > "$record.done"
"#
        )
    }

    /// The fake hook shell the D1/D3/D4 fixtures install as the
    /// preparation's `shell`: it is what `<shell> -c <hook>` resolves to.
    /// Records its exact argv (proving `-c <hook>` shape), requires the
    /// git marker (order proof), writes the hook marker the fake agent
    /// requires, and optionally blocks/fails per wiring.
    fn fake_hook_shell_script(argv_record: &str, marker: &str, git_marker: &str) -> String {
        format!(
            r#"#!/bin/sh
# Append before any other action so a forbidden repeat cannot hide behind
# an unchanged completion marker or overwritten argv files.
printf 'hook\n' >> "{argv_record}.calls"
# Record the EXACT argv (-c <hook text>), one file per element.
i=0
for a in "$@"; do
    printf '%s' "$a" > "{argv_record}.$i"
    i=$((i+1))
done
printf '%s' "$i" > "{argv_record}.count"
printf '%s' "$(pwd)" > "{argv_record}.cwd"
# D4: block on the release fifo named by the wiring file, then proceed —
# no readiness is ever read from elapsed time.
if [ -f "{argv_record}.hook-block" ]; then
    release="$(/bin/cat "{argv_record}.hook-block")"
    exec 3<>"$release"
    # Publish only after opening the fifo: an earlier signal lets the
    # writer close before any reader exists, discarding the release byte.
    printf '%s' "$$" > "{argv_record}.hook-ready"
    read -r _ <&3 || true
fi
# The ORDER proof: the hook may only run after the clone completed.
if [ ! -f "{git_marker}" ]; then
    echo "fake hook: git marker missing - hook ran before clone" >&2
    exit 42
fi
# Optional nonzero exit, wired per test.
if [ -f "{argv_record}.hook-fail" ]; then exit 43; fi
: > "{marker}"
# Run the actual hook body the shim passed us.
exec /bin/sh "$@"
"#
        )
    }

    /// The fake agent the D1/D3/D4 fixtures install as the spec's argv[0]
    /// (found through the child-only PATH): requires the hook marker (the
    /// third link of the order chain), then signals it ran.
    fn fake_agent_script(marker: &str, hook_marker: &str) -> String {
        format!(
            r#"#!/bin/sh
if [ ! -f "{hook_marker}" ]; then
    echo "fake agent: hook marker missing — agent ran before hook" >&2
    exit 41
fi
printf 'AGENT-RAN\n'
: > "{marker}"
"#
        )
    }

    /// Read one fixture argv record (the per-element files the fake git
    /// or hook shell wrote): `(argv, cwd)`.
    fn read_recorded_argv(prefix: &Path) -> (Vec<String>, String) {
        let count: usize =
            std::fs::read_to_string(PathBuf::from(format!("{}.count", prefix.display())))
                .unwrap_or_else(|e| panic!("fixture argv count at {prefix:?}: {e}"))
                .trim()
                .parse()
                .unwrap_or_else(|e| panic!("fixture argv count not a number: {e}"));
        let argv = (0..count)
            .map(|i| {
                std::fs::read_to_string(PathBuf::from(format!("{}.{i}", prefix.display())))
                    .unwrap_or_else(|e| panic!("fixture argv element {i}: {e}"))
            })
            .collect();
        let cwd = std::fs::read_to_string(PathBuf::from(format!("{}.cwd", prefix.display())))
            .unwrap_or_else(|e| panic!("fixture argv cwd: {e}"));
        (argv, cwd)
    }

    /// Run one D-suite happy-path scenario: NotStarted state, fake git
    /// succeeds, hook (when configured) succeeds, fake agent runs.
    /// Returns the fixture and the child's outputs for the caller's
    /// assertions. `hook_body` is the `-c` payload the hook shell
    /// receives (may be empty for no hook); with a hook, the
    /// preparation's `shell` names the fixture's fake hook shell.
    fn build_d1_fixture(hook_body: Option<String>) -> PrepFixture {
        let shell = if hook_body.is_some() {
            "fixture-hook-sh".to_string()
        } else {
            "/bin/sh".to_string()
        };
        let fixture = PrepFixture::new("https://github.com/example/repo.git", hook_body, &shell);
        let marker = fixture.marker();
        let git_marker = marker.with_extension("git");
        let hook_marker = marker.with_extension("hook");
        let agent_marker = marker.with_extension("agent");
        let git_argv_record = marker.with_extension("git.argv");
        let hook_argv_record = marker.with_extension("hook.argv");
        fixture.install_script(
            "git",
            &fake_git_script(
                &git_argv_record.to_string_lossy(),
                &git_marker.to_string_lossy(),
            ),
        );
        if fixture.preparation.post_clone.is_some() {
            fixture.install_script(
                "fixture-hook-sh",
                &fake_hook_shell_script(
                    &hook_argv_record.to_string_lossy(),
                    &hook_marker.to_string_lossy(),
                    &git_marker.to_string_lossy(),
                ),
            );
        }
        fixture.install_script(
            "fake-agent",
            &fake_agent_script(
                &agent_marker.to_string_lossy(),
                &hook_marker.to_string_lossy(),
            ),
        );
        fixture
    }

    /// The public channel version in a unified build is incidental. A
    /// version in a warning, a second line or a malformed prefix cannot
    /// establish which CLI would actually run.
    #[farhelm_testtrace::test]
    fn grok_version_uses_the_active_release_only() {
        check_grok_output(b"grok 2.0.15 (abc, public 1.0.106) [unified]\n").unwrap();
        check_grok_output(b"2.12.34\n").unwrap();
        for output in [
            "grok 1.0.106 (abc, unified 2.0.15)",
            "grok 3.0.0",
            "grok 2.1.",
            "grok 2.x.1",
            "grok 2.1.1unknown",
            "warning: grok 2.0.15",
            "grok 2.0.15\ngrok 1.0.106",
            "",
        ] {
            assert!(check_grok_output(output.as_bytes()).is_err(), "{output:?}");
        }
    }

    /// Only the shim gets the OS error from starting Grok. The user
    /// needs to know which file failed and whether to check permissions.
    #[farhelm_testtrace::test]
    async fn grok_shim_names_missing_and_unexecutable_programs() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("grok");
        for advice in ["was not found", "Permission was denied"] {
            let error = check_grok_command(std::process::Command::new(&path))
                .await
                .unwrap_err();
            assert!(
                matches!(error, GrokCheckFailure::NotStarted(_))
                    && error.to_string().contains(path.to_str().unwrap())
                    && error.to_string().contains(advice),
                "{error}"
            );
            std::fs::write(&path, "not executable").unwrap();
        }
    }

    /// Probing the first word of a wrapper could run user code twice.
    /// A declared command has no structured selection at this boundary.
    #[farhelm_testtrace::test]
    fn grok_version_checks_only_unwrapped_structured_launches() {
        let mut selection = farhelm_proto::LaunchSelection {
            guarded_reviewer: None,
            harness: farhelm_proto::LaunchHarness::GrokBuild,
            custom_agent: None,
            model: None,
            effort: None,
            permissions: None,
            permission_flags: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };
        assert!(requires_grok_build(Some(&selection)));
        selection.wrapper_prefix = Some(vec!["wrapper".into()]);
        assert!(!requires_grok_build(Some(&selection)));
        assert!(!requires_grok_build(None));
    }

    /// Restart must not refuse a working Grok because of the user's startup
    /// files, and must name what was slow when it does refuse.
    ///
    /// Specified: the probe has to run after a login shell that changes
    /// directory and replaces PATH; a shell that prints a plausible version
    /// and exits successfully without running it fails. Startup may print more
    /// than the version check accepts and may leave a program running that
    /// keeps printing. Have the version command wait for a background write
    /// after it starts so the test cannot pass by winning a race. A separate
    /// sleeper checks that background jobs survive. A shell that never gets ready
    /// and a version command that hangs are reported as such, the second also
    /// after a startup longer than the version command's own time. A version
    /// command that prints too much proves nothing, also when all of the excess
    /// is blanks, which the version parser alone would accept.
    ///
    /// The times are injected. Where one has to run out it is short and the
    /// other long, so a slow machine cannot turn one result into another.
    #[farhelm_testtrace::test]
    async fn grok_version_preflight_separates_shell_startup_from_the_program() {
        let fixture = PrepFixture::new("unused", None, "/bin/sh");
        let cwd = fixture.tmp.path().join("work 'dir'");
        std::fs::create_dir(&cwd).unwrap();
        std::fs::write(cwd.join("here"), "").unwrap();
        fixture.install_script(
            "shell",
            r#"#!/bin/sh
[ "$1 $2 $3" = "-l -i -c" ] || exit 1
echo 'grok 2.0.15'
case "$STARTUP" in
noise)
    printf '\000startup'
    (
        while [ ! -f "$BACKGROUND_PID.ready" ] && kill -0 "$$" 2>/dev/null; do printf noise; done
        printf interference
        : > "$BACKGROUND_PID.printed"
    ) &
    ;;
stop) exit 0 ;;
126|127) exit "$STARTUP" ;;
hang) exec /bin/sleep 300 ;;
slow) /bin/sleep 0.5 ;;
banner) i=0; while [ $i -lt 100 ]; do printf '%0100d\n' 0; i=$((i+1)); done ;;
background) /bin/sleep 300 & echo $! > "$BACKGROUND_PID" ;;
esac
cd / || exit 2
export PATH="$TEST_BIN"
exec /bin/sh -c "$4"
"#,
        );
        fixture.install_script(
            "fake-agent",
            r#"#!/bin/sh
[ -f ./here ] && [ "$1" = --version ] || exit 3
[ "$VERSION" = hang ] && exec /bin/sleep 300
if [ "$STARTUP" = noise ]; then
    : > "$BACKGROUND_PID.ready"
    while [ ! -f "$BACKGROUND_PID.printed" ]; do :; done
fi
case "$VERSION" in
126|127) exit "$VERSION" ;;
1.*|2.1|3.*) echo "grok $VERSION"; exit 0 ;;
esac
echo 'grok 2.0.15'
[ "$VERSION" = fail ] && exit 3
[ "$VERSION" = flood ] && { printf '%5000s' ''; exec /bin/sleep 300; }
exit 0
"#,
        );
        let background = fixture.tmp.path().join("background.pid");
        let long = Duration::from_secs(60);
        let short = Duration::from_millis(200);
        // The same status before and after the marker must lead to
        // different advice. Never blame Grok for the shell's own exit.
        use std::os::unix::process::ExitStatusExt as _;
        let exit = |code| std::process::ExitStatus::from_raw(code << 8);
        for (startup, version, limits, expected) in [
            ("", "", (long, long), Ok(())),
            ("banner", "", (long, long), Ok(())),
            ("noise", "", (long, long), Ok(())),
            (
                "",
                "fail",
                (long, long),
                Err(GrokCheckFailure::Exit(exit(3))),
            ),
            (
                "126",
                "",
                (long, long),
                Err(GrokCheckFailure::Exit(exit(126))),
            ),
            (
                "127",
                "",
                (long, long),
                Err(GrokCheckFailure::Exit(exit(127))),
            ),
            (
                "",
                "126",
                (long, long),
                Err(GrokCheckFailure::MayBeMissing(exit(126))),
            ),
            (
                "",
                "127",
                (long, long),
                Err(GrokCheckFailure::MayBeMissing(exit(127))),
            ),
            (
                "",
                "1.2",
                (long, long),
                Err(GrokCheckFailure::Unsupported {
                    version: "1.2".into(),
                    advice: " To upgrade from 1.x, run `grok update --channel unified`.",
                }),
            ),
            (
                "",
                "3.0.0",
                (long, long),
                Err(GrokCheckFailure::Unsupported {
                    version: "3.0.0".into(),
                    advice: "",
                }),
            ),
            ("", "2.1", (long, long), Err(GrokCheckFailure::Unverified)),
            (
                "",
                "3.1234567890123456789012345678901",
                (long, long),
                Err(GrokCheckFailure::Unverified),
            ),
            ("background", "", (long, long), Ok(())),
            ("stop", "", (long, long), Err(GrokCheckFailure::Unverified)),
            ("", "flood", (long, long), Err(GrokCheckFailure::Unverified)),
            (
                "hang",
                "",
                (short, long),
                Err(GrokCheckFailure::ShellTimedOut(short)),
            ),
            (
                "slow",
                "hang",
                (long, short),
                Err(GrokCheckFailure::VersionTimedOut(short)),
            ),
        ] {
            let mut shell = std::process::Command::new(fixture.bin_dir().join("shell"));
            shell
                .env_clear()
                .env("STARTUP", startup)
                .env("VERSION", version)
                .env("BACKGROUND_PID", &background)
                .env("TEST_BIN", fixture.bin_dir());
            let started = std::time::Instant::now();
            let checked = check_grok_restart_version(
                shell,
                cwd.to_str().unwrap(),
                fixture.tmp.path(),
                "fake-agent",
                MarkedLimits {
                    startup: limits.0,
                    program: limits.1,
                    ..GROK_RESTART_LIMITS
                },
            )
            .await;
            assert_eq!(checked, expected, "{startup:?} {version:?}");
            assert!(
                started.elapsed() < long,
                "{startup:?} {version:?}: the check waited for a limit it should not reach"
            );
        }

        let pid: i32 = std::fs::read_to_string(&background)
            .expect("startup left a background program")
            .trim()
            .parse()
            .unwrap();
        // Asked with `ps`: a killed sleeper nobody reaped yet would still
        // answer a signal.
        let alive = !probe_process_terminated(pid);
        // SAFETY: this ends the sleeper this test's own script started.
        let killed = unsafe { libc::kill(pid, libc::SIGKILL) };
        assert!(
            alive && killed == 0,
            "the check ended the user's background program"
        );
    }

    /// An unusable temporary directory must point the user at that path.
    /// There is no evidence about the installed Grok version in this case.
    #[farhelm_testtrace::test]
    fn grok_version_setup_failure_names_the_directory() {
        let check = |parent: &Path| {
            let Err(error) = VersionPipe::open(parent) else {
                panic!("created a pipe in an unusable directory");
            };
            let GrokCheckFailure::Setup { path, .. } = &error else {
                panic!("{error}")
            };
            assert_eq!(path.as_str(), parent.to_string_lossy());
            let message = error.to_string();
            assert!(message.contains(path), "{message}");
            assert!(!message.contains("2.x"), "{message}");
        };
        check(tempfile::NamedTempFile::new().unwrap().path());
        // A directory name can be legal on Linux but impossible to pass
        // through the UTF-8 shell script. APFS can reject the name itself.
        #[cfg(target_os = "linux")]
        {
            use std::os::unix::ffi::OsStrExt;
            let root = tempfile::tempdir().unwrap();
            let parent = root.path().join(std::ffi::OsStr::from_bytes(b"bad\xff"));
            std::fs::create_dir(&parent).unwrap();
            check(&parent);
            assert!(std::fs::read_dir(parent).unwrap().next().is_none());
        }
    }

    /// A refusal has to send the user to the right place: slow startup files
    /// and a hanging `grok` are not fixed by the upgrade the other refusal
    /// suggests. The numbers must be the limits that ran out, and both limits
    /// together must leave Restart room inside the app's 20 seconds
    /// (R-JEEEJ).
    #[farhelm_testtrace::test]
    fn grok_restart_refusals_name_what_was_slow() {
        let limits = GROK_RESTART_LIMITS;
        assert!(limits.startup + limits.program < Duration::from_secs(20));
        let shell = GrokCheckFailure::ShellTimedOut(limits.startup).to_string();
        assert!(shell.contains("login shell") && shell.contains("more than 10 seconds"));
        let version = GrokCheckFailure::VersionTimedOut(limits.program).to_string();
        assert!(version.contains("`grok --version`") && version.contains("within 5 seconds"));
        assert_eq!(
            GrokCheckFailure::Unverified.to_string(),
            GROK_BUILD_REQUIRED
        );
    }

    /// Exercise the shim as a process so the check and exec use its real
    /// cwd and PATH. Even valid output must not authorize a failed or
    /// overlong probe. A refusal leaves the same evidence as failed exec,
    /// never authorizes the probe as an agent, and never hands off input.
    #[farhelm_testtrace::test]
    fn grok_version_gates_exec_in_the_launch_directory() {
        for (probe, refusal) in [
            ("echo 'grok 2.0.15'", None),
            (
                "echo 'grok 1.0.106'",
                Some(
                    "Found Grok 1.0.106, but Farhelm needs Grok Build 2.x. To upgrade from 1.x, run `grok update --channel unified`.",
                ),
            ),
            (
                "echo 'grok 3.0.0'",
                Some("Found Grok 3.0.0, but Farhelm needs Grok Build 2.x."),
            ),
            ("echo 'grok 2.1'", Some(GROK_BUILD_REQUIRED)),
            (
                "echo 'grok 3.1234567890123456789012345678901'",
                Some(GROK_BUILD_REQUIRED),
            ),
            ("echo unknown", Some(GROK_BUILD_REQUIRED)),
            (
                "echo 'grok 2.0.15 private-output'; exit 1",
                Some("exit status: 1"),
            ),
            ("exec /bin/sleep 300", Some("within 5 seconds. Try again.")),
            ("printf 'grok 2.0.15 %5000s' x", Some(GROK_BUILD_REQUIRED)),
        ] {
            let fixture = PrepFixture::new("unused", None, "/bin/sh");
            let path = fixture.write_spec();
            let mut spec: LaunchSpec =
                serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            spec.preparation = None;
            spec.require_grok_build = true;
            std::fs::write(&path, serde_json::to_vec(&spec).unwrap()).unwrap();
            let cwd = spec.working_directory.as_ref().unwrap();
            std::fs::write(cwd.join("here"), "").unwrap();
            fixture.install_script(
                "fake-agent",
                &format!(
                    r#"#!/bin/sh
[ -f ./here ] && [ "$#" = 1 ] || exit 10
echo "$1" >> calls
case "$1" in
    --version)
        [ -z "$FARHELM_SESSION_TOKEN$FARHELM_SUPERVISOR_SOCK" ] || exit 11
        {probe}
        ;;
    --serve) [ "$FARHELM_SESSION_TOKEN" = prep-token ] || exit 12 ;;
    *) exit 13 ;;
esac
"#
                ),
            );
            // Only the shim's prepended directory contains the fake.
            let (report, terminal, status) =
                fixture.run_written_shim_in_child(Some(fixture.tmp.path().as_os_str()), &[], &[]);
            assert!(status.success(), "{probe}: {terminal} {report}");
            let calls = std::fs::read_to_string(cwd.join("calls")).unwrap();
            assert_eq!(
                LaunchArtifacts::from_spec_path(&path).handoff().exists(),
                refusal.is_none()
            );
            if let Some(expected) = refusal {
                assert_eq!(calls, "--version\n");
                assert!(report.contains(expected), "{report}");
                assert!(fixture.sentinel_contains(expected));
                for hidden in ["private-output", "To upgrade from 1.x"] {
                    if !expected.contains(hidden) {
                        assert!(
                            !report.contains(hidden) && !fixture.sentinel_contains(hidden),
                            "{report}"
                        );
                    }
                }
            } else {
                assert_eq!(calls, "--version\n--serve\n");
                assert!(report.is_empty() && !spec.status_file.exists());
            }
        }
    }

    /// Only the Claude launch opt-in can edit the child's selected vendor config.
    /// Retained specs can still contain the old checkout-wide switch. A fresh
    /// Claude launch records its edit under the flock so archive can undo it.
    /// Handoff follows that edit and is already visible to the agent at exec.
    #[farhelm_testtrace::test]
    fn claude_trust_launch_is_opt_in_and_best_effort_after_ready() {
        for (enabled, content, child) in [
            (false, "{}", "witness-trust-write"),
            (true, "{}", "witness-trust-write"),
            (true, "[]", "real"),
        ] {
            let fixture = build_d1_fixture(Some("true".into()));
            let artifacts = LaunchArtifacts::from_spec_path(&fixture.spec_path);
            fixture.install_script(
                "fake-agent",
                "#!/bin/sh\n[ -f \"$TEST_HANDOFF_PATH\" ] || exit 19\nprintf 'AGENT-RAN\\n'\n",
            );
            let config_dir = fixture.tmp.path().join("vendor-config");
            std::fs::create_dir(&config_dir).unwrap();
            let config = config_dir.join(".claude.json");
            std::fs::write(&config, content).unwrap();
            // The launch record resolves symlinked temp roots, as on macOS.
            // Establish that expected spelling before the child edits the file.
            let canonical_config = std::fs::canonicalize(&config).unwrap();
            assert_eq!(fixture.state().unwrap(), PreparationState::NotStarted);
            fixture.write_spec();
            let mut spec: serde_json::Value =
                serde_json::from_slice(&std::fs::read(&fixture.spec_path).unwrap()).unwrap();
            spec["claude_workspace_trust"] = enabled.into();
            spec["preparation"]["claude_trust"] = true.into();
            std::fs::write(&fixture.spec_path, serde_json::to_vec(&spec).unwrap()).unwrap();
            let (report, terminal, status) = fixture.run_written_shim_in_child(
                None,
                &[
                    ("CLAUDE_CONFIG_DIR", config_dir.as_os_str()),
                    ("HOME", fixture.tmp.path().as_os_str()),
                    (PREP_CHILD_KIND, std::ffi::OsStr::new(child)),
                    ("TEST_HANDOFF_PATH", artifacts.handoff().as_os_str()),
                ],
                &["CLAUDE_CODE_CUSTOM_OAUTH_URL"],
            );
            assert!(
                status.success() && report.is_empty(),
                "status={status:?} report={report} terminal={terminal}"
            );
            assert!(
                terminal.contains("AGENT-RAN"),
                "the agent must run after setup: {terminal}"
            );
            let record = read_preparation_state(&fixture.preparation.state_path, "wc-1")
                .unwrap()
                .unwrap();
            assert_eq!(record.state, PreparationState::Ready);
            let writes = terminal.matches("TRUST-RECORD-WRITTEN-UNDER-LOCK").count();
            assert_eq!(
                writes,
                usize::from(enabled && content == "{}"),
                "{terminal}"
            );
            if enabled && content == "{}" {
                let document: serde_json::Value =
                    serde_json::from_slice(&std::fs::read(&config).unwrap()).unwrap();
                let path = std::fs::canonicalize(&fixture.preparation.cwd).unwrap();
                assert_eq!(
                    document["projects"][path.to_str().unwrap()]["hasTrustDialogAccepted"],
                    true
                );
                assert_eq!(record.claude_trust.unwrap().config_path, canonical_config);
                let state_dir = fixture.tmp.path().join("state");
                remove_preparation_trust_sync(&state_dir, "wc-1", Duration::ZERO).unwrap();
                let document: serde_json::Value =
                    serde_json::from_slice(&std::fs::read(&config).unwrap()).unwrap();
                assert!(
                    document["projects"][path.to_str().unwrap()]
                        .get("hasTrustDialogAccepted")
                        .is_none()
                );
                assert!(
                    read_preparation_state(&fixture.preparation.state_path, "wc-1")
                        .unwrap()
                        .unwrap()
                        .claude_trust
                        .is_none(),
                    "archive clears its cleanup record after removing the key"
                );
            } else {
                assert_eq!(std::fs::read_to_string(&config).unwrap(), content);
                if enabled {
                    assert!(terminal.contains("Claude may ask"));
                } else {
                    assert!(record.claude_trust.is_none());
                }
            }
        }
    }

    /// Spec: with `records_grok_trust`, a launch that prepares a managed checkout records Grok's trust file and the
    /// checkout's path before Grok starts, without touching the file. Archiving then removes what Grok wrote there and
    /// clears the record. Without the field nothing is recorded, and a home that can't be named still starts Grok.
    ///
    /// Why: Grok writes the entry itself, so Farhelm never sees the edit. A record made later could be lost to a crash,
    /// and a different repository that gets the path would be trusted without asking.
    #[farhelm_testtrace::test]
    fn a_trusted_grok_checkout_records_what_archive_removes() {
        for (enabled, home) in [(false, "grok"), (true, "grok"), (true, "")] {
            let fixture = build_d1_fixture(Some("true".into()));
            fixture.install_script(
                "fake-agent",
                "#!/bin/sh\n/bin/cat \"$TEST_STATE_PATH\"\nprintf 'AGENT-RAN\\n'\n",
            );
            let grok_home = fixture.tmp.path().join("grok");
            std::fs::create_dir(&grok_home).unwrap();
            let trust_path = grok_home.join("trusted_folders.toml");
            let other = "[folders.\"/other\"]\ntrusted = true\ndecided_at = 1\n";
            std::fs::write(&trust_path, other).unwrap();
            fixture.write_spec();
            let mut spec: LaunchSpec =
                serde_json::from_slice(&std::fs::read(&fixture.spec_path).unwrap()).unwrap();
            spec.records_grok_trust = enabled;
            std::fs::write(&fixture.spec_path, serde_json::to_vec(&spec).unwrap()).unwrap();
            let usable = !home.is_empty();
            let (report, terminal, status) = fixture.run_written_shim_in_child(
                None,
                &[
                    (
                        "GROK_HOME",
                        if usable {
                            grok_home.as_os_str()
                        } else {
                            std::ffi::OsStr::new("relative")
                        },
                    ),
                    ("HOME", fixture.tmp.path().as_os_str()),
                    (
                        "TEST_STATE_PATH",
                        fixture.preparation.state_path.as_os_str(),
                    ),
                ],
                &[],
            );
            assert!(
                status.success() && report.is_empty(),
                "{terminal}\n{report}"
            );
            assert!(terminal.contains("AGENT-RAN"), "{terminal}");
            assert_eq!(
                terminal.contains("won't be able to remove Grok's folder trust"),
                enabled && !usable,
                "{terminal}"
            );
            assert_eq!(std::fs::read_to_string(&trust_path).unwrap(), other);
            let folder = std::fs::canonicalize(&fixture.preparation.cwd).unwrap();
            let expected = (enabled && usable).then(|| GrokTrustRecord {
                trust_path: trust_path.clone(),
                folder: folder.to_str().unwrap().to_string(),
            });
            // The agent itself saw the record, so it was there before Grok could write anything.
            assert_eq!(
                terminal.contains("\"grok_trust\""),
                expected.is_some(),
                "{terminal}"
            );
            let recorded = || {
                read_preparation_state(&fixture.preparation.state_path, "wc-1")
                    .unwrap()
                    .unwrap()
                    .grok_trust
            };
            assert_eq!(recorded(), expected);
            if expected.is_none() {
                continue;
            }
            std::fs::write(
                &trust_path,
                format!(
                    "{other}\n[folders.\"{}\"]\ntrusted = true\ndecided_at = 2\n",
                    folder.display()
                ),
            )
            .unwrap();
            let state_dir = fixture.tmp.path().join("state");
            remove_preparation_trust_sync(&state_dir, "wc-1", Duration::ZERO).unwrap();
            assert_eq!(
                std::fs::read_to_string(&trust_path).unwrap().trim_end(),
                other.trim_end()
            );
            assert_eq!(recorded(), None);
        }
    }

    /// A retained create can reach a Ready checkout after losing its first
    /// terminal. If the shell now selects a different vendor config, archive
    /// still needs the first record and the second file must stay untouched.
    #[farhelm_testtrace::test]
    fn recovered_create_preserves_the_first_claude_trust_record() {
        let fixture = build_d1_fixture(Some("true".into()));
        let original_dir = fixture.tmp.path().join("original-config");
        let replacement_dir = fixture.tmp.path().join("replacement-config");
        for directory in [&original_dir, &replacement_dir] {
            std::fs::create_dir(directory).unwrap();
            std::fs::write(directory.join(".claude.json"), "{}").unwrap();
        }
        fixture.write_spec();
        let mut spec: LaunchSpec =
            serde_json::from_slice(&std::fs::read(&fixture.spec_path).unwrap()).unwrap();
        spec.claude_workspace_trust = true;
        let artifacts = LaunchArtifacts::from_spec_path(&fixture.spec_path);
        let launch = |config_dir: &Path| {
            std::fs::write(&fixture.spec_path, serde_json::to_vec(&spec).unwrap()).unwrap();
            let (report, terminal, status) = fixture.run_written_shim_in_child(
                None,
                &[
                    ("CLAUDE_CONFIG_DIR", config_dir.as_os_str()),
                    ("HOME", fixture.tmp.path().as_os_str()),
                ],
                &["CLAUDE_CODE_CUSTOM_OAUTH_URL"],
            );
            assert!(
                status.success() && report.is_empty(),
                "{terminal}\n{report}"
            );
            assert!(terminal.contains("AGENT-RAN"), "{terminal}");
            // The child has exited. The service clears this marker before
            // retaking the create, which this shim-only fixture models here.
            std::fs::remove_file(artifacts.handoff()).expect("clear the completed attempt");
            terminal
        };
        assert_eq!(fixture.state().unwrap(), PreparationState::NotStarted);
        let terminal = launch(&original_dir);
        assert!(!terminal.contains("Claude may ask"), "{terminal}");
        assert_eq!(fixture.state().unwrap(), PreparationState::Ready);
        let first_record = std::fs::read(&fixture.preparation.state_path).unwrap();
        let original_config = original_dir.join(".claude.json");
        let trusted_config = std::fs::read(&original_config).unwrap();
        let document: serde_json::Value = serde_json::from_slice(&trusted_config).unwrap();
        let project = std::fs::canonicalize(&fixture.preparation.cwd).unwrap();
        assert_eq!(
            document["projects"][project.to_str().unwrap()]["hasTrustDialogAccepted"],
            true,
            "premise: the first launch applied trust"
        );
        let record: PreparationRecord = serde_json::from_slice(&first_record).unwrap();
        assert_eq!(
            record.claude_trust.unwrap().config_path,
            std::fs::canonicalize(&original_config).unwrap(),
            "premise: archive knows which file the first launch edited"
        );
        let terminal = launch(&replacement_dir);
        assert!(
            terminal.contains("already recorded a different settings file"),
            "{terminal}"
        );
        assert_eq!(
            std::fs::read(replacement_dir.join(".claude.json")).unwrap(),
            b"{}"
        );
        assert_eq!(std::fs::read(&original_config).unwrap(), trusted_config);
        assert_eq!(
            std::fs::read(&fixture.preparation.state_path).unwrap(),
            first_record
        );

        // Reusing the original config is still useful if an external write
        // had lost the key. That repair needs no new archive record.
        std::fs::write(&original_config, "{}").unwrap();
        let terminal = launch(&original_dir);
        assert!(!terminal.contains("Claude may ask"), "{terminal}");
        assert_eq!(std::fs::read(&original_config).unwrap(), trusted_config);
        assert_eq!(
            std::fs::read(&fixture.preparation.state_path).unwrap(),
            first_record
        );
    }

    /// Claude sees the trust edit by the time it starts in an ordinary
    /// folder. An absent opt-in and a damaged config still start the agent.
    #[farhelm_testtrace::test]
    fn plain_claude_launch_applies_saved_workspace_trust_before_exec() {
        for (enabled, content) in [(false, "{}"), (true, "{}"), (true, "[]")] {
            let fixture = build_d1_fixture(None);
            let config_dir = fixture.tmp.path().join("vendor-config");
            std::fs::create_dir(&config_dir).unwrap();
            let config = config_dir.join(".claude.json");
            std::fs::write(&config, content).unwrap();
            fixture.install_script(
                "fake-agent",
                "#!/bin/sh\nprintf 'AGENT-RAN\\n'\n/bin/cat \"$CLAUDE_CONFIG_DIR/.claude.json\"\nprintf '\\nCONFIG-END\\n'\n",
            );
            fixture.write_spec();
            let mut spec: LaunchSpec =
                serde_json::from_slice(&std::fs::read(&fixture.spec_path).unwrap()).unwrap();
            spec.preparation = None;
            spec.claude_workspace_trust = enabled;
            std::fs::write(&fixture.spec_path, serde_json::to_vec(&spec).unwrap()).unwrap();
            let (report, terminal, status) = fixture.run_written_shim_in_child(
                None,
                &[
                    ("CLAUDE_CONFIG_DIR", config_dir.as_os_str()),
                    ("HOME", fixture.tmp.path().as_os_str()),
                ],
                &["CLAUDE_CODE_CUSTOM_OAUTH_URL"],
            );
            assert!(
                status.success() && report.is_empty(),
                "{terminal}\n{report}"
            );
            let (_, observed) = terminal
                .split_once("AGENT-RAN\n")
                .expect("the agent reached exec");
            let (observed, _) = observed
                .split_once("\nCONFIG-END\n")
                .expect("the agent read its config");
            let document: serde_json::Value = serde_json::from_str(observed.trim()).unwrap();
            let cwd = std::fs::canonicalize(&fixture.preparation.cwd).unwrap();
            if enabled && content == "{}" {
                assert_eq!(
                    document["projects"][cwd.to_str().unwrap()]["hasTrustDialogAccepted"],
                    true
                );
            } else {
                assert_eq!(observed.trim(), content);
                assert_eq!(terminal.contains("Claude may ask"), enabled);
            }
            assert_eq!(fixture.state().unwrap(), PreparationState::NotStarted);
        }
    }

    /// The shim leaves home trust alone and starts the agent. An untrusted or
    /// unusable home still warns, and an exact pre-trusted home starts quietly.
    #[farhelm_testtrace::test]
    fn plain_claude_launch_skips_trust_when_home_is_unusable_or_is_the_working_directory() {
        let fixture = build_d1_fixture(None);
        fixture.install_script("fake-agent", "#!/bin/sh\nprintf 'AGENT-RAN\\n'\n");
        let config_dir = fixture.tmp.path().join("vendor-config");
        std::fs::create_dir(&config_dir).unwrap();
        let config = config_dir.join(".claude.json");
        std::fs::write(&config, "{}").unwrap();
        let project = PathBuf::from(&fixture.preparation.cwd);
        std::fs::create_dir_all(&project).unwrap();
        let missing_home = fixture.tmp.path().join("missing-home");
        assert!(!missing_home.exists());
        fixture.write_spec();
        let mut spec: LaunchSpec =
            serde_json::from_slice(&std::fs::read(&fixture.spec_path).unwrap()).unwrap();
        spec.preparation = None;
        spec.working_directory = Some(project.clone());
        spec.claude_workspace_trust = true;
        let artifacts = LaunchArtifacts::from_spec_path(&fixture.spec_path);

        for (home, notice) in [
            (None, "HOME is unset"),
            (Some(std::ffi::OsStr::new("")), "HOME is empty or relative"),
            (
                Some(std::ffi::OsStr::new("relative")),
                "HOME is empty or relative",
            ),
            (Some(missing_home.as_os_str()), "could not resolve HOME"),
            (
                Some(project.as_os_str()),
                "the session folder is your home directory",
            ),
        ] {
            let mut env = vec![("CLAUDE_CONFIG_DIR", config_dir.as_os_str())];
            let mut removed = vec!["CLAUDE_CODE_CUSTOM_OAUTH_URL"];
            if let Some(home) = home {
                env.push(("HOME", home));
            } else {
                removed.push("HOME");
            }
            // Each configuration models a new attempt with a fresh spec.
            std::fs::write(&fixture.spec_path, serde_json::to_vec(&spec).unwrap()).unwrap();
            let (report, terminal, status) =
                fixture.run_written_shim_in_child(None, &env, &removed);
            assert!(
                status.success() && report.is_empty(),
                "{terminal}\n{report}"
            );
            assert!(
                terminal.contains("AGENT-RAN") && terminal.contains(notice),
                "{terminal}"
            );
            assert_eq!(std::fs::read_to_string(&config).unwrap(), "{}");
            // The service clears attempt artifacts before reusing the path.
            std::fs::remove_file(artifacts.handoff()).unwrap();
        }

        let canonical = std::fs::canonicalize(&project).unwrap();
        let seeded = serde_json::to_vec(&serde_json::json!({
            "projects": {
                (canonical.to_str().unwrap()): {"hasTrustDialogAccepted": true}
            }
        }))
        .unwrap();
        std::fs::write(&config, &seeded).unwrap();
        std::fs::write(&fixture.spec_path, serde_json::to_vec(&spec).unwrap()).unwrap();
        let (report, terminal, status) = fixture.run_written_shim_in_child(
            None,
            &[
                ("HOME", project.as_os_str()),
                ("CLAUDE_CONFIG_DIR", config_dir.as_os_str()),
            ],
            &["CLAUDE_CODE_CUSTOM_OAUTH_URL"],
        );
        assert!(
            status.success() && report.is_empty(),
            "{terminal}\n{report}"
        );
        assert!(terminal.contains("AGENT-RAN"), "{terminal}");
        assert!(!terminal.contains("Claude may ask"), "{terminal}");
        assert_eq!(std::fs::read(&config).unwrap(), seeded);
    }

    /// Nothing the shim starts sees a `TMUX` or `TMUX_PANE` it inherited.
    ///
    /// Why: a Farhelm terminal is not a tmux pane, and with them a `tmux
    /// new-window` typed by an agent (or by a hook) would land in whatever
    /// server they name instead of behaving as in an SSH login
    /// (`OUTER_TMUX_ENV_VARS`). Specified:
    /// when the shim itself inherits both, the clone, the preparation hook
    /// and the agent all run with both unset.
    #[farhelm_testtrace::test]
    fn shim_children_run_without_the_outer_tmux_variables() {
        use std::ffi::OsStr;

        let fixture = PrepFixture::new(
            "https://github.com/example/repo.git",
            Some("fixture hook".to_string()),
            "fixture-hook-sh",
        );
        for (program, stage) in [
            ("git", "git"),
            ("fixture-hook-sh", "hook"),
            ("fake-agent", "agent"),
        ] {
            fixture.install_script(program, &format!(
                "#!/bin/sh\nprintf '%s\\n%s\\n' \"${{TMUX-unset}}\" \"${{TMUX_PANE-unset}}\" > '{}'\n",
                fixture.tmp.path().join(stage).display(),
            ));
        }
        let (report, terminal, status) = fixture.run_shim_in_child_with(
            None,
            &[
                ("TMUX", OsStr::new("/tmp/tmux-1000/default,123,0")),
                ("TMUX_PANE", OsStr::new("%7")),
            ],
            &[],
        );
        assert!(status.success(), "{report}: {terminal}");
        assert_eq!(fixture.state().unwrap(), PreparationState::Ready);
        for stage in ["git", "hook", "agent"] {
            assert_eq!(
                std::fs::read_to_string(fixture.tmp.path().join(stage)).unwrap(),
                "unset\nunset\n",
                "{stage} must run without TMUX and TMUX_PANE",
            );
        }
    }

    /// A supervisor nested inside another session must not pass that
    /// session's bearer/socket to Git or a hook. Only the final agent gets
    /// the new spec's authority; all input environment belongs to a child.
    #[farhelm_testtrace::test]
    fn preparation_scrubs_inherited_authority_and_agent_gets_its_own() {
        use std::ffi::OsStr;

        let fixture = PrepFixture::new(
            "https://github.com/example/repo.git",
            Some("fixture hook".to_string()),
            "fixture-hook-sh",
        );
        for (program, stage) in [
            ("git", "git"),
            ("fixture-hook-sh", "hook"),
            ("fake-agent", "agent"),
        ] {
            fixture.install_script(program, &format!(
                "#!/bin/sh\nprintf '%s\\n%s\\n' \"${{FARHELM_SESSION_TOKEN-unset}}\" \"${{FARHELM_SUPERVISOR_SOCK-unset}}\" > '{}'\n",
                fixture.tmp.path().join(stage).display(),
            ));
        }
        let (report, terminal, status) = fixture.run_shim_in_child_with(
            None,
            &[
                (SESSION_TOKEN_ENV_VAR, OsStr::new("outer-token")),
                (
                    SUPERVISOR_SOCK_ENV_VAR,
                    OsStr::new("/outer/supervisor.sock"),
                ),
            ],
            &[],
        );
        assert!(status.success(), "{report}: {terminal}");
        assert_eq!(fixture.state().unwrap(), PreparationState::Ready);
        for stage in ["git", "hook"] {
            assert_eq!(
                std::fs::read_to_string(fixture.tmp.path().join(stage)).unwrap(),
                "unset\nunset\n",
                "{stage} must run without inherited authority",
            );
        }
        assert_eq!(
            std::fs::read_to_string(fixture.tmp.path().join("agent")).unwrap(),
            format!(
                "prep-token\n{}\n",
                fixture.tmp.path().join("supervisor.sock").display()
            ),
        );
    }

    /// Build the standard fixture, apply the caller's per-test wiring
    /// (state overwrites, failure wiring files), run the REAL shim in a
    /// child, and hand back everything worth asserting on.
    fn run_d1_style_fixture(
        hook_body: Option<String>,
    ) -> (PrepFixture, String, String, std::process::ExitStatus) {
        let fixture = build_d1_fixture(hook_body);
        let (report, terminal, status) = fixture.run_shim_in_child();
        (fixture, report, terminal, status)
    }

    /// Whether NO preparation child ran in this fixture: none of the
    /// three stage markers exists. Used by every refusal test.
    fn no_stage_ran(fixture: &PrepFixture) -> bool {
        let marker = fixture.marker();
        let git_ran = PathBuf::from(format!(
            "{}.git-ran",
            marker.with_extension("git").display()
        ));
        !git_ran.exists()
            && !marker.with_extension("git.argv.init.count").exists()
            && !marker.with_extension("hook").exists()
            && !marker.with_extension("agent").exists()
    }

    /// D1: the real shim, driving a fake `git`, a fake hook shell, and a
    /// fake agent — all in a child-only PATH — must run the three stages
    /// IN ORDER (the hook refuses to run before the git marker exists;
    /// the agent refuses before the hook marker), with the EXACT argv
    /// vectors recorded (cache init/fetch, reference-dissociate clone, hook), and
    /// leave the durable state at Ready.
    #[farhelm_testtrace::test]
    fn d1_fake_git_hook_agent_run_in_order_with_exact_argv() {
        let (fixture, report, terminal, status) =
            run_d1_style_fixture(Some("echo hook-body-ran".to_string()));
        let marker = fixture.marker();
        assert!(
            status.success() && report.is_empty(),
            "the shim must complete the preparation without error: \
             status={status:?} report={report} terminal={terminal}"
        );
        let physical = fixture
            .selected_cache()
            .expect("preparation published a cache");
        assert_ne!(physical, fixture.preparation.repo_cache_path);
        let cache = physical.to_str().unwrap();
        let prefix = marker.with_extension("git.argv");
        assert_eq!(
            std::fs::read_to_string(format!("{}.calls", prefix.display())).unwrap(),
            "init\nfetch\nclone\n"
        );
        let (init, _) = read_recorded_argv(&PathBuf::from(format!("{}.init", prefix.display())));
        assert_eq!(init, ["init", "--bare", "-q", cache]);
        let (fetch, _) = read_recorded_argv(&PathBuf::from(format!("{}.fetch", prefix.display())));
        assert_eq!(
            fetch,
            [
                "-c",
                "gc.auto=0",
                "-c",
                "maintenance.auto=false",
                "--git-dir",
                cache,
                "fetch",
                "--prune",
                "https://github.com/example/repo.git",
                "+refs/heads/*:refs/heads/*",
                "+refs/tags/*:refs/tags/*"
            ]
        );
        let (git_argv, _) = read_recorded_argv(&prefix);
        assert_eq!(
            git_argv,
            [
                "-c",
                "core.commitGraph=false",
                "-c",
                "gc.auto=0",
                "-c",
                "maintenance.auto=false",
                "clone",
                "--reference",
                cache,
                "--dissociate",
                "--",
                "https://github.com/example/repo.git",
                &fixture.preparation.cwd
            ]
        );
        // Exact argv of the hook shell: `-c <hook text>`.
        let (hook_argv, hook_cwd) = read_recorded_argv(&marker.with_extension("hook.argv"));
        assert_eq!(hook_argv[0], "-c");
        assert_eq!(hook_argv[1], "echo hook-body-ran");
        // The hook must have run INSIDE the checkout (cwd contract).
        assert_eq!(hook_cwd, fixture.preparation.cwd);
        // Order was proven inside the children (each refuses its
        // predecessor's marker), but assert the durable end state too.
        assert_eq!(fixture.state().unwrap(), PreparationState::Ready);
        // The lock file exists (the shim created it) but holds no lock
        // after the shim finished (the child exited, so the fd is gone).
        assert!(fixture.lock_path().exists());
        // The "terminal" (the child's inherited stdout/stderr) shows the
        // hook's echo and the agent's output, in that order: inherited
        // terminal fds, not captured pipes.
        let hook_pos = terminal.find("hook-body-ran").expect("hook output visible");
        let agent_pos = terminal.find("AGENT-RAN").expect("agent output visible");
        assert!(hook_pos < agent_pos, "hook output must precede the agent's");
        // The state file recorded Ready (asserted above), the sentinel
        // was never written (no failure).
        assert!(
            !status_path_for_spec(&fixture.spec_path)
                .try_exists()
                .unwrap()
        );
    }

    /// A missing field in an old launch spec must deserialize, then fail its
    /// unstarted clone stage; it must never quietly become a network-only clone.
    #[farhelm_testtrace::test]
    fn missing_cache_field_refuses_clone_but_ready_restart_still_works() {
        let mut fixture = build_d1_fixture(Some("echo hook-body-ran".to_string()));
        fixture.write_spec();
        let mut old: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&fixture.spec_path).unwrap()).unwrap();
        old["preparation"]
            .as_object_mut()
            .unwrap()
            .remove("repo_cache_path");
        let parsed: LaunchSpec = serde_json::from_value(old).unwrap();
        fixture.preparation = parsed.preparation.unwrap();
        assert!(fixture.preparation.repo_cache_path.as_os_str().is_empty());
        let (report, terminal, _) = fixture.run_shim_in_child();
        assert!(
            report.contains("cached copy of example/repo")
                && report.contains("predate repository caching")
                && !report.contains("Git's output")
                && !report.contains("GitHub")
                && !report.contains("network"),
            "{report}: {terminal}"
        );
        assert!(no_stage_ran(&fixture));
        assert!(
            matches!(fixture.state().unwrap(), PreparationState::Failed { stage, .. } if stage == "clone")
        );

        // Ready means all preparation work already completed on an earlier
        // launch; neither cache availability nor a new field is needed then.
        // Use a fresh harness result path so the earlier deliberate refusal
        // cannot masquerade as a failed restart after the agent exec succeeds.
        let mut fixture = build_d1_fixture(Some("echo hook-body-ran".to_string()));
        fixture.preparation.repo_cache_path = PathBuf::new();
        write_preparation_state(
            &fixture.preparation.state_path,
            "wc-1",
            &PreparationState::Ready,
            &crate::files::RealFs,
        )
        .unwrap();
        fixture.install_script("fake-agent", "#!/bin/sh\nprintf 'AGENT-RAN\\n'\n");
        let (report, terminal, _) = fixture.run_shim_in_child();
        assert!(
            report.is_empty() && terminal.contains("AGENT-RAN"),
            "{report}: {terminal}"
        );
        assert!(
            !fixture
                .marker()
                .with_extension("git.argv.init.count")
                .exists()
        );
    }

    /// Cache failures are clone-stage failures, and stop before checkout, hook
    /// or agent. A first-use failure has no warm cache to replace, so the shim
    /// makes one attempt and leaves the cache unselected.
    #[farhelm_testtrace::test]
    fn cache_git_failure_has_no_plain_clone_fallback() {
        for stage in ["init", "fetch"] {
            let fixture = build_d1_fixture(Some("echo hook-body-ran".to_string()));
            let prefix = fixture.marker().with_extension("git.argv");
            std::fs::write(format!("{}.{}.fail", prefix.display(), stage), "").unwrap();
            let (report, terminal, _) = fixture.run_shim_in_child();
            assert_eq!(
                std::fs::read_to_string(format!("{}.calls", prefix.display())).unwrap(),
                if stage == "init" {
                    "init\n"
                } else {
                    "init\nfetch\n"
                },
                "first-use failure must not trigger a fresh retry or a plain clone"
            );
            assert!(
                report.contains(&format!("cache {stage} exited with status 44")),
                "{report}: {terminal}"
            );
            assert!(report.contains(fixture.preparation.repo_cache_path.to_str().unwrap()));
            let (init, _) = read_recorded_argv(&prefix.with_extension("argv.init"));
            // Only a failed fetch reached GitHub. A broken local cache
            // must not send the user looking for repository access.
            assert!(
                report.contains("See Git's output in the session's terminal"),
                "{report}"
            );
            assert_eq!(
                report.contains("Could not clone example/repo from GitHub."),
                stage == "fetch",
                "{report}"
            );
            assert_eq!(
                report.contains("cached copy of example/repo"),
                stage == "init",
                "{report}"
            );
            let physical = init.last().unwrap();
            assert_ne!(Path::new(physical), fixture.preparation.repo_cache_path);
            assert!(
                report.matches(physical.as_str()).count() == 1,
                "error must name the Git directory once: {report}"
            );
            assert!(!Path::new(physical).exists());
            assert!(
                matches!(fixture.state().unwrap(), PreparationState::Failed { stage, .. } if stage == "clone")
            );
            assert!(fixture.selected_cache().is_none());
            assert!(!fixture.marker().with_extension("hook").exists());
            assert!(!fixture.marker().with_extension("agent").exists());
        }
    }

    /// D1's hostile-argv check: shell-hostile characters in the clone URL
    /// must REACH the fake git as data (one argv element), never execute
    /// as a command. The fake git records exactly what it received and
    /// the record must equal the hostile string verbatim; the shim itself
    /// refuses metacharacters, so this pins the VALIDATION side instead:
    /// a metacharacter-bearing URL must fail closed at `validate`.
    #[farhelm_testtrace::test]
    fn d1_hostile_url_is_refused_before_any_process_runs() {
        // The recording fakes are installed, not an empty bin directory: the
        // fake git records its entry unconditionally, so `no_stage_ran`
        // below could actually see a clone that started before validation
        // refused the URL.
        let mut fixture = build_d1_fixture(None);
        fixture.preparation.clone_url =
            "https://github.com/example/repo.git; touch /tmp/pwned".to_string();
        let (report, terminal, _status) = fixture.run_shim_in_child();
        assert!(
            !report.is_empty(),
            "the shim must refuse with a report: terminal={terminal}"
        );
        assert!(
            fixture.sentinel_contains("Farhelm could not prepare this session's checkout:")
                && fixture.sentinel_contains("shell metacharacter"),
            "the sentinel must identify the checkout and the reason for refusal: {report}"
        );
        assert!(
            report.contains("shell metacharacter"),
            "the error must name the refusal reason: {report}"
        );
        // Nothing ran: no state transition, no git, no agent.
        assert!(no_stage_ran(&fixture));
    }

    // ---------------------------------------------------------------------
    // D3: failure injection through the shim's real seams — clone spawn
    // failure (no `git` on the child-only PATH), clone nonzero exit, hook
    // nonzero exit, the durable-state write seam, and the restart rules.
    // Every scenario asserts the same fail-closed shape: no agent, the
    // stage error visible on the terminal, the ordinary sentinel, and the
    // durable state naming the failed stage.
    // ---------------------------------------------------------------------

    /// A direct integration sends Git diagnostics to startup notices. The
    /// saved cause must still make sense on a later launch with no such output.
    #[farhelm_testtrace::test]
    fn checkout_output_advice_belongs_to_the_current_launch() {
        let fixture = build_d1_fixture(None);
        let mut spec: LaunchSpec =
            serde_json::from_slice(&std::fs::read(fixture.write_spec()).unwrap()).unwrap();
        let failure = CheckoutFailure::clone("Fetch failed.".into(), true);
        assert!(failure.message(&spec).contains("session's terminal"));
        spec.protocol_stdio = true;
        assert!(failure.message(&spec).contains("session's startup output"));
        assert_eq!(failure.detail, "Fetch failed.");
    }

    /// A missing shell fails after cloning. The shell path is useful for
    /// repair, while the user's command must stay out of the diagnostic.
    #[farhelm_testtrace::test]
    fn missing_hook_shell_does_not_blame_clone() {
        let mut fixture = build_d1_fixture(Some("private-hook-body".into()));
        let missing = fixture.bin_dir().join("absent-shell");
        assert!(!missing.exists());
        fixture.preparation.shell = missing.display().to_string();
        let (report, terminal, _) = fixture.run_shim_in_child();
        assert!(
            report.contains("checkout of example/repo succeeded")
                && report.contains("absent-shell"),
            "{report}"
        );
        assert!(!report.contains("private-hook-body") && !terminal.contains("private-hook-body"));
        assert!(
            matches!(fixture.state().unwrap(), PreparationState::Failed { stage, detail } if stage == "post-clone" && !detail.contains("private-hook-body"))
        );
    }

    /// A warm cache gets one rebuild attempt. If Git cannot even start,
    /// repeating the repair instructions makes the second failure look distinct.
    #[farhelm_testtrace::test]
    fn warm_cache_reports_missing_git_once() {
        let fixture = build_d1_fixture(None);
        let selected = fixture.seed_cache(|_| {});
        assert_eq!(fixture.selected_cache(), Some(selected));
        std::fs::remove_file(fixture.bin_dir().join("git")).unwrap();
        let (report, _, _) = fixture.run_shim_in_child();
        assert_eq!(
            report.matches("Farhelm could not run “git”").count(),
            1,
            "{report}"
        );
        let PreparationState::Failed { detail, .. } = fixture.state().unwrap() else {
            panic!("missing Git must fail checkout");
        };
        assert_eq!(
            detail.matches("Farhelm could not run “git”").count(),
            1,
            "{detail}"
        );
        assert!(!report.contains("Git's output"));
    }

    /// D3: with NO `git` anywhere on the child-only PATH, the clone's
    /// spawn itself fails — the shim must record Failed{stage: clone},
    /// leave the ordinary sentinel, print the stage error, and never
    /// exec the agent or run the hook.
    #[farhelm_testtrace::test]
    fn d3_missing_git_binary_fails_closed_at_clone() {
        let fixture = build_d1_fixture(Some("echo hook-body-ran".to_string()));
        std::fs::remove_file(fixture.bin_dir().join("git")).unwrap();
        let (report, terminal, _status) = fixture.run_shim_in_child();
        assert!(
            report.contains("git")
                && report.contains("PATH")
                && report.contains(fixture.preparation.repo_cache_path.to_str().unwrap())
                && !report.contains("Git's output"),
            "the report must name the clone spawn failure: {report}"
        );
        assert!(fixture.sentinel_contains("PATH"));
        match fixture.state().unwrap() {
            PreparationState::Failed { stage, detail } => {
                assert_eq!(stage, "clone");
                assert!(detail.contains("git") && detail.contains("PATH"));
            }
            other => panic!("expected Failed at clone, got {other:?}"),
        }
        assert!(no_stage_ran(&fixture));
        assert!(
            terminal.contains("git") && terminal.contains("PATH"),
            "the terminal must show the stage error: {terminal}"
        );
    }

    /// D3: a fake git that exits nonzero after leaving a partial file in
    /// the clone target must record Failed{stage: clone}, and the partial
    /// checkout must be retained untouched for inspection.
    #[farhelm_testtrace::test]
    fn d3_git_nonzero_exit_records_failed_clone_and_keeps_the_partial_checkout() {
        let fixture = build_d1_fixture(Some("echo hook-body-ran".to_string()));
        let marker = fixture.marker();
        std::fs::write(
            PathBuf::from(format!(
                "{}.git-fail",
                marker.with_extension("git.argv").display()
            )),
            b"",
        )
        .unwrap();
        let (report, terminal, _status) = fixture.run_shim_in_child();
        assert!(
            report.contains("clone exited with status 1"),
            "the report must name the clone exit status: {report}"
        );
        assert!(fixture.sentinel_contains("Could not clone example/repo from GitHub."));
        assert!(fixture.sentinel_contains("use Clone"));
        assert!(
            terminal.contains("Git's output in the session's terminal"),
            "{terminal}"
        );
        match fixture.state().unwrap() {
            PreparationState::Failed { stage, detail } => {
                assert_eq!(stage, "clone");
                // Restart can quote the cause, but this terminal and the retry
                // instructions belong only to the original launch.
                assert!(detail.contains("clone exited with status 1"));
                assert!(!detail.contains("terminal") && !detail.contains("use Clone"));
            }
            other => panic!("expected Failed at clone, got {other:?}"),
        }
        let partial = fixture.tmp.path().join("checkout").join(".git-partial");
        assert_eq!(
            std::fs::read_to_string(&partial).unwrap(),
            "partial\n",
            "the partial checkout file must be retained untouched"
        );
        assert!(
            !marker.with_extension("hook").exists(),
            "the hook never ran"
        );
        assert!(!terminal.contains("AGENT-RAN"), "the agent never ran");
    }

    /// D3: a hook that exits nonzero must record Failed{stage:
    /// post-clone} naming the stage and status WITHOUT logging the hook's
    /// own text (user content), and the agent must never run.
    #[farhelm_testtrace::test]
    fn d3_hook_nonzero_exit_names_post_clone_without_logging_the_command() {
        let fixture = build_d1_fixture(Some("echo hook-body-ran".to_string()));
        let marker = fixture.marker();
        std::fs::write(
            PathBuf::from(format!(
                "{}.hook-fail",
                marker.with_extension("hook.argv").display()
            )),
            b"",
        )
        .unwrap();
        let (report, terminal, _status) = fixture.run_shim_in_child();
        assert!(
            report.contains("post-clone command exited with status 43"),
            "the report must name the stage and status: {report}"
        );
        assert!(fixture.sentinel_contains("The checkout of example/repo succeeded"));
        assert!(
            !fixture.sentinel_contains("hook-body-ran"),
            "the durable sentinel must never carry the hook's command text"
        );
        match fixture.state().unwrap() {
            PreparationState::Failed { stage, .. } => assert_eq!(stage, "post-clone"),
            other => panic!("expected Failed at post-clone, got {other:?}"),
        }
        assert!(
            PathBuf::from(format!(
                "{}.git-ran",
                marker.with_extension("git").display()
            ))
            .exists(),
            "the clone DID run before the hook failed"
        );
        assert!(!terminal.contains("AGENT-RAN"), "the agent never ran");
    }

    /// D3: with a seam that fails EVERY durable write, the very first
    /// transition (CloneStarted) aborts the launch before any process
    /// runs, the abort's own Failed and sentinel writes fail without
    /// destroying the pre-existing NotStarted record, and nothing runs.
    #[farhelm_testtrace::test]
    fn d3_state_write_failure_fails_closed_before_the_clone() {
        let fixture = build_d1_fixture(Some("echo hook-body-ran".to_string()));
        fixture.write_spec();
        let exe = std::env::current_exe().unwrap();
        let output = std::process::Command::new(&exe)
            .args([
                "--exact",
                "launch::tests::prep_failure_child",
                "--ignored",
                "--nocapture",
            ])
            .env_remove(TRACE_DIR_VARIABLE)
            .env(PREP_CHILD_SPEC, &fixture.spec_path)
            .env(PREP_CHILD_KIND, "fail-at-write")
            .env("PATH", fixture.bin_dir())
            .output()
            .expect("re-run the prep child");
        let report = std::fs::read_to_string(fixture.spec_path.with_extension("child-error"))
            .unwrap_or_default();
        assert!(
            report.contains("Farhelm could not prepare this session's checkout:")
                && report.contains("could not durably record CloneStarted"),
            "the first failed transition must be the root cause: {report}"
        );
        assert!(
            report.contains("could not record launch failure"),
            "the sentinel write's own failure must be surfaced too: {report}"
        );
        // The original NotStarted record is intact and NO sentinel was
        // published (its write failed too).
        assert_eq!(fixture.state().unwrap(), PreparationState::NotStarted);
        assert!(!status_path_for_spec(&fixture.spec_path).exists());
        assert!(no_stage_ran(&fixture), "nothing ran");
        assert!(
            output.status.success(),
            "the child must exit cleanly: {report}"
        );
    }

    /// D3: after a successful preparation, a restart must skip clone AND
    /// hook entirely and exec the agent directly — the fake git REFUSES a
    /// second invocation of any stage (exit 99), so any re-clone fails this loudly,
    /// and the hook's echo proves it did not run again either.
    #[farhelm_testtrace::test]
    fn d3_ready_restart_skips_clone_and_hook() {
        let (mut fixture, report1, terminal1, _status) =
            run_d1_style_fixture(Some("echo hook-body-ran".to_string()));
        let marker = fixture.marker();
        assert!(report1.is_empty(), "first run must succeed: {report1}");
        assert_eq!(fixture.state().unwrap(), PreparationState::Ready);
        // A Restart shares the checkout record and names a new launch generation.
        fixture.spec_path = fixture.spec_path.with_file_name("prep-session.1.json");
        let (report2, terminal2, _status) = fixture.run_shim_in_child();
        assert!(report2.is_empty(), "restart must succeed: {report2}");
        assert_eq!(fixture.state().unwrap(), PreparationState::Ready);
        let hooks =
            terminal1.matches("hook-body-ran").count() + terminal2.matches("hook-body-ran").count();
        assert_eq!(hooks, 1, "the hook must never run again once Ready");
        let agents =
            terminal1.matches("AGENT-RAN").count() + terminal2.matches("AGENT-RAN").count();
        assert_eq!(agents, 2, "the agent runs on BOTH launches");
        let git_ran = PathBuf::from(format!(
            "{}.git-ran",
            marker.with_extension("git").display()
        ));
        assert!(git_ran.exists(), "the clone ran exactly once (the marker)");
        // The git argv record proves there was exactly ONE clone
        // invocation (a second would have failed with exit 99).
        let (_, _) = read_recorded_argv(&marker.with_extension("git.argv"));
        let (hook_argv2, _) = read_recorded_argv(&marker.with_extension("hook.argv"));
        assert_eq!(hook_argv2, vec!["-c", "echo hook-body-ran"]);
    }

    /// D3 restart rules: a durable CloneStarted (a crash mid-clone) must
    /// be REFUSED — no automatic retry, no agent, state preserved.
    #[farhelm_testtrace::test]
    fn d3_clone_started_restart_is_refused_without_rerunning_anything() {
        let fixture = build_d1_fixture(Some("echo hook-body-ran".to_string()));
        write_preparation_state(
            &fixture.preparation.state_path,
            "wc-1",
            &PreparationState::CloneStarted,
            &crate::files::RealFs,
        )
        .unwrap();
        let (report, terminal, _status) = fixture.run_shim_in_child();
        assert!(
            report.contains("did not finish") && report.contains("CloneStarted"),
            "the refusal must name the state and the no-retry rule: {report}"
        );
        assert!(fixture.sentinel_contains("Farhelm could not prepare this session's checkout:"));
        assert_eq!(
            fixture.state().unwrap(),
            PreparationState::CloneStarted,
            "the refusal must not overwrite the state evidence"
        );
        assert!(no_stage_ran(&fixture));
        assert!(terminal.contains("Farhelm could not prepare this session's checkout:"));
    }

    /// D3 restart rules: a durable Failed state must be refused with the
    /// recorded stage in the message, state preserved, nothing rerun.
    #[farhelm_testtrace::test]
    fn d3_failed_state_restart_is_refused() {
        let fixture = build_d1_fixture(Some("echo hook-body-ran".to_string()));
        write_preparation_state(
            &fixture.preparation.state_path,
            "wc-1",
            &PreparationState::Failed {
                stage: "clone".to_string(),
                detail: "git clone exited with status 1".to_string(),
            },
            &crate::files::RealFs,
        )
        .unwrap();
        let (report, _terminal, _status) = fixture.run_shim_in_child();
        assert!(
            report.contains("previously failed at stage") && report.contains("clone"),
            "the refusal must quote the recorded failure: {report}"
        );
        assert_eq!(
            fixture.state().unwrap(),
            PreparationState::Failed {
                stage: "clone".to_string(),
                detail: "git clone exited with status 1".to_string(),
            },
            "the refusal must not overwrite the state evidence"
        );
        assert!(no_stage_ran(&fixture));
        assert!(fixture.sentinel_contains("Farhelm could not prepare this session's checkout:"));
    }

    /// D3 fail-closed contract: an ABSENT state file is an error, never a
    /// silent NotStarted — the create path publishes NotStarted before
    /// spawning the terminal, so absence means the evidence is gone.
    #[farhelm_testtrace::test]
    fn d3_absent_state_file_fails_closed() {
        let fixture = build_d1_fixture(Some("echo hook-body-ran".to_string()));
        std::fs::remove_file(&fixture.preparation.state_path).unwrap();
        let (report, _terminal, _status) = fixture.run_shim_in_child();
        assert!(
            report.contains("does not exist") && report.contains("never treated as NotStarted"),
            "absence must be refused loudly: {report}"
        );
        assert!(fixture.sentinel_contains("Farhelm could not prepare this session's checkout:"));
        assert!(
            !fixture.preparation.state_path.exists(),
            "the refusal must not recreate the state file"
        );
        assert!(no_stage_ran(&fixture));
    }

    /// D3 fail-closed contract: a corrupt state file is refused (and
    /// preserved) — a durability-bearing write never leaves torn content,
    /// so corruption means something beneath that promise went wrong.
    #[farhelm_testtrace::test]
    fn d3_corrupt_state_file_fails_closed() {
        let fixture = build_d1_fixture(Some("echo hook-body-ran".to_string()));
        std::fs::write(&fixture.preparation.state_path, b"{not json").unwrap();
        let (report, _terminal, _status) = fixture.run_shim_in_child();
        assert!(
            report.contains("not parseable"),
            "corruption must be refused loudly: {report}"
        );
        assert_eq!(
            std::fs::read(&fixture.preparation.state_path).unwrap(),
            b"{not json",
            "the refusal must preserve the corrupt file as evidence"
        );
        assert!(no_stage_ran(&fixture));
    }

    /// D3 identity check: a launch aimed at a directory that was REPLACED
    /// since allocation (device/inode no longer match) must be refused
    /// before any process runs, and record Failed{stage: cwd-identity}.
    #[farhelm_testtrace::test]
    fn d3_replaced_directory_fails_the_identity_check() {
        let mut fixture = build_d1_fixture(Some("echo hook-body-ran".to_string()));
        fixture.preparation.directory_device += 1;
        fixture.preparation.directory_inode += 1;
        let (report, _terminal, _status) = fixture.run_shim_in_child();
        assert!(
            report.contains("Farhelm could not prepare this session's checkout:")
                && report.contains("was replaced"),
            "the identity refusal must be actionable: {report}"
        );
        match fixture.state().unwrap() {
            PreparationState::Failed { stage, .. } => assert_eq!(stage, "cwd-identity"),
            other => panic!("expected Failed at cwd-identity, got {other:?}"),
        }
        assert!(fixture.sentinel_contains("Farhelm could not prepare this session's checkout:"));
        assert!(no_stage_ran(&fixture));
    }

    // ---------------------------------------------------------------------
    // D2: the REAL git, offline — a local bare repo made reachable
    // through the exact HTTPS fixture URL via `url.<base>.insteadOf`,
    // configured with GIT_CONFIG_* variables ON THE CHILD COMMAND (never
    // the test process). No network, no credentials.
    // ---------------------------------------------------------------------

    /// A complete hand-placed spare, reached through a child-only URL rewrite.
    /// The wrapper pins the selected Git and private config for both direct
    /// take calls and real shim children, without changing this process's env.
    struct SpareFixture {
        prep: PrepFixture,
        seed: PathBuf,
        upstream: PathBuf,
        slot: PathBuf,
        git: PathBuf,
        home: PathBuf,
        calls: PathBuf,
    }

    impl SpareFixture {
        /// Seed two branches and two tags, so assertions about pruned and moved
        /// refs establish that data existed before the take, rather than merely
        /// testing absence. `advance` deletes `old-tag` and moves `moving-tag`.
        fn new() -> Self {
            let mut prep = PrepFixture::new("https://github.com/example/repo.git", None, "/bin/sh");
            prep.preparation.keep_spare = true;
            prep.preparation.cwd = Path::new(&prep.preparation.cwd)
                .canonicalize()
                .unwrap()
                .to_str()
                .unwrap()
                .to_owned();
            prep.spec_path = prep
                .tmp
                .path()
                .join(format!("{}.0.json", uuid::Uuid::new_v4()));
            let root = prep.tmp.path().canonicalize().unwrap();
            let seed = root.join("seed");
            let upstream = root.join("upstream.git");
            let home = root.join("home");
            std::fs::create_dir(&home).unwrap();
            std::fs::create_dir(&seed).unwrap();
            let git = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
                .map(|directory| directory.join("git"))
                .find(|path| path.is_file())
                .expect("real Git is required for spare take fixtures")
                .canonicalize()
                .unwrap();
            let slot = root
                .join(crate::working_copies::SPARE_DIR_NAME)
                .join("example/repo");
            std::fs::create_dir_all(slot.parent().unwrap()).unwrap();
            let calls = root.join("git-calls");
            let fixture = Self {
                prep,
                seed,
                upstream,
                slot,
                git,
                home,
                calls,
            };
            std::fs::write(fixture.home.join(".gitconfig"), format!(
                "[url \"file://{}\"]\n\tinsteadOf = https://github.com/example/repo.git\n[clone]\n\tdefaultRemoteName = upstream\n",
                fixture.upstream.display())).unwrap();
            fixture.command(&fixture.seed, &["init", "-q"]);
            fixture.command(&fixture.seed, &["symbolic-ref", "HEAD", "refs/heads/trunk"]);
            fixture.command(&fixture.seed, &["config", "user.name", "fixture"]);
            fixture.command(
                &fixture.seed,
                &["config", "user.email", "fixture@example.invalid"],
            );
            std::fs::write(fixture.seed.join("changed.txt"), "before\n").unwrap();
            std::fs::write(fixture.seed.join("unchanged.txt"), "unchanged\n").unwrap();
            fixture.command(&fixture.seed, &["add", "."]);
            fixture.command(&fixture.seed, &["commit", "-qm", "initial"]);
            fixture.command(&fixture.seed, &["branch", "obsolete"]);
            fixture.command(&fixture.seed, &["tag", "old-tag"]);
            fixture.command(&fixture.seed, &["tag", "moving-tag"]);
            fixture.command(
                &fixture.seed,
                &["init", "--bare", "-q", fixture.upstream.to_str().unwrap()],
            );
            fixture.command(
                &fixture.seed,
                &["push", fixture.upstream.to_str().unwrap(), "--all"],
            );
            fixture.command(
                &fixture.seed,
                &["push", fixture.upstream.to_str().unwrap(), "--tags"],
            );
            fixture.command(
                &fixture.upstream,
                &["symbolic-ref", "HEAD", "refs/heads/trunk"],
            );
            fixture.command(
                &fixture.seed,
                &[
                    "clone",
                    "--origin",
                    "upstream",
                    "--",
                    &fixture.prep.preparation.clone_url,
                    fixture.slot.to_str().unwrap(),
                ],
            );
            assert_eq!(
                fixture.command(&fixture.slot, &["symbolic-ref", "HEAD"]),
                "refs/heads/trunk\n"
            );
            assert!(fixture.slot.join(".git").is_dir());
            fixture.install_wrapper("");
            let marker = farhelm_proto::text::shell_quote(fixture.prep.marker().to_str().unwrap());
            fixture.prep.install_script(
                "fake-agent",
                &format!("#!/bin/sh\nprintf 'agent\\n' >> {marker}\n"),
            );
            fixture
        }

        /// Run small fixture setup/observation commands with only the selected
        /// Git's helper path and private HOME. No ambient repository can leak in.
        fn command(&self, cwd: &Path, args: &[&str]) -> String {
            let output = self.output(cwd, args);
            assert!(output.status.success(), "fixture Git {args:?}: {output:?}");
            String::from_utf8(output.stdout).unwrap()
        }

        /// The same command without the success check, for a premise that Git
        /// refuses something.
        fn output(&self, cwd: &Path, args: &[&str]) -> std::process::Output {
            let mut command = std::process::Command::new(&self.git);
            command
                .env_clear()
                .env("PATH", std::env::var_os("PATH").unwrap_or_default())
                .env("HOME", &self.home)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", self.home.join(".gitconfig"))
                .env("GIT_CONFIG_SYSTEM", "/dev/null")
                .current_dir(cwd)
                .args(args);
            if let Some(path) = std::env::var_os("GIT_EXEC_PATH") {
                command.env("GIT_EXEC_PATH", path);
            }
            command.output().unwrap()
        }

        /// The injected prefix changes only a named Git boundary. All ordinary
        /// commands, including fallback clone, still run the same real Git.
        fn install_wrapper(&self, prefix: &str) {
            let quote = farhelm_proto::text::shell_quote;
            let exec_path = std::env::var_os("GIT_EXEC_PATH")
                .map(|path| format!("export GIT_EXEC_PATH={}\n", quote(path.to_str().unwrap())))
                .unwrap_or_default();
            self.prep.install_script("git", &format!(
                "#!/bin/sh\nexport HOME={}\nexport GIT_CONFIG_NOSYSTEM=1\nexport GIT_CONFIG_GLOBAL={}\nexport GIT_CONFIG_SYSTEM=/dev/null\nunset GIT_CONFIG_COUNT GIT_CONFIG_PARAMETERS\n{exec_path}printf '%s\\n' \"$*\" >> {}\n{prefix}\nexec {} \"$@\"\n",
                quote(self.home.to_str().unwrap()), quote(self.home.join(".gitconfig").to_str().unwrap()),
                quote(self.calls.to_str().unwrap()), quote(self.git.to_str().unwrap())));
        }

        /// Advance the original branch and add, delete and move refs, while
        /// leaving the default branch unchanged for a valid take. The new commit
        /// changes `changed.txt`, adds `added.md` and leaves `unchanged.txt`.
        fn advance(&self) {
            std::fs::write(self.seed.join("changed.txt"), "after\n").unwrap();
            std::fs::write(self.seed.join("added.md"), "from upstream\n").unwrap();
            self.command(&self.seed, &["add", "changed.txt", "added.md"]);
            self.command(&self.seed, &["commit", "-qm", "advance"]);
            self.command(&self.seed, &["tag", "new-tag"]);
            self.command(&self.seed, &["tag", "--force", "moving-tag"]);
            self.command(
                &self.seed,
                &[
                    "push",
                    self.upstream.to_str().unwrap(),
                    "trunk",
                    "refs/tags/new-tag",
                    "+refs/tags/moving-tag",
                    ":obsolete",
                    ":refs/tags/old-tag",
                ],
            );
        }

        /// Load the exact serialized launch shape the real shim uses. Its
        /// canonical session/generation filename also names startup's claim.
        fn spec(&self) -> LaunchSpec {
            serde_json::from_slice(&std::fs::read(self.prep.write_spec()).unwrap()).unwrap()
        }

        /// Direct take tests can distinguish declined from failed without
        /// substituting a fake clone implementation for production fallback.
        fn take(&self) -> Result<bool, CheckoutFailure> {
            let spec = self.spec();
            spare_take::take(&spec, &self.prep.preparation, &spec.status_file)
        }

        /// Without a supervisor this fixture keeps the exact name the shim
        /// left. Require a single entry so a second copy can't mask a leak.
        fn leftover(&self, prefix: &str) -> PathBuf {
            let mut entries = std::fs::read_dir(self.slot.parent().unwrap()).unwrap();
            let entry = entries.next().expect("expected a leftover").unwrap();
            assert!(entries.next().is_none());
            assert!(
                entry.file_name().to_str().unwrap().starts_with(prefix),
                "{entry:?}"
            );
            entry.path()
        }

        /// Read recorded argv only after the owned command has ended. Each
        /// fixture is private, so another test cannot contribute calls.
        fn calls(&self) -> String {
            std::fs::read_to_string(&self.calls).unwrap_or_default()
        }
    }

    /// A direct session has no terminal for Git's branch list. Exercise
    /// both cache policies against a private upstream and check that a
    /// missing remote still fails visibly even with quiet fetches.
    #[farhelm_testtrace::test]
    fn direct_cache_fetch_is_quiet() {
        for (direct, missing) in [(true, false), (true, true), (false, false)] {
            let fixture = SpareFixture::new();
            let mut spec = fixture.spec();
            spec.protocol_stdio = direct;
            if missing {
                std::fs::rename(&fixture.upstream, fixture.home.join("offline")).unwrap();
            }
            let prep = &fixture.prep.preparation;
            let diagnostic = fixture.home.join("git-error");
            if missing {
                fixture.install_wrapper(&format!(
                    "export LC_ALL=C\nexec 2>>{}",
                    farhelm_proto::text::shell_quote(diagnostic.to_str().unwrap())
                ));
            }
            let result = clone_with_repo_cache(&spec, prep);
            if missing {
                assert!(
                    std::fs::read_to_string(diagnostic)
                        .unwrap()
                        .contains("fatal:")
                );
                assert!(result.unwrap_err().message(&spec).contains("cache fetch"));
            } else {
                result.unwrap();
            }
            let calls = fixture.calls();
            let fetch = calls
                .lines()
                .find(|line| line.contains(" fetch "))
                .expect("cache refresh");
            assert_eq!(fetch.contains(" --quiet "), direct, "{fetch}");
            assert!(fetch.contains(" --prune "), "{fetch}");
        }
    }

    /// A spare bypasses the cache. Its fetch and fast-forward must both
    /// stay quiet even when upstream moved tags and changed the worktree.
    #[farhelm_testtrace::test]
    fn direct_spare_update_is_quiet() {
        let fixture = SpareFixture::new();
        fixture.advance();
        let mut spec = fixture.spec();
        spec.protocol_stdio = true;
        assert!(spare_take::take(&spec, &fixture.prep.preparation, &spec.status_file).unwrap());
        let calls = fixture.calls();
        assert!(
            calls.contains(" fetch --quiet --force --prune --prune-tags upstream"),
            "{calls}"
        );
        assert!(
            calls.contains(
                " merge --ff-only --no-verify-signatures --quiet refs/remotes/upstream/trunk"
            ),
            "{calls}"
        );
    }

    /// An unchanged spare still avoids the cache lock and automatic cleanup,
    /// while preserving the allocated inode and timestamps. Fetch and merge
    /// must both override Git cleanup because the user waits on each command.
    #[farhelm_testtrace::test]
    fn spare_take_unchanged_avoids_cache_and_preserves_identity() {
        let fixture = SpareFixture::new();
        let metadata = std::fs::metadata(&fixture.prep.preparation.cwd).unwrap();
        let identity = crate::working_copies::DirectoryEvidence::capture(
            &std::fs::File::open(&fixture.prep.preparation.cwd).unwrap(),
        )
        .unwrap();
        let before = std::fs::metadata(fixture.slot.join("unchanged.txt"))
            .unwrap()
            .modified()
            .unwrap();
        let raw_name = std::ffi::OsStr::from_bytes(b"untracked-\xff");
        std::fs::write(fixture.slot.join(raw_name), b"hook-created content").unwrap();
        std::os::unix::fs::symlink("/unrelated-target", fixture.slot.join("link")).unwrap();
        // A regular file at the cache parent makes any cache acquire fail;
        // success therefore distinguishes take from an unnoticed clone.
        std::fs::write(
            fixture
                .prep
                .preparation
                .repo_cache_path
                .parent()
                .unwrap()
                .parent()
                .unwrap(),
            b"cache unavailable",
        )
        .unwrap();
        assert!(fixture.take().unwrap());
        let after = std::fs::metadata(&fixture.prep.preparation.cwd).unwrap();
        assert_eq!((metadata.dev(), metadata.ino()), (after.dev(), after.ino()));
        identity
            .verify(&std::fs::File::open(&fixture.prep.preparation.cwd).unwrap())
            .unwrap();
        assert_eq!(
            std::fs::read(Path::new(&fixture.prep.preparation.cwd).join(raw_name)).unwrap(),
            b"hook-created content"
        );
        assert_eq!(
            std::fs::read_link(Path::new(&fixture.prep.preparation.cwd).join("link")).unwrap(),
            PathBuf::from("/unrelated-target")
        );
        assert_eq!(
            before,
            std::fs::metadata(Path::new(&fixture.prep.preparation.cwd).join("unchanged.txt"))
                .unwrap()
                .modified()
                .unwrap()
        );
        assert!(!fixture.slot.exists());
        let calls = fixture.calls();
        assert_eq!(
            calls
                .lines()
                .filter(|line| line.contains(" fetch "))
                .count(),
            1,
            "{calls}"
        );
        assert!(
            calls.lines().any(|line| line == "-c gc.auto=0 -c maintenance.auto=false -c remote.upstream.followRemoteHEAD=always fetch --force --prune --prune-tags upstream"),
            "spare fetch must force moved tags and disable automatic cleanup: {calls}"
        );
        assert!(
            calls.lines().any(|line| line == "-c gc.auto=0 -c maintenance.auto=false merge --ff-only --no-verify-signatures refs/remotes/upstream/trunk"),
            "spare fast-forward must skip signature checks and automatic cleanup: {calls}"
        );
        assert!(
            !calls
                .lines()
                .any(|line| line.starts_with("clone ") || line.contains("--git-dir ")),
            "{calls}"
        );
    }

    /// Ref updates and final-folder filtering must coexist: deleted refs are
    /// pruned, unchanged files retain old metadata, changed files run smudge,
    /// and post-merge precedes the ordinary post-clone command and agent in the
    /// real shim. A tag that upstream moved ends up where an ordinary clone
    /// would have it; an unforced fetch fails on it and with it the launch.
    #[farhelm_testtrace::test]
    fn spare_take_updates_refs_filters_and_hooks_in_final_folder() {
        let mut fixture = SpareFixture::new();
        let quote = farhelm_proto::text::shell_quote;
        let events = fixture.prep.marker();
        let smudge = fixture.prep.tmp.path().join("smudge");
        std::fs::write(
            &smudge,
            format!(
                "#!/bin/sh\nprintf 'smudge:%s:%s\\n' \"$PWD\" \"$1\" >> {}\n/bin/cat\n",
                quote(events.to_str().unwrap())
            ),
        )
        .unwrap();
        std::fs::set_permissions(&smudge, std::fs::Permissions::from_mode(0o700)).unwrap();
        fixture.command(
            &fixture.slot,
            &[
                "config",
                "filter.probe.smudge",
                &format!("{} %f", quote(smudge.to_str().unwrap())),
            ],
        );
        fixture.command(&fixture.slot, &["config", "filter.probe.clean", "/bin/cat"]);
        std::fs::create_dir_all(fixture.slot.join(".git/info")).unwrap();
        std::fs::write(
            fixture.slot.join(".git/info/attributes"),
            "*.txt filter=probe\n",
        )
        .unwrap();
        let hooks = fixture.prep.tmp.path().join("hooks");
        std::fs::create_dir(&hooks).unwrap();
        fixture.command(
            &fixture.slot,
            &["config", "core.hooksPath", hooks.to_str().unwrap()],
        );
        std::fs::write(
            hooks.join("post-merge"),
            format!(
                "#!/bin/sh\nprintf 'merge:%s\\n' \"$PWD\" >> {}\n",
                quote(events.to_str().unwrap())
            ),
        )
        .unwrap();
        std::fs::set_permissions(
            hooks.join("post-merge"),
            std::fs::Permissions::from_mode(0o700),
        )
        .unwrap();
        fixture.prep.preparation.post_clone = Some(format!(
            "printf 'hook:%s\\n' \"$PWD\" >> {}",
            quote(events.to_str().unwrap())
        ));
        let before = std::fs::metadata(fixture.slot.join("unchanged.txt"))
            .unwrap()
            .modified()
            .unwrap();
        let before_refs = fixture.command(&fixture.slot, &["show-ref"]);
        assert!(
            before_refs.contains("old-tag")
                && before_refs.contains("obsolete")
                && !before_refs.contains("new-tag"),
            "{before_refs}"
        );
        let old_commit = fixture.command(&fixture.slot, &["rev-parse", "HEAD"]);
        assert_eq!(
            fixture.command(&fixture.slot, &["rev-parse", "refs/tags/moving-tag"]),
            old_commit,
            "premise: the spare has the tag where it was before upstream moved it"
        );
        fixture.advance();
        let new_commit = fixture.command(&fixture.upstream, &["rev-parse", "refs/tags/moving-tag"]);
        assert_ne!(new_commit, old_commit, "premise: upstream moved the tag");
        let (report, terminal, status) = fixture.prep.run_shim_in_child();
        assert!(status.success() && report.is_empty(), "{report} {terminal}");
        assert_eq!(fixture.prep.state().unwrap(), PreparationState::Ready);
        let cwd = Path::new(&fixture.prep.preparation.cwd);
        assert_eq!(
            std::fs::read_to_string(cwd.join("changed.txt")).unwrap(),
            "after\n"
        );
        assert_eq!(
            std::fs::metadata(cwd.join("unchanged.txt"))
                .unwrap()
                .modified()
                .unwrap(),
            before
        );
        let refs = fixture.command(cwd, &["show-ref"]);
        assert!(
            refs.contains("refs/tags/new-tag")
                && !refs.contains("old-tag")
                && !refs.contains("obsolete"),
            "{refs}"
        );
        assert_eq!(
            fixture.command(cwd, &["rev-parse", "refs/tags/moving-tag"]),
            new_commit
        );
        let events = std::fs::read_to_string(events).unwrap();
        assert_eq!(
            events,
            format!(
                "smudge:{}:changed.txt\nmerge:{}\nhook:{}\nagent\n",
                cwd.display(),
                cwd.display(),
                cwd.display()
            )
        );
        assert!(terminal.contains("Farhelm: updating a checkout prepared earlier from GitHub."));
        assert!(!terminal.contains("git version"));
    }

    /// A user whose Git refuses unsigned merges can still start from a spare
    /// (R-N5ZT0): the fast-forward completes a clone, which an ordinary clone
    /// does without any signature check. With the check, every unsigned commit
    /// pushed since the spare was built would fail the launch after the move,
    /// when no ordinary clone is possible any more.
    ///
    /// The premise is shown in a separate clone: with the same setting, a plain
    /// fast-forward to the same commit is refused for its missing signature.
    #[farhelm_testtrace::test]
    fn spare_take_ignores_the_merge_signature_setting() {
        let fixture = SpareFixture::new();
        let config = fixture.home.join(".gitconfig");
        let mut settings = std::fs::read_to_string(&config).unwrap();
        settings.push_str("[merge]\n\tverifySignatures = true\n");
        std::fs::write(&config, settings).unwrap();
        let plain = fixture.home.join("plain");
        fixture.command(
            &fixture.home,
            &[
                "clone",
                "--origin",
                "upstream",
                "-q",
                &fixture.prep.preparation.clone_url,
                plain.to_str().unwrap(),
            ],
        );
        let old_commit = fixture.command(&plain, &["rev-parse", "HEAD"]);
        fixture.advance();
        let new_commit = fixture.command(&fixture.upstream, &["rev-parse", "refs/heads/trunk"]);
        fixture.command(&plain, &["fetch", "-q", "--force", "upstream"]);
        let refused = fixture.output(&plain, &["merge", "--ff-only", "upstream/trunk"]);
        assert!(
            !refused.status.success()
                && String::from_utf8_lossy(&refused.stderr).contains("signature"),
            "premise: Git refuses the unsigned commit: {refused:?}"
        );
        assert_eq!(
            fixture.command(&plain, &["rev-parse", "HEAD"]),
            old_commit,
            "premise: the refused merge moved nothing"
        );

        assert!(fixture.take().unwrap());
        let cwd = Path::new(&fixture.prep.preparation.cwd);
        assert_eq!(fixture.command(cwd, &["rev-parse", "HEAD"]), new_commit);
        assert_eq!(
            std::fs::read_to_string(cwd.join("changed.txt")).unwrap(),
            "after\n"
        );
    }

    /// A failed authenticated fetch must not turn into a second clone attempt,
    /// hook or agent. The failed stage survives for Restart even though the
    /// unused checkout is already in private trash.
    #[farhelm_testtrace::test]
    fn spare_take_fetch_failure_never_clones_or_runs_later_steps() {
        let fixture = SpareFixture::new();
        fixture.install_wrapper("if [ \"$7\" = fetch ]; then exit 23; fi");
        let (report, terminal, _) = fixture.prep.run_shim_in_child();
        assert!(
            report.contains("fetch exited with status 23")
                && report.contains("placed no files")
                && report.contains("Git's output")
                && !report.contains("spare fetch"),
            "{report} {terminal}"
        );
        assert!(
            matches!(fixture.prep.state().unwrap(), PreparationState::Failed { stage, .. } if stage == "clone")
        );
        assert!(!fixture.prep.marker().exists());
        let calls = fixture.calls();
        assert_eq!(
            calls
                .lines()
                .filter(|line| line.contains(" fetch "))
                .count(),
            1
        );
        assert!(!calls.contains("clone ") && !calls.contains("merge "));
        assert!(fixture.leftover(".repo:trash-").join(".git").is_dir());
        assert!(
            std::fs::read_dir(&fixture.prep.preparation.cwd)
                .unwrap()
                .next()
                .is_none()
        );
        let (report, _, _) = fixture.prep.run_shim_in_child();
        assert!(report.contains("not automatically repeated"), "{report}");
        assert_eq!(fixture.calls(), calls);
    }

    /// Old/unknown Git and a disabled flag leave the ready slot untouched,
    /// preserving today's clone rather than failing at an unsupported option.
    #[farhelm_testtrace::test]
    fn spare_take_off_old_unknown_and_empty_decline() {
        for version in ["git version 2.16.6", "unrecognized wrapper"] {
            let fixture = SpareFixture::new();
            fixture.install_wrapper(&format!(
                "if [ \"$1\" = --version ]; then printf '%s\\n' '{version}'; exit 0; fi"
            ));
            assert!(!fixture.take().unwrap());
            assert!(fixture.slot.join(".git").is_dir());
            assert!(!fixture.calls().contains(" fetch "));
            let (report, terminal, status) = fixture.prep.run_shim_in_child();
            assert!(status.success() && report.is_empty(), "{report} {terminal}");
            assert!(fixture.calls().contains("--dissociate"));
            assert!(fixture.slot.join(".git").is_dir());
        }
        let mut fixture = SpareFixture::new();
        fixture.prep.preparation.keep_spare = false;
        assert!(!fixture.take().unwrap());
        assert!(fixture.calls().is_empty());
        let (report, terminal, status) = fixture.prep.run_shim_in_child();
        assert!(status.success() && report.is_empty(), "{report} {terminal}");
        assert!(fixture.calls().contains("--dissociate"));
        // The empty-slot check needs a fresh empty allocated destination;
        // it must not borrow the checkout populated by the preceding clone.
        let fixture = SpareFixture::new();
        std::fs::rename(&fixture.slot, fixture.slot.with_file_name("parked")).unwrap();
        assert!(!fixture.take().unwrap());
    }

    /// A file in the ready slot cannot be opened for confined removal. It
    /// must stay claimed, or every runtime cleanup would try to remove it.
    #[farhelm_testtrace::test]
    fn spare_take_plain_file_stays_claimed() {
        let fixture = SpareFixture::new();
        std::fs::rename(&fixture.slot, fixture.seed.join("unused")).unwrap();
        std::fs::write(&fixture.slot, "unexpected").unwrap();
        assert!(fixture.slot.is_file());
        assert!(!fixture.take().unwrap());
        assert_eq!(
            std::fs::read_to_string(fixture.leftover(".repo:claimed-")).unwrap(),
            "unexpected"
        );
    }

    /// Losing a race for a trash name can't overwrite its occupant, turn a
    /// decline into a launch failure or hide a failed fetch behind a retry.
    #[farhelm_testtrace::test]
    fn spare_take_trash_collision_keeps_claim_and_outcome() {
        for fail_fetch in [false, true] {
            let fixture = SpareFixture::new();
            let spec = fixture.spec();
            if fail_fetch {
                fixture.install_wrapper("if [ \"$7\" = fetch ]; then exit 23; fi");
            } else {
                fixture.command(&fixture.slot, &["checkout", "--detach", "-q"]);
            }
            let trash = crate::spare_checkouts::trash_name("repo");
            let occupied = fixture
                .slot
                .with_file_name(std::ffi::OsStr::from_bytes(trash.to_bytes()));
            // An empty directory could be replaced by an ordinary rename.
            std::fs::create_dir(&occupied).unwrap();
            assert!(occupied.is_dir());
            let mut attempted = false;
            let result = spare_take::take_with_rename(
                &spec,
                &fixture.prep.preparation,
                &spec.status_file,
                &mut crate::working_copies::rename_at_noreplace,
                |_| {
                    attempted = true;
                    trash
                },
            );
            assert!(attempted, "the unused copy should have gone to trash");
            if fail_fetch {
                assert!(
                    result
                        .unwrap_err()
                        .detail
                        .contains("fetch exited with status 23")
                );
            } else {
                assert!(!result.unwrap());
            }
            std::fs::remove_dir(occupied).expect("collision must leave the empty directory intact");
            assert!(fixture.leftover(".repo:claimed-").join(".git").is_dir());
        }
    }

    /// A destination that changes after the claim is a launch failure. No
    /// entry has moved, so the whole spare can still go to runtime cleanup.
    #[farhelm_testtrace::test]
    fn spare_take_changed_destination_trashes_unused_claim() {
        let fixture = SpareFixture::new();
        let path = Path::new(&fixture.prep.preparation.cwd).join("unexpected");
        assert!(!path.exists());
        fixture.install_wrapper(&format!(
            "if [ \"$7\" = fetch ]; then printf occupied > {}; fi",
            farhelm_proto::text::shell_quote(path.to_str().unwrap())
        ));
        assert!(
            fixture
                .take()
                .unwrap_err()
                .detail
                .contains("allocated checkout is not empty")
        );
        assert_eq!(std::fs::read_to_string(path).unwrap(), "occupied");
        assert!(fixture.leftover(".repo:trash-").join(".git").is_dir());
    }

    /// Structural metadata failures leave the destination empty and the copy
    /// in trash. No network request is needed to reject a non-plain clone.
    #[farhelm_testtrace::test]
    fn spare_take_refuses_unsupported_git_layouts_before_fetch() {
        for kind in [
            "missing",
            "gitfile",
            "symlink",
            "detached",
            "worktree",
            "common",
            "bare",
            "alternates",
        ] {
            let fixture = SpareFixture::new();
            match kind {
                "missing" => {
                    std::fs::rename(fixture.slot.join(".git"), fixture.slot.join("parked-git"))
                        .unwrap()
                }
                "gitfile" => {
                    std::fs::rename(fixture.slot.join(".git"), fixture.slot.join("parked-git"))
                        .unwrap();
                    std::fs::write(fixture.slot.join(".git"), "gitdir: parked-git\n").unwrap();
                }
                "symlink" => {
                    std::fs::rename(fixture.slot.join(".git"), fixture.slot.join("parked-git"))
                        .unwrap();
                    std::os::unix::fs::symlink("parked-git", fixture.slot.join(".git")).unwrap();
                }
                "detached" => {
                    fixture.command(&fixture.slot, &["checkout", "--detach", "-q"]);
                }
                "worktree" => {
                    fixture.command(
                        &fixture.slot,
                        &["config", "core.worktree", fixture.slot.to_str().unwrap()],
                    );
                }
                "common" => {
                    std::fs::write(fixture.slot.join(".git/commondir"), "../parked\n").unwrap();
                }
                "bare" => {
                    fixture.command(&fixture.slot, &["config", "core.bare", "true"]);
                }
                "alternates" => {
                    std::fs::write(
                        fixture.slot.join(".git/objects/info/alternates"),
                        "/unavailable/objects\n",
                    )
                    .unwrap();
                }
                _ => unreachable!(),
            }
            assert!(!fixture.take().unwrap(), "layout {kind}");
            assert!(fixture.leftover(".repo:trash-").is_dir());
            assert!(!fixture.calls().contains(" fetch "), "layout {kind}");
            assert!(
                std::fs::read_dir(&fixture.prep.preparation.cwd)
                    .unwrap()
                    .next()
                    .is_none()
            );
        }
    }

    /// Deleting the checked-out upstream branch is structural fallback on
    /// every Git version, including old versions with a stale remote HEAD.
    #[farhelm_testtrace::test]
    fn spare_take_deleted_branch_falls_back_to_real_clone() {
        let fixture = SpareFixture::new();
        fixture.command(&fixture.seed, &["branch", "replacement"]);
        fixture.command(
            &fixture.seed,
            &["push", fixture.upstream.to_str().unwrap(), "replacement"],
        );
        fixture.command(
            &fixture.upstream,
            &["symbolic-ref", "HEAD", "refs/heads/replacement"],
        );
        fixture.command(
            &fixture.seed,
            &["push", fixture.upstream.to_str().unwrap(), ":trunk"],
        );
        let (report, terminal, status) = fixture.prep.run_shim_in_child();
        assert!(status.success() && report.is_empty(), "{report} {terminal}");
        assert_eq!(
            fixture.command(
                Path::new(&fixture.prep.preparation.cwd),
                &["symbolic-ref", "HEAD"]
            ),
            "refs/heads/replacement\n"
        );
        assert!(fixture.calls().contains("--dissociate"));
        assert!(fixture.leftover(".repo:trash-").join(".git").is_dir());
    }

    /// An upstream branch rewound behind the spare's commit must not leave the
    /// session on history upstream removed: `merge --ff-only` succeeds there
    /// without moving, so only the ancestry check before the move catches it,
    /// and the launch clones the current upstream into the still-empty folder.
    #[farhelm_testtrace::test]
    fn spare_take_rewound_branch_falls_back_to_real_clone() {
        let fixture = SpareFixture::new();
        fixture.advance();
        fixture.command(&fixture.slot, &["fetch", "-q", "upstream"]);
        fixture.command(
            &fixture.slot,
            &["merge", "-q", "--ff-only", "upstream/trunk"],
        );
        fixture.command(
            &fixture.seed,
            &[
                "push",
                "-q",
                "--force",
                fixture.upstream.to_str().unwrap(),
                "HEAD~1:refs/heads/trunk",
            ],
        );
        let rewound = fixture.command(&fixture.upstream, &["rev-parse", "refs/heads/trunk"]);
        assert_ne!(
            fixture.command(&fixture.slot, &["rev-parse", "HEAD"]),
            rewound,
            "premise: the spare sits on the commit upstream removed"
        );
        // A strict rewind, not a divergence: the old fast-forward was a no-op.
        fixture.command(
            &fixture.slot,
            &["merge-base", "--is-ancestor", rewound.trim(), "HEAD"],
        );
        let (report, terminal, status) = fixture.prep.run_shim_in_child();
        assert!(status.success() && report.is_empty(), "{report} {terminal}");
        let cwd = Path::new(&fixture.prep.preparation.cwd);
        assert_eq!(fixture.command(cwd, &["rev-parse", "HEAD"]), rewound);
        assert_eq!(
            std::fs::read_to_string(cwd.join("changed.txt")).unwrap(),
            "before\n"
        );
        let calls = fixture.calls();
        assert!(calls.contains("merge-base --is-ancestor"), "{calls}");
        assert!(calls.contains("--dissociate"), "{calls}");
        assert!(!calls.contains("merge --ff-only"), "{calls}");
    }

    /// A Git hook may leave files in the spare that the update would overwrite,
    /// which an ordinary clone doesn't have to deal with (R-KTMR7, R-WM8AM). The
    /// fast-forward refuses such an update, and it runs after the move, so the
    /// launch would fail where a clone works.
    ///
    /// Specified: for a changed tracked file and for a new file that upstream
    /// has added meanwhile, the real shim ends Ready through an ordinary clone
    /// of the newer commit. The spare is fetched exactly once, nothing is moved
    /// or merged, and the copy in private trash keeps the hook's file for the
    /// supervisor's cleanup.
    #[farhelm_testtrace::test]
    fn spare_take_files_in_the_way_fall_back_to_real_clone() {
        for (name, updated) in [("changed.txt", "after\n"), ("added.md", "from upstream\n")] {
            let fixture = SpareFixture::new();
            std::fs::write(fixture.slot.join(name), "from the hook\n").unwrap();
            fixture.advance();
            let new_commit = fixture.command(&fixture.upstream, &["rev-parse", "refs/heads/trunk"]);
            assert_ne!(
                fixture.command(&fixture.slot, &["rev-parse", "HEAD"]),
                new_commit,
                "premise: an update is due"
            );
            let (report, terminal, status) = fixture.prep.run_shim_in_child();
            assert!(
                status.success() && report.is_empty(),
                "{name}: {report} {terminal}"
            );
            assert_eq!(fixture.prep.state().unwrap(), PreparationState::Ready);
            let cwd = Path::new(&fixture.prep.preparation.cwd);
            assert_eq!(fixture.command(cwd, &["rev-parse", "HEAD"]), new_commit);
            assert_eq!(std::fs::read_to_string(cwd.join(name)).unwrap(), updated);
            let calls = fixture.calls();
            assert_eq!(
                calls
                    .lines()
                    .filter(|line| line.contains("followRemoteHEAD=always fetch "))
                    .count(),
                1,
                "{name}: {calls}"
            );
            assert!(
                calls.contains("read-tree -n -m -u HEAD"),
                "the check itself declined, not a step before it: {name}: {calls}"
            );
            assert!(calls.contains("--dissociate"), "{name}: {calls}");
            assert!(!calls.contains("merge --ff-only"), "{name}: {calls}");
            assert_eq!(
                std::fs::read_to_string(fixture.leftover(".repo:trash-").join(name)).unwrap(),
                "from the hook\n"
            );
        }
    }

    /// Files a hook changed or added don't cost the user the spare as long as
    /// the update leaves them alone (R-WM8AM): the take succeeds, brings the
    /// update in and keeps the hook's content.
    ///
    /// The check for files in the way is a silent inspection, so it must not
    /// start the program a user set as `core.fsmonitor` either. The premise is
    /// that the same Git command does start it without the override. Other
    /// steps of the take may start it: the visible fetch does so in the claimed
    /// copy, and the fast-forward in the final folder. So the program records
    /// its folder, and the Git wrapper empties that record right before the
    /// check. A claimed folder in it afterwards comes from the check alone.
    ///
    /// The wrapper also makes the check take longer than the one second that the
    /// other queries get, as a large repository would, and the take must still
    /// succeed (R-JZFWY).
    #[farhelm_testtrace::test]
    fn spare_take_keeps_hook_changes_the_update_does_not_touch() {
        let fixture = SpareFixture::new();
        let record = fixture.home.join("fsmonitor-folders");
        let monitor = fixture.home.join("fsmonitor");
        std::fs::write(
            &monitor,
            format!(
                "#!/bin/sh\npwd >> {}\nexit 1\n",
                farhelm_proto::text::shell_quote(record.to_str().unwrap())
            ),
        )
        .unwrap();
        std::fs::set_permissions(&monitor, std::fs::Permissions::from_mode(0o700)).unwrap();
        fixture.command(
            &fixture.slot,
            &["config", "core.fsmonitor", monitor.to_str().unwrap()],
        );
        fixture.command(
            &fixture.slot,
            &["read-tree", "-n", "-m", "-u", "HEAD", "HEAD"],
        );
        assert_eq!(
            std::fs::read_to_string(&record).unwrap().lines().next(),
            fixture.slot.to_str(),
            "premise: Git starts the program for this command"
        );
        fixture.install_wrapper(&format!(
            "if [ \"$3\" = read-tree ]; then : > {}; /bin/sleep 1.5; fi",
            farhelm_proto::text::shell_quote(record.to_str().unwrap())
        ));
        std::fs::write(fixture.slot.join("unchanged.txt"), "from the hook\n").unwrap();
        std::fs::write(fixture.slot.join("generated"), "by the hook\n").unwrap();
        fixture.advance();

        assert!(fixture.take().unwrap());
        let cwd = Path::new(&fixture.prep.preparation.cwd);
        for (name, content) in [
            ("changed.txt", "after\n"),
            ("added.md", "from upstream\n"),
            ("unchanged.txt", "from the hook\n"),
            ("generated", "by the hook\n"),
        ] {
            assert_eq!(std::fs::read_to_string(cwd.join(name)).unwrap(), content);
        }
        assert!(
            fixture
                .calls()
                .contains("-c core.fsmonitor= read-tree -n -m -u HEAD"),
            "premise: the check ran: {}",
            fixture.calls()
        );
        let folders = std::fs::read_to_string(&record).unwrap();
        assert!(!folders.contains(":claimed-"), "{folders}");
    }

    /// Renaming HEAD without deleting the old branch is detected only on new
    /// Git; older versions intentionally accept the clone-time HEAD value.
    #[farhelm_testtrace::test]
    fn spare_take_default_branch_change_obeys_git_capability() {
        let fixture = SpareFixture::new();
        fixture.command(&fixture.seed, &["branch", "replacement"]);
        fixture.command(
            &fixture.seed,
            &["push", fixture.upstream.to_str().unwrap(), "replacement"],
        );
        fixture.command(
            &fixture.upstream,
            &["symbolic-ref", "HEAD", "refs/heads/replacement"],
        );
        let version = fixture.command(&fixture.seed, &["--version"]);
        let version = version.strip_prefix("git version ").unwrap();
        let mut parts = version.split('.');
        let pair = (
            parts.next().unwrap().parse::<u64>().unwrap(),
            parts.next().unwrap().parse::<u64>().unwrap(),
        );
        assert_eq!(fixture.take().unwrap(), pair < (2, 48));
    }

    /// A new entry after enumeration prevents the final rmdir. The checkout
    /// is complete, so advice about a partial move would mislead the user.
    #[farhelm_testtrace::test]
    fn spare_take_failed_cleanup_keeps_the_complete_checkout() {
        let fixture = SpareFixture::new();
        let spec = fixture.spec();
        let failure = spare_take::take_with_rename(
            &spec,
            &fixture.prep.preparation,
            &spec.status_file,
            &mut |from, name, to, target| {
                crate::working_copies::rename_at_noreplace(from, name, to, target)?;
                if name == c".git" {
                    std::fs::create_dir(fixture.leftover(".repo:claimed-").join("late"))?;
                }
                Ok(())
            },
            crate::spare_checkouts::trash_name,
        )
        .unwrap_err();
        assert!(fixture.leftover(".repo:claimed-").join("late").is_dir());
        assert!(
            Path::new(&fixture.prep.preparation.cwd)
                .join("changed.txt")
                .is_file()
        );
        let message = failure.message(&spec);
        assert!(
            message.contains("files are in place")
                && message.contains("could not remove the leftover folder"),
            "{message}"
        );
        assert!(!message.contains("Git's output"), "{message}");
    }

    /// An empty destination after the first failed move permits trashing the
    /// spare and cloning. Once .git moved, both halves must stay in place.
    #[farhelm_testtrace::test]
    fn spare_take_rename_failure_boundary_retains_partial_checkout() {
        for fail_after_git in [false, true] {
            let fixture = SpareFixture::new();
            let spec = fixture.spec();
            write_preparation_state(
                &fixture.prep.preparation.state_path,
                "wc-1",
                &PreparationState::CloneStarted,
                &crate::files::RealFs,
            )
            .unwrap();
            let mut moved = 0;
            let mut failed_move = false;
            let result = spare_take::take_with_rename(
                &spec,
                &fixture.prep.preparation,
                &spec.status_file,
                &mut |from, name, to, target| {
                    if name == c".git" && !fail_after_git {
                        failed_move = true;
                        return Err(std::io::Error::from_raw_os_error(libc::EXDEV));
                    }
                    if fail_after_git && moved == 1 {
                        failed_move = true;
                        return Err(std::io::Error::other("entry move failure"));
                    }
                    crate::working_copies::rename_at_noreplace(from, name, to, target)?;
                    if name == c".git" {
                        moved = 1;
                    }
                    Ok(())
                },
                crate::spare_checkouts::trash_name,
            );
            assert!(failed_move, "the take must reach the injected move failure");
            if fail_after_git {
                let failure = result.unwrap_err();
                assert!(failure.detail.contains("Some files are already"));
                assert!(failure.detail.contains("entry move failure"));
                assert!(!failure.message(&spec).contains("Git's output"));
                assert!(
                    fixture
                        .leftover(".repo:claimed-")
                        .join("changed.txt")
                        .is_file()
                );
                assert!(
                    Path::new(&fixture.prep.preparation.cwd)
                        .join(".git")
                        .is_dir()
                );
                let (report, _, _) = fixture.prep.run_shim_in_child();
                assert!(report.contains("not automatically repeated"), "{report}");
            } else {
                assert!(!result.unwrap());
                assert!(fixture.leftover(".repo:trash-").join(".git").is_dir());
                assert!(
                    std::fs::read_dir(&fixture.prep.preparation.cwd)
                        .unwrap()
                        .next()
                        .is_none()
                );
            }
            assert!(!fixture.calls().contains("merge ") && !fixture.calls().contains("clone "));
        }
    }

    /// A filesystem can report failure after moving .git. Losing certainty
    /// about the first rename must protect the rest of the claim just like
    /// a known partial move, with no fallback clone.
    #[farhelm_testtrace::test]
    fn spare_take_uncertain_first_move_keeps_claim() {
        let fixture = SpareFixture::new();
        let spec = fixture.spec();
        let result = spare_take::take_with_rename(
            &spec,
            &fixture.prep.preparation,
            &spec.status_file,
            &mut |from, name, to, target| {
                crate::working_copies::rename_at_noreplace(from, name, to, target)?;
                if name == c".git" {
                    return Err(std::io::Error::other("lost rename reply"));
                }
                Ok(())
            },
            crate::spare_checkouts::trash_name,
        );
        let failure = result.unwrap_err();
        assert!(failure.detail.contains("Files may already"));
        assert!(failure.detail.contains("lost rename reply"));
        assert!(!failure.message(&spec).contains("Git's output"));
        assert!(
            Path::new(&fixture.prep.preparation.cwd)
                .join(".git")
                .is_dir()
        );
        assert!(
            fixture
                .leftover(".repo:claimed-")
                .join("changed.txt")
                .is_file()
        );
    }

    /// A single no-replace claim selects the winner without waiting for a
    /// cache lock. Independent allocated directories must not share contents.
    #[farhelm_testtrace::test]
    fn spare_take_concurrent_launches_have_one_winner() {
        let fixture = SpareFixture::new();
        let first = fixture.spec();
        let mut second = first.clone();
        second.session_id = uuid::Uuid::new_v4().to_string();
        second.status_file = fixture
            .prep
            .tmp
            .path()
            .join(format!("{}.0.status", second.session_id));
        let directory = fixture
            .prep
            .tmp
            .path()
            .canonicalize()
            .unwrap()
            .join("other-checkout");
        std::fs::create_dir(&directory).unwrap();
        let mut preparation = fixture.prep.preparation.clone();
        let metadata = std::fs::metadata(&directory).unwrap();
        preparation.cwd = directory.to_str().unwrap().to_owned();
        preparation.directory_device = metadata.dev();
        preparation.directory_inode = metadata.ino();
        let barrier = std::sync::Barrier::new(2);
        let outcomes = std::thread::scope(|scope| {
            let left = scope.spawn(|| {
                barrier.wait();
                spare_take::take(&first, &fixture.prep.preparation, &first.status_file).unwrap()
            });
            let right = scope.spawn(|| {
                barrier.wait();
                spare_take::take(&second, &preparation, &second.status_file).unwrap()
            });
            [left.join().unwrap(), right.join().unwrap()]
        });
        assert_eq!(outcomes.into_iter().filter(|taken| *taken).count(), 1);
        assert_ne!(
            Path::new(&fixture.prep.preparation.cwd)
                .join(".git")
                .exists(),
            directory.join(".git").exists()
        );
        assert_eq!(
            fixture
                .calls()
                .lines()
                .filter(|line| line.contains(" fetch "))
                .count(),
            1
        );
    }

    /// A claimed folder cannot be mistaken for Ready after interruption.
    /// Restart refuses durable CloneStarted without issuing any Git command.
    #[farhelm_testtrace::test]
    fn spare_take_interrupted_claim_is_not_restarted() {
        let fixture = SpareFixture::new();
        let spec = fixture.spec();
        let name = crate::spare_checkouts::claim_name("repo", &spec.session_id, 0).unwrap();
        std::fs::rename(
            &fixture.slot,
            fixture
                .slot
                .parent()
                .unwrap()
                .join(std::ffi::OsStr::from_bytes(name.to_bytes())),
        )
        .unwrap();
        write_preparation_state(
            &fixture.prep.preparation.state_path,
            "wc-1",
            &PreparationState::CloneStarted,
            &crate::files::RealFs,
        )
        .unwrap();
        let (report, _, _) = fixture.prep.run_shim_in_child();
        assert!(report.contains("not automatically repeated"));
        assert!(fixture.calls().is_empty());
        assert!(!fixture.prep.marker().exists());
    }

    /// Verbose or stuck version wrappers are optional-path refusal, not
    /// unbounded terminal spam or a preparation hang. The query leader is reaped.
    #[farhelm_testtrace::test]
    fn spare_take_bounded_queries_decline_and_reap() {
        for body in [
            "while :; do printf 'version flood\\n'; done",
            "while :; do :; done",
            "(/usr/bin/tail -f /dev/null) & printf 'git version 2.43.0\\n'; exit 0",
        ] {
            let fixture = SpareFixture::new();
            let pid = fixture.prep.tmp.path().join("query.pid");
            fixture.install_wrapper(&format!(
                "if [ \"$1\" = --version ]; then printf '%s' \"$$\" > {}; {body}; fi",
                farhelm_proto::text::shell_quote(pid.to_str().unwrap())
            ));
            assert!(!fixture.take().unwrap());
            let leader = std::fs::read_to_string(pid)
                .unwrap()
                .parse::<libc::pid_t>()
                .unwrap();
            // SAFETY: signal zero observes this fixture's captured/reaped child,
            // not an unrelated process selected by a command-name search.
            assert_eq!(unsafe { libc::kill(leader, 0) }, -1);
            assert!(fixture.slot.join(".git").is_dir());
            assert!(!fixture.calls().contains(" fetch "));
        }
    }

    /// Omitted false keeps old retained launch encodings stable; a missing
    /// private field must never enable a take after a supervisor upgrade.
    #[farhelm_testtrace::test]
    fn spare_take_private_flag_is_omitted_and_defaults_false() {
        let fixture = PrepFixture::new("https://github.com/example/repo.git", None, "/bin/sh");
        let value = serde_json::to_value(&fixture.preparation).unwrap();
        assert!(value.get("keep_spare").is_none());
        let decoded: CheckoutPreparation = serde_json::from_value(value).unwrap();
        assert!(!decoded.keep_spare);
    }

    /// A positively observed replacement or nonempty allocation is a refusal,
    /// never permission to fall through into clone at that same destination.
    #[farhelm_testtrace::test]
    fn spare_take_unsafe_destination_fails_before_claim() {
        for replaced in [false, true] {
            let mut fixture = SpareFixture::new();
            if replaced {
                fixture.prep.preparation.directory_inode += 1;
            } else {
                std::fs::write(
                    Path::new(&fixture.prep.preparation.cwd).join("foreign"),
                    b"retained",
                )
                .unwrap();
            }
            let failure = fixture.take().unwrap_err();
            let message = failure.message(&fixture.spec());
            assert!(
                message.contains("ready checkout") && message.contains("placed no files"),
                "{message}"
            );
            assert!(
                message.contains(if replaced { "replaced" } else { "not empty" }),
                "{message}"
            );
            assert!(
                message.contains("use Clone")
                    && !message.contains("Git's output")
                    && !message.contains("GitHub"),
                "{message}"
            );
            assert!(fixture.slot.join(".git").is_dir());
            assert!(!fixture.calls().contains(" fetch "));
        }
    }

    /// A fast-forward that fails after the move has nothing to fall back to:
    /// the launch fails, keeps the moved content, a hook's changes included,
    /// and never runs later steps or repeats itself on Restart. The wrapper
    /// supplies the failure, because the check before the move already catches
    /// the files that would make a real fast-forward refuse.
    #[farhelm_testtrace::test]
    fn spare_take_final_merge_failure_retains_checkout_and_refuses_restart() {
        let fixture = SpareFixture::new();
        fixture.install_wrapper("if [ \"$5\" = merge ]; then exit 24; fi");
        std::fs::write(fixture.slot.join("unchanged.txt"), "local hook edits\n").unwrap();
        fixture.advance();
        let (report, terminal, _) = fixture.prep.run_shim_in_child();
        assert!(
            report.contains("fast-forward exited with status 24")
                && report.contains("Git may already have changed some files")
                && report.contains("Git's output"),
            "{report} {terminal}"
        );
        assert_eq!(
            std::fs::read_to_string(Path::new(&fixture.prep.preparation.cwd).join("unchanged.txt"))
                .unwrap(),
            "local hook edits\n"
        );
        assert!(!fixture.prep.marker().exists());
        assert!(!fixture.slot.exists());
        let calls = fixture.calls();
        let (report, _, _) = fixture.prep.run_shim_in_child();
        assert!(report.contains("not automatically repeated"));
        assert_eq!(calls, fixture.calls());
    }

    /// The synchronous preparation API is also used from async test/service
    /// contexts; bounded local queries must not nest a Tokio runtime there.
    #[farhelm_testtrace::test]
    async fn spare_take_inside_runtime_uses_its_isolated_query_context() {
        let fixture = SpareFixture::new();
        assert!(fixture.take().unwrap());
    }

    /// An inherited repository override must not redirect checkout preparation's
    /// forced fetch into an unrelated repository. The foreign branch and tag are
    /// absent upstream, so pruning them would expose the original data-loss bug;
    /// reaching Ready also proves that ordinary Git configuration still works.
    #[farhelm_testtrace::test]
    fn d2_real_git_preparation_preserves_inherited_git_dir_repository() {
        let setup = tempfile::tempdir().unwrap();
        let upstream = setup.path().join("upstream");
        let foreign = setup.path().join("foreign");
        // Every setup and observation command owns its environment. The dangerous
        // variable belongs only to the shim child, never to this test process.
        let git = |directory: &Path, args: &[&str]| {
            let output = std::process::Command::new("git")
                .env_clear()
                .env("PATH", std::env::var_os("PATH").unwrap_or_default())
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_SYSTEM", "/dev/null")
                .current_dir(directory)
                .args(args)
                .output()
                .expect("run isolated fixture Git");
            assert!(output.status.success(), "fixture Git {args:?}: {output:?}");
            output.stdout
        };
        for directory in [&upstream, &foreign] {
            std::fs::create_dir(directory).unwrap();
            git(directory, &["init", "-q"]);
            std::fs::write(directory.join("tracked.txt"), "fixture content\n").unwrap();
            git(directory, &["add", "."]);
            git(
                directory,
                &[
                    "-c",
                    "user.name=fixture",
                    "-c",
                    "user.email=fixture@example.invalid",
                    "commit",
                    "-qm",
                    "fixture",
                ],
            );
        }
        git(&foreign, &["branch", "foreign-branch"]);
        git(&foreign, &["tag", "foreign-tag"]);
        // A checked-out branch makes Git refuse the fetch before pruning. Keep
        // HEAD detached so that protection cannot hide the destructive case.
        git(&foreign, &["checkout", "--detach", "-q"]);
        assert_eq!(
            git(&foreign, &["rev-parse", "--abbrev-ref", "HEAD"]),
            b"HEAD\n"
        );
        let refs_before = git(&foreign, &["show-ref"]);
        let refs_text = String::from_utf8(refs_before.clone()).unwrap();
        assert!(refs_text.contains(" refs/heads/foreign-branch\n"));
        assert!(refs_text.contains(" refs/tags/foreign-tag\n"));
        let upstream_refs = String::from_utf8(git(&upstream, &["show-ref"])).unwrap();
        assert!(!upstream_refs.contains("foreign-branch"));
        assert!(!upstream_refs.contains("foreign-tag"));
        let foreign_git = foreign.join(".git");
        let metadata_before = std::fs::metadata(&foreign_git).unwrap();
        assert!(metadata_before.is_dir());
        let config_before = std::fs::read(foreign_git.join("config")).unwrap();

        let fixture = PrepFixture::new("https://github.com/example/repo.git", None, "/bin/sh");
        fixture.install_script("fake-agent", "#!/bin/sh\nexit 0\n");
        let child_path = format!(
            "{}:{}",
            fixture.bin_dir().display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let rewrite_key = format!("url.{}.insteadOf", upstream.display());
        let (report, terminal, status) = fixture.run_shim_in_child_with(
            Some(std::ffi::OsStr::new(&child_path)),
            &[
                ("GIT_DIR", foreign_git.as_os_str()),
                ("GIT_CONFIG_COUNT", std::ffi::OsStr::new("1")),
                ("GIT_CONFIG_KEY_0", std::ffi::OsStr::new(&rewrite_key)),
                (
                    "GIT_CONFIG_VALUE_0",
                    std::ffi::OsStr::new("https://github.com/example/repo.git"),
                ),
                ("GIT_CONFIG_GLOBAL", std::ffi::OsStr::new("/dev/null")),
                ("GIT_CONFIG_SYSTEM", std::ffi::OsStr::new("/dev/null")),
            ],
            // Preserve the deliberately injected GIT_DIR while removing other
            // ambient repository overrides from the shim's test environment.
            &["GIT_WORK_TREE", "GIT_COMMON_DIR", "GIT_INDEX_FILE"],
        );
        assert_eq!(
            git(&foreign, &["show-ref"]),
            refs_before,
            "foreign refs changed: {report} {terminal}"
        );
        let metadata_after = std::fs::metadata(&foreign_git).unwrap();
        assert!(metadata_after.is_dir());
        assert_eq!(metadata_after.dev(), metadata_before.dev());
        assert_eq!(metadata_after.ino(), metadata_before.ino());
        assert_eq!(
            std::fs::read(foreign_git.join("config")).unwrap(),
            config_before
        );
        assert!(
            status.success() && report.is_empty(),
            "preparation failed: {report} {terminal}"
        );
        assert_eq!(fixture.state().unwrap(), PreparationState::Ready);
        assert_eq!(
            std::fs::read_to_string(Path::new(&fixture.preparation.cwd).join("tracked.txt"))
                .unwrap(),
            "fixture content\n"
        );
    }

    /// Hosts with explicit-only bare repository discovery must still prepare
    /// fresh checkouts. The policy stays enabled for the real shim's fetch and
    /// reference clone; reaching Ready with the tracked file and agent marker
    /// proves neither stage bypassed the cache or stopped at an error.
    #[farhelm_testtrace::test]
    fn d2_real_git_prepares_checkout_with_explicit_bare_policy() {
        let setup = tempfile::tempdir().unwrap();
        let work = setup.path().join("work");
        let bare = setup.path().join("upstream.git");
        let config = setup.path().join("gitconfig");
        std::fs::write(&config, "[safe]\n\tbareRepository = explicit\n").unwrap();
        // Keep fixture and shim Git configuration identical, without changing
        // the test process or borrowing the operator's repository settings.
        let git = |args: &[&str]| {
            std::process::Command::new("git")
                .args(args)
                .env_clear()
                .env("PATH", std::env::var_os("PATH").unwrap_or_default())
                .env("GIT_CONFIG_GLOBAL", &config)
                .env("GIT_CONFIG_SYSTEM", "/dev/null")
                .output()
                .expect("run isolated fixture Git")
        };
        std::fs::create_dir(&work).unwrap();
        std::fs::write(work.join("tracked.txt"), "explicit policy content\n").unwrap();
        for args in [
            vec!["init", "-q", work.to_str().unwrap()],
            vec!["-C", work.to_str().unwrap(), "add", "."],
            vec![
                "-C",
                work.to_str().unwrap(),
                "-c",
                "user.name=fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "commit",
                "-qm",
                "fixture",
            ],
            vec![
                "clone",
                "--bare",
                "-q",
                work.to_str().unwrap(),
                bare.to_str().unwrap(),
            ],
        ] {
            let output = git(&args);
            assert!(output.status.success(), "fixture Git {args:?}: {output:?}");
        }
        let refused = git(&[
            "-C",
            bare.to_str().unwrap(),
            "rev-parse",
            "--is-bare-repository",
        ]);
        assert!(
            !refused.status.success(),
            "premise: implicit bare discovery must be refused"
        );
        assert!(
            String::from_utf8_lossy(&refused.stderr).contains("safe.bareRepository"),
            "premise: refusal must come from the explicit policy: {refused:?}"
        );
        let rewrite = format!("url.{}.insteadOf", bare.display());
        assert!(
            git(&[
                "config",
                "--file",
                config.to_str().unwrap(),
                &rewrite,
                "https://github.com/example/repo.git"
            ])
            .status
            .success()
        );

        let fixture = PrepFixture::new("https://github.com/example/repo.git", None, "/bin/sh");
        fixture.install_script(
            "fake-agent",
            "#!/bin/sh\nprintf 'EXPLICIT-POLICY-AGENT-RAN\\n'\n",
        );
        assert!(
            fixture.selected_cache().is_none(),
            "premise: cache starts absent"
        );
        let child_path = format!(
            "{}:{}",
            fixture.bin_dir().display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let (report, terminal, status) = fixture.run_shim_in_child_with(
            Some(std::ffi::OsStr::new(&child_path)),
            &[
                ("GIT_CONFIG_GLOBAL", config.as_os_str()),
                ("GIT_CONFIG_SYSTEM", std::ffi::OsStr::new("/dev/null")),
                ("GIT_CONFIG_COUNT", std::ffi::OsStr::new("0")),
            ],
            &[
                "GIT_DIR",
                "GIT_WORK_TREE",
                "GIT_COMMON_DIR",
                "GIT_INDEX_FILE",
                "GIT_CONFIG_PARAMETERS",
            ],
        );
        assert!(
            status.success() && report.is_empty(),
            "preparation failed: {report} {terminal}"
        );
        assert_eq!(fixture.state().unwrap(), PreparationState::Ready);
        assert!(
            terminal.contains("EXPLICIT-POLICY-AGENT-RAN"),
            "agent did not run: {terminal}"
        );
        assert!(fixture.selected_cache().unwrap().join("objects").is_dir());
        assert_eq!(
            std::fs::read_to_string(Path::new(&fixture.preparation.cwd).join("tracked.txt"))
                .unwrap(),
            "explicit policy content\n"
        );
    }

    /// A graph-backed reference must not make dissociation lose the checkout's tree.
    ///
    /// Git before 2.55 needs both a graph covering HEAD and a non-local transport
    /// to expose this bug. Prepopulate the cache so the shim's fetch brings no
    /// new commits; file:// avoids the local-path fast path that hides the bug.
    /// Assert successful preparation rather than a broken plain clone, so the
    /// test stays useful after Git is fixed.
    #[farhelm_testtrace::test]
    fn d2_real_git_clones_with_a_commit_graph_in_the_cache() {
        let setup = tempfile::tempdir().unwrap();
        let work = setup.path().join("work");
        let bare = setup.path().join("upstream.git");
        std::fs::create_dir(&work).unwrap();

        // Isolate fixture Git commands at the child boundary, including ambient
        // configuration injection. The test process's environment stays intact.
        let git = |args: &[&str]| -> std::process::Output {
            let out = std::process::Command::new("git")
                .args(args)
                .env_clear()
                .env("PATH", std::env::var_os("PATH").unwrap_or_default())
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_SYSTEM", "/dev/null")
                .env("GIT_CONFIG_COUNT", "0")
                .output()
                .expect("run fixture git");
            assert!(
                out.status.success(),
                "fixture git {args:?}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            out
        };
        std::fs::write(work.join("tracked-file.txt"), "graph-backed content\n").unwrap();
        git(&["init", "-q", "-b", "main", work.to_str().unwrap()]);
        git(&["-C", work.to_str().unwrap(), "add", "."]);
        git(&[
            "-C",
            work.to_str().unwrap(),
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-q",
            "-m",
            "fixture",
        ]);
        git(&[
            "clone",
            "-q",
            "--bare",
            work.to_str().unwrap(),
            bare.to_str().unwrap(),
        ]);
        let upstream_head = git(&["-C", bare.to_str().unwrap(), "rev-parse", "HEAD"]);
        let upstream_url = format!("file://{}", bare.display());

        let fixture = PrepFixture::new("https://github.com/example/repo.git", None, "/bin/sh");
        fixture.install_script("fake-agent", "#!/bin/sh\nexit 0\n");
        let cache = fixture.seed_cache(|cache| {
            git(&["init", "--bare", "-q", cache.to_str().unwrap()]);
        });
        git(&[
            "-C",
            cache.to_str().unwrap(),
            "fetch",
            "--prune",
            &upstream_url,
            "+refs/heads/*:refs/heads/*",
            "+refs/tags/*:refs/tags/*",
        ]);
        git(&[
            "-C",
            cache.to_str().unwrap(),
            "commit-graph",
            "write",
            "--reachable",
        ]);

        // This upstream has only one commit; writing all reachable cache refs,
        // verifying the graph, and matching its branch to HEAD establishes that
        // the graph covers the very commit the clone is about to check out.
        assert!(cache.join("objects/info/commit-graph").is_file());
        git(&["-C", cache.to_str().unwrap(), "commit-graph", "verify"]);
        let cache_head = git(&[
            "-C",
            cache.to_str().unwrap(),
            "rev-parse",
            "refs/heads/main",
        ]);
        assert_eq!(
            cache_head.stdout, upstream_head.stdout,
            "premise: cache covers upstream HEAD"
        );

        let child_path = format!(
            "{}:{}",
            fixture.bin_dir().display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let instead_of_key = format!("url.{upstream_url}.insteadOf");
        let envs = [
            ("GIT_CONFIG_COUNT", std::ffi::OsStr::new("1")),
            ("GIT_CONFIG_KEY_0", std::ffi::OsStr::new(&instead_of_key)),
            (
                "GIT_CONFIG_VALUE_0",
                std::ffi::OsStr::new("https://github.com/example/repo.git"),
            ),
            ("GIT_CONFIG_GLOBAL", std::ffi::OsStr::new("/dev/null")),
            ("GIT_CONFIG_SYSTEM", std::ffi::OsStr::new("/dev/null")),
        ];
        let (report, terminal, status) = fixture.run_shim_in_child_with(
            Some(std::ffi::OsStr::new(&child_path)),
            &envs,
            &[
                "GIT_DIR",
                "GIT_WORK_TREE",
                "GIT_INDEX_FILE",
                "GIT_CONFIG_PARAMETERS",
            ],
        );
        assert!(
            status.success() && report.is_empty(),
            "preparation: status={status:?} report={report} terminal={terminal}"
        );
        assert_eq!(fixture.state().unwrap(), PreparationState::Ready);
        // The shim fetch sits between the initial premise and the clone. Check
        // again while the cache is owned, without requiring maintenance to leave
        // the graph's bytes unchanged when its coverage is still correct.
        assert!(
            cache.join("objects/info/commit-graph").is_file(),
            "premise: shim fetch kept the cache graph"
        );
        git(&["-C", cache.to_str().unwrap(), "commit-graph", "verify"]);
        assert_eq!(
            git(&[
                "-C",
                cache.to_str().unwrap(),
                "rev-parse",
                "refs/heads/main"
            ])
            .stdout,
            upstream_head.stdout,
            "premise: cache graph still covers upstream HEAD"
        );
        assert_eq!(
            std::fs::read_to_string(Path::new(&fixture.preparation.cwd).join("tracked-file.txt"))
                .unwrap(),
            "graph-backed content\n"
        );
    }

    /// A launch must leave accumulated packs for the background cleanup step.
    ///
    /// Small fetches otherwise leave separate packs whose delta search is paid
    /// again on every dissociating clone. Force that actual on-disk premise,
    /// then run the production shim with cleanup deferred. The shared background
    /// entry point must consolidate afterwards; no test-side gc stands in for it.
    #[farhelm_testtrace::test]
    fn d2_real_git_consolidates_accumulated_cache_packs() {
        let setup = tempfile::tempdir().unwrap();
        let work = setup.path().join("upstream");
        std::fs::create_dir(&work).unwrap();

        // Setup has no ambient Git configuration or repository context. Every
        // override belongs to a child command, never the test process itself.
        let git = |args: &[&str]| -> std::process::Output {
            let out = std::process::Command::new("git")
                .args(args)
                .env_clear()
                .env("PATH", std::env::var_os("PATH").unwrap_or_default())
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_SYSTEM", "/dev/null")
                .env("GIT_CONFIG_COUNT", "0")
                .output()
                .expect("run fixture git");
            assert!(
                out.status.success(),
                "fixture git {args:?}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            out
        };
        git(&["init", "-q", "-b", "main", work.to_str().unwrap()]);
        let upstream_url = format!("file://{}", work.display());
        let fixture = PrepFixture::new("https://github.com/example/repo.git", None, "/bin/sh");
        fixture.install_script("fake-agent", "#!/bin/sh\nexit 0\n");
        let cache = fixture.seed_cache(|cache| {
            git(&["init", "--bare", "-q", cache.to_str().unwrap()]);
        });

        // Each fetch transfers a new commit over a transport that produces a
        // pack. Suppress consolidation only during setup and force even these
        // tiny transfers to stay packed; neither override persists in the cache.
        for revision in 0..12 {
            std::fs::write(
                work.join("tracked-file.txt"),
                format!("revision {revision}\n"),
            )
            .unwrap();
            git(&["-C", work.to_str().unwrap(), "add", "."]);
            git(&[
                "-C",
                work.to_str().unwrap(),
                "-c",
                "user.name=fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "commit",
                "-q",
                "-m",
                "fixture",
            ]);
            git(&[
                "-c",
                "gc.auto=0",
                "-c",
                "maintenance.auto=false",
                "-c",
                "fetch.unpackLimit=1",
                "--git-dir",
                cache.to_str().unwrap(),
                "fetch",
                "--prune",
                &upstream_url,
                "+refs/heads/*:refs/heads/*",
                "+refs/tags/*:refs/tags/*",
            ]);
        }

        // Count actual packs rather than trusting the setup commands: a Git
        // version that unpacked or merged them would not exercise the limit.
        let pack_count = || {
            std::fs::read_dir(cache.join("objects/pack"))
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .filter(|path| path.extension() == Some(std::ffi::OsStr::new("pack")))
                .count()
        };
        let before = pack_count();
        assert!(
            before > 10,
            "premise: cache must have >10 packs, got {before}"
        );
        let upstream_head = git(&["-C", work.to_str().unwrap(), "rev-parse", "HEAD"]);
        assert_eq!(
            git(&[
                "--git-dir",
                cache.to_str().unwrap(),
                "rev-parse",
                "refs/heads/main"
            ])
            .stdout,
            upstream_head.stdout,
            "premise: launch and cleanup must see a cache already at the upstream commit"
        );

        let child_path = format!(
            "{}:{}",
            fixture.bin_dir().display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let instead_of_key = format!("url.{upstream_url}.insteadOf");
        let envs = [
            ("GIT_CONFIG_COUNT", std::ffi::OsStr::new("1")),
            ("GIT_CONFIG_KEY_0", std::ffi::OsStr::new(&instead_of_key)),
            (
                "GIT_CONFIG_VALUE_0",
                std::ffi::OsStr::new("https://github.com/example/repo.git"),
            ),
            ("GIT_CONFIG_GLOBAL", std::ffi::OsStr::new("/dev/null")),
            ("GIT_CONFIG_SYSTEM", std::ffi::OsStr::new("/dev/null")),
        ];
        let (report, terminal, status) = fixture.run_shim_in_child_with(
            Some(std::ffi::OsStr::new(&child_path)),
            &envs,
            &["GIT_CONFIG_PARAMETERS"],
        );
        assert!(
            status.success() && report.is_empty(),
            "preparation: status={status:?} report={report} terminal={terminal}"
        );
        let after = pack_count();
        assert_eq!(
            after, before,
            "the launch must leave cache cleanup to its background attempt: \
             before={before} after={after} terminal={terminal}"
        );
        // The production cleanup helper uses the same isolated real Git as
        // setup, after the shim has returned and released its cache flock.
        consolidate_repo_cache(&fixture.preparation.repo_cache_path, || {
            let mut command = std::process::Command::new("git");
            command
                .env_clear()
                .env("PATH", std::env::var_os("PATH").unwrap_or_default())
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_SYSTEM", "/dev/null")
                .env("GIT_CONFIG_COUNT", "0");
            command
        })
        .unwrap();
        let consolidated = pack_count();
        assert!(
            consolidated > 0 && consolidated <= 10 && consolidated < after,
            "the background step must consolidate cache packs before returning: \
             before={after} after={consolidated}"
        );
        assert_eq!(fixture.state().unwrap(), PreparationState::Ready);
        let checkout = Path::new(&fixture.preparation.cwd);
        assert_eq!(
            git(&["-C", checkout.to_str().unwrap(), "rev-parse", "HEAD"]).stdout,
            upstream_head.stdout,
            "consolidation must preserve the clone's expected commit"
        );
        assert_eq!(
            std::fs::read_to_string(checkout.join("tracked-file.txt")).unwrap(),
            "revision 11\n"
        );
        assert!(
            !checkout.join(".git/objects/info/alternates").exists(),
            "the checkout must remain independent of the consolidated cache"
        );
        git(&[
            "--git-dir",
            cache.to_str().unwrap(),
            "fsck",
            "--no-dangling",
        ]);
        git(&["-C", checkout.to_str().unwrap(), "fsck", "--no-dangling"]);
    }

    /// D2: the shim, running the REAL git through the insteadOf mapping,
    /// must produce a checkout holding the tracked file's content, with
    /// the GitHub origin preserved and no dependency on cached objects. A second
    /// checkout observes a new upstream commit, while pull refs never enter the
    /// cache. A failed upstream fetch preserves the warm cache. A lock blocking
    /// Git's ref writes sends the next checkout to a different cache path, and
    /// removing that cache leaves both ordinary clones intact.
    #[farhelm_testtrace::test]
    fn d2_real_git_offline_clones_the_instead_of_fixture() {
        let setup = tempfile::tempdir().unwrap();
        let work = setup.path().join("work");
        let bare = setup.path().join("fixture.git");
        std::fs::create_dir(&work).unwrap();

        // Setup git commands run in the test process with their
        // environment isolated ON THE COMMAND (never the process).
        let git_command = || {
            let mut git = std::process::Command::new("git");
            git.env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_SYSTEM", "/dev/null")
                .env("GIT_CONFIG_COUNT", "0")
                .env_remove("GIT_DIR")
                .env_remove("GIT_WORK_TREE")
                .env_remove("GIT_INDEX_FILE")
                .env_remove("GIT_CONFIG_PARAMETERS");
            git
        };
        let isolated_git = |args: &[&str]| -> std::process::Output {
            git_command().args(args).output().expect("run setup git")
        };
        // Fixture premise: one commit with a tracked file, mirrored into
        // a bare repo, and the bare repo actually HAS that commit.
        std::fs::write(work.join("tracked-file.txt"), "tracked content\n").unwrap();
        for args in [
            vec!["init", "-q", work.to_str().unwrap()],
            vec!["-C", work.to_str().unwrap(), "add", "."],
            vec![
                "-C",
                work.to_str().unwrap(),
                "-c",
                "user.name=fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "commit",
                "-q",
                "-m",
                "fixture",
            ],
        ] {
            let out = isolated_git(&args);
            assert!(
                out.status.success(),
                "setup git {args:?}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
        let out = isolated_git(&[
            "clone",
            "-q",
            "--bare",
            work.to_str().unwrap(),
            bare.to_str().unwrap(),
        ]);
        assert!(
            out.status.success(),
            "bare clone: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let out = isolated_git(&["-C", bare.to_str().unwrap(), "rev-parse", "HEAD"]);
        assert!(
            out.status.success(),
            "premise: the bare repo must hold the commit: {}",
            String::from_utf8_lossy(&out.stderr)
        );

        let original_head = String::from_utf8(out.stdout).unwrap().trim().to_string();
        for reference in ["refs/tags/v1", "refs/pull/1/head", "refs/heads/pruned"] {
            assert!(
                isolated_git(&[
                    "-C",
                    bare.to_str().unwrap(),
                    "update-ref",
                    reference,
                    &original_head
                ])
                .status
                .success()
            );
            let observed = isolated_git(&["-C", bare.to_str().unwrap(), "rev-parse", reference]);
            assert_eq!(
                String::from_utf8(observed.stdout).unwrap().trim(),
                original_head,
                "premise: upstream reference {reference}"
            );
        }

        // A fixture WITHOUT a fake git: its bin dir stays empty, and the
        // child's PATH gains the ambient PATH after it so the REAL git
        // resolves. The hook runs under the real /bin/sh.
        let hook_marker = setup.path().join("d2-hook-marker");
        let agent_marker = setup.path().join("d2-agent-marker");
        let hook_body = format!("touch {}", hook_marker.display());
        let fixture = PrepFixture::new(
            "https://github.com/example/repo.git",
            Some(hook_body),
            "/bin/sh",
        );
        fixture.install_script(
            "fake-agent",
            &fake_agent_script(
                &agent_marker.to_string_lossy(),
                &hook_marker.to_string_lossy(),
            ),
        );
        let child_path = format!(
            "{}:{}",
            fixture.bin_dir().display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let instead_of_key = format!("url.{}.insteadOf", bare.display());
        let envs: Vec<(&str, &std::ffi::OsStr)> = vec![
            ("GIT_CONFIG_COUNT", std::ffi::OsStr::new("1")),
            ("GIT_CONFIG_KEY_0", std::ffi::OsStr::new(&instead_of_key)),
            (
                "GIT_CONFIG_VALUE_0",
                std::ffi::OsStr::new("https://github.com/example/repo.git"),
            ),
            ("GIT_CONFIG_GLOBAL", std::ffi::OsStr::new("/dev/null")),
            ("GIT_CONFIG_SYSTEM", std::ffi::OsStr::new("/dev/null")),
        ];
        let (report, terminal, _status) = fixture.run_shim_in_child_with(
            Some(std::ffi::OsStr::new(&child_path)),
            &envs,
            // The ambient git context (this test runner's own
            // GIT_DIR/GIT_WORK_TREE) must never reach the shim's git.
            &["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"],
        );
        assert!(
            report.is_empty(),
            "the full preparation must succeed end to end: {report} {terminal}"
        );
        assert_eq!(fixture.state().unwrap(), PreparationState::Ready);
        // The clone really happened: the tracked file is IN the checkout.
        let tracked = std::fs::read_to_string(fixture.tmp.path().join("checkout/tracked-file.txt"))
            .expect("tracked file in the checkout");
        assert_eq!(tracked, "tracked content\n");
        let checkout = fixture.tmp.path().join("checkout");
        let cache = fixture
            .selected_cache()
            .expect("first checkout published a cache");
        assert!(!checkout.join(".git/objects/info/alternates").exists());
        let origin = isolated_git(&[
            "-C",
            checkout.to_str().unwrap(),
            "config",
            "remote.origin.url",
        ]);
        assert!(origin.status.success());
        assert_eq!(
            String::from_utf8(origin.stdout).unwrap().trim(),
            "https://github.com/example/repo.git"
        );
        let refs = isolated_git(&[
            "-C",
            cache.to_str().unwrap(),
            "for-each-ref",
            "--format=%(refname)",
        ]);
        assert!(refs.status.success());
        let refs = String::from_utf8(refs.stdout).unwrap();
        assert!(refs.lines().any(|r| r.starts_with("refs/heads/")), "{refs}");
        assert!(refs.lines().any(|r| r == "refs/tags/v1"), "{refs}");
        assert!(
            refs.lines()
                .all(|r| r.starts_with("refs/heads/") || r.starts_with("refs/tags/")),
            "{refs}"
        );
        assert!(
            hook_marker.exists(),
            "the post-clone hook ran in the checkout"
        );
        assert!(agent_marker.exists(), "the agent ran after the real clone");

        // An unavailable local remote exercises two actual fetch failures
        // without a network dependency. The next launch must still find the
        // same warm ref at the same physical path.
        let cache_key = &fixture.preparation.repo_cache_path;
        let missing_remote = setup.path().join("missing.git");
        let failed_checkout = setup.path().join("failed-checkout");
        assert!(!missing_remote.exists());
        let unavailable = clone_from_repo_cache(
            cache_key,
            missing_remote.to_str().unwrap(),
            &failed_checkout,
            CacheCleanup::Defer,
            false,
            git_command,
            || Ok(()),
            || (),
        )
        .unwrap_err()
        .to_string();
        assert_eq!(
            unavailable.matches("cache fetch exited").count(),
            2,
            "{unavailable}"
        );
        assert!(
            unavailable.starts_with(&format!(
                "repository cache {}: Refreshing the existing cache failed (cache fetch exited",
                cache_key.display()
            )),
            "{unavailable}"
        );
        assert!(!failed_checkout.exists());
        assert_eq!(fixture.selected_cache().as_ref(), Some(&cache));
        let warm_ref = isolated_git(&[
            "--git-dir",
            cache.to_str().unwrap(),
            "rev-parse",
            "refs/heads/pruned",
        ]);
        assert!(warm_ref.status.success());
        assert_eq!(
            String::from_utf8(warm_ref.stdout).unwrap().trim(),
            original_head
        );

        // Mutate only the owned upstream fixture, then prove the second cache
        // fetch advances the ordinary checkout to that new commit.
        std::fs::write(work.join("tracked-file.txt"), "new upstream content\n").unwrap();
        for args in [
            vec!["-C", work.to_str().unwrap(), "add", "."],
            vec![
                "-C",
                work.to_str().unwrap(),
                "-c",
                "user.name=fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "commit",
                "-q",
                "-m",
                "next",
            ],
            vec![
                "-C",
                work.to_str().unwrap(),
                "push",
                bare.to_str().unwrap(),
                "HEAD",
            ],
        ] {
            let out = isolated_git(&args);
            assert!(
                out.status.success(),
                "{args:?}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
        let updated = isolated_git(&["-C", bare.to_str().unwrap(), "rev-parse", "HEAD"]);
        assert!(updated.status.success());
        let updated = String::from_utf8(updated.stdout)
            .unwrap()
            .trim()
            .to_string();
        assert_ne!(
            updated, original_head,
            "premise: upstream advanced before checkout"
        );
        // An interrupted pack-refs leaves this lock. A real deletion must need
        // the packed-ref rewrite, otherwise a successful fetch proves no repair.
        let cache_dir = cache.to_str().unwrap();
        let bare_dir = bare.to_str().unwrap();
        assert!(
            isolated_git(&["-C", cache_dir, "pack-refs", "--all"])
                .status
                .success()
        );
        let packed = std::fs::read_to_string(cache.join("packed-refs")).unwrap();
        assert!(packed.contains("refs/heads/pruned"));
        let deletion = isolated_git(&["-C", bare_dir, "update-ref", "-d", "refs/heads/pruned"]);
        assert!(deletion.status.success());
        std::fs::write(cache.join("packed-refs.lock"), "interrupted").unwrap();
        let prune = isolated_git(&[
            "--git-dir",
            cache_dir,
            "fetch",
            "--prune",
            bare_dir,
            "+refs/heads/*:refs/heads/*",
        ]);
        assert!(
            !prune.status.success(),
            "premise: stale lock must block pruning"
        );
        assert!(String::from_utf8_lossy(&prune.stderr).contains("packed-refs.lock"));
        let mut second = PrepFixture::new("https://github.com/example/repo.git", None, "/bin/sh");
        second.preparation.repo_cache_path = cache_key.clone();
        second.install_script("fake-agent", "#!/bin/sh\nprintf 'AGENT-RAN\\n'\n");
        let second_path = format!(
            "{}:{}",
            second.bin_dir().display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let (report, terminal, _) = second.run_shim_in_child_with(
            Some(std::ffi::OsStr::new(&second_path)),
            &envs,
            &["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"],
        );
        assert!(report.is_empty(), "{report}: {terminal}");
        assert_eq!(second.state().unwrap(), PreparationState::Ready);
        let replacement = second
            .selected_cache()
            .expect("retry published a replacement");
        assert_ne!(replacement, cache);
        assert!(
            !cache.exists(),
            "successful replacement retires the old path"
        );
        let replacement_refs = isolated_git(&[
            "-C",
            replacement.to_str().unwrap(),
            "for-each-ref",
            "--format=%(refname)",
        ]);
        assert!(replacement_refs.status.success());
        let replacement_refs = String::from_utf8(replacement_refs.stdout).unwrap();
        assert!(replacement_refs.lines().any(|r| r == "refs/tags/v1"));
        assert!(!replacement_refs.lines().any(|r| r == "refs/heads/pruned"));
        assert_eq!(
            std::fs::read_to_string(Path::new(&second.preparation.cwd).join("tracked-file.txt"))
                .unwrap(),
            "new upstream content\n"
        );
        let second_head = isolated_git(&["-C", &second.preparation.cwd, "rev-parse", "HEAD"]);
        assert!(second_head.status.success());
        assert_eq!(
            String::from_utf8(second_head.stdout).unwrap().trim(),
            updated
        );

        // A loose ref lock exercises the same recovery without requiring any
        // particular packed-ref layout. Rewind the upstream branch to make the
        // next fetch write the ref and prove Git rejects the planted lock.
        let head_ref = isolated_git(&["-C", bare_dir, "symbolic-ref", "HEAD"]);
        assert!(head_ref.status.success());
        let head_ref = String::from_utf8(head_ref.stdout).unwrap();
        let head_ref = head_ref.trim();
        let ref_lock = replacement.join(format!("{head_ref}.lock"));
        assert!(
            replacement.join(head_ref).is_file(),
            "premise: fresh cache has a loose branch ref"
        );
        std::fs::write(&ref_lock, "interrupted ref update").unwrap();
        assert!(
            isolated_git(&["-C", bare_dir, "update-ref", head_ref, &original_head])
                .status
                .success()
        );
        let blocked = isolated_git(&[
            "--git-dir",
            replacement.to_str().unwrap(),
            "fetch",
            "--prune",
            bare_dir,
            "+refs/heads/*:refs/heads/*",
        ]);
        assert!(
            !blocked.status.success(),
            "premise: the loose lock blocks ref updates"
        );
        assert!(String::from_utf8_lossy(&blocked.stderr).contains(&format!("{head_ref}.lock")));
        let third = setup.path().join("third-checkout");
        clone_from_repo_cache(
            cache_key,
            bare_dir,
            &third,
            CacheCleanup::Defer,
            false,
            git_command,
            || Ok(()),
            || (),
        )
        .unwrap();
        let latest_cache = fixture.selected_cache().unwrap();
        assert_ne!(latest_cache, replacement);
        assert!(!replacement.exists());
        let third_head = isolated_git(&["-C", third.to_str().unwrap(), "rev-parse", "HEAD"]);
        assert!(third_head.status.success());
        assert_eq!(
            String::from_utf8(third_head.stdout).unwrap().trim(),
            original_head
        );

        std::fs::remove_dir_all(latest_cache).unwrap();
        for cwd in [
            fixture.preparation.cwd.as_str(),
            second.preparation.cwd.as_str(),
            third.to_str().unwrap(),
        ] {
            assert!(!Path::new(cwd).join(".git/objects/info/alternates").exists());
            let fsck = isolated_git(&["-C", cwd, "fsck", "--connectivity-only"]);
            assert!(
                fsck.status.success(),
                "independent checkout: {}",
                String::from_utf8_lossy(&fsck.stderr)
            );
        }

        // An upgrade can leave a plain file at the legacy path. Migration
        // builds from the same remote and retires that file after publication.
        let broken = PrepFixture::new("https://github.com/example/repo.git", None, "/bin/sh");
        std::fs::create_dir_all(broken.preparation.repo_cache_path.parent().unwrap()).unwrap();
        std::fs::write(&broken.preparation.repo_cache_path, "not a Git directory").unwrap();
        assert!(broken.preparation.repo_cache_path.is_file());
        broken.install_script("fake-agent", "#!/bin/sh\nprintf 'AGENT-RAN\\n'\n");
        let broken_path = format!(
            "{}:{}",
            broken.bin_dir().display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let (report, terminal, _) = broken.run_shim_in_child_with(
            Some(std::ffi::OsStr::new(&broken_path)),
            &envs,
            &["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"],
        );
        assert!(report.is_empty(), "{report}: {terminal}");
        assert_eq!(broken.state().unwrap(), PreparationState::Ready);
        assert!(broken.selected_cache().unwrap().join("objects").is_dir());
        assert!(!broken.preparation.repo_cache_path.exists());
        assert_eq!(
            std::fs::read_to_string(Path::new(&broken.preparation.cwd).join("tracked-file.txt"))
                .unwrap(),
            "tracked content\n"
        );
        assert!(terminal.contains("AGENT-RAN"));
    }

    // ---------------------------------------------------------------------
    // D4: interruption and concurrency. The blocking hook parks on a
    // fifo (a pipe oracle, never a sleep); the killed shim's restart is
    // itself bounded through the same file oracles, so a leaked lock
    // (a CLOEXEC regression) would fail these tests, not hang them.
    // ---------------------------------------------------------------------

    /// Bounded polling for a file-oracle: `predicate` is the readiness
    /// oracle; the deadline only bounds a failed wait. Every caller's
    /// predicate observes fixture files, never elapsed time alone. The
    /// 30 s default bound is generous ON PURPOSE: a fully loaded nextest
    /// run (100 launch tests over 4 slots, each re-running the test
    /// binary as a child) makes one child startup cost seconds, and a
    /// false timeout would look exactly like the bug the suite exists to
    /// catch.
    fn poll_until(deadline: Duration, mut predicate: impl FnMut() -> bool) -> bool {
        let started = std::time::Instant::now();
        loop {
            if predicate() {
                return true;
            }
            if started.elapsed() >= deadline {
                return false;
            }
            // sleep-ok: polling pace behind the file oracle above, which alone decides readiness.
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// The D4 fixture: hook shell wired to park on a fifo until the
    /// parent releases it. Returns (fixture, fifo path, hook record
    /// prefix).
    fn build_d4_fixture() -> (PrepFixture, PathBuf) {
        let fixture = build_d1_fixture(Some("echo hook-body-ran".to_string()));
        let marker = fixture.marker();
        let fifo = fixture.tmp.path().join("hook-release.fifo");
        let c_fifo = std::ffi::CString::new(fifo.to_str().unwrap()).unwrap();
        // SAFETY: mkfifo on a fresh path inside the fixture tempdir.
        assert_eq!(unsafe { libc::mkfifo(c_fifo.as_ptr(), 0o600) }, 0);
        std::fs::write(
            PathBuf::from(format!(
                "{}.hook-block",
                marker.with_extension("hook.argv").display()
            )),
            fifo.to_string_lossy().as_bytes(),
        )
        .unwrap();
        (fixture, fifo)
    }

    /// D4: kill the shim WHILE the hook runs. The durable HookStarted
    /// record (written BEFORE the hook spawned) must make the restart
    /// refuse: no second hook execution, no agent spawn, partial files
    /// retained. The hook itself must exit after release (cleanup proof).
    ///
    /// Both the shim and its restart are owned as process groups from
    /// spawn ([`OwnedShimGroup`]): every assertion below runs while a shim
    /// or the FIFO-parked hook is alive, and a failure must not leave
    /// them running on a shared machine. The deliberate SIGKILL still
    /// targets the shim alone, because the orphaned hook is the
    /// interruption this test exists to exercise.
    #[farhelm_testtrace::test]
    fn d4_killed_shim_never_repeats_the_hook_or_spawns_the_agent() {
        let (fixture, fifo) = build_d4_fixture();
        let marker = fixture.marker();
        let hook_record = marker.with_extension("hook.argv");
        let git_ran = PathBuf::from(format!(
            "{}.git-ran",
            marker.with_extension("git").display()
        ));

        let mut shim = fixture.spawn_shim_group();
        let child_pid = shim.child.id();
        // The PID is published only after the hook has opened the FIFO.
        // An argv marker precedes that open and cannot establish readiness.
        let hook_entered = PathBuf::from(format!("{}.hook-ready", hook_record.display()));
        assert!(
            poll_until(Duration::from_secs(30), || {
                std::fs::read_to_string(&hook_entered).is_ok_and(|text| text.parse::<u32>().is_ok())
            }),
            "the blocking hook must publish its PID after opening the FIFO; shim exited: {}",
            shim.exited_without_reaping()
        );
        let hook_pid: u32 = std::fs::read_to_string(&hook_entered)
            .unwrap()
            .parse()
            .unwrap();
        let (parent, hook_start, hook_state) = crate::procs::read_process(hook_pid)
            .expect("inspect the hook identity")
            .expect("hook is alive at readiness");
        assert_eq!(parent, child_pid, "the hook belongs to this shim");
        assert_eq!(hook_state, crate::procs::ProcessState::Running);
        let hook_calls = PathBuf::from(format!("{}.calls", hook_record.display()));
        assert_eq!(std::fs::read(&hook_calls).unwrap(), b"hook\n");
        // HookStarted was durably written BEFORE the hook could spawn.
        assert_eq!(fixture.state().unwrap(), PreparationState::HookStarted);
        // Crash the shim mid-hook.
        // SAFETY: SIGKILL to the spawned child's pid.
        assert_eq!(
            unsafe { libc::kill(child_pid as libc::pid_t, libc::SIGKILL) },
            0
        );
        // Observed, not reaped: the dead shim keeps the group id reserved
        // until the teardown below has signaled the group.
        shim.wait_exited_without_reaping();

        // Cleanup proof: release the parked hook and watch it exit.
        assert!(
            matches!(crate::procs::read_process(hook_pid).unwrap(),
                Some((_, start, crate::procs::ProcessState::Running)) if start == hook_start
            ),
            "the same hook must still be alive before release"
        );
        {
            use std::io::Write as _;
            let mut writer = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(&fifo)
                .expect("open the release fifo");
            writer.write_all(b"r\n").expect("write the release byte");
        }
        let hook_marker = marker.with_extension("hook");
        assert!(
            poll_until(Duration::from_secs(30), || hook_marker.exists()),
            "the orphaned hook must finish its fixture work after release"
        );
        // The marker is written before exec and therefore cannot prove exit.
        // A zombie has exited but belongs to its adoptive parent's reap; PID
        // reuse also proves this recorded process ended. Read errors fail.
        assert!(
            poll_until(Duration::from_secs(30), || {
                match crate::procs::read_process(hook_pid).expect("inspect hook exit") {
                    None => true,
                    Some((_, start, state)) => {
                        start != hook_start || state == crate::procs::ProcessState::Zombie
                    }
                }
            }),
            "owned hook did not exit: {:?}",
            crate::procs::read_process(hook_pid)
        );
        shim.teardown();

        // Restart: HookStarted must refuse. Bounded through the
        // child-error oracle: a leaked lock would block the restart
        // forever and this poll would time out instead.
        let restart = fixture.spawn_shim_group();
        let refused = poll_until(Duration::from_secs(30), || {
            fixture.spec_path.with_extension("child-error").exists()
        });
        restart.teardown();
        assert!(
            refused,
            "the restart must refuse in bounded time (HookStarted)"
        );
        let report =
            std::fs::read_to_string(fixture.spec_path.with_extension("child-error")).unwrap();
        assert!(
            report.contains("did not finish") && report.contains("HookStarted"),
            "the refusal must name the state and the no-retry rule: {report}"
        );
        // The state evidence is preserved; nothing was erased.
        assert_eq!(fixture.state().unwrap(), PreparationState::HookStarted);
        assert!(
            git_ran.exists(),
            "the partial checkout evidence is retained"
        );
        assert!(!marker.with_extension("agent").exists(), "no agent spawn");
        assert!(fixture.sentinel_contains("Farhelm could not prepare this session's checkout:"));
        assert_eq!(
            std::fs::read(hook_calls).unwrap(),
            b"hook\n",
            "refused restart must not invoke the hook again"
        );
    }

    /// Reap a disposable shim even when a readiness assertion panics.
    /// The contention fixture cannot leave a child parked on a lock after
    /// its owning test has failed and released the fixture directory.
    #[cfg(target_os = "linux")]
    struct ReapedPrepChild(std::process::Child);

    #[cfg(target_os = "linux")]
    impl Drop for ReapedPrepChild {
        fn drop(&mut self) {
            if !matches!(self.0.try_wait(), Ok(Some(_))) {
                let _ = self.0.kill();
            }
            let _ = self.0.wait();
        }
    }

    /// Linux reports blocked flock waiters separately from held locks.
    /// Match the owned child's PID and the exact device/inode so process
    /// startup, an unrelated lock, or elapsed time cannot satisfy readiness.
    #[cfg(target_os = "linux")]
    fn preparation_flock_is_waiting(pid: u32, lock: &std::fs::File) -> bool {
        use std::io::Read;

        let metadata = lock.metadata().unwrap();
        let object = format!(
            "{:02x}:{:02x}:{}",
            libc::major(metadata.dev()),
            libc::minor(metadata.dev()),
            metadata.ino(),
        );
        let mut rows = String::new();
        std::fs::File::open("/proc/locks")
            .unwrap()
            .take(1024 * 1024 + 1)
            .read_to_string(&mut rows)
            .unwrap();
        assert!(
            rows.len() <= 1024 * 1024,
            "bounded lock observation exceeded"
        );
        rows.lines().any(|row| {
            let fields: Vec<_> = row.split_whitespace().collect();
            fields.len() == 9
                && fields[1..5] == ["->", "FLOCK", "ADVISORY", "WRITE"]
                && fields[5].parse::<u32>() == Ok(pid)
                && fields[6] == object
        })
    }

    /// D4: observe the owned shim blocked in the production flock before
    /// checking that preparation has not started. Releasing the same lock
    /// must let the entire setup finish. Linux's kernel waiter record makes
    /// this discriminate a missing lock even under delayed child startup.
    #[farhelm_testtrace::test]
    #[cfg(target_os = "linux")]
    fn d4_second_concurrent_launch_waits_for_the_lock() {
        let fixture = build_d1_fixture(Some("echo hook-body-ran".to_string()));
        let marker = fixture.marker();

        // The TEST process holds the lock (opened and flocked here; the
        // spawned contender must contend through its own open because
        // the descriptor is CLOEXEC).
        let held = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(fixture.lock_path())
            .unwrap();
        // SAFETY: flock LOCK_EX on a valid descriptor.
        assert_eq!(unsafe { libc::flock(held.as_raw_fd(), libc::LOCK_EX) }, 0);
        let mut contender = ReapedPrepChild(fixture.spawn_shim());
        assert!(
            poll_until(Duration::from_secs(30), || {
                assert!(
                    contender.0.try_wait().unwrap().is_none(),
                    "contender exited before blocking"
                );
                preparation_flock_is_waiting(contender.0.id(), &held)
            }),
            "owned shim never became a waiter on the held preparation lock; state: {:?}",
            fixture.state(),
        );
        assert!(
            !PathBuf::from(format!(
                "{}.git-ran",
                marker.with_extension("git").display()
            ))
            .exists(),
            "no clone may run while the lock is held"
        );
        assert!(
            !fixture.sentinel_contains(""),
            "no failure sentinel may exist while the lock is held"
        );

        // Release: the contender completes the WHOLE preparation.
        drop(held);
        assert!(
            poll_until(Duration::from_secs(30), || marker
                .with_extension("agent")
                .exists()),
            "after release the preparation must complete (git-ran: {})",
            PathBuf::from(format!(
                "{}.git-ran",
                marker.with_extension("git").display()
            ))
            .exists()
        );
        let status = contender.0.wait().expect("reap the contender");
        assert!(status.success(), "the contender exits cleanly");
        assert_eq!(fixture.state().unwrap(), PreparationState::Ready);
        assert!(!fixture.sentinel_contains(""), "no sentinel on success");
    }

    /// A background cache operation can leave the terminal blank before even
    /// the first Git command. The shim must have flushed one repository-specific
    /// notice by the time the kernel shows it waiting, and resume after release
    /// without printing the notice again.
    #[farhelm_testtrace::test]
    #[cfg(target_os = "linux")]
    fn a_busy_cache_reports_the_wait_before_blocking() {
        let fixture = build_d1_fixture(Some("echo hook-body-ran".to_string()));
        let cache = &fixture.preparation.repo_cache_path;
        // Hold just the cache lock, like background consolidation. A second
        // open description checks that the lock really excludes a contender.
        let held = crate::repo_cache::acquire(cache).unwrap();
        let probe = crate::repo_cache::open_lock(cache).unwrap();
        assert!(!probe.try_acquire().unwrap());
        let output = fixture.tmp.path().join("shim-stdout");
        let mut shim = ReapedPrepChild(
            fixture
                .shim_command()
                .stdout(std::fs::File::create(&output).unwrap())
                .spawn()
                .unwrap(),
        );
        assert!(
            poll_until(Duration::from_secs(30), || {
                assert!(
                    shim.0.try_wait().unwrap().is_none(),
                    "shim exited before waiting, state: {:?}",
                    fixture.state()
                );
                preparation_flock_is_waiting(shim.0.id(), &held.0)
            }),
            "no cache waiter, still locked: {:?}, state: {:?}",
            probe.try_acquire().map(|free| !free),
            fixture.state()
        );
        assert!(no_stage_ran(&fixture));
        // libtest can print a banner first. Read stdout while the shim is
        // blocked so flushing on exit alone can't satisfy this assertion.
        let waiting = std::fs::read_to_string(&output).unwrap();
        let notice = "Farhelm: waiting for other work on this host's cached copy of \
                      example/repo to finish. If another session is checking it out, \
                      it may be waiting for credentials.\n";
        assert!(waiting.ends_with(notice), "{waiting:?}");
        drop(held);
        assert!(
            poll_until(Duration::from_secs(30), || {
                shim.0.try_wait().unwrap().is_some()
            }),
            "shim did not finish after cache release, state: {:?}",
            fixture.state()
        );
        assert!(shim.0.wait().unwrap().success());
        assert_eq!(fixture.state().unwrap(), PreparationState::Ready);
        let finished = std::fs::read_to_string(output).unwrap();
        assert_eq!(
            finished.matches("Farhelm: waiting").count(),
            1,
            "{finished}"
        );
    }

    /// Most launches acquire the cache immediately. Even the first clone
    /// into an empty cache must not suggest that some other work delayed it.
    #[farhelm_testtrace::test]
    fn an_uncontended_cache_skips_the_wait_notice() {
        let fixture = build_d1_fixture(Some("echo hook-body-ran".to_string()));
        let probe = crate::repo_cache::open_lock(&fixture.preparation.repo_cache_path).unwrap();
        assert!(probe.try_acquire().unwrap(), "premise: cache lock is free");
        drop(probe);
        let (report, terminal, status) = fixture.run_shim_in_child();
        assert!(status.success(), "{report}: {terminal}");
        assert_eq!(fixture.state().unwrap(), PreparationState::Ready);
        assert!(!terminal.contains("Farhelm: waiting"), "{terminal}");
    }

    /// Different checkouts of one repository wait on the same cache lock.
    /// Observe the first shim parked inside fetch and the second shim's kernel
    /// flock waiter before releasing either; late child startup cannot imitate
    /// serialization. Both preparations then finish after the fetch is released.
    #[farhelm_testtrace::test]
    #[cfg(target_os = "linux")]
    fn concurrent_checkouts_serialize_cache_fetch_and_copy() {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        let first = build_d1_fixture(Some("echo hook-body-ran".to_string()));
        let mut second = build_d1_fixture(Some("echo hook-body-ran".to_string()));
        second.preparation.repo_cache_path = first.preparation.repo_cache_path.clone();
        let fifo = first.tmp.path().join("fetch-release");
        let fifo_c = std::ffi::CString::new(fifo.as_os_str().as_encoded_bytes()).unwrap();
        // SAFETY: NUL-terminated owned path, with no existing fixture entry.
        assert_eq!(unsafe { libc::mkfifo(fifo_c.as_ptr(), 0o600) }, 0);
        let fetch_prefix = first.marker().with_extension("git.argv.fetch");
        std::fs::write(
            fetch_prefix.with_extension("fetch.block"),
            fifo.to_str().unwrap(),
        )
        .unwrap();
        let mut first_child = first.spawn_shim_group();
        assert!(
            poll_until(Duration::from_secs(30), || {
                assert!(
                    !first_child.exited_without_reaping(),
                    "first shim exited before fetch readiness"
                );
                fetch_prefix.with_extension("fetch.ready").exists()
            }),
            "first shim never reached the locked fetch boundary"
        );
        let lock_file =
            std::fs::File::open(first.preparation.repo_cache_path.with_extension("lock")).unwrap();
        let mut second_child = ReapedPrepChild(second.spawn_shim());
        assert!(
            poll_until(Duration::from_secs(30), || {
                assert!(
                    second_child.0.try_wait().unwrap().is_none(),
                    "second shim exited before waiting"
                );
                preparation_flock_is_waiting(second_child.0.id(), &lock_file)
            }),
            "second shim did not wait on the shared repository lock; first fetch ready: {}",
            fetch_prefix.with_extension("fetch.ready").exists()
        );
        assert!(
            no_stage_ran(&second),
            "no Git command starts before cache admission"
        );
        assert!(
            !first_child.exited_without_reaping(),
            "first shim died before releasing its fetch; state: {:?}",
            first.state()
        );
        // Readiness is historical evidence, not a promise that the fetch
        // reader survived. A nonblocking open closes that race: a dead reader
        // must fail this test rather than strand it outside the polling bound.
        let mut release = std::fs::OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(&fifo)
            .unwrap_or_else(|e| {
                panic!(
                    "fetch release failed: {e}; shim exited: {}; state: {:?}",
                    first_child.exited_without_reaping(),
                    first.state()
                )
            });
        release.write_all(b"ready\n").unwrap();
        drop(release);
        assert!(
            poll_until(Duration::from_secs(30), || first
                .marker()
                .with_extension("agent")
                .exists()
                && second.marker().with_extension("agent").exists()),
            "both checkouts must finish after cache release"
        );
        first_child.teardown();
        assert!(second_child.0.wait().unwrap().success());
        assert_eq!(first.state().unwrap(), PreparationState::Ready);
        assert_eq!(second.state().unwrap(), PreparationState::Ready);
    }

    /// CLOEXEC proof (Linux): every fake Git child lists its OWN /proc fds while
    /// the shim holds both flocks — no descriptor in those listings may name
    /// either lock file. This is the in-situ proof chosen
    /// over a synthetic probe: it is the REAL child, under the REAL
    /// lock, at the moment the leak would matter. (Non-Linux unixes lack
    /// /proc; the crate is unconditionally unix-only and this proof is
    /// Linux-gated.)
    #[farhelm_testtrace::test]
    #[cfg(target_os = "linux")]
    fn d4_no_preparation_child_inherits_the_flock() {
        let (fixture, report, _terminal, _status) =
            run_d1_style_fixture(Some("echo hook-body-ran".to_string()));
        let marker = fixture.marker();
        assert!(report.is_empty(), "the run must succeed: {report}");
        for suffix in ["git.argv.init.fds", "git.argv.fetch.fds", "git.argv.fds"] {
            let fds = std::fs::read_to_string(marker.with_extension(suffix))
                .expect("Git child descriptor listing");
            assert!(fds.contains("->"), "the listing must be real: {fds}");
            for lock in [
                fixture.lock_path(),
                fixture.preparation.repo_cache_path.with_extension("lock"),
            ] {
                let lock_name = lock.file_name().unwrap().to_string_lossy();
                assert!(
                    !fds.lines().any(|line| line.contains(lock_name.as_ref())),
                    "Git child must not inherit {lock_name}: {fds}"
                );
            }
        }
    }

    /// Spec: a working copy's preparation state file is
    /// `<state_dir>/checkout-preparation/<id>.json`, and its lock sits beside
    /// it as `<id>.lock`.
    ///
    /// Why: publishing fsyncs the state directory on the assumption that the
    /// preparation directory sits directly under it, and every supervisor path
    /// that reads or removes these files goes through the helper. Pinned with
    /// literals so a change to the helper fails here rather than silently
    /// moving where all of them look.
    #[farhelm_testtrace::test]
    fn preparation_files_live_directly_under_the_state_dir() {
        let state_dir = Path::new("/state");
        let state = preparation_state_path(state_dir, "wc-1");
        assert_eq!(state, Path::new("/state/checkout-preparation/wc-1.json"));
        assert_eq!(
            preparation_lock_path(&state),
            Path::new("/state/checkout-preparation/wc-1.lock")
        );
    }

    // ---- Per-launch profiles ----

    /// A profile fixture shaped like Codex's: `CODEX_HOME`, falling back to
    /// `$HOME/.codex`, with one Farhelm-named file.
    fn codex_like_profile(contents: &str) -> LaunchProfile {
        LaunchProfile {
            home_env: "CODEX_HOME".to_string(),
            home_fallback: ".codex".to_string(),
            file_name: "farhelm-s1-2.config.toml".to_string(),
            contents: contents.to_string(),
            home_probe: None,
        }
    }

    /// Spec: the profile's home is the login shell's `CODEX_HOME` when set and
    /// nonempty (relative to the session directory when relative), otherwise
    /// `$HOME/.codex`; a non-UTF-8 home or `HOME`, a missing or relative
    /// `HOME`, a file name that is not one plain component, and one that does
    /// not start with `farhelm-` are refused with a reason.
    ///
    /// Why: the agent resolves its home the same way from the same shell, so
    /// any other answer writes a file it never reads; a non-UTF-8 path
    /// would have to be converted lossily, landing somewhere else (R-039HR);
    /// and the home holds the user's own files, which only the prefix keeps a
    /// wrong integration name from overwriting.
    #[farhelm_testtrace::test]
    fn profile_path_follows_the_agents_own_home_resolution() {
        use std::ffi::OsString;
        use std::os::unix::ffi::OsStringExt;

        let cwd = Path::new("/work/project");
        let profile = codex_like_profile("");
        let resolve = |vars: &[(&str, OsString)]| {
            resolve_profile_path(
                &profile,
                |name| {
                    vars.iter()
                        .find(|(key, _)| *key == name)
                        .map(|(_, value)| value.clone())
                },
                cwd,
            )
        };
        let file = "farhelm-s1-2.config.toml";

        assert_eq!(
            resolve(&[("CODEX_HOME", "/codex".into()), ("HOME", "/home/u".into())]),
            Ok(PathBuf::from("/codex").join(file))
        );
        assert_eq!(
            resolve(&[("CODEX_HOME", "rel".into())]),
            Ok(cwd.join("rel").join(file)),
            "a relative home resolves against the session directory"
        );
        assert_eq!(
            resolve(&[("CODEX_HOME", "".into()), ("HOME", "/home/u".into())]),
            Ok(PathBuf::from("/home/u/.codex").join(file)),
            "an empty home counts as unset"
        );
        assert_eq!(
            resolve(&[("HOME", "/home/u".into())]),
            Ok(PathBuf::from("/home/u/.codex").join(file))
        );

        let not_utf8 = OsString::from_vec(vec![b'/', 0xff]);
        for (vars, reason) in [
            (vec![("CODEX_HOME", not_utf8.clone())], "CODEX_HOME"),
            (vec![("HOME", not_utf8)], "HOME"),
            (vec![], "neither CODEX_HOME nor HOME"),
            (vec![("HOME", OsString::from("relative"))], "not absolute"),
        ] {
            let refused = resolve(&vars).expect_err("refused");
            assert!(refused.contains(reason), "{refused}");
        }

        for name in [
            "",
            ".",
            "..",
            "a/b",
            "a\0b",
            "config.toml",
            "work.config.toml",
        ] {
            let profile = LaunchProfile {
                file_name: name.to_string(),
                ..codex_like_profile("")
            };
            assert!(
                resolve_profile_path(&profile, |_| Some("/codex".into()), cwd).is_err(),
                "{name:?}"
            );
        }
    }

    /// Spec: publishing a profile creates a missing home `0700`, writes the
    /// record (the profile's path) and then the profile as 0600 files, replaces an
    /// earlier file of the same name, never touches the user's own
    /// `config.toml` beside it, and refuses rather than follows a symlink (or
    /// anything else that is not a regular file) at the profile's path.
    ///
    /// Why: the home is the user's own configuration directory. A symlink
    /// there would let the write land on, or later the cleanup remove,
    /// whatever it points to, and the record is what lets every later cleanup
    /// find the file at all.
    #[farhelm_testtrace::test]
    fn publishing_a_profile_writes_only_its_own_regular_file() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().join("codex-home");
        let path = home.join("farhelm-s1-2.config.toml");
        let record = tmp.path().join("s1.2.codex-profile");
        let seam = crate::files::RealFs;

        publish_launch_profile(&codex_like_profile("first = 1\n"), &path, &record, &seam).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "first = 1\n");
        assert_eq!(
            std::fs::metadata(&home).unwrap().permissions().mode() & 0o777,
            0o700,
            "a missing home is created private"
        );
        assert_eq!(
            std::fs::read_to_string(&record).unwrap(),
            path.to_str().unwrap()
        );
        for file in [&path, &record] {
            assert_eq!(
                std::fs::metadata(file).unwrap().permissions().mode() & 0o777,
                0o600,
                "{}",
                file.display()
            );
        }

        let config = home.join("config.toml");
        std::fs::write(&config, "model = \"mine\"\n").unwrap();
        publish_launch_profile(&codex_like_profile("second = 2\n"), &path, &record, &seam).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "second = 2\n");
        assert_eq!(
            std::fs::read_to_string(&config).unwrap(),
            "model = \"mine\"\n"
        );

        let target = tmp.path().join("elsewhere");
        std::fs::write(&target, "not Farhelm's").unwrap();
        std::fs::remove_file(&path).unwrap();
        std::os::unix::fs::symlink(&target, &path).unwrap();
        let refused =
            publish_launch_profile(&codex_like_profile("third = 3\n"), &path, &record, &seam)
                .expect_err("a symlink at the profile path is refused");
        assert!(
            format!("{refused:#}").contains("other than a regular file"),
            "{refused:#}"
        );
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "not Farhelm's");
        assert!(
            std::fs::symlink_metadata(&path)
                .unwrap()
                .file_type()
                .is_symlink()
        );
    }

    /// Spec: removing a recorded profile unlinks the regular file its record
    /// names, treats an absent record or file as done, and leaves (and
    /// reports as done) a symlink or other non-regular file at that path, and
    /// a file whose name does not start with `farhelm-`; it never removes the
    /// record itself.
    ///
    /// Why: the supervisor runs this on a failed launch, a superseding
    /// Restart and Delete, against a directory the user owns. Following a
    /// symlink planted at Farhelm's name would delete something that is not
    /// Farhelm's, and the caller decides whether the record can go.
    #[farhelm_testtrace::test]
    fn removing_a_recorded_profile_touches_only_a_regular_file() {
        let tmp = tempfile::tempdir().unwrap();
        let record = tmp.path().join("s1.2.codex-profile");
        let path = tmp.path().join("farhelm-s1-2.config.toml");
        assert_eq!(unlink_recorded_profile(&record), Ok(()), "no record");

        std::fs::write(&record, path.to_str().unwrap()).unwrap();
        assert_eq!(unlink_recorded_profile(&record), Ok(()), "no file");
        std::fs::write(&path, "x = 1\n").unwrap();
        assert_eq!(unlink_recorded_profile(&record), Ok(()));
        assert!(!path.exists());
        assert!(record.exists(), "the record is the caller's to remove");

        let target = tmp.path().join("target");
        std::fs::write(&target, "kept").unwrap();
        std::os::unix::fs::symlink(&target, &path).unwrap();
        assert_eq!(unlink_recorded_profile(&record), Ok(()));
        assert!(
            std::fs::symlink_metadata(&path)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "kept");

        std::fs::write(&record, "relative/path").unwrap();
        assert_eq!(
            unlink_recorded_profile(&record),
            Ok(()),
            "a relative record is ignored"
        );

        // A record naming a regular file without Farhelm's prefix, such as
        // the user's own `config.toml`, is done with and the file stays.
        let users = tmp.path().join("config.toml");
        std::fs::write(&users, "model = \"mine\"\n").unwrap();
        std::fs::write(&record, users.to_str().unwrap()).unwrap();
        assert_eq!(unlink_recorded_profile(&record), Ok(()));
        assert_eq!(
            std::fs::read_to_string(&users).unwrap(),
            "model = \"mine\"\n"
        );
    }

    /// Spec: a launch carrying a profile has it written before the agent
    /// starts, at the login shell's `CODEX_HOME`, with its record beside the
    /// spec; a non-UTF-8 `CODEX_HOME` refuses the launch through the
    /// failure sentinel without running the agent; and a launch whose exec
    /// fails takes its own profile back.
    ///
    /// Why: the agent's arguments name the profile, so an agent that started
    /// without it would silently run without its hooks, effort, trust or
    /// endpoint; a refusal has to reach the user the way every other launch
    /// failure does; and a profile no agent will read should not stay in the
    /// user's home. Driven through the real shim in a child process so the
    /// home comes from that child's environment, never the test's.
    #[farhelm_testtrace::test]
    fn the_shim_writes_the_profile_before_exec_and_refuses_an_unusable_home() {
        use std::os::unix::ffi::OsStrExt;

        let fixture = build_d1_fixture(None);
        let home = fixture.tmp.path().join("codex-home");
        let observed = fixture.tmp.path().join("observed");
        fixture.install_script(
            "fake-agent",
            &format!(
                "#!/bin/sh\n/bin/cat \"$CODEX_HOME/farhelm-s1-2.config.toml\" > '{}'\nprintf 'AGENT-RAN\\n'\n",
                observed.display()
            ),
        );
        let project = PathBuf::from(&fixture.preparation.cwd);
        std::fs::create_dir_all(&project).unwrap();
        fixture.write_spec();
        let mut spec: LaunchSpec =
            serde_json::from_slice(&std::fs::read(&fixture.spec_path).unwrap()).unwrap();
        spec.preparation = None;
        spec.working_directory = Some(project);
        spec.profile = Some(codex_like_profile("hooks_line = 1\n"));
        let artifacts = LaunchArtifacts::from_spec_path(&fixture.spec_path);
        let written = home.join("farhelm-s1-2.config.toml");

        std::fs::write(&fixture.spec_path, serde_json::to_vec(&spec).unwrap()).unwrap();
        let (report, terminal, status) =
            fixture.run_written_shim_in_child(None, &[("CODEX_HOME", home.as_os_str())], &[]);
        assert!(
            status.success() && report.is_empty(),
            "{terminal}\n{report}"
        );
        assert!(terminal.contains("AGENT-RAN"), "{terminal}");
        assert_eq!(
            std::fs::read_to_string(&observed).unwrap(),
            "hooks_line = 1\n"
        );
        assert_eq!(
            std::fs::read_to_string(artifacts.profile_record()).unwrap(),
            written.to_str().unwrap()
        );
        assert!(!home.join("config.toml").exists());
        std::fs::remove_file(artifacts.handoff()).unwrap();
        std::fs::remove_file(&written).unwrap();
        std::fs::remove_file(artifacts.profile_record()).unwrap();
        std::fs::remove_file(&observed).unwrap();

        std::fs::write(&fixture.spec_path, serde_json::to_vec(&spec).unwrap()).unwrap();
        let (report, terminal, status) = fixture.run_written_shim_in_child(
            None,
            &[("CODEX_HOME", std::ffi::OsStr::from_bytes(b"/tmp/\xff"))],
            &[],
        );
        assert!(
            !status.success() || !report.is_empty(),
            "{terminal}\n{report}"
        );
        assert!(!terminal.contains("AGENT-RAN"), "{terminal}");
        assert!(fixture.sentinel_contains("not valid UTF-8"), "{report}");
        assert!(!observed.exists());
        std::fs::remove_file(artifacts.status()).unwrap();

        spec.argv = vec!["missing-agent-program".to_string()];
        std::fs::write(&fixture.spec_path, serde_json::to_vec(&spec).unwrap()).unwrap();
        let (_report, terminal, _status) =
            fixture.run_written_shim_in_child(None, &[("CODEX_HOME", home.as_os_str())], &[]);
        assert!(
            fixture.sentinel_contains("Farhelm could not run “missing-agent-program”"),
            "{terminal}"
        );
        assert!(!written.exists(), "a failed exec takes its profile back");
    }

    /// Spec: a spec without a profile serializes without the field, and one
    /// written before the field existed reads as carrying none.
    ///
    /// Why: a supervisor upgrade can leave an older spec for a newer shim and
    /// the other way round; neither may refuse or invent a profile.
    #[farhelm_testtrace::test]
    fn a_spec_without_a_profile_round_trips_through_older_readers() {
        let fixture = build_d1_fixture(None);
        fixture.write_spec();
        let text = std::fs::read_to_string(&fixture.spec_path).unwrap();
        assert!(!text.contains("\"profile\""), "{text}");
        let spec: LaunchSpec = serde_json::from_str(&text).unwrap();
        assert_eq!(spec.profile, None);
    }

    // ---- Home probes ----
    //
    // The stand-ins below play Codex's `app-server --listen stdio://`: small
    // `/bin/sh` scripts in a temporary directory that the probe finds through
    // the PATH in the spec's own environment (`LaunchSpec::env`), never
    // through the test process's. Their paths are written into the scripts
    // literally, so nothing depends on the test's environment either.

    /// The request the stand-ins answer, shaped like Codex's `initialize`.
    const PROBE_REQUEST: &str = r#"{"id":0,"method":"initialize","params":{}}"#;

    /// The advice [`codex_like_probe`] carries, marked so a test can find
    /// it at the end of the refusal a failed probe leaves.
    const PROBE_ADVICE: &str = "PROBE-ADVICE: pass app-server through.";

    /// A probe running `argv`, asking for `/result/codexHome`.
    fn codex_like_probe(argv: &[&str]) -> HomeProbe {
        HomeProbe {
            argv: argv.iter().map(|word| word.to_string()).collect(),
            request: PROBE_REQUEST.to_string(),
            home_pointer: "/result/codexHome".to_string(),
            agent_name: "Codex".to_string(),
            advice: PROBE_ADVICE.to_string(),
        }
    }

    /// A launch spec whose agent environment puts `path` first on PATH (the
    /// system directories after it, for `bash` and `env`) and adds `env`.
    fn probe_spec(dir: &Path, path: &Path, env: &[(&str, &str)]) -> LaunchSpec {
        let mut spec_env = vec![(
            "PATH".to_string(),
            format!("{}:/usr/bin:/bin", path.display()),
        )];
        spec_env.extend(
            env.iter()
                .map(|(name, value)| (name.to_string(), value.to_string())),
        );
        LaunchSpec {
            argv: vec!["codex".to_string()],
            working_directory: Some(dir.to_path_buf()),
            scope_waypoint_expected: false,
            status_file: dir.join("s1.2.status"),
            session_id: "s1".to_string(),
            session_token: "probe-must-not-see-this".to_string(),
            supervisor_sock: dir.join("supervisor.sock"),
            farhelm_bin_dir: dir.join("farhelm-bin"),
            browser_command: None,
            preparation: None,
            claude_workspace_trust: false,
            records_grok_trust: false,
            restore_claude_endpoint: false,
            require_grok_build: false,
            container: None,
            env: spec_env,
            protocol_stdio: false,
            profile: None,
        }
    }

    /// Write an executable `/bin/sh` script `name` into `dir`.
    fn stand_in(dir: &Path, name: &str, body: &str) -> PathBuf {
        stand_in_run_by(dir, name, "/bin/sh", body)
    }

    /// Choose the script's interpreter explicitly for Bash's `read -t` or
    /// to exercise a missing interpreter on an otherwise executable file.
    fn stand_in_run_by(dir: &Path, name: &str, interpreter: &str, body: &str) -> PathBuf {
        std::fs::create_dir_all(dir).unwrap();
        let path = dir.join(name);
        std::fs::write(&path, format!("#!{interpreter}\n{body}")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)).unwrap();
        path
    }

    /// A stand-in body that reads its request line and answers with
    /// `$CODEX_HOME`, as Codex reports the home it resolved. Like Codex, it
    /// answers before its input ends: the probe closes stdin only after the
    /// answer, so a stand-in that waited for end of input first would hang
    /// until the deadline.
    const REPORTS_CODEX_HOME: &str = "IFS= read -r _\n\
         printf '{\"id\":0,\"result\":{\"codexHome\":\"%s\"}}\\n' \"$CODEX_HOME\"\n";

    /// Run `probe` for `spec` the way the shim does, with `deadline`.
    async fn probe_home(
        probe: &HomeProbe,
        spec: &LaunchSpec,
        deadline: Duration,
    ) -> Result<PathBuf, HomeProbeFailure> {
        ask_profile_home(probe, home_probe_command(probe, spec), deadline).await
    }

    /// Spec: a home probe writes its request line and a newline to the
    /// program's stdin and nothing after it, runs the program with only the
    /// recipe's arguments and with the agent's extra environment but without
    /// the session token or supervisor socket, and returns the home from the
    /// first line that answers the request's `id`, skipping log lines and
    /// answers to other ids. Even stderr larger than a pipe and a failed
    /// exit after the answer must leave that answer usable.
    ///
    /// Why: the request is the whole conversation (the stand-in copies
    /// everything that reaches its stdin until the probe closes it); the
    /// probe is not the agent, so a wrapper it runs through must never get
    /// the session's credentials; and the reply to the request is the only
    /// line whose `codexHome` means anything.
    #[farhelm_testtrace::test]
    async fn a_home_probe_sends_one_request_and_reads_its_answer() {
        let tmp = tempfile::tempdir().unwrap();
        let bin = tmp.path().join("bin");
        let received = tmp.path().join("received");
        let seen = tmp.path().join("seen");
        stand_in(
            &bin,
            "codex",
            &format!(
                "IFS= read -r request\n\
                 printf '%s\\n' \"$request\" > '{received}'\n\
                 printf '%s|%s|%s|%s\\n' \"$*\" \"${{FARHELM_SESSION_TOKEN-unset}}\" \
                 \"${{FARHELM_SUPERVISOR_SOCK-unset}}\" \"$PROBE_MARK\" > '{seen}'\n\
                 /bin/dd if=/dev/zero bs=65536 count=8 >&2\n\
                 echo 'Codex is starting'\n\
                 printf '{{\"id\":7,\"result\":{{\"codexHome\":\"/not/this\"}}}}\\n'\n\
                 printf '{{\"id\":0,\"result\":{{\"codexHome\":\"/probed/home\"}}}}\\n'\n\
                 /bin/cat >> '{received}'\nexit 7\n",
                received = received.display(),
                seen = seen.display()
            ),
        );
        let spec = probe_spec(tmp.path(), &bin, &[("PROBE_MARK", "from-spec")]);
        let probe = codex_like_probe(&["codex", "app-server", "--listen", "stdio://"]);

        let home = probe_home(&probe, &spec, Duration::from_secs(10)).await;
        assert_eq!(home, Ok(PathBuf::from("/probed/home")));
        assert_eq!(
            std::fs::read_to_string(&received).unwrap(),
            format!("{PROBE_REQUEST}\n")
        );
        assert_eq!(
            std::fs::read_to_string(&seen).unwrap(),
            "app-server --listen stdio://|unset|unset|from-spec\n"
        );
    }

    /// Spec: a home probe keeps the program's stdin open until it has the
    /// answer, and closes it once it has: a program that answers only while
    /// its input is still open is answered, and then exits on its own at
    /// the end of its input instead of being killed.
    ///
    /// Why: this is how real Codex 0.177.4 behaves. Its app server races the
    /// shutdown that end of input starts against its reply to `initialize`,
    /// and a probe that closed stdin right after the request lost that race
    /// in 7 of 25 measured runs, so the launch fell back to the login
    /// shell's home at random. The stand-in makes the race deterministic: it
    /// answers only if no second line and no end of input arrives within a
    /// second, then serves until end of input and leaves a mark on the way
    /// out. The mark shows the probe closed stdin after the answer; a probe
    /// that never closed it would get no mark, since the stand-in would be
    /// killed after the post-answer grace instead.
    #[farhelm_testtrace::test]
    async fn a_home_probe_answers_a_program_that_needs_its_stdin_open() {
        let tmp = tempfile::tempdir().unwrap();
        let bin = tmp.path().join("bin");
        let home = tmp.path().join("codex-home");
        let finished = tmp.path().join("finished");
        stand_in_run_by(
            &bin,
            "codex",
            "/bin/bash",
            &format!(
                "IFS= read -r request\n\
                 if IFS= read -r -t 1 _; then exit 0\n\
                 elif [ $? -gt 128 ]; then\n\
                 printf '{{\"id\":0,\"result\":{{\"codexHome\":\"%s\"}}}}\\n' \"$CODEX_HOME\"\n\
                 /bin/cat > /dev/null\n\
                 : > '{finished}'\n\
                 fi\n",
                finished = finished.display()
            ),
        );
        let spec = probe_spec(tmp.path(), &bin, &[("CODEX_HOME", home.to_str().unwrap())]);
        let probe = codex_like_probe(&["codex", "app-server", "--listen", "stdio://"]);

        assert_eq!(
            probe_home(&probe, &spec, Duration::from_secs(10)).await,
            Ok(home)
        );
        assert!(
            finished.exists(),
            "the stand-in answered but never saw the end of its input"
        );
    }

    /// Spec: a probe follows whatever the launch's command does to the home
    /// after the login shell: a raw wrapper prefix that sets `CODEX_HOME`
    /// (run through `bash -c`, as the launch composes it), and a `codex`
    /// wrapper script earlier on PATH that sets it before running the real
    /// program; in both the reported home is the wrapper's, not the login
    /// shell's.
    ///
    /// Why: these are the two ways a user points Codex at another home that
    /// the login shell's `CODEX_HOME` cannot see, and the reason the probe
    /// exists: a profile written to the login shell's home would be ignored
    /// by Codex without a word.
    #[farhelm_testtrace::test]
    async fn a_home_probe_follows_a_wrapper_that_moves_the_home() {
        let tmp = tempfile::tempdir().unwrap();
        let login_home = tmp.path().join("login-home");
        let real = tmp.path().join("real");
        stand_in(&real, "codex", REPORTS_CODEX_HOME);
        let spec = probe_spec(
            tmp.path(),
            &real,
            &[("CODEX_HOME", login_home.to_str().unwrap())],
        );

        let prefixed = tmp.path().join("prefix-home");
        let line = format!(
            "env CODEX_HOME={} 'codex' 'app-server' '--listen' 'stdio://'",
            farhelm_proto::text::shell_quote(prefixed.to_str().unwrap())
        );
        let probe = codex_like_probe(&["bash", "-c", &line]);
        assert_eq!(
            probe_home(&probe, &spec, Duration::from_secs(10)).await,
            Ok(prefixed),
            "a wrapper prefix"
        );

        let wrapped = tmp.path().join("wrapper-home");
        let wrappers = tmp.path().join("wrappers");
        stand_in(
            &wrappers,
            "codex",
            &format!(
                "CODEX_HOME='{}'\nexport CODEX_HOME\nexec '{}' \"$@\"\n",
                wrapped.display(),
                real.join("codex").display()
            ),
        );
        let spec = probe_spec(
            tmp.path(),
            &wrappers,
            &[("CODEX_HOME", login_home.to_str().unwrap())],
        );
        let probe = codex_like_probe(&["codex", "app-server", "--listen", "stdio://"]);
        assert_eq!(
            probe_home(&probe, &spec, Duration::from_secs(10)).await,
            Ok(wrapped),
            "a wrapper on PATH"
        );
    }

    /// A credential can straddle the display limit. Detect the whole
    /// echo before truncation so the refusal cannot disclose its prefix.
    #[farhelm_testtrace::test]
    fn probe_stderr_checks_for_echoes_before_truncation() {
        let mut command = tokio::process::Command::new("fixture");
        for name in PROBE_TOKEN_NAMES {
            command.env_remove(name);
        }
        let cap = crate::bounded_command::PROBE_STDERR_PREFIX;
        let noisy = probe_stderr(&vec![0; cap], &command);
        assert!(noisy.len() <= cap && noisy.ends_with("<U+0000>…"));
        let prefix = "x".repeat(cap - '…'.len_utf8() - 2);
        let bytes = format!("{prefix}fixture-token");
        assert_eq!(
            probe_stderr(bytes.as_bytes(), &command),
            format!("{prefix}fi…")
        );
        command.env("GH_TOKEN", "fixture-token");
        assert_eq!(probe_stderr(bytes.as_bytes(), &command), "[redacted]");
    }

    /// The same ENOENT can come from an absent executable or an existing
    /// script with a missing interpreter. Both need program advice. A
    /// wrapped probe that cannot start Bash must name Bash itself.
    #[farhelm_testtrace::test]
    async fn home_probe_start_errors_name_the_program() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let mut spec = probe_spec(dir, dir, &[]);
        // Keep even system programs off this child's PATH, so a missing
        // bash exercises the actual wrapped argv without running the line.
        spec.env = vec![("PATH".into(), dir.to_str().unwrap().into())];
        let interpreter = dir.join("missing-interpreter");
        assert!(!interpreter.try_exists().unwrap());
        let script = stand_in_run_by(dir, "script", interpreter.to_str().unwrap(), "exit 1");
        assert_ne!(
            std::fs::metadata(&script).unwrap().permissions().mode() & 0o111,
            0
        );
        let denied = dir.join("denied");
        std::fs::write(&denied, b"").unwrap();
        assert_eq!(
            std::fs::metadata(&denied).unwrap().permissions().mode() & 0o111,
            0
        );
        assert!(!dir.join("bash").try_exists().unwrap());
        for (probe, errno, advice) in [
            (
                codex_like_probe(&["bash", "-c", "codex app-server"]),
                libc::ENOENT,
                "login shell",
            ),
            (
                codex_like_probe(&[script.to_str().unwrap()]),
                libc::ENOENT,
                "first line",
            ),
            (
                codex_like_probe(&[denied.to_str().unwrap()]),
                libc::EACCES,
                "executable",
            ),
        ] {
            let failure = probe_home(&probe, &spec, Duration::from_secs(10))
                .await
                .unwrap_err();
            let HomeProbeFailure::NotStarted(message) = &failure else {
                panic!("{failure:?}");
            };
            assert_eq!(&home_probe_refusal(&probe, &failure), message);
            assert!(message.contains(&probe.argv[0]), "{message}");
            assert!(
                message.contains(&std::io::Error::from_raw_os_error(errno).to_string()),
                "{message}"
            );
            assert!(message.contains(advice), "{message}");
            assert!(!message.contains("configuration folder") && !message.contains(PROBE_ADVICE));
        }
    }

    /// A wrapper can drop app-server and a script can lose its runtime.
    /// Neither exit identifies the missing program. Show the likely cause
    /// and what to check, without exposing protocol output or credentials.
    #[farhelm_testtrace::test]
    async fn home_probe_126_and_127_point_to_the_command_chain() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let env = PROBE_TOKEN_NAMES.map(|name| {
            (
                name,
                if name == "GH_TOKEN" {
                    "private-token"
                } else {
                    ""
                },
            )
        });
        let spec = probe_spec(dir, dir, &env);
        stand_in(
            dir,
            "drop-argument",
            "program=$1\nshift 2\nexec \"$program\" \"$@\"",
        );
        stand_in(
            dir,
            "codex",
            r#"echo hidden-stdout
case "$1" in
  --listen) printf 'lost\nargument' >&2; exit 126 ;;
  app-server) printf '%s' "$GH_TOKEN" >&2; exit 127 ;;
  *) exit 99 ;;
esac"#,
        );
        for (probe, code, cause, diagnostic) in [
            (
                codex_like_probe(&[
                    "bash",
                    "-c",
                    "drop-argument codex app-server --listen stdio://",
                ]),
                126,
                "a file could not be executed",
                "lost<U+000A>argument",
            ),
            (
                codex_like_probe(&["codex", "app-server", "--listen", "stdio://"]),
                127,
                "a command was not found",
                "[redacted]",
            ),
        ] {
            let failure = probe_home(&probe, &spec, Duration::from_secs(10))
                .await
                .unwrap_err();
            assert!(
                matches!(failure, HomeProbeFailure::NotStarted(_)),
                "{failure:?}"
            );
            let message = home_probe_refusal(&probe, &failure);
            assert!(
                message.contains(&format!("Codex exited with status {code}")),
                "{message}"
            );
            assert!(
                message.contains(&format!("usually means {cause}")),
                "{message}"
            );
            assert!(message.contains(diagnostic), "{message}");
            for check in [
                "wrapper prefix",
                "passes all its arguments",
                "installed",
                "PATH",
                "runtime",
            ] {
                assert!(message.contains(check), "{message}");
            }
            for omitted in [
                "hidden-stdout",
                "private-token",
                "configuration folder",
                PROBE_ADVICE,
            ] {
                assert!(!message.contains(omitted), "{message}");
            }
        }
    }

    /// A malformed stored probe has no program to name. Keep the context
    /// and the integration's advice so the reason can stand on its own.
    #[farhelm_testtrace::test]
    fn an_empty_probe_keeps_the_configuration_advice() {
        let tmp = tempfile::tempdir().unwrap();
        let probe = codex_like_probe(&[]);
        let failure =
            shim_profile_home(&probe, &probe_spec(tmp.path(), tmp.path(), &[])).unwrap_err();
        assert!(matches!(failure, HomeProbeFailure::Failed(_)));
        let message = home_probe_refusal(&probe, &failure);
        assert!(message.contains("configuration folder") && message.contains("has no program"));
        assert!(message.ends_with(PROBE_ADVICE));
    }

    /// Spec: a probe that gives no usable home fails with a reason and
    /// never with the program's stdout: garbage, a relative or empty home,
    /// an answer to another `id`, or an exit without answering is no
    /// answer; more than the stdout cap is too much output; a missing
    /// program is not started.
    ///
    /// Why: each of these is a wrapper or an agent that cannot be asked
    /// (a wrapper that swallows subcommands, an older or foreign program),
    /// and each must refuse the launch rather than write somewhere made up;
    /// the refusal is what the user sees on the session, so it must say why
    /// without echoing the probe's protocol traffic.
    #[farhelm_testtrace::test]
    async fn a_home_probe_without_a_usable_answer_says_why() {
        let tmp = tempfile::tempdir().unwrap();
        let answer = |home: &str| {
            format!(
                "IFS= read -r _\nprintf '{{\"id\":0,\"result\":{{\"codexHome\":\"{home}\"}}}}\\n'\n"
            )
        };
        let flood = format!(
            "IFS= read -r _\nhead -c {} /dev/zero\n",
            HOME_PROBE_STDOUT_CAP + 1
        );
        let no_answer = "it exited without naming a usable folder, exit status: 0";
        for (name, body, expected) in [
            (
                "garbage",
                "IFS= read -r _\necho 'SECRET-OUTPUT not json'\n".to_string(),
                no_answer,
            ),
            ("relative", answer("relative/home"), no_answer),
            ("empty", answer(""), no_answer),
            (
                "other-id",
                "IFS= read -r _\nprintf '{\"id\":1,\"result\":{\"codexHome\":\"/x\"}}\\n'\n"
                    .to_string(),
                no_answer,
            ),
            ("silent", "exit 0\n".to_string(), no_answer),
            (
                "flood",
                flood,
                "it printed too much output, so Farhelm stopped the check — ",
            ),
        ] {
            let bin = tmp.path().join(name);
            stand_in(&bin, "codex", &body);
            let spec = probe_spec(tmp.path(), &bin, &[]);
            let probe = codex_like_probe(&["codex", "app-server", "--listen", "stdio://"]);
            let failure = probe_home(&probe, &spec, Duration::from_secs(10))
                .await
                .expect_err(name);
            assert!(
                failure.to_string().starts_with(expected),
                "{name}: {failure}"
            );
            assert!(!failure.to_string().contains("SECRET-OUTPUT"), "{name}");
        }

        let spec = probe_spec(tmp.path(), &tmp.path().join("empty-bin"), &[]);
        let probe = codex_like_probe(&["no-such-codex", "app-server"]);
        let failure = probe_home(&probe, &spec, Duration::from_secs(10))
            .await
            .expect_err("a missing program");
        assert!(
            matches!(failure, HomeProbeFailure::NotStarted(_)),
            "{failure:?}"
        );
    }

    /// A failed wrapper can leave a job holding stdout. The deadline then
    /// explains why the probe stopped waiting, but the wrapper's own exit
    /// status and stderr explain why it never answered (R-JNRYZ).
    #[farhelm_testtrace::test]
    async fn a_home_probe_timeout_keeps_the_wrapper_exit_status() {
        let tmp = tempfile::tempdir().unwrap();
        let bin = tmp.path().join("bin");
        stand_in(
            &bin,
            "codex",
            "IFS= read -r _\necho hidden-stdout\nprintf 'failed\\nwrapper' >&2\n/bin/sleep 30 &\nexit 23\n",
        );
        let spec = probe_spec(tmp.path(), &bin, &PROBE_TOKEN_NAMES.map(|name| (name, "")));
        let probe = codex_like_probe(&["codex", "app-server"]);
        let failure = probe_home(&probe, &spec, Duration::from_millis(1500))
            .await
            .expect_err("no answer");
        let refusal = home_probe_refusal(&probe, &failure);
        assert!(
            refusal.contains("did not answer within")
                && refusal.contains("Farhelm stopped the check — exit status: 23")
                && refusal.contains("error output: failed<U+000A>wrapper")
                && !refusal.contains("hidden-stdout"),
            "{refusal}"
        );
    }

    /// Whether `pid` has terminated: gone, or a zombie awaiting a reaper
    /// that is not this test (see `bounded_command`'s tests for why a
    /// zombie counts).
    fn probe_process_terminated(pid: i32) -> bool {
        let out = std::process::Command::new("ps")
            .args(["-o", "stat=", "-p", &pid.to_string()])
            .output()
            .expect("run ps");
        let stat = String::from_utf8_lossy(&out.stdout);
        let stat = stat.trim();
        stat.is_empty() || stat.starts_with('Z')
    }

    /// Spec: the refusal says how Farhelm ended the check: with the program's
    /// status, or that the program may still be running when it outlived the
    /// kill.
    ///
    /// Why: a `sudo` that waits for a password can't be killed, and only the
    /// user can end it, so the message must not suggest that nothing is left.
    #[test]
    fn a_stopped_check_says_when_the_program_outlived_it() {
        use std::os::unix::process::ExitStatusExt as _;
        let killed = std::process::ExitStatus::from_raw(libc::SIGKILL);
        assert_eq!(
            stopped_check(Some(killed)),
            format!("so Farhelm stopped the check — {killed}")
        );
        assert_eq!(
            stopped_check(None),
            "so Farhelm stopped the check, but could not end the program, which may still be running"
        );
    }

    /// Spec: a probe still running at its deadline fails as timed out, and
    /// its whole process group, including a descendant that holds its
    /// stdout open, is killed.
    ///
    /// Why: a wrapper can hang (waiting on input it will never get, say),
    /// and the launch must go on without it; a descendant left behind would
    /// outlive the probe inside the user's session. The descendant's pid is
    /// published before the deadline can pass (the deadline is long next to
    /// a fork), and the test checks that premise before judging the kill.
    #[farhelm_testtrace::test]
    async fn a_hung_home_probe_times_out_and_leaves_nothing_running() {
        let tmp = tempfile::tempdir().unwrap();
        let bin = tmp.path().join("bin");
        let pidfile = tmp.path().join("descendant.pid");
        let staged = tmp.path().join("descendant.pid.tmp");
        stand_in(
            &bin,
            "codex",
            &format!(
                "sleep 300 &\necho $! > '{staged}'\nmv '{staged}' '{pidfile}'\nwait\n",
                staged = staged.display(),
                pidfile = pidfile.display()
            ),
        );
        let spec = probe_spec(tmp.path(), &bin, &[]);
        let probe = codex_like_probe(&["codex", "app-server", "--listen", "stdio://"]);
        let started = std::time::Instant::now();
        let failure = probe_home(&probe, &spec, Duration::from_millis(1500))
            .await
            .expect_err("a hung probe");
        assert!(failure.to_string().contains("did not answer within"));
        assert!(started.elapsed() < Duration::from_secs(10));
        let pid: i32 = std::fs::read_to_string(&pidfile)
            .unwrap_or_else(|error| {
                panic!(
                    "the stand-in never published its descendant's pid before the deadline \
                     ({error}; staged {})",
                    staged.exists()
                )
            })
            .trim()
            .parse()
            .expect("a whole pid");
        let gone_by = std::time::Instant::now() + Duration::from_secs(5);
        while !probe_process_terminated(pid) {
            assert!(
                std::time::Instant::now() < gone_by,
                "descendant {pid} survived the probe's group kill"
            );
            // sleep-ok: polling interval while the signalled descendant dies.
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    /// Spec: through the real shim, a profile with a probe is written into
    /// the home the probe reports, not the login shell's `CODEX_HOME`, and
    /// its record names that path. When the probe gives no answer the launch
    /// is refused: the agent never runs, the failure sentinel says which
    /// agent could not be asked, why, and ends with the probe's advice, no
    /// profile is written anywhere (the login shell's home included), no
    /// profile record is left for cleanup to follow, nothing is written to
    /// the session's hook log, and the sentinel includes the probe's exit
    /// status and escaped stderr but none of its stdout.
    ///
    /// Why: the probed home is where the agent will look, so the file and
    /// the record that lets Restart and Delete remove it must both point
    /// there. Without an answer the shim cannot know that place, and the
    /// login shell's home is only right when nothing moved it; writing there
    /// anyway would start a session that may silently lack its hooks,
    /// endpoint and Guarded settings, so the failure has to be the visible
    /// one every other launch failure is (R-JNRYZ; the maintainer's call,
    /// `spec-lore/HISTORY.md`). A profile without a probe still resolves
    /// from the login shell, which
    /// `the_shim_writes_the_profile_before_exec_and_refuses_an_unusable_home`
    /// pins.
    #[farhelm_testtrace::test]
    fn the_shim_writes_the_profile_where_the_probe_says_or_refuses_the_launch() {
        let fixture = build_d1_fixture(None);
        let login_home = fixture.tmp.path().join("login-home");
        let probed_home = fixture.tmp.path().join("probed-home");
        fixture.install_script(
            "codex",
            &format!(
                "#!/bin/sh\nIFS= read -r _\n\
                 printf '{{\"id\":0,\"result\":{{\"codexHome\":\"{}\"}}}}\\n'\n",
                probed_home.display()
            ),
        );
        fixture.install_script(
            "garbling-codex",
            "#!/bin/sh\nIFS= read -r _\necho SECRET-OUTPUT\nprintf 'bad\\nwrapper' >&2\nexit 17\n",
        );
        fixture.install_script("fake-agent", "#!/bin/sh\nprintf 'AGENT-RAN\\n'\n");
        let project = PathBuf::from(&fixture.preparation.cwd);
        std::fs::create_dir_all(&project).unwrap();
        fixture.write_spec();
        let mut spec: LaunchSpec =
            serde_json::from_slice(&std::fs::read(&fixture.spec_path).unwrap()).unwrap();
        spec.preparation = None;
        spec.working_directory = Some(project);
        spec.profile = Some(LaunchProfile {
            home_probe: Some(codex_like_probe(&[
                "codex",
                "app-server",
                "--listen",
                "stdio://",
            ])),
            ..codex_like_profile("probed = 1\n")
        });
        let artifacts = LaunchArtifacts::from_spec_path(&fixture.spec_path);
        let file = "farhelm-s1-2.config.toml";

        std::fs::write(&fixture.spec_path, serde_json::to_vec(&spec).unwrap()).unwrap();
        let (report, terminal, status) =
            fixture.run_written_shim_in_child(None, &[("CODEX_HOME", login_home.as_os_str())], &[]);
        assert!(
            status.success() && report.is_empty(),
            "{terminal}\n{report}"
        );
        assert_eq!(
            std::fs::read_to_string(probed_home.join(file)).unwrap(),
            "probed = 1\n"
        );
        assert!(!login_home.join(file).exists(), "{terminal}");
        assert_eq!(
            std::fs::read_to_string(artifacts.profile_record()).unwrap(),
            probed_home.join(file).to_str().unwrap()
        );
        assert!(!terminal.contains("could not ask"), "{terminal}");
        std::fs::remove_file(artifacts.handoff()).unwrap();
        std::fs::remove_file(artifacts.profile_record()).unwrap();
        std::fs::remove_file(probed_home.join(file)).unwrap();

        // The same launch, asking a program that takes the request and
        // answers garbage, as a wrapper that swallows `app-server` would.
        if let Some(profile) = &mut spec.profile {
            profile.home_probe = Some(codex_like_probe(&["garbling-codex", "app-server"]));
        }
        std::fs::write(&fixture.spec_path, serde_json::to_vec(&spec).unwrap()).unwrap();
        let (report, terminal, status) =
            fixture.run_written_shim_in_child(None, &[("CODEX_HOME", login_home.as_os_str())], &[]);
        assert!(
            !status.success() || !report.is_empty(),
            "a failed probe refuses the launch:\n{terminal}\n{report}"
        );
        assert!(
            !terminal.contains("AGENT-RAN"),
            "the agent never ran: {terminal}"
        );
        let sentinel = std::fs::read_to_string(artifacts.status()).unwrap_or_default();
        let refusal = format!(
            "Farhelm could not ask Codex where its configuration folder is (it exited without \
             naming a usable folder, exit status: 17, error output: bad<U+000A>wrapper). \
             Farhelm did not start Codex. {PROBE_ADVICE}"
        );
        assert_eq!(sentinel, refusal, "the sentinel is the refusal, whole");
        assert!(
            !login_home.join(file).exists() && !probed_home.join(file).exists(),
            "no profile anywhere: {terminal}"
        );
        assert!(
            !artifacts.profile_record().exists(),
            "no record for cleanup to follow"
        );
        // The spec's socket sits in the fixture's directory, so that is the
        // state directory a hook-log write would have used.
        let log = fixture
            .tmp
            .path()
            .join("hook-log")
            .join(format!("{}.log", spec.session_id));
        assert!(!log.exists(), "nothing goes to the hook log");
        assert!(
            !terminal.contains("SECRET-OUTPUT") && !sentinel.contains("SECRET-OUTPUT"),
            "{terminal}\n{sentinel}"
        );
    }

    /// Spec: a profile without `home_probe` reads as before and serializes
    /// without the field; one with it round-trips unchanged.
    ///
    /// Why: a spec is written by one binary and read by another, and must
    /// neither gain a probe nor lose one on the way; a probe written without
    /// `advice` still decodes (as empty advice), since `advice` came later
    /// than the probe itself.
    #[farhelm_testtrace::test]
    fn a_profile_home_probe_round_trips_and_defaults_to_none() {
        let plain = codex_like_profile("x = 1\n");
        let text = serde_json::to_string(&plain).unwrap();
        assert!(!text.contains("home_probe"), "{text}");
        let old: LaunchProfile = serde_json::from_str(
            r#"{"home_env":"CODEX_HOME","home_fallback":".codex","file_name":"farhelm-a","contents":""}"#,
        )
        .unwrap();
        assert_eq!(old.home_probe, None);

        let probed = LaunchProfile {
            home_probe: Some(codex_like_probe(&["bash", "-c", "env X=1 'codex'"])),
            ..plain
        };
        let text = serde_json::to_string(&probed).unwrap();
        assert_eq!(
            serde_json::from_str::<LaunchProfile>(&text).unwrap(),
            probed
        );

        let without_advice: HomeProbe = serde_json::from_str(
            r#"{"argv":["codex"],"request":"{}","home_pointer":"/result/codexHome","agent_name":"Codex"}"#,
        )
        .unwrap();
        assert_eq!(without_advice.advice, "");
    }

    /// Spec: a refusal for an unanswered probe with no advice ends after the
    /// explanation, with no trailing space. One with advice appends it after a
    /// single space.
    ///
    /// Why: `advice` is optional (empty is its serde default), and the
    /// refusal is the session's whole error text, so the empty case must
    /// still read as a finished message rather than one cut off mid-thought.
    #[farhelm_testtrace::test]
    fn a_refusal_without_advice_ends_after_the_reason() {
        let plain = HomeProbe {
            advice: String::new(),
            ..codex_like_probe(&["codex"])
        };
        assert_eq!(
            home_probe_refusal(
                &plain,
                &HomeProbeFailure::Unanswered("it did not answer within 30 seconds".into())
            ),
            "Farhelm could not ask Codex where its configuration folder is (it did not answer \
             within 30 seconds). Farhelm did not start Codex."
        );
        let advised = HomeProbe {
            advice: "Check the wrapper.".to_string(),
            ..plain
        };
        assert!(
            home_probe_refusal(&advised, &HomeProbeFailure::Unanswered("no answer".into()))
                .ends_with("did not start Codex. Check the wrapper."),
        );
    }
}
