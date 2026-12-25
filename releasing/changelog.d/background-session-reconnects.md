---
kind: fixed
---

Opening a session that was reconnecting in the background now reconnects it at once. Before, a session you had sent a
message to and left could keep showing "reconnecting" for up to 30 seconds after its host was back, and the message
waited with it.

This covers agents in the Farhelm interface that Farhelm keeps connected in the background, for example because a
message is still on its way. While such a session stays hidden, it can still take up to 30 seconds to reconnect.
