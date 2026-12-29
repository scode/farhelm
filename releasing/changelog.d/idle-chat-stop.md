---
kind: fixed
---

If you send a message just as an idle chat session stops, Farhelm now tells you it wasn't sent and keeps it available to
send again. Previously the agent could start working on it just before shutting down.

If you answer a permission request while the session is stopping and Stop then fails, the answer isn't sent and the
buttons can stay disabled until the chat reconnects.
