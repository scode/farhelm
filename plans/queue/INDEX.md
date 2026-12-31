# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [complete] `sleeping-host-yolo-answers.md` — Stop unseen sleeping-host wakes in YOLO Restart with…/Replace with… and let waiting-template Guarded clicks switch cleanly
- [in-flight 5cb43f] `credential-save-and-close-guards.md` — Disable blank credential replacements, keep and name delivery warnings, and guard editor Saves during Settings save loops
- [in-flight 7eabb7] `duplicate-host-refusal-lookup.md` — Look up current Farhelm ID holder and render visibly-escaped IDs on Uninstall, session/checkout-cache, and container refusals
- [in-flight 1b91e9] `context-after-compact.md` — Show fresh context after manual compaction in direct Claude Code and Codex sessions.
