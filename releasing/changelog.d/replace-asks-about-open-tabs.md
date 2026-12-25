---
kind: changed
---

With "Skip session confirmations" on, replacing a session that has open terminal tabs now asks first, just as deleting it does. The question says how many tabs would close.

Context, not part of the entry: this applies wherever Replace is offered for one session, including the card shown when a session's agent has ended and its terminal is gone. That card hides the session's tabs, so nothing told you that a shell was still running. A session without open tabs is still replaced on the first click.
