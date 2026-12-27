+++
summary = "Terminals across supervisor restarts: orderly-stop checkpoints, reload matching by tag and socket, unavailable handles, tab recovery, startup reclaim that never costs a live terminal after a database rollback."
depends = ["crates/farhelm-supervisor/src/direct_agent","crates/farhelm-supervisor/src/hosts","crates/farhelm-supervisor/src/hosts/terminal","crates/farhelm-supervisor/src/launch","crates/farhelm-supervisor/src/procs","crates/farhelm-supervisor/src/service/core/host_launch","crates/farhelm-supervisor/src/service/status","crates/farhelm-supervisor/src/service/sweep","crates/farhelm-supervisor/src/store"]
implements = ["durability-and-upgrades","terminal-core","terminal-tabs","direct-agents","sessions-delete"]
implements_rules = ["R-6HGQG","R-9BG71","R-CEY1Z","R-V41AF","R-A2A3P","R-H041Z","R-T1YQK"]

[[owns]]
path = "crates/farhelm-supervisor/src/service/core/host_handover.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/farhelm-supervisor/src/service/core/host_reclaim.rs"
tag = "move"
reason = "startup reclaim of unattributed hosts; to service/core/host_handover/"

[[owns]]
path = "crates/farhelm/tests/e2e/host_reclaim.rs"
tag = "permanent"
reason = "process-level test of this module through the real farhelm binary; stays in the CLI crate's tests"

[[allowance]]
file = "INTERNALS.md"
kind = "size"
reason = "about 36 rules across three mechanisms (orderly stop and reload, re-adoption, startup reclaim) that move into this module later; splitting needs a module redesign"

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "36 rule summaries come to 6.7 KB, over the 3.0 KB summary cap for a module INTERNALS; left for summary maintenance"
+++

# Terminals across supervisor restarts

What the rest of the supervisor and its users may rely on when a supervisor stops and another starts on the same state
directory: which terminal history survives, what a host that cannot be used looks like, and what the startup reclaim of
orphaned hosts may and may not end.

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
  durable, lists an unsettled session (or any session, when the host is of a later launch than the row's) as unknown and
  makes verbs refuse. A no-tabs Delete checks a main startup placeholder's socket afresh (Delete rules in R-NNGTQ).
- R-06A3M: Reload adopts usable live hosts tagged for the recorded session and tab. An unreadable record, wrong tag or
  unusable host that may run leaves a listed placeholder. Close refuses if it cannot verify the host from the record or
  confirm cleanup, with advice by cause (R-KW9AD, R-7KBNE, R-W9PAV; empty sockets and limits on Delete and Restart in
  detail).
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

A row that an older database left behind can have a later launch whose host cannot be read or adopted, whose first stage
has not ended, or to which the row cannot be moved. A launch directory that cannot be listed in full counts as such a
launch for every session, since the listing may have missed the newest record. What the row records may then describe an
earlier launch, so the reload treats the row, in memory only, as launching with no address and no proof that a host is
gone. `serve`'s second reload keeps that treatment with the handle (R-T4JF9). Its unknown is authoritative (R-PR742). A
direct agent's row is treated the same and gets no runtime. A Restart that can read that agent's host again carries its
transcript, after moving the row to its launch so that the new launch takes a later number. A Restart that is refused,
or that fails definitively and is undone (R-C0AHZ), leaves the session treated the same.

R-NNGTQ allows an unconditional Delete to end the host. A Delete requiring only that no tabs be open can end an
unreadable main terminal through its pinned host process identity from adoption (including a handle kept after a failed
re-adoption retry). For a main startup placeholder with no adopted process identity, that Delete must settle its socket
afresh (R-DMQQK); a live tab there or an unreadable host still refuses.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::an_unreadable_host_records_nothing_and_its_verbs_refuse,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::an_unreadable_later_terminal_launch_is_unknown_whatever_the_backup_says,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_unreadable_later_direct_launch_is_unknown_whatever_the_backup_says,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_carries_a_later_launch_that_was_unread_at_the_start,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_restart_keeps_the_history_of_a_session_the_start_could_not_judge,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::an_unreadable_launch_record_leaves_its_session_unavailable,
test:crates/farhelm/tests/e2e/host_restarts.rs::an_unreadable_host_is_left_alone_and_adopted_once_readable

### R-06A3M: Tab hosts across a restart

Tab hosts are found again beside the agent reload, whatever the session's agent runs in. Each tab record of a session
the store holds names a socket, and a live host there whose tag names that session and tab is adopted as recovered into
the session's cell. A host there that may run and cannot be used, a tag naming anything else, or a record that cannot be
read leaves the placeholder. A user's Close, Stop's tab close and the session's Delete each settle it afresh from its
record. They end a verified tab host (R-KW9AD for a close, R-JTD92 for Delete) and refuse a damaged record (except on a
confirmed force-delete, R-M9NRD), another terminal's host (R-EEMBV, R-W9XEF), an unknown process, a refused socket
directory (R-9K9QQ) or a start that cannot be settled.

A refused close names the remedy that fits the cause. For an unreadable record, damaged or in a newer release's format,
it names the record, says Farhelm cannot tell which host belongs to the tab and gives the recovery advice in R-M9NRD.
For a tag, protocol or snapshot version newer than this build's it advises a newer version of Farhelm. Where the cause
may pass (R-WQRM7) it advises waiting and closing again. Otherwise, for a host that does not answer or whose tag cannot
be read, with a known process, it says that deleting the session may end the tab, whether or not the agent has ended.
When the main program still runs, it says Delete also ends that agent or shell. It never promises that Delete will
succeed, since another record of the session may be unreadable (R-M9NRD). With no remedy to advise, it says at most that
closing cannot end the terminal. Restart with may still be available (R-0B625), and deleting a session in a sandbox or
container may still end it (R-1P2ZG).

A socket the scan found nothing at leaves no tab, but only once its record is settled; a host that comes up then is
adopted, and a start that cannot be settled leaves a placeholder (R-NCAFY).

enforced_by:
test:crates/farhelm/tests/e2e/host_tabs.rs::a_restarted_supervisor_keeps_a_host_tab_attachable_with_its_screen,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::closing_a_placeholder_checks_a_repaired_record,
test:crates/farhelm/tests/e2e/host_tabs.rs::closing_a_frozen_tab_spares_the_agent_and_its_sibling,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_frozen_tab_at_restart_is_listed_and_deleted_only_when_covered,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_tab_with_a_damaged_record_names_it_and_explains_how_to_delete,
test:crates/farhelm/tests/e2e/host_tabs.rs::close_and_confirmed_delete_end_a_tab_with_an_unreadable_tag,
test:crates/farhelm-supervisor/src/service/session_hosts.rs::a_newer_protocol_survives_a_missing_peer,
test:crates/farhelm-supervisor/src/service/core/host_tabs.rs::a_refused_close_advises_only_a_delete_that_would_end_the_tab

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
row, except for a host behind an unreadable record a confirmed force-delete skipped (R-M9NRD). Every host start writes
its record first, and a tab's close ends its host before it removes the record. A live host whose session nothing knows
can therefore be a leftover made by hand or left by that force-delete. A later start may reclaim either. The likelier
way a host's session goes missing is a database that went backwards (removed, replaced, or restored from an older copy,
as the desktop app's identity-mismatch message tells people to do).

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
