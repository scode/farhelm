# An unrelated or aggregate warning can satisfy the two-steer loss test

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

The test can pass when users get no individual warning about one or both messages Codex left unread.

## Details

crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:1597-1600 promises both warnings before turn end. Lines
1640-1666 locate only the last warning of any kind and check the two stored losses separately. CONTRACT.md:3800-3803 in
that module requires one warning per prompt and a further count for several. Trace runtime.rs:3236-3261 through
publish_losses. Keeping the aggregate alone preserves the records and satisfies the order check. Match the two distinct
message excerpts and batch count, assert each once before TurnFinished, and identify the warning in the single-loss
ordering test at runtime/tests.rs:1768 as well.

Suggested bucket: other, test coverage only. Confidence: confirmed by source

Possible cover: none

Introduced in 4cf12ae12ee356bcf7c638589ddc54613fe2abc1.

Trailing review codex/l8.
