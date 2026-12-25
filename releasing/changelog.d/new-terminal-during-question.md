---
kind: fixed
---

New terminal no longer cancels a Replace you are about to confirm. While Farhelm asks whether the replacement may start
in YOLO mode, New terminal and its shortcut are unavailable for that session.

Before, opening a tab while the question was open could make the confirmed Replace do nothing, without a word. If a
confirmed Replace still finds the session busy, the session now says that it was not started. New terminal is also
unavailable while the session's sandbox or container is being suspended, resumed or deleted.
