---
kind: fixed
---

If you rename the destination folder during a configuration export and the export fails, Farhelm now tries to empty the hidden file left in the renamed folder. Quitting after the rename but before cleanup finishes can still leave a copy that includes any credentials you chose to export.
