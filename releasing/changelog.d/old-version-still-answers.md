---
kind: fixed
---

Updating a host now fails if the old version of Farhelm still answers there afterwards, for example because a
supervisor started by hand is still running. The message names both versions and says what to stop. Before, the update
was reported as done, and automatic updates could install the same files again and again.

This applies to updates from a published release. A development helm that installs files from a staged directory can't
compare versions.
