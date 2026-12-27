# Generated work test permits duplicate durations when an earlier turn has no work

Reviewed commit: e4817989eb61ff9dedea5db0e3bce3c710ae63b5

## TLDR

A regression showing the same elapsed time on two stretches of one turn can pass the test intended to catch it.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `work-1/l8` at `crates/gui/farhelm-gui/src/direct_agent/transcript/work.rs:1560`.

Source inspection at crates/gui/farhelm-gui/src/direct_agent/transcript/work.rs:1401–1407 promises per-turn uniqueness.
Lines 1462–1466 increment ends even for reply-only or empty turns. A reply-only timed turn followed by a timed turn with
two stretches permits two spans on the latter at 1560. Both viewers use the same projection at 1517–1538 and every
duration is 48 seconds. The deterministic checks at 793–821 cover specific ownership cases but do not fix this oracle.
Verify by comparing the bound of two with the required one for those two stretches. Track expected turn boundaries
independently and assert at most one timed group within each, on its last stretch.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source, no execution.

Possible cover: none.

Proposed drop: none.
