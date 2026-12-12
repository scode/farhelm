# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight 0c5c55] `remove-cursor.md` — Retire Cursor for new launches and preserve existing sessions
- [pending] `grok-build.md` — Offer Grok Build 2.x as a separate agent and keep existing Grok sessions (after `remove-cursor.md`)
- [in-flight cfcda2] `opencode-model-choice.md` — Fix OpenCode 2.x startup with a chosen model (after `opencode-session-commands.md`)
- [complete] `acp-clear-queue.md` — Discard waiting ACP prompts when you run `/clear`
- [complete] `acp-early-cancel.md` — Honor Escape and Ctrl+C before the app shows the ACP turn starting
- [in-flight 377597] `acp-attachment-limit.md` — Refuse the entire drop or paste when it exceeds the ACP attachment limit
