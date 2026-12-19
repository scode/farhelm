# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`descendant-pty-readiness`](reports/descendant-pty-readiness.report.md) landed 2026-12-19 in #5727: Fix the terminal test’s readiness race
- [`login-path-startup-error`](reports/login-path-startup-error.report.md) landed 2026-12-19 in #5728: Explain login shell failures at startup
- [`prompt-history-exit`](reports/prompt-history-exit.report.md) landed 2026-12-19 in #5729: Keep drafts safe when leaving prompt history
- [`failed-restart-cleanup-record`](reports/failed-restart-cleanup-record.report.md) landed 2026-12-19 in #5732: Record cleanup after a failed restart
- [`terminal-test-polling`](reports/terminal-test-polling.report.md) landed 2026-12-19 in #5731: Share the terminal tests’ polling helper
- [`direct-agent-delivery-state`](reports/direct-agent-delivery-state.report.md) landed 2026-12-19 in #5730, #5733: Distinguish retries from duplicate messages
