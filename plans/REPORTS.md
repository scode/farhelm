# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`drift-browser-opener`](reports/drift-browser-opener.report.md) landed 2026-12-19 in #5768: Add zero-cost drift tests for remote BROWSER opener integration on Codex and Claude
- [`wrapped-link-underline`](reports/wrapped-link-underline.report.md) landed 2026-12-19 in #5767, #5769: Unify multi-row terminal link extent, underline full wrapped links, and fix wrapped-link false warnings
- [`drift-credential-delivery`](reports/drift-credential-delivery.report.md) landed 2026-12-19 in #5764: Add zero-cost loopback drift tests for Claude and Codex endpoint credential delivery
- [`new-terminal-button-placement`](reports/new-terminal-button-placement.report.md) landed 2026-12-19 in #5772: Unpin New terminal (+) button when tabs fit and disarm new-tab hover close
- [`redaction-audit`](reports/redaction-audit.report.md) landed 2026-12-20 in #5758, #5762, #5766, #5770: Audit and relax overzealous redaction across Farhelm
- [`muse-model-catalog`](reports/muse-model-catalog.report.md) landed 2026-12-20 in #5776: Update the Muse model catalog to the three current models and their verified per-model effort tiers
- [`claude-tokenless-endpoint`](reports/claude-tokenless-endpoint.report.md) landed 2026-12-20 in #5777: Fix Claude Code tokenless custom endpoints with a fixed placeholder token and pass the Claude tokenless credential drift check
- [`notifications-waiting-copy`](reports/notifications-waiting-copy.report.md) landed 2026-12-20 in #5779: Fix the Settings → Notifications waiting-switch description and derive capability-driven Settings search synonyms
- [`acp-drift-tests`](reports/acp-drift-tests.report.md) landed 2026-12-20 in #5780, #5781: Add opt-in drift tests for directly integrated (ACP) agents starting with Antigravity (ACP)
