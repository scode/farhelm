---
kind: fixed
---

When Delete or Replace takes longer than 20 seconds and then fails or can't be confirmed, the Notifications bell
names the session and says why. If you asked to delete a whole sandbox or container, the bell names it instead, unless Hosts
already shows the reason with Retry.

This includes deleting a sandbox or container from Hosts. Before, a late failure without Retry was only in the helm's
log. Restart is unchanged. `late-stop-tab-notice.md` covers the tabs that a slow Stop could not close.
