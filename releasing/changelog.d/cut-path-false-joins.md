---
kind: fixed
---

A file path printed on a line of its own in a terminal now stays clickable when the line above it ends in a sentence or
a label, or the line below it is another `~/` path or a drawn divider. Farhelm used to treat such neighboring lines as
one path cut across two lines, so neither half did anything when hovered or clicked.

Context for curation: the join of a path a program really did cut across two lines still works. One narrow case changes
with it: a path cut immediately after a `.`, another sentence mark or a colon (for example `demo.` at the end of one
line and `mp4` on the next) is no longer joined, since such a line reads as finished. The plan's release note combines
this with the hover disclosure for files over 100 MB from the same plan.
