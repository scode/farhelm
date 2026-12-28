# Reopening Tensorlake can leave a finished deletion showing as Cleaning up until refresh

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Close Settings during a sandbox deletion and reopen it before the deletion finishes. Even a timely success can leave the
new page showing cleanup in progress.

## Details

Independent check. orphans.rs:350–359 documents cleanup lasting minutes. Reopening during cleanup need not require
narrow timing. tensorlake_sandboxes.rs:230–242,407–434 confines completion to the old list, leaving a failed cleanup
without Retry until Refresh. R-PCV5R and R-JGA4K reinforce that consequence. FILTER.md:24–42 requires rarity as well as
recovery.

### Source from `host-check/f2`

Change under review: f6b4f79409a7e1eea4388d34ad9bdb51fee6a38b

Location: `crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs:415`

In crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs:168-204,255-275,407-434 the new page reads independently
of the unordered Delete. The old weak entity alone receives completion and rereads. In
crates/farhelm-helm/src/tensorlake/orphans.rs:256-275,354-359 the running row disappears on success with no push for the
list. A new list that already observed Running keeps it despite the success, contrary to
CONTRACT/environments-recipes.md:949-954 R-XAR5F. A failure similarly leaves Retry unavailable until Refresh. R-NR1D5
allows Close. Keep Delete completion in a session owner and refresh the current opening with the same key-change guards.
Check reopening between admission and reply, missing from the same-opening tests.

Suggested bucket: other, misleading status until manual refresh

Confidence: confirmed by source, no runtime observation

Possible cover: R-PCV5R includes rereading after Delete. R-JGA4K accepts losing state on helm restart only.

Proposed drop: none

Synthesis revision: crates/gui/farhelm-gui/src/settings.rs:1043-1044,1148 and settings/tensorlake.rs:131 create an
independent list. settings/tensorlake_sandboxes.rs:230-242 follows Tensorlake host membership only. The reread at
:415-431 is inside the prior view's weak update. R-PCV5R at settings/tensorlake/INTERNALS.md:110 calls for a read after
every Delete answer while a key is saved. Distinct from l3 because the cleanup snapshot and retry controls differ.
