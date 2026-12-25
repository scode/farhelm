---
kind: fixed
---

When setting up a Tensorlake sandbox failed or was interrupted before Farhelm was installed there, Hosts now still offers
to try the setup again after you close and reopen the app. Before, it only offered an Update that could never work. If
the sandbox was suspended in the meantime, Hosts now shows that and offers Resume, and then the setup again.

Launching on such a suspended sandbox stays refused, so charges start only when you resume it. One gap: if a first setup
failed for another reason and Tensorlake suspends the sandbox later, while the app stays open, Hosts does not notice that
by itself.

A container whose launch never finished loses that Update too. It gets no setup rerun, because containers have none.
