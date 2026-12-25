---
kind: fixed
---

In Trash, "Delete all" for one host or for all hosts now leaves out checkouts that are already being removed. Its question
counts only what it will delete, and the button is unavailable when nothing else is in the trash. Before, it asked about
those checkouts too and sent them to be deleted again, and one that finished before you confirmed was then reported as a
checkout that could not be deleted.

Context for curation: a checkout whose removal failed is not being removed, so "Delete all" still takes it. The counts and
sizes that Trash shows outside the question still include checkouts being removed. A host's question also closes by itself
once everything it named is gone, even when other checkouts are still listed. (Plan `trash-counts-and-warnings`.)
