---
kind: fixed
---

A recipe that Farhelm can't read no longer stops agents from starting sessions that don't use it. Farhelm can still
open tunnels to a sandbox when it can't read the recipe's build record.

When Farhelm deletes a Tensorlake sandbox, it keeps snapshots that recipes on this helm use as their base. If
deletion has already started, Farhelm explains why you can't save a recipe with that base and keeps your edits.

If setup never finished on a suspended Tensorlake sandbox, the session launcher points you to Hosts to finish it.
When a setup command fails silently, Farhelm shows its exit status or signal.
