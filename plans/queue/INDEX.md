# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [complete] `prompt-pickup-status.md` — Show whether the agent has picked up a message, and why a Claude hook blocked one. (after `context-after-compact.md`)
- [complete] `agent-replace.md` — Let an agent replace another session with a fresh one in the same folder and checkout.
- [pending] `agent-session-launch-settings.md` — Show agents each session's model, effort and permissions. (after `agent-replace.md`)
- [in-flight 6d3091] `host-credential-retry-guidance.md` — Show standing credential warnings in Host settings, add connected-only Retry advice in Hosts and Host settings, and clarify Retry's menu wording.
- [in-flight d906cc] `unseen-credential-delivery-report.md` — Track unseen credential delivery warnings in Settings, mark Credentials and Search, and reveal Credentials once before closing.
