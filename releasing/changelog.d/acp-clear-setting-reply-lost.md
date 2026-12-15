---
kind: fixed
---

When some of the agent's output is lost while a `/model`, `/effort` or mode change waits for the agent's answer,
`/clear` no longer stays refused for the rest of the session. Before, the lost answer left the change waiting for good,
and every later `/clear` was refused as "the agent has not answered earlier changes yet" (while still discarding the
queued prompts) until a Restart. Now the change is given up with a warning naming it and saying whether the agent made
it is unknown, and a later `/clear` goes ahead; the session's status line keeps showing what the agent last reported,
except that a switch to a mode that does not ask (a bypass mode) is shown as made, to be safe, and the session's shield
shows YOLO for the rest of the run even if the agent in fact refused the switch.

This fixes Antigravity (ACP) sessions, which v0.47.0 shipped as experimental, and the bug shipped in v0.47.0. The PR
wrote it as curator context in that feature's fragment; the landing moved it into a fragment of its own because the
v0.47.0 release had already used up that one. (Plan `direct-agent-clear-recovery`.)
