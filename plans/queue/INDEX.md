# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight 4d3b53] `host-connection-diagnostics.md` — Show why a host connection failed
- [in-flight d75c23] `hidden-clear-history.md` — Protect queued prompts when browsing history
- [complete] `two-prompt-retractions.md` — Test recovery after taking back two queued prompts
- [in-flight 5e12bd] `restart-helper-checks.md` — Share matching checks for late starts after Restart fails
- [in-flight 7b20f1] `restart-delete-processes.md` — Investigate whether deleting a restarting session can leave processes running
