---
kind: none
---

Amends #5814, which first gave a held status dot a reason and has not been in a stable release. After a failed deletion
of a session's sandbox or container, the dot told the user to wait for an action although none was running. It now says
that the deletion failed and points to **Hosts**.
