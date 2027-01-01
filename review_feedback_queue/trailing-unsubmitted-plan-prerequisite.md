# A local plan-shaped bookmark can let an unsubmitted prerequisite disappear during stacking

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A plan can lose a prerequisite before review and testing if a local bookmark makes that prerequisite look like another
plan’s PR.

## Details

Review report tooling-1/f10 on 6658412700db4926d22d6fe497eb4340f03fadf4

scripts/plans-landing/landing.py:526-534 and scripts/plans-landing/test-landing.py:863-865 describe refusing
unrepresented commits below the first PR. The new check subtracts every local or remote plan-prefixed bookmark. The test
itself creates a local plan/b/01-q at 875 without pushing it, mapping a PR or adding B to plans.txt, then expects
success. With actual independent content there, 535-538 rebases A alone onto main, leaving that content behind. Neither
the map at 570-584 nor the tested snapshot at 588-596 includes B. The later shape check at 631-648 sees only the already
shortened stack. This leaves a pre-existing omission in the new guard. Distinguish round members and evidenced earlier
PRs from an arbitrary local name. Verify against the existing fixture by tracing which commit remains an ancestor of A.
This does not delete the local bookmark. Caller check narrows this to a bookmark outside the round, e.g. B absent from
complete plans at 464-474, and a clean rebase. The earlier base report at 505-515 shows A's base hash and changes on
main, without checking B's PR. The review diff at 561-563 starts at the new parent. The parent implementation at
66584127^:scripts/plans-landing/landing.py:439-445 already rebased from the bottom unconditionally. The changed guard is
incomplete. Discovery pass 4 checked preceding guards against scripts/plans-landing/README.md:67-80, which explicitly
promises refusal at stack and orders pr-map after stacking. scripts/plans-queue.py:1093-1097 bars claiming A while a
declared dependency remains listed. This case concerns a Git ancestor without such a pending dependency. Delivery and
start-landing at 1136-1145 check queue state, not branch ancestry. landing.py:455-474 checks for a dirty working copy
and records complete plans, without requiring all ancestors to be represented. An already committed prerequisite can be
in A's pushed ancestry while only the local checkout names that ancestor with B's bookmark. No earlier mechanical guard
found. This is a source conclusion about the tools, not a claim that a manual review could never catch it.

Suggested bucket: other, maintainer tooling can omit work, with local recovery available.

Confidence: confirmed by source under the rebase semantics stated at 526-527. No execution.

Possible cover: The test at 875-877 explicitly tolerates a local name as a stand-in for another plan. No spec rule
establishes that every such name proves PR membership.

Proposed drop: none
