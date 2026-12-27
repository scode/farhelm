# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [landing 61137c] `remove-prompt-strip-exp.md` — Remove `· exp` from the Farhelm prompt strip
- [pending] `codex-model-confirm-and-notices.md` — Show the selected Codex model immediately, confirm switches for Restart, and handle startup notices (after `remove-prompt-strip-exp.md`)
- [in-flight a73374] `remember-initial-window-size.md` — Remember maximizing immediately on first launch.
- [in-flight 929aa1] `handle-closed-license-output.md` — Exit normally when a reader closes farhelm-desktop --licenses output.
- [in-flight f90b13] `qualify-uninstall-link-removal.md` — Protect unrelated Terminal commands in Mac removal advice.
