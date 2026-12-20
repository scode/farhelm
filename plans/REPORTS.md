# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`ssh-host-outbound-tunnels`](reports/ssh-host-outbound-tunnels.report.md) landed 2026-12-20 in #5775, #5778, #5782: Add outbound tunnels for ordinary SSH hosts with Host settings UI, conditional watchdog, and opt-in export/import disclosure
- [`drift-wrapper-and-command-launches`](reports/drift-wrapper-and-command-launches.report.md) landed 2026-12-20 in #5793, #5794: Add real-agent drift tests for wrapper prefixes and declared command launches
- [`disposable-billing-safe-stop`](reports/disposable-billing-safe-stop.report.md) landed 2026-12-20 in #5796, #5797, #5798, #5799: Billing-safe Stop and foundational lifecycle policies for disposable environments
