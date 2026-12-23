---
kind: fixed
---

When Farhelm can neither clear an agent's old settings on a sandbox or container host nor write the new launch
credentials there, Host details now also says which agent's settings need repair. Before, it showed only the failed
write.

Replacing a credential that such an agent uses reports both problems too. A delivery that runs out of time still shows
only the timeout.
