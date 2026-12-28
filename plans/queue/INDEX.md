# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight 65d846] `prompt-setting-help.md` — Choose Model, Effort and Permissions in the prompt strip and by command.
- [in-flight 815d66] `modal-restart-save.md` — Keep the launcher still during Restart setup.
- [landing 8b12a2] `prompt-edit-position.md` — Keep your place in a prompt.
- [complete] `explain-stop-permissions.md` — Explain Stop and session permissions.
- [in-flight 85bc52] `copy-unavailable-drafts.md` — Copy unfinished messages while a host is offline.
- [in-flight 10d126] `session-jump-visibility.md` — Check scrolling and explain how to reach the next session.
- [in-flight ee205a] `safe-session-focus.md` — Return safely to unfinished answers.
- [in-flight f66aaf] `reuse-chat-formatting.md` — Measure long chats while a reply is growing.
- [in-flight 7027fc] `claude-host-proof.md` — Test direct Claude launch and recovery without a real account.
