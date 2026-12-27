# Ending sessions: internals

Rules for changing how the supervisor ends processes: the portable process-tree sweep and its markers, the
verified-signal read, Stop's claim, the per-launch systemd scopes and their probe, Podman reaping inside those scopes,
the environment Delete's lock order, and what is left of the retired supervisor-outside Podman sessions.

## Summary

**Delete's sweep roots and reads**

- R-E9QT5: Delete's sweep never roots at a host or at an exited child's pid; the root is the child pinned at adoption,
  or over the verified connection of a recorded host no runtime holds, checked against the process table.
- R-VJ01A: The verified signal's command-line read runs off the async workers through the process-table gate: a stuck
  read fails within 10 s and makes later walks fail at once.

**The process-tree sweep and its markers**

- R-5FYAM: Ending a terminal is not enough to reap a session: the portable sweep combines the terminal root's descendant
  tree with environment-marker selection.
- R-2YZEB: Every marker selection requires the matching `FARHELM_SESSION_ID`; Stop/Restart select the agent's
  `FARHELM_AGENT_ID`, Delete the whole session, a tab close its `FARHELM_TAB_ID` (list in detail).
- R-17VA6: Launch boundaries scrub the opposite kind's marker so nested supervisors do not misclassify a new agent as an
  outer tab's process.
- R-W2K13: The sweep sends SIGTERM, plus SIGHUP for tab shells and first-class Bash or Zsh launches; the launch scope
  uses the same signal policy.
- R-MPCM6: PID/start-time revalidation only narrows PID-reuse races; the identity read and the signal are not atomic,
  and start timestamps need not be unique (accepted).
- R-FKDG1: Tab closes name their reason; each sweep signal logs its target and a capped recipient list; scope signals
  log a capped best-effort member snapshot or mark it unavailable.
- R-M91P1: On macOS the marker is read only from the environment region of `KERN_PROCARGS2`, with argv discarded, so
  command-line text never claims a process.
- R-W3ZFV: macOS can withhold the environment of Apple platform binaries. A reparented descendant with a hidden
  environment escapes the marker scan. The PPID closure still reaps it in-tree (accepted).
- R-80D5P: A session-ID membership channel is the planned close for the macOS residual, deferred until the gap proves to
  matter in practice.

**Stop and tab closes**

- R-E1ZBH: Stop holds its mutation and lifecycle claim through the agent reap and every tab close; its tab closes borrow
  that claim; closes own their cleanup task against cancellation.

**Systemd scopes**

- R-90NVW: The cgroup targets accidental daemonization: descendants that double-fork and exec away their environment
  marker.
- R-8QR2Y: On Linux each launch runs in its own generation-named systemd scope, once a real transient-scope probe via
  absolute paths has proven the user manager; without that proof it is refused.
- R-Q7DTB: Whether a launch selected a scope is stored durably as a boolean; the unit name is re-derived from session ID
  and generation at every use, never stored.
- R-00GZB: Stop kills through the scope first: SIGTERM, the sweep's grace, SIGKILL, then confirms the unit was actually
  collected.
- R-6NT3B: Delete ends the session's hosts before failing a still-loaded Linux scope only when a usable user manager
  confirms every failing scope is still loaded and the fallback sweep finds only confirmed other-user processes
  (`OutOfReach`), then re-verifies both those processes and every blocked scope within `KILL_GRACE`.
- R-YR8KD: A usable manager is cached; a negative or timed-out probe (15 s overall, 5 s per query) never is for a
  launch, Restart or tab open, which probes again; teardown follows R-EJ80N after a time-out.
- R-JYC0E: Without scope-only conditions the portable sweep runs unchanged; a named scope must be seen live before
  signalling and confirmed collected after, else the sweep stays.
- R-HBEHS: Scope-name provenance and containment completeness are separate: an absent guessed name proves nothing, and
  an unscoped launch or tab keeps the sweep required.
- R-GVF5A: Delete combines the agent's and every tab's scope selection and keeps the sweep when discovery is incomplete
  (no agent terminal).
- R-V4D35: Terminal tabs get their own scopes named from session and tab IDs. The host's tag records whether the open
  chose a scope. If the tag was never read, closing the tab requires the portable sweep and, on platforms with scopes,
  the user manager (R-EJ80N).
- R-QTPAC: Delete collects tab units from the session's tab hosts and also from the manager by a session-specific glob;
  a manager enumeration failure can refuse Delete.
- R-7Z3VW: Delete also hangs up tab shells identified by their terminal hosts, even when the process table hides their
  markers.
- R-NC17F: A silent waypoint step between login shell and scope wrapper, outside the scope, lets an exited agent
  terminal distinguish a failed wrapper from a login shell that exited first.

**Podman inside scopes**

- R-6X36H: Before any scope signal the reaper finds main `conmon` monitors in the selected scopes, validated by owner,
  start time and cgroup, to let Podman finish (details in detail).
- R-78MJ0: Podman runs from the supervisor's PATH without Farhelm markers or outer tmux variables;
  `podman stop --time 5` concurrently, within a 15-second deadline per reaper call (details in detail).
- R-AB8JM: The supervisor asks Podman to remove stopped `--rm` containers without force before signalling their scope;
  scope and process cleanup follow even if Podman cannot confirm.

**Environment Delete**

- R-DMF0C: The environment Delete takes DeleteSession's locks in its order: agent fence, admission, directory admission,
  lifecycle claim.

**Retired Podman sessions**

- R-WKW9D: Only the legacy `podman rm -f` removal, confirmed-absence check and lock/ticket handling needed to serialize
  deletion with an already-started creator are retained.
- R-DVWP3: Podman is resolved lazily for legacy deletion; a host without Podman has nothing left to remove.
- R-239Y1: Old-model creation helpers, account selection, launch fields and switches, hooks-off branches, special
  tab/attach and file-confinement paths are removed once nothing can create or open these sessions.
- R-D5K06: Normal container environments require no supervisor-side Podman implementation.

## Rules

### R-E9QT5: Sweep roots are pinned children

The agent's runtime gives its child as pinned at adoption, checked against the process table whatever the host now says.
A recorded host no runtime holds gives its child as pinned over the connection Delete verified it on, checked the same
way. A session a failed create kept, which has no runtime, gives the child that create had pinned, through its runtime
or over the connection it ended the host over (R-KQHJK). None of them needs the host to still report the child alive
(`crates/farhelm-supervisor/src/hosts/terminal/INTERNALS.md`, R-4TBST).

Why: the pid and start identity together are the child, which an unreadable or stopped host does not change.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::delete_roots_an_unreadable_hosts_child_and_keeps_the_session_if_the_host_may_run,
test:crates/farhelm-supervisor/src/service/sweep.rs::a_dead_root_pid_is_never_seeded_into_the_sweep,
test:crates/farhelm-supervisor/src/service/sweep.rs::changed_root_identity_is_refused_as_a_sweep_root

### R-VJ01A: The verified signal's read is gated

The command-line read the verified signal makes runs off the async workers, through the same gate as the process-table
walks. One that is stuck in the kernel fails the check within ten seconds, keeps one blocking thread until it returns,
and makes every later walk or check fail at once meanwhile, rather than strand a thread each.

enforced_by: test:crates/farhelm-supervisor/src/hosts/process.rs::a_stuck_walk_fails_later_searches_at_once, review

### R-5FYAM: Ending a terminal is not a reap

Beyond R-6EZDQ (a session owns its whole process tree): a terminal's hangup reaches only its foreground processes, and
daemonized descendants escape it. The portable sweep therefore combines the descendant tree of the terminal's root
process (its terminal host's child) with environment-marker selection through the platform process API. The tree
includes processes of other users that the host lets Farhelm see, such as `sudo`, and is followed through them. Farhelm
may not be able to signal them, so one that still runs at the end leaves the cleanup unconfirmed (R-TMNM3).

enforced_by:
test:crates/farhelm-supervisor/src/service/sweep.rs::the_walk_reaches_this_users_processes_below_another_users,
test:crates/farhelm-supervisor/src/service/sweep.rs::a_validated_root_of_another_user_stays_in_the_tree,
test:crates/farhelm-supervisor/src/procs.rs::a_listing_keeps_other_users_rows_and_excuses_the_unreadable_ones,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::stop_kills_the_whole_process_tree,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::stop_kills_a_reparented_marked_daemon

### R-2YZEB: Marker selection per operation

Beyond R-CBH9A (Restart leaves tabs running, and Stop closes them): every environment-marker selection requires the
matching `FARHELM_SESSION_ID`. The agent reap shared by Stop and Restart selects the agent's `FARHELM_AGENT_ID`; Stop
then closes the terminal tabs under its existing lifecycle claim, while Restart keeps them. Delete selects the whole
session, including tabs. Closing one tab selects its exact `FARHELM_TAB_ID`. Agent selection also keeps the legacy case:
a process with neither kind marker (only the session marker) counts as the agent's.

enforced_by:
test:crates/farhelm-supervisor/src/service/sweep.rs::each_sweep_target_claims_exactly_what_its_operation_promises,
test:crates/farhelm/tests/e2e/marker_model.rs::a_session_marked_process_with_no_kind_marker_is_still_reaped_by_stop,
test:crates/farhelm/tests/e2e/marker_model.rs::an_agent_wearing_an_ambient_tab_marker_and_its_own_tab_are_stopped

### R-17VA6: Launch boundaries scrub the opposite marker

An agent launch removes `FARHELM_TAB_ID` from its environment, and a tab removes `FARHELM_AGENT_ID`, so a nested
supervisor does not misclassify a new agent as an outer tab's process.

enforced_by:
test:crates/farhelm/tests/version_lock_forwarder.rs::a_tab_started_through_the_forwarder_hands_a_clean_shell_its_folder,
test:crates/farhelm-supervisor/src/launch.rs::agent_command_injects_the_spawn_contract

### R-W2K13: The sweep's signals

The launch scope uses the same signal policy as the sweep, so an interactive shell can save its history even when its
scope makes the sweep unnecessary.

Why: so an interactive shell can save its history.

enforced_by:
test:crates/farhelm-supervisor/src/service/sweep.rs::a_tab_scope_is_hung_up_after_sigterm_and_a_launch_scope_is_not,
test:crates/farhelm-supervisor/src/service/sweep.rs::a_sigterm_ignoring_main_shell_ends_by_hangup,
test:crates/farhelm/tests/e2e/host_creates.rs::a_structured_bash_session_takes_input_and_saves_history_on_delete

### R-MPCM6: Revalidation narrows, it does not close

Accepted gap: PID/start-time revalidation narrows reuse races. It does not make the separate identity read and signal
syscall atomic, and it does not guarantee globally unique start timestamps.

enforced_by:
test:crates/farhelm-supervisor/src/service/sweep.rs::signal_validated_skips_a_pid_whose_starttime_does_not_match, review

### R-FKDG1: Sweep diagnostics

Explicit tab closes and failed-open cleanup name their reason in the log. Each process-sweep signal logs the target and
a capped list of successful syscall recipients. Scope signals log a capped best-effort snapshot of direct members, or
mark it unavailable. The snapshot is diagnostic only: membership can change before systemd delivers the signal, and
nested cgroup members are not included.

enforced_by:
test:crates/farhelm-supervisor/src/service/sweep.rs::sweep_signal_log_distinguishes_recipients_from_stale_candidates,
review

### R-M91P1: The Mac marker source

Why: neither platform may claim a process for marker text that merely appears on its command line.

enforced_by: test:crates/farhelm-supervisor/src/procs.rs::procargs2_parsing_yields_the_environment_region_alone,
test:crates/farhelm-supervisor/src/procs.rs::a_marker_on_the_command_line_never_reaches_the_environment_block

### R-W3ZFV: The macOS platform-binary residual

XNU (`bsd/kern/kern_sysctl.c`, `sysctl_procargsx`) normally withholds the environment of a restricted child on a release
kernel with System Integrity Protection enabled. An entitlement can allow the read. On macOS 26.5.1 a same-uid parent
received only argv from `KERN_PROCARGS2` for an Apple platform binary (`/bin/sleep`). A hosted 26.7.3 runner returned
the marker too. When the kernel withholds the environment, a reparented descendant running such a binary escapes the
marker scan (R-VWAAM). The PPID closure still reaps it while it remains in the terminal's tree.

enforced_by:
test:crates/farhelm-supervisor/src/procs.rs::a_platform_binary_childs_environment_is_empty_or_contains_its_marker,
review

### R-80D5P: The planned close for the macOS residual

The close is a session-ID membership channel: a terminal's root process is a session leader, and a SID survives fork,
exec and reparenting. It waits until the gap of R-W3ZFV proves to matter in practice.

enforced_by: review

### R-E1ZBH: Stop's claim covers its tab closes

Stop keeps its supervisor-owned mutation and lifecycle claim through the agent reap and every tab close. Its tab close
borrows that claim instead of acquiring another. Explicit and automatic tab closes still own their cleanup task, so
caller cancellation cannot strand a sweep.

enforced_by: test:crates/farhelm-supervisor/src/service/handlers.rs::stop_survives_connection_task_cancellation, review

### R-90NVW: What the cgroup is for

Beyond R-QVMJE (cleanup covers ordinary descendants, including accidentally daemonized ones): the per-launch cgroup
scope targets the dev server, MCP server or build watcher that double-forks and execs away its environment marker, which
is exactly the shape the sweep provably cannot find.

enforced_by:
test:crates/farhelm/tests/e2e/terminal_tabs.rs::closing_a_tab_kills_an_environment_scrubbed_double_fork_through_its_scope,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::a_scope_launched_stop_kills_through_the_cgroup_without_the_marker_sweep

### R-8QR2Y: Per-launch scopes and the manager probe

Beyond R-YQ043 (cleanup trusts the systemd scope of a scoped launch or tab): `systemd-run --user --scope` cgroup scopes
provide containment on Linux. A functional systemd user manager is established by actually running a trivial transient
scope and then showing, killing and confirming the collection of it (not by `which`), through absolute binary paths.
Each launch is wrapped in its own generation-named scope. The wrapper execs in place, so the terminal's process tree,
exit codes and liveness checks see exactly the unwrapped shape.

Why: absolute paths keep a login shell's `$PATH` from substituting what the probe approved.

enforced_by: test:crates/farhelm-supervisor/src/scope.rs::the_probed_launch_prefix_pins_every_load_bearing_flag,
test:crates/farhelm-supervisor/src/scope.rs::unit_names_are_generation_scoped_and_only_ever_derived_from_uuids,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::a_scope_launched_stop_kills_through_the_cgroup_without_the_marker_sweep,
review

### R-Q7DTB: The scope name is never stored

Why: a stored name would let a tampered row aim a kill at another session's unit.

enforced_by:
test:crates/farhelm-supervisor/src/scope.rs::unit_names_are_generation_scoped_and_only_ever_derived_from_uuids,
test:crates/farhelm-supervisor/src/store.rs::launch_scoped_true_round_trips_through_insert_and_reload,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::a_recorded_scope_survives_a_supervisor_restart_and_still_kills

### R-00GZB: Stop kills through the scope

The grace is the same one the sweep gives.

Why: `systemctl kill` returning only proves delivery.

enforced_by:
test:crates/farhelm-supervisor/src/service/sweep.rs::a_scope_that_outlives_sigterm_waits_the_whole_grace_before_the_sigkill,
test:crates/farhelm-supervisor/src/service/sweep.rs::a_scope_that_retires_on_sigterm_ends_the_grace_early_without_a_sigkill,
test:crates/farhelm-supervisor/src/service/sweep.rs::a_failed_kill_exit_status_is_forgiven_once_the_unit_is_confirmed_gone

### R-6NT3B: When closing the terminal can retire a scope

The user manager must be usable, and the last existence check of every scope that failed must have answered that it is
still loaded, whatever the kill commands reported. The sweep must have returned `OutOfReach`, so no process went
unexamined. Scope-only cleanup never qualifies. Anything else is an ordinary failure that leaves the hosts for a retry.
After the hosts have ended, the processes and the blocked scopes are polled under one shared `KILL_GRACE`, the polite
bound, because the terminal's hangup is the first signal that reaches such a program (R-TMNM3).

enforced_by: test:crates/farhelm-supervisor/src/service/sweep.rs::a_loaded_scope_preserves_the_foreign_survivor,
test:crates/farhelm-supervisor/src/service/sweep.rs::another_fault_beside_a_foreign_survivor_is_an_ordinary_sweep_error,
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_rechecks_a_loaded_scope_after_ending_the_host,
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_reports_the_surviving_process_and_container,
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_requires_the_blocked_scope_to_retire,
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_preserves_the_host_on_a_manager_or_inspection_fault

### R-YR8KD: Caching the manager probe

A usable answer is cached for the supervisor's life. After any other answer, every launch, Restart and tab open probes
again, sharing a probe already running. Teardown probes again after a definite negative when it holds evidence of a
scope, when it closes a tab whose tag was never read (R-V4D35), and always for Delete. It waits a minute after a
time-out (R-EJ80N). Restart, a tab open and a close whose tab tag was never read also ask a manager believed usable one
question before they stop or start anything, since the cached answer outlives the manager.

Why: a busy manager is not an absent one.

enforced_by: test:crates/farhelm-supervisor/src/scope.rs::availability_is_probed_at_most_once,
test:crates/farhelm-supervisor/src/service/core/tests/user_manager.rs::closing_a_placeholder_with_an_unread_tag_requires_both_sweeps,
test:crates/farhelm-supervisor/src/scope.rs::a_timed_out_probe_is_retried_after_the_interval_not_cached,
test:crates/farhelm-supervisor/src/scope.rs::teardown_reprobes_a_negative_verdict_and_can_find_the_manager_usable,
test:crates/farhelm-supervisor/src/scope.rs::a_negative_verdict_is_never_final_for_teardown,
test:crates/farhelm-supervisor/src/scope.rs::a_definite_negative_after_a_timeout_follows_the_negative_rules,
test:crates/farhelm-supervisor/src/scope.rs::a_new_timeout_restarts_teardowns_wait_and_a_definite_negative_ends_it,
test:crates/farhelm-supervisor/src/scope.rs::overlapping_teardowns_share_a_probe_but_not_a_cancelled_one,
test:crates/farhelm-supervisor/src/scope.rs::a_start_reprobes_any_negative_at_once_and_teardown_shares_the_answer,
test:crates/farhelm-supervisor/src/scope.rs::one_question_finds_a_manager_that_died_after_its_probe,
test:crates/farhelm-supervisor/src/service/core/tests/user_manager.rs::a_create_and_a_tab_open_that_overlap_share_one_check,
test:crates/farhelm-supervisor/src/service/sweep.rs::a_recorded_scope_reprobes_and_restores_the_full_kill_set

### R-JYC0E: When the scope replaces the sweep

Beyond R-V41AF (a confirmed scope can replace the sweep; a scope gone before cleanup keeps it): when the conditions for
scope-only cleanup do not hold, the reaper runs the existing portable sweep unchanged. A named scope must be observed
live before signalling and confirmed collected afterwards; an already-gone or initially unconfirmed scope keeps the
sweep. Agent or tab exit on its own does not decide the cleanup path. If the recorded scope remains live when Stop,
Restart or Delete begins, collecting it can still meet the scope-only rule.

enforced_by:
test:crates/farhelm-supervisor/src/service/sweep.rs::complete_confirmed_scopes_never_invoke_the_portable_sweep,
test:crates/farhelm-supervisor/src/service/sweep.rs::an_already_gone_scope_keeps_the_portable_sweep,
test:crates/farhelm-supervisor/src/service/sweep.rs::a_surviving_root_requires_the_sweep_after_the_scope_kill

### R-HBEHS: Provenance is not completeness

A guessed scope name that turns out absent does not prove that a target was scoped. An unscoped launch, an unscoped tab,
or unavailable selection keeps the sweep required even when optional scope names are added.

enforced_by:
test:crates/farhelm-supervisor/src/service/sweep.rs::unscoped_targets_keep_the_sweep_when_the_manager_is_usable,
test:crates/farhelm-supervisor/src/service/session_hosts.rs::delete_keeps_every_host_tabs_containment_selection

### R-GVF5A: Delete's combined selection

Beyond R-V41AF (Delete keeps the sweep when tab discovery is incomplete): Delete combines the agent's and every tab's
scope selection, including what each host's tag records, so a scoped agent cannot hide an unscoped tab's cleanup
requirement. No agent terminal means historical unscoped tab jobs may remain. A systemd glob can supply scope handles in
that case but cannot prove that no such jobs exist. Existing discovery errors still refuse Delete; a successful empty
listing does not acquire that meaning. An agent terminal's tab inventory counts as complete at every launch generation.

enforced_by:
test:crates/farhelm-supervisor/src/service/session_hosts.rs::delete_keeps_every_host_tabs_containment_selection,
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_without_a_terminal_sweeps_former_unscoped_tab_jobs,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_later_host_generation_keeps_tab_discovery_complete

### R-V4D35: Tab scopes

A tab has no database row, so whether its open selected a scope is recorded in its terminal host's tag, and closing the
tab decides from that whether an unconfirmable scope fails the close. The session's own launch is no substitute.

A startup placeholder whose tag was never read may have a scope. On platforms with scopes, closing such a tab requires
the user manager to stop and confirm the tab's derived scope. Before the first sweep of a host that may still run, Close
confirms the manager still answers. A failed check refuses the close as a conflict before touching the shell (R-TMNM3,
R-EJ80N). Even an absent scope proves nothing about containment, so the portable sweep stays required (R-HBEHS),
including after the host ends. Where scopes are disabled the portable sweep alone suffices. Once the tab's scope choice
is known, retries use it even if the host is gone.

Why: a session an earlier release started without a scope can have a tab with one, and the reverse.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::tab_reap_follows_the_tabs_own_scope_marker,
test:crates/farhelm-supervisor/src/service/core/tests/user_manager.rs::closing_a_placeholder_with_an_unread_tag_requires_both_sweeps,
test:crates/farhelm-supervisor/src/service/core/tests/user_manager.rs::closing_a_placeholder_remembers_its_scope_on_retry,
test:crates/farhelm-supervisor/src/service/core/tests/user_manager.rs::closing_a_placeholder_uses_the_child_and_scope_it_kept,
test:crates/farhelm-supervisor/src/scope.rs::tab_unit_names_are_keyed_by_both_ids_and_refuse_anything_else

### R-QTPAC: Two sources of tab units

Delete collects tab scope units both from the session's tab hosts and independently from the systemd manager using the
session-specific tab-unit glob (`scope::tab_unit_glob`). The second source preserves a cleanup handle when no host
supplies a tab's ID any more. A listing that fails refuses Delete before the portable sweep, including when the manager
was found usable earlier and has died since, because a usable answer is never probed again. A definite "no usable
manager" from a check made for this Delete refuses it only for a session with a recorded scope; without one the sweep is
what is left.

enforced_by:
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_finds_a_forgotten_tab_scope_of_an_unscoped_session,
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_refuses_when_a_usable_manager_fails_its_listing,
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_refuses_over_a_manager_it_could_not_ask,
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_without_a_manager_or_a_recorded_scope_relies_on_the_sweep

### R-7Z3VW: Tab shells are hung up by their hosts

enforced_by: test:crates/farhelm-supervisor/src/service/sweep.rs::delete_hangs_up_a_pinned_tab_shell_without_markers

### R-NC17F: The waypoint step

The waypoint execs onward without changing the eventual process tree. A wrapper that fails runs before the shim can
write its exec-failure sentinel; in an exited agent terminal, the generation's waypoint plus an unconsumed launch spec
distinguish that error from a login shell that exited first.

enforced_by:
test:crates/farhelm/tests/e2e/session_lifecycle.rs::a_failed_scope_wrapper_classifies_as_error_rather_than_a_plain_exit,
test:crates/farhelm-supervisor/src/service/launch_artifacts.rs::a_wrapper_failure_is_recognized_only_by_its_full_shape

### R-6X36H: Finding Podman's monitors

Beyond R-WTDKM (Podman stops containers whose main monitor belongs to a cleaned-up scope): the shared reaper reads
direct scope membership before any scope signal. It recognizes main `conmon` processes by their executable name and
cleanup arguments, and checks the effective user's ownership of the process, its start time and its current cgroup
before using the full container ID and an allowlist of the storage options from the monitor's command line. Exec
monitors and processes outside the selected scopes supply no container targets. The read shares the diagnostic's 16 KiB
membership cap but has no 32-PID log cap. Nested cgroups are outside this read.

Why: to give Podman a chance to finish its own bookkeeping.

enforced_by:
test:crates/farhelm-supervisor/src/service/sweep/podman/tests.rs::takes_storage_selectors_from_a_main_monitors_cleanup,
test:crates/farhelm-supervisor/src/service/sweep/podman/tests.rs::ignores_exec_and_incomplete_or_mismatched_monitors,
test:crates/farhelm/tests/e2e/scoped_podman.rs::lifecycle_stops_containers_in_the_selected_scopes_before_signalling

### R-78MJ0: Running Podman

The supervisor runs the Podman it resolves on its own PATH and strips the Farhelm markers and outer tmux variables from
its environment. Stops run concurrently with `podman stop --time 5`. Discovery, stops, removal and state checks share a
15-second deadline per reaper call. The startup pass uses one deadline shared across pending restart scope cleanups,
leaving the last ten seconds of the startup cleanup budget for scope signals and the portable sweep. A failed or
timed-out stop still counts as success if Podman reports the container absent or confirms it stopped.

enforced_by:
test:crates/farhelm-supervisor/src/service/sweep/podman/tests.rs::timed_out_stop_leaves_time_to_confirm_state,
test:crates/farhelm-supervisor/src/service/sweep/podman/tests.rs::stop_checks_failed_state_and_finishes_auto_removal,
review

### R-AB8JM: Auto-removal before the scope signal

Beyond R-WJ1HG (Podman cleanup falls back to process cleanup when Podman cannot confirm): before signalling a scope, the
supervisor asks Podman to remove stopped `--rm` containers, without force. The ordinary scope and process cleanup
follows even if Podman cannot confirm completion.

Why: on Podman 4.9 the stop can return while the monitor is still removing the container, so a scope signal straight
after the stop could cut that removal short.

enforced_by:
test:crates/farhelm-supervisor/src/service/sweep/podman/tests.rs::stop_checks_failed_state_and_finishes_auto_removal,
test:crates/farhelm/tests/e2e/scoped_podman_real.rs::real_scoped_stop_respects_storage_auto_remove_and_exec

### R-DMF0C: The environment Delete's lock order

It is handled like `DeleteSession`: the agent fence first, so the session's in-flight agent requests finish first, then
admission, directory admission and the lifecycle claim.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::a_delete_waits_for_the_sessions_agent_request_and_counts_what_it_created,
test:crates/farhelm-supervisor/src/service/handlers.rs::restricted_delete_waits_for_an_in_flight_agent_request_fence,
review

### R-WKW9D: What remains of the retired Podman model

Retired Podman sessions are sessions of the old model, whose containers ran outside the supervisor. For them the
supervisor keeps only the legacy `podman rm -f` removal (`crates/farhelm-supervisor/src/container.rs`), the
confirmed-absence check, and the lock/ticket handling still required to serialize deletion with an already-started
creator.

enforced_by:
test:crates/farhelm-supervisor/src/container.rs::legacy_delete_removes_the_existing_container_before_confirming_absence,
test:crates/farhelm-supervisor/src/container.rs::an_old_creation_waiter_keeps_the_revoked_permanent_fence

### R-DVWP3: Podman only when a legacy deletion needs it

enforced_by: test:crates/farhelm-supervisor/src/container.rs::missing_podman_allows_deletion_and_revokes_creation

### R-239Y1: Old-model paths go once nothing uses them

enforced_by: review

### R-D5K06: No supervisor-side Podman for container environments

The supervisor runs inside the container.

enforced_by: review
