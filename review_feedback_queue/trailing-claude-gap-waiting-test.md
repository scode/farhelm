# The journal-gap test checks a warning but can miss loss of the waiting prompt from recall

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The test can pass even if a waiting prompt is unavailable for recovery after a gap.

## Details

Review report adapter-1/f7 on 1e9b652f5b7d05ddeb667058a381715a5c74394b

In crates/farhelm-supervisor/src/direct_agent/claude/mod.rs:927-973 setup admits later and checks only a send operation
before the gap. At :1491-1503 any notice containing "same" satisfies preservation. runtime.rs:2137-2165 publishes
warnings and recovery data separately. A warning can survive an omitted recovery entry. Assert launch identity and
waiting ID before the gap, then inspect undelivered for later, text and definite non-delivery as at mod.rs:1289-1299.
That adjacent test exercises a different path through adoption.

Suggested bucket: other, test coverage. Confidence: confirmed from source.

Possible cover: none

Proposed drop: none.
