---
kind: fixed
---

A burst of connections through a host's or recipe's tunnels no longer disconnects the whole host, terminals included.
Connections past the limit are now only closed.

This was found by reading the code. Nobody has reported seeing it, and it was not reproduced on a real host.
