# The checkpoint test claims aggregate size coverage but only tests an oversized individual question

Reviewed commit: a3453aaa12b4232df2213def6e007611ddef64a4

## TLDR

A regression specific to restoring several individually valid forms over their combined limit could pass the checkpoint
test.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-1/l4` at `crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs:2024,2078-2081`.

The test makes the first message alone 64 KiB before its envelope. It expects the per-form error from
crates/farhelm-supervisor/src/direct_agent/acp/elicitation.rs:1051-1053, so it cannot reach the combined check at
1078-1083. Keep that case and add individually valid forms over the combined stream budget but under the saved budget,
asserting the aggregate error. The later acp/tests/questions.rs:1175-1217 covers the shared helper at live admission and
restores only the valid remainder.

Suggested bucket: other, test coverage only. The shared production helper currently checks both.

Confidence: confirmed by source inspection

Possible cover: none

Proposed drop: none
