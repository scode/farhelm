---
kind: changed
---

A message you send to Claude (Farhelm) while it works now reaches Claude within moments, even during a long command or a subagent, and Claude takes it into account in the same turn. Before, it waited until the whole turn ended. Ctrl+Enter or the Queue button saves a message for the next turn instead, as in Codex (Farhelm).

If Claude is waiting for a command or a subagent when you send the message, that work moves to the background and Claude gets its result later. Claude Code stops a command that is still running after 30 minutes in the background. A few things can't move, such as file edits and MCP tools. Then Claude reads the message when they finish.

Once Claude has a message you can't take it back. Escape stops the turn, and Claude goes on with the messages it hadn't read yet. This needs a session started or restarted after the update. Sessions that were already running keep holding messages until the turn ends.
