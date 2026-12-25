---
kind: fixed
---

A host's menu no longer opens with **Remove** highlighted while a check of that host waits for you to sign in. Enter
would then have removed the host, without a question if you had turned that off.

**Retry** in that menu no longer deletes a sandbox or container if it was shown as "Try the connection again" and the
host's deletion failed just before the click.

Context: both found by code review and not reported by a user. The second needs the click to land within one redraw.
