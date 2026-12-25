---
kind: fixed
---

After an update from an older Farhelm, a permission request in a running Antigravity (Farhelm) session could still offer
Allow with outdated details when some of the agent's output had been lost before the update. This was rare. Such a
request now shows its title and can only be refused, with a warning saying why. Until the agent finishes its next
answer, requests about work it has not reported starting since the update are declined too.

The same can happen once to a very long session whose oldest history Farhelm has dropped, when it can no longer tell
whether anything was lost. Work that was running during the update then shows as cancelled, though the agent carries on
with it.

Only sessions started before the update are affected.
