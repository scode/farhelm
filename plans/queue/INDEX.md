# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight 65d846] `prompt-setting-help.md` — Choose Model, Effort and Permissions in the prompt strip and by command.
- [complete] `modal-restart-save.md` — Keep the launcher still during Restart setup.
- [landing c20715] `explain-stop-permissions.md` — Explain Stop and session permissions.
- [in-flight 85bc52] `copy-unavailable-drafts.md` — Copy unfinished messages while a host is offline.
- [complete] `session-jump-visibility.md` — Check scrolling and explain how to reach the next session.
- [in-flight ee205a] `safe-session-focus.md` — Return safely to unfinished answers.
- [complete] `reuse-chat-formatting.md` — Measure long chats while a reply is growing.
- [in-flight e4ae45] `claude-host-proof.md` — Test direct Claude launch and recovery without a real account.
- [in-flight 85d3be] `folder-choice-feedback.md` — Ignore clicks on replaced Folder choices and explain folders skipped by Browse.
