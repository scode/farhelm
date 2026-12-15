---
kind: fixed
---

In an Antigravity (ACP) session, unfinished input-method text left in the prompt box (when you moved away from it, or
the agent ended or lost its connection mid-composition) no longer blocks the Delete, Rename and terminal-tab shortcuts.
On a Mac, Edit > Copy now copies the reply lines you selected even when the prompt box is not focused or is gone, and
text left selected in a prompt box that is gone or not focused no longer blocks copying them. Escape in an empty prompt
box with nothing to take back or stop now closes a tooltip or puts away focus help, as it does elsewhere.

The bugs shipped in v0.47.0. Three fixes in one entry, all about keys in the agent's prompt box; the curator may split
or trim them. Cmd+C already copied selected reply lines from outside the prompt box before this change; only the Edit
menu's Copy item was disabled there.
