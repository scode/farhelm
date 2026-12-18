# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`trash-delete-all-cancel-focus`](reports/trash-delete-all-cancel-focus.report.md) landed 2026-12-18 in #5683: Restore prior focus when cancelling Checkout Trash's global and per-host Delete all confirmations
- [`clear-put-back-banner-on-replace`](reports/clear-put-back-banner-on-replace.report.md) landed 2026-12-18 in #5685: Retire direct-agent put-back banner when `/model` or `/effort` empties the box or paste ends a walk
- [`codex-profile-custom-commands`](reports/codex-profile-custom-commands.report.md) landed 2026-12-18 in #5684: Skip Codex home probe for custom command launches declared as Codex
- [`save-draft-on-history-walk-exit`](reports/save-draft-on-history-walk-exit.report.md) landed 2026-12-18 in #5686: Keep unsent direct-agent draft in prompt history when leaving a history walk
- [`redesign-host-settings-dialog`](reports/redesign-host-settings-dialog.report.md) landed 2026-12-18 in #5689, #5692, #5693: Redesign the host settings dialog as a 720x600 five-page split dialog matching Settings with pinned footer Discard/Save for Checkouts and Credentials
