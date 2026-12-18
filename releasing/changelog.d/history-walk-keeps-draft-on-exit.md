---
kind: fixed
---

In a direct agent session, a prompt you were writing is no longer lost when you press Up to look through your earlier
prompts and then send one, run a recalled `/clear`, `/model` or `/effort`, clear the recalled one with Ctrl+C, or start
editing it. Your unsent prompt now goes into the history, so Up brings it back, as it already did for a prompt you
cleared with Ctrl+C.

Files attached to the unsent prompt are not kept in the history, which holds text only: a recalled prompt you send
takes them with it, as before. The history entry lasts exactly as long as one made by Ctrl+C. Down, stepping back out of
the history, still puts your prompt back in the box as before.
