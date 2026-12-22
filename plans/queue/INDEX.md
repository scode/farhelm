# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight e5990a] `environment-create-consent.md` — Confirm billed work. (after `recipe-place-readiness.md`)
- [pending] `sandbox-create-flows.md` — Add host and New sandbox. (after `environment-create-consent.md`, `recipe-place-readiness.md`)
- [pending] `launcher-recipe-build.md` — Build from the launcher. (after `sandbox-create-flows.md`)
- [pending] `recipe-maintenance.md` — Maintain saved recipes. (after `recipe-place-readiness.md`, `launcher-recipe-build.md`)
- [in-flight 2d109d] `claude-5-6-models.md` — Offer Claude Opus 5.6, Sonnet 5.6 and Fable 5.2 in the launcher.
- [in-flight b38cf0] `direct-agent-turn-layout.md` — Make the direct-agent pane match the animated proposal.
- [pending] `direct-agent-voice-prompts.md` — Show a sent recording as one line that opens. (after `direct-agent-turn-layout.md`)
- [pending] `direct-agent-readable-replies.md` — Draw links and quotes in direct-agent replies and shorten long paths. (after `direct-agent-turn-layout.md`)
