# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [landing fa76ea] `agent-replace-template-folders.md` — resolve differently spelled template folders on the host in `farhelm agent replace`
- [in-flight afbf00] `tell-agents-apart.md` — Give each agent that replaces another in a session an ID of its own, and recover only what belongs to the current agent, so that a session can later keep its ID and tabs when its agent is replaced.
