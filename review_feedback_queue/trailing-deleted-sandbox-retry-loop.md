# Rerunning setup on a deleted unfinished sandbox replaces Delete advice with a retry loop

Reviewed commit: d1417f5e9f5f75e0baf4bda63b385aba37953380

## TLDR

After a deleted sandbox's setup fails, Hosts tells you to try setup again even though that sandbox can never be
recreated by setup.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `sandboxes-1/l9` at `crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1263`.

Commit `d1417f5e9f5f75e0baf4bda63b385aba37953380` introduced the held retry text.
c1841be2cac7a3fd690c360adf8c07b2428a1b4c makes rerun available after restart. d16f03cba824d907b0d9ca0075ef92c3a0785a13
fixes the actor but leaves the hold.

With an ID but no installation paths, crates/farhelm-helm/src/manager.rs:6046-6058 gives the deletion remedy after
restart. crates/gui/farhelm-gui/src/hosts/offers.rs:594-601 permits Re-run.
crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1440-1458 cannot replace that ID. tensorlake/hosts.rs:516-526,586
passes through a saved-ID 404, or :600 explicitly advises deleting a terminated host.
provisioning/tensorlake_add.rs:1263-1282 publishes a held generic rerun instruction and appends the same advice to the
error even after the delete instruction. Only suspension releases this hold. manager.rs:4953-4959 parks the actor, so it
cannot restore R-BPR6W and R-W601X advice. Distinguish confirmed gone from an unresolved create in setup, retain the
deletion remedy on the hold and omit the rerun suffix. Extend provisioning/tensorlake_add_tests.rs:3673-3686 to check
both host and run messages for the recorded case, not just the skip text.

Suggested bucket: other, misleading recovery guidance after external deletion.

Confidence: confirmed by source.

Possible cover: R-EGQGR covers later unnoticed suspension only.

Proposed drop: none
