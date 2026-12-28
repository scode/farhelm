# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [complete] `bind-held-prompts-to-clear.md` — Return held messages when a reconnect skips the conversation opened by /clear.
- [complete] `reopen-bare-command-choices.md` — Let Enter reopen /model and /effort choices after Escape.
- [in-flight f21a9a] `remember-skipped-tracking.md` — Explain skipped conversation tracking after reopening a session.
- [landing 04166d] `reveal-composing-line.md` — Keep the active composition line visible without disrupting manual scrolling.
- [landing b3643d] `retire-adopted-host-warnings.md` — Clear the previous machine’s setup and Update warnings on Adopt.
- [complete] `report-ssh-output-before-exit.md` — Explain early host output on direct and container SSH session failures.
- [complete] `explain-ssh-probe-output.md` — Show early SSH output in Setup, Update and Uninstall reports.
- [landing 9758e5] `respect-container-probe-answers.md` — Withhold Forget after an unrecorded container host acknowledges a command, even if SSH then stalls or drops.
- [complete] `test-session-greeting-timeout.md` — Test greeting timeout and diagnostic privacy through the full SSH session connection.
- [complete] `order-configuration-transfer-results.md` — Keep import results through picker cancellation and record transfer failures before a waiting close resumes.
- [in-flight 61ab5b] `absorb-upload-dismiss-clicks.md` — Keep repeated upload Dismiss clicks out of terminal and chat while accepting the next independent click.
- [in-flight 029ccc] `guard-implied-template-kind.md` — Reject commands added to implicit agent templates and explain when to recreate the template.
- [in-flight 299970] `recheck-retained-resume-consent.md` — Require the YOLO answer to cover a retained resume command when Resume is restored.
- [pending] `recall-prompt-attachments.md` — Recall sent and returned chat messages with their own files and recordings while keeping draft attachments separate.
- [pending] `accurate-recall-hints.md` — Show the Up hint for returned messages only when the editor can browse history.
- [in-flight 7ac5c4] `invalidate-checkout-name-checks.md` — Reject stale checkout previews after a numbering reset, even on returning to the original destination.
- [in-flight 184d59] `warn-on-command-tab-escalation.md` — Warn and offer Undo when a search pick from Command loosens the retained Agent permission.
- [complete] `guard-recording-send.md` — Keep a double-click on Continue from sending or cancelling a recording.
- [in-flight b22e24] `tab-through-approval-requests.md` — Let Tab and Shift+Tab reach approval controls on a Mac with Keyboard navigation off.
- [in-flight 120454] `skip-discard-on-card-return.md` — Skip immediate Discard actions when focus returns from an approval card.
- [pending] `retain-covered-download-results.md` — Keep covered saves and undismissed failures in Downloads when the session view disappears.
- [pending] `name-interrupted-uploads.md` — Show every interrupted upload by name and distinguish uncertain delivery from files never sent.
- [pending] `surface-sequence-choice-loss.md` — Reveal looser permissions before a template sequence launches and visibly report dropped model, effort or approval choices.
- [pending] `linux-remote-localhost-link-card.md` — Explain where remote localhost links open on Linux approval cards and offer only Open and Deny.
- [pending] `card-dialog-safe-focus-return.md` — Return focus to a safe control when a dialog or warning opened from an approval card closes over a confirmation or menu. (after `skip-discard-on-card-return.md`)
- [pending] `agent-stop-card-live-tabs.md` — Show live status and open terminal tab counts on agent Stop cards. Refuse Stop if the card showed zero at approval and a tab is open at the check.
