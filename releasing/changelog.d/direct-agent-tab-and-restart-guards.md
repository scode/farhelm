---
kind: fixed
---

Opening a terminal tab on a directly integrated agent session right after it starts, or right after the supervisor
restarts, now waits a few seconds for Farhelm to reach the agent. A tab could previously open beside an agent that had
already ended. If Farhelm still cannot reach the agent after the wait, the tab is refused with a message saying so.
Restart on such a session is also no longer offered for a saved conversation reference Farhelm cannot use.

The wait is at most five seconds. A session whose saved conversation reference is unusable shows Restart as unavailable,
as it does before an agent has reported its conversation. A supervisor stop that coincided with a failed Restart or
Delete could also leave that session's connection to its agent open past the stop; this is fixed too.
