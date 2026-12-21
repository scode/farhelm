# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight 5b6e3d] `voice-cancel-hint.md` — Show how to cancel held dictation and keep the cancelling key from triggering other actions.
- [in-flight 881140] `recipe-place-readiness.md` — Recipe readiness by destination.
- [pending] `environment-create-consent.md` — Confirm billed work. (after `recipe-place-readiness.md`)
- [pending] `sandbox-create-flows.md` — Add host and New sandbox. (after `environment-create-consent.md`, `recipe-place-readiness.md`)
- [pending] `launcher-recipe-build.md` — Build from the launcher. (after `sandbox-create-flows.md`)
- [pending] `recipe-maintenance.md` — Maintain saved recipes. (after `recipe-place-readiness.md`, `launcher-recipe-build.md`)
- [in-flight 45c3a0] `sandbox-idle-shells.md` — Idle suspension and shell tabs.
