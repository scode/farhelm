---
kind: fixed
---

The Mac app no longer refuses to open when its background service is slow to start, for example while it tidies up after
an update. It keeps checking until the service answers or its time runs out.

One failed check used to end the launch, although the service was fine and answered a moment later.
