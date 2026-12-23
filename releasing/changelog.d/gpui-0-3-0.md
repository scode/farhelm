---
kind: changed
---

Scrolling with the mouse wheel or trackpad past the end of a multi-line text box now scrolls the page behind it.

This comes from moving the desktop app to the first standalone release of GPUI, the library that draws its interface.
Other small differences: several lines pasted into a one-line field are joined with spaces and tabs are dropped,
Cmd+Enter no longer adds a line in a multi-line text box, and a text field no longer has anything to undo after a save
the app refused. These were read from the library's source and tested on Linux; the
Mac was not checked separately when this was written.
