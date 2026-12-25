---
kind: fixed
---

When you choose Save while closing Settings and then discard one of the unsaved changes before its turn, Settings now
skips it, saves the others and closes. Before, a discarded checkout setting or Tensorlake API key made it stop there, without saving the rest
or saying why.

Context for curation: only changes that have not been sent yet can still be discarded.
(Plan `settings-pages-keep-edits`.)
