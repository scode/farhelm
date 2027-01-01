# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`context-after-compact`](reports/context-after-compact.report.md) landed 2027-01-01 in #7537, #7538, #7541: Show fresh context after manual compaction in direct Claude Code and Codex sessions.
- [`codex-child-names`](reports/codex-child-names.report.md) landed 2027-01-01 in #7550: Show Codex task names and let people read assignments on hover.
- [`prompt-pickup-status`](reports/prompt-pickup-status.report.md) landed 2027-01-01 in #7553, #7561, #7562: Show whether the agent has picked up a message, and why a Claude hook blocked one.
- [`agent-replace`](reports/agent-replace.report.md) landed 2027-01-01 in #7558, #7560, #7563: Let an agent replace another session with a fresh one in the same folder and checkout.
- [`host-credential-retry-guidance`](reports/host-credential-retry-guidance.report.md) landed 2027-01-01 in #7569: Show standing credential warnings in Host settings, add connected-only Retry advice in Hosts and Host settings, and clarify Retry's menu wording.
- [`unseen-credential-delivery-report`](reports/unseen-credential-delivery-report.report.md) landed 2027-01-01 in #7568: Track unseen credential delivery warnings in Settings, mark Credentials and Search, and reveal Credentials once before closing.
- [`agent-session-launch-settings`](reports/agent-session-launch-settings.report.md) landed 2027-01-01 in #7570, #7571: Show agents each session's model, effort and permissions.
- [`pin-down-restart`](reports/pin-down-restart.report.md) landed 2027-01-01 in #7573: Compare the two Restarts step by step and test their gaps, before merging them.
- [`share-restart-second-half`](reports/share-restart-second-half.report.md) landed 2027-01-01 in #7575: Use one implementation, for terminals and chats, of Restart's steps from recording the new launch to publishing or undoing it; nothing users see changes
