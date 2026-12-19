# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`restart-delete-processes`](reports/restart-delete-processes.report.md) landed 2026-12-19 in #5744: Investigate whether deleting a restarting session can leave processes running
- [`clear-retry-late-reply`](reports/clear-retry-late-reply.report.md) landed 2026-12-19 in #5750: Test a late reply during a second /clear after reconnecting
- [`closed-editor-notice`](reports/closed-editor-notice.report.md) landed 2026-12-19 in #5751: Remove the returned-prompt notice when the editor closes
