---
kind: fixed
---

An agent in the Farhelm interface with a long conversation now opens over a slow connection to its host. Farhelm gave each
attempt five seconds and then started over, so such a session only ever showed the reconnect card. It now waits up to a
minute for the conversation to arrive.

This is about Antigravity (Farhelm), called Antigravity (ACP) in v0.47.0, which is experimental. The caveat: when the host accepts the connection and then sends nothing,
Farhelm now takes a minute to try again instead of five seconds.
