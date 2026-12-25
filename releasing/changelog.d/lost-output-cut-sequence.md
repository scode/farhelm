---
kind: fixed
---

When a terminal loses output because there was too much of it, the text after the lost part now always shows. Before, if
the loss cut a control sequence in half, such as one setting the window title, the terminal could stay without new text
until the program happened to send something that ended it.

If the lost part ends inside such a sequence, the rest of the sequence can show as stray text.
