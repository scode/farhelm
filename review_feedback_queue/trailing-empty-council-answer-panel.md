# A review page can offer council feedback with an empty full-answer panel

Reviewed commit: bda0114b12661c04d239bac9b6a74db5550ed8f2

## TLDR

A review page can offer council feedback with an empty full-answer panel.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tools-1/l3` at `scripts/plans-landing/landing.py:1060`.

Confirmed validator gap. Lines 1059–1061 test the entire tail including any Maintainer review, then 1070 removes that
section. A blank answer section before that review passes. scripts/plans-landing/test-landing.py:749–757 promises
refusal but only tests a missing heading. The separate scripts/product-council.ts:370–378 check would catch this
malformed record, but cmd_review_page at 1344–1361 reads directly. Split into sections first, then validate the actual
answer body and test a following section.

Suggested bucket: other, maintainer tooling only.

Confidence: confirmed by source inspection only.

Possible cover: none

Proposed drop: none
