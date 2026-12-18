# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`redesign-host-settings-dialog`](reports/redesign-host-settings-dialog.report.md) landed 2026-12-18 in #5689, #5692, #5693: Redesign the host settings dialog as a 720x600 five-page split dialog matching Settings with pinned footer Discard/Save for Checkouts and Credentials
- [`remove-remaining-tmux-remnants`](reports/remove-remaining-tmux-remnants.report.md) landed 2026-12-18 in #5690, #5691, #5694, #5695, #5700, #5701: Raise upgrade floor to v0.39.0 and remove bundled-tmux step, phase-3 shutdown, TerminalKind::Tmux (schema 42), tmux test tooling, leftovers, and supervisor pane vocabulary
