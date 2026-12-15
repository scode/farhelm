---
kind: fixed
---

A `/clear` that was still on its way to the agent when the supervisor restarted no longer gives up when some of the
agent's earlier output was lost meanwhile. Before, the session could go on in the old conversation and send waiting
prompts there while the agent started the new one anyway. It needed a supervisor restart at the moment the agent's host
had accepted the request but not yet written it, so it was rare.

This fixes Antigravity (ACP) sessions, which v0.47.0 shipped as experimental, and the bug shipped in v0.47.0. The PR
wrote it as curator context in that feature's fragment; the landing moved it into a fragment of its own because the
v0.47.0 release had already used up that one. (Plan `direct-agent-clear-recovery`.)
