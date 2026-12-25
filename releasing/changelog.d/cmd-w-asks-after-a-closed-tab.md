---
kind: changed
---

On a Mac, Cmd+W pressed right after the terminal tab you were looking at closes now asks before it deletes the session, even with "Skip session confirmations" on. Any other key press or click ends this, and Cmd+W then follows your setting again.

Context, not part of the entry: Cmd+W closes the shown tab, and deletes the session when the main terminal is shown. After typing `exit`, or a second quick Cmd+W, a press meant for the tab could delete the whole session with no question. It doesn't matter how the tab closed. If another tab takes its place, Cmd+W closes that one as before.
