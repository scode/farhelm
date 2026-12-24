---
kind: removed
---

`farhelm spawn --parent` no longer does anything. It recorded which session started the new one, but Farhelm never
showed or used that. Commands that still pass it keep working.

Caveat: a spawn that used both `--parent` and an idempotency key before the update is refused, not replayed, when it is
retried after it. No second session is started.
