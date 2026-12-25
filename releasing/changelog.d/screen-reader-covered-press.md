---
kind: fixed
---

With a screen reader, pressing a control that is behind a dialog, menu or approval card, or scrolled out of view, now
does nothing. Before, the press went to whatever was drawn at that spot, which could be a button in the dialog on top.

Context: the check is in Farhelm's copy of its UI library. It was tested by sending the same requests a screen reader
sends, not with a screen reader. The control isn't scrolled into view; the user has to do that first.
