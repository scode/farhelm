# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [landing 3ba0ae] `acp-shift-click-tunnel.md` — Open remote loopback links through a tunnel on Cmd-click in ACP sessions
- [in-flight 1eb145] `acp-launcher-experimental-badge.md` — Mark Antigravity (ACP) clearly as experimental in the session launcher
- [in-flight 0730f8] `acp-slash-commands.md` — Add initial slash commands (/clear, /model, /effort) and / menu to ACP sessions
- [pending] `acp-agent-ready-cue.md` — Give a clear startup-to-ready visual signal and hide pre-start output on Ready in ACP sessions
- [in-flight 07d71d] `antigravity-acp-mid-turn-prompts.md` — Send prompts to Antigravity (ACP) at once while a background command holds its turn open, instead of queueing them
