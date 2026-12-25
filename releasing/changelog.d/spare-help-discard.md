---
kind: fixed
---

The help of **Keep a checkout ready for faster launches** in Settings now says correctly what happens to the cached
clones after you turn it off: each repository's clone is deleted after you next check that repository out on that host,
or after 30 days unused.

Before, it said that any cached clone was deleted the next time you created any checkout on the host. (Plan
`checkout-spares-never-block`.)
