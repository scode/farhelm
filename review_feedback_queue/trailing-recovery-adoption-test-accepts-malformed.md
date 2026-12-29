# The recovery adoption test accepts a malformed-page error as proof that the original deadline is enforced

Reviewed commit: 0fcde06d911de46b735b07c786aebe2ddb8c9473

## TLDR

A regression allowing history recovery to run past its time limit could escape the adoption test.

## Details

Review codex-11/l8 at 0fcde06d911de46b735b07c786aebe2ddb8c9473

In crates/farhelm-supervisor/src/direct_agent/codex/recovery.rs:758-769 the first post-adoption page restores a batch
(210-215). The next page is null. Even without the time check at 201, lines 216-219 reject the missing data array,
satisfying is_err(). Validation checks the stored deadline but cannot prove enforcement. Use an otherwise valid empty
final turns page for Boundary::Fresh and compare success just before expiry with LIMIT at expiry.

Suggested bucket: other, test gap only. Confidence: confirmed by source, closing the lead.

Possible coverage: none.
