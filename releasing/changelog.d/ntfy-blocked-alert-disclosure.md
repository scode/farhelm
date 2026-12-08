---
kind: fixed
---

The ntfy alerts note in Settings → Notifications now says that a blocked alert also sends the agent's own reason for
being blocked, which may include file paths, commands or anything else it wrote. It used to say that alerts carry
only the session's title and host.

Nothing about what is sent changed: blocked alerts have carried the agent's reason since they were added. The
documentation's security and session-list pages say the same now.
