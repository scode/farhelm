# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`agent-run-cleanup`](reports/agent-run-cleanup.report.md) landed 2026-12-13 in #5355, #5362, #5374, #5388, #5391, #5401, #5407: Find and stop the right agent processes
- [`acp-failed-session-uninstall`](reports/acp-failed-session-uninstall.report.md) landed 2026-12-13 in #5437: Let stopped failed Antigravity (ACP) sessions clear Uninstall and declare hosts-provisioning on farhelm-proto
