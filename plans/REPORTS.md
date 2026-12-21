# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`antigravity-acp-turn-transcript`](reports/antigravity-acp-turn-transcript.report.md) landed 2026-12-21 in #5848, #5849: Make Antigravity (ACP) turns easy to follow with active operation, grouped exploration, confirmed command folding, expandable drawers, and approval-draft co-visibility
- [`research-plans-write-effort-brief`](reports/research-plans-write-effort-brief.report.md) landed 2026-12-21 in #5854: Make research and investigation plans record findings in the linked effort brief in their PR by default
- [`voice-dictated-prompts`](reports/voice-dictated-prompts.report.md) landed 2026-12-21 in #5835, #5836, #5839, #5843: Add macOS voice-dictated prompts (Right Option hold/tap, Option A readiness indicator, live CoreAudio device picker, WAV upload and auto-submit)
- [`antigravity-acp-turn-timing`](reports/antigravity-acp-turn-timing.report.md) landed 2026-12-21 in #5855, #5857, #5858: Show per-block reply ages with local-time hover and live/frozen turn, tool, and approval durations across reattachment
- [`antigravity-acp-mode-config`](reports/antigravity-acp-mode-config.report.md) landed 2026-12-21 in #5860: Read and set Antigravity (ACP) permission modes exclusively through `configOptions` (`id: "mode"`) with strict Guarded checks and bypass-keyword YOLO latching
