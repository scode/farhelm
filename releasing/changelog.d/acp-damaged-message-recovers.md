---
kind: fixed
---

In chat, if a permission request, question form or reply arrives damaged, Farhelm warns that it ignored an unreadable
message and one press of Interrupt ends the turn. If this happens during startup or `/clear`, Farhelm can fail that
step with an explanation instead of leaving the session waiting.

Context: found by code review and not reported by a user. No agent has been seen to write such a message. A wrapper
around the agent that prints lines which aren't protocol messages keeps working, unless such a line opens like one
(`{"id": 1},` from a printed list, say): that now counts as a damaged message and can fail a start.
A damaged request counts even when its ID follows the damaged part, and so does a complete update with extra text
after it on the same line.
For lines over 4 MiB, Farhelm can only see extra text within the first 512 bytes.
(Plans `direct-approvals-show-the-action` and `chat-malformed-requests-and-transcript`.)
