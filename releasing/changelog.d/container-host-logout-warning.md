---
kind: fixed
---

New session and **Settings → Containers** now warn you when container sessions may end at logout, including when
closing Farhelm ends your last login. **Keep sessions running** prevents this for everything your account runs on that
host and refuses if the address now reaches another machine or account. When that button disappears, keyboard focus
moves to a safe control so another Enter can't start a session, discard the draft or change another host's setting.

The check never turns the setting on by itself, and you can still launch without it. If the host refuses, the warning
stays and shows the command an administrator can run. An unreadable check keeps a confirmed warning for that account
until Farhelm restarts or the host's check is reset. The warning says "may" because the effect of systemd lingering
comes from its documentation and wasn't observed directly.
