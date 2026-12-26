---
kind: fixed
---

Checking for updates in the Mac app while another Farhelm install is running no longer delays the app's own update
checks. Before, if the app was already trying again every minute, your check made it wait a full day.

Only release candidates lost the minute retries when the clock moved backwards. The previous stable release already
handled that case.
