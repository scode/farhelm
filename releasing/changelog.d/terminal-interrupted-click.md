---
kind: fixed
---

Pressing or releasing another mouse button while holding the left one now cancels a click on a terminal link. Before,
the first press kept waiting, and a later release on the same spot could open the link with its destination no longer
shown. On a Mac, pressing Control in the middle of a click was enough to leave it waiting.

This also changes text selection in terminals. Pressing another button while dragging over text now stops the selection
without copying it, where it used to carry on and copy. On a Mac, so does holding
Control when you let go. Text already selected by a double-click, triple-click or Shift-click is still copied, also when
you switch terminal tabs before letting go. (Plan `terminal-non-left-outside-press-cancel`.) The plan expected no release
note; this entry is here because it changes what users see.
