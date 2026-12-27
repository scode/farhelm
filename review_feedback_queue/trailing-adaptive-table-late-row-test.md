# The adaptive-width accessibility test skips the entire late row it meant to check

Reviewed commit: e53c5b11c08aff30e3e0a36b32a9efc28c56871c

## TLDR

A regression losing accessible names on later rows during live column changes could pass this test.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tables-1/l3` at `crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs:878`.

crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs:876-881 pairs four headings with eight flattened values. Zip
stops after the four cells of WORKERS[1], never testing WORKERS[9]. Iterate over rows first and zip each with the
headings. Lines 918-922 exercise named nodes on a separate already-complete table, not this streaming sequence.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
