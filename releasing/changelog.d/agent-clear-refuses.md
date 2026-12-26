---
kind: changed
---

In an Antigravity (Farhelm) session, `/clear` no longer throws away the messages that wait for the agent. While the
agent works, waits for an answer or holds a message, `/clear` now does nothing, stays in the message box and says what
is in the way. Press Escape until the agent stops, then use it again.

Before, `/clear` on a busy agent discarded every waiting message, those from other agents included, and still left the
old conversation open.
