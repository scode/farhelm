---
kind: fixed
---

Deleting or replacing a session whose agent has ended now also ends a shell tab that stopped responding, once you
confirm closing its tabs. Before, the Delete was refused because of that tab.

If Farhelm restarted on the host and hasn't been able to reconnect to the tab since, the Delete is still refused. Then
restart the agent and delete the session while it runs. Closing only the hung tab is still refused.
