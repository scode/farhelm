---
kind: fixed
---

Stopping a directly integrated agent's session after its agent had already exited could show the exit with no code, and
a launch whose agent never started as a plain exit, until the next background check corrected it, or for good if the
supervisor restarted first. Stop now keeps the exit code and shows a launch that never started as that error, quoting
the last lines the agent wrote to its error output.

Drafted from the code review's reading that the background observer later upgrades such an exit; the curator may want
to verify that the window was this short in practice.
