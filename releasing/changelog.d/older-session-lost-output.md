---
kind: fixed
---

After an update from an older Farhelm, a permission request that was waiting in a running Antigravity (Farhelm) session
can only be refused. It shows its title and a warning saying why. Older versions could misread, shorten or lose part of
what the agent asked, so the details they saved can't be trusted for an Allow. A new request about a step that was
already running during the update is declined until the agent reports the whole step again.

If some of the agent's output was lost before the update, steps that were running then also show as cancelled, though
the agent may carry on with them, and requests about work it has not reported starting since the update are declined
until it finishes its next answer. The same can happen once to a very long session whose oldest history Farhelm has
dropped, when it can no longer tell whether anything was lost.

This happens once, and only to sessions started before the update. Otherwise, requests the agent makes afterwards about
new steps work normally.

Context: the second paragraph is from PR #6173, which first covered only sessions with lost output. Plan
`direct-approvals-show-the-action` extended it to every waiting request.
