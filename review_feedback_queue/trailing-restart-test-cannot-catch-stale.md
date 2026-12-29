# Restart test cannot catch a stale published reading masking new background work

Reviewed commit: 4202cc9c28b46500c00eb1f7758f80980186f53e

## TLDR

The test would still pass if the final Restart check used a stale background flag.

## Details

Review codex-9/l3 at 4202cc9c28b46500c00eb1f7758f80980186f53e

crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs:6640-6668 calls close_if on an already published fixed
reading. crates/farhelm-supervisor/src/direct_agent/runtime.rs:4552-4576 sets state.core to None, skipping the fresh
reading at 5020-5028. The test exercises the predicate but cannot detect losing the fresh background flag required by
R-BB0YW. The prompt race at tests/direct_agents.rs:6127 exercises a different status transition. Test a core with new
child work and a published Waiting reading still lacking it and assert refusal at close.

Suggested bucket: other, regression coverage only. Production reads the core. Confidence: confirmed from test and
fixture source.

Possible coverage: none
