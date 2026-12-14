---
kind: fixed
---

In a direct agent session, a click on a slash-command menu row no longer runs the command if the menu closed or the
draft changed while the mouse button was held. Before, pressing on Farhelm's `/clear`, pressing Undo to get back the
draft the `/` had replaced, and releasing could still run `/clear`, discarding the waiting prompts and clearing the
draft Undo had just brought back.

Now closing the menu (Escape, say) or editing the draft (Undo included) between pressing and releasing cancels the
click, even an edit you undo before you let go.

How often the original sequence happened in practice is not known.
