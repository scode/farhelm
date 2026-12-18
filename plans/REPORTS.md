# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`redesign-host-settings-dialog`](reports/redesign-host-settings-dialog.report.md) landed 2026-12-18 in #5705: Redesign the host settings dialog as a 720x600 five-page split dialog matching Settings with pinned footer Discard/Save for Checkouts and Credentials
- [`force-tailscale-cli-mode`](reports/force-tailscale-cli-mode.report.md) landed 2026-12-18 in #5708: Always set TAILSCALE_BE_CLI=1 for Tailscale status and userspace proxy invocations and support GUI-only macOS Tailscale.app installs
