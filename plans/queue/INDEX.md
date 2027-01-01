# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [pending] `agent-session-launch-settings.md` — Show agents each session's model, effort and permissions. (after `agent-replace.md`)
- [landing 8d949c] `host-credential-retry-guidance.md` — Show standing credential warnings in Host settings, add connected-only Retry advice in Hosts and Host settings, and clarify Retry's menu wording.
- [complete] `unseen-credential-delivery-report.md` — Track unseen credential delivery warnings in Settings, mark Credentials and Search, and reveal Credentials once before closing.
