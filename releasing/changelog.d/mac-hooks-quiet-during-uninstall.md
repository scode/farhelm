---
kind: fixed
---

On a Mac, an agent that is running while Farhelm is updated or uninstalled no longer shows an error from Farhelm's
hooks during that time. An existing installation gets this with its next update. Once Farhelm is uninstalled, an agent
that is still running can still show such an error, because the program its hooks call is gone.
