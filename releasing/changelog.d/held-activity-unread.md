---
kind: fixed
---

A running session you watched until its output stopped, marked read, or unmuted no longer turns unread a minute or so
later for output you had already seen. Activity from a session on another machine is compared with the helm's clock, so
if that machine's clock is off from the helm's by more than a minute, a session can briefly read as seen or unread when
it should not. A session you open, leave or mark read, or whose mute ends, while its machine is unreachable or just
after it reconnects, can still turn unread once the helm catches up, since the helm cannot tell what it missed.

Cause: to save work on large fleets, a host reports a working session's latest activity in batches, up to a minute late,
stamped with the time it happened; a seen mark taken in between recorded the older stamp, so the late report looked
like new output. The helm now records when each mark was made, and the app also marks a running session seen again when
you leave it. Quitting the app while a running session is open sends no such leave mark.
