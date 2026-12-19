# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`hidden-clear-history`](reports/hidden-clear-history.report.md) landed 2026-12-19 in #5742: Protect queued prompts when browsing history
- [`two-prompt-retractions`](reports/two-prompt-retractions.report.md) landed 2026-12-19 in #5741: Test recovery after taking back two queued prompts
- [`restart-helper-checks`](reports/restart-helper-checks.report.md) landed 2026-12-19 in #5743: Share matching checks for late starts after Restart fails
- [`restart-delete-processes`](reports/restart-delete-processes.report.md) landed 2026-12-19 in #5744: Investigate whether deleting a restarting session can leave processes running
