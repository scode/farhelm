# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`skip-confirmations-help-single`](reports/skip-confirmations-help-single.report.md) landed 2026-12-22 in #5943: Restore the word 'single' in skip_session_confirmations_help so Settings accurately states that deleting a single session with open terminal tabs still asks.
- [`terminal-voice-drain-guard`](reports/terminal-voice-drain-guard.report.md) landed 2026-12-22 in #5948: Capture AttachedTerminal::VoiceGuard when Send stops voice capture (before async audio drain) rather than waiting for upload start, and clarify R-D30DP.
- [`bulk-modal-failed-run-spec`](reports/bulk-modal-failed-run-spec.report.md) landed 2026-12-22 in #5952: Record the accepted 1-frame same-text failed-run re-arming behavior and rationale for open bulk Stop, Delete, and Stop and suspend modals in R-G7ACS, R-5939G, and R-MSEN9.
- [`trash-delete-focus-guard`](reports/trash-delete-focus-guard.report.md) landed 2026-12-22 in #5950: Keep whichever prior Trash button held focus focusable-while-busy for immediate focus return on cancel/dismiss, and guard individual entry Delete with ActionFrame.
- [`terminal-tab-switch-link-press`](reports/terminal-tab-switch-link-press.report.md) landed 2026-12-22 in #5954: Add AttachedTerminal::cancel_gesture and AttachedTerminal::tab_hidden and call it from TerminalSet::show_tab when hiding a main terminal or shell tab.
- [`direct-agent-reply-tables`](reports/direct-agent-reply-tables.report.md) landed 2026-12-22 in #5922, #5924, #5927, #5928, #5932, #5933, #5940, #5951: Render Markdown tables in direct agent replies.
- [`slash-menu-tab-inert-release`](reports/slash-menu-tab-inert-release.report.md) landed 2026-12-22 in #5956: Clear self.slash.pressed in DirectAgentView::tab_hidden and set_inert(true) and guard click_slash_entry on self.inert.
- [`slash-put-back-leading-space-escape`](reports/slash-put-back-leading-space-escape.report.md) landed 2026-12-22 in #5955: Remove the premature leading-whitespace early return in slash::put_back so leading-space advertised command names with literal <U+...> escapes are escaped on Sent::Unknown recall.
