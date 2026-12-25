---
kind: fixed
---

When Delete or Replace takes longer than 20 seconds and then fails, the Notifications bell now says why and names the
session. If Farhelm cannot tell whether it worked, the notice says that instead.

Context, not part of the entry: this covers deleting one session, including one in a disposable environment, and
Replace. Before, a failure after the 20 seconds was only in the helm's log. Deleting a whole environment and Restart
are unchanged. `late-stop-tab-notice.md` covers the tabs that a slow Stop could not close.
