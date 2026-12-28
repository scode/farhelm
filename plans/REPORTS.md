# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`replace-history`](reports/replace-history.report.md) landed 2026-12-26 in #6894: Explain conversation loss in Replace with.
- [`visible-yolo`](reports/visible-yolo.report.md) landed 2026-12-26 in #6923: Show a switch to YOLO before launching.
- [`resize-history`](reports/resize-history.report.md) landed 2026-12-26 in #6926: Keep terminal history when resizing.
- [`recipe-delete-keeps-snapshots`](reports/recipe-delete-keeps-snapshots.report.md) landed 2026-12-27 in #6940: Keep usable Tensorlake snapshots on Cancel and restore survivors after failed recipe deletion.
- [`recover-waiting`](reports/recover-waiting.report.md) landed 2026-12-27 in #6951: Recover waiting messages after a host reboot.
- [`mac-activation`](reports/mac-activation.report.md) landed 2026-12-27 in #6956: Use the first Mac click only to activate Farhelm.
- [`direct-agent-codex`](reports/direct-agent-codex.report.md) landed 2026-12-27 in #6988, #6990, #6995, #6996, #6998, #7000, #7002: Add experimental Codex (Farhelm) using the host's existing sign-in, with steering, explicit Queue, supported decisions, pinned subagents, recovery, atomic `/clear`, and Restart, exposed after launch and recovery checks pass.
- [`container-sandbox-guidance`](reports/container-sandbox-guidance.report.md) landed 2026-12-27 in #7008: Explain container and sandbox setup, deletion and Resume.
- [`launcher-labels`](reports/launcher-labels.report.md) landed 2026-12-27 in #7006: Match launcher, template and accessibility labels to the controls.
- [`agent-command-guidance`](reports/agent-command-guidance.report.md) landed 2026-12-27 in #7005, #7015, #7017: Clarify agent command help, restart guidance and checkout errors.
- [`chat-and-file-guidance`](reports/chat-and-file-guidance.report.md) landed 2026-12-27 in #7003, #7010, #7013: Clarify chat status, credential settings and file errors.
- [`host-install-guidance`](reports/host-install-guidance.report.md) landed 2026-12-27 in #7012: Clarify host controls, installation and uninstall messages.
- [`session-action-wording`](reports/session-action-wording.report.md) landed 2026-12-27 in #7011: Explain notifications, prompt limits, approvals and session actions.
- [`settings-terminal-guidance`](reports/settings-terminal-guidance.report.md) landed 2026-12-27 in #7019: Clarify custom agent and file settings, terminal stalls and tunnel limits.
- [`quit-drafts`](reports/quit-drafts.report.md) landed 2026-12-27 in #7028: Ask before quitting with unfinished messages.
- [`remove-prompt-strip-exp`](reports/remove-prompt-strip-exp.report.md) landed 2026-12-27 in #7052: Remove `· exp` from the Farhelm prompt strip
- [`qualify-uninstall-link-removal`](reports/qualify-uninstall-link-removal.report.md) landed 2026-12-27 in #7055: Protect unrelated Terminal commands in Mac removal advice.
- [`codex-model-confirm-and-notices`](reports/codex-model-confirm-and-notices.report.md) landed 2026-12-28 in #7058, #7061, #7062: Show the selected Codex model immediately, confirm switches for Restart, and handle startup notices
- [`rank-usable-launcher-results`](reports/rank-usable-launcher-results.report.md) landed 2026-12-28 in #7081: Rank matching agents above unavailable folder choices in launcher search.
- [`reopen-bare-command-choices`](reports/reopen-bare-command-choices.report.md) landed 2026-12-28 in #7087: Let Enter reopen /model and /effort choices after Escape.
- [`report-ssh-output-before-exit`](reports/report-ssh-output-before-exit.report.md) landed 2026-12-28 in #7089: Explain early host output on direct and container SSH session failures.
- [`explain-ssh-probe-output`](reports/explain-ssh-probe-output.report.md) landed 2026-12-28 in #7094: Show early SSH output in Setup, Update and Uninstall reports.
- [`test-session-greeting-timeout`](reports/test-session-greeting-timeout.report.md) landed 2026-12-28 in #7095: Test greeting timeout and diagnostic privacy through the full SSH session connection.
- [`order-configuration-transfer-results`](reports/order-configuration-transfer-results.report.md) landed 2026-12-28 in #7097: Keep import results through picker cancellation and record transfer failures before a waiting close resumes.
- [`invalidate-checkout-name-checks`](reports/invalidate-checkout-name-checks.report.md) landed 2026-12-28 in #7102: Reject stale checkout previews after a numbering reset, even on returning to the original destination.
- [`guard-recording-send`](reports/guard-recording-send.report.md) landed 2026-12-28 in #7103: Keep a double-click on Continue from sending or cancelling a recording.
- [`remember-skipped-tracking`](reports/remember-skipped-tracking.report.md) landed 2026-12-28 in #7098: Explain skipped conversation tracking after reopening a session.
- [`absorb-upload-dismiss-clicks`](reports/absorb-upload-dismiss-clicks.report.md) landed 2026-12-28 in #7101: Keep repeated upload Dismiss clicks out of terminal and chat while accepting the next independent click.
- [`guard-implied-template-kind`](reports/guard-implied-template-kind.report.md) landed 2026-12-28 in #7100: Reject commands added to implicit agent templates and explain when to recreate the template.
- [`recheck-retained-resume-consent`](reports/recheck-retained-resume-consent.report.md) landed 2026-12-28 in #7104: Require the YOLO answer to cover a retained resume command when Resume is restored.
- [`warn-on-command-tab-escalation`](reports/warn-on-command-tab-escalation.report.md) landed 2026-12-28 in #7105: Warn and offer Undo when a search pick from Command loosens the retained Agent permission.
- [`tab-through-approval-requests`](reports/tab-through-approval-requests.report.md) landed 2026-12-28 in #7106: Let Tab and Shift+Tab reach approval controls on a Mac with Keyboard navigation off.
- [`skip-discard-on-card-return`](reports/skip-discard-on-card-return.report.md) landed 2026-12-28 in #7108: Skip immediate Discard actions when focus returns from an approval card.
- [`retain-covered-download-results`](reports/retain-covered-download-results.report.md) landed 2026-12-28 in #7111: Keep covered saves and undismissed failures in Downloads when the session view disappears.
- [`surface-sequence-choice-loss`](reports/surface-sequence-choice-loss.report.md) landed 2026-12-28 in #7113: Reveal looser permissions before a template sequence launches and visibly report dropped model, effort or approval choices.
- [`linux-remote-localhost-link-card`](reports/linux-remote-localhost-link-card.report.md) landed 2026-12-28 in #7109: Explain where remote localhost links open on Linux approval cards and offer only Open and Deny.
