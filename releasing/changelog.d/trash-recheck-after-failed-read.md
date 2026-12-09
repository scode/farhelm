---
kind: fixed
---

In the desktop app, the Trash button now stops showing that a host is freeing disk space once that host has finished,
even when one of the checks on it failed along the way.

Context for curation: before, a single failed check (a network blip, say) stopped the checks on that host until
something else changed its trash, the host reconnected or Trash was opened, so the button could keep showing removal
long after the space was freed. Now the checks go on every few seconds; a host that keeps timing out is checked about
every 23 seconds, since each check waits up to 20 seconds for an answer.
