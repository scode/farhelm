# Claude readiness times out on login profiles that read stdin and handle EOF

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A working Claude installation can be rejected on every launch and Restart with misleading advice about Node.js.

## Details

Review report readiness-1/l3 on f18b7f8d0d3554341e6c43df0a02451c6880e268

crates/farhelm-supervisor/src/bounded_command.rs:125 pipes stdin directly into login.
direct_agent/claude/probe.rs:100-123 holds its writer open and sends nothing until direct_agent/probe.rs:26-36 prints a
marker after the profile returns. A synchronous profile read waiting for input or EOF therefore cannot finish. By
contrast service/core/direct_agents.rs:2360 and launch.rs:471-516 give the real login immediate EOF per R-HRGEV. Follow
both eight-second deadlines at service/core/direct_agents.rs:2077 and 4694. The stall test checks the timeout, not
parity with real login. Park the probe input across startup and restore it only for the checked command, keeping the
marker and deadline. This also applies to the shared Codex check, where it predates this commit.

Suggested bucket: other, complete refusal for a particular login profile with no established frequency. Confidence:
confirmed from source, no execution.

Possible cover: R-HRGEV, R-A6JEC, R-06JRG

Proposed drop: none
