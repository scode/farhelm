# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [landing 25dd72] `replace-agent-in-supervisor.md` — Build the new Replace in the supervisor, used only by tests for now: keep the session and its tabs, stop its agent and start another, in all combinations of terminal and chat.
- [pending] `restart-spares-other-terminals.md` — Keep Restart from cutting off an open terminal tab when a session's launch record is damaged: refuse the Restart when a record names a terminal that a tab or another session holds. (after `replace-agent-in-supervisor.md`)
- [in-flight adee5a] `type-ahead-in-new-tab.md` — Keep what the user types in a new terminal tab before it opens, and send it once the terminal is ready.
- [in-flight a51bf3] `antigravity-background-clear.md` — Set up the new conversation of an Antigravity (Farhelm) `/clear` before leaving the old one, so a `/clear` that fails or is given up goes on in the old conversation.
