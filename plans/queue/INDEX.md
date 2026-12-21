# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight 9ca048] `disposable-auto-suspend.md` — Auto-suspend idle billed environments and persist provider-neutral suspension cause
- [in-flight 9c8db7] `voice-dictated-prompts.md` — Add macOS voice-dictated prompts (Right Option hold/tap, Option A readiness indicator, live CoreAudio device picker, WAV upload and auto-submit)
- [in-flight 07eda4] `antigravity-acp-interface-audit.md` — Audit Antigravity (ACP) adapter assumptions against documented interfaces
- [pending] `antigravity-acp-turn-transcript.md` — Make Antigravity (ACP) turns easy to follow with active operation, grouped exploration, confirmed command folding, expandable drawers, and approval-draft co-visibility (after `antigravity-acp-interface-audit.md`)
- [pending] `antigravity-acp-turn-timing.md` — Show per-block reply ages with local-time hover and live/frozen turn, tool, and approval durations across reattachment (after `antigravity-acp-turn-transcript.md`)
- [in-flight 1636ef] `antigravity-subagent-event-contract.md` — Establish which documented Antigravity subagent events Farhelm can rely on before planning pinned rows
