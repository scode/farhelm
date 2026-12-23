---
kind: fixed
---

If an agent in the chat view failed to start and Farhelm could not reach it afterwards, Farhelm no longer gives up on it
or shows it as ended while part of it may still be running.

The plan called for no release note; this fragment is here because a `fix` PR needs one. The bug needed a launch that was
interrupted partway, or a folder with the wrong permissions, plus a restart of Farhelm on that machine, so it was rare.
Sessions whose agent never started, kept from before the upgrade, still show as ended and can be deleted, unless Farhelm
finds that part of the agent still runs or cannot tell.
