---
kind: fixed
---

A model typed in the session launcher is now used when you press Launch or leave the field. Before, only Enter applied
it, and pressing Launch started the session on the model chosen earlier.

If the typed model can't be used, the text stays with the reason under it, and Launch is refused until that is settled.
The same goes for Clone, Replace with and Restart with; Restart with already refused in some of these cases. Escape
still discards the text. Switching to another app and back no longer does: the text, its reason and the open list stay
as they were.
