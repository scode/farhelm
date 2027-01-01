# Shared draft deferral misses valid question headings with extra spaces

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A report that mentions a queued question’s draft rule can fail checks even though the question itself passes.

## Details

Review report tooling-1/f6 on 1492dc642bb90079c13566c6b5a49ad88753ee1a

scripts/plans-queue.py:388-405 and scripts/spec-for:4410-4414 strip the heading after the first space. A queued plan
with only a double-space Blocked heading qualifies locally but misses the literal substring gate at
scripts/spec-for:4436, so the same ID in a landed report fails at 5415-5427. Remove that shortcut or use the same
heading recognition. Compare the blocked fixture in scripts/test-spec-for.py:3144-3168 with extra heading whitespace.

Suggested bucket: other, narrow tooling false positive.

Confidence: confirmed by source for a heading accepted by the plan parser.

Possible cover: none

Proposed drop: none
