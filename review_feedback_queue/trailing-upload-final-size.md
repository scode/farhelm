# A successful transfer can discard the last size report and leave the upload amount stale during verification

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Hosts and the hover card may show a partial amount or no amount while the entire file is already on the host and Farhelm
is checking it.

## Details

The incorrect progress display clears after verification. How often transfer completion overtakes the final report is
unknown, so the filter for rare glitches is inconclusive.

Review report hosts-2/l4 on 6ad4c0a7a6b150a2baaeb06da0880538345cff68

crates/farhelm-helm/src/provisioning/backend.rs:3017-3021 emits the last size immediately before exit. At 3118-3127 and
3141-3144 either exit path can win before the reader's last report is consumed. Only the sizes branch at 3173-3187
publishes. Lines 3192-3201 join the readers without rechecking the latest size. The step remains running across the
separate remote digest check at 1929-1942. Trace child completion with the final size still queued. After draining,
forward any remaining valid growth via the same bounds check without treating size as success. The test with a stalled
child keeps the child alive and misses this order.

Suggested bucket: other, transient incorrect progress under R-CTVMY. Confidence: confirmed by source, scheduling
dependent.

Possible cover: none

Proposed drop: none
