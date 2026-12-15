---
kind: added
---

In a direct agent session, the slash-command menu now shows where each command comes from. Farhelm's own commands are
listed first under a "Farhelm" heading, and the commands the agent advertises follow under a heading with the agent's
name. Every command row starts with Farhelm's mark or the agent's mark and carries a small label naming its origin that
stays visible however long the description is, and screen readers hear the origin before the command. When the agent
advertises a command with the same name as one of Farhelm's, such as `/clear`, Farhelm's is listed first and is what
typing `/clear` and pressing Enter runs; the agent's command runs only when you pick it, complete it with Tab or recall
it.

The agent is named by its product name, so Antigravity appears as "Antigravity (ACP)". The choices listed under `/model`
and `/effort` carry no origin label, since they are always Farhelm's.
