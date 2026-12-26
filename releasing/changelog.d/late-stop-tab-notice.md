---
kind: fixed
---

If Stop takes longer than 20 seconds and then can't close one of the session's terminal tabs, the Notifications bell now
says so, naming the host, the session and the tab. Before, nobody heard about it, and whatever ran in that tab could go
on running unnoticed. The message shown when Stop times out now points to Notifications for this.

A Stop that fails after the 20 seconds still says why only in Farhelm's log.
