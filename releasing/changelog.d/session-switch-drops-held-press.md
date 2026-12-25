---
kind: fixed
---

Switching to another session while holding the mouse button on a link in a terminal tab now drops the press. Before, in
a session of a directly integrated agent that still had a prompt on its way, coming back and letting go could open the
link, although you had dragged away from it. A text selection you had not finished could also replace what you had copied
since. Downloads and saves that had already started still finish.

Context: found by code review and not reported by a user. Switching tabs within a session already behaved this way.
(Plan `menus-act-on-what-you-chose`.)
