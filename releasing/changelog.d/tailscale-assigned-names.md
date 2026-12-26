---
kind: fixed
---

A short Tailscale host name now finds only the machine Tailscale gave that name in your own tailnet. If you saved a
machine shared from another tailnet under a short name, it now needs its full Tailscale name or Tailscale IP in Host
settings.

When a name no longer matches, Farhelm shows where to find the current name or IP and may list machines in your tailnet
reporting the old name for you to verify. It never connects to a suggestion on its own. If Tailscale assigns no names on
your network, reported hostnames still work for machines in your tailnet.

If a host holds containers or recipe images and Farhelm never recorded the machine and account, you can't change its
address. Renaming the machine in Tailscale to the saved name can restore access in your own tailnet if the name is free.
A rename cannot restore a short name for a shared machine or help while Farhelm cannot identify your tailnet. **Forget
this host** drops Farhelm's records of the host, containers and images without removing anything on the machine.
