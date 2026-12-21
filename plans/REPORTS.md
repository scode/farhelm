# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`fix-launcher-pending-test`](reports/fix-launcher-pending-test.report.md) landed 2026-12-21 in #5831: Register buildbox in launcher pending_tests fixture so Stop stays enabled
- [`sidebar-delete-error-reason`](reports/sidebar-delete-error-reason.report.md) landed 2026-12-21 in #5832: Surface failed environment deletion error reasons in sidebar attention
- [`antigravity-acp-interface-audit`](reports/antigravity-acp-interface-audit.report.md) landed 2026-12-21 in #5845: Audit Antigravity (ACP) adapter assumptions against documented interfaces
- [`antigravity-subagent-event-contract`](reports/antigravity-subagent-event-contract.report.md) landed 2026-12-21 in #5844: Establish which documented Antigravity subagent events Farhelm can rely on before planning pinned rows
- [`disposable-auto-suspend`](reports/disposable-auto-suspend.report.md) landed 2026-12-21 in #5834, #5837, #5840: Auto-suspend idle billed environments and persist provider-neutral suspension cause
