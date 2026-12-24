---
kind: fixed
---

When starting a session fails and Farhelm cannot confirm that everything it started has stopped, it now keeps the
session in the list as failed, so you can delete it to try the cleanup again. Before, the session could disappear while
its agent or a process the agent started kept running, with nothing left to delete.

This is rare: it takes a failed start together with a systemd user manager that does not answer, or a process list that
cannot be read. When the session was the first in a new sandbox or container, Farhelm still tries to delete that
environment, and the session goes with it. The questions Farhelm asks before deleting, replacing or restarting a failed
session now say that its launch failed, rather than that its agent never started, which was not always true.
