# An earlier landing can consume the only warning that a later plan’s PR changed

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

In a round with several plans, the monitor can land a later plan's amended work before anyone checks it.

## Details

Review report tooling-1/l2 on 6658412700db4926d22d6fe497eb4340f03fadf4

scripts/plans-landing/landing.py:468-474 tracks all plans. At 828-852 the fetch updates all tracked branches but the
before/after comparison covers only this slug (884-889). Consider B already based on A when stacked, so its local
bookmark still matches origin. Someone amends B after checks start but before A's first fetch. That fetch takes over B,
as assumed in scripts/plans-landing/test-landing.py:711ff. A's rebase/reword can carry B along as a descendant (625ff),
or B is rebased separately at 783. B's own call takes the new local value as seen. The tested commit recorded at 588-596
is consulted only after merging (915-931). Check the multi-plan case alongside the single-plan push test. Compare all
remaining tracked remote heads across each fetch, including 802, 859 and 924, preserving the baseline independently of
local rewrites. Synthesis narrows attribution. The former per-PR loop at
66584127^:scripts/plans-landing/landing.py:558-575 also fetched without guarding other plans. The named commit
introduces the incomplete moved_prs safeguard. This case assumes no local divergence on B when fetched. A conflict,
extra commit, or non-linear stack is separately refused at 631-648. A clean one-commit amendment can pass that check.

Suggested bucket: other, maintainer tooling may land unchecked work.

Confidence: confirmed by source under the tracked-bookmark behavior documented in the existing test. No execution.

Possible cover: none

Proposed drop: none
