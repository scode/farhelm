---
kind: fixed
---

While a session is starting, the commands in a host's menu that have to wait for it, such as **Update**, **Retry** and
**Remove**, are now greyed and say so. Before, choosing one did nothing, and the reason appeared only in Hosts.

Context: the same goes for **Update** and **Update all** in Hosts, **Sign in**, **Remove** in the dialog that explains a
refusal, and the button that confirms an uninstall. Settings, Suspend and Resume in the menu work as before. Found by
code review and not reported by a user.
