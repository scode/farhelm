---
kind: fixed
---

Closing Host settings right after changing a permission, Tailscale or the host's icon now waits until the change is
saved, and then closes by itself. If the change is refused, Host settings stays open and shows why. Before, it closed at
once, and a refusal showed only in Hosts.

Doing anything else in the meantime cancels the close. A Tailscale change can take several seconds.
