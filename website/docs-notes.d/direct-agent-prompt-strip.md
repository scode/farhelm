# Direct agent sessions show settings above the draft and no Ready line

The Antigravity page and "Work in a session" still say that the pane reads `Ready` between turns and that the model,
effort and mode are on a line under the editor. The settings are now on the editor's top edge, labeled Model, Effort and
Permissions, and an idle agent has no status line at all.

Two things a user can trip over. The green line from the settings to the draft is what says that the agent is ready. It
stays green while the agent works, so it doesn't mean idle. The green block caret only means that typing goes into the
draft, and it can show before the agent is ready.

Rules: R-P2FZ3, R-0STE1 and R-QHC43 in `CONTRACT/direct-agents.md`, R-F20D9 in
`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`.
