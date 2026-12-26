---
kind: fixed
---

In chat, Farhelm now shows every permission choice in full or cancels the request with a warning. It also cancels
requests with blank choices or missing or repeated answer IDs, which could make Reject send the same answer as Allow.

Before, Farhelm shortened answers over 1 KiB and left out those after the 64th. Code review found that issue.
There was no user report and no agent was known to send such a request (plan `direct-approvals-show-the-action`).

A request saved before the update with blank choices or missing or repeated IDs is cancelled too. The conversation
stays open (plan `chat-malformed-requests-and-transcript`).
