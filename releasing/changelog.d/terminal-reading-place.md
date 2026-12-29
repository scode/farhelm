---
kind: fixed
---

Terminals keep your place in scrollback when you resize the window, change the text size, reconnect or switch sessions.
If the line has fallen out of history, you see the oldest line left. If it moved onto the live screen, the terminal
follows new output. Restarting a session brings the agent's terminal back to live output and leaves shell tabs where
you were reading. A supervisor restart, a rebuilt history or an older host without reading positions brings you
back to live output.
