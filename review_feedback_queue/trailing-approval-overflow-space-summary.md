# Approval layout summaries omit the permanent space needed for the overflow notice to prevent oscillating cards

Reviewed commit: cedd535b337d1d4233c2cb903e0327008143483e

## TLDR

A layout following the short rules can move the answer buttons back and forth when the card just fits without the
warning line.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `warnings-1/f2` at `CONTRACT/agent-cli-approvals.md:95`.

Added range-end references. R-ZGZWJ detail at CONTRACT/agent-cli-approvals.md:499. R-83KZX at
crates/gui/farhelm-gui/src/approvals/INTERNALS.md:28,111-114. See card.rs:945 and region_tests.rs:2619 in that
directory. R-ZGZWJ and R-83KZX summaries describe the notice and measured minimum but do not require the blank line when
nothing is hidden. Their details in CONTRACT/agent-cli-approvals.md and
crates/gui/farhelm-gui/src/approvals/INTERNALS.md require reserving that height always. A pane cap between the two
minima with a window that fits the whole body alternates between showing the notice in the pane and dropping it in the
window. Compare the_line_above_the_answers_never_moves_the_region_back_and_forth in
crates/gui/farhelm-gui/src/approvals/region_tests.rs and MoreBelow in card.rs. Add the invariant to both summaries.
Current code reserves the height.

Suggested bucket: other, specification only.

Confidence: confirmed by source and contract comparison.

Possible cover: none

Proposed drop: none
