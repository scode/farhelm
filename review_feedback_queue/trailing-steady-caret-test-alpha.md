# The steady-caret test accepts a translucent edge that lets the blinking stroke show through

Reviewed commit: 4ff332644007c5a6aae2bce3a8c7a25a91097394

## TLDR

The test would miss a prompt caret that flickers over text because its left edge is partially transparent.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `composer-1/f1` at `crates/gui/farhelm-gui/src/components/tests/text_input.rs:1506`.

crates/gui/farhelm-gui/src/components/tests/text_input.rs:1493-1510 normalizes the color to full alpha before comparing
and stores only bounds for each nonzero thin quad. Lines 1556-1557,1578-1584 require a solid edge in prose but check
only count and geometry. Trace an edge painted in the block's translucent green instead of its original opaque green at
components/text_input.rs:302-317. Every check would pass while Kit's blinking stroke could still be seen. Retain the
edge alpha and require full opacity and containment of the underlying stroke. The current production edge is opaque.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
