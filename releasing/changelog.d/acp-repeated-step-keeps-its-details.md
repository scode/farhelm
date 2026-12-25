---
kind: fixed
---

In the Farhelm interface, a permission request now still shows the command or change behind it after the agent reports
the same running step again without its details. Before, Farhelm forgot them, so the request could offer Allow beside a
short summary alone. The step keeps its details in the chat too, as long as Farhelm could read and keep them.

Context: found by code review and not reported by a user. No agent has been seen to report a step this way.
(Plan `direct-approvals-show-the-action`.)
