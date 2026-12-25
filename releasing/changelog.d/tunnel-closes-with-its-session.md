---
kind: fixed
---

A tunnel's local port now closes when its session is gone, also if Farhelm never heard that its Delete succeeded, for
example because the connection dropped first, or if something else deleted the session. Before, the port stayed taken
until you quit Farhelm.

The port closes at the host's next complete session list. A host that is only disconnected keeps its tunnels.
