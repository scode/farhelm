---
kind: fixed
---

When you accept a new machine for a container host, launch templates made for the old one no longer start containers on
it. They say their container host is unavailable until you pick one again.

Recent container setups for that host are gone too, and it is no longer remembered as the last container host you used.
This also happens when you reinstall Farhelm on the same machine and accept it again, because Farhelm cannot tell the
two apart. Container hosts without Farhelm installed have nothing to accept, so their templates are unchanged.
