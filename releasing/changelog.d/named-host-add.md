---
kind: fixed
---

You can add a host under its own alias even if its SSH destination is the same as another host's alias. Farhelm used to
refuse it, whatever alias you chose.

A new host without an alias is still refused in that case, because both hosts would show the same name. Farhelm now says
so before it contacts the machine, not after.
