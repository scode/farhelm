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

## Review through e9b79ca5 (provision-1/l7)

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

A delayed Add host or launch can report another attempt’s failed snapshot step.

Review report provision-1/l7 on 300461a4756f61758ffb2e21a7a6bed1b3aa5bd8

Expanded after checking recipes-1/f1. In crates/farhelm-helm/src/tensorlake/build.rs:547-549,595-596 admission returns
Running without the watch. The lookup by name at 680-684 can already see a replacement or nothing. Even after
subscription, progress awaits at 694,2188 and removal at 581-592,2275-2287 lets a retry clear or replace the durable
failure at 760,812,2315,2359 before reads at 700-716,2197-2209. Compare successive jobs failing in different phases
while the first waiter is delayed. The race predates this change, which adds specific step and number attribution.
Subscribe during admission as at 2289-2290 and send the terminal result through that same watch. Keep snapshot freshness
checks separate.

Suggested bucket: other, rare misdiagnosis.

Confidence: confirmed by source only.

Possible cover: recipes-1/f1 is the same issue. Consolidate under this id.

Proposed drop: none

### recipes-1/f1

Add host or a launch can show another attempt’s numbered failure step.

Review report recipes-1/f1 on 300461a4756f61758ffb2e21a7a6bed1b3aa5bd8

In crates/farhelm-helm/src/tensorlake/build.rs:581-592,2275-2287 removal precedes watch closure. Progress reporting
awaits at 694,2188. Another job can clear or replace durable failure at 760,812,2315,2359 before reads at
700-716,2197-2209. Even a per-watch result needs build subscription tied to admission. At 547-549,595-596 the caller
gets only Running, then at 680-684 independently looks up the job by name. If it already finished that can select a
retry or no receiver. Compare preparation at 2289-2290 returning its own receiver. Return a receiver during build
admission and publish the terminal result per attempt, keeping freshness checks independent. The shared-state race
predates the numbered attribution.

Suggested bucket: other, incorrect diagnostic. Confidence: confirmed by source.

Possible cover: provision-1/l7, same finding. R-QHE1M requires freshness checks, not substituting retry failure.

Proposed drop: none. Consolidate with provision-1/l7.
