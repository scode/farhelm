# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight a38cf5] `direct-agent-surface-and-composer.md` — Fix direct-agent inert veil, async paste, IME, and composer notices (after `acp-supervisor-prompt-queue.md`, `prompt-history-drafts.md`)
