---
kind: fixed
---
Pasting several lines into a terminal right after its supervisor restarted no longer risks running them line by line.
The terminal now waits up to three seconds to catch up with the program's output before it takes your typing.

Only a terminal still catching up waits; others open as before. If catching up takes longer than three seconds, the
terminal opens anyway, and a paste before it finishes can still go in line by line. Any supervisor restart can do this,
an update's included.
