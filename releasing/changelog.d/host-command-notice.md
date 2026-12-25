---
kind: fixed
---

When a command on a host is refused, doesn't finish in time or has to be chosen again and Hosts is closed, a notice now
names the host, with a button that shows it in Hosts. Before, the only message was in Hosts. This covers Update all and
a host's menu commands, except a refused Update or setup, which still marks the host in the rail.

With "Remove hosts without asking" on, a refused Remove now shows its reason in a dialog, as other host commands do.

Context: most of these commands are unavailable while a session is starting since the change in
`host-commands-wait-for-launch.md`. The notice covers what remains, mainly an answer that arrives after you turned to
something else. Found by code review and not reported by a user.
