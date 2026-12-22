---
kind: fixed
---

In an experimental directly integrated agent session, clicking another session or a shell tab no longer makes Farhelm
forget the command you had picked in the slash-command menu. Before, pressing Enter after coming back could run
Farhelm's own `/clear`, which starts a new conversation, instead of the agent's command you had picked. Farhelm now
asks you to choose again.

Any click outside the menu keeps the pick this way, not only one that switches away. Escape still gives it up. The plan
asked for no release note.
