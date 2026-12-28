# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`recall-prompt-attachments`](reports/recall-prompt-attachments.report.md) landed 2026-12-28 in #7119: Recall sent and returned chat messages with their own files and recordings while keeping draft attachments separate.
- [`name-interrupted-uploads`](reports/name-interrupted-uploads.report.md) landed 2026-12-28 in #7114: Show every interrupted upload by name and distinguish uncertain delivery from files never sent.
- [`agent-stop-card-live-tabs`](reports/agent-stop-card-live-tabs.report.md) landed 2026-12-28 in #7123: Show live status and open terminal tab counts on agent Stop cards. Refuse Stop if the card showed zero at approval and a tab is open at the check.
- [`prompt-strip-agent-name`](reports/prompt-strip-agent-name.report.md) landed 2026-12-28 in #7120: Show the session's agent before the model in the Farhelm prompt strip, even before settings arrive.
- [`indent-work-summaries`](reports/indent-work-summaries.report.md) landed 2026-12-28 in #7127: Indent work summaries and their expanded details so replies stand out.
- [`card-dialog-safe-focus-return`](reports/card-dialog-safe-focus-return.report.md) landed 2026-12-28 in #7131: Return focus to a safe control when a dialog or warning opened from an approval card closes over a confirmation or menu.
- [`direct-agent-web-labels`](reports/direct-agent-web-labels.report.md) landed 2026-12-28 in #7122, #7125: Open Markdown web links from their labels in Farhelm replies, including Cmd-click through a tunnel on Mac.
- [`codex-context-meter`](reports/codex-context-meter.report.md) landed 2026-12-28 in #7128: Show context used in Codex sessions and retain the reading through supervisor updates.
- [`conversation-recovery-messages`](reports/conversation-recovery-messages.report.md) landed 2026-12-28 in #7130: Explain why a chat can't be restored and what Delete would remove.
- [`delete-refusal-messages`](reports/delete-refusal-messages.report.md) landed 2026-12-28 in #7129: Distinguish an exited shell awaiting cleanup from an unreachable helper when Delete refuses.
- [`accurate-recall-hints`](reports/accurate-recall-hints.report.md) landed 2026-12-28 in #7152: Show the Up hint for returned messages only when the editor can browse history.
- [`settings-switch-clicks`](reports/settings-switch-clicks.report.md) landed 2026-12-28 in #7146: Let people copy switch explanations without changing Settings or Host settings.
- [`modal-configuration-transfers`](reports/modal-configuration-transfers.report.md) landed 2026-12-28 in #7147: Keep Settings modal during import and export and delete obsolete handling of simultaneous edits.
- [`launcher-choices-and-undo`](reports/launcher-choices-and-undo.report.md) landed 2026-12-28 in #7153, #7154, #7155, #7156: Guard launcher tab changes, rank matching setups, explain replacement and restore unanswered setup questions on Undo.
- [`launcher-draft-exit-warning`](reports/launcher-draft-exit-warning.report.md) landed 2026-12-28 in #7157: Warn before losing a first message.
- [`mac-uninstall-app-path`](reports/mac-uninstall-app-path.report.md) landed 2026-12-28 in #7150: Point to the right Mac app during uninstall.
- [`helper-and-hook-guidance`](reports/helper-and-hook-guidance.report.md) landed 2026-12-28 in #7149: Explain which folder a helper will use.
- [`explain-installed-hooks`](reports/explain-installed-hooks.report.md) landed 2026-12-28 in #7148: Correct the conversation tracking guides.
- [`measure-codex-input`](reports/measure-codex-input.report.md) landed 2026-12-28 in #7159: Measure typing and scrolling in long Codex chats.
- [`preserve-download-errors`](reports/preserve-download-errors.report.md) landed 2026-12-28 in #7158: Keep download errors available.
- [`visible-quit-warnings`](reports/visible-quit-warnings.report.md) landed 2026-12-28 in #7151: Warn only about unfinished input the user can find and would lose on exit or replacement.
- [`session-list-keys`](reports/session-list-keys.report.md) landed 2026-12-28 in #7160: Use the session list from the keyboard.
- [`safe-approval-return`](reports/safe-approval-return.report.md) landed 2026-12-28 in #7161, #7162, #7163: Return safely from an approval request.
- [`tunnel-field-labels`](reports/tunnel-field-labels.report.md) landed 2026-12-28 in #7165: Make tunnel settings easier to edit.
