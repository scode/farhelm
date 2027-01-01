# Copy replacement test never holds a press across reuse of the same request ID

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Same-ID replacement checks focus only. A held click regression could pass.

## Details

Review report questions-1/l6 on ec4239c70ed69d05f925dad16ea5bf66139bd55c

At crates/gui/farhelm-gui/src/direct_agent/tests.rs:8514-8538 only r1 to r2 is pressed. Lines 8546-8554 reattach r1 with
no mouse input. No other Copy test spans this transition. Compare those branches and check a held press across
reattachment with the same ID and changed title at the same position, asserting the clipboard is untouched. This closes
l6 and supersedes duplicate f3.

Suggested bucket: other, test coverage only. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
