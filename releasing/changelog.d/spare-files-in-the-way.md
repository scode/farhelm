---
kind: fixed
---

Creating a session from a checkout that Farhelm keeps ready no longer fails when a Git hook has left changed or new
files in it and the latest commits touch the same files. Farhelm makes an ordinary clone instead, which takes longer.
When the latest commits leave those files alone, the ready checkout is still used, with the hook's files in it.

It needs **Keep a checkout ready for faster launches** to be on. Before, the launch failed at the clone step. Files
that Git ignores usually don't cause the slower clone. The update may replace them, as before.

When Farhelm picks up a ready checkout and then turns it down for any reason or can't update it from GitHub, it
deletes the unused copy in the background, normally right after the launch. This also happens if the ordinary clone
fails. (Plan `checkout-spares-never-block`.)
