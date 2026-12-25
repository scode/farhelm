---
kind: added
---

When Tailscale wants you to confirm an SSH connection in the browser, Farhelm now shows its link with **Open link** and
waits up to two minutes. Before, signing in to such a host timed out without showing the link.

This covers the connection for sessions as well as adding, setting up, updating and uninstalling a host, and changing
the address of a host with containers. Only links at `login.tailscale.com` are recognized, so a self-hosted control
server's check still times out. The host sends the link, and Farhelm can't tell what it is for, so approve it only if
Tailscale asks about this SSH connection. If the check is cancelled or runs out, the host waits at **Sign-in needed**
until you press **Sign in**.
