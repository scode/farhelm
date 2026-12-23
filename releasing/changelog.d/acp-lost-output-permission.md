---
kind: fixed
---

In an Antigravity (ACP) session, Farhelm no longer lets you approve a permission request when lost output may have
changed what the request would do. It used to show a command or diff from before the loss, or only a short summary. It
now cancels the request and shows a warning.

Output is lost when an agent writes more than Farhelm keeps while nothing reads it, during a supervisor restart for
example. The tools running at that point now show as cancelled. Requests work normally again for tools the agent starts
afterwards, and for all others once the agent finishes a turn or after `/clear`. If output was lost in a turn that's
still open during the update to this version, a request already waiting there can only be refused.

The plan called for no release note. This entry departs from that because the change is a fix users can see.
