---
kind: fixed
---

On macOS, when the supervisor stops while a directly integrated agent session is still being created or restarted, it
now waits for that session's window to secure its Farhelm version, as it already did for other new sessions. Before, it
stopped waiting at once, so an update that removed that version right then could make the session fail to start.
Messages about an agent that cannot be reached now also give the real cause (it did not answer in time, it closed the
connection) instead of always saying it sent a malformed answer.

The wait is the existing one of up to three seconds; a session that still has not secured its version by then fails to
start visibly and starts again when retried, as before. This change also makes Farhelm's cleanup of an agent host that
never finished starting keep working with hosts from other Farhelm versions; nothing changes for users today.
