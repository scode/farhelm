# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`acp-viewer-step-order`](reports/acp-viewer-step-order.report.md) landed 2026-12-13 in #5363: Keep ACP prompt echo and turn-start adjacent on the viewer stream
- [`queued-prompt-delivery`](reports/queued-prompt-delivery.report.md) landed 2026-12-13 in #5341, #5348, #5353, #5360, #5364: Deliver waiting prompts to the intended run
- [`spec-manifest-routing`](reports/spec-manifest-routing.report.md) landed 2026-12-13 in #5365, #5366: Fix spec-for manifest routing and checker gaps
- [`spec-text-accuracy`](reports/spec-text-accuracy.report.md) landed 2026-12-13 in #5368, #5369, #5370, #5372, #5373, #5375, #5376, #5377, #5379, #5380, #5381, #5383, #5384, #5385: Fix product and module specification inaccuracies
- [`reply-file-path-links`](reports/reply-file-path-links.report.md) landed 2026-12-13 in #5378, #5389: Fix unclickable file paths and explain over-100 MB files on hover
- [`discard-triaged-review-items`](reports/discard-triaged-review-items.report.md) landed 2026-12-13 in #5405: Remove 23 discarded review feedback items from the queue
- [`records-tool-fixes`](reports/records-tool-fixes.report.md) landed 2026-12-13 in #5409, #5410, #5412, #5413, #5415, #5416: Harden the agent records tool (Git floor, askpass, redaction, symlinks)
- [`agent-run-cleanup`](reports/agent-run-cleanup.report.md) landed 2026-12-13 in #5355, #5362, #5374, #5388, #5391, #5401, #5407: Find and stop the right agent processes
