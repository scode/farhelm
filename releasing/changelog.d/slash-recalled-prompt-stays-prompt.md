---
kind: fixed
---

In a direct agent session, a prompt you get back from the history with Up, or one Farhelm puts back in the editor after
a lost connection, now goes to the agent again on Enter, even when its text is exactly `/clear`. Before, if the agent
offers its own `/clear` command and you had sent that, Enter on the recalled or put-back text ran Farhelm's `/clear`
instead, discarding the prompts waiting behind it.

The prompt stays the agent's until you edit the command name at its start. Typing `/clear` yourself still runs
Farhelm's `/clear`, including a `/clear` you typed, cleared with Ctrl+C and recalled. This needs an agent that
advertises a command named `clear`; whether any current agent does is not known.
