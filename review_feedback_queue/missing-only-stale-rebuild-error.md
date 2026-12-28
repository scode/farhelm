# Setup can report an unrelated failed rebuild even when its missing-only build skipped all work

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A host can still fail setup with a previous rebuild’s error despite a usable snapshot.

## Details

Independent check. The proposed necessity of two builds settling during prerequisites contradicts the latest account at
build.rs:588–599,698–713. A joined success followed by a failed rebuild before the waiter rereads also suffices. Both
routes appear consistent with FILTER.md’s rare, retryable refusal filter, but the stated trigger basis excludes the
shorter route.

### Source from `sandbox-build/f2`

Change under review: e8410d8c891a9acce2bcd693dd438f7857c0d1c9

Location: `crates/farhelm-helm/src/tensorlake/build.rs:705`

Relative to crates/farhelm-helm/src/tensorlake/build.rs. If the read at 527-532 observes no snapshot, setup can pause
during prerequisites (540-552). A successful build then a failed explicit rebuild can leave both a snapshot and
last_failure before registration at 554-603. The job correctly skips at 748-758 but still returns Running to its caller.
At 705-713 setup treats the retained failure as its own. This requires two intervening jobs, or one successful
intervening job and a later failed rebuild finishing before the waiter rereads state. build_tests.rs:617-645 preloads
both before admission so only exercises AlreadyBuilt. Carry the observed job outcome including skipped status through
the watch, instead of inferring it from durable last_failure. Attribution after checking the parent: the skipped setup
job case is new with OnlyMissing. A shorter, pre-existing interleaving also suffices. A joined build succeeds and leaves
the registry (588-599), a subsequent explicit rebuild fails before setup resumes at 698-710, and setup reads its failure
instead of the result of the successful job it joined.

Suggested bucket: other, rare spurious setup failure (corrected rationale after reviewing the job handoff)

Confidence: confirmed by source

Possible cover: none

Proposed drop: none
