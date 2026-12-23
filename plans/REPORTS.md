# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`rename-antigravity-farhelm`](reports/rename-antigravity-farhelm.report.md) landed 2026-12-23 in #6029: Rename Antigravity (ACP) to Antigravity (Farhelm) in UI, CLI output, and contracts.
- [`lost-tool-details`](reports/lost-tool-details.report.md) landed 2026-12-23 in #6035: Refuse a direct agent's permission request after a broken protocol line or a tool message without a readable call ID, reusing tool_state_lost, and update R-2G0T3 and R-GB1W8.
