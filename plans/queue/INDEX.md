# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight 7f603c] `fix-launcher-pending-test.md` — Register buildbox in launcher pending_tests fixture so Stop stays enabled
- [in-flight dfe544] `sidebar-delete-error-reason.md` — Surface failed environment deletion error reasons in sidebar attention
- [in-flight 9ca048] `disposable-auto-suspend.md` — Auto-suspend idle billed environments and persist provider-neutral suspension cause
