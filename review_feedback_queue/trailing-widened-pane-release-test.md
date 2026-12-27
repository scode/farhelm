# The widened-pane test misses transient blank space in optimized builds

Reviewed commit: 5b157ec63bf4f865689e0ae7e49f197f4a3c7b4b

## TLDR

A blank frame while resizing a long reply could pass the test written to catch it in an optimized build.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `render-1/f2` at `crates/gui/farhelm-gui/src/direct_agent/tests/reach.rs:803-811`.

crates/gui/farhelm-gui/src/direct_agent/geometry.rs:658-664 records GapsSeen and asserts only in debug.
tests/reach.rs:803-811 checks multiple passes, omitted rows and the settled anchor, never the gap count. A first pass
that skipped too many rows and recovered on the second satisfies those checks. As in tests/reach.rs:258,321 assert zero
GapsSeen across the update. This was already true for tables and now covers the new prose case as well.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source for builds without debug assertions. No blank frame observed.

Possible cover: none

Proposed drop: none
