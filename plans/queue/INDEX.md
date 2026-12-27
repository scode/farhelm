# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight 3708c9] `stay-put-on-close-save.md` — Keep the user's place when a closing Save stops and show the failure even during search.
- [in-flight 10acd9] `check-paired-rule-citations.md` — Check explicit file and rule pairs for stale paths.
- [in-flight 768b3e] `handle-closed-session-output.md` — Exit normally when a reader closes a plain or JSON agent session listing.
