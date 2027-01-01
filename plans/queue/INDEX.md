# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [landing e72447] `context-after-compact.md` — Show fresh context after manual compaction in direct Claude Code and Codex sessions.
- [pending] `codex-child-names.md` — Show Codex task names and let people read assignments on hover. (after `context-after-compact.md`)
- [pending] `prompt-pickup-status.md` — Show whether the agent has picked up a message, and why a Claude hook blocked one. (after `context-after-compact.md`)
