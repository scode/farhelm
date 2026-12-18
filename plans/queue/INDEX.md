# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight a64a05] `redesign-host-settings-dialog.md` — Redesign the host settings dialog as a 720x600 five-page split dialog matching Settings with pinned footer Discard/Save for Checkouts and Credentials
- [in-flight 14eeb6] `agent-host-wire-compat-testing.md` — Adopt terminal-host testing-bar parity for agent-host (spec_bounds, macOS CI, >=95% line coverage, mutation testing baseline, TESTING.md, R-1JM4B)
- [in-flight 5e6546] `remove-remaining-tmux-remnants.md` — Raise upgrade floor to v0.39.0 and remove bundled-tmux step, phase-3 shutdown, TerminalKind::Tmux (schema 42), tmux test tooling, leftovers, and supervisor pane vocabulary
