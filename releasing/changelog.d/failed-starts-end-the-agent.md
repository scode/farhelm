---
kind: fixed
---

When creating or restarting a session failed after its agent had already started, the agent could keep running with no
session to stop it from. It is now stopped.

Applies to agents that run in a terminal on macOS, and only to an agent that hides its Farhelm markers and ignores a
hangup.
