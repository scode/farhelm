---
kind: fixed
---

A host whose block in your SSH config sets `SessionType none`, `StdinNull yes` or `ForkAfterAuthentication yes`, as
blocks for a plain tunnel often do, now connects. Reaching any host over SSH now needs OpenSSH 8.7 or newer on the
computer that Farhelm connects from.

Farhelm overrides the three settings for its own connections, like the forwarding and command settings it already
overrode. The config block itself still works as before for your own `ssh`.
