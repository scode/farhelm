---
kind: fixed
---

When attaching, copying or saving a file fails because of the app's own connection, the message now says why, such as
"Connection refused", instead of showing an internal web address. An export that can't be written, because the disk is
full for example, now says that the file couldn't be saved. Before, it said that the file couldn't be read.

The new words also apply to exporting and importing your configuration.

If copying a file's contents stops partway through, Farhelm now says it couldn't read the whole file and the host
may have disconnected. It used to blame the connection to the helm.
