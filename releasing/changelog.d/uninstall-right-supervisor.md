---
kind: fixed
---

Uninstalling a host now refuses when the Farhelm service on that host is not the one the app is connected to, or when
the app cannot tell. Before, with a second Farhelm supervisor started by hand on the same account, uninstall could stop
the service without having checked its sessions, and leave the other one running. Remove still takes such a host off the
list and changes nothing on it.
