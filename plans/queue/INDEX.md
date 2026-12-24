# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight 654af4] `require-systemd-linux.md` — Refuse to start or restart a session or open a terminal tab on Linux without a working systemd user manager. (after `failed-create-keeps-session.md`)
- [in-flight 972f4a] `direct-agent-compact-prompt.md` — Bottom-align short Farhelm-interface conversations and join Model, Effort, and Permissions into a compact prompt top rule with a green elbow and block caret.
