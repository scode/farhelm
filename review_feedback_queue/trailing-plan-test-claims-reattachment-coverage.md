# The plan test claims reattachment coverage but never checks what a returning viewer receives

Reviewed commit: 76da71620d6d10ad17972f6d9147e07764059ebd

## TLDR

The plan test claims reattachment coverage but never checks what a returning viewer receives

## Details

Review codex-6/f2 at 76da71620d6d10ad17972f6d9147e07764059ebd

crates/farhelm-supervisor/src/direct_agent/codex/projection/tests.rs:497–524 exercises one live Projection only. The
second checklist update's emitted events are ignored. Losing plan prose when the checklist changes or dropping the
checklist from codex.rs:1508 would pass. R-ZE9PQ and R-6A50T require the two to survive separately. Inspect a runtime
snapshot after the change and assert the updated checklist and the original prose together.

Suggested bucket: other, a gap in the regression test Confidence: confirmed by source

Possible coverage: none
