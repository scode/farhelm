# Background rebuild and preparation still lose the storage cause when reconciling a previous machine

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A failed recipe job can report only that it could not record the old sandbox, leaving no underlying reason in its
diagnostic.

## Details

### Source from `sandbox-build/l4`

Change under review: 002f51e1d40d0b29d292a792411c27be1bb40e37

Location: `crates/farhelm-helm/src/tensorlake/build.rs:2225`

In crates/farhelm-helm/src/tensorlake/build.rs:1137,1174-76,1180-85,1229 storage errors propagate through make_place.
ReconcileFailure::Storage Display at 2555-56 omits the cause. Build cleaning at 945-950 and preparation at 2225-27
consume only Display via 419-421 and 1950-52. For example a failed write recording a preparer found by name no longer
gets the original anyhow message and nothing there logs it. Delete separately unwraps Storage at 1811. Match Storage
before stringifying at both job sites and call warn_storage. Check the failed preparer record case through lazy
preparation as well as Delete. Builder omission predates this commit, preparation conversion is new.

Suggested bucket: other, incomplete diagnostics

Confidence: confirmed by source

Possible cover: none

Proposed drop: none
