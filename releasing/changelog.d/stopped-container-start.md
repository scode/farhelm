---
kind: fixed
---

A stopped container starts again, or offers Resume if that fails, as soon as Podman on its container host answers.
Before, it waited until Farhelm itself was connected on that host, so after a reboot it could stay stopped with no way
to start it.
