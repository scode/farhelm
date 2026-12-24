---
kind: fixed
---

In an Antigravity (Farhelm) session, Farhelm no longer lets you approve a permission request when it had to ignore a
message just before it. The request could show an older command or diff, or only a short title. Farhelm now cancels it
and shows a warning.

Farhelm has to ignore a message that is too long (over 4 MiB), such as an edit that sends the whole of a large file. The
same goes for a message it can't read, and for one about a tool that doesn't say which tool.

After such a message, tools that were already running can be asked about again once the agent sends their full details.
Requests work normally for tools the agent starts afterwards, and for all others once the agent finishes a turn or after
`/clear`. A request that was already waiting is not affected.

This also covers a message that arrives while `/clear` is running or while the session starts. Old messages replayed on
resume don't count.

The bug shipped in v0.47.0 with the experimental Antigravity (Farhelm) sessions, called Antigravity (ACP) then.
`acp-lost-output-permission.md` is the same protection for output lost in other ways, so the two could be one entry. The
plan called for no release note. This entry departs from that because the change is a fix users can see.
