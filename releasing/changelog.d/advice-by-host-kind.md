---
kind: fixed
---

When a sandbox or container reports a changed, missing or duplicate host ID, the advice in Hosts and on an unavailable
session no longer tells you to change an SSH destination, which such a host does not have. It suggests Adopt when the
ID changed, and Delete sandbox or Delete container.

The same goes for the computer Farhelm runs on, which is told only what it can do, and for the message when Farhelm
refuses to update a sandbox or container because of a duplicate host ID.

On SSH hosts and this computer, Adopt warns that it disables container templates that use the host and clears its
recent container setups. Only SSH hosts get the warning about saved credentials and outbound tunnels.
