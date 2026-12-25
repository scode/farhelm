---
kind: fixed
---

"Start guarded session instead" no longer starts a new checkout in a folder you haven't seen. If another session takes
the folder shown while the question is open, Farhelm now says that the folder changed and asks you to launch again, as
the YOLO answers already did.

If the host is asleep and the launcher says that the folder is picked when the host is ready, the answer still wakes the
host and uses the folder picked then.
