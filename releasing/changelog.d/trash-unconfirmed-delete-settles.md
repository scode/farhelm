---
kind: fixed
---

When a host takes too long to answer a delete in Trash but deletes the checkouts anyway, Trash no longer goes on saying
that it couldn't confirm the deletion. The warning goes once the host's Trash doesn't list the checkouts any more, instead
of staying until the app is restarted.

A host's refusal to delete a checkout still stays. In a rare case the warning can go although a folder is still on disk:
when the lost answer said that the host had left the folder in place and stopped tracking it.
