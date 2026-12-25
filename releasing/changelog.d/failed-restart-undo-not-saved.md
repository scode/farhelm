---
kind: fixed
---

When restarting an agent in Farhelm's chat view failed and Farhelm also could not save that it had undone the restart
(on a full disk, for example), the session could not be opened, stopped or restarted until Farhelm restarted on that
host, and its chat history was then lost. Now the session stays open with its history, and it can be stopped and
restarted once Farhelm can save again. The error also says that the undo could not be saved.

If Farhelm on that host restarts before the session does, the session cannot be opened or stopped until you restart it,
which brings the history back.
