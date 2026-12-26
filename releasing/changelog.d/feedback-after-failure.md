---
kind: fixed
---

After a failed feedback send, the dialog no longer says that nothing was sent. The message may have arrived anyway, so
sending it again can deliver it twice.

Context: 0.47.0's hints said "Cancel: close without sending" after a failed send too. The hints on Cancel and Close now
say "Close without sending" only before the first press of Send.
