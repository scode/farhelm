# A recipe edit during sandbox termination can add a previously exempt snapshot to Delete

Reviewed commit: 76422b73b66ba35abe30742e1a1a8f5c0e2d27c6

## TLDR

If sandbox deletion times out and you change a recipe while cleanup continues, the snapshot protected at confirmation
can be deleted.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `folders-1/l2` at `crates/farhelm-helm/src/tensorlake/hosts.rs:745`.

The exception shown at crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs:352 and environment_ui.rs:724 is not
frozen. crates/farhelm-helm/src/tensorlake/orphans.rs:237,265,299-316 and hosts.rs:737-759 wait for termination and
listing before hosts.rs:793-815 selects from current recipes only. environment/recipes.rs:1246-1267 allows PUT changing
the base while its sandbox is being deleted (only recipe deletion blocks this). Trace a change to Ubuntu during the
wait. The old base now goes with the sandbox. Protect the union of bases at confirmation and cleanup, or explicitly
define and disclose the later cutoff.

Correction: disregard the second-window example. R-3CSGD rules it out for the embedded helm. The same window can edit a
recipe after the 20-second bounded reply while cleanup continues. See
crates/farhelm-helm/src/tensorlake/orphans.rs:347-380, which explicitly allows the termination wait alone to take 30
seconds before listing. The independent PUT then reaches the store before the base read. The GUI freezes only the
sandbox row at crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs:349-367. This supports the same consequence
without simultaneous UIs.

Suggested bucket: highest, snapshot loss.

Confidence: confirmed source ordering, interpretation rests on R-MSEN9 click-time consent.

Possible cover: R-PEHDG accepts newly selected bases after the read, not previously exempt bases dropped before it.
R-MSEN9 applies to the exception shown.

Proposed drop: none

### sandboxes-1/l10 — Post-504 leftover cleanup shares folders-1/l2’s late snapshot exemption check

`crates/farhelm-helm/src/tensorlake/orphans.rs:302`

Commit `76422b73b66ba35abe30742e1a1a8f5c0e2d27c6` (shared change per folders-1/l2).
3311a5b196a2b7cad39cfda4f4e135e1c556008a changes timeout advice only.

Editing a recipe after a slow sandbox Delete replies can cost a snapshot that the confirmation said would be kept.

crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs:349-367 freezes the sandbox alone. At 411-427 a 504 frees
Delete and orders a refresh. A fast list response can finish before termination or snapshot listing at
crates/farhelm-helm/src/tensorlake/orphans.rs:299-306,347-380. A subsequent recipe save can remove the base before
tensorlake/hosts.rs:793-816 reads current recipes. Check both lists by tracing that order. Preserve click-time
exemptions as well as current bases. R-PEHDG addresses new bases saved after the read, not this direction.

Suggested bucket: highest, permanent loss outside R-MSEN9 consent.

Confidence: confirmed source order, depends on click-time interpretation of the exception.

Possible cover: folders-1/l2 covers the same issue. Consolidate evidence. Unlike folders-1/l1, leftover wording
correctly says on this helm. No same-name recipe replacement needed as in settings-1/l1.

Proposed drop: none
