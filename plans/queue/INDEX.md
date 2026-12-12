# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [landing f0f1d2] `host-credentials-and-cleanup.md` — Protect host credentials and installations
- [in-flight 8724e2] `agent-launch-and-mode.md` — Show what will launch and enforce Guarded mode
- [in-flight e84bed] `agent-run-cleanup.md` — Find and stop the right agent processes
- [in-flight 2aa1d7] `permission-request-integrity.md` — Keep permission requests complete and answers deliberate
- [complete] `link-and-tunnel-consent.md` — Show the right destination before opening a link
- [pending] `clear-and-restart.md` — Keep the right conversation through clear and Restart (after `agent-run-cleanup.md`)
- [in-flight 7c1e4d] `queued-prompt-delivery.md` — Deliver waiting prompts to the intended run (after `safe-session-replacement.md`)
- [pending] `slash-command-selection.md` — Run only the command the user chose (after `permission-request-integrity.md`)
- [pending] `prompt-history-drafts.md` — Restore commands, drafts and uploads correctly (after `slash-command-selection.md`)
