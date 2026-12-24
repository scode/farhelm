---
kind: fixed
---

In Antigravity (Farhelm) sessions, a permission request no longer accepts an answer the moment it comes back into view.
Farhelm now waits 0.4 seconds after you return to the window, close a dialog, answer the last of Farhelm's own approval
dialogs, reconnect or switch back to the session, so a key or click meant for something else cannot approve it.

The wait is 400 ms and already applied to a new request. It used to run out while the request was covered or out of
sight. The click that brings an inactive window forward therefore no longer answers. An open approval dialog holds the
request back even when the two don't overlap, and the request now says so. Its answers stay dimmed until they work.
