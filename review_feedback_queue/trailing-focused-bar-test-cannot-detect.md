# The focused-bar test cannot detect reuse of the old Delete or Suspend action during a sweep

Reviewed commit: 60c1971f4913b4144c4b929c857758306536184a

## TLDR

The test can pass even if pressing a focused button runs the previous selection’s handler during dragging.

## Details

Review navigation-4/l5 at 60c1971f4913b4144c4b929c857758306536184a

Static check of crates/gui/farhelm-gui/src/session_list/shift_drag_tests.rs:286-325. Only a is marked initially, then
only b and c. Contrary to lines 299-300, sharing a sandbox does not preserve eligibility.
bulk_environment.rs:454-460,475-477,526 filters by session key before the host check, and bulk.rs:1468-1476 filters
Delete identically. Reusing the old action would produce neither prompt nor traffic. The positive controls at 327-340
exercise the new selection only. Keep b marked initially too so an old action still has an eligible target. The test
does catch fresh actions running during the drag and local controls.

Suggested bucket: other, test coverage only. Confidence: confirmed by source.

Possible coverage: none
