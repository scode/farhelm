---
kind: fixed
---

In an Antigravity (ACP) session, Farhelm no longer asks you to approve a tool call after the agent has sent details of
it that Farhelm can't read. It used to ignore the whole message, so the permission request could show an older command
than the one you were approving. It now cancels the request and shows a warning.

This only happens when an agent sends malformed data, such as a negative line number. The tool's
drawer now also shows the details that could be read, where before it was empty or didn't update.

The plan called for no release note. This entry departs from that because the change is a user-visible fix.
