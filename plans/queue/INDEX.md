# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight c815c1] `accurate-recall-hints.md` — Show the Up hint for returned messages only when the editor can browse history.
- [complete] `card-dialog-safe-focus-return.md` — Return focus to a safe control when a dialog or warning opened from an approval card closes over a confirmation or menu. (after `skip-discard-on-card-return.md`)
- [complete] `direct-agent-web-labels.md` — Open Markdown web links from their labels in Farhelm replies, including Cmd-click through a tunnel on Mac.
- [complete] `codex-context-meter.md` — Show context used in Codex sessions and retain the reading through supervisor updates.
- [complete] `conversation-recovery-messages.md` — Explain why a chat can't be restored and what Delete would remove.
- [complete] `delete-refusal-messages.md` — Distinguish an exited shell awaiting cleanup from an unreachable helper when Delete refuses.
- [in-flight bc6a55] `visible-quit-warnings.md` — Warn only about unfinished input the user can find and would lose on exit or replacement. (after `recall-prompt-attachments.md`)
- [in-flight 94030a] `settings-switch-clicks.md` — Let people copy switch explanations without changing Settings or Host settings.
- [complete] `modal-configuration-transfers.md` — Keep Settings modal during import and export and delete obsolete handling of simultaneous edits.
- [in-flight 09cffb] `launcher-choices-and-undo.md` — Guard launcher tab changes, rank matching setups, explain replacement and restore unanswered setup questions on Undo.
- [in-flight d6fd23] `launcher-draft-exit-warning.md` — Warn before losing a first message.
- [complete] `mac-uninstall-app-path.md` — Point to the right Mac app during uninstall.
- [in-flight b0462f] `helper-and-hook-guidance.md` — Explain which folder a helper will use.
- [complete] `explain-installed-hooks.md` — Correct the conversation tracking guides.
- [in-flight 033328] `measure-codex-input.md` — Measure typing and scrolling in long Codex chats.
- [pending] `safe-approval-return.md` — Return safely from an approval request.
- [pending] `preserve-download-errors.md` — Keep download errors available.
- [in-flight f12f98] `session-list-keys.md` — Use the session list from the keyboard.
- [pending] `browse-launch-folders.md` — Browse folders in New.
- [pending] `tunnel-field-labels.md` — Make tunnel settings easier to edit.
