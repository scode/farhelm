---
kind: fixed
---

In the session launcher's model list, a row you move to with the arrow keys before the models finish loading stays
highlighted when they arrive. Before, the highlight jumped to whichever model took that row's place, and Enter then
chose that model (switching agents when the list showed every agent's models) instead of acting on the "Show every
harness's models" row you picked. If the row you highlighted disappears instead, Enter now chooses nothing and says
under the field that the choice is no longer available.

Caveat for curation: the message appears under the model field while the model list is still open, and was not checked
in a rendered launcher for whether the open list covers it (the field's two older refusal messages sit in the same
place).
