---
kind: fixed
---

Restoring an older backup of a host's Farhelm databases no longer hides an agent you restarted since the backup. The
session used to show as ended while its agent kept running, so Restart stopped that agent without asking and could then
fail. Farhelm now finds the running agent when it starts again, shows its real status, and asks before a Restart stops
it while it works.

If the running agent's process cannot be read, the session shows as unknown instead of ended until Farhelm next starts
on that host and can read it. Until then Farhelm does not stop or restart an agent in a terminal, while Restart can stop
an Antigravity (Farhelm) agent without asking once its process can be read again. If Farhelm cannot read its folder of
past launches when it starts, every session on that host shows as unknown until its next start. The settings and the
permission mark a session shows, and the conversation until the agent next reports one, still come from the backup, and
the next Restart uses them. An OMP agent's conversation is not followed until it is restarted, and a notification says
so.
