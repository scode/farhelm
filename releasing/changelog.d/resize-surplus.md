---
kind: fixed
---

A program that repeatedly redrew the terminal as you resized it could grow scrollback without limit. Farhelm now
keeps up to one extra screen at the largest supported size (1,000,000 cells), just as it does when restoring a
session. If resizing pushes more into scrollback, Farhelm drops the oldest rows and shows the usual history limit
notice.
