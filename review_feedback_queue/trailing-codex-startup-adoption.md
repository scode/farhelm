# Codex startup checkpoints for formats 15 and 17 lack real-host adoption coverage

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A failure to start an existing Codex session after an upgrade can escape both sets of adoption tests.

## Details

Review report compact-2/l4 on 495c0e84d308b3509e13713e50c7f98fd5c8a836 (15), ce7c5b574033db91dae78725839a75b042344618
(17)

Discovery 2 consolidation with adoption-1/l3 as requested. Both versions share the same missing startup exercise. Under
crates/farhelm-supervisor/src/direct_agent/, CONTRACT.md:1064-1068 (R-AE47K) requires real runtime and host adoption.
checkpoint/tests.rs:877,1112-1127,1645-1651 checks the initial state in memory.
runtime/tests/codex.rs:1091-1093,1161-1164,1227-1258 exercises established sessions. Trace the codex-initial host loader
at :117-130 and its callers at :118,1033-1039. The table stops at 13. Add 15 and 17 to the gateway scenario and check
both startup exchanges.

Suggested bucket: other, coverage only.

Confidence: confirmed by source.

Possible cover: adoption-1/l3 merged here. Queue once for both formats.

Proposed drop: none

### adoption-1/l3

An upgrade regression that prevents an existing Codex session from starting could slip past the format 15 tests.

Review report adoption-1/l3 on 495c0e84d308b3509e13713e50c7f98fd5c8a836

Under crates/farhelm-supervisor/src/direct_agent/, CONTRACT.md:1064-1068 requires real runtime and host adoption for
golden blobs. runtime/tests/codex.rs:1091-1093,1227-1258 exercises context, switch and MCP only. The sole real-host
loader for codex-initial at 117-130 gets format 11 or the table at 1033-1039 ending at 13.
checkpoint/tests.rs:1112-1127,1645-1651 restores the view in memory. Trace peer_from callers to verify. Include format
15 in the gateway scenario and check the actual startup exchange. The adjacent newer formats also merit the same check.

Suggested bucket: other, coverage only. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
