---
kind: fixed
---

A session you restarted can no longer be marked as failed by a late retry of the request that first created it. Deleting
or replacing such a session could then stop its running agent without the usual warning.

This needed a supervisor crash while the session was being created, then a Restart whose result could not be confirmed,
and a refused retry at the same moment, so it was very unlikely.
