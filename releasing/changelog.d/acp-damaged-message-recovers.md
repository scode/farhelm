---
kind: fixed
---

In the Farhelm interface, a permission request, answer or reply that arrives damaged no longer leaves the session
waiting without a way out. Farhelm warns that it ignored an unreadable message, and Interrupt then ends the turn. A
start that waited for the reply fails with an explanation, and a waiting `/clear` ends.

Context: found by code review and not reported by a user. No agent has been seen to write such a message. A wrapper
around the agent that prints lines which aren't protocol messages keeps working, unless such a line opens like one
(`{"id": 1},` from a printed list, say): that now counts as a damaged message and can fail a start.
(Plan `direct-approvals-show-the-action`.)
