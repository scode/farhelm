# The cancellation test passes even if the runner waits before forwarding cancellation

Reviewed commit: 0b616f10b140d74521632263d4418d3b1bba2341

## TLDR

A regression that makes cancellation wait for the test to finish could leave the cancellation check green.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review host-proof/f2 at `scripts/test-run-harness-drift.py:53`.

scripts/test-run-harness-drift.py:41-57 raises a signal during mocked spawn, makes wait return immediately, then checks
send_signal and wait separately. Reversing those calls in scripts/claude-host-proof/run.py:61-63 preserves the asserted
counts, result and restored handler while making a real caller wait for normal completion or timeout before forwarding.
Inspect the two independent mock assertions to verify. Have the mocked wait assert the expected signal has already been
sent, or check the ordered call list. Current runner order is correct.

Reviewer priority — other, maintainer regression test only. Confidence: confirmed by source.
