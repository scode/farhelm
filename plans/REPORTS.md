# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`compact-estimate-followups`](reports/compact-estimate-followups.report.md) landed 2027-01-01 in #7590, #7591: accept Codex >= 0.180.0 post-compaction estimates and add real-Claude `/compact` Podman driver check
- [`agent-replace-template-folders`](reports/agent-replace-template-folders.report.md) landed 2027-01-01 in #7593: resolve differently spelled template folders on the host in `farhelm agent replace`
- [`tell-agents-apart`](reports/tell-agents-apart.report.md) landed 2027-01-02 in #7597, #7601, #7603: Give each agent that replaces another in a session an ID of its own, and recover only what belongs to the current agent, so that a session can later keep its ID and tabs when its agent is replaced.
