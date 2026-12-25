---
kind: fixed
---

Creating a session from a checkout that Farhelm keeps ready no longer fails when a Git hook has left changed or new
files in it and the latest commits touch the same files. Farhelm makes an ordinary clone instead, which takes longer.
When the latest commits leave those files alone, the ready checkout is still used, with the hook's files in it.

It needs **Keep a checkout ready for faster launches** to be on. Before, the launch failed at the clone step. The unused
copy stays on disk until the host's supervisor starts again, as for any other ready checkout that a launch had to turn
down. Files that Git ignores usually don't cause the slower clone; the update may replace them, as before. (Plan
`checkout-spares-never-block`.)
