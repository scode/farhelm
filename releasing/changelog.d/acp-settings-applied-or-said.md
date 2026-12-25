---
kind: fixed
---

In the Farhelm interface, the effort you chose is now sent again after the model changes at a start, Restart or
`/clear`, unless the agent says that it is already set. Before, the session could run at another effort than you picked
without telling you.

When you switch the permission mode and the agent accepts without saying which mode is active, a warning now says so.

Context: found by code review and not reported by a user. The Antigravity version last checked lists its settings in
these answers, so it is not known to be affected. (Plan `direct-approvals-show-the-action`.)
