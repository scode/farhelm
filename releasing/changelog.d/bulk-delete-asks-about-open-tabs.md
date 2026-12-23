---
kind: changed
---

With "Skip session confirmations" on, deleting several marked sessions at once now asks first if any of them has open terminal tabs, just as deleting one session does. The question lists every session that would be deleted.

Context, not part of the entry: this also covers a single marked session deleted from the bar above the session list. With the setting on, a batch in which no session has open tabs is still deleted on the first click, unless it includes a sandbox or container session (those always asked), and stopping marked sessions still closes their tabs without asking. The setting's help text now says that deleting "a session" with open terminal tabs asks, without limiting it to a single session.
