# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight ff6d1b] `direct-agent-compact-work-groups.md` — Fold routine agent work into one expandable row in the Farhelm interface. (after `direct-agent-prompt-ids.md`)
- [in-flight 79ffd9] `approval-cards-cover-ask-bar.md` — Treat open Farhelm approval cards as covering a direct agent's permission request ask bar.
- [pending] `direct-agent-pinned-turn-time.md` — Move total turn time next to the pinned working indicator and show long-running tool elapsed time after five seconds. (after `direct-agent-compact-work-groups.md`)
- [pending] `direct-agent-antigravity-questions.md` — Answer Antigravity structured ACP form questions in the Farhelm interface. (after `direct-agent-compact-work-groups.md`, `approval-cards-cover-ask-bar.md`, `direct-agent-pinned-turn-time.md`)
