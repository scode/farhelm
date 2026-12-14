---
kind: fixed
---

A terminal tab whose close had to end an unresponsive terminal host by force, but could not confirm that leftover
processes were cleaned up, no longer stays in the tab strip as if it were still open. It also no longer makes Stop
or Delete refuse because of it. Farhelm still reports the incomplete cleanup and retries it in the background, as before.

The case is rare: the host must fail to shut down when asked, and the cleanup sweep after the forced end must also
fail. Until the retry succeeded, which could take up to a minute between tries, the dead tab showed as live.
