# The longest context hover can lose digits without failing its fit test

Reviewed commit: 79a7286aab383c6033835106493c30342470557c

## TLDR

The test checks the counts requested for the tooltip but would miss digits cut off inside the card.

## Details

Review messages-4/l4 at 79a7286aab383c6033835106493c30342470557c

Source only, no observed rendering failure. crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs:1484-1525 compares
shown.text to the expected label and checks the card rectangle against the viewport.
crates/gui/farhelm-gui/src/layers/tooltip.rs:267,981-1005 builds that text independently of drawing. The line clamp at
:1102 can shorten the painted words inside an otherwise fitting card. Trace the two paths or check that reducing the
clamp would leave both assertions unchanged. Assert the complete visible text runs in the card including the last digits
for both counts under R-3VV6W.

Suggested bucket: other, test coverage only. Confidence: confirmed by source.

Possible coverage: none
