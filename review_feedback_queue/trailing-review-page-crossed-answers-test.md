# The review-page test cannot detect a plan and effort showing each other’s council answers

Reviewed commit: bda0114b12661c04d239bac9b6a74db5550ed8f2

## TLDR

The review-page test cannot detect a plan and effort showing each other’s council answers.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tools-1/f7` at `scripts/plans-landing/test-landing.py:797`.

The test at 749–809 requires each decision to show its members’ answers. Both populated entries use the same opinion and
record. Picker IDs are checked in order, but the answer text is checked only for presence anywhere. A swapped or
duplicated opinion or one empty panel would pass. Use distinct records and opinions and assert contents and allowed
choices within each corresponding block. The current renderer at landing.py:1309–1315 does use distinct keys. This is a
test gap only.

Suggested bucket: other, maintainer tooling only.

Confidence: confirmed by source inspection only.

Possible cover: none

Proposed drop: none
