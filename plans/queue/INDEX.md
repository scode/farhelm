# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight 019be3] `direct-agent-compact-prompt.md` — Bottom-align short Farhelm-interface conversations and join Model, Effort, and Permissions into a compact prompt top rule with a green elbow and block caret.
- [in-flight 782650] `direct-agent-adaptive-table-widths.md` — Adapt Farhelm-interface reply table column widths as complete rows arrive, using spare space first and settling identically on closure and replay.
- [pending] `direct-agent-viewport-rendering.md` — Limit Farhelm-interface transcript and table rendering to rows in reach while preserving offscreen accessibility, keyboard access, selection, copying, and scroll position. (after `direct-agent-adaptive-table-widths.md`, `direct-agent-compact-prompt.md`)
- [pending] `direct-agent-codex.md` — Add experimental Codex (Farhelm) using the host's existing sign-in, with steering, explicit Queue, supported decisions, pinned subagents, recovery, atomic `/clear`, and Restart, exposed after launch and recovery checks pass. (after `direct-agent-viewport-rendering.md`)
