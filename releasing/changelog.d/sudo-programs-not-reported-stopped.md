---
kind: fixed
---

On a Mac, stopping, restarting or deleting a session, or closing a terminal tab, no longer reports success while a
program started through `sudo` is still running. Farhelm can't end such a program itself, so it now names the process
and asks you to end it. Deleting a session closes its terminal first, which usually ends the program too. Trying again
without ending the program can report success, because Farhelm no longer finds it once what started it is gone.

On Linux this only concerns sessions and tabs that an earlier release started without a systemd scope. On a Linux host
that hides other users' processes (`hidepid`), such a program is still missed.
