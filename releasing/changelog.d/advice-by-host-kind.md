---
kind: fixed
---

When a sandbox or container reports a changed, missing or duplicate host ID, the advice in Hosts and on an unavailable
session no longer tells you to change an SSH destination, which such a host does not have. It names what you can do
there instead: Adopt when the ID changed, and Delete sandbox or Delete container. The help of Adopt mentions saved
credentials and outbound tunnels only on SSH hosts, the only ones that have them.

The same goes for the computer Farhelm runs on, which is told only what it can do, and for the message when Farhelm
refuses to update a sandbox or container because of a duplicate host ID.
