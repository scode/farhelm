---
kind: fixed
---

The mouse wheel scrolls a terminal that has lost its connection, also when the program in it was using the mouse.
Before, you could not scroll back through the output with the wheel until the terminal was connected again.
A full-screen program's screen still has no history to scroll.

Two more wheel fixes concern Linux only, where no desktop app is released yet. One click of an ordinary mouse wheel
moved the terminal's history three times too far. Under X11, a touchpad or a high-resolution wheel sent a full-screen
program one scroll step for every tiny movement; now it sends one for each whole line.
