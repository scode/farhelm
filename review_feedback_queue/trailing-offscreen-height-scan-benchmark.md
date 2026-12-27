# The rows-visited benchmark omits a linear scan of offscreen prose heights on every redraw

Reviewed commit: 5b157ec63bf4f865689e0ae7e49f197f4a3c7b4b

## TLDR

The frame counts can suggest that a spinner redraw touches only nearby rows even though the app reads every skipped
row's height.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `render-1/l8` at `crates/gui/farhelm-gui/src/direct_agent/geometry.rs:352-375`.

In crates/gui/farhelm-gui/src/direct_agent/view.rs:9724-40 the new prose loop calls geometry.rs:352-375, which sums
every omitted height even on a settled frame. Gaps bypass RowsVisited, defined in tally.rs:30-31 to include rows
traversed without building anything. Its only increments (view.rs:7870,9735) count built rows.
tests/rendering.rs:586-599,621-623 reports both columns and tests/reach.rs:448-455 checks neither skipped height reads
nor their growth. Compare the settled traversal for the two plain fixtures. Obtain settled gap heights by subtracting
cached place endpoints within each contiguous prose or table-body run, or track height reads separately to expose that
work. The table implementation predates the prose change.

Suggested bucket: other, misleading performance evidence. No user-visible latency quantified.

Confidence: confirmed by source.

Possible cover: R-9AFFA requires omitting drawing and preserving heights, with no explicit complexity bound for summing
them.

Proposed drop: none
