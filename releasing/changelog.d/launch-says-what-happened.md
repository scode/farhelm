---
kind: fixed
---

The session launcher no longer says "Not launched." when the session started or may still start. If Replace with starts
the new session but cannot remove the old one, the launcher now says exactly that. If the connection to the host drops
after you press Launch, it says that the session may still start and asks you to check the session list before launching
again. Before, both read as a failed launch, and launching again could start a second agent on the same prompt in the
same folder.

If you have moved on by then, the notification makes the same distinction. Restart with still says "Restart error." when
the connection drops before the host answers, although the restart may have happened.
