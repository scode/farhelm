# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [landing 1f7246] `bind-held-prompts-to-clear.md` — Return held messages when a reconnect skips the conversation opened by /clear.
- [landing 8ee32f] `reopen-bare-command-choices.md` — Let Enter reopen /model and /effort choices after Escape.
- [complete] `remember-skipped-tracking.md` — Explain skipped conversation tracking after reopening a session.
- [landing 2338d1] `report-ssh-output-before-exit.md` — Explain early host output on direct and container SSH session failures.
- [landing e57a9c] `explain-ssh-probe-output.md` — Show early SSH output in Setup, Update and Uninstall reports.
- [landing 071dd1] `test-session-greeting-timeout.md` — Test greeting timeout and diagnostic privacy through the full SSH session connection.
- [landing 5790c1] `order-configuration-transfer-results.md` — Keep import results through picker cancellation and record transfer failures before a waiting close resumes.
- [complete] `absorb-upload-dismiss-clicks.md` — Keep repeated upload Dismiss clicks out of terminal and chat while accepting the next independent click.
- [complete] `guard-implied-template-kind.md` — Reject commands added to implicit agent templates and explain when to recreate the template.
- [complete] `recheck-retained-resume-consent.md` — Require the YOLO answer to cover a retained resume command when Resume is restored.
- [in-flight dd15db] `recall-prompt-attachments.md` — Recall sent and returned chat messages with their own files and recordings while keeping draft attachments separate.
- [pending] `accurate-recall-hints.md` — Show the Up hint for returned messages only when the editor can browse history.
- [landing 1967cc] `invalidate-checkout-name-checks.md` — Reject stale checkout previews after a numbering reset, even on returning to the original destination.
- [complete] `warn-on-command-tab-escalation.md` — Warn and offer Undo when a search pick from Command loosens the retained Agent permission.
- [landing b069b1] `guard-recording-send.md` — Keep a double-click on Continue from sending or cancelling a recording.
- [complete] `tab-through-approval-requests.md` — Let Tab and Shift+Tab reach approval controls on a Mac with Keyboard navigation off.
- [complete] `skip-discard-on-card-return.md` — Skip immediate Discard actions when focus returns from an approval card.
- [complete] `retain-covered-download-results.md` — Keep covered saves and undismissed failures in Downloads when the session view disappears.
- [in-flight 884143] `name-interrupted-uploads.md` — Show every interrupted upload by name and distinguish uncertain delivery from files never sent.
- [complete] `surface-sequence-choice-loss.md` — Reveal looser permissions before a template sequence launches and visibly report dropped model, effort or approval choices.
- [complete] `linux-remote-localhost-link-card.md` — Explain where remote localhost links open on Linux approval cards and offer only Open and Deny.
- [pending] `card-dialog-safe-focus-return.md` — Return focus to a safe control when a dialog or warning opened from an approval card closes over a confirmation or menu. (after `skip-discard-on-card-return.md`)
- [in-flight 72129a] `agent-stop-card-live-tabs.md` — Show live status and open terminal tab counts on agent Stop cards. Refuse Stop if the card showed zero at approval and a tab is open at the check.
- [in-flight 408259] `prompt-strip-agent-name.md` — Show the session's agent before the model in the Farhelm prompt strip, even before settings arrive.
- [in-flight 0c83dd] `direct-agent-web-labels.md` — Open Markdown web links from their labels in Farhelm replies, including Cmd-click through a tunnel on Mac.
