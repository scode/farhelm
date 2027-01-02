---
kind: fixed
---

When you send several messages while an agent is busy, Claude (Farhelm), Codex (Farhelm) and Antigravity (Farhelm) now get all of them at once when the next turn starts. Before, each took only the oldest and left the rest for later turns, so the agent acted on the first message without having seen the others.

The same goes for messages sent while an agent starts or while `/clear` opens a new conversation. In Claude (Farhelm), messages another agent sent still go in a separate turn from yours. Remote hosts have to be updated to match the desktop app.
