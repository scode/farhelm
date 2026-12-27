---
kind: changed
---

Closing Terminal 1 now leaves Terminal 2 named Terminal 2, even after the supervisor restarts. Tabs open before the
update can still change names. If a tab changes names while Farhelm is asking whether to close it, the question goes
away unanswered.

A new tab gets the number after the highest still in use. Once all tabs are gone, numbering starts at 1 again. If the
supervisor can't read a tab's number after a restart, that tab can change names when it reconnects. If two tabs then
have the same number, the newer one shows a different number until the older one closes.
