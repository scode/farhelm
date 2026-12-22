---
kind: fixed
---

In a direct agent session, holding the mouse button down on a slash command and letting go just after switching tabs or sessions no longer runs that command. Before, this could clear the conversation you had just left.

The window was very short: the button had to be released before the app drew its next frame. A session dimmed because its host is unavailable already ignored such a click, except when the host came back within that same frame.
