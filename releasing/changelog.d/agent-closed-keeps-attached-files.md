---
kind: fixed
---

In an Antigravity (ACP) session, files attached to your prompt now stay in view, and removable, after the agent ends,
fails to start or loses its connection to Farhelm. Before, a file you dropped while the agent was starting could finish
uploading after the start failed and be added to your unsent prompt with nothing on screen to show it, and files already
attached disappeared from view with the prompt box.

The bug shipped in v0.47.0. New files dropped or pasted after the agent stopped taking prompts are still refused, as
before, with the reason.
