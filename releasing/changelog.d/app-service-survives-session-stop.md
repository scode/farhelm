---
kind: fixed
---

On a Mac, stopping or deleting a session no longer takes down Farhelm's background service when the Farhelm app was
opened from inside that session.

This happened when the app's program was started from a session, for example by an agent that had just updated or built
it, and that app then started the service. The service could be stopped, or stay frozen until it was killed by hand, and
until then no session on that Mac could be managed. The programs in the other sessions kept running. The app itself still
ends with the session it was opened from. On Linux the service still ends too.
