# A refused create retry can mark a restarted session as failed while its agent runs

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Suppose the supervisor dies while creating a session with its own checkout, the user then restarts that session with a
chosen conversation, and that Restart can't confirm its result. If the original create is retried at the same time and
refused, the session is shown as a failed create although its agent may be running. A later Delete or Replace could then
end that agent without the usual warning.

## Details

Bucket: `highest`. A later Delete or Replace could end a running agent without the usual warning. The interleaving
follows from the source, but every route needs a supervisor crash, an unconfirmable Restart and an overlapping refused
retry. R-XJFA6 may accept it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-store-3/f5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-XJFA6 accepts, for 'two independent rare faults coinciding', that a process 'is later
killed without the usual warning'. That matches the worst consequence and the trigger. It doesn't name a running session
shown as a failed create, or R-CF6Z6 and R-N0C8H as excepted promises, so only part is covered. The reviewer proposed
the drop.

Location: `crates/farhelm-supervisor/src/store.rs:4627`

- settle_create_refusal_retaining_session (store.rs:4612-4627) is gated on id and outcome_state IN
  ('launching','interrupted'), not on generation, and sets failed_before_host = 1. The siblings delete_untouched_retry
  and restart_pending_launch do check generation 0.
- All callers go through retain_create_refusal (service/core.rs:16513). After a first insert or a takeover the session
  is off the map, so a Restart finds nothing. The one exposed caller is core.rs:9686, a retry refused by validate_retry
  before any takeover.
- That caller reads its evidence under directory admission. Restart drops directory admission (core.rs,
  drop(directory_admission), about 13278) before it opens its generation and keeps only the lifecycle claim. The refusal
  waits for that claim and re-reads the row, but does not compare the generation.
- A Restart that is confirmed running is safe: the UPDATE matches no row and the current entry is kept. The row stays
  'launching' at generation 1 in two cases: the Restart failed and could not confirm its host gone
  (direct_agents.rs:4051; the ambiguous arm after relaunch_into_terminal in core.rs), or the agent runs but the database
  write confirming it failed (host_restart.rs, the Err arm after ConfirmRunning; direct_agents.rs, 'could not confirm
  this restart durably'). In the second case a terminal agent's entry does hold its live terminal, and
  publish_retained_stored_session replaces it with an entry that has none.
- Then error_agent_ended (service/status.rs:420) answers true for a direct agent, against R-CF6Z6 and R-N0C8H; a
  terminal agent's Error counts as ended by itself.
- A dropped client connection does not add a route: handle_restart_session runs the Restart in its own task
  (service/handlers.rs:2470-2510).
- Fix: add 'AND generation = 0' to the UPDATE, or compare the re-read row's generation at core.rs:9686. No existing test
  covers this order.

Confidence: confirmed from source that the check is missing and that the lock order allows the interleaving; likelihood
very low.

possible_cover: R-XJFA6 (CONTRACT/durability-and-upgrades.md:307).

From R-XJFA6: its rules 'do not extend to a supervisor crash that lands at one exact moment of an operation, or to two
independent rare faults coinciding', under which it is accepted that 'a process on any host, the helm machine's own
included, is left untracked, is later killed without the usual warning, or keeps running beside a relaunch'. The
reviewer proposed a drop on that text. Its limits as a basis: the list of excepted promises does not name R-CF6Z6 or
R-N0C8H, and it does not mention a running session shown as a failed create. The one-line condition is worth adding
whenever this code is touched.
