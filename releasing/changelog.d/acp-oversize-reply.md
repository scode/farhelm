---
kind: fixed
---

An answer from the agent too large for Farhelm to read (over 4 MiB) no longer leaves the session stuck. If it was the
answer a `/clear` or the session's start waited for, the session used to look idle while every prompt stayed queued and
every later `/clear` was refused; now the clear ends as it does when output is lost, and a start fails saying the
agent's output was lost while it was starting. An oversized update (a whole-file diff of a few MiB, say) that a Restart
replays still only warns, so that Restart is unaffected. No real agent is known to send answers that large.

This fixes Antigravity (ACP) sessions, which v0.47.0 shipped as experimental, and the bug shipped in v0.47.0. The PR
wrote it as curator context in that feature's fragment; the landing moved it into a fragment of its own because the
v0.47.0 release had already used up that one. (Plan `direct-agent-clear-recovery`.) What an oversized update does
to later permission requests is in `acp-overlong-tool-call.md`.
