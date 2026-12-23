---
kind: fixed
---

An Antigravity (ACP) session can be deleted again when its agent had ended and Farhelm can no longer use what is left of
it, for example after a newer Farhelm ran on that machine. The app kept showing such a session as ended, and Delete failed
every time and told you to try again. It now asks whether to end an agent that may still be running, then deletes the
session.

The plan called for no release note; this fragment is here because a `fix` PR needs one. It took a direct agent whose
exit was recorded and whose agent host the supervisor then refused for good: a checkpoint written by a newer Farhelm, a
corrupt one, or another launch's host at the same address. Replace on such a session started the replacement and then
failed to delete the original, and an Uninstall of that machine counted the agent as ended. The app now shows no
status for such a session, and its Delete and Replace questions say the status is unknown.
