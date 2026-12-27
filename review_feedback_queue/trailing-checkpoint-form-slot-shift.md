# An answer that frees a form slot before checkpointing can shift later request IDs on recovery

Reviewed commit: 9796af8970b0245b8712e00e93d5182b02efb93e

## TLDR

A connection loss can attach a later question's identity to another question even with short forms and a complete output
history.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-2/l7` at `crates/farhelm-supervisor/src/direct_agent/acp.rs:4416`.

Start with eight small waiting forms checkpointed. Answering the first removes it immediately (acp.rs:4521-4525).
runtime.rs:1595-1601 requests a checkpoint but the host event and wake branches at 4774-4787 can both be ready and
output can be processed and published first (4172-4199,3877-3890). Consider a new form B, an agent withdrawal of a
different old form, then new form C in that output. Live B fits and gets the next number, withdrawal frees a slot and C
fits too. Losing the connection before the checkpoint at 4925-4931 restores eight waits. Replaying the same output
declines B at acp.rs:4416-4418 without consuming a number, removes the other wait at 4462-4473 and gives B's number to C
at 4427-4450. R-650Q4 permits losing the unrecorded answer, not renaming subsequent requests without a journal gap
(R-FW5K0, R-5B6V2). Allocate identity from stable journal position or defer exposing dependent IDs until recovery can
repeat admission. Check recovery with pending output and an unrecorded user answer.

Suggested bucket: other, rare interrupted recovery with changed waiting list and identity, no established automatic
misdelivery.

Confidence: confirmed by source and contract, no execution.

Possible cover: related to l1 but independent of timestamps, byte limits and clock changes. A fixed timestamp
reservation does not fix this.

Proposed drop: none
