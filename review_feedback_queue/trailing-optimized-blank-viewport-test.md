# Optimized jump and resize tests miss a transient blank viewport

Reviewed commit: 2e3fa03a12fd9364cd807bc0cc5788645ec0e801

## TLDR

The tests for immediately drawing the destination of a jump or resize can pass when the first frame shows a blank space
in place of text.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tables-2/l7` at `crates/gui/farhelm-gui/src/direct_agent/tests/reach.rs:492`.

In crates/gui/farhelm-gui/src/direct_agent/, geometry.rs:663–664 counts visible gaps but only asserts in debug.
tests/rendering.rs:293–298 collects all passes without checking them. tests/reach.rs:492–500 checks offset, range and
newly learned heights. A gap with the correct cached height can satisfy all three. Lines 804–811 check pass count, fewer
rows and final anchor only. Inspect both with debug assertions disabled. Require work.total(Stage::GapsSeen) == 0 as at
line 258, and at least one draw for the jump. This is a coverage issue, no blank frame observed.

Suggested bucket: other, test-only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
