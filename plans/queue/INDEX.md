# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight 15eb00] `voice-dictated-prompts.md` — Add macOS voice-dictated prompts (Right Option hold/tap, Option A readiness indicator, live CoreAudio device picker, WAV upload and auto-submit)
- [in-flight ddc589] `antigravity-acp-turn-timing.md` — Show per-block reply ages with local-time hover and live/frozen turn, tool, and approval durations across reattachment (after `antigravity-acp-turn-transcript.md`)
- [pending] `antigravity-acp-mode-config.md` — Read and set Antigravity (ACP) permission modes exclusively through `configOptions` (`id: "mode"`) with strict Guarded checks and bypass-keyword YOLO latching
- [in-flight f1ada0] `research-plans-write-effort-brief.md` — Make research and investigation plans record findings in the linked effort brief in their PR by default
