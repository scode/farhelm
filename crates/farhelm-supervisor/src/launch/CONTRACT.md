+++
summary = "Starting a session's program: $SHELL -l -i -c, the exec shim and its preparation states (clone, hook, agent), launch specs/sentinels/waypoints, launch-failure classification, session environment and secrets delivery."
depends = ["crates/farhelm-proto","crates/farhelm-proto/src/launch","crates/farhelm-supervisor/src/agent_kind","crates/farhelm-supervisor/src/checkouts","crates/farhelm-supervisor/src/procs","crates/farhelm-supervisor/src/service","crates/farhelm-supervisor/src/store"]
implements = ["session-creation","launcher-flow","sessions-lifecycle","checkouts","environments-sandbox-sessions","environments-containers","environments-credentials","agent-cli-core","sessions-restart","harness-goose","harness-pi","harness-omp","open-url-and-tunnels","terminal-core","session-status-row"]

[[owns]]
path = "crates/farhelm-supervisor/src/github_token.rs"
tag = "move"
reason = "GitHub token into the child env via the host's stdin spec only; to src/launch/"

[[owns]]
path = "crates/farhelm-supervisor/src/launch.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/farhelm-supervisor/src/recipe_credentials.rs"
tag = "move"
reason = "one credential snapshot per spawn into the child env; to src/launch/"

[[owns]]
path = "crates/farhelm-supervisor/src/service/launch_artifacts.rs"
tag = "move"
reason = "generation-scoped launch specs, failure sentinels, waypoints; to src/launch/ once it no longer needs super::core::Supervisor"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "about 32 consumer rules (launch command, preparation, error classification, the cross-version session environment, BROWSER); splitting needs a module redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "share"
reason = "many one-line consumer rules whose details are short or only their enforcers; the summary runs above 26%"

[[allowance]]
file = "INTERNALS.md"
kind = "share"
reason = "many one-line rules (command-text filling, spec file lifetime) whose details are short; the summary runs above 28%"
+++

# Starting a session's program

What the rest of the supervisor, the agent hooks and newer Farhelm binaries may rely on about how a session's program is
started: the shell it runs under, the launch shim, how a failed start is told apart from a program that ran and exited,
the environment a launch hands the agent, and checkout preparation in the session's own terminal. The shim is
`farhelm internal launch`, run by the login shell; the launch spec is the private per-launch file it reads.

## Summary

**The launch command**

- R-ZBF29: Each launch runs `$SHELL -l -i -c 'exec farhelm internal launch ...'` inside the PTY, with the shim doing the
  final exec of the session's invocation.
- R-0FF8E: The `-i` flag is load-bearing: it makes the sourced rc files match an SSH-and-type session in zsh and bash.
- R-HV366: When `$SHELL` is unset, the supervisor falls back to the passwd database's shell, then to /bin/sh.
- R-6G6MQ: Command, resume and wrapper text run under non-login, non-interactive `bash -c` after the shim restores PATH,
  markers and the working directory; rc files are not read again and ordinary aliases and unexported functions are not
  inherited.
- R-V1J5W: That Bash still honors an inherited `BASH_ENV` and exported Bash functions; Farhelm does not suppress them.
- R-9GVWJ: Only `LaunchSpec.argv` gets `["bash", "-c", line]`; a missing program inside the line is an ordinary Bash
  exit (usually 127), with no exit-code classification.
- R-TP897: The shim runs that Bash vector in the session's environment, container sessions use the same path, and
  unwrapped agent launches and legacy snapshots keep direct exec.

**Working directory and terminal tabs**

- R-MV2N4: The shim enters the launch spec's working directory and sets `PWD` before exec, after checkout preparation; a
  failed chdir stops the launch with a sentinel naming the directory.
- R-FKDN3: The explicit entry exists because login-shell startup may cd elsewhere; older specs without the field keep
  their inherited directory.
- R-KEMQY: Terminal tabs run `internal tab-shell` in their scope, which enters the folder and strips the agent markers,
  `TMUX` and `TMUX_PANE` before execing the login shell.
- R-VAG3E: A tab shell keeps its own startup-file cd, while agent startup restores the session folder after those files
  run.

**Checkout preparation**

- R-74159: The shim runs clone, the frozen optional hook and the real agent invocation in the session's existing
  terminal.
- R-R3VHH: Preparation state is durable; a directory durability barrier precedes launch publication, and ambiguous
  evidence afterwards refuses automatic repetition.
- R-VX57K: Only the original pending create may recover an unstarted preparation.
- R-FRD6K: A Ready restart validates the recorded identity and skips clone and hook.
- R-JQ4AM: The session's agent kind and launch metadata stay the real agent's, not the preparation wrapper's.

**Telling a failed start from an exit**

- R-CHXEX: Beyond R-7BF1B (what an ended session's terminal shows), the exit code comes from the terminal host's exit
  record.
- R-HWJTJ: Launch errors are classified from a per-launch shim sentinel, never from exit codes; the one sentinel-less
  error is R-J7NRA's login shell or scope wrapper dying before the shim ran.
- R-7W50T: A scoped command first execs `farhelm internal launch-wrapped`, whose generation-named `.waypoint` lets the
  error name whether the shell or the scope wrapper failed.
- R-ABQ2M: A pending user Stop excludes every terminal-based launch inference; the shim's direct failure report still
  counts until an annotated exit commits.
- R-V9P78: A stop annotation reads "stopped before the agent finished starting" only when the spec was provably still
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
- R-ZVWEX: The supervisor injects Claude recipe credentials from its private state file on every spawn, terminal tabs
  and Restart included.
- R-SQYV8: The supervisor reads one agent-credentials snapshot per host-terminal agent or tab spawn; Restart uses the
  agent path.
- R-FXQYA: A missing credentials snapshot leaves the composed environment unchanged; a malformed one refuses the spawn
  with fixed diagnostics.

**BROWSER forwarding**

- R-BCPHA: Beyond R-PN7QM, the shim adds BROWSER only in final agent assembly after login-shell startup and never over
  an inherited one, even an empty one; git and the post-clone command get none.
- R-KG8T1: Tabs get BROWSER in their host child's environment without a PATH change; explicit launch seams and an
  inherited BROWSER win, then shell startup can override it.
- R-RRG5H: Beyond R-BYMTZ, the BROWSER generator rejects relative paths and paths with whitespace, colon, percent,
  quotes, backslash or glob characters, logging a generic reason without the path.

## Rules

### R-ZBF29: The launch command

Sessions launch through the user's shell as an interactive login shell inside the PTY: the window's command is
`$SHELL -l -i -c 'exec farhelm internal launch ...'`, and the shim does the final exec of the session's invocation
(R-HWJTJ). The shell is evaluated per launch.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::window_command_is_login_interactive_exec_shim,
test:crates/farhelm-supervisor/src/launch.rs::window_command_script_runs_nothing_before_the_exec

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

Other consumers keep the literal word vector. A missing Bash still produces the shim's exec sentinel (an **error**
classification, R-HWJTJ).

enforced_by:
test:crates/farhelm/tests/e2e/command_shell.rs::a_missing_command_program_exits_127_without_an_exec_failure_sentinel

### R-TP897: One launch path

For container sessions, the supervisor inside the container uses this same launch path. Unwrapped agent launches and
legacy launch snapshots keep direct exec (no `bash -c`).

enforced_by: review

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
test:crates/farhelm-supervisor/src/service/core.rs::a_supervisor_in_the_versioned_layout_hands_sessions_the_forwarder

### R-VAG3E: Tabs and agents differ on the folder

This keeps tab startup inside containment.

enforced_by: test:crates/farhelm/tests/e2e/terminal_tabs.rs::agent_restores_session_directory_but_tab_keeps_startup_cd

### R-74159: Preparation runs in the session's terminal

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::d1_fake_git_hook_agent_run_in_order_with_exact_argv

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

Beyond R-158VX (Error means the program handed to exec could not be started): exec failure and ran-and-died cannot be
told apart by exit code alone (a missing command yields 127 and a non-executable file 126, both indistinguishable from a
program exiting with that code), so classification does not rely on exit codes. The shell execs
`farhelm internal launch`, a shim that always exists, which resolves and execs the session's invocation and, on exec
failure, writes a sentinel with the errno detail to a per-launch status file before exiting. The status file is named by
session and launch generation, so a sentinel left by a failed earlier launch can never describe a later relaunch. The
supervisor classifies **error** on that sentinel; the one launch error without a sentinel is R-J7NRA's.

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

### R-ZVWEX: Claude recipe credentials on every spawn

This holds for supervisors from protocol 85 on.

enforced_by: review

### R-SQYV8: One credentials snapshot per spawn

enforced_by: test:crates/farhelm-supervisor/src/recipe_credentials.rs::codex_endpoint_and_token_are_one_snapshot

### R-FXQYA: A missing or malformed credentials file

enforced_by:
test:crates/farhelm-supervisor/src/recipe_credentials.rs::malformed_recipe_credentials_do_not_leak_the_file, review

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

R-BYMTZ omits such a path with a diagnostic. Beyond it: relative paths are rejected too, and the logged reason is
generic and does not expose the path.

Why: common BROWSER readers split on colon and whitespace; Python also removes shell quotes and backslashes, and
xdg-open's word expansion and printf interpret glob characters and backslashes.

enforced_by:
test:crates/farhelm-supervisor/src/launch.rs::browser_forwarding_uses_a_literal_absolute_executable_or_omits_it
