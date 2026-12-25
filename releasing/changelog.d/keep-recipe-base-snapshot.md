---
kind: fixed
---

Deleting a Tensorlake sandbox no longer deletes a snapshot of it that one of your recipes uses as its base, which left
the recipe impossible to rebuild. The sandbox's other snapshots are still deleted. A kept snapshot still costs money at
Tensorlake until you delete it there.

This holds for a sandbox host, the last session of a session sandbox, and a sandbox under **Sandboxes not on this
helm**. Only recipes on this helm count: a base that only a recipe on another helm uses is still deleted. If Farhelm
can't read its recipes, it deletes no snapshot and keeps the entry listed with the reason; deleting again once it can
read them finishes. The questions before the delete now mention the exception.
