# Uncertain delivery of answers

Reviewed commit: 9796af8970b0245b8712e00e93d5182b02efb93e

## TLDR

An answer reported lost can still reach the agent. Retrying could repeat the action.

## Details

Partial later fix. R-ACCKR distinguishes prompt handoff uncertainty and end_driver now separates prompts. Non-prompt
user input still receives the categorical warning. R-FW5K0's ID reuse exception is different. Check whether the
remaining warning is kept durably before applying the rare diagnostic filter. See
`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (R-ACCKR: The prompt queue),
`crates/farhelm-supervisor/src/direct_agent/runtime.rs` (end_driver).

### Evidence at the reviewed revision

Partial later fix. R-ACCKR distinguishes prompt handoff uncertainty and end_driver now separates prompts. Non-prompt
user input still receives the categorical warning. R-FW5K0's ID reuse exception is different. Check whether the
remaining warning is kept durably before applying the rare diagnostic filter. See
`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (R-ACCKR: The prompt queue),
`crates/farhelm-supervisor/src/direct_agent/runtime.rs` (end_driver).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-2/l5` at `crates/farhelm-supervisor/src/direct_agent/runtime.rs:1494`.

Confirmed l5. crates/farhelm-supervisor/src/direct_agent/runtime.rs:1473-1505 discards every intent on request ID reuse,
giving all user inputs a definitive failure. This includes Sent awaiting acknowledgment (313-314,2272-2298) and
Inherited already accepted but not fully written (2136-2144). Output still arrives while acknowledgments are pending
(4740-4798). Nothing here closes the child's stdin or cancels the host's queue. crates/agent-host/CONTRACT.md:680-708
R-2EFTN requires those accepted bytes to keep going. The test
an_agent_that_reuses_a_waiting_request_id_loses_its_session uses only an unsent prompt. Keep tracking sent and inherited
entries to settlement or report uncertain delivery for them. Reserve definite failure for unsent or discarded input.
Synthesis revision: driver.rs:159-174 labels an answer as user input. GUI transcript.rs:1426-1430 shows the false
warning after the answer was already recorded. The host can finish writing the original bytes while the protocol is
abandoned. No code here retargets those bytes to the second waiting form. Reuse of the answered RPC ID before the agent
reads those bytes is a separate case explicitly accepted by R-FW5K0 at CONTRACT.md:1565-1571. No automatic retry or
established destructive action. A demonstrated repeated destructive operation would change the bucket.

Suggested bucket: other, misleading recovery advice in a rare protocol fault. No demonstrated loss of work.

Confidence: confirmed by source and contract only.

Possible cover: R-FW5K0 accepts reuse after answer acceptance but this concerns delivery reporting on a separate waiting
ID collision.

Proposed drop: none
