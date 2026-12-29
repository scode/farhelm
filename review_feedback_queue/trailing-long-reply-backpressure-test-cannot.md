# The long-reply backpressure test cannot detect reordered deltas

Reviewed commit: 76da71620d6d10ad17972f6d9147e07764059ebd

## TLDR

The long-reply backpressure test cannot detect reordered deltas

## Details

Review codex-6/l7 at 76da71620d6d10ad17972f6d9147e07764059ebd

The shared helper at lines 49–57 now fixes both key and revision. The flood test at 666–721 claims delivery in order but
clones a single frame for every position and only compares against the same message. A permutation or a duplicate
replacing a missing delta passes. The indistinguishable text predated #6996, but its new revisions now also violate
R-5B6V2. Number successive deltas after the snapshot and assert the expected revision in each receive loop. The relay
test at 177–187 still distinguishes its live event by text, as does the filler in
crates/farhelm-supervisor/src/service/direct_stream.rs:715-740.

Suggested bucket: other, a gap in the regression test Confidence: confirmed by source

Possible coverage: none
