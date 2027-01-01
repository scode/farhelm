# The stale Stop test cannot detect a deferred interrupt armed by the wrong ID

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A regression allowing a stale Stop to interrupt a later compaction would pass this test.

## Details

Review report compact-4/f4 on 9c64ae4ae46eb0f29201e6f0fb80e9ca4f900424

All paths relative to crates/farhelm-supervisor/src/direct_agent/. codex/tests/compact.rs:317-332 checks that both the
wrong and correct IDs yield no immediate effect before the item starts, then expects one interrupt.
codex/compact.rs:428-458 stores a stop flag before an interrupt is possible, so removing the ID comparison would leave
the same empty effects and the same single interrupt. Compare saved state immediately after the stale input or run a
separate stale-only branch through item start and successful estimation. runtime.rs:2386-2400 separately guards the ID.

Suggested bucket: other, test gap only

Confidence: confirmed by source

Possible cover: none

Proposed drop: none
