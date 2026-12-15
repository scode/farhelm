---
kind: fixed
---

In a direct agent session, a prompt you get back from the history with Up, or one Farhelm puts back in the editor after
a lost connection, now shows every invisible or direction-changing character in the agent command name at its start as
a visible escape, including in the words after a space. Before, only the first word was escaped, so such a character
later in an agent command's name came back hidden and could make the editor show the text in a misleading order.

What you wrote after the command, emoji and right-to-left text included, comes back and is sent again exactly as it was,
for the prompts you sent recently (the last 64 per session). For older prompts, such as ones sent before the app was
restarted or lost its connection to the helm, Farhelm cannot always tell where the command name ends; it then shows
every such character on the start of the prompt's first line as an escape, including ones you typed, such as the joiner
inside an emoji like 👩‍💻, and sending the prompt again sends it as shown. The trigger for the original bug needs an
agent that advertises a command name with a space and such a character; whether any agent does is not known. The bug
shipped in v0.47.0.
