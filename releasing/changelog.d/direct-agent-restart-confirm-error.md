---
kind: fixed
---

Restarting a directly integrated agent's session now reports an error when Farhelm starts the new agent but cannot
record the restart in its database, as a terminal agent's Restart already did. The new agent keeps running and the
session shows as unknown until Farhelm next checks on it; before, the Restart reported success.
