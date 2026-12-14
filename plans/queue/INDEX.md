# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight 40fa97] `prompt-history-drafts.md` — Restore commands, drafts and uploads correctly (after `slash-command-selection.md`)
- [in-flight a5ef3a] `direct-agent-clear-recovery.md` — Fix direct-agent /clear recovery, checkpoints, and setting carry-over (after `acp-supervisor-prompt-queue.md`, `direct-agent-runtime-stability.md`, `slash-command-selection.md`)
- [in-flight b6ea5c] `direct-agent-slash-menu-origin.md` — Add ACP slash-menu origin labels, built-in precedence, and slash-menu polish (after `slash-command-selection.md`, `acp-supervisor-prompt-queue.md`)
- [pending] `direct-agent-surface-and-composer.md` — Fix direct-agent inert veil, async paste, IME, and composer notices (after `acp-supervisor-prompt-queue.md`, `prompt-history-drafts.md`)
