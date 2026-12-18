# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight 848534] `clear-put-back-banner-on-replace.md` — Retire direct-agent put-back banner when `/model` or `/effort` empties the box or paste ends a walk
- [in-flight c55377] `trash-delete-all-cancel-focus.md` — Restore prior focus when cancelling Checkout Trash's global and per-host Delete all confirmations
- [in-flight 21c38b] `codex-profile-custom-commands.md` — Skip Codex home probe for custom command launches declared as Codex
- [in-flight bdb28e] `save-draft-on-history-walk-exit.md` — Keep unsent direct-agent draft in prompt history when leaving a history walk
