---
kind: fixed
---

Farhelm no longer accepts a checkout folder inside its own hidden trash or ready-checkout folders. Permanently deleting
an old checkout from Trash, or a cleanup of ready checkouts, could delete newer checkouts made there along with it. The
launcher now refuses such a folder and says which settings to change.

This covers `.farhelm-trash`, the older `farhelm-archived-working-copies` and `.farhelm-spares`, at any depth and also
through a symlink. The setting itself can still be saved; the refusal comes when the launcher previews the checkout.
Checkouts that are already in such a folder keep working and get no extra protection.
