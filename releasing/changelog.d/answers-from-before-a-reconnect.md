---
kind: fixed
---

In an Antigravity (Farhelm) session, an answer to a permission request that arrives after Farhelm has reconnected to the
agent can no longer approve a different request that got the same number. Farhelm now refuses it, along with anything
else sent from a view that is older than the reconnect. A refused message comes back to you as unsent.

This was rare. It took a view that was slow to update, and an agent that wrote more than Farhelm keeps while nothing was
reading it.
