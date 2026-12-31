# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`rail-notices-and-checkout-trash`](reports/rail-notices-and-checkout-trash.report.md) landed 2026-12-30 in #7467, #7477, #7481: Add session-limit remedies, live Trash retry progress and specific unavailable reasons, ticking notice timestamps, Delete host/session context and Copy path, Size unknown labels for unmeasured Trash checkouts and totals, and blocking-session names in Trash refusals.
