# Setup still recommends retrying a copied-state snapshot without rebuilding it

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Changing the recipe image and rerunning setup as instructed can buy another preparation of the same unusable snapshot.

## Details

### Source from `sandbox-build/l12`

Change under review: 56d98ef86aed075c04efb211c9b202484c374f2d

Location: `crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1317`

Pre-existing case missed by the new advice filter. Relative to crates/farhelm-helm/src/. On first use
tensorlake/prepared.rs:50-56 calls provisioning/snapshot_preparer.rs:94-96, where a base carrying supervisor state can
fail with COPIED_STATE (provisioning/tensorlake_backend.rs:27,287). Unlike an installed host this happens before clone
creation. tensorlake/build.rs:2318-25,1950-52,2191-2204,2052-54 converts it to text.
provisioning/tensorlake_add.rs:1730-37 propagates it, so 374-388 cannot recognize the diagnosis and 1298-1303,1316-17
advise rerun. Even changing the base keeps the built snapshot (R-8T4SM). Retrying prepares from it again
(build.rs:631-641,2021-29,2254-68). Preserve an image-specific preparation diagnosis and tell the user to correct the
base and explicitly rebuild before retrying. Do not advise deleting this host as for an existing sandbox. Check first
use of a custom snapshot with copied state, distinct from the legacy_host fixture in
provisioning/tensorlake_add_tests.rs:3771.

Suggested bucket: other, misleading advice and potential repeat preparation charge on a bad base

Confidence: confirmed by source for copied state. No assumption that a non-systemd base passes builder readiness.

Possible cover: R-FBT5C mandates refusal but does not address retry advice

Proposed drop: none
