---
kind: fixed
---

If you switched Tensorlake projects after a sandbox creation went unanswered, deleting the host could delete an
older sandbox with the same name in the other project. New sandbox names have a longer random suffix to make that
coincidence much less likely. Podman session containers use the same naming scheme.
