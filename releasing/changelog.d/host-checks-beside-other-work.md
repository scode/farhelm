---
kind: fixed
---

A host that answers slowly while Farhelm checks, updates or uninstalls it no longer holds up what you do on other hosts.
The same goes for the lists of leftover sandboxes and containers in Settings, and for testing a Tensorlake key. Starting,
restarting and replacing sessions still waits until the host change is finished.

Update all now checks up to four hosts at a time, not one after another. When several of them stop answering partway
through their check, the last hosts can time out without having been checked. Press Update all again then.
