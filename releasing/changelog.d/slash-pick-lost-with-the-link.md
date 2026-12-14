---
kind: fixed
---

In a direct agent session, an agent's `/clear` you picked in the slash-command menu with the arrow keys is no longer
replaced by Farhelm's `/clear` when the host's connection drops and comes back. Before, the menu closing under the
unavailable-host card counted as if you had dismissed it, so Enter afterwards ran Farhelm's `/clear` and discarded the
prompts waiting behind it.

Enter now says the command is no longer shown and asks you to choose again, keeping your draft, attached files and
waiting prompts. Any edit to the draft counts as choosing again. Escape still dismisses the menu as before. The same
holds after switching to another session and back. This needs an agent that advertises a command whose name starts
with `clear`; whether any current agent does is not known.
