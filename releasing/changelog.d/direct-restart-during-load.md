---
kind: fixed
---

Restarting an agent in the Farhelm interface while it was still reloading its conversation no longer loses the earlier
conversation. Farhelm used to keep only what had been reloaded so far, so if the next reload failed too, the rest was
gone from the screen. Warnings about prompts that were never delivered were lost as well. They now show below the restart
line.

This is about Antigravity (Farhelm), called Antigravity (ACP) in v0.47.0, which is experimental. Farhelm reloads a conversation only when the agent can't resume it.
