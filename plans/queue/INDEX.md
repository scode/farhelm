# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [landing 64e6d5] `refresh-before-launcher-wake.md` — Require a fresh press when a host falls asleep before New or Clone can launch.
- [landing 5fe6bf] `keep-modal-window-controls.md` — Keep the window title bar usable over dialogs.
- [landing 042e2a] `contain-modal-input-focus.md` — Keep input-method text inside the active dialog, question or menu.
- [landing c5ec27] `scroll-dialog-messages.md` — Make long dialog messages scrollable from the keyboard by default.
- [landing baaf25] `rank-usable-launcher-results.md` — Rank matching agents above unavailable folder choices in launcher search.
- [landing c87d6c] `explain-disconnected-stop.md` — Explain when Escape or Ctrl+C could not send Stop because chat was disconnected.
- [landing ffa140] `explain-queued-turn-waits.md` — Explain why messages are still queued and show when a take-back is pending.
- [landing 49294e] `retire-clear-refusals.md` — Remove an obsolete /clear refusal without dismissing other warnings.
- [landing 4c9f02] `require-visible-escape-target.md` — Require an uncovered permission question before Escape can refuse it.
