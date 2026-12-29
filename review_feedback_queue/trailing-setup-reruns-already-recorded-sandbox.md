# Setup reruns on an already recorded sandbox still fail on irrelevant unreadable build state

Reviewed commit: 3551b1691f7c4ba46c37a4c969c5161618e11545

## TLDR

A user cannot finish setup of an existing sandbox if the recipe’s build record cannot be decoded, even though setup
skips the build.

## Details

Review environment-3/l1 at 3551b1691f7c4ba46c37a4c969c5161618e11545

In crates/farhelm-helm/src/provisioning/tensorlake_add.rs:953 the probe requires both columns. For a saved sandbox ID,
lines 969-1001 disallow building and skip the size check on the snapshot. Lines 1010-1034 pass readiness but steps at
199-204 ignores it for an existing sandbox. Execution still reads state at 1568-1582 and 1697-1722 even when no snapshot
is needed. This is an incomplete fix against the newly introduced R-7Y3AQ, not a new regression. Trace the existing-ID
branch with the unreadable-state fixture. Read just the definition at probe for this branch and skip readiness reads
when the plan cannot use them. Source inspection only.

Suggested bucket: other, recovery blocked only with unreadable state. Confidence: confirmed for that input.

Possible coverage: R-7Y3AQ, R-Q9K79
