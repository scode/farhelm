# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight 4c5e85] `voice-microphone-icon.md` — add a Farhelm-authored microphone icon for Settings → General → Voice and voice picker controls
- [in-flight d9c56b] `voice-recording-suspend-cap.md` — add a 10-minute wall-clock timeout on non-listening voice recording waits so stalled waits cannot keep billed sandboxes awake indefinitely
