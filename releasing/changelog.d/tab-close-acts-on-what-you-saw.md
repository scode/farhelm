---
kind: fixed
---

Closing a terminal tab now goes by what was on screen when you pressed. If **Skip session confirmations** changed (in
another window, say) a moment before your click on a tab's × or your close shortcut, the tab asks or closes the way the
screen you were looking at said it would. And on a Mac, Cmd+W pressed just as a session became unavailable, while its
shell tab was still on screen, now does nothing instead of deleting the whole session from under a card you had not seen
yet.

Context for curation: both are one-frame races, so few people will have hit them. Once the unavailable card is on
screen, Cmd+W deletes the session as before.
