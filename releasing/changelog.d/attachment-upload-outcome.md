---
kind: fixed
---

A failed upload now says the file was not uploaded when Farhelm knows that, for example when the host's disk is full,
the transfer stalled or the connection was lost before the last step. Even when a host refuses a large file before
the upload starts or partway through, the app now shows the host's reason without waiting for the host to read
more of the file.

When the host may already have stored the file, the app still says it couldn't confirm whether the file uploaded.
For failures on the host at the last step, such as a full disk, both the app and the host need this version.
