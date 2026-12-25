---
kind: fixed
---

When the open session is deleted, Farhelm no longer opens another session by itself that is also being deleted. That
could happen when the other session's host was slow to answer the Delete, or when its sandbox or container was being
deleted or that deletion had failed. If only such sessions are left, nothing opens by itself, and you can still open any
of them.

If a slow Delete fails in the end, that session is still passed over until you delete it again and get an answer, or
Farhelm reconnects.
