---
kind: fixed
---

Farhelm now keeps setup and update warnings visible even after a restart, including the warning that sessions on a
Linux host may end at logout. You can dismiss a warning in Hosts and still read it in the host's details.

This includes automatic updates. The same warnings stay dismissed, but different warnings appear again. A clean setup
or update, or adopting a replacement machine, clears them. If an administrator fixes the cause directly, the warning
stays until one of those actions or Dismiss.

Some hosts don't let an account keep programs running after its last login ends, and closing Farhelm can be that last
logout. Setup used to say only that Farhelm there starts at login instead of at boot. It still tries to turn on the
setting that prevents this (systemd lingering), and when it can't, it shows the command an administrator can run.

The same message appears in a finished Update, since Update tries the setting too. That sessions really end is taken
from systemd's documentation and one of our own test scripts, not from watching it happen, so the app and this entry say
"may". Setup still completes on such a host.
