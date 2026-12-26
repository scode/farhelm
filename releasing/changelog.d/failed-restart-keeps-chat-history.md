---
kind: fixed
---

When restarting an agent in Farhelm's chat view failed and Farhelm could not confirm that it had cleaned up, the session
lost its chat history, and the next restart deleted Farhelm's copy of it. Now the next restart brings the history back,
and names the messages that were still waiting for the old agent. If the old history is there but cannot be read, the
restart is refused with nothing stopped. If Farhelm loses the connection while reading the history, the error suggests
trying again first and, when deleting the session is an option, explains what that would remove.

This only concerns sessions in the chat view (Antigravity (Farhelm)), not terminal sessions, whose next restart still
starts with an empty terminal in that case. The history cannot be brought back when the process holding it is gone,
after a reboot for example. It is also not brought back when Farhelm had already caught up with the new agent of the
failed restart and that agent's process has since ended.
