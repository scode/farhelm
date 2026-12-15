---
kind: fixed
---

Enter in an Antigravity (ACP) session's slash-command menu no longer runs a default command the agent swapped in just
before you pressed it. If the agent changed its commands (or a model or effort's current choice) so that the default is
no longer the row you saw highlighted, Enter keeps your draft and attached files and says the command is no longer
shown, asking you to choose again. The race needs an agent that changes its command list while the menu is open, and
Enter pressed before the screen updates.

This fixes Antigravity (ACP) sessions, which v0.47.0 shipped as experimental, and the bug shipped in v0.47.0. The PR
wrote it into the fragment for the scrolled-off default fix, which v0.47.0 had already used up, so the landing moved it
into a fragment of its own. (Plan `direct-agent-slash-menu-origin`.)
