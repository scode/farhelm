# The largest-answer test misses simultaneous hidden choice values and typed text

Reviewed commit: 9796af8970b0245b8712e00e93d5182b02efb93e

## TLDR

A smaller delivery limit could pass the test while no longer allowing a valid answer.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-2/f1` at `crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs:1801`.

acp/tests/questions.rs:1801-1831 checks one multi-select and only requires its encoded answer to exceed 100 KiB. The
hidden values take roughly 115 KB. The same form has room for a text field. Its answer can use most of the separate 60
KiB viewer allowance because the viewer sends only short choice IDs. acp/elicitation.rs:961-982 expands those IDs and
includes text together. A limit between those sizes passes this check. Exercise both budgets in one submission, or
assert the declared bound covers their sum and envelope. acp.rs:375 currently allows 512 KiB, so this is a coverage gap
only.

Suggested bucket: other, test assurance.

Confidence: confirmed by source only.

Possible cover: none

Proposed drop: none Cross-check: acp/tests.rs:7596-7642 adds queued prompts but uses a text-only form. It checks message
count and bytes for that case and also misses the combined answer cost.
