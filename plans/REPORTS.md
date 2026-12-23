# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`lost-tool-details`](reports/lost-tool-details.report.md) landed 2026-12-23 in #6035: Refuse a direct agent's permission request after a broken protocol line or a tool message without a readable call ID, reusing tool_state_lost, and update R-2G0T3 and R-GB1W8.
- [`approval-cards-cover-ask-bar`](reports/approval-cards-cover-ask-bar.report.md) landed 2026-12-23 in #6044: Treat open Farhelm approval cards as covering a direct agent's permission request ask bar.
- [`direct-agent-compact-work-groups`](reports/direct-agent-compact-work-groups.report.md) landed 2026-12-23 in #6039, #6043, #6045, #6047: Fold routine agent work into one expandable row in the Farhelm interface.
- [`direct-agent-pinned-turn-time`](reports/direct-agent-pinned-turn-time.report.md) landed 2026-12-23 in #6050: Move total turn time next to the pinned working indicator and show long-running tool elapsed time after five seconds.
