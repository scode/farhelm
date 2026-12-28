# A late cleanup snapshot is discarded even when the newer sandbox discovery failed

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

After a slow deletion and a listing outage, a sandbox can still offer Delete even though Farhelm received evidence of
cleanup.

## Details

### Source from `host-check/l4`

Change under review: f6b4f79409a7e1eea4388d34ad9bdb51fee6a38b

Location: `crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs:270`

In crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs:233-275,285-314,415-431 a timeout starts a list read
while cleanup continues. A fleet change starts another. If the first captures cleanup and the second captures failed
discovery and no cleanup after completion, delivery of the second first clears checking while retaining cached
discoveries. The first then cannot retire the ID. See crates/farhelm-helm/src/tensorlake/orphans.rs:273-275,339-359.
tensorlake_sandbox_tests.rs:443-489 only covers this with ordered answers and :404-437 covers reverse order only with
successful discovery. Track which round last successfully supplied discovery and prune that cache with newer evidence
even after a failed round, without replacing newer successes.

Suggested bucket: other, stale display during outage

Confidence: confirmed by source scheduling, frequency unknown. No execution observation.

Possible cover: R-XAR5F says ‘If no read showed the cleanup while it ran, the row stays until discovery works again.’
Here a read returned cleanup. R-9YM7E specifically mentions older evidence while checking and gives no reason to ignore
evidence after failure.

Proposed drop: none

Revision reason: flag the missing delivery-order premise explicitly. Check whether the channel can emit the later
snapshot first after an earlier one has been constructed, and whether the GUI can apply callbacks in reverse order.

Synthesis revision: narrowed the missing premise to callback or middleware ordering.
crates/farhelm-helm/src/tensorlake/orphans.rs:124-135,341-344 takes the snapshot after the last explicit await.
ui_channel.rs:889,961-969,1094-1098 polls router responses on one loop and awaits finish_command before another
completion. crates/farhelm-helm-client/src/channel.rs:275-285,537-542,691 relays completions in receipt order. The GUI
uses separate spawned continuations (crates/gui/farhelm-gui/src/operations.rs:1133-1134,1477-1478). No demonstrated
reversal of already constructed snapshots in this checkout. A guarantee that the immediate JSON response and these
callbacks preserve completion order would refute this route. Reordering request completion alone is insufficient.
Neighbouring tab publication findings concern a different mechanism.

Discovery revision supersedes the ordering uncertainty above. Confirmed transport's waiter analysis.
crates/farhelm-helm-client/src/channel.rs:278-299 drains completions and wakes existing waiters.
crates/gui/farhelm-gui/src/session.rs:703-715 sends before spawning each waiter, operations.rs:836-839,885-913 and
settings/choices.rs:675-688 defer in waiter order. A fleet change can enqueue the second waiter before the pump signals
the first, already parked waiter. Both replies can be ready by the time the second waiter first runs. Even FIFO
foreground dispatch then places that first poll ahead of the first waiter's wake (vendor/gpui/src/app.rs:2771-2781,
executor.rs:378-396, platform_scheduler.rs:45-53,108-113). This requires no reversal in the wire channel.
