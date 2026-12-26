---
kind: fixed
---

On Linux, if a build runs out of memory and Linux kills a compiler, Farhelm now asks systemd to leave the rest of the
session or terminal tab running. This applies to new launches where systemd supports it. Linux can still kill the agent
or the entire group.
