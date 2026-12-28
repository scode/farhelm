+++
kind = "area"
scope = "Session-wide process ownership and reaping on restart/stop/delete: systemd scopes, machine-wide sweep, macOS limits, SIGHUP-ignoring programs, Podman containers in scopes, unconfirmed cleanup fails visibly, shared per-user programs"
+++

# Process cleanup

This part is what Restart, Stop, Replace, Delete and closing a terminal tab promise about the processes a session
started: what is reaped, what may survive, and when an operation must fail rather than claim it cleaned up. Which
operations exist and when they ask first are in the session lifecycle and destructive-consent parts; a terminal tab's
own containment is in the terminal-tabs part. This part also holds what Restart and opening a tab do when the working
directory has vanished (R-2S528).

## Summary

**What cleanup covers**

- R-6EZDQ: Process-tree ownership is session-wide: Restart reaps leftover descendants before relaunching, and Stop and
  Delete reap the agent's processes, all within the containment limits of this part (exceptions in detail).
- R-KSHJ6: An agent exiting on its own does not trigger a hunt for daemonized survivors; the session's next Restart or
  its teardown does.
- R-QVMJE: Cleanup targets ordinary agent descendants, including accidentally daemonized ones, not same-account
  processes deliberately escaping it.
- R-690V3: Session teardown covers ordinary agent descendants, background servers included (limits in detail).
- R-TC54G: Teardown need not reach shell-startup services, programs that left the session's groups, tmux jobs moved out,
  unscoped detached descendants whose environment cannot be read, unscoped programs of other users that the host hides,
  or, without a scope, some Farhelm supervisors started from inside the session (list in detail).
- R-91B8Y: Whatever tears down an agent or a tab as the user sees it, by any button or flow, ends the programs that
  agent or tab started first, within the same limits. Explain in the help for opening a tab that exiting its shell can
  end even detached jobs.
- R-2S528: If the working directory vanished since creation, Restart and opening a tab fail with an error naming it; the
  session remains and Delete still works.

**Scoped launches (Linux)**

- R-CEY1Z: On Linux, every session launch, Restart and terminal tab runs in its own systemd scope, with no fallback.
  Where supported, request `OOMPolicy=continue` independently of other scope options so systemd leaves survivors alone
  after a memory kill. Lack of that option does not prevent launch. Linux can still kill the agent or the entire group.
  When Farhelm's check finds no usable user manager, the action is refused visibly, with nothing started and nothing
  stopped; a manager that fails after that check, or a `systemd-run` that has disappeared, can still leave a session
  stopped or showing the error, or a new tab closing by itself (detail).
- R-YQ043: For a launch or tab in a systemd scope, cleanup trusts the scope instead of scanning every process; a program
  that moved itself out of the scope, or carries the session's marker without ever having been in it, survives.
- R-V41AF: The machine-wide sweep is omitted only when every listed containment condition holds; Delete with incomplete
  tab discovery, or any doubt, keeps it (conditions and a tmux-era gap in detail).
- R-WYGMZ: Jobs a user-run tmux moves outside the session's scopes may survive Stop, Restart, Replace, Delete or tab
  close; the tmux server inside the scope still ends.

**Unscoped launches (macOS, and Linux sessions from earlier releases)**

- R-VWAAM: Without a scope, cleanup covers only processes still descended from the session's terminal (for a directly
  integrated agent, its agent host's child) or whose environment marker Farhelm can still read.
- R-EWWP0: On unscoped launches and tabs, a detached process that hides or overwrites its environment survives Stop and
  Delete (examples in detail).
- R-3MGAF: Without a cgroup, a create retried after a supervisor crash that also lost the terminal may launch again
  while the first attempt's detached processes run on.
- R-MMTRR: The limits of unscoped launches and tabs are accepted limits, not defects to engineer around.
- R-CWRRM: Detached services started by shell initialization before the agent launches are outside the agent's cleanup
  guarantee.

**Ignored hangups**

- R-MP3CE: Farhelm adds no significant complexity for programs that ignore SIGHUP when their terminal host is killed
  with SIGKILL; only cheap sanity checks.
- R-SB991: An agent that ignored the hangup is reaped with what it started by Stop, Restart and Delete, even unscoped; a
  hangup-ignoring child of an agent that died is found only within the containment limits.
- R-M5PQW: Until Stop, Restart or Delete runs, such a session reads as ended and nothing watches for survivors; consent
  given for an ended agent covers reaping them.

**Podman containers**

- R-WTDKM: On Linux with systemd scopes, cleanup first asks Podman to stop containers whose main monitor belongs to a
  scope being cleaned (scope coverage per operation in detail).
- R-S3YVB: Farhelm leaves container removal to Podman: `--rm` containers are removed (accepted gap in detail), other
  stopped containers are kept, including on Delete.
- R-13V78: Farhelm ends a `podman exec` session's processes without stopping the container it joined; an exec without a
  terminal can keep running inside it.
- R-A55V1: Docker, `sudo podman`, the macOS Podman machine and unscoped launches get no container cleanup, and a pod's
  infra container can be left behind.

**Unconfirmed cleanup**

- R-A2RY0: An operation whose cleanup Farhelm cannot confirm fails visibly: Restart does not relaunch, a create keeps
  its session so Delete can retry, and Stop, Delete and tab close say so (exceptions in detail).
- R-TMNM3: Cleanup counts as confirmed only under every mechanism used: a scoped launch or tab needs its scope confirmed
  gone even if the sweep found nothing, and an unexaminable process counts as unconfirmed (accepted gaps in detail: some
  sessions from earlier releases).
- R-M2CHK: Processes Farhelm has no way to identify from an unscoped launch or tab do not make an operation fail.
- R-WJ1HG: If Podman cannot confirm a container stopped, process cleanup decides. Stop, Restart and tab close notify the
  session. Delete warns in its reply, and a failed one also notifies the session, unless it destroys the environment.

**Shared per-user programs**

- R-XEDC6: A per-user shared program (the user's tmux server, an ssh ControlMaster) belongs to whichever agent or tab
  started it first and ends with it, along with all later work in it (limits in detail). Session and tab help explains
  that this can end work added to that tmux server from another login (R-WYGMZ).
- R-XV11R: On scoped hosts, tmux pane jobs moved out of the session's scopes may survive; Farhelm does not try to tell
  its sessions' work in a shared server from the user's.

## Rules

### R-6EZDQ: Ownership is session-wide

Restart reaps leftover descendants before relaunching. Stop and Delete reap the agent's processes. Both hold within the
containment limits R-YQ043, R-WYGMZ, R-VWAAM, R-EWWP0, R-3MGAF and R-CWRRM, and pass over the supervisor running the
cleanup (R-TC54G).

Exceptions: coinciding rare faults and exactly timed crashes (R-XJFA6).

enforced_by: test:crates/farhelm/tests/e2e/restart_with_resume.rs::a_restart_reaps_a_daemon_left_by_a_self_exited_agent,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::stop_kills_the_whole_process_tree,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::delete_kills_the_whole_process_tree

### R-KSHJ6: No hunt when the agent exits on its own

enforced_by: test:crates/farhelm/tests/e2e/restart_with_resume.rs::a_restart_reaps_a_daemon_left_by_a_self_exited_agent,
review

### R-QVMJE: Ordinary descendants, not hostile ones

Agent descendants run with the user's own privileges by design, so a descendant determined to outlive its session can
always arrange to. The honest claim is that cleanup reaps what a normal program leaves behind.

Accepted gap: hostile same-account processes that deliberately escape cleanup are not covered.

enforced_by: review

### R-690V3: Teardown covers background servers

The limits are R-TC54G's and the containment limits of this part (R-MMTRR).

enforced_by: test:crates/farhelm/tests/e2e/session_lifecycle.rs::stop_kills_a_reparented_marked_daemon, review

### R-TC54G: What teardown need not reach

Outside the teardown guarantee:

- detached services started by shell initialization before the agent launches (R-CWRRM);
- under scope-only cleanup, programs that deliberately moved to a separate group or merely carry a session marker
  (R-YQ043);
- jobs a user-run tmux moves outside those groups, while its server inside the scope ends (R-WYGMZ);
- under unscoped cleanup, detached descendants whose environment cannot be read or has been overwritten (R-EWWP0);
- under unscoped cleanup on a Linux host that hides other users' processes, programs running as another user, such as
  `sudo`, and what they started (R-TMNM3);
- under unscoped cleanup, the Farhelm supervisor running the cleanup, even when a program of the session started it, and
  what is reachable only through it (R-SRER9); and any other supervisor the desktop app started from inside the session
  once that app has exited, since it carries no session marker (R-XRXV5).

enforced_by: review

### R-91B8Y: Any teardown ends what the agent or tab started first

Stop, Restart, Replace, Delete and tab close are examples: whatever tears down the agent or the tab as the user sees it,
whichever button or flow does it, ends the programs that agent or tab started first (R-XEDC6), within the cleanup limits
of this part. New terminal warns of a risk because some detached jobs can escape cleanup (R-TC54G).

enforced_by: test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::new_terminal_names_its_shortcut, review

### R-2S528: A vanished working directory

The operations that need the working directory (Restart, opening a terminal tab) fail with a clear error naming the
directory when it has vanished since creation. The session itself remains, and Delete still works.

enforced_by:
test:crates/farhelm/tests/e2e/restart_with_resume.rs::a_vanished_working_directory_refuses_the_restart_and_keeps_the_annotation,
test:crates/farhelm/tests/e2e/terminal_tabs.rs::opening_a_tab_after_the_working_directory_vanished_names_it,
test:crates/farhelm/tests/e2e/restart_with_resume.rs::a_missing_or_repointed_folder_refuses_the_restart_and_leaves_the_agent_alone,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_missing_folder_refuses_restart_and_keeps_chat_connected,
review

### R-CEY1Z: Linux sessions need a systemd user manager

A Linux host whose systemd user manager is missing, hung or broken is a broken host, like one with a full disk. A failed
check of the manager is never final: the next launch, Restart or tab open checks again. Restart checks before it stops
the running agent, and a tab open before it starts anything, even when an earlier check found the manager usable. A
manager that fails between that check and the new launch can still leave the session stopped, with the failure shown, or
a new tab closing by itself. A new session does not check a manager found usable earlier: one that has failed since is
noticed only when the scope cannot be made, so the session can be left showing that error.

Accepted gap: the repeated check asks the manager through `systemctl` and doesn't look again for `systemd-run`, which
starts the scopes. If `systemd-run` has disappeared since the supervisor first found the manager usable, the check
passes, and Restart stops the agent and can't start it again. New sessions and tabs fail there too until the program is
back in its place. After a supervisor restart they are refused up front. Why: a host that has lost part of systemd is a
broken host as well, and distributions ship both programs together.

Sessions and tabs that an earlier release started without a scope keep running under the limits of unscoped launches
until they are restarted or closed. macOS has no scopes and is not affected.

For new scopes Farhelm asks systemd to leave the other processes running if Linux kills one for lack of memory. Farhelm
checks support for `OOMPolicy=continue` separately from other options and omits it if unavailable. The check runs once,
with the check that finds the manager usable. If it fails or runs out of time, new scopes go without the option until
the supervisor restarts. This cannot save a process Linux kills, whether Linux picks one process or the whole group.

enforced_by: test:crates/farhelm-supervisor/src/scope.rs::session_and_tab_scopes_select_optional_settings_independently,
test:crates/farhelm-supervisor/src/scope.rs::oom_probe_needs_the_property_and_a_successful_exit,
test:crates/farhelm-supervisor/src/service/core/tests/user_manager.rs::a_terminal_agents_restart_is_refused_before_the_stop_without_a_user_manager,
test:crates/farhelm-supervisor/src/service/core/tests/user_manager.rs::a_direct_agents_restart_is_refused_before_the_stop_without_a_user_manager,
test:crates/farhelm-supervisor/src/service/core/tests/user_manager.rs::a_restart_of_a_session_whose_id_cannot_name_a_scope_is_refused,
test:crates/farhelm-supervisor/src/service/core/tests/user_manager.rs::a_restart_on_a_platform_without_scopes_needs_no_user_manager,
test:crates/farhelm-supervisor/src/service/core/tests/user_manager.rs::a_create_is_refused_with_nothing_left_without_a_user_manager,
test:crates/farhelm-supervisor/src/service/core/tests/user_manager.rs::the_manager_check_of_a_create_yields_to_a_replay_and_to_the_seal,
test:crates/farhelm-supervisor/src/service/core/tests/user_manager.rs::a_tab_is_refused_with_nothing_started_without_a_user_manager,
test:crates/farhelm-supervisor/src/service/core/tests/user_manager.rs::a_session_whose_id_cannot_name_a_scope_starts_nothing,
test:crates/farhelm-supervisor/src/service/core/tests/user_manager.rs::a_platform_without_scopes_starts_sessions_and_tabs_unscoped,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::an_unscoped_session_from_an_earlier_release_restarts_into_a_scope,
review

### R-YQ043: Scope-only cleanup and what it lets go

This trades the backstop of the machine-wide scan for cheaper cleanup; whether the scan is actually skipped follows
R-V41AF.

Accepted gaps: a program that moves itself into a separate group (for example with `systemd-run --user --scope`, which
migrates it into a sibling unit under the same user manager) survives, even when its environment marker remains. So does
a process that carries the session's environment marker without ever having been in the scope, such as a manually
started program or a daemon left from before markers existed. Containing a deliberate migration would need a delegation
boundary (a parent slice the supervisor owns, with the manager refusing migrations out of it); Farhelm does not build
one and does not promise it.

enforced_by:
test:crates/farhelm/tests/e2e/session_lifecycle.rs::a_scope_launched_stop_kills_through_the_cgroup_without_the_marker_sweep,
review

### R-V41AF: When the machine-wide sweep is omitted

Farhelm omits the machine-wide sweep (the marker scan and the parent-process walk) only when all of these hold:

- containment is established for every target;
- at least one named scope can be checked through a usable user manager;
- every named scope is observed live, then confirmed gone;
- no explicitly identified process (a validated root) remains alive afterwards. Farhelm checks only those roots'
  identities, not the process table, before deciding.

Delete also keeps the sweep when tab discovery is incomplete, including a session with no terminal. Unscoped or
uncertain containment, a scope failure, a surviving explicit process, and a scope already gone (or not confirmed) before
cleanup all keep the full sweep too.

Accepted gap: a session that an earlier release's Restart moved out of an old tmux terminal, and whose agent terminal
has run since, counts as listing its tabs completely. An unscoped program from its old tabs (one the update that ended
the old terminals could not attribute to a tab, or one still running in an old private tmux server that was never ended,
R-GYJQN) is not looked for when that session's Delete confirms cleanup through scopes alone; a scoped one is still found
through the tab units (R-QTPAC).

enforced_by:
test:crates/farhelm-supervisor/src/service/sweep.rs::complete_confirmed_scopes_never_invoke_the_portable_sweep,
test:crates/farhelm-supervisor/src/service/sweep.rs::an_already_gone_scope_keeps_the_portable_sweep,
test:crates/farhelm-supervisor/src/service/sweep.rs::a_surviving_explicit_root_invokes_the_portable_sweep,
test:crates/farhelm-supervisor/src/service/sweep.rs::unscoped_targets_keep_the_sweep_when_the_manager_is_usable,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_later_host_generation_keeps_tab_discovery_complete,
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_without_a_terminal_sweeps_former_unscoped_tab_jobs

### R-WYGMZ: tmux jobs outside the scope

A stock systemd-linked tmux moves its pane jobs into sibling `tmux-spawn-*.scope` units, which is why they can leave the
session's scope. Their surviving is accepted as the intent of running them under tmux. Cleanup does not inspect scopes
for tmux membership or keep the sweep because of it. This is why the warning in R-XEDC6 describes what can end rather
than promising that every pane job will stop.

enforced_by:
test:crates/farhelm/tests/e2e/session_lifecycle.rs::a_scoped_stop_leaves_jobs_in_a_session_started_stock_tmux_server

### R-VWAAM: Unscoped cleanup reaches what Farhelm can still identify

Unscoped covers macOS and, on Linux, a launch or tab that an earlier release started without a scope. There is no cgroup
to contain a detached descendant there. A server that stays in the foreground under the agent remains in the terminal's
process tree and is still reaped. The same limit applies to a terminal tab's processes when the tab is closed, reaped or
deleted. A directly integrated agent has no terminal; its agent host's child plays that part, and its tree is reached
from that child as the supervisor pinned it (`crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`, R-KQHJK), with
or without markers. A host never read to pin its child gives no root, so then only markers reach the tree. Processes of
other users in that tree, such as a program started through `sudo`, are followed too, where the host lets Farhelm see
them (R-TMNM3). Farhelm may not be able to end them. One that still runs makes the operation fail (R-A2RY0), for Delete
only if it also survives the end of its terminal, and the user ends it on the host. A later attempt no longer finds one
whose parent has ended meanwhile, as with any detached process (R-EWWP0), unless it is the root process this supervisor
pinned (R-KQHJK).

Accepted gap: detached descendants Farhelm cannot identify escape cleanup on unscoped launches and tabs.

enforced_by:
test:crates/farhelm-supervisor/src/service/sweep.rs::the_walk_reaches_this_users_processes_below_another_users,
test:crates/farhelm-supervisor/src/service/sweep.rs::a_survivor_that_refuses_signals_fails_the_sweep_and_says_so,
test:crates/farhelm-supervisor/src/service/sweep.rs::a_process_that_refuses_signals_and_then_ends_does_not_fail_the_sweep,
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_succeeds_when_ending_the_hosts_ends_a_foreign_survivor,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::stop_kills_a_reparented_marked_daemon,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::stop_kills_a_reparented_daemon_with_no_live_root_to_walk_from,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::stop_reaps_a_direct_agents_unmarked_tree_from_its_pinned_child,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::delete_reaps_the_unmarked_trees_of_the_runtimes_and_recorded_hosts,
review

### R-EWWP0: Processes that hide or overwrite their environment

That covers a process whose environment the system withholds from its own user, such as a non-dumpable `ssh-agent`
(observed, and it also calls `setsid`) or a setuid program, and a daemon that rewrites its process title, which
overwrites the environment the marker is read from (nginx with its default settings, or Postgres started through
`pg_ctl`, for example). The marker is read from the memory where the kernel placed the environment at exec, on Linux and
on macOS alike, and that memory is live. An unreadable environment counts as unmarked, so once such a process has left
the terminal's tree nothing claims it. Only cgroup containment closes this; the terminal's session-ID would not, because
`setsid` gives the process a new one.

enforced_by: review

### R-3MGAF: A retried create of an unscoped launch

With no cgroup to consult, the retry cannot see the first attempt's detached processes. On Linux this is left only for a
create an earlier release started without a scope.

enforced_by: review

### R-MMTRR: Unscoped limits are accepted

The limits of R-VWAAM, R-EWWP0 and R-3MGAF belong to macOS and to what an earlier release started without a scope on
Linux.

Why: macOS offers no cgroup equivalent that an unprivileged process can use.

enforced_by: review

### R-CWRRM: Shell-startup services are outside the agent's guarantee

Containment starts at the agent launch, after login-shell initialization, so services started by the shell's startup
files are not inside it. A child that stays in the terminal's process tree can still be found by the ordinary descendant
walk: this is an exclusion from guaranteed cleanup, not a promise that every startup-file child survives. Terminal tabs
are the deliberate opposite (the terminal-tabs part).

Why: such a service may serve the user's login environment beyond this session.

enforced_by: review

### R-MP3CE: No strong guarantee for SIGHUP-ignoring programs

Basic sanity checking (simple, cheap things that make the experience more reasonable) is fine. Such a program runs on
after its host is gone and is a leftover process, handled by R-SB991 and R-M5PQW.

Why: an extremely strong guarantee is not worth the complexity it would carry.

enforced_by: review

### R-SB991: Reaping hangup-ignoring programs

When the agent itself ignored the hangup, Stop, Restart (before relaunching) and Delete reap it, with what it started,
from the agent process the supervisor identified when it took up the host, even on a launch with no scope.

Accepted gap: when the agent died of the hangup and only a process it started ignored it, that process is found only
within the containment limits (R-YQ043, R-VWAAM, R-EWWP0).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_kept_sessions_next_operation_reaps_the_agent_its_create_had_pinned,
test:crates/farhelm/tests/e2e/host_terminals.rs::stop_reaps_a_child_that_outlived_its_killed_host,
test:crates/farhelm/tests/e2e/host_terminals.rs::restart_reaps_a_child_that_outlived_its_killed_host,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::stop_reaps_a_direct_agents_unmarked_tree_from_its_pinned_child,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::restart_reaps_the_unmarked_trees_of_the_current_and_earlier_runs,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::delete_reaps_the_unmarked_trees_of_the_runtimes_and_recorded_hosts,
review

### R-M5PQW: A session with a hangup survivor reads as ended

Accepted gap: the session reads as ended while a hangup-ignoring survivor still runs, and nothing watches for it.

enforced_by: test:crates/farhelm/tests/e2e/host_terminals.rs::stop_reaps_a_child_that_outlived_its_killed_host, review

### R-WTDKM: Podman containers in a scope are stopped first

Podman can also put its monitor in a separate scope. Scope coverage per operation: Stop and Restart cover the agent's
scope; closing a tab covers that tab's scope; Delete covers all the session's scopes. Stop also cleans up any tabs it
closes. Cleanup of failed launches follows the same rule.

enforced_by:
test:crates/farhelm/tests/e2e/scoped_podman.rs::lifecycle_stops_containers_in_the_selected_scopes_before_signalling

### R-S3YVB: Container removal is Podman's

Accepted gap: when Podman stops a `--rm` container but fails to remove it, the stopped container stays, and Farhelm only
logs the failure.

enforced_by:
test:crates/farhelm/tests/e2e/scoped_podman_real.rs::real_scoped_stop_respects_storage_auto_remove_and_exec,
test:crates/farhelm-supervisor/src/service/sweep/podman/tests.rs::stop_checks_failed_state_and_finishes_auto_removal

### R-13V78: podman exec sessions

An exec with a terminal ends by hangup.

Accepted gap: a `podman exec` without a terminal can keep running inside the container.

enforced_by:
test:crates/farhelm/tests/e2e/scoped_podman_real.rs::real_scoped_stop_respects_storage_auto_remove_and_exec,
test:crates/farhelm-supervisor/src/service/sweep/podman/tests.rs::ignores_exec_and_incomplete_or_mismatched_monitors

### R-A55V1: Containers outside this cleanup

Pod members get the same individual stop attempts, so an infra container that refuses to stop while its members run can
be left behind.

enforced_by: review

### R-A2RY0: Unconfirmed cleanup fails the operation

The operation fails visibly instead of reporting success or carrying on. A later attempt may retry the cleanup.

A create that lost to a Delete has no session to keep; its error names what was not confirmed. When the failed create
was the first in a new sandbox or container, the helm may still discard that environment, and the kept session with it
(R-DS5H8, R-RQ73C).

Exceptions: the accepted limits of unscoped launches and tabs (R-M2CHK), the accepted gaps in R-TMNM3, and coinciding
rare faults and exactly timed crashes (R-XJFA6, in the durability part).

One more exception applies when the user confirms a force-delete over an unreadable launch record after a warning that
an untracked shell or host process may keep running (R-9BG71, R-M9NRD). The supervisor must still confirm cleanup
through the scopes, the marker sweep and every readable or held host.

enforced_by:
test:crates/farhelm-supervisor/src/service/sweep.rs::a_survivor_that_refuses_signals_fails_the_sweep_and_says_so,
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_keeps_the_session_when_a_foreign_survivor_outlives_its_hosts,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_create_whose_host_never_started_keeps_its_session_when_its_sweep_cannot_confirm,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_failed_confirmation_with_an_unconfirmed_scope_keeps_its_session_until_its_delete,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_create_lost_to_a_delete_names_the_scope_it_could_not_confirm,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::deleting_a_kept_session_ends_the_hidden_daemon_in_its_real_scope,
test:crates/farhelm-supervisor/src/service/core.rs::restart_refuses_while_the_prior_scope_is_unconfirmed,
test:crates/farhelm-supervisor/src/service/teardown.rs::stop_refuses_when_the_scope_cannot_be_confirmed,
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_keeps_a_session_when_scope_kill_fails_and_retries,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_tab_close_whose_last_sweep_fails_keeps_the_tab_for_the_reap,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_record_naming_another_sessions_host_refuses_and_touches_nothing,
test:crates/farhelm-supervisor/src/service/teardown.rs::force_delete_requires_the_marker_sweep_and_a_working_manager

### R-TMNM3: Confirmed means confirmed under every mechanism

"Confirmed" is judged by every mechanism the processes in question were placed under. A current belief that the host has
no usable systemd user manager does not excuse skipping a scope that such a launch or tab may have: a broken manager
does not silently pass. Scope-only cleanup is the maintainer's decision to trust containment and trade the always-run
sweep for cost, with R-V41AF's exceptions; for a launch or tab without a scope, the sweep is the whole mechanism.

On Linux, when a responsive user manager confirms a scope stayed loaded after SIGKILL and the fallback sweep finds only
processes of other users (such as sudo) with no manager or process-inspection error, Delete closes the session's hosts
first and then re-verifies that both those processes and every blocked scope are gone before deciding; a manager or
process-inspection failure still refuses before closing hosts.

Accepted gap: when neither the session's launch nor any tab Delete still finds has a recorded scope, and a check made
for this Delete finds definitely no user manager, Delete goes ahead with the sweep alone. A scope left by an earlier
launch of the session, or by a tab whose host no longer says it had one, is then not looked for. Only a session an
earlier release started without a scope can be in this state.

Accepted gap: on a Linux host that hides other users' processes (`hidepid`), a program running as another user, such as
`sudo`, reads as gone. For a session or tab an earlier release started without a scope, cleanup can then count as
confirmed while that program and what it started still run.

Why: the scope can hold processes the sweep cannot see.

enforced_by: test:crates/farhelm-supervisor/src/service/sweep.rs::an_unreadable_root_process_is_unconfirmed_not_gone,
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_rechecks_a_loaded_scope_after_ending_the_host,
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_reports_the_surviving_process_and_container,
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_requires_the_blocked_scope_to_retire,
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_preserves_the_host_on_a_manager_or_inspection_fault,
test:crates/farhelm-supervisor/src/service/sweep.rs::a_loaded_scope_preserves_the_foreign_survivor,
test:crates/farhelm-supervisor/src/service/teardown.rs::stop_refuses_when_a_recorded_scope_cannot_be_checked,
test:crates/farhelm-supervisor/src/service/sweep.rs::a_recorded_tab_scope_the_manager_cannot_check_fails_the_reap,
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_finds_a_forgotten_tab_scope_of_an_unscoped_session,
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_refuses_over_a_manager_it_could_not_ask,
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_without_a_manager_or_a_recorded_scope_relies_on_the_sweep

### R-M2CHK: Unidentifiable processes do not fail an operation

The accepted limits of R-MMTRR are not unconfirmed cleanup.

enforced_by: review

### R-WJ1HG: A container Podman could not stop

Farhelm falls back to process cleanup and judges whether it completed by R-A2RY0, R-TMNM3 and R-M2CHK. Stop, Restart and
tab close tell the user about the Podman failure in the session's notifications. A Delete that succeeds says it in its
reply. A Delete that fails after process cleanup, for whatever reason, keeps the session. It reports the containers and
how to check them both in the failure and in the session's notifications (R-1E79V), since a later Delete can no longer
find the container. A Delete that destroys the session's environment records no notification, and the user is not shown
the reply's warning.

enforced_by: test:crates/farhelm/tests/e2e/scoped_podman.rs::failed_podman_stop_warns_without_failing_stop_or_tab_close,
test:crates/farhelm/tests/e2e/scoped_podman.rs::failed_delete_keeps_the_container_warning,
test:crates/farhelm-supervisor/src/service/teardown.rs::failed_delete_preserves_the_podman_warning,
test:crates/farhelm-supervisor/src/service/teardown.rs::failed_live_cleanup_keeps_the_podman_warning,
test:crates/farhelm/tests/e2e/scoped_podman.rs::failed_podman_stop_warns_on_restart_and_in_the_delete_reply,
test:crates/farhelm/tests/e2e/scoped_podman.rs::failed_podman_stop_warns_on_a_direct_agents_restart

### R-XEDC6: Shared per-user programs belong to whoever started them first

Agents and tabs run without `TMUX`, so a plain `tmux` there reaches the user's own server, or starts it when none runs.
One the agent started first ends with the agent's processes (Stop, Restart, Replace, Delete); one a terminal tab started
first ends with that tab (closing it, Stop, or Delete), as the session-view part describes. It ends along with
everything later run in it or through it, including windows and work the user started in it from outside Farhelm (for
example over an SSH login), within this part's cleanup limits, including those of unscoped launches and tabs.

The help for Stop (including Stop and suspend, for one session or the marked ones) and New terminal explains this risk.
Connecting to a server that was already running does not make it belong to the session or tab.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/environment_tests.rs::a_screen_reader_hears_what_only_a_commands_line_says,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::bulk_stop_rechecks_the_host_before_asking_or_sending,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::header_help_explains_each_action_before_the_click,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::new_terminal_names_its_shortcut, review

### R-XV11R: Farhelm does not sort a shared server's work

This is intended (R-WYGMZ). Which login opened a window in the shared server makes no difference to cleanup.

enforced_by:
test:crates/farhelm/tests/e2e/session_lifecycle.rs::a_scoped_stop_leaves_jobs_in_a_session_started_stock_tmux_server,
review
