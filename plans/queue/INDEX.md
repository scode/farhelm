# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight 65d846] `prompt-setting-help.md` — Choose Model, Effort and Permissions in the prompt strip and by command.
- [landing c4bd50] `keep-replace-warnings-visible.md` — Keep what a Replace would lose in view while its question is answered, and name the session a Replace is about.
- [pending] `claude-conversation.md` — Use Claude Code in the Farhelm agent pane.
