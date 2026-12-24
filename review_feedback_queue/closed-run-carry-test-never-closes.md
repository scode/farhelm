# The test that a closed run still carries its queued prompts never closes one

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm promises that a Restart names every waiting prompt it drops. The tests meant to protect that promise skip the
step where the old run is closed, and the case where the conversation changes meanwhile. Two real gaps in the promise
exist in those places.

## Details

Bucket: `other`. A gap in tests with no direct effect on users.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-core-direct-2/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Point 3 (the fallback after a clear is never reached by a test) is partly in
trailing-restart-fallback-stale-queued-warnings.md, which records the test gap for that fallback. Points 1 and 2 are not
covered.

Location: `crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:3559`. From reading the source; nothing was
executed.

1. `a_restart_carries_the_prompts_still_held` (`direct_agent/runtime/tests.rs:3559`) says 'closing must not have emptied
   the queue first' and specifies 'a closed handle around it'. It builds `DirectAgentHandle::reporting` with
   `Link::Closed` and installs a core by hand. It never calls close() or `close_if()`, so `mark_closed`
   (`direct_agent/runtime.rs:3766`) never runs and state.closed stays false. A change that emptied the queue on close
   would leave this test passing.
2. No test applies an agent event after the close. The other tests that read `carried_run` do so on an open or retired
   handle.
3. No test finishes a clear into a different conversation during a Restart's settle. In
   `service/core/tests/direct_agents.rs` the three tests with a clear in flight use `clear_gated_agent`, whose agent
   answers the clear with the conversation it already has (stated in the doc of
   `a_restart_refuses_while_a_clear_holds_prompts_and_keeps_the_viewer`), and those with a settle end in a refusal. So
   the `unwrap_or(decided)` fallback at `service/core/direct_agents.rs:3490-3501` is never reached with a moved
   conversation. `restart_carry` is tested one call at a time.

Two product defects sit behind this gap: the fallback drops the prompts queued since the decision without naming them,
and an event read after the close can release a queued prompt that is then shown as sent.

How to verify: search the test files for close, `close_if`, `carried_run` and NewConversation. Fix: close the handle in
the first test, add a runtime test that applies a turn's end after `close_if`, and a service test whose clear opens a
new conversation during the settle with a prompt queued behind it.

Suggested bucket: other; a test gap with no direct effect on users. Confidence: confirmed by source.

Possible cover: none known. R-BPTZ2 is marked `enforced_by`: review.
