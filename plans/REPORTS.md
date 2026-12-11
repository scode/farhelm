# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`drift-status-dialog-detection`](reports/drift-status-dialog-detection.report.md) landed 2026-12-10 in #5252, #5241, #5242: Add live drift coverage for anchored Running/Idle status, untrusted workspace-trust prompts, and Waiting/Unknown dialogs
- [`drift-subagent-report-rejection`](reports/drift-subagent-report-rejection.report.md) landed 2026-12-10 in #5240, #5244, #5256, #5257: Wire Claude shelled-out check into drift runner and add live native/nested subagent report-rejection coverage across all six foreground-ownership harnesses
- [`drift-bracketed-paste-delivery`](reports/drift-bracketed-paste-delivery.report.md) landed 2026-12-10 in #5253, #5255: Add live drift coverage for Claude and Codex bracketed-paste prompt delivery (mode 2004, idle multiline+tab submit, and busy queuing)
- [`ssh-host-credentials`](reports/ssh-host-credentials.report.md) landed 2026-12-10 in #5226, #5234: Extend Settings → Credentials to ordinary SSH hosts over the supervisor protocol
- [`directly-integrated-harnesses-acp`](reports/directly-integrated-harnesses-acp.report.md) landed 2026-12-10 in #5245, #5246, #5247, #5248, #5249: Add experimental directly integrated harnesses via ACP starting with Antigravity (ACP) and `agent-host`
- [`acp-shift-click-tunnel`](reports/acp-shift-click-tunnel.report.md) landed 2026-12-11 in #5277: Open remote loopback links through a tunnel on Cmd-click in ACP sessions
- [`acp-launcher-experimental-badge`](reports/acp-launcher-experimental-badge.report.md) landed 2026-12-11 in #5276, #5278: Mark Antigravity (ACP) clearly as experimental in the session launcher
- [`acp-slash-commands`](reports/acp-slash-commands.report.md) landed 2026-12-11 in #5279, #5280, #5281: Add initial slash commands (/clear, /model, /effort) and / menu to ACP sessions
- [`antigravity-acp-mid-turn-prompts`](reports/antigravity-acp-mid-turn-prompts.report.md) landed 2026-12-11 in #5283, #5284: Send prompts to Antigravity (ACP) at once while a background command holds its turn open, instead of queueing them
- [`acp-agent-ready-cue`](reports/acp-agent-ready-cue.report.md) landed 2026-12-11 in #5285, #5286, #5287: Give a clear startup-to-ready visual signal and hide pre-start output on Ready in ACP sessions
