# Revised instructions rule omits the private launch file from its disk exceptions (pre-existing)

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The product contract incorrectly says that only Codex writes launch instructions to disk. Terminal Claude also gets a
temporary private launch file containing the blocked-agent text.

## Details

Review report readiness-2/l2 on fa7388af8450617ec2c19a5837a90ea950a26df9 (reviewed rewrite, retained pre-existing
contradiction).

CONTRACT/agent-integration.md:111-116,531-560 R-ANJE2 conflicts with
crates/farhelm-supervisor/src/launch/INTERNALS.md:101-112 R-SSCZG. Trace terminal Claude with announcements and extra
instructions enabled through crates/farhelm-supervisor/src/agent_kind/mod.rs:1928-1945 and
service/core.rs:17850-17864,17957-17964,17994-18013 under that same src directory. The hook command appears in argv in a
serialized, durably published launch spec. Direct Claude instead uses the protocol
(service/core/direct_agents.rs:2290-2317). Clarify both summary and detail with the transient launch-spec exception and
distinguish the session row. No change to delivery needed.

Suggested bucket: other, internal contract consistency. Confidence: confirmed from source.

Possible cover: R-SSCZG explicitly describes the temporary copy.

Proposed drop: none
