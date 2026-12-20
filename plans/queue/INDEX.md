# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight f37e5f] `unify-session-action-availability.md` — Unify duplicated single-session action availability and dispatch gating across UI surfaces
- [in-flight 75bf00] `disposable-visibility-and-vocab.md` — Main-window running/billing visibility, Hosts panel polish, and shared lifecycle vocabulary (Step 1b)
- [pending] `disposable-bulk-lifecycle.md` — Grouped bulk Suspend, Resume, and Stop and suspend in the session list (Step 1d) (after `unify-session-action-availability.md`, `disposable-visibility-and-vocab.md`)
