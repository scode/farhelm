---
kind: fixed
---

When the agent removes the slash command you moved to in an Antigravity (ACP) session and Enter asks you to choose
again, listing the command again no longer lets Enter send it unseen. Enter keeps asking until the screen has shown that
command highlighted again, so a command the menu has not shown back is never sent with your attached files. The race
needs an agent that changes its command list while you are in the menu, and keys pressed before the screen updates.

This fixes Antigravity (ACP) sessions, which v0.47.0 shipped as experimental, and the bug shipped in v0.47.0. The PR
wrote it into the fragment for the arrow-keys-over-shown-rows fix, which v0.47.0 had already used up, so the landing
moved it into a fragment of its own. (Plan `direct-agent-slash-menu-origin`.)
