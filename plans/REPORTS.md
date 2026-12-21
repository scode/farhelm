# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`antigravity-acp-turn-timing`](reports/antigravity-acp-turn-timing.report.md) landed 2026-12-21 in #5855, #5857, #5858: Show per-block reply ages with local-time hover and live/frozen turn, tool, and approval durations across reattachment
- [`antigravity-acp-mode-config`](reports/antigravity-acp-mode-config.report.md) landed 2026-12-21 in #5860: Read and set Antigravity (ACP) permission modes exclusively through `configOptions` (`id: "mode"`) with strict Guarded checks and bypass-keyword YOLO latching
