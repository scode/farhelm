# The huge-cell test would pass if completion skipped weighing the table entirely

Reviewed commit: b9fd283d3a8ecbf317d573267ad12f93eba16118

## TLDR

The test cannot detect a missing final comparison on tables exceeding the byte limit.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tables-1/f3` at `crates/gui/farhelm-gui/src/direct_agent/columns.rs:1473`.

crates/gui/farhelm-gui/src/direct_agent/columns.rs:1453-1473 checks only weighed after settle. The preceding refine
calls already assign that exact count at line 540 even with no scores. All fixture rows duplicate the header. A no-op
settle would satisfy the assertion. Use unequal values for which a final comparison must change widths, as at 1446-1450
but crossing the byte limit alone, or count actual scoring work.

Suggested bucket: other, coverage gap only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
