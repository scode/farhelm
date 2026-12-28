# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight afdd77] `retain-refused-checkout-edits.md` — Keep refused checkout edits available for correction and show conflicting saved values before overwrite.
- [landing 28cc15] `derive-screenshot-scenes.md` — Derive screenshot comparisons from the golden catalog and repair three app scenes.
- [in-flight 4171fc] `retire-host-launch-refusals.md` — Clear seen host refusals when launching ends and keep unseen ones with retry advice.
- [in-flight 27ee87] `distinguish-cancelled-host-signin.md` — End cancelled Uninstall, Update and Re-run sign-ins quietly only after confirmed disconnection before confirmation or start.
- [in-flight d5f746] `refresh-before-launcher-wake.md` — Require a fresh press when a host falls asleep before New or Clone can launch.
- [in-flight 3f6506] `check-container-base-readiness.md` — Show incompatible recipe bases before promising a container build or reporting image history.
- [in-flight 28a6c5] `keep-refused-stop-questions.md` — Keep centered Stop and Suspend questions open when the action cannot start and explain deletion even on filtered rows.
- [in-flight ef29c2] `show-full-launcher-permission-help.md` — Show the full permission warning in launcher help.
- [in-flight f83dff] `isolate-automatic-host-checks.md` — Keep all four interactive host checks available during automatic updates.
- [pending] `keep-modal-window-controls.md` — Keep the window title bar usable over dialogs.
- [pending] `route-capture-admission.md` — Expose conversation report admission rules to agent checks.
- [pending] `route-conversation-pins.md` — Expose conversation pin rules to the supervisor store.
- [pending] `route-launcher-search.md` — Expose search rules to the launcher view.
- [pending] `contain-modal-input-focus.md` — Keep input-method text inside the active dialog, question or menu.
- [pending] `scroll-dialog-messages.md` — Make long dialog messages scrollable from the keyboard by default.
- [pending] `rank-usable-launcher-results.md` — Rank matching agents above unavailable folder choices in launcher search.
- [pending] `explain-disconnected-stop.md` — Explain when Escape or Ctrl+C could not send Stop because chat was disconnected.
- [pending] `explain-queued-turn-waits.md` — Explain why messages are still queued and show when a take-back is pending.
- [pending] `retire-clear-refusals.md` — Remove an obsolete /clear refusal without dismissing other warnings.
- [pending] `require-visible-escape-target.md` — Require an uncovered permission question before Escape can refuse it.
