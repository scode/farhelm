---
kind: fixed
---

On a Mac, stopping, restarting or deleting a session, or closing a terminal tab, no longer reports success while a
program started through `sudo` is still running. Farhelm can't end such a program itself, so it now names the process
and asks you to end it. Deleting a session closes its terminal first, which usually ends the program too. Trying again
without ending the program can report success, because Farhelm no longer finds it once what started it is gone.

On Linux, Delete now also closes the terminal when a program such as `sudo` keeps the session's systemd scope alive,
then checks that both the program and the scope are gone. If the host hides other users' processes (`hidepid`),
Farhelm can see the scope but miss the program. In that case, end the program before trying Delete again.
In older sessions and tabs started without a scope, Farhelm can miss a hidden program or lose track of it after
closing the terminal, as on a Mac.
