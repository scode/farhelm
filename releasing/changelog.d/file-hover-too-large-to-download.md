---
kind: added
---

Hovering the path of a file over 100 MB, in a terminal or an agent's reply, now shows the file's host, full path and
size, with the size in red and "too large to download (100 MB limit)". Such a path used to show nothing at all, as if
the file did not exist.

Context for curation: the path is not underlined and the pointer does not turn into a hand, and a click on it does
nothing, with any modifier; files that can be downloaded keep their card and clicks as before. Missing files,
directories and other paths that cannot be downloaded still show nothing. The plan's release note combines this with
the cut-path fix from the same plan (`cut-path-false-joins.md`).
