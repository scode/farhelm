# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`voice-microphone-icon`](reports/voice-microphone-icon.report.md) landed 2026-12-21 in #5869: add a Farhelm-authored microphone icon for Settings → General → Voice and voice picker controls
- [`voice-recording-suspend-cap`](reports/voice-recording-suspend-cap.report.md) landed 2026-12-21 in #5870: add a 10-minute wall-clock timeout on non-listening voice recording waits so stalled waits cannot keep billed sandboxes awake indefinitely
- [`voice-cancel-hint`](reports/voice-cancel-hint.report.md) landed 2026-12-21 in #5877: Show how to cancel held dictation and keep the cancelling key from triggering other actions.
- [`sandbox-idle-shells`](reports/sandbox-idle-shells.report.md) landed 2026-12-21 in #5879: Idle suspension and shell tabs.
- [`recipe-place-readiness`](reports/recipe-place-readiness.report.md) landed 2026-12-22 in #5878, #5880, #5881: Recipe readiness by destination.
- [`claude-5-6-models`](reports/claude-5-6-models.report.md) landed 2026-12-22 in #5886: Offer Claude Opus 5.6, Sonnet 5.6 and Fable 5.2 in the launcher.
- [`environment-create-consent`](reports/environment-create-consent.report.md) landed 2026-12-22 in #5892: Confirm billed work.
- [`direct-agent-turn-layout`](reports/direct-agent-turn-layout.report.md) landed 2026-12-22 in #5887, #5888, #5890, #5893: Make the direct-agent pane match the animated proposal.
- [`sandbox-create-flows`](reports/sandbox-create-flows.report.md) landed 2026-12-22 in #5899: Add host and New sandbox.
- [`direct-agent-voice-prompts`](reports/direct-agent-voice-prompts.report.md) landed 2026-12-22 in #5895, #5897: Show a sent recording as one line that opens.
- [`direct-agent-readable-replies`](reports/direct-agent-readable-replies.report.md) landed 2026-12-22 in #5896, #5898: Draw links and quotes in direct-agent replies and shorten long paths.
- [`launcher-recipe-build`](reports/launcher-recipe-build.report.md) landed 2026-12-22 in #5901, #5904, #5905: Build from the launcher.
- [`direct-agent-command-folding`](reports/direct-agent-command-folding.report.md) landed 2026-12-22 in #5915: Fold completed commands in direct agent sessions.
- [`direct-agent-pinned-spinner`](reports/direct-agent-pinned-spinner.report.md) landed 2026-12-22 in #5916, #5918, #5919: Pin the activity line and its spinner above the direct agent prompt editor.
