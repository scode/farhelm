---
kind: fixed
---

Cancelling the tunnel security warning no longer clears an earlier tunnel error. The error stays until you dismiss it or
another tunnel starts opening or closing.

Context: the list of open tunnels now says that they pause while the host is offline and work again when it returns.
0.47.0 said that local listeners stay open while the host is offline; release candidates since then said that the
tunnels stay active.
