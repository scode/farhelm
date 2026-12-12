# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`codex-guarded-review`](reports/codex-guarded-review.report.md) landed 2026-12-11 in #5293: Ask Codex to review eligible actions in Guarded mode
- [`opencode-session-commands`](reports/opencode-session-commands.report.md) landed 2026-12-12 in #5295: Keep OpenCode tool commands in the session that started them
- [`claude-stale-background-wait`](reports/claude-stale-background-wait.report.md) landed 2026-12-12 in #5296: Show Claude as Idle after a background subagent finishes and Claude replies
