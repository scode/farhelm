---
kind: fixed
---

Replace no longer reports a failure when the original session is already gone by the time Farhelm removes it, for
example because an agent deleted it. The new session starts as usual and keeps the original's group, pin and mute, and
Farhelm no longer says that both sessions still exist.

Until now only sessions in their own sandbox or container behaved this way. If the original is already gone when you
choose Replace, Farhelm still refuses and starts nothing.
