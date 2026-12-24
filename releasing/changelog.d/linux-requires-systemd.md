---
kind: breaking
---

On Linux hosts, starting or restarting a session and opening a terminal tab now require a working systemd user manager.
Without one they are refused with the reason, and sessions already running keep running.

Before, a host whose user manager was missing or slow to answer started the session anyway, and Stop and Delete could
then miss background processes that hide from Farhelm. A refusal says what to check on the host, and the next try works
once the user manager does; the supervisor does not need a restart. Almost every current Linux distribution runs a user
manager for each login. Setting up or updating a host without one says that it is needed instead of suggesting to run
the supervisor by hand. Macs are not affected.
