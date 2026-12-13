---
kind: fixed
---

When the helm's connection to a host dropped just as an agent on it ran `farhelm agent notify`, the blocked alert could
go unsent. The helm now finishes the report even when the connection goes away mid-way.

Context for curation: the window was narrow (the connection had to be withdrawn while the helm was still handling the
report). The same fix also covers two symptoms of the unreleased blocked mark (`blocked-agent-attention.md`), which
never shipped: the session marked blocked without the session list showing it until something else changed, and an
alert left held for an older blocked mark the per-host limit had just dropped. How often the alert went unsent in
practice is not known.
