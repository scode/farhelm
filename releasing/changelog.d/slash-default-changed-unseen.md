---
kind: fixed
---

Enter and Tab in an Antigravity (ACP) session's slash-command menu no longer run or complete a default command the agent
swapped in just before you pressed the key. If the agent changed its commands (or a model or effort's current choice) so
that the default is no longer the row you saw highlighted, the key keeps your draft and attached files and says the
command is no longer shown, asking you to choose again. If the agent then puts the first command back, or withdraws
every matching command, right away, Enter sends nothing until the screen has caught up. The race needs an agent that
changes its command list while the menu is open, and the key pressed before the screen updates. Tab also no longer
completes a default you have scrolled out of view, such as `/clear`, which a quick Enter then ran; it scrolls the menu
back to it instead.

This fixes Antigravity (ACP) sessions, which v0.47.0 shipped as experimental, and the bug shipped in v0.47.0. The PR
wrote it into the fragment for the scrolled-off default fix, which v0.47.0 had already used up, so the landing moved it
into a fragment of its own. (Plan `direct-agent-slash-menu-origin`.)
