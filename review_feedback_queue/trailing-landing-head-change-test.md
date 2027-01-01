# The mid-landing PR test exercises closure only and would miss loss of the head comparison

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The test can pass even if an amended PR lands at its old version while earlier PRs merge.

## Details

Review report tooling-1/f4 on 6658412700db4926d22d6fe497eb4340f03fadf4

scripts/plans-landing/test-landing.py:832-842 changes only state. At 715-723 a simultaneous main change independently
stops advancement, and 752-755 fails retargeting first. Removing only the OID comparison in
scripts/plans-landing/landing.py:405 would preserve these results. Exercise a later head changing alone before its
retarget response, and require main to stop at the previous PR with the mismatch reported.

Suggested bucket: other, missing regression coverage.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
