---
kind: fixed
---

A web address or file path followed directly by a Chinese or Japanese full stop, comma or closing bracket now ends before
that mark, in terminals and in the Farhelm interface. Before, the mark and the text after it became part of the link, so
an address opened a wrong page and a file could not be clicked.

A web address or file name that itself contains one of these marks is now cut there. A file path directly after a
full-width opening bracket, as in `（src/main.rs）`, still can't be clicked.
