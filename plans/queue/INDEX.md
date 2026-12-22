# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight 8bbace] `recipe-maintenance.md` — Maintain saved recipes. (after `recipe-place-readiness.md`, `launcher-recipe-build.md`)
- [in-flight 1b7c68] `direct-agent-command-folding.md` — Fold completed commands in direct agent sessions.
- [in-flight 92ac86] `direct-agent-pinned-spinner.md` — Pin the activity line and its spinner above the direct agent prompt editor.
- [pending] `direct-agent-reply-tables.md` — Render Markdown tables in direct agent replies. (after `direct-agent-command-folding.md`, `direct-agent-pinned-spinner.md`)
