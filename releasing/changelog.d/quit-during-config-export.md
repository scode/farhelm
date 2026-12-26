---
kind: fixed
---

Quitting Farhelm during a configuration export, import or import check now removes temporary copies that can hold
saved credentials in the clear. These include the partial export in the folder you chose and working copies in
Farhelm's data folder.

A crash or a force-quit can still leave a copy behind.
