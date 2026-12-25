---
kind: fixed
---

In the Farhelm interface, a step the agent had started after finishing its answer no longer keeps saying that it is
running once the agent has ended or its session has failed. It now shows as cancelled. Before, only a Restart cleared
it.

Context: found by code review and not reported by a user. No agent has been seen starting a step between answers, though
Antigravity's release notes describe activity after one. (Plan `direct-approvals-show-the-action`.)
