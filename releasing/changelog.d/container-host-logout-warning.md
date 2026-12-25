---
kind: fixed
---

Farhelm now warns you when the sessions in containers on a host may end at logout. On some Linux hosts, an account's
programs stop when its last login ends, and closing Farhelm can be that last logout. The warning appears in New session,
under the container host you choose, and in **Settings → Containers**. The **Keep sessions running** button beside it
turns on the setting that prevents this (systemd lingering), for everything your account runs on that host.

The check never turns the setting on by itself, and you can still launch without it. If the host refuses, the warning
stays and shows the command an administrator can run. When Farhelm can't tell whether the setting is on, it shows
nothing. That sessions really end was read from systemd's documentation, not observed, which is why the app says "may".
