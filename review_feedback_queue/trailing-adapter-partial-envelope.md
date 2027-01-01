# Partial-reply assertions miss private fields outside the event object

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The test for withholding private reasoning would still pass if the adapter moved thinking or signatures onto the outer
frame.

## Details

Review report adapter-1/f3 on a564263f0905fd2617902530b5a4f943169ab888

crates/farhelm-supervisor/src/direct_agent/claude-v1.test.mjs:339-344 checks version then returns the whole frame, but
790-800 compares only its event for indexes 0 through 4, including the signature delta added by 95812f3f8. Compare lines
803-824 which check the entire redacted start and completed message. R-ZE9PQ covers the whole output. Assert the exact
envelope on every iteration for both versions.

Suggested bucket: other, coverage only. Confidence: confirmed from source. No current disclosure claimed.

Possible cover: none

Proposed drop: none.
