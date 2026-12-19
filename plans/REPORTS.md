# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`host-connection-diagnostics`](reports/host-connection-diagnostics.report.md) landed 2026-12-19 in #5734, #5735: Show why a host connection failed
- [`acp-restart-model-effort`](reports/acp-restart-model-effort.report.md) landed 2026-12-19 in #5752, #5754: Persist Antigravity /model and /effort across Restart
- [`terminal-host-high-water-tests`](reports/terminal-host-high-water-tests.report.md) landed 2026-12-19 in #5759: Port high-water-mark shutdown tests to terminal-host and update TESTING.md
- [`muse-waiting-status-detection`](reports/muse-waiting-status-detection.report.md) landed 2026-12-19 in #5760, #5763: Recognize Muse Code questions and approval dialogs as Waiting and update Muse test model
- [`drift-browser-opener`](reports/drift-browser-opener.report.md) landed 2026-12-19 in #5768: Add zero-cost drift tests for remote BROWSER opener integration on Codex and Claude
- [`wrapped-link-underline`](reports/wrapped-link-underline.report.md) landed 2026-12-19 in #5767, #5769: Unify multi-row terminal link extent, underline full wrapped links, and fix wrapped-link false warnings
