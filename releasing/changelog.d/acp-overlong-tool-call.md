---
kind: fixed
---

In an Antigravity (ACP) session, Farhelm no longer lets you approve a permission request when a message just before it
was too long to read (over 4 MiB), such as an edit that sends the whole of a large file. The request could show an older
command or diff, or only a short title. Farhelm now cancels it and shows a warning.

After such a message, tools that were already running can be asked about again once the agent sends their full details.
Requests work normally for tools the agent starts afterwards, and for all others once the agent finishes a turn or after
`/clear`. A request that was already waiting is not affected.

A message that long which arrives while `/clear` is still running, or while the session starts, only causes a warning.

The bug shipped in v0.47.0 with the experimental Antigravity (ACP) sessions. `acp-lost-output-permission.md` is the same
protection for output lost in other ways, so the two could be one entry. The plan called for no release note. This entry
departs from that because the change is a fix users can see.
