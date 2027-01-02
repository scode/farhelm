+++
summary = "Starting a session's program: $SHELL -l -i -c, the exec shim and its preparation states (clone, hook, agent), launch specs/sentinels/waypoints, launch-failure classification, session environment and secrets delivery."
depends = ["crates/farhelm-common","crates/farhelm-proto","crates/farhelm-proto/src/launch","crates/farhelm-supervisor/src/agent_kind","crates/farhelm-supervisor/src/checkouts","crates/farhelm-supervisor/src/direct_agent","crates/farhelm-supervisor/src/hosts","crates/farhelm-supervisor/src/installation","crates/farhelm-supervisor/src/procs","crates/farhelm-supervisor/src/service","crates/farhelm-supervisor/src/service/core","crates/farhelm-supervisor/src/service/sweep","crates/farhelm-supervisor/src/store"]
wire_depends = ["crates/farhelm-helm/src/sessions"]
implements = ["session-creation","launcher-flow","sessions-lifecycle","checkouts","environments-sandbox-sessions","environments-containers","environments-credentials","security","agent-cli-core","sessions-restart","agent-integration","harness-codex","harness-goose","harness-pi","harness-omp","harness-grok","open-url-and-tunnels","terminal-core","session-status-row","terminal-tabs","harness-claude","direct-agents","checkouts-trash"]
implements_rules = ["R-ERPMS","R-A2100","R-CEY1Z","R-M2A6W"]

[[owns]]
path = "crates/farhelm-supervisor/src/launch.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/farhelm-supervisor/src/service/launch_artifacts.rs"
tag = "move"
reason = "generation-scoped launch specs, failure sentinels, waypoints; to src/launch/ once it no longer needs super::core::Supervisor"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "about 33 consumer rules (launch command, preparation, error classification, the cross-version session environment, BROWSER); splitting needs a module redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "37 rule summaries come to 7.7 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "17 rule summaries come to 3.1 KB, over the 3.0 KB summary cap for a module INTERNALS; left for summary maintenance"
+++

# Starting a session's program

What the rest of the supervisor, the agent hooks and newer Farhelm binaries may rely on about how a session's program is
started: the shell it runs under, the launch shim, how a failed start is told apart from a program that ran and exited,
the environment a launch hands the agent, and checkout preparation in the session's own terminal. The shim is
`farhelm internal launch`, run by the login shell; the launch spec is the private per-launch file it reads.

## Summary

**The launch command**

- R-ZBF29: Each launch runs `$SHELL -l -i -c 'exec farhelm internal launch ...'` inside the PTY (a directly integrated
  agent's with no PTY, as its agent host's child behind its protocol pre-step, R-HRGEV), with the shim doing the final
  exec of the session's invocation.
- R-HRGEV: A directly integrated agent's launch parks the agent host's stdout and stdin on descriptors 40 and 41 before
  the window command runs, which then has stdout on stderr and stdin from `/dev/null`; the shim restores them for the
  agent alone, and a launch missing either fails with an error (accepted gap in detail).
- R-0FF8E: The `-i` flag is load-bearing: it makes the sourced rc files match an SSH-and-type session in zsh and bash.
- R-HV366: When `$SHELL` is unset, the supervisor falls back to the passwd database's shell, then to /bin/sh.
- R-6G6MQ: Command, resume and wrapper text run under non-login, non-interactive `bash -c` after the shim restores PATH,
  markers and the working directory; rc files are not read again and ordinary aliases and unexported functions are not
  inherited.
- R-V1J5W: That Bash still honors an inherited `BASH_ENV` and exported Bash functions; Farhelm does not suppress them.
- R-9GVWJ: Only `LaunchSpec.argv` and three probes for wrapped launches use `["bash", "-c", line]`. The probes check the
  profile home (R-JNRYZ), a Codex (Farhelm) resume (R-KA324) or Claude (Farhelm) readiness (R-A6JEC). A missing program
  in the launch line is an ordinary Bash exit (usually 127). In a home or readiness probe it refuses launch. In a Codex
  resume probe it leaves the thread unverified. Inspect Codex with the capture's wrapper for the GUI. For an agent
  request run only the authorized command and check the stored launch before a Restart probe (R-KA324). Check Claude
  only in the trusted folder with the actual launch command (detail).
- R-TP897: The shim runs that Bash vector in the session's environment, container sessions use the same path, and
  unwrapped agent launches and legacy snapshots keep direct exec.
- R-XQKAZ: For an unwrapped Grok Build agent launch, require a bounded version check on the target host before exec and,
  on Restart, also before stopping anything, isolating Restart's version output from login-shell startup and background
  output. Refuse unless the version starts with `2.`. Never probe an authored command or wrapper. The two checks can see
  different environments (detail).

**Working directory and terminal tabs**

- R-MV2N4: The shim enters the launch spec's working directory and sets `PWD` before exec, after checkout preparation; a
  failed chdir stops the launch with a sentinel naming the directory.
- R-FKDN3: The explicit entry exists because login-shell startup may cd elsewhere; older specs without the field keep
  their inherited directory.
- R-KEMQY: Terminal tabs run `internal tab-shell` in their scope, which enters the folder and strips the agent markers,
  `TMUX` and `TMUX_PANE` before execing the login shell.
- R-VAG3E: A tab shell keeps its own startup-file cd, while agent startup restores the session folder after those files
  run.

**Per-launch profiles**

- R-R2YMX: The shim writes a launch spec's profile, named `farhelm-…`, after entering the working directory and right
  before exec, into the home the profile's home probe reports (R-JNRYZ), or for a profile without a probe the one its
  login shell names, recording its path first; an unusable home (for a profile without a probe: not UTF-8 or unset with
  no absolute `HOME`; for any profile: unwritable), an unwritable record or a non-regular file at the destination
  refuses the launch through the sentinel (detail), and a failed exec unlinks the file again.
- R-JNRYZ: A profile's home probe runs the given argv with one request line on stdin, in the agent's directory and
  environment minus the session token and supervisor socket, as its own process group, killed however the probe ends
  (except what Farhelm may not signal, such as `sudo`, which it waits for only briefly), with stdout and stderr capped,
  one deadline and no use of the terminal to ask for input. Without a usable answer the shim refuses the launch through
  the sentinel and writes no profile or record. It names the agent or the program it could not run, gives the reason,
  any observed exit status and bounded control-escaped stderr (never stdout). It ends with the probe's advice except on
  a missing program or interpreter, permission denial at start, or exit 126 or 127 (detail).
- R-1C96D: The startup sweep keeps every profile record (`.codex-profile`); unwind once nothing of the launch runs, a
  superseding Restart or in-place Replace and Delete unlink the file it names (regular `farhelm-` files only)
  best-effort.

**Checkout preparation**

- R-74159: The shim runs clone, the frozen optional hook and the real agent invocation in the session's existing
  terminal, or, for a directly integrated agent, in its agent host's child with the output as notices.
- R-R3VHH: Preparation state is durable; a directory durability barrier precedes launch publication, and ambiguous
  evidence afterwards refuses automatic repetition.
- R-VX57K: Only the original pending create may recover an unstarted preparation.
- R-FRD6K: A Ready restart validates the recorded identity and skips clone and hook.
- R-JQ4AM: The session's agent kind and launch metadata stay the real agent's, not the preparation wrapper's.

**Telling a failed start from an exit**

- R-CHXEX: Beyond R-7BF1B (what an ended session's terminal shows), the exit code comes from the terminal host's exit
  record.
- R-HWJTJ: Launch errors are classified from a per-launch shim sentinel, never from exit codes; the one launch
  classified so without a sentinel is R-J7NRA's login shell or scope wrapper dying before the shim ran. An Error kept
  from a failed create has no sentinel either and does not mean that nothing ran (detail).
- R-7W50T: A scoped command first execs `farhelm internal launch-wrapped`, whose generation-named `.waypoint` lets the
  error name whether the shell or the scope wrapper failed.
- R-ABQ2M: A pending user Stop excludes every terminal-based launch inference; the shim's direct failure report still
  counts until an annotated exit commits.
- R-V9P78: A stop annotation reads "stopped before it finished starting" only when the spec was provably still
  unconsumed after the terminal ended, otherwise "stopped by user"; the first committed annotation wins.
- R-VJNMX: The stop annotation is free text on the wire; older clients show the new wording with their ordinary exited
  icon.

**The session environment**

- R-FXNS8: Each session's environment carries a per-session spawn credential (`FARHELM_SESSION_ID`, a random
  `FARHELM_SESSION_TOKEN`, the socket path), which the supervisor checks on its unix socket.
- R-EMBB6: The environment a launch sets (every `FARHELM_*` variable and the `farhelm` directory first on PATH) keeps
  its names, accepted values and meanings across versions (list in detail).
- R-3SVDF: That compatibility binds Farhelm's own binaries to each other; it does not make these variables a user
  contract.
- R-ANBTV: Goose, Pi and OMP reporter controls ride in `LaunchSpec.env`, set on the agent process alone; a legacy
  session gets them as an `env NAME=value` argv prefix.
- R-ZVWEX: The supervisor injects Farhelm-managed launch credentials (Claude and Codex API endpoints, chosen by a recipe
  or an ordinary SSH host) from its private state file on every spawn, terminal tabs and Restart included. Codex
  (Farhelm) refuses any configured Codex endpoint before launch or stopping the old agent. Use that same snapshot for
  spawn and strip any inherited `FARHELM_CODEX_ENDPOINT_TOKEN`.
- R-SQYV8: The supervisor reads one agent-credentials snapshot per host-terminal agent, agent-host or tab spawn; Restart
  uses the agent path.
- R-FXQYA: A missing credentials snapshot adds nothing to the composed environment. Codex (Farhelm) still drops the
  inherited endpoint token (R-ZVWEX). An unreadable snapshot refuses the spawn with the OS I/O error (never file
  contents), and a malformed one refuses with fixed diagnostics.

**BROWSER forwarding**

- R-BCPHA: Beyond R-PN7QM, the shim adds BROWSER only in final agent assembly after login-shell startup and never over
  an inherited one, even an empty one; git and the post-clone command get none.
- R-KG8T1: Tabs get BROWSER in their host child's environment without a PATH change; explicit launch seams and an
  inherited BROWSER win, then shell startup can override it.
- R-RRG5H: Beyond R-BYMTZ, the BROWSER generator rejects relative paths and paths with whitespace, colon, percent,
  quotes, backslash or glob characters, logging the control-escaped executable path and the constraint or character that
  caused rejection.

## Rules

### R-ZBF29: The launch command

Sessions launch through the user's shell as an interactive login shell inside the PTY: the window's command is
`$SHELL -l -i -c 'exec farhelm internal launch ...'`, and the shim does the final exec of the session's invocation
(R-HWJTJ). The shell is evaluated per launch. A directly integrated agent's launch runs the same window command, hold
step included, with no PTY: its agent host's child runs it behind the protocol pre-step (R-HRGEV).

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::window_command_is_login_interactive_exec_shim,
test:crates/farhelm-supervisor/src/launch.rs::window_command_script_runs_nothing_before_the_exec

### R-HRGEV: The protocol pre-step

The agent host's child is `farhelm internal agent-stdio -- <window command>`, run from the supervisor's own program. It
copies its stdout and stdin to descriptors 40 and 41, points stdout at stderr and stdin at `/dev/null`, and execs the
window command. Everything between the host and the agent (the hold step, the login shell's startup files, a managed
checkout's preparation) then writes to stderr, which the runtime shows as notices while the protocol starts (R-8SQ2T),
and reads an immediate end of input. The shim, told by the launch spec's `protocol_stdio`, takes descriptors 40 and 41
at its entry, marked close-on-exec so nothing it runs first (a managed checkout's preparation and what that leaves
running) holds the pipes, and makes them the agent's stdout and stdin at its final exec; when either is missing, the
launch fails with an error saying so. A daemon the login shell's startup files leave running inherits them, an accepted
gap, as it inherits a terminal agent's pty. Why: one stray line on the protocol's stdout is a frame the driver cannot
parse, and one stray read of stdin would swallow the supervisor's first message. Why above 19: an interactive login bash
marks every inherited descriptor from 3 through 19 close-on-exec before it reads a startup file, so pipes parked lower
never reach the shim.

Shell audit (zsh 5.9, bash 5.2): a command run by `zsh -l -i -c` (after `.zshenv`, `.zprofile`, `.zshrc` and `.zlogin`)
or by `bash -l -i -c` (after `.bash_profile`) holds descriptors 40 and 41 open and not close-on-exec, so neither shell
closes them before the shim. fish is not a supported login shell and was not audited.

enforced_by:
test:crates/farhelm-supervisor/src/launch.rs::the_protocol_pre_step_parks_the_pipes_and_isolates_the_window_command,
test:crates/farhelm/tests/e2e/direct_agents.rs::login_shell_noise_never_reaches_the_agent_protocol,
test:crates/farhelm/tests/e2e/direct_agents.rs::the_protocol_survives_a_login_zsh,
test:crates/farhelm/tests/e2e/direct_agents.rs::the_protocol_survives_the_launch_scope_wrapper,
test:crates/farhelm/tests/session_hold.rs::the_protocol_pipes_cross_the_hold_step_and_shell_startup_stays_off_them

### R-0FF8E: Why `-i`

Beyond R-06JRG (the SSH-and-type test is the contract): the `-i` works by different mechanisms per shell (audited). zsh
sources `.zshrc` directly when interactive. Bash login shells never source `.bashrc` themselves under any flags (only
the profile chain), and `-i` matters because it puts `i` in `$-`, so the stock Debian/Ubuntu `.bashrc` interactivity
guard does not bail out when the profile chains it.

Why: the sourced file set must match an SSH-and-type session.

enforced_by: review

### R-HV366: Without `$SHELL`

User-manager services on systemd older than 255 do not set `$SHELL`.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::shell_resolution_prefers_env_then_passwd_then_sh

### R-6G6MQ: Command text runs under plain Bash

Command and resume text, or raw wrapper text followed by quoted composed agent words, is interpreted by non-login,
non-interactive `bash -c` after the shim restores PATH, markers and the working directory. Bash inherits that
environment; the command text is not reconstructed from the literal argument projection.

enforced_by: test:crates/farhelm/tests/e2e/command_shell.rs::command_text_keeps_bash_expansion_and_statement_boundaries,
review

### R-V1J5W: `BASH_ENV` and exported functions

They are user-configured behavior applied after the shim supplies its restored environment, just as a wrapper can change
the environment it receives.

enforced_by:
test:crates/farhelm/tests/e2e/command_shell.rs::command_bash_honors_configured_startup_and_exported_functions

### R-9GVWJ: Where `bash -c` applies

Other consumers keep the literal word vector. The home probe runs the launch's own wrapper (R-JNRYZ). For Codex
(Farhelm), an agent-requested inspection runs only the command already authorized for that request, including its
wrapper. A named Create can have a different wrapper from the session that captured the thread. Before an
agent-requested Restart probe, verify that the stored launch still matches the authorized one. GUI inspection uses the
capture's accepted launch, including its wrapper, even when the user proposes an edit. The mutation checks again with
the launch it would run (R-KA324).

For Claude (Farhelm), check the exact wrapper prefix against the selection and require the literal suffix
`node -- {claude_adapter}`. Only the supervisor fills that final argument with the absolute path of the private
versioned adapter. Refuse launch if Farhelm can't publish or verify the file. After folder trust and authorization, use
the same filled command for readiness and launch. Select the operation on stdin. The readiness check gets no session
credential.

A missing Bash at the shim still produces its exec sentinel (an **error** classification, R-HWJTJ).

enforced_by:
test:crates/farhelm/tests/e2e/command_shell.rs::a_missing_command_program_exits_127_without_an_exec_failure_sentinel,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::claude_readiness_binds_the_wrapped_command,
test:crates/farhelm-proto/src/launch.rs::claude_adapter_command_reserves_one_whole_argument

### R-TP897: One launch path

For container sessions, the supervisor inside the container uses this same launch path. Unwrapped agent launches and
legacy launch snapshots keep direct exec (no `bash -c`).

enforced_by: review

### R-XQKAZ: Which Grok the host would run

The check applies to the selected agent type (R-1HHAJ). A wrapper or a command declaring that type is the user's
responsibility. Running either just to find the version could start the user's program.

Restart runs login startup twice. It checks through a login shell before stopping the old agent, capturing the version
check's output on its own isolated channel once startup finishes so neither shell startup nor background jobs it starts
can mix output into it. There, shell startup has its own time limit and its output does not count; the version check's
limits start once startup is over. Startup files can set a different `PATH` in a terminal, and the installed executable
can change between checks. So the launch shim checks the program it would exec with the actual launch `PATH` in the
session's terminal. A failure there is a launch error (R-HWJTJ), even if the earlier check passed and Restart already
stopped the old agent.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::grok_version_checks_only_unwrapped_structured_launches,
test:crates/farhelm-supervisor/src/launch.rs::grok_version_preflight_separates_shell_startup_from_the_program,
test:crates/farhelm-supervisor/src/launch.rs::grok_version_setup_failure_names_the_directory,
test:crates/farhelm-supervisor/src/launch.rs::grok_restart_refusals_name_what_was_slow,
test:crates/farhelm-supervisor/src/bounded_command.rs::a_marked_run_keeps_what_follows_the_marker,
test:crates/farhelm-supervisor/src/launch.rs::grok_version_gates_exec_in_the_launch_directory,
test:crates/farhelm-supervisor/src/launch.rs::grok_version_uses_the_active_release_only, review

### R-MV2N4: The shim enters the working directory

The supervisor's shared agent-launch builder writes the intended working directory into the launch spec. A failed chdir
prevents the agent from executing and writes the ordinary launch-failure sentinel naming the directory. Entry is
separate from exec, so an absent or non-executable agent is reported as a program failure rather than a directory
problem.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::exec_launch_spec_names_a_directory_only_when_entry_fails,
test:crates/farhelm-supervisor/src/launch.rs::agent_command_sets_pwd_after_launch_environment

### R-FKDN3: Why the shim enters the directory

Starting the terminal in the directory is not enough on its own, so the shim enters it after the login shell has run.

Why: login-shell startup files may cd elsewhere.

enforced_by: test:crates/farhelm/tests/e2e/terminal_tabs.rs::agent_restores_session_directory_but_tab_keeps_startup_cd,
review

### R-KEMQY: Terminal tab startup

Tabs run `internal tab-shell` inside their existing scope: through the app's forwarder in the Mac app's version layout
(which claims the version it starts; `SHARED/mac-bundle-layout.md`), and through the supervisor's own program elsewhere.
A failed tab entry reaches the existing dead-before-open refusal with its last output.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::tab_window_command_enters_directory_before_login_shell,
test:crates/farhelm/tests/e2e/terminal_tabs.rs::a_tab_refuses_a_directory_it_cannot_enter,
test:crates/farhelm/tests/version_lock_forwarder.rs::a_tab_started_through_the_forwarder_hands_a_clean_shell_its_folder,
test:crates/farhelm-supervisor/src/service/core.rs::a_tab_starts_its_helper_through_the_forwarder_in_the_layout

### R-VAG3E: Tabs and agents differ on the folder

This keeps tab startup inside containment.

enforced_by: test:crates/farhelm/tests/e2e/terminal_tabs.rs::agent_restores_session_directory_but_tab_keeps_startup_cd

### R-R2YMX: The shim writes the launch's profile

`LaunchSpec.profile` is an optional, harness-neutral payload (the home's environment variable, its fallback under
`HOME`, a file name, the contents and an optional home probe); a spec without it, including every spec an older
supervisor wrote, writes nothing. The file name must be one plain path component starting with `farhelm-`, whatever the
harness, so the shim never writes over a file in the user's home that is not Farhelm's; a name without the prefix
refuses the launch. With a home probe, the home is the one it reports, and a probe without an answer refuses the launch
(R-JNRYZ). Only a profile without a probe takes its home from the login shell: that variable when set and nonempty,
relative to the working directory when relative, else the fallback under an absolute `HOME`. Before writing the file the
shim records its path in the launch's profile record (R-1C96D), so a later cleanup can find it; a launch whose record
cannot be written is refused too. The file is written `0600` beside its destination and renamed over it, a missing home
is created `0700`, and anything at the destination that is not a regular file is refused rather than replaced or
followed. Codex's use of it is R-T7RS3.

Why the shim and not the supervisor: only the session's login shell, and the agent's command run from it, know the home
the agent will read (R-06JRG), and a home that is not UTF-8 would have to be converted lossily into somewhere the agent
never looks (R-039HR).

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::profile_path_follows_the_agents_own_home_resolution,
test:crates/farhelm-supervisor/src/launch.rs::publishing_a_profile_writes_only_its_own_regular_file,
test:crates/farhelm-supervisor/src/launch.rs::the_shim_writes_the_profile_before_exec_and_refuses_an_unusable_home,
test:crates/farhelm-supervisor/src/launch.rs::a_spec_without_a_profile_round_trips_through_older_readers,
test:crates/farhelm-supervisor/src/launch.rs::the_shim_writes_the_profile_where_the_probe_says_or_refuses_the_launch

### R-JNRYZ: The shim asks the agent for its home

A profile's optional home probe is plain data: an argv, one request line and a JSON pointer naming the home in a
response line, plus the agent's name and the integration's advice for the refusal a probe without an answer leaves. The
supervisor composes the argv from the launch's own command, so the probe runs the same program behind the same wrapper
the session will; the shim runs whatever argv it is given. A profile without a probe (such as a Codex command launch, or
a spec written by a development build of the profile change) resolves the home from the login shell alone.

The shim runs the probe after the trust edit and right before the profile write, with the agent's environment contract
(PATH, session markers, the spec's extra environment, `PWD`) but without the session token and supervisor socket: the
probe is not the agent and authorizes nothing. It writes the request line and a newline to the probe's stdin and keeps
stdin open until a stdout line answers, then closes it. It captures a bounded prefix of stderr and drains the rest so a
noisy wrapper can still answer. It reads at most 64 KiB of stdout before the answer, and gives it 30 seconds to answer
(a wrapper may start a container or fetch Codex first); at the deadline or past the stdout cap it kills the probe's
process group. An answered probe gets up to 2 seconds more (never past the 30) to exit at the end of its input, and its
process group is then killed whether or not it did. The group of a probe that exits without an answer is killed right
after the probe is reaped (R-AZJV7). So nothing in its process group outlives the probe, except a process of another
user that Farhelm may not signal, such as `sudo`; the launch waits at most 2 more seconds for that one. The answer is
the first stdout line that parses as JSON, carries the request's `id` when the request has one, and holds a nonempty
absolute path at the pointer. With an answer the exit status is ignored. A relative or empty path, other output, a probe
that cannot be started, a timeout and a flood are no answer. The probe is not given the terminal, so a wrapper that asks
for input there gets none; one that can't go on without it leaves the probe without an answer.

With no answer, the shim refuses the launch through the sentinel before it records or writes anything, so no profile and
no profile record are left behind. The sentinel's text is the error the session shows. Each refusal gives the reason,
any observed exit status and bounded control-escaped stderr, never stdout.

When starting the probe fails with `NotFound` or `PermissionDenied`, the error names its program (Bash for a wrapped
launch) and says what to check. When the probe exits 126 or 127, the error says that a command probably could not be run
(126) or found (127). A wrapper or script can itself exit with either code. The error says to check that any wrapper
prefix runs the agent and passes all its arguments through, that the agent is installed and on `PATH`, and that any
runtime it needs is installed. Neither case mentions the configuration folder or gives the probe's advice.

Every other refusal says that Farhelm could not ask the agent where its configuration folder is and did not start the
session's agent, then gives the probe's advice (Codex's names `app-server`, says that a wrapper can't ask for input in
the terminal here, and points to a custom command that has to set permissions and effort itself).

With an answer, the home is used as reported: a write there that fails refuses the launch like any other unwritable home
(R-R2YMX). The shim never falls back to the login shell's home for a profile with a probe. Codex's use of it is R-T7RS3.

Why: an agent's command can change its home after the login shell (a wrapper prefix, a wrapper program on `PATH`), and
an agent that ignores a profile it cannot find makes a file in the wrong home a silent loss. Running the command itself
is the only way to see the home it will use; the bounds keep a wrapper that cannot answer from holding up the launch or,
as far as Farhelm may signal it, outliving it. A probe without an answer leaves the home unknown, and the login shell's
home is right only when the command does not move it, which is what the shim cannot tell; writing there would start the
session silently without its settings exactly when they matter, so the launch fails visibly instead (the maintainer's
call, `spec-lore/HISTORY.md`). Stdin stays open until the answer because a server may take the end of its input as a
request to shut down and race that against its reply: Codex 0.177.4's app server exited without answering in 7 of 25
measured runs when stdin closed right after the request, and answered every time when it stayed open.

enforced_by: test:crates/farhelm-supervisor/src/bounded_command.rs::an_exit_without_an_answer_leaves_no_descendant,
test:crates/farhelm-supervisor/src/service/core.rs::codex_profiles_carry_a_home_probe_of_the_launchs_own_program,
test:crates/farhelm-supervisor/src/launch.rs::a_home_probe_sends_one_request_and_reads_its_answer,
test:crates/farhelm-supervisor/src/launch.rs::a_home_probe_follows_a_wrapper_that_moves_the_home,
test:crates/farhelm-supervisor/src/launch.rs::a_home_probe_without_a_usable_answer_says_why,
test:crates/farhelm-supervisor/src/launch.rs::home_probe_start_errors_name_the_program,
test:crates/farhelm-supervisor/src/launch.rs::home_probe_126_and_127_point_to_the_command_chain,
test:crates/farhelm-supervisor/src/launch.rs::a_hung_home_probe_times_out_and_leaves_nothing_running,
test:crates/farhelm-supervisor/src/launch.rs::the_shim_writes_the_profile_where_the_probe_says_or_refuses_the_launch,
test:crates/farhelm-supervisor/src/launch.rs::a_profile_home_probe_round_trips_and_defaults_to_none,
test:crates/farhelm-supervisor/src/launch.rs::a_home_probe_answers_a_program_that_needs_its_stdin_open,
test:crates/farhelm-supervisor/src/bounded_command.rs::stdin_stays_open_until_the_answer_and_closes_after_it,
test:crates/farhelm-supervisor/src/bounded_command.rs::an_answer_ends_the_run_however_the_program_carries_on,
test:crates/farhelm-supervisor/src/bounded_command.rs::an_unanswered_run_reports_how_it_ended,
test:crates/farhelm-supervisor/src/bounded_command.rs::a_leader_the_kill_cannot_reach_does_not_hold_the_run,
test:crates/farhelm/tests/e2e/structured_launches.rs::a_wrapper_prefix_that_moves_codex_home_gets_the_profile_there,
test:crates/farhelm/tests/e2e/structured_launches.rs::a_codex_that_cannot_be_asked_fails_to_start_and_says_why

### R-1C96D: Profile records

The record holds the absolute path the shim wrote (R-R2YMX). A failed create's or relaunch's unwind, a retaken create
and a Delete that races a relaunch unlink their own launch's file; a published Restart or in-place Replace unlinks every
earlier generation's; Delete unlinks every generation's. A failed create's unwind unlinks only once its terminal or
agent host is confirmed ended and its process cleanup is confirmed (its host record needs only the first), and a failed
relaunch's only once its process tree is confirmed swept: a launch whose end or cleanup could not be confirmed may still
be running its agent, so the profile and its record stay for the kept session's Restart, in-place Replace or Delete. A
create that lost to Delete has no session left, so there they stay behind. Only a regular file whose name starts with
`farhelm-` is unlinked: a symlink or anything else now at the path, or a record naming another file, is left alone with
a warning, and its record goes. A file that fails to unlink keeps its record for a later attempt, except on Delete,
which removes the record regardless because nothing comes back after it. Settling a failed launch leaves the record
alone, since the session can still be restarted or deleted. The startup sweep keeps every record, so a supervisor crash
before one of these moments only postpones the unlink to the session's next Restart, in-place Replace or Delete; nothing
sweeps the agent's home at startup (R-7NVTN), so a file whose record or session row is gone stays behind (R-T7RS3).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_failed_confirmation_with_an_unconfirmed_scope_keeps_its_session_until_its_delete,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_create_lost_to_a_delete_names_the_scope_it_could_not_confirm,
test:crates/farhelm-supervisor/src/service/launch_artifacts.rs::profile_records_survive_the_sweep_and_go_with_their_file,
test:crates/farhelm-supervisor/src/service/core/tests/replace.rs::replace_keeps_the_session_and_its_running_tab,
test:crates/farhelm-supervisor/src/service/core/tests/replace.rs::undo_restores_a_restartable_agent_past_the_failed_launch,
test:crates/farhelm-supervisor/src/service/core/tests/replace_failures.rs::replacement_survives_a_supervisor_crash,
test:crates/farhelm-supervisor/src/service/core/host_restart.rs::failed_relaunch_keeps_its_record_when_its_scope_cannot_be_confirmed,
test:crates/farhelm-supervisor/src/service/launch_artifacts.rs::launch_file_names_round_trip_through_the_parser,
test:crates/farhelm-supervisor/src/launch.rs::removing_a_recorded_profile_touches_only_a_regular_file,
test:crates/farhelm/tests/e2e/structured_launches.rs::a_codex_launch_carries_its_overrides_in_a_per_session_profile

### R-74159: Preparation runs in the session's terminal

A directly integrated agent's session has no terminal: preparation runs in the same shim, behind the protocol pre-step
(R-HRGEV), non-interactively (R-20EX4).

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::d1_fake_git_hook_agent_run_in_order_with_exact_argv,
test:crates/farhelm/tests/e2e/direct_agents.rs::login_shell_noise_never_reaches_the_agent_protocol

### R-R3VHH: Durable preparation state

Preparation has durable claim, progress and Ready state. The parent-directory durability barrier precedes launch
publication; once publication may have started, missing or ambiguous evidence refuses automatic repetition.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::d4_killed_shim_never_repeats_the_hook_or_spawns_the_agent,
test:crates/farhelm-supervisor/src/launch.rs::d3_clone_started_restart_is_refused_without_rerunning_anything,
test:crates/farhelm-supervisor/src/service/core.rs::preparation_parent_fsync_failure_retains_checkout_without_launch

### R-VX57K: Who may recover an unstarted preparation

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::fresh_checkout_pending_boundaries_recover_original_snapshot, review

### R-FRD6K: A Ready restart

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::d3_ready_restart_skips_clone_and_hook,
test:crates/farhelm-supervisor/src/launch.rs::d3_replaced_directory_fails_the_identity_check

### R-JQ4AM: The wrapper is not the agent

enforced_by: review

### R-CHXEX: The last screen and the exit code

R-7BF1B makes a stopped or exited session's terminal stay viewable while its host is up. Beyond it: the exit code comes
from the terminal host's exit record.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_host_terminals_status_follows_its_runtime_and_records_the_exit_code,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::exited_agent_leaves_a_viewable_terminal,
test:crates/farhelm/tests/e2e/host_restarts.rs::an_exit_while_no_supervisor_was_attached_is_recorded_with_its_code

### R-HWJTJ: The shim sentinel

Beyond R-158VX (when a session shows Error or Exited): exec failure and ran-and-died cannot be told apart by exit code
alone (a missing command yields 127 and a non-executable file 126, both indistinguishable from a program exiting with
that code), so classification does not rely on exit codes. The shell execs `farhelm internal launch`, a shim that always
exists, which resolves and execs the session's invocation and, on exec failure, writes a sentinel with the errno detail
to a per-launch status file before exiting. The status file is named by session and launch generation, so a sentinel
left by a failed earlier launch can never describe a later relaunch. The supervisor classifies a launch as **error** on
that sentinel; the one launch classified so without a sentinel is R-J7NRA's. An Error kept from a failed create
(R-A2RY0, R-T6ZVQ) records the create's failure and classifies nothing.

Why: exit codes 126 and 127 are indistinguishable from a program exiting with that code, and a sentinel written by the
shell itself would never run for zsh users.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::exec_launch_spec_writes_a_durable_sentinel_on_exec_failure,
test:crates/farhelm/tests/e2e/launch_sentinel_error_status.rs::exec_that_succeeds_and_exits_126_or_127_is_exited_never_error,
test:crates/farhelm/tests/e2e/restart_under_concurrency.rs::a_stale_generation_zero_sentinel_cannot_taint_generation_one

### R-7W50T: The waypoint names the failed step

`farhelm internal launch-wrapped` creates an empty generation-named `.waypoint` file without following symlinks, then
execs the scope wrapper with the ordinary shim command appended. No waypoint means the login shell exited before
Farhelm's command; a waypoint means the systemd scope wrapper exited before starting the agent. The error names that
step and includes the terminal's exit code when known. Older specs: R-1MYE3.

enforced_by:
test:crates/farhelm-supervisor/src/launch.rs::wrapped_launch_marks_shell_handoff_then_execs_exact_wrapper_argv,
test:crates/farhelm-supervisor/src/launch.rs::wrapped_launch_refuses_waypoint_symlinks,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::a_failed_scope_wrapper_classifies_as_error_rather_than_a_plain_exit

### R-ABQ2M: A pending Stop and launch inference

Beyond R-20VZQ (while a stop is pending, a dead terminal alone never becomes a launch error): the exclusion covers every
terminal-based inference, including checkout preparation, in observation, reload and an ended-agent Stop. Direct and
inferred failures stay distinguishable through the outcome transition and the temporary error cache: the store's
transaction and the cache's read-side outcome check both reject an inference when Stop was recorded during an earlier
asynchronous evidence read. A shim failure report still supplies direct evidence while the stop is pending; once an
annotated exit commits, it keeps its annotation.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::pending_stop_observation_ignores_inferred_startup_failures,
test:crates/farhelm-supervisor/src/service/core.rs::pending_stop_preserves_direct_shim_failure_in_every_classifier,
test:crates/farhelm-supervisor/src/service/core.rs::pending_stop_ended_agent_branch_keeps_startup_annotation

### R-V9P78: Which stop annotation

Beyond R-ZKTPS (the two wordings and when each applies): each stop-annotating transition carries whether the launch spec
was still unconsumed after the terminal ended. An inconclusive spec read uses "stopped by user", and the first committed
annotation wins.

enforced_by:
test:crates/farhelm-supervisor/src/service/launch_artifacts.rs::stopped_startup_wording_requires_a_readable_spec,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::stopping_during_login_shell_startup_keeps_the_stop_annotation,
test:crates/farhelm/tests/e2e/boot_id_durable_outcome.rs::a_list_polling_through_a_stop_never_erases_the_annotation

### R-VJNMX: The annotation on the wire

Older clients keep their ordinary exited icon in compact mode.

enforced_by: review

### R-FXNS8: The spawn credential

The socket path variable is `FARHELM_SUPERVISOR_SOCK`.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::agent_command_injects_the_spawn_contract,
test:crates/farhelm-supervisor/src/service/core.rs::a_tab_environment_carries_the_complete_spawn_contract,
test:crates/farhelm-supervisor/src/service/connection.rs::an_authenticated_spawn_hello_with_the_wrong_token_is_unauthorized

### R-EMBB6: The launch environment is a cross-version surface

The environment a launch sets is part of what running sessions hold across versions (`SHARED/running-sessions.md`):
`FARHELM_SUPERVISOR_SOCK`, `FARHELM_SESSION_ID`, `FARHELM_SESSION_TOKEN`; the reporter variables
(`FARHELM_GOOSE_REPORTER_EXE`, `FARHELM_GOOSE_REPORTER_ENABLED`, `FARHELM_GOOSE_INSTRUCTIONS`,
`FARHELM_GOOSE_EXTRA_INSTRUCTIONS`, `FARHELM_PI_REPORTER_EXE`, `FARHELM_OMP_REPORTER_EXE`); the process markers
(`FARHELM_AGENT_ID`, `FARHELM_TAB_ID`) that a restarted supervisor uses to decide what stopping, restarting, deleting or
closing a tab cleans up; and the directory holding `farhelm` that a launch puts first on the session's PATH. Names,
accepted values and meanings all count, and so does any `FARHELM_*` variable a launch sets later.

enforced_by: review

### R-3SVDF: Not a user contract

Beyond R-XX7N9 (the user contract is the session id and the per-session credential): the spawn credential's variables
(R-FXNS8), like the rest of what a session holds, stay meaningful to newer Farhelm binaries, and the launch-environment
compatibility of R-EMBB6 binds Farhelm's own binaries to each other. It does not turn the other variables into a
contract for users.

enforced_by: review

### R-ANBTV: Reporter controls ride in the launch spec

The Goose reporter's current-launch controls (enablement, executable, instructions), like Pi's and OMP's reporter
executable, are carried in the launch spec's environment (`LaunchSpec.env`). The shim sets that environment on the agent
process alone, not on the login shell or other processes. A legacy session (one whose stored launch predates
`LaunchSpec.env`) still receives them as an `env NAME=value` prefix on its argv.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::a_launchs_own_environment_reaches_only_the_agent_and_wins,
test:crates/farhelm-supervisor/src/service/core.rs::goose_injection_is_exact_for_fresh_and_resumed_launches, review

### R-ZVWEX: Managed launch credentials on every spawn

This holds for supervisors from protocol 85 on, for each credential the file format they read carries (R-WPGZ2).

For Codex (Farhelm), refuse a managed Codex endpoint even without a bearer. Restart checks before stopping the old agent
and uses the same snapshot for the spawn (R-SQYV8). Strip any inherited `FARHELM_CODEX_ENDPOINT_TOKEN` from the child
environment. A Claude endpoint or GitHub token alone does not prevent launch.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::codex_direct_refuses_a_managed_endpoint_before_stopping,
review

### R-SQYV8: One credentials snapshot per spawn

enforced_by: test:crates/farhelm-common/src/recipe_credentials.rs::codex_endpoint_and_token_are_one_snapshot

### R-FXQYA: A missing or malformed credentials file

enforced_by: test:crates/farhelm-common/src/recipe_credentials.rs::unreadable_recipe_credentials_report_the_os_error,
test:crates/farhelm-common/src/recipe_credentials.rs::malformed_recipe_credentials_do_not_leak_the_file, review

### R-BCPHA: BROWSER for the agent

R-PN7QM makes an inherited or shell-startup BROWSER win, including an empty one, and gives checkout preparation none.
Beyond it: the shim adds the forwarding value only in final agent assembly, after login-shell startup; git and the
post-clone command use the common child assembly and get no fallback.

enforced_by:
test:crates/farhelm-supervisor/src/launch.rs::browser_forwarding_preserves_agent_environment_and_excludes_preparation

### R-KG8T1: BROWSER for tabs

Beyond R-PN7QM: tabs pass BROWSER in their host child's environment without a PATH change; explicit launch seams and the
supervisor's inherited BROWSER win, then shell startup can override it.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::browser_forwarding_is_remote_only_and_preserves_tab_environment

### R-RRG5H: Unusable executable paths

R-BYMTZ omits such a path with a diagnostic. Relative paths are rejected too. The local supervisor log gives the
control-escaped executable path and identifies the constraint or character that caused rejection.

Why: common BROWSER readers split on colon and whitespace; Python also removes shell quotes and backslashes, and
xdg-open's word expansion and printf interpret glob characters and backslashes.

enforced_by:
test:crates/farhelm-supervisor/src/launch.rs::browser_forwarding_uses_a_literal_absolute_executable_or_omits_it
