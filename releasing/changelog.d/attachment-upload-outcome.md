---
kind: fixed
---

A failed upload now says the file was not uploaded when Farhelm knows that, for example when the host's disk is full,
the transfer stalled or the connection was lost before the last step. Before, these failures said that Farhelm couldn't
confirm whether the file had uploaded.

A failure during the last step, when the host may already have stored the file, still says that. For failures on the
host at that step, such as a full disk, both the app and the host need this version. With a large file that fails
partway, the app can still miss the answer and say it couldn't confirm.
