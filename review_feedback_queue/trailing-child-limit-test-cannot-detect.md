# The child limit test cannot detect early statuses displacing an already confirmed worker

Reviewed commit: 4202cc9c28b46500c00eb1f7758f80980186f53e

## TLDR

A regression dropping a known worker under a flood of early notifications could pass the test meant to catch it.

## Details

Review codex-9/f3 at 4202cc9c28b46500c00eb1f7758f80980186f53e

crates/farhelm-supervisor/src/direct_agent/codex/children.rs:1132-1158 sends all provisional starts before the first
confirmed child exists. The remaining events all confirm workers and the assertions check only the count, incomplete
flag and validation. A policy evicting an existing worker on provisional arrival would never be exercised. Seed a
confirmed worker first, flood with provisional starts, then verify the original identity and active state survive before
testing confirmed overflow. The duplicate-key check is independent.

Suggested bucket: other, test coverage only. Confidence: confirmed from test source.

Possible coverage: none
