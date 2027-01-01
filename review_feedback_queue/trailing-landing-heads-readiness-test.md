# The all-heads readiness test would pass if landing waited only for the first PR

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The test cannot tell whether a stack starts landing while a later PR still shows its old revision.

## Details

Review report tooling-1/f8 on 6658412700db4926d22d6fe497eb4340f03fadf4

scripts/plans-landing/landing.py:611-612,711-715,794 requires every pushed head to be visible before main moves.
scripts/plans-landing/test-landing.py:496-509 consumes a single global lag count per read, regardless of which PRs were
requested. At 639-648 all three lagging reads can concern the first PR alone. The next read refreshes requested heads
and 526-529 refreshes each later PR during retargeting. Both assertions therefore still pass with a wait restricted to
the first PR. Give a later PR independent lag after the first is current and verify all prepared heads were observed
before the first move. The current code waits for all of them.

Suggested bucket: other, maintainer test coverage only.

Confidence: confirmed by source inspection of the fake and polling predicate. No execution.

Possible cover: none

Proposed drop: none
