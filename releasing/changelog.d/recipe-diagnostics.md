---
kind: fixed
---

When a container image lacks `/sbin/init`, Farhelm now explains that the image needs to boot systemd. Failed container host checks suggest how to fix common Podman and systemd setup problems.

Farhelm now tells you when a Tensorlake sandbox is waiting for capacity and includes Tensorlake’s explanation if the sandbox fails to start. If a leftover sandbox blocks snapshot preparation, the error names it.
