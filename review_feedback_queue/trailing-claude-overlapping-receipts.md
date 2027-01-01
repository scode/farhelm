# Overlapping Claude answer test can pass when receipts retire answers by position

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A regression crediting the wrong answer could pass the test intended to catch it.

## Details

Review report adoption-1/f1 on 1059b406e2890a74fdd21a23b6b8195fa8ecfe74

Under crates/farhelm-supervisor/src/direct_agent/, claude/mod.rs:2173-2205 checks outgoing IDs, then 2206-2245 only
checks the unsubmitted form and a count of warnings. claude/requests.rs:339-358 emits one warning for any nonempty set
of unconfirmed answers. Consuming one answer per successful receipt by position without checking identity gives exactly
the same result for all three sequences. Synthesis clarification: the two complete sequences can detect wrong removal if
the next receipt still checks membership and rejects the now-missing ID. They cannot detect a handler using only
position both to accept and consume receipts. The one-receipt case has no subsequent membership check at all. The
current handler correctly uses IDs at claude/requests.rs:307-331. Verify by comparing which IDs remain after the first
receipt in each order. Assert those IDs in saved driver state before processing the next receipt or exiting.

Suggested bucket: other, test coverage only. Confidence: confirmed by source.

Possible cover: claude/requests.rs:1518-1564 separately tests one answer versus one grant, not two answers.

Proposed drop: none
