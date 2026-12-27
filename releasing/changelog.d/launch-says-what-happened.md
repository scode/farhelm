---
kind: fixed
---

The session launcher no longer says "Not launched." when the session started or may still start. If Replace with starts
the new session but cannot remove the old one, the launcher now says exactly that. If the connection to the host drops
after you press Launch, it says that the session may still start and asks you to check the session list before launching
again. Before, both read as a failed launch, and launching again could start a second agent on the same prompt in the
same folder. If Restart or Restart with… loses its reply, Farhelm now warns that the agent may already have
restarted. Check the session once its host is connected before trying again.
If Farhelm loses the reply when launching in a new
sandbox or container and cleanup fails, it warns that the session may have started and explains
what failed. Check Hosts before deleting the environment or launching again.

If you have moved on by then, the notification makes the same distinction.
