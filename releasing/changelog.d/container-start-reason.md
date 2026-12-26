---
kind: fixed
---

When a new container fails to start or has already exited when Farhelm first checks it, Farhelm reports its state and
any reason Podman gave. It no longer suggests Resume for a container it removes after the failed launch.
