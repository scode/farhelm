---
kind: changed
---

In an Antigravity (Farhelm) session, pressing Escape repeatedly now always gets the agent idle, even with a draft or an
attachment in the message box, and the draft stays. Each press puts an open question away, takes back a waiting message,
stops the turn, refuses a permission request, or gives up on a setting change or `/clear` that the agent hasn't
answered. If the agent doesn't stop within ten seconds, the line above the message box says so and tells you what ends
it.

Escape used to stop a turn only from a message box without text, and never while the agent waited for an answer to its
question. Ctrl+C still clears a draft first, and still doesn't stop a turn that waits on a question. The exception is a
`/clear` in Guarded mode whose new conversation is already being set up: Escape can't give up on it, and the line names
Restart instead.
