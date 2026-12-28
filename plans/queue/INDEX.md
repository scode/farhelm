# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [landing 08fe7c] `visible-quit-warnings.md` — Warn only about unfinished input the user can find and would lose on exit or replacement. (after `recall-prompt-attachments.md`)
- [complete] `safe-approval-return.md` — Return safely from an approval request.
- [landing 4af195] `session-list-keys.md` — Use the session list from the keyboard.
- [pending] `browse-launch-folders.md` — Browse folders in New.
- [pending] `tunnel-field-labels.md` — Make tunnel settings easier to edit.
