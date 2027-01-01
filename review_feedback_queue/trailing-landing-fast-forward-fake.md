# The landing fake enforces fast-forward safety even if the real request starts forcing main updates

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The race tests can stay green if the monitor stops protecting intervening commits on main.

## Details

Review report tooling-1/f7 on 6658412700db4926d22d6fe497eb4340f03fadf4

scripts/plans-landing/landing.py:383-388,775-779 relies on non-forced updates to preserve another writer's commit. The
current request correctly specifies force: false at 408-410. The new fake at
scripts/plans-landing/test-landing.py:516-536 extracts only the target OID for a move and unconditionally rejects
divergent history. Consequently the preservation and release tests at 650-678 would get the same refusals even if the
request explicitly forced the move. Check the request's force argument in the fake and reject any move lacking the
required non-forced setting. This is a gap in the new test, not evidence of an unsafe production request.

Suggested bucket: other, maintainer test coverage only.

Confidence: confirmed by source inspection of the request and fake. No execution.

Possible cover: none

Proposed drop: none
