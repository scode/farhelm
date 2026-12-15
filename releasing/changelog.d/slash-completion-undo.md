---
kind: fixed
---

In a direct agent session, Undo in the prompt editor now works after Tab completes a slash command: it takes the
completion back, and the edits from before it stay reachable. Before, Tab completion cleared the editor's undo history,
so Undo did nothing afterwards, even when Tab had left the text as it was.
