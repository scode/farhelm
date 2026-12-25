---
kind: fixed
---

**Containers not on this helm** in Settings → Containers no longer says "None found" when it did not ask one of your
container hosts. It lists those hosts under "Not checked".

Farhelm skips a host whose container check has not finished or did not succeed, unless a container or a recipe image it
knows about is on that host. A host without Podman, such as a Mac, is therefore always listed. After the checks finish,
press **Refresh** to read the list again.
