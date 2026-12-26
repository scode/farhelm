---
kind: fixed
---

Settings → Checkouts now explains that turning off **Keep a checkout ready for faster launches** asks connected
hosts to discard ready checkouts right away. For busy repositories and offline hosts, that happens after the next
checkout of that repository on that host or after 30 days unused.

Before, it said that any cached clone was deleted the next time you created any checkout on the host. (Plan
`checkout-spares-never-block`.)
