# The completion-order test never has two text openings awaiting completion together

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A change that swaps which preview gets corrected could pass the test meant to catch it.

## Details

Review report adapter-2/f1 on 288c654926840e7d113f99730b0bad5c0d61d2aa

In crates/farhelm-supervisor/src/direct_agent/claude/replies.rs:378-394, index 0 has no text and is ignored at 221-224.
The first final at 384 consumes index 1 before index 2 opens at 386. Both completions therefore see exactly one
candidate. Reading 269-273 shows that removing the newest pending entry instead of the oldest passes even the ID
assertions at 413-417. Preserve the existing late and duplicate checks, and also assert the order with two eligible
pending blocks before either final and distinct expected IDs. This tests the broader local contract even if the SDK
usually completes a block before its stop.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source.

Possible cover: R-ZE9PQ explicitly cites this test for ordering and accepts completion across stream stop.

Proposed drop: none
