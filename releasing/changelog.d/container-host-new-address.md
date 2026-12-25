---
kind: added
---

You can now change the address of a host that has containers or recipe images on it. Farhelm first checks that the new
address reaches the same machine and account, and asks for a sign-in right under the address field if SSH needs one.
Anything else is refused with the reason, and the old address stays.

The check needs the machine and account that Farhelm recorded when it last checked that host for containers. A host
without that record keeps its address while containers or images refer to it.
