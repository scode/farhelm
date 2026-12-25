---
kind: fixed
---

Uninstalling Farhelm from a machine now also waits for agents used through the Farhelm interface that nobody has been
able to check since Farhelm's service there restarted. Until now such a session counted as ended if it had been recorded
as exited, even while its old process did not answer. The refusal says that the check is still running and what to do if
it never finishes. The session list keeps showing the session as exited meanwhile.

If you mark such a session and choose Restart, you now read that its agent process can't be reached right now, instead
of "The session changed while it waited".

Context for curation: this affects agents used through the Farhelm interface (Antigravity), not agents in a terminal. No
way was found for an agent to keep running behind a recorded exit; the change closes the gap in case there is one.
