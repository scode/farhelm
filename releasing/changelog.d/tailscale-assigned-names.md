---
kind: fixed
---

A short Tailscale host name now finds only the machine Tailscale gave that name, never another machine that calls itself
the same. If you added a host under a name Tailscale does not show for it, change its address to the name Tailscale
shows. Farhelm refuses that change while the host still holds containers or recipe images and Farhelm has no record of
which machine they are on. Such a host is reachable again once its machine is renamed in Tailscale to the name you added
it under, which Farhelm also says when it refuses. That takes permission to rename machines there, and another machine
that has the name must give it up first. Until then the host stays unreachable.

This matters when a machine's own hostname differs from its name in Tailscale, for example after a rename there or when
Tailscale added "-1" to a name already taken. On networks whose control server gives no machine a DNS name, the names
machines report still work.
