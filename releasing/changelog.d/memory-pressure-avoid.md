---
kind: fixed
---

On Linux hosts where systemd ends programs when memory runs short, the background service now asks systemd not to pick
it first, because that would end every session on the host at once. systemd can still pick it in some cases. Existing
hosts get this with their next Farhelm update.

For the curator: found by reading the code. Nobody has observed systemd picking this service, and which distributions
turn this on was not checked. The request is not honored when systemd acts on swap use, and it is only a preference
otherwise.
