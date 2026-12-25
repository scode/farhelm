---
kind: fixed
---
When a session can't reconnect because its host or Farhelm refuses it, the reconnect card now says why, and keeps
retrying. It used to say only that it would reconnect once the connection is back.

The line shows the last attempt's reason only, and goes away when the next attempt ends without one. The card's other
words don't change, so it still promises an automatic reconnect when the reason is one that won't pass by itself.
