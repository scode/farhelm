---
kind: fixed
---

In the Farhelm interface, a permission request now always shows every answer in full. A request with more than 64
answers, or with an answer longer than 1 KiB, is cancelled with a warning. Before, Farhelm shortened long answers and
left out those after the 64th.

Context: found by code review and not reported by a user. No agent is known to send such a request.
(Plan `direct-approvals-show-the-action`.)
