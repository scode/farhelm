# The create test verifies one Open payload but cannot count Open deliveries at the host

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The launch test could miss repeated delivery of the same instructions to Claude.

## Details

Review report readiness-2/l3 on e8f613849592cb4310cc03555c569bb3f000183d

Narrowing and reinstating the original finding. In
crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs:34-36,62-68,174-205 the host shim stores the first
Open then discards all remaining input. The equality assertion detects repeated text inside that Open but would see
identical files and Error for a later duplicate command. My candidate cited
direct_agent/claude/setup.rs:318-322,335-357,522-543 (same crate src, originally :288-289,326,504). Those tests do count
generated v1 effects for a single transition. They cannot check subsequent delivery by the runtime to the v2 host.
Capture a bounded command count through host shutdown, distinguishing Stop, or narrow the claim to the contents of the
first Open. No duplicate production transmission established.

Suggested bucket: other, test coverage only. Confidence: confirmed from the shim source.

Possible cover: setup tests cover generation only

Proposed drop: none
