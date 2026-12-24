---
kind: changed
---

On a Mac, terminals and agents started after the update can have more files open at once than macOS allows by default.

Farhelm raises its own limit to 10240 so that its tunnels have room for more connections, and sessions inherit it.
Raising it on a real Mac has not been checked.
