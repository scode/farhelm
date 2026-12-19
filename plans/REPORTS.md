# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`hidden-clear-history`](reports/hidden-clear-history.report.md) landed 2026-12-19 in #5742: Protect queued prompts when browsing history
- [`two-prompt-retractions`](reports/two-prompt-retractions.report.md) landed 2026-12-19 in #5741: Test recovery after taking back two queued prompts
