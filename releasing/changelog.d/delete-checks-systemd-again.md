---
kind: fixed
---

Deleting a session no longer leaves a process of one of its terminal tabs running after Farhelm once failed to reach the
host's systemd user manager. This could happen on Linux to a session started while systemd was briefly unreachable, and
the leftover could be something like an `ssh-agent` started by the shell in the tab. Delete now checks systemd again. If
systemd does not answer in time, the session is kept and Delete says to try again in a minute.

Context: when the new check finds that the host definitely has no working user manager, and nothing records that the
session ran in a systemd scope, Delete still goes ahead with the ordinary process cleanup. If a scope is recorded, it
refuses, as before, now with a message that names the user manager and says what to check. The entry for the plan's last
PR (Linux sessions require systemd) covers the wider change.
