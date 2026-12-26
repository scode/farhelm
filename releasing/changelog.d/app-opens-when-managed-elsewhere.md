---
kind: fixed
---

The Mac app now opens so you can use Take over in Hosts if another Farhelm manages this Mac on a compatible version,
or remove an extra SSH entry for this Mac and choose Retry on the built-in entry. If the app and this Mac's background
service are incompatible, the app still can't open or take over, but explains how to recover without rebooting.

Previously, either a duplicate entry or another Farhelm managing this Mac on a compatible version could leave the app
timing out after 30 seconds on every start. The version warning now names the last known other Farhelm by its
four-character ID when available and warns that changing versions can disconnect it.
