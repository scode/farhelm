---
kind: fixed
---

Farhelm no longer says that a message wasn't delivered when the agent did read it while Farhelm was reconnecting to it. A
`/clear` that was lost at that moment now ends with a warning instead of waiting for good.

This is about agents in the Farhelm interface (Antigravity (Farhelm), called Antigravity (ACP) in v0.47.0, experimental). It needs the supervisor to restart or
reconnect in the few milliseconds in which the agent reads its input, so it was rare.
