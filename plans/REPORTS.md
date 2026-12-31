# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`switcher-shortcuts-and-pane-copy`](reports/switcher-shortcuts-and-pane-copy.report.md) landed 2026-12-30 in #7468, #7474, #7475: Polish the quick switcher's empty states and path display, honor macOS's title-bar double-click setting, fix plain-command wording, explain waiting-detection limits on the sound and filter, and add Open Hosts on unavailable session cards.
- [`rail-notices-and-checkout-trash`](reports/rail-notices-and-checkout-trash.report.md) landed 2026-12-30 in #7467, #7477, #7481: Add session-limit remedies, live Trash retry progress and specific unavailable reasons, ticking notice timestamps, Delete host/session context and Copy path, Size unknown labels for unmeasured Trash checkouts and totals, and blocking-session names in Trash refusals.
