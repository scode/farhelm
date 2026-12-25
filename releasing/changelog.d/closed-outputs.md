---
kind: fixed
---

A `farhelm` command that an agent runs no longer fails while it waits for your approval when nothing reads its error output. You could approve a request that the agent had already been told failed, and it might then ask for it again. `farhelm licenses` also ends without a crash message when you quit the pager early, and when the connection to a remote host breaks, the error recorded for the host now names the operating system's reason.
