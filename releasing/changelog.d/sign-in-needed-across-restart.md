---
kind: fixed
---

A host whose SSH sign-in you cancelled, let expire, or that failed now stays at **Sign-in needed** when the helm restarts,
instead of being tried again and asking you to sign in at every launch. Pressing **Sign in**, or changing the host's
destination or Tailscale setting, tries it again as before.

Context for curation: hosts already waiting at **Sign-in needed** when the upgrade is installed are tried once more after
the upgrade, because older releases did not record the wait; from then on it is kept. This changes the helm database
schema.
