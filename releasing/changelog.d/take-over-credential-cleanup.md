---
kind: fixed
---

When you take a host over from another Farhelm, the credentials that one left there are now cleaned up even if Farhelm
quits or crashes right after you confirm. On this machine's own host, Farhelm tries again at each connection until both
credential files are gone.

If a take-over fails, rerunning sandbox setup leaves Codex's API credentials intact. The next full connection updates
or removes both Claude's and Codex's credentials to match the recipe.

If Farhelm can't save its local cleanup note, Hosts explains why this take-over attempt stopped. Retry uses your
confirmation unless Farhelm restarts or you change the host's connection settings.
