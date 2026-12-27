# The exact-corner regression test searches two separate trees and would pass with the rounding bug

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

The test meant to catch incorrect drawing order at narrow overlaps can pass even if the combined rectangle loses the
edge in question.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `drawing-1/l2` at `vendor/gpui/src/bounds_tree.rs:1367-1385`.

At vendor/gpui/src/bounds_tree.rs:1374-1383 the first rectangle occupies tier 0 because it fills the scene. The second
has half-perimeter 11 against about 1010.1, below 6.25%, so goes to tier 2 (14-16,791-811). Both initialize separate
roots (628-642). Their only union determines tier selection, which is unchanged by the rounding in the comment. The
third search misses the cached path and finds the original quad via its uncombined root (832-855,576-585). Even a lossy
union still returns order 2. Check the tier calculations and assert the exact combined right edge directly, or ensure
both inputs share the same root before checking the overlap. Carry any local test adjustment in the vendor patch layer.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source, no execution.

Possible cover: none.

Proposed drop: none.
