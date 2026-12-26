---
kind: fixed
---

The quick switcher now finds sessions by their folder as it is shown, so typing `~/src` lists the sessions below
`~/src`. Before, only the full path matched.

Context, not a separate entry: two smaller fixes ride along. The switcher's hint and the words in its empty field no
longer say that typing a new name starts a session: Enter on a name that matches nothing opens the session launcher with
that name. And the template list keeps the template you chose when templates can't be loaded for a moment.
