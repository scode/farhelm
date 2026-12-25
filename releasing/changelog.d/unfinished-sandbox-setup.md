---
kind: fixed
---

When setting up a Tensorlake sandbox failed or was interrupted before Farhelm was installed there, Hosts now still offers
to try the setup again after you close and reopen the app. Before, it only offered an Update that could never work.

A container whose launch never finished loses that Update too. It gets no setup rerun, because containers have none.
