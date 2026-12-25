---
kind: fixed
---

A host's menu now closes if its choices change while it is open. Before, when a host's setup ended just as you went to
click Settings, Uninstall could move under the pointer. The menu stays open through other updates.

Context: found by code review and not reported by a user. The same as the fragment for a session's menu
(`session-menu-closes-when-it-changes.md`), for the menu in Hosts and in the host rail.

Also: if a new address you saved for the host takes effect while its menu is open, Update and Re-run in that menu don't
start, and Hosts says why. The menu still names the old address, and they would have acted on the new one.
