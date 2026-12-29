# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight 65d846] `prompt-setting-help.md` — Choose Model, Effort and Permissions in the prompt strip and by command.
- [in-flight 02fc0f] `ignore-stray-clicks.md` — Ignore clicks that land on a control that just changed, close two tabs with two clicks, and choose nothing in a marked-sessions menu that is closing.
- [in-flight b4b990] `protect-dictated-speech.md` — Keep the last words of a recording, keep the shown recording under Discard, and warn when one can't be saved.
- [in-flight ee6dab] `keep-replace-warnings-visible.md` — Keep what a Replace would lose in view while its question is answered, and name the session a Replace is about.
- [in-flight fb22cd] `credential-copy-cleanup.md` — Don't leave copies of sign-ins and tokens behind after an interrupted upload, a failed export or a removal.
- [in-flight ef3c77] `chat-sessions-after-failures.md` — Don't lose a chat with unread output in a bulk Replace, or start a second agent when a create is repeated after a restore.
- [in-flight 9e17ae] `import-waits-for-recipe-delete.md` — Make a configuration import wait until a recipe Delete has been answered.
