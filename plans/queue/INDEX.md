# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [pending] `direct-agent-codex.md` — Add experimental Codex (Farhelm) using the host's existing sign-in, with steering, explicit Queue, supported decisions, pinned subagents, recovery, atomic `/clear`, and Restart, exposed after launch and recovery checks pass. (after `direct-agent-viewport-rendering.md`, `keep-typed-messages.md`, `slash-menu-keeps-the-pick.md`)
- [in-flight 0802dc] `keep-typed-messages.md` — Give every message in the Farhelm interface one recorded fate on its host, and bring back under Up each one the agent never got. (after `stop-first-then-clear.md`, `failed-restart-keeps-conversation.md`, `keep-dictated-speech.md`)
- [pending] `slash-menu-keeps-the-pick.md` — Rebuild the slash menu of the Farhelm interface so that Enter runs the command that was picked. (after `keep-typed-messages.md`, `menus-act-on-what-you-chose.md`, `approvals-show-hidden-text.md`)
- [pending] `returned-prompt-missing-file-row.md` — Put returned-prompt missing-file reminders on their own unclamped row above the editor and hide the Up recall hint while a question form is open. (after `keep-typed-messages.md`)
- [landing fe0c40] `launcher-focus-and-custom-id.md` — Return launcher focus to a safe non-billing control when a Settings button disappears, and carry the required custom agent ID into Add custom agent for Restart with….
- [pending] `recent-agent-views.md` — Keep the five most recently visited Farhelm conversations attached so switching back skips replay. (after `keep-typed-messages.md`)
