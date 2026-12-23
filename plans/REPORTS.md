# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`non-strict-loopback-mac-refusal`](reports/non-strict-loopback-mac-refusal.report.md) landed 2026-12-23 in #6009: Key macOS loopback locality gating, remote-host disclosure, and Cmd-click refusal off the parsed host (covering >4096-byte, port-0, and non-strict OSC 8 loopback links), keeping non-strict OSC 8 links clickable with full protection (Option A).
- [`rename-antigravity-farhelm`](reports/rename-antigravity-farhelm.report.md) landed 2026-12-23 in #6029: Rename Antigravity (ACP) to Antigravity (Farhelm) in UI, CLI output, and contracts.
- [`direct-agent-prompt-ids`](reports/direct-agent-prompt-ids.report.md) landed 2026-12-23 in #6026, #6028: Give each prompt to a direct agent an ID that the supervisor's answers, queue and history name, and settle prompts in the app by it.
