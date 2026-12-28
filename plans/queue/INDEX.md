# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [landing 20154a] `remember-skipped-tracking.md` — Explain skipped conversation tracking after reopening a session.
- [landing 34235b] `absorb-upload-dismiss-clicks.md` — Keep repeated upload Dismiss clicks out of terminal and chat while accepting the next independent click.
- [landing dbdffd] `guard-implied-template-kind.md` — Reject commands added to implicit agent templates and explain when to recreate the template.
- [landing a8aa55] `recheck-retained-resume-consent.md` — Require the YOLO answer to cover a retained resume command when Resume is restored.
- [complete] `recall-prompt-attachments.md` — Recall sent and returned chat messages with their own files and recordings while keeping draft attachments separate.
- [pending] `accurate-recall-hints.md` — Show the Up hint for returned messages only when the editor can browse history.
- [landing 589ca4] `warn-on-command-tab-escalation.md` — Warn and offer Undo when a search pick from Command loosens the retained Agent permission.
- [landing e27a76] `tab-through-approval-requests.md` — Let Tab and Shift+Tab reach approval controls on a Mac with Keyboard navigation off.
- [landing 501579] `skip-discard-on-card-return.md` — Skip immediate Discard actions when focus returns from an approval card.
- [landing a52ce6] `retain-covered-download-results.md` — Keep covered saves and undismissed failures in Downloads when the session view disappears.
- [complete] `name-interrupted-uploads.md` — Show every interrupted upload by name and distinguish uncertain delivery from files never sent.
- [landing 44bbb5] `surface-sequence-choice-loss.md` — Reveal looser permissions before a template sequence launches and visibly report dropped model, effort or approval choices.
- [landing e88ac2] `linux-remote-localhost-link-card.md` — Explain where remote localhost links open on Linux approval cards and offer only Open and Deny.
- [pending] `card-dialog-safe-focus-return.md` — Return focus to a safe control when a dialog or warning opened from an approval card closes over a confirmation or menu. (after `skip-discard-on-card-return.md`)
- [complete] `agent-stop-card-live-tabs.md` — Show live status and open terminal tab counts on agent Stop cards. Refuse Stop if the card showed zero at approval and a tab is open at the check.
- [complete] `prompt-strip-agent-name.md` — Show the session's agent before the model in the Farhelm prompt strip, even before settings arrive.
- [in-flight 0c83dd] `direct-agent-web-labels.md` — Open Markdown web links from their labels in Farhelm replies, including Cmd-click through a tunnel on Mac.
- [in-flight c6997a] `indent-work-summaries.md` — Indent work summaries and their expanded details so replies stand out.
- [in-flight 489095] `codex-context-meter.md` — Show context used in Codex sessions and retain the reading through supervisor updates.
- [in-flight 608797] `conversation-recovery-messages.md` — Explain why a chat can't be restored and what Delete would remove.
- [in-flight 665ec9] `delete-refusal-messages.md` — Distinguish an exited shell awaiting cleanup from an unreachable helper when Delete refuses.
