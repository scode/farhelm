---
kind: fixed
---

Deleting a session of a directly integrated agent no longer fails for good when its agent host is stopped or stuck.
Farhelm now ends a host that no longer answers the way it ends a stuck terminal host: it checks that the process is
still that session's host and then signals it. Delete also waits until a host has really exited before it removes the
session. An earlier run's host that does not answer is ended only by a Delete that ends everything unconditionally;
any other Delete still refuses while it does not answer, because Farhelm cannot tell whether that agent is still
running. A host that answers with a tag Farhelm cannot read is still never touched.
