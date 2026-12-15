---
kind: fixed
---

Right after a `/clear` opens a new conversation, the session no longer briefly goes back to recording the conversation
the clear left as the one Restart resumes. Two status updates for the session could land in the wrong order, and a save
in that moment wrote the old conversation back; until the next update corrected it, a Restart could be refused with a
request to try again. The window is short and needs two updates racing each other.

This fixes Antigravity (ACP) sessions, which v0.47.0 shipped as experimental, and the bug shipped in v0.47.0. The PR
wrote it as curator context in that feature's fragment; the landing moved it into a fragment of its own because the
v0.47.0 release had already used up that one. (Plan `direct-agent-clear-recovery`.)
