# A failed direct Restart whose undo cannot be saved leaves the session stuck and loses its history

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If restarting a chat-style agent fails and Farhelm also cannot write to its database at that moment, the session gets
stuck. Its transcript cannot be opened, and Stop and Restart keep answering 'cannot be read right now; try again
shortly' until Farhelm restarts on that host. After that the session can be restarted, but its earlier history is gone
from Farhelm.

## Details

Bucket: `highest`. The session's transcript is lost from Farhelm: the old host still has it, but the next Restart that
works ends that host without carrying it. trailing-ambiguous-restart-loses-transcript.md is `highest` for the same loss.
Until the supervisor restarts, the session also refuses Stop and Restart. The reviewers suggested `other` because it
takes a failed start and a failed write together.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-core-direct-2/f5`, `sup-core-direct-3/l8`, `sup-core-direct-1/f4`. Source
and contract analysis only, unless the text says otherwise.

Coverage check when recorded: Possible cover: R-DCCV6 (CONTRACT/global.md) accepts losing durable state to a filesystem
error, 'such as a Resume offer whose restoration after a failed Restart with also fails'. That is the same failing
write, but a different loss, and it does not mention a session that refuses Stop and Restart.
trailing-ambiguous-restart-loses-transcript.md has the same transcript loss from a neighboring branch (the sweep
unconfirmed, not the undo refused).

Location: `crates/farhelm-supervisor/src/service/core/direct_agents.rs:3923`. From reading the source; nothing was
executed.

1. `restart_direct_session` closes the old runtime with `close_if` and claims the generation. On a definitive start
   failure it calls `restore_after_failed_direct_restart` (3747).
2. That function (3916-3936) calls `store.abort_relaunch`. On Err it only logs, treats it as not restored, and returns
   without `reopen_previous_runtime`. It returns nothing, so the reply is only the start's own error.
3. The session map keeps the old entry with its closed handle, at the old generation, while the row holds the claimed
   generation as launching with an empty address (`store.rs`, `begin_relaunch_named`). A closed handle never reopens;
   attach answers 'the agent's runtime was closed' (`direct_agent/runtime.rs:3172`).
4. `DirectStatus::agent_running` is None for a closed runtime and it is not stopped for good, so
   `direct_restart_may_stop` (813) and `unreadable_direct_stop_refusal` both say 'cannot be read right now ... try again
   shortly'. I found no path that republishes the entry: the ticker does not, and `recover_unconfirmed_direct_launch`
   requires an entry with no runtime and the row's generation. A tab open answers 'restart the session first', which is
   refused too.
5. After a Restart with, the row holds the replacement launch while the entry still describes the previous one, contrary
   to R-C0AHZ: 'The entry a failed relaunch republishes describes whichever launch the row then holds.'
6. At the next supervisor start the row awaits confirmation, and the reload looks only for a host of the row's own
   generation (`core.rs`, about 7422-7443; `find_recorded_launch_host` requires the tag to name that generation). The
   previous run's host belongs to an earlier one, so the entry gets no runtime and the old transcript is not shown. A
   Restart then carries nothing, and settles and ends the old host as an earlier launch (`restart_direct_session` with
   no runtime), so its transcript is gone from Farhelm. The recorded conversation is kept, so the agent can still
   continue it, and an agent that reloads its history shows it again.

The terminal Restart handles the same Err (`core.rs`, the match on `abort_relaunch` about 14080-14125): it sets the
outcome to launching and republishes the entry under the claimed generation with its previous terminal.

Tests: `a_failed_restart_keeps_its_previous_host_adoptable_under_the_new_generation` covers a restore that works. None
refuses the abort.

How to verify: follow the Err arm at 3923-3935, then `direct_restart_may_stop` for `Link::Closed`. Fix: on Err,
republish under the claimed generation as launching with the row's launch and a fresh runtime on the previous host (no
new host remains at this point), and add the store error to the reply. Keep the no-op for a vanished row.

Suggested bucket: other. It needs two failures together, the agent was already stopped, and the conversation itself is
kept. Confidence: confirmed by source for the stuck state, the wrong advice and the reload; that a full disk produces
exactly this pair is plausible and not established.

Possible cover: the function's doc comment says it 'leaves the entry as it is, for the delete or the next start's
reload', which is a comment, not a rule. R-XJFA6 (`CONTRACT/durability-and-upgrades.md`) accepts 'two independent rare
faults coinciding', but its list of accepted results does not include a session whose Stop and Restart are refused, and
a full disk would be one fault, not two independent ones.

Two other reviewers found the same defect independently. They add:

- Stop is refused at `service/handlers.rs:900-908`, and a Delete that requires the agent to have ended is refused by
  `still_alive_for_delete` in `core.rs`. An unconditional Delete still settles and ends the old host.
- A closed runtime's `agent_running()` and `stopped_for_good()` are both None (`direct_agent/runtime.rs:2558-2594`), its
  task has returned, and `reopen_closed_direct_runtime` is called only for a failed Delete, so nothing reopens it.
- The terminal path logs that the session "lists as unknown until it is restarted again" (`core.rs:14106-14117`), so
  Restart stays possible there.
- The reply carries only the start failure, although R-0GZCQ asks for a concrete, actionable error for each failed
  operation.
- Route: the new host fails to start (the launch spec cannot be written, or the host program cannot be run) and the
  store's next write fails. A disk that fills up could cause both; how SQLite behaves then was not established.
