# Council members can see which model gave each debate answer in the supplied reading

Reviewed commit: 0c960bb87034dff77aa532de86df989a6f719d9b

## TLDR

Council members can see which model gave each debate answer in the supplied reading.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tools-1/f6` at `scripts/product-council.ts:198`.

The script promises anonymous debate at lines 12–14. makeTree at 195–209 leaves product-council/seats.json:1–5 in the
working tree and copies reviewed decisions with the letter-to-model mapping written at 341–345. Members are explicitly
encouraged to read those precedents (product-council/.agents/member.md:10–12). debatePrompt at 100–109 reuses the same
fixed letters. The prompt test at 498–510 checks only answer selection in synthetic text. Use run-specific anonymous
labels independent of stored seats throughout member prompts and check them against the material members receive. No
claim that a live member actually inferred identities.

Suggested bucket: other, maintainer tooling only.

Confidence: confirmed by source inspection only.

Possible cover: none

Proposed drop: none
