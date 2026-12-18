---
kind: fixed
---

Cancelling a "Delete all" confirmation in Trash now puts keyboard focus back where it was before you asked. This covers
the confirmation for all hosts and each host's own, and closing one with Close, the header's close or Escape. Before,
focus always jumped to the "Delete all" button that asked, even on a Mac, where clicking that button never focuses it.

Context for curation: the plan this came from (`trash-delete-all-cancel-focus`) recorded "No release note needed" as its
release note, so this probably belongs only in the folded full list. If focus was on the asking button itself (reached
with Tab and pressed with Enter, or clicked on Linux, where a click focuses the button), focus still returns to that
button, as before.
