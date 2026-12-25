---
kind: fixed
---

When you set up a Linux host, Farhelm now says when the sessions on it may end at logout. Some hosts don't let an
account keep programs running after its last login ends, and closing Farhelm can be that last logout. Setup used to say
only that Farhelm there starts at login instead of at boot. It still tries to turn on the setting that prevents this
(systemd lingering), and when it can't, it shows the command an administrator can run.

The same message appears in a finished Update, since Update tries the setting too. That sessions really end is taken
from systemd's documentation and one of our own test scripts, not from watching it happen, so the app and this entry say
"may". Setup still completes on such a host.
