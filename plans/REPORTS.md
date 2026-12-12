# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`remove-cursor`](reports/remove-cursor.report.md) landed 2026-12-12 in #5297: Retire Cursor for new launches and preserve existing sessions
- [`acp-clear-queue`](reports/acp-clear-queue.report.md) landed 2026-12-12 in #5298: Discard waiting ACP prompts when you run `/clear`
