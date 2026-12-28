# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [complete] `retain-refused-checkout-edits.md` — Keep refused checkout edits available for correction and show conflicting saved values before overwrite.
- [complete] `retire-host-launch-refusals.md` — Clear seen host refusals when launching ends and keep unseen ones with retry advice.
- [complete] `distinguish-cancelled-host-signin.md` — End cancelled Uninstall, Update and Re-run sign-ins quietly only after confirmed disconnection before confirmation or start.
- [in-flight d5f746] `refresh-before-launcher-wake.md` — Require a fresh press when a host falls asleep before New or Clone can launch.
- [landing 2eb5e0] `check-container-base-readiness.md` — Show incompatible recipe bases before promising a container build or reporting image history.
- [complete] `keep-refused-stop-questions.md` — Keep centered Stop and Suspend questions open when the action cannot start and explain deletion even on filtered rows.
- [landing 7b3210] `show-full-launcher-permission-help.md` — Show the full permission warning in launcher help.
- [in-flight f83dff] `isolate-automatic-host-checks.md` — Keep all four interactive host checks available during automatic updates.
- [in-flight 6d4b24] `keep-modal-window-controls.md` — Keep the window title bar usable over dialogs.
- [complete] `route-capture-admission.md` — Expose conversation report admission rules to agent checks.
- [complete] `route-conversation-pins.md` — Expose conversation pin rules to the supervisor store.
- [in-flight 4e252a] `route-launcher-search.md` — Expose search rules to the launcher view.
- [in-flight 1f76f9] `contain-modal-input-focus.md` — Keep input-method text inside the active dialog, question or menu.
- [in-flight 4579a9] `scroll-dialog-messages.md` — Make long dialog messages scrollable from the keyboard by default.
- [in-flight 198b10] `rank-usable-launcher-results.md` — Rank matching agents above unavailable folder choices in launcher search.
- [in-flight b2da15] `explain-disconnected-stop.md` — Explain when Escape or Ctrl+C could not send Stop because chat was disconnected.
- [pending] `explain-queued-turn-waits.md` — Explain why messages are still queued and show when a take-back is pending.
- [pending] `retire-clear-refusals.md` — Remove an obsolete /clear refusal without dismissing other warnings.
- [pending] `require-visible-escape-target.md` — Require an uncovered permission question before Escape can refuse it.
