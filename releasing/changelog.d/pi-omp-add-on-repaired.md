---
kind: fixed
---

If a power loss or crash left the add-on file that Farhelm loads into Pi and OMP empty or cut short, Farhelm refused the
file at every later start on that machine. Pi or OMP then ran without Farhelm's instructions, and **Restart** couldn't
resume its conversations. Farhelm now writes such a file again at the next start.
