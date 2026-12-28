# Build cancellation can detach the write converting a set-aside create to an ID

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Recipe deletion can ask about an old unanswered request even after the build found the actual sandbox.

## Details

### Source from `sandbox-keys/f6`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/farhelm-helm/src/tensorlake/build.rs:1283`

Relative to crates/farhelm-helm/src/tensorlake/. build.rs:955-963 wraps retry_set_aside in remote, whose biased select
at 814-825 drops the whole future on cancellation by Delete (1678-1699). The ownership conversion at 1281-1296 is inside
it. ../environment/recipes.rs:649-654,685-729 uses ../../../farhelm-common/src/db.rs:332-339, which spawns a blocking
transaction. Awaiting the build need not await that write. If a different key has since been saved, Delete can read the
pending record first and ask about it. A delayed conversion can then change the required consent or reinsert an ID
because it appends even when retain removed nothing. R-A4JWA forbids cancelling the write. Race only provider waits and
await the conversion under job ownership. The cancellation boundary is confirmed, the visible effect depends on worker
order.

Suggested bucket: other, possible repeat question when a delayed write changes the record.

Confidence: confirmed cancellation contract violation. Visible consequence is conditional because the cancelled build
also awaits a final state update at build.rs:797-810. That update does not join an earlier detached worker.

Possible cover: sandbox-build/l9 covers the same ordering problem for a different write inside the sweep timeout.

Proposed drop: none
