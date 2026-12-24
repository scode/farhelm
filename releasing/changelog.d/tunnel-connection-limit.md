---
kind: changed
---

A host's outbound tunnels now carry up to 256 connections at once instead of 64. The Mac app's localhost tunnels, which
had no limit, now carry up to 256 connections per host. Past that, new connections are closed until others end.

The two kinds are counted separately.
