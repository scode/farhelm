# A container Update can keep probing the old SSH address after its container host’s address is repaired

Reviewed commit: 6489c61d1b886eefeaece9c8a224f996b2843aca

## TLDR

Even after an address correction succeeds during download, the pending Update can still contact the obsolete address and
fail while the container is reachable at its new address.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `updates-1/l15` at `crates/farhelm-helm/src/provisioning/service.rs:3534–3546`.

Commit `6489c61d1b886eefeaece9c8a224f996b2843aca` (neighbor interaction with d827e57d083be67685dee2e1e64ab8af48edb51c).

Source only. Under crates/farhelm-helm/src, access.rs:457–470 resolves the place at planning
(provisioning/service.rs:2054,4611–4630). Update locks the container at 2277 while hosts.rs:1211 locks the distinct
place (manager.rs:3395–3401). The address change leaves store/podman.rs:161–183’s container guard unchanged. After
download service.rs:3534–3546 reuses the captured target for the probe and 3329 uses the same plan for installation.
Compare the current resolved route with the planned one before probing and request replanning on change, or refresh both
under the same binding. Verify by following a saved address change while a container download waits.

Suggested bucket: other, an extra failure requiring a retry, no different container established.

Confidence: confirmed by source.

Possible cover: R-S6JK2 permits the address change to the same machine and account. R-FPR86 requires revalidation of
plan facts.

Proposed drop: none.
