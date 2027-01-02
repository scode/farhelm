# Terminal hosts: launching, internals

Rules for changing how the supervisor starts terminal hosts: how a failed or retried create is unwound, how a tab close
retries, the order of Restart's steps and what a failed Restart leaves, how the next start converges after a crash in a
Restart, and the startup retry of a deleted session's Restart cleanup. What callers rely on is in this module's
CONTRACT.

## Summary

**Failed and retried creates**

- R-F9P84: A supervisor that dies after writing the launch record leaves a first stage that can still start the host,
  which a retry finds by the record; one that dies before it leaves a first stage that starts nothing.
- R-FPGPW: A failed host start is classified from the first stage's exit status; a host that may still run is ended, and
  only an unconfirmed end keeps the launching row with its record.
- R-3ZX8N: A create that lost to Delete or failed to confirm sweeps the agent's tree, then ends its host through
  `Shutdown` within 15 s, else by its socket within `stop-terminal-hosts`'s limits. A failed confirmation drops its
  session only when both are confirmed.
- R-FHJE0: A retried create whose row shows no launch checks the first launch's scope on Linux, then its failure
  sentinel (a read error leaves the retry unresolved), then any later launch's record, the published entry, the first
  launch's record, its recorded first stage and its socket. While the user manager cannot be asked or the launch records
  can't all be listed, finding nothing leaves the retry unresolved (steps in detail).
- R-02JKD: An empty recorded socket counts as absence only once no live process names it; while one does, the socket is
  re-checked for up to 5 s, and the retry stays unresolved if such a process remains.

**Tab close retries and the reap**

- R-P4JPM: A tab close that cannot confirm the end or whose sweep after the end fails keeps the tab and its record,
  marked in memory; the reap retries after 1 s, doubling to 1 min. A user's close of a live tab whose sweep before the
  end fails stays unmarked, so the reap never retries it (R-W9PAV).
- R-KBE93: The automatic tab reap is driven by the host's exit event through the liveness notifier, with no poll; the
  ordinary tick also runs it for closes a busy session put off.
- R-7FHN1: Automatic tab cleanup is checked under the lifecycle claim before signalling; an old exit observation alone
  never authorizes ending a shell that is live now. A hidden placeholder found live is listed again. An adopted tab
  whose socket was removed externally has no such protection (R-EQ4P1).

**Restart's sequence**

- R-5P8S9: In the claim transaction, without moving the row first, Restart and an in-place Replace take one more than
  the highest of the stored number and all agent launch numbers seen during settlement, even those retired then. Undo of
  an in-place Replace takes one more again. Refuse overflow of either number before opening the launch.
- R-R68CG: A terminal Restart skips records of either kind at or before its held host's generation when settling. Delete
  handles earlier launches, as does startup for earlier terminals. R-5S878 covers the held host and R-BQ832 covers a
  chat's Restart.
- R-9QPBX: Neither Restart nor an in-place Replace settles a tab's launch record. Both sweeps spare tab-marked
  processes.
- R-E956A: Terminal Restart encodes scrollback after stop once caught up and the exit record is processed (or at 5 s) on
  the blocking pool (R-817Q5, R-KTME5); direct agents copy their runtime's transcript before stopping with no wait, or
  read it within a time limit from the same agent's newest settled host (R-BQ832).
- R-PDDWJ: Beyond R-TK73X, the new launch starts in a new host through the create's start, at the previous size, seeded
  (when there is a seed) with the old history fitted to `MAX_SNAPSHOT` by dropping the oldest.
- R-5S878: Once the new launch is published, Restart ends the old host and, once its end is confirmed, removes its
  launch records. Restart logs an unconfirmed end and leaves the host and its records for later cleanup (R-SC37A).
- R-YDY4Q: A restarted agent's runtime is published only before an orderly stop gathers the host terminals, as a
  create's is.
- R-Z1G1R: While Restart has the session off the map, its tab cell is held beside the map under the stop flag's lock, so
  an orderly stop still checkpoints and closes the tab runtimes.
- R-V496Y: Runtimes are stopped only where their host is given up; a runtime stopped mid-encode loses its emulator for
  good (accepted).

**A Restart that fails**

- R-RZQAY: A replacement that does not start is unwound as a failed create: its host confirmed ended, the spec and
  waypoint removal tried (failures reported with the launch error), its tree swept; its host record stays until the
  sweep and scope are settled.
- R-6T2HM: Only a definitive failure of an in-place Replace can restore the previous agent, in one transaction at a
  launch number past the failed one (kept later hosts and unknown sessions in detail). Otherwise the new agent stays and
  shows nothing of the old one except undelivered messages (limits in detail).
- R-H47Y8: Beyond R-KZ016, a definitive unwind tries to restore the previous outcome, `terminal_address` and old host as
  the session's terminal. Once an orderly stop has gathered the terminals, a placeholder goes back instead. If Restart
  or an in-place Replace kept a host from a launch later than the row's, the row stays launching with no address
  (R-6EKEX). Never restore a host already ended or belonging to another agent.
- R-ZWW0Y: Beyond R-KZ016, if the replacement's end, scope or tree cleanup cannot be confirmed, the new generation keeps
  its launching row and record; the old host stays reachable by its record.
- R-XKDVE: A retry that finds the current generation's recorded host gone keeps the launch record until sweep and scope
  are confirmed. A gone socket alone does not let startup reopen an earlier terminal. Only a gone launch of the other
  kind, left by an undone start, counts as no record (R-PJ6RK).

**Converging after a crash in a Restart**

- R-HQJ57: With no host or address and no current record except a gone launch of the other kind, take the newest earlier
  recorded terminal only for the same agent. Direct-agent reload first moves the row to the newest later recorded launch
  only for a verified host of that agent. Both searches consider both kinds and skip only gone launches. Unconfirmed
  direct-agent reload or retry recovers only a verified current-launch match (R-1PMHJ).
- R-H2XE3: After a crash once the new host started, reload finds the new host by its tag and confirms it, and the old
  host is superseded.
- R-SC37A: Every reload, after committing, ends each unclaimed live agent terminal host whose terminal session has a
  confirmed launch at a later generation on another socket, and removes its launch record. Leave hosts of the other kind
  to Restart, Delete or an in-place Replace (limits in detail).

**Startup retry of a deleted session's Restart cleanup**

- R-TTSY5: Before binding its socket, under the state-directory lock, the supervisor retries pending Restart scope
  cleanups of deleted sessions, even with no sessions (an approved exception to R-7NVTN).
- R-W2DBV: If the launch record exists, the retry confirms the recorded starter cannot start another host before
  trusting the scope check, then looks at the recorded socket.
- R-SQ6T4: When no terminal holds the recorded socket, a replacement host still answering there with exactly that
  session's agent tag at the recorded generation is shut down after its scope is swept, even if the sweep fails (a
  direct agent's replacement, through its own protocol, before the sweep); any other host is left alone. R-9A5TQ says
  when either kind of Restart leaves this obligation.
- R-7T76F: The retry derives the exact scope name from the recorded generation; if a row or reservation now owns the
  same session ID, it checks only that scope.
- R-3QJK3: The obligation is retired only when the scope check passes and the host is confirmed gone or ended; host
  reclaim leaves its record and socket to the retry; both checks share the startup budget; invalid session IDs are
  discarded.

## Rules

### R-F9P84: Crash semantics around the launch record

A first stage that was given the spec can still start the host on its own, and the record (R-RDTSP) is how a retry finds
it. A first stage whose stdin ends without a spec starts nothing.

enforced_by:
test:crates/farhelm/tests/e2e/host_creates.rs::a_retry_waits_for_an_interrupted_first_stage_and_finds_its_host,
test:crates/farhelm/tests/e2e/host_creates.rs::a_retry_ends_an_interrupted_first_stage_that_does_not_finish

### R-FPGPW: Classifying a failed host start

A refusal, or an unfinished start the spawn confirmed ended, leaves no host, and the create rolls back. If the process
cleanup cannot be confirmed, the session is kept as a failed one (R-A2RY0, R-3ZX8N). A host that may still run (an
unfinished start not confirmed ended, or a host that reported ready but cannot be used) is ended through the host
protocol or by the verified signal; only when that end cannot be confirmed is the launching row kept, with its launch
record.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_create_whose_host_never_started_keeps_its_session_when_its_sweep_cannot_confirm,
test:crates/farhelm/tests/e2e/host_creates.rs::a_start_that_dies_after_readiness_leaves_nothing,
test:crates/farhelm/tests/e2e/host_creates.rs::an_unusable_new_host_is_ended_and_the_create_rolled_back,
test:crates/farhelm/tests/e2e/host_creates.rs::an_unusable_host_that_cannot_be_ended_keeps_the_launching_record,
test:crates/farhelm/tests/e2e/host_creates.rs::a_host_the_spawn_may_have_left_is_ended_by_the_create

### R-3ZX8N: Ending a create's host

A create that lost to Delete, or whose confirmation failed, sweeps the agent's process tree and then ends its host:
first through its runtime's `Shutdown` within 15 seconds (a runtime takes it up only between its other work, which a
snapshot encode can hold); otherwise, with the runtime stopped so that it cannot take the host back, by its socket
within `stop-terminal-hosts`'s per-host limits. The socket file a host ended by a signal leaves is then removed, after
judging it gone again first.

When the confirmation failed and the host ended but the sweep was not confirmed, the session is kept as a failed one (or
as a launching record when that cannot be written either) with its private profile, so that Delete can retry the
cleanup. When the host itself could not be ended, the session is kept as a launching record (R-SQ25T). A create that
lost to Delete has no session to keep and names the unconfirmed part in its error.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_failed_confirmation_with_an_unconfirmed_scope_keeps_its_session_until_its_delete,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_failed_confirmation_reaps_the_agent_its_host_pinned_and_leaves_no_session,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_kept_session_whose_host_was_ended_by_a_signal_deletes_as_ended,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_failed_create_whose_host_cannot_be_ended_stays_an_unconfirmed_launch,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_rollback_ends_an_agent_host_whose_child_it_cannot_read,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_create_lost_to_a_delete_names_the_scope_it_could_not_confirm,
test:crates/farhelm/tests/e2e/host_creates.rs::a_create_that_loses_to_delete_ends_its_host,
test:crates/farhelm/tests/e2e/host_creates.rs::ending_a_host_whose_runtime_is_encoding_falls_back_in_bounded_time,
test:crates/farhelm-supervisor/src/service/core.rs::a_delete_that_lands_mid_launch_wins_and_the_create_tears_down

### R-FHJE0: What a retried create asks

1. Whether the session's published entry holds a host (a create kept as a launching record publishes the host it could
   not end): if so, that is the launch. An unavailable terminal, published because the launch folder could not be read
   at startup, counts too.
2. Whether the first launch's record exists. Without one, either that launch's host start never got its spec in this
   boot (R-CKFZJ), or its host was confirmed ended since (R-5S878).
3. Whether the recorded first stage still runs: if so, it is waited for up to five seconds and then ended with the
   verified signal.
4. What is at the recorded socket: a host whose tag names the session's first launch is the launch, and anything else
   that answers leaves the retry unresolved.

Before these steps, a retry checks the first launch's scope on Linux. An existing scope proves the launch. Next it
checks the first launch's failure sentinel on every platform. A sentinel proves the launch. A read error leaves the
retry unresolved. If the sentinel is absent, a launch record of a later launch, readable or not, shows that the session
was launched. While the user manager cannot be asked or the launch records can't all be listed, these steps can still
find the launch, but finding nothing leaves the retry unresolved.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/user_manager.rs::a_retried_create_stays_open_while_its_scope_cannot_be_asked_about,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_retry_replays_a_damaged_later_launch_after_settlement_failed,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_retry_waits_for_the_listing_then_replays_the_later_launch,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_retry_replays_a_published_chat_despite_an_incomplete_listing,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_retry_finds_the_sessions_own_published_host,
test:crates/farhelm/tests/e2e/host_creates.rs::a_retry_waits_for_an_interrupted_first_stage_and_finds_its_host,
test:crates/farhelm/tests/e2e/host_creates.rs::a_retry_ends_an_interrupted_first_stage_that_does_not_finish

### R-02JKD: An empty socket is absence only when nothing names it

Nothing at the recorded socket counts as absence only once no live process names the socket on its command line.

Why: a second stage the first stage forked before it ended still binds the socket and starts the child before its
readiness report finds the first stage gone and it ends both.

enforced_by: test:crates/farhelm/tests/e2e/host_creates.rs::a_retry_waits_out_a_forked_second_stage_before_relaunching,
test:crates/farhelm/tests/e2e/host_creates.rs::a_forked_second_stage_that_ends_during_the_retry_lets_it_relaunch

### R-P4JPM: A failed tab close retries with a backoff

Since the close's stopped runtime announces nothing, the reap closes the tab again until one attempt succeeds: one
second after the failure, then doubling to at most a minute between tries, so a close that keeps failing holds the
session's lifecycle claim and a reap slot only that often. Every failed retry backs off, even one that failed to verify
the host, pin its child or check the scope before sweeping (R-KW9AD). The mark is in memory only.

Once a close confirmed a placeholder's host ended, or found it already gone, retries only sweep. The one sweep of a host
found gone counts as the sweep after the end. Retrying the end could act on a replacement at the socket.

A user's close of a tab whose shell still runs, whose sweep before the end fails, keeps the tab unmarked: the mark lets
the reap close a tab whatever its shell is doing, and a later close of a live tab must still root its sweep at the live
child. A failed first sweep keeps an earlier mark. The reap also marks a failed first sweep after a runtime reports the
shell exited. For a placeholder whose checked host reported the exit, schedule a fresh check without granting permission
to end a live shell (R-7FHN1).

enforced_by: test:crates/farhelm-supervisor/src/service/core/host_tabs.rs::a_failed_ends_retry_backs_off_to_a_minute,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::closing_a_placeholder_retries_only_an_unconfirmed_end,
test:crates/farhelm-supervisor/src/service/core/tests/user_manager.rs::closing_a_gone_placeholder_hides_it_and_retries_only_the_sweep,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_failed_tab_end_is_retried_by_the_reap_after_its_backoff,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_failed_retry_sweep_advances_the_tab_reaps_backoff, review

### R-KBE93: The reap follows the exit event

The runtime announces its processed exit record on the supervisor's liveness notifier, which wakes the ticker's reap
pass at once. This is also what closes a tab left unmarked by a user's failed close (R-P4JPM), once its shell exits.

enforced_by: test:crates/farhelm/tests/e2e/host_tabs.rs::an_exited_host_tab_is_reaped_on_its_hosts_exit

### R-7FHN1: Automatic tab cleanup checks liveness first

Beyond R-W9PAV (an unconfirmed tab close is retried): the supervisor checks automatic tab cleanup under the lifecycle
claim before signalling. A close that could not confirm the host ended is retried when due. For other tabs, the runtime
must report that the shell exited or that its host is gone, or a close must have confirmed the placeholder's shell
exited over the checked connection. If the first sweep then fails, retry on the same backoff and check that exit again
before acting. The tab's host is then ended through its runtime, over a connection whose tag was just checked (R-W9XEF),
or by the verified signal, which checks the host's own identity, so a host that went away cannot redirect cleanup to
another process.

An exit learned from a checked host hides the tab at once. An unreadable answer on a later check leaves the exit in
place and backs off. A live answer restores the tab and cancels the check.

When re-adoption reports a placeholder's host gone without evidence of shell exit, the reap settles its record first
(R-KW9AD). Without a failed close to retry, it must leave the shell alone. If the host answers with a live shell or its
process is found but the host cannot answer usefully, the tab returns to the strip so the user can close it. If settling
fails, the reap delays the next check on the same backoff (R-P4JPM) without marking the tab, since the mark would
authorize ending a live shell. If settling confirms the host is gone, a failed sweep marks the tab for cleanup only
(R-7KBNE).

Removing a live tab's private socket externally is unsupported (R-EQ4P1). No shipped Farhelm code removes a live tab
host's socket. If someone removes it after adoption, the runtime can report the host gone while its process still runs.
The placeholder check above does not cover that adopted tab. Automatic cleanup can end its live shell. R-JGQCF describes
the separate limit on a Stop that leaves `refuse_if_tabs_open` false.

enforced_by: test:crates/farhelm/tests/e2e/host_tabs.rs::a_live_tabs_failed_first_close_is_not_taken_over_by_the_reap,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::closing_a_placeholder_rechecks_an_exit_after_a_failed_sweep,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::closing_a_gone_placeholder_automatically_restores_a_live_tab,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::closing_a_placeholder_retries_only_an_unconfirmed_end,
test:crates/farhelm/tests/e2e/host_tabs.rs::an_exited_host_tab_is_reaped_on_its_hosts_exit, review

### R-5P8S9: Restart reserves the next unused launch

Settlement lists the launch directory in full. Every recognized agent artifact for this session counts, even if
settlement retires it. Tab records do not count. The generation transaction takes one more than the larger of the stored
generation and the highest number seen, refusing overflow. No preliminary move of the row is needed. A restored backup
can leave files of a later launch, including a failure sentinel which would otherwise apply to the new run (R-HWJTJ).
Recovery orders launches by these numbers and running hosts carry them in their tags (R-HQJ57, R-PJ6RK). An in-place
Replace reserves its launch as Restart does, but its undo takes the following number. Refuse before opening the launch
unless both fit.

enforced_by: test:crates/farhelm/tests/e2e/host_relaunches.rs::undo_after_restore_keeps_the_surviving_later_terminal,
test:crates/farhelm-supervisor/src/store.rs::a_refused_replacement_commits_nothing,
test:crates/farhelm-supervisor/src/store.rs::replacement_and_undo_account_for_every_session_column,
test:crates/farhelm/tests/e2e/host_relaunches.rs::a_terminal_restart_steps_past_a_later_status_file,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_chat_restart_skips_every_kind_of_launch_artifact,
test:crates/farhelm-supervisor/src/store.rs::a_relaunch_generation_cannot_wrap_or_move_the_row_on_overflow

### R-R68CG: Earlier records are not Restart's

Records of generations earlier than the held host's belong to hosts a confirmed later launch replaced, whose programs
were already stopped. A wedged one must not hold up a terminal Restart. Its settle (R-RZ3CE) takes only records after
the held host's generation. Startup never ends earlier chat hosts. Delete can end them, as can an in-place Replace when
recovering a lost agent (R-SC37A, R-FWBYQ). The held host's own record is removed with that host once this Restart's
replacement is published and its end confirmed (R-5S878).

A directly integrated agent's Restart is not bound by this: it settles every record but its runtime's host's, earlier
ones included (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-BQ832; R-RZ3CE).

enforced_by: test:crates/farhelm/tests/e2e/host_relaunches.rs::a_wedged_replaced_host_does_not_hold_up_a_restart,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::terminal_restart_ends_only_chats_newer_than_its_held_terminal

### R-9QPBX: Restart leaves tab records and tab processes alone

A tab's record (R-WBJ5C) names a host that runs a tab, which Restart and an in-place Replace leave running. The session
cells they share hold the tab runtimes (R-46B1R).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/replace.rs::replace_keeps_the_session_and_its_running_tab,
test:crates/farhelm-supervisor/src/service/core/tests/replace_lost.rs::replace_leaves_a_frozen_tab_and_a_damaged_tab_record_alone,
test:crates/farhelm-supervisor/src/service/core/tests/replace_lost.rs::replace_sweeps_a_missing_hosts_scope_and_leaves_tab_scopes_alone,
test:crates/farhelm/tests/e2e/terminal_tabs.rs::restarting_the_agent_leaves_a_tab_attached_running_and_unswept

### R-E956A: Reading the old host's history

After Restart's usual stop of the agent, and still before the new generation is claimed, the old host's history is read
once its runtime has caught up with the host's journal and processed the exit record: at once for a host that is gone,
and after at most five seconds otherwise, when the history is what had been processed (which is logged). It is encoded
on the blocking pool by the old runtime's own task, which keeps the emulator whatever becomes of the request. A directly
integrated agent's Restart instead copies its runtime's transcript before the stop and waits for nothing (R-KTME5).
After an unconfirmed launch no runtime caught up with, it reads the transcript from the newest settled host of that
agent before the stop, within a time limit (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-BQ832).

enforced_by:
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_host_that_hangs_or_hangs_up_is_not_read_now,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_chat_restart_carries_only_its_own_agents_history,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_old_host_that_hangs_up_refuses_the_restart_for_now,
test:crates/farhelm/tests/e2e/host_relaunches.rs::the_seed_can_hold_what_the_old_program_printed_as_it_stopped,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_restart_seed_holds_the_history_and_gives_the_emulator_back,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_restart_waits_for_the_stopped_programs_last_output

### R-PDDWJ: The new host and its seed

Beyond R-TK73X (the old scrollback above a blank screen in default modes, oldest left out first): the new launch starts
in a new host through the create's start (the launch record, `host_scan`, adoption), at the previous terminal's size. It
is seeded with an initial snapshot of the old history above a blank screen in default modes with no title, fitted to
`MAX_SNAPSHOT` (`crates/terminal-host/src/protocol.rs`) by leaving out the oldest history, marked trimmed. The previous
run's visible frame is not painted back (R-YHMHC). A directly integrated agent's new agent host starts through the same
create start, with an initial checkpoint that carries the old transcript and the conversation to continue (R-BQ832).

enforced_by:
test:crates/farhelm/tests/e2e/host_relaunches.rs::a_restart_starts_a_new_host_that_keeps_the_history_on_a_blank_screen

### R-5S878: Ending the old host

Published means confirmed, or published as launching when only the confirmation's write failed.

For a terminal, Restart ends the old host through its runtime's `Shutdown`, falling back to a verified signal to the
process the runtime adopted. Only on a platform that named no peer (so no process was adopted) does Restart open a new
connection and shut down the host at that socket if its tag names this session. Once the host is confirmed ended,
Restart removes every launch record of the session naming its socket.

For a directly integrated agent, Restart opens a new connection and checks the tag even when the runtime adopted the
process. If the host belongs to this session but `Shutdown` fails or the host lingers, the verified signal goes to the
process behind that connection. If the host gives no usable answer, the fallback is the process the runtime adopted, or,
for a host whose transcript Restart read without a runtime (R-BQ832), the process it read from. A host whose tag is
unreadable or belongs to another session is left alone. Once the host is confirmed ended, Restart removes the record of
the launch the runtime drove or the transcript came from.

Restart logs an unconfirmed end and leaves the host and its records for Delete. The next supervisor start can also end a
superseded terminal host (R-SC37A). For a directly integrated agent's host, the next Restart retries the cleanup
(R-BQ832).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_chat_restart_leaves_an_unconfirmed_old_host_for_the_next_restart,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_conversation_survives_restarts_that_fail,
test:crates/farhelm/tests/e2e/host_relaunches.rs::a_failed_confirmation_write_still_ends_the_old_host, review

### R-YDY4Q: Publication respects an orderly stop

enforced_by: review

### R-Z1G1R: Tabs during Restart's window

A Restart that puts the session back (published or restored) after the stop began stops the tab runtimes, as it stops
the new agent runtime.

enforced_by: test:crates/farhelm/tests/e2e/host_relaunches.rs::a_stop_during_a_restart_closes_its_host_tab,
test:crates/farhelm/tests/e2e/host_relaunches.rs::a_stop_during_a_failed_restart_closes_its_host_tab

### R-V496Y: Stopping a runtime gives its host up

A runtime is stopped only where its host is given up: a stopping supervisor; a create's, a Restart's or a reload's
cleanup; or the end of a superseded host. Keep it that way.

Accepted gap: a runtime stopped while it encodes a checkpoint or a seed leaves its emulator away for good, which is
acceptable only because nothing reads it afterwards.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_seed_whose_runtime_is_stopped_mid_encode_answers_and_ends,
review

### R-RZQAY: Unwinding a replacement that does not start

The supervisor confirms any replacement host has ended, tries to remove the launch spec and waypoint, and sweeps the
replacement's process tree. Removal failures accompany the launch error.

enforced_by:
test:crates/farhelm/tests/e2e/host_relaunches.rs::an_unusable_replacement_host_is_ended_and_the_restart_unwound

### R-6T2HM: Undoing an in-place Replace

Only a definitive failure restores the previous agent. Restore its ID, launch, title, conversation, choices, outcome and
address in one transaction. Clear what authorized only its last launch and what the failed agent wrote there (R-7YANS).
Restore notifications displaced by the failed launch's own (R-2S0ZX). As after a Restart, leave the outcome launching
and the address empty if a host of a launch later than the row's was kept (R-C0AHZ, R-6EKEX). Never contact a host
already ended. A session whose agent was unknown is unknown again in memory, even when only settlement revealed it.

Advance the launch number to one past the failed launch's so nothing it left (a late report, a failure file, its launch
record) can count as the restored agent's. Use that number in the restored entry and any reopened runtime.

If the write fails or the start is unclear, the new agent stays. Unlike Restart (R-BQ832), show nothing of the old
agent. Undelivered messages remain available when both agents are directly integrated, until the supervisor stops or
longer if the new host holds them. Stopping the supervisor before then loses them. A new terminal agent loses them too.
If the row is gone, clean up each agent as its own kind's Restart does (R-9A5TQ).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/replace_failures.rs::an_undone_replacement_cannot_report_for_the_restored_agent,
test:crates/farhelm-supervisor/src/service/core/tests/replace_failures.rs::replacement_keeps_the_new_agent_when_recovery_cannot_restore_the_old_one,
test:crates/farhelm-supervisor/src/service/core/tests/replace.rs::undo_restores_a_restartable_agent_past_the_failed_launch,
test:crates/farhelm-supervisor/src/service/core/tests/replace_mixed.rs::a_failed_replace_leaves_another_agents_session_unknown_and_retryable,
test:crates/farhelm-supervisor/src/service/core/tests/replace_mixed.rs::undo_keeps_an_unrecorded_terminal_unavailable,
test:crates/farhelm-supervisor/src/service/core/tests/replace_sources.rs::undo_keeps_the_terminal_of_an_unconfirmed_launch,
test:crates/farhelm-supervisor/src/service/core/tests/replace_lost.rs::replace_ends_a_silent_chat_host,
test:crates/farhelm-supervisor/src/store.rs::replacement_and_undo_account_for_every_session_column,
test:crates/farhelm-supervisor/src/store.rs::replacement_undo_recovers_the_whole_notification_history, review

### R-H47Y8: Restoring the previous terminal

Beyond R-KZ016 (a failed start Farhelm confirms has ended keeps the previous terminal): after a definitive unwind the
supervisor tries to restore the previous outcome, the row's `terminal_address`, and the old host as the session's
terminal. The generation stays advanced and after an in-place Replace moves one further, so the row's `terminal_address`
then names a host tagged with an earlier generation, which reload takes as the row's own. If Restart kept a host of a
launch later than the row's, undo leaves the outcome launching and the address empty (R-6EKEX). The next start then
takes that newer host instead of ending it as superseded (R-SC37A). The restored terminal, like a published one, goes
back only before an orderly stop gathers the host terminals; otherwise a placeholder goes back, with its runtime
stopped. A runtime the restored entry does not hold is stopped.

An in-place Replace's undo does the same unless it ended the previous host before opening the launch or the host isn't
the previous agent's. Then restore the record alone, with an unavailable handle for the terminal if its socket is known.

enforced_by:
test:crates/farhelm/tests/e2e/host_relaunches.rs::a_refused_replacement_keeps_the_previous_host_for_this_and_the_next_supervisor,
test:crates/farhelm-supervisor/src/service/core/tests/replace_lost.rs::replace_ends_a_silent_terminal,
test:crates/farhelm-supervisor/src/service/core/tests/replace.rs::undo_restores_a_restartable_agent_past_the_failed_launch,
test:crates/farhelm/tests/e2e/host_relaunches.rs::undo_after_restore_keeps_the_surviving_later_terminal,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_failed_host_restart_after_a_stop_began_restores_a_placeholder

### R-ZWW0Y: An ambiguous replacement keeps its launching row

Beyond R-KZ016 (an unconfirmed failure leaves the session with no terminal): the new generation keeps its launching row
and host record, with no published main terminal. The old host's runtime stops, and the old host stays reachable by its
record.

enforced_by: test:crates/farhelm/tests/e2e/host_relaunches.rs::an_unconfirmed_replacement_keeps_the_launching_record,
test:crates/farhelm-supervisor/src/service/core/host_restart.rs::failed_relaunch_keeps_its_record_when_its_scope_cannot_be_confirmed

### R-XKDVE: A gone host is not enough

enforced_by: review

### R-HQJ57: Converging from both generations' records

A crash in a Restart leaves both generations' launch records, from which the next start converges with no other state.
Before the replacement had a launch record (the generation was claimed, or a failed replacement was cleaned up before
the previous record was restored), the row's own generation has no host, no `terminal_address` and no record. Count a
chat record there as absent only once its host is gone and its starter has ended (R-PJ6RK). Then, and only then, look
through earlier records of either kind newest first. Skip terminal hosts the scan found gone and chat launches gone by
the same test as at the row's generation. Take the first remaining host only if the scan read it at the recorded socket
and its tag identifies that launch of the current agent (R-6F34G). An unreadable launch or another agent's launch,
including a chat, ends the search with no terminal. Taking an older one instead could cause reload to end the one it
skipped (R-SC37A). R-6EKEX covers a launch directory that cannot be listed in full. The taken host's socket is recorded
in `terminal_address` (the row lists the previous run's exit), so the next Restart seeds from it and ends it.

Only a restored older database leaves a row with later launches (a terminal agent's: R-PJ6RK). For an `agent_host` row,
reload reads their records newest first, skipping a gone host once its starter has ended. A host whose tag names that
launch of the current agent moves the row to it. Reload confirms the launch and adopts that host from the same check,
without asking the socket again. A launch that cannot be settled or another agent's surviving host, including a
terminal, ends the search, starts no runtime for the row and records nothing (R-6EKEX). A retry never moves the row, and
adopts nothing for it while a later launch may still run. A later launch's record only tells it that the session was
started again (R-JBGB5).

Check a terminal record here only at its named socket, without fencing its starter or taking over a held connection
(R-9K9QQ, R-K6QFQ). At the row's generation follow a saved address. Without one, a terminal record there can only show
whether another agent may remain (R-6EKEX).

An `agent_host` row gets no earlier-generation fallback. For a launching `agent_host` row without an address, reload and
a keyed retry use the current launch's record to recover and confirm a host whose tag matches the session, current agent
and launch generation (R-1PMHJ). Neither substitutes an older run nor repeats its input. An inconclusive check (an
unsafe or unreadable socket folder, a host that cannot be read, a first stage not confirmed ended, or the session's
lifecycle claim held by another operation, which a retry only tries and never waits for) leaves recovery unresolved: the
row keeps no address, and the next start or retry looks again. A verified host's runtime starts even when its
confirmation is not written; the row then stays launching with no address until the next start confirms it. A retry
whose confirmation finds the launch already ended (an exit or launch error recorded meanwhile) records the verified
address but starts no runtime: the session's Delete or Restart settles that host, and the next start adopts it at that
address. A confirmed address restored after a definitive failure keeps its existing meaning. Other recorded hosts remain
for the session's next Restart, which settles them first (R-BQ832), or its Delete (R-BYFGV).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_later_direct_host_needs_only_one_probe_before_its_first_status,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::earlier_terminal_recovery_stops_at_another_agents_host,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::terminal_recovery_looks_past_only_gone_chats,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_later_terminal_blocks_chat_restart_but_not_confirmed_delete,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_chat_can_outlive_a_terminal_record_at_its_own_generation,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_chat_record_cannot_displace_an_adopted_terminal_or_tab,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_later_chat_of_another_agent_blocks_restart_but_not_confirmed_delete,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::the_latest_matching_chat_wins_over_another_agents_earlier_launch,
test:crates/farhelm/tests/e2e/host_relaunches.rs::a_crash_right_after_the_generation_claim_keeps_the_old_terminal,
test:crates/farhelm/tests/e2e/host_relaunches.rs::a_crash_after_a_failed_replacement_was_cleaned_up_keeps_the_old_terminal,
test:crates/farhelm/tests/e2e/host_relaunches.rs::the_claim_window_fallback_takes_only_the_newest_recorded_host,
test:crates/farhelm/tests/e2e/host_relaunches.rs::the_claim_window_fallback_passes_over_a_newest_host_that_died,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_reload_adopts_an_unconfirmed_launch_without_repeating_its_prompt,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_reload_never_takes_another_launchs_host_for_an_unconfirmed_launch,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_retried_create_adopts_an_unconfirmed_launch_once_its_socket_folder_passes,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_retried_create_adopts_an_unconfirmed_launch_its_scope_already_settled,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_recovered_launch_whose_confirmation_fails_is_confirmed_at_the_next_start,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_reload_finds_a_direct_agent_restarted_after_the_backup,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_reload_adopts_the_new_host_of_an_interrupted_direct_restart,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::the_newest_later_direct_launch_that_is_not_gone_decides,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_later_direct_launch_that_cannot_be_recorded_is_found_at_the_next_start,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_retried_create_leaves_a_restarted_sessions_older_host_alone,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_retried_create_adopts_its_launch_when_the_confirmation_cannot_be_written,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_reload_leaves_an_unconfirmed_launch_whose_first_stage_still_runs,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_retried_create_never_waits_for_the_sessions_lifecycle_claim

### R-H2XE3: A crash after the new host started

The old host is ended by R-SC37A.

enforced_by:
test:crates/farhelm/tests/e2e/host_relaunches.rs::a_restart_interrupted_after_its_new_host_started_converges_at_the_next_start

### R-SC37A: Superseded agent terminal hosts

An old host left running after a restart is no orphan, since its session exists. So every reload, after its
reconciliation has committed (a restart whose new host it just confirmed by its tag counts), ends each live agent
terminal host that no row claimed and whose tag names a host row at a later generation whose launch is confirmed (a
`terminal_address` naming another socket). They are ended all at once within one stop budget, over the scan's own
connection (`Shutdown`, then the verified signal to its peer), and each one's launch record is removed. The old program
was already stopped by the restart; a descendant that survives the host's hangup is left to the session's next marker
sweep. Reload runs it (`crates/farhelm-supervisor/src/service/core/host_handover.rs`).

Never superseded: the current generation's host, a host the scan could not read, or a tab's host (its tag names a tab,
not a launch generation). Leave a terminal host in a directly integrated agent's session for that session's next
Restart, Delete or in-place Replace. A directly integrated agent's own hosts are outside the scan. Its Restart ends the
old one itself. If a crash left one running, the next Restart settles it (R-BQ832), as does Delete (R-BYFGV).

In a terminal session Restart ends such a host only if its launch is newer than the held terminal's or no terminal is
held (R-RZ3CE). Delete checks the record regardless. An in-place Replace also checks a competing record at the held
launch (R-RZ3CE) and settles even earlier chat hosts when recovering a lost agent (R-FWBYQ).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/host_handover.rs::an_earlier_agent_host_is_superseded_only_by_a_confirmed_later_launch,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_superseded_host_ends_even_when_launch_records_cannot_be_listed,
test:crates/farhelm/tests/e2e/host_relaunches.rs::a_restart_interrupted_before_the_old_host_ended_converges_at_the_next_start,
test:crates/farhelm/tests/e2e/host_relaunches.rs::the_superseded_rule_leaves_an_earlier_host_it_cannot_read_alone

### R-TTSY5: The approved startup retry

Beyond R-9A5TQ and R-XKDVE (a failed Restart of a deleted session leaves a scope-cleanup obligation in `supervisor.db`
and keeps its launch record): before binding its socket and while holding the state-directory lock, the supervisor
retries those recorded obligations, even with an empty session table. This is an approved exception to R-7NVTN's rule
against start-up sweeps.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/host_restart.rs::a_deleted_restarts_scope_is_retried_at_startup_after_its_host_is_gone,
review

### R-W2DBV: The starter is fenced before the scope counts

This applies when the launch record exists.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/host_restart.rs::pending_restart_cleanup_checks_its_starter_before_its_scope

### R-SQ6T4: An answering replacement is ended

A replacement host that still answers at the recorded socket (Restart could not end it either) has already started its
agent, so it can start nothing more. When no terminal holds its socket and its tag names exactly that session's agent at
the recorded generation, the retry sweeps the scope and shuts the host down over the same connection. It ends the host
even when the sweep fails. A host whose tag names anything else or cannot be read is left alone, with the record and the
obligation.

A direct agent's failed Restart leaves the obligation under R-9A5TQ, keeping any agent-host launch record. While the
session exists it records none: the failed launch's record stays, and the session's next Restart or its Delete ends that
host and sweeps that scope (R-BQ832, R-BYFGV). The retry settles a deleted session's record through the agent-host
protocol: the start is fenced, a socket a runtime holds is never connected to, and a host tagged for exactly that launch
is shut down before the sweep rather than after, with no child pinned: this sweep takes no roots, and a pin that refused
would keep that host running at every start. The obligation is still retired only once both are confirmed.

Why: no session's terminal holds it, so only this retry (or the Delete of a session that reuses the ID) would end it,
and the next start then finds the host gone. A session that still exists has its own Restart and Delete to settle the
failed launch, so it adds no case to the startup retry (R-TTSY5, R-7NVTN).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/host_restart.rs::a_deleted_sessions_failed_direct_restart_scope_is_retried_at_startup,
test:crates/farhelm-supervisor/src/service/core/host_restart.rs::a_kept_sessions_failed_direct_restart_records_no_pending_cleanup,
test:crates/farhelm-supervisor/src/service/core/host_restart.rs::a_deleted_restarts_answering_replacement_is_ended_and_its_cleanup_retired_at_startup,
test:crates/farhelm-supervisor/src/service/core/host_restart.rs::a_deleted_restarts_replacement_with_an_unreadable_child_is_shut_down_without_a_pin_at_startup,
test:crates/farhelm-supervisor/src/service/core/host_restart.rs::an_answering_replacement_is_ended_even_when_its_scope_sweep_fails,
test:crates/farhelm-supervisor/src/service/core/host_restart.rs::pending_restart_cleanup_leaves_a_host_tagged_for_another_launch_alone,
test:crates/farhelm-supervisor/src/service/core/host_restart.rs::pending_restart_cleanup_leaves_a_restored_sessions_held_terminal_alone

### R-7T76F: The exact scope only, when the ID is reused

A session row or create reservation that now owns the same session ID limits the retry to that one scope.

Why: a session-wide process sweep could reach the restored session.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/host_restart.rs::pending_restart_cleanup_leaves_the_restored_sessions_process_running,
test:crates/farhelm-supervisor/src/service/core/host_restart.rs::pending_restart_cleanup_leaves_a_restored_sessions_held_terminal_alone

### R-3QJK3: Retiring the obligation

Host reclaim leaves the pending generation's launch record and socket to the retry. Both checks share the startup
budget. The launch record and the obligation are retired once the scope check passes and the recorded host is confirmed
gone or ended. Invalid session IDs cannot name a scope and are discarded.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/host_restart.rs::a_deleted_restarts_scope_is_retried_at_startup_after_its_host_is_gone,
test:crates/farhelm-supervisor/src/service/core/host_restart.rs::a_deleted_restarts_answering_replacement_is_ended_and_its_cleanup_retired_at_startup,
review
