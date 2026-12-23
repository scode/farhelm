# Direct agent sessions fold all routine work into one row

A turn's thoughts and tool calls of every kind fold into one row that starts closed. The Antigravity page and "Work in a
session" still describe the older behavior, where only consecutive reads and searches folded together at the top level
and running commands, edits and other calls started open. Those defaults moved inside the open row and changed: only
failures, cancelled commands and calls the user rejected start open there.

Two things a user can trip over. Opening the row stops the pane from following new output until they close it or go to
the bottom. A finished turn has no row of its own any more, because its time is on the work's row, and a plain answer
shows no turn time at all.

Rules: R-P2FZ3 and R-3WY57 in `CONTRACT/direct-agents.md`, R-F20D9 in
`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, R-Q76YA in its `INTERNALS.md`.
