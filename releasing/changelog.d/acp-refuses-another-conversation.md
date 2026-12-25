---
kind: fixed
---

In the Farhelm interface, restarting a session, or starting one on a conversation you named, now fails with an
explanation if the agent opens a different conversation. Before, the session went on in the other one without a word, and
later restarts returned to that one. The conversation Farhelm had recorded is kept, so you can restart again.

A start also fails with an explanation when the agent speaks a version of its protocol that Farhelm doesn't support.
Before, it carried on and could fail later in confusing ways.

Context: found by code review and not reported by a user. No released agent is known to do either, so the two may be
worth one short entry. (Plan `direct-approvals-show-the-action`.)
