---
kind: fixed
---

In an Antigravity (ACP) session, screen readers now read the line at the top of the replies that says whether the agent
is connecting, starting, ready or working, and announce why the prompt box went away once the agent ends, fails to set
up or loses its connection.

The bug shipped in v0.47.0: these lines were drawn but invisible to assistive technology. The top line is readable when
you move to it but is not announced as it changes, and it leaves out the turn's running time so a screen reader does not
re-read it every second; the "connecting" placeholder and the line replacing the prompt box are announced as they
appear.
