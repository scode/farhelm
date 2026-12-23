---
kind: fixed
---

Recipe hosts no longer keep giving new sessions an old Claude login, or credentials another Farhelm delivered, when
Farhelm cannot clean up the agents' own settings files on the host. This could happen after an update or after taking
over the host.

The host still shows a warning until the settings cleanup succeeds, and until then the affected agent gets no
credentials from Farhelm. Sessions that were already running keep the credentials they started with.
