# The test for preserving shorter setting values during truncation uses fake font metrics

Reviewed commit: 4ff332644007c5a6aae2bce3a8c7a25a91097394

## TLDR

The check for keeping shorter settings readable beside a long model name cannot catch clipping specific to the app’s
real fonts.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `composer-2/f1` at `crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs:444`.

crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs:438–458 deliberately relies on TestAppContext advancing invisible
isolates and asserts painted ellipsis and exact shorter strings at fixed widths. This conflicts with
crates/gui/farhelm-gui/INTERNALS.md R-VE9DD. The real-font matrix at tests/strip.rs:388–435 checks available space after
all settings, not which values lost text. Compare those assertions and run the same mixed-length check under
with_real_text_system with suitable widths. Keep a separate synthetic measurement check if useful.

Synthesis: tests/strip.rs:188–211 checks visible_bounds only for labels. For values it records bounds and whether the
string ends in an ellipsis. Drawn::check at :105–147 checks spare space only when it detects an ellipsis. A shortened
value without the ellipsis still fits its pair, and :412–420 compares the accessible name rather than visible text.
Assert the actual whole short values and the long value’s ellipsis in the real-font matrix. The separate 8-way metadata
test at :332–354 does check live changes but starts after decoding, so it cannot cover composer-1/l3 or l4.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source, no test run.

Possible cover: R-VE9DD requires real text for truncation.

Proposed drop: none
