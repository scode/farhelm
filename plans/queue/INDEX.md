# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [landing 5a05dd] `recall-prompt-attachments.md` — Recall sent and returned chat messages with their own files and recordings while keeping draft attachments separate.
- [pending] `accurate-recall-hints.md` — Show the Up hint for returned messages only when the editor can browse history.
- [landing 2e8da3] `name-interrupted-uploads.md` — Show every interrupted upload by name and distinguish uncertain delivery from files never sent.
- [complete] `card-dialog-safe-focus-return.md` — Return focus to a safe control when a dialog or warning opened from an approval card closes over a confirmation or menu. (after `skip-discard-on-card-return.md`)
- [landing 70fffc] `agent-stop-card-live-tabs.md` — Show live status and open terminal tab counts on agent Stop cards. Refuse Stop if the card showed zero at approval and a tab is open at the check.
- [landing c0602e] `prompt-strip-agent-name.md` — Show the session's agent before the model in the Farhelm prompt strip, even before settings arrive.
- [complete] `direct-agent-web-labels.md` — Open Markdown web links from their labels in Farhelm replies, including Cmd-click through a tunnel on Mac.
- [landing 5a66b1] `indent-work-summaries.md` — Indent work summaries and their expanded details so replies stand out.
- [complete] `codex-context-meter.md` — Show context used in Codex sessions and retain the reading through supervisor updates.
- [complete] `conversation-recovery-messages.md` — Explain why a chat can't be restored and what Delete would remove.
- [complete] `delete-refusal-messages.md` — Distinguish an exited shell awaiting cleanup from an unreachable helper when Delete refuses.
- [pending] `visible-quit-warnings.md` — Warn only about unfinished input the user can find and would lose on exit or replacement. (after `recall-prompt-attachments.md`)
- [in-flight 94030a] `settings-switch-clicks.md` — Let people copy switch explanations without changing Settings or Host settings.
- [in-flight 9f8339] `modal-configuration-transfers.md` — Keep Settings modal during import and export and delete obsolete handling of simultaneous edits.
