---
kind: fixed
---

When you accept a new machine for a container host, launch templates made for the old one no longer start containers on
it. The same applies if Farhelm detects a different machine or account at the saved address of an unused SSH container
host with no recorded Farhelm identity.

Recent container setups for that host are gone too, and it is no longer remembered as the last container host you used.
This also happens when you reinstall Farhelm on the same machine and accept it again, because Farhelm cannot tell the
two apart. Templates say their container host is unavailable until you pick one again. Changing the address or Tailscale
setting in Farhelm leaves templates and recent setups alone.
