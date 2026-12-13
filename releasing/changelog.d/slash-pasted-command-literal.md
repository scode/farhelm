---
kind: fixed
---

In a direct agent session, a slash prompt you type or paste is now sent exactly as written. Before, text that spelled
one of the agent's commands the way Farhelm shows it, with an invisible or direction-changing character written out as
a visible escape, could be sent with that escape turned back into the hidden character, even in a pasted multi-line
prompt you never picked from the menu.

Farhelm still sends an agent command's real name when you pick it from the menu with Tab, or recall or get back a
prompt that ran it, as long as the name is unchanged and the agent still offers the command. A Farhelm choice such as a
`/model` value is still matched by its shown spelling, since choosing one sends no text to the agent. The trigger needs
an agent that advertises a command name with such characters; whether any agent does is not known.
