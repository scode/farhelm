# Make direct-agent recovery failures cheap to test

Status: finished

When a connection drops, the supervisor needs to distinguish input the host never accepted, input it accepted but hasn't
written, and input the agent already received. Make the important sequences cheap to check repeatedly without
reproducing a disconnect at just the right instant.

[#5450](https://github.com/scode/farhelm/pull/5450/changes) and
[#5464](https://github.com/scode/farhelm/pull/5464/changes) dealt with durable publication and warnings across a clear.
[#5612](https://github.com/scode/farhelm/pull/5612/changes) distinguished a clear the agent couldn't have seen.
[#5616](https://github.com/scode/farhelm/pull/5616/changes) covered overlong replies.

## Constraints

Use the synchronous core and existing fixtures in `crates/farhelm-supervisor/src/direct_agent/`. Start from
`checkpoint/tests.rs` and `runtime/tests.rs`. Assert which byte ranges the supervisor offers again, which reach the
agent and which remain pending. Unaccepted input can be retried. Identical prompt text alone proves nothing about
duplicate delivery. Keep checkpoint coverage independent of delivery state, preserve wire and checkpoint formats and
retain golden tests and async coverage for publication order.

Preserve behavior. If consolidating duplicate delivery rules exposes drift in those exact rules, correct it in the same
plan. Pin the intended outcome in a regression test and explain the evidence in a focused fix PR. Respect spec and
approval requirements. Finding an unrelated bug while writing tests doesn't authorize a fix.

## Direction and reassessment

Put the multi-message cases in the first PR of the delivery-state change. Vary the written position, a lost
acknowledgement and a second disconnect. Then make contradictory delivery states unrepresentable. Keep evidence of how
far an inherited message remained unwritten with that state.

Did the tests distinguish legitimate retry from duplicate delivery and expose the relevant recovery boundaries? If so,
consider checkpoint acceptance either side of queue removal, then ambiguous clears. Compare durable commitments and
warnings. A restored prompt can have a new ID and an unrecorded change can roll back with a warning. Distinguish
reconnecting a live runtime from rebuilding one. Stop at explicit cases unless a reliable way to predict the outcomes
makes bounded generation worthwhile.

## Review of direct-agent-delivery-state

[#5730](https://github.com/scode/farhelm/pull/5730/changes) distinguishes retries from duplicate input across two
disconnects using the byte positions the host reports. [#5733](https://github.com/scode/farhelm/pull/5733/changes) made
delivery state explicit and kept checkpoint coverage independent. One retraction is already covered by
`a_replacement_warns_about_an_unsaved_retraction`. Two let us check a checkpoint that covers only the first removal.
Leave ambiguous clears for later.

Continue. Next TODO in Plan follow-ups

**Check recovery after taking back two queued prompts.** Disconnect after the host has saved only the first removal,
then repeat with both saved. Compare the restored queue, what the user saw before the disconnect and when Farhelm warns
that a prompt may still be sent. Use the existing direct-agent recovery fixtures.

## Review of two-prompt-retractions

[#5741](https://github.com/scode/farhelm/pull/5741/changes) checks what the user saw against what the host saved. If
only the first removal was saved, one prompt returns with a warning. Saving both leaves an empty queue without that
warning. Use explicit cases again to check a late reply while a retry is pending.

Continue. Next TODO in Plan follow-ups

**Test retrying `/clear` after a disconnect.** Have the first reply arrive while the user is waiting for the second
`/clear`. Check which conversation gets the next prompt, what warning the user sees and that the late reply can’t settle
the retry. Keep this step to tests.

## Review of clear-retry-late-reply

[#5750](https://github.com/scode/farhelm/pull/5750/changes) confirmed that a late reply to the first `/clear` leaves the
prompt queued. Only the retry's reply releases it, once, to the conversation that reply names. The existing behavior
passed. The test simulates missing output directly.

Finish here. The explicit cases distinguish deliberate retries from duplicate delivery and check which queue changes
survive a disconnect. Forcing a real host to discard output would test its storage limit separately.
