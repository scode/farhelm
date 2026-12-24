---
kind: none
---

On Linux, Restart checks that the host's systemd user manager works before it stops the agent, and refuses with the
reason when it does not. This is the first part of requiring systemd for Linux sessions. The entry for the whole change
comes with the plan's last PR, which refuses new sessions and terminal tabs the same way.
