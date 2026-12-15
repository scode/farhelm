---
kind: fixed
---

When the supervisor picks a running Antigravity (ACP) session back up after a restart, it now also refuses saved session
state whose parts contradict each other (a turn open while the session was still starting, the launch prompt queued
inside a `/clear`'s setup, and similar), treating it like any other unreadable saved state. Before, such state was
accepted and the agent's next reply could crash recovery in debug builds or replace the open turn in release builds. No
Farhelm build writes such state, so a session saved by a real build is never refused by this; it only matters for
corrupted or hand-edited state.

This fixes Antigravity (ACP) sessions, which v0.47.0 shipped as experimental, and the bug shipped in v0.47.0. The PR
wrote it as curator context in that feature's fragment; the landing moved it into a fragment of its own because the
v0.47.0 release had already used up that one. (Plan `direct-agent-clear-recovery`.)
