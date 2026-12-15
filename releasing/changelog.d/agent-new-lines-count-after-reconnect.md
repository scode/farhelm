---
kind: fixed
---

In an Antigravity (ACP) session scrolled up to read earlier output, the "↓ N new lines" button no longer loses count
when the connection drops and comes back as the agent finishes starting up. It could show fewer new lines than had
arrived, or stop showing new output at all for a while if you had opened tool or reasoning drawers before the agent
was ready.

The bugs shipped in v0.47.0. Both need a reconnect whose catch-up is shorter than what was counted. The common way
is a catch-up that is the first to report the agent ready, which hides the setup messages, or one that replaces
history whose drawers you had opened. Output that arrived while the view was disconnected still goes uncounted, as
before.
