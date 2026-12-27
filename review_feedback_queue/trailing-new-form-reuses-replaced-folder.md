# A returned New form can wake a replacement sandbox with the previous installation’s default folder

Reviewed commit: a3eaaf4fdf311f01ccdec8c988f5dd66703f5a3b

## TLDR

Likely, based on source inspection. An untouched path from another installation can become the default on a sleeping
sandbox and start work there if that path exists. The path is visible at Launch.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `folders-1/l16` at `crates/gui/farhelm-gui/src/launcher/view/history.rs:361`.

Commit `a3eaaf4fdf311f01ccdec8c988f5dd66703f5a3b` restores the prior host default on leaving an environment. The
underlying stale pending default predates that change.

Under crates/gui/farhelm-gui/src, a New form returned behind a notice retains its draft but releases its host
(launcher/launch.rs:264-267,1337-1355, hosts.rs:1317-1324). Consider a standalone sandbox host with an inherited folder,
adoption after identity mismatch and then Suspend before reopening (hosts/offers.rs:364-366,630-632). The saved host
folder can also be restored through a new environment detour (launcher/draft.rs:1611-1621).
launcher/view/history.rs:357-388 invokes draft.rs:1318-1326 which drops the old claim and sets Pending but leaves the
old text. With no matching session and no connected history (:96-104), nothing replaces it. request.rs:334-344,523-528
permits waking with Pending. view.rs:3526-3531 settles that text for the successor, so new history cannot correct it.
R-XH3G1 allows waking with the shown default but R-FB2G4 and R-EJQPF do not make an old installation’s path the new
default. Seed ~ when rearming and resync the field even if history is unavailable. folder_default_tests.rs:870-885
covers a connected replacement only. Attribution and reachability check: start New with an ordinary sandbox host’s
default, choose a new environment and get a refusal after moving on (launcher/launch.rs:1226-1264 releases the slot and
stores this form). While it waits, adopt the mismatched original host (crates/farhelm-helm/src/manager.rs:3565-3606) and
suspend it. Reopen the form, then choose that existing host. draft.rs:1216-1228 restores the old default and returns
without re-seeding. Before #6224 place_on discarded the folder on entry and left ~, so this particular route is new.
Pending rearming dates to 6fc711ef68dce71e19e8a264d2ad70da403792ba and the visible wake freeze to
ccfb1b66c8357a052f77d15847017e842ab07c1f. view.rs:1567-1590 checks presentation, so this concerns the origin of the
shown default, not an invisible target change.

Suggested bucket: high, wrong directory on a different installation, mitigated by the visible path.

Confidence: likely for a returned draft spanning adoption and suspension, source only.

Possible cover: R-XH3G1 covers the shown path at wake, not where it was taken from.

Proposed drop: none
