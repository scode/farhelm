---
kind: fixed
---

Setting up or updating a host over Tailscale now does all its work on the machine that was checked for the plan. If the
host's Tailscale address, SSH keys or network path changed since then, Farhelm stops before it changes anything and asks
you to choose **Re-run** or **Update**.

Before, every step looked the name up again, so a name that moved to another machine could split the work between two.
Uninstall already worked this way. The connection for sessions still finds the machine for itself. If it doesn't match
the machine that was set up, setup or Update fails and says so, and the host stays connected to the machine it reached.
