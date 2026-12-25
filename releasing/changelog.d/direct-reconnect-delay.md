---
kind: fixed
---

A session in the Farhelm interface that had lost its connection to the agent a few times no longer shows as unknown,
and refuses messages, for up to ten seconds at every short interruption after that. It now reconnects at once again when
the connection had been fine for a while.
