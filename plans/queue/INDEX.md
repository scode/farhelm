# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [landing ed7812] `retain-refused-checkout-edits.md` — Keep refused checkout edits available for correction and show conflicting saved values before overwrite.
- [landing 1dd9bd] `retire-host-launch-refusals.md` — Clear seen host refusals when launching ends and keep unseen ones with retry advice.
- [landing 4b8dec] `distinguish-cancelled-host-signin.md` — End cancelled Uninstall, Update and Re-run sign-ins quietly only after confirmed disconnection before confirmation or start.
- [complete] `refresh-before-launcher-wake.md` — Require a fresh press when a host falls asleep before New or Clone can launch.
- [landing 3f1acf] `keep-refused-stop-questions.md` — Keep centered Stop and Suspend questions open when the action cannot start and explain deletion even on filtered rows.
- [landing 5d1565] `isolate-automatic-host-checks.md` — Keep all four interactive host checks available during automatic updates.
- [complete] `keep-modal-window-controls.md` — Keep the window title bar usable over dialogs.
- [landing 35ac45] `route-capture-admission.md` — Expose conversation report admission rules to agent checks.
- [complete] `route-conversation-pins.md` — Expose conversation pin rules to the supervisor store.
- [complete] `route-launcher-search.md` — Expose search rules to the launcher view.
- [in-flight 1f76f9] `contain-modal-input-focus.md` — Keep input-method text inside the active dialog, question or menu.
- [in-flight 4579a9] `scroll-dialog-messages.md` — Make long dialog messages scrollable from the keyboard by default.
- [in-flight 198b10] `rank-usable-launcher-results.md` — Rank matching agents above unavailable folder choices in launcher search.
- [complete] `explain-disconnected-stop.md` — Explain when Escape or Ctrl+C could not send Stop because chat was disconnected.
- [in-flight 0ce7ad] `explain-queued-turn-waits.md` — Explain why messages are still queued and show when a take-back is pending.
- [in-flight 34b3bb] `retire-clear-refusals.md` — Remove an obsolete /clear refusal without dismissing other warnings.
- [in-flight 0c09ac] `require-visible-escape-target.md` — Require an uncovered permission question before Escape can refuse it.
