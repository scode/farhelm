---
kind: fixed
---

When renaming a template stops partway, for example because the quick-launch mark or number key could not be moved,
pressing Save again now finishes the rename. Before, Farhelm refused the new name as already taken, although the rename
itself had just saved it.

A number key left over from an earlier template with the new name no longer makes the rename fail; the key is freed.
Finishing a stopped rename works only while the editor that started it stays open: a rename left half done earlier still
has to be cleaned up by hand.
