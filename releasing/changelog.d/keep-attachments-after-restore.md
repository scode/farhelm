---
kind: fixed
---

Restoring an older backup of a host's Farhelm databases no longer costs you files you attached to newer sessions. The
next start used to delete the attachments of every session the backup did not list. They now stay on the host, and are
back in place if you restore a database that lists the session.

Kept folders stay until the session is deleted or you remove them yourself; the supervisor's log names each one at every
start. Deleting a session still removes its attachments.
