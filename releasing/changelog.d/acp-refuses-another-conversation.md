---
kind: fixed
---

In the Farhelm interface, restarting a session or starting one on a conversation you named now fails with an explanation
if the agent opens a different conversation or returns an unreadable conversation ID. Farhelm keeps the conversation it
had recorded so you can try again.

A start also fails with an explanation when the agent speaks a version of its protocol that Farhelm doesn't support.
Before, it carried on and could fail later in confusing ways.

Context: found by code review and not reported by a user. No released agent is known to do any of these. (Plans
`direct-approvals-show-the-action` and `chat-restart-and-helper-cleanup`.)
