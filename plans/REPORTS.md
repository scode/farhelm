# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`remove-cursor`](reports/remove-cursor.report.md) landed 2026-12-12 in #5297: Retire Cursor for new launches and preserve existing sessions
- [`acp-clear-queue`](reports/acp-clear-queue.report.md) landed 2026-12-12 in #5298: Discard waiting ACP prompts when you run `/clear`
- [`acp-early-cancel`](reports/acp-early-cancel.report.md) landed 2026-12-12 in #5299: Honor Escape and Ctrl+C before the app shows the ACP turn starting
- [`acp-attachment-limit`](reports/acp-attachment-limit.report.md) landed 2026-12-12 in #5301: Refuse the entire drop or paste when it exceeds the ACP attachment limit
- [`opencode-model-choice`](reports/opencode-model-choice.report.md) landed 2026-12-12 in #5302: Fix OpenCode 2.x startup with a chosen model
- [`grok-build`](reports/grok-build.report.md) landed 2026-12-12 in #5306: Offer Grok Build 2.x as a separate agent and keep existing Grok sessions
- [`visible-control-actions`](reports/visible-control-actions.report.md) landed 2026-12-12 in #5310, #5311, #5320, #5324, #5328: Use the action shown in settings and launch dialogs
- [`safe-session-replacement`](reports/safe-session-replacement.report.md) landed 2026-12-12 in #5317, #5325, #5330, #5334: Protect sessions and tabs during Delete and Replace
- [`host-credentials-and-cleanup`](reports/host-credentials-and-cleanup.report.md) landed 2026-12-12 in #5313, #5315, #5318, #5322, #5326, #5329, #5332, #5336, #5339: Protect host credentials and installations
- [`link-and-tunnel-consent`](reports/link-and-tunnel-consent.report.md) landed 2026-12-12 in #5327, #5331, #5333, #5335, #5337, #5338, #5340: Show the right destination before opening a link
