---
kind: fixed
---

In Trash, the "Delete all" question for all hosts now closes by itself once everything it asked about is already gone,
for example because you emptied the trash in another window. Before, it stayed open, kept each checkout's own Delete
button unavailable, and the first attempt to close Trash only closed the question.

Context for curation: the question stays open while a host it names is being read again, can't be read or isn't connected,
and while anything it named is still listed. Each host's own question already closed by itself once that host's trash was
empty. (Plan `tests-gui-hosts-and-settings`.)
