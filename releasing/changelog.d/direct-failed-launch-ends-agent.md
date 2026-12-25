---
kind: fixed
---

On a Mac, starting an agent in the Farhelm interface could fail and leave the agent running, with no session to stop it
from. Farhelm now identifies the agent before it cleans up a failed start, and ends it with the programs still attached
to it. If it can't confirm that they ended, it keeps the session, and deleting it tries the cleanup again.

This is about Antigravity (Farhelm), called Antigravity (ACP) in v0.47.0, which is experimental. It takes a start that
failed after its agent was already running, and an agent that ignores the request to end and hides the marker Farhelm
knows its sessions' programs by. Nobody has reported it. Two caveats: a program that has detached itself from an agent
that did end, and that hides the marker, is still not found, and neither is an agent that hides it and that Farhelm
could not identify. Launches on Linux were already covered, because a systemd scope holds everything they start.
