---
kind: fixed
---

Turning off automatic folder trust for an agent now stays off if the machine running Farhelm loses power right
afterwards. Before, the setting could come back on.

The failure was rare: it needed a power loss or a system crash shortly after the change. On macOS a small chance
remains, the same as for Farhelm's other permission settings.
