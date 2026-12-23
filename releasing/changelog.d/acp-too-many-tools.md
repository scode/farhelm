---
kind: fixed
---

In an Antigravity (Farhelm) session, Farhelm no longer lets you approve a permission request about a tool it has lost track
of because more than 256 tools were running at once. The request could show only a short title, without the command or
diff the tool had reported earlier. Farhelm now cancels it and shows a warning.

Requests about the tools it still tracks work normally, as do requests about tools the agent starts afterwards. Requests
about any other tool are cancelled too, until the agent finishes a turn or you use `/clear`.

A tool Farhelm loses track of while `/clear` is still running is not covered.

The bug shipped in v0.47.0 with the experimental Antigravity (Farhelm) sessions, called Antigravity (ACP) then. It takes more than 256 tools running at the
same time. `acp-lost-output-permission.md` and `acp-overlong-tool-call.md` are the same protection for other causes, so
the three could be one entry. The plan called for no release note. This entry departs from that because the change is a
fix users can see.
