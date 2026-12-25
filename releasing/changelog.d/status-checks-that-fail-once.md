---
kind: fixed
---
A lost connection, a server error or a rate limit while Farhelm waits for Tensorlake no longer makes a snapshot build, a
new sandbox, Suspend or Resume fail. Farhelm keeps checking until the usual time limit, then shows the last error.

This covers the snapshot Farhelm prepares for a new sandbox too. One failed check used to end a launch and
delete its new sandbox, or to report a Resume as failed that then succeeded. Farhelm still sends each request that creates or
changes something only once.
