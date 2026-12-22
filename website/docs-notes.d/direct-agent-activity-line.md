# The direct agent's status line moved

The status of a directly integrated agent session (state or current action, plan progress, turn time) moved from a
header at the top of the pane to one line directly above the prompt editor. The slash menu opens above that line. The
separate `Agent ready` row under the transcript is gone. The line now reads `Not connected` when the connection has
stopped and won't come back by itself (Reconnect restarts it where it is offered). Its own words start with a capital,
while a tool's action keeps the lowercase word its row uses.

A teal spinner on the line moves from the moment a prompt goes to an idle agent (`Sending`) until the turn ends. A
waiting request shows a steady amber `◆ Waiting for your answer` instead, now also when no turn is running. With reduced
motion a still dot stands in for the spinner.

Rules: R-P2FZ3 and R-0STE1 in `CONTRACT/direct-agents.md`, R-F20D9 in `crates/gui/farhelm-gui/src/direct_agent/`. The
Antigravity page and "Work in a session", with their screenshots, still describe and show the header.
