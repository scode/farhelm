# A missing monitor log can suppress the warning about a changed PR on the very same plan

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

After restoring a missing log and retrying, the monitor can land an amendment without having reported it for review.

## Details

Review report tooling-1/l5 on 6658412700db4926d22d6fe497eb4340f03fadf4

The source resolves the lead even without a write failure. The contract at
scripts/plans-landing/landing.py:751-758,822-826 and scripts/plans-landing/test-landing.py:731-733,810-820 requires
reporting fetch changes before another failure can hide them. At landing.py:287-301 ctx.log checks the directory only.
With a usable directory and absent log.md, 828-833 fetches a changed tracked PR then calls log_landed. Even with zero
landed PRs, 761-765 calls read_log, which refuses at 202-208 before news at 845-855. A rerun takes the adopted bookmark
as seen at 828. A clean single-commit amendment can pass 631-648. The test fails path lookup instead of file reading.
Verify by tracing its existing pushed-branch fixture through the missing-file case. Read the log before fetching and
ensure history errors at 806 and 833 cannot preempt the change report, or retain the pre-fetch baseline until reporting
succeeds. Further caller review narrows this missing-file route to standalone land (940-943), since claim-land writes
the claim line first (946-952,900). xtask/src/records/mod.rs:200-215 creates the directory even when the file is absent.
Discovery pass 2 distinguishes l2. This PR is already in seen_heads. A failure before comparison loses that baseline on
retry even in a one-plan round. Expanding the comparison to every plan alone would not fix this. Conversely, reading the
log first does not cover l2's healthy multi-plan case. A durable baseline for all plans could address both. The parent
at 66584127^:scripts/plans-landing/landing.py:558-575,592-594 lacked this warning altogether and appended history after
merge. The new defect is the failure ordering in the added guard, not a new ability to adopt an amendment.

Suggested bucket: other, maintainer landing recovery.

Confidence: confirmed from source given a missing file in a resolved record directory and the tracked-bookmark behavior
documented in test-landing.py:711-713. No execution.

Possible cover: l2 shares the baseline mechanism but has a distinct trigger and independent fix.

Proposed drop: none
