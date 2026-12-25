---
kind: fixed
---

When closing a terminal tab fails and the tab disappears anyway, or you switch to another session before you could read
why, a notice at the top of the window now says what went wrong. It stays until you dismiss it.

This mostly happens when the tab's shell has ended but Farhelm could not confirm that everything the shell started
stopped as well. The tab went away without a word. Farhelm keeps trying to clean up by itself, as before. Closing a tab
that was already gone shows no notice.
