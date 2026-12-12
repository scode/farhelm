---
kind: fixed
---

After you update Farhelm on a host, **Stop** and **Delete** end the commands a new OpenCode 2.x session starts. Previously, a command could keep running until you stopped a different session.

Custom commands declaring OpenCode and wrappers must pass through `--standalone`, which conflicts with `--server`. If OpenCode rejects the flag and exits, Replace can still delete the original session. Running sessions keep their old behavior.
