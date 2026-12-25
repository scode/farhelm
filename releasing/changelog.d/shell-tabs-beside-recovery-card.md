---
kind: fixed
---

When a session's agent terminal is gone, you can keep using the session's shell tabs. The card with Restart and Replace
now takes only the agent's tab, where it used to cover the whole session and leave no way back to a shell that was still
running. **New terminal** is unavailable until the agent's terminal is back. A session with no shell tabs shows the card
alone, as before.

A shell tab on screen when the agent's terminal goes stays on screen, and the card waits under the agent's tab. After a
reboot of the host the shells have ended too, so there is usually nothing beside the card then.
