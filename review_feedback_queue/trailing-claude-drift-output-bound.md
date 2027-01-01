# Claude drift setup buffers unlimited stdout and stderr from four parallel probes

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A noisy or malfunctioning installation can exhaust the test runner’s memory while it checks versions and login.

## Details

Review report launch-4/l5 on 8527a2781a05e0e8258fa0dd3812f9b3b3b75ce6

crates/farhelm/tests/e2e/real_agent_capture/drift/claude_direct.rs:229-246 awaits Command::output for each probe. It
collects both streams until exit even though stderr is discarded, and then copies stdout. The 30 second LOOKUP_LIMIT at
crates/farhelm/tests/e2e/real_agent_capture/drift/mod.rs:37 limits duration only. The supplied test checklist requires
bounded retained output. Send stderr to null, cap stdout while reading and treat overflow as unreadable, retaining the
timeout and child cleanup.

Suggested bucket: other, test harness resource use only.

Confidence: confirmed by source only.

Possible cover: none

Proposed drop: none
