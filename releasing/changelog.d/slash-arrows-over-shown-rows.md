---
kind: fixed
---

In a direct agent session, the arrow keys in the slash-command menu now move over the commands you were shown. Before,
if the agent removed the command below your highlight just as you pressed Down, the highlight skipped past it to the
next command, or, when it was the last one, wrapped around to Farhelm's `/clear`, which you never saw highlighted. An
Enter pressed right after then ran `/clear` and discarded the prompts waiting behind it.

Now Down lands on the command that was there, and since it is gone, Enter runs nothing: it keeps your draft, attached
files and waiting prompts and asks you to choose again. The same happens when the agent removes the command you just
moved to before the screen has shown it highlighted. A command the agent adds is likewise not stepped onto until the
menu has shown it. The race needs an agent that changes its command list while you are in the menu, and the keys
pressed before the screen updates; how often that happens is not known.

A command that was highlighted on screen and then removed by the agent still behaves as before: Enter reads what you
typed, unless that would run a `/clear` in the removed command's place.
