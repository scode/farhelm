# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [complete] `acp-prompt-alignment.md` — Align the cursor and text with the ACP prompt mark
- [landing 8cdfca] `codex-guarded-review.md` — Ask Codex to review eligible actions in Guarded mode
- [in-flight 0c5c55] `remove-cursor.md` — Retire Cursor for new launches and preserve existing sessions
- [pending] `grok-build.md` — Offer Grok Build 2.x as a separate agent and keep existing Grok sessions (after `remove-cursor.md`)
- [pending] `opencode-model-choice.md` — Fix OpenCode 2.x startup with a chosen model (after `opencode-session-commands.md`)
- [in-flight 452ddf] `opencode-session-commands.md` — Keep OpenCode tool commands in the session that started them
- [in-flight ac6aa2] `claude-stale-background-wait.md` — Show Claude as Idle after a background subagent finishes and Claude replies
- [in-flight 662f8b] `acp-clear-queue.md` — Discard waiting ACP prompts when you run `/clear`
- [pending] `acp-early-cancel.md` — Honor Escape and Ctrl+C before the app shows the ACP turn starting
- [pending] `acp-attachment-limit.md` — Refuse the entire drop or paste when it exceeds the ACP attachment limit
