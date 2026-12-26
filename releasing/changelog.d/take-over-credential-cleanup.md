---
kind: fixed
---

When you take a host over from another Farhelm, the credentials that one left there are now cleaned up even if Farhelm
quits or crashes right after you confirm. On this machine's own host, Farhelm tries again at each connection until both
credential files are gone.

Context: Farhelm now notes the cleanup before it takes the host over, and does not take it over if it cannot save that
note. The confirmation is kept, so the next attempt goes ahead without asking again.

If a take-over fails, rerunning sandbox setup leaves Codex's API credentials intact. The next full connection updates
or removes both Claude's and Codex's credentials to match the recipe.
