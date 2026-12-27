# The council counts incomplete votes even when the decision or reasoning is blank

Reviewed commit: 0c960bb87034dff77aa532de86df989a6f719d9b

## TLDR

The council counts incomplete votes even when the decision or reasoning is blank.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tools-1/l2` at `scripts/product-council.ts:62`.

Confirmed against product-council/.agents/member.md, Your answer and Debating, which require prose or explicit None.
Lines 60–67 check only headings and match verdicts anywhere. Lines 268–271 and 285–290 mark such a reply complete and
count it, even as unanimous. The chair still reads the answers. The test at 465–481 checks missing questions and
headings but misses empty bodies. Separate the verdict footer, require nonblank sections and test blank decision and
debate explanations.

Suggested bucket: other, maintainer tooling only.

Confidence: confirmed by source inspection only.

Possible cover: none

Proposed drop: none
