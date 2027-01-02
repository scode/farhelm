+++
summary = "Each terminal host's supervisor-side runtime: snapshot restore before adoption, replay by delivered_end, checkpoints, input epochs, the unacked-input bound, reconnect limit, kill-root pinning, and how supervisor verbs probe a host."
depends = ["crates/farhelm-supervisor/src/grid","crates/farhelm-supervisor/src/procs","crates/farhelm-supervisor/src/store","crates/farhelm-terminal-emulator","crates/terminal-host"]
implements = ["terminal-core","terminal-tabs","session-status-row","durability-and-upgrades","process-cleanup","session-view","sessions-delete","sessions-restart","session-creation","direct-agents"]
implements_rules = ["R-9BG71","R-B6ZV0","R-H041Z","R-T1YQK","R-MSEN9"]

[[owns]]
path = "crates/farhelm-supervisor/src/hosts/terminal.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/farhelm-supervisor/src/terminal_process.rs"
tag = "move"
reason = "what lifecycle verbs read from a host runtime's probe; belongs with hosts/terminal"

[[owns]]
path = "crates/farhelm/tests/terminal_host_runtime.rs"
tag = "permanent"
reason = "process-level test of this module through the real farhelm binary; stays in the CLI crate's tests"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "28 runtime and verb-probe rules split from hosts/CONTRACT.md"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "28 rule summaries exceed the 2.5 KB summary cap for a module CONTRACT"

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "24 runtime, replay and checkpoint rule summaries exceed the 3.0 KB summary cap for a module INTERNALS"
+++

# Terminal host runtime: contract

What the rest of the supervisor relies on from an adopted terminal host runtime: snapshot restore, journal replay,
checkpoints, input bounds, reconnect limits, kill-root pinning, and the probes lifecycle verbs read. Process spawning,
socket directories, client tags, discovery and `stop-terminal-hosts` live in the parent `hosts/` module.

## Summary

**A host terminal's runtime**

- R-GQ33G: The runtime reads the journal from the start and restores the stored snapshot before adoption returns, so an
  unrestorable host never looks usable.
- R-WSNBK: For a freshly spawned host journaled output is live (early queries answered) except what `delivered_end` says
  a client was already sent; for a host that ran before, output journaled before adoption is replay under the replay
  policy.
- R-PXT0D: Input is sent whole, in order and never resent; input in flight at a connection loss is reported unknown, and
  caller input asked for before the loss is reported not sent.
- R-AYC5X: Each input carries an epoch that moves once per connection that lost caller input; one-off input takes its
  call's epoch and a paste's parts share their input sequence's, so no part asked for after a loss is written, even
  unreceipted.
- R-VE2JB: A paste reaches the runtime whole (at most 8 MiB) and is queued as all its `Input`s in one turn, so nothing
  lands between its pieces.
- R-9GHMZ: Pastes waiting for the runtime share an 8 MiB budget per terminal, held from before queueing until the last
  piece is sent.
- R-NJAEC: A connection answered by a different process than the adopted host makes the terminal unavailable as
  replaced, naming the adopted process.
- R-GC6C3: A dropped connection to a live host resumes from the processed position (nothing fed twice); three reconnects
  within a minute make the terminal unavailable.
- R-4ZJMK: Unavailable ends a runtime, not a host: for a reason that can pass, the host is retried while the supervisor
  runs, as is one startup could not adopt.
- R-SMVSX: A host terminal counts as exited only once the stream's exit record (sent after the drained output) is
  processed; every exit, end or loss also goes to one shared notifier.
- R-0FBN9: Clipboard writes reach notice subscribers only from live output; bells, titles and primary-selection writes
  stay out of that backlog; a slow viewer's backlog drops its oldest (logged).
- R-P686G: Every emulator replacement and every size-changing resize goes through one place and is counted under the
  emulator's lock, so a viewer's grid stream knows to resend history.
- R-Z2KD2: The terminal status carries the program's modes and size as of each change, so viewer input is encoded
  without touching the emulator.
- R-01600: An orderly stop asks for a checkpoint within a deadline; a tail under the stop threshold (normally 1 MiB) is
  left for replay, and an unclean position takes no snapshot (exceptions in detail).

**How the supervisor's verbs use a host**

- R-T7E3N: Every create, tab open and Restart makes a host terminal (a directly integrated agent's create and Restart an
  agent host), which a restarted supervisor finds again, using the matching launch record for an agent host awaiting
  address confirmation (R-1PMHJ).
- R-8570K: Restart replaces the agent's host with a new one (an agent host's with a new agent host), starts a
  terminal-less session in a new empty host, and leaves tab hosts as they are.
- R-JDZK3: Status reads a host as: running child = live, processed exit record = exit with its code, ended host = gone,
  unreadable host = unattributed.
- R-NNGTQ: An unreadable host records nothing durable and leaves an unsettled session unknown, refusing Stop, Restart,
  prompts, and guarded Delete; foreign or unreadable agent-host tags refuse every Delete before teardown (exceptions for
  a no-tabs Delete and for a covered tab in detail). An in-place Replace with consent to stop the agent whatever its
  state can end an agent's host only within unconditional Delete's limits (R-JTD92).
- R-ZF624: The ticker samples a host's screen and title only after the runtime has caught up with the host's journal. It
  reads size, completed resize request and size change count together. Both counters start over on re-adoption. The
  host's size at adoption is available before replay finishes. The shared notifier wakes the reap pass so exits are
  recorded promptly.
- R-KQHJK: Stop, tab Close, Restart, in-place Replace, Delete and the rollback of a create, Restart or in-place Replace
  whose host started take their kill root from the host's child (a terminal host's, or a directly integrated agent's
  agent host's) as pinned at adoption or over a recorded host's verified connection, re-checked against the process
  table, also when only that child still runs. A host never read to pin it gives no root (R-JTD92). For a chat host
  settled by either Restart or a terminal host settled by chat Restart, keep that connection through the sweep for
  shutdown afterwards. Drop a transcript reader's connection after the read, keeping the pin. See the detail on an
  unread child for when a failed create signals a verified agent host and when a failed Restart leaves it running or
  cannot confirm cleanup. An in-place Replace pins as Restart does, or as unconditional Delete does for a lost agent's
  hosts (R-FWBYQ).
- R-EXVER: The host carries no session marker and is outside the launch's scope, so Stop leaves the host running and
  showing the final screen.
- R-2SM19: A launch that never started is classified, and quoted from the emulator's screen (a directly integrated
  agent's from its stderr), only after the host's exit record has been processed.
- R-VH7R6: A Stop that finds the child gone waits two seconds for the exit record, else records a plain exit; the shim's
  own failure report is recorded at once without a screen quote.
- R-TN3Y6: A hook report is anchored at the host's child; before the session's entry is published it waits for a later
  pass instead of being refused.
- R-21907: Prompts to a terminal agent read bracketed-paste mode from the emulator only after the runtime caught up with
  the journal; until then, after a restart, a prompt is refused.
- R-9FAC1: A prompt is sent as one paste then a submit through the same input sequence; input written between the two
  lands in the prompt (accepted).
- R-CXYPQ: The orderly stop's hold wait decides whether a host terminal is held by comparing the host's "held" mark with
  the child's pid; a directly integrated agent's agent host follows R-PZH2F instead.
- R-7GRHV: An attach from a client that cannot show grids is refused permanently with `InvalidRequest`; a grid-capable
  client gets a grid stream, and an attach to a directly integrated agent's surface a direct-agent stream.

## Rules

### R-GQ33G: Restore before adoption returns

The runtime (`crates/farhelm-supervisor/src/hosts/terminal.rs`) reads the host's journal from the start, restores the
stored snapshot record before adoption returns (so a host whose snapshot cannot be restored is never a terminal that
looks usable), and feeds the rest.

enforced_by: test:crates/farhelm/tests/terminal_host_runtime.rs::a_large_seed_is_restored_before_adoption_returns,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_snapshot_that_does_not_restore_makes_the_host_unavailable,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_snapshot_record_is_restored_once

### R-WSNBK: Fresh and recovered adoption

For a host the supervisor has just spawned, everything is live, so the program's first queries are answered even when it
asked before the supervisor connected; output the host's `delivered_end` says some client was already sent is replay all
the same. For a host that ran before, what was journaled before adoption is replay, under the replay policy (R-P2FQD).

enforced_by:
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_fresh_adoption_answers_what_was_journaled_before_it,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_fresh_adoption_replays_what_a_client_was_sent,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_recovered_adoption_answers_only_what_no_supervisor_saw

### R-PXT0D: Input is never resent

Input is sent whole and in order and never resent; input in flight when a connection ends is reported as unknown, and
caller input asked for before that loss is reported not sent rather than written after the hole.

enforced_by:
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::input_fates_follow_acknowledgements_and_nothing_is_resent,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::nothing_is_written_after_input_lost_with_a_connection,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::input_cut_off_while_written_is_unknown

### R-AYC5X: Input epochs

Each input carries an epoch, which a connection that lost caller input moves on once: a one-off input takes the epoch of
its call, and the parts of a paste sent through one input sequence share the sequence's, so no part asked for after a
loss is written even when the sender never waited for a receipt.

enforced_by:
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_sequence_sends_nothing_after_input_lost_with_a_connection,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::nothing_is_written_after_input_lost_with_a_connection

### R-VE2JB: A paste goes in whole

A paste reaches the runtime whole, as one request of at most 8 MiB, which it queues as all of its `Input`s in one turn,
so that nothing lands between them: another producer's input waits for them, and the runtime's answers to the program's
queries queue behind them.

enforced_by:
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_paste_goes_out_whole_and_is_closed_after_a_loss,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::answers_and_other_input_never_land_inside_a_paste

### R-9GHMZ: The per-terminal paste budget

Pastes waiting for the runtime share a budget of 8 MiB per terminal, from before one enters its queue until its last
piece is sent, so pastes left by ended attachments cannot pile up.

enforced_by: test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::pastes_wait_for_the_terminal_paste_budget,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::an_aborted_runtime_refuses_a_paste_waiting_for_the_budget

### R-NJAEC: Another process at the socket

A connection that a different process than the adopted host answers is never named as the host's: the terminal becomes
unavailable as replaced, naming the adopted process.

enforced_by: test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_reconnect_to_another_process_is_replaced

### R-GC6C3: Reconnects

A connection that ends while the host answers is resumed from the position processed, so nothing is fed twice, and the
latest size asked for is sent again if the host reports another. After three reconnects within a minute the terminal is
made unavailable rather than fight whoever keeps taking the host over.

enforced_by:
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_dropped_connection_resumes_where_processing_stopped,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_resize_lost_with_a_connection_is_sent_again,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_connection_that_keeps_ending_makes_the_terminal_unavailable

### R-4ZJMK: Unavailable ends a runtime, not a host

Unavailable ends a runtime, not a host's chances: for a reason that can pass (a timed-out connect, a host briefly
stopped, a connection that kept ending), the host is retried while the supervisor runs, as is one startup could not
adopt (re-adoption, R-WQRM7).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::readoption_recovers_a_midlife_timeout_on_the_liveness_wake,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::readoption_leaves_a_nonpassing_midlife_reason_alone

### R-SMVSX: Exit only after the exit record

A terminal counts as exited only once the stream's exit record is processed, which the host sends after the child's
drained output, so whatever acts on the exit reads the final screen. Every exit, end or loss of a host terminal is also
sent to one shared notifier, so one task can wait on every exit.

enforced_by:
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::an_exit_from_info_is_announced_only_with_its_record,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::the_childs_exit_ends_its_root_and_is_announced,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_host_terminal_holds_its_final_state_only_once_its_exit_record_arrives

### R-0FBN9: Clipboard notices

Writes to the clipboard reach notice subscribers only from live output, so the user never sees one twice. Bells, title
changes and primary-selection writes stay out of its backlog so they cannot push a copy out. Each viewer attachment
subscribes on its own, gets each clipboard write, and if its short backlog fills, loses the oldest (logged) rather than
holding the terminal up.

enforced_by:
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::notices_fan_out_and_a_lagging_subscription_loses_the_oldest,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::notices_are_kept_for_nobody_and_end_with_the_runtime

### R-P686G: History changes are counted

Every replacement of the emulator (a restored snapshot) goes through one place and is counted under the emulator's lock,
beside the gap's history-trimmed mark, and so is every resize that changes the size (a resize reflows history without
replacing the emulator), so that a viewer's grid stream reading the emulator can tell that its history must be sent
again (R-ARNEJ).

enforced_by: test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_resize_resets_the_viewers_history,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::an_erasure_and_a_restore_reset_the_viewers_history,
review

### R-Z2KD2: The status carries modes and size

The status carries the program's modes and the terminal's size as of each change, so that a viewer's input is encoded
without touching the emulator.

enforced_by: test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::input_does_not_wait_on_the_emulator,
review

### R-01600: The orderly stop's checkpoint

An orderly stop asks for a checkpoint within a deadline that bounds the encode and the host's answer. A processed output
tail below the stop policy's threshold (normally 1 MiB) is left for recovery to replay without an encode, including when
an automatic checkpoint shortened it after the stop queued the request. Otherwise a snapshot is taken where the terminal
is if it is clean there, else none, so that the host keeps its last accepted snapshot and the tail after it, which a
recovery replays. An encode the deadline cuts short is finished and sent as an ordinary checkpoint, unless the runtime
is stopped first, which cancels every encode it runs (the encoder gives up between rows, keeping nothing).

enforced_by:
test:crates/farhelm-supervisor/src/hosts/terminal/checkpoint.rs::the_stop_threshold_leaves_small_tails_for_recovery,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::checkpoint_now_takes_a_clean_snapshot_or_keeps_the_previous,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::checkpoint_now_skips_small_tails_and_encodes_at_the_threshold,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::checkpoint_now_rechecks_the_tail_after_an_automatic_encode,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::an_orderly_checkpoint_keeps_its_deadline_while_the_encode_runs

### R-T7E3N: Every terminal is found again

Every create, tab open and Restart makes a host terminal, and a restarted supervisor finds each of them again (R-XSEK7).
A directly integrated agent's create and Restart make an agent host instead, which a restarted supervisor finds again
using the recorded address or, while confirmation is pending and the address is empty, the matching launch record
(R-1PMHJ).

enforced_by: test:crates/farhelm/tests/e2e/host_processes.rs::a_bare_supervisor_run_creates_agents_and_tabs_in_hosts,
test:crates/farhelm/tests/e2e/host_processes.rs::a_host_agent_survives_an_orderly_supervisor_restart,
test:crates/farhelm/tests/e2e/host_processes.rs::a_host_agent_survives_a_killed_supervisor,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_pending_permission_survives_a_supervisor_restart,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_reload_adopts_an_unconfirmed_launch_without_repeating_its_prompt

### R-8570K: Restart and hosts

A Restart replaces the agent's host with a new host (R-VYRDE), starts a session that has no terminal in a new, empty
host, and leaves the session's tab hosts as they are. A directly integrated agent's Restart replaces its agent host with
a new agent host carrying the old transcript (R-BQ832).

enforced_by:
test:crates/farhelm/tests/e2e/host_terminals.rs::restart_of_a_host_agent_stops_its_tree_before_a_new_host_starts,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_terminal_less_host_row_restarts_in_a_new_host,
test:crates/farhelm/tests/e2e/host_relaunches.rs::a_restart_of_a_host_agent_keeps_its_host_tabs,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_shell_tab_runs_beside_a_direct_agent_and_survives_its_restart

### R-JDZK3: How status reads a host

Status reads three classes of evidence from a host terminal: a running child is live; a processed exit record is an
exit, with its exit code; a host that has ended is gone. A host that cannot be read is unattributed (neither live,
exited nor gone).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_host_terminals_status_follows_its_runtime_and_records_the_exit_code,
test:crates/farhelm/tests/e2e/host_terminals.rs::a_host_agents_exit_is_recorded_once_its_child_exits

### R-NNGTQ: An unreadable host

While a session's host cannot be read (unattributed), nothing durable is recorded, not even a launch sentinel. An
unsettled session is listed as unknown. Stop, Restart, prompt delivery and guarded Delete refuse, including when the
host becomes unreadable between checking liveness and taking the kill root. A guarded Delete whose warning covered all
tabs (for an ended agent or a matched failed run) makes an exception for a verified unreadable tab host. It ends the
process the handle kept from adoption, whether the tab became unreadable before the first check or between the two. For
a tab no runtime holds, as after a supervisor restart, it ends the verified process at the socket in the tab's launch
record (R-9BG71, R-JTD92). A user's Close and Stop's tab close likewise end a verified unreadable tab host (R-KW9AD).
The automatic reap does so only to retry a close that failed (R-P4JPM).

An unconditional Delete may end an unreadable terminal host, or a recorded agent host that does not answer usefully,
under R-JTD92. A direct agent host with a foreign or unreadable tag stays untouched. Every Delete refuses before
teardown when it is a recorded host no runtime holds, or the session's runtime found its tag foreign or cannot read it
(a newer Farhelm's); the runtime's host is otherwise judged by the runtime's status, and a foreign tag found only at
Delete's last connection to it keeps the session for a retry (R-FYA95).

An in-place Replace with consent to stop the agent whatever its state follows unconditional Delete's rules here for
agents' hosts only (R-FWBYQ).

A Delete requiring only that no tabs be open has permission to stop the agent. It can end an unreadable main terminal if
the supervisor holds the host process identity pinned at adoption (whether on its runtime or on a handle kept after a
failed re-adoption retry). The supervisor must check the pinned child (R-KQHJK) and confirm the adopted host ended
without probing or signalling whatever now serves the socket (R-FYA95).

A main startup placeholder (no adopted process identity) can be unavailable even when its host now answers. For that
same Delete, settle its socket afresh (R-DMQQK). It must be gone or answer with a tag naming the session. Count a
tab-role host as an open tab (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, R-FECXS) and keep the checked
connection through shutdown (R-QNMRT, R-FYA95).

In both cases the supervisor must establish that no tabs are open, except that it doesn't check what now serves the
socket of a main terminal it adopted: if that is a shell tab, its shell keeps running after the session is gone
(accepted gap). An unreadable tab, or an unreadable recorded host other than that adopted main terminal, still refuses
(R-JTD92).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::an_unreadable_host_records_nothing_and_its_verbs_refuse,
test:crates/farhelm-supervisor/src/service/core/tests/replace_lost.rs::replace_ends_a_silent_terminal,
test:crates/farhelm-supervisor/src/service/core/tests/replace_lost.rs::replace_refuses_wrong_or_unverifiable_records_without_stopping_anything,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_unconditional_delete_refuses_a_host_its_runtime_found_foreign_before_teardown,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::no_tabs_delete_checks_the_host_at_a_main_placeholders_socket,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::an_ended_agent_guard_refuses_a_host_lost_before_taking_its_root,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::delete_refuses_a_tab_that_becomes_unreadable_between_its_checks,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::guarded_delete_refuses_a_tab_lost_before_taking_its_root,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_covered_delete_goes_on_over_a_tab_that_stopped_answering,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_frozen_tab_at_restart_is_listed_and_deleted_only_when_covered,
test:crates/farhelm/tests/e2e/host_tabs.rs::closing_a_frozen_tab_spares_the_agent_and_its_sibling,
test:crates/farhelm/tests/e2e/host_tabs.rs::stop_ends_a_frozen_tab,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_run_delete_ends_verified_frozen_tabs,
test:crates/farhelm/tests/e2e/host_terminals.rs::delete_ends_the_adopted_host_and_never_one_that_replaced_it,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::delete_after_a_failed_readoption_ends_the_adopted_host_and_no_replacement,
test:crates/farhelm/tests/e2e/host_terminals.rs::a_delete_showing_no_tabs_ends_a_hung_host_after_a_failed_reconnect,
review

### R-ZF624: Sampling and the reap pass

The ticker samples a host's screen and title from the supervisor's emulator only once the runtime has caught up with the
host's journal. The shared liveness notifier wakes the ticker's reap pass, so a host agent's exit is recorded promptly.

For activity sampling (R-H041Z, R-T1YQK), the runtime reports the emulator's size, the latest local resize request known
to have taken effect and the count of actual size changes (R-P686G) together. After a drag away and back, matching
dimensions alone cannot tell whether the request has taken effect or whether the emulator reflowed twice or not at all.
Both counts belong to one runtime. Re-adoption (R-WQRM7) starts them over even when the run and screen stay the same.
The runtime also keeps the size the host reported at adoption, independently of replay and subsequent resizes. That size
tells the sampler whether the host was already at the requested size when the runtime took over.

enforced_by:
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_return_resize_completes_at_its_own_journal_position,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_coalesced_resize_completes_without_a_record,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_resize_lost_with_a_connection_is_sent_again,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::reattaching_after_readoption_counts_the_first_commands_output,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::the_adopted_size_is_independent_of_replay_and_later_resizes,
test:crates/farhelm-supervisor/src/service/ticker.rs::readoption_counts_output_at_the_confirmed_resize_target,
test:crates/farhelm-supervisor/src/service/ticker.rs::reattaching_during_replay_keeps_only_the_remaining_redraw_sample,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::the_ticker_records_a_host_agents_exit_on_its_announcement,
review

### R-KQHJK: Kill roots for Stop, tab Close, Restart and Delete

An in-place Replace follows the same rules as Restart, including on rollback.

Stop, Restart and Delete take the root of their process sweep from the host's child as pinned at adoption (pid plus
start identity), re-checked against the process table, also when they find no live agent but that pinned child still
runs: the case of a host killed outright whose child ignored the hangup (`HostTerminal::leftover_child_root`).

A user's Close and Stop's tab close likewise root the sweep at the child pinned at adoption, even when the tab stopped
answering. A retry of that close takes no root because the first attempt already swept from the child or found the shell
exited. For a startup placeholder whose host answers with the tab's tag, pin the running child over that checked
connection. A child that runs but cannot be pinned refuses the close. A placeholder whose host is gone or does not
answer usefully gives no root unless its handle kept the child an earlier runtime pinned, in which case the close uses
that child even on a retry.

A directly integrated agent's agent host is held to the same rule. Its runtime pins the host's child at every adoption,
reading the process between two `Info`s that both say it runs, before it reports itself connected; a child the host says
runs but that cannot be read is not adopted. Stop, Restart and Delete root their sweep at that pinned child, re-checked
against the process table, whether the agent runs or only that child outlived its host, without connecting to the host
the runtime holds (R-K6QFQ). A runtime reopened on its host after a Restart that did not complete or a failed Delete
keeps the closed runtime's pin until it adopts the host again, so a host that died meanwhile still leaves a root. It
keeps the closed runtime's adopted host process as well (R-FYA95). A runtime started on a failed Restart's new host
keeps the child that Restart pinned until it adopts that host. A runtime that has never adopted its host (still
connecting, or unable to read it) and carries no earlier pin gives no root, and so does a host that stopped answering
before its child was read.

For recorded agent hosts no runtime holds, pin the child over the connection whose tag reads as this session's. Delete
pins right after its preflight verifies the connection. So does an in-place Replace of an agent Farhelm lost track of,
for agents' hosts only (R-FWBYQ). A failed Restart pins the new host's child over the connection it then ends the host
over.

A directly integrated agent's Restart settles every recorded agent launch but its runtime's, including the current
launch when there is no runtime. A terminal Restart settles the launches in R-RZ3CE. For each agent host they settle,
keep the verified connection through the sweep and shut down the host over it afterwards. The exception is a transcript
read. Drop that connection after the read, keeping the pin as a sweep root (R-BQ832). A recorded terminal host that a
directly integrated agent's Restart settles is pinned the same way and ended over that connection after the sweep.

The rollback of a create that failed after its host started roots its sweep at the pinned child in the same way. An
agent host's runtime may still be connecting then: the rollback waits for it to adopt the host, as long as one
connection attempt may take, and an agent host that runs and that its runtime could not adopt leaves the cleanup
unconfirmed (R-TMNM3).

A host start that itself failed (R-FPGPW) gives no root when no host is left. A new host that still answers with a tag
that reads as this session's, as an agent host that may be left or a terminal host that reported ready but could not be
adopted may, is read first, and its running child is pinned over the connection the host is then ended over, for the
rollback of a create or a Restart alike. One whose child cannot be read is ended all the same and leaves the cleanup
unconfirmed (R-TMNM3). For a failed create's agent host whose tag was already verified, that includes the verified
signal (R-BY6RJ) to that same process when it stops answering. A failed Restart's agent host whose child cannot be read
differs only when it may still run. It is then left running (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`,
R-BQ832). One that answered with this session's tag but was found gone before its child was read gives no root and
leaves the cleanup unconfirmed too (R-TMNM3). One already gone when the rollback first looks for it counts as no host
left, as above. A terminal host that stopped answering so gives no root either. Without a root the rollback goes by the
scope and the markers.

A session a create keeps because the sweep, or the end of that host or of its start, was not confirmed keeps the pinned
child as the root of its later Restart or Delete while this supervisor runs, and of its later Stop where Stop is not
refused (R-2ABHP). A terminal Restart whose cleanup was not confirmed does not keep the child its rollback pinned
(R-XJFA6). A later supervisor never read that host: once it has ended, only markers reach the tree (R-VWAAM), while a
recorded agent host that still runs is pinned as above.

Why: an agent host starts its child with no session marker, which the launch shim adds only later, and the agent or a
wrapper may scrub its environment or have it withheld; on a launch with no confirmed scope only a root reaches that
foreground tree (`CONTRACT/process-cleanup.md`, R-VWAAM, R-SB991).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/host_restart.rs::a_new_host_that_goes_silent_after_naming_a_running_child_leaves_it_unread,
test:crates/farhelm-supervisor/src/service/core/tests/replace_lost.rs::replace_after_a_chat_host_dies,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::closing_an_unreadable_tab_sweeps_the_pinned_child_and_spares_a_replacement,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::closing_a_placeholder_requires_a_pinned_child,
test:crates/farhelm-supervisor/src/service/core/tests/user_manager.rs::closing_a_placeholder_uses_the_child_and_scope_it_kept,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_failed_confirmation_reaps_the_agent_its_host_pinned_and_leaves_no_session,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_create_that_fails_before_its_agent_host_is_adopted_still_finds_the_agent,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_rollback_ends_an_agent_host_whose_child_it_cannot_read,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_kept_sessions_next_operation_reaps_the_agent_its_create_had_pinned,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_later_supervisor_deletes_a_kept_session_by_its_markers_alone,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_terminal_start_that_fails_with_its_agent_running_ends_that_agent,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_terminal_start_whose_agent_cannot_be_read_is_not_confirmed_cleaned_up,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_terminal_restart_that_loses_to_a_delete_ends_the_agent_it_started,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_lost_agent_host_start_ends_the_agent_it_had_running,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_session_kept_after_a_lost_agent_host_start_deletes_its_agent,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_lost_agent_host_start_whose_agent_cannot_be_read_keeps_the_session,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_failed_create_signals_the_host_that_froze_during_the_child_check,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_failed_create_spares_a_replacement_host_it_cannot_verify,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_failed_create_retries_once_when_the_first_tag_check_fails,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_restart_losing_its_host_during_the_child_check_is_unconfirmed,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_restart_restores_the_previous_run_when_its_host_was_already_gone,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_restart_leaves_a_host_hung_during_the_child_check_running,
test:crates/farhelm-supervisor/src/service/core/host_restart.rs::a_new_hosts_unreadable_child_is_reported_and_the_host_is_still_asked_to_end,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_restart_sweeps_the_agent_of_a_new_host_it_cannot_end,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_restart_whose_new_host_died_sweeps_its_agent_and_restores_the_previous_run,
test:crates/farhelm/tests/e2e/host_terminals.rs::stop_reaps_a_child_that_outlived_its_killed_host,
test:crates/farhelm/tests/e2e/host_terminals.rs::restart_reaps_a_child_that_outlived_its_killed_host,
test:crates/farhelm/tests/e2e/host_terminals.rs::delete_guards_roots_and_ends_a_host_agent,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::stop_reaps_a_direct_agents_unmarked_tree_from_its_pinned_child,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::restart_reaps_the_unmarked_trees_of_the_current_and_earlier_runs,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::chat_restart_retires_earlier_terminals_and_spares_tabs,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::terminal_restart_ends_only_chats_newer_than_its_held_terminal,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::delete_reaps_the_unmarked_trees_of_the_runtimes_and_recorded_hosts,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_carried_pin_roots_a_runtime_whose_host_is_gone_until_the_identity_changes,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_host_whose_running_child_cannot_be_pinned_is_not_adopted,
review

### R-EXVER: Stop leaves the host

A terminal host itself carries no session marker and sits outside the launch's scope. Stop therefore does not end the
host: it stays running and keeps showing the program's final screen.

enforced_by:
test:crates/farhelm/tests/e2e/host_terminals.rs::stop_kills_a_host_agents_tree_and_leaves_the_host_showing_its_screen

### R-2SM19: A launch that never started

A launch that never started is classified as such, and its error quotes the emulator's screen, only once the host's exit
record has been processed.

Why: the child can be reaped before its last output arrives; quoting the screen is sound because a host runs one child,
so the screen belongs to this launch.

A directly integrated agent's host has no screen: its error quotes the last lines the agent's stderr carried (R-8SQ2T).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_never_started_host_launch_quotes_the_emulators_screen,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_stop_classifies_a_host_launch_from_its_exit_record,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::stop_classifies_a_never_started_direct_launch_quoting_its_stderr

### R-VH7R6: A Stop that finds the child gone

A Stop that finds the child already gone waits up to two seconds for the host's exit record; if it does not arrive, Stop
records a plain exit, which the observer can still turn into the launch's error later. The launch shim's own failure
report (the sentinel) quotes no screen and is recorded at once.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_stop_before_the_exit_record_records_no_launch_failure,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_stop_before_the_exit_record_still_records_the_shims_report

### R-TN3Y6: Hook reports and the host's child

A hook report (the agent's per-launch conversation hook) is anchored at the host's child process. While the session's
entry is not yet published, the report is not refused: it waits for a later pass.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_host_agents_hook_anchor_is_its_child, review

### R-21907: Prompts wait for the catch-up

Prompt delivery checks whether bracketed paste is on from the emulator's modes, and only once the runtime has caught up
with its host's journal. Until then (after a supervisor restart, while the journal is still replaying), a prompt is
refused.

Why: before catch-up the modes the emulator holds are a past screen's.

A directly integrated agent has no emulator: its runtime refuses a prompt until it has adopted its host (R-D4659).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_prompt_to_a_host_agent_is_gated_on_its_paste_mode,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_prompt_waits_for_a_recovered_host_terminal_to_catch_up

### R-9FAC1: A prompt's paste and submit

A prompt is sent as one paste through an input sequence, then the submit through the same sequence once all of the paste
was written.

Accepted gap: input written between the two (an answer to a query the program asked meanwhile, a viewer's keys) lands in
the prompt.

Why: accepted rather than have the runtime hold its answers across two sends.

enforced_by: review

### R-CXYPQ: The hold wait's test

The orderly stop's pending-hold wait (R-PZH2F) decides whether a host terminal is held by comparing the "held" mark
(R-W3WFM) with the host child's pid. A directly integrated agent's agent host is not judged by a pid: its runtime holds
the host's only connection, so R-PZH2F counts any mark at its launch's path.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::the_hold_wait_waits_for_a_host_agents_child

### R-7GRHV: Only grid clients attach

An attach is refused, permanently (not as a retryable condition), with `InvalidRequest`, for a client that cannot show
grids. A client that can show grids gets a grid stream (R-M37BD). The attach names the stream it wants: a grid attach to
a directly integrated agent's session is refused, a direct-agent attach to a terminal is refused without detaching
whoever holds it, and a direct-agent attach is served by the agent's runtime (R-ZE9PQ).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_grid_client_attaches_a_host_agent_and_types_into_it,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::a_direct_agent_attach_to_a_terminal_session_is_refused_without_detaching_the_holder,
review
