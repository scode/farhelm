---
kind: fixed
---

In a direct agent session, a prompt you get back from the history with Up, or one Farhelm puts back in the editor after
a lost connection, now shows the agent command at its start exactly as the slash-command menu and Tab write it. Before,
a command whose name spells out an escape such as `<U+202E>` in plain characters came back looking the same as another
command whose name holds the hidden character itself, so you could not tell which of the two you were about to send.

Sending the recalled prompt again still sends the command it ran while the agent still offers that command; once the
agent withdraws it, the prompt goes out as shown, as before. The trigger needs an agent that advertises two such
look-alike command names; whether any agent does is not known. The bug shipped in v0.47.0. The fix also covers names
that start with a space.
