---
kind: fixed
---

In an Antigravity (ACP) session, Farhelm no longer lets you approve an edit whose diff the agent sent in a form Farhelm
can't read. It used to show the unreadable part as empty text or a new file. It now cancels the request and shows a
warning.

This only happens when an agent sends malformed data. The tool's drawer now leaves such a diff out as well. The plan
called for no release note. This entry departs from that because the change is a fix users can see.
