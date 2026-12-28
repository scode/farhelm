# Startup timeout can release the spawn lock while a dead tab socket is still being removed

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

On a slow start, cleanup of old tabs can overlap launches despite the promised exclusion. No actual loss demonstrated.

## Details

### Source from `agent-lifecycle/l1`

Change under review: 96525a9322e1691f387f5848ebca7bd910c5efd1

Location: `crates/farhelm-supervisor/src/service/core/host_reclaim.rs:861`

Under crates/farhelm-supervisor/src/, service/core/host_reclaim.rs:464-488 shuts down and joins outer tasks. At 861-872
and 1000-1010 the write guard belongs to the batch, but each removal is a separate Tokio task. Dropping the inner
JoinSet requests cancellation without waiting for an already polling task. A worker already past
hosts/registry.rs:349-363 can still execute its synchronous unlink after the batch drops the lock and
service/core.rs:9124-9135 proceeds to serve. This violates hosts/CONTRACT.md:431-436 R-QGEBR even though file identity
and exclusive bind make actual replacement unlikely. Before this change each record task held the guard itself. The scan
already had this problem. Verify by following guard ownership through cancellation. Poll removal futures within the
guarded task, or share an owned guard with every worker through its final unlink.

Suggested bucket: other, exclusion defect only. No established route to losing a running host, which would require
removal and reuse of the same path. Confidence: confirmed by source, no execution.

Possible cover: none

Proposed drop: none
