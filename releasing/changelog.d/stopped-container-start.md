---
kind: fixed
---

A stopped container starts again, or offers Resume if that fails, as soon as Podman on its container host answers,
even if Farhelm hasn't reconnected there after a reboot. A container marked for deletion stays stopped.

Farhelm refuses Suspend and Resume for both containers and sandboxes marked for deletion, including while a failed
deletion waits for Retry in Hosts.
