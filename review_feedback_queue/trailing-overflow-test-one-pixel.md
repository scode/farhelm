# Approval overflow test demands a notice for exactly one pixel, which the shared rounding test explicitly excludes

Reviewed commit: cedd535b337d1d4233c2cb903e0327008143483e

## TLDR

A correct approval card can fail the layout test if its content ends one pixel below the visible area.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `warnings-1/l8` at `crates/gui/farhelm-gui/src/approvals/region_tests.rs:2529`.

Under crates/gui/farhelm-gui/src/, approvals/region_tests.rs:1094–1106 subtracts the body bottom from the lowest child
bottom. At exactly one pixel, :2529–2536 requires a notice. approvals/card.rs:954–961 uses rows_below with zero trailing
padding. For the same one-pixel overflow at the top, components/more_mark.rs:82–92 computes zero rows, as required by
:119–131. Compare the two predicates at equality and include one pixel in the test’s no-notice branch. This resolves the
oracle question from source. No claim that the fixed sizes currently hit equality or that a run failed.

Suggested bucket: other, test-only inconsistency.

Confidence: confirmed for the conflicting expectation.

Possible cover: none

Proposed drop: none
