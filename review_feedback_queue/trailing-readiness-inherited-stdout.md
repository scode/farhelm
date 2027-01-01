# Readiness test can pass without a background process holding stdout

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The test can miss a regression that makes a working Claude installation time out when a login job keeps output open.

## Details

Review report readiness-1/l5 on f18b7f8d0d3554341e6c43df0a02451c6880e268

crates/farhelm-supervisor/src/direct_agent/claude/probe.rs:194-198,214-223,244-264 starts sleep asynchronously without a
readiness signal. If it exits early or cannot start, the script still writes both the ready line and extra text. A
reader waiting for EOF before parsing the first line would pass in that case. Nor is the duration bounded outside
inspect if cleanup waits on stdout past its own deadline and eventually succeeds. Compare bounded_command.rs:135-142.
Make the stdout holder itself announce readiness through a private synchronization channel before the reply and bound
the whole call including cleanup.

Suggested bucket: other, test fixture coverage only. Confidence: confirmed from source.

Possible cover: none

Proposed drop: none
