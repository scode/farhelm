---
kind: fixed
---

In the Mac app, deleting a sandbox or container that takes longer than 20 seconds no longer says that Farhelm couldn't
remove the host. The question closes and the host shows that it is being deleted. Retry on a failed deletion does the
same.

An SSH host that takes that long to remove also closes the question, and its row says that the removal is still in
progress.
