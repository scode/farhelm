---
kind: fixed
---

Pasting text into a terminal now leaves out control characters hidden in it, such as Ctrl+C. Text copied from a web page could use one to make a shell run the pasted lines without waiting for you to press Enter.

Context, not a separate entry: tabs, line breaks and all visible text paste as before. Pressing Ctrl+C still interrupts, and Paste via File Upload still uploads the text exactly as it was copied. Escape was already left out of pastes. A remote host leaves the others out only once it has been updated. The shell behavior is known from reports about other terminals; it was not reproduced in Farhelm.
