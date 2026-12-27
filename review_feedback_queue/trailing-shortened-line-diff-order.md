# A layout-based viewer can get reordered additions without a clipping notice when the shared line is shortened

Reviewed commit: 58e25fd370c65289499c86b6a5c901406db2703d

## TLDR

The current desktop compares exact lines. The other comparison allowed by the stream contract can show an insertion in
the wrong order.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `render-2/l2` at `crates/farhelm-supervisor/src/direct_agent/transcript.rs:593-612`.

Synthesis clarification from source. This is an ambiguity in applying the two-comparison promise to the later clipping
step. The initial reduction itself works. In crates/farhelm-proto/src/direct_agent.rs:1405-1416 the reduction protects
suffix lines that match a prefix after tab expansion. Consider an old file of one long space-indented line beyond 16
KiB. New text starts with its shorter tab equivalent, then a distinct short line, then the original line. The first two
fit together. Layout comparison of the originals takes the first line as common, showing the distinct line then the old
line. crates/farhelm-supervisor/src/direct_agent/transcript.rs:579-612 instead takes the exact suffix, clamps that
shared line to 64 bytes on both sides and keeps both inserted lines with cut=false. The layout prefix no longer matches.
It displays the tab equivalent then the distinct line. Verify the layout comparison in
crates/farhelm-proto/src/direct_agent/tests.rs:1478-1479 against the supervisor's fitted result as well as the initial
reduction. Preserve overlapping context or explicitly limit the second reduction's guarantee to exact comparisons and
reconcile R-BGGMT.

Suggested bucket: other, contract only.

Confidence: confirmed by source. No current same-protocol layout-comparing desktop identified (proto
direct_agent.rs:1327, GUI transcript.rs:2684-2695). Correction to initial wording:
spec-lore/crates/farhelm-proto/HISTORY.md:100-106 explicitly identifies a shipped layout viewer in v0.47, whose protocol
overlap ended at 108. This is not a claim of a cross-version runtime failure.

Possible cover: R-BGGMT, crates/farhelm-proto/src/direct_agent/CONTRACT.md:361-371 permits shortening shared lines but
also says the reduction serves both comparisons.

Proposed drop: none.
