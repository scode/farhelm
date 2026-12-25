---
kind: fixed
---

A session no longer disappears from the list when an agent repeats the `farhelm agent` command that created it, with the
same `--idempotency-key`, and that repeat is refused, if the session has already run.

This is rare. It could happen when Farhelm could not save that the new session's agent had started and reported the
command as failed, although the agent went on running, and by the time of the repeat something in it no longer matched,
for example the folder. The session then lost its place in the list, its title and its settings. A session that ran can
still be removed this way when Farhelm has no record that it did, for example after a reboot right after the launch.
(Plan `checkout-spares-never-block`.)
