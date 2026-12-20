# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight 9bfa88] `claude-tokenless-endpoint.md` — Fix Claude Code tokenless custom endpoints with a fixed placeholder token and pass the Claude tokenless credential drift check
- [complete] `muse-model-catalog.md` — Update the Muse model catalog to the three current models and their verified per-model effort tiers
- [in-flight 373517] `notifications-waiting-copy.md` — Fix the Settings → Notifications waiting-switch description and derive capability-driven Settings search synonyms
- [in-flight 9f8563] `ssh-host-outbound-tunnels.md` — Add outbound tunnels for ordinary SSH hosts with Host settings UI, conditional watchdog, and opt-in export/import disclosure
- [in-flight 597685] `acp-drift-tests.md` — Add opt-in drift tests for directly integrated (ACP) agents starting with Antigravity (ACP)
