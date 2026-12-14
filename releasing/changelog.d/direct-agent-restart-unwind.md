---
kind: fixed
---

When a directly integrated agent's Restart fails to start the new agent and Farhelm cannot confirm that what the failed
start began has ended, the session now stays on the new launch, shown as launching, and the error says what could not
be cleaned up. Before, Farhelm put the previous run back in that case too, and an agent from the failed start could
keep running unseen. The next Restart or Delete of the session finishes the cleanup.
