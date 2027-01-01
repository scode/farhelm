# A PR closed or updated after its last state check can still land at the previous head

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Closing a PR or replacing its work in the last moments of landing may leave the previous version on main.

## Details

Review report tooling-1/f3 on 6658412700db4926d22d6fe497eb4340f03fadf4

scripts/plans-landing/landing.py:383-392 explicitly describes the window. Lines 402-410 require OPEN on main at the
prepared head, then issue a separate non-forced main update with only the ref and commit. A PR-only change between those
requests leaves the fast-forward valid. This differs from a closure detected by 699-701 or 405 before that check. Trace
a change after the response in 402 and before 410. Use a merge operation conditional on the expected PR head and open
state if that guarantee must hold. Comparison with 66584127^:scripts/plans-landing/landing.py:514-537 confirms the
previous merge used --match-head-commit. The replacement can land only the prepared revision in this race, not a newly
pushed revision. At 802-808 ancestry can be logged as landed while the final wait at 862-863 refuses CLOSED or times out
on OPEN.

Suggested bucket: other, narrow maintainer tooling race.

Confidence: confirmed from source and the stated interface contract. No execution.

Possible cover: landing.py:385-388 documents this limitation but is not a spec acceptance.

Proposed drop: none
