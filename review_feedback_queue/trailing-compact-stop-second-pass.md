# Stop silently stops working after the first compaction item finishes, including a second foreground pass

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A user can press Stop while Codex is still compacting and get no interruption, potentially waiting until the half-hour
timeout.

## Details

Review report compact-4/l3 on 9c64ae4ae46eb0f29201e6f0fb80e9ca4f900424

All paths relative to crates/farhelm-supervisor/src/direct_agent/. Follow codex/tests/compact.rs
(two_compaction_items_do_not_publish_an_estimate) through codex/compact.rs:492-523. The first completion sets completed
permanently. A second pass marks the result ambiguous but keeps the same identified active turn. stop_compact at
:425-458 only invalidates the estimate because can_interrupt at :236-241 requires !p.completed. codex.rs:1385-1396 also
hides the internal turn from ordinary Stop. Keep the proven turn interruptible until it ends, independently of item
completion, and retain uncertainty after replacement. Check Stop between the second start and completion in that
existing scenario.

Suggested bucket: high, a potentially long operation locks out sends with no working cancellation

Confidence: confirmed by source for the documented multi-item sequence, no execution

Possible cover: R-BED4Q and R-HCKBW require retaining Stop

Proposed drop: none
