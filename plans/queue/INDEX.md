# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight 0236e6] `replace-agent-in-supervisor.md` — Build the new Replace in the supervisor, used only by tests for now: keep the session and its tabs, stop its agent and start another, in all combinations of terminal and chat.
- [pending] `claude-automatic-setup.md` — Let the user set up Claude (Farhelm) with one click per host: Farhelm downloads its own pinned Node.js and Claude Agent SDK there, keeps them current and uses no other copies. (after `replace-agent-in-supervisor.md`)
