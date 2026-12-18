# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight a5e3d8] `force-tailscale-cli-mode.md` — Always set TAILSCALE_BE_CLI=1 for Tailscale status and userspace proxy invocations and support GUI-only macOS Tailscale.app installs
