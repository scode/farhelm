---
kind: fixed
---

Switching terminal tabs with the keyboard while holding the mouse button on a link now cancels the click. Before, coming
back to the tab and releasing the button on the link could open it, download its file or open its tunnel with no
destination shown, even if you had dragged away in the meantime.

An unfinished text selection is cancelled too, and its highlight goes. Text you had already finished selecting stays
selected. (Plan `terminal-tab-switch-link-press`.) The plan expected no release note; this entry is here because it
changes what users see.
