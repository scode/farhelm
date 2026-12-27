# The council can credit earlier answers to a replacement model after a seat change

Reviewed commit: 0c960bb87034dff77aa532de86df989a6f719d9b

## TLDR

The council can credit earlier answers to a replacement model after a seat change.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tools-1/f2` at `scripts/product-council.ts:217`.

Lines 217,249–252,260,265 reload current seats but key all saved replies and sessions only by letter. Lines 323–345
reread seats again to attribute answers. A seat upgrade between round and draft, allowed generally at
product-council/AGENTS.md:18–19, labels the old vote with the new model even without a debate. A resumed debate could
also change model or effort in place. Persist and compare the initial seat roster on retry and draft, and test a changed
roster.

Suggested bucket: other, maintainer tooling only.

Confidence: confirmed by source inspection only.

Possible cover: none

Proposed drop: none
