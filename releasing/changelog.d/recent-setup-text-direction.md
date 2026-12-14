---
kind: fixed
---

In the session launcher, a recent setup whose model, custom effort, permission flags or wrapper contain right-to-left
text no longer reorders the words around them, such as "Model:" or "Permissions:". The same holds for the model and
effort on a session's card in the session list.

Context for curation: such values were always shown with hidden characters made visible, so nothing could be disguised;
only the order of the surrounding words could come out scrambled. Probably too small to list on its own. The same fix
covers a saved Cursor launch's line in Clone and Replace with, which has not shipped yet (`retire-cursor.md`), so the
entry leaves it out.
