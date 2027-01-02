+++
summary = "Ending sessions: Delete's ordered teardown (every recorded host via records only, never a scan; 60 s budgets per step; viewer verdict ordering; residuals; DeleteSessionOrSeal admission) and process-tree cleanup (marker-union sweep with start-time validation, Stop guards, systemd scopes and their limits, Podman reaping, legacy container removal)."
depends = ["crates/agent-host","crates/farhelm-proto","crates/farhelm-supervisor/src/checkouts","crates/farhelm-supervisor/src/checkouts/trash","crates/farhelm-supervisor/src/direct_agent","crates/farhelm-supervisor/src/hosts","crates/farhelm-supervisor/src/hosts/terminal","crates/farhelm-supervisor/src/launch","crates/farhelm-supervisor/src/procs","crates/farhelm-supervisor/src/service/capture","crates/farhelm-supervisor/src/service/core","crates/farhelm-supervisor/src/service/core/host_handover","crates/farhelm-supervisor/src/service/core/host_launch","crates/farhelm-supervisor/src/service/status","crates/farhelm-supervisor/src/store","crates/terminal-host"]
implements = ["process-cleanup","sessions-delete","sessions-lifecycle","destructive-consent","terminal-tabs","environments-containers","environments-sandbox-sessions","attachments","harness-claude","sessions-restart","checkouts-trash","host-operation-waits","session-creation","direct-agents"]
implements_rules = ["R-RSKP3","R-ZKTPS","R-A2A3P","R-FNKWQ","R-1E79V","R-0NRH2","R-6GBV1","R-M2A6W","R-6BT3F","R-TA5D5","R-4MQ7F","R-T7RS3"]

[[owns]]
path = "crates/farhelm-supervisor/src/container.rs"
tag = "move"
reason = "Delete-only removal of retired supervisor-outside containers; to service/sweep/"

[[owns]]
path = "crates/farhelm-supervisor/src/scope.rs"
tag = "move"
reason = "per-launch systemd scopes that stop kills before the sweep; to service/sweep/ with a crate-root re-export (the CLI uses ScopeManager heavily)"

[[owns]]
path = "crates/farhelm-supervisor/src/service/session_hosts.rs"
tag = "move"
reason = "(from teardown) a session's hosts as Delete sees them; to service/sweep/session_hosts.rs"

[[owns]]
path = "crates/farhelm-supervisor/src/service/sweep.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/farhelm-supervisor/src/service/teardown.rs"
tag = "move"
reason = "(from teardown) whole-session teardown; to service/sweep/teardown.rs"

[[owns]]
path = "crates/farhelm/tests/e2e/scoped_podman_real.rs"
tag = "permanent"
reason = "process-level test of this module through the real farhelm binary; stays in the CLI crate's tests"

[[owns]]
path = "crates/farhelm/tests/e2e/scoped_podman.rs"
tag = "permanent"
reason = "process-level test of this module through the real farhelm binary; stays in the CLI crate's tests"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "about 32 consumer rules: Delete's host and record teardown with its residuals, Stop's guards, the environment Delete and seal; splitting teardown from the sweep is a module redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "32 rule summaries come to 5.2 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"

[[allowance]]
file = "INTERNALS.md"
kind = "size"
reason = "about 32 rules across the portable sweep, systemd scopes, Podman reaping and retired Podman sessions; a sweep/teardown split is a module redesign"

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "32 rule summaries come to 5.4 KB, over the 3.0 KB summary cap for a module INTERNALS; left for summary maintenance"
+++

# Ending sessions: Delete's teardown and process cleanup

What the helm, the GUI and the rest of the supervisor may rely on when a session's processes, terminal hosts and agent
hosts are ended: what Delete does and never does to terminal hosts, agent hosts and launch records, Stop's guards, the
environment Delete and its seal, and the residuals a caller can observe. The process-tree sweep and the systemd scopes
behind these promises are in this module's INTERNALS.

## Summary

**Delete and terminal hosts**

- R-DCQ1C: Before teardown, Delete (including Delete or seal) checks the agent's ID under the session's lifecycle claim
  (R-9BG71). Delete ends every terminal host and agent host of the session except one known only by a record skipped
  under R-M9NRD. Hosts outlive their programs and carry no session marker.
- R-QNMRT: Delete acts only on what the session records (agent runtime, tab runtimes, launch records), never on a scan
  of the socket directory; it checks every direct-agent launch record before teardown, keeping the active runtime in
  place and the other hosts' checked connections through cleanup, and roots and ends verified unheld recorded agent
  hosts without refusing its consent guard over them, except for an unconfirmed launch (R-9BG71).
- R-FECXS: Delete treats a tab runtime like the agent's: pinned child as sweep root, tag's scope named, counted as open
  while its shell runs, "cannot tell" when unreadable or when it reads gone while the host it adopted may still run, and
  neither once a close confirmed its host ended. An unheld recorded host tagged as a tab counts as open while its shell
  runs and is rooted and ended the same way. A guarded Delete can end an unreadable tab only with a warning covering all
  tabs and a verified process (adopted or from the tab record, R-JTD92).
- R-CKFZJ: Before reload, only the writable state-directory owner with a known boot ID clears regular host record files
  tagged for another boot. The startup sweep of the launch directory keeps every other one, which goes only with its
  session's Delete or a confirmed end of its host.
- R-M9NRD: A launch record's first line names its format (`farhelm launch host 1`, or `farhelm launch agent-host 1` for
  a directly integrated agent's). A record Delete cannot read or decode makes it refuse and keep the session unless the
  user confirmed a force-delete, which skips only such records and requires the marker sweep (recovery in detail).
- R-MARCS: Delete settles every record whose socket no runtime holds, all at once, as a retried create does: first stage
  waited for then ended by the verified signal. A handle that kept its adopted process counts as a runtime here
  (detail).
- R-FDKYK: When nothing serves a recorded socket, Delete has nothing to end and removes a killed host's leftover socket
  file after re-checking it is gone.
- R-EEMBV: A recorded socket no runtime holds (R-MARCS) serving a host whose tag names anything else, or a direct
  runtime's host whose tag it found foreign or cannot read, makes Delete refuse and touch nothing.
- R-JTD92: For an unusable recorded host no runtime holds (R-MARCS), unconditional Delete signals the known process
  without a sweep root. Guarded Delete does so only for a tab record when the warning covered all tabs. It refuses a
  hidden tab whose host may still run. For a tab record, check the process's full socket argument before sealing or
  sweeping and again at signal time. An unknown process, an unreadable agent-host tag or a refused socket directory
  (R-9K9QQ) refuses every Delete. A known reason to refuse even after confirmation rules out both override kinds (order
  and read-only check for an unconfirmed launch in detail). An in-place Replace with consent to end an agent Farhelm
  can't judge follows unconditional Delete's rules for agents' hosts only (R-FWBYQ).
- R-FYA95: After sweep, Delete ends terminal and agent hosts by `Shutdown`, counted only once the process or socket is
  gone, else by the verified signal to the adopted process (or the known process under R-JTD92), never targeting a
  replacement. Verified unheld recorded hosts are shut down over their checked connections (detail). The same limits
  apply to an in-place Replace of a lost agent, for agents' hosts only (R-FWBYQ).
- R-1THJK: A terminal host with no adopted process is shut down over a new connection only when its tag names the
  session; then the socket file a signal leaves is removed. Direct-agent hosts use R-FYA95.
- R-DMQQK: For a startup-placeholder terminal Delete settles its launch record; a placeholder no record names is ended
  only if its socket answers with this session's tag, else never signalled. Force-delete skips a placeholder left by an
  unreadable record only when it has no socket name (detail).
- R-GPRZM: Delete gets 60 s to settle records, another 60 s to end terminal hosts and another 60 s to end agent hosts;
  anything unsettled or unconfirmed keeps the session for a retry, so Delete never reports a session gone while a host
  may run (except a host known only by a record a confirmed force-delete skipped, R-M9NRD). A directly integrated
  agent's runtime that a failed Delete closed is started again on its host.
- R-6BWN3: While a Delete is in progress, a session's streams hold their natural verdicts; viewers hear "session
  deleted" or why Delete failed (exceptions in detail).
- R-75GZX: Delete misses a host known only by a record deleted by hand or skipped by a confirmed force-delete (R-M9NRD).
  A recorded host that answers nothing can get the verified signal but gives no sweep root (R-JTD92), and a recorded
  agent host whose tag cannot be read makes Delete refuse (R-FYA95); a stuck kernel read holds a thread (known gap).
- R-1P2ZG: Some host states keep a session undeletable until a person deals with them (known gap, list in detail).
  Suggest retrying when a fresh warning can cover a listed tab or pending cleanup may finish. Give no retry advice for
  damaged records, unknown processes or unreadable recorded agent hosts. A single session's Delete in the app can
  recover with a warning in the cases in R-9BG71. An in-place Replace with consent to end an agent Farhelm can't judge
  can end a silent agent's host through its known process under R-JTD92.

**Process markers across versions**

- R-8R2J8: Process markers are ownership hints, not credentials; across versions they follow the running-sessions
  surface, and nothing older than the markers is promised beyond the legacy case.
- R-SRER9: A process-tree sweep never counts or signals the supervisor running it, and does not reach other processes
  through it; stopping a systemd scope that contains the supervisor still ends it (accepted).

**Stop**

- R-JGQCF: Before recording intent or signalling, Stop checks the agent's ID (except a Stop card without target details)
  and every requested guard (verified no-tabs, authoritative exit for ended-agent including direct Error with
  `agent_ended`, same failed run for non-ended direct Error, and the independent check for a working agent when
  requested). For a live directly integrated agent, Stop blocks new input except queue-only stops (R-HCKBW) atomically
  with the liveness and work check. Release the block on refusal or failure before the reap completes. After the reap
  keep it until the exit is observed. With `refuse_if_tabs_open`, uncertainty about even a hidden tab refuses (R-EQ4P1
  limit in detail). A matched failed run still requires Delete's guarded host checks under the request's tab coverage
  (R-FECXS, R-JTD92). Only a single session's Delete in the app can ask to override a failed-run refusal (R-9BG71). Only
  an in-place Replace with separate consent can accept an unidentified failure that was shown as unknown (R-FWBYQ).
- R-2ABHP: Agent-approved Stop is otherwise unrestricted, but every Stop refuses an unconfirmed launch with no main
  terminal (`terminal_less_launch_may_be_live`).
- R-EY962: Stop guards require compatible peers. Protocol 70 gates the tab and ended-agent flags, protocol 104 gates
  `failed_run` and protocol 128 gates `refuse_if_working`. Protocol 136 gates the agent's ID.
- R-R9KTJ: Stop includes dead-but-unreaped tabs, tries the remaining tabs after a close failure, and returns unresolved
  cleanup, or that open tabs could not be checked (R-06A3M), in `SessionStopped.notice`, shown by the GUI.
- R-EJ80N: After a timed-out scope probe, Stop and tab close on a recorded scope, tab close of a startup placeholder
  whose tag was never read, and Delete, refuse until a minute after the latest such probe or until another action's
  check gets an answer; Restart checks again at once; periodic dead-tab reaping warns on each failed attempt.

**Environment Delete and the seal**

- R-HGZ4T: A user's Delete of an environment session is `ControlMsg::DeleteSessionOrSeal` (protocol 76), accepted on a
  full-authority connection and refused on session-authenticated connections.
- R-Z0BR3: If admission exceeds its budget the busy environment gets a "nothing was deleted" `Conflict`; lookup,
  preflight and the seal decision come after that bound.
- R-YNYEV: A sealed supervisor answers `Sealed` to any such request; an unsealed one that lacks the session answers
  `NotFound`, read as an earlier session-only delete. An ordinary Delete answers `NotFound` only when the supervisor has
  no such session.
- R-5HNEH: After the read-only preflight, one transaction counts the other session rows in any state and sets
  `supervisor_meta.sealed` when there are none.
- R-51R52: A failed seal write is an error before anything destructive; the in-memory seal is set after the commit and
  the supervisor hints a listing change.
- R-7B71B: Counting under directory admission means a concurrent create is either counted or refused.
- R-S3E58: A non-final Delete finishes ordinary teardown but discards the checkout's last reference instead of archiving
  it, and answers `Deleted { remaining }`.
- R-BDF96: A final Delete skips the archive move, finishes teardown and answers `Sealed`, reporting later teardown
  failures as its notice.

**Retired Podman sessions**

- R-0HSCX: Unconfirmed cleanup of a retired Podman session, other than on a host without Podman, keeps the session for
  retry.

## Rules

### R-DCQ1C: Delete ends every host of the session

Both forms of Delete must still find the requested agent under the lifecycle claim. An absent ID names the session's
first agent. Even unconditional consent to stop that agent doesn't cover its replacement.

Delete ends every terminal host of the session (`crates/farhelm-supervisor/src/service/session_hosts.rs`), since nothing
else would: a host outlives its program and carries no session marker, so marker sweeps and scope kills do not reach it.
A directly integrated agent's agent hosts are ended the same way, after the sweep (R-BYFGV). Even a confirmed
force-delete must end every host it can identify (R-M9NRD).

enforced_by: test:crates/farhelm/tests/e2e/host_terminals.rs::delete_guards_roots_and_ends_a_host_agent,
test:crates/farhelm/tests/e2e/terminal_tabs.rs::deleting_a_session_takes_its_tabs_and_their_daemonized_descendants,
test:crates/farhelm/tests/e2e/direct_agents.rs::delete_ends_the_agent_host_and_reaps_every_descendant,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_gone_tab_and_a_frozen_tab_beside_damage_get_the_right_confirmation

### R-QNMRT: Records only, never a scan

Delete acts on the agent's host when its runtime holds one, the session's tab runtimes, and the session's launch records
(named as R-RDTSP and R-WBJ5C say), which are written before every host start and kept until that host is confirmed
ended, startup clears them on another boot (R-CKFZJ), or a confirmed force-delete removes an unreadable record
(R-M9NRD). Before teardown, Delete checks every direct-agent launch record. It keeps the active runtime in place during
those checks and retains verified connections to the other hosts through cleanup. It never scans the agent socket
directory.

A verified recorded host whose tag names the session and that no runtime holds, a terminal agent host of any launch
generation or an earlier or half-started run's agent host, has its running child pinned as a sweep root over its checked
connection and is shut down over that same connection (R-FYA95). No runtime holds the run in it, so the user cannot see
or reach it, whatever its generation (an earlier or half-started run, or one whose runtime was lost, as in a restart
gap); it does not refuse Delete's or Replace's ended-agent or failed-run consent guard
(`CONTRACT/destructive-consent.md`, R-9BG71). The same rule protects an unconfirmed launch. If a restored row could not
move to a later launch and its startup placeholder names a live agent, that agent still needs consent to stop when the
app showed it as ended. A record or host Delete cannot verify still refuses (R-M9NRD, R-EEMBV, R-JTD92), except a record
a confirmed force-delete skips (R-M9NRD).

enforced_by:
test:crates/farhelm/tests/e2e/host_terminals.rs::delete_ends_another_generations_recorded_host_and_no_other_sessions,
test:crates/farhelm/tests/e2e/host_terminals.rs::delete_finds_the_host_of_a_session_without_a_terminal,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::an_unreadable_launch_record_leaves_its_session_unavailable,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_ended_agent_delete_ends_an_earlier_run_still_alive_in_its_agent_host,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::delete_refuses_an_unsafe_agent_launch_record_before_tearing_anything_down,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_run_delete_ends_an_earlier_run_still_alive_with_or_without_tabs,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::delete_reaps_the_unmarked_trees_of_the_runtimes_and_recorded_hosts,
review

### R-FECXS: Tab runtimes are treated as the agent's

A tab runtime's child, as pinned at adoption, is a sweep root; its tag's scope is named for cleanup; Delete's guard
counts it as an open tab while its shell runs, and as "cannot tell" when it cannot read its host, which refuses unless
the warning covered all tabs and the runtime's handle still holds the process it adopted (R-9BG71); and it is ended by
the same path as the agent's host. A tab that reads gone also counts as "cannot tell" while the host process its runtime
adopted still runs or the process table cannot say, since a missing socket file does not prove its shell ended
(R-9BG71).

Delete settles a tab's startup placeholder from its record like the rest. For an ended agent or a matched failed run, a
warning covering all tabs lets Delete end an unreadable host of an unheld tab record by the verified signal (R-9BG71,
R-JTD92). An unknown process or an unreadable record still refuses (R-JTD92, R-M9NRD). A verified recorded host whose
tag names a tab of this session (`HostRole::Tab`) and that no runtime holds counts as an open tab while its shell runs,
its running child is pinned as a sweep root over its checked connection, and it is ended over that same connection
(R-FYA95).

A tab whose close confirmed its host ended (only the sweep after it failed) is neither open nor "cannot tell", even
while its aborted runtime still reads the host running or unreadable, as the tab strip and Stop's guard agree (R-YDVED,
R-JGQCF).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::delete_roots_children_after_failed_agent_and_tab_reconnects,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::delete_refuses_a_tab_that_becomes_unreadable_between_its_checks,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::readoption_keeps_a_tabs_adopted_process_through_a_failed_retry_then_gone,
test:crates/farhelm-supervisor/src/service/session_hosts.rs::a_gone_tab_is_untold_only_while_its_adopted_host_runs,
test:crates/farhelm-supervisor/src/service/session_hosts.rs::a_hung_tab_is_let_through_only_when_covered_and_its_process_is_known,
test:crates/farhelm-supervisor/src/service/session_hosts.rs::an_unreadable_record_needs_tab_consent_and_tab_provenance,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_frozen_tab_at_restart_is_listed_and_deleted_only_when_covered,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_run_delete_whose_host_went_away_treats_a_hung_tab_as_an_ended_agents,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_confirmed_delete_of_an_ended_session_ends_its_hung_tab,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_tab_runtime_that_becomes_unreadable_is_untold_and_deleted

### R-CKFZJ: Host records outlive the startup sweep

Before the reload, a supervisor that owns the state directory, may write and has read the host's boot ID removes each
regular record file whose name carries a different boot tag, damaged or not, since no process of an earlier boot can
still run (R-M2A6W, approved under R-7NVTN). It does so on every such start, even if a previous start already recorded
the reboot. This includes a record kept for a pending Restart cleanup, whose retry then treats the host as gone
(R-3QJK3). This step never clears an untagged record. It may belong to a session an older version started on this boot,
and a database restored from an earlier boot would make a reboot look likely (R-ZS4XF).

The later startup sweep of the launch directory keeps every host record, whoever owns it, agent-host records included. A
record startup does not clear stays even when its session is not on record. It keeps that session known to the startup
reclaim of orphaned hosts, which removes it only once its host is gone. The agent-host reclaim counts such a session as
known too, settling its record and removing it once its host is confirmed gone (R-45HRB, R-QGMNC).

enforced_by: test:crates/farhelm-supervisor/src/service/launch_artifacts.rs::sweep_launch_dir_keeps_every_host_record,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::startup_clears_earlier_boot_records_before_reloading_sessions,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_reboot_leaves_only_the_scope_to_retry_after_a_failed_restart,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_unreadable_boot_id_preserves_and_recovers_a_tagged_launch,
test:crates/farhelm/tests/e2e/direct_agents.rs::an_upgrade_keeps_untagged_hosts_missing_from_a_restored_database,
test:crates/farhelm/tests/e2e/host_reclaim.rs::a_recorded_host_of_a_session_missing_from_the_database_is_left,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::the_startup_reclaim_clears_a_record_only_agent_launch_once_its_host_is_gone

### R-M9NRD: The record's format line

A record Delete cannot read or decode (a newer release's format, damage) makes Delete refuse and keep the session. It
returns `DeleteNeedsForce` even on an unconditional Delete unless it also found a blocker no override can clear
(R-JTD92). The refusal names the record's path and says Farhelm cannot tell whether what it started still runs. It
advises updating Farhelm on that machine if a newer version wrote the record.

With that kind, and on a Restart or tab Close refused over such a record, explain how to recover. Deleting this session
on its own in the app may offer to delete it anyway. If it's in a sandbox or container created for it, delete that whole
environment from Hosts instead. Advise rebooting the host only when the record's name carries a boot tag (R-CKFZJ), with
the caveat that a container shares the outer machine's boot ID, so restarting the container won't help.
`DeleteSessionOrSeal` gives only the cause. The helm adds the way out.

A directory in a record's place blocks every Delete because even force-delete cannot unlink it. Name the directory and
advise moving it aside. A symlink counts as unreadable. Delete never follows it.

`DeleteSession.force_damaged_records` requires an unconditional guard. It skips only records it cannot read or decode,
logs each path, requires the session-wide marker sweep alongside scope cleanup, checks and ends every other host as
usual and removes the damaged files before the row. A held host still has to be ended even if its record is unreadable.

Delete reads both formats; the format line is the only thing that says which socket directory the recorded name is in,
so a reader that knows only the terminal format refuses an agent record instead of looking for its host among the
terminal hosts.

Why: the host it names may still run.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/host_launch.rs::the_launch_record_round_trips_and_refuses_anything_else,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_agent_launch_record_round_trips_and_refuses_other_formats,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::delete_refuses_an_unsafe_agent_launch_record_before_tearing_anything_down,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_tab_with_a_damaged_record_names_it_and_explains_how_to_delete,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::force_requires_unconditional_consent,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::force_delete_unlinks_a_tagged_symlink_without_following_it,
test:crates/farhelm-supervisor/src/service/teardown.rs::force_delete_requires_the_marker_sweep_and_a_working_manager,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_gone_tab_and_a_frozen_tab_beside_damage_get_the_right_confirmation,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::delete_refuses_an_unreadable_launch_record_and_keeps_the_session,
review

### R-MARCS: Settling unheld records

Each record whose socket no runtime holds is settled as a retried create settles its own, all of them at once: its
recorded first stage is waited for and then ended with the verified signal, so a start a crashed supervisor left half
done cannot bind its socket after Delete looked. A socket nothing serves is gone only once no live process names it (a
forked second stage may still be on its way to binding).

A handle that kept the process its runtime adopted after a failed reconnect counts as the runtime holding its socket,
here and wherever this contract speaks of a host no runtime holds. Its record is not settled, whatever serves the socket
now is neither read nor judged (R-EEMBV, R-JTD92), and only the adopted process is ended (R-FYA95). Whether a guarded
Delete may go ahead over it is decided by R-NNGTQ for the main terminal and R-FECXS for a tab.

enforced_by: test:crates/farhelm/tests/e2e/host_creates.rs::deleting_a_session_fences_its_unbound_recorded_start,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::delete_after_a_failed_readoption_ends_the_adopted_host_and_no_replacement,
review

### R-FDKYK: Nothing at the socket

After settling, what the recorded socket holds decides. When nothing serves it there is nothing to end, and a socket
file a killed host left is removed, after judging it gone again first.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::delete_removes_the_socket_file_a_killed_recorded_host_left

### R-EEMBV: Another terminal's host

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_record_naming_another_sessions_host_refuses_and_touches_nothing,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::delete_refuses_an_unsafe_agent_launch_record_before_tearing_anything_down,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_unconditional_delete_refuses_a_host_its_runtime_found_foreign_before_teardown

### R-JTD92: A recorded socket that does not answer usefully

For an in-place Replace with consent to end an agent Farhelm can't judge, apply the same checks and limits as
unconditional Delete to agents' hosts only. Never apply either Delete override (R-FWBYQ).

A recorded host may be stopped, wedged, busy or speaking another protocol. For a terminal host even a valid `Info` with
a tag this build cannot read counts as no useful answer. If the process is known (the connection's peer credentials or
the process naming the socket), an unconditional Delete ends it by the verified signal (R-BY6RJ) after the sweep,
without connecting again. A guarded Delete for an ended agent or a matched failed run does the same when the warning
covered all tabs and the record is a tab's (R-WBJ5C). Any other guarded Delete refuses, since whether the program runs
cannot be told. The unreadable host gives the sweep no root, so the program is reached by the marker sweep, the scope
kill and its hangup. A tab that a handle still holds follows R-FECXS.

For an unreadable tab record's host, Delete checks the candidate's command line against the full socket path before
sealing or sweeping. The signal checks it again. A tab hidden after losing its host still holds up a guarded Delete
while the host may run, even if another listed tab brought up the warning (R-9BG71).

Delete refuses if it cannot identify the process. A recorded agent host that answers with a valid `Info` whose tag this
build cannot read stays refused even on unconditional Delete (R-FYA95;
`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-BQ832).

This applies to a recorded agent host that no runtime holds as it does to a terminal host. The host the session's
runtime drives is judged by the runtime's status instead (R-FYA95): one whose tag the runtime found foreign or cannot
read (a newer Farhelm's) refuses every Delete before teardown, and one it is still retrying lets a Delete with consent
to stop the agent go on, whose end of that host then keeps the session for a retry if it does not confirm. The exception
is a runtime held back because its socket directory is refused (R-9K9QQ): the check of its launch record refuses that
directory too, so every Delete refuses before teardown until the directory is private again.

A guarded Delete refused only over what an unconditional Delete can end returns `DeleteNeedsUnconditional`. Check every
recorded host before deciding. An unreadable record takes precedence (`DeleteNeedsForce`, R-M9NRD). Neither kind applies
when a blocker no override can clear is also known, including a changed failed run or a live agent or tab the user did
not agree to stop. A `DeleteSession` refusal with either kind names the cause and the way out in R-M9NRD.

There is one exception to checking every host. When a launch was never confirmed and has no known terminal, a Delete
that requires an ended agent checks the socket directories and reads the records without settling them or contacting
hosts. Settling could end the agent that is starting (R-MARCS, R-SBZ3E). A blocker only settling can reveal can still
refuse the confirmed Delete.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::an_unconfirmed_launch_with_a_live_tab_refuses_a_tabless_delete,
test:crates/farhelm-supervisor/src/service/core/tests/replace_lost.rs::a_silent_host_without_a_known_process_refuses_replace,
test:crates/farhelm-supervisor/src/service/core/tests/replace_lost.rs::replace_ends_a_terminal_with_an_unreadable_tag,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::an_unconfirmed_launch_offers_no_delete_override_during_a_manager_timeout,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_recorded_host_that_cannot_be_read_is_guarded_and_signalled,
test:crates/farhelm/tests/e2e/host_creates.rs::stop_refuses_an_unconfirmed_start_and_leaves_it_for_delete,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_gone_tab_and_a_frozen_tab_beside_damage_get_the_right_confirmation,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::delete_refuses_an_unreadable_launch_record_and_keeps_the_session,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_record_naming_another_sessions_host_refuses_and_touches_nothing,
test:crates/farhelm-supervisor/src/service/session_hosts.rs::an_unreadable_record_needs_tab_consent_and_tab_provenance,
test:crates/farhelm-supervisor/src/service/session_hosts.rs::an_unanswered_tab_record_requires_a_process,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_refused_terminal_directory_blocks_every_delete_before_contact,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_frozen_tab_at_restart_is_listed_and_deleted_only_when_covered,
test:crates/farhelm/tests/e2e/host_tabs.rs::close_and_confirmed_delete_end_a_tab_with_an_unreadable_tag,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::delete_refuses_an_unsafe_agent_launch_record_before_tearing_anything_down,
test:crates/farhelm/tests/e2e/host_terminals.rs::a_stopped_recorded_host_is_guarded_and_then_signalled,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_stopped_earlier_agent_host_is_guarded_and_then_signalled,
review

### R-FYA95: How hosts are ended

When an in-place Replace has consent to end an agent Farhelm can't judge and Farhelm lost track of that agent, it ends
agents' hosts only, as an unconditional Delete would. Never end a tab. Refuse if an agent's record names a socket held
by a tab or another session (R-FWBYQ).

After the sweep, and before the attachment lock, every host is ended at once: the agent's through its runtime's
`Shutdown`, then, whenever that does not confirm the end (its 15-second bound ran out, the runtime had ended, or an
earlier Delete had stopped it), the verified signal to the process the runtime adopted, which the runtime keeps from its
adoption whatever happens to it since. Never whatever now serves the socket: a process renamed over the socket is
neither shut down nor signalled, and its socket file stays.

On Linux, a scope still loaded after its SIGKILL normally refuses the Delete with the hosts untouched. When a responsive
user manager confirms it is still loaded and the sweep found only other users' processes, with no manager or inspection
error, Delete ends the hosts first and decides afterwards whether those processes and every such scope are gone
(R-TMNM3).

A verified recorded terminal host tagged for this session that no runtime holds (an earlier generation's agent, a tab
whose launch the supervisor never finished) has its running child pinned as a sweep root over the connection its tag was
checked on, before the sweep (`crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`, R-KQHJK; R-E9QT5), and is shut
down over that same checked connection, never a new one, so a host bound at the socket since is never the one ended.

A recorded host, terminal or agent, that did not answer usefully before teardown is ended by the verified signal to its
known process on a Delete that let it through (R-JTD92). For a tab's record this includes a guarded Delete whose warning
covered all tabs.

Delete verifies direct-agent hosts before teardown without displacing the active runtime. After the sweep it sends
`Shutdown` to each verified host over the checked connection, which hangs up the agent's process group, and waits for
the host's process (or socket) to end (`crates/farhelm-supervisor/src/hosts/CONTRACT.md`, R-SCC4F), falling back to the
verified signal to that connection's process when `Shutdown` fails or the host lingers. One whose end is still not
confirmed counts as ended only when a fresh look then finds it gone; one that answers that look is never shut down over
it. The host the session's runtime drives is not contacted before teardown: the runtime's status speaks for it, and its
runtime tracks the process it adopted. Once the runtime has closed Delete connects to that host, checks that its tag
names this session, and ends it over that connection as above; if it no longer answers usefully, the verified signal
goes to the adopted process (for a runtime reopened after a failed Restart or Delete, the one the closed runtime had
adopted, until it adopts the host itself), or, with neither, on an unconditional Delete to the process found serving its
socket (R-JTD92); otherwise the session is kept for a retry. A direct agent host whose tag names another session or
cannot be read is neither shut down nor signalled: found before teardown, it makes Delete refuse with the session whole;
found by the runtime (which then stops trying it), it makes every Delete refuse before teardown; found only at that last
connection, the session is kept for a retry.

enforced_by:
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_rechecks_a_loaded_scope_after_ending_the_host,
test:crates/farhelm-supervisor/src/service/core/tests/replace_lost.rs::a_changed_chat_tag_at_shutdown_keeps_the_new_peer_alive,
test:crates/farhelm-supervisor/src/service/core/tests/replace_lost.rs::replace_ends_a_silent_chat_host,
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_reports_the_surviving_process_and_container,
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_requires_the_blocked_scope_to_retire,
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_preserves_the_host_on_a_manager_or_inspection_fault,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::delete_after_a_failed_readoption_ends_the_adopted_host_and_no_replacement,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_delete_after_a_failed_one_ends_a_host_that_stopped_answering,
test:crates/farhelm/tests/e2e/host_terminals.rs::delete_ends_the_adopted_host_and_never_one_that_replaced_it,
test:crates/farhelm/tests/e2e/host_tabs.rs::close_and_confirmed_delete_end_a_tab_with_an_unreadable_tag,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_stopped_earlier_agent_host_is_guarded_and_then_signalled,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_unconditional_delete_signals_its_runtimes_stopped_agent_host,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_unconditional_delete_signals_a_stopped_host_its_runtime_never_adopted,
test:crates/farhelm/tests/e2e/host_terminals.rs::delete_ends_a_stopped_host_agent_with_the_verified_signal,
test:crates/farhelm/tests/e2e/host_creates.rs::delete_ends_an_encoding_runtimes_host_by_its_process_after_a_rename,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::delete_refuses_an_unsafe_agent_launch_record_before_tearing_anything_down,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_unconditional_delete_refuses_a_host_its_runtime_found_foreign_before_teardown,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_delete_counts_an_earlier_host_that_died_after_its_check_as_ended,
review

### R-1THJK: Hosts with no adopted process

A terminal host the supervisor holds no adopted process for (a failed create's start, a platform that named no peer) is
shut down over a new connection only when its tag names the session. The others are ended as R-FYA95 says, and then the
socket file a signal leaves is removed. Direct-agent hosts use R-FYA95.

enforced_by: review

### R-DMQQK: Startup placeholders

A session whose agent terminal is a startup placeholder (a host a restarted supervisor could not adopt) has no runtime:
the launch record naming its socket is settled like any other. A placeholder no record names is ended only when the host
at its socket answers with a tag naming the session (then it is counted as an open tab if its tag names a tab (R-FECXS),
rooted (R-QNMRT) and shut down over that same checked connection (R-FYA95)); anything else there keeps the session and
is never signalled.

A confirmed force-delete skips a placeholder that stands only for an unreadable record and so has no socket name,
without signalling anything. One with a socket name keeps the rule above.

Why: nothing but the socket's name ties that process to the session.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::delete_settles_the_record_of_a_startup_placeholders_socket,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::force_delete_checks_a_tab_placeholder_after_record_damage,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_foreign_tab_placeholder_blocks_delete_after_record_damage,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::an_unreadable_launch_record_leaves_its_session_unavailable,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::delete_never_signals_an_unrecorded_placeholders_unreadable_socket

### R-GPRZM: Delete's three budgets

Beyond R-A2RY0 (Delete fails visibly when cleanup cannot be confirmed): settling the records gets 60 seconds, and ending
the hosts another 60 seconds of its own, so the sweep and the rest of the teardown between them count against neither. A
record not settled, or a host not confirmed ended, within its budget or at all, keeps the session and its records for a
retry, except for a record skipped under R-M9NRD and a host known only through it. Ending a directly integrated agent's
agent hosts then gets a budget of the same length of its own. A Delete that fails after closing a directly integrated
agent's runtime (to end its host) starts a runtime on the same host again, so the kept session can still be watched,
stopped and deleted.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::deleting_a_sessions_hosts_gives_up_at_its_deadline_and_keeps_the_session,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::delete_refuses_an_unreadable_launch_record_and_keeps_the_session,
test:crates/farhelm-supervisor/src/service/session_hosts.rs::the_bounded_join_gives_up_at_its_deadline,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_delete_reopens_a_runtime_it_closed_before_its_link_says_so

### R-6BWN3: Viewers hear the Delete

A host's grid stream ends with its host, before Delete takes the attachment lock to detach the session's viewers. So
until a Delete has detached them (or returned), every natural verdict of a stream of that session ("session terminal
ended", a failed stream or input) waits (`Supervisor::deletes_in_progress`, one entry per session, added under its
lifecycle claim). The viewer then hears the Delete's notice: "session deleted", or, when the Delete failed after
detaching it, why it failed.

Exceptions: only when the Delete failed before detaching the viewer is the natural verdict sent; a stall detach does not
wait.

A directly integrated agent's viewers use the same attachment machinery. Delete closes the agent's runtime first, which
ends its viewers' streams; their verdicts wait for the Delete the same way.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::a_natural_detach_waits_for_its_sessions_delete_to_be_over,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::delete_while_attached_detaches_the_client, review

### R-75GZX: What Delete does not reach

Delete misses a host known only by a record deleted by hand or skipped by a confirmed force-delete (R-M9NRD). A recorded
host that answers nothing can get the verified signal but gives no sweep root (R-JTD92), and a recorded agent host
answering with a tag this build cannot read makes Delete refuse (R-FYA95); and a read stuck in the kernel holds one
thread until it returns.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::an_unreadable_launch_record_leaves_its_session_unavailable,
review

### R-1P2ZG: Undeletable until a person acts

Known gap: these keep a session undeletable until a person deals with them: a recorded socket no runtime holds (R-MARCS)
serving another terminal's host; an unrecorded startup placeholder whose socket is served by an unexpected host
(R-DMQQK); a recorded host whose process is not known, whose command line the verified signal rejects (it does not end
with `--socket` and that socket's path), or that survives SIGKILL; a recorded host whose child runs but cannot be read
to pin it; a recorded host whose socket directory is refused (R-9K9QQ), until the directory is private again; a recorded
agent host no runtime holds answering with a tag this build cannot read or that is not the session's, an agent host
whose tag the session's runtime found foreign or cannot read (R-FYA95); and a root process of another user, such as an
agent started through `sudo`, that a process sweep (R-V41AF) finds running and that survives the end of its terminal or
agent host, until someone ends it. On Linux that includes such a process in a session's scope, and a scope it blocked
that is still loaded, or cannot be checked, after the hosts have ended.

A directory in place of a record blocks deletion until moved aside (R-M9NRD). A terminal runtime that lost its
connection without learning its process needs a fresh answer identifying the host. If its socket is gone too, deletion
stays blocked until the supervisor reloads the session.

A record that cannot be read or decoded keeps Replace, bulk Delete, an agent's Delete and an environment session's
Delete refusing (R-M9NRD). Even where unconditional Delete could end a known process, Replace, bulk Delete or an agent's
Delete requiring no open tabs can keep refusing while a recorded host is unreadable (R-JTD92, R-9BG71). This includes a
main placeholder after a supervisor restart. Retrying with the same evidence still cannot rule out a tab. A warning
covering the tabs suffices for a verified frozen tab even after a supervisor restart, but a hidden tab whose adopted
host may still run can still block a guarded Delete (R-FECXS). When the app shows a direct agent's Error without showing
that the agent ended, an unidentified failed run blocks its Replace, bulk Delete and environment session Delete
(R-JGQCF).

A recorded agent host no runtime holds that does not answer usefully, though its process is known (a terminal host of
another launch generation, or another run's agent host of a direct agent), keeps a bulk Delete or an agent's Delete of a
session outside a disposable environment refusing when the request requires an ended agent or a matching failed run,
since whether a run still runs there cannot be told (R-9BG71, R-JTD92); a Replace's deletion of the original is refused
the same way. No Restart reaches it: a terminal host's Restart leaves an earlier generation's record to Delete
(`crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`, R-R68CG) and refuses over a later one it cannot
settle, as a direct agent's Restart refuses that host
(`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`, R-RZ3CE). Only an unconditional Delete or an
in-place Replace with consent to end an agent Farhelm can't judge ends it (R-JTD92). A session in a sandbox or container
is deleted with consent to stop its agent unless its row shows a directly integrated agent's Error whose agent is not
shown as ended, when that consent is limited as R-9BG71 says (R-KDK57), and one showing Error can still be removed with
its environment (R-9953G, R-0RC7R).

In the cases in the last two paragraphs, a single session's Delete in the app, except an environment session's, offers
recovery with a warning (R-9BG71). A force-delete skips unreadable records (R-M9NRD). An unconditional Delete can end a
host with a known process or a failed run the supervisor cannot identify (R-JTD92, R-JGQCF). Startup clears records
whose names carry an earlier boot (R-CKFZJ).

enforced_by: test:crates/farhelm-supervisor/src/service/teardown.rs::delete_reports_the_surviving_process_and_container,
test:crates/farhelm-supervisor/src/service/core/tests/replace_lost.rs::a_silent_host_without_a_known_process_refuses_replace,
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_requires_the_blocked_scope_to_retire,
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_keeps_the_session_when_a_foreign_survivor_outlives_its_hosts,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_record_naming_another_sessions_host_refuses_and_touches_nothing,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::delete_roots_an_unreadable_hosts_child_and_keeps_the_session_if_the_host_may_run,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_direct_session_behind_a_refused_socket_directory_is_kept_until_the_directory_passes,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_refused_terminal_directory_blocks_every_delete_before_contact,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_tab_with_a_damaged_record_names_it_and_explains_how_to_delete,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_stopped_earlier_agent_host_is_guarded_and_then_signalled,
test:crates/farhelm/tests/e2e/host_terminals.rs::a_stopped_recorded_host_is_guarded_and_then_signalled, review

### R-8R2J8: Markers are hints

Beyond R-EMBB6 (the markers are part of what running sessions hold across versions): the environment markers
(`FARHELM_SESSION_ID`, `FARHELM_AGENT_ID`, `FARHELM_TAB_ID`) are process-ownership hints, not authenticated credentials.
Nothing older than the markers themselves is promised beyond the legacy case of a process with only the session marker
(R-2YZEB).

enforced_by:
test:crates/farhelm/tests/e2e/marker_model.rs::a_session_marked_process_with_no_kind_marker_is_still_reaped_by_stop,
review

### R-SRER9: A sweep passes over its own supervisor

This holds also when that supervisor carries the session's markers or was started by a process of the session, as when
the desktop app was opened from inside one. Processes below the supervisor are swept when they carry the session's
markers or descend from one of the session's recorded roots without the supervisor in between.

Accepted: on Linux, stopping the systemd scope of the enclosing session's agent or shell tab (R-CEY1Z) ends a desktop
app and local supervisor started manually in it, along with any terminal or agent hosts the nested supervisor started in
that scope (R-SCDAF). Sessions with hosts outside that scope survive in their own scopes and reconnect when Farhelm
reopens (R-FF6BP).

Why: a sweep that signals its own supervisor stops or freezes the service managing every other session. Excluding it
from the portable sweep is cheap. Starting the Farhelm desktop app or any other Farhelm component manually inside a
Farhelm session is unsupported (R-EF0DR). Farhelm does not attempt to isolate nested scopes.

enforced_by: test:/crates/farhelm-supervisor/src/service/sweep.rs::a_sweep_passes_over_the_supervisor_running_it

### R-JGQCF: Stop's guards

Stop checks the agent's ID and each requested guard under the lifecycle claim before recording intent or signalling
anything (R-9BG71). Only a Stop card that couldn't describe its target can omit the check. An absent ID in a checked
request requires the session's first agent.

`StopSession.refuse_if_tabs_open` requires a successful listing with no open tabs. A tab hidden because its socket
disappeared still counts as open until its host is confirmed gone or its shell has exited. This covers both placeholders
and adopted tabs.

Removing a live tab's private socket file externally is unsupported (R-EQ4P1). On Stop, only `refuse_if_tabs_open`
checks for hidden tabs. A Stop that counts another visible tab and leaves that flag false skips this check and can end
the hidden live shell too. Automatic cleanup's live placeholder check also excludes adopted tabs whose sockets were
removed (R-7FHN1).

`refuse_if_agent_running` requires authoritative evidence that the agent has ended, including for an entry without a
terminal. `refuse_if_working` independently refuses to stop a live agent reporting work under Restart's rule (R-ZHVGQ).
Use the supervisor's current reading, including work in the background while a directly integrated agent waits for an
answer. Read that agent's foreground and background activity together from its core while there is one. When Stop
proceeds against a live directly integrated agent, block new input on that runtime (except stops confined to the queue,
R-HCKBW) under the same lock, without releasing it between the check and the block
(`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-BYFGV). This refuses a racing prompt before it can start
work that Stop would immediately end. Release the block if Stop refuses or fails before the reap completes, including a
failed intent write or an unconfirmed sweep. Once reaped, keep it until the exit is observed. A refusal leaves the agent
and all its tabs alone. All three flags default to false on the wire and are omitted when false.

A direct agent can keep running after its protocol fails. The app sends `failed_run` for a direct-agent Error whose
listing does not show `agent_ended`; one listed with it takes the ended-agent guard like any ended agent. `failed_run`,
when present, requires the same identified failure as the one displayed, and keeps matching once that run's agent has
ended, so a request sent while the agent still showed alive is not refused for the exit alone. An unknown identity never
matches except for an in-place Replace with separate consent when the run was shown as unknown and the host still
reports a failure it can't identify (R-FWBYQ). The identity follows the verified agent host tag (R-KMFRF), even after
the agent exits or a failed Restart advances the row's generation and restores that host. An unreadable checkpoint can
still leave that identity available for Delete. Stop refuses with the cause (R-BQ832). If the host has no checkpoint or
its tag fails validation, a fresh listing can still lack that identity. A guarded Delete from that Error row refuses. If
an unconditional Delete could end everything in the way, it refuses with `DeleteNeedsUnconditional` and the app asks for
unconditional consent for that session alone. The app's Stop, Replace, bulk Delete and environment session Delete stay
blocked (R-9BG71). An agent's Delete or Replace never retries with broader consent. Its card describes what it may stop
without displaying a particular failed run (R-WEFWM, R-2TJWS). A tag that names another session or cannot be read blocks
every Delete (R-EEMBV, R-FYA95). An unknown run in the request when the supervisor can identify one or the row now shows
something else is a plain conflict. A fresh listing can supply the right guard.

A retained create refusal without a host, and a recorded launch error whose host the runtime finds gone before adoption
(R-1PMHJ), have no run to identify; both list `agent_ended` (`crates/farhelm-supervisor/src/service/status/CONTRACT.md`,
R-CF6Z6), so the app's guards for them are the ended-agent ones, and a run guard naming any run is refused as
unidentified. An unreadable host proves no absence.

The run check is independent of the tab guard. Once the run matches, Delete still checks the hosts under the request's
tab guard (R-9BG71, R-FECXS, R-JTD92). An unreadable recorded agent host, an unreadable held tab without an adopted
process or a hidden tab whose adopted host may still run refuses Delete. A warning covering all tabs lets verified
unreadable tabs through. Without it, any open or unreadable tab refuses. A matched run whose host has gone since takes
the ended-agent check.

enforced_by: test:crates/farhelm-proto/src/lib.rs::stop_and_delete_json_shapes_are_pinned,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::unconfirmed_stop_rechecks_terminal_work,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::unconfirmed_stop_rechecks_direct_background_work,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::guarded_stop_refuses_a_racing_prompt,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::failed_stop_reopens_input_before_its_error_reply,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::failed_outcome_write_keeps_the_stop_committed,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::stale_stop_leaves_live_input_open,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::unreadable_stop_precedes_stale_run,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::stop_sees_a_turn_before_the_runtime_publishes_it,
test:crates/farhelm/tests/e2e/terminal_tabs.rs::stop_tab_consent_is_checked_for_host_tabs_and_for_an_ended_agent,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::closing_a_gone_placeholder_needs_tab_consent_before_stop,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::closing_a_placeholder_rechecks_an_exit_after_a_failed_sweep,
test:crates/farhelm/tests/e2e/terminal_tabs.rs::ended_agent_stop_consent_refuses_a_restarted_host_agent,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_failed_run_guard_spares_a_replacement_even_when_it_fails_the_same_way,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_recorded_direct_launch_error_remains_deletable_after_its_host_is_gone,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_recorded_error_allows_delete_only_for_the_verified_agent_with_an_unreadable_checkpoint,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_run_guard_sent_before_its_agent_ended_still_matches_that_run,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_run_delete_ends_verified_frozen_tabs,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_run_delete_refuses_unverified_hosts_before_sealing,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_retained_direct_start_failure_lists_its_agent_ended_and_deletes_as_ended,
review

### R-2ABHP: Every Stop refuses a terminal-less unconfirmed launch

Beyond R-Y0HXW (Stop refuses a never-confirmed launch with no main terminal): apart from its guards, an agent-approved
Stop is unrestricted. Every Stop, guarded or not, refuses an unconfirmed launch that has no main terminal, with the
error `terminal_less_launch_may_be_live`.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::stop_refuses_an_unconfirmed_terminal_less_launch_whoever_asks,
test:crates/farhelm/tests/e2e/host_creates.rs::stop_refuses_an_unconfirmed_start_and_leaves_it_for_delete

### R-EY962: Stop guards are not additive

Protocol 70 gates the tab and ended-agent flags on Stop. Protocol 104 gates `failed_run` and protocol 128 gates
`refuse_if_working`. Protocol 136 gates the agent's ID. These changes require compatible peers despite the decode
defaults. A peer that omits or ignores a guard can close tabs, stop a replacement or interrupt work the user never
agreed to stop.

enforced_by: review

### R-R9KTJ: Stop's tabs and its notice

Beyond R-PHXYW (a tab that cannot be closed does not stop the others, and the reply names it): Stop includes
dead-but-unreaped tabs, attempts the other tabs after one tab's close fails, and returns the unresolved cleanup in
`SessionStopped.notice`. When a session's tab records could not be listed at startup (R-06A3M), Stop without the no-tabs
guard closes the tabs it knows and says in the same notice that others could not be checked. The GUI shows that notice
through its ordinary per-session action result, or, for a plain Stop in the app whose reply had already timed out, in
the notices bell (R-PHXYW).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::unread_tabs_keep_a_stopped_agent_unknown_until_checked,
test:crates/farhelm/tests/e2e/terminal_tabs.rs::stopping_the_agent_closes_a_host_tab_and_its_daemonized_child, review

### R-EJ80N: Teardown waits out a timed-out probe

After a scope probe timed out, Stop and tab close on a session or tab whose scope is recorded (a scoped launch row, or a
tab whose host's tag records a scope) wait out the one-minute re-probe interval (R-YR8KD): they refuse until a minute
after the latest probe that timed out, and the periodic reaping of dead tabs warns on each failed attempt for the same
reason. Delete does the same, with or without a recorded scope, since it lists the session's scopes from the manager. So
does a close of a startup placeholder whose tag was never read, on a platform with scopes, since the tab may have one
(R-V4D35). They do not probe again for each such request. A retry after the minute probes again and succeeds once the
manager answers. Restart is a launch, so it probes again at once, before it stops anything, and any answer it gets ends
the wait for the others too.

Why: a scope that cannot be checked is an unconfirmed cleanup; probing again for every teardown would cost up to the
probe's 15 seconds each while the manager stays slow, which is what the minute exists to avoid, and a timed-out probe is
rare.

enforced_by: test:crates/farhelm-supervisor/src/scope.rs::a_timed_out_probe_is_retried_after_the_interval_not_cached,
test:crates/farhelm-supervisor/src/service/core/tests/user_manager.rs::closing_a_placeholder_with_an_unread_tag_requires_both_sweeps,
test:crates/farhelm-supervisor/src/service/core/tests/user_manager.rs::closing_a_gone_placeholder_hides_it_and_retries_only_the_sweep,
test:crates/farhelm-supervisor/src/scope.rs::a_new_timeout_restarts_teardowns_wait_and_a_definite_negative_ends_it,
test:crates/farhelm-supervisor/src/scope.rs::a_start_reprobes_any_negative_at_once_and_teardown_shares_the_answer,
test:crates/farhelm-supervisor/src/service/core/tests/user_manager.rs::a_terminal_agents_restart_is_refused_before_the_stop_without_a_user_manager,
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_refuses_over_a_manager_it_could_not_ask, review

### R-HGZ4T: Who may send the environment Delete

The helm sends `ControlMsg::DeleteSessionOrSeal` (protocol 76) only over its full-authority connection; a
session-authenticated connection's request is refused like a create.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::restricted_dispatch_refuses_an_off_list_message_and_any_create

### R-Z0BR3: A busy environment

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::a_delete_that_cannot_get_its_locks_in_time_refuses_and_changes_nothing

### R-YNYEV: Sealed and NotFound answers

A supervisor already sealed answers `Sealed` to any such request, whether or not the session still exists. An unsealed
one that does not find the session answers `NotFound`, which the helm reads as an earlier attempt having deleted only
that session.

An ordinary Delete (`DeleteSession`) answers `NotFound` only when the supervisor has no such session, and before it
touches anything. Every other refusal or failure uses another kind, because Replace takes `NotFound` as proof that its
source is gone (`crates/farhelm-helm/src/sessions/CONTRACT.md`, R-WBB7X).

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::a_missing_session_on_an_unsealed_supervisor_is_not_found,
test:crates/farhelm-supervisor/src/service/handlers.rs::a_repeat_during_post_seal_cleanup_answers_sealed_at_once,
test:crates/farhelm-supervisor/src/service/handlers.rs::the_last_sessions_delete_seals_and_refuses_every_new_session_or_run,
review

### R-5HNEH: The seal decision

Beyond R-NE49M (the last session's Delete seals the sandbox, counting sessions still launching or restarting): after
teardown's read-only preflight, one store transaction counts the other rows in `sessions` and, when there are none, sets
`supervisor_meta.sealed`. Rows in any state count: a `Launching` row is written before its terminal starts, and a
Restart keeps its row while its entry is off the in-memory map. A pending reservation with no row is not counted.

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::the_seal_counts_every_other_row_and_is_written_only_when_none_remain

### R-51R52: A failed seal write

enforced_by: review

### R-7B71B: Concurrent creates

A create holds directory admission until its launch settles, so counting under directory admission means it is either
counted or refused.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::a_delete_waits_for_a_create_holding_directory_admission_and_counts_it,
test:crates/farhelm-supervisor/src/service/handlers.rs::a_delete_waits_for_the_sessions_agent_request_and_counts_what_it_created

### R-S3E58: A non-final Delete

Beyond R-NZZMZ (only the chosen session goes, its checkout discarded rather than trashed): the checkout's last reference
is renamed into the trash folder for immediate removal and never listed as a recoverable archive; until the removal
finishes, Trash lists it as a removal in progress or a failed one (R-VBMDN, R-M3446). A checkout another session still
uses stays, as it does for any Delete.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::a_delete_with_other_sessions_left_removes_only_that_one_and_counts_the_rest,
test:crates/farhelm-supervisor/src/service/teardown.rs::environment_deletes_discard_or_abandon_only_a_checkouts_last_reference

### R-BDF96: A final Delete

A teardown failure after the seal becomes the reply's notice: the environment's destruction ends what remains, and the
sealed supervisor refuses to restart the session.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::a_teardown_failing_after_the_seal_still_answers_sealed,
test:crates/farhelm-supervisor/src/service/handlers.rs::the_last_sessions_delete_seals_and_refuses_every_new_session_or_run

### R-0HSCX: Retired Podman cleanup is confirmed or retried

A retired Podman session is one from the old supervisor-outside container model (R-WKW9D). A host without Podman has
nothing left to remove (R-DVWP3); any other cleanup that is not confirmed keeps the session for retry.

enforced_by: test:crates/farhelm-supervisor/src/container.rs::only_confirmed_absence_releases_the_cleanup_fence,
test:crates/farhelm/tests/e2e/containerized_sessions.rs::retired_session_delete_keeps_stored_compatibility_and_confirms_absence
