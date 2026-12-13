+++
summary = "Terminals across supervisor restarts: orderly-stop checkpoints, reload matching by tag and socket, unavailable handles, tab recovery, startup reclaim that never costs a live terminal after a database rollback, ending the old private tmux server."
depends = ["crates/farhelm-supervisor/src/direct_agent","crates/farhelm-supervisor/src/hosts","crates/farhelm-supervisor/src/hosts/terminal","crates/farhelm-supervisor/src/launch","crates/farhelm-supervisor/src/procs","crates/farhelm-supervisor/src/service/core/host_launch","crates/farhelm-supervisor/src/service/status","crates/farhelm-supervisor/src/service/sweep","crates/farhelm-supervisor/src/store"]
implements = ["durability-and-upgrades","terminal-core","terminal-tabs","direct-agents"]

[[owns]]
path = "crates/farhelm-supervisor/src/service/core/host_handover.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/farhelm-supervisor/src/service/core/host_reclaim.rs"
tag = "move"
reason = "startup reclaim of unattributed hosts; to service/core/host_handover/"

[[owns]]
path = "crates/farhelm-supervisor/src/service/core/old_terminals.rs"
tag = "move"
reason = "ending the old private tmux server at startup; to service/core/host_handover/"

[[owns]]
path = "crates/farhelm/tests/e2e/host_reclaim.rs"
tag = "permanent"
reason = "process-level test of this module through the real farhelm binary; stays in the CLI crate's tests"

[[owns]]
path = "crates/farhelm/tests/e2e/old_terminals.rs"
tag = "permanent"
reason = "process-level test of this module through the real farhelm binary; stays in the CLI crate's tests"

[[allowance]]
file = "INTERNALS.md"
kind = "size"
reason = "about 40 rules across three mechanisms (orderly stop and reload, re-adoption, startup reclaim, old tmux server) that move into this module later; splitting needs a module redesign"

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "40 rule summaries come to 7.5 KB, over the 3.0 KB summary cap for a module INTERNALS; left for summary maintenance"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "16 rule summaries come to 3.1 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"
+++

# Terminals across supervisor restarts

What the rest of the supervisor and its users may rely on when a supervisor stops and another starts on the same state
directory: which terminal history survives, what a host that cannot be used looks like, what the startup reclaim of
orphaned hosts may and may not end, and what happens to sessions that ran in the old private tmux server.

## Summary

**History across a stop**

- R-R8EQG: A host without a fresh stop checkpoint keeps its previous snapshot and the retained journal after it, within
  its cap, for the next supervisor to replay.
- R-32BBS: Extreme cumulative resizes on a quiet terminal can exhaust the journal without a checkpoint becoming due,
  losing history on a later recovery (accepted).
- R-HGFB5: A child that exited while no supervisor was attached reads as running until its exit record is replayed;
  reload keeps a durable stop request, so the exit records as stopped by the user.

**Hosts that cannot be used**

- R-6EKEX: A host that may run but cannot be used is never treated as gone. Its unavailable handle records nothing
  durable, lists an unsettled session as unknown and makes verbs refuse. A no-tabs Delete checks a main placeholder's
  socket afresh (Delete rules in R-NNGTQ).
- R-06A3M: Reload finds each stored session's tab hosts by tab record; a usable live host tagged for that session and
  tab is adopted; a host that may run but cannot be used, a tag naming anything else or an unreadable record leaves a
  placeholder that lists the tab and refuses its close (an empty socket in detail).
- R-WQRM7: A running supervisor retries hosts it could not adopt, for passing reasons, after 1 s doubling to 1 min,
  waiting the full reconnect minute after repeated connection loss (details in detail).

**The startup reclaim of orphaned hosts**

- R-ZS4XF: The startup reclaim of orphaned hosts is a maintainer-approved start-up cleanup and is built so that a
  database that went backwards never costs a running terminal.
- R-3PDFZ: A host the reclaim cannot read is never signalled and keeps its socket and record.
- R-QGMNC: A live host of a session only its launch records know is left running, with a warning at every start (an
  agent host: no warning), until stopped by hand (accepted gap; a failed Restart's replacement awaiting its startup
  retry is that retry's: R-SQ6T4).
- R-S9BVK: The reclaim runs within 60 s, discovery included; unfinished or panicked work is dropped, logged and left for
  the next start, and it never keeps the supervisor from starting.
- R-2BBXB: A first stage that never finishes behind a wedged host can exceed the reclaim budget, so reclaiming it may
  take more than one start (known gap).

**Sessions of the old private tmux server**

- R-X6Y2C: A starting supervisor that holds its state directory's claim tries to end that directory's old private tmux
  server (failures in R-VVMEA).
- R-P7ADY: On reload every old-kind row has no terminal: a launching, running or stopping agent becomes interrupted (or
  error by its sentinel) with one `OldTerminalEnded` notice (crash window in R-YWV5Y); an ended agent keeps its outcome.
- R-YWV5Y: A timed-out sweep leaves the rest for Restart or Delete (the conversion commits anyway); a crash after the
  commit can leave a row interrupted without its notice (accepted).
- R-V5RB2: Every supervisor start marks every unresolved `old_terminal` notification resolved.
- R-VVMEA: Any failure while ending the old terminals is logged and never fatal, so a Restart could start a second agent
  beside one still running (accepted); the step's own work has one 15 s budget.

## Rules

### R-R8EQG: Without a fresh checkpoint, the previous one stands

This covers a host whose checkpoint was skipped, did not finish, never got a core, or could not be taken (a sequence
left open, a runtime still replaying): it keeps its previous snapshot and the journal still retained after it, subject
to the host's cap, for the next supervisor to replay.

enforced_by:
test:crates/farhelm/tests/e2e/host_restarts.rs::a_stop_that_ran_out_of_time_leaves_the_previous_snapshot_and_tail,
review

### R-32BBS: Resize-only journal exhaustion

Each applied resize costs 64 bytes at the host but counts toward neither checkpoint threshold. The default 32 MiB cap
takes about 524,288 applied resizes to fill. If those records evict output the live emulator still holds, a later crash,
or an orderly stop that skips its save, can lose that terminal history on recovery. This specific case is accepted.

enforced_by: review

### R-HGFB5: Exits while no supervisor was attached

After the runtime has replayed the exit record, the ticker records the exit, with any never-started classification.
Reload confirms such a session's launch but leaves a durable stop request as it is; it clears the stop request only for
a child the host reports alive.

enforced_by:
test:crates/farhelm/tests/e2e/host_restarts.rs::an_exit_while_no_supervisor_was_attached_is_recorded_with_its_code,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_stop_request_survives_a_restart_whose_replay_has_not_reached_the_exit,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_stop_request_over_a_live_host_child_is_cleared_by_reload

### R-6EKEX: Unusable hosts get an unavailable handle

At reload the causes are no answer, another protocol version, busy, a tag this build cannot read, a tag naming another
launch, a running child whose process cannot be read to pin, a socket directory that cannot be scanned, or a launch
record that cannot be read. Such a host is left as it is. The session holds a handle that answers as unavailable, never
as no terminal, and that handle records nothing durable, not even a launch sentinel, also in later observations.

R-NNGTQ allows an unconditional Delete to end the host. A Delete requiring only that no tabs be open can end an
unreadable main terminal through its adopted runtime and pinned host identity. For a main placeholder after reload or a
failed retry, that Delete must settle its socket (R-DMQQK). A live tab there or an unreadable host still refuses, even
if the placeholder kept a process identity.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::an_unreadable_host_records_nothing_and_its_verbs_refuse,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::an_unreadable_launch_record_leaves_its_session_unavailable,
test:crates/farhelm/tests/e2e/host_restarts.rs::an_unreadable_host_is_left_alone_and_adopted_once_readable

### R-06A3M: Tab hosts across a restart

Tab hosts are found again beside the agent reload, whatever the session's agent runs in. Each tab record of a session
the store holds names a socket, and a live host there whose tag names that session and tab is adopted as recovered into
the session's cell. A host there that may run and cannot be used, a tag naming anything else, or a record that cannot be
read leaves the placeholder; the session's Delete ends it. A socket the scan found nothing at leaves no tab, but only
once its record is settled; a host that comes up then is adopted, and a start that cannot be settled leaves a
placeholder (R-NCAFY).

enforced_by:
test:crates/farhelm/tests/e2e/host_tabs.rs::a_restarted_supervisor_keeps_a_host_tab_attachable_with_its_screen,
test:crates/farhelm/tests/e2e/host_tabs.rs::an_unreadable_tab_host_at_restart_is_listed_refused_and_deleted

### R-WQRM7: Re-adoption retries

Re-adoption retries an agent or tab host that startup could not adopt, or whose runtime became unavailable later, for a
reason that can pass: no answer in time, busy, closed connections, a child that could not be pinned, a socket directory
that could not be scanned, an encode task lost with its emulator. Each next try is scheduled before the try (cap
`READOPT_MAX`). The attempt count is kept for that session and launch (or session and tab id) even after success; a
tab's count survives an agent Restart, whose temporary removal of the session entry keeps the tab cell aside. Every
episode of a connection that kept ending waits at least the runtime's full one-minute reconnect window before its first
try. Healthy launches keep their counts but contribute no wake time.

Why: so re-adoption does not resume a takeover fight at once.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::readoption_backs_off_without_spinning,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::readoption_keeps_attempts_and_waits_out_each_unstable_episode

### R-ZS4XF: The reclaim never costs a running terminal

The reclaim (`crates/farhelm-supervisor/src/service/core/host_reclaim.rs`) is a start-up cleanup the maintainer approved
under R-7NVTN (R-AVBFC). Premise: Delete ends every host a session records before it removes the session's records and
row, every host start writes its record first, and a tab's close ends its host before it removes the record, so a live
host whose session nothing knows is a leftover made by hand. The likelier way a host's session goes missing is a
database that went backwards (removed, replaced, or restored from an older copy, as the desktop app's identity-mismatch
message tells people to do).

Why: such a database is the likely cause of an unknown session, and its terminals must survive.

The agent-host reclaim (R-45HRB) rests on the same premise and the same notion of a known session, so a database that
went backwards costs no running directly integrated agent either.

enforced_by:
test:crates/farhelm/tests/e2e/host_reclaim.rs::a_recorded_host_of_a_session_missing_from_the_database_is_left,
test:crates/farhelm/tests/e2e/host_reclaim.rs::a_missing_database_then_a_new_session_leaves_the_old_hosts

### R-3PDFZ: Unreadable hosts are never reclaimed

A host cannot be read when it gives no answer, is busy, speaks another protocol version, gives no `Info`, carries a tag
this build cannot read, or has a snapshot this build cannot restore. The reclaim learns this by adopting a host before
it ends it, over the connection that read its tag and exactly as a reload adopts a recovered host (which answers the
queries its program asked while no supervisor was attached).

An agent host is unreadable to its reclaim when it gives no answer, is busy, speaks another protocol, or carries a tag
this build cannot read. Its checkpoint is not read: the tag alone decides whose the host is (R-45HRB).

enforced_by: test:crates/farhelm/tests/e2e/host_reclaim.rs::hosts_this_build_cannot_read_are_never_reclaimed

### R-QGMNC: A session only its records know

The warning names the session and the socket and says the database was likely restored, replaced or removed. The session
has no row, so nothing in Farhelm lists or deletes it: it runs until it is stopped by hand, with SIGTERM to the process
serving that socket. The warning repeats at every start meanwhile, and the start after the host ends clears its record.
A failed Restart's replacement whose scope cleanup is still pending is the startup retry's instead (R-SQ6T4, R-3QJK3).
An agent host whose session only its launch records know is left running the same way, without the warning.

Accepted gap: nothing in Farhelm lists or deletes such a session. The maintainer-approved reclaim leaves such a host
running on purpose: its session is known by its launch records so that a database that was removed, replaced or restored
from an older copy costs no running terminal (R-ZS4XF).

enforced_by:
test:crates/farhelm/tests/e2e/host_reclaim.rs::a_recorded_host_of_a_session_missing_from_the_database_is_left

### R-S9BVK: The reclaim's budget

Discovery is a task of its own, and one that does not finish in time ends the reclaim before anything is ended or
removed. After discovery, records, the scan and the endings run at once; what is still running at the budget is dropped,
logged and left for the next start, as is the work of any task that panics (discovery's included). Nothing is retried
while the supervisor runs. The budget is `ORPHAN_RECLAIM_BUDGET`. The agent-host reclaim (R-45HRB) runs beside it under
the same deadline.

enforced_by: test:crates/farhelm/tests/e2e/host_reclaim.rs::a_reclaim_whose_discovery_runs_out_of_time_ends_nothing,
review

### R-2BBXB: A wedged first stage can outlast the budget

Its fence alone can take 40 seconds.

enforced_by: review

### R-X6Y2C: The old tmux server is ended

The old private tmux server is from releases before terminal hosts. Removing the tmux build earlier releases installed
is the provisioning area's.

enforced_by:
test:crates/farhelm/tests/e2e/old_terminals.rs::a_dead_old_agents_scoped_job_is_ended_and_the_session_restarts_in_a_host,
test:crates/farhelm/tests/e2e/old_terminals.rs::with_no_server_the_old_rows_leftovers_and_files_are_cleaned_up

### R-P7ADY: Old rows convert without looking their panes up

The reload takes every old-kind row as having no terminal, in any state, without looking its recorded pane id up. A
converted row is marked interrupted through `Transition::TerminalEnded`, beside the reboot conversion, unless its launch
sentinel makes it an error; its launch artifacts are removed as a settled launch's are. Its `terminal_address` stays as
stored, because the reservation settlement reads a recorded one as evidence that the launch happened.

enforced_by:
test:crates/farhelm/tests/e2e/old_terminals.rs::with_no_server_the_old_rows_leftovers_and_files_are_cleaned_up,
test:crates/farhelm/tests/e2e/old_terminals.rs::a_dead_old_agents_scoped_job_is_ended_and_the_session_restarts_in_a_host

### R-YWV5Y: The old-terminal conversion's windows

A crash between the conversion's commit and the artifact removal and notice after it leaves the row interrupted without
its notice, and its launch files for its Delete. It is startup-only and short, so accepted, like the reboot conversion's
same window.

enforced_by: review

### R-V5RB2: Old-terminal warnings resolve at every start

enforced_by:
test:crates/farhelm/tests/e2e/old_terminals.rs::a_dead_old_agents_scoped_job_is_ended_and_the_session_restarts_in_a_host,
test:crates/farhelm/tests/e2e/old_terminals.rs::with_no_server_the_old_rows_leftovers_and_files_are_cleaned_up

### R-VVMEA: Ending the old terminals is never fatal

The maintainer chose to start anyway and treat old sessions as ended, accepting that a Restart could then start a second
agent beside one still running. The step's own work, the server's end and the sweeps (not the reload's host discovery
between them), has one 15-second budget (`OLD_TERMINALS_DEADLINE`), half the 30 seconds the helm allows a supervisor it
restarted during Update to come back (the helm provisioning's `ATTACH_TIMEOUT`).

Why: the budget keeps a restarted supervisor well inside the time the helm waits for it to come back during Update.

enforced_by: review
