# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [landing c73d7e] `accurate-recall-hints.md` — Show the Up hint for returned messages only when the editor can browse history.
- [complete] `visible-quit-warnings.md` — Warn only about unfinished input the user can find and would lose on exit or replacement. (after `recall-prompt-attachments.md`)
- [landing 149da0] `settings-switch-clicks.md` — Let people copy switch explanations without changing Settings or Host settings.
- [landing 38dbd9] `modal-configuration-transfers.md` — Keep Settings modal during import and export and delete obsolete handling of simultaneous edits.
- [landing 405c96] `launcher-choices-and-undo.md` — Guard launcher tab changes, rank matching setups, explain replacement and restore unanswered setup questions on Undo.
- [landing 44f02d] `launcher-draft-exit-warning.md` — Warn before losing a first message.
- [landing d8a860] `mac-uninstall-app-path.md` — Point to the right Mac app during uninstall.
- [landing aca25b] `helper-and-hook-guidance.md` — Explain which folder a helper will use.
- [landing 6e9ea6] `explain-installed-hooks.md` — Correct the conversation tracking guides.
- [landing 6cec0b] `measure-codex-input.md` — Measure typing and scrolling in long Codex chats.
- [in-flight 068510] `safe-approval-return.md` — Return safely from an approval request.
- [landing 5bef61] `preserve-download-errors.md` — Keep download errors available.
- [complete] `session-list-keys.md` — Use the session list from the keyboard.
- [pending] `browse-launch-folders.md` — Browse folders in New.
- [pending] `tunnel-field-labels.md` — Make tunnel settings easier to edit.
