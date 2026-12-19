# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight 4d3b53] `host-connection-diagnostics.md` — Show why a host connection failed
- [pending] `redaction-audit.md` — Audit and relax overzealous redaction across Farhelm (after `host-connection-diagnostics.md`)
- [in-flight 791d58] `acp-restart-model-effort.md` — Persist Antigravity /model and /effort across Restart
- [in-flight 63dd77] `closed-editor-notice.md` — Remove the returned-prompt notice when the editor closes
- [in-flight 6aab64] `clear-retry-late-reply.md` — Test a late reply during a second /clear after reconnecting
