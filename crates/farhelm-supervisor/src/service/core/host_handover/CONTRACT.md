+++
summary = "Terminals across supervisor restarts: orderly-stop checkpoints, reload matching by tag and socket, unavailable handles, tab recovery, startup reclaim that never costs a live terminal after a database rollback."
depends = ["crates/farhelm-supervisor/src/direct_agent","crates/farhelm-supervisor/src/hosts","crates/farhelm-supervisor/src/hosts/terminal","crates/farhelm-supervisor/src/launch","crates/farhelm-supervisor/src/procs","crates/farhelm-supervisor/src/service/core/host_launch","crates/farhelm-supervisor/src/service/status","crates/farhelm-supervisor/src/service/sweep","crates/farhelm-supervisor/src/store"]
implements = ["durability-and-upgrades","terminal-core","terminal-tabs","direct-agents","sessions-delete"]
implements_rules = ["R-6HGQG","R-9BG71","R-CEY1Z","R-V41AF","R-A2A3P","R-H041Z","R-T1YQK","R-CR7XB","R-4MQ7F","R-48MNQ","R-1DHJ0","R-C34JG"]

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

What history survives, how unusable hosts appear and which orphans startup can end on the same state directory.

## Summary

**History across a stop**

- R-R8EQG: A host without a fresh stop checkpoint keeps its previous snapshot and the retained journal after it, within
  its cap, for the next supervisor to replay.
- R-32BBS: Extreme cumulative resizes on a quiet terminal can exhaust the journal without a checkpoint becoming due,
  losing history on a later recovery (accepted).
- R-HGFB5: A child that exited while no supervisor was attached reads as running until its exit record is replayed;
  reload keeps a durable stop request, so the exit records as stopped by the user.

**Hosts that cannot be used**

- R-6EKEX: Unusable isn't gone. Persist nothing. Unknown for unsettled sessions, unadopted later launches and conflicts
  (detail). No terminal for chat alone. Refuse except R-BQ832, R-NNGTQ or unconditional stop consent for in-place
  Replace (undo stays unknown). No-tabs Delete rechecks the main startup placeholder's socket.
- R-06A3M: Reload adopts usable live hosts tagged for the recorded session and tab. An unreadable record, wrong tag or
  unusable host that may run leaves a listed placeholder. Close refuses if it cannot verify the host from the record or
  confirm cleanup, with advice by cause (R-KW9AD, R-7KBNE, R-W9PAV; empty sockets and limits on Delete and Restart in
  detail). If the launch directory could not be listed, tabs are unknown until recovery (detail).
- R-WQRM7: Retry transient host failures and incomplete startup launch listings after 1 s doubling to 1 min. Repeated
  disconnects wait the full reconnect minute (detail).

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

### R-6EKEX: Unusable hosts

Leave silent, busy or incompatible hosts alone. Likewise for wrong or unreadable tags, unpinnable children, failed scans
or unreadable records. Ignore later sentinels. Exceptions for Delete (R-NNGTQ, R-DMQQK) and in-place Replace with
consent to stop the agent whatever its state (R-FWBYQ).

Both reloads (R-T4JF9) show authoritative unknown (R-PR742) for later launches still starting, unreadable, unadoptable
or failing a row move, even another agent's exited host. At the row's generation include R-PJ6RK's wrong terminal agent
and, absent an address, the other kind unless gone. In memory only, keep the row launching without address, proof of
absence or chat runtime. No terminal for a chat alone. Keep a conflicting terminal for Delete or in-place Replace
(R-PJ6RK). Restart refuses another agent's answering host at that generation or later (R-RZ3CE) and carries readable
transcripts only from the current agent.

Refusal and undo keep this state (R-C0AHZ, R-6T2HM), even after the host ends. Refusal for work reconnects the agent
(R-BQ832). Undo leaves the row launching without address to keep a later host discoverable below the new number
(R-KZ016).

An incomplete listing acts like an unreadable later launch unless a non-Error row's own agent still runs. Restart stops
it before replacement. Terminal agents also require a scan finding no newer live host of any agent. Recovery (R-WQRM7)
skips kept agents. Their exits are recorded but list as unknown until tabs are known (R-06A3M).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::unlisted_launch_records_defer_the_stored_outcome,
test:crates/farhelm-supervisor/src/service/core/tests/replace_lost.rs::replace_ends_a_silent_terminal,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::unlisted_launches_do_not_hide_a_newer_terminal_agent,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_recovered_working_chat_requires_consent_before_restart,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::an_unreadable_host_records_nothing_and_its_verbs_refuse,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::an_unreadable_later_terminal_launch_is_unknown_whatever_the_backup_says,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_unreadable_later_direct_launch_is_unknown_whatever_the_backup_says,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_carries_a_later_launch_that_was_unread_at_the_start,
test:crates/farhelm/tests/e2e/host_relaunches.rs::undo_after_restore_keeps_the_surviving_later_terminal,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_chat_restart_after_undo_recovers_the_later_transcript_on_reload,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_restart_keeps_the_history_of_a_session_the_start_could_not_judge,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::an_unreadable_launch_record_leaves_its_session_unavailable,
test:crates/farhelm/tests/e2e/host_restarts.rs::an_unreadable_host_is_left_alone_and_adopted_once_readable, review

### R-06A3M: Tab hosts across a restart

For every stored session, regardless of agent kind, reload adopts live hosts at recorded sockets tagged for that session
and tab into its tab cell. An unusable possibly live host, mismatched tag or unreadable record leaves a placeholder.
Close, Stop and Delete settle it afresh from the record. They end verified hosts (R-KW9AD, R-JTD92) and refuse damaged
records (except confirmed force-delete, R-M9NRD), other terminals (R-EEMBV, R-W9XEF), unknown processes, refused
directories (R-9K9QQ) and unsettled starts.

Close names the remedy. For a damaged or newer unreadable record, name it, explain why the host cannot be identified and
give R-M9NRD's advice. For a newer tag, protocol or snapshot advise upgrading Farhelm. For transient failures (R-WQRM7)
advise waiting and closing again. Otherwise, for an unresponsive or unreadably tagged host with a known process, say
deleting the session may end the tab even after agent exit. Warn that Delete ends a running main agent or shell too.
Never promise success because other records may be unreadable (R-M9NRD). Without a remedy say at most that Close cannot
end the terminal. Restart with may remain available (R-0B625). Deleting a sandbox or container session may still end the
terminal (R-1P2ZG).

A socket the scan found nothing at leaves no tab, but only once its record is settled; a host that comes up then is
adopted, and a start that cannot be settled leaves a placeholder (R-NCAFY).

A session loaded at startup without a complete launch listing has unknown tabs until recovery reads its tab records
(R-WQRM7). Until then Stop's no-tabs guard refuses (R-JGQCF). A Stop allowed to close tabs says that some could not be
checked (R-R9KTJ).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::launch_directory_recovery_moves_only_the_unknown_terminal,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_restarted_supervisor_keeps_a_host_tab_attachable_with_its_screen,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::closing_a_placeholder_checks_a_repaired_record,
test:crates/farhelm/tests/e2e/host_tabs.rs::closing_a_frozen_tab_spares_the_agent_and_its_sibling,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_frozen_tab_at_restart_is_listed_and_deleted_only_when_covered,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_tab_with_a_damaged_record_names_it_and_explains_how_to_delete,
test:crates/farhelm/tests/e2e/host_tabs.rs::close_and_confirmed_delete_end_a_tab_with_an_unreadable_tag,
test:crates/farhelm-supervisor/src/service/session_hosts.rs::a_newer_protocol_survives_a_missing_peer,
test:crates/farhelm-supervisor/src/service/core/host_tabs.rs::a_refused_close_advises_only_a_delete_that_would_end_the_tab

### R-WQRM7: Re-adoption retries

Retry agent and tab hosts unavailable at startup or later for timeout, busy, disconnect, unpinnable child, failed socket
scan or lost encoder and emulator. Schedule before each try (cap `READOPT_MAX`). Keep counts per session and launch or
tab id across success, including tabs held aside during Restart. Healthy handles need no wake. Each repeated-disconnect
episode waits a full reconnect minute before retry to avoid resuming a takeover fight.

Retry incomplete launch listings on the same backoff. Recover sessions unknown for that reason alone (R-6EKEX) and
missed tabs (R-06A3M) without startup sweeps (R-7NVTN). This excludes individual unreadable later hosts.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::launch_directory_recovery_moves_only_the_unknown_terminal,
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
