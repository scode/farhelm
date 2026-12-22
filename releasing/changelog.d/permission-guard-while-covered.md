---
kind: fixed
---

In Antigravity (ACP) sessions, a permission request no longer accepts an answer the moment it comes back into view.
Farhelm now waits 0.4 seconds after you return to the window, close a dialog, reconnect or switch back
to the session, so a key or click meant for something else cannot approve it.

The wait is 400 ms and already applied to a new request. It used to run out while the request was covered or out of
sight. The click that brings an inactive window forward therefore no longer answers.
