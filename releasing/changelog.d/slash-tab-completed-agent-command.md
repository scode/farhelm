---
kind: fixed
---

In a direct agent session, completing one of the agent's own slash commands with Tab and pressing Enter now sends that
command to the agent, the same as clicking it in the menu. Before, an agent command whose name Farhelm reads as one of
its own (an agent's `clear` with a trailing space, say) could run Farhelm's `/clear` instead, starting a new
conversation and discarding the prompts waiting to be sent.

The completed command stays the agent's until you edit its name, so typing arguments after it is fine, and it survives
switching to another session and back. Two exceptions: when the draft could be read as Farhelm's `/clear` and the
menu is still open but has no room to show itself, Enter asks you to choose again, and typing a space or a value after
an agent command named `model` or `effort` turns the draft into a choice from Farhelm's own model or effort menu. If
the agent stops offering the command before you press Enter and the draft would otherwise run Farhelm's `/clear`,
Farhelm asks you to choose again instead. One visible change beside the fix: after Tab-completing the agent's own
`/clear` and closing the menu with Escape, Enter now sends the agent's command rather than Farhelm's. The trigger needs
an agent that advertises such a command name; whether any agent does is not known.
