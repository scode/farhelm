# An interrupt still in transit can stop a later autonomous Claude turn

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Escape can arrive after the displayed turn has ended and stop Claude's next independent reply.

## Details

Review report adapter-1/f1 on 1e9b652f5b7d05ddeb667058a381715a5c74394b

In crates/farhelm-supervisor/src/direct_agent/, claude/turns.rs:254-286 sends a bare interrupt. Lines 168-169 hold the
next Farhelm dispatch, but 375-382 permit an autonomous turn before receipt. See interrupt_during_an_older_receipt.
claude-v2.mjs:864-870 sees the first result and the next reply before Rust necessarily catches up. Even then 1062-1068
calls Query.interrupt unconditionally for an ordinary stop, as does claude-v1.mjs:909-911. Trace a target finishing and
the next autonomous turn starting while the host write waits. Unlike l2 this requires no pending pickup. R-HCKBW and
CONTRACT/direct-agents.md:970-971 prohibit stopping a later turn. Bind ordinary interrupts to the observed turn boundary
and decline stale ones at dispatch as for Compact. Keep containment interrupts distinct and version the changed
interface. Synthesis confirms even waiting cancels survive reset. runtime.rs:2954-2963,3221-3231 retains
OutboundKind::Cancel, turns.rs:114-119 preserves interrupt_pending, and queue.rs:249 checks the stop only at admission.
Preserving delivery as required at CONTRACT.md:1609 still requires an identity check at the receiver.

Suggested bucket: high because unrelated ongoing work can be interrupted. Confidence: confirmed by source, no execution.

Possible cover: R-ATSYP permits collateral background stops, not a later root turn.

Proposed drop: none.
