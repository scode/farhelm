# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [landing 85c7b8] `codex-profile-custom-commands.md` — Skip Codex home probe for custom command launches declared as Codex
- [complete] `save-draft-on-history-walk-exit.md` — Keep unsent direct-agent draft in prompt history when leaving a history walk
