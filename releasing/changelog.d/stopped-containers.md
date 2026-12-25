---
kind: fixed
---

Farhelm no longer warns that a Podman container may still be running when the container stopped and only its removal
failed.

This concerns containers started with `--rm`. The stopped container then stays behind, and only the log says so.
