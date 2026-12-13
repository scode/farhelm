---
kind: none
---

The helm now refuses a `farhelm agent notify` whose asking session id it cannot represent, as the agent verbs that act
on a session already did. A working supervisor never sends such an id, so nobody running Farhelm sees a difference;
only a broken or hostile host could have stored a blocked mark and sent an alert for one.
