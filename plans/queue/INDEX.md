# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight ad6212] `confirm-stop-work.md` — Ask before stopping busy agents or live shells. (after `confirm-interrupted.md`)
- [in-flight 44dd12] `permanent-refusals-and-missing-hosts.md` — Explain lasting terminal and chat refusals and point to Delete when a sandbox or container is gone. (after `terminal-lost-input-warnings.md`)
