---
kind: fixed
---

Updating a host where Farhelm isn't running no longer replaces a newer version installed there with an older one.
Farhelm now asks the installed program for its version first and refuses the update if it is newer, naming both
versions.

If no Farhelm is installed there, or it gives no readable version, the update goes ahead as before. If the
installed program doesn't answer in time, the update stops with an error. Setting up a host again from **Add host**
doesn't have this check.
