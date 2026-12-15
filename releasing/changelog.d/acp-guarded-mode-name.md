---
kind: fixed
---

A Guarded session no longer treats an agent mode as its asking mode when the mode's ID is one Guarded uses (`auto` or
`default`) but its name reads like a mode that skips approvals (YOLO, bypass, skip, dangerous). Guarded no longer
switches to such a mode, and if the agent switches into it during a Guarded launch or `/clear` setup, the run fails as
it does for any other mode that does not ask, instead of still sending the prompts held for the clear. No agent is known
to offer such a mode, so this is a safety tightening rather than a fix anyone will have noticed.

This fixes Antigravity (ACP) sessions, which v0.47.0 shipped as experimental, and the bug shipped in v0.47.0. The PR
wrote it as curator context in that feature's fragment; the landing moved it into a fragment of its own because the
v0.47.0 release had already used up that one. (Plan `direct-agent-clear-recovery`.)
