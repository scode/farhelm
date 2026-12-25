# Restarting a direct agent while it reloads its conversation throws away the full earlier history

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Some chat-style agents continue a conversation after a Restart by sending the whole history again. If that gets stuck
and the user restarts again, Farhelm keeps only the part that had arrived so far and throws away the full history it had
kept as a fallback. If the next attempt fails too, the session's history in Farhelm is gone. Warnings that named
undelivered prompts are lost even if it works.

## Details

Bucket: `high`. The warnings that named undelivered prompts are lost for sure, and the session's visible history is lost
for good if the next load fails too. It would be `highest`, as the since fixed
trailing-ambiguous-restart-loses-transcript.md was (now in `TRIAGE_OUTCOMES_ARCHIVE.md`), once a shipped agent is shown
to continue by `session/load` and to get stuck or fail there twice; that was not checked.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-direct-runtime-1/l1`, `sup-core-direct-2/f6`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: No queue file or rule covers it. trailing-rehydrate-failed-discards-recovery-warnings.md
is about a failed load, not a Restart during one.

Location: `crates/farhelm-supervisor/src/direct_agent/runtime.rs:2321`. From reading the source; nothing was executed.

At the start of a session/load the core moves the carried transcript into `set_aside` and starts a near-empty one
(`runtime.rs` `Core::apply`, `Rehydrate::Begin`). A failed load puts `set_aside` back; a finished one re-issues its
current-run warnings (`Rehydrate::Done`). `Core::carried_run` (`runtime.rs:2321-2327`) reads only
`self.transcript_events()` and never `set_aside`, and CarriedRun has no field for it; Restart uses that both at the
decision and after the close (`service/core/direct_agents.rs:3492`), and `restart_carry` (:869) appends the separator
after it. The checkpoint does save `set_aside` (`runtime.rs:2344`, `checkpoint.rs` RuntimeV1Out), so a supervisor
restart mid-load is handled and only Restart loses it. Restart is not refused during a load: the refusals cover a
runtime that is not connected or caught up (`direct_restart_may_stop`, `restart_may_close`), and a live loading run is
connected with its agent running. Consequences: (1) the new run's own failed load restores the fragment, not the full
history; (2) the warnings naming prompts the run before last still held (R-ACCKR, R-TK73X) sit only in `set_aside` and
are never shown again, even when the next load succeeds, because `current_run_warnings` then reads the fragment.

Verify: source trace above; a unit test can call `carried_run` on a core after `Rehydrate::Begin`. Fix: while
`set_aside` is present, carry it (it already keeps later checkout notices) rather than the partial replay, and carry its
current-run warnings past the new separator.

Suggested bucket: high; visible history and undelivered-prompt warnings are lost, but the agent still holds the
conversation, so a later successful load brings the history back. If the lost warnings are judged to be the only sign
that a user's prompt was dropped, it could be highest. Confidence: confirmed by source, not executed.

Possible cover: none found.

A second reviewer found the same defect and adds:

- Route: a Restart of an agent that advertises session/load but not session/resume (or whose resume fails), then a
  second Restart, with consent, before the load is answered. A load that hangs is an obvious reason to do that; no time
  limit on it was found in `acp.rs` or `driver.rs`.
- The set-aside transcript comes back only on `Rehydrate::Failed`, which the driver raises when the load or the run
  fails or the agent ends (`acp.rs:1798`, `abandon_load`). `close_if` only marks the runtime closed, so nothing puts it
  back before Restart reads the run. The old host, whose checkpoint has the only full copy, is ended once the new one is
  published.
- `restart_carry` refuses only a run that names a different conversation, and the captured conversation is still stored.
- R-A6JEC (`direct_agent/CONTRACT.md`): "A carried transcript stays, a failed load's included, and so does one whose
  load never finishes because the agent ends or its output is lost." A Restart ends the agent. R-ACCKR promises the
  warnings again after the replay. Stop followed by Restart loses nothing, since the agent's exit restores the
  transcript first.
- Tests: `a_load_cut_short_keeps_the_carried_transcript` covers an output gap and an exit. No test reads `carried_run`
  while a load is out; one could call it on that test's loading core.
- It also suggested high, not highest, because Farhelm keeps the conversation ID, the agent normally still has its own
  copy, and the history is lost only if the next load fails too. How often a load stalls was not measured.
- R-TK73X lets a replay replace the carried transcript, but describes a replay that completes.
