# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [landing 56571c] `drift-wrapper-and-command-launches.md` — Add real-agent drift tests for wrapper prefixes and declared command launches
- [pending] `disposable-billing-safe-stop.md` — Billing-safe Stop and foundational lifecycle policies for disposable environments
