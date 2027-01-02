# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight 040e3d] `keep-session-on-replace.md` — Switch the app's Replace and `farhelm agent replace` over to keeping the session and its terminal tabs, and remove the old way of replacing. (after `replace-agent-in-supervisor.md`)
