---
kind: fixed
---

Farhelm no longer updates a remote host by itself when the host runs an incompatible version and another Farhelm manages
it. Before, it could do so without asking, and the other Farhelm couldn't connect until it was updated too.

**Update** still works on such a host. Hosts and the button's hover now say that another Farhelm manages it. Farhelm also
leaves an incompatible host alone if it has never connected to it with the current settings, for example right after its
address was changed or it was imported.

Hosts already in use when this version first starts keep updating by themselves. That includes one that another Farhelm
took over earlier, which can still be updated that way once. An SSH host that was last connected before v0.47.0 may
instead wait for one click on **Update**.
