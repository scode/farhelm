---
kind: fixed
---

In an Antigravity (ACP) session, a file upload's progress or error message now shows in its own row between the
conversation and the prompt box instead of on top of the conversation's newest lines. A failed upload could hide the
end of the last message, such as how many prompts and attachments `/clear` discarded, and scrolling could not reveal it.

The bug shipped in v0.47.0. While the message shows, the conversation is that much shorter. The row shows about two
lines at a time, scrolls to each new message as it arrives, and shows a thin bar at its right edge when it holds more.
The rest scroll into view with the mouse wheel or trackpad, or from the keyboard: Shift+Tab (repeated as needed) from
the prompt box reaches the row, and the Up and Down arrows, Page Up/Down, Home and End keys scroll it. Regular terminal sessions
still show the message over the bottom-right corner of the terminal, as before.
