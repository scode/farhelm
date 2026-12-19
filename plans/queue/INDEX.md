# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [complete] `login-path-startup-error.md` — Explain login shell failures at startup
- [in-flight 4d3b53] `host-connection-diagnostics.md` — Show why a host connection failed
- [complete] `prompt-history-exit.md` — Keep drafts safe when leaving prompt history
- [in-flight 808dcd] `direct-agent-delivery-state.md` — Distinguish retries from duplicate messages
- [in-flight 900585] `failed-restart-cleanup-record.md` — Record cleanup after a failed restart
- [in-flight 5e4d03] `terminal-test-polling.md` — Share the terminal tests’ polling helper
