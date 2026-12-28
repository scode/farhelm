# A late manual check can announce the existing update as ready while skipping the newer release

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

If an earlier version waits for restart, a manual check can say Update ready without installing the newer release it
just found.

## Details

### Source from `desktop/f3`

Change under review: f39e15f1c41e31a60fb68c320ca7bbdeee05a389

Location: `crates/farhelm-desktop/src/updater.rs:1210-1215`

In crates/farhelm-desktop/src/updater.rs:1168-1196 the worker captures automatic_should_wait under the lock. At
1210-1215 it returns Success(Idle) for a newer release. During the final read at 985 a user can still join (781-792).
Lines 1015-1026 now attribute success to this manual request and
crates/gui/farhelm-gui/src/update_readout/view.rs:525-531 announces readiness. Compare CONTRACT/app-updates.md:437-447
R-A2W40. The late join issue predates the new announcement. Distinguish a held result and requeue a late request before
publishing success, as for l3.

Suggested bucket: other, narrow and retryable. Confidence: confirmed by source.

Possible cover: l3 shares a completion race but a different result and remedy condition.

Proposed drop: none
