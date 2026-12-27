# A single Stop can leave only the last tab’s unconfirmed containers in the session warning

Reviewed commit: 3b2a970b96d28f82c9d5aa3beeb770c1a4bb6dea

## TLDR

When the agent and a tab both have containers that may still run, the warning after Stop can omit the agent’s container
entirely.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `delete-1/l12` at `crates/farhelm-supervisor/src/service/core.rs:15506`.

Commit `3b2a970b96d28f82c9d5aa3beeb770c1a4bb6dea` (pre-existing delivery mismatch with revised R-1E79V)

Under crates/farhelm-supervisor/src/service, sweep.rs:2131 or handlers.rs:1248 records the main warning before
handlers.rs:1271 calls core.rs:15506–15517. Each tab at core/host_tabs.rs:1126,1167 separately sends its report to
notifications.rs:411–446. store.rs:7329–7341 replaces the same generation’s text instead of accumulating it. Trace two
distinct unconfirmed IDs on separate scopes, both process sweeps succeeding.
crates/farhelm/tests/e2e/scoped_podman.rs:259–282 checks separate user actions. Combine the reports from a single Stop
before refreshing the one notification, retaining warnings on partial failures.

Suggested bucket: other, incomplete cleanup advice.

Confidence: confirmed by source for replacement, interpretation depends on whether each internal sweep counts as a later
cleanup.

Possible cover: R-0NRH2 requires updating one warning on later cleanup but does not explicitly accept omitting failures
from the same Stop. R-1E79V says the warning names affected containers.

Proposed drop: none
