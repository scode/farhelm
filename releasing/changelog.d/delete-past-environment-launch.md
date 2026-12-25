---
kind: fixed
---

Deleting or replacing a session no longer waits while a sandbox or container that its agent asked for is being set up.
It could wait up to 30 minutes, with the agent still working. The sandbox or container is still set up, and its session
appears in the sidebar as usual.

Context, not part of the entry: this needs an agent that asked Farhelm for a session in a new sandbox or container, and
a user who allowed it. The waiting agent, if it is still there to read it, is told that the environment is still being
set up and will appear in its session list.
